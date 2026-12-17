# rustcraft

A free and open-source voxel sandbox with survival, an underworld to go down into, and mini-games
on its official server. Written in Rust with [Bevy](https://bevy.org).

[![Check](https://github.com/rustcraft-dev/rustcraft/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/rustcraft-dev/rustcraft/actions/workflows/check.yml)
[![Download](https://img.shields.io/badge/download-rustcraft.dev-orange)](https://rustcraft.dev/download/)
[![Release](https://img.shields.io/github/v/release/rustcraft-dev/rustcraft?label=release)](https://github.com/rustcraft-dev/rustcraft/releases/latest)
[![Discord](https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/vfEzMfTK68)
[![Stars](https://img.shields.io/github/stars/rustcraft-dev/rustcraft?style=flat)](https://github.com/rustcraft-dev/rustcraft/stargazers)
[![License](https://img.shields.io/badge/license-MIT%20%2B%20CC%20BY--SA%204.0-blue)](./LICENSE.txt)

[Download](https://rustcraft.dev/download/) ·
[Wiki](https://rustcraft.dev/wiki/) ·
[Discord](https://discord.gg/vfEzMfTK68) ·
[Official server](./docs/play/games/lobby.md) ·
[Mods](./docs/MODS.md)

![A bay between conifers and autumn woods, under a snowy peak](./docs/screenshots/terrain.webp)

Procedural worlds with biomes, villages, dungeons and caves; survival with hunger, tools, a
furnace, enchantments and hostile mobs; the Abyss, a shaft 400 blocks across down to a boss;
multiplayer on your own server, in a realm, or with friends from a world of Singleplayer; and
mods in Rust compiled to WebAssembly, loaded while the server runs. The whole list:
[what is in the game](./docs/play/features.md).

<table>
  <tr>
    <td width="50%"><img src="./screenshots/04_biomes-and-landscapes/10_landscapes_2026-12-07.webp" alt="A calm lake reflecting a wooded shore and its sandy beach under blue sky and blocky clouds"></td>
    <td width="50%"><img src="./screenshots/01_abyss/16_green-deep_2026-12-05.webp" alt="Inside the Abyss: white stone terraces holding blue pools, with waterfalls dropping between them onto a green floor"></td>
  </tr>
  <tr>
    <td width="50%"><img src="./docs/screenshots/space.webp" alt="A rocket built of blocks firing its engine in orbit, in front of the round Earth and a distant red planet"></td>
    <td width="50%"><img src="./docs/screenshots/multiplayer.webp" alt="Players in armour and a wolf around a campfire on a wooden dock, under autumn trees"></td>
  </tr>
</table>

## Play

Download the launcher, or the game for **Windows**, **Linux** or **macOS**, from
[rustcraft.dev/download](https://rustcraft.dev/download/). An archive: extract it and run
`bin/rustcraft`; keep `data/` beside `bin/`.
[Install the game](./docs/play/install.md) has the details.

Questions, bugs, ideas: the [Discord](https://discord.gg/vfEzMfTK68).

Run a server with one command:

```sh
docker run -d --name rustcraft --read-only \
    -v rustcraft-data:/data -p 8000:8000/udp -p 8001:8001/udp \
    ghcr.io/rustcraft-dev/rustcraft/rustcraft-server
```

The player guide:

- [Controls](./docs/play/controls.md): every key, and how to change them.
- [Multiplayer](./docs/play/multiplayer.md): servers, realms, inviting friends, the official
  server.
- [Accounts](./docs/play/accounts.md) and [Realms](./docs/play/realms.md).
- [Saves and settings](./docs/play/saves.md): where the worlds and the settings are kept.
- [Run a server](./docs/play/run-a-server.md): ports, options, Docker, operators, bans and the
  whitelist; [command-line options](./docs/play/command-line.md) of the game.

The same in the game: the Codex (F1). On the web: the wiki, in `apps/web/wiki/`.

## Build

Install git and [just](https://github.com/casey/just) (`brew install git just`, `sudo apt install git
just`, `winget install Git.Git` and `Casey.Just`...), then, on Linux, macOS or Windows:

```sh
git clone https://github.com/rustcraft-dev/rustcraft
cd rustcraft
just install    # the system packages, Rust and its toolchain
just play
```

The first build compiles Bevy and takes a while; the next ones take seconds to a minute. What
`just install` installs on each platform, the other recipes (`just client 2`, `just server`, a release folder)
and how to keep the builds short: [Build the game](./docs/tutorials/first-build.md).

## Make things

- [Write a mod](./docs/tutorials/first-mod.md) in Rust, compiled to WebAssembly: new blocks
  that act, commands, mobs, worldgen. The server swaps it in while it runs.
- [Build a mini-game](./docs/tutorials/first-minigame.md) with the kit of the mini-games, and try
  it on the bench without a server.
- [Add a block](./docs/how-to/add-a-block.md), an item or a recipe without recompiling: content
  is data, in `assets/content/`.

## Contribute

- [CONTRIBUTING.md](./CONTRIBUTING.md): the checks, the tests, the commit messages and the
  branches.
- [ARCHITECTURE.md](./ARCHITECTURE.md): the map of the code, and where to look.
- [The documentation](./docs/README.md): every page, for players and contributors.
- [Issues](https://github.com/rustcraft-dev/rustcraft/issues): bugs, feedback from a game, ideas.
- [Good first issues](https://github.com/rustcraft-dev/rustcraft/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22):
  a place to start.
- [Discord](https://discord.gg/vfEzMfTK68): to ask before starting, or to talk a change over.
- [SECURITY.md](./SECURITY.md): how to report a vulnerability.

The textures, sounds and fonts and where they come from: [docs/ASSETS.md](./docs/ASSETS.md).
