---
kind: fix
area: mods
---
- `set-player-frozen` draws a player frozen again once its ice broke by itself, and a player who
  joins later no longer sees an old one frozen.
- An empty list given to `open-trade` now closes the trade on the player's screen.
- A worldgen reloaded while the server runs brings its solar system with it, as it does its vault
  and its bodies.
- `/give` to another player says the overflow fell on the ground, no longer at your feet.
- A component put in the place of the other one of a pack is no longer told to be of another
  version of the mod API.
