<script lang="ts">
	import * as Sidebar from '#ui/components/ui/sidebar/index.js';
</script>

<Sidebar.Trigger class="m-2 self-start md:hidden" />
<div aria-hidden="true" class="rail left-[max(1rem,50%-36rem)] border-l max-lg:hidden"></div>
<div aria-hidden="true" class="rail right-[max(1rem,50%-36rem)] border-r max-lg:hidden"></div>

<style>
	.rail {
		position: absolute;
		inset-block: 0;
		width: 2.5rem;
	}
	.rail::after {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(var(--contour) 4rem, transparent 28rem);
		mask: url(/contours.svg) 0 0 / 4rem 96rem repeat-y;
	}
</style>
