//! The far shots of the portal gun on the server (`docs/rfcs/portal-far.md`, section 3): traced
//! once as they are fired (`shared::world::portal_far::trace`), they fly for a while, the
//! chunks of their end are made meanwhile, and they land: their portal opens there, or near
//! (`portal_far::snap`), or they are refused, and their shooter is told.
//!
//! A far shot of a colour is fired no sooner than `rules::SHOT_INTERVAL_TICKS` after the last
//! one; a shot of that colour that is not far, or the portals of its shooter closed, cancel the
//! one flying (`FarShots::cancel`). The charge of a shot cancelled is not given back: its
//! shooter replaced it. That of a shot refused at landing is given back only when its chunks
//! did not come in time (`FarRefusal::Unloaded`); where it landed (no room, protected, the sun)
//! is its shooter's aim.

use bevy::prelude::*;
use shared::messages::PlayerId;
use shared::players::blocks::PortalShot;
use shared::players::Player;
use shared::world::portal_far::rules as far_rules;
use shared::world::portal_far::{self, FarEnd, FarLeg, FarRefusal, FarTrace, Sight};
use shared::world::{ChunkMap, ChunkReach, PortalColor, Portals, TerrainNoises, WorldRules};
use shared::WORLD_TICK_RATIO;
use std::collections::HashMap;

use crate::init::{RealtimeTick, ServerLobby};
use crate::network::permissions::Permissions;
use crate::world::data::ServerWorldMap;
use shared::GameServerConfig;

/// A far shot flying.
#[derive(Debug, Clone)]
struct Pending {
    shooter: PlayerId,
    color: PortalColor,
    end: Result<FarEnd, FarRefusal>,
    /// The real-time tick it lands at (`RealtimeTick`).
    arrival: u64,
    /// The slot of the gun whose charge it took, if it took one.
    charged: Option<u32>,
}

/// A far shot fired in this tick, which the other players are told of.
#[derive(Debug, Clone, PartialEq)]
pub struct Fired {
    pub shooter: PlayerId,
    pub color: PortalColor,
    pub legs: Vec<FarLeg>,
    pub flight_ticks: u32,
}

/// How a far shot ended, which its shooter is told of: its portal opened, or why not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub shooter: PlayerId,
    pub color: PortalColor,
    pub refused: Option<FarRefusal>,
}

/// The far shots flying, and those fired and ended since they were last sent.
#[derive(Debug, Default)]
pub struct FarShots {
    pending: Vec<Pending>,
    /// The real-time tick each player last traced a far shot of each colour at
    /// (`far_rules::SHOT_INTERVAL_TICKS`).
    last_fired: HashMap<(PlayerId, PortalColor), u64>,
    /// The charges to give back, by player and slot of the gun (`FarShots::land`).
    pub refunds: Vec<(PlayerId, u32)>,
    pub fired: Vec<Fired>,
    pub outcomes: Vec<Outcome>,
}

impl FarShots {
    /// Whether `shooter` may trace a far shot of `color` at the real-time tick `now`: not within
    /// `far_rules::SHOT_INTERVAL_TICKS` of the last one.
    pub fn may_fire(&self, shooter: PlayerId, color: PortalColor, now: u64) -> bool {
        let interval = far_rules::SHOT_INTERVAL_TICKS * WORLD_TICK_RATIO;
        self.last_fired
            .get(&(shooter, color))
            .is_none_or(|last| now >= last + interval)
    }

    /// Takes away the far shot of `shooter` of `color` (of both colours with `None`) still
    /// flying, which a near shot of its colour or its portals closed replace; its charge is not
    /// given back.
    pub fn cancel(&mut self, shooter: PlayerId, color: Option<PortalColor>) {
        self.pending.retain(|pending| {
            pending.shooter != shooter || color.is_some_and(|color| color != pending.color)
        });
    }

    /// Forgets everything of `player`, who left the world: its shots flying.
    pub fn forget(&mut self, player: PlayerId) {
        self.cancel(player, None);
        self.last_fired.retain(|(shooter, _), _| *shooter != player);
    }

    /// Forgets everything of the players not `present` any more (`forget`).
    pub fn forget_absent(&mut self, present: impl Fn(PlayerId) -> bool) {
        let gone: Vec<PlayerId> = (self.pending.iter().map(|pending| pending.shooter))
            .chain(self.last_fired.keys().map(|(player, _)| *player))
            .filter(|player| !present(*player))
            .collect();
        for player in gone {
            self.forget(player);
        }
    }

