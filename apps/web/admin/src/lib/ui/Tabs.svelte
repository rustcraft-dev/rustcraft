<!-- Tabs: a tablist of buttons (arrows, Home and End move between them) and the panel of the
     chosen one, which `children` draws from the tab's id.

     <Tabs label="Official server" tabs={[{ id: 'live', label: 'Live' }, …]} bind:value={tab}>
       {#snippet children(id)}{#if id === 'live'}…{/if}{/snippet}
     </Tabs> -->
<script lang="ts" module>
	export interface TabItem {
		id: string;
		label: string;
		/** A number after the label, muted. */
		count?: number;
	}
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';

	let uid = $props.id();

	let {
		tabs,
		value = $bindable(),
		label,
		color = 'var(--accent)',
		onchange,
		children
	}: {
		tabs: TabItem[];
		/** The id of the chosen tab; the first when none. */
		value?: string;
		/** The accessible name of the tablist. */
		label: string;
		/** The line under the chosen tab: the accent, as everywhere in Braise. */
		color?: string;
		onchange?: (id: string) => void;
		children?: Snippet<[string]>;
	} = $props();

	const active = $derived(tabs.some((tab) => tab.id === value) ? value! : (tabs[0]?.id ?? ''));
	const buttons: HTMLButtonElement[] = $state([]);

	function pick(id: string) {
		value = id;
		onchange?.(id);
	}

	function onkeydown(event: KeyboardEvent, index: number) {
		const last = tabs.length - 1;
		const next =
			event.key === 'ArrowRight'
				? index === last ? 0 : index + 1
				: event.key === 'ArrowLeft'
					? index === 0 ? last : index - 1
					: event.key === 'Home'
						? 0
						: event.key === 'End'
							? last
							: null;
		if (next === null) return;
		event.preventDefault();
		pick(tabs[next].id);
		buttons[next]?.focus();
	}
</script>

<div class="tablist" role="tablist" aria-label={label} style:--tab-line={color}>
	{#each tabs as tab, index (tab.id)}
		<button
			bind:this={buttons[index]}
			type="button"
			role="tab"
			id="{uid}-tab-{tab.id}"
			aria-selected={tab.id === active}
			aria-controls="{uid}-panel"
			tabindex={tab.id === active ? 0 : -1}
			onclick={() => pick(tab.id)}
			onkeydown={(event) => onkeydown(event, index)}
			>{tab.label}{#if tab.count !== undefined}<span class="count">{tab.count}</span>{/if}</button
		>
	{/each}
</div>
{#if children}
	<div role="tabpanel" id="{uid}-panel" aria-labelledby="{uid}-tab-{active}" class="tabpanel">
		{@render children(active)}
	</div>
{/if}

<style>
	/* The tabs of Braise, as in the launcher and the site: RustCraft Regular, underlined in orange */
	.tablist {
		display: flex;
		flex-wrap: wrap;
		gap: 0 28px;
		border-bottom: 1px solid var(--line-soft);
	}
	button {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 40px;
		padding: 3px 2px 0;
		border: 0;
		border-bottom: 3px solid transparent;
		margin-bottom: -1px;
		background: transparent;
		color: var(--fg-2);
		font: 400 1rem var(--display);
		white-space: nowrap;
		cursor: pointer;
	}
	button:hover {
		color: var(--fg-strong);
		border-bottom-color: var(--line);
	}
	button[aria-selected='true'] {
		border-bottom-color: var(--tab-line);
		color: var(--fg-strong);
	}
	.count {
		color: var(--faint);
		font: 0.75rem var(--body);
	}
	.tabpanel {
		display: flex;
		flex-direction: column;
		gap: 20px;
		outline: none;
	}
</style>
