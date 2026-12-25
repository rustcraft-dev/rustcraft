// How a page reads the hub. A page reads again on a live event, a timer or a new period, before
// the last answer came: only the answer of its latest read counts.

import { messageOf } from './api/client.ts';

export class Reader {
	/** Why the latest read failed, or null. */
	error = $state<string | null>(null);
	/** Whether a read is under way; true until the first answer. */
	loading = $state(true);
	#latest = 0;

	/** Reads, then gives the answer to `take`, unless another read started in the meantime. */
	async run<T>(read: () => Promise<T>, take: (value: T) => void) {
		const ticket = ++this.#latest;
		this.loading = true;
		try {
			const value = await read();
			if (ticket !== this.#latest) return;
			take(value);
			this.error = null;
		} catch (failure) {
			if (ticket === this.#latest) this.error = messageOf(failure);
		} finally {
			if (ticket === this.#latest) this.loading = false;
		}
	}
}

/** In a component: reads as it opens, and again when a state `read` uses (before any `await`)
 * changes. The last data stays while the next is read. */
export function useRead<T>(read: () => Promise<T>) {
	const reader = new Reader();
	let data = $state<T | null>(null);
	$effect(() => {
		void reader.run(read, (value) => (data = value));
	});
	return {
		get data() {
			return data;
		},
		get error() {
			return reader.error;
		},
		get loading() {
			return reader.loading;
		}
	};
}
