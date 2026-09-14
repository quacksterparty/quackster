<script lang="ts">
	import Modal from '$lib/components/Modal.svelte';
	import Button from '$lib/components/Button.svelte';
	import { pool } from '$lib/data/pool.svelte';
	import { listGamemodes, type ModeId } from '$lib/gamemodes';
	import type { CurateDraft } from '$lib/wire';

	let {
		open = $bindable(false),
		draftId,
		onChangeMode
	}: {
		open: boolean;
		draftId: string;
		/** Returns true if the mode was applied, false if the curator cancelled. */
		onChangeMode: (next: ModeId) => boolean;
	} = $props();

	const draft = $derived(pool.getDraft(draftId));

	// Local working copy so the form stays interactive while typing — only the
	// Save click pushes it into the store (and marks dirty).
	let form = $state({
		title: '',
		description: '',
		language: 'en' as 'de' | 'en',
		audience: 'family' as CurateDraft['audience'],
		mode: 'grid_quiz' as CurateDraft['board']['mode']
	});

	$effect(() => {
		// Re-seed whenever a different draft is loaded or the dialog reopens.
		// Only fire when `open` flips so we don't clobber unsaved typing.
		if (open && draft) {
			form.title = draft.title;
			form.description = draft.description ?? '';
			form.language = draft.language;
			form.audience = draft.audience;
			form.mode = draft.board.mode;
		}
	});

	function save() {
		if (!draft) return;
		// Mode change first — wipes the board, so the confirm lives in the parent.
		if (form.mode !== draft.board.mode) {
			const ok = onChangeMode(form.mode as ModeId);
			if (!ok) {
				// Curator cancelled the wipe confirm — snap our local mode back
				// so the form doesn't lie about what the store has.
				form.mode = draft.board.mode;
				return;
			}
		}
		pool.updateDraft(draftId, {
			title: form.title.trim() || draft.title,
			description: form.description.trim(),
			language: form.language,
			audience: form.audience
		});
		open = false;
	}
</script>

<Modal
	bind:open
	title={draft ? `Edit quiz — ${draft.title}` : 'Edit quiz'}
	description="Title, description, default language, and intended audience."
>
	{#if !draft}
		<p class="muted">No quiz selected.</p>
	{:else}
		<div class="form">
			<label class="field">
				<span>Title</span>
				<input class="input" type="text" bind:value={form.title} required />
			</label>
			<label class="field">
				<span>Description</span>
				<textarea class="input textarea" rows="3" bind:value={form.description}></textarea>
			</label>
			<label class="field">
				<span>Gamemode</span>
				<select class="input" bind:value={form.mode}>
					{#each listGamemodes() as g (g.id)}
						<option value={g.id}>{g.title}</option>
					{/each}
				</select>
			</label>
			<div class="row">
				<label class="field">
					<span>Default language</span>
					<select class="input" bind:value={form.language}>
						<option value="en">English</option>
						<option value="de">Deutsch</option>
					</select>
				</label>
				<label class="field">
					<span>Audience</span>
					<select class="input" bind:value={form.audience}>
						<option value="kids">Kids</option>
						<option value="family">Family</option>
						<option value="adult">Adult</option>
						<option value="expert">Expert</option>
					</select>
				</label>
			</div>
			<div class="actions">
				<Button variant="primary" onclick={save}>Save</Button>
				<Button variant="ghost" onclick={() => (open = false)}>Cancel</Button>
			</div>
		</div>
	{/if}
</Modal>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}
	.field {
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: calc(0.85rem * var(--font-scale));
		color: var(--color-text-muted);
	}
	.input {
		padding: var(--space-2);
		border: var(--border-width) var(--border-style) var(--border-color);
		border-radius: var(--radius-sm);
		background: var(--bg-primary);
		color: var(--color-text);
		font-family: var(--font-body);
		font-size: calc(0.9rem * var(--font-scale));
	}
	.input:focus {
		outline: 2px solid var(--color-primary);
		outline-offset: -1px;
	}
	.textarea {
		resize: vertical;
		min-height: 4rem;
	}
	.row {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: var(--space-3);
	}
	.actions {
		display: flex;
		gap: var(--space-2);
		justify-content: flex-end;
	}
	.muted {
		color: var(--color-text-muted);
	}
</style>
