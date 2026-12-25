//! What the games' bots share ([`Game::bot_tick`](crate::Game::bot_tick)): a little memory per
//! bot, kept by the kit ([`BotMind`], [`Ctx::mind`](crate::Ctx::mind)), a noise to vary them,
//! and the orders of the usual moves.
//!
//! A bot has a head and a hand, apart ([`Temper`]): the head decides well or badly, the hand aims
//! and strikes, and misses. The players choose how hard the bots are ([`Difficulty`], an option of
//! the waiting room): how good their hands are, and how many of them go at one person at a time
//! ([`may_engage`], which [`pick_target`] and [`keep_target`] follow).

use rustcraft_habitants::rng::Rng;
use rustcraft_modapi::bots::{standing, Orders};
use rustcraft_modapi::{world, BlockPos, PlayerId, Vec3, AIR};
use serde::{Deserialize, Serialize};

use crate::game::Ctx;

/// What a bot remembers from a tick to the next: where it goes and until when it keeps it, the
/// player it is after, a cell it works on, and a number of the game's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BotMind {
    pub goal: Option<[f32; 3]>,
    /// The tick of the round ([`Ctx::elapsed_ticks`](crate::Ctx::elapsed_ticks)) it thinks
    /// again at.
    pub until: u64,
    pub target: Option<PlayerId>,
    /// The tick of the round it looks at its foes again ([`keep_target`]).
    #[serde(default)]
    pub target_until: u64,
    pub cell: Option<[i32; 3]>,
    pub step: u32,
}

/// How a bot feels and plays now, which the tactics of a game may follow
/// ([`Ctx::temper`](crate::Ctx::temper)): a habitant's comes from its level for the round and its
/// mood (`docs/reference/architecture/habitants.md`); a bot of the kit has the default, an average
/// player at ease.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Temper {
    /// Its head: how well it decides, 0 a beginner, 0.5 an average player, 1 a very good one: its
    /// level for the round times what its mood lets it show. Its plans, its hesitations and its
    /// errors of judgement come from it, never how well it aims.
    pub skill: f32,
    /// Its hand: how well it aims and how steadily it strikes, on the same scale. The server
    /// plays it (`bots.set-style`, set by the kit): a game has nothing to do for it, but may
    /// read it, to keep a clumsy bot from a throw it would miss.
    #[serde(default = "average")]
    pub hand: f32,
    /// How carefully it plays, 0–1: fleeing at low health, keeping off the edges.
    pub caution: f32,
    /// How sure of itself it is, 0–1.
    pub confidence: f32,
    /// How annoyed it is, 0–1: rash, it takes worse decisions.
    pub tilt: f32,
    /// How tired it is, 0–1.
    pub fatigue: f32,
}

/// An average player's hand.
fn average() -> f32 {
    0.5
}

impl Default for Temper {
    fn default() -> Self {
        Self {
            skill: 0.5,
            hand: average(),
            caution: 0.5,
            confidence: 0.5,
            tilt: 0.0,
            fatigue: 0.0,
        }
    }
}

/// How hard the bots of a round are, as the players chose in the waiting room (the option
/// [`DIFFICULTY`](crate::DIFFICULTY); [`Ctx::difficulty`](crate::Ctx::difficulty)). It sets their
/// hands and how many of them go at one person at a time; their heads stay as varied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Difficulty {
    Relaxed,
    #[default]
    Normal,
    Tough,
}

impl Difficulty {
    pub const ALL: [Self; 3] = [Self::Relaxed, Self::Normal, Self::Tough];

