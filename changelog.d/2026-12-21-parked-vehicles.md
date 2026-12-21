---
kind: perf
area: server
---
Parked vehicles cost the server about three times less: the regular check for landing legs and solar wings looks at the kinds of blocks each chunk of a vehicle holds instead of walking all its blocks, which also removes ticks of up to 9 ms, several times a second, in worlds with a hundred vehicles.
