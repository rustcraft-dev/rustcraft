---
kind: mods
area: mods
---
The mini-game kit drops what no game used. A mod that did writes instead: `race::gate_places_of`,
`action_bar_of`, `sidebar_of` and `result_line_of` with `race::SECTIONS` or `race::FINISH` for
`gate_places`, `action_bar`, `sidebar` and `result_line`; `rustcraft_modapi::players` and `ghosts`
for `Host::accessories`, `set_accessory`, `unlock_accessories`, `open_trade` and `record_last`;
`ctx.alive()` without the bots for `Ctx::alive_humans`; `Race::next_gate` for `Race::has_gates`.
The documentation of a recording says its true limit: 12 000 ticks, 10 minutes.
