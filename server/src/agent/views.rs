//! Seeing a work from several sides at once (`look_box`): three pictures drawn without
//! perspective by the game of the player, framed on a box: its front, its side and its plan from
//! above, the way an architect checks a building. The pictures of the same box are kept: looked
//! at again (after an edit), the box comes with its pictures of before, so that what changed
//! shows side by side.
//!
//! Each view is an ordinary `look` of the game (`ClaudeNews::Look` with `ortho`), answered on a
//! channel of its own; the box gathers them, and answers once all came.

use std::sync::mpsc::Receiver;
use std::sync::Mutex;

use bevy::math::{IVec3, Vec3};
use serde_json::{json, Value};

use super::api::{error, ok};
use super::http::Reply;
use super::mcp::{IMAGES, JPEG};

/// The most boxes whose pictures are kept, for the pictures of before.
const KEPT_BOXES: usize = 8;
/// The widest box looked at, in blocks along a side.
pub const WIDEST_BOX: i32 = 256;
/// How far outside the box the camera of a view stands, in blocks.
const STAND_OFF: f32 = 3.0;
/// How much wider than the box a view is drawn: a margin around it.
const MARGIN: f32 = 1.15;

/// A view of a box: its name, where its camera stands and looks at, and the half height of what
/// it sees.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub name: &'static str,
    pub from: Vec3,
    pub at: Vec3,
    pub ortho: f32,
}

/// The three views of the box `min`..`max` (both included): its front from the south, its side
/// from the east, its plan from above (the north up). The pictures are 1024 by 640: the height
/// of a view is what fits the box whole in both directions.
pub fn views_of(min: IVec3, max: IVec3) -> Vec<View> {
    let low = min.min(max).as_vec3();
    let high = max.max(min).as_vec3() + Vec3::ONE;
    let centre = (low + high) / 2.0;
    let size = high - low;
    let aspect = 1024.0 / 640.0;
    // half the height that shows `width` by `height` whole
    let fit = |width: f32, height: f32| (height / 2.0).max(width / 2.0 / aspect) * MARGIN + 0.5;
    vec![
        View {
            name: "front (from the south)",
            from: centre + Vec3::Z * (size.z / 2.0 + STAND_OFF),
            at: centre,
            ortho: fit(size.x, size.y),
        },
        View {
            name: "side (from the east)",
            from: centre + Vec3::X * (size.x / 2.0 + STAND_OFF),
            at: centre,
            ortho: fit(size.z, size.y),
        },
        View {
            name: "plan (from above, north up)",
            from: centre + Vec3::Y * (size.y / 2.0 + STAND_OFF),
            at: centre,
            ortho: fit(size.x, size.z),
        },
    ]
}

/// A picture kept: the view, and the JPEG in base 64.
#[derive(Debug, Clone, PartialEq)]
struct Kept {
    view: String,
    jpeg: String,
}

/// A box being looked at: the call to answer, and the answers of its views to come.
struct Gathering {
    key: (IVec3, IVec3),
    reply: Reply,
    /// Each view: its name, the end its answer comes on (in a mutex, for the bridge to be shared
    /// between the systems), and its answer once come.
    views: Vec<(String, Mutex<Receiver<Value>>, Option<Value>)>,
}

/// The boxes being looked at, and the pictures of those looked at last.
#[derive(Default)]
pub struct BoxLooks {
    gathering: Vec<Gathering>,
    kept: Vec<((IVec3, IVec3), Vec<Kept>)>,
}

impl BoxLooks {
    /// Starts gathering the views of the box `key` for `reply`: each view, its name and the end
    /// its answer comes on.
    pub fn start(
        &mut self,
        key: (IVec3, IVec3),
        reply: Reply,
        views: Vec<(String, Receiver<Value>)>,
    ) {
        let views = views
            .into_iter()
            .map(|(name, answer)| (name, Mutex::new(answer), None))
            .collect();
        self.gathering.push(Gathering { key, reply, views });
    }

    /// Answers the boxes whose views all came (a view whose answer went away counts as one the
    /// game could not draw).
    pub fn poll(&mut self) {
        let mut index = 0;
        while index < self.gathering.len() {
            let gathering = &mut self.gathering[index];
            for (_, answer, got) in &mut gathering.views {
                if got.is_none() {
                    let answer = answer
                        .get_mut()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    match answer.try_recv() {
                        Ok(value) => *got = Some(value),
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            *got = Some(error("no picture"))
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    }
                }
            }
            if gathering.views.iter().all(|(_, _, got)| got.is_some()) {
                let gathering = self.gathering.swap_remove(index);
                self.answer(gathering);
            } else {
                index += 1;
            }
        }
    }

