#!/bin/bash
# Deploys the newest stable version (AUTO_TRACK=stable, the official server's default), or main
# (AUTO_TRACK=main, a test server), on its own. Run every 5 minutes by `rustcraft-autoupdate.timer`, it asks the
# updater (`rustcraft-update.sh`) for an update, as an admin does from the game, when main has a
# commit that changes what this machine runs and that the CI passed on. It never builds nor
# restarts anything itself: it leaves `request/update` in the update folder, with the commit to
# deploy, and `rustcraft-update.path` starts the updater, which writes `status.json` as for any
# update (the web admin's Ship › Deploys lists it, asked by no one; Ship › Pipeline shows its last
# verdict, and Machine › Services pauses it).
#
# Each run, in order (the first that stops it ends the run):
#   - the end of the update it asked last is written to the log (done or failed, its duration);
#   - paused: the file `autoupdate.paused` exists in the update folder;
#   - the updater runs, or a request waits for it;
#   - AUTO_TRACK=stable: the candidate is the commit of the newest release of the Forge's stable
#     channel (`FORGE_ROOT/v1/channels/stable.json`, read on this machine; a withdrawn one is no
#     longer listed). Its CI is the release's: no run of Check is read. It is deployed when it
#     changes something of `VPS_PATHS` since `built` and is not older than it (an ancestor of
#     `built`: never back on its own), nor beside it (a commit `release:` made from a nightly
#     older than the main deployed before, which the updater cannot fast-forward to): those wait
#     for an admin, the log says which migrations they lack. The rest below (rejections,
#     worlds) is the same. `tracking.json` in the update folder tells the hub what is followed.
#   AUTO_TRACK=main, the rest of this list:
#   - main (`git fetch` in the checkout) changes nothing of `VPS_PATHS` since `built`, the
#     commit of the running images: a push of the client, the docs or the goldens alone deploys
#     nothing;
#   - AUTO_CI=0 (the test server's): the candidate is main itself, with no CI read: it goes on
#     to the rejections and the worlds below, and the lines on Check and ci.yml do not apply;
#   - the candidate is the commit of the newest run of the workflow Check (check.yml) on main
#     that ended (cancelled runs, never started, are passed over); it must be newer than `built`
#     and change something of `VPS_PATHS` since;
#   - it is not a commit an update failed on, nor one a rollback left, nor older than one of
#     them (`autoupdate.rejected`): a newer commit, or an update from the game, goes past;
#   - the job `deploy-ok` of that run passed: the jobs of what the machine runs that the diff
#     called for (fmt, clippy, shared-server, native-mods, hub, hub-admin), not the client's: a
#     red client does not hold the server back (check.yml);
#   - before check.yml (no run of Check newer than `built`), as it was: the candidate is that of
#     the newest run of the workflow CI (ci.yml) that ended, and the CI passed on what the
#     machine runs, the jobs and steps of `LEGACY_CI_STEPS`, and the newest run of the workflows
#     of `LEGACY_PATH_WORKFLOWS` at or before the candidate succeeded when newer than `built`;
#   - worlds run (`rustcraft-realm-*`) and the update restarts the hub, which stops them: it
#     waits for them to stop (10 minutes after their last player left), up to
#     AUTO_MAX_DEFER_HOURS (6; 0 waits forever), then goes on: their servers save as they stop.
#     An update that changes none of the hub's files (the updater's `--hub-files`) stops
#     nothing, and goes at once: the worlds end on their image, the next ones take the new one.
# A decision is logged once, not at each run: `autoupdate.log` in the update folder (one line
# each: date, event, commit, details) and the journal (`journalctl -u rustcraft-autoupdate`).
#
#   rustcraft-autoupdate.sh               one run, as the timer does
#   rustcraft-autoupdate.sh --dry-run     says what it would do, writes nothing (it fetches)
#   rustcraft-autoupdate.sh --paths A B   the files of A..B that would deploy; exit 1 if none
#
# Pause: `touch /var/lib/rustcraft-update/autoupdate.paused` (resume: `rm` it), or stop the
# timer. Environment (/etc/default/rustcraft-update, as the updater's): AUTO_TRACK (stable or
# main; stable when unset), FORGE_ROOT (/srv/rustcraft-forge), REPO, BRANCH, REMOTE, STATE,
# AUTO_MAX_DEFER_HOURS, AUTO_DEFER (0: never wait for the worlds, the test server's), AUTO_CI (0:
# deploy main without waiting for its CI, the test server's; 1 when unset), STACK (the
# stack whose worlds are counted, as the updater's: empty for the official server), GITHUB_REPO (rustcraft-dev/rustcraft), GITHUB_TOKEN (optional: the
# API's 60 requests an hour without one are enough, a run asks 2 at most, 5 before check.yml).
set -euo pipefail

