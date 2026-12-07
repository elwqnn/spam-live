<script lang="ts">
	import { formatDate } from '#ui';
	import { ago, now } from '#ui/ago.js';
	import { getLocale } from '$paraglide/runtime.js';
	import Tooltip from './Tooltip.svelte';

	let {
		iso,
		relative = false,
		short = false,
		class: className
	}: { iso: string; relative?: boolean; short?: boolean; class?: string } = $props();

	const day = (date: Date) =>
		date.getUTCFullYear() === new Date().getUTCFullYear() &&
		new Intl.DateTimeFormat(getLocale(), {
			day: 'numeric',
			month: 'short',
			timeZone: 'UTC'
		}).format(date);

	const text = $derived(
		(relative && ago(iso, now(), getLocale())) || (short && day(new Date(iso))) || formatDate(iso)
	);

	const full = $derived(
		new Intl.DateTimeFormat(getLocale(), {
			dateStyle: 'long',
			timeStyle: 'long',
			timeZone: 'UTC'
		}).format(new Date(iso))
	);
</script>

<Tooltip content={full}
	>{#snippet children(tip)}<time datetime={iso} class={className} {...tip}>{text}</time
		>{/snippet}</Tooltip
>
