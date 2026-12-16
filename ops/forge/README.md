# The Forge on the machine

The Forge (`docs/reference/forge.md`) is the folder `/srv/rustcraft-forge`, served by Caddy at
dl.rustcraft.dev (`ops/caddy/README.md`) and filled by the CI as the user `forge`, which can
only add and replace files there (`rrsync`, no shell). What no channel keeps any more is removed
here, by `forge-gc.sh`, each day: the releases no channel lists nor withdrew, the blobs and whole
copies (`v1/whole/`) no release kept cites, and what the browser game's `v1/web/builds.json` does
not list.

## Install the collector

As root, from the checkout of the site (`/srv/rustcraft`):

```sh
install -m 755 ops/forge/forge-gc.sh /usr/local/sbin/rustcraft-forge-gc.sh
install -m 644 ops/forge/rustcraft-forge-gc.service ops/forge/rustcraft-forge-gc.timer \
    /etc/systemd/system/
systemctl daemon-reload
# first, what it would remove
sudo -u forge FORGE=/srv/rustcraft-forge /usr/local/sbin/rustcraft-forge-gc.sh --dry-run
systemctl enable --now rustcraft-forge-gc.timer
```

It runs as `forge`, the owner of the files, with `python3` (standard library only). Settings, in
`/etc/default/rustcraft-forge-gc`: `FORGE` (`/srv/rustcraft-forge`) and `GRACE_HOURS` (48: what
is younger is never removed, so that a publication on its way is left alone). Its log:
`journalctl -u rustcraft-forge-gc`.
