---
kind: fix
area: server
---
A player who runs commands without a pause is asked to wait a few seconds, far beyond what one types. The commands that ask the hub (`/party`, `/profile`, `/workshop`, `/report`) wait for it in a bounded number, and a server short of threads says that they are unavailable instead of stopping.
