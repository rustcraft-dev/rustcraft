---
kind: perf
area: world
---
Building the meshes of the terrain takes about a fifth less processor time, for exactly the same picture: the sky's light stops going down once it is dark, and the blocks of a chunk are read without copying them. New terrain shows up sooner, and the game runs about 7 % faster at a long render distance.
