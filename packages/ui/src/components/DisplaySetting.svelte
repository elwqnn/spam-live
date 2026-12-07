<script lang="ts">
	import Switch from '#ui/components/Switch.svelte';
	import { advanced, setAdvanced } from '#ui/bench.svelte.js';
	import { m } from '$paraglide/messages.js';
</script>

<section class="grid gap-2">
	<h2 class="eyebrow text-muted-foreground">{m.settings_display()}</h2>
	<div class="flex items-center gap-3">
		<span id="advanced" class="flex-1 text-sm">{m.settings_advanced()}</span>
		<Switch
			checked={advanced()}
			aria-labelledby="advanced"
			aria-describedby="advanced-help"
			onCheckedChange={setAdvanced}
		/>
	</div>
	<p id="advanced-help" class="text-[13px] text-muted-foreground">{m.settings_advanced_help()}</p>
</section>