    /// The id of its choice of the option.
    pub fn id(self) -> &'static str {
        match self {
            Self::Relaxed => "relaxed",
            Self::Normal => "normal",
            Self::Tough => "tough",
        }
    }

    /// The difficulty of the choice `id`; Normal for any other text.
    pub fn from_id(id: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|difficulty| difficulty.id() == id)
            .unwrap_or_default()
    }

    /// The best hand ([`Temper::hand`]) of its bots: the median person's in Normal.
    pub fn hand(self) -> f32 {
        match self {
            Self::Relaxed => 0.2,
            Self::Normal => 0.5,
            Self::Tough => 0.8,
        }
    }

    /// The share of the duels an average person should win against its habitants, which their
    /// level moves toward between rounds.
    pub fn human_wins(self) -> f32 {
        match self {
            Self::Relaxed => 0.8,
            Self::Normal => rustcraft_habitants::HUMAN_WIN_TARGET,
            Self::Tough => 0.5,
        }
    }

    /// How many bots go at one person at a time ([`may_engage`]).
    pub fn attackers(self) -> usize {
        match self {
            Self::Relaxed => 1,
            Self::Normal => 2,
            Self::Tough => 3,
        }
    }
}

/// A number from `seed`, the same for the same seed (splitmix64): to vary the bots without a
/// state.
pub fn noise(seed: u64) -> u64 {
    Rng::new(seed).next_u64()
}

/// A number in `0.0..1.0` from `seed`.
pub fn chance(seed: u64) -> f32 {
    (noise(seed) >> 40) as f32 / (1u64 << 24) as f32
}

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

pub fn v_of([x, y, z]: [f32; 3]) -> Vec3 {
    v(x, y, z)
}

pub fn cell(x: i32, y: i32, z: i32) -> BlockPos {
    BlockPos { x, y, z }
}

/// The feet of a player standing on the block `under`, in the middle of it.
pub fn on_top(under: [i32; 3]) -> Vec3 {
    v(
        under[0] as f32 + 0.5,
        under[1] as f32 + 1.0,
        under[2] as f32 + 0.5,
    )
}

