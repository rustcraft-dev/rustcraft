# Claude

In a world of your own, Claude builds with you, plays beside you as a player, or takes your
controls when you ask. It works in Singleplayer, if Claude Code is installed and signed in on your
computer.

## Talking to it

- Type `/claude <message>` in the chat, or press the key that talks to Claude (`.` by default, `:`
  on an AZERTY keyboard): it opens Claude's drawer on the right, over the game, ready to write.
  The Claude button of the pause menu opens the same drawer.
- What you ask for is placed from where you stood and looked as you wrote it.
- `/claude` alone, F12 or the badge at the top right shows the threads: what each agent does, its
  plan, its pictures, what it cost, and a field to write to it or stop it.

## What it builds

Claude hands the work to agents, up to four at once, and stays free to talk. They act in your world
as you: blocks, commands, items, your inventory and what your hands do.

- They build whole shapes (domes, cones, pyramids, gable roofs), reshape the ground (hills,
  hollows, rivers, paths), lay roads, bridges and tunnels, grow woods, and build in the style of
  a building already there. Repeated work is a short script the server runs.
- They see the land from afar, draw pictures of their work from any side and correct it. An
  inspector looks at each build and has the agent fix holes, floating blocks, stairs the wrong way
  or missing doors and light.
- Each build is one step of `/undo`. They never move you, unless you ask
  (`/claude teleport me to the village`).
- Claude can **propose** a build instead of making it: up to three variants appear side by side as
  holograms. Choose one with 1 to 3, accept it with Enter, or refuse with Esc.
- In the world, a small amber spark over your shoulder shows Claude at work, and a small builder
  hovers over each agent's site. Settings → Interface → "Claude in the world" hides them.

## Playing with you, or for you

- **With you**: ask Claude to play with you and a player named Claude joins your world. It plays
  under the same rules as you: in survival it starts with an empty inventory, gets hungry, can die
  and respawns, mines, builds, crafts, fights and talks in the chat. Ask it to leave and it goes.
- **For you**: ask it to play for you ("walk me to the village", "mine this for me") and it takes
  the controls of your own player, under the rules of the game. A banner at the top of the screen
  says so; any key or click of yours takes the hand back at once.

## What it keeps

- Its memory of a world: the places you name ("here is my base"), your tastes, the work under way
  and a journal of what its agents built, in `saves/<world>/claude/memory.md`, which you can read
  and edit. The conversation picks up where it stopped when the world opens again.
- Its skills: scripts that worked, kept in `saves/<world>/claude/skills/` and
  `<game folder>/agent/skills/`.
- `agent/claude.json` in the game folder sets the models of Claude, of the agents and of the
  inspector, and turns the inspection off.

## For other programs

`/agent on` lets a program on your computer, an AI agent such as Claude Code, act in your world as
you while you play: see where you are, read the blocks, build, run commands, write in the chat.
`/agent off`, or leaving the world, turns it off. Both commands are in
[Commands](https://rustcraft.dev/wiki/guides/commands).
