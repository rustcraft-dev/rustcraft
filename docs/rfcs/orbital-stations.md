# Orbital stations, wave 1: the Core

Status: built 2026-12-17 on `feat/orbital-bases` (lots L1 to L4); proposed and accepted by the
owner the same day.

The study "Bâtir en orbite" (French artifact: https://claude.ai/artifact/GUwomVAECjTvxAWsaEbZgg)
proposes stations that really go around the Earth, as big as one likes, built with every block of
the game. The owner took all its recommendations (D1–D8). This RFC is its first wave, **the
Core**: found a station, put it on an orbit, see it from everywhere. Waves 2 to 5 (living aboard,
the space elevator, satellites, crafts of the weightless) wait for the owner's word after playing
this one.

Follows `solar-system.md` (frames, crossings) and `round-earth.md`.

## 1. A station is a planet without ground (D1)

The blocks of a chunk map do not move. A planet keeps its blocks at a fixed **home** of the map and
its frame goes around (`solar-system.md`, 1). A station does the same:

- its blocks lie in an **alcove** (*alvéole*), a fixed box of the map;
- its frame goes on an orbit around the Earth;
- one comes into it as one lands on a moving moon: a crossing that keeps the place in space and
  the motion seen from there.

Inside, it is the ordinary world: chests, furnaces, machines, crops, power, signal, the Architect
mode. No cap of 4 096 blocks as for a vehicle (`MAX_VEHICLE_BLOCKS`).

Rejected: blocks left still in the open space (A of the study: the moon sweeps them, no fixed
orbit over a base, the open space does not wait for its chunks), and a station that is a vehicle
(C: 4 096 blocks, 128 a side, and all that does not exist aboard a vehicle).

## 2. Alcoves

| | |
|---|---|
| What one may build in | a cube of 512 blocks, ±256 around the alcove's middle (`STATION_BUILD`) |
| Domain (where one comes into its frame from space) | a ball of radius 450 around that middle (`STATION_DOMAIN`): it holds the cube, and 194 blocks over a face |
| Its frame in the map (`holds`) | the cube ±(450 + `SLACK`) around the middle |
| Middles | y 3 500; x and z on a grid of pitch 1 040, from −12 480 to +12 480: 25 × 25 = 625 alcoves (as built: the middle of the block at `(x·1040, 3500, z·1040)`, the cube its cells `−256..=+255` around it) |

The boxes lie between the Earth's ceiling (+16) and the floor of the open space (4 800), where
`Solar::check` already takes homes, over the y band of the planets' homes (2 560–2 912): no frame
meets another. Every coordinate stays under the f32 limit the round Earth keeps (±16 384).

An alcove's chunks are not open (`Solar::is_open`): they load, save and are waited for as the
ground's. The worldgen leaves them empty, flat or round world alike.

As built (L1): an alcove whose box meets the home of a planet is skipped (`Solar::alcove_fits`):
none does in the system of the pack `space`, but a pack may hang a planet there.

## 3. Orbits (D2, D3)

The Earth pulls nothing in the open space, so a station's orbit is written, not simulated.

- **Low** (*basse*) and **polar** (*polaire*): a circle around the Earth's middle through the
  place where the station was founded, `Orbit` of `solar.rs`, with
  `period = sidereal day × (r / 3 000)^1.5` (the sidereal day is the Earth's turn, 12/13 of a
  day). The low one takes the plane through that place the least leant on the equator (the
  horizontal plane of space); the polar one the plane through it and the Earth's axis.
- **Fixed** (*fixe*): the station turns with the Earth (`earth_turn`), over the same place of the
  ground, at any height and any latitude (D3: anywhere, not only over the equator). In a world
  whose Earth does not turn (no sun), it stands still.
- A station's frame only moves: its axes are those of space and do not turn
  (`Stance { turn: IDENTITY, spin: ZERO }`). The fixed one does not turn with the ground under it
  in this wave.
- Radius: between the Earth and the belt, with the domain clear of both: from `r − 450 ≥ 1 900`
  (over the highest ground seen from space) to `r + 450 ≤` the belt's inner edge. With the belt of
  the pack `space` (3 700): 2 350 to 3 250. The fixed orbit of the study, 3 000, is in.
  As built (L1): the middle must also be out of the Earth's frame (`r ≥` its shell + 16), which
  changes nothing on a round Earth (shell 2 174) but leaves a flat one, whose frame reaches 3 137
  blocks from its middle, 3 153 to 3 250 (`Solar::station_radii`).
- Two stations may cross: the first in `Solar::stations` takes who comes into both domains. Rare,
  and not refused.

## 4. Frames and crossings

`Frame::Station(usize)` is the rank in `Solar::stations` (`#[serde(default)] stations:
Vec<Station>`).

```rust
pub struct Station {
    pub id: u32,          // stable, never reused in a world
    pub name: String,
    pub alcove: IVec2,    // its cell of the grid; middle = (x·1040, 3500, z·1040)
    pub motion: Motion,   // Circle(Orbit) | Fixed { from: Vec3 } (from the Earth's middle, in
                          // the Earth's turned axes)
    pub founded: u64,     // world tick
}
```

- `frame_of`: Sun, then Space, then the planets' homes, then the stations' alcoves, else Earth.
- `stance(Station)`: at its place, goes at its orbit's velocity (or `spin × place` for a fixed
  one), turn identity, spin zero; still when the clock is (`running`).