repo=${REPO:-/srv/rustcraft-hub}
branch=${BRANCH:-main}
remote=${REMOTE:-origin}
state=${STATE:-/var/lib/rustcraft-update}
max_defer_hours=${AUTO_MAX_DEFER_HOURS:-6}
defer=${AUTO_DEFER:-1}
wait_ci=${AUTO_CI:-1}
stack=${STACK:-}
github_repo=${GITHUB_REPO:-rustcraft-dev/rustcraft}
track=${AUTO_TRACK:-stable}
forge_root=${FORGE_ROOT:-/srv/rustcraft-forge}

# What the machine runs is built from these paths: a push that changes none of them is not
# deployed. Git pathspecs; keep them in step with the Dockerfiles (apps/hub/README.md, "Automatic
# updates"). Each moved path is named at both places, the old and the new one (the tree's
# reorganisations: `data/` into `assets/` and `games/`, `scripts/` into `tools/`, the Dockerfile
# and `hub/deploy` into `deploy/`, `hub/admin` into `web/admin`; then the layout by role of
# 2026-12-14: `server`, `shared` and `client` into `crates/`, `crates/modapi` and
# `crates/minigame-kit` into `sdk/`, `hub` and `web` into `apps/`, `deploy` into `ops/`): this
# script, once installed, must see the changes of either tree. A pathspec that names nothing is
# no error.
VPS_PATHS=(
    # the image of the worlds (ops/docker/Dockerfile): the server, the crates it builds with, the
    # packs and their mods (the mod API and the kit of the mini-games)
    server shared crates/server crates/shared crates/protocol crates/rc_core crates/rc_modhost
    crates/modapi crates/minigame-kit sdk/modapi sdk/minigame-kit crates/habitants
    vendor data/content data/network scripts/build-mods.sh Dockerfile .dockerignore
    assets/content games tools/dev/build-mods.sh deploy/docker ops/docker
    # the workspace's manifests, the lock, the toolchain and cargo's configuration
    Cargo.toml Cargo.lock client/Cargo.toml crates/client/Cargo.toml crates/game/Cargo.toml
    crates/codex/Cargo.toml crates/rc_audio/Cargo.toml crates/rc_perf/Cargo.toml
    .cargo rust-toolchain.toml
    # the hub, the realm agent and the web admin (apps/hub/Dockerfile, which copies the perf
    # viewer), Compose, the migrations, the catalogue of the network, and the updaters themselves
    hub apps/hub tools/perf-viewer web/admin apps/web/admin deploy/systemd ops/systemd
    # what the admin builds with in the workspace of the sites (apps/web/README.md)
    apps/web/package.json apps/web/bun.lock apps/web/bunfig.toml 'apps/web/*/package.json'
    apps/web/config apps/web/ui apps/web/account/static/skins
    # what none of the images holds: the tests, the docs, the probe and the units installed by
    # hand (README.md), the hub's scripts of development, the perf viewer's local server
    ':(exclude)server/tests' ':(exclude)server/examples' ':(exclude)shared/tests'
    ':(exclude)crates/server/tests' ':(exclude)crates/server/examples' ':(exclude)crates/shared/tests'
    ':(exclude)hub/tests' ':(exclude)hub/scripts' ':(exclude)hub/probe'
    ':(exclude)hub/secrets.example' ':(exclude)hub/realm-agent.example.toml'
    ':(exclude)hub/.gitignore'
    ':(exclude)apps/hub/tests' ':(exclude)apps/hub/scripts' ':(exclude)apps/hub/probe'
    ':(exclude)apps/hub/secrets.example' ':(exclude)apps/hub/realm-agent.example.toml'
    ':(exclude)apps/hub/.gitignore' ':(exclude,glob)**/*.md' ':(exclude)tools/perf-viewer/serve.py'
    ':(exclude,glob)hub/deploy/*.service' ':(exclude,glob)hub/deploy/*.timer'
    ':(exclude,glob)hub/deploy/*.path' ':(exclude)hub/deploy/rustcraft-backup.sh'
    ':(exclude)hub/deploy/rustcraft-docker-firewall.sh' ':(exclude)hub/deploy/probe-status.sh'
    ':(exclude,glob)deploy/systemd/*.service' ':(exclude,glob)deploy/systemd/*.timer'
    ':(exclude,glob)deploy/systemd/*.path' ':(exclude)deploy/systemd/rustcraft-backup.sh'
    ':(exclude)deploy/systemd/rustcraft-docker-firewall.sh'
    ':(exclude)deploy/systemd/probe-status.sh' ':(exclude)deploy/systemd/rustcraft-web-update.sh'
    ':(exclude,glob)ops/systemd/*.service' ':(exclude,glob)ops/systemd/*.timer'
    ':(exclude,glob)ops/systemd/*.path' ':(exclude)ops/systemd/rustcraft-backup.sh'
    ':(exclude)ops/systemd/rustcraft-docker-firewall.sh'
    ':(exclude)ops/systemd/probe-status.sh' ':(exclude)ops/systemd/rustcraft-web-update.sh'
)

