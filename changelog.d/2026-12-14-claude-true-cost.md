---
kind: fix
area: claude
---
The cost of `/claude` under the title of each thread, in the traces and in the bench is its real cost: each answer counts its own, where it counted again the cost of every answer before it in the same Claude Code (a session showed $1.99 for $0.44). `just claude-traces` recomputes the real cost of the traces written before.
