<script lang="ts">
	import { ELEMENTS } from './CardBadge.svelte';
	import { art } from '$host';

	type Icon = [x: number, y: number, depth: number];

	const KEYS = Object.keys(ELEMENTS);
	const SIDES: [string, number, Icon[]][] = [
		[
			'left-0 right-[calc(50%+37.5rem+var(--side))]',
			0,
			[
				[38, 9, 0.25],
				[51, 23, 0.85],
				[32, 39, 0.45],
				[66, 54, 0.1],
				[50, 68, 1],
				[70, 82, 0.35],
				[38, 94, 0.6]
			]
		],
		[
			'right-0 left-[calc(50%+37.5rem+var(--side))]',
			3,
			[
				[58, 13, 0.7],
				[32, 29, 0.2],
				[66, 42, 0.4],
				[50, 57, 0.95],
				[70, 71, 0.15],
				[44, 84, 0.5],
				[64, 96, 0.3]
			]
		]
	];
</script>

<div
	class="pointer-events-none fixed inset-0 hidden opacity-35 min-[1440px]:block"
	aria-hidden="true"
>
	{#each SIDES as [place, offset, icons] (place)}
		<div class={['@container absolute inset-y-0 overflow-hidden', place]}>
			{#each icons as [left, top, depth], i (i)}
				<div class="orb absolute" style:left="{left}%" style:top="{top}%" style:--d={depth}>
					<img
						src={art(`ui/element_${KEYS[(i + offset) % KEYS.length]}.webp`)}
						alt=""
						loading="lazy"
					/>
				</div>
			{/each}
		</div>
	{/each}
</div>

<style>
	.orb {
		width: clamp(32px, 12cqw + var(--d) * 28cqw, 160px);
		aspect-ratio: 1;
		transform: translate(-50%, -50%);
	}
	img {
		display: block;
		width: 100%;
		height: 100%;
		filter: blur(calc(2px + var(--d) * 8px));
	}
</style>
