#!/bin/bash
# The tests of ops/systemd/rustcraft-site-update.sh: which of the sites it builds, in a repository
# and an update folder of a temporary directory. Nothing of the machine is read: bun is a stand-in,
# which writes the sites it was asked to build to `built` and fails on the one $BROKEN names.
#
#   tools/dev/test-site-update.sh
set -uo pipefail

script=$(cd "$(dirname "$0")/../.." && pwd)/ops/systemd/rustcraft-site-update.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/bin"
cat > "$work/bin/bun" << 'EOF'
#!/bin/bash
[[ $1 == run ]] || exit 0
[[ $2 == "build:$BROKEN" ]] && exit 1
echo "${2#build:}" >> "$WORK/built"
EOF
chmod +x "$work/bin/bun"
export PATH=$work/bin:$PATH WORK=$work WEB_REPO=$work/web STATE=$work/state \
    FORGE_ROOT=$work/forge BROKEN=

git init -q --bare -b main "$work/origin.git"
git clone -q "$work/origin.git" "$work/dev" 2> /dev/null
git -C "$work/dev" checkout -q -B main
# push FILE: a commit that changes the file of apps/web
push() {
    mkdir -p "$(dirname "$work/dev/apps/web/$1")"
    echo x >> "$work/dev/apps/web/$1"
    git -C "$work/dev" add -A
    git -C "$work/dev" -c user.name=test -c user.email=test@test commit -q -m "$1"
    git -C "$work/dev" push -q origin main
}
push site/page
push account/page
push status/page
git clone -q "$work/origin.git" "$work/web"

failures=0
# expect NAME SITES: one run of the script builds SITES, in that order
expect() {
    local built
    : > "$work/built"
    "$script" --force > "$work/out" 2>&1
    built=$(paste -sd' ' "$work/built")
    [[ $built == "$2" ]] && return
    echo "FAIL $1: built \"$built\", not \"$2\": $(cat "$work/out")"
    failures=$((failures + 1))
}

expect "a machine that built nothing yet builds the three" "site account status"
expect "nothing changed: the site alone" "site"
push account/page
expect "a push of the account" "site account"
push status/page
BROKEN=site expect "a build of the site that fails" ""
expect "the status pulled by the run that failed" "site status"

if ((failures)); then
    echo "test-site-update: $failures failures"
    exit 1
fi
echo "test-site-update: ok"
