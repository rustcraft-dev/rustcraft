// What an item of the palette does (src/lib/palette-choice.ts).
import { expect, test } from 'bun:test';
import { chosen } from '../src/lib/palette-choice.ts';

const command = (id: string) => ({ id, label: id, group: 'sam', run: () => {} });

test('a command of a page runs, whatever its id looks like', () => {
	const commands = ['account:warn', 'mute:all', 'deploy'].map(command);
	for (const wanted of commands) expect(chosen(wanted.id, commands)).toEqual({ command: wanted });
});

test('a player found by the search opens their file, on its mute dialog when asked', () => {
	const commands = [command('account:warn')];
	expect(chosen('account:7d3c', commands)).toEqual({ player: '7d3c', mute: false });
	expect(chosen('mute:7d3c', commands)).toEqual({ player: '7d3c', mute: true });
	expect(chosen('gone', commands)).toBeNull();
});
