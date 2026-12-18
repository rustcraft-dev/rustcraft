-- The accounts seen each day (src/reach/hub.rs): a game session made or used. The day and the
-- account only, kept 400 days; the Reach page reads its returns and its players from it.
CREATE TABLE signins_daily (
    day     date NOT NULL,
    account uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    PRIMARY KEY (day, account)
);

CREATE INDEX signins_daily_by_account ON signins_daily (account, day);
