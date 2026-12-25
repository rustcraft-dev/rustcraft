# What the builds for a phone and for a browser share: sourced by android.sh, ios.sh and
# web-build.sh once they are at the root of the repository (macOS has bash 3.2).

# The commit the app or the page shows and reports (`client::set_build`)
name_the_build() {
    export RUSTCRAFT_COMMIT="${RUSTCRAFT_COMMIT:-$(git rev-parse --short=7 HEAD 2>/dev/null || echo unknown)}"
    export RUSTCRAFT_BRANCH="${RUSTCRAFT_BRANCH:-$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo unknown)}"
    if [ -z "${RUSTCRAFT_DIRTY:-}" ]; then
        RUSTCRAFT_DIRTY=0
        git diff --quiet HEAD 2>/dev/null || RUSTCRAFT_DIRTY=1
        export RUSTCRAFT_DIRTY
    fi
}

# The mods of the packs the app carries, which its solo worlds run, with the options given
# (`--play`). The asset pack refuses none, so a missing one would leave its worlds without their mod.
build_app_mods() {
    local packs=()
    for manifest in assets/content/*/mod/Cargo.toml; do
        [ -f "$manifest" ] && packs+=("$(basename "$(dirname "$(dirname "$manifest")")")")
    done
    # with no name, build-mods.sh builds every pack
    if [ ${#packs[@]} -gt 0 ]; then
        tools/dev/build-mods.sh "$@" "${packs[@]}"
    fi
}
