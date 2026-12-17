# The older versions of the game

The versions v0.1 to v0.28, each built from its tag of then and published to the Forge's list of the
older versions (`v1/channels/older.json`, docs/reference/forge.md), which the launcher plays alone,
each in a folder of its own. `.github/workflows/older-versions.yml` publishes one version a run.

- `versions.json`: per version, where its archives come from (`github`: the files of its release on
  GitHub, copied with their SHA-256 checked; `build`: built from its tag on the CI) and how it
  starts, the block `launch` of its manifest (`binary`, `game_folder`, `assets_folder`). A version
  that cannot be built or started says so by `state` and `reason`.
- `patches/<version>/*.patch`: the least change to the code of then that makes it build or start
  again, never a change of the game. Applied in the order of their names by the workflow, and
  listed in the manifest (`patches`).
