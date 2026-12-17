# Vehicles

Boats, cars, planes and airships are built block by block, then moved by physics: a vehicle floats on the water its hull pushes away, rolls on its wheels, flies on its wings. Any block can go into one; a few parts make it go.

## Building one

1. Place a [[VehicleCore|vehicle core]] where you want to start: it leaves the world's grid and becomes a vehicle of one block, anchored, so that it does not fall while you build.
2. Place blocks against it, and against the blocks placed on it: they are the vehicle's, not the world's. Break them as any block.
3. Put a helm where the driver sits: it faces the vehicle's forward.
4. Use the core (right button) with an empty hand, or a tool, to lift the anchor: the vehicle falls, floats or rolls. Use it again to drop the anchor where it is. You hear the chain, and a line over the hotbar says which it is. With a block in the hand, the right button places it against the core, as against any block.

Every part is crafted: the item browser shows how. In Creative, */vehicle spawn* launches a ready-made one in front of you: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* or *airship*. */vehicle save <name>* keeps the vehicle nearest to you as a blueprint, which */vehicle spawn <name>* launches again.

## The parts

| Part | What it does |
|---|---|
| Helm | The driver's seat; the vehicle's forward is where it faces |
| Engine | Gives power to the propellers and wheels; more engines, more power. Burns fuel |
| Propeller | Pushes along its facing, in the air and four times harder in water; needs an engine |
| Wheel | Rolls on the ground, its axle along its facing; those ahead of the middle steer. Put them at the corners of the bottom layer: they hold the hull a little off the ground |
| Wing | A flat plate that lifts and steadies when air or water flows across it |
| Flap | A wing that the driver turns: elevator, aileron or rudder by where it is |
| Balloon | Lifts in the air, and holds the vehicle's height |
| Thruster | Pushes hard along its facing, without an engine; burns fuel twice as fast |
| Gyroscope | Keeps the vehicle upright and turns it about its up |

While you hold a part, the vehicle nearest to you shows how it will move: its centre of mass (gold), its forward (white), the way each propeller (green) and thruster (orange) pushes, each wing's lift (blue) and each wheel.

## Fuel

Engines and thrusters burn what a furnace burns: [[Coal|coal]], [[Charcoal|charcoal]], planks, sticks, a lava bucket. Use a fuel on an engine or a thruster (right button) to pour one into the vehicle's tank, which holds twenty coals; sneak to place a block against it instead. An engine at full power burns a coal in 80 seconds, as a furnace does; idle or anchored, a vehicle burns nothing. Out of fuel, its engines and thrusters stop; balloons, wings and gyroscopes need none. A vehicle launched by */vehicle spawn* comes with a full tank, and one driven in Creative burns nothing.

## Floating

Every block weighs as much as its material: planks float, stone and iron sink. Air closed in by the hull counts too: a hold walled on all sides and open only on top floats a heavy hull, until a hole in its floor or its walls lets the water in.

## Boats

A boat can be built of hull modules, each a whole piece of hull of 3, 5 or 7 blocks wide: a bow, sections as long as you like, a stern. Put the first against the side of an [[AnchorWinch|anchor windlass]], the boat's core (used empty-handed, it drops or lifts the anchor, as a Vehicle Core does), and the next ones against the one before. On the deck go a [[HelmSeat|helm seat]], a [[ShipWheel|ship's wheel]] or a [[Wheelhouse|wheelhouse]], all helms facing ahead, a [[Cabin|deckhouse]] and [[Lifeboat|lifeboats]].

- An [[OutboardMotor|outboard motor]], on the transom, is an engine and a propeller in one: it burns fuel and swivels as you steer.
- A [[ShipScrew|screw and rudder]], under the stern, pushes harder than a propeller but needs engines; its rudder turns the boat only while it moves. A [[ShipFunnel|funnel]] is an engine worth three.
- A [[SailMast|mast and mainsail]] needs no fuel: forward sets the sail, and the sea wind drives the boat, best with the wind on its side, a little less running before it, and not at all straight into it. The wind turns slowly round over a few days.
- A [[Foresail|bowsprit and foresails]] at the bow, a jib and a staysail, lets every sail aboard draw closer to the wind: a boat with one points higher before it is in irons, and goes better close-hauled.
- The wind freshens in the rain, and blows hardest in a thunderstorm. The sails take a reef, then a second, as it freshens: they come down a little and push less, so that a boat in a storm sails about as hard as in a fair breeze, and keeps on its feet.
- At the helm of a boat with sails, the wind rose in the corner shows where the wind comes from against the bow, how hard it blows, the point of sail (running, broad reach, beam reach, close reach, close-hauled, in irons), how much the sails draw there, and the reefs taken. The pennant at the masthead streams with the wind, and the wind streaks the water around you, the more the harder it blows.

