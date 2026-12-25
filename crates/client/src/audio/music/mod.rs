//! The music: pieces in `assets/music/`, played one at a time. Each is chosen for the mood of
//! the moment it starts in (`mood`): the title in the menus; in the open world the place and
//! the time (`sense`), with minutes of silence between the pieces, as a game of open worlds
//! plays its music; in the Brasier the Hall, the waiting room and each kind of game, one piece
//! after the other; the fights a boss or a disaster imposes (`MusicMoodOverride`). A piece fades
//! in, plays through, and fades out early when the moment changes in kind, or, but in the world
//! and the menus, in mood. A short piece (`MusicCue`: a round won or lost, a boss down, a place
//! found) cuts in over the rest, once.

use std::ops::Range;

use bevy::audio::Volume;
use bevy::prelude::*;
use rand::{seq::SliceRandom, Rng};

pub mod mood;
pub mod sense;

pub use mood::{Fight, MoodKind, MusicMood};
pub use sense::{MusicCue, MusicSenses};

use super::mix::Bus;
use super::settings::{AudioSettings, Channel};
use super::voices::{Voice, VoiceSink};
use crate::state::GameState;
use crate::ui::credits::Credits;

/// A mood the game imposes on the music, over the one of the time and place: a boss sets its
/// fight's as the fight starts, and back to `None` when it ends.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicMoodOverride(pub Option<MusicMood>);

/// The mood of the moment: the credits when they roll, the title in the menus; in the game the
/// one imposed, else the one of the place (`MusicSenses::mood`).
pub fn mood_of(
    in_game: bool,
    credits: bool,
    imposed: MusicMoodOverride,
    place: MusicMood,
) -> MusicMood {
    if credits {
        return MusicMood::Credits;
    }
    if !in_game {
        return MusicMood::Title;
    }
    imposed.0.unwrap_or(place)
}

/// Seconds a piece cut short falls over.
pub const FADE_OUT: f32 = 4.0;
/// Seconds the piece playing falls over when a short piece cuts in.
pub const CUE_FADE: f32 = 1.0;
/// A piece still playing after this many seconds is taken as over: it may never have loaded.
/// The longest lasts under 4 minutes.
const LONGEST_PIECE: f32 = 300.0;

/// Seconds of silence after a piece in the world: a few minutes.
const WORLD_SILENCE: Range<f32> = 180.0..360.0;
/// Seconds of silence after the title piece, which the menus play again and again.
const MENUS_SILENCE: Range<f32> = 60.0..120.0;
/// Seconds of silence after a piece of the Hall.
const HUB_SILENCE: Range<f32> = 4.0..12.0;
/// Seconds of silence after a piece that keeps a round, a fight or a wait going.
const LOOP_SILENCE: Range<f32> = 1.0..3.0;

/// Seconds of silence before the first piece of a mood of another kind: soon in the menus, in
/// the Brasier and in a fight, at once for a climax, after a while in the world.
fn silence_before(kind: MoodKind, rng: &mut impl Rng) -> f32 {
    match kind {
        MoodKind::Menus => 2.0,
        MoodKind::Hub => 3.0,
        MoodKind::Waiting | MoodKind::Round | MoodKind::Fight => 1.0,
        MoodKind::Climax | MoodKind::Jingle => 0.0,
        MoodKind::World => rng.gen_range(20.0..60.0),
    }
}

fn silence_after(kind: MoodKind, rng: &mut impl Rng) -> f32 {
    match kind {
        MoodKind::Menus => rng.gen_range(MENUS_SILENCE),
        MoodKind::World => rng.gen_range(WORLD_SILENCE),
        MoodKind::Hub => rng.gen_range(HUB_SILENCE),
        MoodKind::Waiting | MoodKind::Round | MoodKind::Fight | MoodKind::Climax => {
            rng.gen_range(LOOP_SILENCE)
        }
        MoodKind::Jingle => 0.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Nothing plays, for `left` seconds more, before a piece of a mood of the kind `kind`.
    Silent { left: f32, kind: MoodKind },
    /// A piece of `mood` plays since `elapsed` seconds; it falls for `fading` seconds more
    /// when cut short, fewer when a short piece waits for its place (`CUE_FADE`).
    Playing {
        mood: MusicMood,
        elapsed: f32,
        fading: Option<f32>,
    },
}

/// What the music should do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicCommand {
    /// Start the piece of this file, in place of the one playing.
    Start(&'static str),
    /// Stop the piece playing.
    Stop,
}

/// When the music plays and what: one piece at a time, the silences between them, the fades,
/// and the short pieces cutting in.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicScheduler {
    phase: Phase,
    last_piece: Option<&'static str>,
    /// A short piece waiting for the one playing to fall.
    cue: Option<MusicMood>,
}

