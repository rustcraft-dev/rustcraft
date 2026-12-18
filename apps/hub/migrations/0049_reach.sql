-- The numbers of the Reach page (src/reach/): one per day, source, metric and key, kept for good.
-- A collector writes again the numbers of a day it reads (an upsert); the hub's own counters
-- (the downloads of /get/, the launcher's launches) add one at each event. Counters only: never
-- an address, a cookie, an id of a device or a user agent.
CREATE TABLE reach_daily (
    day    date   NOT NULL,
    source text   NOT NULL,
    metric text   NOT NULL,
    -- what the number is of (a referrer, a path, a country, an invite, a file), '' for none
    key    text   NOT NULL DEFAULT '',
    value  bigint NOT NULL,
    PRIMARY KEY (day, source, metric, key)
);

CREATE INDEX reach_daily_by_source ON reach_daily (source, metric, day);

-- The state of each source as its collector last left it.
CREATE TABLE reach_sources (
    source   text        PRIMARY KEY,
    -- ok, blocked (no token, or a right missing) or error (it did not answer)
    status   text        NOT NULL CHECK (status IN ('ok', 'blocked', 'error')),
    reason   text,
    last_run timestamptz NOT NULL,
    last_ok  timestamptz
);
