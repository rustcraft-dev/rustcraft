---
kind: mods
area: mods
---
The mini-game kit hands a game its right clicks and its mobs: `Game::on_use_item`,
`Game::on_use_mob` and `Game::on_think` for what `setup` registered, `Game::on_returned` when the
compass of return moved a player, and `Game::after_tick` at the end of each tick. A mod no longer
writes its own `Gameplay` around `MiniGame` for them; one that does still works.
