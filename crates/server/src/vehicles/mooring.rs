//! The mooring lines on the server (`shared::vehicles::mooring`, `docs/rfcs/ship-modules.md`,
//! Harbour). A player holding a mooring line uses it on a boat, where it is made fast, then on a
//! bollard or a buoy within a line's reach: the boat is moored (`use_line`). Used again on either
//! end, or on the post empty-handed, it is cast off and taken back. The physics holds each boat by
//! its lines (`pull`). A line whose post is broken, whose cleat is gone, or that a boat carried far
//! past its length parts, and drops where its post was (`mooring_system`).

use std::collections::{HashMap, HashSet};

use bevy::math::{IVec3, Vec3};
use bevy::prelude::*;
use bevy_renet::RenetServer;
use shared::messages::{NetworkAction, PlayerFrameInput, PlayerId};
use shared::players::blocks::{aim, aim_camera, held_item};
use shared::players::Player;
use shared::vehicles::mooring::{
    cleat_at, cleat_point, is_post, length_for, post_point, tension, Mooring, Note, MOST_LINES,
    PARTS_AT,
};
use shared::vehicles::msg::ShipMsg;
use shared::vehicles::{aboard, building, Vehicle, VehicleId, VehiclePose};
use shared::world::{stack, ChunkMap, ItemId};

use crate::world::data::ServerWorldMap;
use crate::world::dropped_items::DroppedItems;

/// The lines being made fast, and what their players are to be told.
#[derive(Default)]
pub struct Lines {
    /// The cleat each player made a line fast to, its post to come.
    pending: HashMap<PlayerId, (VehicleId, IVec3)>,
    /// The players whose right button was down at their last input: a line is used once a press.
    held: HashSet<PlayerId>,
    /// What to tell each player of the lines it used.
    told: Vec<(PlayerId, Note)>,
    /// How many world ticks in a row each line, by its vehicle, cleat and post, did not hold.
    strikes: HashMap<(VehicleId, IVec3, IVec3), u32>,
}

/// How many world ticks in a row a line does not hold before it parts: a chunk loads a moment
/// before the saved maps of a pack are laid into it (`lay_maps_system`), the bollards with them.
const PARTS_AFTER: u32 = 5;

impl Lines {
    /// What the players are to be told, taken.
    pub fn take_told(&mut self) -> Vec<(PlayerId, Note)> {
        std::mem::take(&mut self.told)
    }
}

/// What a click of `player` with `input` aims at, for a line: a cell of a boat, nearer than the
/// world, or a post of the world.
enum Aimed {
    Cleat(VehicleId, IVec3),
    Post(IVec3),
}

fn aimed(player: &Player, input: &PlayerFrameInput, chunks: &ChunkMap) -> Option<Aimed> {
    // the boat near the player as the server has it, whatever the client named
    let framed = PlayerFrameInput {
        deck_frame: aboard::frame_for(player, chunks),
        ..input.clone()
    };
    if let Some(frame) = building::aims_at_grid(player, chunks, &framed) {
        let vehicle = chunks.vehicles().get(frame.vehicle)?;
        let cell = building::aimed_at(player, vehicle, &framed)?;
        return Some(Aimed::Cleat(frame.vehicle, cell));
    }
    let camera = aim_camera(player, input);
    let target = aim(chunks, &camera, &player.position, input.view_mode, None)?;
    let post = target.position;
    chunks
        .get_block(post)
        .is_some_and(|block| is_post(block.id))
        .then_some(Aimed::Post(post))
}

/// The lines made fast to the post at `post`: each by its vehicle and its rank.
fn lines_to(chunks: &ChunkMap, post: IVec3) -> Vec<(VehicleId, Mooring)> {
    chunks
        .vehicles()
        .iter()
        .flat_map(|(id, vehicle)| vehicle.moorings.iter().map(move |line| (id, *line)))
        .filter(|(_, line)| line.post == post)
        .collect()
}

