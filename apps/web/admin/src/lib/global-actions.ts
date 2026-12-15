// The actions the palette (Ctrl K) offers on every page, to an admin: deploy, hold the
// auto-update, start a nightly, rerun Check, promote the nightly, rebuild the sites, forge-gc,
// purge the cache. Each asks as its page's button does (requests.svelte.ts, deploy.ts); what it
// needs to know (the nightly to promote, the run to rerun) is read when it runs.

import { toast } from '@ui-sdk/svelte/toast';
import { messageOf } from './api/client.ts';
import { forgeApi } from './api/forge.ts';
import { shipApi } from './api/ship.ts';
import { askDeploy } from './deploy.ts';
import type { PaletteCommand } from './palette.svelte.ts';
import { requests, type ActionAsk } from './requests.svelte.ts';

const GROUP = 'Actions';

function command(id: string, label: string, keywords: string[], run: () => unknown): PaletteCommand {
	return { id: `action:${id}`, label, group: GROUP, keywords, run };
}

/** Runs `ask` once `read` has told what it needs, or says why it cannot. */
async function after<T>(read: () => Promise<T>, ask: (value: T) => ActionAsk | string) {
	try {
		const made = ask(await read());
		if (typeof made === 'string') toast.error('Not now', { description: made });
		else await requests.run(made);
	} catch (error) {
		toast.error('Not now', { description: messageOf(error) });
	}
}

export function globalCommands(): PaletteCommand[] {
	return [
		command('deploy', 'Deploy main', ['deploy', 'update', 'release', 'vps', 'hub'], () => askDeploy()),
		command('autoupdate-pause', 'Pause the auto-update', ['pause autoupdate', 'hold', 'stop deploying'], () =>
			requests.run({
				kind: 'autoupdate.pause',
				title: 'Pause the auto-update?',
				description: 'The VPS stops deploying main by itself until it is resumed.',
				confirmLabel: 'Pause auto-update'
			})
		),
		command('autoupdate-resume', 'Resume the auto-update', ['resume autoupdate'], () =>
			requests.run({
				kind: 'autoupdate.resume',
				title: 'Resume the auto-update?',
				description: 'The VPS deploys main again on a green deploy-ok of Check.',
				confirmLabel: 'Resume auto-update'
			})
		),
		command('nightly', 'Start a nightly', ['nightly', 'build', 'workflow'], () =>
			requests.run({
				kind: 'nightly.start',
				title: 'Start a nightly?',
				description: 'GitHub builds a nightly of main for every platform and publishes it.',
				confirmLabel: 'Start a nightly'
			})
		),
		command('check', 'Rerun the failed jobs of Check', ['rerun', 'ci', 'check'], () =>
			after(shipApi.ship, ({ check }) =>
				!check
					? 'GitHub did not tell the last run of Check.'
					: check.state === 'running'
						? 'The run is still going.'
						: {
								kind: 'check.rerun',
								target: String(check.run_id),
								title: 'Rerun the failed jobs of Check?',
								description: `GitHub runs again the jobs that failed in run #${check.run_id}.`,
								confirmLabel: 'Rerun the failed jobs'
							}
			)
		),
		command('promote', 'Promote the nightly to stable', ['promote', 'stable', 'forge', 'release'], () =>
			after(forgeApi.forge, ({ channels }) => {
				const nightly = channels.find((channel) => channel.name === 'nightly');
				if (!nightly?.version) return 'No nightly is published to promote.';
				return {
					kind: 'forge.promote',
					target: nightly.version,
					title: `Promote ${nightly.version} to stable?`,
					description: `The CI signs ${nightly.version} and publishes it as the stable channel: every launcher on stable installs it at its next start, and new players get it.`,
					confirmLabel: 'Promote'
				};
			})
		),
		command('rebuild-sites', 'Rebuild the sites', ['rebuild sites', 'site', 'account', 'status', 'web'], () =>
			requests.run({
				kind: 'sites.rebuild',
				target: 'all',
				title: 'Rebuild the site, the account and the status?',
				description: 'The VPS pulls main and builds them from apps/web, in place.',
				confirmLabel: 'Rebuild the sites'
			})
		),
		command('forge-gc-preview', 'Preview forge-gc', ['forge-gc', 'gc', 'dry run'], () =>
			requests.run({
				kind: 'forge.gc',
				target: 'dry-run',
				title: 'Preview forge-gc?',
				description: 'forge-gc lists what no channel keeps, without removing anything.',
				confirmLabel: 'Preview forge-gc'
			})
		),
		command('forge-gc', 'Run forge-gc', ['run forge-gc', 'gc', 'clean', 'remove'], () =>
			requests.run({
				kind: 'forge.gc',
				target: 'run',
				title: 'Run forge-gc?',
				description: 'forge-gc removes the releases and the files that no channel keeps any more. They cannot be restored.',
				confirmLabel: 'Run forge-gc'
			})
		),
		command('purge', 'Purge the Cloudflare cache', ['purge', 'cache', 'cloudflare'], () =>
			requests.run({
				kind: 'cache.purge',
				target: 'all',
				title: 'Purge the Cloudflare cache?',
				description: 'Cloudflare forgets every page and file it keeps of rustcraft.dev; the next visits read them from the VPS again, slower for a while.',
				confirmLabel: 'Purge the cache'
			})
		)
	];
}
