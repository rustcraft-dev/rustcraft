# Trains

A railway of your own, on tracks that curve: lay the line, put a locomotive and its coaches on it, light the fire and drive. Everybody aboard walks about, sits, sleeps and cooks while the land goes by. Trains have nothing to do with [[Rail|rails]] and minecarts, which go on as ever.

## In five minutes

- Make a [[TrackLayer|track layer]] and keep [[Rail|rails]] in your pockets.
- With the track layer in hand, right click the ground where the line starts, walk on, right click where it should go, and again.
- Put a [[LocomotiveCrate|locomotive]] on the track, facing the way it should leave, then a [[CoachCrate|coach]] close behind it. They couple by themselves.
- Right click the [[SteamBoiler|boiler]] with coal in your hand, a few times.
- Right click the [[VehicleHelm|helm]] in the cab to sit down, and push forward.

## Laying the track

{{recipe TrackLayer}}

- **Right click** sets the start. Each right click after it lays the track on to where you aim, in one arc that leaves the track before it without an angle. You see it before you lay it: green when it can be laid, red when it cannot, and the line over the hotbar says why.
- **Left click** puts the start away. Right click near the end of a track to go on from there. Aim at the end of another track to join it: that is how a loop closes.
- **Sneak and right click** takes up the section you aim at, and gives its rails back. A track under a train stays.
- A rail lays two blocks of track. In creative, it costs nothing.
- A section climbs 4 % at most, that is 4 blocks in 100, and a curve has a radius of 24 blocks at least. Aim farther for a wider curve.
- The land is made ready under the track by itself: cut open through a hill, filled over a hollow, carried on a bridge with its piers over a valley or the water. Nothing is paid for it, and no block comes out of it. Chests and other blocks that hold something are left where they are: take them away yourself, for a train stops before them.

## The cars

- [[LocomotiveCrate]]: a boiler, and a cab with its helm.
- [[CoachCrate]]: seats along a corridor.
- [[SleepingCarCrate]]: beds and a furnace.
- [[FreightCarCrate]]: chests.

{{recipe LocomotiveCrate}}

{{recipe CoachCrate}}

Put a crate on a track, with room for the whole car. Two cars that meet slowly couple, and you walk from one to the next through the doors at their ends. Right click a [[Coupler|coupler]] with an empty hand to let the cars behind it go.

A car is made of ordinary blocks: break them, place others, repaint it all. Chests, barrels, furnaces and beds work aboard, while it runs. You sleep through the night in a bed aboard, but you do not come back to it after a death: it will be far away by then.

### Building your own

- Put a [[Bogie|bogie]] on a track: it is a car already, one block long. Build on it and around it.
- Put a second bogie in line with the first, a few blocks along: the car now takes the curves by both, as a long car does.
- A [[Coupler|coupler]] at each end, in line with the bogies, lets it join a train.
- With a [[SteamBoiler|boiler]] and a [[VehicleHelm|helm]], it is a locomotive.
- Keep it five blocks wide at most, or it will rub against the tunnels.

## Driving

- **Forward, back**: one notch of the throttle more, or less: four ahead, two astern.
- **Left, right**: the way to take at the next switch.
- **Jump**: brakes as long as you hold it.
- **Sneak**: the whistle.
- **Leave the helm** (F): leaves the seat.

Each notch is a speed, 6 blocks a second more than the one before it. The throttle stays where you leave it: set it, get up and have a walk through the train. It brakes by itself before the end of the track, before a block on it and before other cars. With nobody at the helm, it slows down for the curves as well.

- **The fire**: the boiler burns whatever a furnace burns. The pressure takes some twenty seconds to rise, and falls when the fire goes out. The harder you pull, the faster the fuel goes.
- **The load**: a boiler shares its strength among all the cars. With a long train, or in a slope, put two.
- **The curves**: the tighter the curve, the slower it is taken: 24 blocks a second at a radius of 48, 17 at a radius of 24. The line over the hotbar warns you. A quarter faster than that, with somebody at the helm, the train leaves its rails.

## Off the rails

A train that derails goes on over the land as it can, and breaks what it meets. Its cars are still there: right click each with the track layer, near a track, to put it back. The rule *derailing* turns accidents off: */gamerule derailing false*.

## Commands

For the operators: */track lay 100 left 60 90* lays a hundred blocks straight, then a quarter of a circle of radius 60 to the left; */track lift* takes up the nearest section; */train spawn locomotive* puts a ready car on the nearest track, and */train remove* takes away the nearest car.
