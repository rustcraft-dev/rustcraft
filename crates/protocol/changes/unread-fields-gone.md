`AuthRegisterResponse` loses `timestamp_ms`, the clock of the server when it answered, and each
`ModuleDef` of the manifests in `ServerToClientMessage::Content` its `features` and
`default_enabled`: no code read them.