- `view(Station)`: `at = place(station, time) + (point − middle)`, `turn` identity: the sky,
  the Earth and the sun drawn from inside, the sunlight and the eclipse of panels, all follow.
- `leaves(Station)`: out of the domain by `HYSTERESIS` → space. `comes_to` from space: inside a
  station's domain (after the Earth's shell) → that station.
- The weight in a station is none; its air none (`vacuum` as in the open space): the air
  generators, rooms, suits, jetpack and boots of `space-living.md` work there unchanged.
- The reach of a station's chunks is that of the declared bodies (`BODY_VERTICAL_REACH`, 16
  chunks up and down) so that a cube of 512 is seen whole from inside.

## 5. The list of stations lives

`Solar` is read once from the worldgen pack and is otherwise still. The stations are added at run
time:

- the server keeps them in `<world>/stations.ron` (missing = none), loads them at opening and
  writes the file when one is founded or renamed;
- it sends the whole list on joining and at each change (`ServerToClientMessage::Stations`, a
  protocol change file); both sides then set `solar.stations` (a new `Arc<Solar>`). As built
  (L1), the solar system of `AuthRegisterResponse` carries them too, since it comes on another
  channel than the `Stations` message, so that a player who joins in a station is never in the
  frame of the Earth for its client;
- the mods' worldgen export `solar` is unchanged; a station in a world whose pack has no solar
  system cannot be founded.

## 6. Founding: the Orbital Core

- **The Orbital Core** (`orbital_core`, pack `space`): a block, crafted in survival (iron, glass,
  copper, a gravity-free recipe: no crystal). Usable.
- Used in the open space (`Frame::Space`, out of the belt, radius in range), it opens **Found a
  station**: a name, the three orbits with their numbers (period, speed, share of shade), and a
  button. Out of range, it says why (too low, too high, not in open space).