# The workflow whose job `CHECK_JOB` must pass on a commit to deploy it: the verdict of the jobs
# of check.yml that check what the machine runs, as far as the commit's diff called for them
# (not `ok`, the verdict of everything, which a red client turns red). Renaming it in check.yml
# means renaming it here, or nothing deploys (the log says the job is missing).
CHECK_WORKFLOW=check.yml
CHECK_JOB=deploy-ok

# Before check.yml: the steps of `ci.yml` that checked what the machine runs, as `job/step`
# (`job/*`: the whole job), and the workflows that ran only on the pushes of their paths, whose
# newest run must have succeeded. Read only for a commit that no run of Check checked.
LEGACY_CI_STEPS=(
    'fmt/*'
    'clippy/Run clippy'
    'shared-server/Build the mods'
    'shared-server/Run the tests of shared and the Codex'
    'shared-server/Run the unit tests of the server'
    'shared-server/Run the integration tests of the server'
)
LEGACY_PATH_WORKFLOWS=(hub.yml docker-image.yml)

paused=$state/autoupdate.paused
log=$state/autoupdate.log
last=$state/autoupdate.last
pending=$state/autoupdate.pending
rejected=$state/autoupdate.rejected
deferred=$state/autoupdate.deferred
ci_cache=$state/autoupdate.ci-verdicts
tracking=$state/tracking.json
dry_run=

git_() { git -C "$repo" "$@"; }

# Whether $1 is $2 or older than it, on the same history.
at_or_before() { git_ merge-base --is-ancestor "$1" "$2" 2> /dev/null; }

# The files of $1..$2 that the machine runs.
vps_files() { git_ diff --name-only "$1" "$2" -- "${VPS_PATHS[@]}"; }

# A line to the log and the journal: $1 the event, $2 the commit, the rest the details.
note() {
    local event=$1 commit=$2
    shift 2
    echo "$event ${commit:0:8} $*"
    [[ -n $dry_run ]] && return 0
    printf '%s\t%s\t%s\t%s\n' "$(date -Iseconds)" "$event" "${commit:0:8}" "$*" >> "$log"
}

# As `note`, but only when the decision changed since the last run: $1 is its key.
once() {
    local key=$1
    shift
    if [[ $(cat "$last" 2> /dev/null || true) == "$key" ]]; then
        echo "(as before) $1 ${2:0:8}"
        return 0
    fi
    note "$@"
    [[ -n $dry_run ]] || printf '%s' "$key" > "$last"
}

api() {
    local auth=()
    [[ -n ${GITHUB_TOKEN:-} ]] && auth=(-H "Authorization: Bearer $GITHUB_TOKEN")
    curl -fsS -m 20 -H 'Accept: application/vnd.github+json' -H 'User-Agent: rustcraft-autoupdate' \
        "${auth[@]}" "https://api.github.com/repos/$github_repo/$1"
}

