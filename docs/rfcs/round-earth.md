# The round Earth

Status: done for the Earth and the moon (branch `feat/round-earth`), then for Rouille and Givre
(2026-12-14); what is left is in 7. Follows `solar-system.md`, whose flat Earth and
moon of blocks it replaces.

The Earth is a ball, and each place of the ball is one place of the world: walk straight on and
come back to where one left. So is the moon, whose six-way gravity turned the world over at each
edge. Nowhere on either does the gravity turn.

Decisions of the owner (2026-12-12): the cube pattern below; sheets of 8 192 blocks for the Earth;
the worlds that exist keep their flat land, only new ones are round; the moon is round in every
world, what was built near the middle of its six old faces is carried over; the core stays closed
under its bedrock; the eight corners are monoliths nobody enters, the Bounds (*les Bornes*).

## 1. Sheets

The ground of a round world is the six faces of a cube, each a flat square *sheet* of the block
map (`crates/shared/src/world/globe.rs`, `Sheets`). Blocks stay on the grid, down stays -Y, and all the
simulation is that of flat land. Past the edge of a sheet, the land goes on with the next one, a
quarter turn and a step away (`Seam`): whole numbers, the same on both sides of the wire.

| | Earth | Pâle | Rouille | Givre |
|---|---|---|---|---|
| Side of a sheet | 8 192 | 320 | 384 | 320 |
| Between two middles | 10 240 | 576 | 640 | 576 |
| Middle of the first sheet | (0, 0) | (0, 0) | (-4 096, 2 048) | (3 072, 4 096) |
| Radius of the ball | 5 661 | 221 | 265 | 221 |
| Once around | 32 768 blocks | 1 280 blocks | 1 536 blocks | 1 280 blocks |
| Heights | to y 2 048 | y 2 560 to 2 912, its sea at 2 688 | the same | the same |

The first sheet of the Earth is centred on the column (0, 0): the spawn and the Abyss are on it.

**One place, one position.** Every stored position (a block, a chunk, a body, a key of a map) is
*canonical*: on its own sheet. What is past an edge is an *alias*, good to read and write blocks
through, never to keep:

- `ChunkMap::get_block`, `set_block`, `remove_block` and the methods of what blocks hold take an
  alias, and give the block as it stands on this side (its direction, a rail's shape turned).
- `ChunkMap::chunk` only finds chunks at their own place; `chunk_seen` finds one past an edge,
  with the `Seam` from here to there.
- Positions the map gives back are canonical.
- `Globes::cell`, `chunk`, `point` give the one place of an alias. `Globes::nearest(from, at)`
  gives `at` beside `from`, its sheet unfolded over the edge between them: **the rule for two
  bodies is to bring the other into one's own chart (`nearest`, or `unfolding` for its velocity
  and its turn too), compute as on flat land, and make one's own position canonical after moving
  (`seam_at`)**.

**Crossing an edge** is a part of the shared movement step (`players/crossing.rs`,
`cross_edges`): the position, the velocity, the camera and what holds the player are turned
together; the client predicts it, and nothing is felt. Vehicles, mobs, items and projectiles do it
after their own step.

**The corners**, where three sheets meet, have no fourth quarter of land: no body comes nearer
than `Sheets::corner`.

## 2. The ball

The sheets are spread on the ball by the conformal map of the cube (Rancic, 1996): angles are
kept, so a block is drawn as a cube everywhere, from 1.12 times its size at the middle of a sheet
to 0.27 at a corner. The height goes up exponentially, `r = R · exp((y - sea) · s / R)`: the map is
conformal in its three dimensions, and what is near any camera, at any height, is an exact
scaled copy of the flat blocks.

    ball(x, y, z) = out(x, z) · R · exp((y - sea) · s(x, z) / R)

with `out` (`Sheets::out`) the way from the middle and `s` (`Sheets::lay`) the local scale.

**The picture.** For a camera at `c`, the *chart* of `c` is the similarity that takes the ball to
the map so that `c` and its neighbourhood stay where they are. Every thing at `p` is drawn at
`chart(ball(p))`, turned and scaled as the map is there. The camera itself, the physics, the
picking and the sounds stay in the flat map; only what is drawn is bent. Crossing an edge changes
the chart and the camera by the same turn: the picture does not move.

