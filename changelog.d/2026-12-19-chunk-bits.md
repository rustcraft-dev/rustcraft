---
kind: perf
area: server
---
The server checks which chunks around a player are loaded in a small table of bits rather than in the map of all the chunks: as a player flies, the chunks to send are found about 30 % faster, and the server's slowest ticks at render distance 64 are shorter.
