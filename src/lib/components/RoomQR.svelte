<script lang="ts">
	import QRCode from 'qrcode';
	import { m } from '$lib/paraglide/messages';
	import { room } from '$lib/room.svelte';

	const MIN_SIZE = 6;
	const MAX_SIZE = 90;

	let svg = $state('');
	let open = $state(false);
	let pos = $state({ x: 12, y: 80 });
	let size = $state(12);
	let dragging = $state(false);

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

	let dragStart: { pointerX: number; pointerY: number; posX: number; posY: number } | null = null;
	let resizeStart: { pointerX: number; pointerY: number; size: number } | null = null;

	function clampPosition(x: number, y: number, width: number, height: number) {
		const maxX = window.innerWidth - width;
		const maxY = window.innerHeight - height;
		return {
			x: Math.max(0, Math.min(maxX, x)),
			y: Math.max(0, Math.min(maxY, y))
		};
	}

	function clampSize(value: number) {
		return Math.max(MIN_SIZE, Math.min(MAX_SIZE, value));
	}

	function onPointerDown(event: PointerEvent) {
		if (event.button !== 0 && event.pointerType === 'mouse') return;
		const target = event.currentTarget as HTMLElement;
		target.setPointerCapture(event.pointerId);
		dragStart = {
			pointerX: event.clientX,
			pointerY: event.clientY,
			posX: pos.x,
			posY: pos.y
		};
		dragging = true;
	}

	function onPointerMove(event: PointerEvent) {
		if (!dragStart) return;
		const target = event.currentTarget as HTMLElement;
		const rect = target.getBoundingClientRect();
		pos = clampPosition(
			dragStart.posX + (event.clientX - dragStart.pointerX),
			dragStart.posY + (event.clientY - dragStart.pointerY),
			rect.width,
			rect.height
		);
	}

	function onPointerUp(event: PointerEvent) {
		const target = event.currentTarget as HTMLElement;
		if (target.hasPointerCapture(event.pointerId)) target.releasePointerCapture(event.pointerId);
		dragStart = null;
		dragging = false;
	}

	function onResizeDown(event: PointerEvent) {
		if (event.button !== 0 && event.pointerType === 'mouse') return;
		event.stopPropagation();
		const target = event.currentTarget as HTMLElement;
		target.setPointerCapture(event.pointerId);
		resizeStart = { pointerX: event.clientX, pointerY: event.clientY, size: size };
		dragging = true;
	}

	function onResizeMove(event: PointerEvent) {
		if (!resizeStart) return;
		const delta = Math.max(event.clientX - resizeStart.pointerX, event.clientY - resizeStart.pointerY);
		// delta is in px; size is in rem (assume 16px root font)
		size = clampSize(resizeStart.size + delta / 16);
	}

	function onResizeUp(event: PointerEvent) {
		const target = event.currentTarget as HTMLElement;
		if (target.hasPointerCapture(event.pointerId)) target.releasePointerCapture(event.pointerId);
		resizeStart = null;
		dragging = false;
	}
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
			{#if open}<line x1="1" y1="23" x2="23" y2="1" stroke-width="2.5" />{/if}
		</svg>
	</button>

	{#if open}
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div
			class="qr-panel"
			class:dragging
			style="left: {pos.x}px; top: {pos.y}px; width: {size}rem; height: {size}rem;"
			onpointerdown={onPointerDown}
			onpointermove={onPointerMove}
			onpointerup={onPointerUp}
			onpointercancel={onPointerUp}
		>
			{#if svg}
				<!-- eslint-disable-next-line svelte/no-at-html-tags -->
				{@html svg}
			{/if}
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="resize-handle"
				aria-hidden="true"
				onpointerdown={onResizeDown}
				onpointermove={onResizeMove}
				onpointerup={onResizeUp}
				onpointercancel={onResizeUp}
			></div>
		</div>
	{/if}
{/if}

<style>
	.qr-panel {
		position: fixed;
		z-index: 60;
		padding: var(--space-2);
		background: #ffffff;
		border-radius: var(--radius-md);
		box-shadow: var(--shadow-lg);
		cursor: grab;
		touch-action: none;
		animation: bits-qr-in var(--duration-fast) var(--easing);
	}
	.qr-panel.dragging {
		cursor: grabbing;
	}
	.qr-panel :global(svg) {
		display: block;
		width: 100%;
		height: 100%;
		pointer-events: none;
	}
	.resize-handle {
		position: absolute;
		bottom: 0;
		right: 0;
		width: 1rem;
		height: 1rem;
		cursor: nwse-resize;
		touch-action: none;
		background: linear-gradient(
			135deg,
			transparent 50%,
			var(--color-text-muted) 50%,
			var(--color-text-muted) 60%,
			transparent 60%,
			transparent 70%,
			var(--color-text-muted) 70%,
			var(--color-text-muted) 80%,
			transparent 80%
		);
		opacity: 0.5;
	}
	.resize-handle:hover {
		opacity: 0.8;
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