- On `StationMsg::Found { core, name, kind }` the server:
  1. takes the free alcove nearest to x, z = 0;
  2. gathers the blocks joined to the core (flood fill, at most 50 000; by a face, an edge or a
     corner as built, L4), refusing if they do not fit in the 512 cube around the core;
  3. moves them, with what they hold (containers, furnaces, power cells, signs: what the
     Architect mode's move carries), by the whole shift `middle − core`; the core lands at the
     middle;
  4. moves by the same shift the anchored vehicles touching them, and every player and vehicle
     within the domain around the core, **keeping their velocity**: all that was still beside the
     core is still beside it in the station;
  5. writes the station, at the tick, with its orbit through the core's place; sends the list.
- Breaking the core does not undo a station. Commands: `/station list`, `/station tp <name>`
  (operators), `/station found <name> <low|polar|fixed>` (operators: founds at the player's
  place with a core, for tests), each argument suggested (command completion rule).

As built (L2, `crates/server/src/world/stations/found.rs`, `crates/client/src/ui/menus/station.rs`):

- The messages are a feature's (`space:stations`, `StationMsg::{Found, Founded, Refused}`), on
  a module `stations` that is always on: a world without a solar system answers `NoSystem`. A
  new `Refusal::TooLarge` says the fill passed 50 000 blocks or left the cube.
- The screen computes the three orbits with `Solar::orbit_figures` (a dry run of
  `found_station`, the period that of the circle or the sidereal day for a fixed one, the shade
  the mean of `eclipse` over one turn), shows the refusal of the orbit chosen and keeps Found
  disabled then; the server judges again. A core out of reach (8 blocks from the eyes) or a
  block that is not a core is dropped without an answer.
- The fill loads the chunks it meets that are not loaded yet; the blocks move with
  `world_edit::apply::move_cells` (blocks, containers, furnaces, power cells). Chunks changed in
  bulk are sent again whole, as the Architect mode does.
- The vehicles moved are those within the domain (by their centre of mass) and the anchored ones
  touching a block moved: `Vehicle::cross` with the shift and no turn, their rapier body set
  again (`VehiclePhysics::moved`). Players decked on one go with it (`aboard::carry`); the others
  within the domain are teleported by the shift, their velocity and gravity given back after the
  teleport (which bumps `teleport_epoch`, so their client takes the new place without a stale
  prediction).
- `/station list` is for operators too, as every command of the solar system. `/station found`
  without a core under the player lays one there. The new name is suggested as the first free
  `station-N`, which the screen also fills in. The answers of the commands are English chat
  lines; the notices of the screen are lang keys (`station.founded`, `station.refused.*`).
- Not moved with the blocks in this wave: mobs, dropped items, portals, ziplines, power lines
  between poles, tracks, and the chests' team marks.

## 7. Seeing stations

- **From afar**: the server keeps a picture of each station, a cell for every 4×4×4 blocks with
  the map colour of the most common solid block there, made again at most every 10 s after a
  change, and sends it to clients (`ServerToClientMessage::StationPicture { id, cells }`). The
  client meshes it and draws it at the station's place as seen from the camera's frame
  (`View::seen`), from space, from the ground (a big station is larger than the moon) and from
  another station, under the same rules as the far planets (`vault_look/far_bodies.rs`). Inside
  its own frame, past its loaded chunks, the picture is not drawn.
- **Maps**: the system map of the Journal and the radar of the minimap show the stations with
  their names; the cockpit can lock one (the flight lock), so that dampeners match its motion and
  the panel gives its distance and closing speed: docking at a station is docking at a still
  one.

As built (L3):

- The message is `StationPicture { id, picture }`, `Picture { palette, cells }`: each cell its
  place in the cube (three bytes) and the rank of its block in the palette; a cell hidden by a
  cell on each of its six sides is left out. "Solid" is a block with a collision box (not air,
  liquids, flowers, torches). The clients colour a cell from the map colour of its block.
- The server makes a picture from the chunks of its cube once a player needs it: the loaded
  ones, the others read from the saved regions of the world; nothing is kept beside
  `stations.ron`. It reads the log of the blocks changed in each world tick before the world's
  broadcast empties it, marks the chunks changed in a cube, and reads them again
  `REMADE_AFTER` (200 world ticks, 10 s) at the earliest after the picture was last made
  (`server::world::station_pictures`).
- The client merges the faces of a colour in a plane and draws none toward a cell the station
  encloses (`vault_look::far_stations`), lit flat by the sun, in the shadow of the Earth and the
  planets (`Solar::sunlight`), and drawn `FARTHER` from the ground as the planets are. A station
  is never drawn from its own frame: entering its domain before its chunks are loaded shows
  nothing of it for a moment.
- `Lock::Station(u16)` is the rank of the station; the panel measures its distance from the
  middle of its alcove. The system map draws a square for each station, pushed off the ball of
  the Earth where it would be lost on it, with its name over it, or under it where another
  name is over it; like a moon's, it is left out where the system is too small to read it
  (`SystemStationLabel`). The minimap draws a square with its name on the ball and on the
  radar (`MinimapStationMark`), not on the plan.

## 8. Lots

1. **L1, live frames**: `Station`, `Motion`, `Frame::Station`, `frame_of`, `stance`, `view`,
   `leaves`, `comes_to`, weight and air, reach; `stations.ron`; the `Stations` message; tests in
   `shared` (crossings both ways keep place and motion, a fixed station stays over its ground) and
   in the server (saved and loaded back, sent on join).
2. **L2, the Core**: block, recipe, screen, `StationMsg::Found`, the move, commands, Codex guide.
3. **L3, seen from afar**: the picture, its mesh and drawing, the maps, the flight lock.
4. **L4, finish**: e2e smoke (found, leave, come back), review pictures, changelog, RFC as built.

As built (L4):

- The blocks that go with the core are those that touch it, or one another, by a face, an edge
  or a corner (26 neighbours), not by a face only: the shapes of the Architect mode (a ring of
  `walls cylinder`, a dome of `hollow sphere`) step from block to block by their edges, and the
  review pictures showed a station founded with its spokes and without its ring, left in the open
  space.
- The smoke test `e2e::stations` founds a station from the screen of a core laid in the open
  space, sees its founder end in its frame on its core, leaves it by `/tp` and comes back by
  `/station tp`. The server test
  `station_pictures::a_station_founded_from_a_core_is_pictured_with_the_blocks_it_took` ties L2
  to L3: the blocks the founding moves are those of the picture.
- The review pictures of a station founded by `/station found` on a ring, spokes, a hub of
  glass and solar panels built by `/fill` (`e2e::solar_look::a_founded_station_…`): on the map,
  from inside, from the open space and from the ground.

Limits found (L4):

- The founding moves blocks only: the mobs, the dropped items, the portals, the ziplines, the
  lines and the tracks of what was built stay where they were.
- A `/setblock` or `/fill` in the open space is refused until a player has loaded its chunk: lay
  a core where you stand, not far ahead.
- Seen from the ground, a station of 80 blocks on a low orbit is a small cross a little bigger
  than a star, and the clouds hide it by day; its picture keeps one cell for 4³ blocks, so the
  thin parts (a ring of one block, the panels) are drawn thicker than they are.
- The far picture of the station is drawn from the camera's frame: in a test that detaches the
  camera from the player (`enter_at`), the map and the sky follow the camera, not the player.

## 9. Wave 2: Living (ordered 2026-12-18)

The owner's word after wave 1: "implémente la vague 2". What makes a station a place to live in
and to build ships at. Three lots.

### L5: large rooms and the gravity generator

- **Large rooms.** In a station's frame a sealed room holds up to 32 768 cells (`MAX_ROOM` stays
  4 096 elsewhere: a room's limit is a function of where it is). The server's fill is spread over
  ticks (a budget of cells a tick, resumed the next), so a hangar does not cost a frame; the air
  of a large room fills at the same rate per generator as a small one (more generators, sooner).
- **The gravity generator** (*générateur d'aplomb*, `gravity_generator`, pack `space`): a powered
  block. Fed, it gives its sealed room the weight of the Earth, **always toward -Y of the map**:
  gravity never turns (owner's rule). It takes 2 kW per 1 000 cells of the room; short of power,
  the weight falls in proportion; unfed, unsealed (a breach) or past 32 768 cells, none.
  Players, mobs, dropped items and falling blocks feel it. Vehicles inside are out of this wave.
- **Prediction.** The client must find the same weight as the server, from what it has: the
  generators' state (power, from the block's `level` as power blocks already do) and the room,
  filled on the client from the generator by `rooms::fill` like the generator's screen does, kept
  until a block of the room or its walls changes. The pull is chosen with the crystals' rule
  (`crystals::select_pull`): a crystal near still wins over a generator.
- Recipe in survival (iron, copper, a battery; no crystal). Codex guide section.

As built (L5):

- **Large rooms.** `rooms::room_limit` gives the most cells of a room filled from a cell:
  `MAX_STATION_ROOM` (32 768) in a station's frame (`Frame::Station`), `MAX_ROOM` (4 096)
  elsewhere, so the air generator's screen and a vehicle's air follow it too. `rooms::Filling` is a
  fill that goes on a budget of cells at a time; `rooms::fill` runs one to its end. The server's
  rooms (`server::world::rooms`) fill `ROOM_CELLS_PER_TICK` (8 192) cells a tick, all rooms
  together, one fill after the other (`Job`), in place of the 8 fills a tick before: a hall of
  32 768 cells takes four ticks. A room being filled again is kept, `pending`: not known (it leaks
  none, takes and gives no air), but breathed as it was; a block changed under a fill not ended
  makes its rooms stale once it ends.
- **The block.** `gravity_generator` (pack `space`) is a block of a pack, so it is known by a new
  behaviour of the content, `behaviour: GravityGenerator`, which gives it the power kind
  `PowerKind::Gravity` (a protocol change: the content and the multimeter's readings carry them).
  Its `power: (watts: 2)` is per cell of its room: 2 kW for 1 000 cells. It faces the player who
  places it; its room is filled from the cell it faces (`rooms::generator_cell`, as an air
  generator's). It does nothing aboard a vehicle (`NotOnVehicles`), and says `NotSealed` on the
  multimeter without a sealed room.
- **How fed.** The power step writes in the three bits `gravity_generator::FED` of its `level`
  how fed it is, in sevenths (`fed_level`: got over asked, rounded down); its weight is that
  share (`weight_of`), on the server as on the clients, which have the block. Its room's cells
  are kept in its power cell (`work`), saved, which its next power step asks for.
- **One rule on both sides.** `gravity_generator::GravityRooms`, in the `ChunkMap`
  (`update_gravity_rooms`), keeps the generators, their rooms and the weight of each cell; it is
  told of the blocks changed (a room is filled again only when a block of it or of its walls
  changes whether it seals, or a side of the generator opens), finds the generators the sides
  look for, and fills with a budget: `CELLS_PER_TICK` (8 192) on the server
  (`server::world::gravity_rooms`, after the rooms, in the module `electricity`), all at once on
  a client (`client::world::gravity_rooms`, which looks for them in the palettes of its chunks
  twice a second). A room filled again keeps its weight until known; one whose fill went into a
  chunk not loaded is not known and keeps the room before, or none.
- **The pull.** `crystals::select_pull`: a lit crystal near wins; else the generator's room, down,
  wherever its weight is heavier than the pull of the place (a body's field, a zone, the world's):
  in a station, where nothing weighs, always. Deviation: not a plain replacement of the world's
  pull, so that a generator short of power on the ground, or near a planet, never makes a body
  lighter there, and the gravity never turns where something pulls another way whole. Two
  generators in one room: the heavier counts, not the sum. `body_pull` (dropped items, arrows,
  mobs) reads it too.
- **Mobs.** Mobs fell with the whole weight of the world everywhere; they now fall with the
  weight of `body_pull` where they stand: in a generator's room as it is fed, and they float where
  nothing weighs (a station, the void of the vault, a weightless zone), as players and items do.
  The game has no falling blocks.
- **Crossing a boundary.** The weight is read at the centre of the body at each step, as in the
  vault, which is enough to change it smoothly in time, but in space it changes at once at the
  boundary of the room (an air curtain of L6, for one walks through no other sealing block),
  where the vault fades over a thousand blocks.
- **Seen.** The generator's front is lit amber while it is fed (`GravityGeneratorFrontLive`, which
  glows); the weight chip of the HUD reads the player's weight, so it shows a half fed room, and
  hides in a room fed whole. Textures drawn by `tools/assetgen/generate_gravity_generator.py`.
- **Tests.** `shared`: `gravity_generator::tests` (a hall of 10 648 cells sealed in a station and
  open on the ground; down and whole when fed, none breached, less half fed; a crystal wins; a
  budgeted fill and one at once agree, the weight kept meanwhile); server:
  `rooms::tests::a_fill_larger_than_a_ticks_budget_…`, `tests/gravity_generator.rs` (what it asks
  grows with its room; a player falls to the floor of a fed room and floats in an unfed one);
  client: `gravity_rooms::tests` (the client's pull is the server's, fed whole, half, breached).

### L6: hangar doors

- **Air curtain in the world**: the `AirCurtain` of the docking ports, made a block one can craft
  and place. Powered, it seals the room (`rooms::seals` already says so) and lets players,
  vehicles, items through; unpowered, it is an opening.
- **Hangar panel** (`hangar_panel`): a full block that, under the signal, retracts (no collision,
  drawn as a slim frame, lets the air through) and comes back when the signal stops; joined panels
  move together, as one door of any size (a flood of joined panels, at most 1 024). With an air
  curtain behind, a hangar holds its air while a ship goes through.
- Texts en + fr, recipes, Codex.

As built (L6, `crates/shared/src/world/hangar.rs`):

- The curtain laid in the world is a block of its own, `hangar_curtain` (`BlockId::HangarCurtain`,
  the item "Air Curtain"), not the `AirCurtain` cell of the modules: that one stays a cell of a
  module, which its module's power drives (`modules::set_curtains`); made an electrical block,
  each cell of every airlock and docking port would have become a device of its ship's network.
  `rooms::seals` reads `LIVE` on both. The new kind of electrical block, `PowerKind::Field`, is
  a consumer of 100 W a block, in the world and aboard (served first aboard, as the air), lit
  (`state::LIVE`) while it gets half of what it asks, by the rule of the cables: it goes out up
  to 5 s after its power fails. The signal stops it, as any consumer. No collision; its outline
  is the whole cell, to break it. Drawn as a cube of the faces `HangarCurtainLive` (lines of
  cyan light running up, 4 frames) while lit, `HangarCurtain` (its frame only) otherwise
  (`tools/assetgen/generate_hangar.py`); the blocks' material is cut out, not blended, so the
  sheet is made faint by its sparse lines rather than by its alpha.
- A panel is a block of the signal (`SignalKind::HangarPanel { open }`): `HangarPanel` (whole)
  and `HangarPanelOpen` (no collision and no outline: a ray goes through an open door, and a
  panel breaks once back). A signal received by any panel of the door (`signal::power_at`)
  retracts it whole; a door of more than 1 024 panels, or that reaches a chunk not loaded, does
  not move. A panel neither gives nor carries power, and holds what is fixed on it either way
  (`signal::holds`), so that the lever of a door stays on it; rams do not push panels. The
  panels change without waking the signal around them, and a door is flooded once a tick at
  most (`SignalSim::doors`).
- A door does not close while a player's box (`SignalContext::bodies`, the server's players
  but spectators) or a colliding block of a vehicle is in a cell it would close; it looks again
  every `CLOSE_RETRY_TICKS` (10). Mobs and dropped items do not hold it.
- Rooms are found again by the server's rooms as for a door: a block whose `seals` changed.
- Recipes: 4 curtains of iron, copper coils, copper wire and glass; 8 panels of iron round an
  electric motor. Codex: the section "Hangars" of the guide of the stations, and both items.

### L7: the shipyard

What wave 1 left untested: vehicles living in a station's frame.

- A vehicle built, spawned or parked in a station is weightless there (no pull, dampeners hold
  it), crosses out of the station into space and back with its velocity (the crossing of
  `solar.rs`), docks at a connector or a docking port placed in the station's blocks, and is
  saved and loaded back in the station.
- The gantry builds a plan inside a station from the chests beside it.
- The cockpit's flight lock takes the station one is in by default when one takes the helm inside
  it.
- Fix what fails. The asteroid tug of the study is moved to wave 5 (the belt port), with the
  crafts of the weightless.

As built (L7):

- Nothing in the server failed: server tests now hold each point
  (`crates/server/src/vehicles/station_tests.rs`: weightless and stopped by the dampeners locked
  to the station; out into space with the station's motion added and back in at its own speed;
  docked at a docking port and at a connector, each laid in the station's blocks and founded as
  its anchored vehicle; saved and loaded back in the station's frame; and, in the gantry's tests,
  a Sparrow built in a station from four chests beside the gantry, its builder far away).
- A connector docks only once its pilot locks it (`links::couple`, the key) while it draws the
  ship: a lock asked before it draws is let go, as it was on the ground.
- The client: taking the helm of a ship in a station's frame sets the cockpit's lock to that
  station (`pilot::station_lock`); one can still let it go or lock another body.
- No end-to-end smoke test: the server tests cover the frame, and the lock's default is a unit
  test of the client.

The wave's smoke test (`e2e::stations::a_station_hall_weighs_…`, in the profile `smoke`): in a
station founded in the sun, a hall of more cells than a room on the ground, under a roof of solar
panels, floats its player until its generator is laid, then holds it on its floor; a lever
retracts its door of panels, and the player walks out through it and the curtain before it,
weightless beyond. Its review pictures: `e2e::solar_look::a_station_hall_…` (ignored). What they
found and fixed:

- A player walking out of a room that weighs into one where nothing does stopped dead at the
  curtain, touching nothing to push off: a walk is no velocity, which a drifter keeps. The first
  step adrift now goes on at the pace the keys walked it (`movement`, `drift`).
- The front of a fed generator was drawn unlit: the looks of the states of electrical blocks were
  made for the engine's blocks only, not those of packs (`meshing::BlockLooks`).
- A live curtain behind a retracted door was not seen from the hall: a transparent block hid the
  faces of any other one beside it, where `is_block_surrounded` already said the same block only.
  The live curtain's lines of light now glow, as a live cable does.

## 10. Left for later waves

Satellites (wave 4), weightless crafts (wave 5). A fixed station that turns with its ground;
moving or renaming a station from the game; a station's owner. The space elevator is wave 3,
section 11.

## 11. Wave 3: The Thread (*le Fil*)

The space elevator of the study, in two lots: **L8**, the thread itself (anchors, the link, its
drawing); **L9**, the cabin that rides it and the cargo docks at its ends.

### L8: the anchors and the cable

A fixed station (`Motion::Fixed`) stays over one place of the ground. An **orbital anchor** is
laid in it, a **ground anchor** on the ground under it, and a cable, the thread, joins them.

- **Two blocks** of the pack `space`: `orbital_anchor` and `ground_anchor`, in the white, orange
  and graphite of the ship modules (`tools/assetgen/generate_thread_anchors.py`). Recipes: the
  ground anchor of iron blocks, obsidian and a diamond; the orbital anchor of an orbital core,
  four diamond blocks and four iron blocks, the price of the whole cable. The study weaves the
  cable of crystal fibre made weightless: wave 5 (the crafts of the weightless) moves that price
  to the fibre, and the anchor costs then what a block costs.
- **One thread per station, one station per ground anchor.** A station keeps its thread,
  `Station::thread: Thread { orbital: Option<IVec3>, ground: Option<IVec3> }`: either end may be
  laid first, and the second one laid **links** the pair. Breaking either end (or anything that
  takes its block away) clears that end: the thread is unlinked until an anchor is laid again.
- **Where an orbital anchor holds**: in the frame of a station (`Frame::Station`), whose motion
  is fixed, which has no orbital anchor yet.
- **Where a ground anchor holds**: in the frame of the Earth, under its ceiling, under the open
  sky (no block with a collision box over it up to the ceiling: the cable crosses no block; a
  chunk not loaded counts as open), within `GROUND_REACH` (32 blocks) across of the column a
  fixed station hangs over (the column under the middle of its alcove), whose station has no
  ground anchor yet. The column under a station is `Solar::ground_under`: on a round Earth the
  column under its way from the middle of the ball (`Sheets::column_under`), the distance taken
  across the edges of the sheets; on a flat one (worlds made before the round Earth) the land is
  wrapped from the square of the ground anchor's own column (`Solar::anchor_of`), as a traveller
  who climbs from there leaves.
- **Refusals** are judged where the block is placed (`players::blocks::place_block`), on the
  client as on the server, so that a refused anchor is never laid nor its item used: the server
  tells the player why (`StationMsg::ThreadRefused(ThreadRefusal)`, lang keys
  `station.thread.refused.*`), at most once a second; without a station over it, the refusal
  names the column under the nearest fixed station. An anchor laid is told
  (`StationMsg::Anchored { name, linked }`). An anchor put by `/setblock`, `/fill` or a mod is a
  block and nothing more: only one a player places is laid.
- **Saved and sent**: the thread is a field of the station, in `stations.ron`
  (`#[serde(default)]`: a file of before has stations without threads) and in the
  `Stations` message (a protocol change). The server writes the file and tells the list at each
  link or unlink.
- **The path** (`Solar::thread_path`), what the cabin of L9 rides: three legs, each in its frame
  and in its map's points, joined end to end where a traveller crosses from one frame to the next
  (`Solar::crossing`): in the Earth's, from the top of the ground anchor straight up to the height
  where one leaves the Earth (`ceiling + HYSTERESIS`); in the open space, from where that climber
  comes out to where the straight line to the orbital anchor enters the station's domain; in the
  station's, from there to the middle of the orbital anchor. Its places in space at a time are
  `Solar::thread_in_space`: the ground anchor's point of the ball, the way out, the orbital
  anchor.
- **Drawn** by every client (`client::world::thread`) as a glowing cable of a few stretched
  boxes, nothing meshed again in a frame: from the Earth's frame, its leg there straight up from
  the ground anchor, then the rest seen as the stations are seen from there (`View::seen`); from
  the open space, a planet or a station, from the point of the ball of the ground anchor to the
  orbital anchor. Each box is as wide as a few pixels at its distance, never less than its
  thickness near, so that the thread reads from afar as a line of light.
- **Commands**: `/station list` tells, for a fixed station, the column it hangs over and its
  thread's ends; `/station unlink <station>` (operators) clears both ends of its thread, its
  anchors left as blocks.

As built (L8, `crates/shared/src/world/solar/station/thread.rs`,
`crates/server/src/world/stations/thread.rs`, `crates/client/src/world/vault_look/threads.rs`):

- The rule is `thread::may_lay(chunks, end, cell)`, read by `place_block` for a block whose name
  is an anchor's (`End::of`): refused, the block is not placed, and `BlockInteractions` (then
  `ActionsOutcome`) carries the refusal, which the server queues for its player
  (`ServerWorldMap::thread_notes`). A placed anchor is queued too (`anchors_laid`); at the next
  world tick `threads_system` (before `stations_system`, which tells the list) judges it again,
  holds its end and tells `Anchored`, or tells why not and leaves a lone block; then it lets go of
  each end whose cell, in a loaded chunk, no longer holds its anchor (`cut_threads`). A refusal
  is told again to its player only after 20 world ticks: an anchor held against the ground is
  placed again at each input.
- `stations.ron` is written at each change of a thread; a thread a station may not keep (on a
  station that goes round, its orbital end out of its cube) is let go when the file is read
  (`Thread::fits`).
- On a flat Earth every square of 2 048 blocks is wrapped from its own middle, so the column a
  station hangs over is the one its founder rose from, in the square it rose from: a station
  founded far round the ball from where its founder left has no column under it within reach.
  New worlds are round, where the column is one.
- On a flat Earth a station's middle is at most a hundred blocks over where one leaves the Earth
  (its orbits from 3 153 to 3 250 blocks from the Earth's middle, against about 3 154), well
  within its domain: a cabin leaves the Earth already inside the station's domain, the leg in the
  open space is of no length, and the station's starts where it leaves.
- The cable: one cuboid mesh and one emissive material (`fog_enabled: false`), 16 boxes for the
  leg in the Earth's frame (cut at the squares of the shares, short near the ground) and 16 for
  each stretch through space, placed again each frame (`draw_threads`), not culled; those placed
  as seen are `Unbent`, those of the leg in the map are bent by the chart. In the Earth's frame,
  16 more join the top of the leg, where the chart draws it, to where the part through space is
  seen. A box is `CORE` (0.3 block) thick near, and 0.0035 of its distance to the camera far off.

Limits (L8):

- Seen from the ground, the part of the cable through space is drawn as the stations are seen
  from there, at the size of space (one of its blocks is 3.5 of the land), and the leg in the
  map at the size of the land, the two joined. On a round Earth both lie in the upright plane of
  the eye and the anchor, so that from anywhere they show as one line, from the anchor up to the
  station; the stretch that joins them goes back down along it, unseen. On a flat Earth, whose
  sky is seen from the top of the ball wherever one stands, the station is seen aside of the
  leg: the cable bends at the top of the leg toward it, the farther the land from its anchor of
  the sky (`Solar::anchor_of`), the more. The review pictures:
  `e2e::solar_look::the_thread_from_the_ground_from_space_and_from_its_cabin` (ignored).
- Only the roof is judged as the anchor is laid: a block built later across the cable does not
  cut it. Mobs, players and ships go through the cable: it is light, and nothing collides with
  it.
- The fixed station's frame does not turn with its ground (section 3): seen from inside it, the
  cable leaves the orbital anchor toward the Earth, a way that goes round once a sidereal day.
- The server and the shared tests hold the rules, the save, the sending and the path; a client
  test holds the boxes of the cable; the end-to-end test of the Thread (L9) lays both anchors as
  a player does.

For L9: the cabin rides `Solar::thread_path(rank, time)`, three `ThreadLeg { frame, from, to }`
in map points, joined where `Solar::crossing` takes a traveller from one frame to the next;
`Solar::thread_in_space` gives the same line in space, and `Solar::earth_point` the place in space
of any point of the land.


### L9: the cabin and the cargo docks

The thread carries players and goods between the ground and the station, through the frames,
with no loading screen.

- **The cabin.** Right-clicking an anchor whose thread is linked (without sneaking: sneaking
  places a block against it, a dock for one) calls a cabin there, which climbs from the ground
  anchor to the orbital anchor or goes down from the orbital anchor to the ground one, along
  `Solar::thread_path`, at about 60 blocks/s: through the Earth's frame, the open space and the
  station's, crossing from one to the next as any traveller does (`Solar::crossing`). It slows
  before each change of frame and as it comes in, and waits at its end until the chunks there
  are known. The players standing on or by the anchor, up to the seats of the cabin, ride along.
  At the other end everyone is set down standing on the floor by the far anchor (or on its top),
  unhurt: the ride counts no fall. Nobody leaves midway: no key moves a rider, who flies,
  glides, swims and climbs nothing on the way, touches no block and breathes the air of the
  cabin.
- **Prediction.** The ride is a movement (`shared::players::cabin::ride_cabin`, run by
  `move_player` before the hold on missing terrain): the client predicts it as it predicts a
  walk, from the cabin in `Footwork` (`Footwork::cabin`, part of the `MovementState` the server
  sends, a protocol change), and the server, which runs the same code, stays authoritative.
- **Seen by everyone.** Each rider is drawn inside a cabin of the colours of the anchors (white
  posts and roof, an orange band, a graphite floor), turned along the thread; the riders of one
  cabin share one.
- **Refusals**: an anchor whose thread has no other end yet (`ThreadRefusal::Unlinked`), or one
  that holds no thread (`ThreadRefusal::NoThread`), takes nobody and tells why (lang keys
  `station.thread.refused.unlinked` and `.no_thread`).
- **The cargo docks.** A block of the pack `space`, `thread_dock` (iron, copper and a chest),
  laid touching an anchor, is a chest of two parts: what its top two rows hold goes along the
  thread, up to 64 items a second each way, into the last row of the docks touching the anchor
  at the other end, which is never sent back. What finds no room there, or no dock, waits. Its
  chunks are saved as any chest's.
- **Out of scope**: vehicles riding the thread. A ship, a car or a rover is not taken into the
  cabin; its driver is not either (`may_board`).

As built (L9, `crates/shared/src/players/cabin.rs`, `crates/server/src/world/stations/cabin.rs`,
`crates/shared/src/world/solar/station/dock.rs`, `crates/server/src/world/stations/docks.rs`,
`crates/client/src/player/cabin.rs`):

- `Cabin { station, ground, orbital, up, leg, seat, along }`: `along` is how far the middle of the
  rider is along the whole path, in blocks of the frames it goes through. Each point of the path
  is one point of space (`Route::in_space`): below the way out, the point of the land
  (`Solar::earth_point`) straight over the ground anchor; above it, the straight line to the
  orbital anchor. It is seen in the map of the frame the rider is in: in the Earth's, the leg up
  from the ground anchor; in the open space, the point itself; in the station's, the point moved
  by where the station is (`middle + point - place`). So a crossing that takes the rider a little
  past the end of a leg (the margin the frames keep) finds the path going on in the next, with no
  jump: the shared test checks that each step of a ride, up and down, on a flat and on a round
  Earth, moves the rider no farther than its speed allows.
- The speed is one function of `along` (`Route::speed`), the same both ways, so that up takes as
  long as down: up to `CABIN_SPEED` (60 blocks/s), at most `CABIN_SLOW` (15 blocks/s) at a change
  of frame and rising from there at `CABIN_ACCEL` (20 blocks/s²), from 2 blocks/s at the ends.
  A ride on the flat test system (about 1 600 blocks) takes about 31 s each way, on the round one
  (about 2 160 blocks) about 41 s.
- Boarding is judged where blocks are used (`players::blocks`, as anchors are laid in L8):
  `cabin::board` takes the rider into the first seat, from the top of the ground anchor or from
  2 blocks short of the orbital anchor's middle. The server then takes the players by the anchor
  (feet within 2.5 blocks across of its top, 1 under, 3 over, the nearest first) into the other
  four seats (`stations::board_companions`). The five seats are evenly around the cable, which
  runs through the middle of the cabin, each 0.7 block from it: nobody stands in the cable.
- `ride_cabin` holds the rider (no flight, glide, swim, sneak, sprint, fall, rope, zipline...),
  moves it along by its speed at each input and sets its velocity along the thread. At the end,
  `set_down` waits while the chunks of the far anchor are not known (an open-space chunk is), then
  sets each rider down: each seat first on its own side of the anchor top where a floor holds it,
  out of the cable, else on the top itself (players pass through each other), velocity and fall cleared, its
  gravity down. A path lost on the way (the station gone, the thread cut) sets the rider down
  at once at the far anchor.
- `MovementState::approx_eq` compares `along` within its epsilon, as it does a position.
- The client draws each cabin where its rider is drawn (`cabin::draw_cabins`, in `PostUpdate`
  after the smoothing has drawn the local player back by its last step), and the rider standing
  along it, turned as the thread (`stance::turn_bodies_to_their_gravity`): inside a station its
  gravity is not that way.
- The server: a rider breathes (`breathe_system`) and is shaded as under a hull (`sun_burns`); a
  player saved while riding (a disconnect, the server stopping) is saved standing on the far
  anchor (`save::player_file`).
- Docks: `dock::ship` moves stacks from the send slots (0 to 17) of the docks touching an anchor
  into the received slots (18 to 26) of the docks touching the other one, merging into stacks of
  the same item first; `docks_system` runs it once a second of world ticks for each linked
  thread both ways, loading the far chunks for it when the server has a generator.

Limits (L9):

- Boarding is predicted once per frame, as any use of a block, so a rider's client may be
  corrected once as it boards; a companion's client learns of its ride from the server and is
  corrected once.
- The ride slows at each change of frame by a fixed profile, whether or not the chunks there are
  late: it waits for chunks only at its end. The rider sees what the chunks of its frame show on
  the way.
- Cargo goes across at once, once a second, not along the cable; the far chunks are loaded each
  second while something waits to go, and may be dropped again in between.
- A dock is told apart by its block: the dialog names its two parts in its title only, the slots
  themselves look as a chest's.
- The shared tests hold the path, the speed and the prediction; the server tests the boarding,
  the companions, the refusals, the docks and their save. One end-to-end test
  (`e2e::stations::a_thread_laid_under_a_fixed_station_carries_its_rider_up_and_down_and_its_goods_up`,
  in the smoke tests) founds a fixed station, lays its two anchors and two docks as a player does,
  sends a stack up, and rides up and down as a survival player, set down unhurt.
- A dock laid by a command (`/setblock`, `/fill`) holds nothing until a player opens it, as a
  chest so laid: until then it receives nothing. The docks that send are those of loaded chunks:
  what waits in a dock whose chunk is unloaded goes once a player is near it again.
