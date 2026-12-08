<script lang="ts">
	import { Plot, BarY, RuleY, setPlotDefaults } from 'svelteplot';
	import Card from '../ui/card/Card.svelte';
	import Category from '../features/category/Category.svelte';
	import type { WaterfallDatum } from '$lib/types/Visualizations';
	import { formatCategoryLabel } from '$lib/category-tag-dictionary';
	import { formatAmountString } from '$lib/utils/formatting';

	let { data = [] }: { data: WaterfallDatum[] } = $props();
	let selectedCategory = $state<string | null>(null);

	const colors: Record<WaterfallDatum['type'], string> = {
		income: 'var(--positive)',
		expense: 'var(--negative)'
	};

	const legendData: Record<string, string> = {
		Income: colors.income,
		Expense: colors.expense
	};

	const toUnits = (cents: number) => cents / 100;

	const niceStep = (range: number) => {
		if (range === 0) return 1;
		const raw = range / 5;
		const pow = 10 ** Math.floor(Math.log10(raw));
		const f = raw / pow;
		return (f < 1.5 ? 1 : f < 3 ? 2 : f < 7 ? 5 : 10) * pow;
	};

	let yScale = $derived.by(() => {
		const values = data.flatMap((d) => [toUnits(d.start), toUnits(d.end)]);
		const min = Math.min(0, ...values);
		const max = Math.max(0, ...values);
		const step = niceStep(max - min);

		const lo = min < 0 ? Math.floor(min / step) * step : 0;
		const hi = Math.ceil(max / step) * step;

		const ticks: number[] = [];
		for (let t = lo; t <= hi + step / 2; t += step) ticks.push(t);

		return { domain: [lo, hi], ticks };
	});

	let selectedData = $derived(data.find((d) => d.category === selectedCategory) ?? null);

	const fillFor = (d: WaterfallDatum) => {
		const base = colors[d.type];
		const dimmed = selectedCategory !== null && selectedCategory !== d.category;
		return dimmed ? `color-mix(in srgb, ${base} 50%, transparent)` : base;
	};

	setPlotDefaults({
		bar: {
			borderRadius: 4
		}
	});
</script>

<div class="w-full">
	<div class="flex flex-wrap gap-2 mb-4 mt-2 px-2">
		{#each Object.entries(legendData) as [label, color]}
			<div class="flex items-center gap-1.5">
				<span class="w-3 h-3" style="background-color: {color};"> </span>
				<span class="text-xs">
					{formatCategoryLabel(label)}
				</span>
			</div>
		{/each}
	</div>

	<Plot
		x={{
			tickFormat: (i) => formatCategoryLabel(data[Number(i)]?.category) ?? '',
			label: false,
			tickRotate: -75,
			grid: true
		}}
		y={{ grid: true, domain: yScale.domain, ticks: yScale.ticks }}
	>
		<RuleY data={[0]} />
		<BarY
			{data}
			sort={false}
			x={(_, i) => i}
			y1={(d: WaterfallDatum) => toUnits(d.start)}
			y2={(d: WaterfallDatum) => toUnits(d.end)}
			fill={fillFor}
			cursor="pointer"
			onclick={(_, d: WaterfallDatum) => {
				selectedCategory = selectedCategory === d.category ? null : d.category;
			}}
		/>
	</Plot>
</div>

{#if selectedData}
	<Card class="mt-3 px-3 py-2">
		<div class="flex items-center justify-between gap-3 text-sm">
			<Category category={selectedData.category} />
			<span>
				<span class="font-semibold tabular-nums">
					{formatAmountString(Math.abs(selectedData.change))}
				</span>
				<span class="text-xs text-muted-foreground capitalize">{selectedData.type}</span>
			</span>
		</div>
	</Card>
{/if}
