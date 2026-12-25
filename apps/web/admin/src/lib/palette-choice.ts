// What the item chosen in the palette does (Palette.svelte).
import type { PaletteCommand } from './palette.svelte.ts';

/** The command of `value`, else the player whose file it opens (`account:<id>`), or opens on its
 * mute dialog (`mute:<id>`). The commands come first: a page may name one `account:warn`. */
export function chosen(
	value: string,
	commands: PaletteCommand[]
): { command: PaletteCommand } | { player: string; mute: boolean } | null {
	const command = commands.find((c) => c.id === value);
	if (command) return { command };
	const [, verb, player] = /^(account|mute):(.+)$/.exec(value) ?? [];
	return player ? { player, mute: verb === 'mute' } : null;
}
