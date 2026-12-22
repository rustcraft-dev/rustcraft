# The hub and its realm agent. The build context is the repository root:
#   docker build --file apps/hub/Dockerfile --target hub --tag rustcraft-hub .
#   docker build --file apps/hub/Dockerfile --target realm-agent --tag rustcraft-realm-agent .
# and the machine's probe, which runs outside Docker (README.md, "The machine's probe"):
#   docker build --file apps/hub/Dockerfile --target probe --output type=local,dest=out .
# The web admin (apps/web/admin), served by the hub under /admin/
FROM oven/bun:1.5.0 AS admin-ui

# The workspace of the sites (apps/web/README.md), laid out as in the repository: its manifests
# first, so that the install's layer survives changes to the sources; then the admin, the
# packages it imports (apps/web/ui, apps/web/config) and the account site's skins
WORKDIR /web
COPY apps/web/package.json apps/web/bun.lock apps/web/bunfig.toml ./
COPY apps/web/config/package.json config/
COPY apps/web/ui/package.json ui/
COPY apps/web/site/package.json site/
COPY apps/web/wiki/package.json wiki/
COPY apps/web/account/package.json account/
COPY apps/web/admin/package.json admin/
COPY apps/web/status/package.json status/
RUN bun install --frozen-lockfile
COPY apps/web/config config
COPY apps/web/ui ui
COPY apps/web/account/static/skins account/static/skins
COPY apps/web/admin admin
RUN bun run build:admin


FROM debian:trixie-slim AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    clang \
    curl \
    mold \
    && apt-get clean && rm -rf /var/lib/apt/lists/*

ENV PATH="/root/.cargo/bin:${PATH}"
ENV RUSTUP_HOME=/root/.rustup CARGO_HOME=/root/.cargo

# The toolchain comes first, so that its layer survives changes to the sources
RUN curl https://sh.rustup.rs -sSf | sh -s -- -y --default-toolchain none --profile minimal
WORKDIR /app
COPY rust-toolchain.toml ./
RUN rustup toolchain install

# Only what the hub builds from. The root manifest is there because `crates/protocol` inherits
# its lints from the game's workspace.
COPY Cargo.toml ./
COPY .cargo .cargo
COPY crates/protocol crates/protocol
COPY crates/habitants crates/habitants
COPY apps/hub apps/hub

WORKDIR /app/apps/hub
# How many jobs cargo runs at once (`--build-arg CARGO_BUILD_JOBS=2`, as the updater builds on
# the hub's machine); left unset, as many as the builder has cores
ARG CARGO_BUILD_JOBS
# The commit the hub is built from, which its admin's Pulse shows and compares with main
# (`--build-arg RUSTCRAFT_HUB_COMMIT=$(git rev-parse HEAD)`); `unknown` when not given
ARG RUSTCRAFT_HUB_COMMIT
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/root/.cargo/git \
    --mount=type=cache,target=/app/apps/hub/target \
    cargo build --release --locked --workspace \
    && cp target/release/rustcraft-hub target/release/rustcraft-realm-agent \
        target/release/rustcraft-probe / \
    && mkdir /telemetry /cloud


# The probe's binary alone, for `--output`: it runs on the machine, under systemd
FROM scratch AS probe

COPY --from=builder /rustcraft-probe /rustcraft-probe


# Before `hub`, which stays the image of a build without --target
FROM gcr.io/distroless/cc-debian13 AS realm-agent

COPY --from=builder /rustcraft-realm-agent /usr/local/bin/rustcraft-realm-agent

# Root, as the owner of the host's docker.sock (root:docker, 0660) whatever the gid of the host's
# docker group: holding that socket is as good as root on the host anyway. The group is the
# hub's (nonroot, 65532), which the agent's socket (0660) gets, so that the hub can connect.
USER 0:65532
ENTRYPOINT ["rustcraft-realm-agent", "--config", "/etc/rustcraft/realm-agent.toml"]


FROM gcr.io/distroless/cc-debian13 AS hub

COPY --from=builder /rustcraft-hub /usr/local/bin/rustcraft-hub
COPY --from=admin-ui /web/admin/build /usr/share/rustcraft-hub/admin
# The perf viewer, which opens a player's snapshot at /admin/perf-viewer/?url=
COPY tools/perf-viewer/index.html tools/perf-viewer/analysis.js tools/perf-viewer/app.js \
    /usr/share/rustcraft-hub/admin/perf-viewer/
# The folder of the telemetry's snapshots, the hub's: a new volume mounted there takes its owner
COPY --from=builder --chown=65532:65532 /telemetry /var/lib/rustcraft-hub/telemetry
# The folder of the worlds of the cloud, likewise
COPY --from=builder --chown=65532:65532 /cloud /var/lib/rustcraft-hub/cloud

# The commit again, on the image: the updater reads it to tell whether an update changes the hub
# (ops/systemd/rustcraft-update.sh, `hub_commit`). Not on the agent's image, which stays the same
# from one commit to the next as long as its binary does.
ARG RUSTCRAFT_HUB_COMMIT
LABEL dev.rustcraft.hub-commit="${RUSTCRAFT_HUB_COMMIT}"
# This hub starts on a database that a newer one migrated (`migrate` in src/lib.rs): the updater
# reads it before a rollback
LABEL dev.rustcraft.hub-newer-schema="accepted"

USER nonroot
ENTRYPOINT ["rustcraft-hub", "serve"]
