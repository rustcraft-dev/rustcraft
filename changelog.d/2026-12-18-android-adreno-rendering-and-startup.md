---
kind: fix
area: graphics
---
On phones and tablets whose GPU cannot filter 32-bit float textures (such as Adreno 720 on Android), the game no longer enables GPU occlusion culling, fixing the flickering main menu and the frozen loading screen on entering a solo world. Packaged builds also load their content files before warming terrain noise on startup, preventing a startup crash report on Android, and account requests give slow or dual-stack mobile connections more room to reach `hub.rustcraft.dev`.
