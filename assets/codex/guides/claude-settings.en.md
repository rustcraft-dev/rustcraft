# Claude: friends, settings and cost

Who may talk to Claude in your world, what it does by itself, what it remembers, and what it costs. See [[guide:claude|Claude]] to start.

## Friends

In a world opened to friends, Claude stays yours. In the drawer of the threads, you give each friend a right:

| Right | What Claude does for them |
|---|---|
| No right | Nothing: they are told to ask you |
| Read | Answers them, and looks at the world |
| Propose | Shows holograms too, which you alone accept |
| Build | Builds for them too |

Each friend also has a quota: 10 messages an hour and 1 dollar a day by default. Rights and quotas stay with the world. Friends type */claude* and their message, and read the answer in the chat. Whatever their right, Claude never moves you or runs an operator command for them.

## What it says by itself

Once you have talked to Claude in a session:

- the game warns you when night is about to fall or you are badly hurt, once every 5 minutes at most;
- Claude may tell you that a hostile creature is near your base, that a rare ore lies bare beside you, or that a friend came in, once every 30 minutes at most.

It never acts for a warning. "Stop warning me about the night" ends one kind.

## Routines

A routine is something Claude does when the time comes: "each evening, light the torches around the base". It works in later sessions too, and starts Claude by itself if needed, which costs a little. Ask Claude to forget it when you no longer want it.

## What it remembers

Claude keeps a memory of each world: the places you name, your tastes, the work under way and what its agents built. The conversation picks up where it stopped when the world opens again, and an agent stopped midway can go on.

The memory is a file you can read and edit: *saves/<world>/claude/memory.md*. Beside it, *skills/* holds the scripts that worked well, which its agents use again.

## What it costs

Claude works through your own Claude Code, and uses its account. Under the title of each thread, the drawer shows its tokens and an estimate of its cost in dollars. To spend less:

- say precisely what you want, and where: the wand helps;
- ask for a proposal before a large build;
- stop a thread you no longer need, from the drawer;
- choose lighter models, or turn the inspector off, in the settings below.

## The settings file

*agent/claude.json*, in the game folder, is read each time a thread starts:

| Name | Default | What it sets |
|---|---|---|
| *models* | see the file | The model of Claude, of the agents and of the inspector |
| *inspection* | *true* | Whether an inspector looks at the large builds |
| *inspect_from* | *500* | The fewest blocks of a build that is inspected |
| *direct_cells* | *256* | The largest build Claude lays itself; 0 gives every build to an agent |
| *initiative* | *true* | Whether it may warn you |
| *watch_minutes* | *30* | The fewest minutes between two warnings of Claude |
| *routines* | *true* | Whether the routines run |

The spark over your shoulder, the small builders and the beams are only for show: **Settings**, **Interface**, "Claude in the world" hides them.

## What is sent

What you write to Claude, and what it sees of the world to answer you, goes to Anthropic through Claude Code, as when you use Claude Code yourself.

Apart from that, **Settings**, **Data**, "Claude reports" can send the makers of rustcraft the story of your requests, to improve Claude in the game: what you wrote, what it answered and did, and what it cost. It is off until you turn it on. The messages of your friends and the chat between players are never sent, and the reports are deleted after 30 days.

## Other programs

*/agent on* lets another program on your computer, such as an AI agent of your own, act in your world as you while you play. */agent off*, or leaving the world, turns it off. See [[guide:commands|commands]].
