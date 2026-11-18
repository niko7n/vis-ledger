<script lang="ts">
	import { Plot, BarY, setPlotDefaults } from 'svelteplot';
	import type { CategoryBreakdown } from '$lib/types/Report';
	import { formatAmountNumber } from '$lib/utils/formatting';
	import Separator from '$lib/components/ui/separator/separator.svelte';
	import FullPageLayover from '$lib/components/ui/layover/FullPageLayover.svelte';
	import { formatDelta } from '$lib/utils/formatting';
	import { getCategoryColor } from '$lib/category-tag-dictionary';

	let {
		categories,
		total,
		outflow = true
	}: {
		categories: CategoryBreakdown[];
		total: number;
		currency?: string;
		outflow?: boolean;
	} = $props();

	let selected = $state<(typeof rows)[number] | null>(null);
	let open = $state(false);

	const openFor = (item: (typeof rows)[number]) => {
		selected = item;
		open = true;
	};

	const rows = $derived(categories.filter((c) => c.flow === (outflow ? 'outflow' : 'income')));

	const toSeries = (item: CategoryBreakdown) => [
		{ period: 'Typical', amount: (item.amount.baseline?.total_cents ?? 0) / 100, muted: true },
		{ period: 'Previous', amount: (item.amount.previous?.total_cents ?? 0) / 100, muted: false },
		{ period: 'Current', amount: (item.amount.current?.total_cents ?? 0) / 100, muted: false }
	];

	const heighestAmount = (item: CategoryBreakdown) =>
		Math.max(...toSeries(item).map((s) => s.amount));

	setPlotDefaults({
		bar: {
			borderRadius: 4
		}
	});

	const sharePct = (item: CategoryBreakdown) => {
		if (!total) return 0;
		const value = Math.abs(item.amount.current?.total_cents ?? 0);
		return Math.min(100, (value / Math.abs(total)) * 100);
	};

	// TODO: Make the typical average muted and / or encode what period a bar represents
</script>

{#each rows as item (item.category ?? 'uncategorized')}
	{@const series = toSeries(item)}
	{@const delta = formatDelta(item.amount.vs_previous.pct)}
	<button
		type="button"
		class="relative w-full cursor-pointer overflow-hidden rounded-sm text-left"
		onclick={() => openFor(item)}
	>
		<!-- Share-of-total fill -->
		<div
			class="absolute inset-y-0 left-0 bg-primary/10 transition-[width] duration-300"
			style="width: {sharePct(item)}%"
			aria-hidden="true"
		></div>

		<!-- Row content -->
		<div class="relative z-10 flex items-center justify-between gap-4 py-3">
			<div class="min-w-0">
				<p class="truncate text-sm font-bold">
					{item.category ?? 'Uncategorized'}
				</p>
				<p class="text-xs">
					{formatAmountNumber(item.amount.current.total_cents)} € this period
				</p>
				{#if delta}
					<p class="text-xs text-muted-foreground">({delta} vs. previous)</p>
				{/if}
			</div>

			<div class="w-50 shrink-0">
				<Plot
					height={48}
					marginTop={4}
					marginBottom={4}
					marginLeft={36}
					marginRight={0}
					grid
					x={{ axis: false, domain: ['Typical', 'Previous', 'Current'] }}
					y={{ domain: [0, heighestAmount(item)], label: '' }}
				>
					<BarY
						data={series}
						x="period"
						y="amount"
						fill={item.category ? getCategoryColor(item.category) : 'Uncategorized'}
					/>
				</Plot>
			</div>
		</div>
	</button>
	<Separator class="group-last:hidden" />
{/each}

<FullPageLayover bind:open>
	{#snippet header()}
		<h2>{selected?.category ?? 'Uncategorized'}</h2>
	{/snippet}
	{#snippet body()}
		<!-- TODO: detail content for `selected` similar to the category one -->
	{/snippet}
</FullPageLayover>
