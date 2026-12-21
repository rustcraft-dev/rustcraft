---
kind: perf
area: ui
---
The interface no longer walks its ~1,900 nodes every frame to pass down which camera and window they draw to: it does so only when one of those changes (about 0.4 ms of the main thread a frame, −5.6 % frame time standing still in the bench).
