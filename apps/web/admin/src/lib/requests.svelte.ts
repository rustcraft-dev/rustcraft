// The actions of Ship and Machine as the pages send them (api/requests.ts): the last ones known,
// read from GET /v1/admin/machine/services and again on each event of the live topic `actions`,
// and the one way to send an action. A destructive action opens the confirmation where its word is
// typed, the others are sent at once; an action that cannot run now (one of its kind under
// way, GitHub out of reach) is not sent, and its button says why (`blocked`).

import { onMount } from 'svelte';
import { toast } from '@ui-sdk/svelte/toast';
import { ApiError, messageOf } from './api/client.ts';
import { requestsApi, type Action, type ActionKind, type ActionRequest, type ReleaseParams } from './api/requests.ts';
import { servicesApi, type ServicesPage } from './api/services.ts';
import { blockedBy, confirmWord } from './actions.ts';
import { ask } from './confirm.ts';
import { onTopics } from './live.svelte.ts';
import { session } from './session.svelte.ts';

export interface ActionAsk {
	kind: ActionKind;
	target?: string;
	/** The question, for one with a word to type: `Purge the cache?` */
	title?: string;
	/** What it does, as the dialog says it. */
	description?: string;
	/** The button of the dialog, and what the toast names: `Purge the cache`. */
	confirmLabel: string;
	/** Only `release.start`'s nightly and summary. */
	params?: ReleaseParams;
	/** Whether its dialog warns in red; true by default for one with a word to type. */
	destructive?: boolean;
}

/** Why the actions of GitHub are closed, as the hub's 503 says it. */
const NO_GITHUB = 'The hub has no GitHub token: the actions GitHub runs are closed.';

class Requests {
	/** The last actions, the latest first. */
	actions = $state<Action[]>([]);
	/** The hub's message when it answered 503 to an action of GitHub: it has no token. */
	github = $state<string | null>(null);

	/** What GET /machine/services tells of the actions: the last ones, and whether the hub may
	 * send those of GitHub, so that their buttons are greyed before any is tried. */
	take(page: Pick<ServicesPage, 'actions' | 'github_actions'>) {
		this.actions = page.actions;
		this.github = page.github_actions ? null : NO_GITHUB;
	}

	async refresh() {
		try {
			this.take(await servicesApi.services());
		} catch {
			// the buttons keep what they knew; the page shown says what failed
		}
	}

	/** Why `kind` cannot be sent now, or null. */
	blocked(kind: ActionKind): string | null {
		return blockedBy(kind, this.actions, this.github);
	}

	/** Asks for the word of a destructive action, then sends; resolves true once the hub took the action. */
	async run(action: ActionAsk): Promise<boolean> {
		const why = this.blocked(action.kind);
		if (why) {
			toast.error('Not now', { description: why });
			return false;
		}
		const word = confirmWord(action.kind, action.target);
		let sent: boolean;
		if (word) {
			sent = await ask({
				title: action.title ?? action.confirmLabel,
				description: action.description ?? '',
				confirmLabel: action.confirmLabel,
				destructive: action.destructive ?? true,
				confirmWord: word,
				run: (typed) => this.send(action, typed)
			});
		} else {
			try {
				await this.send(action);
				sent = true;
			} catch (error) {
				toast.error(action.confirmLabel, { description: messageOf(error) });
				sent = false;
			}
		}
		if (sent) toast.success(`${action.confirmLabel}: asked.`, { description: 'Its state shows in Live.' });
		return sent;
	}

	/** Sends without asking: for a window that asked itself (New release). Throws the hub's
	 * refusal. */
	async send(action: ActionRequest, confirm?: string) {
		try {
			const answer = await requestsApi.send({
				kind: action.kind,
				...(action.target !== undefined ? { target: action.target } : {}),
				...(action.params !== undefined ? { params: action.params } : {}),
				...(confirm !== undefined ? { confirm } : {})
			});
			// shown at once, until the next read of the list tells its state
			if (answer?.id && !this.actions.some((known) => known.id === answer.id))
				this.actions = [
					{
						id: answer.id,
						kind: action.kind,
						target: action.target ?? null,
						state: 'queued',
						by: session.me?.username ?? '',
						at: Math.floor(Date.now() / 1000),
						finished_at: null,
						line: null
					},
					...this.actions
				];
		} catch (error) {
			if (error instanceof ApiError && error.status === 503) this.github = error.message;
			if (error instanceof ApiError && error.status === 409) void this.refresh();
			throw error;
		}
	}
}

export const requests = new Requests();

/** In a page with action buttons: reads the actions as it opens and on each event of `actions`.
 * `load` replaces the read when the page reads GET /machine/services itself. */
export function useRequests(load: () => unknown = () => requests.refresh()) {
	onMount(() => void load());
	onTopics(['actions'], load);
}
