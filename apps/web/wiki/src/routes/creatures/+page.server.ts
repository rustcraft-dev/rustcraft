import { creatures, factsOf, withRefs } from '#lib/server/game.ts';
import { langOf } from '#lib/server/lang.ts';

const group = (m: (typeof creatures)[number]) =>
	m.boss ? 'Boss' : m.hostile ? 'Hostile' : m.villager ? 'Villagers' : m.aquatic ? 'Fish' : 'Animals';

export function load({ url }) {
	const lang = langOf(url);
	const list = creatures.map((m) => ({
		id: m.id,
		group: group(m),
		health: m.health,
		summary: factsOf(m, lang).summary,
		damage: m.damage,
		xp: m.xp
	}));
	return withRefs({ list, groups: ['Animals', 'Fish', 'Hostile', 'Boss', 'Villagers'] }, [], lang);
}
