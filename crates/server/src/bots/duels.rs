//! The hand of a bot in a duel, measured by the simulation of the players itself: how many of its
//! blows land on a player who stands still and on one who strafes, at the real-time ticks and
//! with the boxes of the past, as on a server.
//! `cargo test -p server --lib bots::duels -- --ignored --nocapture` prints the table.

use super::*;
use crate::mob::rewind::record_boxes_system;
use crate::world::simulation::{handle_player_inputs_system, tick_damage_timers_system};
use shared::players::game_mode::{GameMode, MAX_HEALTH};
use shared::world::{BlockId, ItemId, ItemStack, WorldSeed};

const PREY: PlayerId = 5;

/// How the prey moves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Prey {
    /// It stands still.
    Still,
    /// It runs around the bot, always the same way, at the walk.
    Circles,
    /// It strafes at the walk, turning back at uneven moments, as a player who dodges.
    Strafes,
    /// It fights as an average player moves: near and far, aside, still for a moment, each for
    /// an uneven while.
    Weaves,
}

/// What a bot did in a duel.
#[derive(Clone, Copy, Debug, Default)]
struct Score {
    blows: u32,
    hits: u32,
    seconds: f32,
}

impl Score {
    fn accuracy(self) -> f32 {
        self.hits as f32 / self.blows.max(1) as f32
    }

    fn hits_a_second(self) -> f32 {
        self.hits as f32 / self.seconds
    }
}

/// `seconds` of a duel of the bot number `seed` of `style`, a sword in hand, against `prey`, who
/// keeps 2.2 blocks away and never dies.
fn duel(style: BotStyle, prey: Prey, seed: u64, seconds: u64) -> Score {
    let mut map = ServerWorldMap {
        chunks: ChunkMap::with_loaded_region(IVec3::splat(-64), IVec3::splat(63)),
        ..Default::default()
    };
    map.chunks.fill_box(
        IVec3::new(-60, 0, -60),
        IVec3::new(59, 0, 59),
        BlockId::Stone,
    );
    map.game_mode = GameMode::Survival;
    map.duels.pvp = true;
    // the bots of a server have each their id, which seeds their hand
    map.bots.next = seed;
    let bot = spawn(&mut map, "Ann", Vec3::new(0.5, 1.0, 0.5)).unwrap();
    map.bots.set_style(bot, style);
    let sword = ItemStack {
        item_id: ItemId::StoneSword,
        item_type: ItemId::StoneSword.get_default_type(),
        nb: 1,
    };
    map.players
        .get_mut(&bot)
        .unwrap()
        .inventory
        .inner
        .insert(0, sword);
    let height = 1.0 + PLAYER_HEIGHT / 2.0;
    let mut player = Player::new(
        PREY,
        "prey".into(),
        Vec3::new(0.5, height, 2.7),
        Transform::default(),
    );
    player.game_mode = GameMode::Survival;
    let still = player.clone();
    map.players.insert(PREY, player);
    map.bots.order(
        bot,
        BotOrders {
            attack: Some(PREY),
            sprint: true,
            ..Default::default()
        },
    );
    let mut app = App::new();
    app.insert_resource(map)
        .insert_resource(WorldSeed(1))
        .insert_resource(ServerTime(0))
        .init_resource::<RealtimeTick>()
        .add_message::<PlayerInputsEvent>()
        .add_systems(
            Update,
            (
                tick_damage_timers_system.run_if(|tick: Res<RealtimeTick>| tick.is_world_tick()),
                bots_system,
                handle_player_inputs_system,
                record_boxes_system,
            )
                .chain(),
        );

    let mut dice = hand::Dice::seeded(seed ^ 0xD0D6E);
    let dt = 1.0 / REALTIME_TICKS_PER_SECOND as f32;
    let walk = shared::players::constants::SPEED;
    let (mut way, mut turn_in) = (1.0, 0.0);
    // of a prey that weaves: aside, and away from the bot
    let mut weave = Vec2::X;
    let mut score = Score {
        seconds: seconds as f32,
        ..Default::default()
    };
    // it comes to grips first
    let warm_up = 2 * REALTIME_TICKS_PER_SECOND;
    for tick in 0..warm_up + seconds * REALTIME_TICKS_PER_SECOND {
        app.world_mut().resource_mut::<RealtimeTick>().0 = tick;
        app.world_mut().resource_mut::<ServerTime>().0 = tick / shared::WORLD_TICK_RATIO;
        let before = map_of(&mut app).players[&bot].fencing.blows;
        app.update();
        let mut map = map_of(&mut app);
        let at = map.players[&bot].position;
        let blows = map.players[&bot].fencing.blows.wrapping_sub(before);
        let hit = map.players[&PREY].health < MAX_HEALTH;
        if tick >= warm_up {
            score.blows += u32::from(blows);
            score.hits += u32::from(hit);
        }
        // the prey is moved by hand, untouched by the blows
        let from = map.players[&PREY].position;
        let away = (from - at).with_y(0.0).normalize_or(Vec3::Z);
        let aside = Vec3::new(away.z, 0.0, -away.x);
        turn_in -= dt;
        if turn_in <= 0.0 && prey == Prey::Strafes {
            way = -way;
            turn_in = dice.between(0.25, 0.8);
        }
        if turn_in <= 0.0 && prey == Prey::Weaves {
            weave = match dice.between(0.0, 5.0) as u32 {
                0 => Vec2::ZERO,
                1 => Vec2::Y,
                2 => Vec2::NEG_Y,
                3 => Vec2::X,
                _ => Vec2::NEG_X,
            };
            turn_in = dice.between(0.25, 0.8);
        }
        // the blows do not move it: from where it stood
        let stood = map.players[&PREY].camera_transform.translation;
        let mut to = if tick == 0 { from } else { stood };
        if prey == Prey::Weaves {
            // between a step from the bot and the end of its reach
            let far = (to - at).with_y(0.0).length();
            let gap = match far {
                far if far < 1.4 => weave.y.max(0.3),
                far if far > 2.8 => weave.y.min(-0.3),
                _ => weave.y,
            };
            to += (aside * weave.x + away * gap).clamp_length_max(1.0) * walk * dt;
        } else if prey != Prey::Still {
            let far = (to - at).with_y(0.0).length();
            let keep = away * (2.2 - far).clamp(-1.0, 1.0);
            to += (aside * way + keep).normalize_or_zero() * walk * dt;
            to = to.clamp(Vec3::splat(-55.0), Vec3::splat(55.0));
        }
        to.y = height;
        let mut fresh = still.clone();
        fresh.position = to;
        fresh.camera_transform.translation = to;
        map.players.insert(PREY, fresh);
    }
    score
}

