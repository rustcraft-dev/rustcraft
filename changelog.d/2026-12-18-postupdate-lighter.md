---
kind: perf
area: graphics
---
The game's main thread does less each frame: the terrain that casts the sun's shadows is picked in one pass instead of two, and the bodies drawn on a round world are no longer placed anew while nothing moves. About half a millisecond less per frame.
