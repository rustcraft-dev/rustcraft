---
kind: perf
area: graphics
---
The first world of a session opens in 1 second instead of 5. The game keeps the shaders your
graphics card compiled from one launch to the next (with Vulkan, in `cache/pipelines` of the game
folder), and the menus now prepare those of the round worlds. The server no longer has every fish
of the world look for its shoal before you arrive. The `world.ron` of a world takes half the space.
