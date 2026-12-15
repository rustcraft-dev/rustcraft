// The rows of Ship › Forge's table of releases.
import type { ForgeRelease } from './api/forge.ts';

/** A release's row: a promoted nightly is in both channels under one version. */
export function releaseKey(release: Pick<ForgeRelease, 'channel' | 'version'>): string {
	return `${release.channel}:${release.version}`;
}
