//! The rules of the touch controls, apart from the fingers that follow them: what a press is (a
//! tap, a long press or a drag), where the joystick walks, how the look turns, which mouse button
//! a tap or a long press stands for, and what the two action buttons do with what is held.
//!
//! The lengths on the screen are in units: a hundredth of the height of a phone held sideways
//! (`unit`), so that a button keeps the size of a thumb on a larger screen.

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::*;
use shared::messages::Stick;
use shared::players::{bow::full_draw_ms, melee::WeaponClass, spells::is_staff};
use shared::world::{ItemId, ItemType};
use web_time::Duration;

use super::icons::TouchIcon;
use super::situation::{Situation, Target};
use crate::input::data::GameAction;
use crate::platform::IS_MOBILE;
use crate::web::IS_WEB;

/// How long a finger held still is a long press.
pub const LONG_PRESS: Duration = Duration::from_millis(280);
/// The frames a long press lasts at least: a press seen in fewer is a tap whatever the clock
/// says, as a game that hitched between two frames did not see the finger held.
pub const LONG_PRESS_FRAMES: u32 = 3;
/// How far a finger goes from where it landed, in units, and still taps or long-presses: past it,
/// the press is a drag.
pub const SLOP: f32 = 2.5;

/// The radius of the joystick's ring, in units.
pub const STICK_RADIUS: f32 = 13.0;
/// The share of the ring around its middle where the joystick walks nowhere.
const DEAD_ZONE: f32 = 0.15;
/// How far from its middle the thumb pulls the joystick along, as a share of the ring: the thumb
/// that wandered is never far from the other way.
const PULL: f32 = 1.35;
/// How far past the ring a sprint begins, and how far back within it ends: the thumb on the rim
/// does not flicker between the two.
const SPRINT_FROM: f32 = 1.1;
const SPRINT_UNTIL: f32 = 0.95;

/// The height of the screen a unit is a hundredth of, in mm, at most: a phone's.
const PHONE_HEIGHT_MM: f32 = 70.0;
/// The least of it on a tall screen: the buttons of a tablet are a little larger.
const LEAST_OF_HEIGHT: f32 = 0.5;

/// A unit of the touch controls in `window`, in its logical pixels.
pub fn unit(window: &Window) -> f32 {
    let resolution = &window.resolution;
    let height = window.height();
    let tall = if IS_MOBILE || IS_WEB {
        // Android and the browsers count 160 of their own pixels an inch, iOS about 163
        let per_mm = resolution.base_scale_factor() * 160.0 / 25.4;
        let mm = resolution.physical_height() as f32 / per_mm.max(0.01);
        (PHONE_HEIGHT_MM / mm.max(1.0)).clamp(LEAST_OF_HEIGHT, 1.0)
    } else {
        1.0
    };
    // a screen less wide than a phone's leaves the buttons less room beside the hotbar
    let wide = (window.width() / height.max(1.0) / 2.0).clamp(0.8, 1.0);
    height / 100.0 * tall * wide
}

/// What a finger still down is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Press {
    /// Down for a short time, moved little: a tap if it is let go now.
    #[default]
    Pending,
    /// Moved further than the slop before it was held long: a drag, which taps nothing.
    Dragged,
    /// Held still for `LONG_PRESS`: held until let go, wherever the finger goes after.
    Long,
}

impl Press {
    /// The press once the finger was down for `held` and `frames` frames and went `travel` at
    /// most from where it landed, `slop` being the travel of a tap. A drag stays a drag, and a
    /// long press a long press.
    pub fn advance(self, held: Duration, frames: u32, travel: f32, slop: f32) -> Self {
        match self {
            Self::Pending if travel > slop => Self::Dragged,
            Self::Pending if held >= LONG_PRESS && frames >= LONG_PRESS_FRAMES => Self::Long,
            press => press,
        }
    }

    /// Whether the finger let go now made a tap.
    pub fn taps(self) -> bool {
        self == Self::Pending
    }
}

/// The movement keys of the joystick pushed by `offset` from its middle, in window pixels (y
/// down), on a ring of `radius`: one of eight directions, the diagonals two keys; none within
/// its dead zone.
pub fn stick_actions(offset: Vec2, radius: f32) -> &'static [GameAction] {
    use GameAction::{MoveBackward, MoveForward, MoveLeft, MoveRight};
    const SECTORS: [&[GameAction]; 8] = [
        &[MoveRight],
        &[MoveForward, MoveRight],
        &[MoveForward],
        &[MoveForward, MoveLeft],
        &[MoveLeft],
        &[MoveBackward, MoveLeft],
        &[MoveBackward],
        &[MoveBackward, MoveRight],
    ];
    if offset.length() <= radius * DEAD_ZONE {
        return &[];
    }
    // counter-clockwise from the right, up being the forward
    let angle = (-offset.y).atan2(offset.x);
    let sector = (angle / FRAC_PI_4).round().rem_euclid(8.0) as usize;
    SECTORS[sector % 8]
}

