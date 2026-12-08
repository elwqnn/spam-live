<script lang="ts" module>
	import type { Snippet } from 'svelte';

	export type Sort = { id: string; desc: boolean };

	export type Column<T> = {
		id: string;
		label: string;
		cell: Snippet<[T]>;
		sort?: 'asc' | 'desc';
		end?: boolean;
		main?: boolean;
		class?: string;
	};
</script>

<script lang="ts" generics="T">
	import type { Attachment } from 'svelte/attachments';
	import { on } from 'svelte/events';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { ArrowDown01Icon, ArrowUp01Icon } from '@hugeicons/core-free-icons';

	let {
		rows,
		columns,
		key,
		href,
		label,
		empty,
		sort,
		sorted,
		selected = null,
		dense = false
	}: {
		rows: T[];
		columns: Column<T>[];
		key: (row: T) => string;
		href: (row: T) => string;
		label: string;
		empty: string;
		sort?: Sort;
		sorted?: (next: Sort) => string;
		selected?: string | null;
		dense?: boolean;
	} = $props();

	const edge = $derived(dense ? 'px-3' : 'px-3 first:pl-6 last:pr-6');
	const next = (column: Column<T>): Sort =>
		sort?.id === column.id
			? { id: column.id, desc: !sort.desc }
			: { id: column.id, desc: column.sort === 'desc' };
	const order = (column: Column<T>) =>
		sort?.id === column.id ? (sort.desc ? 'descending' : 'ascending') : undefined;

	const behave: Attachment<HTMLElement> = (node) => {
		const links = () => [...node.querySelectorAll<HTMLAnchorElement>('a[data-row]')];
		const click = on(node, 'click', (e) => {
			if (e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey)
				return;
			const target = e.target instanceof Element ? e.target : null;
			if (!target || target.closest('a, button, input, select, textarea, label')) return;
			if (getSelection()?.isCollapsed === false) return;
			target.closest('tr')?.querySelector<HTMLAnchorElement>('a[data-row]')?.click();
		});
		const keys = on(node, 'keydown', (e) => {
			const list = links();
			const at = list.indexOf(document.activeElement as HTMLAnchorElement);
			const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: list.length - 1 }[e.key];
			if (at < 0 || to === undefined || !list[to]) return;
			e.preventDefault();
			list[to].focus();
		});
		return () => {
			click();
			keys();
		};
	};
</script>

{#if rows.length}
	<div class="overflow-x-auto">
		<table class="w-full tabular-nums">
			<caption class="sr-only">{label}</caption>
			<thead>
				<tr class={['border-b', dense && 'bg-card']}>
					{#each columns as column (column.id)}
						<th
							scope="col"
							aria-sort={order(column)}
							class={[
								'text-left font-medium whitespace-nowrap text-muted-foreground',
								dense ? 'h-7 text-xs font-normal' : 'h-9 eyebrow',
								edge,
								column.end && 'text-right',
								column.class
							]}
						>
							{#if column.sort && sorted}
								{@const icon = order(column)}
								<a
									href={sorted(next(column))}
									data-sveltekit-reset="false"
									class={[
										'inline-flex items-center gap-1 rounded-xs outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring',
										icon && 'text-foreground'
									]}
									>{column.label}{#if icon}<HugeiconsIcon
											icon={icon === 'descending' ? ArrowDown01Icon : ArrowUp01Icon}
											aria-hidden="true"
											class="size-3"
										/>{/if}</a
								>
							{:else}
								{column.label}
							{/if}
						</th>
					{/each}
				</tr>
			</thead>
			<tbody {@attach behave}>
				{#each rows as row (key(row))}
					{@const picked = selected === key(row)}
					<tr
						data-selected={picked ? '' : undefined}
						class="cursor-pointer border-b hover:bg-row has-[a[data-row]:focus-visible]:bg-row data-selected:bg-row [&[data-selected]>td:first-child]:shadow-[inset_2px_0_0_var(--primary)]"
					>
						{#each columns as column (column.id)}
							<td
								class={[
									dense ? 'h-6.5' : 'h-11',
									edge,
									column.end && 'text-right',
									column.main && 'w-full max-w-0',
									column.class
								]}
							>
								{#if column.main}
									<a
										data-row
										href={href(row)}
										aria-current={picked ? 'true' : undefined}
										class="flex min-w-0 items-center gap-2.5 rounded-xs outline-none focus-visible:ring-2 focus-visible:ring-ring"
										>{@render column.cell(row)}</a
									>
								{:else}
									{@render column.cell(row)}
								{/if}
							</td>
						{/each}
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
{:else}
	<div class="px-6 py-10 hatch">
		<p class="w-fit plate px-3 py-2 text-sm text-muted-foreground">{empty}</p>
	</div>
{/if}
