# Saves and settings

## Worlds

Each world has its own folder under `saves/`: `world.ron` holds the metadata (name, seed, time, mobs, game mode, difficulty), `chunks/` has one file per region of 8×8×8 chunks, `containers/` and `furnaces/` what the chests and the furnaces of a chunk hold, and `players/` one file per player. The game saves every 60 seconds, when a player leaves and when the game is closed. "Save now" in the game menu saves at once and says when the world is written. Closing the window in a world saves it first, with a card saying so; closing it again quits at once. Worlds saved by older versions are converted on their first load, and the old file is kept as `world.ron.legacy`. The Singleplayer screen writes `world.ron` when it creates a world, renames the folder and the name in `world.ron` when it renames one, and deletes the folder, after asking, when it deletes one. The server list is `servers.ron`, in the game folder: the Multiplayer screen writes it at once after every add, edit and remove.

## Settings

The settings are saved as soon as they change, in the game folder: `keybindings.ron`, `audio.ron`, `interface.ron` (UI scale, inventory tweaks), `view.ron` (mouse sensitivity, field of view, fullscreen) and `video.ron` (render distance, clouds, shaders and the other video settings). The bookmarks of the item browser are kept there too, in `item_browser.ron`: one list per world, by its name, and per server, by its address.

## Account

Your account's session is kept in `account.ron`, in the game folder ([Accounts](./accounts.md)). In a solo world you are one player whatever name you show: logged in or not, the world keeps your position and inventory under the same id (`players/<id>.ron` in its folder). `--player-name <name>` plays under another name for one run, to test servers of your own.

## The game folder

The game folder holds the saves and the settings. By default it is `$XDG_DATA_HOME/rustcraft` (`~/.local/share/rustcraft`) on Linux, `%APPDATA%\rustcraft` on Windows and `~/Library/Application Support/rustcraft` on macOS.

The game takes another one with `--game-folder-path` ([Command-line options](./command-line.md)).
