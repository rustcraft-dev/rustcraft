//! The clock of the server as a client estimates it from the arrivals of the snapshots
//! (`ServerClock`), and how far behind it the client draws the others.

use crate::{
    MAX_INTERPOLATION_DELAY_SECS, MIN_INTERPOLATION_DELAY_SECS, REALTIME_TICKS_PER_SECOND,
};

/// How fast the phase of the clock follows the arrivals, per second (the proportional gain of
/// its loop): it settles within a third of a second.
const PHASE_GAIN: f64 = 3.0;
/// How fast its rate follows them, per second squared (the integral gain): critically damped
/// with `PHASE_GAIN`. A server that runs at 58 ticks a second is followed at 58.
const RATE_GAIN: f64 = PHASE_GAIN * PHASE_GAIN / 4.0;
/// The most the phase moves at one update, in ticks: the time drawn never steps back by more,
/// which is less than one frame moves it on up to 600 frames a second. A larger error is slewed
/// over several updates: the time drawn slows by a tenth at most.
const MAX_PHASE_STEP: f64 = 0.1;
/// The most of an error the rate learns from at one update, in ticks: a sudden change of the
/// network's delay is a phase to slew, not a rate.
const MAX_RATE_ERROR: f64 = 2.0;
/// The rates the clock runs at, against the nominal one: a server that lags, or catches up.
const MIN_RATE: f64 = 0.8 * REALTIME_TICKS_PER_SECOND as f64;
const MAX_RATE: f64 = 1.2 * REALTIME_TICKS_PER_SECOND as f64;
/// The gain of the mean deviation of the spacing of the arrivals, the jitter (RFC 3550).
const JITTER_GAIN: f64 = 1.0 / 16.0;
/// How many times the jitter the delay adds to its least.
const JITTER_MARGIN: f64 = 2.5;
/// The jitter that reading the packets once a frame makes by itself, in seconds, which the delay
/// need not cover: the time drawn is read at the same frames, so that a packet seen late by a
/// part of a frame is not late for it. A third of a frame at 60 frames a second.
const JITTER_FLOOR: f64 = 0.0055;
/// How fast the delay grows toward what the jitter asks, and shrinks back, in seconds per
/// second, as the time passes, not by steps at the updates: it widens within a second when the
/// network shakes, and relaxes over several.
const DELAY_RISE: f64 = 0.05;
const DELAY_FALL: f64 = 0.01;
/// The longest gap between two updates the loop integrates over: past it, the error is a phase.
const MAX_UPDATE_GAP: f64 = 0.25;
/// An update this far from the estimate resets it: the server stalled, or restarted.
const CLOCK_RESET_SECS: f64 = 1.0;

/// The lock of the clock onto the arrivals: the tick of the server estimated at the local time
/// `at`, the ticks it runs per second, the jitter of the arrivals, the interpolation delay at
/// `at` and the one it moves toward, and the last update taken.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lock {
    at: f64,
    tick: f64,
    rate: f64,
    jitter: f64,
    delay: f64,
    wanted: f64,
    last_tick: u64,
    last_arrival: f64,
}

impl Lock {
    fn start(now: f64, tick: u64) -> Self {
        Self {
            at: now,
            tick: tick as f64,
            rate: REALTIME_TICKS_PER_SECOND as f64,
            jitter: 0.0,
            delay: MIN_INTERPOLATION_DELAY_SECS,
            wanted: MIN_INTERPOLATION_DELAY_SECS,
            last_tick: tick,
            last_arrival: now,
        }
    }

    /// The tick the server is estimated to have sent last, at the local time `now`.
    fn estimate(&self, now: f64) -> f64 {
        self.tick + self.rate * (now - self.at)
    }

    /// The interpolation delay at the local time `now`, on its way to the one wanted.
    fn delay_at(&self, now: f64) -> f64 {
        let since = (now - self.at).max(0.0);
        if self.wanted > self.delay {
            (self.delay + DELAY_RISE * since).min(self.wanted)
        } else {
            (self.delay - DELAY_FALL * since).max(self.wanted)
        }
    }

