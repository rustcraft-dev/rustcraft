//! Bevy's cleanups that make a query anew in every frame, put in place by systems that keep
//! theirs.
//!
//! `cleanup_finished_audio::<T>` (bevy_audio, one per kind of sound: `AudioSource`, `Pitch` and
//! our `MixBus`) and `clear_screenshots` (bevy_render) queue a command that makes a new
//! `QueryState` when it is applied (`despawn_all_where`, `despawn_all`). Their queries ask for no
//! component (an `AnyOf` and filters), so that a new state looks at every archetype of the world:
//! with the thousands of the HUD's nodes and the world's entities, 0.21 ms of the main thread in
//! every frame of the owner's flight (0.106, 0.026, 0.026 and 0.056 ms), for no sound or
//! screenshot to clean up. The systems here keep their queries, which look at the archetypes made
//! since the frame before; Bevy's are kept in their schedules, never run.

use bevy::audio::{AudioPlayer, AudioSink, Decodable, PlaybackMode, SpatialAudioSink};
use bevy::ecs::message::message_update_system;
use bevy::ecs::schedule::{ConditionWithAccess, ScheduleLabel};
use bevy::prelude::*;
use bevy::render::view::screenshot::Captured;
use bevy::transform::TransformSystems;

/// Keeps the system of `schedule` named `name` from running, with a condition that is never
/// met. Returns whether it was there.
///
/// A schedule built (`Schedule::initialize`, which `remove_systems_in_set` calls) holds its
/// systems and their conditions out of its graph until it is built again, which puts back the
/// conditions it held: a condition is added here only to a system not yet built, and a system
/// already built is a panic, for the replacement to be moved before what built it.
fn never_run(app: &mut App, schedule: impl ScheduleLabel, name: &str) -> bool {
    let Some(schedule) = app.get_schedule_mut(schedule) else {
        return false;
    };
    let built = schedule
        .systems()
        .is_ok_and(|mut systems| systems.any(|(_, system)| system.name().to_string() == name));
    assert!(
        !built,
        "{name} was built into its schedule before it could be kept from running"
    );
    let systems = &mut schedule.graph_mut().systems;
    let keys: Vec<_> = systems
        .iter()
        .filter(|(_, system, _)| system.name().to_string() == name)
        .map(|(key, ..)| key)
        .collect();
    for &key in &keys {
        // (the schedule initializes the condition with the system, when it first runs)
        if let Some(conditions) = systems.get_conditions_mut(key) {
            conditions.push(ConditionWithAccess::new(Box::new(IntoSystem::into_system(
                || false,
            ))));
        }
    }
    !keys.is_empty()
}

/// What `cleanup_finished_audio::<T>` does: an entity playing a sound of `T` whose sink is empty
/// is despawned if it was to be (`PlaybackMode::Despawn`), or loses its sound
/// (`PlaybackMode::Remove`). Bevy tells them by markers it inserts with the sink, after the
/// mode; those markers are its own, so the mode is read here, which no system of ours changes
/// once a sound plays.
#[allow(clippy::type_complexity)]
fn cleanup_finished<T: Decodable + Asset>(
    mut commands: Commands,
    playing: Query<
        (
            Entity,
            &PlaybackSettings,
            Option<&AudioSink>,
            Option<&SpatialAudioSink>,
        ),
        (
            With<AudioPlayer<T>>,
            Or<(With<AudioSink>, With<SpatialAudioSink>)>,
        ),
    >,
) {
    for (entity, settings, sink, spatial) in &playing {
        let empty = sink.is_some_and(AudioSinkPlayback::empty)
            || spatial.is_some_and(AudioSinkPlayback::empty);
        if !empty {
            continue;
        }
        match settings.mode {
            PlaybackMode::Despawn => {
                commands.entity(entity).try_despawn();
            }
            PlaybackMode::Remove => {
                if sink.is_some() {
                    commands
                        .entity(entity)
                        .try_remove::<(AudioPlayer<T>, AudioSink, PlaybackSettings)>();
                } else {
                    commands
                        .entity(entity)
                        .try_remove::<(AudioPlayer<T>, SpatialAudioSink, PlaybackSettings)>();
                }
            }
            PlaybackMode::Loop | PlaybackMode::Once => {}
        }
    }
}

/// What `clear_screenshots` does: the screenshots taken are despawned.
fn clear_captured(mut commands: Commands, captured: Query<Entity, With<Captured>>) {
    for entity in &captured {
        commands.entity(entity).try_despawn();
    }
}

/// Puts `cleanup_finished::<T>` in the place of Bevy's `cleanup_finished_audio::<T>`.
fn replace_audio_cleanup<T: Decodable + Asset>(app: &mut App) {
    let name = format!(
        "bevy_audio::audio_output::cleanup_finished_audio<{}>",
        std::any::type_name::<T>()
    );
    if never_run(app, PostUpdate, &name) {
        // as Bevy's, beside the sounds started (`play_queued_audio_system`): a sound without an
        // output to play on has no sink
        app.add_systems(
            PostUpdate,
            cleanup_finished::<T>.after(TransformSystems::Propagate),
        );
    }
}

/// In an app with Bevy's audio and its screenshots, before anything builds their schedules: the
/// cleanups of their sounds and of the screenshots.
pub fn replace_bevys_cleanups(app: &mut App) {
    replace_audio_cleanup::<AudioSource>(app);
    replace_audio_cleanup::<bevy::audio::Pitch>(app);
    if never_run(
        app,
        First,
        "bevy_render::view::window::screenshot::clear_screenshots",
    ) {
        app.add_systems(
            First,
            clear_captured
                .after(message_update_system)
                .before(ApplyDeferred),
        );
    }
}

/// After the mix's plugin: the cleanup of its sounds.
pub fn replace_mix_cleanup(app: &mut App) {
    replace_audio_cleanup::<rc_audio::mix::MixBus>(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::AddAudioSource;

    fn systems(app: &mut App, schedule: impl ScheduleLabel) -> usize {
        let schedule = app.get_schedule_mut(schedule).unwrap();
        schedule.graph().systems.iter().count()
    }

    /// Bevy's cleanup of a kind of sound is found by its name, to be put out of the way: a
    /// rename in a new Bevy would run both, or keep the slow one.
    #[test]
    fn bevys_cleanup_of_the_sounds_is_found_and_ours_put_in_its_place() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .add_audio_source::<AudioSource>();
        let before = systems(&mut app, PostUpdate);
        replace_audio_cleanup::<AudioSource>(&mut app);
        assert_eq!(systems(&mut app, PostUpdate), before + 1);
    }

    /// Bevy's cleanup of the screenshots never runs, and ours despawns a screenshot taken.
    #[test]
    fn a_screenshot_taken_is_despawned_by_ours_in_the_place_of_bevys() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::render::view::screenshot::ScreenshotPlugin,
        ));
        let before = systems(&mut app, First);
        replace_bevys_cleanups(&mut app);
        assert_eq!(systems(&mut app, First), before + 1);
        let screenshot = app.world_mut().spawn(Captured).id();
        let kept = app.world_mut().spawn_empty().id();
        app.update();
        assert!(app.world().get_entity(screenshot).is_err());
        assert!(app.world().get_entity(kept).is_ok());
    }
}
