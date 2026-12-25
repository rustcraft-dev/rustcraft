---
kind: mods
area: content
---
- A pack whose `pack.toml` says `default_enabled` (the default) is on in a new world of the full
  experience, as the reference said; before, it had to be turned on by hand.
- `like` takes a name of the base game written with its namespace (`like: "rustcraft:stone"`).
- A spawn egg can name a mob of a namespace: `spawned_mob: Named("my_mod:glow_moth")`.
- A mob named `rustcraft:...` by a pack is refused with the reason, as a block or an item is.
- The usage of a command shows a word every way of it has (`/shop buy [<slot> <ware>]`) as that
  word, no longer as a value to give.
- The error of a broken `pack.toml` names its file once.
- A `pack.ron`, the manifest of before `pack.toml`, is no longer read as one: write it again as
  `pack.toml`.
