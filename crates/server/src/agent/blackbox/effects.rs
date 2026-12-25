//! What the tools of `/claude` did to the world, for the black box: each edit ordered and how it
//! ended (`tool/effect`), the builds kept, the edits undone later (`world/edit_undone`, under the
//! request that made them), and the pictures of the world around what a request changed, before
//! and after (`before.jpg`, `after.jpg` in the folder of the request).

use std::collections::{BTreeMap, HashMap, VecDeque};

use bevy::math::{IVec3, Vec3};
use serde_json::{json, Value};
use shared::claude::ThreadId;
use shared::world::world_edit::EditNews;
use shared::world::ChunkMap;

use super::super::sketch::{self, Palette};
use super::{BlackBox, Src};

/// The picture of the world before a request changed it, in the folder of the request.
pub const BEFORE: &str = "before.jpg";
/// The picture of the world once the request ended.
pub const AFTER: &str = "after.jpg";
/// The size of the pictures, and how wide they see.
const PICTURE: (u32, u32) = (512, 320);
const PICTURE_FOV: f32 = 60.0;
/// The edits of the requests the undo of the player may take back, the last last.
const KEPT_EDITS: usize = 64;

/// An edit ordered by a thread, not ended yet.
#[derive(Debug, Clone)]
struct Pending {
    req: Option<u32>,
    thread: Option<ThreadId>,
    tool: &'static str,
    /// The cells it was given to lay.
    cells: u64,
    area: Option<(IVec3, IVec3)>,
    tick: u64,
}

/// What a request changed: the box around it, and its pictures.
#[derive(Debug, Clone, Default)]
struct Changed {
    area: Option<(IVec3, IVec3)>,
    /// Whether the picture of before is to be drawn, or was.
    before_due: bool,
    before: bool,
    /// When its last turn ended as its picture of after was drawn (`Request::end_ms`).
    after: Option<u64>,
}

