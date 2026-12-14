import { RELEASES } from '$ui/links.ts';
import { latest, longDate, newer } from '#lib/server/release.ts';

// The first stable version whose release has the .ipa (release.yml, job `ios`)
const IPA_SINCE = '0.29';
const NIGHTLY_IPA = `${RELEASES}/download/nightly/rustcraft-nightly-ios-aarch64.ipa`;

export function load() {
	const stableIpa = latest && newer(latest.version, IPA_SINCE) >= 0;
	return {
		release: latest ? { version: latest.version, when: longDate(latest.date) } : null,
		// The .ipa of the latest stable version, or the nightly's before the first one that has it
		ipa: stableIpa
			? {
					href: `${RELEASES}/download/v${latest.version}/rustcraft-v${latest.version}-ios-aarch64.ipa`,
					nightly: false
				}
			: { href: NIGHTLY_IPA, nightly: true }
	};
}