/// How far the joystick pushed by `offset`, in window pixels (y down), on its ring of `radius`
/// leads the player, right and forward: slowly just out of its dead zone, whole at the ring.
pub fn stick_lead(offset: Vec2, radius: f32) -> Option<Stick> {
    let pushed = offset.length() / radius.max(1.0);
    if pushed <= DEAD_ZONE {
        return None;
    }
    let lead = ((pushed - DEAD_ZONE) / (1.0 - DEAD_ZONE)).min(1.0);
    let way = offset.normalize_or_zero();
    Some(Stick::new(Vec2::new(way.x, -way.y) * lead))
}

/// Whether the joystick pushed by `offset` on its ring of `radius` sprints, `was` telling whether
/// it did: past the ring, until the thumb comes back within it.
pub fn stick_sprints(offset: Vec2, radius: f32, was: bool) -> bool {
    offset.length() > radius * if was { SPRINT_UNTIL } else { SPRINT_FROM }
}

/// The middle of the joystick once the thumb is at `thumb`: pulled along by a thumb far past its
/// ring of `radius`.
pub fn stick_centre(centre: Vec2, thumb: Vec2, radius: f32) -> Vec2 {
    let offset = thumb - centre;
    thumb - offset.clamp_length_max(radius * PULL)
}

/// How much faster a finger that goes `distance` units in `seconds` turns the view than a slow
/// one: a flick turns around, a slow drag aims.
pub fn look_boost(distance: f32, seconds: f32) -> f32 {
    /// The share the boost adds at most, and the speed it is whole at, in units a second.
    const BOOST: f32 = 0.6;
    const FLICK: f32 = 400.0;
    if seconds <= 0.0 {
        return 1.0;
    }
    1.0 + BOOST * (distance / seconds / FLICK).min(1.0)
}

/// The part of a drag that turns the view: none within `slop` of where the finger landed, so that
/// a tap aims where the crosshair was, then what goes past it, without a jump. `before` and `now`
/// are where the finger was and is, from where it landed, `out` whether it left the slop already.
pub fn look_of_drag(before: Vec2, now: Vec2, slop: f32, out: bool) -> Vec2 {
    if out {
        now - before
    } else {
        now - now.clamp_length_max(slop)
    }
}

/// Whether `item` in the main hand is used by holding the right button down: a food eaten, what is
/// drawn and let go (a bow, a crossbow, a throwing axe, a splash potion), a staff charged, a
/// shield raised. A shield in the off hand, or the guard of a weapon, is the Use button's: a long
/// press with an axe still fells a tree.
pub fn used_by_holding(item: Option<ItemId>) -> bool {
    item.is_some_and(|item| {
        item.food_value().is_some()
            || full_draw_ms(item).is_some()
            || is_staff(item)
            || item == ItemId::Shield
    })
}

/// The button a tap on the world clicks: the left one, a blow, at a creature, at a player, with
/// the photo camera raised, which it shoots, and while watching a round, whose next player it
/// follows; else the right one, which uses the item, places the block, or does with the creature
/// what it is for (it trades, it is ridden, fed...).
pub fn tap_button(situation: &Situation) -> MouseButton {
    let strikes = matches!(situation.target, Some(Target::Player | Target::Creature));
    if strikes || situation.viewfinder || situation.watching {
        MouseButton::Left
    } else {
        MouseButton::Right
    }
}

/// The button a long press on the world holds: the right one for an item used by holding it, and
/// with the photo camera raised, which it lowers; else the left one, which breaks the block aimed
/// at or strikes again and again.
pub fn long_press_button(situation: &Situation) -> MouseButton {
    if used_by_holding(situation.main) || situation.viewfinder {
        MouseButton::Right
    } else {
        MouseButton::Left
    }
}

/// Whether a finger points at the blocks with `item` in hand, in the Finger scheme: a tool, a
/// block, an empty hand. The weapons and what is thrown or shot keep the crosshair.
pub fn points(item: Option<ItemId>) -> bool {
    let class = WeaponClass::of(item);
    let weapon = class.melee() && class != WeaponClass::Axe;
    !weapon
        && item.is_none_or(|item| {
            full_draw_ms(item).is_none()
                && !is_staff(item)
                && !matches!(
                    item,
                    ItemId::Camera
                        | ItemId::PortalGun
                        | ItemId::FishingRod
                        | ItemId::RiftPearl
                        | ItemId::Shield
                )
        })
}