    /// Fires the far shot `trace` of `shooter` and `color` at the real-time tick `now`, in place
    /// of the one of that colour still flying: says whether it flies, which one that meets
    /// nothing does not (it ends as a near shot does, `PORTAL_GUN_REACH` along its aim).
    ///
    /// The rules of a far shot (its charge, the reach of the world) are checked before this
    /// (`fire_shot`).
    pub fn fire(
        &mut self,
        shooter: PlayerId,
        color: PortalColor,
        trace: FarTrace,
        now: u64,
    ) -> bool {
        if trace.end == Err(FarRefusal::Nothing) {
            return false;
        }
        let flight_ticks = trace.flight_ticks();
        self.pending
            .retain(|pending| (pending.shooter, pending.color) != (shooter, color));
        self.pending.push(Pending {
            shooter,
            color,
            end: trace.end,
            arrival: now + u64::from(flight_ticks) * WORLD_TICK_RATIO,
            charged: None,
        });
        self.fired.push(Fired {
            shooter,
            color,
            legs: trace.legs,
            flight_ticks,
        });
        true
    }

    /// Lands the shots arrived by the real-time tick `now` whose chunks are there, and refuses
    /// those whose chunks are still missing `WAIT_TICKS` after, and those whose shooter is not
    /// `present` any more. One whose portal would open on a cell `protected` from its shooter
    /// (`is_protected`) is refused. The charge of one refused for its chunks is to be given back
    /// (`refunds`).
    pub fn land(
        &mut self,
        chunks: &mut ChunkMap,
        now: u64,
        present: impl Fn(PlayerId) -> bool,
        protected: impl Fn(PlayerId, IVec3) -> bool,
    ) {
        let waited = portal_far::WAIT_TICKS * WORLD_TICK_RATIO;
        let mut flying = Vec::new();
        for pending in std::mem::take(&mut self.pending) {
            if !present(pending.shooter) {
                continue;
            }
            if pending.arrival > now {
                flying.push(pending);
                continue;
            }
            let refused = match &pending.end {
                Err(reason) => Some(*reason),
                Ok(end) => {
                    let ready = end.chunks().into_iter().all(|c| chunks.is_chunk_known(c));
                    if !ready && now < pending.arrival + waited {
                        flying.push(pending);
                        continue;
                    }
                    if ready {
                        open(chunks, &pending, end, &protected).err()
                    } else {
                        Some(FarRefusal::Unloaded)
                    }
                }
            };
            if refused.is_some() {
                // as for a near shot refused, the portals are sent again
                chunks.portals_mut().touch();
            }
            if let (Some(FarRefusal::Unloaded), Some(slot)) = (refused, pending.charged) {
                self.refunds.push((pending.shooter, slot));
            }
            self.outcomes.push(Outcome {
                shooter: pending.shooter,
                color: pending.color,
                refused,
            });
        }
        self.pending = flying;
    }

    /// The chunks around the ends of the shots flying, which are made and kept until they land
    /// (`portal_far::END_REACH`).
    pub fn reaches(&self, chunks: &ChunkMap) -> Vec<ChunkReach> {
        let none = Portals::default();
        self.pending
            .iter()
            .filter_map(|pending| pending.end.as_ref().ok())
            .map(|end| ChunkReach::on(chunks.globes(), end.chunk(), portal_far::END_REACH, &none))
            .collect()
    }

    /// The chunks the shots flying need to land (`FarEnd::chunks`): a few hundred, asked for at
    /// each world tick apart from the reaches of the players.
    pub fn wanted_chunks(&self) -> Vec<IVec3> {
        self.pending
            .iter()
            .filter_map(|pending| pending.end.as_ref().ok())
            .flat_map(FarEnd::chunks)
            .collect()
    }

    /// Whether a shot of `shooter` flies.
    #[cfg(test)]
    pub(crate) fn flies(&self, shooter: PlayerId) -> bool {
        self.pending
            .iter()
            .any(|pending| pending.shooter == shooter)
    }
}

