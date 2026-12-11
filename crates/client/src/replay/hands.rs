//! The hands of the view model in a replay seen through the eyes of a player: those of the player
//! that kept the tape are where its screen drew them, frame by frame; those of another follow its
//! moves (`player::hand::move_the_hand`), already up with what they hold as its eyes open.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use shared::players::{Held, Player};

use super::tape::DOUBLE;
use super::view::ReplayEyes;
use super::Replays;
use crate::player::hand::{HandMotion, HeldItem, ItemHolder, ViewModel};
use crate::player::off_hand::{OffHandItem, OffHandViewModel};

/// A hand of the view model as a frame drew it: where it was, what it held and where in it, and
/// how far its bow was drawn (`ItemHolder::draw`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HandSeen {
    pub place: Transform,
    pub held: Option<Held>,
    pub grip: Transform,
    pub draw: Option<u8>,
}

impl HandSeen {
    /// Between this frame and the next one `to`, `t` of the way.
    pub fn mix(&self, to: Option<&Self>, t: f32) -> Self {
        let Some(to) = to.filter(|to| to.held == self.held) else {
            return *self;
        };
        let mix = |a: &Transform, b: &Transform| Transform {
            translation: a.translation.lerp(b.translation, t),
            rotation: a.rotation.slerp(b.rotation, t),
            scale: a.scale,
        };
        Self {
            place: mix(&self.place, &to.place),
            grip: mix(&self.grip, &to.grip),
            ..*self
        }
    }
}

type AnyHand = Or<(With<ViewModel>, With<OffHandViewModel>)>;

/// The two hands of the view model as they are drawn now.
#[derive(SystemParam)]
pub struct ViewModelHands<'w, 's> {
    roots: Query<
        'w,
        's,
        (
            &'static HandMotion,
            &'static Transform,
            &'static Visibility,
            &'static Children,
            Has<OffHandViewModel>,
        ),
        AnyHand,
    >,
    holders: Query<'w, 's, (&'static ItemHolder, &'static Transform)>,
}

impl ViewModelHands<'_, '_> {
    /// The right hand, then the left one: none for a hand out of sight.
    pub fn seen(&self) -> [Option<HandSeen>; 2] {
        let mut hands = [None; 2];
        for (motion, place, visibility, children, off) in &self.roots {
            if *visibility == Visibility::Hidden {
                continue;
            }
            let holder = self.holders.iter_many(children).matched().next();
            hands[usize::from(off)] = Some(HandSeen {
                place: *place,
                held: motion.shown.map(|item| Held {
                    item,
                    enchanted: motion.enchanted,
                }),
                grip: holder.map_or(Transform::IDENTITY, |(_, grip)| *grip),
                draw: holder.and_then(|(holder, _)| holder.draw),
            });
        }
        hands
    }
}

/// As the eyes of a player open in a replay, its hands are up, holding what it holds.
pub fn raise_the_hands_of_the_eyes(
    eyes: Res<ReplayEyes>,
    mut last: Local<Option<Entity>>,
    players: Query<(&HeldItem, &OffHandItem)>,
    mut roots: Query<(&mut HandMotion, Has<OffHandViewModel>), AnyHand>,
) {
    if *last == eyes.0 {
        return;
    }
    *last = eyes.0;
    let Some((held, off_hand)) = eyes.0.and_then(|eyes| players.get(eyes).ok()) else {
        return;
    };
    for (mut motion, off) in &mut roots {
        let held = if off { off_hand.0 } else { held.0 };
        *motion = HandMotion {
            shown: held.map(|held| held.item),
            enchanted: held.is_some_and(|held| held.enchanted),
            ..default()
        };
    }
}

/// Through the eyes of the player that kept the tape, its hands are those its screen drew; while
/// it saw itself from behind, they follow its moves, as another's do.
#[allow(clippy::type_complexity)]
pub fn show_the_hands_of_the_tape(
    replays: Res<Replays>,
    eyes: Res<ReplayEyes>,
    players: Query<&Player>,
    mut roots: Query<
        (
            &mut HandMotion,
            &mut Transform,
            &mut Visibility,
            &Children,
            Has<OffHandViewModel>,
        ),
        AnyHand,
    >,
    mut holders: Query<(&mut ItemHolder, &mut Transform), Without<HandMotion>>,
) {
    let own =
        (eyes.0.and_then(|eyes| players.get(eyes).ok())).is_some_and(|player| player.id == DOUBLE);
    let playing = replays.playing.as_ref().filter(|_| own);
    let Some(hands) = playing.and_then(|playing| playing.picture().own?.hands) else {
        return;
    };
    for (mut motion, mut place, mut visibility, children, off) in &mut roots {
        let Some(hand) = hands[usize::from(off)] else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        motion.shown = hand.held.map(|held| held.item);
        motion.enchanted = hand.held.is_some_and(|held| held.enchanted);
        *place = hand.place;
        let mut holders = holders.iter_many_mut(children).matched();
        while let Some((mut holder, mut grip)) = holders.fetch_next() {
            let wanted = (motion.shown, hand.draw, motion.enchanted);
            if (holder.wanted, holder.draw, holder.enchanted) != wanted {
                (holder.wanted, holder.draw, holder.enchanted) = wanted;
            }
            grip.set_if_neq(hand.grip);
        }
    }
}
