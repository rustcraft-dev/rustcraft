# Trains

Status: the first wave, "the first station", is done, 2026-12-14: one lays a line and drives a
train on it. The owner ordered it after a study of trains ("La Grande Ligne").

A train here is a line of coaches built of blocks, which players walk in while it runs, on tracks
that curve. It is a thing apart from the minecarts, which keep their rails of blocks.

## Decisions

| | Decision | Why |
|---|---|---|
| T1 | The track is a graph of curves over the blocks, held whole by the world as the power lines are. | Rails of blocks turn by quarters; a coach of 16 blocks needs a radius of 48 and more. A train must run on a line whose chunks are not loaded. |
| T2 | A train is one position along the track; each coach is placed by its two bogies from it. No physics until it derails. | Nothing to correct: client and server place it at the same point. |
| T3 | A coach is a vehicle grid (`docs/rfcs/vehicles.md`). | Walking aboard is predicted there already. |
| T4 | The curve sets the speed: √(12 × radius), so 24 blocks/s at a radius of 48, 40 at 133, 60 at 300. | One rule to read on the land. |

## The plan

The first wave, "the first station": 1 the probe; 2 the tracks; 3 the tool that lays them and the
earthworks; 4 bogies, couplings, trains; 5 furnaces, chests and beds aboard; 6 steam and driving;
7 sounds, recipes, Codex. Then the network (switches, stations, timetables, freight), a ruined line
around the world, and the lines elsewhere.

## Lot 1: the probe

Throwaway, kept on the branch `study/trains-probe`, never to merge as it is. The question: can a
player walk through five coaches at 40 blocks/s with 100 ms of latency without one correction, and
is the land there 10 s ahead of the train?

**The walk passes.** A real client and a real server over a delayed wire, five coaches through
curves and 4 % slopes, uneven frames: no frame corrected, no frame off the train.

| Speed, radius | Network | Frames corrected | Worst gap drawn at a change of coach |
|---|---|---|---|
| 40, 133 | 100 ms each way, up to 33 ms of jitter, 1 packet in 50 lost | 0 | 0.06 block |
| 60, 300 | the same | 0 | 0.06 block |
| 24, 48 | the same | 0 | 0.14 block |

It took four changes, which lot 4 takes up again from the branch:

- an input carries the frame of the next coach beside that of the player's own, and the server
  takes both from the client or neither (one of each is a relative speed of hundreds of blocks/s);
- the passage from a deck to the next where the floor of both is under the feet (`step_across`);
- the frame of the client is taken up to 0.6 s late, not 0.35;
- a doorway one block wide is askew between two coaches in a curve of radius 48, and refuses the
  passage: the player slides along the jamb. Wider doors are better.

**The land passes at 40 blocks/s, not at 60.** A release server, a new world, the line drawn
straight ahead; seconds of land ready in front of the train:

| Speed | Render distance | Cores | Worst | Median |
|---|---|---|---|---|
| 40 | 32 | 4 | 10.8 | 12.8 |
| 60 | 40 | 8 | 7.5 | 10.7 |
| 60 | 32 | 8 | 6.7 | 8.5 |
| 60 | 24 | 8 | 5.9 | 6.4 |
| 60 | 12 | 8 | 3.2 | 3.2 (all that is asked for) |

The train never caught up with the land. A line at 60 blocks/s wants its land generated ahead along
the track, which the server knows.

Not measured: the meshing and the GPU of the client at 60 blocks/s, a change of coach across the
edge of a sheet of a round world, a person playing it.

## Lot 2: the tracks

`crates/shared/src/world/track.rs`. A **node** is a point and the way the track runs there. A **section**
joins an end of a node to an end of another by a cubic curve, which is an arc of a circle when the
nodes are on one. A track that comes by one end of a node goes on by the other, the same way: no
joint has an angle. Several sections may share an end: the graph of a switch is there, what throws
it is not.

- Limits, checked by the server as a section is laid (`Tracks::lay`): 2 to 128 blocks long, a
  radius of 24 at least, a grade of 4 % at most.
- A point of the curve is found from its distance along it, the same on both sides: it takes
  additions, products and square roots only, which every machine rounds the same way.
- **Round worlds**: nodes are kept on their own sheet; a section that crosses an edge is laid on the
  sheet of its first node unfolded (`Globes::unfolding`), and `TrackPoint::on_sheet` brings its
  points to where they are.
