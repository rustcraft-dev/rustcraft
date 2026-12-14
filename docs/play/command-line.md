# Command-line options of the game

Both executables print their options with `--help` and their version with `--version`. Under `cargo run`, the options go after `--`, as in the `client` recipe of the `Justfile`: `cargo run -p rustcraft-game --bin client -- --player-name PlayerOne`.

The game folder holds the saves and the settings. By default it is `$XDG_DATA_HOME/rustcraft` (`~/.local/share/rustcraft`) on Linux, `%APPDATA%\rustcraft` on Windows and `~/Library/Application Support/rustcraft` on macOS.

## The game

`rustcraft [OPTIONS]` (`bin/rustcraft` of a release)

| **Option** | **Description** |
|------------|-----------------|
| `-g`, `--game-folder-path <path>` | The game folder to use instead of the default one. Several clients on one machine each need their own, as `just client 1` and `just client 2` have. |
| `-a`, `--assets-folder-path <path>` | The folder the textures are read from. By default, the `data` folder shipped with the game. |
| `-p`, `--player-name <name>` | Plays under this name for one run instead of the account's, to test servers of your own without one. |
| `--join-friend <account id>` | Starts straight into a friend's game, as the Join button of the friends panel does; the launcher's Join button uses it. Without an account logged in, or a friend that cannot be joined, the game opens its menu and says why. |
| `--use-custom-textures` | Reads the block and item textures from `graphics/custom_textures/` of the assets folder instead of `graphics/base_textures/`. |

Both executables also read the `RUST_LOG` environment variable to choose what they log, e.g. `RUST_LOG=server=debug,warn rustcraft-server`.

The options of the dedicated server, `rustcraft-server`, are in [Run a server](./run-a-server.md#options). Every option of both, generated from the code, is in [the command-line reference](../reference/cli.md).