A dye used on a hull, a wheelhouse, a deckhouse, a funnel or a lifeboat paints it, one dye a module: blue dyes give navy, white and light gray white, red, orange, pink and magenta red, green and lime green, black and gray black, and brown or yellow bring back varnished wood. Hulls take the colour on their topsides, with a boot stripe that stands out of it; houses on their walls, with a trim to match. The antifouling, the decks and the brass stay as they are.

Under the deck, a boat can have rooms. The 5- and 7-wide hulls have hollow pieces: [[HollowHull|hold sections]], a [[HullBulkhead|bulkhead]] to shut each end of a hold, and a [[HullCompanion|companionway]], whose open hatch and ladder take you down and back up. The hold is 2 blocks high: walk in it, build in it, put bunks, chests or an engine room there. The air it shuts in floats the boat as high as a full hull, and the weighted keel under it keeps the boat upright. No water comes in by the hatch, but a hole under the waterline floods the hold.

Out on the open sea, a swell runs under the boats: they heave, pitch and roll with it, a small boat more than a big ship, and more still in rain and storms; ponds and narrow bays stay calm. A boat under way throws spray off its bow and leaves a wake of foam that fades behind it. You hear the water slap on the hull, and a wooden hull creak as it rocks.

Big ships are built of the 9-wide hulls: a [[GreatBow|great bow]], [[GreatHull|great hull sections]] and a [[GreatStern|great stern]], and below deck [[GreatHollowHull|great hold sections]], a [[GreatBulkhead|great bulkhead]] and a [[GreatCompanion|great companionway]], whose hold is 3 blocks high. On their decks:

- A [[PassengerDeck|deck of cabins]], seven blocks wide and five long, stacks on the roof of the one under it: two or three make the decks of a liner. A [[ShipBridge|bridge]] on top is the helm, its wings out to the ship's sides.
- A [[DeckCrane|deck crane]]: use it empty-handed and it lifts what the nearest container ashore holds (a chest on the quay, within 10 blocks across and 9 down) into the nearest container aboard, as much as fits; sneak and use it to bring the cargo back ashore. Its jib swings out, its hook goes down for the load and brings it over; it is busy a few seconds.
- A [[SternRamp|stern ramp]] stands at the stern as a door. Use it to lower it: its end comes down onto the quay or the shore behind, or hangs over the water. Drive a car up it, stop on the deck, and the car rides with the ship, wherever it sails, until you drive it off. Use the ramp again to raise it, if nothing stands in its way.

The `ferry` and the `liner` are built so: `/vehicle spawn ferry`, `/vehicle spawn liner`.

## Under the sea

A submarine is built of pressure hulls, 5 wide and 5 deep: a [[PressureBow|submarine bow]], [[PressureHull|pressure hull]] sections, a [[PressureStern|submarine stern and screw]] to close the run, and between them [[BallastTank|ballast tanks]]. Each section holds a room 3 wide and 2 high over a floor of batteries; sections end to end share it, and a tank, the bow or the stern shuts it. [[PortholeHull|Portholes]] let you look out at the sea, a [[ConningTower|conning tower]] carries the sail and the hatch, and a [[HelmSeat|helm seat]] on the floor of the room is the helm. Its windlass, the core, goes on the deck.

- **Diving.** At the helm, Sneak floods the ballast tanks: the boat grows heavier and goes down. Jump blows them, and it rises. Let go of both under the surface and it keeps its depth: its tanks take in or let out what it needs, and its planes hold it at the height you let go at. At the surface, the tanks stay as they are.
- **The hatch.** Use the conning tower to open or shut its hatch, aft of the sail, over a ladder down into the room. It does not open under the water, and the tanks do not flood while it is open: shut it before you dive.
- **Breathing.** The air in the shut room stays there: the crew breathes at any depth, and sees the sea through the portholes.
- **The screw.** The stern's electric motor is worth three engines and burns the boat's fuel; the rudder steers.
- **The gauge.** At the helm, the line over the hotbar gives the depth under the surface and how full the tanks are.
- A [[Searchlight|searchlight]] on the deck throws a strong beam ahead while the boat is under way, under the water at any hour and above it by night. Use it to switch it off or on.

A [[DivingBell|diving bell]] hangs from a davit on a boat's transom. Use it to lower the bell on its cable to a block above the bottom, 24 blocks down at most, and again to hoist it. The bell keeps its air at any depth: swim up into it to breathe, or climb down its cable.

The `submarine` and the `tender`, which carries a diving bell, are built so: `/vehicle spawn submarine`, `/vehicle spawn tender`. On the showground, they float over a pit dug deep enough to dive in.

