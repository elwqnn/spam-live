<script lang="ts">
	import { onMount } from 'svelte';
	import { art } from '#lib';
	import Material from '@spam-live/ui/components/Material.svelte';
	import TitleRow from '@spam-live/ui/components/TitleRow.svelte';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import {
		NativeSelect,
		NativeSelectOption
	} from '@spam-live/ui/components/ui/native-select/index.js';
	import { DEFAULTS, still, type Look } from '@spam-live/ui/material.js';
	import type { Palette } from '@spam-live/ui/palette.js';

	type Field = 'cell' | 'levels' | 'weight' | 'speed' | 'seed';
	type Range = [min: number, max: number, step: number];
	type Format = 'band' | 'tile' | 'card';

	const CARDS = [
		['e171ded2-11e9-49bd-b33c-82534a3a9a8b', 'Fanure', 'nature'],
		['deeea38b-08f6-4e26-a3fd-db6b6dabffea', 'Floating Poison Gas', 'shadow'],
		['5bcae05c-1336-4123-99cc-f38f384f7649', 'Pyrokinetic Sorceress', 'fire'],
		['a285ecdc-1309-43c6-a625-1ea752b7b735', 'Toad of the Stars', 'light']
	] as const;
	const ELEMENTS = ['fire', 'water', 'nature', 'earth', 'shadow', 'light', 'divine'];
	const SIZES: Record<Format, [number, number]> = {
		band: [1440, 320],
		tile: [600, 600],
		card: [358, 512]
	};
	const SEEDS = { dither: 2, contour: 2, engrave: 4, halftone: 4, blueprint: 11 };
	const SPEED: Range = [0, 6, 0.1];
	const SEED: Range = [0, 60, 1];
	const KINDS = [
		{
			kind: 'dither',
			role: 'Hero surfaces: deck and card header, home hero, recap.',
			ranges: { cell: [1, 8, 1], levels: [1, 6, 1], weight: [0.4, 1.6, 0.05] }
		},
		{
			kind: 'contour',
			role: 'Page headers, primary buttons, selected nav item.',
			ranges: { cell: [0, 96, 8], levels: [8, 96, 4], weight: [0.5, 3, 0.25] }
		},
		{
			kind: 'engrave',
			role: 'Trial: headers of deck and card pages, over the field or the card art.',
			ranges: { cell: [3, 14, 0.5], levels: [1, 2, 1], weight: [0.3, 1.6, 0.05] }
		},
		{
			kind: 'halftone',
			role: 'Trial: card art only.',
			ranges: { cell: [3, 12, 0.5], levels: [1, 2, 1], weight: [0.4, 1.4, 0.05] }
		},
		{
			kind: 'blueprint',
			role: 'Plot areas, range bars, measure ticks, loading and empty states.',
			ranges: { cell: [4, 16, 4], levels: [0, 2, 1], weight: [1, 3, 1] }
		}
	] as const;

	type Kind = (typeof KINDS)[number]['kind'];

	let element = $state('fire');
	let looks = $state(
		Object.fromEntries(
			KINDS.map(({ kind }) => [kind, { ...DEFAULTS[kind], weight: 1, speed: 1, seed: SEEDS[kind] }])
		) as Record<Kind, Record<Field, number>>
	);
	let trial = $state({ cell: 4, weight: 1, seed: 1 });
	let stats = $state({ calls: 0, peak: 0 });
	const shown: Partial<Record<string, Material>> = $state({});

	const palettes: [name: string, value: Palette, label: string][] = $derived([
		['brand', 'brand', 'Brand'],
		['deck', CARDS.map(([, , name]) => name), 'Deck'],
		[element, [element], 'Element'],
		['win', 'win', 'Win'],
		['loss', 'loss', 'Loss']
	]);

	onMount(() => {
		const request = window.requestAnimationFrame;
		let calls = 0;
		let peak = 0;
		window.requestAnimationFrame = (run) =>
			request.call(window, (now) => {
				const from = performance.now();
				run(now);
				calls += 1;
				peak = Math.max(peak, performance.now() - from);
			});
		const timer = setInterval(() => {
			stats = { calls, peak };
			calls = peak = 0;
		}, 1000);
		return () => {
			clearInterval(timer);
			window.requestAnimationFrame = request;
		};
	});

	async function save(look: Look, name: string, format: Format) {
		const canvas = await still(look, ...SIZES[format]);
		const blob = await new Promise<Blob | null>((done) =>
			canvas ? canvas.toBlob(done) : done(null)
		);
		if (!blob) return;
		const link = document.createElement('a');
		link.href = URL.createObjectURL(blob);
		link.download = `${look.kind}-${name}${format === 'card' ? '' : `-${format}`}.png`;
		link.click();
		URL.revokeObjectURL(link.href);
	}

	function burst(prefix: string) {
		for (const [key, material] of Object.entries(shown))
			if (key.startsWith(prefix)) material?.burst();
	}