# The runs of the workflow $1 on the branch, newest first: sha, status, conclusion, id.
# Fails, silent, when the API does not answer or knows no such workflow (ci.yml once removed).
runs_of() {
    local body
    body=$(api "actions/workflows/$1/runs?branch=$branch&event=push&per_page=30" 2> /dev/null) || return 1
    python3 -c '
import json, sys
for run in json.load(sys.stdin)["workflow_runs"]:
    print(run["head_sha"], run["status"], run["conclusion"] or "-", run["id"])
' <<< "$body"
}

# `ok` when the job CHECK_JOB of the run $1 of Check passed, or what it gave.
check_verdict() {
    api "actions/runs/$1/jobs?per_page=100" | python3 -c '
import json, sys
wanted = sys.argv[1]
found = [job for job in json.load(sys.stdin)["jobs"] if job["name"] == wanted]
if not found:
    sys.exit(print(f"no job {wanted}"))
result = found[0].get("conclusion")
print("ok" if result == "success" else f"{wanted}: {result}")
' "$CHECK_JOB"
}

# Before check.yml: `ok`, or the first of LEGACY_CI_STEPS that did not succeed in the run $1 of CI.
legacy_ci_verdict() {
    api "actions/runs/$1/jobs?per_page=100" | python3 -c '
import json, sys
jobs = {job["name"]: job for job in json.load(sys.stdin)["jobs"]}
for wanted in sys.argv[1:]:
    name, step = wanted.split("/", 1)
    job = jobs.get(name)
    if job is None:
        sys.exit(print(f"no job {name}"))
    if step == "*":
        result = job.get("conclusion")
    else:
        found = [s for s in job.get("steps", []) if s["name"] == step]
        if not found:
            sys.exit(print(f"no step \"{step}\" in {name}"))
        result = found[0].get("conclusion")
    if result != "success":
        sys.exit(print(f"{wanted}: {result}"))
print("ok")
' "${LEGACY_CI_STEPS[@]}"
}

# The updater's status.json: id, state, kind, to, started_at, finished_at, reverted ("-" when
# not told).
read_status() {
    python3 - "$state/status.json" << 'EOF'
import json, sys
try:
    status = json.load(open(sys.argv[1]))
except Exception:
    status = {}
fields = [status.get(k) for k in ("id", "state", "kind", "to", "started_at", "finished_at")]
fields.append("yes" if status.get("reverted") else None)
print(*("-" if f in (None, "") else f for f in fields))
EOF
}

# The end of the update this script asked last, once the updater ended it.
finish_pending() {
    [[ -s $pending ]] || return 0
    local wanted commit asked id st kind to started finished reverted
    read -r wanted commit asked < "$pending"
    read -r id st kind to started finished reverted < <(read_status)
    if [[ $id == "$wanted" && ($st == done || $st == failed) ]]; then
        local took=-
        [[ $started =~ ^[0-9]+$ && $finished =~ ^[0-9]+$ ]] && took=$((finished - started))
        note "$st" "$commit" "update $id, ${took} s$([[ $reverted == yes ]] && echo ', reverted')"
        [[ -n $dry_run ]] || rm -f "$pending"
    elif [[ $id != "$wanted" ]] && ! updater_busy && (($(date +%s) - asked > 4 * 3600)); then
        note lost "$commit" "update $wanted: the updater never told its end"
        [[ -n $dry_run ]] || rm -f "$pending"
    fi
}

# Adds $1 (a commit) to the rejected ones, with $2 the reason.
reject() {
    local commit
    commit=$(git_ rev-parse -q --verify "$1^{commit}" 2> /dev/null) || return 0
    grep -q "^$commit " "$rejected" 2> /dev/null && return 0
    note rejected "$commit" "$2: not deployed on its own again, nor older commits"
    [[ -n $dry_run ]] || printf '%s %s\n' "$commit" "$2" >> "$rejected"
}

# The commits of a failed update, and the one a rollback left, are not deployed on their own
# again.
note_rejections() {
    local id st kind to started finished reverted
    read -r id st kind to started finished reverted < <(read_status)
    if [[ $kind == update && $st == failed && $to != - ]]; then
        reject "$to" "update $id failed"
    elif [[ $kind == rollback && $st == done && -s $state/previous ]]; then
        reject "$(cat "$state/previous")" "rolled back by update $id"
    fi
}

