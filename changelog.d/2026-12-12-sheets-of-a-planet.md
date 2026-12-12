---
kind: mods
area: mods
---
A `planet` of a worldgen mod can have `sheets`: six flat squares of the map that make its ground,
walked around with the world's down everywhere. `terrain.place-on-ball` says where a column of them
is on the ball, so that a noise has no seam, and `was` carries what was built on the ball it was
before. Every `planet` gives both fields, `None` for a ball as before: a worldgen mod must be built
again.
