---
kind: perf
area: server
---
Autosaves no longer stall the world: the tick that starts one went from 40–60 ms to 5–10 ms in a world of thousands of mobs, the save's writer gives way to the game's frames in a solo world, and the chunks left behind after a save are freed off the tick.
