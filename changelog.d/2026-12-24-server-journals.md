---
kind: feature
area: server
---
A solo world, and a server started with `--ephemeral`, keep a journal of each game in `journals/` of
the game folder, from which `server --rerun FILE` plays the same game again, tick for tick. They take
about 4 MB an hour, at most 2 GB on a player's computer; on a server, 10 GB and 7 days.
`RUSTCRAFT_JOURNAL=0` turns them off.
