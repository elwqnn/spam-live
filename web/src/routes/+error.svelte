<script lang="ts">
	import { page } from '$app/state';
	import Site from '#lib/components/Site.svelte';
	import ErrorView from './(app)/+error.svelte';
</script>

<Site me={page.data.me ?? null}><ErrorView /></Site>
