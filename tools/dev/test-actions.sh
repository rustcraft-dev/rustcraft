#!/bin/bash
# The tests of ops/systemd/rustcraft-actions.sh, the executor of the web admin's actions: what it
# runs for each request, and what it refuses (an unknown kind, a target off its list, a file that
# does not read), in an update folder of a temporary directory. Nothing of the machine is
# touched: systemctl, journalctl, docker, runuser, git and bun are stand-ins put first on the
# PATH, which write what they were asked to `calls`.
#
#   tools/dev/test-actions.sh
set -uo pipefail

script=$(cd "$(dirname "$0")/../.." && pwd)/ops/systemd/rustcraft-actions.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/bin" "$work/state/request" "$work/forge/v1/blobs" "$work/web/apps/web" \
    "$work/cf/zones/zone"
for tool in systemctl docker runuser git bun; do
    printf '#!/bin/sh\necho "%s $*" >> "$WORK/calls"\n' "$tool" > "$work/bin/$tool"
done
# systemctl show: the timer of the backup active, the codebase's stopped (paused), the others
# not installed
cat > "$work/bin/systemctl" << 'EOF'
#!/bin/sh
echo "systemctl $*" >> "$WORK/calls"
[ "$1" = show ] || exit 0
case "$2" in
    rustcraft-backup.timer)
        printf 'LoadState=loaded\nActiveState=active\nUnitFileState=enabled\nNextElapseUSecRealtime=@2000\nLastTriggerUSec=@1000\n' ;;
    rustcraft-codebase.timer)
        printf 'LoadState=loaded\nActiveState=inactive\nUnitFileState=enabled\n' ;;
    rustcraft-backup.service)
        printf 'Result=success\nActiveState=inactive\nExecMainExitTimestamp=@1010\n' ;;
    *) printf 'LoadState=not-found\n' ;;
esac
EOF
printf '#!/bin/sh\necho "the last line of $3"\n' > "$work/bin/journalctl"
chmod +x "$work/bin/"*
printf 'blob' > "$work/forge/v1/blobs/aaaa"
printf '{"success": true}' > "$work/cf/zones/zone/purge_cache"
printf 'secret-token\n' > "$work/cf-token"

export PATH=$work/bin:$PATH WORK=$work STATE=$work/state FORGE=$work/forge WEB_REPO=$work/web \
    WIKI_ROOT=$work/wiki PLAY_ROOT=$work/play CLOUDFLARE_TOKEN_FILE=$work/cf-token \
    CLOUDFLARE_ZONE_ID=zone CLOUDFLARE_API=file://$work/cf

failures=0
fail() {
    echo "FAIL: $*"
    failures=$((failures + 1))
}

# ask ID JSON: leaves the request, runs the executor, and prints the state and line of the result
ask() {
    local id=$1
    printf '%s' "$2" > "$work/state/request/action-$id.json"
    : > "$work/calls"
    "$script" > "$work/out" 2>&1 || fail "the executor failed on $2: $(cat "$work/out")"
    [[ -e $work/state/request/action-$id.json ]] && fail "the request $id was left"
    python3 -I -c 'import json,sys; r=json.load(open(sys.argv[1])); print(r["state"], r["line"])' \
        "$work/state/actions/$id.json" 2> /dev/null || echo "none"
}

calls() { cat "$work/calls" 2> /dev/null; }

# an entry of the lists runs its fixed command
got=$(ask 0000000000000001 '{"id": "0000000000000001", "kind": "timer.run", "target": "backup", "by": "boss"}')
[[ $got == "done started rustcraft-backup.service" ]] || fail "timer.run: $got"
calls | grep -qx 'systemctl start --no-block rustcraft-backup.service' || fail "timer.run ran: $(calls)"

# the firewall's service stays active once run: only a restart runs it again
got=$(ask 0000000000000008 '{"id": "0000000000000008", "kind": "timer.run", "target": "docker-firewall"}')
[[ $got == "done started rustcraft-docker-firewall.service" ]] || fail "timer.run of the firewall: $got"
calls | grep -qx 'systemctl restart --no-block rustcraft-docker-firewall.service' || fail "timer.run of the firewall ran: $(calls)"

got=$(ask 0000000000000002 '{"id": "0000000000000002", "kind": "autoupdate.pause"}')
[[ $got == done* && -e $work/state/autoupdate.paused ]] || fail "autoupdate.pause: $got"
got=$(ask 0000000000000003 '{"id": "0000000000000003", "kind": "autoupdate.resume"}')
[[ $got == done* && ! -e $work/state/autoupdate.paused ]] || fail "autoupdate.resume: $got"

