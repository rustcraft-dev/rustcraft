<!-- The jobs of a run of release.yml or nightly.yml, one bar each: done, failed, running (with
     its time so far), or waiting. GitHub tells no share of a job, so a running bar only says
     that it runs. -->
<script lang="ts">
	import type { RunJob } from '#lib/api/forge.ts';
	import { duration } from '#lib/api/machine.ts';

	let { jobs, now }: { jobs: RunJob[]; now: number } = $props();

	function phase(job: RunJob): 'done' | 'failed' | 'running' | 'waits' | 'skipped' | 'cancelled' {
		if (job.state === 'success') return 'done';
		if (job.state === 'failure') return 'failed';
		if (job.state === 'cancelled') return 'cancelled';
		if (job.state === 'skipped') return 'skipped';
		return job.started_at === null ? 'waits' : 'running';
	}

	function took(job: RunJob): string {
		const p = phase(job);
		if (job.started_at === null) return p === 'skipped' ? 'not in this run' : p;
		const end = job.completed_at ?? now;
		const time = duration(Math.max(0, end - job.started_at));
		return p === 'running' ? `running · ${time}` : `${p === 'done' ? '' : `${p} · `}${time}`;
	}
</script>

{#if jobs.length === 0}
	<p class="muted waits">GitHub has not started its jobs yet.</p>
{:else}
	<ol class="jobs" aria-label="Jobs">
		{#each jobs as job (job.name)}
			{@const p = phase(job)}
			<li data-phase={p}>
				{#if job.url}<a class="name" href={job.url} target="_blank" rel="noreferrer">{job.name}</a>{:else}<span class="name"
						>{job.name}</span
					>{/if}
				<span class="bar" aria-hidden="true"><span class="fill"></span></span>
				<span class="took">{took(job)}</span>
			</li>
		{/each}
	</ol>
{/if}

<style>
	.jobs {
		display: grid;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.jobs li {
		display: grid;
		grid-template-columns: minmax(90px, 220px) minmax(0, 1fr) minmax(90px, 150px);
		gap: 12px;
		align-items: center;
		font-size: 13px;
	}
	.name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.bar {
		height: 9px;
		background: var(--side);
		border: 1px solid var(--line-soft);
	}
	.fill {
		display: block;
		height: 100%;
		width: 0;
	}
	[data-phase='done'] .fill {
		width: 100%;
		background: var(--ok-dot);
	}
	[data-phase='failed'] .fill {
		width: 100%;
		background: var(--danger);
	}
	[data-phase='cancelled'] .fill {
		width: 100%;
		background: var(--warn);
	}
	[data-phase='running'] .fill {
		width: 100%;
		background: var(--accent);
		opacity: 0.55;
	}
	[data-phase='skipped'] .took,
	[data-phase='waits'] .took,
	.took {
		color: var(--faint);
	}
	[data-phase='failed'] .took {
		color: var(--danger);
	}
	.waits {
		margin: 0;
	}
	@media (max-width: 640px) {
		.jobs li {
			grid-template-columns: minmax(0, 1fr) 90px;
		}
		.bar {
			grid-column: 1 / -1;
			grid-row: 2;
		}
	}
</style>
