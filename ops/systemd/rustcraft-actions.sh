#!/bin/bash
# The executor of the web admin's actions on this machine, as root. The hub (`apps/hub/src/
# actions.rs`, `POST /v1/admin/requests`) leaves `request/action-<id>.json` in the update folder,
# the only place it writes to, and `rustcraft-actions.path` starts this script through
# `rustcraft-actions.service`. Each request names an entry of the lists below, and nothing else:
# its `kind` and its `target` are checked against them again here, and the command run is the
# fixed one of that entry. No word of a request ever becomes a command, an option or a path;
# the only text taken from one is a prefix of URL to purge, checked against PURGED_HOSTS and the
# characters of a path, and sent to Cloudflare's API as JSON data.
#
# Each action writes `actions/<id>.json` in the update folder: `{"id", "kind", "target",
# "state": "running" | "done" | "failed", "line", "started_at", "finished_at"}`, `line` being
# the last line of its output or why it was refused. The hub follows it into its table and the
# web admin's live feed. A request is removed once read, taken or refused.
#
# The actions (the hub's `actions::Kind`, those its runner is the machine's):
#   autoupdate.pause / .resume  creates / removes `autoupdate.paused` in the update folder
#   timer.run <timer>           systemctl start rustcraft-<timer>.service (without waiting)
#   timer.pause / .resume <t>   systemctl stop / start rustcraft-<t>.timer (PAUSABLE only)
#   sites.rebuild <site|all>    git pull --ff-only in WEB_REPO, then bun install
#                               --frozen-lockfile && bun run build:<site> in its apps/web
#   forge.gc dry-run|run        rustcraft-forge-gc.sh --dry-run as the user forge, or a start of
#                               rustcraft-forge-gc.service (which runs as forge)
#   cache.purge all|<prefix>    Cloudflare's API, with the token of CLOUDFLARE_TOKEN_FILE
#   container.restart <c>       docker compose restart <c> in the hub's folder (CONTAINERS only)
#
#   rustcraft-actions.sh             runs the requests waiting, oldest first, one at a time
#   rustcraft-actions.sh --snapshot  writes `services.json` in the update folder: the timers of
#                                    TIMERS (systemctl show, the last line of their journal),
#                                    when each site was built, what the Forge takes and what
#                                    its collector did last. Run each minute by
#                                    rustcraft-services.timer, and after each action
#
# Environment (/etc/default/rustcraft-update, the updaters' file): STATE
# (/var/lib/rustcraft-update), REPO (/srv/rustcraft-hub: the hub's checkout), WEB_REPO
# (/srv/rustcraft: the checkout the sites are built from), BUN (bun), FORGE
# (/srv/rustcraft-forge), WIKI_ROOT (/srv/rustcraft-wiki), PLAY_ROOT (/srv/rustcraft-play),
# CLOUDFLARE_TOKEN_FILE (/etc/rustcraft/cloudflare-token: root 0600, a token that may purge the
# cache of the zone only), CLOUDFLARE_ZONE_ID (the zone of rustcraft.dev), CLOUDFLARE_API
# (https://api.cloudflare.com/client/v4, for the tests).
set -euo pipefail

