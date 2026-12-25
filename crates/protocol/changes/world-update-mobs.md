`ServerToClientMessage::WorldUpdate` loses `mobs`, always empty since the mobs travel in messages of
their own and read by no client: `WorldUpdate` is `tick`, `new_map`, then `generation`.
