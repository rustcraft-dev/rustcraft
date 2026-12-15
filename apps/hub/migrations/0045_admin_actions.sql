-- The actions the web admin asks for (`actions`, `POST /v1/admin/requests`): those the
-- machine's executor runs (`ops/systemd/rustcraft-actions.sh`, which writes `actions/<id>.json`
-- in the update folder) and those GitHub runs. Who asked is also in `audit_log`
-- (`admin_action_requested`, whose `details.id` is the id).
CREATE TABLE admin_actions (
    id          text PRIMARY KEY CHECK (id ~ '^[0-9a-f]{16}$'),
    kind        text NOT NULL,
    target      text,
    -- `vps` or `github`: who runs it
    runner      text NOT NULL CHECK (runner IN ('vps', 'github')),
    state       text NOT NULL CHECK (state IN ('queued', 'running', 'done', 'failed')),
    account_id  uuid REFERENCES accounts (id) ON DELETE SET NULL,
    -- the admin's name when it asked, kept when the account goes
    by_name     text NOT NULL,
    at          timestamptz NOT NULL DEFAULT now(),
    finished_at timestamptz,
    -- the last line of its output, or why it failed
    line        text
);
CREATE INDEX admin_actions_at_idx ON admin_actions (at DESC);
CREATE INDEX admin_actions_open_idx ON admin_actions (state) WHERE state IN ('queued', 'running');
