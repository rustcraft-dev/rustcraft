# End-to-end tests and known limits

Part of the [architecture reference](README.md); the map of the repository is
[ARCHITECTURE.md](../../../ARCHITECTURE.md).

## End-to-end tests

`main.rs` builds the `App` and hands the wiring of the client to `app::add_client`
(`crates/client/src/app.rs`). The end-to-end tests (`crates/client/src/e2e/`, compiled for tests only) call
the same function on an `App` with a surfaceless window, so they run the client that players
run: a `Harness` finds elements by their text, `Name`, marker or accessibility role, injects the
mouse (including the window events of picking) and keyboard as messages, and draws the cameras
into an image for the golden screenshots and the review snapshots. In game, the tests go through
the integrated server, on wall-clock time; it runs no mod but those a test puts in the `packs/`
folder of its game folder (`GameFolder::with_probe`, or a `pack` line of the file of
`e2e/places.rs`, which takes pictures of any place of a seed). How to write one is in the README.

## Known limits

- Outside of the official network the transport is not authenticated
  (`ServerAuthentication::Unsecure`): a client announces its own id, which is the hash of its
  player name, and the save of a player is found by that id. This is fine among friends, not for
  a server open to anyone: such a server runs with `--auth hub`, where the id must be the one of
  the account the player proves. Even then only the handshake is checked: the packets after it
  are not authenticated, so someone who can forge the player's UDP address can speak for it,
  and since a client picks its own id, someone who connects in a loop with a player's id keeps
  the player out (each attempt is dismissed after 5 s, `AuthTimeout`). The servers of the
  official network run netcode's secure connect tokens, issued by the hub ([Network](network.md)); hosted
  worlds and dedicated servers could take them the same way, from a hub that issues tokens for
  them.
- A player who joins again is back on the mount it left on, unless the mount is gone or another
  took its seat: it stands then where it left. The passenger of a
  boat is carried by the server, a tick behind its rower. A horse's coat and gifts are rolled by the
  server, so a horse of an older save gets them the first tick it moves.
- A player is not held back by the mobs it pushes. The animals of a chunk are born once, as a
  player first comes near; to land hunted empty, herds come back slowly, far from the players and
  the bedrolls (`mob::wildlife`).
- What `/give` finds no room for falls at the feet of the player up to a backpack of it (36 stacks);
  the rest is lost, and the answer says so. The item browser of creative puts into the inventory
  what fits of a stack taken from it, and forgets the rest.
- A name given at an anvil is checked by nobody: a server shows any word a player writes on its items.
- A player who dies keeps its accessories, and loses the rest of its inventory for good unless it
  comes back for it within the 5 minutes its items lie there, which count on even where no player
  is. With the rule `keep_inventory` it loses nothing.
- The Gnawer and the Stumpling find their way to their prey (`mob::path`, an A* of at most 400
  nodes within 24 blocks, looked for again every second or when the prey moves 2 blocks, 1600
  nodes a tick for all), but a prey farther round than that is walked at straight, toward the
  nearest cell met. The Roller still rolls straight, the Drowner keeps to the water, and the
  flyers fly straight. A Stumpling opens doors and leaves them open. The Gloomborer bores
  its way to a prey it finds no way to, and the giants crush what they walk on.
  The spawning ignores the game mode, so hostiles still spawn around a creative player, though
  they leave it alone.
- Without `--auth hub`, nothing proves who a player is: the server knows its operators, bans and
  whitelist by name only, and anyone may join under the name of an operator. With it, they are
  known by account.
- A world still loading or saving 10 s after the quit (`STOP_TIMEOUT`) is stopped with the
  process: what was not written yet is lost. Its files are written atomically, so the save stays
  readable.
- The Chinese, Japanese and Korean characters the game draws are those of its own texts
  (`rustcraft-cjk.ttf`): others typed in the chat may show as missing glyphs, as may emoji.