/// Where a finger at `at` on a window of `size` points, both in its logical pixels, in the frame
/// of a camera of vertical field of view `fov`, in radians.
pub fn pointed(at: Vec2, size: Vec2, fov: f32) -> Vec3 {
    let up = (fov / 2.0).tan();
    let from_middle = at - size / 2.0;
    let per_pixel = up / (size.y / 2.0).max(1.0);
    Vec3::new(from_middle.x * per_pixel, -from_middle.y * per_pixel, -1.0).normalize()
}

/// What an action button does now: the key of its name in the language files, and its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verb {
    pub label: &'static str,
    pub icon: TouchIcon,
}

const fn verb(label: &'static str, icon: TouchIcon) -> Verb {
    Verb { label, icon }
}

/// What the button that holds the left button does now.
pub fn strike_verb(situation: &Situation) -> Verb {
    let Situation { main, target, .. } = *situation;
    if situation.viewfinder {
        return verb("touch.shoot", TouchIcon::Camera);
    }
    if main == Some(ItemId::PortalGun) {
        return verb("touch.portal_first", TouchIcon::Aim);
    }
    if main.is_some_and(is_staff) {
        return verb("touch.sparks", TouchIcon::Spark);
    }
    let class = WeaponClass::of(main);
    let weapon = class.melee() && class != WeaponClass::Axe;
    if weapon || matches!(target, Some(Target::Player | Target::Creature)) {
        verb("touch.strike", TouchIcon::Sword)
    } else {
        verb("touch.break", TouchIcon::Pickaxe)
    }
}

/// What the button that holds the right button does now.
pub fn use_verb(situation: &Situation) -> Verb {
    let Situation {
        main, off, target, ..
    } = *situation;
    if situation.viewfinder {
        return verb("touch.lower", TouchIcon::Camera);
    }
    if let Some(Target::Friendly(kind)) = target {
        return if kind.is_villager() {
            verb("touch.trade", TouchIcon::Talk)
        } else if main.is_some_and(|item| kind.eats(item)) {
            verb("touch.feed", TouchIcon::Food)
        } else if kind.is_mount() {
            verb("touch.ride", TouchIcon::Saddle)
        } else {
            verb("touch.use", TouchIcon::Hand)
        };
    }
    let class = WeaponClass::of(main);
    let shield = main == Some(ItemId::Shield)
        || (class.melee() || main.is_none()) && off == Some(ItemId::Shield);
    let Some(item) = main else {
        return if shield {
            verb("touch.guard", TouchIcon::Shield)
        } else {
            verb("touch.use", TouchIcon::Hand)
        };
    };
    if item.food_value().is_some() {
        verb("touch.eat", TouchIcon::Food)
    } else if full_draw_ms(item).is_some() {
        verb("touch.draw", TouchIcon::Bow)
    } else if is_staff(item) {
        verb("touch.cast", TouchIcon::Spark)
    } else if shield || situation.crossed && class.guards() {
        verb("touch.guard", TouchIcon::Shield)
    } else if item == ItemId::Camera {
        verb("touch.raise", TouchIcon::Camera)
    } else if item == ItemId::PortalGun {
        verb("touch.portal_second", TouchIcon::Aim)
    } else if matches!(item.get_default_type(), ItemType::Block(_)) {
        verb("touch.place", TouchIcon::Block)
    } else {
        verb("touch.use", TouchIcon::Hand)
    }
}

