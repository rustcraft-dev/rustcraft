-- What an action of the web admin takes besides its target: `release.start` its nightly and its
-- summary ({"nightly": "0.30.0-nightly.20261216", "summary": "…"}), and the rebuild of the sites
-- the hub asks for itself after a stable release ({"after_run": "<id of the run>"}), by which it
-- asks once per run. Null for every other action.
ALTER TABLE admin_actions ADD COLUMN params jsonb;
CREATE INDEX admin_actions_after_run_idx ON admin_actions ((params ->> 'after_run'))
    WHERE params ? 'after_run';
