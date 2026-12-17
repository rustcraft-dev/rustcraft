#!/bin/bash
# Empties the test server (apps/hub/README.md, "The test server"): stops its stack and removes
# its containers, worlds, volumes (its database among them) and images, to give the disk back to
# the official server and the Forge. Nothing of the official stack is touched. The next update
# of the test server (`rustcraft-autoupdate@test`, or a push of main) builds it again, empty.
#
#   rustcraft-test-reset.sh            asks first
#   rustcraft-test-reset.sh --yes      does it
#   rustcraft-test-reset.sh --pause    also pauses its auto-update (rm autoupdate.paused to resume)
#
# Run it when the disk has less than about 15 GB free: the older versions of the game on the
# Forge come before the test server.
set -euo pipefail

env_file=/etc/default/rustcraft-update-test
# shellcheck disable=SC1090
[[ -f $env_file ]] && . "$env_file"
repo=${REPO:-/srv/rustcraft-hub-test}
state=${STATE:-/var/lib/rustcraft-update-test}
project=${COMPOSE_PROJECT_NAME:-rustcraft-test}
prefix=${IMAGE_PREFIX:-test-}
[[ $project != rustcraft-hub && -n $prefix ]] || {
    echo "refused: this is not a test stack ($project, prefix '$prefix')" >&2
    exit 1
}

yes= pause=
for arg in "$@"; do
    case $arg in
        --yes) yes=1 ;;
        --pause) pause=1 ;;
        *) echo "usage: $0 [--yes] [--pause]" >&2; exit 2 ;;
    esac
done
if [[ -z $yes ]]; then
    read -r -p "Empty the test server ($project): its database, worlds and images? [y/N] " answer
    [[ $answer == [yY]* ]] || exit 0
fi

[[ -z $pause ]] || touch "$state/autoupdate.paused"
systemctl stop rustcraft-autoupdate@test.timer rustcraft-update@test.path 2> /dev/null || true

# its worlds: the agent's containers and volumes whose image carries its label
for name in $(docker ps -a --filter label=dev.rustcraft.stack=test --format '{{.Names}}'); do
    [[ $name =~ ^rustcraft-realm- ]] && docker rm -f "$name" > /dev/null
done
compose() {
    docker compose -p "$project" -f "$repo/apps/hub/compose.yaml" -f "$repo/apps/hub/compose.test.yaml" "$@"
}
# the volumes of its hosted worlds and their archives: named after the realms of its database
realms=$(compose exec -T db psql -U hub -d hub -Atc 'SELECT id FROM realms' 2> /dev/null || true)
compose down --volumes --remove-orphans || true
for realm in $realms; do
    [[ $realm =~ ^[0-9a-f-]{36}$ ]] || continue
    for volume in $(docker volume ls -q --filter "name=rustcraft-realm-$realm"); do
        docker volume rm "$volume" > /dev/null || true
    done
done
for image in $(docker image ls --format '{{.Repository}}:{{.Tag}}' | grep "^${prefix}rustcraft-" || true); do
    docker image rm "$image" > /dev/null || true
done
# built gone: the next update builds everything again
rm -f "$state/built" "$state/previous"

systemctl start rustcraft-update@test.path rustcraft-autoupdate@test.timer 2> /dev/null || true
df -h /
