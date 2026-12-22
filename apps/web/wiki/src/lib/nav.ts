// The order of the wiki, in one place: the groups of the side bar, which are also the paths of the
// home page, and the pages of each in their order. A page is named by its address; its title comes
// from the page itself (the heading of a guide, the name of a mini-game, the first line of a
// document) unless `title` gives a shorter one. The words are keys of the dictionaries
// (@rustcraft/ui/i18n), in the language of the page. `#lib/server/nav.ts` resolves the titles and
// stops the build when a page of the wiki is in no group, or a group names a page that does not
// exist: a new guide, page of `docs/play/` or mini-game must be placed here.
import type { Key } from '@rustcraft/ui/i18n/index.ts';
import { SECTIONS, type SectionKey } from '#lib/sections.ts';

export type NavEntry = {
	href: string;
	/** A title of its own, shorter than the page's. */
	title?: Key;
	/** An item or a creature (`mob:Cow`) whose icon stands for the page. */
	icon?: string;
	/** A few words for the search and the description of a guide. */
	blurb?: Key;
	/** Shown on the card of its group on the home page. */
	home?: boolean;
};

export type NavGroupDecl = {
	title: Key;
	/** What the group's card on the home page says; `{items}` and the like are counts. */
	blurb: Key;
	icon: string;
	entries: NavEntry[];
};

const SECTION_ICONS: Record<SectionKey, string> = {
	mods: 'CraftingTable',
	server: 'Furnace',
	reference: 'Book',
	contribute: 'IronPickaxe'
};

