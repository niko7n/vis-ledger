<script lang="ts">
	import type { CategoryBreakdown } from '$lib/types/Report';
	import { formatAmountNumber, formatDelta } from '$lib/utils/formatting';
	import { getCategoryColor } from '$lib/category-tag-dictionary';
	import { toSeries } from './periods';
	import PeriodBars from './PeriodBars.svelte';

	let {
		item,
		total,
		uid,
		onselect
	}: {
		item: CategoryBreakdown;
		total: number;
		uid: string;
		onselect: (item: CategoryBreakdown) => void;
	} = $props();

	const series = $derived(toSeries(item));
	const delta = $derived(formatDelta(item.amount.vs_previous.pct));

	const barColor = $derived(
		item.category ? getCategoryColor(item.category) : 'var(--color-primary)'
	);

	const sharePct = $derived.by(() => {
		if (!total) return 0;
		const value = Math.abs(item.amount.current?.total_cents ?? 0);
		return Math.min(100, (value / Math.abs(total)) * 100);
	});
</script>

<button
	type="button"
	class="relative w-full cursor-pointer overflow-hidden text-left"
	onclick={() => onselect(item)}
>
	<!-- Share-of-total fill -->
	{#if item.amount.current?.total_cents > 0}
		<div
			class="absolute inset-y-0 left-0 border-r-2"
			style="
				width: {sharePct}%;
				background: linear-gradient(to right,
					color-mix(in oklab, {barColor} 10%, transparent),
					color-mix(in oklab, {barColor} 35%, transparent));
				border-color: color-mix(in oklab, {barColor} 40%, transparent);
			"
			aria-hidden="true"
		></div>
	{/if}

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
			<PeriodBars {series} color={barColor} {uid} />
		</div>
	</div>
</button>