/// Gives `player` a line back, in Survival: in its inventory, or at its feet when full.
fn give_back(player: &mut Player, items: &mut DroppedItems, lines: u32) {
    if player.game_mode.is_creative() || lines == 0 {
        return;
    }
    let stack = stack(ItemId::MooringLine, lines);
    let left = player.inventory.add_item_to_inventory(stack);
    if left > 0 {
        let drops = vec![(ItemId::MooringLine, left)];
        crate::mob::combat::drop_loot(items, drops, player.position);
    }
}

/// A right click of `player` with a mooring line, or empty-handed on a post that holds lines:
/// makes a line fast to a boat, moors it to a post, or casts it off (see the module). Returns
/// whether the click went to a line, which then goes to nothing else.
pub fn use_line(
    player: &mut Player,
    input: &PlayerFrameInput,
    chunks: &mut ChunkMap,
    lines: &mut Lines,
    items: &mut DroppedItems,
) -> bool {
    if !input.is_pressed(NetworkAction::RightClick) || player.is_dead() {
        lines.held.remove(&player.id);
        return false;
    }
    let held = held_item(player, input);
    let holds_line = held == Some(ItemId::MooringLine);
    if held.is_some() && !holds_line {
        return false;
    }
    let Some(aimed) = aimed(player, input, chunks) else {
        return false;
    };
    // empty-handed, only a post that holds lines is used
    if !holds_line && !matches!(&aimed, Aimed::Post(post) if !lines_to(chunks, *post).is_empty()) {
        return false;
    }
    if !lines.held.insert(player.id) {
        return true;
    }
    let creative = player.game_mode.is_creative();
    let note = match aimed {
        Aimed::Cleat(id, cell) => {
            let Some(vehicle) = chunks.vehicles_mut().get_mut(id) else {
                return true;
            };
            if let Some(rank) = vehicle.moorings.iter().position(|line| line.cleat == cell) {
                vehicle.moorings.remove(rank);
                lines.pending.remove(&player.id);
                give_back(player, items, 1);
                Note::CastOff
            } else if vehicle.moorings.len() >= MOST_LINES {
                Note::Full
            } else {
                lines.pending.insert(player.id, (id, cell));
                Note::Fast
            }
        }
        Aimed::Post(post) => {
            let cleat = lines
                .pending
                .get(&player.id)
                .copied()
                .filter(|_| holds_line);
            let ready = cleat.and_then(|(id, cell)| {
                let vehicle = chunks.vehicles().get(id)?;
                vehicle.block(cell)?;
                let length = length_for(cleat_point(vehicle, cell), post_point(chunks, post));
                Some((id, cell, length))
            });
            match ready {
                Some((id, cell, Some(length))) => {
                    let vehicle = chunks.vehicles_mut().get_mut(id).expect("just found");
                    lines.pending.remove(&player.id);
                    // another player may have moored it since the cleat was clicked
                    if vehicle.moorings.len() >= MOST_LINES {
                        Note::Full
                    } else {
                        vehicle.moorings.push(Mooring {
                            cleat: cell,
                            post,
                            length,
                        });
                        if !creative {
                            player
                                .inventory
                                .remove_item_from_stack(input.hotbar_slot, 1);
                        }
                        Note::Moored
                    }
                }
                Some((_, _, None)) => Note::TooFar,
                None => {
                    lines.pending.remove(&player.id);
                    let tied = lines_to(chunks, post);
                    if tied.is_empty() {
                        Note::NoBoat
                    } else {
                        for (id, line) in &tied {
                            if let Some(vehicle) = chunks.vehicles_mut().get_mut(*id) {
                                vehicle.moorings.retain(|other| other != line);
                            }
                        }
                        give_back(player, items, tied.len() as u32);
                        Note::CastOff
                    }
                }
            }
        }
    };
    lines.told.push((player.id, note));
    true
}

