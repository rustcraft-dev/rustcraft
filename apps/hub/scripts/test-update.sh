#!/bin/bash
# The tests of ops/systemd/rustcraft-update.sh: what an update that fails, one cut off and a
# rollback leave in the database. The database is a real Postgres, in a throwaway container with
# no network; the images, Compose and the hub are stand-ins put first on the PATH, in a
# repository and an update folder of a temporary directory. It needs Docker, and takes a minute.
#
#   apps/hub/scripts/test-update.sh [SCENARIO...]     (see the last lines; all when none)
#
# UPDATER: another version of the script to test. DB_CONTAINER: the name of the container.
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
script=${UPDATER:-$here/../../../ops/systemd/rustcraft-update.sh}
DOCKER=$(command -v docker)
DB=${DB_CONTAINER:-rustcraft-update-test-$$}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin"

# An image is a file, `images/<name:tag>`, that holds the commit it was built from. The hub is
# the file `hub`, there while it answers. A commit says what its hub does: it applies its
# migrations, does not start on those it does not know unless it has `accepts-newer`, and never
# answers when it has `broken`.
cat > "$work/bin/docker" << 'FAKE'
#!/bin/bash
images=$WORK/images
at() { git -C "$REPO" "$@"; }
has() { at cat-file -e "$1:apps/hub/$2" 2> /dev/null; }
db() { "$DOCKER" exec -i "$DB" "$@"; }
sql() { db psql -U hub -d hub -qXAt -v ON_ERROR_STOP=1 "$@"; }
start_hub() {
    local commit file known applied
    commit=$(cat "$images/rustcraft-hub:latest")
    known=$(at ls-tree -r --name-only "$commit" -- apps/hub/migrations)
    sql -c 'CREATE TABLE IF NOT EXISTS applied (name text PRIMARY KEY)' < /dev/null 2> /dev/null
    applied=$(sql -c 'SELECT name FROM applied' < /dev/null)
    if ! has "$commit" accepts-newer; then
        for file in $applied; do
            grep -qxF "$file" <<< "$known" || { echo "hub: unknown migration $file"; return; }
        done
    fi
    for file in $known; do
        grep -qxF "$file" <<< "$applied" && continue
        { at show "$commit:$file"; echo "INSERT INTO applied VALUES ('$file');"; } |
            sql -1 || { echo "hub: $file failed"; return; }
    done
    has "$commit" broken || cp "$images/rustcraft-hub:latest" "$WORK/hub"
}
case $1 in
    compose)
        shift
        while [[ $1 == -f ]]; do shift 2; done
        case $1 in
            exec)
                shift 3
                [[ $1 == pg_restore && -n ${BREAK_RESTORE:-} ]] && exit 1
                db "$@" ;;
            stop) rm -f "$WORK/hub" ;;
            up)
                [[ " $* " == *' hub '* ]] || exit 0
                rm -f "$WORK/hub"
                start_hub
                # the machine stops: nothing of the updater runs any more
                [[ -z ${CUT:-} ]] || kill -9 -- "-$(cat "$WORK/updater")" ;;
        esac ;;
    build)
        for arg; do
            [[ ${last:-} == -t ]] && at rev-parse HEAD > "$images/$arg"
            last=$arg
        done ;;
    tag) cp "$images/$2" "$images/$3" ;;
    image)
        case $2 in
            rm) rm "$images/$3" ;;
            inspect)
                image=${!#}
                [[ -f $images/$image ]] || exit 1
                case $4 in
                    *hub-commit*) cat "$images/$image" ;;
                    *newer-schema*) ! has "$(cat "$images/$image")" accepts-newer || echo accepted ;;
                esac ;;
        esac ;;
esac
FAKE
printf '#!/bin/sh\n[ -f "$WORK/hub" ]\n' > "$work/bin/curl"
# the waits of the updater, short; its heartbeat's (5 s) long enough not to load the machine
printf '#!/bin/sh\n[ "$1" = 5 ] && exec %s 1\nexec %s 0.01\n' "$(command -v sleep)" \
    "$(command -v sleep)" > "$work/bin/sleep"
chmod +x "$work/bin/"*

export WORK=$work DOCKER DB REPO=$work/repo STATE=$work/state BACKUPS=$work/backups INSTALL_SCRIPTS=0
real_sleep=$(command -v sleep)
"$DOCKER" run -d --name "$DB" --network none -e POSTGRES_USER=hub -e POSTGRES_PASSWORD=hub \
    postgres:17 > /dev/null || exit 1
trap '"$DOCKER" rm -fv "$DB" > /dev/null 2>&1; rm -rf "$work"' EXIT
# over TCP: the server that initialises the database listens on its socket only
for _ in $(seq 60); do
    "$DOCKER" exec "$DB" pg_isready -q -U hub -h 127.0.0.1 && break
    "$real_sleep" 1
done
export PATH=$work/bin:$PATH

git_() { git -C "$REPO" -c user.name=test -c user.email=test@test "$@"; }
# commit NAME: commits the tree to origin's main, the checkout left where it was; COMMIT is it
commit() {
    local from
    from=$(git_ rev-parse -q --verify HEAD || true)
    git_ add -A && git_ commit -q --allow-empty -m "$1" && git_ push -qf origin main
    COMMIT=$(git_ rev-parse HEAD)
    [[ -z $from ]] || git_ reset -q --hard "$from"
}
sql() { "$DOCKER" exec "$DB" psql -U hub -d hub -qXAt -c "$1" 2>&1; }
hub=$REPO/apps/hub

