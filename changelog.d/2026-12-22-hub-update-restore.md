---
kind: fix
area: hub
---
For the operators of a hub: an update that fails after its migrations puts the database back whole, so that the next one succeeds, and from this version on the hub can go back to the version before it even when the newer one brought migrations.
