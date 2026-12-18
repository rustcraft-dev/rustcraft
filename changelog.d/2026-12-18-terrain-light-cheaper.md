---
kind: perf
area: world
---
Flying over new terrain takes less of the processor: the lighting of new chunks works the shape of the land out once per column of chunks and keeps it, instead of again for each chunk. The game uses about a sixth less processor time in flight, which leaves more for the frames on machines with fewer cores.