fn map_of(app: &mut App) -> Mut<'_, ServerWorldMap> {
    app.world_mut().resource_mut::<ServerWorldMap>()
}

/// The duels of several bots of `style`, added up, a few at once.
fn duels(style: BotStyle, prey: Prey, seconds: u64) -> Score {
    let mut all = Score::default();
    std::thread::scope(|scope| {
        let running: Vec<_> = (0..6)
            .map(|seed| scope.spawn(move || duel(style, prey, seed * 7 + 1, seconds)))
            .collect();
        for score in running.into_iter().map(|one| one.join().unwrap()) {
            all.blows += score.blows;
            all.hits += score.hits;
            all.seconds += score.seconds;
        }
    });
    all
}

/// The hands of the three difficulties of the kit, the easiest first.
fn hands() -> [BotStyle; 3] {
    [0.2, 0.5, 0.8].map(BotStyle::of_skill)
}

#[test]
fn a_player_who_moves_is_missed_more_than_one_who_stands_still() {
    for style in hands() {
        let still = duels(style, Prey::Still, 15).accuracy();
        for prey in [Prey::Circles, Prey::Strafes, Prey::Weaves] {
            let moving = duels(style, prey, 15).accuracy();
            assert!(moving < still, "{prey:?}: {moving} against {still}");
        }
    }
}

#[test]
fn turning_back_dodges_more_blows_than_running_the_same_way() {
    // the easiest hand misses a runner about as much either way
    for style in hands().into_iter().skip(1) {
        let runs = duels(style, Prey::Circles, 20).accuracy();
        let turns = duels(style, Prey::Strafes, 20).accuracy();
        assert!(turns < runs, "{turns} against {runs}");
    }
}

#[test]
fn a_better_hand_lands_more_blows_and_none_as_many_as_a_steady_one() {
    let scores = hands().map(|style| duels(style, Prey::Weaves, 25));
    for pair in scores.windows(2) {
        assert!(pair[0].accuracy() < pair[1].accuracy(), "{scores:?}");
        assert!(
            pair[0].hits_a_second() < pair[1].hits_a_second(),
            "{scores:?}"
        );
    }
    for style in hands() {
        let person = duels(style, Prey::Still, 15);
        let steady = duels(style.steady(), Prey::Still, 15);
        assert!(person.hits_a_second() < steady.hits_a_second());
    }
}

/// Prints the share of the blows that land, for each hand; `HANDS="skill,track,error,click,falter;..."`
/// tries others.
#[test]
#[ignore = "a measure, to print"]
fn the_table_of_the_hands() {
    let line = |name: &str, style: BotStyle| {
        print!("{name:<28}");
        for prey in [Prey::Still, Prey::Circles, Prey::Strafes, Prey::Weaves] {
            let score = duels(style, prey, 40);
            let landed = 100.0 * score.accuracy();
            print!(
                "  {prey:?} {:>4} {landed:>5.1}% {:.2}/s",
                score.blows,
                score.hits_a_second()
            );
        }
        println!();
    };
    if let Ok(hands) = std::env::var("HANDS") {
        for hand in hands.split(';') {
            let tuned: Vec<f32> = hand.split(',').map(|n| n.trim().parse().unwrap()).collect();
            let [skill, track_ms, track_error_ms, click_ms, falter] = tuned[..] else {
                panic!("five numbers: {hand}");
            };
            line(
                hand,
                BotStyle {
                    track_ms,
                    track_error_ms,
                    click_ms,
                    falter,
                    ..BotStyle::of_skill(skill)
                },
            );
        }
        return;
    }
    for skill in [0.2, 0.5, 0.8] {
        line(
            &format!("{skill} steady"),
            BotStyle::of_skill(skill).steady(),
        );
        line(&format!("{skill}"), BotStyle::of_skill(skill));
    }
}
