# Ship modules

Status: proof of concept, 2026-12-13, on `feat/ship-engines`; not merged. The study, in French, is
an artifact given to the owner.

Until now each part of a rocket was one cube, its nozzle too. A **module** is a part that spans
several blocks and is drawn by one voxel model: an engine one stands under, a tank section, a
capsule, a wing, a leg, a solar wing. Modules are put end to end as blocks are, and the power runs
through all of them.

## What a module is

- A **core** block, which holds what it does and the way it goes, and `ModuleFrame` blocks in the
  other cells it takes (`shared/src/vehicles/modules.rs`). The frames are solid, weigh and carry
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

## Seeing the networks

`GameAction::PowerView` (comma) turns the ship the player is aboard, or the nearest within 24
blocks, into light: green makes, blue stores, orange takes, red lacks. Lines run from the sources
to what takes, as thick as the power in them. A card gives what is made, asked and stored and how
long it lasts. The client asks twice a second (`PowerMsg::ProbeShip`), the server answers within 48
blocks (`PowerMsg::Ship`), and nothing is sent while the view is off.

## Drawing

- `client/src/vehicles/modules.rs` places a model per module; its nodes are named after what they
  do (`bell` gimbals, `heat` glows and cools, `live` glows while there is power, `fold` folds).
- `plumes.rs` and `plume.wgsl` march each plume through a box: shock cells in the air, a wide pale
  fan in the Void, spread over the ground it meets. With it: a light on the chunks and one on the
  ships, smoke on the ground, a trail, and the shake of the camera.
- `just assetgen run ship_modules` builds the models and the icons at a sixteenth of a block.

## Left to do

- A lighter model far away: the heavy engine has about 100 000 triangles.
- The cells of a leg or of a solar wing stay when it is folded.
- Balance in survival: recipes, ergol and power are first guesses.
