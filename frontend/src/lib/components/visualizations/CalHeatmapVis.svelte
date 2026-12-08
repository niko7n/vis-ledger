<script lang="ts">
	import { Plot, Cell, setPlotDefaults } from 'svelteplot';
	import type { CalHeatmapDatum } from '$lib/types/Visualizations';
	import Card from '../ui/card/Card.svelte';
	import Category from '../features/category/Category.svelte';
	import TagList from '../features/tags/TagList.svelte';
	import { formatAmountString } from '$lib/utils/formatting';

	let { data = [] }: { data: CalHeatmapDatum[] } = $props();

	const DAY_LABELS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

	let selectedData = $state<CalHeatmapDatum | null>(null);

	let validData = $derived(
		data.filter(
			(d) =>
				Number.isFinite(d.weekOffset) &&
				d.weekOffset >= 0 &&
				Number.isInteger(d.dayOfWeek) &&
				d.dayOfWeek >= 0 &&
				d.dayOfWeek <= 6
		)
	);

	let colorVariant = $derived.by((): 'greens' | 'reds' => {
		const firstNonZero = data.find((d) => d.amount !== 0);
		return firstNonZero && firstNonZero.amount > 0 ? 'greens' : 'reds';
	});

	let weekDomain = $derived.by(() => {
		const maxWeek = validData.reduce((max, d) => Math.max(max, d.weekOffset), 0);
		return Array.from({ length: maxWeek + 1 }, (_, i) => i);
	});

	// Week column -> month label, for the first week each month appears in
	let monthLabels = $derived.by(() => {
		const labels = new Map<number, string>();
		const sorted = [...validData].sort((a, b) => a.date.getTime() - b.date.getTime());
		let currentMonth = -1;
		for (const d of sorted) {
			const month = d.date.getUTCMonth();
			if (month !== currentMonth) {
				currentMonth = month;
				if (!labels.has(d.weekOffset)) {
					labels.set(
						d.weekOffset,
						d.date.toLocaleString('default', { month: 'short', timeZone: 'UTC' })
					);
				}
			}
		}
		return labels;
	});

	let monthTicks = $derived([...monthLabels.keys()]);
	const formatMonth = (weekOffset: number) => monthLabels.get(weekOffset) ?? '';

	const isSelected = (d: CalHeatmapDatum) =>
		selectedData !== null && selectedData.date.getTime() === d.date.getTime();

	const handleCellClick = (event: Event, datum: CalHeatmapDatum) => {
		event.stopPropagation();
		selectedData = isSelected(datum) ? null : datum;
	};

	// Plot looks
	// Layout: fixed margins + one cell size => square cells
	const MARGIN = { top: 22, right: 4, bottom: 4, left: 36 };
	const MIN_CELL = 12;
	const MAX_CELL = 22;

	let containerWidth = $state(0);

	let cellSize = $derived.by(() => {
		const weeks = Math.max(1, weekDomain.length);
		const available = containerWidth - MARGIN.left - MARGIN.right;
		return Math.max(MIN_CELL, Math.min(MAX_CELL, Math.floor(available / weeks)));
	});

	let plotWidth = $derived(MARGIN.left + MARGIN.right + Math.max(1, weekDomain.length) * cellSize);
	let plotHeight = $derived(MARGIN.top + MARGIN.bottom + 7 * cellSize);

	setPlotDefaults({
		cell: {
			borderRadius: 2
		}
	});
</script>

<div
	class="w-full overflow-x-auto overflow-y-hidden"
	style="touch-action: pan-x pan-y;"
	bind:clientWidth={containerWidth}
>
	<div style:width="{plotWidth}px">
		<Plot
			width={plotWidth}
			height={plotHeight}
			marginTop={MARGIN.top}
			marginRight={MARGIN.right}
			marginBottom={MARGIN.bottom}
			marginLeft={MARGIN.left}
			x={{
				type: 'band',
				axis: 'top',
				padding: 0,
				domain: weekDomain,
				ticks: monthTicks,
				tickFormat: (d) => formatMonth(d as number)
			}}
			y={{
				type: 'band',
				axis: 'left',
				padding: 0,
				reverse: true,
				domain: [0, 1, 2, 3, 4, 5, 6],
				tickFormat: (d) => DAY_LABELS[d as number]
			}}
			color={{
				scheme: colorVariant,
				type: 'threshold',
				domain: [30, 60, 200, 1000],
				legend: true
			}}
		>
			<Cell
				data={validData}
				x={(d: CalHeatmapDatum) => d.weekOffset}
				y={(d: CalHeatmapDatum) => d.dayOfWeek}
				fill={(d: CalHeatmapDatum) => Math.abs(d.amount / 100)}
				stroke={(d: CalHeatmapDatum) => (isSelected(d) ? 'var(--primary)' : 'transparent')}
				strokeWidth={(d: CalHeatmapDatum) => (isSelected(d) ? 5 : 0)}
				inset={1.2}
				cursor="pointer"
				onclick={handleCellClick}
			/>
		</Plot>
	</div>
</div>

{#if selectedData}
	{@const isIncome = selectedData.amount > 0}
	<Card class="mt-3 py-2 space-y-1.5">
		<div class="flex items-baseline justify-between gap-3 text-sm">
			<span class="text-muted-foreground">
				{selectedData.date.toLocaleDateString('default', {
					weekday: 'short',
					day: 'numeric',
					month: 'short',
					timeZone: 'UTC'
				})}
			</span>
			<span class="tabular-nums font-bold">
				{isIncome ? '+' : '−'}{formatAmountString(Math.abs(selectedData.amount))}
			</span>
		</div>

		{#if selectedData.categories.length || selectedData.tags.length}
			<div class="flex flex-wrap items-center gap-1">
				{#each selectedData.categories as category}
					<Category {category} />
				{/each}
				<TagList tags={selectedData.tags} />
			</div>
		{/if}
	</Card>
{/if}
