---
kind: perf
area: server
---
When a player flies off in a new direction, the server no longer sorts the chunks of that heading on its tick: at render distance 64 the tick of the first second of a flight drops from about 34 ms to 10 ms.