impl Default for MusicScheduler {
    /// The silence before the title piece, as the game opens.
    fn default() -> Self {
        Self {
            phase: Phase::Silent {
                left: 2.0,
                kind: MoodKind::Menus,
            },
            last_piece: None,
            cue: None,
        }
    }
}

impl MusicScheduler {
    /// Lets `seconds` pass while `wanted` is the mood of the moment, `cue` a short piece asked
    /// for now; `finished` says whether the piece playing came to its end. Returns what the
    /// music should do now.
    pub fn update(
        &mut self,
        seconds: f32,
        wanted: MusicMood,
        cue: Option<MusicMood>,
        finished: bool,
        rng: &mut impl Rng,
    ) -> Option<MusicCommand> {
        // A short piece playing is not cut by another
        let in_a_cue =
            matches!(self.phase, Phase::Playing { mood, .. } if mood.kind() == MoodKind::Jingle);
        if let Some(cue) = cue.filter(|_| !in_a_cue) {
            self.cue = Some(cue);
        }
        match self.phase {
            Phase::Silent { left, kind } => {
                if let Some(cue) = self.cue.take() {
                    return Some(self.start(cue, rng));
                }
                let (mut left, kind) = if kind != wanted.kind() {
                    // Another kind of moment: its own wait, not what was left of the last one
                    (silence_before(wanted.kind(), rng), wanted.kind())
                } else {
                    (left, kind)
                };
                left -= seconds;
                if left > 0.0 {
                    self.phase = Phase::Silent { left, kind };
                    return None;
                }
                Some(self.start(wanted, rng))
            }
            Phase::Playing {
                mood,
                elapsed,
                fading,
            } => {
                let elapsed = elapsed + seconds;
                let kind = mood.kind();
                if finished || elapsed > LONGEST_PIECE {
                    if let Some(cue) = self.cue.take() {
                        return Some(self.start(cue, rng));
                    }
                    self.phase = if kind == MoodKind::Jingle {
                        // After a short piece, the wait of the moment's music
                        Phase::Silent {
                            left: silence_before(wanted.kind(), rng),
                            kind: wanted.kind(),
                        }
                    } else {
                        Phase::Silent {
                            left: silence_after(kind, rng),
                            kind,
                        }
                    };
                    return Some(MusicCommand::Stop);
                }
                let fading = match fading {
                    Some(left) => {
                        // A short piece asked for while the piece falls makes it fall faster
                        let pace = match self.cue {
                            Some(_) => FADE_OUT / CUE_FADE,
                            None => 1.0,
                        };
                        let left = left - seconds * pace;
                        if left <= 0.0 {
                            if let Some(cue) = self.cue.take() {
                                return Some(self.start(cue, rng));
                            }
                            self.phase = Phase::Silent {
                                left: silence_before(wanted.kind(), rng),
                                kind: wanted.kind(),
                            };
                            return Some(MusicCommand::Stop);
                        }
                        Some(left)
                    }
                    None if self.cue.is_some() => Some(FADE_OUT),
                    None if kind != MoodKind::Jingle
                        && (kind != wanted.kind()
                            || (kind.follows_the_mood() && mood != wanted)) =>
                    {
                        Some(FADE_OUT)
                    }
                    None => None,
                };
                self.phase = Phase::Playing {
                    mood,
                    elapsed,
                    fading,
                };
                None
            }
        }
    }

    /// Starts a piece of `mood`.
    fn start(&mut self, mood: MusicMood, rng: &mut impl Rng) -> MusicCommand {
        let piece = self.pick(mood, rng);
        self.phase = Phase::Playing {
            mood,
            elapsed: 0.0,
            fading: None,
        };
        MusicCommand::Start(piece)
    }

