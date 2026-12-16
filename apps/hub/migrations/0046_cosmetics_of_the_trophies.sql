-- The trophies of the official network were removed, and the cosmetics they earned are sold for
-- shards in the Workshop now (`rustcraft_protocol::cosmetics`): an account that had earned one
-- keeps it, as bought for nothing. `network_trophies` stays, no longer read.
INSERT INTO network_cosmetics (account_id, cosmetic, price)
SELECT t.account_id, earned.cosmetic, 0
FROM network_trophies t
JOIN (VALUES ('six_games', 'trail_gilded'),
             ('night_won', 'aura_crowned'),
             ('replica_perfect', 'title_architect'),
             ('night_played', 'title_reveler')) AS earned (trophy, cosmetic)
    ON earned.trophy = t.trophy
ON CONFLICT DO NOTHING;
