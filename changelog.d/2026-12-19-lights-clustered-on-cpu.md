---
kind: perf
area: graphics
---
The lights are sorted on the processor, as on Android and in the browser, instead of in five compute passes on the graphics card with buffers made anew each frame: the render thread does 4 to 9 % less work.
