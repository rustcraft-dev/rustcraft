// The order of the wiki, in one place: the groups of the side bar, which are also the paths of the
// home page, and the pages of each in their order. A page is named by its address; its title comes
// from the page itself (the heading of a guide, the name of a mini-game, the first line of a
// document) unless `title` gives a shorter one. `#lib/server/nav.ts` resolves the titles and
// stops the build when a page of the wiki is in no group, or a group names a page that does not
// exist: a new guide, page of `docs/play/` or mini-game must be placed here.
import { SECTIONS, type SectionKey } from '#lib/sections.ts';

export type NavEntry = {
	href: string;
	/** A title of its own, shorter than the page's. */
	title?: string;
	/** An item or a creature (`mob:Cow`) whose icon stands for the page. */
	icon?: string;
	/** A few words for the search and the description of a guide. */
	blurb?: string;
	/** Shown on the card of its group on the home page. */
	home?: boolean;
};

export type NavGroupDecl = {
	title: string;
	/** What the group's card on the home page says; `{items}` and the like are counts. */
	blurb: string;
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
		title: 'Start here',
		blurb: 'Your first night, the keys, and what to aim for.',
		icon: 'OakLog',
		entries: [
			{ href: '/guides/first-day', home: true, icon: 'WoodenPickaxe', blurb: 'From bare hands to a roof before the first night.' },
			{ href: '/guides/controls', home: true, icon: 'Compass', blurb: 'Every key and gesture, and how to change them.' },
			{ href: '/guides/game-modes', home: true, icon: 'Grass', blurb: 'Survival, creative, adventure, spectator, and the difficulty.' },
			{ href: '/guides/progression', home: true, icon: 'Diamond', blurb: 'The road from wood to the Ember Mother.' },
			{ href: '/guides/features', title: 'What is in the game' }
		]
	},
	{
		title: 'Survive',
		blurb: 'Health, hunger, fights and food.',
		icon: 'Apple',
		entries: [
			{ href: '/guides/health', home: true, icon: 'RoastBeef', blurb: 'Hearts, hunger, falls, fire and air.' },
			{ href: '/guides/combat', home: true, icon: 'Shield', blurb: 'Blows, blocking, arrows and armour.' },
			{ href: '/food', title: 'Food', home: true, icon: 'Apple' },
			{ href: '/effects', title: 'Status effects', icon: 'HealingPotion' },
			{ href: '/guides/farming', home: true, icon: 'Rye', blurb: 'Crops, saplings and growth.' },
			{ href: '/guides/fishing', icon: 'FishingRod', blurb: 'Rods, bites and catches.' },
			{ href: '/achievements', title: 'Achievements', icon: 'Book' }
		]
	},
	{
		title: 'Craft and build',
		blurb: '{recipes} recipes, the furnace, magic.',
		icon: 'CraftingTable',
		entries: [
			{ href: '/items', title: 'All items', icon: 'CraftingTable' },
			{ href: '/crafting', title: 'Crafting', home: true, icon: 'CraftingTable' },
			{ href: '/smelting', title: 'Smelting', home: true, icon: 'Furnace' },
			{ href: '/enchanting', title: 'Enchanting and the anvil', home: true, icon: 'EngravingTable' },
			{ href: '/alchemy', title: 'Alchemy', home: true, icon: 'Alembic' },
			{ href: '/tools', title: 'Tools', icon: 'IronPickaxe' },
			{ href: '/weapons', title: 'Weapons', icon: 'IronSword' },
			{ href: '/armour', title: 'Armour', icon: 'IronChestplate' },
			{ href: '/guides/accessories', icon: 'KneePads', blurb: 'The moves you wear, their slots and the buckles.' },
			{ href: '/guides/runes', icon: 'EtherStepRune', blurb: 'The ether runes and the light tether.' },
			{ href: '/guides/spells', icon: 'WizardStaff', blurb: 'The wizard staff and its spells.' },
			{ href: '/guides/architect', blurb: 'Shape the world in large strokes, in Creative.' }
		]
	},
	{
		title: 'Explore the world',
		blurb: 'A round planet of {biomes} biomes, caves and ruins.',
		icon: 'DiamondOre',
		entries: [
			{ href: '/biomes', title: 'Biomes', home: true, icon: 'OakSapling' },
			{ href: '/guides/depths', home: true, icon: 'Gloomrock', blurb: 'The tiers below the surface, and what waits there.' },
			{ href: '/guides/ores', home: true, icon: 'IronOre', blurb: 'Where each ore lies, and what mines it.' },
			{ href: '/guides/structures', home: true, icon: 'Chest', blurb: 'Villages, dungeons, and their loot.' },
			{ href: '/guides/weather', home: true, icon: 'Snowball', blurb: 'The clock, the rain, the storms.' },
			{ href: '/guides/disasters', blurb: 'Tornadoes, eruptions and tsunamis.' },
			{ href: '/guides/ice-axes', icon: 'IceAxe', blurb: 'Climb any wall, and the stamina it takes.' }
		]
	},
	{
		title: 'Creatures',
		blurb: '{creatures} animals, villagers, monsters and bosses.',
		icon: 'mob:Cow',
		entries: [
			{ href: '/creatures', title: 'All creatures', home: true, icon: 'SheepSpawnEgg' },
			{ href: '/guides/animals', home: true, icon: 'Saddle', blurb: 'Make friends, raise herds, ride.' },
			{ href: '/guides/trading', home: true, icon: 'Coin', blurb: 'What villagers buy and sell.' },
			{ href: '/guides/giants', home: true, blurb: 'The Cairn Titan, the Ember Wyrm and the Stone Behemoth.' },
			{ href: '/guides/wyverns', home: true, icon: 'Saddle', blurb: 'Tame a wyvern of the Abyss, and fly it.' },
			{ href: '/guides/ember-mother', home: true, icon: 'EmberHeart', blurb: 'The boss in the deepest lair.' }
		]
	},
	{
		title: 'Technology and space',
		blurb: 'Power, vehicles, trains, ships and orbit.',
		icon: 'RocketNozzle',
		entries: [
			{ href: '/guides/electricity', home: true, icon: 'Battery', blurb: 'Generators, cables, batteries and machines.' },
			{ href: '/guides/vehicles', home: true, icon: 'RocketNozzle', blurb: 'Boats, carts, airships and ships, built block by block.' },
			{ href: '/guides/trains', home: true, icon: 'Minecart', blurb: 'Tracks, cars and trains.' },
			{ href: '/guides/portal-gun', icon: 'PortalGun', blurb: 'A blue portal and an orange one: walk into one, come out of the other.' },
			{ href: '/guides/weightlessness', icon: 'Jetpack', blurb: 'Drifting, the jetpack and the magnetic boots.' },
			{ href: '/guides/space', home: true, icon: 'MagneticBoots', blurb: 'Space above the world, the Pâle and the asteroids.' },
			{ href: '/guides/living-in-space', home: true, icon: 'SpaceHelmet', blurb: 'The air, the space suit, sealed rooms and rockets.' },
			{ href: '/guides/orbital-stations', home: true, icon: 'Compass', blurb: 'Found a station and put it on an orbit around the Earth.' }
		]
	},
	{
		title: 'Mini-games',
		blurb: 'The official server: {games} games and The Lobby.',
		icon: 'Tnt',
		entries: [
			{ href: '/games', title: 'All mini-games', home: true },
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
			{ href: '/guides/skyway', icon: 'Elytra', blurb: 'The race into the sky, its medals, and its École.' },
			{ href: '/guides/orb', icon: 'WizardStaff', blurb: 'Spell football: every spell on the pitch.' },
			{ href: '/guides/room-without-up', icon: 'Bow', blurb: 'Two teams, bows and jetpacks in a weightless room.' },
			{ href: '/games/bombercraft' },
			{ href: '/games/chambers' },
			{ href: '/games/overload' },
			{ href: '/games/pit' },
			{ href: '/games/redline' },
			{ href: '/games/vertigo' }
		]
	},
	{
		title: 'Play together',
		blurb: 'Friends, servers, realms and commands.',
		icon: 'Compass',
		entries: [
			{ href: '/guides/multiplayer', title: 'Multiplayer', home: true, icon: 'Bedroll', blurb: 'Invite friends, join a server, realms, the official server.' },
			{ href: '/guides/accounts', home: true, icon: 'Book' },
			{ href: '/guides/realms', home: true, icon: 'Bedroll' },
			{ href: '/guides/commands', home: true, icon: 'Book', blurb: 'Every chat command, with examples.' },
			{ href: '/guides/ways-to-play', title: 'Who is what' },
			{ href: '/guides/run-a-server', icon: 'CraftingTable' }
		]
	},
	{
		title: 'Claude',
		blurb: 'The AI that builds and plays with you.',
		icon: 'Book',
		entries: [{ href: '/guides/claude', home: true }]
	},
	{
		title: 'Install and platforms',
		blurb: 'Windows, Linux, macOS, Android, iPhone.',
		icon: 'Chest',
		entries: [
			{ href: '/guides/install', title: 'Install the game', home: true, icon: 'Chest' },
			{ href: '/guides/iphone', home: true },
			{ href: '/guides/saves', home: true, icon: 'Chest' },
			{ href: '/guides/command-line', home: true, icon: 'Book' }
		]
	},
	{
		title: 'For creators',
		blurb: 'Mods, your own server, the code.',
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

/** A group as the layout and the home page draw it: every title resolved. */
export type NavLink = { href: string; title: string; icon?: string; blurb?: string; home?: boolean };
export type NavSection = { title: string; blurb: string; icon: string; links: NavLink[] };
