//! The far shots of the portal gun on the server (`docs/rfcs/portal-far.md`, section 3): traced
//! once as they are fired (`shared::world::portal_far::trace`), they fly for a while, the
//! chunks of their end are made meanwhile, and they land: their portal opens there, or near
//! (`portal_far::snap`), or they are refused, and their shooter is told.
//!
//! While a player's scope is open (section 6), the chunks around where it looks are made, kept
//! and sent to it (`FarShots::aim`, `ChunkReach::aiming`), and a far shot lands on the face picked
//! in it when that is near the end of the server's own trace (`FarTrace::picked`).

use bevy::prelude::*;
use shared::messages::PlayerId;
use shared::players::blocks::PortalShot;
use shared::players::Player;
use shared::world::portal_far::rules as far_rules;
use shared::world::portal_far::{self, FarEnd, FarLeg, FarRefusal, FarTrace, ScopePick, Sight};
use shared::world::{
    world_position_to_chunk_position, ChunkMap, ChunkReach, PortalColor, Portals, TerrainNoises,
    WorldRules, SCOPE_RADIUS,
};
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

/// The least time between two moves of where a player's scope looks to another chunk, in
/// real-time ticks: each one walks the chunks of its client again, and makes those around.
pub const AIM_INTERVAL_TICKS: u64 = 15;

/// Where the scope of a player looks.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Aim {
    chunk: IVec3,
    /// The real-time tick it came to that chunk at.
    since: u64,
}

/// The far shots flying, and those fired and ended since they were last sent.
#[derive(Debug, Default)]
pub struct FarShots {
    pending: Vec<Pending>,
    /// Where the scope of each player that has it open looks: one place a player.
    aims: HashMap<PlayerId, Aim>,
    pub fired: Vec<Fired>,
    pub outcomes: Vec<Outcome>,
}

impl FarShots {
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
    /// (`is_protected`) is refused.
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
            self.outcomes.push(Outcome {
                shooter: pending.shooter,
                color: pending.color,
                refused,
            });
        }
        self.pending = flying;
    }

    /// The chunks around the ends of the shots flying, which are made and kept until they land
    /// (`portal_far::END_REACH`), and around where the scopes open look (`SCOPE_RADIUS`), while
    /// they do.
    pub fn reaches(&self, chunks: &ChunkMap) -> Vec<ChunkReach> {
        let none = Portals::default();
        let ends = self
            .pending
            .iter()
            .filter_map(|pending| pending.end.as_ref().ok())
            .map(|end| (end.chunk(), portal_far::END_REACH));
        let aims = self.aims.values().map(|aim| (aim.chunk, SCOPE_RADIUS));
        ends.chain(aims)
            .map(|(chunk, radius)| ChunkReach::on(chunks.globes(), chunk, radius, &none))
            .collect()
    }

    /// Notes where the scope of `player` looks at the real-time tick `now`, from one of its
    /// inputs: `None` once it closed. It goes to another chunk no sooner than
    /// `AIM_INTERVAL_TICKS` after it came to the last one; a point that is no number is ignored.
    pub fn aim(&mut self, player: PlayerId, at: Option<Vec3>, now: u64) {
        let Some(at) = at else {
            self.aims.remove(&player);
            return;
        };
        if !at.is_finite() {
            return;
        }
        let chunk = world_position_to_chunk_position(at);
        match self.aims.get(&player) {
            Some(aim) if aim.chunk == chunk => {}
            Some(aim) if now < aim.since + AIM_INTERVAL_TICKS => {}
            _ => {
                self.aims.insert(player, Aim { chunk, since: now });
            }
        }
    }

    /// The chunk the scope of `player` looks at, if it is open (`ChunkReach::aiming`).
    pub fn aim_of(&self, player: PlayerId) -> Option<IVec3> {
        self.aims.get(&player).map(|aim| aim.chunk)
    }

    /// Forgets the scopes of the players not `present` any more.
    pub fn forget_aims(&mut self, present: impl Fn(PlayerId) -> bool) {
        self.aims.retain(|player, _| present(*player));
    }

    /// Whether a shot of `shooter` flies.
    #[cfg(test)]
    fn flies(&self, shooter: PlayerId) -> bool {
        self.pending
            .iter()
            .any(|pending| pending.shooter == shooter)
    }
}