    /// A piece of `mood`, not the one played last when the mood has others.
    fn pick(&mut self, mood: MusicMood, rng: &mut impl Rng) -> &'static str {
        let pieces = mood.pieces();
        let others: Vec<&'static str> = pieces
            .iter()
            .copied()
            .filter(|piece| Some(*piece) != self.last_piece)
            .collect();
        let choices = if others.is_empty() { pieces } else { &others };
        let piece = *choices.choose(rng).expect("every mood has a piece");
        self.last_piece = Some(piece);
        piece
    }

    /// The share of its volume the piece playing is heard at: rising as it starts, falling as
    /// it is cut short; 0 in the silences.
    pub fn gain(&self) -> f32 {
        match self.phase {
            Phase::Silent { .. } => 0.0,
            Phase::Playing {
                mood,
                elapsed,
                fading,
            } => {
                let rise = (elapsed / mood.kind().fade_in()).min(1.0);
                let fall = fading.map_or(1.0, |left| (left / FADE_OUT).min(1.0));
                rise * fall
            }
        }
    }

    /// Whether a piece plays.
    #[cfg(test)]
    pub fn is_playing(&self) -> bool {
        matches!(self.phase, Phase::Playing { .. })
    }
}

/// The music's scheduler, and the entity of the piece playing.
#[derive(Resource, Default)]
pub struct Music {
    pub scheduler: MusicScheduler,
    piece: Option<Entity>,
}

/// The entity playing a piece of music.
#[derive(Component)]
pub struct MusicPiece;

