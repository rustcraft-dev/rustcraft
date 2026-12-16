# The Forge

The Forge is rustcraft's own release server: every build of the game and of the rustcraft
Launcher, and the manifests that describe them, served as static files at
**https://dl.rustcraft.dev** from the folder `/srv/rustcraft-forge` of the official machine
(`ops/caddy/README.md`, `ops/cloudflare/README.md`). GitHub keeps a mirror of the stable
releases only.

Only the CI publishes there, with `cargo xtask ship` (`tools/xtask/src/ship/`), and only
adds or replaces files; the collector of the machine removes what is no longer kept
(`ops/forge/`).

## Layout

```
v1/
  channels/
    stable.json        the releases a launcher is offered on a channel
    stable.json.sig
    nightly.json
    nightly.json.sig
  releases/
    0.29.0.json        one release, never changed once published
    0.29.0.json.sig
    0.30.0-nightly.20261215.json
    0.30.0-nightly.20261215.json.sig
  blobs/
    <sha256>           a file, named by the SHA-256 of its content (lowercase hex),
                       stored compressed by zstd or as it is
```

- **Blobs** never change: a blob's name is the SHA-256 of its content. Cloudflare keeps them for a
  year at the edge. The same file in two releases, or in two platforms of a release (the data of
  the game is the same on every system), is one blob, downloaded and stored once.
- A blob is **stored compressed by zstd** (level 15) when that saves 5 % or more of its size, and
  as it is otherwise (an archive already gzipped, a PNG). Its address stays the hash of its
  content, whatever its encoding: the same content always has the same address. The manifests
  say, for each file, its encoding and the size of what is downloaded (below).
