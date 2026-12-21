---
kind: perf
area: ui
---
Flying is lighter on the main thread: the minimap redrawn at the same size, its mob dots coming and going and its waypoint marks moving no longer lay out the whole interface (about 2 layouts a second in fast flight instead of 30), the small materials are checked without a parallel task each, and the performance report reads the systems of a frame only when it is slow. Fast flight at render distance 32: frames about 6 % shorter.
