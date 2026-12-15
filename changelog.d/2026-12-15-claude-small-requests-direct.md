---
kind: changed
area: claude
---
Claude costs less. A small request (a torch, a sign, a door, a bench, a small pond) is built by Claude itself, at once, instead of by an agent; only works of 500 blocks or more get an inspector; and an agent that plays no body is no longer given the tools of the bodies. In `<game folder>/agent/claude.json`, `direct_cells` sets the largest build Claude lays itself (256 blocks; 0 hands every build to an agent) and `inspect_from` the fewest blocks an inspected work changes.
