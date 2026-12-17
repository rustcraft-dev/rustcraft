# Ship modules

Status: implemented 2026-12-13, on `feat/ship-engines`. The study, in French, is an artifact given
to the owner.

Until now each part of a rocket was one cube, its nozzle too. A **module** is a part that spans
several blocks and is drawn by one voxel model: an engine one stands under, a tank section, a
capsule, a wing, a leg, a solar wing. Modules are put end to end as blocks are, and the power runs
through all of them.

## What a module is

- A **core** block, which holds what it does and the way it goes, and `ModuleFrame` blocks in the
  other cells it takes (`crates/shared/src/vehicles/modules.rs`). The frames are solid, weigh and carry
  power, so collisions, masses, networks, splitting and saves need nothing new.
- It exists aboard a vehicle only. In the world its block is a crate of one cube.
- `settle` keeps modules whole each time a vehicle's blocks change: a core gets its frames, or is
  given back when a block is in the way; a frame broken takes the whole module.
- Its axes: `y` out of the block it is put against, `z` up (the way the player looks when it goes
  up or down), `x` across.

| Module | Cells | What it does |
| --- | --- | --- |
| Heavy Rocket Engine | 5×5×7 | thrust of 65 nozzles; pumps on the network |
| Rocket Engine | 3×3×4 | thrust of 8 nozzles; pumps on the network |
| Ion Drive | 3×3×3 | 12 ion thrusters, on power alone |
| Tank Section, Slim Tank | 5×5×4, 3×3×4 | ergol of 24 and 8 tanks |
| Service Section | 5×5×3 | the ship's battery and its gyroscopes |
| Capsule, Cockpit Nose | 5×5×4, 3×3×5 | a sealed seat and the controls |
| Solar Wing | 1×1×7 | power from the sun |
| Nose Cone, Swept Wing, Landing Leg | | shape, lift, landing |

The old parts of one block (nozzle, maneuvering thruster, ergol tank, landing gear, ion thruster)
keep their rules and get a model and a plume too, so a ship built before looks of the same family.

## Engines on the network

The pumps of a big engine are electric: `PowerKind::Pumps` takes power in proportion to the
throttle, and what the network serves spools them (`PowerSim::step_vehicle`): about a second and a
half to full thrust, less to fall. No power, no ergol in the chamber, no thrust. The ship lives on
its battery during a climb and on its solar wings the rest of the time.

## All six ways

- `PartKind::Ring` (the maneuvering ring, 5×5×1, and its slim one, 3×3×1) is six jets that push from
  the centre of mass (`crates/server/src/vehicles/forces.rs`): they never turn the ship. Fed, a ring gives
  all its thrust; its ship without power, a quarter, so that a dead battery strands nobody.
- `Vehicle::abilities` says which of the six ways a vehicle pushes. With all six and something that
  holds its attitude, it is flown as in space wherever it is (`flight::flown_free`).
- The dampeners then hold it against its weight. Near the ground, Sneak comes down at a speed the
  jets can stop, and stands the ship up.
- Every plan of the game goes all six ways (`every_plan_that_flies_goes_all_six_ways_and_stops`).
  The gantry shows the six of the plan chosen and adds the ring one lacks (`gantry::ring_for`).
  Each mouth that pushes blows a beam (`crates/client/src/vehicles/ring_jets.rs`), away from where the
  ship goes.

## Seeing the networks

`GameAction::PowerView` (comma) turns the ship the player is aboard, or the nearest within 24
blocks, into light: green makes, blue stores, orange takes, red lacks. Lines run from the sources
to what takes, as thick as the power in them. A card gives what is made, asked and stored and how
long it lasts. The client asks twice a second (`PowerMsg::ProbeShip`), the server answers within 48
blocks (`PowerMsg::Ship`), and nothing is sent while the view is off.

## Drawing

- `crates/client/src/vehicles/modules.rs` places a model per module; its nodes are named after what they
  do (`bell` gimbals, `heat` glows and cools, `live` glows while there is power, `fold` folds).
- `plumes.rs` and `plume.wgsl` march each plume through a box: shock cells in the air, a wide pale
  fan in the Void, spread over the ground it meets. With it: a light on the chunks and one on the
  ships, smoke on the ground, a trail, and the shake of the camera.
- `just assetgen run ship_modules` builds the models and the icons at a sixteenth of a block.

Each node of a model has a twin named `<node>_far`, of voxels four times as wide, which
`swap_meshes` draws past 72 blocks.

