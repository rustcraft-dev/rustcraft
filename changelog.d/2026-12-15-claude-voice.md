---
kind: feature
area: claude
---
A game built with the `voice` feature (`cargo build -p rustcraft-game --features voice`) lets you talk
to Claude: hold Right Alt, speak, release, and what you said is written in Claude's field for you to
read over and send. The words are written on your computer by whisper.cpp (`whisper-cli`), which
you install, with a model you put in `<game folder>/agent/whisper/`. Normal builds are unchanged.
See `docs/how-to/talk-to-claude-by-voice.md`.
