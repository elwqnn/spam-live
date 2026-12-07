<script lang="ts">
	import { cn } from '#ui/utils.js';
	import { bench } from '#ui/bench.svelte.js';
	import { m } from '$paraglide/messages.js';

	let {
		value = $bindable(),
		min,
		max,
		axis,
		sign,
		class: className
	}: {
		value: number;
		min: number;
		max: number;
		axis: 'x' | 'y';
		sign: 1 | -1;
		class?: string;
	} = $props();

	let from: { at: number; value: number } | null = null;

	const fit = (next: number) => Math.round(Math.max(min, Math.min(max, next)));
	const now = $derived(fit(value));
	const set = (next: number) => (value = fit(next));
	const at = (e: PointerEvent) => (axis === 'x' ? e.clientX : e.clientY);

	function down(e: PointerEvent & { currentTarget: HTMLElement }) {
		if (e.button) return;
		e.preventDefault();
		e.currentTarget.setPointerCapture(e.pointerId);
		from = { at: at(e), value: now };
		bench.drag = true;
	}

	function move(e: PointerEvent) {
		if (from) set(from.value + sign * (at(e) - from.at));
	}

	function up() {
		from = null;
		bench.drag = false;
	}

	function key(e: KeyboardEvent) {
		const step = { ArrowLeft: -16, ArrowUp: -16, ArrowRight: 16, ArrowDown: 16 }[e.key];
		if (!step || (axis === 'x') !== /Left|Right/.test(e.key)) return;
		e.preventDefault();
		set(now + sign * step);
	}
</script>

<div
	role="slider"
	tabindex="0"
	aria-label={m.bench_resize()}
	aria-orientation={axis === 'x' ? 'vertical' : 'horizontal'}
	aria-valuenow={now}
	aria-valuemin={min}
	aria-valuemax={max}
	class={cn(
		'fixed z-30 touch-none transition-colors outline-none hover:bg-foreground/15 focus-visible:bg-ring active:bg-foreground/25',
		axis === 'x' ? 'w-1.5 cursor-col-resize' : 'h-1.5 cursor-row-resize',
		className
	)}
	onpointerdown={down}
	onpointermove={move}
	onpointerup={up}
	onpointercancel={up}
	onkeydown={key}
></div>