pub fn music_plugin(app: &mut App) {
    app.init_resource::<Music>()
        .init_resource::<MusicMoodOverride>()
        .init_resource::<MusicSenses>()
        .init_resource::<MusicCue>()
        .init_resource::<sense::Discovered>()
        .add_systems(
            Update,
            (
                sense::sense_place,
                sense::results_cue,
                sense::boss_down_cue,
                sense::discovery_cue,
            )
                .chain()
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(OnExit(GameState::Game), sense::forget_senses)
        .add_systems(Update, play_music.after(sense::discovery_cue));
}

#[allow(clippy::too_many_arguments)]
fn play_music(
    mut commands: Commands,
    time: Res<Time>,
    mut music: ResMut<Music>,
    imposed: Res<MusicMoodOverride>,
    senses: Res<MusicSenses>,
    mut cue: ResMut<MusicCue>,
    state: Res<State<GameState>>,
    credits: Query<(), With<Credits>>,
    settings: Res<AudioSettings>,
    asset_server: Res<AssetServer>,
    mut pieces: Query<Option<&mut VoiceSink>, With<MusicPiece>>,
) {
    let in_game = *state.get() == GameState::Game;
    let wanted = mood_of(in_game, !credits.is_empty(), *imposed, senses.mood());
    // A piece played through despawns
    let finished = music.piece.is_some_and(|piece| !pieces.contains(piece));
    let mut rng = rand::thread_rng();
    let command =
        music
            .scheduler
            .update(time.delta_secs(), wanted, cue.0.take(), finished, &mut rng);
    let volume = music.scheduler.gain() * settings.volume_of(Channel::Music);
    match command {
        Some(MusicCommand::Start(file)) => {
            if let Some(old) = music.piece.take() {
                commands.entity(old).try_despawn();
            }
            let entity = commands
                .spawn((
                    Voice::new(asset_server.load(file), Bus::Music),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
                    MusicPiece,
                ))
                .id();
            music.piece = Some(entity);
        }
        Some(MusicCommand::Stop) => {
            if let Some(old) = music.piece.take() {
                commands.entity(old).try_despawn();
            }
        }
        None => {
            if let Some(Ok(Some(mut sink))) = music.piece.map(|piece| pieces.get_mut(piece)) {
                sink.set_volume(Volume::Linear(volume));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::mood::{Fight, GameMusic, Jingle, Region, Senses};
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    const STEP: f32 = 0.5;
    const PLAINS: MusicMood = MusicMood::Day(Region::Plains);

    #[test]
    fn the_menus_play_the_title_and_the_credits_roll_over_all() {
        let none = MusicMoodOverride::default();
        assert_eq!(mood_of(false, false, none, PLAINS), MusicMood::Title);
        assert_eq!(mood_of(true, false, none, PLAINS), PLAINS);
        let fight = MusicMoodOverride(Some(MusicMood::Fight(Fight::Giants)));
        assert_eq!(mood_of(true, true, fight, PLAINS), MusicMood::Credits);
        assert_eq!(mood_of(false, true, none, PLAINS), MusicMood::Credits);
    }

    #[test]
    fn a_fight_imposes_its_mood_anywhere_in_the_world_but_not_in_the_menus() {
        let fight = MusicMoodOverride(Some(MusicMood::Fight(Fight::Guardians)));
        let deep = mood::place_mood(&Senses {
            depth: Some(shared::world::depths::DepthTier::Depths),
            night: true,
            ..Default::default()
        });
        assert_eq!(mood_of(true, false, fight, deep), fight.0.unwrap());
        assert_eq!(mood_of(false, false, fight, deep), MusicMood::Title);
    }

    /// A scheduler, its chance and its clock, and the times it starts and stops pieces.
    struct Evening {
        rng: StdRng,
        scheduler: MusicScheduler,
        log: Vec<(f32, MusicCommand)>,
        now: f32,
    }

    impl Evening {
        fn new(seed: u64) -> Self {
            Self {
                rng: StdRng::seed_from_u64(seed),
                scheduler: MusicScheduler::default(),
                log: Vec::new(),
                now: 0.0,
            }
        }

        /// What the scheduler does over `seconds` while `wanted` is wanted, each piece lasting
        /// `piece_seconds`: it never starts one while another plays.
        fn run(&mut self, wanted: MusicMood, seconds: f32, piece_seconds: f32) {
            let Self {
                rng,
                scheduler,
                log,
                now,
            } = self;
            let end = *now + seconds;
            let mut playing_since = log
                .iter()
                .rev()
                .find(|(_, command)| matches!(command, MusicCommand::Start(_)))
                .map(|(at, _)| *at);
            while *now < end {
                *now += STEP;
                let finished = scheduler.is_playing()
                    && playing_since.is_some_and(|at| *now - at > piece_seconds);
                if let Some(command) = scheduler.update(STEP, wanted, None, finished, rng) {
                    if let MusicCommand::Start(_) = command {
                        let playing = log
                            .last()
                            .is_some_and(|(_, last)| matches!(last, MusicCommand::Start(_)));
                        assert!(!playing, "two pieces at once at {now}: {log:?}");
                        playing_since = Some(*now);
                    }
                    log.push((*now, command));
                }
            }
        }
    }

    fn starts(log: &[(f32, MusicCommand)]) -> Vec<(f32, &'static str)> {
        log.iter()
            .filter_map(|(at, command)| match command {
                MusicCommand::Start(piece) => Some((*at, *piece)),
                MusicCommand::Stop => None,
            })
            .collect()
    }

    #[test]
    fn pieces_in_the_world_come_one_at_a_time_minutes_apart() {
        let mut evening = Evening::new(1);
        evening.run(PLAINS, 3600.0, 160.0);
        let starts: Vec<f32> = starts(&evening.log).into_iter().map(|(at, _)| at).collect();
        // The first within a minute, then one every 160 s of piece and 3 to 6 minutes of silence
        assert!(starts[0] <= 60.5, "{starts:?}");
        for pair in starts.windows(2) {
            let gap = pair[1] - pair[0];
            assert!(gap >= 160.0 + WORLD_SILENCE.start, "{gap}");
            assert!(gap <= 161.0 + STEP + WORLD_SILENCE.end, "{gap}");
        }
        // Starts and stops alternate: never two pieces at once
        for pair in evening.log.windows(2) {
            assert_ne!(
                matches!(pair[0].1, MusicCommand::Start(_)),
                matches!(pair[1].1, MusicCommand::Start(_)),
                "{:?}",
                evening.log
            );
        }
    }

    #[test]
    fn a_biome_plays_its_own_piece_between_those_of_every_day_never_twice_in_a_row() {
        let mut evening = Evening::new(2);
        let forests = MusicMood::Day(Region::Forests);
        evening.run(forests, 20000.0, 150.0);
        let played: Vec<&str> = starts(&evening.log)
            .into_iter()
            .map(|(_, piece)| piece)
            .collect();
        assert!(played.iter().all(|piece| forests.pieces().contains(piece)));
        for pair in played.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
        let own = forests.pieces()[0];
        let theirs = played.iter().filter(|piece| **piece == own).count();
        assert!(theirs * 3 >= played.len(), "{played:?}");
        assert!(theirs < played.len(), "{played:?}");
    }

    #[test]
    fn a_piece_fades_in_and_the_silences_are_silent() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut scheduler = MusicScheduler::default();
        assert_eq!(scheduler.gain(), 0.0);
        let mut started = None;
        for _ in 0..10 {
            if let Some(command) = scheduler.update(STEP, MusicMood::Title, None, false, &mut rng) {
                started = Some(command);
                break;
            }
        }
        assert_eq!(
            started,
            Some(MusicCommand::Start(MusicMood::Title.pieces()[0]))
        );
        assert_eq!(scheduler.gain(), 0.0);
        let rise = MoodKind::Menus.fade_in();
        scheduler.update(rise / 2.0, MusicMood::Title, None, false, &mut rng);
        assert!((scheduler.gain() - 0.5).abs() < 1e-6);
        scheduler.update(rise, MusicMood::Title, None, false, &mut rng);
        assert_eq!(scheduler.gain(), 1.0);
    }

    #[test]
    fn leaving_the_menus_fades_the_title_out_and_the_world_waits_a_while() {
        let mut evening = Evening::new(4);
        evening.run(MusicMood::Title, 30.0, 150.0);
        assert!(evening.scheduler.is_playing());
        // In the world, the title falls over FADE_OUT seconds, then stops
        assert_eq!(
            evening
                .scheduler
                .update(1.0, PLAINS, None, false, &mut evening.rng),
            None
        );
        assert_eq!(evening.scheduler.gain(), 1.0);
        evening
            .scheduler
            .update(1.0, PLAINS, None, false, &mut evening.rng);
        assert!(evening.scheduler.gain() < 1.0 && evening.scheduler.gain() > 0.0);
        let steps = (FADE_OUT / STEP) as usize + 4;
        let stop = (0..steps)
            .map(|_| {
                evening
                    .scheduler
                    .update(STEP, PLAINS, None, false, &mut evening.rng)
            })
            .position(|command| command == Some(MusicCommand::Stop));
        assert!(stop.is_some(), "never stopped");
        assert_eq!(evening.scheduler.gain(), 0.0);
        // Not a day piece at once: at least 20 s of silence
        for _ in 0..39 {
            assert_eq!(
                evening
                    .scheduler
                    .update(STEP, PLAINS, None, false, &mut evening.rng),
                None
            );
        }
    }

    #[test]
    fn the_world_changing_mood_lets_the_piece_play_through() {
        let mut evening = Evening::new(5);
        evening.run(PLAINS, 70.0, 150.0);
        assert!(evening.scheduler.is_playing());
        for mood in [MusicMood::Night, MusicMood::Caves, MusicMood::Rain] {
            for _ in 0..20 {
                assert_eq!(
                    evening
                        .scheduler
                        .update(STEP, mood, None, false, &mut evening.rng),
                    None
                );
                assert_eq!(evening.scheduler.gain(), 1.0);
            }
        }
    }

    #[test]
    fn a_fight_cuts_the_piece_short_and_its_music_comes_at_once_and_again() {
        let mut evening = Evening::new(6);
        evening.run(PLAINS, 70.0, 150.0);
        assert!(evening.scheduler.is_playing());
        let before = evening.log.len();
        let fight = MusicMood::Fight(Fight::Guardians);
        evening.run(fight, 400.0, 150.0);
        let commands: Vec<MusicCommand> = evening.log[before..].iter().map(|(_, c)| *c).collect();
        assert_eq!(commands[0], MusicCommand::Stop);
        assert_eq!(commands[1], MusicCommand::Start(fight.pieces()[0]));
        // Faded out in 4 s, then a second of silence
        let (stopped, started) = (evening.log[before].0, evening.log[before + 1].0);
        assert!(stopped - 70.0 <= FADE_OUT + STEP, "{stopped}");
        assert!(started - stopped <= 1.0 + STEP, "{started} {stopped}");
        // Played through, it comes back within seconds
        assert_eq!(commands[3], MusicCommand::Start(fight.pieces()[0]));
        assert!(evening.log[before + 3].0 - evening.log[before + 2].0 <= LOOP_SILENCE.end + STEP);
    }

    #[test]
    fn the_ember_mother_s_fury_cuts_her_first_music_short() {
        let mut evening = Evening::new(7);
        let calm = MusicMood::Fight(Fight::EmberMother);
        let fury = MusicMood::Fight(Fight::EmberMotherFury);
        evening.run(calm, 30.0, 150.0);
        let before = evening.log.len();
        evening.run(fury, 10.0, 150.0);
        let commands: Vec<MusicCommand> = evening.log[before..].iter().map(|(_, c)| *c).collect();
        assert_eq!(
            commands,
            [MusicCommand::Stop, MusicCommand::Start(fury.pieces()[0])]
        );
    }

    #[test]
    fn a_round_plays_its_piece_again_and_again_within_seconds() {
        let mut evening = Evening::new(8);
        let round = MusicMood::Game(GameMusic::Race);
        evening.run(round, 600.0, 120.0);
        let starts = starts(&evening.log);
        assert!(starts.len() >= 4, "{starts:?}");
        assert!(starts[0].0 <= 2.0 + STEP, "{starts:?}");
        for pair in starts.windows(2) {
            assert!(pair[1].0 - pair[0].0 <= 120.0 + 2.0 * STEP + LOOP_SILENCE.end);
        }
    }

    #[test]
    fn a_short_piece_cuts_in_once_and_the_moment_s_music_comes_back() {
        let mut evening = Evening::new(9);
        let round = MusicMood::Game(GameMusic::Arena);
        evening.run(round, 20.0, 120.0);
        assert!(evening.scheduler.is_playing());
        let victory = MusicMood::Jingle(Jingle::Victory);
        // The round's piece falls quickly, then the short piece starts in its place
        assert_eq!(
            evening
                .scheduler
                .update(STEP, round, Some(victory), false, &mut evening.rng),
            None
        );
        let mut waited = STEP;
        let started = loop {
            if let Some(command) =
                evening
                    .scheduler
                    .update(STEP, round, None, false, &mut evening.rng)
            {
                break command;
            }
            waited += STEP;
            assert!(waited <= CUE_FADE + STEP, "the short piece waits");
        };
        assert_eq!(started, MusicCommand::Start(victory.pieces()[0]));
        // Heard at once, whatever the moment wants meanwhile; another short piece waits
        assert_eq!(
            evening
                .scheduler
                .update(STEP, PLAINS, None, false, &mut evening.rng),
            None
        );
        assert!(evening.scheduler.gain() > 0.9);
        let defeat = MusicMood::Jingle(Jingle::Defeat);
        assert_eq!(
            evening
                .scheduler
                .update(STEP, PLAINS, Some(defeat), false, &mut evening.rng),
            None
        );
        // Over, it stops, and the moment's music comes back after its own wait
        assert_eq!(
            evening
                .scheduler
                .update(STEP, round, None, true, &mut evening.rng),
            Some(MusicCommand::Stop)
        );
        let back = (0..20)
            .find_map(|_| {
                evening
                    .scheduler
                    .update(STEP, round, None, false, &mut evening.rng)
            })
            .expect("the round's music comes back");
        assert_eq!(back, MusicCommand::Start(round.pieces()[0]));
    }

    #[test]
    fn the_piece_a_short_one_cuts_falls_without_a_jump_even_when_it_already_fell() {
        let victory = Some(MusicMood::Jingle(Jingle::Victory));
        let step = CUE_FADE / 20.0;
        for wanted in [PLAINS, MusicMood::Title] {
            let mut evening = Evening::new(11);
            evening.run(PLAINS, 70.0, 150.0);
            // The title fades the world's piece out already
            evening
                .scheduler
                .update(step, wanted, None, false, &mut evening.rng);
            let (mut cue, mut gain) = (victory, evening.scheduler.gain());
            while evening
                .scheduler
                .update(step, wanted, cue.take(), false, &mut evening.rng)
                .is_none()
            {
                let now = evening.scheduler.gain();
                assert!(gain - now < 0.1, "from {gain} to {now}");
                gain = now;
            }
            assert!(gain < 0.1, "{gain}");
        }
    }

    #[test]
    fn a_piece_that_never_ends_is_taken_as_over() {
        let mut evening = Evening::new(10);
        // The entity of the piece never despawns
        evening.run(MusicMood::Title, LONGEST_PIECE + 60.0, f32::MAX);
        assert!(
            evening
                .log
                .contains(&(evening.log[1].0, MusicCommand::Stop)),
            "{:?}",
            evening.log
        );
        assert!(evening.log[1].0 - evening.log[0].0 <= LONGEST_PIECE + STEP);
    }

    #[test]
    fn every_piece_of_every_mood_is_in_the_data_folder() {
        let data = shared::paths::source_assets();
        for mood in MusicMood::all() {
            assert!(!mood.pieces().is_empty(), "{mood:?} has no piece");
            for piece in mood.pieces() {
                assert!(data.join(piece).is_file(), "{mood:?}: missing {piece}");
            }
        }
    }
}
