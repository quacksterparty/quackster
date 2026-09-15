<script lang="ts">
	import QRCode from 'qrcode';
	import { m } from '$lib/paraglide/messages';
	import { room } from '$lib/room.svelte';

	let svg = $state('');
	let open = $state(false);

	const code = $derived(room.code);
	const url = $derived(code ? `${window.location.origin}/room/${code}` : '');

	$effect(() => {
		if (!url) {
			svg = '';
			return;
		}
		void QRCode.toString(url, {
			type: 'svg',
			margin: 1,
			width: 240,
			color: { dark: '#000000', light: '#ffffff' }
		}).then((s) => (svg = s));
	});
</script>

{#if code}
	<button
		class="bits-icon-btn"
		aria-label={m.room_share()}
		aria-pressed={open}
		onclick={() => (open = !open)}
	>
		<svg
			class="icon"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="2"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			<rect x="3" y="3" width="7" height="7" rx="1" />
			<rect x="14" y="3" width="7" height="7" rx="1" />
			<rect x="3" y="14" width="7" height="7" rx="1" />
			<line x1="14" y1="14" x2="14" y2="17" />
			<line x1="14" y1="20" x2="17" y2="20" />
			<line x1="20" y1="14" x2="20" y2="20" />
			<line x1="17" y1="14" x2="20" y2="14" />
			<line x1="17" y1="17" x2="20" y2="17" />
		</svg>
	</button>

	{#if open}
		<div class="qr-panel">
			{#if svg}
				<!-- eslint-disable-next-line svelte/no-at-html-tags -->
				{@html svg}
			{/if}
		</div>
	{/if}
{/if}

<style>
	.qr-panel {
		position: fixed;
		top: 5rem;
		left: var(--space-3);
		z-index: 60;
		padding: var(--space-2);
		background: #ffffff;
		border-radius: var(--radius-md);
		box-shadow: var(--shadow-lg);
		animation: bits-qr-in var(--duration-fast) var(--easing);
	}
	.qr-panel :global(svg) {
		display: block;
		width: 12rem;
		height: 12rem;
	}
	@keyframes bits-qr-in {
		from {
			opacity: 0;
			transform: translateY(-4px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}
</style>