---
kind: fix
area: graphics
---
The client's tests no longer crash now and then with "Cannot get non-existent resource BindGroupId": the cache of reused bind groups no longer mixes up the layouts of two apps run in one process.
