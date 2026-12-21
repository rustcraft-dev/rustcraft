---
kind: perf
area: rendering
---
The renderer reuses the GPU's upload buffers and the views of its textures from frame to frame instead of making them again each time: about 10 % faster frames in a fast flight at a render distance of 32, and 6 % standing still.
