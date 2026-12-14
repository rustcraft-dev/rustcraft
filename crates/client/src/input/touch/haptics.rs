//! The short vibrations of the touch controls, which stand for the relief a button on a screen
//! has not: asked for by what happens (`Haptics::play`), played once a frame, the strongest one.

use bevy::prelude::*;

use super::ActiveInput;
use crate::player::LocalPlayerHurt;
use crate::ui::settings::InterfaceSettings;
use crate::world::BlockChanged;

/// How strong a vibration is, the weakest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Haptic {
    /// A button pressed, the sprint begun.
    Tick,
    /// A long press known, a block placed or broken.
    Click,
    /// A blow taken.
    Heavy,
}

/// The vibration asked for in this frame.
#[derive(Resource, Default)]
pub struct Haptics(Option<Haptic>);

impl Haptics {
    pub fn play(&mut self, haptic: Haptic) {
        self.0 = self.0.max(Some(haptic));
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Haptics>()
        .add_systems(PostUpdate, (feel_the_world, play_haptics).chain());
}

/// The blocks the player broke or placed, and the blows it took.
fn feel_the_world(
    changes: Option<MessageReader<BlockChanged>>,
    hurt: Option<MessageReader<LocalPlayerHurt>>,
    mut haptics: ResMut<Haptics>,
) {
    if let Some(mut changes) = changes {
        // a crack changes the block too: only one that came or went is felt
        if changes.read().any(|change| {
            change.by_local_player
                && change.before.map(|block| block.id) != change.after.map(|block| block.id)
        }) {
            haptics.play(Haptic::Click);
        }
    }
    if let Some(mut hurt) = hurt {
        if hurt.read().count() > 0 {
            haptics.play(Haptic::Heavy);
        }
    }
}

fn play_haptics(
    mut haptics: ResMut<Haptics>,
    active: Res<ActiveInput>,
    settings: Option<Res<InterfaceSettings>>,
) {
    if haptics.0.is_none() {
        return;
    }
    let haptic = haptics.0.take();
    let wanted = active.is_touch() && settings.is_none_or(|settings| settings.touch.vibration);
    if let Some(haptic) = haptic.filter(|_| wanted) {
        vibrate(haptic);
    }
}

/// The activity plays the effects of the system, which each phone tunes for its motor
/// (`MainActivity.haptic`): no permission is asked for them.
#[cfg(target_os = "android")]
fn vibrate(haptic: Haptic) {
    let kind = match haptic {
        Haptic::Tick => 0,
        Haptic::Click => 1,
        Haptic::Heavy => 2,
    };
    crate::platform::activity::tell("haptic", kind);
}

/// The browsers of phones vibrate by a duration; the others (and iOS) do nothing.
#[cfg(target_arch = "wasm32")]
fn vibrate(haptic: Haptic) {
    let ms = match haptic {
        Haptic::Tick => 6,
        Haptic::Click => 12,
        Haptic::Heavy => 28,
    };
    if let Some(window) = web_sys::window() {
        let _ = window.navigator().vibrate_with_duration(ms);
    }
}

#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
fn vibrate(_: Haptic) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strongest_vibration_of_a_frame_is_the_one_played() {
        let mut haptics = Haptics::default();
        haptics.play(Haptic::Tick);
        haptics.play(Haptic::Heavy);
        haptics.play(Haptic::Click);
        assert_eq!(haptics.0, Some(Haptic::Heavy));
    }
}
