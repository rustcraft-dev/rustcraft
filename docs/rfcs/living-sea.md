# The Living Sea: an ocean overhaul

**Status:** accepted and built 2026-12-17, the eighteen lots of the five waves. The vision (in-game shots of today, six concept arts, the swell
demonstrator, the sea-floor section, the sea atlas, decisions) is the artifact "La Mer vivante"
(https://claude.ai/artifact/BVBn9kkumPeWaDfEVP8Cqz, private to the owner).

## Intent

The owner asked for a "majestic" overhaul of the oceans and approved the plan of the artifact as
proposed ("ok très bien, implémente ça"), so every decision below is the artifact's
recommendation.

Today (main 7f2885f31):

- the oceans are 31 % of the world (climate map of seed 42) but three biomes (`shallow_ocean`,
  `ocean`, `deep_ocean`) that differ only by their map colour: sand on sand, no temperature;
- the deepest water is about 35 blocks (`OCEAN_DEPTH` 28 in `terrain.rs`, floor near y 29 for a
  sea at `SEA_LEVEL` 62), and the floor is flat sand;
- the surface is a plane: the waves are a normal only (`water_normal` in `chunk.wgsl`, three
  waves of slope 0.012), plus the rain rings and the screen-space reflections;
- under water, each water cell takes one level of sky light, so at 15 blocks it is night; the
  fog is one colour from 4 to 64 blocks (`camera/underwater.rs`);
- life: seagrass, kelp, three reef colours, two fish (Glintfin, Shoalback) in shoals of 3 to 6,
  wrecks with treasure maps (`server/src/world/generation/ocean.rs`);
- no sound of the sea; the ambience beds are wind, birds and crickets;
- seen in the places harness: at 18:24 the sea turns into a white field under a night sky (to
  confirm and fix in lot 1).

## Decisions (D1–D8 of the artifact)

1. **A visible swell, collisions on the block.** The skin of the sea moves (up to 1.5 blocks in a
   storm); swimming, sinking and building stay on the block grid.
2. **Which worlds.** Waves 1, 2 and 4 change every world, old ones included. Waves 3 and 5 change
   the generation: new worlds only, behind the Atlas biome set (`WorldGenSettings::biomes`), the
   Classic set stays byte-identical.
3. **Depth tripled** in new worlds: abyssal plain near y −20 (about 80 blocks of water), trenches
   down to y −100 (built: down to about y −48, as bedrock lies at −64). No cave within 8 blocks of
   the sea floor, except the sea caves of wave 5.
4. **No tides.** Swell and foam instead.
5. **Continuous light in water.** The loss of one sky-light level per water cell is replaced by a
   continuous attenuation in the shader. Deep lakes change look too.
6. **Danger chosen, not suffered.** Sharks only offshore and in trenches, livelier at night; never
   on the shelf nor near beaches.
7. **One plan with the Atlas.** Waves 3 and 5 are the content of the Atlas's wave 3, "the
   waters" (`docs/rfcs/biome-atlas.md`).
8. **The shared swell first.** The swell function (socket S2) is the source of buoyancy for the
   boats of `feat/naval`; it ships before the naval lots that make boats pitch.

## Principles of the code

- **Shared and deterministic.** The swell is a pure function of position, server time and wind,
  in `shared`, mirrored in WGSL; a test pins both to the same values.
- **Data first.** A sea biome's look (absorption colour, foam, fog, sound) is a field of
  `biomes.ron`, neutral by default; code reads fields and tags, never a biome key.
- **Old worlds unchanged where the generation is concerned** (D2), pinned tests stay pinned.
- **Measured.** Each wave ends with pictures of the same places (`e2e::places`, seed 42, Atlas,
  centre 700 0: warm coast near x 740 z 0, deep ocean near 0 0) and, for the shaders, the frame
  time in the bench before and after.
- **Every wave builds `just play`** in the worktree at its end.

## The engine sockets

| Socket | What | Where | Wave |
|---|---|---|---|
| S1 Sea map | per-column data beside the water tint: depth under the surface, distance to the shore | `client/src/world/rendering/climate.rs` (`water_map`, binding 113) | 1 |
| S2 Shared swell | `shared::sea::swell(x, z, time, wind) -> (height, normal)`, Gerstner waves, mirrored in WGSL | new `shared/src/sea.rs` | 1 |
| S3 Sea sheet | a mesh that follows the camera, rings of detail; hides the top faces of sea-level water open to the sky within its radius | new `client/src/world/sea/` | 1 |
| S4 Water light | continuous attenuation by depth, caustics, shafts | `chunk.wgsl` water path, client lighting | 1–2 |
| S5 Schools | one server entity per school, fish animated by the client | mobs | 2 |
| S6 Sea relief | sea-floor terms of `TerrainNoises`, Atlas only | `shared/src/world/terrain.rs` | 3 |
| S7 Sea biomes | `ClimatePoint::depth` read, `sea:` look field in `biomes.ron` | `shared/src/content/biomes.rs` | 3 |
| S8 Soundscape | biome ambience beds for sea and shores, a low-pass while the head is under water | `rc_audio`, client audio | 1 |

## Waves and lots

### Wave 1, the surface (client only, every world)

- **L1 Colour by depth.** S1 (depth, shore distance per column); the sea's colour follows the
  real depth under the surface (turquoise over sand, navy offshore); S4 base: continuous light
  attenuation under water instead of one level per cell. Fix the white sea at dusk.
- **L2 The swell.** S2 + S3. Amplitude by wind and weather, damped in shallow water (shoaling).
  Floating things (dropped items, boats of today) bob on the same function.
- **L3 Foam and surf.** Foam bands on the shore from S1, around emerging blocks, whitecaps on
  crests over a threshold, wakes behind boats and swimmers.
- **L4 The sound of the sea.** Surf by distance to the shore and swell, open sea wind, gulls by
  day; under water, every sound low-passed and a low drone.

### Wave 2, under the surface (client, every world)

- **L5 Caustics, shafts, Snell's window.**
- **L6 Marine snow, bubbles, glowing plankton at night** (on foam and wakes).
- **L7 Living schools.** S5: 50–300 fish per school, avoid swimmers.

### Wave 3, the floors (new worlds; Atlas wave "waters")

- **L8 Sea relief, depth ×3.** S6: shelf, slope, abyssal plain, seamounts and volcanic islands,
  trenches, canyons.
- **L9 Twelve sea biomes** (temperature × depth): icy shore, cliffs and tidal flats, mangrove;
  kelp forest, seagrass meadows, lagoon and reef; sea ice, high sea, blue water; abyssal plain,
  trench, hydrothermal fields. S7.
- **L10 Sea blocks:** corals in six shapes, sponges, anemones, posidonia, pebbles, mud, sea ice,
  shells.

### Wave 4, the giants (every world)

- **L11 Whale and calf.** **L12** Dolphins, turtles, rays, jellyfish, crabs, octopus.
  **L13** Sea birds (gannets diving on schools). **L14** Sharks (D6) and currents.

### Wave 5, the open sea (new worlds, except L18)

- **L15 Coasts:** sea cliffs, stacks, arches, coves, sea caves. **L16** Atolls, archipelagos,
  volcanic islands. **L17** Rare wonders: sunken city, ship graveyard, blue hole, barrier reef,
  sargasso sea. **L18** Storm at sea (swell up to 1.5 blocks, spray, boats pitch; with
  `feat/naval`). Built 2026-12-17: the boats float on `shared::sea` (`shared::sea::surface`
  over the columns of the open sea, `sea_depth`; the wind of `SeaWeather`, which follows the
  weather as fast as the clients' levels), the naval stand-in swell is gone
  (`shared::vehicles::swell` keeps `water_top` and `openness` for the trades); one wake per boat
  (the shaders' rings on the open sea, the naval foam ribbon on every other water);
  from `STORM_WIND` the crests break all along, streaks of foam lie along the wind, spray is torn
  off the crests (`world/sea/spray.rs`), the water darkens and a storm bed roars
  (`ambient/storm_sea`).

## Risks

- **The sheet and the chunks disagree** at the edge of its radius: the sheet fades its amplitude
  to zero at the rim, where it meets the flat top faces.
- **Players see the block grid through the swell** when swimming at the surface: the sheet is
  drawn only from above; from below the top faces stay.
- **Frame time:** the sheet is one draw call of about 40k vertices; caustics one texture read per
  underwater fragment; measured each wave.
