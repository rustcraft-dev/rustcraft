-- Telemetry of the runs (apps/hub/README.md, "Crash reports"): how each run of a game, and of a server
-- of the hub, ended, with what tells why when it crashed. The crashes are kept 90 days, the runs
-- that ended well 14 (`telemetry::retention`). The nightly backup leaves the data out.

-- Whether the games logged in to the account send their telemetry, unless refused in one of them:
-- turned on on the account page of the website.
ALTER TABLE accounts ADD COLUMN telemetry boolean NOT NULL DEFAULT false;

CREATE TABLE telemetry_runs (
    run             uuid PRIMARY KEY,
    -- a game's, or the realm of a server: one of the two
    installation_id uuid REFERENCES telemetry_installations (id) ON DELETE CASCADE,
    realm_id        uuid REFERENCES realms (id) ON DELETE CASCADE,
    account_id      uuid REFERENCES accounts (id) ON DELETE SET NULL,
    -- its last stay in a world, whose batches may never have come
    session_id      uuid,
    reporter        text NOT NULL,
    outcome         text NOT NULL,
    reason          text NOT NULL,
    -- what is the same from one crash to the next of the same cause; none when it ended well
    signature       text,
    panics          integer NOT NULL,
    exit_code       integer,
    build_version   text NOT NULL,
    build_commit    text NOT NULL,
    build_dirty     boolean NOT NULL,
    build_profile   text NOT NULL,
    platform        text NOT NULL,
    os              text NOT NULL,
    gpu             text NOT NULL,
    started_at      timestamptz NOT NULL,
    ended_at        timestamptz NOT NULL,
    received_at     timestamptz NOT NULL DEFAULT now(),
    -- the whole `RunReport`, as the game sent it
    report          jsonb NOT NULL,
    CHECK ((installation_id IS NULL) <> (realm_id IS NULL))
);
CREATE INDEX telemetry_runs_ended_idx ON telemetry_runs (ended_at);
CREATE INDEX telemetry_runs_signature_idx ON telemetry_runs (signature, ended_at);
CREATE INDEX telemetry_runs_installation_idx ON telemetry_runs (installation_id);
CREATE INDEX telemetry_runs_account_idx ON telemetry_runs (account_id);
