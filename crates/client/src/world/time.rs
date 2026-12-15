use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use shared::world::local_time::local_tick;

#[derive(Resource, Serialize, Deserialize, Debug, Clone)]
pub struct ClientTime(pub u64);

/// Whether the time of day stands still on the server (`WorldRules::daylight_cycle` off,
/// `ServerToClientMessage::DayFrozen`): the clock does not move then.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DayStill(pub bool);

/// The ticks the time of day where the camera is lags behind the world clock, its own hour on
/// the round Earth (`shared::world::local_time`): 0 elsewhere. What the clock tells of the day,
/// the colours of the sky, the clouds, the sounds of the night, reads it (`local_clock`).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LocalHour(pub i64);

/// The tick of the world clock whose time of day is that where the camera is, the clock being at
/// `tick`.
pub fn local_clock(tick: u64, local: Option<&LocalHour>) -> u64 {
    local.map_or(tick, |local| local_tick(tick, local.0))
}

pub fn time_update_system(mut time: ResMut<ClientTime>, still: Option<Res<DayStill>>) {
    if still.is_some_and(|still| still.0) {
        return;
    }
    time.0 += 1;
    // NOTE: time should eventually be periodically synced with the server to avoid drift using a NTP-like protocol
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_stands_still_while_the_day_does() {
        let mut app = App::new();
        app.insert_resource(ClientTime(10))
            .add_systems(Update, time_update_system);
        app.update();
        assert_eq!(app.world().resource::<ClientTime>().0, 11);
        app.insert_resource(DayStill(true));
        app.update();
        assert_eq!(app.world().resource::<ClientTime>().0, 11);
        app.insert_resource(DayStill(false));
        app.update();
        assert_eq!(app.world().resource::<ClientTime>().0, 12);
    }
}