/// The effects of the tools being followed.
#[derive(Default)]
pub struct Effects {
    pending: HashMap<u32, Pending>,
    changed: BTreeMap<u32, Changed>,
    /// The edits of the requests that ended, the last last: what an undo takes back.
    done: VecDeque<(u32, u32, Option<ThreadId>, &'static str)>,
}

fn corner(at: IVec3) -> Value {
    json!([at.x, at.y, at.z])
}

fn bbox(area: Option<(IVec3, IVec3)>) -> Value {
    match area {
        Some((min, max)) => json!([corner(min), corner(max)]),
        None => Value::Null,
    }
}

fn grown(area: Option<(IVec3, IVec3)>, more: (IVec3, IVec3)) -> (IVec3, IVec3) {
    match area {
        Some((min, max)) => (min.min(more.0), max.max(more.1)),
        None => more,
    }
}

impl Effects {
    /// The thread `thread` ordered the edit of `ticket` with the tool `tool`, `cells` cells in
    /// `area`, at the world tick `tick`: the picture of before is due if it is the first of its
    /// request.
    pub fn ordered(
        &mut self,
        blackbox: &BlackBox,
        (ticket, thread, tool): (u32, Option<ThreadId>, &'static str),
        (cells, area): (u64, Option<(IVec3, IVec3)>),
        tick: u64,
    ) {
        let req = thread.and_then(|id| blackbox.request_of(id));
        if let (Some(req), Some(area)) = (req, area) {
            let changed = self.changed.entry(req).or_default();
            if !changed.before {
                changed.before_due = true;
            }
            changed.area = Some(grown(changed.area, area));
        }
        let pending = Pending {
            req,
            thread,
            tool,
            cells,
            area,
            tick,
        };
        self.pending.insert(ticket, pending);
    }

    /// The edit of `ticket` ended as `news` at the world tick `tick`: its effect, under the
    /// request that ordered it. An undo also tells which edit it took back.
    pub fn ended(&mut self, blackbox: &BlackBox, ticket: u32, news: &EditNews, tick: u64) {
        let Some(pending) = self.pending.remove(&ticket) else {
            return;
        };
        let mut fields = json!({
            "tool": pending.tool,
            "edit": ticket,
            "asked": pending.cells,
            "bbox": bbox(pending.area),
            "ticks": tick.saturating_sub(pending.tick),
        });
        match news {
            EditNews::Done { kind, changed, .. } => {
                fields["kind"] = json!(format!("{kind:?}").to_lowercase());
                fields["laid"] = json!(changed);
                fields["unchanged"] = json!(pending.cells.saturating_sub(*changed));
            }
            EditNews::Refused(why) => {
                fields["laid"] = json!(0);
                fields["refused"] = json!(pending.cells);
                fields["why"] = json!(format!("{why:?}"));
            }
            _ => {}
        }
        let at = (pending.req, pending.thread);
        blackbox.record_in(Src::Tool, "effect", at, fields);
        match pending.tool {
            "undo" if matches!(news, EditNews::Done { .. }) => {
                self.undone(blackbox, "claude", pending.thread)
            }
            "undo" | "redo" | "undo_build" => {}
            tool => {
                let changed = match news {
                    EditNews::Done { changed, .. } => *changed,
                    _ => 0,
                };
                if let (Some(req), true) = (pending.req, changed > 0) {
                    if self.done.len() == KEPT_EDITS {
                        self.done.pop_front();
                    }
                    self.done.push_back((ticket, req, pending.thread, tool));
                }
            }
        }
    }

    /// An edit of a command of the thread `thread` (`/fill`...) changed `blocks` blocks in
    /// `area`.
    pub fn command_edit(
        &mut self,
        blackbox: &BlackBox,
        thread: ThreadId,
        (area, blocks): (Option<(IVec3, IVec3)>, u64),
    ) {
        let req = blackbox.request_of(thread);
        let fields = json!({ "tool": "command", "laid": blocks, "bbox": bbox(area) });
        blackbox.record_in(Src::Tool, "effect", (req, Some(thread)), fields);
        if let (Some(req), Some(area)) = (req, area) {
            let changed = self.changed.entry(req).or_default();
            changed.area = Some(grown(changed.area, area));
        }
    }

    /// An undo of `by` (`player`, `claude`) took back the last edit of the host: the last edit
    /// of a request, unless the host made one of their own since, which the black box does not
    /// see (a heuristic, said in the line). `thread` the thread that undid, if any.
    pub fn undone(&mut self, blackbox: &BlackBox, by: &str, thread: Option<ThreadId>) {
        let Some((edit, req, made_by, tool)) = self.done.pop_back() else {
            return;
        };
        let fields = json!({
            "by": by,
            "edit": edit,
            "tool": tool,
            "made_by": made_by,
            "undoer": thread,
            "heuristic": "the last edit of a request before the undo",
        });
        blackbox.record_in(Src::World, "edit_undone", (Some(req), made_by), fields);
    }

    /// The build `build` of the memory was undone by name: under the request that kept it.
    pub fn build_undone(&mut self, blackbox: &BlackBox, build: &str, thread: Option<ThreadId>) {
        let req = blackbox.build_request(build);
        let fields = json!({ "by": "claude", "build": build, "undoer": thread });
        blackbox.record_in(Src::World, "edit_undone", (req, thread), fields);
    }

    /// Whether a picture is to be drawn: of before, or of after a request that ended.
    pub fn pictures_due(&self, blackbox: &BlackBox) -> bool {
        self.changed.iter().any(|(&req, changed)| {
            changed.before_due || (changed.area.is_some() && after_due(blackbox, req, changed))
        })
    }

    /// Draws the pictures due from `chunks`, with `palette`.
    pub fn draw(&mut self, blackbox: &BlackBox, chunks: &ChunkMap, palette: &Palette) {
        for (&req, changed) in self.changed.iter_mut() {
            let Some(area) = changed.area else {
                continue;
            };
            if changed.before_due {
                changed.before_due = false;
                changed.before = true;
                write_picture(blackbox, req, BEFORE, chunks, palette, area);
            }
            if after_due(blackbox, req, changed) {
                changed.after = blackbox.request_end(req).and_then(|(_, end)| end);
                write_picture(blackbox, req, AFTER, chunks, palette, area);
            }
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Whether the request `req` ended since its picture of after was drawn.
fn after_due(blackbox: &BlackBox, req: u32, changed: &Changed) -> bool {
    match blackbox.request_end(req) {
        Some((running, end)) => !running && end.is_some() && end != changed.after,
        None => false,
    }
}

/// The world around `area` seen from the south-east and above, written as `name` in the folder
/// of the request `req`.
fn write_picture(
    blackbox: &BlackBox,
    req: u32,
    name: &str,
    chunks: &ChunkMap,
    palette: &Palette,
    (min, max): (IVec3, IVec3),
) {
    let Some(dir) = blackbox.request_dir(req) else {
        return;
    };
    let low = min.min(max).as_vec3();
    let high = max.max(min).as_vec3() + Vec3::ONE;
    let centre = (low + high) / 2.0;
    let half = (high - low).max_element() * 0.6 + 2.0;
    let away = Vec3::new(1.0, 0.8, 1.0).normalize();
    let from = centre + away * half / (PICTURE_FOV.to_radians() / 2.0).tan();
    let drawn = sketch::perspective(chunks, palette, (from, centre), PICTURE, PICTURE_FOV);
    let file = dir.join(name);
    match std::fs::write(&file, drawn.jpeg()) {
        Ok(()) => {
            let fields = json!({ "picture": name, "bbox": bbox(Some((min, max))) });
            blackbox.record_in(Src::Request, "picture", (Some(req), None), fields);
        }
        Err(err) => bevy::log::warn!("{}: {err}", file.display()),
    }
}
