#!/bin/bash
# Builds rustcraft.dev again when what it shows changed: the site is prerendered (its pages read
# the Forge's channels and the repository when they are built), so a nightly, a stable, a
# withdraw, a restore, or a push of the site's code or of the notes of a version shows only once
# it is built again. Run every 3 minutes by `rustcraft-site-update.timer`.
#
# Each run it reads a fingerprint of what the site depends on:
#   - the sha256 of the Forge's channels, `FORGE_ROOT/v1/channels/{stable,nightly,older}.json`,
#     read on this machine (a channel absent is part of the fingerprint too);
#   - the newest commit of main that changes `apps/web/` or what its pages read (READS below;
#     `git fetch` in the checkout of the sites, WEB_REPO).
# When it differs from the one of the last build that succeeded (`STATE/sites/site.stamp`), it
# pulls the checkout and builds the site as the web admin's `sites.rebuild` does (bun install
# --frozen-lockfile, bun run build:site), in place: Caddy serves `apps/web/site/build`. The
# account and the status pages are built again too when their folder changed since the commit they
# were last built at (`STATE/sites/account`, `STATE/sites/status`). A build
# that fails leaves the stamp, so the next run tries again, but at most once every 30 minutes for
# the same fingerprint (`site.failed`). It never runs beside a build of `rustcraft-actions.sh`:
# both take the lock `STATE/sites.lock`.
#
#   rustcraft-site-update.sh             one run, as the timer does
#   rustcraft-site-update.sh --dry-run   says what it would do, builds nothing (it fetches)
#   rustcraft-site-update.sh --force     builds even when the fingerprint did not change
#
# Pause: stop the timer. Environment (/etc/default/rustcraft-update): WEB_REPO (/srv/rustcraft),
# BUN (bun), STATE (/var/lib/rustcraft-update), FORGE_ROOT (/srv/rustcraft-forge).
set -euo pipefail

web_repo=${WEB_REPO:-/srv/rustcraft}
bun=${BUN:-bun}
# the scripts of apps/web run `bun` by name: the folder of BUN goes first in the PATH
[[ $bun == */* ]] && export PATH="${bun%/*}:$PATH"
state=${STATE:-/var/lib/rustcraft-update}
forge_root=${FORGE_ROOT:-/srv/rustcraft-forge}
stamp=$state/sites/site.stamp
failed=$state/sites/site.failed
retry_seconds=1800
lock=$state/sites.lock

# What the pages of the site read outside apps/web: the notes of the versions, the games of the
# network, the pictures (apps/web/site/scripts/pictures.ts). Not changelog.d, which changes with
# most pushes: the notes of the next version are those of the nightly, and follow its channel
READS=(docs/releases 'games/*/pack.toml' apps/hub/network.example.toml
    assets/graphics/panorama assets/graphics/creatures apps/launcher/assets)

git_() { git -c safe.directory="$web_repo" -C "$web_repo" "$@"; }

fingerprint() {
    local channel
    for channel in stable nightly older; do
        local file=$forge_root/v1/channels/$channel.json
        if [[ -f $file ]]; then
            printf '%s %s\n' "$channel" "$(sha256sum < "$file" | cut -d' ' -f1)"
        else
            printf '%s absent\n' "$channel"
        fi
    done
    printf 'code %s\n' "$(git_ log -1 --format=%H FETCH_HEAD -- apps/web "${READS[@]}")"
}

# Pulls the checkout and builds the site, and the account and the status when they changed since
# their last build.
build() {
    local other built
    git_ pull --ff-only --quiet || return
    (cd "$web_repo/apps/web" && "$bun" install --frozen-lockfile && "$bun" run build:site) || return
    for other in account status; do
        built=$(cat "$state/sites/$other" 2> /dev/null || true)
        # a commit unknown or never written fails here, and the page is built
        git_ diff --quiet "${built:-none}" HEAD -- "apps/web/$other" apps/web/ui \
            apps/web/package.json apps/web/bun.lock 2> /dev/null && continue
        (cd "$web_repo/apps/web" && "$bun" run "build:$other") || return
        git_ rev-parse HEAD > "$state/sites/$other"
    done
}

main() {
    local dry_run='' force=''
    case ${1:-} in
        --dry-run) dry_run=1 ;;
        --force) force=1 ;;
        '') ;;
        *)
            echo "usage: $0 [--dry-run | --force]" >&2
            return 2
            ;;
    esac

    git_ fetch --quiet origin main
    local now_print old_print=''
    now_print=$(fingerprint | sha256sum | cut -d' ' -f1)
    [[ -f $stamp ]] && old_print=$(cut -d' ' -f1 "$stamp")
    if [[ -z $force && $now_print == "$old_print" ]]; then
        echo "up to date (${now_print:0:12})"
        return 0
    fi
    if [[ -z $force && -f $failed ]]; then
        local last_print last_time
        read -r last_print last_time < "$failed"
        if [[ $last_print == "$now_print" ]] && (($(date +%s) - last_time < retry_seconds)); then
            echo "the build of ${now_print:0:12} failed less than $((retry_seconds / 60)) minutes ago: waiting"
            return 0
        fi
    fi
    echo "what the site shows changed (${old_print:0:12} -> ${now_print:0:12}):"
    fingerprint | sed 's/^/  /'
    if [[ -n $dry_run ]]; then
        echo "would pull $web_repo and build the site"
        return 0
    fi

    install -d -m 755 "$state/sites"
    exec 9> "$lock"
    flock -w 1200 9 || {
        echo "another build of the sites runs: next time"
        return 0
    }
    local code=0
    build || code=$?
    if ((code != 0)); then
        printf '%s %s\n' "$now_print" "$(date +%s)" > "$failed"
        echo "the build failed ($code): the site stays as it was" >&2
        return 1
    fi
    git_ rev-parse HEAD > "$state/sites/site"
    printf '%s %s\n' "$now_print" "$(date -Iseconds)" > "$stamp"
    rm -f "$failed"
    echo "built the site of ${now_print:0:12} at $(git_ rev-parse --short HEAD)"
}

main "$@"
