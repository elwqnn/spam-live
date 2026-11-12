<script lang="ts">
	import type { ComponentProps, Snippet } from 'svelte';
	import * as D from '#ui/components/ui/dialog/index.js';
	import { Button, type ButtonVariant } from '#ui/components/ui/button/index.js';

	let {
		id,
		label,
		title,
		variant = 'ghost',
		open = $bindable(false),
		children,
		...rest
	}: {
		id: string;
		label?: string;
		title: string;
		variant?: ButtonVariant;
		open?: boolean;
		children: Snippet;
	} & Omit<ComponentProps<typeof D.Content>, 'id' | 'children'> = $props();

	function onsubmit(e: SubmitEvent) {
		const by = e.submitter as HTMLButtonElement | null;
		const form = e.target as HTMLFormElement;
		if ((by?.hasAttribute('formmethod') ? by.formMethod : form.method) !== 'dialog') return;
		e.preventDefault();
		open = false;
	}
</script>

<D.Root bind:open>
	{#if label}
		<D.Trigger>
			{#snippet child({ props })}<Button {variant} size="sm" {...props}>{label}</Button>{/snippet}
		</D.Trigger>
	{/if}
	<D.Content {id} onclose={() => (open = false)} {onsubmit} {...rest}>
		<D.Title class="mb-3">{title}</D.Title>
		{@render children()}
	</D.Content>
</D.Root>