state=${STATE:-/var/lib/rustcraft-update}
repo=${REPO:-/srv/rustcraft-hub}
web_repo=${WEB_REPO:-/srv/rustcraft}
bun=${BUN:-bun}
# the scripts of apps/web run `bun` by name: the folder of BUN goes first in the PATH
[[ $bun == */* ]] && export PATH="${bun%/*}:$PATH"
forge=${FORGE:-/srv/rustcraft-forge}
wiki_root=${WIKI_ROOT:-/srv/rustcraft-wiki}
play_root=${PLAY_ROOT:-/srv/rustcraft-play}
export CLOUDFLARE_TOKEN_FILE=${CLOUDFLARE_TOKEN_FILE:-/etc/rustcraft/cloudflare-token}
export CLOUDFLARE_ZONE_ID=${CLOUDFLARE_ZONE_ID:-}
export CLOUDFLARE_API=${CLOUDFLARE_API:-https://api.cloudflare.com/client/v4}

requests=$state/request
results=$state/actions
# The results kept: the hub has them in its table once read
keep=200

# The lists. Keep them in step with apps/hub/src/actions.rs: a test of the hub reads them here.
KINDS=(autoupdate.pause autoupdate.resume timer.run timer.pause timer.resume sites.rebuild forge.gc cache.purge container.restart)
TIMERS=(autoupdate backup forge-gc web-update site-update codebase docker-firewall)
PAUSABLE=(backup forge-gc web-update site-update codebase)
SITES=(site account status)
CONTAINERS=(realm-agent)
PURGED_HOSTS=(rustcraft.dev dl.rustcraft.dev)

# The timers without a timer unit: a service run at boot
NO_TIMER=(docker-firewall)

in_list() {
    local word=$1
    shift
    local item
    for item in "$@"; do
        [[ $item == "$word" ]] && return 0
    done
    return 1
}

now() { date +%s; }

# Writes the result of $1: its state $2, its line $3, its kind $4 and target $5, started at $6
# (finished now unless it runs). Written aside then renamed, so that the hub never reads half.
result() {
    local id=$1 status=$2 line=$3 kind=${4:-} target=${5:-} started=${6:-}
    mkdir -p "$results"
    python3 -I - "$results/$id.json" "$id" "$status" "$line" "$kind" "$target" "$started" << 'PY'
import json, os, sys, time
path, id, status, line, kind, target, started = sys.argv[1:]
data = {"id": id, "state": status, "line": line[-500:], "kind": kind or None,
        "target": target or None, "started_at": int(started) if started else None,
        "finished_at": None if status == "running" else int(time.time())}
part = path + ".part"
with open(part, "w") as out:
    json.dump(data, out)
os.chmod(part, 0o644)
os.replace(part, path)
PY
}

# Reads the request file $1 and prints `id<TAB>kind<TAB>target`, once each is checked: the id
# 16 hex digits, the kind one of KINDS, the target as its kind takes it. Prints `id<TAB>-<TAB>why`
# and fails when the id reads but the rest does not; fails silent when not even the id reads.
read_request() {
    python3 -I - "$1" "${KINDS[*]}" "${TIMERS[*]}" "${PAUSABLE[*]}" "${SITES[*]}" \
        "${CONTAINERS[*]}" "${PURGED_HOSTS[*]}" << 'PY'
import json, re, sys
path, kinds, timers, pausable, sites, containers, hosts = sys.argv[1:]
kinds, timers, pausable, sites, containers, hosts = (
    words.split() for words in (kinds, timers, pausable, sites, containers, hosts))
try:
    with open(path, "rb") as file:
        raw = file.read(4097)
    request = json.loads(raw) if len(raw) <= 4096 else None
except (OSError, ValueError):
    request = None
if not isinstance(request, dict):
    sys.exit(1)
id = request.get("id")
if not isinstance(id, str) or not re.fullmatch(r"[0-9a-f]{16}", id):
    sys.exit(1)
if not path.endswith(f"/action-{id}.json"):
    sys.exit(1)

def refuse(why):
    print(f"{id}\t-\t{why}")
    sys.exit(3)

kind, target = request.get("kind"), request.get("target")
if not isinstance(kind, str) or kind not in kinds:
    refuse("refused: an unknown kind")
if target is not None and not isinstance(target, str):
    refuse("refused: the target is not text")
lists = {
    "timer.run": timers, "timer.pause": pausable, "timer.resume": pausable,
    "sites.rebuild": sites + ["all"], "forge.gc": ["dry-run", "run"],
    "container.restart": containers,
}
if kind in ("autoupdate.pause", "autoupdate.resume"):
    if target is not None:
        refuse(f"refused: {kind} takes no target")
elif kind == "cache.purge":
    if target != "all":
        host, _, rest = (target or "").partition("/")
        if (target is None or len(target) > 200 or host not in hosts or ".." in rest
                or not re.fullmatch(r"[A-Za-z0-9/._~-]*", rest)):
            refuse("refused: cache.purge takes all or a prefix of a cached host")
elif target not in lists[kind]:
    refuse(f"refused: {kind} takes one of {', '.join(lists[kind])}")
print(f"{id}\t{kind}\t{target or ''}")
PY
}

# Runs the command of an action with its output to $out; the action's state is that of the
# command.
out=
run() { "$@" > "$out" 2>&1; }

last_line() {
    local line
    line=$(grep -v '^[[:space:]]*$' "$out" 2> /dev/null | tail -n 1 || true)
    printf '%s' "${line:-$1}"
}

# Purges Cloudflare's cache: everything ($1 = all) or the prefix $1. The token is read from
# its file by Python and sent in a header: it is never on a command line nor in a log.
purge() {
    python3 -I - "$1" << 'PY'
import json, os, sys, urllib.request
target = sys.argv[1]
zone = os.environ["CLOUDFLARE_ZONE_ID"]
if not zone:
    sys.exit("no CLOUDFLARE_ZONE_ID in /etc/default/rustcraft-update")
try:
    with open(os.environ["CLOUDFLARE_TOKEN_FILE"]) as file:
        token = file.read().strip()
except OSError as error:
    sys.exit(f"no Cloudflare token ({error.strerror})")
body = {"purge_everything": True} if target == "all" else {"prefixes": [target]}
request = urllib.request.Request(
    f"{os.environ['CLOUDFLARE_API']}/zones/{zone}/purge_cache",
    data=json.dumps(body).encode(), method="POST",
    headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
try:
    with urllib.request.urlopen(request, timeout=30) as response:
        answer = json.load(response)
except Exception as error:
    sys.exit(f"Cloudflare did not take it: {error}")
if not answer.get("success"):
    sys.exit(f"Cloudflare refused: {answer.get('errors')}")
print("Cloudflare purged " + ("everything" if target == "all" else target))
PY
}

# The hub's folder in the checkout (as rustcraft-update.sh finds it)
hub_dir() {
    if [[ -d $repo/apps/hub ]]; then
        printf '%s' "$repo/apps/hub"
    else
        printf '%s' "$repo/hub"
    fi
}

rebuild() {
    local site=$1
    # never beside a build of rustcraft-site-update.sh, which takes the same lock
    (
        flock -w 1200 9 || exit
        git -c safe.directory="$web_repo" -C "$web_repo" pull --ff-only || exit
        (cd "$web_repo/apps/web" && "$bun" install --frozen-lockfile && "$bun" run "build:$site") || exit
        mkdir -p "$state/sites"
        git -c safe.directory="$web_repo" -C "$web_repo" rev-parse HEAD > "$state/sites/$site"
    ) 9> "$state/sites.lock"
}

# Does the action $2 on $3 (both checked) of the request $1.
act() {
    local id=$1 kind=$2 target=$3 started
    started=$(now)
    result "$id" running "started" "$kind" "$target" "$started"
    out=$(mktemp)
    local ok=0 site
    case "$kind" in
        autoupdate.pause) run touch "$state/autoupdate.paused" && echo "auto-update paused" > "$out" || ok=$? ;;
        autoupdate.resume) run rm -f "$state/autoupdate.paused" && echo "auto-update resumed" > "$out" || ok=$? ;;
        timer.run)
            # a service run at boot stays active: a start would leave it as it is
            local verb=start
            in_list "$target" "${NO_TIMER[@]}" && verb=restart
            run systemctl "$verb" --no-block "rustcraft-$target.service" \
                && echo "started rustcraft-$target.service" > "$out" || ok=$?
            ;;
        timer.pause)
            run systemctl stop "rustcraft-$target.timer" && echo "stopped rustcraft-$target.timer" > "$out" || ok=$?
            ;;
        timer.resume)
            run systemctl start "rustcraft-$target.timer" && echo "started rustcraft-$target.timer" > "$out" || ok=$?
            ;;
        sites.rebuild)
            local list=("$target")
            [[ $target == all ]] && list=("${SITES[@]}")
            for site in "${list[@]}"; do
                rebuild "$site" >> "$out" 2>&1 || { ok=$?; break; }
                echo "built $site" >> "$out"
            done
            ;;
        forge.gc)
            if [[ $target == dry-run ]]; then
                run runuser -u forge -- /usr/local/sbin/rustcraft-forge-gc.sh --dry-run || ok=$?
            else
                run systemctl start rustcraft-forge-gc.service && echo "forge-gc ran" >> "$out" || ok=$?
            fi
            ;;
        cache.purge) run purge "$target" || ok=$? ;;
        container.restart)
            run docker compose --project-directory "$(hub_dir)" restart "$target" \
                && echo "restarted $target" >> "$out" || ok=$?
            ;;
        *) echo "refused: no command for $kind" > "$out"; ok=1 ;;
    esac
    if ((ok == 0)); then
        result "$id" done "$(last_line done)" "$kind" "$target" "$started"
    else
        result "$id" failed "$(last_line "failed ($ok)")" "$kind" "$target" "$started"
    fi
    echo "action $id $kind ${target:--}: $( ((ok == 0)) && echo done || echo "failed ($ok)")"
    rm -f "$out"
}

# One timer as JSON, from systemctl and its journal.
timer_json() {
    local id=$1 unit=rustcraft-$1.timer service=rustcraft-$1.service
    in_list "$id" "${NO_TIMER[@]}" && unit=$service
    local shown service_shown line
    shown=$(systemctl show "$unit" --timestamp=unix \
        -p LoadState -p ActiveState -p UnitFileState -p NextElapseUSecRealtime -p LastTriggerUSec 2> /dev/null || true)
    service_shown=$(systemctl show "$service" --timestamp=unix \
        -p Result -p ActiveState -p ExecMainExitTimestamp -p ExecMainStartTimestamp 2> /dev/null || true)
    line=$(journalctl -u "$service" -n 1 -o cat --no-pager -q 2> /dev/null | tail -n 1 || true)
    python3 -I - "$id" "$unit" "$shown" "$service_shown" "$line" << 'PY'
import json, re, sys
id, unit, shown, service, line = sys.argv[1:]
props = lambda text: dict(l.split("=", 1) for l in text.splitlines() if "=" in l)
timer, service = props(shown), props(service)

def at(value):
    match = re.fullmatch(r"@(\d+)", (value or "").strip())
    return int(match.group(1)) if match else None

if timer.get("LoadState", "not-found") == "not-found":
    state = "missing"
elif timer.get("ActiveState") == "failed" or service.get("ActiveState") == "failed":
    state = "failed"
elif timer.get("ActiveState") == "active":
    state = "active"
elif timer.get("UnitFileState") == "enabled":
    state = "paused"
else:
    state = "inactive"
last = at(service.get("ExecMainExitTimestamp")) or at(timer.get("LastTriggerUSec"))
result = service.get("Result")
print(json.dumps({
    "id": id, "unit": unit, "state": state, "last_at": last,
    "last_result": None if last is None or not result else ("success" if result == "success" else "failure"),
    "last_line": line[-300:] or None,
    "next_at": at(timer.get("NextElapseUSecRealtime")),
}))
PY
}

# Writes `services.json`.
snapshot() {
    local timers=() id site
    for id in "${TIMERS[@]}"; do
        timers+=("$(timer_json "$id")")
    done
    local gc_line
    gc_line=$(journalctl -u rustcraft-forge-gc.service -n 20 -o cat --no-pager -q 2> /dev/null \
        | grep -E '; removed [0-9]+ files \(' | tail -n 1 || true)
    local sites=()
    for site in "${SITES[@]}"; do
        sites+=("$site=$web_repo/apps/web/$site/build=$(cat "$state/sites/$site" 2> /dev/null || true)")
    done
    sites+=("wiki=$wiki_root=" "play=$play_root/current=")
    mkdir -p "$state"
    python3 -I - "$state/services.json" "$forge" "$gc_line" "${#timers[@]}" "${timers[@]}" "${sites[@]}" << 'PY'
import json, os, re, sys, time
path, forge, gc_line, count, *rest = sys.argv[1:]
timers = [json.loads(text) for text in rest[:int(count)]]
sites = []
for entry in rest[int(count):]:
    id, folder, commit = entry.split("=", 2)
    built = None
    try:
        built = int(os.stat(folder).st_mtime)
    except OSError:
        pass
    if not commit and id == "play":
        # `current` is a link to releases/<commit>
        target = os.path.basename(os.path.realpath(folder))
        commit = target if re.fullmatch(r"[0-9a-f]{7,40}", target) else ""
    sites.append({"id": id, "built_at": built, "commit": commit.strip() or None})
blobs = os.path.join(forge, "v1", "blobs")
count = total = 0
try:
    for entry in os.scandir(blobs):
        if entry.is_file(follow_symlinks=False) and not entry.name.startswith("."):
            count += 1
            total += entry.stat(follow_symlinks=False).st_size
    present = True
except OSError:
    present = False
try:
    stats = os.statvfs(forge)
    free = stats.f_bavail * stats.f_frsize
except OSError:
    free = None
gc = next((timer for timer in timers if timer["id"] == "forge-gc"), {})
# the collector's summary, as the service ran it (a dry run by hand is not in its journal)
freed = re.search(r"; removed \d+ files \((\d+) bytes\)", gc_line)
data = {
    "at": int(time.time()),
    "timers": timers,
    "sites": sites,
    "forge": {
        "bytes": total if present else None, "blobs": count if present else None,
        "disk_free": free,
        "gc": {"last_run_at": gc.get("last_at"), "next_at": gc.get("next_at"),
               "last_freed": int(freed.group(1)) if freed else None},
    },
}
part = path + ".part"
with open(part, "w") as out:
    json.dump(data, out)
os.chmod(part, 0o644)
os.replace(part, path)
PY
}

prune() {
    local old
    # the newest $keep results stay
    old=$(ls -1t "$results"/*.json 2> /dev/null | tail -n +$((keep + 1)) || true)
    [[ -z $old ]] || rm -f $old
}

case "${1:-}" in
    --snapshot) snapshot; exit 0 ;;
    "") ;;
    *) echo "usage: $0 [--snapshot]" >&2; exit 2 ;;
esac

mkdir -p "$results"
shopt -s nullglob
while :; do
    files=("$requests"/action-*.json)
    ((${#files[@]})) || break
    # oldest first
    mapfile -t files < <(ls -1tr "${files[@]}")
    file=${files[0]}
    status=0
    checked=$(read_request "$file") || status=$?
    rm -f "$file"
    if ((status == 1)); then
        echo "a request that does not read was removed: $(basename "$file")" >&2
        continue
    fi
    IFS=$'\t' read -r id kind target <<< "$checked"
    if ((status != 0)) || [[ $kind == - ]]; then
        result "$id" failed "$target"
        echo "action $id refused: $target" >&2
        continue
    fi
    act "$id" "$kind" "$target"
done
prune
snapshot || echo "the snapshot of the services failed" >&2