is_rejected() {
    local commit reason
    [[ -s $rejected ]] || return 1
    while read -r commit reason; do
        at_or_before "$1" "$commit" && return 0
    done < "$rejected"
    return 1
}

updater_busy() {
    # a oneshot service is `activating` while it runs, and `is-active` fails on that state
    case $(systemctl is-active "rustcraft-update${stack:+@$stack}.service") in
        active | activating | reloading | deactivating) return 0 ;;
    esac
    [[ -e $state/request/update || -e $state/request/rollback ]]
}

# The worlds of this stack that run (the label of their image, as rustcraft-update.sh builds it;
# the official server's images of before it have none): a test server's never delay the official
# server's updates, nor the reverse.
running_worlds() {
    command -v docker > /dev/null || return 0
    local own=${stack:-official} name label count=0
    while read -r name label; do
        [[ $name =~ ^rustcraft-realm-[0-9a-f-]{36}$ ]] || continue
        [[ $label == "$own" || ($own == official && -z $label) ]] && count=$((count + 1))
    done < <(docker ps --format '{{.Names}} {{.Label "dev.rustcraft.stack"}}')
    printf '%s' "$count"
}

# Whether the update to $1 restarts the hub, which stops the worlds, as the updater installed
# beside this script tells: one that does not know `--hub-files` always restarts it, and so
# does a failure to tell.
restarts_hub() {
    local updater code=0
    updater=$(dirname "$0")/rustcraft-update.sh
    grep -q -- '--hub-files' "$updater" 2> /dev/null || return 0
    "$updater" --hub-files "$1" > /dev/null 2>&1 || code=$?
    ((code != 1))
}

# The newest run at or before $1 of the workflow $2, when newer than $3: `ok`, `waiting`, or
# what failed.
path_workflow() {
    local candidate=$1 workflow=$2 built=$3 runs sha status conclusion id
    runs=$(runs_of "$workflow") || {
        echo "the API did not answer"
        return
    }
    while read -r sha status conclusion id; do
        [[ -n $sha ]] && at_or_before "$sha" "$candidate" || continue
        if at_or_before "$sha" "$built"; then
            echo ok
        elif [[ $status != completed ]]; then
            echo waiting
        elif [[ $conclusion != success ]]; then
            echo "$workflow on ${sha:0:8}: $conclusion"
        else
            echo ok
        fi
        return
    done <<< "$runs"
    echo ok
}

# The newest run of $1 (the lines of `runs_of`) that ended on a commit at or before $2: its
# commit and its id; nothing when none did. Cancelled runs, never started, are passed over.
newest_ended() {
    local sha status conclusion id
    while read -r sha status conclusion id; do
        [[ -n $sha && $status == completed && $conclusion != cancelled && $conclusion != skipped ]] || continue
        at_or_before "$sha" "$2" || continue
        echo "$sha $id"
        return
    done <<< "$1"
}

# Whether $1 is a commit newer than $2 that changes what the machine runs.
newer_for_machine() {
    [[ -n $1 ]] && ! at_or_before "$1" "$2" && [[ -n $(vps_files "$2" "$1") ]]
}

request_update() {
    local commit=$1 id part
    id=$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')
    if [[ -n $dry_run ]]; then
        echo "would ask for update $id of ${commit:0:8}"
        return
    fi
    part=$state/request/.autoupdate.$$
    printf '{"id":"%s","commit":"%s"}\n' "$id" "$commit" > "$part"
    mv "$part" "$state/request/update"
    printf '%s %s %s\n' "$id" "$commit" "$(date +%s)" > "$pending"
    rm -f "$deferred"
    note requested "$commit" "update $id: $(vps_files "$(cat "$state/built")" "$commit" | wc -l) files of the machine changed"
    printf 'requested %s' "$commit" > "$last"
}

# The newest release of the Forge's stable channel: its version and its commit.
newest_stable() {
    python3 - "$forge_root/v1/channels/stable.json" << 'EOF'
import json, sys
try:
    channel = json.load(open(sys.argv[1]))
except Exception:
    sys.exit(1)
withdrawn = {w if isinstance(w, str) else w.get("version") for w in channel.get("withdrawn") or []}
for release in channel.get("releases") or []:
    if release.get("version") in withdrawn or not release.get("commit"):
        continue
    print(release["version"], release["commit"])
    break
else:
    sys.exit(1)
EOF
}

