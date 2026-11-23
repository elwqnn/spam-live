<script lang="ts">
	import { page } from '$app/state';
	import { loginHref, root, writes } from '#lib';
	import { Button } from '@spam-live/ui/components/ui/button/index.js';
	import DashboardView from '@spam-live/ui/views/DashboardView.svelte';
	import { m } from '#lib/paraglide/messages.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const shared = root();
</script>

<DashboardView {data} {writes} online={shared.presence?.online}>
	{#snippet login()}
		<Button href={loginHref(page.url)} rel="external">{m.login_steam()}</Button>
	{/snippet}
</DashboardView>