got=$(ask 0000000000000004 '{"id": "0000000000000004", "kind": "container.restart", "target": "realm-agent"}')
[[ $got == done* ]] || fail "container.restart: $got"
calls | grep -q '^docker compose --project-directory .* restart realm-agent$' || fail "container.restart ran: $(calls)"

got=$(ask 0000000000000005 '{"id": "0000000000000005", "kind": "forge.gc", "target": "dry-run"}')
[[ $got == done* ]] || fail "forge.gc dry-run: $got"
calls | grep -qx 'runuser -u forge -- /usr/local/sbin/rustcraft-forge-gc.sh --dry-run' || fail "forge.gc ran: $(calls)"

got=$(ask 0000000000000006 '{"id": "0000000000000006", "kind": "cache.purge", "target": "rustcraft.dev/wiki/"}')
[[ $got == "done Cloudflare purged rustcraft.dev/wiki/" ]] || fail "cache.purge: $got"
grep -q secret-token "$work/state/actions/0000000000000006.json" "$work/out" && fail "the token was written out"

got=$(ask 0000000000000007 '{"id": "0000000000000007", "kind": "sites.rebuild", "target": "all"}')
[[ $got == "done built status" ]] || fail "sites.rebuild all: $got"
[[ $(calls | grep -c 'bun run build:') == 3 ]] || fail "sites.rebuild built: $(calls)"

# refused: an unknown kind, a target off its list, a word of a shell; nothing runs
for refused in \
    '{"id": "00000000000000a1", "kind": "shell", "target": "reboot"}' \
    '{"id": "00000000000000a2", "kind": "timer.run", "target": "ssh"}' \
    '{"id": "00000000000000a3", "kind": "timer.pause", "target": "autoupdate"}' \
    '{"id": "00000000000000a4", "kind": "container.restart", "target": "hub"}' \
    '{"id": "00000000000000a5", "kind": "timer.run", "target": "backup; touch PWNED"}' \
    '{"id": "00000000000000a6", "kind": "cache.purge", "target": "example.com/"}' \
    '{"id": "00000000000000a7", "kind": "cache.purge", "target": "rustcraft.dev/$(touch PWNED)"}' \
    '{"id": "00000000000000a8", "kind": "autoupdate.pause", "target": "x"}' \
    '{"id": "00000000000000a9", "kind": "check.rerun", "target": "42"}' \
    '{"id": "00000000000000b1", "kind": "forge.gc", "target": ["run"]}'; do
    id=$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["id"])' "$refused")
    got=$(ask "$id" "$refused")
    [[ $got == "failed refused"* ]] || fail "not refused: $refused: $got"
    [[ -z $(calls | grep -v '^systemctl show\|^journalctl') ]] || fail "ran for $refused: $(calls)"
done
[[ -e PWNED || -e $work/PWNED ]] && fail "a word of a request was run"

# a file that does not read is removed with no result: not JSON, an id that is not its name's
for id in 00000000000000c1 00000000000000c2; do
    case $id in
        00000000000000c1) text='not json' ;;
        *) text='{"id": "00000000000000ff", "kind": "autoupdate.pause"}' ;;
    esac
    got=$(ask "$id" "$text")
    [[ $got == none ]] || fail "a file that does not read got a result: $got"
    [[ -e $work/state/actions/00000000000000ff.json ]] && fail "another id was taken from a file"
done
[[ -e $work/state/autoupdate.paused ]] && fail "a file that does not read paused the auto-update"

# the snapshot of the services
"$script" --snapshot > "$work/out" 2>&1 || fail "the snapshot failed: $(cat "$work/out")"
python3 -I - "$work/state/services.json" << 'PY' || fail "services.json"
import json, sys
snapshot = json.load(open(sys.argv[1]))
timers = {timer["id"]: timer for timer in snapshot["timers"]}
assert timers["backup"]["state"] == "active", timers["backup"]
assert timers["backup"]["next_at"] == 2000 and timers["backup"]["last_at"] == 1010
assert timers["backup"]["last_result"] == "success"
assert timers["codebase"]["state"] == "paused", timers["codebase"]
assert timers["forge-gc"]["state"] == "missing"
assert snapshot["forge"]["blobs"] == 1 and snapshot["forge"]["bytes"] == 4
assert {site["id"] for site in snapshot["sites"]} >= {"site", "account", "status", "wiki", "play"}
PY

if ((failures)); then
    echo "test-actions: $failures failures"
    exit 1
fi
echo "test-actions: ok"
