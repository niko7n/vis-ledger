<script lang="ts">
	import type { Transaction } from '$lib/types/Transaction';
	import type { CashFlowReport } from '$lib/types/Report';
	import Sparkline from '$lib/components/visualizations/Sparkline.svelte';
	import { formatAmountString, periodLabel } from '$lib/utils/formatting';

	let { data, transactions }: { data: CashFlowReport; transactions: Transaction[] } = $props();

	const isPositiveNet = $derived(data.overall.net.current.total_cents >= 0);
	const netAbs = $derived(Math.abs(data.overall.net.current.total_cents));

	const income = $derived(transactions.filter((t) => t.amount > 0));
	const outflow = $derived(transactions.filter((t) => t.amount < 0));

	const incomePct = $derived(data.overall.income.vs_previous.pct);
	const outflowPct = $derived(data.overall.outflow.vs_previous.pct);
	const hasComparison = $derived(incomePct !== null || outflowPct !== null);

	const trendPhrase = (pct: number | null) => {
		if (pct === null || Math.round(pct) === 0) return 'unchanged';
		return `${pct > 0 ? 'up' : 'down'} ${Math.abs(Math.round(pct))}%`;
	};
</script>

<p>
	You earned {formatAmountString(data.overall.income.current.total_cents)}
	<Sparkline transactions={income} width={64} height={20} />
	and spent {formatAmountString(data.overall.outflow.current.total_cents)}
	<Sparkline transactions={outflow} width={64} height={20} />,
	{#if isPositiveNet}
		so you have {formatAmountString(netAbs)}
		<Sparkline {transactions} width={64} height={20} /> left.
	{:else}
		so you spend {formatAmountString(netAbs)}
		<Sparkline {transactions} width={64} height={20} /> more than you earned.
	{/if}
</p>
{#if hasComparison}
	<p class="mt-1">
		Compared to the last {periodLabel(data.meta.length_days)}, income is {trendPhrase(incomePct)} and
		spending is {trendPhrase(outflowPct)}.
	</p>
{/if}
<p class="mt-1">
	A quick look below shows what shaped this {periodLabel(data.meta.length_days)}.
</p>