- **Saved** in `world.ron` (`WorldMeta::tracks`), written only when there are some.
- **Sent** whole (`TrackMsg::All`, feature `rustcraft:engineering/tracks`) to a player who joins, and
  to all at each change; kept by the replays. A line around the world (32,768 blocks,
  256 sections) is 7.5 KB. A tool that lays fast on a large network will want the changes alone.
- **Drawn** within the render distance, in pieces of 16 blocks at most, which the chart of a round
  world puts on the ground one by one.
- `/track`, for operators, which lays a layout by words: `lay 200 left 60 180 200 left 60 180` is a
  loop, `climb 3 100 climb 0 50` a slope; it goes on from a node within 4 blocks, the way the
  author looks, and lays everything or nothing. `lift` takes up the nearest section, `lift all`
  everything.

## Lot 3: the track layer and the earthworks

- **`crates/shared/src/world/track_plan.rs`** makes the track a click would lay, on both sides: the client
  shows it, the server makes it again and refuses what its own would refuse. The plan is one arc
  from the start to the aim, cut in sections of 128 blocks at most; a climb eases in and out. Near
  the end of another track it ends on it.
- **`crates/server/src/world/track_laying.rs`** answers `TrackMsg::Lay`, `Lift` and `Rerail`: reach, right
  to build, rails (one for two blocks, given back when lifted), and no lifting under a train.
- **`crates/server/src/world/earthworks.rs`** makes the bed, some sixty columns of blocks a tick: ballast 5
  wide, 8 blocks cleared over it, a bank over a hollow of 4 blocks at most, a deck with piers over a
  deeper one, a lining where the cut meets a liquid. It is free and gives nothing back: the digging
  is a service of the tool, not a mine. What holds items, and what cannot be broken, stays.
- Lifting a track leaves its bed.

## Lots 4 and 6: the trains

`crates/shared/src/trains.rs`, `crates/server/src/trains/`.

- A **car** is a vehicle with a bogie (`CarShape`): one or two bogies in line, a coupler at each
  end, its boilers. `Vehicle::on_rails` leaves its physics aside; the server poses it by its bogies.
- A **train** is one position along a route of sections. It always goes toward its head: one that
  backs is turned round first, so all the rest looks one way.
- Cars that meet below 1.6 blocks/s **couple**; a right click on a coupler parts them, and they do
  not couple again until they are apart.
- The **throttle** has four notches ahead and two astern, 6 blocks/s each, and stays where it is
  put, so a lone driver can walk through the train. Boilers share their strength among the cars;
  pressure rises while fuel burns, and is drawn by the throttle.
- A train **brakes by itself** for the end of the track, a block on it and other cars, and, with
  nobody at the helm, for the curves. With a driver, 1.25 times the speed of a curve throws it off
  (rule `derailing`): its cars are ordinary vehicles again, and the track layer puts them back.
- The boiler never bursts and needs no water: a tender to fill is a chore without a choice in it.
- It runs where no chunk is loaded, as long as a player is connected. A block out there is only met
  once the chunk is there.
- The walk through the coaches is the one of the probe (lot 1), with its four changes.
- **Ready cars** are plans in `assets/trains`, made by `tools/assetgen/generate_train_cars.py`, put
  down by their crates.
- Saved in `world.ron` (`WorldMeta::trains`); the cars are in `vehicles.bin`.

## Lot 5: the life aboard

It serves every vehicle, not the trains alone.

- A furnace, an alembic or a still opens, burns and is saved aboard (`cargo::is_stove`,
  `vehicles.bin` version 6); what it holds comes out when it breaks, and goes along when the vehicle
  is cut in two.
- A bed aboard is slept in (`aboard::lie_down`): the night passes as in any bed. It is no respawn
  point, since it is far away by then.

## Lot 7: sounds, recipes, Codex

Chuffs at the pace of the wheels, the roll on the rails, the brakes, the whistle, the couplers; all
made by `tools/assetgen/generate_feature_sounds.py`. Recipes in
`assets/content/rustcraft/trains.ron`, the guide in `assets/codex/guides/trains.en.md`.

## Not there

Levers for the switches, stations, signals, timetables, freight that loads itself, trains of the
electricity: the next wave. A line at 60 blocks/s, which wants its land made ahead along the track.
