---
kind: feature
area: claude
protocol: true
---
Each thread of `/claude` shows what it cost: its tokens and its money, its calls of tools, the slowest of them and its failures. Every session also writes its traces to `<game folder>/agent/traces/`, one file per session, which `just claude-traces` sums up.
