# Rerun a game

A server keeps a journal of what it was told, from which the same build plays the same game again,
tick for tick ([the design](../rfcs/reruns.md)). It is how to go back to a bug someone saw.

## Report a bug

In the game, press `\` (`*` on a French keyboard; Settings → Controls → "Report a bug") or type
`/bug`, with what went wrong if you like: `/bug the door opened twice`. Do it just after the bug:
the journal kept stops there.

It makes the folder `<game folder>/bug-reports/<date>-<world>/`, to hand to whoever looks for the
bug:

- `server.md`: the words, and the build of the server;
- `<date>-<world>.rcjournal`, and `<date>-<world>.world/` for a solo world that existed already:
  the journal, from the start of the server to the moment of the report;
- `client.md`: where the player was, and the build of the game;
- `film.rcreplay`: what the game drew in the last 75 seconds.

On a server, the journal is in the game folder of the server and the film in the player's, under the
same name. Nothing is sent. The folder holds what was typed in the chat and the names of the
players: read it before you give it.

## Rerun it

In a checkout of the game:

```sh
just rerun                      # the last journal under .run/
just rerun FILE                 # a journal, or the folder of a report
just rerun FILE --with .        # on the sources as they are: does the fix hold?
```

It plays the journal without a network, ten to twenty times faster than it was played, and says
whether every tick came out as recorded. It exits with 0 when they did, 1 when they did not, 2 when
the journal cannot be played.

By default it runs on the commit that recorded the journal, in the worktree `rerun` beside the
checkout, made the first time (that build is a whole one). When the build had changes no commit
holds, it runs on the checkout as it is, and says so.

The journals of every server are in `<game folder>/journals/`, reported or not. Those of the official
network are in the volumes `rustcraft-journals` and `rustcraft-bug-reports` of its machine, which the
realm agent mounts in the game folder of each lobby and game.

## Look for the bug

- **It crashed**: the rerun crashes in the same tick, with the same message and a backtrace.
  `RUST_BACKTRACE=full`, `RUST_LOG=server=debug` (only errors are shown by default), a debugger on
  the server's `--rerun FILE`: all of it changes nothing to what happens.
- **Something went wrong without a crash**: add logs where you suspect it, then `--with .`. A log
  does not draw dice, so the game stays the same.
- **Try a fix** with `--with .`. The rerun parts from the journal where the fix first changes
  something: that tick is the bug's. Past it the inputs are still those of the player, but in
  another world.
- **It parts with no change of yours**: a source of chance or of order that the journal does not
  hold ("Writing code that reruns" in [the design](../rfcs/reruns.md)). That is a bug too.