/// Whether Use is the main of the two action buttons with what is held: what is used by holding.
pub fn use_comes_first(situation: &Situation) -> bool {
    used_by_holding(situation.main) && !situation.viewfinder
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::MobKind;

    const SLOP_PX: f32 = 16.0;
    const RADIUS: f32 = 80.0;

    fn after(press: Press, ms: u64, frames: u32, travel: f32) -> Press {
        press.advance(Duration::from_millis(ms), frames, travel, SLOP_PX)
    }

    #[test]
    fn the_stick_leads_faster_the_further_it_is_pushed_up_to_its_ring() {
        let lead = |pushed: f32| {
            stick_lead(Vec2::new(0.0, -pushed * RADIUS), RADIUS).map(|lead| lead.pushed())
        };
        assert_eq!(lead(DEAD_ZONE / 2.0), None);
        let speeds = [0.3, 0.6, 1.0, 1.5].map(|pushed| lead(pushed).unwrap());
        assert!(speeds.iter().all(|lead| lead.x == 0.0 && lead.y > 0.0));
        assert!(speeds[0].y < speeds[1].y && speeds[1].y < speeds[2].y);
        assert_eq!(speeds[2], Vec2::Y, "whole at the ring");
        assert_eq!(speeds[3], Vec2::Y, "and no more past it");
    }

    #[test]
    fn a_finger_points_ahead_in_the_middle_and_at_the_edge_of_the_view_at_the_edge() {
        let size = Vec2::new(1280.0, 720.0);
        let fov = 1.2_f32;
        assert!(pointed(size / 2.0, size, fov).abs_diff_eq(Vec3::NEG_Z, 1e-6));
        let top = pointed(Vec2::new(size.x / 2.0, 0.0), size, fov);
        assert!(top.y > 0.0);
        assert!((top.angle_between(Vec3::NEG_Z) - fov / 2.0).abs() < 1e-3);
        assert!(pointed(size, size, fov).x > 0.0);
    }

    #[test]
    fn a_short_still_press_taps_and_a_long_one_holds() {
        let short = LONG_PRESS / 2;
        let quick = after(Press::Pending, short.as_millis() as u64, 10, 0.0);
        assert!(quick.taps());
        let held = after(quick, LONG_PRESS.as_millis() as u64, 30, SLOP_PX / 2.0);
        assert_eq!(held, Press::Long);
        assert!(!held.taps());
    }

    #[test]
    fn a_press_that_moves_is_a_drag_and_never_turns_long() {
        let dragged = after(Press::Pending, 10, 1, SLOP_PX * 2.0);
        assert_eq!(dragged, Press::Dragged);
        let later = after(dragged, LONG_PRESS.as_millis() as u64 * 4, 100, 0.0);
        assert_eq!(later, Press::Dragged);
        assert!(!later.taps());
    }

    #[test]
    fn a_long_press_stays_held_when_the_finger_moves_after() {
        let long = after(Press::Pending, LONG_PRESS.as_millis() as u64, 30, 0.0);
        assert_eq!(after(long, 2000, 200, SLOP_PX * 10.0), Press::Long);
    }

    /// A loaded machine may draw the frame after the finger landed seconds later: a tap stays
    /// a tap.
    #[test]
    fn a_hitch_between_two_frames_is_no_long_press() {
        let hitched = after(Press::Pending, 5000, LONG_PRESS_FRAMES - 1, 0.0);
        assert!(hitched.taps());
    }

    #[test]
    fn the_joystick_rests_within_its_dead_zone() {
        assert!(stick_actions(Vec2::ZERO, RADIUS).is_empty());
        assert!(stick_actions(Vec2::new(RADIUS / 10.0, 0.0), RADIUS).is_empty());
    }

    #[test]
    fn the_joystick_walks_the_way_it_is_pushed() {
        use GameAction::*;
        let push = |x: f32, y: f32| stick_actions(Vec2::new(x, y) * RADIUS, RADIUS);
        // up the screen is forward
        assert_eq!(push(0.0, -1.0), [MoveForward]);
        assert_eq!(push(0.0, 1.0), [MoveBackward]);
        assert_eq!(push(-1.0, 0.0), [MoveLeft]);
        assert_eq!(push(1.0, 0.0), [MoveRight]);
        let diagonal = push(0.7, -0.7);
        assert!(diagonal.contains(&MoveForward) && diagonal.contains(&MoveRight));
        // a little off the axis still walks straight
        assert_eq!(push(0.15, -1.0), [MoveForward]);
    }

    #[test]
    fn the_joystick_never_walks_two_opposite_ways() {
        use GameAction::*;
        for step in 0..360 {
            let angle = (step as f32).to_radians();
            let actions = stick_actions(Vec2::from_angle(angle) * RADIUS, RADIUS);
            assert!(!actions.is_empty(), "{step}°");
            for (a, b) in [(MoveForward, MoveBackward), (MoveLeft, MoveRight)] {
                assert!(!(actions.contains(&a) && actions.contains(&b)), "{step}°");
            }
        }
    }

    #[test]
    fn the_joystick_sprints_past_its_ring_until_the_thumb_is_back_within() {
        let push = |share: f32| Vec2::new(0.0, -RADIUS * share);
        assert!(!stick_sprints(push(0.9), RADIUS, false));
        assert!(stick_sprints(push(1.2), RADIUS, false));
        // on the rim, it goes on as it was
        assert!(stick_sprints(push(1.0), RADIUS, true));
        assert!(!stick_sprints(push(1.0), RADIUS, false));
        assert!(!stick_sprints(push(0.8), RADIUS, true));
    }

    #[test]
    fn the_middle_of_the_joystick_follows_a_thumb_gone_far_only() {
        let centre = Vec2::new(200.0, 400.0);
        let near = centre + Vec2::X * RADIUS * 1.2;
        assert_eq!(stick_centre(centre, near, RADIUS), centre);
        let far = centre + Vec2::X * RADIUS * 4.0;
        let pulled = stick_centre(centre, far, RADIUS);
        assert!(pulled.x > centre.x && pulled.y == centre.y);
        assert!(
            stick_sprints(far - pulled, RADIUS, false),
            "it still sprints"
        );
    }

    #[test]
    fn a_tap_never_turns_the_view_and_a_drag_starts_without_a_jump() {
        let still = look_of_drag(Vec2::ZERO, Vec2::X * SLOP_PX * 0.9, SLOP_PX, false);
        assert_eq!(still, Vec2::ZERO);
        let out = look_of_drag(Vec2::ZERO, Vec2::X * SLOP_PX * 1.1, SLOP_PX, false);
        assert!(out.x > 0.0 && out.x < SLOP_PX * 0.2, "{out}");
        let on = look_of_drag(Vec2::X * 30.0, Vec2::X * 40.0, SLOP_PX, true);
        assert_eq!(on, Vec2::X * 10.0);
    }

    #[test]
    fn a_flick_turns_further_than_the_same_way_dragged_slowly() {
        assert!(look_boost(20.0, 0.02) > look_boost(20.0, 1.0));
        assert!(look_boost(20.0, 1.0) >= 1.0);
        assert_eq!(look_boost(20.0, 0.0), 1.0);
    }

    fn holding(main: ItemId) -> Situation {
        Situation {
            main: Some(main),
            ..default()
        }
    }

    #[test]
    fn a_tap_strikes_a_creature_but_trades_with_a_villager_and_rides_a_horse() {
        let at = |target| {
            tap_button(&Situation {
                target: Some(target),
                ..default()
            })
        };
        assert_eq!(at(Target::Creature), MouseButton::Left);
        assert_eq!(at(Target::Player), MouseButton::Left);
        for kind in [MobKind::Farmer, MobKind::Horse, MobKind::Boat] {
            assert_eq!(at(Target::Friendly(kind)), MouseButton::Right, "{kind:?}");
        }
        assert_eq!(tap_button(&Situation::default()), MouseButton::Right);
    }

    #[test]
    fn a_tap_shoots_the_raised_camera_and_goes_to_the_next_player_watched() {
        let raised = Situation {
            viewfinder: true,
            ..default()
        };
        let watching = Situation {
            watching: true,
            ..default()
        };
        assert_eq!(tap_button(&raised), MouseButton::Left);
        assert_eq!(tap_button(&watching), MouseButton::Left);
        assert_eq!(long_press_button(&raised), MouseButton::Right);
    }

    #[test]
    fn every_food_is_used_by_holding_and_no_block_is() {
        let foods: Vec<ItemId> = ItemId::all()
            .filter(|item| item.food_value().is_some())
            .collect();
        assert!(!foods.is_empty());
        for food in foods {
            assert!(used_by_holding(Some(food)), "{food:?}");
            assert!(use_comes_first(&holding(food)), "{food:?}");
        }
        assert!(!used_by_holding(Some(ItemId::Dirt)));
        assert!(!used_by_holding(None));
    }

    /// A long press with an axe once raised the shield of the off hand: no tree was felled.
    #[test]
    fn a_long_press_with_any_tool_breaks_whatever_the_off_hand_holds() {
        for tool in ItemId::all().filter(|item| item.tool().is_some()) {
            let situation = Situation {
                off: Some(ItemId::Shield),
                ..holding(tool)
            };
            assert_eq!(long_press_button(&situation), MouseButton::Left, "{tool:?}");
        }
    }

    #[test]
    fn every_weapon_that_guards_says_so_on_its_button() {
        for weapon in ItemId::all().filter(|&item| WeaponClass::of(Some(item)).guards()) {
            let mut situation = holding(weapon);
            situation.crossed = true;
            assert_eq!(use_verb(&situation).icon, TouchIcon::Shield, "{weapon:?}");
            situation.crossed = false;
            situation.off = Some(ItemId::Shield);
            assert_eq!(use_verb(&situation).icon, TouchIcon::Shield, "{weapon:?}");
        }
    }
}