/// The far shot of `shooter` from `from` along `way`, traced in `chunks` at the time of the
/// planets `time`, over the ground `terrain` makes.
fn traced(
    chunks: &ChunkMap,
    terrain: Option<&TerrainNoises>,
    shooter: &Player,
    (from, way): (Vec3, Vec3),
    time: f64,
) -> FarTrace {
    shared::perf_scope!("server.portal_far.trace");
    let surface = terrain
        .filter(|terrain| !terrain.is_void())
        .map(|terrain| move |x: i32, z: i32| terrain.column_shape(x, z).height);
    let sight = Sight {
        world: chunks,
        time,
        anchor: shooter.sky_anchor,
        surface: surface
            .as_ref()
            .map(|surface| surface as &dyn Fn(i32, i32) -> i32),
    };
    portal_far::trace(&sight, from, way)
}

/// Fires the far shot `shot` of `shooter` (`PortalShot::far`) with the gun in its `slot`,
/// traced in `chunks` at the time of the planets `time`, over the ground `terrain` makes, at the
/// real-time tick `now`: says whether it flies. One flies under
/// `rules` (`portal_far::rules`) when the world lets the gun shoot that far, the last far shot of
/// its colour was not too short a while before (`FarShots::may_fire`) and, in survival, when the
/// gun has a charge, which it takes; one that does not, or meets nothing, ends as a near shot
/// does. A shooter whose gun has no charge, or who fires too soon, is told so.
pub fn fire_shot(
    shots: &mut FarShots,
    chunks: &ChunkMap,
    terrain: Option<&TerrainNoises>,
    (shooter, slot): (&mut Player, u32),
    shot: &PortalShot,
    (time, now): (f64, u64),
    rules: &WorldRules,
) -> bool {
    let Some(reach) = far_rules::far_reach(rules) else {
        return false;
    };
    let refused = if !shots.may_fire(shooter.id, shot.color, now) {
        Some(FarRefusal::TooSoon)
    } else if !far_rules::has_charge(shooter, slot) {
        Some(FarRefusal::NoCharge)
    } else {
        None
    };
    if let Some(refused) = refused {
        shots.outcomes.push(Outcome {
            shooter: shooter.id,
            color: shot.color,
            refused: Some(refused),
        });
        return false;
    }
    shots.last_fired.insert((shooter.id, shot.color), now);
    let direction = (shot.to - shot.from).normalize_or_zero();
    let trace = traced(chunks, terrain, shooter, (shot.from, direction), time);
    if trace.length > reach {
        return false;
    }
    let flies = shots.fire(shooter.id, shot.color, trace, now);
    if flies {
        far_rules::spend_charge(shooter, slot);
        if !shooter.game_mode.is_creative() {
            if let Some(pending) = shots.pending.last_mut() {
                pending.charged = Some(slot);
            }
        }
    }
    flies
}

/// How far from the spawn of the world along x and z, in blocks, the far shots of a player who
/// is no operator open no portal: the spawn protection of a server.
pub const SPAWN_PROTECTION: i32 = 16;

/// Whether the portal of a far shot of `shooter` may not open on the wall `cell`
/// (`docs/rfcs/portal-far.md`, section 7): within `SPAWN_PROTECTION` of the spawn `spawn`, unless
/// the shooter is an `operator`, or out of the zones a mod of a game lets the shooter build in
/// (`Player::may_build_at`).
pub fn is_protected(cell: IVec3, shooter: &Player, spawn: Vec3, operator: bool) -> bool {
    let from_spawn = (cell.xz() - spawn.floor().as_ivec3().xz())
        .abs()
        .max_element();
    (from_spawn <= SPAWN_PROTECTION && !operator) || !shooter.may_build_at(cell)
}

/// Opens the portal of `pending` where it lands at `end`, settled in the chunks now there, unless
/// the wall it is put on is `protected` from its shooter.
fn open(
    chunks: &mut ChunkMap,
    pending: &Pending,
    end: &FarEnd,
    protected: impl Fn(PlayerId, IVec3) -> bool,
) -> Result<(), FarRefusal> {
    let (cell, face, hit, direction) = portal_far::settle(chunks, end).ok_or(FarRefusal::NoRoom)?;
    let portal = portal_far::snap(
        chunks,
        chunks.portals(),
        pending.shooter,
        pending.color,
        cell,
        face,
        hit,
        direction,
    )
    .ok_or(FarRefusal::NoRoom)?;
    if protected(pending.shooter, portal.anchor) {
        return Err(FarRefusal::Protected);
    }
    chunks.portals_mut().insert(portal);
    Ok(())
}