## Out of the way

Off the ground and out of reach of it, the legs fold; in thick air at speed, the solar wings and
arrays do (`Vehicle::folded`, told to the clients). A folded part leaves the collider, and folded
wings give no power.

## Stages

`vehicles/stages.rs`. A solid booster burns its own powder for 40 s from the moment it is lit; what
it burnt is in its `PowerCell`, and whether it burns in its block's `level`. A decoupler cuts off
what only it joins to the cockpit. One key (`GameAction::Stage`, `ShipMsg::Stage`) lights the
boosters of the part to drop next, then drops it: the decouplers that drop the least go first, so
that the boosters aside go before the stage under them. An engine whose mouth is against another
block of its ship, as that of an upper stage, does not burn (`modules::is_covered`).

## Stations

A hollow module is a ring around a room: corridor, junction, airlock, dome, habitat, docking port.
Its core is under its opening, in the middle of its floor. A module placed in the world with room
for all its cells founds an anchored vehicle, so a station needs no Vehicle Core.

- **Air** (`crates/server/src/vehicles/air.rs`): the sealed rooms of a grid are found again when it changes
  and once a second. The habitats and the air regenerators aboard fill them on power. The curtains
  of an airlock and of a docking port are `AirCurtain` blocks, which hold the air and let players
  through while they are `LIVE`.
- **Docking** (`crates/server/src/vehicles/dock.rs`): an idle ship whose port comes within 2.2 blocks of
  that of an anchored vehicle, facing it and slower than 4 blocks/s, is drawn into line and held. Its
  batteries take 40 kW of the station's and its tanks 5 ergol a tick. Any throttle lets go.

## Boats

The naval modules (`assets/content/rustcraft/naval.ron`, `crates/shared/src/vehicles/naval.rs`)
build boats as the others build rockets. The prefabs raft, motorboat, trawler, schooner and
coaster are made of them, and the showground's basin holds them all, with the great ships (Big
ships).

| Module | Cells | What it does |
| --- | --- | --- |
| Small Bow, Small Hull, Small Transom | 3 wide, 1 deep | a hull of planks; the hull section goes on the one before |
| Bow, Hull Section, Stern | 5 wide, 2 deep | the same, banded with iron |
| Ship's Bow, Ship's Hull, Ship's Stern | 7 wide, 3 deep | the same, for ships |
| Hold Section, Companionway, Bulkhead | 5 wide, 4 deep | hollow: only the shell and the deck are frames, the hold inside is free air; the companionway's deck opens on a `CompanionLadder`, the bulkhead shuts an end |
| Ship's Hold Section, Companionway, Bulkhead | 7 wide, 4 deep | the same, for ships |
| Helm Seat, Ship's Wheel, Wheelhouse | 1×2, 1×2, 3×3×3 | helms: a click on any cell seats the pilot at the core |
| Deckhouse, Lifeboat | 3×2×3, 1×3 | frames |
| Outboard Motor | 1×2 | an engine and a propeller in one, which swivels to steer |
| Screw and Rudder | 1×2 | a propeller on the engines, and a rudder behind it |
| Funnel | 1×2 | an engine worth three |
| Mast and Mainsail | 1×10 | driven by the sea wind, without fuel |
| Bowsprit and Foresails | 1×8 post, 3 ahead | a jib and a staysail: every sail aboard draws closer to the wind |
| Anchor Windlass | 1 | a second Vehicle Core: the anchor, and the boat's founding block |

- **Core**: every test of `BlockId::VehicleCore` goes by `PartKind::Core`, so the windlass founds
  a vehicle, drops and lifts the anchor and is the core of the HUD and the Codex.
