<script lang="ts">
	import Modal from '$lib/components/Modal.svelte';
	import Button from '$lib/components/Button.svelte';
	import { pool } from '$lib/data/pool.svelte';
	import { toast } from '$lib/toast.svelte';
	import type { BoardFilter } from '$lib/wire';

	let {
		open = $bindable(false),
		draftId,
		categoryIdx
	}: {
		open: boolean;
		draftId: string;
		categoryIdx: number | null;
	} = $props();

	const draft = $derived(pool.getDraft(draftId));
	const cat = $derived(
		draft && draft.board.mode === 'grid_quiz' && categoryIdx !== null
			? draft.board.categories[categoryIdx] ?? null
			: null
	);
	const filter = $derived<BoardFilter | null>(cat?.filter ?? null);
	const packRef = $derived<string | null>(cat?.pack_ref ?? null);
	const randomize = $derived<boolean>(cat?.randomize ?? false);

	const matched = $derived(filter ? pool.resolveFilter(filter) : []);
	const matchedCount = $derived(matched.length);
	const emptyCells = $derived(
		cat ? Object.values(cat.questions).filter((c) => c === null).length : 0
	);

	function materialize() {
		if (categoryIdx === null) return;
		const filled = pool.materializeCategory(draftId, categoryIdx);
		toast.success(
			`Materialized ${filled} question${filled === 1 ? '' : 's'} from filter`
		);
		open = false;
	}

	function clearFilter() {
		if (categoryIdx === null) return;
		pool.clearFilter(draftId, categoryIdx);
		toast.success('Filter cleared — column is now directly editable');
		open = false;
	}

	function toggleRandomize(e: Event) {
		if (categoryIdx === null) return;
		pool.setCategoryRandomize(draftId, categoryIdx, (e.target as HTMLInputElement).checked);
	}

	function fmtList(arr: string[] | undefined): string {
		if (!arr || arr.length === 0) return '—';
		return arr.join(', ');
	}
</script>

<Modal
	bind:open
	title={cat ? `Filter · ${cat.name}` : 'Filter'}
	description="Cells in this column are driven by a filter or pack source. Materialize to resolve into explicit cells, or clear to keep the column as direct edits."
>
	{#if !cat}
		<p class="muted">No category selected.</p>
	{:else}
		<section class="block">
			<h4>Source</h4>
			<dl class="meta">
				<dt>Pack ref</dt>
				<dd>{packRef ?? '—'}</dd>
				<dt>Filter · tags_all</dt>
				<dd><code>{fmtList(filter?.tags_all)}</code></dd>
				<dt>Filter · tags_any</dt>
				<dd><code>{fmtList(filter?.tags_any)}</code></dd>
				<dt>Filter · tags_none</dt>
				<dd><code>{fmtList(filter?.tags_none)}</code></dd>
				<dt>Filter · kinds</dt>
				<dd><code>{fmtList(filter?.kinds)}</code></dd>
				<dt>Filter · limit</dt>
				<dd>{filter?.limit ?? '—'}</dd>
			</dl>
			<p class="hint">
				Pool has <strong>{matchedCount}</strong> matching question{matchedCount === 1 ? '' : 's'};
				<strong>{emptyCells}</strong> empty cell{emptyCells === 1 ? '' : 's'} in this column.
			</p>
		</section>

		<section class="block">
			<h4>Resolution</h4>
			<label class="toggle">
				<input
					type="checkbox"
					checked={randomize}
					onchange={toggleRandomize}
					disabled={!(cat.pack_ref || cat.filter)}
				/>
				<span>
					<strong>Randomize at runtime</strong>
					<small>
						When on, the filter/pack is written to YAML and the backend picks random matching
						questions per session. When off, the filter is curate-only metadata and is stripped
						on save — use Materialize to replace it with explicit cells.
					</small>
				</span>
			</label>
		</section>

		<section class="actions">
			<Button variant="primary" onclick={materialize} disabled={matchedCount === 0 && !packRef}>
				Materialize
			</Button>
			<Button variant="ghost" onclick={clearFilter}>Clear filter</Button>
		</section>

		{#if packRef}
			<p class="warn">
				⚠ Pack_ref resolution requires the backend; Materialize only resolves local filters.
				Cells stay empty until the backend exposes pack-by-id lookup.
			</p>
		{/if}
	{/if}
</Modal>

<style>
	.block {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}
	h4 {
		margin: 0;
		font-family: var(--font-body);
		font-size: calc(0.7rem * var(--font-scale));
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--color-text-muted);
	}
	dl.meta {
		margin: 0;
		display: grid;
		grid-template-columns: max-content 1fr;
		gap: 4px var(--space-3);
		font-size: calc(0.85rem * var(--font-scale));
	}
	dl.meta dt {
		color: var(--color-text-muted);
	}
	dl.meta dd {
		margin: 0;
		font-family: var(--font-mono);
	}
	dl.meta code {
		background: var(--bg-primary);
		padding: 1px 6px;
		border-radius: var(--radius-sm);
	}
	.hint {
		margin: 0;
		color: var(--color-text-muted);
		font-size: calc(0.85rem * var(--font-scale));
	}
	.toggle {
		display: flex;
		gap: var(--space-2);
		align-items: flex-start;
		cursor: pointer;
	}
	.toggle small {
		display: block;
		color: var(--color-text-muted);
		margin-top: 4px;
		font-size: calc(0.8rem * var(--font-scale));
	}
	.actions {
		display: flex;
		gap: var(--space-2);
	}
	.warn {
		margin: 0;
		padding: var(--space-2);
		background: color-mix(in srgb, var(--color-warning) 15%, transparent);
		border-radius: var(--radius-sm);
		font-size: calc(0.8rem * var(--font-scale));
	}
	.muted {
		color: var(--color-text-muted);
	}
</style>
