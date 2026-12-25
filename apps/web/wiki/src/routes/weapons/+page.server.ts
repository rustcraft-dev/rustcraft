import { game, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

export function load({ url }) {
	const weapons = game.items
		.filter((i) => i.attackDamage > 1)
		.map((i) => ({ id: i.id, damage: i.attackDamage, recharge: i.rechargeSeconds, durability: i.durability }))
		.sort((a, b) => b.damage / b.recharge - a.damage / a.recharge);
	return withRefs({ weapons }, ['Bow', 'Crossbow', 'Arrow', 'Bolt', 'ThrowingAxe', 'Shield', 'Spear', 'Mace'], langOf(url));
}
