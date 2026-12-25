---
kind: fix
area: world
---
`/undo` and `/redo` of an edit too far away to be loaded are refused, and the step is kept for when
you are back near it, instead of being lost with nothing put back.