/// The distance across (x, z) from `a` to `b`.
pub fn across(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

pub fn distance(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// An arrow at full draw: its speed, in blocks a second, and its fall
/// (`shared::players::bow::ARROW_SPEED`, the server's `ARROW_GRAVITY`).
pub(crate) const ARROW_SPEED: f32 = 42.0;
pub(crate) const ARROW_GRAVITY: f32 = 16.0;

/// Where a bot whose eyes are at `eyes` aims at a body centred at `at`: over it by the fall of
/// the arrow, and off it by its hand, `off` (each -1 to 1) across and up, less the better it
/// shoots (`hand`, 0–1). It aims where the foe is, not where it will be: moving dodges.
pub fn aim(eyes: [f32; 3], at: [f32; 3], hand: f32, off: [f32; 2]) -> [f32; 3] {
    let (dx, dz) = (at[0] - eyes[0], at[2] - eyes[2]);
    let far = (dx * dx + dz * dz).sqrt().max(0.1);
    let time = far / ARROW_SPEED;
    let spread = (0.3 + 1.1 * (1.0 - hand.clamp(0.0, 1.0))) * far / 12.0;
    let across = off[0] * spread;
    [
        at[0] - dz / far * across,
        at[1] + 0.5 * ARROW_GRAVITY * time * time + off[1] * 0.6 * spread,
        at[2] + dx / far * across,
    ]
}

/// The feet of `player` (`position` is the centre of its body).
pub fn feet(ctx: &Ctx, player: PlayerId) -> Option<Vec3> {
    let at = ctx.host.position(player)?;
    Some(v(at.x, at.y - 0.9, at.z))
}

/// The block under the feet `feet`.
pub fn under(feet: Vec3) -> [i32; 3] {
    [
        feet.x.floor() as i32,
        (feet.y - 0.05).floor() as i32,
        feet.z.floor() as i32,
    ]
}

/// Orders that walk to `goal`.
pub fn go_to(goal: Vec3, sprint: bool) -> Orders {
    Orders {
        goal: Some(goal),
        sprint,
        ..standing()
    }
}

/// Orders that run straight at `goal` over gaps, as a player along a course of jumps: it jumps
/// where its next step has no ground under it, or a block in its way. No search of a way: the
/// game gives the next platform as `goal`, and brings the bot back when it falls.
pub fn leap(feet: Vec3, goal: Vec3) -> Orders {
    let far = across(feet, goal);
    let ahead = if far > 0.0 {
        // a tick late (the orders go with the next input) and a sprinting step on: it jumps
        // with its feet near the edge
        let reach = 0.4 / far;
        v(
            feet.x + (goal.x - feet.x) * reach,
            feet.y,
            feet.z + (goal.z - feet.z) * reach,
        )
    } else {
        feet
    };
    let block = |y: f32| {
        world::get_block(cell(
            ahead.x.floor() as i32,
            y.floor() as i32,
            ahead.z.floor() as i32,
        ))
    };
    // no ground a step ahead, or a step up to take
    let gap = block(feet.y - 0.5) == AIR && far > 0.9;
    let step = block(feet.y + 0.5) != AIR;
    Orders {
        goal: Some(goal),
        direct: true,
        sprint: true,
        jump: gap || step,
        ..standing()
    }
}

/// Orders that go after `target` and strike it, sprinting.
pub fn hunt(target: PlayerId) -> Orders {
    Orders {
        attack: Some(target),
        sprint: true,
        ..standing()
    }
}

/// The nearest of `among` to `from` that is connected, but `except`, with its distance.
pub fn nearest(
    ctx: &Ctx,
    from: Vec3,
    among: impl IntoIterator<Item = PlayerId>,
    except: PlayerId,
) -> Option<(PlayerId, f32)> {
    among
        .into_iter()
        .filter(|&player| player != except)
        .filter_map(|player| {
            let at = ctx.host.position(player)?;
            Some((player, distance(from, at)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// A number in `0.0..1.0` for the bot `bot` at this tick of the round, `salt` telling apart two
/// draws of one tick: the same while the tick lasts. The tactics draw at the ticks they think
/// at ([`BotMind::until`]), and keep the outcome in the mind.
pub fn roll(ctx: &Ctx, bot: PlayerId, salt: u64) -> f32 {
    let tick = ctx.elapsed_ticks().wrapping_mul(0x9E37_79B9_7F4A_7C15);
    chance(noise(bot) ^ tick ^ noise(salt))
}

/// A leaning of the bot `bot`, in `0.0..1.0`: the same for the whole round, whatever the tick,
/// `salt` naming which (a taste for the blade, a habit of rushing...). Its style: two habitants
/// of the same temper still play their own way, and one keeps its way from a decision to the
/// next.
pub fn leaning(bot: PlayerId, salt: u64) -> f32 {
    chance(noise(bot ^ 0x4C45_414E_494E_4721) ^ noise(salt))
}

/// Whether the bot hesitates before a choice, and for how many ticks: a person stops a moment
/// before a jump or a fight, the less sure of itself the more often and the longer, a careful
/// one more than a rash one. None when it goes at once.
pub fn hesitation(ctx: &Ctx, bot: PlayerId, salt: u64) -> Option<u64> {
    let temper = ctx.temper(bot);
    let unsure = 1.0 - temper.skill;
    let p = 0.04 + 0.3 * unsure + 0.12 * temper.caution + 0.1 * temper.fatigue;
    if roll(ctx, bot, salt) >= p {
        return None;
    }
    let longest = 6.0 + 30.0 * unsure + 10.0 * temper.caution;
    Some(4 + (roll(ctx, bot, salt ^ 0x4845_5349) * longest) as u64)
}

/// Whether the bot errs in a choice (another block to break, a wrong way, a bad buy): a weak,
/// tilted or tired bot errs more, a good one at ease seldom.
pub fn blunders(ctx: &Ctx, bot: PlayerId, salt: u64) -> bool {
    let temper = ctx.temper(bot);
    let p = 0.02 + 0.25 * (1.0 - temper.skill) + 0.15 * temper.tilt + 0.1 * temper.fatigue;
    roll(ctx, bot, salt) < p
}

/// How near to a person, in blocks, a bot that goes after it counts among those at it
/// ([`may_engage`]): one on its way from farther leaves the place to a nearer one.
const ENGAGED_WITHIN: f32 = 12.0;

/// Whether the bot `bot` may go at `foe`: false while as many other bots as the difficulty allows
/// ([`Difficulty::attackers`]) are at that person already, the first come first. Those are the
/// living bots whose mind has it as its target ([`BotMind::target`], kept by
/// [`Ctx::set_mind`](crate::Ctx::set_mind)), near it. A bot told no keeps to its objective.
///
/// Only a person is spared so: bots go at each other as they like. And a bot that `foe` just struck
/// up close may always strike back. [`pick_target`] and [`keep_target`] ask it themselves; a
/// tactic that chooses a foe otherwise, or throws something at one, asks it first.
pub fn may_engage(ctx: &Ctx, bot: PlayerId, foe: PlayerId) -> bool {
    if ctx.is_bot(foe) {
        return true;
    }
    let since = ctx
        .member(bot)
        .filter(|member| member.mind.target == Some(foe))
        .map(|member| (member.engaged_at, bot));
    let at = ctx.host.position(foe);
    let near = |other: PlayerId| match (at, ctx.host.position(other)) {
        (Some(at), Some(other)) => distance(at, other) <= ENGAGED_WITHIN,
        _ => false,
    };
    let before = ctx
        .members()
        .iter()
        .filter(|other| other.id != bot && other.bot && other.alive() && !other.dead)
        .filter(|other| other.mind.target == Some(foe))
        .filter(|other| since.is_none_or(|since| (other.engaged_at, other.id) < since))
        .filter(|other| near(other.id))
        .count();
    before < ctx.difficulty().attackers() || struck_by(ctx, bot) == Some(foe)
}

/// The player who struck the bot up close in the last seconds, if one did.
pub fn struck_by(ctx: &Ctx, bot: PlayerId) -> Option<PlayerId> {
    ctx.host.bot_status(bot)?.struck_by
}

/// The player of `among` the bot goes after from `from`, with its distance: mostly the nearest,
/// as [`nearest`], but now and then, when it [`blunders`], another one within twice that
/// distance: a person does not always see who is closest, and keeps after one it chose. A person
/// enough bots are at already is left out ([`may_engage`]).
pub fn pick_target(
    ctx: &Ctx,
    bot: PlayerId,
    from: Vec3,
    among: impl IntoIterator<Item = PlayerId>,
    salt: u64,
) -> Option<(PlayerId, f32)> {
    let mut near: Vec<(PlayerId, f32)> = among
        .into_iter()
        .filter(|&player| player != bot && may_engage(ctx, bot, player))
        .filter_map(|player| Some((player, distance(from, ctx.host.position(player)?))))
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    let &first = near.first()?;
    if !blunders(ctx, bot, salt) {
        return Some(first);
    }
    let others: Vec<(PlayerId, f32)> = near[1..]
        .iter()
        .copied()
        .filter(|&(_, far)| far <= 2.0 * first.1.max(4.0))
        .collect();
    if others.is_empty() {
        return Some(first);
    }
    let index = (roll(ctx, bot, salt ^ 0x5441_5247) * others.len() as f32) as usize;
    Some(others[index.min(others.len() - 1)])
}

/// How long a bot keeps the foe it chose before it looks at them again, in ticks.
pub const PICK_TICKS: u64 = 20;

/// [`pick_target`] kept in `mind`: the foe chosen stays the one while it is `among` them, for
/// [`PICK_TICKS`], so that the bot does not turn from one to another at each tick. `among` is
/// whom it may go after now, less those enough bots are at already ([`may_engage`]); none of them,
/// it is after no one. The caller keeps `mind` ([`Ctx::set_mind`](crate::Ctx::set_mind)), which
/// tells the other bots whom it is at.
pub fn keep_target(
    ctx: &Ctx,
    bot: PlayerId,
    mind: &mut BotMind,
    from: Vec3,
    among: impl IntoIterator<Item = PlayerId>,
    salt: u64,
) -> Option<PlayerId> {
    let among: Vec<PlayerId> = among.into_iter().collect();
    let now = ctx.elapsed_ticks();
    let kept = now < mind.target_until
        && mind
            .target
            .is_some_and(|foe| among.contains(&foe) && may_engage(ctx, bot, foe));
    if !kept {
        mind.target = pick_target(ctx, bot, from, among, salt).map(|(foe, _)| foe);
        mind.target_until = now + PICK_TICKS;
    }
    mind.target
}

/// Whether the bot backs off with `health` left out of 20: a careful one early, a rash one
/// almost never.
pub fn backs_off(ctx: &Ctx, bot: PlayerId, health: u32) -> bool {
    let caution = ctx.temper(bot).caution;
    (health as f32) < 20.0 * (0.05 + 0.35 * caution)
}

/// How far a foe reaches, with a little room: nearer, a bot that runs turns to strike back.
const CORNERED: f32 = 2.5;

/// A point `far` blocks away from `foe` on the ground, on the side `from` is of it.
pub fn away_from(from: Vec3, foe: Vec3, far: f32) -> Vec3 {
    let gap = across(from, foe);
    // one in the other: any way out
    let (x, z) = match gap > 0.01 {
        true => ((from.x - foe.x) / gap, (from.z - foe.z) / gap),
        false => (1.0, 0.0),
    };
    v(foe.x + x * far, from.y, foe.z + z * far)
}

/// Orders that run from `foe` at `foe_at`, to `refuge` when it is not past the foe (its base, a
/// mate, the middle), else straight away; caught up with, it strikes back.
pub fn retreat(from: Vec3, foe: PlayerId, foe_at: Vec3, refuge: Option<Vec3>) -> Orders {
    let gap = across(from, foe_at);
    if gap < CORNERED {
        return hunt(foe);
    }
    let refuge = refuge.filter(|&refuge| across(from, refuge) < across(foe_at, refuge));
    go_to(
        refuge.unwrap_or_else(|| away_from(from, foe_at, gap + 6.0)),
        true,
    )
}

/// Orders that keep between `near` and `far` blocks from a foe whose feet are at `foe_at`, facing it: for a bow or a
/// fireball, or to wait out of reach of a sword. The caller adds what the hand does.
pub fn keep_range(from: Vec3, foe_at: Vec3, near: f32, far: f32) -> Orders {
    let gap = across(from, foe_at);
    let goal = (gap < near || gap > far).then(|| away_from(from, foe_at, (near + far) / 2.0));
    Orders {
        goal,
        // it runs to come nearer, and steps back facing its foe
        sprint: gap > far,
        look_at: Some(v(foe_at.x, foe_at.y + 1.5, foe_at.z)),
        ..standing()
    }
}

/// How long a flurry and the pause after it last together, in ticks.
const FLURRY_TICKS: u64 = 64;

/// Whether the bot catches its breath now, rather than striking: a person does not strike without
/// end, but steps out between two flurries, the longer the more careful and the more tired, a
/// tilted one hardly. Each bot has its own beat.
pub fn catches_breath(ctx: &Ctx, bot: PlayerId) -> bool {
    let temper = ctx.temper(bot);
    let beat = ctx.elapsed_ticks() + noise(bot) % FLURRY_TICKS;
    let flurry = chance(noise(bot) ^ noise(beat / FLURRY_TICKS));
    let rest =
        (0.1 + 0.25 * temper.caution + 0.15 * temper.fatigue - 0.15 * temper.tilt).clamp(0.05, 0.5);
    // now a short one, now a long one
    let pause = FLURRY_TICKS as f32 * rest * (0.5 + flurry);
    ((beat % FLURRY_TICKS) as f32) < pause
}

/// The orders of a fight as a person fights it, against `foe`: it goes at them and strikes, steps
/// out of reach between two flurries ([`catches_breath`]), and runs, to `refuge` if there is one,
/// at low health ([`backs_off`]). A foe gone, it stands.
pub fn fight(ctx: &Ctx, bot: PlayerId, foe: PlayerId, refuge: Option<Vec3>) -> Orders {
    let (Some(from), Some(foe_at)) = (feet(ctx, bot), feet(ctx, foe)) else {
        return standing();
    };
    let health = ctx.host.health(bot).unwrap_or(20);
    if backs_off(ctx, bot, health) {
        retreat(from, foe, foe_at, refuge)
    } else if across(from, foe_at) < 5.0 && catches_breath(ctx, bot) {
        keep_range(from, foe_at, 3.6, 5.0)
    } else {
        hunt(foe)
    }
}
