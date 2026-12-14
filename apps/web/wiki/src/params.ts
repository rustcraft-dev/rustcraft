// The matchers of the routes' parameters. `section`: the first folder of a page of a section
// (#lib/sections.ts), /mods/, /server/, /reference/ or /contribute/; any other name is not one,
// and falls to the wiki's other pages or its 404.
import { defineParams } from '@sveltejs/kit/params';
import { SECTIONS } from '#lib/sections.ts';

export const params = defineParams({
	section: (param: string) => (SECTIONS.some((s) => s.key === param) ? param : undefined)
});