</script>

<svelte:head>
	<title>Lab · SPAM.live</title>
	<meta name="robots" content="noindex" />
</svelte:head>

{#snippet slider(
	label: string,
	[min, max, step]: Range,
	value: number,
	set: (value: number) => void
)}
	<label class="grid w-28 gap-1">
		<span class="flex justify-between text-xs text-muted-foreground"
			>{label}<output class="tabular-nums">{value}</output></span
		>
		<input
			type="range"
			class="h-4 w-full accent-primary"
			{min}
			{max}
			{step}
			{value}
			oninput={(e) => set(e.currentTarget.valueAsNumber)}
		/>
	</label>
{/snippet}

{#snippet cell(look: Look, name: string, label: string, format: Format, id = '')}
	<div
		class={[
			'relative isolate flex items-end overflow-hidden p-(--gutter)',
			format === 'card' ? 'aspect-716/1024' : 'h-80'
		]}
		role="group"
		aria-label="{look.kind}, {label}, {format}"
	>
		<Material bind:this={shown[id || `${look.kind} ${name} ${format}`]} {...look} />
		<div class="grid gap-1">
			{#if format === 'band'}
				<p class="eyebrow text-muted-foreground">{look.kind}</p>
				<p class="font-heading text-4xl font-normal tracking-tight">{label}</p>
				<p class="text-sm text-muted-foreground tabular-nums">1440 x 320</p>
			{:else}
				<p class="rounded-xs bg-background px-1.5 eyebrow text-muted-foreground">{label}</p>
			{/if}
		</div>
		<Button
			variant="outline"
			size="xs"
			class="absolute top-3 right-3 bg-background"
			onclick={() => save(look, name, format)}>Save PNG</Button
		>
	</div>
{/snippet}

<TitleRow class="flex flex-wrap items-end justify-between gap-4 row">
	<div class="grid gap-2">
		<h1 class="font-heading text-3xl font-normal tracking-tight sm:text-4xl">Material lab</h1>
		<p class="max-w-2xl text-muted-foreground">
			Each material is static. It moves while the pointer is on its cell, while its parent has the
			keyboard focus, and for 1.2 s after a burst.
		</p>
	</div>
	<dl class="flex gap-8 tabular-nums">
		<div class="grid gap-0.5">
			<dt class="eyebrow text-muted-foreground">Frame time</dt>
			<dd class="text-2xl" data-readout="peak">{stats.peak.toFixed(1)} ms</dd>
		</div>
		<div class="grid gap-0.5">
			<dt class="eyebrow text-muted-foreground">rAF callbacks per second</dt>
			<dd class="text-2xl" data-readout="calls">{stats.calls}</dd>
		</div>
	</dl>
</TitleRow>

<div class="flex flex-wrap items-center gap-x-6 gap-y-3 px-(--gutter) py-3">
	<label class="flex items-center gap-2 text-sm text-muted-foreground">
		Element
		<NativeSelect size="sm" bind:value={element}>
			{#each ELEMENTS as name (name)}<NativeSelectOption value={name}>{name}</NativeSelectOption
				>{/each}
		</NativeSelect>
	</label>
	<Button size="sm" onclick={() => burst('')}>Burst all</Button>
</div>

{#each KINDS as { kind, role, ranges } (kind)}
	{@const look = looks[kind]}
	<section aria-labelledby="lab-{kind}">
		<div class="flex flex-wrap items-end justify-between gap-x-8 gap-y-4 px-(--gutter) py-6">
			<div class="grid gap-1">
				<h2 id="lab-{kind}" class="font-heading text-2xl font-normal tracking-tight capitalize">
					{kind}
				</h2>
				<p class="text-sm text-muted-foreground">{role}</p>
			</div>
			<div class="flex flex-wrap items-end gap-x-4 gap-y-3">
				{#each Object.entries({ ...ranges, speed: SPEED, seed: SEED }) as [field, range] (field)}
					{@render slider(
						field,
						range as Range,
						look[field as Field],
						(value) => (look[field as Field] = value)
					)}
				{/each}
				<Button variant="outline" size="sm" onclick={() => burst(kind)}>Burst</Button>
			</div>
		</div>
		<div class="band border-y" aria-hidden="true"></div>
		<div class="divide-y">
			{#each palettes as [name, palette, label] (name)}
				<div class="grid lg:grid-cols-[minmax(0,1fr)_20rem] lg:divide-x [&>*+*]:max-lg:border-t">
					{@render cell({ kind, palette, flat: 'left', ...look }, name, label, 'band')}
					{@render cell({ kind, palette, flat: 'bottom', ...look }, name, label, 'tile')}
				</div>
			{/each}
			{#if kind === 'blueprint'}
				<div class="grid lg:grid-cols-[minmax(0,1fr)_20rem] lg:divide-x [&>*+*]:max-lg:border-t">
					{@render cell(
						{ kind, flat: 'left', moire: true, ...look },
						'moire-brand',
						'Moire',
						'band'
					)}
					{@render cell({ kind, moire: true, ...look }, 'moire-brand', 'Moire', 'tile')}
				</div>
			{/if}
		</div>
	</section>
{/each}

<section aria-labelledby="lab-buttons">
	<h2 id="lab-buttons" class="section-head font-heading text-2xl font-normal tracking-tight">
		Buttons
	</h2>
	<div class="flex flex-wrap items-center gap-3 px-(--gutter) pt-4 pb-8">
		<Button size="xs">Extra small</Button>
		<Button size="sm">Small</Button>
		<Button>Download the app</Button>
		<Button size="lg">Open the app</Button>
		<Button size="lg" variant="outline">Outline</Button>
		<Button size="lg" variant="secondary" class="relative isolate overflow-hidden">
			<Material kind="contour" levels={64} cell={0} class="opacity-40" />Contour
		</Button>
		<Button size="lg" variant="secondary" class="relative isolate overflow-hidden">
			<Material kind="dither" seed={4} class="opacity-60" /><span
				class="rounded-xs bg-secondary px-2">Dither</span
			>
		</Button>
		<Button size="lg" variant="outline" disabled class="hatch">Disabled</Button>
	</div>
</section>

<section aria-labelledby="lab-art">
	<div class="flex flex-wrap items-end justify-between gap-x-8 gap-y-4 px-(--gutter) py-6">
		<div class="grid gap-1">
			<h2 id="lab-art" class="font-heading text-2xl font-normal tracking-tight">Card art</h2>
			<p class="text-sm text-muted-foreground">
				Trial. The art belongs to Ticroco. It stays on this branch.
			</p>
		</div>
		<div class="flex flex-wrap items-end gap-x-4 gap-y-3">
			{@render slider('cell', [3, 12, 0.5], trial.cell, (value) => (trial.cell = value))}
			{@render slider('weight', [0.4, 1.4, 0.05], trial.weight, (value) => (trial.weight = value))}
			{@render slider('seed', SEED, trial.seed, (value) => (trial.seed = value))}
		</div>
	</div>
	<div class="band border-y" aria-hidden="true"></div>
	{#each ['halftone', 'engrave'] as const as kind (kind)}
		<div class="border-b last:border-b-0">
			<div class="cells grid grid-cols-2 lg:grid-cols-4">
				{#each CARDS as [id, label, name], i (id)}
					{@render cell(
						{ kind, palette: [name], art: art(`card/${id}.webp`), ...trial },
						`art-${i + 1}`,
						label,
						'card',
						`art ${kind} ${id}`
					)}
				{/each}
			</div>
		</div>
	{/each}
</section>