/// The pull of the lines of `vehicle` on its body at `pose`, its centre of mass at `centre`, of
/// `mass`, moving at `velocity` and turning at `spin`: the force and its torque about the centre.
pub fn pull(
    vehicle: &Vehicle,
    chunks: &ChunkMap,
    pose: VehiclePose,
    centre: Vec3,
    (velocity, spin): (Vec3, Vec3),
    mass: f32,
) -> (Vec3, Vec3) {
    let mut force = Vec3::ZERO;
    let mut torque = Vec3::ZERO;
    for line in &vehicle.moorings {
        let at = cleat_at(&pose, line.cleat);
        let moving = velocity + spin.cross(at - centre);
        let pull = tension(line.length, at, post_point(chunks, line.post), moving, mass);
        force += pull;
        torque += (at - centre).cross(pull);
    }
    (force, torque)
}

/// Whether the line of `vehicle` holds: its post still a post (or out of the loaded world), its
/// cleat still a block, and not carried far past its length.
fn holds(vehicle: &Vehicle, chunks: &ChunkMap, line: &Mooring) -> bool {
    if let Some(block) = chunks.get_block(line.post) {
        if !is_post(block.id) {
            return false;
        }
    } else if chunks.is_chunk_loaded(shared::world::global_block_to_chunk_pos(&line.post)) {
        // the chunk is there, the post is not: air
        return false;
    }
    if vehicle.block(line.cleat).is_none() {
        return false;
    }
    let span = cleat_point(vehicle, line.cleat).distance(post_point(chunks, line.post));
    span <= line.length + PARTS_AT
}

/// Parts the lines that have not held (`holds`) for `PARTS_AFTER` world ticks, counted in
/// `strikes`, each dropped where its post was. Returns where they fell.
fn part_lines(
    chunks: &mut ChunkMap,
    strikes: &mut HashMap<(VehicleId, IVec3, IVec3), u32>,
) -> Vec<Vec3> {
    let mut parted: Vec<(VehicleId, Mooring)> = Vec::new();
    let mut struck = HashMap::new();
    for (id, vehicle) in chunks.vehicles().iter() {
        for line in &vehicle.moorings {
            if holds(vehicle, chunks, line) {
                continue;
            }
            let key = (id, line.cleat, line.post);
            let count = strikes.get(&key).copied().unwrap_or(0) + 1;
            if count >= PARTS_AFTER {
                parted.push((id, *line));
            } else {
                struck.insert(key, count);
            }
        }
    }
    *strikes = struck;
    let mut fell = Vec::new();
    for (id, line) in parted {
        let at = line.post.as_vec3() + Vec3::splat(0.5);
        if let Some(vehicle) = chunks.vehicles_mut().get_mut(id) {
            vehicle.moorings.retain(|other| *other != line);
        }
        fell.push(at);
    }
    fell
}

