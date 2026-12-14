//! What the driver of a train reads over the hotbar: its speed and the speed the track allows,
//! its throttle, its steam, the way it takes at the next switch, and the keys.

use shared::trains::{TrainView, NOTCHES};

use crate::i18n::{tr, trf};
use crate::input::data::GameAction;
use crate::state::KeyMap;
use crate::ui::hud::inventory::bound_key;
use crate::ui::hud::mount::leave_text;

/// How long after it went over the speed allowed a train is said to go too fast: the share of it.
const TOO_FAST: f32 = 1.02;

/// The line of the driver of `train`, going at `speed`, who looks toward its head when `ahead`.
/// `free` is for a driver who burns no fuel, as in Creative.
pub fn train_text(
    train: &TrainView,
    speed: f32,
    ahead: bool,
    free: bool,
    key_map: Option<&KeyMap>,
) -> String {
    let way = if ahead { 1 } else { -1 };
    let blocks = speed.round() as u32;
    let mut parts = vec![trf("hud.vehicle.speed", &[("speed", &blocks)])];
    if let Some(limit) = train.limit {
        let key = if speed > f32::from(limit) * TOO_FAST {
            "hud.train.too_fast"
        } else {
            "hud.train.limit"
        };
        parts.push(trf(key, &[("speed", &limit)]));
    }
    let notch = train.notch * way;
    parts.push(if train.braking {
        tr("hud.train.braking").to_string()
    } else if notch < 0 {
        trf("hud.train.back", &[("notch", &-notch)])
    } else {
        trf(
            "hud.train.throttle",
            &[("notch", &notch), ("most", &NOTCHES)],
        )
    });
    if !free {
        parts.push(if train.fired || train.pressure > 0 {
            trf("hud.train.steam", &[("percent", &train.pressure)])
        } else {
            tr("hud.train.cold").to_string()
        });
    }
    match train.switch * way {
        -1 => parts.push(tr("hud.train.left").to_string()),
        1 => parts.push(tr("hud.train.right").to_string()),
        _ => {}
    }
    let key = |action| bound_key(key_map, action);
    parts.push(trf(
        "hud.train.keys",
        &[
            ("ahead", &key(GameAction::MoveForward)),
            ("back", &key(GameAction::MoveBackward)),
            ("left", &key(GameAction::MoveLeft)),
            ("right", &key(GameAction::MoveRight)),
            ("brake", &key(GameAction::Jump)),
            ("whistle", &key(GameAction::FlyDown)),
        ],
    ));
    parts.push(leave_text(key_map));
    parts.join("  ·  ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a driver whose cab looks to the tail read its throttle and its switch
    /// the wrong way round.
    #[test]
    fn a_driver_reads_the_train_the_way_the_cab_looks() {
        let train = TrainView {
            cars: Vec::new(),
            notch: 2,
            limit: Some(12),
            pressure: 80,
            fired: true,
            switch: 1,
            braking: false,
            whistling: false,
        };
        let ahead = train_text(&train, 5.0, true, false, None);
        let behind = train_text(&train, 5.0, false, false, None);
        let (right, left) = (tr("hud.train.right"), tr("hud.train.left"));
        assert!(ahead.contains(right) && !ahead.contains(left), "{ahead}");
        assert!(behind.contains(left) && !behind.contains(right), "{behind}");
        let back = trf("hud.train.back", &[("notch", &2)]);
        assert!(behind.contains(&back) && !ahead.contains(&back));
        // and that it goes too fast, and only then
        let fast = trf("hud.train.too_fast", &[("speed", &12)]);
        assert!(!ahead.contains(&fast));
        assert!(train_text(&train, 14.0, true, false, None).contains(&fast));
    }
}
