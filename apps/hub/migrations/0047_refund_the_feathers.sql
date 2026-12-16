-- The feathers of the arrows were removed from the Workshop: the shards an account paid for
-- them are given back. Their rows of `network_cosmetics` and `network_equipped` stay, read by
-- nothing (`apps/hub/src/network/workshop.rs` leaves out the cosmetics it no longer has).
UPDATE network_profiles p
SET coins = p.coins + paid.shards
FROM (SELECT account_id, SUM(price)::bigint AS shards
      FROM network_cosmetics
      WHERE cosmetic LIKE 'feather\_%'
      GROUP BY account_id) AS paid
WHERE paid.account_id = p.account_id AND paid.shards > 0;
