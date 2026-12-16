# Features and modular tiers

This page maps every gameplay feature of rustcraft to the code that owns it, the content data it
reads and the toggles that turn it off, and defines the three tiers that features are sorted
into. [ARCHITECTURE.md](../ARCHITECTURE.md) explains the crates; this page explains where a
feature lives inside them.

## The three tiers

**Tier 1, the core engine.** What every world needs whatever is played in it: chunks and the
chunk map, the block and item registries (`crates/shared/src/content/`), the network messages, codec and
channels, the player simulation (movement, collision, inventory), terrain and biomes, saving,
joining and the session, rendering, meshing, audio playback and the UI framework. Tier 1 knows no
feature by name: it offers hooks, registries and generic data that features plug into.

**Tier 2, built-in feature modules.** Features compiled into the game (Rust in `shared`,
`server` and `client`) because they need the simulation, the renderer or the network at a level
the mod API does not reach: spells, wings, ziplines, portals, gravity crystals, combat. Each one
should own its files (`crates/shared/src/players/<feature>.rs`, `crates/server/src/<feature>/`,
`crates/client/src/<feature>/`), its messages and its content file, and be turned off by a
`WorldRules` field (`crates/shared/src/world/rules.rs`, `/gamerule`) where it can be.

**Tier 3, data packs and WASM mods.** Content and behaviour loaded at run time with no rebuild of
the game: the `.ron` files of `assets/content/rustcraft/`, the content packs beside it (the Abyss,
`assets/content/abyss/`) and the network packs of the official server (`games/*/`). Their
mods are Rust built for `wasm32-wasip2` against `sdk/modapi` (and `sdk/minigame-kit` for
the mini-games); see [MODS.md](./MODS.md), [MINIGAMES.md](./MINIGAMES.md) and
[content-format.md](./reference/content-format.md).

## Guardrails for a new feature

1. **Lowest tier first.** Make it data (a `.ron` entry, Tier 3) if it can be; a mod (Tier 3) if
   the mod API can express it; only then Rust (Tier 2). A missing hook of the mod API is added to
   `sdk/modapi` and `crates/server/src/mods/` rather than the feature being written in Rust.
2. **No feature names in Tier-1 files.** A Tier-1 file does not branch on a feature
   (`if abyss`, `BlockId::ZiplineCable`, a `Spell` variant): it exposes a registry, a trait or a
   generic field, and the feature registers itself. `crates/shared/tests/tier1_boundary.rs` counts the
   known leaks in watched Tier-1 files and fails when one grows; lower its ceilings as features
   are extracted.
3. **One home per feature and side.** A Tier-2 feature keeps its logic in its own files on each
   side rather than spread through `handlers.rs`, `movement.rs` or `render.rs`; the core calls
   into it from one place.
4. **A toggle.** A Tier-2 feature a server may not want (a mini-game, a kit) is turned off by a
   `WorldRules` field, a server option or the absence of its pack, never by a code change.
5. **Data out of the code.** Numbers, recipes, items and blocks of a feature go in its content
   file (`assets/content/rustcraft/<feature>.ron`), so tuning it rebuilds nothing.
6. **Protocol discipline.** A new message adds a file to `crates/protocol/changes/` (the build
   counts them into `PROTOCOL_ID`; no number is written by hand), and lives in the messages of
   its feature, not in a generic catch-all.

## Feature inventory

Paths are relative to the repository root. "Rules" are the fields of `WorldRules`
(`crates/shared/src/world/rules.rs`), set by `/gamerule` or by a mod for its map. Status: **core**
(Tier 1, stays), **module** (Tier 2, already mostly in its own files), **tangled** (Tier 2 with
parts inside Tier-1 files), **pack** (Tier 3, loaded at run time).

