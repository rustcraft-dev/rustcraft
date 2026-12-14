---
kind: fix
area: claude
---
An agent of `/claude` at work when you leave the world is no longer lost: its task, where it was and what it cost are written in the world's memory (`claude/memory.md` tells it in the journal), Claude tells you when you come back and can take it up again where it stopped. The cost of an answer stopped midway, by you or by leaving, now counts too, estimated from its tokens.