# Tells the hub (Ship › Pipeline) what this machine follows: $1 the track, $2 the version, $3 the
# commit (both `-` for main).
write_tracking() {
    [[ -n $dry_run ]] && return 0
    local part=$tracking.$$
    printf '{"track":"%s","version":"%s","commit":"%s","checked_at":%s}\n' \
        "$1" "$2" "$3" "$(date +%s)" > "$part"
    mv "$part" "$tracking"
}

# The hub's migrations of $1 that $2 has not: what deploying $2 over $1 would drop.
dropped_migrations() {
    comm -23 <(git_ ls-tree --name-only "$1" apps/hub/migrations/ hub/migrations/ 2> /dev/null | xargs -rn1 basename | sort) \
        <(git_ ls-tree --name-only "$2" apps/hub/migrations/ hub/migrations/ 2> /dev/null | xargs -rn1 basename | sort)
}

# AUTO_TRACK=stable: deploys the newest stable release, after the checks common to both tracks.
follow_stable() {
    local built=$1 version commit
    if ! read -r version commit < <(newest_stable); then
        once forge-unreadable forge - "$forge_root/v1/channels/stable.json names no release"
        return
    fi
    write_tracking stable "$version" "$commit"
    if ! git_ cat-file -e "$commit^{commit}" 2> /dev/null; then
        git_ fetch --quiet "$remote" "$branch" --tags || true
    fi
    if ! git_ cat-file -e "$commit^{commit}" 2> /dev/null; then
        once "unknown $commit" waiting "$commit" "the stable $version names a commit the checkout lacks"
        return
    fi
    if at_or_before "$commit" "$built"; then
        once "idle-stable $commit $built" idle "$commit" "the machine runs the stable $version or newer (${built:0:8})"
        return
    fi
    if [[ -z $(vps_files "$built" "$commit") ]]; then
        once "idle-stable $commit $built" idle "$commit" "the stable $version changes nothing the machine runs since ${built:0:8}"
        return
    fi
    if ! at_or_before "$built" "$commit"; then
        # the updater only goes forward (a fast-forward of the checkout): a stable beside what
        # runs, made from a nightly older than it, is for an admin to deploy
        once "beside $commit $built" held "$commit" "the stable $version is not a descendant of ${built:0:8}: an admin decides (migrations it lacks: $(dropped_migrations "$built" "$commit" | tr '\n' ' '))"
        return
    fi
    if is_rejected "$commit"; then
        once "rejected $commit" skipped "$commit" "a failed update or a rollback named it or a newer commit ($rejected)"
        return
    fi
    deploy_when_free "$commit"
}

# Asks for the update to $1, once the worlds allow it.
deploy_when_free() {
    local candidate=$1 worlds now since=
    worlds=$(running_worlds)
    [[ $defer != 0 ]] || worlds=0
    if ((worlds > 0)) && ! restarts_hub "$candidate"; then
        note seamless "$candidate" "$worlds worlds run, but the update leaves the hub running: they end on their image"
    elif ((worlds > 0)); then
        now=$(date +%s)
        since=$(cat "$deferred" 2> /dev/null || true)
        [[ $since =~ ^[0-9]+$ ]] || since=$now
        [[ -n $dry_run ]] || printf '%s' "$since" > "$deferred"
        if ((max_defer_hours == 0 || now - since < max_defer_hours * 3600)); then
            once "defer $candidate" deferred "$candidate" "$worlds worlds run: waiting for them to stop (at most ${max_defer_hours} h, 0: forever)"
            return
        fi
        note forced "$candidate" "$worlds worlds still run after ${max_defer_hours} h: they save as the update stops them"
    fi
    request_update "$candidate"
}

