<!--
	The friends, as the game's friends panel shows them (client/src/ui/menus/friends.rs): the field
	that sends a request, the tabs Friends, Requests and Blocked, and a row per player with its dot,
	where it is and what is done most on the row itself; the other actions unfold on the row.
	Joining and inviting stay in the game.
-->
<script lang="ts">
	import {
		acceptFriend,
		ago,
		blockPlayer,
		dotOf,
		dropFriendRequest,
		friendsFor,
		HubError,
		presenceLine,
		removeFriend,
		sendFriendRequest,
		unblockPlayer,
		type Friend,
		type FriendsView
	} from '#lib/account.ts';

	let {
		view,
		failed,
		self,
		reload
	}: {
		/** `null` while the first answer comes. */
		view: FriendsView | null;
		/** Why the last answer did not come, if it did not. */
		failed: string;
		/** The account's own name. */
		self: string;
		reload: () => Promise<void>;
	} = $props();

	type Tab = 'friends' | 'requests' | 'blocked';
	let tab = $state<Tab>('friends');
	let name = $state('');
	let sending = $state(false);
	let message = $state<{ text: string; error: boolean } | null>(null);
	let open = $state<string | null>(null);
	let acting = $state<string | null>(null);

	const online = $derived(view?.friends.filter((f) => f.presence.state !== 'offline') ?? []);
	const offline = $derived(view?.friends.filter((f) => f.presence.state === 'offline') ?? []);
	const requests = $derived((view?.incoming.length ?? 0) + (view?.outgoing.length ?? 0));

	function say(text: string, error = false) {
		message = { text, error };
	}

	function why(e: unknown): string {
		return e instanceof HubError ? e.message : String(e);
	}

	async function add(event: SubmitEvent) {
		event.preventDefault();
		const wanted = name.trim();
		if (!wanted || sending) return;
		if (wanted.toLowerCase() === self.toLowerCase()) {
			say('That is you', true);
			return;
		}
		sending = true;
		message = null;
		try {
			const sent = await sendFriendRequest(wanted);
			name = '';
			say(
				sent.outcome === 'friends'
					? `You and ${sent.player.name} are friends now`
					: `Request sent to ${sent.player.name}`
			);
			await reload();
		} catch (e) {
			say(why(e), true);
		} finally {
			sending = false;
		}
	}

	/** Runs an action of a row, says what it did, and reads the friends again. */
	async function act(key: string, run: () => Promise<void>, done: string) {
		acting = key;
		message = null;
		try {
			await run();
			say(done);
			open = null;
			await reload();
		} catch (e) {
			say(why(e), true);
		} finally {
			acting = null;
		}
	}

	function remove(friend: Friend) {
		if (!confirm(`Remove ${friend.name} from your friends?\n\nYou can send them a request again later.`))
			return;
		act(friend.account, () => removeFriend(friend.account), `${friend.name} is no longer your friend`);
	}

	function block(account: string, who: string) {
		if (
			!confirm(
				`Block ${who}?\n\nThey will no longer be your friend, and cannot send you requests or invites.`
			)
		)
			return;
		act(account, () => blockPlayer(account), `${who} is blocked`);
	}

	function toggle(account: string) {
		open = open === account ? null : account;
	}
</script>