## 3. Space

`Solar::land` holds the Earth's sheets. The ball of the Earth in space keeps its radius of 1 600:
one block of it is 3.5 of the land. A traveller leaves over the ceiling at the place of the ball it
was over, and lands at the place it comes down on, the same for all: no sky anchor is read in a
round world. The moon's sheets (`Planet::sheets`) are left and come to the same way, at the true
size of its ball.

**The sky and the hours.** From the ground up, each sees the true sky over its land
(`Solar::view`), turned as the map's axes lie on the ball (`Sheets::lay`): over an edge the seam
turns the player as much as the sky, so nothing jumps. Each place has its own time of day
(`shared::world::local_time`): the world's clock tells the hour over the middle of the first
sheet, and a place turned from it about the axis of the sky (`solar::sky_axis`) has the clock's
hour turned back by as much. The Earth's axis does not lean on its orbit: every place has half a
day of daylight, the sun low near the poles. What asks whether it is night asks it at a place
(`Globes::local_tick`): the hostiles, the beds (a night slept away ends at the latest dawn of the
sleepers), the villagers, the sensors, the panels, the fish, `/time set` (the hour of where its
author stands), and the client's colours of the sky, clouds and sounds (`LocalHour`, that of the
camera's land, or of the place of the ball under it from space). On the moon the sky is the true
one everywhere: walk to see the Earth rise.

## 4. What is round

`WorldGenSettings::round` is on in a new world, off in one saved before, off in the void.
`WorldGenSettings::land` gives the sheets, which the server and the client set on their map
(`ChunkMap::set_earth`). Worlds that are not round have no `Globes` at all: nothing of this costs
or changes anything there.

## 5. The Earth generated

**The noises** of the relief, the climate, the rivers and the caves are read in the ball
(`Sheets::ground`: the point of the ball a column lies on, in blocks), in three dimensions: they
know nothing of the edges, so nothing that comes from them shows one. Their parameters are
spread over `[-1, 1]` by what is measured on each world's own ball: every seed has its seas, its
land and every biome, though the planet has an end. Columns are read at their middle, the same
place from both sides of an edge, and hashes are of the canonical column.

**What is built** (villages, dungeons, great structures, wrecks, sky islets, wind rivers) lies
whole on one sheet, away from the Bounds: `TerrainNoises::may_build`. Trees go over the edges,
turned. The giant trees keep clear of them. A vein of ore may be cut at an edge.
Nothing is generated between the sheets.

**Searches** (`/locate`) look through the edges, and answer with the canonical place and the way
and distance to it from where one is.

**The Bounds** (`generation/bounds.rs`): the land sinks into the deep sea within 640 blocks of a
corner, and pillars of basalt stand around it, 128 blocks out, up to a crown of obsidian at
y 360, with light in their clefts. The land round a corner is a cone of three quarters of a turn;
the three quarters hold the same pillars, so that those on an edge are whole.

A chunk costs about a fifth more to generate than on flat land (`bench_round_generation`), a lone
`TerrainNoises::column_shape` about three times more.

A merged face is drawn straight while its neighbours follow the ball: the meshing keeps it short
enough for no gap to show between them (`MOST_SAG`).

## 6. Worlds made before

Their Earth stays flat. Their moon is the new one: at the first opening of a world saved before
the format 10, what was built or dug within reach of the six faces of the old ball is moved, with
who and what was there, to the ground of the sheets (`crates/server/src/world/old_ball.rs`,
`planet.was` of the mod API). The chunks saved where the sheets now are go to
`chunks/forgotten/`.

## 7. Left

- The storms over the sea of the Bounds.
- Between two bodies on either side of an edge: items do not merge, mobs do not push each other,
  vehicles do not collide, and nobody boards a deck that hangs over from the next sheet. A ride on
  a zipline is let go at the edge.
- Giants, the lairs of bosses, movers, ether columns, waypoints, flocks, wind rivers, tsunamis and
  the paths of disasters know their own sheet only.
- Of the old moon, what is built of its own rock alone is not told from its ground, and rails,
  signs and doors on its sides may lose the way they were turned.