| Feature ID | Tier | Owning code (shared / server / client) | Content data | Current toggles | Modularization status |
|---|---|---|---|---|---|
| `core.world` (chunks, chunk map, terrain, biomes, blocks, items) | 1 | shared: `crates/shared/src/world/chunk.rs`, `crates/shared/src/world/chunk_map.rs`, `crates/shared/src/world/terrain.rs`, `crates/shared/src/world/biome.rs`, `crates/shared/src/world/blocks.rs`, `crates/shared/src/world/items.rs`, `crates/shared/src/content/` / server: `crates/server/src/world/generation.rs`, `crates/server/src/world/save.rs`, `crates/server/src/world/load_from_file.rs`, `crates/server/src/world/unload.rs`, `crates/server/src/world/broadcast_world.rs` / client: `crates/client/src/world/rendering/`, `crates/client/src/world/data.rs` | `blocks.ron`, `materials.ron`, `nature.ron`, `ores.ron`, `palette.ron`, `palette_dyes.ron`, `recipes.ron`, `tools.ron`, `structures.ron` | — | core; `chunk_map.rs` still holds the ziplines (see the audit test) |
| `core.net` (messages, codec, channels, join, session) | 1 | shared: `crates/shared/src/messages/`, `crates/shared/src/codec.rs`, `crates/shared/src/channels.rs` / server: `crates/server/src/network/` / client: `crates/client/src/network/` | — | — | core; `crates/shared/src/messages/mod.rs` and `crates/server/src/network/handlers.rs` carry many feature variants |
| `core.player` (movement, collision, inventory, simulation) | 1 | shared: `crates/shared/src/players/movement.rs`, `crates/shared/src/players/collision.rs`, `crates/shared/src/players/inventory.rs`, `crates/shared/src/players/simulation.rs`, `crates/shared/src/players/blocks.rs` / client: `crates/client/src/player/controller.rs`, `crates/client/src/input/` | — | `sliding`, `mantling`, `wall_kicking`, `bouncing` | core; `movement.rs` calls wings, ice axes, zipline and air moves directly |
| `core.client` (rendering, audio, UI, camera) | 1 | client: `crates/client/src/world/rendering/render.rs`, `crates/client/src/world/rendering/meshing.rs`, `crates/rc_audio/src/playback.rs`, `crates/client/src/ui/`, `crates/client/src/camera/` | `assets/lang/` | client settings | core; `render.rs` and `playback.rs` name the Abyss (audit test) |
| `core.mobs` (mobs, wildlife, spawning, pathfinding) | 1 | shared: `crates/shared/src/world/mobs.rs`, `crates/shared/src/content/mobs.rs`, `crates/shared/src/messages/mob.rs` / server: `crates/server/src/mob/mod.rs`, `crates/server/src/mob/behavior.rs`, `crates/server/src/mob/spawning.rs`, `crates/server/src/mob/path.rs`, `crates/server/src/mob/wildlife.rs` / client: `crates/client/src/mob/` | `mobs.ron` | `mob_spawning` | core registry; kinds still listed in Rust |
| `core.sky` (day, weather, clouds, wind) | 1 | shared: `crates/shared/src/world/weather.rs`, `crates/shared/src/world/wind.rs` / server: `crates/server/src/world/weather.rs` / client: `crates/client/src/world/weather.rs`, `crates/client/src/world/clouds/`, `crates/client/src/world/celestial.rs`, `crates/client/src/world/precipitation/`, `crates/client/src/audio/weather.rs` | — | `daylight_cycle`, `weather` | core; the Veil's clouds live in `crates/client/src/world/clouds/` |
| `survival` (health, hunger, fire, sleep, death, experience, armour, effects) | 2 | shared: `crates/shared/src/players/game_mode.rs`, `crates/shared/src/players/hunger.rs`, `crates/shared/src/players/thermal.rs`, `crates/shared/src/players/fire.rs`, `crates/shared/src/players/sleeping.rs`, `crates/shared/src/players/experience.rs`, `crates/shared/src/players/armour.rs`, `crates/shared/src/players/effects.rs` / client: `crates/client/src/ui/hud/health.rs`, `crates/client/src/ui/hud/food.rs`, `crates/client/src/ui/hud/experience.rs`, `crates/client/src/ui/menus/death.rs` | `tools.ron`, `materials.ron` | game mode, `hunger`, `natural_regen`, `fall_damage`, `item_drops` | module |
| `magic` (spells, glyphs, ether, runes) | 2 | shared: `crates/shared/src/players/spells/`, `crates/shared/src/players/ether.rs`, `crates/shared/src/world/ether.rs` / server: `crates/server/src/spells/`, `crates/server/src/world/ether.rs` / client: `crates/client/src/spells/`, `crates/client/src/player/ether.rs` | `spells.ron`, `runes.ron` | `blinking` (ether runes); spells have none | module |
| `air` (wings, air moves, air accessories) | 2 | shared: `crates/shared/src/players/wings.rs`, `crates/shared/src/players/air.rs`, `crates/shared/src/players/air_moves.rs`, `crates/shared/src/players/accessories.rs` / client: `crates/client/src/player/air_moves.rs`, `crates/client/src/player/accessories.rs`, `crates/client/src/ui/hud/wings.rs`, `crates/client/src/ui/hud/rocket_fuel.rs`, `crates/client/src/ui/hud/active_accessory.rs`, `crates/client/src/ui/hud/accessory_feedback.rs`, `crates/client/src/audio/glide.rs` | `tools.ron`, `crafting.ron`, `emberforged.ron` | `gliding`, `flapping`, `air_jumping`, `rocketing`, `slow_falling`, `charged_jumping`, `slamming`, `gusting`, `dashing`, `jetpacking`, `magnetising` | tangled: called from `crates/shared/src/players/movement.rs` |
| `traversal` (grapple, ziplines, ice axes, rift pearls) | 2 | shared: `crates/shared/src/players/grapple.rs`, `crates/shared/src/players/zipline.rs`, `crates/shared/src/players/ice_axes.rs`, `crates/shared/src/world/zipline.rs`, `crates/shared/src/world/pearl.rs` / server: `crates/server/src/world/ziplines.rs`, `crates/server/src/mob/pearl.rs` / client: `crates/client/src/player/grapple.rs`, `crates/client/src/player/zipline.rs`, `crates/client/src/audio/zipline.rs`, `crates/client/src/ui/hud/grapple_hint.rs` | `ziplines.ron`, `tools.ron` | `grappling`, `ziplining`, `climbing`, `rift_pearls`, `rift_pearl_damage`, `rift_pearl_cooldown` | tangled: ziplines in `crates/shared/src/world/chunk_map.rs` |
| `combat` (crossed blades, fencing, bow, shield) | 2 | shared: `crates/shared/src/players/melee.rs`, `crates/shared/src/players/fencing.rs`, `crates/shared/src/players/bow.rs`, `crates/shared/src/players/shield.rs`, `crates/shared/src/players/hands.rs` / server: `crates/server/src/mob/combat.rs`, `crates/server/src/mob/arrow.rs` / client: `crates/client/src/player/blows.rs`, `crates/client/src/player/off_hand.rs`, `crates/client/src/player/duel.rs`, `crates/client/src/audio/blows.rs`, `crates/client/src/ui/hud/hit_marker.rs`, `crates/client/src/ui/hud/duel_bars.rs` | `tools.ron`, `crafting.ron` | `pvp`, `combat` (`classic` / `crossed`) | module |
| `engineering` (signal, logistics, rails, TNT) | 2 | shared: `crates/shared/src/world/signal.rs`, `crates/shared/src/world/logistics.rs`, `crates/shared/src/world/rails.rs`, `crates/shared/src/world/explosion.rs` / server: `crates/server/src/world/signal.rs`, `crates/server/src/world/logistics.rs`, `crates/server/src/world/explosion.rs`, `crates/server/src/mob/minecart.rs` / client: `crates/client/src/world/tnt.rs` | `signal.ron`, `logistics.ron`, `rails.ron`, `tnt.ron` | `blast_breaking` | module |
| `disasters` (tornado, eruption, tsunami) | 2 | shared: `crates/shared/src/world/disasters/` / server: `crates/server/src/world/disasters/`, `crates/server/src/world/flow.rs` (holds the water of a tsunami) / client: `crates/client/src/world/disasters/`, `crates/client/src/world/precipitation/` (ash), `crates/client/src/audio/blocks.rs` (break-sound throttle) | `disasters.ron` | module `rustcraft:disasters`; `blast_breaking` | module; started by `/disaster` only; `ChunkMap.disasters` and `push_player` in the movement step are hooks in Tier-1 files |
| `electricity` (power networks, in the world and aboard vehicles) | 2 | shared: `crates/shared/src/world/power/` (`aboard.rs`: the networks of a vehicle's grid; `regen.rs`: the air regenerator) / server: `crates/server/src/world/power/` (`aboard.rs`, `plug.rs`: the ship plug and shore socket), `crates/server/src/world/rooms.rs` (the regenerator's air), `crates/server/src/vehicles/forces.rs` (electric motors, ion thrusters) / client: `crates/client/src/world/power/`, `crates/client/src/audio/vehicles.rs`, `crates/client/src/ui/hud/mount.rs` (the charge aboard) | `electricity.ron` | module `rustcraft:electricity` (needs `rustcraft:engineering`); `drilling` | module; `ChunkMap` holds the power cells and the lines, hooks in a Tier-1 file; aboard, fields of `Vehicle` and its physics |
| `portals` | 2 | shared: `crates/shared/src/world/portal.rs` / server: `crates/server/src/world/portals.rs` / client: `crates/client/src/portal/` | `tools.ron`, `crafting.ron` | — | tangled: portals held by `crates/shared/src/world/chunk_map.rs` |
| `gravity` (gravity crystals, zones) | 2 | shared: `crates/rc_core/src/gravity.rs`, `crates/shared/src/world/crystals.rs`, `crates/shared/src/players/turned.rs`, `crates/shared/src/world/zones.rs` / client: `crates/client/src/world/crystals.rs`, `crates/client/src/camera/gravity_turn.rs`, `crates/client/src/audio/gravity.rs` | `blocks.ron`, `crafting.ron` | — | module |
| `vehicles` (player-built boats, cars, planes and airships) | 2 | shared: `crates/shared/src/vehicles/`, `crates/shared/src/messages/vehicle.rs` / server: `crates/server/src/vehicles/` (Rapier) / client: `crates/client/src/vehicles/`, `crates/client/src/audio/vehicles.rs`, `crates/client/src/ui/hud/mount.rs` | `vehicles.ron`, `assets/vehicles/` (prefabs) | — | module; players aboard handled in `crates/shared/src/players/movement.rs` and `simulation.rs` |
| `world_edit` (Architect mode: boxes drawn, filled, carved, copied, pasted, stacked; undo; blueprints kept in the game folder) | 2 | shared: `crates/shared/src/world/world_edit.rs` / server: `crates/server/src/world_edit/` / client: `crates/client/src/world_edit/` | — | operators only; Creative only on the client | the server's `WorldEditModule`; `/fill`, `/undo`, `/redo` in `crates/server/src/network/commands.rs`; buttons and wheel taken in `crates/client/src/player/interactions.rs` and `crates/client/src/ui/hud/hotbar.rs` |
| `stations` (crafting, furnace, enchanting, anvil, alchemy) | 2 | shared: `crates/shared/src/world/crafting.rs`, `crates/shared/src/world/furnace.rs`, `crates/shared/src/world/enchantments.rs`, `crates/shared/src/world/anvil.rs`, `crates/shared/src/world/alchemy.rs`, `crates/shared/src/players/enchanting.rs`, `crates/shared/src/players/anvil.rs` / server: `crates/server/src/world/furnaces.rs` / client: `crates/client/src/ui/hud/inventory/furnace.rs`, `crates/client/src/ui/hud/inventory/anvil.rs`, `crates/client/src/ui/hud/inventory/engraving.rs` | `stations.ron`, `crafting.ron`, `enchanting.ron`, `recipes.ron`, `emberforged.ron` | — | module |
| `villages` (villagers, trade, orders, cartography) | 2 | shared: `crates/shared/src/world/trade.rs`, `crates/shared/src/world/orders.rs`, `crates/shared/src/world/cartography.rs` / server: `crates/server/src/mob/villager.rs`, `crates/server/src/mob/village.rs`, `crates/server/src/world/orders.rs`, `crates/server/src/world/cartography.rs`, `crates/server/src/world/generation/village/` / client: `crates/client/src/ui/hud/inventory/trade.rs`, `crates/client/src/ui/hud/minimap/cartography.rs` | `villages.ron`, `mobs.ron` | — | module |
| `boss` (Ember Mother, guardians, dungeons, depths) | 2 | shared: `crates/shared/src/world/lair.rs`, `crates/shared/src/world/depths.rs` / server: `crates/server/src/mob/boss.rs`, `crates/server/src/mob/cinder.rs`, `crates/server/src/mob/guardians.rs`, `crates/server/src/mob/guards.rs`, `crates/server/src/world/generation/dungeon/` / client: `crates/client/src/ui/hud/boss.rs`, `crates/client/src/ui/hud/depths.rs` | `guardians.ron`, `emberforged.ron`, `mobs.ron` | — | module |
| `bots_ghosts` (bots and race ghosts for mods) | 2 | server: `crates/server/src/bots.rs`, `crates/server/src/bots/hand.rs`, `crates/server/src/ghosts.rs` / client: `crates/client/src/player/ghost.rs` / kit: `sdk/minigame-kit/src/bot_ai.rs`, `sdk/minigame-kit/src/ghost.rs` | — | used only by mods that ask for them | module (driven by the mod API) |
| `habitants` (AI players of the official network) | 3 | `crates/habitants/` (separate workspace); server: `crates/server/src/bots.rs` (`spawn_habitant`), `crates/server/src/mods/host.rs`, `crates/server/src/init.rs` (`ServerOptions::habitants`); used by `games/lobby/mod/` and `apps/hub/` | — | `ServerOptions::habitants` | pack-side library; see [habitants.md](./reference/architecture/habitants.md) |
| `abyss` (the Abyss shaft, the Veil, its creatures) | 3 | pack: `assets/content/abyss/mod/` (`common`, `worldgen`, `gameplay`); server host: `crates/server/src/mods/`; shared: `crates/shared/src/world/sky_wells.rs`, `crates/shared/src/world/zones.rs` / client: `crates/client/src/scenery/veil.rs`, `crates/client/src/world/under_veil.rs`, `crates/client/src/world/clouds/veil.rs`, `crates/client/src/world/zone_look.rs` | `assets/content/abyss/abyss.ron` | always loaded when the pack folder is present (`crates/shared/src/content/files.rs`, `load_packs`) | tangled: the pack is Tier 3 but the client and `shared` still name it (audit test) |
| `minigames` (network packs, Le Brasier, the kit) | 3 | packs: `games/{arena,bedwars,bombercraft,chambers,course,descent,floor,lobby,orb,overload,pass,pit,redline,replica,skyblock,skyway,vertigo,wall,weightless}/mod/`; kit: `sdk/minigame-kit/`; API: `sdk/modapi/`; server: `crates/server/src/mods/network.rs`, `crates/server/src/mods/maps.rs`, `crates/server/src/world/saved_map.rs` / client: `crates/client/src/ui/hud/round_hud.rs`, `crates/client/src/ui/hud/waiting_room.rs`, `crates/client/src/ui/menus/round_results.rs`, `crates/client/src/ui/menus/shop.rs`, `crates/client/src/ui/menus/workshop.rs`, `crates/client/src/ui/menus/game_night.rs`; hub: `apps/hub/` | `minigames.ron`, `games/*/maps/` | `--network-pack` (`ServerOptions`), rules set per map by the mods | pack; a few names (`bedwars`) remain in `crates/shared/src/commands.rs` and the client |
| `mods.host` (the WASM runtime and the mod API) | 1 | server: `crates/server/src/mods/` / API: `sdk/modapi/` (separate workspace) | packs' `*.wasm` (built by `just build-mods`) | none (packs present are loaded) | core; the extension point for Tier 3 |

## Workspace notes

- The root workspace excludes every folder that is a Cargo workspace of its own (`Cargo.toml`,
  `[workspace] exclude`): `hub`, `sdk/modapi`, `sdk/minigame-kit`, `crates/habitants`,
  `assets/content`, `games` and `crates/server/tests/fixtures`.
- The `trapline` mini-game was removed (hub migration `0032_network_remove_trapline.sql`); only
  tests mention its name now (`apps/hub/tests/network_config.rs`, `games/lobby/mod/common`).
