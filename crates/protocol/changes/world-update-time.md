`ServerToClientMessage::WorldUpdate` loses `time`, the clock of the server when it sent the chunks,
which no client read: `WorldUpdate` starts with `tick`, then `new_map`.