# A machine that runs the first version, with an account; origin's main at the same commit.
fresh() {
    rm -rf "$REPO" "$work/origin.git" "$STATE" "$BACKUPS" "$work/images" "$work/hub"
    mkdir -p "$STATE/request" "$work/images"
    "$DOCKER" exec "$DB" dropdb -U hub --force --if-exists hub
    "$DOCKER" exec "$DB" createdb -U hub hub
    git init -q --bare "$work/origin.git"
    git init -q -b main "$REPO"
    git_ remote add origin "$work/origin.git"
    mkdir -p "$hub/migrations" "$REPO/ops/docker"
    touch "$hub/compose.yaml" "$hub/Dockerfile" "$REPO/ops/docker/Dockerfile"
    echo 'CREATE TABLE accounts (name text PRIMARY KEY);' > "$hub/migrations/0001_accounts.sql"
    commit first
    FIRST=$COMMIT
    echo "$FIRST" > "$STATE/built"
    for image in rustcraft-server:hub rustcraft-hub:latest rustcraft-realm-agent:latest; do
        echo "$FIRST" > "$work/images/$image"
    done
    docker compose up -d hub
    sql "INSERT INTO accounts VALUES ('Alex')"
}
# The second version: a table that refers to the accounts, and a column.
second() {
    echo 'CREATE TABLE claims (name text REFERENCES accounts (name));
        ALTER TABLE accounts ADD COLUMN claimed boolean NOT NULL DEFAULT false;' \
        > "$hub/migrations/0002_claims.sql"
}
ask() {
    # the last run's heartbeat may still sleep, holding the lock: the updater would do nothing
    flock "$STATE/lock" true
    printf '{"id":"0123456789abcdef"}' > "$STATE/request/$1"
    # a group of its own, which the cut kills whole
    setsid -w bash -c 'echo $$ > "$WORK/updater"; exec bash "$0"' "$script" > "$work/out" 2>&1
}

failed=0 passed=0
# check NAME WANTED GOT
check() {
    if [[ $2 == "$3" ]]; then
        passed=$((passed + 1))
    else
        failed=$((failed + 1))
        printf 'FAIL %s\n  wanted: %s\n  got: %s\n' "$1" "$2" "$3"
        tail -n 25 "$STATE/update.log" 2> /dev/null | sed 's/^/    /'
    fi
}
state() { grep -o '"state":"[a-z]*"' "$STATE/status.json" | cut -d'"' -f4; }
tables() { sql "SELECT string_agg(relname, ' ' ORDER BY relname) FROM pg_stat_user_tables"; }
running() { cat "$work/hub" 2> /dev/null || echo none; }

scenario_failure() {
    fresh
    second && touch "$hub/broken" && commit broken
    ask update
    check "an update whose hub does not answer fails" failed "$(state)"
    check "the hub before it runs again" "$FIRST" "$(running)"
    check "nothing of the failed migration stays" "accounts applied" "$(tables)"
    check "the accounts are back" Alex "$(sql 'SELECT * FROM accounts')"
    sql "INSERT INTO accounts VALUES ('Sam')"
    second && commit fixed
    ask update
    check "the next update applies the migration that failed" done "$(state)"
    check "the new hub runs" "$COMMIT" "$(running)"
    check "it keeps the accounts made in between" "Alex Sam" \
        "$(sql "SELECT string_agg(name, ' ' ORDER BY name) FROM accounts WHERE NOT claimed")"
}

scenario_restore() {
    fresh
    second && touch "$hub/broken" "$hub/accepts-newer" && commit broken
    BREAK_RESTORE=1 ask update
    check "a restore that fails leaves the database whole" Alex "$(sql 'SELECT name FROM accounts')"
    check "it is told" 1 "$(grep -c 'could not be restored' "$STATE/status.json")"
    check "its dump is kept from the next update" 1 "$(find "$BACKUPS" -name '*-kept-*.dump' | wc -l)"
}

scenario_ahead() {
    fresh
    second && commit second
    git_ reset -q --hard "$COMMIT"
    ask update
    check "an update after a cut one, the checkout ahead, ends" done "$(state)"
    check "it takes a dump before the migrations" 1 "$(find "$BACKUPS" -name '*.dump' | wc -l)"
}

scenario_cut() {
    fresh
    second && commit second
    CUT=1 ask update
    check "cut off as the hub restarts, an update has no end" running "$(state)"
    rm -f "$work/hub"
    ask update
    check "the next one ends" done "$(state)"
    check "the new hub runs after a cut" "$COMMIT" "$(running)"
    check "the version kept is the one before the cut" "$FIRST" \
        "$(cat "$work/images/rustcraft-hub:previous")"
}

scenario_rollback_refused() {
    fresh
    second && commit second
    ask update
    echo untouched > "$work/hub"
    ask rollback
    check "a rollback to a hub that would not start is refused" failed "$(state)"
    check "the hub never stopped" untouched "$(running)"
}

scenario_rollback_accepted() {
    fresh
    touch "$hub/accepts-newer" && commit accepts
    ask update
    ACCEPTS=$COMMIT
    second && commit second
    ask update
    ask rollback
    check "a rollback to a hub that accepts newer migrations ends" done "$(state)"
    check "that hub runs" "$ACCEPTS" "$(running)"
    check "the database is left as it was" Alex "$(sql 'SELECT name FROM accounts WHERE NOT claimed')"
}

(($#)) || set -- failure restore ahead cut rollback_refused rollback_accepted
for scenario; do
    "scenario_$scenario"
done
echo "$passed passed, $failed failed"
((failed == 0))