    /// Answers a box whose views all came: its pictures, those of before if the box was looked
    /// at already, and keeps the new ones.
    fn answer(&mut self, gathering: Gathering) {
        let Gathering {
            key, reply, views, ..
        } = gathering;
        // views the game did not draw, sketched by the server
        let sketched = views
            .iter()
            .any(|(_, _, got)| got.as_ref().is_some_and(|got| got["sketch"] == true));
        let now: Vec<Kept> = views
            .into_iter()
            .filter_map(|(view, _, got)| {
                let jpeg = got?.get(JPEG)?.as_str()?.to_string();
                Some(Kept { view, jpeg })
            })
            .collect();
        if now.is_empty() {
            reply.send(error(
                "the game of the player drew no picture of the box: is its window hidden?",
            ));
            return;
        }
        let before = self
            .kept
            .iter()
            .position(|(kept, _)| *kept == key)
            .map(|index| self.kept.remove(index).1)
            .unwrap_or_default();
        let mut images = Vec::new();
        for kept in &now {
            images.push(json!({ "label": format!("now: {}", kept.view), "jpeg": kept.jpeg }));
        }
        for kept in &before {
            images.push(json!({ "label": format!("before: {}", kept.view), "jpeg": kept.jpeg }));
        }
        let views: Vec<&str> = now.iter().map(|kept| kept.view.as_str()).collect();
        let mut answer = json!({
            "views": views,
            "before": !before.is_empty(),
        });
        if sketched {
            answer["sketch"] = true.into();
            answer["note"] = super::SKETCH_NOTE.into();
        }
        answer[IMAGES] = Value::Array(images);
        reply.send(ok(answer));
        self.kept.push((key, now));
        if self.kept.len() > KEPT_BOXES {
            self.kept.remove(0);
        }
    }

    pub fn clear(&mut self) {
        self.gathering.clear();
        self.kept.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a view that cut the box, or a camera standing inside it. Each view frames
    /// the box whole (its half height over the half of each side it shows), from outside it.
    #[test]
    fn each_view_frames_the_whole_box_from_outside_it() {
        for (min, max) in [
            (IVec3::new(0, 0, 0), IVec3::new(9, 4, 6)),
            (IVec3::new(-30, 60, 12), IVec3::new(-2, 61, 40)),
            (IVec3::new(5, 5, 5), IVec3::new(5, 5, 5)),
        ] {
            let low = min.as_vec3();
            let high = max.as_vec3() + Vec3::ONE;
            for view in views_of(min, max) {
                let outside = view.from.cmplt(low).any() || view.from.cmpgt(high).any();
                assert!(outside, "{} stands in the box", view.name);
                let way = (view.at - view.from).normalize();
                // what the picture shows across: the two axes other than the way it looks
                let shown: Vec<usize> = (0..3).filter(|&axis| way[axis].abs() < 0.5).collect();
                let vertical = if way.y.abs() > 0.5 { 2 } else { 1 };
                let half = (high - low)[vertical] / 2.0;
                assert!(view.ortho >= half, "{} cuts the box", view.name);
                assert_eq!(shown.len(), 2);
            }
        }
    }

    /// The bug caught: an edit checked only after, with no way to see what it changed. A box
    /// looked at a second time comes with its pictures of the first time, told apart.
    #[test]
    fn a_box_looked_at_again_comes_with_its_pictures_of_before() {
        let key = (IVec3::ZERO, IVec3::splat(4));
        let mut looks = BoxLooks::default();
        let mut look = |jpeg: &str| {
            let (reply, answer) = Reply::new();
            let mut views = Vec::new();
            for view in views_of(key.0, key.1) {
                let (drawn, from_game) = Reply::new();
                let mut picture = json!({ "ok": true });
                picture[JPEG] = jpeg.into();
                drawn.send(picture);
                views.push((view.name.to_string(), from_game));
            }
            looks.start(key, reply, views);
            looks.poll();
            answer.try_recv().expect("answered once the views came")
        };
        let first = look("A");
        assert_eq!(first["before"], false);
        let second = look("B");
        assert_eq!(second["before"], true);
        let images = second[IMAGES].as_array().unwrap();
        let of = |prefix: &str, jpeg: &str| {
            images.iter().any(|image| {
                image["label"].as_str().unwrap().starts_with(prefix) && image["jpeg"] == jpeg
            })
        };
        assert!(of("now", "B") && of("before", "A"), "{images:?}");
        assert!(!of("now", "A") && !of("before", "B"));
    }
}
