---
kind: perf
area: server
---
When a player flies over a world, the animals of the chunks they come near are no longer worked out again from the terrain on the server's tick: the server keeps them from when it made or read the chunk. The server's work on the players' moves is halved in flight, and its longest ticks are cut by about 40 %.