/// At each world tick: the lines that no longer hold part, dropped where their post was (but in
/// a Creative world); the players are told what their lines did; a line made fast to a boat that
/// is gone, or by a player who left, is forgotten.
pub fn mooring_system(mut world_map: ResMut<ServerWorldMap>, mut server: ResMut<RenetServer>) {
    let map = &mut *world_map;
    let any_line = map
        .chunks
        .vehicles()
        .iter()
        .any(|(_, vehicle)| !vehicle.moorings.is_empty());
    if any_line {
        let fell = part_lines(&mut map.chunks, &mut map.mooring_lines.strikes);
        if !map.game_mode.is_creative() {
            for at in fell {
                let drops = vec![(ItemId::MooringLine, 1)];
                crate::mob::combat::drop_loot(&mut map.dropped_items, drops, at);
            }
        }
    }
    let lines = &mut map.mooring_lines;
    let (players, vehicles) = (&map.players, map.chunks.vehicles());
    lines
        .pending
        .retain(|player, (id, _)| players.contains_key(player) && vehicles.contains(*id));
    lines.held.retain(|player| players.contains_key(player));
    for (player, note) in lines.take_told() {
        super::ships::send(&mut server, player, &ShipMsg::Mooring(note));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::command::prefab_blocks;
    use crate::vehicles::physics::{step, VehiclePhysics};
    use bevy::math::Quat;
    use shared::players::game_mode::GameMode;
    use shared::vehicles::mooring::LONGEST;
    use shared::vehicles::naval::sea_wind;
    use shared::vehicles::Controls;
    use shared::world::solar::PlanetClock;
    use shared::world::{BlockData, BlockDirection, BlockId};

    const WATER_TOP: i32 = 9;
    const BOAT: VehicleId = VehicleId(1);

    /// A sea of 128 by 128, with a bollard on a stone pillar at `post`, if any.
    fn sea(post: Option<IVec3>) -> ChunkMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-64, -16, -64), IVec3::new(63, 47, 63));
        chunks.fill_box(
            IVec3::new(-64, -4, -64),
            IVec3::new(63, -1, 63),
            BlockId::Stone,
        );
        chunks.fill_box(
            IVec3::new(-64, 0, -64),
            IVec3::new(63, WATER_TOP, 63),
            BlockId::Water,
        );
        if let Some(post) = post {
            chunks.fill_box(post.with_y(0), post - IVec3::Y, BlockId::Stone);
            chunks.set_block(
                post,
                BlockData::new(BlockId::Bollard, BlockDirection::Front),
            );
        }
        chunks.take_changed_blocks();
        chunks
    }

    fn prefab(name: &str) -> Vehicle {
        let mut boat = Vehicle::from_blocks(
            prefab_blocks(name),
            VehiclePose::at(Vec3::new(0.0, 10.0, 0.0)),
        );
        boat.fuel = shared::vehicles::fuel::MAX_FUEL;
        boat
    }

    fn ticks(chunks: &mut ChunkMap, physics: &mut VehiclePhysics, from: u64, count: u64) {
        for tick in from..from + count {
            step(physics, chunks, tick);
        }
    }

    fn centre(chunks: &ChunkMap) -> Vec3 {
        chunks.vehicles().get(BOAT).unwrap().centre_of_mass()
    }

    /// The cell of `vehicle` open on top whose cleat is nearest the post at `post`.
    fn nearest_cleat(vehicle: &Vehicle, chunks: &ChunkMap, post: IVec3) -> IVec3 {
        let at = post_point(chunks, post);
        vehicle
            .blocks()
            .map(|(cell, _)| cell)
            .filter(|cell| vehicle.block(*cell + IVec3::Y).is_none())
            .min_by(|a, b| {
                let (a, b) = (cleat_point(vehicle, *a), cleat_point(vehicle, *b));
                a.distance(at).total_cmp(&b.distance(at))
            })
            .unwrap()
    }

    /// Moors the boat to `post` from its nearest cleat: the line.
    fn moor(chunks: &mut ChunkMap, post: IVec3) -> Mooring {
        let vehicle = chunks.vehicles().get(BOAT).unwrap();
        let cleat = nearest_cleat(vehicle, chunks, post);
        let length = length_for(cleat_point(vehicle, cleat), post_point(chunks, post))
            .expect("within a line's reach");
        let line = Mooring {
            cleat,
            post,
            length,
        };
        let boat = chunks.vehicles_mut().get_mut(BOAT).unwrap();
        boat.moorings.push(line);
        line
    }

    /// How a run of a boat went.
    struct Run {
        /// Its centre of mass at the start and at the end.
        from: Vec3,
        to: Vec3,
        /// Its speed at the end.
        speed: f32,
        /// Its line, if moored, and how far its cleat is from its post at the end.
        line: Option<(Mooring, f32)>,
    }

    /// Runs the boat `name` for ten seconds under `controls`, at the still time `clock` of the
    /// world, after it settled on the water; moored first to a bollard `behind` blocks behind it
    /// against the way it goes, if any (`way`: where it goes unmoored).
    fn run(name: &str, controls: Controls, clock: u64, moored: Option<(Vec3, f32)>) -> Run {
        let post = moored.map(|(way, behind)| {
            let at = Vec3::new(0.0, 10.0, 0.0) - way.with_y(0.0).normalize() * behind;
            at.floor().as_ivec3().with_y(WATER_TOP + 1)
        });
        let mut chunks = sea(post);
        chunks.set_planet_clock(PlanetClock::Still(clock));
        chunks.vehicles_mut().insert(BOAT, prefab(name));
        let mut physics = VehiclePhysics::default();
        ticks(&mut chunks, &mut physics, 0, 180);
        if let Some(post) = post {
            moor(&mut chunks, post);
        }
        let from = centre(&chunks);
        chunks.vehicles_mut().get_mut(BOAT).unwrap().controls = controls;
        ticks(&mut chunks, &mut physics, 180, 600);
        let vehicle = chunks.vehicles().get(BOAT).unwrap();
        let line = vehicle.moorings.first().map(|line| {
            let span = cleat_point(vehicle, line.cleat).distance(post_point(&chunks, line.post));
            (*line, span)
        });
        Run {
            from,
            to: vehicle.centre_of_mass(),
            speed: vehicle.velocity.length(),
            line,
        }
    }

    /// Runs the boat `name` under `controls` unmoored, then moored behind where it went, and
    /// checks that its line holds it: within its reach, still, far nearer than it went loose.
    fn holds_against(name: &str, controls: Controls, clock: u64) {
        let loose = run(name, controls, clock, None);
        let away = loose.to - loose.from;
        assert!(
            away.length() > LONGEST,
            "{name}: loose, it goes away: {away}"
        );
        let held = run(name, controls, clock, Some((away, 12.0)));
        let (line, span) = held.line.expect("still moored");
        assert!(
            span < line.length + 1.0,
            "{name}: its line holds it within reach: {span} for {}",
            line.length
        );
        assert!(
            (held.to - held.from).length() < away.length() / 3.0,
            "{name}: held, not gone"
        );
        assert!(
            held.speed < 0.5,
            "{name}: held still, not jerked about: {}",
            held.speed
        );
    }

    /// The bug caught: a line that lets its boat go under full throttle, or that throws it about
    /// on its end.
    #[test]
    fn a_moored_motorboat_stays_within_its_lines_reach_under_full_throttle() {
        let ahead = Controls {
            forward: 1.0,
            ..Controls::IDLE
        };
        holds_against("motorboat", ahead, 0);
    }

    /// The bug caught: a line that does not hold a boat against the wind in its sails.
    #[test]
    fn a_moored_schooner_stays_within_its_lines_reach_with_the_wind_in_its_sails() {
        // the wind across its course, on which it sails fastest
        let clock = (0..2_000_000u64)
            .step_by(5)
            .find(|time| sea_wind(*time as f64).0.dot(Vec3::X) > 0.999)
            .expect("the wind blows every way in turn");
        let sails = Controls {
            forward: 1.0,
            ..Controls::IDLE
        };
        holds_against("schooner", sails, clock);
    }

    /// The bug caught: a boat whose lines are lost, or no longer hold it, after a save and a
    /// load.
    #[test]
    fn a_line_saved_and_loaded_back_holds_its_boat_again() {
        use crate::world::block_numbers::SavedNumbers;
        let ahead = Controls {
            forward: 1.0,
            ..Controls::IDLE
        };
        let loose = run("motorboat", ahead, 0, None);
        let way = (loose.to - loose.from).with_y(0.0).normalize();
        let post = (Vec3::new(0.0, 10.0, 0.0) - way * 12.0)
            .floor()
            .as_ivec3()
            .with_y(WATER_TOP + 1);
        let mut chunks = sea(Some(post));
        chunks.vehicles_mut().insert(BOAT, prefab("motorboat"));
        let mut physics = VehiclePhysics::default();
        ticks(&mut chunks, &mut physics, 0, 180);
        let line = moor(&mut chunks, post);

        let tmp = tempfile::tempdir().unwrap();
        let numbers = SavedNumbers::open(None, None);
        crate::vehicles::save::save_vehicles(Some(tmp.path()), &chunks, &numbers.blocks);
        let mut loaded = sea(Some(post));
        crate::vehicles::save::load_vehicles(tmp.path(), &mut loaded, &numbers.blocks).unwrap();
        let boat = loaded.vehicles_mut().get_mut(BOAT).expect("loaded");
        assert_eq!(boat.moorings, vec![line]);
        let from = boat.centre_of_mass();
        boat.controls = ahead;
        let mut physics = VehiclePhysics::default();
        ticks(&mut loaded, &mut physics, 0, 600);
        let boat = loaded.vehicles().get(BOAT).unwrap();
        let span = cleat_point(boat, line.cleat).distance(post_point(&loaded, post));
        assert!(
            span < line.length + 1.0,
            "held within reach: {span} for {}",
            line.length
        );
        assert!((boat.centre_of_mass() - from).length() < LONGEST);
    }

    /// The bug caught: a line still holding a boat to a bollard broken, or never dropped.
    #[test]
    fn a_line_parts_once_its_bollard_is_broken_and_falls_where_it_was() {
        let post = IVec3::new(8, WATER_TOP + 1, 0);
        let mut chunks = sea(Some(post));
        let mut boat = prefab("motorboat");
        let cleat = boat.blocks().next().unwrap().0;
        boat.moorings.push(Mooring {
            cleat,
            post,
            length: LONGEST,
        });
        chunks.vehicles_mut().insert(BOAT, boat);
        let mut strikes = HashMap::new();
        let moored = |chunks: &ChunkMap| !chunks.vehicles().get(BOAT).unwrap().moorings.is_empty();
        for _ in 0..PARTS_AFTER * 2 {
            assert!(part_lines(&mut chunks, &mut strikes).is_empty());
        }
        assert!(moored(&chunks), "a line to a bollard holds");
        chunks.remove_block(post);
        let mut fell = Vec::new();
        for _ in 0..PARTS_AFTER {
            assert!(moored(&chunks), "not parted before it was missed a while");
            fell.extend(part_lines(&mut chunks, &mut strikes));
        }
        assert!(!moored(&chunks), "parted");
        assert_eq!(fell.len(), 1);
        assert!(
            fell[0].distance(post.as_vec3()) < 1.0,
            "fell where its post was"
        );
    }

    /// Ann, in Survival, with `lines` mooring lines in her first slot.
    fn ann(lines: u32) -> Player {
        let mut player = Player::new(1, "Ann".into(), Vec3::ZERO, Transform::default());
        player.game_mode = GameMode::Survival;
        player
            .inventory
            .inner
            .insert(0, shared::world::stack(ItemId::MooringLine, lines));
        player
    }

    fn lines_held(player: &Player) -> u32 {
        player.inventory.inner.get(&0).map_or(0, |stack| stack.nb)
    }

    /// Ann's right click from a little above `at`, looking down at it, with her slot `slot`.
    fn click(
        player: &mut Player,
        chunks: &mut ChunkMap,
        lines: &mut Lines,
        at: Vec3,
        slot: u32,
    ) -> Option<Note> {
        let eye = at + Vec3::Y * 1.5;
        player.position = eye - Vec3::Y * 1.6;
        let input = PlayerFrameInput {
            inputs: [NetworkAction::RightClick].into(),
            camera: Transform::from_translation(eye)
                .with_rotation(Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::NEG_Y)),
            hotbar_slot: slot,
            ..Default::default()
        };
        let mut items = DroppedItems::default();
        assert!(use_line(player, &input, chunks, lines, &mut items));
        // the button let go, for the next click
        use_line(
            player,
            &PlayerFrameInput::default(),
            chunks,
            lines,
            &mut items,
        );
        let told = lines.take_told();
        assert!(told.len() <= 1);
        told.first().map(|(_, note)| *note)
    }

    /// The bugs caught: a line that does not moor, one taken for nothing, one that cannot be
    /// cast off or is not given back, a boat moored to a post past a line's reach.
    #[test]
    fn a_line_made_fast_to_a_boat_then_to_a_bollard_moors_it_and_is_cast_off_and_taken_back() {
        let near = IVec3::new(6, WATER_TOP + 1, 0);
        let far = IVec3::new(-40, WATER_TOP + 1, 0);
        let mut chunks = sea(Some(near));
        chunks.fill_box(far.with_y(0), far - IVec3::Y, BlockId::Stone);
        chunks.set_block(far, BlockData::new(BlockId::Bollard, BlockDirection::Front));
        chunks.vehicles_mut().insert(BOAT, prefab("motorboat"));
        let mut physics = VehiclePhysics::default();
        ticks(&mut chunks, &mut physics, 0, 120);
        let vehicle = chunks.vehicles().get(BOAT).unwrap();
        let cleat = nearest_cleat(vehicle, &chunks, near);
        let on_cleat = cleat_point(vehicle, cleat) - Vec3::Y * 0.1;
        let on_post = |post: IVec3| post.as_vec3() + Vec3::new(0.5, 0.5, 0.5);
        let mut player = ann(2);
        let mut lines = Lines::default();
        let moorings = |chunks: &ChunkMap| chunks.vehicles().get(BOAT).unwrap().moorings.clone();

        // on a post with no boat first: nothing
        let told = click(&mut player, &mut chunks, &mut lines, on_post(near), 0);
        assert_eq!(told, Some(Note::NoBoat));
        // made fast to the boat, then to a post past a line's reach: refused
        let told = click(&mut player, &mut chunks, &mut lines, on_cleat, 0);
        assert_eq!(told, Some(Note::Fast));
        let told = click(&mut player, &mut chunks, &mut lines, on_post(far), 0);
        assert_eq!(told, Some(Note::TooFar));
        assert!(moorings(&chunks).is_empty());
        assert_eq!(lines_held(&player), 2, "no line taken for nothing");
        // then to the bollard near: moored, a line taken
        let told = click(&mut player, &mut chunks, &mut lines, on_post(near), 0);
        assert_eq!(told, Some(Note::Moored));
        let moored = moorings(&chunks);
        assert_eq!(moored.len(), 1);
        assert_eq!((moored[0].cleat, moored[0].post), (cleat, near));
        assert_eq!(lines_held(&player), 1);
        // empty-handed on the bollard: cast off, given back
        let told = click(&mut player, &mut chunks, &mut lines, on_post(near), 5);
        assert_eq!(told, Some(Note::CastOff));
        assert!(moorings(&chunks).is_empty());
        assert_eq!(lines_held(&player), 2);
    }

    /// The bug caught: a boat held by more lines than it takes, two players each making one fast
    /// while there was room for one.
    #[test]
    fn two_players_moor_a_boat_with_no_more_lines_than_it_takes() {
        let post = IVec3::new(6, WATER_TOP + 1, 0);
        let mut chunks = sea(Some(post));
        let mut boat = prefab("motorboat");
        boat.moorings = (1..MOST_LINES as i32)
            .map(|line| Mooring {
                cleat: IVec3::NEG_Y * line,
                post,
                length: LONGEST,
            })
            .collect();
        chunks.vehicles_mut().insert(BOAT, boat);
        let vehicle = chunks.vehicles().get(BOAT).unwrap();
        let cleat = nearest_cleat(vehicle, &chunks, post);
        let on_cleat = cleat_point(vehicle, cleat) - Vec3::Y * 0.1;
        let on_post = post.as_vec3() + Vec3::splat(0.5);
        let mut bob = ann(1);
        bob.id = 2;
        let mut players = [ann(1), bob];
        let mut lines = Lines::default();
        for player in &mut players {
            let told = click(player, &mut chunks, &mut lines, on_cleat, 0);
            assert_eq!(told, Some(Note::Fast));
        }
        let told = players
            .each_mut()
            .map(|player| click(player, &mut chunks, &mut lines, on_post, 0));
        assert_eq!(told, [Some(Note::Moored), Some(Note::Full)]);
        let boat = chunks.vehicles().get(BOAT).unwrap();
        assert_eq!(boat.moorings.len(), MOST_LINES);
        assert_eq!(players.map(|player| lines_held(&player)), [0, 1]);
    }
}
