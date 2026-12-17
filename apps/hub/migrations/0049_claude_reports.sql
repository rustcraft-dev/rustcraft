-- Claude reports (docs/reference/architecture/telemetry.md, "Claude reports"): the story of each
-- request made to /claude, sent by the games whose player agreed. Kept 30 days
-- (`telemetry::retention`), deleted with the account or the installation that sent them.

-- Whether the games logged in to the account send their Claude reports, unless refused in one of
-- them: turned on on the account page of the website.
ALTER TABLE accounts ADD COLUMN claude_reports boolean NOT NULL DEFAULT false;

-- A session of the black box: a game's stay with /claude in a world.
CREATE TABLE claude_sessions (
    id              uuid PRIMARY KEY,
    installation_id uuid NOT NULL REFERENCES telemetry_installations (id) ON DELETE CASCADE,
    account_id      uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    -- the game's choice that let its last report go: `account` or `on`
    consent         text NOT NULL,
    build_version   text NOT NULL,
    build_commit    text NOT NULL,
    build_dirty     boolean NOT NULL,
    build_profile   text NOT NULL,
    platform        text NOT NULL,
    seed            text,
    mode            text,
    difficulty      text,
    models          jsonb NOT NULL,
    started_at      timestamptz NOT NULL,
    last_at         timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX claude_sessions_installation_idx ON claude_sessions (installation_id);
CREATE INDEX claude_sessions_account_idx ON claude_sessions (account_id, last_at);
CREATE INDEX claude_sessions_last_idx ON claude_sessions (last_at);

-- A request, the number `n` of its session: what the pages list, and the whole report.
CREATE TABLE claude_requests (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id   uuid NOT NULL REFERENCES claude_sessions (id) ON DELETE CASCADE,
    account_id   uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    n            integer NOT NULL,
    follows      integer,
    thread       integer NOT NULL,
    origin       text NOT NULL,
    kind         text NOT NULL,
    outcome      text NOT NULL,
    message      text NOT NULL,
    language     text NOT NULL,
    model        text NOT NULL,
    build_commit text NOT NULL,
    signals      text[] NOT NULL,
    cost_usd     double precision NOT NULL,
    duration_ms  bigint NOT NULL,
    turns        integer NOT NULL,
    started_at   timestamptz NOT NULL,
    received_at  timestamptz NOT NULL DEFAULT now(),
    -- the report decompressed, as sent
    bytes        integer NOT NULL,
    -- each tool's calls, failures, times and reasons, read from its `claude` lines
    tools        jsonb NOT NULL,
    incidents    jsonb NOT NULL,
    -- the report without its images: `request`, `claude`, `timeline`, `effects`
    report       jsonb NOT NULL,
    UNIQUE (session_id, n)
);
CREATE INDEX claude_requests_started_idx ON claude_requests (started_at);
CREATE INDEX claude_requests_account_idx ON claude_requests (account_id);
CREATE INDEX claude_requests_received_idx ON claude_requests (received_at);

-- The pictures of a request, before and after, JPEG.
CREATE TABLE claude_images (
    request_id bigint NOT NULL REFERENCES claude_requests (id) ON DELETE CASCADE,
    kind       text NOT NULL,
    jpeg       bytea NOT NULL,
    PRIMARY KEY (request_id, kind)
);
