---
kind: fix
area: world
---
A world whose file of vehicles is damaged keeps a copy of it (`vehicles.bin.corrupt`) before it writes a new one, and a world whose vehicles the disk does not give for a moment is not opened without them: they were lost at the next save.