    /// The lock once the update of the tick `tick` arrived at the local time `now`: its phase
    /// and its rate pulled toward the arrival, both ways, the jitter of the spacing of the
    /// arrivals measured, and the delay moved toward what it asks.
    fn observed(self, now: f64, tick: u64) -> Self {
        let predicted = self.estimate(now);
        let error = tick as f64 - predicted;
        let delay = self.delay_at(now);
        if (error / self.rate).abs() > CLOCK_RESET_SECS {
            return Self {
                jitter: self.jitter,
                delay,
                wanted: self.wanted,
                ..Self::start(now, tick)
            };
        }
        let gap = (now - self.at).clamp(0.0, MAX_UPDATE_GAP);
        // How much the spacing of the arrivals differs from that of the ticks
        let spacing = (now - self.last_arrival) - (tick - self.last_tick) as f64 / self.rate;
        let jitter =
            self.jitter + (spacing.abs().min(CLOCK_RESET_SECS) - self.jitter) * JITTER_GAIN;
        let step = (PHASE_GAIN * gap * error).clamp(-MAX_PHASE_STEP, MAX_PHASE_STEP);
        let learnt = RATE_GAIN * gap * error.clamp(-MAX_RATE_ERROR, MAX_RATE_ERROR);
        let rate = (self.rate + learnt).clamp(MIN_RATE, MAX_RATE);
        let wanted = (MIN_INTERPOLATION_DELAY_SECS
            + JITTER_MARGIN * (jitter - JITTER_FLOOR).max(0.0))
        .clamp(MIN_INTERPOLATION_DELAY_SECS, MAX_INTERPOLATION_DELAY_SECS);
        Self {
            at: now,
            tick: predicted + step,
            rate,
            jitter,
            delay,
            wanted,
            last_tick: tick,
            last_arrival: now,
        }
    }
}

/// The clock of the server as the arrivals of its snapshots tell it: a loop locked onto them, which
/// follows them both ways, earlier or later than it expects, and the rate the server runs at; and
/// the interpolation delay, which grows with the jitter of the arrivals.
#[derive(Default, Debug)]
pub struct ServerClock {
    lock: Option<Lock>,
    /// The lock before the updates of the frame at the local time `frame`: of several updates
    /// read in one frame, only the newest counts, so that a burst after a stall is one arrival.
    before: Option<Lock>,
    frame: f64,
}

impl ServerClock {
    /// Takes the arrival of an update of the tick `tick` at the local time `now`, in seconds. One
    /// of a tick not newer than the last taken tells nothing more: it is dropped.
    pub fn observe(&mut self, now: f64, tick: u64) {
        let Some(lock) = self.lock else {
            self.lock = Some(Lock::start(now, tick));
            self.before = None;
            self.frame = now;
            return;
        };
        if tick <= lock.last_tick {
            return;
        }
        if now != self.frame {
            self.before = Some(lock);
            self.frame = now;
        }
        self.lock = Some(match self.before {
            Some(before) => before.observed(now, tick),
            None => Lock::start(now, tick),
        });
    }

    /// The time drawn at the local time `now`, in ticks of the server: the interpolation delay
    /// behind the latest tick it is estimated to have sent. None before the first update.
    pub fn render_tick(&self, now: f64) -> Option<f64> {
        let lock = self.lock?;
        Some(lock.estimate(now) - lock.delay_at(now) * lock.rate)
    }

    /// The interpolation delay at the last update taken, in seconds.
    pub fn delay(&self) -> f64 {
        self.lock
            .map_or(MIN_INTERPOLATION_DELAY_SECS, |lock| lock.delay)
    }

    /// The interpolation delay at the local time `now`, in seconds.
    pub fn delay_at(&self, now: f64) -> f64 {
        self.lock
            .map_or(MIN_INTERPOLATION_DELAY_SECS, |lock| lock.delay_at(now))
    }

    /// The ticks the server is estimated to run per second.
    pub fn rate(&self) -> f64 {
        self.lock
            .map_or(REALTIME_TICKS_PER_SECOND as f64, |lock| lock.rate)
    }
}
