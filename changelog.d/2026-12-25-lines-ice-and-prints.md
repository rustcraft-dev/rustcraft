---
kind: fix
area: server
---
- `/vehicle anchor`, `remove` and `save` find a vehicle just over the edge of a round world, and
  `/vehicle list` tells its true distance.
- Water frozen, or a wall raised, by a spell over the edge of a round world is no longer saved as a
  hole.
- Rain puts out a creature a spell set alight, unless it is under a roof.
- Two players no longer moor a boat with more lines than it takes.
- A photo whose file is damaged is no longer written over by the next print.
- The telemetry of a server started while its hub was down tells its build and its machine once the
  hub is back.