## The harbour

A harbour is built of [[QuayStone|quay stone]], edged with [[QuayEdge|quay edge]] along the water, with [[Bollard|bollards]] on it to moor to.

- **Mooring.** Use a [[MooringLine|mooring line]] on a boat, where you want it made fast, then on a bollard or a [[MooringBuoy|mooring buoy]] within 24 blocks: a rope joins them. It hangs slack while the boat lies quiet, and holds it, taut, against the wind, the swell and its own engines. Use it again on the boat, or empty-handed on the post, to cast it off and take it back. A boat takes up to eight lines. Break the bollard or the buoy, and its lines part and fall there.
- **Buoys** are put in the water: their float rides the swell over them.
- A [[LighthouseLantern|lighthouse lantern]] shines all the time, and by night it sweeps a beam round over the sea.
- A [[Slipway|slipway]] is a greased timber way: a boat on it slides along it, the way it was laid, away from who laid it, and off its end into the water.
- A [[ShipGantry|ship gantry]] at the head of a slipway, beside its first block or a block above it, builds boats only, on the slipway, from what you carry and the chests beside it (in Creative for nothing), then lets them slide down into the water.

The showground of the vehicles has a harbour along its basin: a quay with boats moored to it, a buoy, a lighthouse at its end and a slipway with its gantry.

## Trades of the sea

The sea also gives a living:

- A [[TrawlWinch|trawl gallows]] at the stern, facing ahead: use it empty-handed to shoot the net, and again to haul it. While the net streams astern and the boat makes way on the open sea, over 6 blocks of water at least, sea fish (cod, mackerel) go into the chests and holds aboard: the more, the faster it tows and the deeper the water. It takes nothing at rest, in ponds and rivers, or over the shallows. The `trawler` carries one.
- A [[CrabPot|crab pot]] used on the water sinks to the bottom, and a buoy marks it. Under 3 blocks of water at least, it slowly fills with crabs and lobsters; use the buoy to haul it, and the pot stays down, baited again. Sea fish, crabs and lobsters cook in a furnace.
- A [[TradePost|harbour office]] is a chest that hands out delivery contracts: each day, it fills with [[CargoCrate|cargo crates]] bound for other offices at least 256 blocks away, the same for everyone. Put them in the office they are bound for (the crate's tooltip says where): it pays in coins, the more the farther. A route needs two offices, placed by players.
- A [[Lifeboat|lifeboat]] used empty-handed is lowered beside its ship and becomes a launch of its own, with an outboard and a seat: drive it ashore or to another ship, bring it back alongside, and use its empty chocks to hoist it aboard again.

## Driving

Sit at the helm with the right button, and leave it with **Leave the helm** (F).

| Key | At the helm |
|---|---|
| Move forward, Move backward | Throttle, ahead or astern (slower) |
| Move left, Move right | Steer |
| Jump | Rise: climb on balloons, pull up on wings; on a car, which has nothing to climb with, the brake |
| Sneak / fly down | Sink, dive |

While you drive, a line over the hotbar tells the speed, the height and the fuel left. In third person the camera follows the whole vehicle.

A car whose wheels do not carry it, two on one side or one at each end, rests on its hull: the hull drags on the ground and the car barely moves. The line over the hotbar says so; put wheels at its four corners.

A level wing lifts as if tilted up a little: a plane built flat takes off once it goes fast enough. Pull up to climb sooner.

## Aboard

Walk on a moving deck as on the ground: you go with it, it turns under you and your view turns with it. Walk off its side, or let it lean too far, and you are in the world again, with the speed it had.

## Crashes

The harder a vehicle hits, the more of it breaks, from where it hit inward:

- **A landing or a bump** breaks nothing.
- **A rough hit** breaks modules down: an [[IronIngot|iron ingot]] repairs each.
- **A hard one** takes parts off, the softer first: glass and wool before wood, wood before iron. They lie where they fall: take them apart as any vehicle, what their chests hold too.
- **At full speed**, modules burst into [[HullPlate|hull plates]], four of which melt back into an iron ingot, and a tank that still holds ergol blows up.

Those aboard are hurt too, and do not survive the hardest crash. Landing legs take part of the shock. Two vehicles that meet share it, and the lighter suffers more. At the helm of a ship, an alarm says when to brake. A vehicle cut in two goes on as two vehicles, each with the speed it had.

A vehicle pushes aside whoever stands in its way; faster than 6 blocks a second, it hurts them too, the more the faster.

## Good to know

- A vehicle stops where the world is not loaded around it, and waits.
- A vehicle in the world is saved with it, at its place.
