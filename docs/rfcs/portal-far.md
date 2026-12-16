# The portal gun without a limit

Status: approved by the owner 2026-12-15 (study "Portal gun sans limite",
https://claude.ai/artifact/Uz5V6846DDcPFCf6yfB9nv, every recommendation D1–D7 taken). Follows
`solar-system.md` and `round-earth.md`; the portals themselves are
`docs/superpowers/specs/2026-10-20-portals-design.md`.

The portal gun reaches anything one sees: a mountain 3 000 blocks away, the Moon in the sky, the
Earth seen from Rouille. A portal shot on the Earth from Rouille opens there, shows the Earth under
its own sky, and one walks through.

## 0. Decisions of the owner

| | Decision |
|---|---|
| D1 | No limit, in one's own world and from one world to another. |
| D2 | A far shot flies, 0.4 to 4 s by its length; its geometry is frozen when it is fired. |
| D3 | A scope (hold the zoom key with the gun) shows the true blocks at the aimed point; without it, a far shot snaps to the ground. |
| D4 | In survival, a far shot costs one charge, taken from the electricity network. |
| D5 | Players, mobs and dropped items go through; vehicles do not. |
| D6 | Refused into protected zones (spawn protection, another player's hearth, mini-games); each pack may cap the reach. |
| D7 | The velocity through a portal is the portal's transform, as now: no orbital velocity added. |

## 1. Two shots

- **Near shot** (aimed block within `PORTAL_GUN_REACH` = 128 of the player's centre, in its own
  frame, in loaded chunks): unchanged. Instant, predicted by the client, `shoot_portal`.
- **Far shot**: everything else. Same click. The server traces it (`§2`), and it flies (`§3`).
  The client does not predict the portal of a far shot; it predicts the bolt.

## 2. The trace

A far shot is traced once, on the server, at the tick it is fired, with the time of the planets
(`PlanetClock`): a pure function in `shared` (`world/portal_far.rs` or the like), which the client
runs too to draw the bolt and the aim. Like a traveller (`Solar::crossing`), the ray goes from
frame to frame; in each frame it looks for a hit in the way that frame holds its ground:

1. **In its own frame.** The voxel traversal of today in loaded chunks, skipping empty and absent
   chunks at once. Beyond the loaded chunks, the ground is the *surface height* of the
   generation (no chunk is generated to trace). On a round world the ray goes straight **in the
   picture** (`world/chart.rs`, `Sheets::on_ball`/`off_ball`), not in the flat map: what is hit is
   what is seen. Up to the ceiling of the frame.
2. **At the edge of the frame.** `Solar::crossing` (or its parts) takes the ray's point and its
   direction into the next frame, as it does for a ship, without the 16 blocks of margin.
3. **In open space.** Spheres placed at the time of the shot (`Solar::place`): the planets, the
   Moon, the Earth's ball (radius 1 600), the Sun (absorbs the shot: refused). The belt is the one
   voxel case on the way. Done in `f64`. A ray that meets nothing in 100 000 blocks of space is
   refused (nothing to hit).
4. **On a ball.** The point hit, its relief included where it is known, is a column of its ground
   (`Sheets::column_under`, or the shooter's sky anchor on a flat world); its height is the
   surface height there.

The result: the segments of the path, each in the map coordinates of its frame (for the bolt),
and the end: a target cell and face (or a column to snap on), or a refusal (`Sun`, `Nothing`,
`Protected`, `NoCharge`).

## 3. The flight

- Flight time `min(4, 0.4 + gap / 9000)` s, `gap` the length of the path, counted in ticks.
- The server keeps the pending shot (shooter, colour, end, arrival tick), asks for the chunks
  around the end at once (loaded or generated), and at arrival runs `fit_portal` there.
- **Snap** (D3): the face hit if a portal fits on it; otherwise the best place within 8 blocks,
  floors first, then walls, nearest first. None: refused (`NoRoom`).
- Chunks not ready at arrival: the shot waits up to 2 s more, then is refused.
- Every player sees the bolt on the segments of the path that lie in its own frame. At arrival,
  the portal opens (portal updates) or the bolt dies with its reason, told to the shooter.
- A new shot of the same colour replaces a pending one.
- As built: a far shot of a colour is traced no sooner than a second after the last one of that
  colour (`rules::SHOT_INTERVAL_TICKS`; one sooner is refused `TooSoon`, takes no charge, and
  ends as a near shot), so that a player clicking fast traces and makes chunks a few times a
  second at most. A near shot of a colour, or the player's portals closed (leaving, a mod's
  `clear-portals`), cancel the far shot of that colour flying; its charge is not given back. A
  shot refused at landing gives its charge back only when its chunks did not come in time
  (`Unloaded`): no room, a protected place and the sun are the shooter's aim.
- The chunks the shots flying and the scopes need are asked for at each world tick on their own,
  kept, but not part of the players' reaches, which each shot would change: the server would
  list again the chunks of every player (80 ms of a tick at a render distance of 64).
- Past the loaded chunks, the ground is sampled with steps as long as half the height over it,
  and at least 1/64 of the way gone, then halved down to a quarter of a block once under it: a
  ray grazing a plain reads some 350 columns of the generation for 8 000 blocks (6 ms in a
  release build), not 4 096 (62 ms); 1 024 at the most.

## 4. Through a portal from one world to another (D5, D7)

A portal is two places of the map; crossing is the transform between their frames
(`Portals::through`), whatever the frames. What depends on the frame follows the position: the
weight (`Pull`), the air, the music, the minimap, the sky anchor, the gravity turn. Players, mobs
and dropped items cross; vehicles do not.

The server keeps loaded and simulated the chunks around every portal whose twin is approached by
a player (the whole render distance, as for the view today), and around each portal 2 chunks
when no one is near, bounded per player.

## 5. The view through a portal into another world

The camera of a portal draws the twin's place as it is there:

- its sky (`Solar::view` at the twin), its sun and the light of its sun (a light of its own on
  the render layer of the portal camera; shadows near only), its weather (already per twin) and
  its fog;
- the bending of a round world around the twin (`chart.rs`: one chart per view, the portal
  camera's chart computed at the twin, read by `chart.wgsl` per view).

As built (L4, `portal/elsewhere.rs`): up to two other frames are seen at once, each a view with
its own `Sight` and `Sky`, from its camera of the first level. A ball other than the player's is
seen only through its twin's cameras, so "one chart per view" is one chart per ball: a chunk's
`MeshTag` carries the slot of its chart (0 the player's, 1–2 the views'), and the tables of the
balls are layers of one texture, those of the views' balls only while there are some. The view's
light is a directional light on the layers of the world plus a layer of its sky; for the time Bevy
lists the lights of the views, each view is given its sky's layer alone, so that it gets that
light alone. Bevy's physical atmosphere is one for all cameras: these views draw the plain sky
(clear colour, fog, ambient light of their frame), and the player's sky meshes are taken out of
what they see. Not drawn yet in them: the halos, the belt, the clouds and the near land of the
balls, and the rain stays the player's world's. A view onto the round Earth colours its sky at
the time of day of the place it looks at (`world::solar::hour_lag_of`, as the player's
`LocalHour`); its sun stays turned by the world's clock.

## 6. The scope (D3)

Holding the zoom key with the gun, aiming beyond 128 blocks, opens a viewfinder: a portal-like
camera over the point the far trace ends on, looking down the ray, with the chunks around it
streamed by the server (as around an approached twin), at most one per player, moved after the
aim rests 0.3 s. Aiming in the viewfinder picks a cell and face of those chunks; the shot then
carries it, and the server takes it if it lies within 24 blocks of its own trace's end.

As built: the server takes a place the scope looks at only from a player holding the gun, with the
portals module on and far shots allowed by the world's reach, and, when it moves to another chunk
(at most four times a second), only within 4 chunks of the end of its own trace along the aim. A
face picked is taken only if it is the first face seen from where the scope's camera stands on
the way of the server's trace (`ScopePick::in_sight`), and a portal snapped near the face hit only
on a place the air in front of that face reaches: never inside a room shut all round, nor under a
roof.

## 7. Rules (D4, D6)

- **Charge.** In survival, a far shot takes one charge of the gun; the gun is charged on the
  electricity network (`power/`), like other powered things. A near shot is free. Creative: free.
- **Protected.** Refused into spawn protection, another player's hearth, and the zones of a
  mini-game; a pack can set the gun's reach (default: 128 in a pack that says nothing, so the
  Chambers lanes keep their walls; unlimited in survival and creative worlds).

As built (L6, `world/portal_far/rules.rs`):

- The charges are on the gun's stack, `ItemType::Charged { charges }` (a gun never charged is
  `Generic`, none), at most 8: saved with the inventory and the chests, shown as a cyan bar in its
  slot and in its tooltip. No item was charged from the network before; the gun takes the
  smallest way: shot into a battery within reach of a hand, it plugs in and takes a charge per
  50 kJ the battery holds (a full battery, 400 kJ, fills it), and opens no portal. The server
  alone charges it, as only it knows what the battery holds; the client predicts no portal there.
- The server checks the rules before it traces a far shot (`fire_shot`): no far shot under the
  reach; no charge, refused `NoCharge` and ended as a near shot; past the reach, ended as a near
  shot; one that flies takes its charge. The client predicts its bolt by the same rules.
- The reach is the world rule `portal_gun_reach` (0, the default: no limit; up to 128: no far
  shot), set by `/gamerule`, the menus of a new world, or a mod (`rules.set-number`): no new API.
  A server of the network's games (`--network-pack`) starts with 128, which its pack's mod may
  change in its `init`.
- Protected (`is_protected`, checked on the wall the portal opens on): within 16 blocks of the
  spawn along x and z for a player who is not an operator (no spawn protection existed before;
  the player of a solo world is one), and outside the build zones a mod gives its players. The
  hearths of players no longer exist (the Hearths game was removed), so none is checked.

## 8. Lots

| Lot | What | Playable |
|---|---|---|
| L1 | Far shot in one's own world: trace (§2.1), flight (§3), snap | shoot 3 000 blocks away |
| L2 | Far shot from one world to another (§2.2–2.4) | shoot the Earth from Rouille |
| L3 | Crossing between worlds, zones kept (§4) | walk from Rouille to the Earth |
| L4 | The view of the other world (§5) | see the Earth's night from Rouille's day |
| L5 | The scope (§6) | aim to the block |
| L6 | Rules, Codex, changelog (§7) | |
