<script lang="ts">
	import type { CategoryBreakdown, TagBreakdown } from '$lib/types/Report';
	import type { Transaction } from '$lib/types/Transaction';
	import { getCategoryColor } from '$lib/category-tag-dictionary';
	import { formatAmountString } from '$lib/utils/formatting';
	import FullPageLayover from '$lib/components/ui/layover/FullPageLayover.svelte';
	import PeriodBars from './PeriodBars.svelte';
	import PeriodLegend from './PeriodLegend.svelte';
	import { toSeries } from './periods';
	import Sparkline from '$lib/components/visualizations/Sparkline.svelte';

	let {
		item,
		uid,
		open = $bindable(false),
		transactions,
		period
	}: {
		item: CategoryBreakdown | null;
		uid: string;
		open?: boolean;
		transactions: Transaction[];
		period: any;
	} = $props();

	const change = (t: TagBreakdown) => (t.amount.vs_baseline ?? t.amount.vs_previous).abs_cents;

	const rows = $derived(
		[...(item?.tags ?? [])]
			.sort((a, b) => Math.abs(change(b)) - Math.abs(change(a)))
			.map((t) => ({ tag: t.tag, series: toSeries(t), changeCents: change(t) }))
	);

	const color = $derived(
		item?.category ? getCategoryColor(item?.category) : 'var(--color-primary)'
	);

	const categoryTx = $derived.by(() => {
		if (!item) return [];
		const sign = item.flow === 'outflow' ? -1 : 1;
		return transactions
			.filter((t) => (t.category ?? null) === item.category && Math.sign(t.amount) === sign)
			.map((t) => ({ ...t, amount: Math.abs(t.amount) }));
	});
</script>

<FullPageLayover bind:open>
	{#snippet header()}
		<h2>{item?.category ?? 'Uncategorized'}</h2>
		<p class="text-sm text-muted-foreground">
			You spent {formatAmountString(item?.amount.current.total_cents)} in the current period ({period.start}
			- {period.end})
			<Sparkline
				transactions={categoryTx}
				mode="daily"
				width={64}
				height={20}
				{color}
				start={period.start}
				end={period.end}
			/>.
		</p>
	{/snippet}
	{#snippet body()}
		<PeriodLegend {uid} />
		{#each rows as row}
			<!-- row markup as before -->
			<div class="flex items-center gap-3 py-2">
				<div class="w-28 min-w-0 shrink-0">
					<p class="truncate text-sm font-bold">{row.tag}</p>
					<p class="text-xs text-muted-foreground">
						{row.changeCents > 0 ? '+' : ''}{formatAmountString(row.changeCents)} vs. typical
					</p>
				</div>
				<div class="min-w-0 flex-1">
					<PeriodBars series={row.series} {color} {uid} />
				</div>
			</div>
		{/each}
	{/snippet}
</FullPageLayover>
