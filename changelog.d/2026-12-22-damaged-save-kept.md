---
kind: fix
area: world
---
A damaged file of a world no longer costs more than what is damaged: the chunks that can still be read are kept, and a copy of the damaged file is left beside it (`.corrupt`) before anything is written over it. A file the disk does not give for a moment is read again later, and never replaced by new land.