- **Releases** never change once published: a release staged again from the same archives and
  commit gives the same bytes (the time is the commit's, the keys are in a fixed order). A broken
  release is not edited: it is withdrawn from its channel (below).
- **Channels** are the only files that are replaced. They are not cached at the edge, so a new
  channel needs no purge.

`v1` is the version of the layout; the manifests carry their own `schema`, today `1`. A reader
refuses a manifest of a schema newer than the one it knows, and ignores fields it does not
know: a field can be added within a schema, never removed or changed in meaning.

A blob's address is always `<FORGE_URL>/v1/blobs/<sha256>`: the manifests give a hash, never a
URL. The name a file is saved under is given beside the hash (`name`, `path`).

Every file a manifest cites, archive, installed file or launcher, carries:

| Field | Meaning |
|---|---|
| `sha256`, `size` | the SHA-256 and size of the **content**: what is checked once decoded, and the blob's address |
| `encoding` | `zstd` (one or more standard zstd frames) or `identity` (the content as it is) |
| `stored_size` | the size of the blob as downloaded: what a launcher counts to say how much an update takes |

## A release: `v1/releases/<version>.json`

```json
{
  "schema": 1,
  "kind": "release",
  "version": "0.30.0-nightly.20261215",
  "channel": "nightly",
  "commit": "3dd695b1c2e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8",
  "built_at": "2026-12-15T01:12:09Z",
  "protocol": {"id": 191, "hash": "0x1b9bec6e9ab5d655"},
  "world_format": 3,
  "notes": "- The text of the notes, in Markdown.",
  "platforms": {
    "linux-x86_64": {
      "archive": {"name": "rustcraft-nightly-linux-x86_64.tar.gz", "sha256": "…", "size": 152213498,
                  "encoding": "identity", "stored_size": 152213498},
      "files": [
        {"path": "bin/rustcraft", "sha256": "…", "size": 389710512, "executable": true,
         "encoding": "zstd", "stored_size": 61925041},
        {"path": "data/content/rustcraft/blocks.ron", "sha256": "…", "size": 34567, "executable": false,
         "encoding": "zstd", "stored_size": 5120}
      ]
    },
    "windows-x86_64": {"archive": {…}, "files": […]},
    "macos-aarch64": {"archive": {…}, "files": […]},
    "ios-aarch64": {"archive": {"name": "rustcraft-nightly-ios-aarch64.ipa", "sha256": "…", "size": 93736763, …}}
  },
  "launcher": {
    "version": "0.5",
    "files": {
      "linux-x86_64": {"name": "rustcraft-launcher-linux-x86_64", "sha256": "…", "size": 19588480,
                       "encoding": "zstd", "stored_size": 6500000, "signature": "…"},
      "linux-x86_64-appimage": {…},
      "windows-x86_64": {…},
      "macos-aarch64": {"name": "rustcraft-launcher-macos-aarch64.app.tar.gz", …}
    },
    "installers": {
      "windows-x86_64": {"name": "rustcraft-launcher-windows-x86_64-setup.exe", "sha256": "…", "size": 6022181, …},
      "macos-aarch64": {"name": "rustcraft-launcher-macos-aarch64.dmg", "sha256": "…", "size": 8057121, …}
    }
  }
}
```

| Field | Meaning |
|---|---|
| `version` | as `cargo xtask version` prints it: `0.29.0`, `0.30.0-nightly.20261215` |
| `channel` | `stable` or `nightly` |
| `commit` | the full hash of the commit built |
| `built_at` | the time of that commit, UTC, `YYYY-MM-DDTHH:MM:SSZ`; channels sort by it |
| `protocol` | `PROTOCOL_ID` and `PROTOCOL_HASH` (hex, 16 digits) of the build, as `cargo xtask protocol --print`; `null` when unknown. A launcher picks the build that speaks a server's protocol by the hash |
| `world_format` | `FORMAT_VERSION` of the saved worlds; `null` when unknown |
| `notes` | the notes of the release, Markdown: the fragments of `changelog.d/` for a nightly, the page of the version for a stable |
| `platforms` | by the key of the system and processor (`apps/launcher/src/paths.rs`, `platform_key`) |
| `platforms.*.archive` | the archive whole, as archives.yml built it: what the launchers already installed download, and the fallback of a new one |
| `platforms.*.files` | every file of the installation, sorted by `path` (from the root of the installation, `/` between folders); `executable` is the mode to give it on Unix. Absent for a platform installed whole (the iPhone's `.ipa`) |
| `launcher` | the launcher built with the release, `null` when none was: its `version` (`0.N`, its own number), the `files` it updates itself from, by the key its signature names, and the `installers`, for a first install only (the site links to them; no launcher runs them: not signed) |
| `launcher.files.*.signature` | the signature `selfupdate.rs` checks before it replaces itself (below) |

An installation is made by downloading each blob of `files` whose hash the installed copy lacks,
decoding it, checking the SHA-256 of its content, and writing it at its `path`. Files of a
previous installation that the new release does not list are removed. Every blob is checked
against its hash before use: a blob is trusted because the signed manifest names it, never
because of where it came from. The signature of a launcher's binary is over the SHA-256 of its
content, as before: it is checked on the decoded file.

## A channel: `v1/channels/<channel>.json`

```json
{
  "schema": 1,
  "kind": "channel",
  "channel": "nightly",
  "releases": [
    {
      "version": "0.30.0-nightly.20261215", "built_at": "2026-12-15T01:12:09Z", "commit": "…",
      "protocol": {"id": 191, "hash": "0x1b9bec6e9ab5d655"}, "world_format": 3,
      "archives": {
        "linux-x86_64": {"name": "rustcraft-nightly-linux-x86_64.tar.gz", "sha256": "…", "size": 152213498,
                         "encoding": "identity", "stored_size": 152213498},
        …
      }
    },
    {"version": "0.30.0-nightly.20261214", …}
  ],
  "withdrawn": ["0.30.0-nightly.20261213"]
}
```

The releases of the channel, newest first (`built_at`, then `version`), with enough of each to
list them, to pick one by its protocol and to tell the platforms it has (`archives`, the
archive whole of each, as in the release) without reading every release. The first is the one to
install. A launcher reads the channel, then the release it installs.

`withdrawn` lists the releases taken out of the channel (below), so that a later run of
`ship channel` never puts them back.

## Signatures

Every manifest has its signature beside it, `<manifest>.sig`: 64 bytes of ed25519, in lowercase
hex, then a line feed. The key is the launcher's, the secret `LAUNCHER_SIGNING_KEY` of the
repository (PEM, PKCS#8), whose public key every installed launcher embeds (`PUBLIC_KEY_HEX` in
`apps/launcher/src/selfupdate.rs`).

The signature is made over these bytes, UTF-8, each line closed by a line feed:

```
rustcraft-forge-manifest
<path of the manifest under v1/, as channels/nightly.json or releases/0.29.0.json>
<SHA-256 of the manifest's bytes, lowercase hex>
```

- The first line separates the domains: a launcher's binary is signed over
  `rustcraft-launcher\n<version>\n<platform>\n<sha256>\n` (`signed_message` of
  `selfupdate.rs`), which never starts with `rustcraft-forge-manifest`. A signature of a
  manifest can never pass for the signature of a binary, nor the reverse.
- The path is signed: a release cannot be served as a channel, the nightly channel as the stable
  one, nor one release under the name of another.
- The bytes are signed as served: a reader checks the signature over the bytes it downloaded,
  before it parses them.

A launcher reads a channel or a release only once its signature holds; it refuses a manifest
whose `.sig` is missing or wrong, and keeps what it had.

`cargo xtask ship sign` writes the signatures with `openssl pkeyutl -sign -rawin`, as the
launcher's binaries have been signed since the launcher 0.1. The signatures of the launcher's
files go in the release before the release is signed.

## Retention

- **Stable** releases stay for good.
- **Nightlies** leave their channel 14 days after a newer day (as `nightly-builds` kept them).
- What no channel lists is removed by the collector of the machine
  (`ops/forge/forge-gc.sh`, each day): the releases out of every channel, then the blobs that
  no release kept cites. It removes nothing younger than 48 hours, so that a publication on its
  way is never taken for left-overs.

## Publishing

In the CI (`.github/workflows/nightly.yml`, `release.yml`), from the archives built by
`archives.yml`:

```sh
cargo xtask ship stage --dist dist --out forge --version "$VERSION" --channel nightly \
    --commit "$COMMIT" --notes notes.md --protocol-id … --protocol-hash … --world-format … \
    --launcher-version "$LAUNCHER_VERSION" --forge-url "$FORGE_URL"
cargo xtask ship channel --out forge --channel nightly --forge-url "$FORGE_URL"
cargo xtask ship sign --out forge --key-env LAUNCHER_SIGNING_KEY --check-embedded
cargo xtask ship upload --out forge --host "$FORGE_SSH_HOST" --ssh-key … --known-hosts …
```

`stage` compresses each new blob with the `zstd` tool, on every processor. Given
`--forge-url`, it first reads the newest releases of each channel of the Forge (their signatures
checked) and takes their blobs as they are stored there: those are neither compressed nor
staged again, only listed in `remote-blobs.txt` beside the staging folder, so that a night
compresses and sends only what changed (mostly the binaries). `--zstd-level` sets the level.

`upload` sends with rsync, as the user `forge` (`rrsync /srv/rustcraft-forge`), in three
passes: the blobs (`--ignore-existing`: only the new ones travel), then the releases
(`--ignore-existing`), then the channels (`--checksum`), so that a client never reads a manifest
that cites a file not yet there. It deletes nothing, and refuses to send an unsigned manifest or
a release whose blobs are not all staged. Every task takes `--dry-run`. `--prefix test/` sends
under `test/` instead of the root, for a try (`https://dl.rustcraft.dev/test/v1/…`).

## Withdrawing a broken nightly

Nothing is deleted or edited: the channel is written again without it. From a run of the CI
that has the key (or, by hand, with the key):

```sh
cargo xtask ship channel --out forge --channel nightly --forge-url "$FORGE_URL" \
    --withdraw 0.30.0-nightly.20261215
cargo xtask ship sign --out forge --key-env LAUNCHER_SIGNING_KEY --check-embedded
cargo xtask ship upload --out forge --host "$FORGE_SSH_HOST" …
```

The release goes to `withdrawn`, the one before it is the newest again, and later nights never
list it again. Its files stay until the collector removes them. A withdrawn stable is done the
same way on `--channel stable`.

## Promoting a nightly, withdrawing a release

The web admin's Forge page does both without a shell, through the workflow
`.github/workflows/forge-channel.yml` (inputs `action`, `promote` or `withdraw`, and `version`),
which the hub starts with its GitHub token (`apps/hub/README.md`, "The web admin's actions"); it
may be run by hand from the Actions tab too. It holds the signing key, as the nightly does:

```sh
cargo xtask ship promote --out forge --version 0.30.0-nightly.20261215 --forge-url "$FORGE_URL"
cargo xtask ship withdraw --out forge --version 0.30.0-nightly.20261215 --forge-url "$FORGE_URL"
cargo xtask ship sign --out forge --key-env LAUNCHER_SIGNING_KEY --check-embedded
cargo xtask ship upload --out forge --host "$FORGE_SSH_HOST" …
```

`promote` reads the nightly's release from the Forge (its signature checked) and writes the
stable channel again with it first; the release is not changed, and stays `channel: nightly`
in its manifest. A release withdrawn from the stable channel is not promoted again. `withdraw`
finds the channel that lists the version and writes it again without it, as `ship channel
--withdraw` does. Only channels are sent: no release nor blob is written or deleted.