/// Fires the far shot `shot` of `shooter` (`PortalShot::far`) with the gun in its `slot`,
/// traced in `chunks` at the time of the planets `time`, over the ground `terrain` makes, at the
/// real-time tick `now`, to land on the face `pick` its scope picked if that is near the end of
/// the trace: says whether it flies. One flies under `rules` (`portal_far::rules`) when the
/// world lets the gun shoot that far and, in survival, when the gun has a charge, which it takes;
/// one that does not, or meets nothing, ends as a near shot does. A shooter whose gun has no
/// charge is told so.
pub fn fire_shot(
    shots: &mut FarShots,
    chunks: &ChunkMap,
    terrain: Option<&TerrainNoises>,
    (shooter, slot): (&mut Player, u32),
    (shot, pick): (&PortalShot, Option<&ScopePick>),
    (time, now): (f64, u64),
    rules: &WorldRules,
) -> bool {
    let Some(reach) = far_rules::far_reach(rules) else {
        return false;
    };
    if !far_rules::has_charge(shooter, slot) {
        shots.outcomes.push(Outcome {
            shooter: shooter.id,
            color: shot.color,
            refused: Some(FarRefusal::NoCharge),
        });
        return false;
    }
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
    let direction = (shot.to - shot.from).normalize_or_zero();
    let trace = portal_far::trace(&sight, shot.from, direction).picked(pick);
    if trace.length > reach {
        return false;
    }
    let flies = shots.fire(shooter.id, shot.color, trace, now);
    if flies {
        far_rules::spend_charge(shooter, slot);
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
    let players = &world_map.players;
    world_map
        .far_shots
        .forget_aims(|id| players.contains_key(&id));
    if world_map.far_shots.pending.is_empty() {
        return;
    }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::players::blocks::PORTAL_GUN_REACH;
    use shared::players::game_mode::GameMode;
    use shared::world::portal_far::{trace, Sight};
    use shared::world::{BlockId, FaceDirection, ItemId, ItemStack, ItemType};

    const SHOOTER: PlayerId = 7;

    /// A stone floor at y = 10 around the origin, its chunks loaded if `loaded`.
    fn floor(loaded: bool) -> ChunkMap {
        let mut chunks = ChunkMap::with_loaded_region(IVec3::splat(-48), IVec3::splat(47));
        chunks.fill_box(
            IVec3::new(-12, 10, -12),
            IVec3::new(12, 10, 12),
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
        shots.land(
            &mut chunks,
            100 + 60 * WORLD_TICK_RATIO,
            |_| true,
            |_, _| false,
        );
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
        shots.land(&mut chunks, 60 * WORLD_TICK_RATIO, |_| true, |_, _| false);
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
        shots.land(&mut chunks, 60 * WORLD_TICK_RATIO, |_| true, |_, _| false);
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

    /// Fires by `fire_shot` a far shot of `shooter` from `EYE` straight down onto the floor of
    /// `chunks`, with `pick`, under `rules`: whether it flies.
    fn fire_down(
        shots: &mut FarShots,
        chunks: &ChunkMap,
        shooter: &mut Player,
        pick: Option<ScopePick>,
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
            (&shot, pick.as_ref()),
            (0.0, 0),
            rules,
        )
    }

    /// A far shot fired by `fire_shot` from `EYE` straight down, with `pick`, landed.
    fn fired_with_pick(pick: Option<ScopePick>) -> Option<shared::world::Portal> {
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        let mut shooter = shooter(GameMode::Creative, ItemType::Generic);
        let rules = WorldRules::default();
        assert!(fire_down(&mut shots, &chunks, &mut shooter, pick, &rules));
        shots.land(&mut chunks, 60 * WORLD_TICK_RATIO, |_| true, |_, _| false);
        chunks.portals().get(SHOOTER, PortalColor::Blue).copied()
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
        assert!(fire_down(&mut shots, &chunks, &mut shooter, None, &rules));
        assert_eq!(charges_of(&shooter), 0);
        assert!(refusals(&shots).is_empty());

        let mut shots = FarShots::default();
        assert!(!fire_down(&mut shots, &chunks, &mut shooter, None, &rules));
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
        assert!(fire_down(&mut shots, &chunks, &mut shooter, None, &rules));
        assert!(fire_down(&mut shots, &chunks, &mut shooter, None, &rules));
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
        assert!(fire_down(&mut shots, &chunks, &mut gunner, None, &rules));
        // shorter than the shot
        rules.portal_gun_reach = (length as u32).max(far_rules::NETWORK_REACH + 1) - 1;
        assert!(
            rules.portal_gun_reach as f32 > PORTAL_GUN_REACH,
            "a far reach"
        );
        let mut shots = FarShots::default();
        let mut gunner = shooter(GameMode::Survival, ItemType::Charged { charges: 2 });
        assert!(!fire_down(&mut shots, &chunks, &mut gunner, None, &rules));
        assert!(shots.fired.is_empty() && refusals(&shots).is_empty());
        assert_eq!(charges_of(&gunner), 2);
        // longer than the shot
        rules.portal_gun_reach = length as u32 + 1;
        assert!(fire_down(&mut shots, &chunks, &mut gunner, None, &rules));
        // as near as the near shot: no far shot at all, even in creative
        rules.portal_gun_reach = far_rules::NETWORK_REACH;
        let mut maker = shooter(GameMode::Creative, ItemType::Generic);
        assert!(!fire_down(&mut shots, &chunks, &mut maker, None, &rules));
    }

    #[test]
    fn a_far_shot_landing_on_a_protected_place_is_refused() {
        let mut chunks = floor(true);
        let mut shots = FarShots::default();
        shots.fire(SHOOTER, PortalColor::Blue, shot_down(&chunks, EYE, 9), 0);
        shots.land(&mut chunks, 60 * WORLD_TICK_RATIO, |_| true, |_, _| true);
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

    /// The top of the floor at the cell `(x, 10, z)`, picked in the scope.
    fn floor_pick(x: i32, z: i32) -> ScopePick {
        let cell = IVec3::new(x, 10, z);
        ScopePick {
            cell,
            face: FaceDirection::PlusY,
            hit: cell.as_vec3() + Vec3::new(0.5, 1.0, 0.5),
            direction: Vec3::NEG_Y,
        }
    }

    #[test]
    fn a_far_shot_lands_on_the_face_its_scope_picked_near_its_end() {
        let traced = fired_with_pick(None).expect("a portal under the shot");
        let near = |portal: &shared::world::Portal, cell: IVec3| {
            portal
                .cells()
                .any(|at| (at - cell).abs().max_element() <= 1)
        };
        // some blocks aside, within the reach of a pick
        let aside = IVec3::new(-6, 10, -8);
        assert!(!near(&traced, aside), "{traced:?}");
        let picked = fired_with_pick(Some(floor_pick(aside.x, aside.z))).expect("a portal");
        assert!(near(&picked, aside), "{picked:?}");
    }

    #[test]
    fn a_face_picked_far_from_the_end_of_the_shot_is_ignored() {
        let traced = fired_with_pick(None);
        let far = portal_far::PICK_REACH as i32 + 8;
        assert_eq!(fired_with_pick(Some(floor_pick(far, far))), traced);
    }

    #[test]
    fn a_scope_looks_at_one_place_moves_no_faster_than_its_interval_and_goes_when_closed() {
        let chunks = ChunkMap::default();
        let mut shots = FarShots::default();
        let here = Vec3::new(3000.5, 64.0, 0.5);
        let there = here + Vec3::X * 100.0;
        assert!(shots.reaches(&chunks).is_empty());
        shots.aim(SHOOTER, Some(here), 0);
        let chunk = shots.aim_of(SHOOTER).unwrap();
        assert_eq!(chunk, shared::world::world_position_to_chunk_position(here));
        assert_eq!(shots.reaches(&chunks).len(), 1, "one place a player");
        // too soon, it stays; then it moves
        shots.aim(SHOOTER, Some(there), AIM_INTERVAL_TICKS - 1);
        assert_eq!(shots.aim_of(SHOOTER), Some(chunk));
        shots.aim(SHOOTER, Some(there), AIM_INTERVAL_TICKS);
        assert_ne!(shots.aim_of(SHOOTER), Some(chunk));
        assert_eq!(shots.reaches(&chunks).len(), 1);
        // a point that is no number changes nothing
        shots.aim(SHOOTER, Some(Vec3::NAN), 10 * AIM_INTERVAL_TICKS);
        assert!(shots.aim_of(SHOOTER).is_some());
        // closed, or its player gone, nothing is kept there
        shots.aim(SHOOTER, None, 10 * AIM_INTERVAL_TICKS);
        assert_eq!(shots.aim_of(SHOOTER), None);
        assert!(shots.reaches(&chunks).is_empty());
        shots.aim(SHOOTER, Some(here), 0);
        shots.forget_aims(|_| false);
        assert!(shots.reaches(&chunks).is_empty());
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
        shots.land(&mut chunks, 60 * WORLD_TICK_RATIO, |_| false, |_, _| false);
        assert!(chunks.portals().is_empty());
        assert!(!shots.flies(SHOOTER));
    }
}
