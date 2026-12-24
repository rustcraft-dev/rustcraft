---
kind: perf
area: graphics
---
The first world of a session opens in 2 seconds instead of 5: the game keeps the shaders your
graphics card compiled from one launch to the next (with Vulkan, in `cache/pipelines` of the game
folder). The first launch after an update of the shaders still compiles them.
