// The Atom feed of the versions out: one entry per version, its summary and its notes.
import { SITE } from '@rustcraft/ui/links.ts';
import { readDownloads } from '#lib/server/forge.ts';
import { isOut } from '#lib/server/release.ts';
import { readReleases, type Release } from '#lib/server/releases.ts';
import { atom, escapeXml } from '#lib/server/atom.ts';

export const prerender = true;

const notes = (release: Release) =>
	release.summary +
	release.sections
		.map(
			(section) =>
				`<h2>${escapeXml(section.title)}</h2>` +
				section.areas
					.map((area) => (area.title ? `<h3>${escapeXml(area.title)}</h3>` : '') + area.html)
					.join('')
		)
		.join('');

export async function GET({ fetch }) {
	const { release: stable } = await readDownloads(fetch);
	const releases = readReleases().filter((release) => isOut(release.version, stable));
	return atom({
		title: 'rustcraft changelog',
		subtitle: 'The notes of each version of rustcraft.',
		self: `${SITE}/changelog.xml`,
		page: `${SITE}/changelog/`,
		entries: releases.map((release) => ({
			id: `${SITE}/changelog/#${release.version}`,
			title: `rustcraft ${release.version}`,
			link: `${SITE}/changelog/#${release.version}`,
			date: release.date,
			html: notes(release)
		}))
	});
}
