---
kind: feature
area: claude
---
The agents of `/claude` keep a library of skills: a script that did its work, and whose work the inspector passed, is kept with its name and description, first for its world, then for every world once checked again. Before writing a script, an agent searches the library and runs the one that fits with its own parameters. The skills are JSON files in `saves/<world>/claude/skills/` and `<game folder>/agent/skills/`, which you may read, edit or remove.
