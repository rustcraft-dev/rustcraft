---
kind: feature
area: claude
---
Once you have talked to Claude in a session, the game tells you when night is about to fall or you are badly hurt, at most once every five minutes, and Claude itself may tell you when a hostile mob is near your base, a rare ore lies bare beside you or a friend came in, at most once every thirty minutes (`watch_minutes`). It says nothing when nothing is worth it, and never acts in the world by itself. Ask it for a routine ("each evening, light the torches around the base") and it does that when the time comes, even in a later session: a routine starts Claude by itself if needed, which costs a little. Tell Claude to stop warning you about something, or turn it all off with `initiative` (and the routines with `routines`) in `<game folder>/agent/claude.json`.