<section class="panel friends" aria-labelledby="friends-title">
	<header class="head">
		<h2 class="section-title" id="friends-title">Friends</h2>
		{#if view}<span class="muted small">{online.length} online</span>{/if}
	</header>

	<form class="add" onsubmit={add}>
		<label class="visually-hidden" for="add-friend">Add a friend</label>
		<input
			id="add-friend"
			class="field"
			bind:value={name}
			placeholder="Add a friend by username"
			autocomplete="off"
			autocapitalize="none"
			spellcheck="false"
			maxlength="32"
		/>
		<button class="btn primary" type="submit" disabled={sending || !name.trim()}>
			{sending ? 'Sending…' : 'Add'}
		</button>
	</form>
	<p class="message small" class:error={message?.error} class:ok={message && !message.error} aria-live="polite">
		{message?.text ?? ''}
	</p>

	<div class="tabs" role="tablist" aria-label="Friends">
		{#each [['friends', view ? `Friends (${view.friends.length})` : 'Friends'], ['requests', requests ? `Requests (${requests})` : 'Requests'], ['blocked', 'Blocked']] as [key, label] (key)}
			<button
				type="button"
				role="tab"
				class="tab"
				id="tab-{key}"
				aria-selected={tab === key}
				aria-controls="list-{key}"
				onclick={() => (tab = key as Tab)}
			>
				{label}
				{#if key === 'requests' && view?.incoming.length}<span class="badge">{view.incoming.length}</span>{/if}
			</button>
		{/each}
	</div>

	<div class="list slot-list" role="tabpanel" id="list-{tab}" aria-labelledby="tab-{tab}">
		{#if !view}
			<p class="empty" class:error={failed}>
				{failed ? `Cannot list your friends: ${failed}` : 'Loading your friends…'}
			</p>
		{:else if tab === 'friends'}
			{#if view.friends.length === 0}
				<div class="empty">
					<strong>No friends yet</strong>
					<p class="muted">Add a friend by their username above: once they accept, you can join each other in the game.</p>
				</div>
			{:else}
				{#each [['Online', online], ['Offline', offline]] as const as [group, members] (group)}
					{#if members.length}
						<h3 class="group">{group}</h3>
						<ul>
							{#each members as friend (friend.account)}
								<li class="row" class:open={open === friend.account}>
									<button
										type="button"
										class="who"
										aria-expanded={open === friend.account}
										onclick={() => toggle(friend.account)}
									>
										<span class="dot {dotOf(friend)}" aria-hidden="true"></span>
										<span class="names">
											<span class="name"
												>{friend.name}{#if friend.level !== undefined}<span class="level"
														>♦{friend.level}</span
													>{/if}</span
											>
											<span class="line muted">{presenceLine(friend.presence)}</span>
										</span>
										<span class="more" aria-hidden="true">{open === friend.account ? '−' : '+'}</span>
									</button>
									{#if open === friend.account}
										<div class="actions">
											<span class="muted small">{friendsFor(friend.friends_for_secs)}</span>
											<span class="buttons">
												<button class="btn small" type="button" disabled={acting === friend.account} onclick={() => remove(friend)}>Remove</button>
												<button class="btn small danger" type="button" disabled={acting === friend.account} onclick={() => block(friend.account, friend.name)}>Block</button>
											</span>
										</div>
									{/if}
								</li>
							{/each}
						</ul>
					{/if}
				{/each}
			{/if}
		{:else if tab === 'requests'}
			{#if requests === 0}
				<div class="empty">
					<strong>No requests</strong>
					<p class="muted">Friend requests show here.</p>
				</div>
			{:else}
				{#if view.incoming.length}
					<h3 class="group">Received</h3>
					<ul>
						{#each view.incoming as request (request.player.account)}
							{@const player = request.player}
							<li class="row">
								<div class="who static">
									<span class="dot online" aria-hidden="true"></span>
									<span class="names">
										<span class="name">{player.name}</span>
										<span class="line muted">Wants to be your friend · {ago(request.sent_secs)}</span>
									</span>
								</div>
								<span class="buttons inline">
									<button class="btn small primary" type="button" disabled={acting === player.account} onclick={() => act(player.account, () => acceptFriend(player.account), `You and ${player.name} are friends now`)}>Accept</button>
									<button class="btn small" type="button" disabled={acting === player.account} onclick={() => act(player.account, () => dropFriendRequest(player.account), `Request of ${player.name} declined`)}>Decline</button>
									<button class="btn small danger" type="button" disabled={acting === player.account} onclick={() => block(player.account, player.name)}>Block</button>
								</span>
							</li>
						{/each}
					</ul>
				{/if}
				{#if view.outgoing.length}
					<h3 class="group">Sent</h3>
					<ul>
						{#each view.outgoing as request (request.player.account)}
							{@const player = request.player}
							<li class="row">
								<div class="who static">
									<span class="dot" aria-hidden="true"></span>
									<span class="names">
										<span class="name">{player.name}</span>
										<span class="line muted">Request sent {ago(request.sent_secs)}</span>
									</span>
								</div>
								<span class="buttons inline">
									<button class="btn small" type="button" disabled={acting === player.account} onclick={() => act(player.account, () => dropFriendRequest(player.account), `Request to ${player.name} cancelled`)}>Cancel</button>
								</span>
							</li>
						{/each}
					</ul>
				{/if}
			{/if}
		{:else if view.blocked.length === 0}
			<div class="empty">
				<strong>Nobody is blocked</strong>
				<p class="muted">A player you block can no longer send you requests or invites.</p>
			</div>
		{:else}
			<ul>
				{#each view.blocked as player (player.account)}
					<li class="row">
						<div class="who static">
							<span class="dot" aria-hidden="true"></span>
							<span class="names">
								<span class="name">{player.name}</span>
								<span class="line muted">Blocked</span>
							</span>
						</div>
						<span class="buttons inline">
							<button class="btn small" type="button" disabled={acting === player.account} onclick={() => act(player.account, () => unblockPlayer(player.account), `${player.name} is no longer blocked`)}>Unblock</button>
						</span>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
	<p class="foot muted small">Join your friends and invite them from the game.</p>
</section>

<style>
	.friends {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
	}
	.add {
		display: flex;
		gap: 8px;
		margin-top: 16px;
	}
	.add .btn {
		flex: none;
		min-width: 88px;
	}
	.message {
		min-height: 1.5em;
		margin: 6px 0 4px;
	}
	.tabs {
		display: flex;
		gap: 4px;
		border-bottom: 2px solid var(--line);
	}
	.tab {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 40px;
		padding: 8px 14px;
		margin-bottom: -2px;
		font: 600 0.92rem/1.2 var(--body);
		color: var(--muted);
		background: none;
		border: 0;
		border-bottom: 2px solid transparent;
		cursor: pointer;
		white-space: nowrap;
	}
	.tab:hover {
		color: var(--text);
	}
	.tab[aria-selected='true'] {
		color: var(--text);
		border-bottom-color: var(--gold);
	}
	.badge {
		min-width: 20px;
		padding: 0 6px;
		font-size: 0.78rem;
		line-height: 20px;
		text-align: center;
		color: var(--ink-on-gold);
		background: var(--gold);
	}
	.list {
		margin-top: 12px;
		min-height: 220px;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 4px;
	}
	.group {
		margin: 14px 0 6px;
		font-family: var(--body);
		font-size: 0.78rem;
		font-weight: 600;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--muted);
	}
	.group:first-child {
		margin-top: 0;
	}
	/* A row of the game's lists: a raised card */
	.row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 12px;
		padding: 0 12px 0 0;
		background: var(--raise);
		box-shadow:
			inset 2px 2px 0 var(--bevel-hi),
			inset -2px -2px 0 var(--bevel-lo);
	}
	.row.open {
		outline: 2px solid var(--gold);
		outline-offset: -2px;
	}
	.who {
		flex: 1 1 220px;
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
		min-height: 56px;
		padding: 8px 0 8px 14px;
		font: inherit;
		color: inherit;
		text-align: left;
		background: none;
		border: 0;
	}
	button.who {
		cursor: pointer;
	}
	.names {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.name {
		font-weight: 600;
		overflow-wrap: anywhere;
	}
	.level {
		margin-left: 8px;
		font-weight: 500;
		font-size: 0.85rem;
		color: var(--teal);
	}
	.line {
		font-size: 0.88rem;
		line-height: 1.35;
	}
	.more {
		margin-left: auto;
		width: 20px;
		font-family: var(--display);
		color: var(--muted);
		text-align: center;
	}
	.actions {
		flex-basis: 100%;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px 12px;
		padding: 0 0 12px 36px;
	}
	.buttons {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.buttons.inline {
		padding: 0 0 0 36px;
		margin-left: auto;
	}
	.row:has(.buttons.inline) {
		padding-bottom: 8px;
	}
	.empty {
		padding: 28px 8px;
		text-align: center;
	}
	.empty p {
		max-width: 44ch;
		margin: 6px auto 0;
	}
	.foot {
		margin: 16px 0 0;
	}
	@media (max-width: 480px) {
		.tab {
			flex: 1 1 auto;
			justify-content: center;
			padding: 8px 6px;
			font-size: 0.86rem;
		}
	}
	@media (min-width: 640px) {
		.buttons.inline {
			padding: 0;
		}
		.row:has(.buttons.inline) {
			padding-bottom: 0;
		}
	}
</style>
