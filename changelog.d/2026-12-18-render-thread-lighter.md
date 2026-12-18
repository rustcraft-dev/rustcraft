---
kind: perf
area: graphics
---
The render thread does less each frame: the sky's light map no longer prepares its filtering on the frames that skip it, and the streaks of the wind rivers slide on the graphics card instead of changing their material every frame. About half a millisecond less per frame at long render distances.
