<script lang="ts">
	import type { Snippet } from 'svelte';
	import Home from '#ui/components/workbench/Home.svelte';
	import { layout } from '#ui/bench.svelte.js';
	import type { Writes } from '#ui/writes.js';
	import { m } from '$paraglide/messages.js';
	import type { Me, dashboardData } from './data.js';

	let {
		data,
		writes,
		online,
		login
	}: {
		data: Awaited<ReturnType<typeof dashboardData>> & { me: Me | null };
		writes: Writes;
		online?: number;
		login: Snippet;
	} = $props();
</script>

<svelte:head>
	<title>{m.dashboard_title()} · {m.site_name()}</title>
</svelte:head>

<Home {data} {writes} {online} look={layout()} {login} />