- **Outboard** (`PartKind::Outboard`, `crates/server/src/vehicles/forces.rs`): one engine for the
  fuel (none burnt in Creative), pushing at 0.6 of a propeller (on a light hull it keeps to a
  motorboat's speed and does not capsize in a turn), 0.75 block under its core, swivelled by the
  turn up to 35°; its leg is a small rudder plate. Its thrust is applied raised toward the centre
  of mass, as the propellers', so that a turn does not roll the hull over.
- **Screw** (`PartKind::Screw`): a propeller of 3.5, asking 3 engines' power at full throttle,
  and a rudder plate 2.5 times a flap's at its second cell, swung up to 30°: it turns a ship
  under way, and not one at rest.
- **Sail** (`PartKind::Sail`): forward sets it. `naval::sea_wind` is the same on the client and
  the server, from the planets' time: a direction across the world's up that goes round in about
  three days, veering and backing, and a strength of 0.5 to 1. The push, at the mast's foot, is
  `420 × strength × point_of_sail`, the share by the angle off the wind: 0.8 running before it,
  1 on a beam reach, 0.5 at 135°, nothing past 145°. A schooner makes about 65 to 75 % of a
  motorboat's speed on a beam reach.
- **Weather** (`naval::sea_wind_in`, D2): the server's weather freshens the wind, +0.35 in rain
  and +0.8 in a thunderstorm; the physics reads `ServerWeather`, the client its `ClientWeather`
  (the kind the server tells, not its eased levels), so both find the same wind with no message
  of their own.
- **Reefs** (`naval::reefs`): one over a strength of 1.05, two over 1.45, leaving 0.75 then 0.55
  of the sail: the push is `thrust × strength × sail_area(reefs) × point_of_sail`, so that a
  storm drives a boat about as hard as a fair breeze. The client lowers each sail to 0.8, then
  0.62, of its height.
- **Foresail** (`BlockId::Foresail`, `PartKind::Sail`): a stay post of 8 and a bowsprit of 3. It
  pushes 200 to a mainsail's 420, and with one aboard every sail uses the curve of
  `POINTS_WITH_FORESAIL`: 0.9 at 120°, 0.75 at 135°, 0.5 at 145°, nothing past 155°.
- **Helmsman's rose** (`client::ui::hud::wind_rose`): at the helm of a boat with a sail, the wind
  against the bow, its speed (8 blocks/s at a strength of 1), the point of sail
  (`naval::PointOfSail`) and its share, the reefs taken.
- **Steering sign** (`naval::swing`): a rudder or an outboard behind the centre of mass swings
  one way, one ahead of it the other; a positive angle takes the thrust and the back edge to
  the boat's right, which is a turn of `+angle` about the module's `z`.
- **Drawing**: `spin` follows the throttle both ways, `rudder` and `swivel` the helm (an
  outboard's `spin` is carried by its `swivel`), `boom`, `sheet` and `sail` are trimmed about the
  mast half-way between aft and where the wind blows to (at most 80°), `jib` and `staysail` about
  their stays (at most 40°); a sail furls when not set, bellies to leeward by its `x` (scaled
  by how much it draws, mirrored on the other tack, drawn with both faces), and shakes on the
  centreline in irons. The `pennant` at the masthead streams with the wind the boat feels (the
  sea wind less its own way), and the wind streaks the water within 30 blocks of a camera less
  than 16 over the sea (`client::vehicles::wind`).
  The `live` lights glow with power, and on a boat whose anchor is up or that is driven. The
  funnel puffs dark smoke 2.2 blocks above its core while the throttle is on.
- **One frame**: a module of two cells has one frame; `settle` is told the cells an edit
  emptied, so that breaking that frame takes the module away rather than giving it back.
- **Liveries** (`naval::Livery`): a dye used on a hull, a wheelhouse, a deckhouse, a funnel or a
  lifeboat aboard (`building::interact_on_grid`) paints it navy, white, red, green, black or
  varnished wood (brown and yellow dyes), each of the sixteen dyes to the nearest; one dye spent
  in Survival, none in Creative, none for the livery it has. The livery is in the three low bits
  of its core's `level` (an electrical block's state, which these have none of), so it is saved
  and sent with the grid; 0 is as built. The generator puts the paints in materials of their own,
  in slots (topsides, boot stripe, topside seams, house walls, trim), and writes a fourth image
  in their GLB with each pixel's slot and tone; the client paints the atlas again from it, once a
  model and a livery (`client::vehicles::livery`). The item and the module taken back are as
  built.

- **Below deck** (`shared::vehicles::holds`): the hollow hulls frame only their shell, their deck
  and, on their lowest row, `HullBallast` (a heavier filler that keeps a boat with a tall, light
  hold upright). The flood fill of the sea (sideways and upward, never down) finds the air a
  grid shuts in, cached on the vehicle as `Holds`: its cells float the boat, and its boxes are
  dry. `eye_liquid` ignores an eye inside one, so nobody drowns in a hold under the waterline,
  and the client (`vehicles::holds`) hands the 8 nearest boxes, turned with their boat, to the
  chunk shader, which discards the world's water inside them.

## Big ships

The 9-wide family and the fittings of the great ships (`naval.ron`, Big ships), and the prefabs
`ferry` (33 long, 1424 blocks) and `liner` (43 long, 2262 blocks), both in the showground's
basin.

| Module | Cells | What it does |
| --- | --- | --- |
| Great Bow, Great Hull, Great Stern | 9 wide, 4 deep | a solid hull, unballasted: a liner with three decks of cabins rights itself from a heel of 0.5 rad without one |
| Great Hold Section, Companionway, Bulkhead | 9 wide, 5 deep | hollow, the hold 7 wide and 3 high, the keel ballasted |
| Passenger Deck | 7×2×5 | frames; `goes_on`, so a deck put on the roof of another lines up on it and stacks |
| Bridge | 9×2×3 | a helm (`PartKind::Helm`), its wings to the ship's sides |
| Deck Crane | 1×3 | `shared::vehicles::crane` |
| Stern Ramp | 7×1×5 raised, 7×1×1 lowered | `shared::vehicles::ramp` |

- **Use** (`building::interact_on_grid`): a right click on the core of a crane or a ramp, empty
  handed and allowed to build there, gives a `ShipUse` that only the server carries out
  (`server::vehicles::decks`): no prediction, the grid comes back with the result, and a refusal
  is told on the action bar (`crane.*`, `ramp.*`).
- **Crane** (`crane::lift`): the nearest container of the world within its reach (10 across, 9
  under its foot, 3 over) and the nearest container aboard within the same reach; all the stacks
  that fit go at once, from ashore to aboard, or the other way when sneaking. Its core is then
  `BUSY` (bit 3 of `level`, `UNLOADING` bit 4) for `LIFT_SECONDS`, which the server counts in
  ticks and clears (`decks::Lifts`); the client draws the lift from those bits alone, finding
  both ends again with `crane::ashore` and `crane::aboard`: the `slew` turns, the `arm` (jib)
  luffs so that its tip is over each end, the `cable` stretches to the `hook`, and the `load` is
  shown while carried.
- **Ramp** (`ramp::swing`): raised, the ramp is a door of 7×5 cells at the stern; lowered
  (`LOWERED`, bit 3), only its sill (7×1) stays in the grid, and its flap, 4 long, is a cuboid
  collider of the ship's body out of the grid (`physics::make_flaps`), sloped down to the top of
  the ground under its end, found when it is lowered, in quarters of a block up to 1.75 (the
  three low bits, the livery's, which a ramp has none of); over water it hangs at its steepest.
  `settle` takes back the frames a module had when it grows again (a ramp raised): a loose frame
  is free for it. Raising is refused while a block stands in the door's cells. Players walk
  through the flap (it is not a block); cars drive on it.
- **Cars aboard** (`physics::carry`): a vehicle with wheels, nobody driving it, whose wheels
  (half of them at least, none on the ground) rest on another vehicle's body, slower than 0.3
  against it, is parked there: `Vehicle::carried_by` holds the ship and its pose on the deck,
  and each step puts it there with the ship's velocity, its body made fixed. Throttle or steering
  lets it go, with the deck's speed. The wheels' contact uses the velocity of the body under
  them, so a car on a moving deck is not dragged. `carried_by` is not saved nor sent: a car
  parked aboard is found again at the next step after a load. Its weight is not added to the
  ship. Trains are not carried: a train car on rails has no body and rails are curves of the
  world, not of a grid.
- **Cost** (`cargo test`, debug, the cores shared with other builds): a step of the physics with
  the liner alone at sea under way, 1.1 ms (ferry 0.7, coaster 0.43); a block changed on it,
  which rebuilds its collider, 18 ms once.

## Trades of the sea

What a boat earns at sea (`naval.ron`, Trades of the sea): fishing, pots, deliveries between
harbours, and a ship's boat. Harbour works (quays, moorings, lights) are another lot's.

| Thing | Where | What it does |
| --- | --- | --- |
| Trawl Gallows | module 3×2×1, `shared::vehicles::trawl` | used, shoots or hauls the net (`SET`, bit 3 of its core's `level`) |
| Crab Pot, Pot Buoy | blocks, `shared::world::pots` | the pot on the sea floor fills on its random ticks (`level`), the buoy over it marks it |
| Harbour Office | container block, `shared::world::harbour` | a register of offices saved in `world.ron` (`WorldMeta::harbours`) |
| Cargo Crate | item, `ItemType::Cargo { from, to }` | a contract's crate, bound for an office |
| Lifeboat | module 1×1×3, `shared::vehicles::lifeboat` | lowered (`LAUNCHED`, bit 3), a launch of its own |

- **Trawl** (`trawl::Trawls::step`, once a second in `decks_system`): a set net fishes while its
  boat goes faster than `SLACK_SPEED` over water `SHALLOWEST` deep or more, where the swell's
  `openness` is `OPEN_SEA` or more (no pond, river or shore). Its rate grows with the speed up to
  `TOWING_SPEED` and with the depth up to `DEEP`; each fish, of `ItemTag::SeaFish` (content), goes
  into the first container aboard with room. The client streams the `net` node out astern and
  sinks it the more, the slower the boat goes.
- **Pots** (`pots::drop_pot`): a pot used on water sinks down the column to its floor (up to
  `MOST_SINK`), a buoy on the surface over it. Its random ticks (`growth::growth_tick`) add to its
  catch with odds `1/FILL_ODDS`, up to `FULL`, while `SEA_DEPTH` cells of water stand over it.
  The buoy or the pot used hauls it: the catch, of `ItemTag::Shellfish`, to the player, drawn
  from the pot's cell and its count of hauls (the bits of `level` over the catch's three), the
  same on the client that predicts it.
- **Harbours** (`harbours_system`, once a second): an office placed by a player joins the
  register (offices placed otherwise do not); a gone one leaves it. Each day
  (`trade::market_day`), each takes back the crates of its own left in its chest and puts in
  `CONTRACTS_A_DAY` contracts, each up to `MOST_CRATES` crates to an office at least
  `SHORTEST_ROUTE` away, chosen from the office and the day alone. A crate bound for an office
  and put in its chest is paid there in coins, `1 + route / BLOCKS_PER_COIN` (at most
  `MOST_PAY`), into that chest; the players near are told. An office opening far enough from
  others makes them put out their contracts again at once.
- **Lifeboat** (`lifeboat::lower`, `hoist`): lowered, a launch of `launch_blocks` (small bow,
  hull and stern, outboard, helm seat: what a lifeboat is crafted from, so that breaking the
  launch up gives nothing more) is put in the water out of the ship's side it is on, upright,
  with `FUEL_COALS` of fuel, and the chocks are empty; their `boat` node is hidden. Used again,
  the chocks take back the nearest launch within `ALONGSIDE` of them, whole (`is_launch`).
  Empty chocks broken give nothing.

## Holds

- A container aboard works as one of the world: its contents are in the grid of its vehicle
  (`shared::vehicles::cargo`), opened by `InventoryAction::OpenHold` and shown by the chest screen.
  `Inventory::open_aboard` says which grid the open chest is of; `chest_map` gives its blocks.
- The cargo hold (5×5×4) has four bays, two a side: the two of a side open as one large chest.
- What is stowed weighs `STACK_MASS` a full stack; the server weighs it again when a container
  changed (`Vehicle::weigh_cargo`) and tells the pilot how full the ship is (`Vehicle::stowed`).
- A ship cut in two shares its containers out with their blocks (`Vehicle::split_off`). A container
  broken drops what it held where it was (`Vehicle::take_spilled`, `server::vehicles::cargo`).
- `vehicles.dat` holds the containers and the link of each vehicle since its version 5 (the one
  before is still read).

## Connectors

- `BlockId::Connector` (3×3×1) joins any two vehicles; laid in the world, it founds an anchored one,
  the connector of a base. `server::vehicles::dock` draws two that face each other within
  `links::REACH`, holds them in line (`Vehicle::pulled`) and locks them only once a pilot asks
  (`ShipMsg::Couple`, H): `Vehicle::docked`. No throttle undoes it, and the save keeps it. A ship on
  its legs moves only once the lock is asked for.
- `links::side_of` is what stands on a side: what is aboard its vehicle and, for one anchored, what
  the `Pipe`s that touch its connector take to: chests and batteries of the world, and the tanks and
  holds of other anchored vehicles. Pipes are of the world only, up to `MOST_PIPES`.
- `server::vehicles::links` moves 400 kW, 200 ergol/s and 20 items/s at most, each world tick. Energy
  and ergol go as their `Flow` says: `Auto` fills the ship at a base, evens out two ships. Nothing is
  made nor lost (`an_accumulator_fills_the_batteries_of_a_ship_in_a_minute_and_takes_back`).
- The screen (`crates/client/src/ui/menus/link.rs`) shows both sides, the near one the player's ship. Who may
  use it stands within 8 blocks or flies one of the two. The world knows no owner of a block: a
  connector is as open as a chest.
- The light of a connector is white alone, amber with another in reach, green once locked.

## Cockpit

- `crates/client/src/vehicles/cockpit.rs`: for who flies in first person from a `CockpitNose`, three panes
  stand where the model has its dashboard (`before_the_pilot` in
  `tools/assetgen/generate_ship_modules.py`; keep the constants of both the same). One camera of the
  interface draws them all in one picture. Other views and other helms keep the panel of the
  instruments.
- Left, the six thrusts; middle, the course, or the docking sight; right, battery, ergol, hold,
  weight, dampeners, heat. The foot of the middle one says the key of use now (`screens::KeyHelp`).
- The sight (`crates/client/src/ui/hud/flight/sight.rs`) tells, within `links::SIGHT` of a connector or of a
  port, which keys bring the two mouths together and how far is left (`links::approach`). Followed
  key by key, it brings the ship in reach.
- Who takes a helm looks over the nose. The hotbar and the hand hide while one flies a ship with jets.

## Breakdowns

- The consumers aboard are served by rank: the air, the curtains, the devices, the engines last.
- A crash breaks a module down (`modules::FAULT`) before it takes it off (`vehicles.md`, Damage).
  Broken down, it does nothing and carries no power, so a hull hit in its middle is cut in
  two networks. An iron ingot repairs it.
- The big engines warm the ship (`crates/server/src/vehicles/heat.rs`), the hull and the radiators cool
  it. At its limit, its engines are held to 0.3 until it is back at 0.7.

## Yard

- The module in hand shows where it would go, green or red (`building::preview`,
  `crates/client/src/vehicles/ghost.rs`). `modules::aligned` puts it on the axis of the module aimed at;
  sneaking leaves it where the click is.
- The mirror (`GameAction::Mirror`, `NetworkAction::Mirror`) adds its twin across the plane of the
  helm.
- The gantry (`crates/server/src/vehicles/gantry.rs`, `crates/client/src/ui/menus/gantry.rs`) builds a plan, a
  prefab with modules or a saved blueprint, a part every 5 ticks, from its builder's inventory
  within 64 blocks or the chests beside it. It goes on with a ship unfinished or damaged.

## Harbour

World blocks, not modules (`assets/content/rustcraft/harbour.ron`, engine ids for those the code
names): quay stone and quay edge, the bollard, the mooring buoy, the lighthouse lantern and the
slipway.

- Mooring lines (`shared::vehicles::mooring`, `crates/server/src/vehicles/mooring.rs`). A
  `Mooring` is part of its vehicle (`Vehicle::moorings`): a cleat (a cell of its grid), a post (a
  bollard or a buoy of the world) and a length, saved in `vehicles.bin` (version 7) and sent in
  `VehicleView` and `VehicleMotion` (a moored vehicle sends its motion once a second at rest).
  The mooring line item used on a cell of a boat makes it fast there, then on a post within
  `LONGEST` moors it with `SLACK` over the distance; used again on the cleat, or empty-handed on
  the post, it casts off and is given back (`use_line`, a right click claimed in
  `world::simulation` like the leads). A line pulls only once taut, as a damped spring as stiff as
  its boat is heavy, applied at its cleat with its torque (`physics::apply_forces`); a buoy holds
  it at the float's rest on the surface over it. A line whose post or cleat is gone, or carried
  `PARTS_AT` past its length, parts after a few ticks and drops its item there
  (`mooring_system`).
- The client (`crates/client/src/vehicles/harbour.rs`) draws each line as rope segments hanging by
  its slack (`mooring::sag`), the floats of the buoys riding the swell (`SeaNow`; the buoy block
  itself draws only its water), and the beams of the lanterns, two back to back turning once in
  eight seconds, as bright as it is dark.
- Slipways (`crates/server/src/vehicles/slipway.rs`): the terrain colliders of their cells have no
  friction, and a hull resting on them is pushed along their direction as a slope would, by the
  share of its bottom on them. A slipway is placed running away from its placer.
- The naval gantry is the ship gantry at the head of a slipway (`slipway::head_of`): it reuses the
  rocket gantry whole (its plans, its menu, `command::place`, the order of the parts, `take` from
  the builder and the chests, `step`), offers the boats only, builds down the slipway's way, and
  once a boat is whole lets it go unanchored (`gantry::finish`), so that it slides into the water.
- The showground (`showground::Harbour`) lays a quay along the north of the basin with bollards, a
  motorboat and a trawler moored bow and stern, a buoy, a lighthouse at the quay's east end and a
  slipway with its gantry at its west end.

## Under the sea

The submarine's modules (`shared::vehicles::submarine`, `shared::vehicles::bell`), laid flat as the
hulls are, `z` up, their deck at their core's row:

- Pressure hulls, 5 wide and 5 deep: the bow (4 long, closed), sections 3 long, with portholes or
  without, and the stern (3 long, closed, `PartKind::Screw`). A section is a shell around a room 3
  wide and 2 high: its two lowest rows are `HullBallast` (`Module::keel`), the batteries that keep
  it upright. The room of sections end to end is one hold (`holds`): shut, its air floats the boat
  and keeps the water out of it, so that `eye_liquid` and the breath read air there; the client
  draws the sea's fog in a hold under the water (`camera::underwater`).
- The ballast tank is a section with no room, weighted the same. `Tanks::of` counts a block of
  water a cell of the tanks aboard. `Vehicle::ballast` is how full they are (0 to 1), saved in
  `vehicles.bin` (version 8) and sent in `VehicleView` and `VehicleMotion`. Each step,
  `physics::trim_ballast` reads the pilot's `rise` (Sneak floods at `FLOOD_RATE`, Jump blows), and
  floods only while the tanks are in the sea and no hatch is open. Let go with water in them and
  wholly under the surface, `submarine::trim` takes the height it is at as `Vehicle::depth_hold`
  (server only), brings the fill toward the neutral one (`GridForces::neutral_fill`: its blocks and
  its sealed air displace a block of water each), and its planes (`submarine::planes`, a bounded
  damped spring) hold that height. The water in the tanks weighs at the centre of mass: the trim
  tanks keep it level, wherever the tanks are along the hull.
- The conning tower is a section under a sail, its hatch in the deck aft of the sail over a ladder
  (a curtain of `CompanionLadder`). Used (`ShipUse`, `server::vehicles::decks`), it opens or shuts
  (`HATCH_OPEN` in its core's `level`; its hatch cell is a `CompanionLadder` open, a frame shut); it
  does not open with water over it (`swing_hatch`).
- The stern's screw is electric, worth three engines (`parts::worth`), burning the vehicle's fuel;
  it drives from past the end of the stern, level with the centre of mass (`forces::screw_at`), so
  that it does not pitch the boat.
- The searchlight, one cell, used, switches on or off (`LAMP_OFF`). The client gives it a beam
  ahead (`crates/client/src/vehicles/searchlight.rs`), under the water at any hour and above it by
  night, and two lights among the held lights (`EngineLights`), at its lens and on the first block
  it meets.
- The diving bell is a davit put out of a transom. Used, it lowers its bell to a block over the
  bottom under it (`bell::MOST_DEPTH` at most) or raises it: the depth is in its core's `level`, the
  bell's cells in the grid where it hangs (its wall `HullBallast`, so that it hangs about neutral),
  its cable a column of `CompanionLadder` up to the arm. The two cells under its crown are counted
  as sealed air by the holds (`bell::air`): a player who swims up into the bell breathes.
- The helm's line gives the depth of the centre of mass under the surface (`submarine::depth_at`),
  the fill of the tanks and the keys, or that a hatch is open.
- The `submarine` and the `tender` (a trawler with a diving bell in place of its lifeboat) are
  prefabs; the showground digs a pit `FILL - 2` deep around them in its basin.

## Limits

- A module placed in the world without room for its cells stays a crate.
- The gantries at work are not saved: the same plan built again goes on.
- Getting out of a capsule standing on its legs is a fall: a right click on a leg takes one up, the
  way down is the jetpack or a ladder.
- The swell rocks a buoy's float on the client only: the server holds a line at the float's rest.
- A slipway is flat: it pushes as a slope would, and a boat leaves it at the height it was built.
- The moored boats of the showground are held by their anchors too until a pilot takes the helm.
- A submarine has no crush depth and no air to run out of: its shut room stays dry at any depth
  (a hole in it floods it, as a hold's).
- A diving bell is part of its boat's grid: lowered, it is carried rigidly, and a boat that drifts
  drags it along the bottom.
