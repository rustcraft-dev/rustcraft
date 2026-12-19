---
kind: perf
area: graphics
---
The pictures of the blocks and items stay in main memory instead of being sent to the graphics card one by one: only the texture array and the atlas built from them are drawn. The graphics card keeps about 400 textures instead of 1,800, which makes each frame's recording a little cheaper.