main() {
    case ${1:-} in
        --paths)
            local files
            files=$(vps_files "$2" "$3")
            [[ -n $files ]] && printf '%s\n' "$files"
            [[ -n $files ]]
            return
            ;;
        --dry-run) dry_run=1 ;;
        '') ;;
        *)
            echo "usage: $0 [--dry-run | --paths FROM TO]" >&2
            return 2
            ;;
    esac

    if [[ -z $dry_run ]]; then
        install -d -m 755 "$state"
        exec 8> "$state/autoupdate.lock"
        flock -n 8 || return 0
    fi

    finish_pending
    note_rejections

    if [[ -e $paused ]]; then
        once paused paused - "since $(date -Iseconds -r "$paused"): rm $paused to resume"
        return
    fi
    if updater_busy; then
        echo "the updater runs, or a request waits for it"
        return
    fi
    local built
    built=$(cat "$state/built" 2> /dev/null || true)
    if [[ -z $built ]] || ! at_or_before "$built" "$built"; then
        once no-built no-built - "$state/built does not name a commit of the checkout: update once by hand"
        return
    fi

    git_ fetch --quiet "$remote" "$branch"
    case $track in
        stable)
            follow_stable "$built"
            return
            ;;
        main) write_tracking main - - ;;
        *)
            once "track $track" config - "AUTO_TRACK=$track: stable or main"
            return
            ;;
    esac
    local head
    head=$(git_ rev-parse FETCH_HEAD)
    if [[ -z $(vps_files "$built" "$head") ]]; then
        once "idle $head" idle "$head" "nothing the machine runs changed since ${built:0:8}"
        return
    fi

    if [[ $wait_ci == 0 ]]; then
        if is_rejected "$head"; then
            once "rejected $head" skipped "$head" "a failed update or a rollback named it or a newer commit ($rejected)"
            return
        fi
        deploy_when_free "$head"
        return
    fi

    # the candidate: the newest commit Check ended on; before check.yml, the newest CI ended on
    local check_runs legacy_runs candidate='' ci_run='' legacy=''
    check_runs=$(runs_of "$CHECK_WORKFLOW") || check_runs=
    read -r candidate ci_run < <(newest_ended "$check_runs" "$head") || true
    if ! newer_for_machine "$candidate" "$built"; then
        candidate='' ci_run=''
        if legacy_runs=$(runs_of ci.yml); then
            read -r candidate ci_run < <(newest_ended "$legacy_runs" "$head") || true
            if newer_for_machine "$candidate" "$built"; then
                legacy=1
            else
                candidate='' ci_run=''
            fi
        elif [[ -z $check_runs ]]; then
            once api api-error - "GitHub's API did not answer"
            return
        fi
    fi
    if [[ -z $candidate ]]; then
        once "wait-ci $head" waiting "$head" "the CI has not ended on a commit newer than ${built:0:8} that changes the machine"
        return
    fi
    if is_rejected "$candidate"; then
        once "rejected $candidate" skipped "$candidate" "a failed update or a rollback named it or a newer commit ($rejected)"
        return
    fi

    local verdict
    verdict=$(grep "^$ci_run " "$ci_cache" 2> /dev/null | cut -d' ' -f2- || true)
    if [[ -z $verdict ]]; then
        if [[ -n $legacy ]]; then
            verdict=$(legacy_ci_verdict "$ci_run") || verdict="the API did not answer"
        else
            verdict=$(check_verdict "$ci_run") || verdict="the API did not answer"
        fi
        # only a success is kept: a failed job may be run again, in the same run
        [[ -n $dry_run || $verdict != ok ]] || printf '%s ok\n' "$ci_run" >> "$ci_cache"
    fi
    if [[ $verdict != ok ]]; then
        if [[ -n $legacy ]]; then
            once "ci $candidate $verdict" ci-red "$candidate" "the CI failed on the machine's side: $verdict"
        else
            once "ci $candidate $verdict" ci-red "$candidate" "Check failed: $verdict"
        fi
        return
    fi
    local workflow
    for workflow in "${LEGACY_PATH_WORKFLOWS[@]}"; do
        [[ -n $legacy ]] || break
        verdict=$(path_workflow "$candidate" "$workflow" "$built")
        if [[ $verdict == waiting ]]; then
            once "wait $workflow $candidate" waiting "$candidate" "$workflow has not ended"
            return
        elif [[ $verdict != ok ]]; then
            once "red $workflow $candidate $verdict" ci-red "$candidate" "$verdict"
            return
        fi
    done

    deploy_when_free "$candidate"
}

main "$@"
