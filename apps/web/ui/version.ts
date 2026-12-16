// How every version of the game reads on screen, on every site: as the launcher writes it
// (`version_label` of apps/launcher/src/index.rs). Keys, addresses and the files of the Forge keep the
// version as the Forge names it.

/** `0.29.0` → `v0.29`, `0.29.1` → `v0.29.1`, `0.30.0-nightly.20261216` → `v0.30-nightly.20261216`. */
export function versionLabel(version: string): string {
	const bare = version.trim().replace(/^v/, '');
	const at = bare.indexOf('-');
	const [core, pre] = at < 0 ? [bare, ''] : [bare.slice(0, at), bare.slice(at)];
	const short = core.split('.').length === 3 && core.endsWith('.0') ? core.slice(0, -2) : core;
	return `v${short}${pre}`;
}
