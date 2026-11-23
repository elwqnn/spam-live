<script lang="ts">
	import Site from '#lib/components/Site.svelte';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();
</script>

<Site me={data.me}>{@render children()}</Site>