export const NAV_ORDER: NavGroupDecl[] = [
	{
		title: 'wiki.nav.start',
		blurb: 'wiki.nav.start_blurb',
		icon: 'OakLog',
		entries: [
			{ href: '/guides/first-day', home: true, icon: 'WoodenPickaxe', blurb: 'wiki.nav.blurb.guides.first-day' },
			{ href: '/guides/controls', home: true, icon: 'Compass', blurb: 'wiki.nav.blurb.guides.controls' },
			{ href: '/guides/game-modes', home: true, icon: 'Grass', blurb: 'wiki.nav.blurb.guides.game-modes' },
			{ href: '/guides/progression', home: true, icon: 'Diamond', blurb: 'wiki.nav.blurb.guides.progression' },
			{ href: '/guides/features', title: 'wiki.nav.title.guides.features' }
		]
	},
	{
		title: 'wiki.nav.survive',
		blurb: 'wiki.nav.survive_blurb',
		icon: 'Apple',
		entries: [
			{ href: '/guides/health', home: true, icon: 'RoastBeef', blurb: 'wiki.nav.blurb.guides.health' },
			{ href: '/guides/combat', home: true, icon: 'Shield', blurb: 'wiki.nav.blurb.guides.combat' },
			{ href: '/food', title: 'wiki.nav.title.food', home: true, icon: 'Apple' },
			{ href: '/effects', title: 'wiki.nav.title.effects', icon: 'HealingPotion' },
			{ href: '/guides/farming', home: true, icon: 'Rye', blurb: 'wiki.nav.blurb.guides.farming' },
			{ href: '/guides/fishing', icon: 'FishingRod', blurb: 'wiki.nav.blurb.guides.fishing' },
			{ href: '/achievements', title: 'wiki.nav.title.achievements', icon: 'Book' }
		]
	},
	{
		title: 'wiki.nav.craft',
		blurb: 'wiki.nav.craft_blurb',
		icon: 'CraftingTable',
		entries: [
			{ href: '/items', title: 'wiki.nav.title.items', icon: 'CraftingTable' },
			{ href: '/crafting', title: 'wiki.nav.title.crafting', home: true, icon: 'CraftingTable' },
			{ href: '/smelting', title: 'wiki.nav.title.smelting', home: true, icon: 'Furnace' },
			{ href: '/enchanting', title: 'wiki.nav.title.enchanting', home: true, icon: 'EngravingTable' },
			{ href: '/alchemy', title: 'wiki.nav.title.alchemy', home: true, icon: 'Alembic' },
			{ href: '/tools', title: 'wiki.nav.title.tools', icon: 'IronPickaxe' },
			{ href: '/weapons', title: 'wiki.nav.title.weapons', icon: 'IronSword' },
			{ href: '/armour', title: 'wiki.nav.title.armour', icon: 'IronChestplate' },
			{ href: '/guides/accessories', icon: 'KneePads', blurb: 'wiki.nav.blurb.guides.accessories' },
			{ href: '/guides/runes', icon: 'EtherStepRune', blurb: 'wiki.nav.blurb.guides.runes' },
			{ href: '/guides/spells', icon: 'WizardStaff', blurb: 'wiki.nav.blurb.guides.spells' },
			{ href: '/guides/architect', blurb: 'wiki.nav.blurb.guides.architect' }
		]
	},
	{
		title: 'wiki.nav.explore',
		blurb: 'wiki.nav.explore_blurb',
		icon: 'DiamondOre',
		entries: [
			{ href: '/biomes', title: 'wiki.nav.title.biomes', home: true, icon: 'OakSapling' },
			{ href: '/guides/depths', home: true, icon: 'Gloomrock', blurb: 'wiki.nav.blurb.guides.depths' },
			{ href: '/guides/ores', home: true, icon: 'IronOre', blurb: 'wiki.nav.blurb.guides.ores' },
			{ href: '/guides/structures', home: true, icon: 'Chest', blurb: 'wiki.nav.blurb.guides.structures' },
			{ href: '/guides/seas', home: true, icon: 'TreasureMap', blurb: 'wiki.nav.blurb.guides.seas' },
			{ href: '/guides/weather', home: true, icon: 'Snowball', blurb: 'wiki.nav.blurb.guides.weather' },
			{ href: '/guides/disasters', blurb: 'wiki.nav.blurb.guides.disasters' },
			{ href: '/guides/ice-axes', icon: 'IceAxe', blurb: 'wiki.nav.blurb.guides.ice-axes' }
		]
	},
	{
		title: 'wiki.nav.creatures',
		blurb: 'wiki.nav.creatures_blurb',
		icon: 'mob:Cow',
		entries: [
			{ href: '/creatures', title: 'wiki.nav.title.creatures', home: true, icon: 'SheepSpawnEgg' },
			{ href: '/guides/animals', home: true, icon: 'Saddle', blurb: 'wiki.nav.blurb.guides.animals' },
			{ href: '/guides/trading', home: true, icon: 'Coin', blurb: 'wiki.nav.blurb.guides.trading' },
			{ href: '/guides/giants', home: true, blurb: 'wiki.nav.blurb.guides.giants' },
			{ href: '/guides/wyverns', home: true, icon: 'Saddle', blurb: 'wiki.nav.blurb.guides.wyverns' },
			{ href: '/guides/ember-mother', home: true, icon: 'EmberHeart', blurb: 'wiki.nav.blurb.guides.ember-mother' }
		]
	},
	{
		title: 'wiki.nav.tech',
		blurb: 'wiki.nav.tech_blurb',
		icon: 'RocketNozzle',
		entries: [
			{ href: '/guides/electricity', home: true, icon: 'Battery', blurb: 'wiki.nav.blurb.guides.electricity' },
			{ href: '/guides/vehicles', home: true, icon: 'RocketNozzle', blurb: 'wiki.nav.blurb.guides.vehicles' },
			{ href: '/guides/trains', home: true, icon: 'Minecart', blurb: 'wiki.nav.blurb.guides.trains' },
			{ href: '/guides/portal-gun', icon: 'PortalGun', blurb: 'wiki.nav.blurb.guides.portal-gun' },
			{ href: '/guides/weightlessness', icon: 'Jetpack', blurb: 'wiki.nav.blurb.guides.weightlessness' },
			{ href: '/guides/space', home: true, icon: 'MagneticBoots', blurb: 'wiki.nav.blurb.guides.space' },
			{ href: '/guides/living-in-space', home: true, icon: 'SpaceHelmet', blurb: 'wiki.nav.blurb.guides.living-in-space' },
			{ href: '/guides/orbital-stations', home: true, icon: 'Compass', blurb: 'wiki.nav.blurb.guides.orbital-stations' }
		]
	},
	{
		title: 'wiki.nav.games',
		blurb: 'wiki.nav.games_blurb',
		icon: 'Tnt',
		entries: [
			{ href: '/games', title: 'wiki.nav.title.games', home: true },
			{ href: '/games/lobby', home: true },
			{ href: '/games/bedwars', home: true },
			{ href: '/games/skyblock', home: true },
			{ href: '/games/replica' },
			{ href: '/games/wall' },
			{ href: '/games/floor' },
			{ href: '/games/course' },
			{ href: '/games/pass' },
			{ href: '/games/arena' },
			{ href: '/games/descent' },
			{ href: '/guides/skyway', icon: 'Elytra', blurb: 'wiki.nav.blurb.guides.skyway' },
			{ href: '/guides/orb', icon: 'WizardStaff', blurb: 'wiki.nav.blurb.guides.orb' },
			{ href: '/guides/room-without-up', icon: 'Bow', blurb: 'wiki.nav.blurb.guides.room-without-up' },
			{ href: '/games/bombercraft' },
			{ href: '/games/chambers' },
			{ href: '/games/overload' },
			{ href: '/games/pit' },
			{ href: '/games/redline' },
			{ href: '/games/vertigo' }
		]
	},
	{
		title: 'wiki.nav.together',
		blurb: 'wiki.nav.together_blurb',
		icon: 'Compass',
		entries: [
			{ href: '/guides/multiplayer', title: 'wiki.nav.title.guides.multiplayer', home: true, icon: 'Bedroll', blurb: 'wiki.nav.blurb.guides.multiplayer' },
			{ href: '/guides/accounts', home: true, icon: 'Book' },
			{ href: '/guides/realms', home: true, icon: 'Bedroll' },
			{ href: '/guides/commands', home: true, icon: 'Book', blurb: 'wiki.nav.blurb.guides.commands' },
			{ href: '/guides/ways-to-play', title: 'wiki.nav.title.guides.ways-to-play' },
			{ href: '/guides/run-a-server', icon: 'CraftingTable' }
		]
	},
	{
		title: 'wiki.nav.claude',
		blurb: 'wiki.nav.claude_blurb',
		icon: 'Book',
		entries: [
			{ href: '/guides/claude', home: true, icon: 'Book', blurb: 'wiki.nav.blurb.guides.claude' },
			{ href: '/guides/claude-build', home: true, icon: 'ClaudeWand', blurb: 'wiki.nav.blurb.guides.claude-build' },
			{ href: '/guides/claude-play', home: true, icon: 'IronPickaxe', blurb: 'wiki.nav.blurb.guides.claude-play' },
			{ href: '/guides/claude-settings', home: true, icon: 'Compass', blurb: 'wiki.nav.blurb.guides.claude-settings' }
		]
	},
	{
		title: 'wiki.nav.install',
		blurb: 'wiki.nav.install_blurb',
		icon: 'Chest',
		entries: [
			{ href: '/guides/install', title: 'wiki.nav.title.guides.install', home: true, icon: 'Chest' },
			{ href: '/guides/iphone', home: true },
			{ href: '/guides/saves', home: true, icon: 'Chest' },
			{ href: '/guides/command-line', home: true, icon: 'Book' }
		]
	},
	{
		title: 'wiki.nav.creators',
		blurb: 'wiki.nav.creators_blurb',
		icon: 'Bookshelf',
		entries: SECTIONS.map((sec) => ({
			href: `/${sec.key}/`,
			title: sec.title,
			icon: SECTION_ICONS[sec.key],
			blurb: sec.text,
			home: true
		}))
	}
];

/**
 * The guides that tell of what is on main and in the nightly but not yet in a stable version, with
 * the line that says so at their top: take a guide out once its features are released.
 */
export const UPCOMING: Record<string, Key> = {
	'orbital-stations': 'wiki.guide.upcoming.orbital-stations'
};

/** A group as the layout and the home page draw it: every title resolved. */
export type NavLink = { href: string; title: string; icon?: string; blurb?: string; home?: boolean };
export type NavSection = { title: string; blurb: string; icon: string; links: NavLink[] };