/// Lands the far shots arrived, at each world tick, once the blocks of the tick changed.
pub fn land_far_shots_system(
    mut world_map: ResMut<ServerWorldMap>,
    realtime: Option<Res<RealtimeTick>>,
    (permissions, config, lobby): (
        Option<Res<Permissions>>,
        Option<Res<GameServerConfig>>,
        Option<Res<ServerLobby>>,
    ),
) {
    let now = realtime.map_or(0, |tick| tick.0);
    let world_map = world_map.as_mut();
    if world_map.far_shots.pending.is_empty() {
        return;
    }
    let players = &world_map.players;
    // the player of a solo world, and the operators of a server, as for their commands
    let operator = |id: PlayerId| {
        config.as_ref().is_some_and(|config| config.is_owner(id))
            || (permissions.as_ref())
                .zip(lobby.as_ref().and_then(|lobby| lobby.players.get(&id)))
                .is_some_and(|(permissions, player)| {
                    permissions.is_operator(&player.name, player.account)
                })
    };
    let spawn = world_map.spawn;
    let protected = |id: PlayerId, cell: IVec3| {
        players
            .get(&id)
            .is_some_and(|shooter| is_protected(cell, shooter, spawn, operator(id)))
    };
    world_map.far_shots.land(
        &mut world_map.chunks,
        now,
        |id| players.contains_key(&id),
        protected,
    );
    for (id, slot) in std::mem::take(&mut world_map.far_shots.refunds) {
        if let Some(shooter) = world_map.players.get_mut(&id) {
            far_rules::refund_charge(shooter, slot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::players::blocks::PORTAL_GUN_REACH;
    use shared::players::game_mode::GameMode;
    use shared::world::portal_far::{trace, Sight};
    use shared::world::{BlockId, FaceDirection, ItemId, ItemStack, ItemType};

    const SHOOTER: PlayerId = 7;

    /// How far the floor of `floor` goes from the origin along x and z.
    const FLOOR: i32 = 32;

    /// A stone floor at y = 10 around the origin, its chunks loaded if `loaded`.
    fn floor(loaded: bool) -> ChunkMap {
        let mut chunks = ChunkMap::with_loaded_region(IVec3::splat(-48), IVec3::splat(47));
        chunks.fill_box(
            IVec3::new(-FLOOR, 10, -FLOOR),
            IVec3::new(FLOOR, 10, FLOOR),
            BlockId::Stone,
        );
        if !loaded {
            let all: Vec<IVec3> = chunks.chunk_positions().collect();
            for chunk in all {
                chunks.remove_chunk(chunk);
            }
        }
        chunks
    }

    /// A far shot down onto the floor, from the eye `eye`, as traced in `chunks` with the ground
    /// of the generation told at `ground`.
    fn shot_down(chunks: &ChunkMap, eye: Vec3, ground: i32) -> FarTrace {
        let surface = move |_: i32, _: i32| ground;
        let sight = Sight {
            world: chunks,
            time: 0.0,
            anchor: IVec2::ZERO,
            surface: Some(&surface),
        };
        trace(&sight, eye, Vec3::new(0.01, -1.0, 0.005))
    }

    const EYE: Vec3 = Vec3::new(0.5, 400.5, 0.5);

    /// The real-time tick the last of the shots flying arrives at.
    fn arrived(shots: &FarShots) -> u64 {
        shots
            .pending
            .iter()
            .map(|pending| pending.arrival)
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn a_far_shot_opens_its_portal_when_it_arrives_and_tells_its_shooter() {
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        assert!(shots.fire(SHOOTER, PortalColor::Blue, shot_down(&chunks, EYE, 9), 100));
        assert_eq!(shots.fired.len(), 1);
        // still flying
        shots.land(&mut chunks, 101, |_| true, |_, _| false);
        assert!(chunks.portals().is_empty());
        assert!(shots.outcomes.is_empty());
        // landed
        let landed = arrived(&shots);
        shots.land(&mut chunks, landed, |_| true, |_, _| false);
        let portal = chunks.portals().get(SHOOTER, PortalColor::Blue).copied();
        let portal = portal.unwrap_or_else(|| panic!("{:?}", shots.outcomes));
        assert_eq!(portal.face, FaceDirection::PlusY);
        assert_eq!(
            shots.outcomes,
            [Outcome {
                shooter: SHOOTER,
                color: PortalColor::Blue,
                refused: None,
            }]
        );
        assert!(!shots.flies(SHOOTER));
    }

    #[test]
    fn a_far_shot_landed_past_the_chunks_snaps_onto_the_floor_made_while_it_flew() {
        // traced over no chunk, the ground thought higher than the floor
        let unloaded = floor(false);
        let trace = shot_down(&unloaded, EYE, 16);
        assert!(
            matches!(trace.end, Ok(FarEnd::Ground { .. })),
            "{:?}",
            trace.end
        );
        let mut shots = FarShots::default();
        shots.fire(SHOOTER, PortalColor::Orange, trace, 0);
        // the chunks came while it flew
        let mut chunks = floor(true);
        let landed = arrived(&shots);
        shots.land(&mut chunks, landed, |_| true, |_, _| false);
        let portal = chunks.portals().get(SHOOTER, PortalColor::Orange);
        assert!(portal.is_some_and(|portal| portal.cells().all(|cell| cell.y == 10)));
    }

    #[test]
    fn a_new_shot_of_a_colour_replaces_the_one_flying() {
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        shots.fire(SHOOTER, PortalColor::Blue, shot_down(&chunks, EYE, 9), 0);
        let other = Vec3::new(-6.5, 400.5, -6.5);
        shots.fire(SHOOTER, PortalColor::Blue, shot_down(&chunks, other, 9), 1);
        let landed = arrived(&shots);
        shots.land(&mut chunks, landed, |_| true, |_, _| false);
        assert_eq!(shots.outcomes.len(), 1, "{:?}", shots.outcomes);
        let portal = chunks.portals().get(SHOOTER, PortalColor::Blue).unwrap();
        // the second one's, near where it was aimed
        assert!(
            portal.cells().any(|cell| cell.x < 0 && cell.z < 0),
            "{portal:?}"
        );
    }

    #[test]
    fn a_far_shot_whose_chunks_never_come_is_refused_after_waiting() {
        let mut chunks = floor(false);
        let trace = shot_down(&chunks, EYE, 9);
        let flight = u64::from(trace.flight_ticks()) * WORLD_TICK_RATIO;
        let mut shots = FarShots::default();
        shots.fire(SHOOTER, PortalColor::Blue, trace, 0);
        shots.land(&mut chunks, flight, |_| true, |_, _| false);
        assert!(shots.outcomes.is_empty(), "it waits for its chunks");
        assert!(!shots.reaches(&chunks).is_empty(), "and asks for them");
        let late = flight + portal_far::WAIT_TICKS * WORLD_TICK_RATIO;
        shots.land(&mut chunks, late, |_| true, |_, _| false);
        assert_eq!(
            shots.outcomes.iter().map(|o| o.refused).collect::<Vec<_>>(),
            [Some(FarRefusal::Unloaded)]
        );
        assert!(chunks.portals().is_empty());
        assert!(shots.reaches(&chunks).is_empty());
    }

    /// The slot the shooters hold their gun in.
    const GUN_SLOT: u32 = 0;

    /// A shooter at `EYE` in `mode`, holding a portal gun of `gun`.
    fn shooter(mode: GameMode, gun: ItemType) -> Player {
        let mut shooter = Player::new(SHOOTER, "shooter".into(), EYE, default());
        shooter.game_mode = mode;
        let gun = ItemStack {
            item_id: ItemId::PortalGun,
            item_type: gun,
            nb: 1,
        };
        shooter.inventory.inner.insert(GUN_SLOT, gun);
        shooter
    }

    /// The charges of the gun of `shooter`.
    fn charges_of(shooter: &Player) -> u32 {
        far_rules::charges(&shooter.inventory.inner[&GUN_SLOT]).unwrap()
    }

    /// The real-time ticks between two far shots of one colour that may both fly.
    const INTERVAL: u64 = far_rules::SHOT_INTERVAL_TICKS * WORLD_TICK_RATIO;

    /// Fires by `fire_shot` a far shot of `shooter` from `EYE` straight down onto the floor of
    /// `chunks`, under `rules`, at the real-time tick `now`: whether it flies.
    fn fire_down(
        shots: &mut FarShots,
        chunks: &ChunkMap,
        shooter: &mut Player,
        now: u64,
        rules: &WorldRules,
    ) -> bool {
        let shot = PortalShot {
            from: EYE,
            to: EYE + Vec3::new(0.01, -1.0, 0.005) * 128.0,
            color: PortalColor::Blue,
            placed: false,
            far: true,
        };
        fire_shot(
            shots,
            chunks,
            None,
            (shooter, GUN_SLOT),
            &shot,
            (0.0, now),
            rules,
        )
    }

    /// The refusals the shooter was told of.
    fn refusals(shots: &FarShots) -> Vec<FarRefusal> {
        shots.outcomes.iter().filter_map(|o| o.refused).collect()
    }

    #[test]
    fn a_far_shot_in_survival_takes_a_charge_and_a_gun_with_none_does_not_fire() {
        let chunks = floor(true);
        let rules = WorldRules::default();
        let mut shots = FarShots::default();
        let mut shooter = shooter(GameMode::Survival, ItemType::Charged { charges: 1 });
        assert!(fire_down(&mut shots, &chunks, &mut shooter, 0, &rules));
        assert_eq!(charges_of(&shooter), 0);
        assert!(refusals(&shots).is_empty());

        let mut shots = FarShots::default();
        assert!(!fire_down(&mut shots, &chunks, &mut shooter, 0, &rules));
        assert!(shots.fired.is_empty());
        assert_eq!(refusals(&shots), [FarRefusal::NoCharge]);
        assert_eq!(charges_of(&shooter), 0);
    }

    #[test]
    fn a_far_shot_in_creative_takes_no_charge() {
        let chunks = floor(true);
        let mut shots = FarShots::default();
        let mut shooter = shooter(GameMode::Creative, ItemType::Generic);
        let rules = WorldRules::default();
        assert!(fire_down(&mut shots, &chunks, &mut shooter, 0, &rules));
        let later = INTERVAL;
        assert!(fire_down(&mut shots, &chunks, &mut shooter, later, &rules));
        assert_eq!(charges_of(&shooter), 0);
        assert!(refusals(&shots).is_empty());
    }

    #[test]
    fn a_far_shot_past_the_reach_of_the_world_does_not_fire_nor_take_a_charge() {
        let chunks = floor(true);
        let length = shot_down(&chunks, EYE, 9).length;
        let mut rules = WorldRules::default();
        // no limit by default
        let mut shots = FarShots::default();
        let mut gunner = shooter(GameMode::Survival, ItemType::Charged { charges: 2 });
        assert!(fire_down(&mut shots, &chunks, &mut gunner, 0, &rules));
        // shorter than the shot
        rules.portal_gun_reach = (length as u32).max(far_rules::NETWORK_REACH + 1) - 1;
        assert!(
            rules.portal_gun_reach as f32 > PORTAL_GUN_REACH,
            "a far reach"
        );
        let mut shots = FarShots::default();
        let mut gunner = shooter(GameMode::Survival, ItemType::Charged { charges: 2 });
        assert!(!fire_down(&mut shots, &chunks, &mut gunner, 0, &rules));
        assert!(shots.fired.is_empty() && refusals(&shots).is_empty());
        assert_eq!(charges_of(&gunner), 2);
        // longer than the shot
        rules.portal_gun_reach = length as u32 + 1;
        let later = INTERVAL;
        assert!(fire_down(&mut shots, &chunks, &mut gunner, later, &rules));
        // as near as the near shot: no far shot at all, even in creative
        rules.portal_gun_reach = far_rules::NETWORK_REACH;
        let mut maker = shooter(GameMode::Creative, ItemType::Generic);
        let latest = 2 * INTERVAL;
        assert!(!fire_down(&mut shots, &chunks, &mut maker, latest, &rules));
    }

    #[test]
    fn a_far_shot_landing_on_a_protected_place_is_refused() {
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        shots.fire(SHOOTER, PortalColor::Blue, shot_down(&chunks, EYE, 9), 0);
        let landed = arrived(&shots);
        shots.land(&mut chunks, landed, |_| true, |_, _| true);
        assert!(chunks.portals().is_empty());
        assert_eq!(refusals(&shots), [FarRefusal::Protected]);
    }

    #[test]
    fn the_spawn_is_protected_but_from_operators_and_a_game_keeps_its_players_in_their_zones() {
        let spawn = Vec3::new(100.5, 64.0, -40.5);
        let near = spawn.as_ivec3() + IVec3::new(SPAWN_PROTECTION - 1, -20, 3);
        let away = spawn.as_ivec3() + IVec3::new(SPAWN_PROTECTION + 4, 0, 0);
        let mut player = shooter(GameMode::Survival, ItemType::Generic);
        assert!(is_protected(near, &player, spawn, false));
        assert!(!is_protected(near, &player, spawn, true));
        assert!(!is_protected(away, &player, spawn, false));
        // the zones a mod lets it build in
        player.build_zones = Some(vec![(near, near)]);
        assert!(is_protected(away, &player, spawn, true));
        assert!(!is_protected(near, &player, spawn, true));
    }

    #[test]
    fn a_far_shot_fired_too_soon_after_one_of_its_colour_is_refused_and_takes_no_charge() {
        let chunks = floor(true);
        let rules = WorldRules::default();
        let mut shots = FarShots::default();
        let mut gunner = shooter(GameMode::Survival, ItemType::Charged { charges: 4 });
        assert!(fire_down(&mut shots, &chunks, &mut gunner, 0, &rules));
        assert_eq!(charges_of(&gunner), 3);
        // spammed: none fires, none takes a charge, each is told
        for now in 1..INTERVAL {
            assert!(!fire_down(&mut shots, &chunks, &mut gunner, now, &rules));
        }
        assert_eq!(charges_of(&gunner), 3);
        assert_eq!(shots.fired.len(), 1);
        assert!(refusals(&shots).iter().all(|r| *r == FarRefusal::TooSoon));
        // a while after, it fires again
        assert!(fire_down(
            &mut shots,
            &chunks,
            &mut gunner,
            INTERVAL,
            &rules
        ));
        assert_eq!(charges_of(&gunner), 2);
    }

    #[test]
    fn a_near_shot_or_portals_closed_cancel_the_far_shot_of_its_colour_flying() {
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        shots.fire(SHOOTER, PortalColor::Blue, shot_down(&chunks, EYE, 9), 0);
        shots.fire(SHOOTER, PortalColor::Orange, shot_down(&chunks, EYE, 9), 0);
        let landed = arrived(&shots);
        shots.cancel(SHOOTER, Some(PortalColor::Blue));
        assert!(shots.flies(SHOOTER), "the other colour flies on");
        shots.cancel(SHOOTER, None);
        shots.land(&mut chunks, landed, |_| true, |_, _| false);
        assert!(chunks.portals().is_empty() && shots.outcomes.is_empty());
    }

    #[test]
    fn a_far_shot_refused_for_its_chunks_gives_its_charge_back_and_one_protected_does_not() {
        let rules = WorldRules::default();
        // its chunks never come
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        let mut gunner = shooter(GameMode::Survival, ItemType::Charged { charges: 2 });
        assert!(fire_down(&mut shots, &chunks, &mut gunner, 0, &rules));
        let late = arrived(&shots) + portal_far::WAIT_TICKS * WORLD_TICK_RATIO;
        let mut empty = floor(false);
        shots.land(&mut empty, late, |_| true, |_, _| false);
        assert_eq!(refusals(&shots), [FarRefusal::Unloaded]);
        assert_eq!(shots.refunds, [(SHOOTER, GUN_SLOT)]);
        for (_, slot) in std::mem::take(&mut shots.refunds) {
            far_rules::refund_charge(&mut gunner, slot);
        }
        assert_eq!(charges_of(&gunner), 2);
        // protected: its shooter's aim
        let mut shots = FarShots::default();
        assert!(fire_down(&mut shots, &chunks, &mut gunner, 0, &rules));
        let landed = arrived(&shots);
        shots.land(&mut chunks, landed, |_| true, |_, _| true);
        assert_eq!(refusals(&shots), [FarRefusal::Protected]);
        assert!(shots.refunds.is_empty());
        assert_eq!(charges_of(&gunner), 1);
    }

    #[test]
    fn a_far_shot_that_meets_nothing_does_not_fly() {
        let chunks = ChunkMap::default();
        let sight = Sight {
            world: &chunks,
            time: 0.0,
            anchor: IVec2::ZERO,
            surface: None,
        };
        let mut shots = FarShots::default();
        let up = trace(&sight, EYE, Vec3::Y);
        assert!(!shots.fire(SHOOTER, PortalColor::Blue, up, 0));
        assert!(shots.fired.is_empty() && shots.reaches(&chunks).is_empty());
    }

    #[test]
    fn the_far_shot_of_a_player_gone_opens_nothing() {
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        shots.fire(SHOOTER, PortalColor::Blue, shot_down(&chunks, EYE, 9), 0);
        let landed = arrived(&shots);
        shots.land(&mut chunks, landed, |_| false, |_, _| false);
        assert!(chunks.portals().is_empty());
        assert!(!shots.flies(SHOOTER));
    }
}
