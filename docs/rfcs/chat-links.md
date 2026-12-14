# Links in the chat

Status: accepted by the owner, 2026-12-14, and implemented with this document.

`/locate` answers with coordinates that its author then types into `/tp`. The answer now ends with
a link, `[Teleport there]`, that a click in the open chat follows.

## Goals

- A click on the link of a `/locate` answer takes its author there, on ground they can stand on.
- The server can put links in its answers; a later feature (an invite, an undo) reuses them.
- Non-goals: links players write, web links, tooltips, links from the mods' API.

## Approaches

| | Approach | Why (not) |
|---|---|---|
| A | The client finds coordinates in the text | No protocol change, but fragile; a biome has no height to go to; the text of a player could pass for a link. |
| **B** | **The server sends a line with its links** | Chosen: the lines of the players stay as they are, so a player cannot write a link. |
| C | Rich text everywhere, as Minecraft's | Far more than the need; B can grow into it. |

## The link

- `ServerToClientMessage::LinkedChat { message, links }`: an answer of the server as a `ChatMessage`,
  and its `ChatLink`s, each a label (`LangText`) and a command. A `/locate` that found no place to
  stand is answered by a plain `ChatMessage`.
- A click sends the command as if its reader had typed it: the server checks their rights as for
  any command. The click also closes the chat. The shops already run commands so.
- In the log, each link is an underlined span after the text of its line. The selection, its copy
  and the fading of the lines count the spans. A press that selects text by a drag follows no link.
- The links work in the open chat only: the mouse turns the camera otherwise.
- An agent that asked for a `/locate` reads the text alone, as before.

## Where one arrives (`crates/server/src/world/arrival.rs`)

The places `/locate` finds were not places to stand: a biome has no height, the caves' biomes are
volumes of rock and air, a dungeon is the floor under its door, a wreck its chest. The search, on
the generation pool, makes the chunks around the place and looks for the nearest cell to stand in.

| Place | Arrival |
|---|---|
| Biome, village | On the surface near the column; afloat where water covers it |
| Biome of the caves | The nearest gallery of that biome; the answer gives its coordinates |
| Dungeon | By its door |
| Shipwreck, sunken city | By the chest or the door, in the water |
| Place of a mod | The rim of its well when it has one (the Abyss), else the nearest ground, else the mod's point |

The chunks are those the world was generated with: what players built there since is not seen.
