<script lang="ts">
	import { Plot, Text, Dot } from 'svelteplot';
	import Card from '../ui/card/Card.svelte';
	import Tag from '../features/tags/Tag.svelte';
	import Category from '../features/category/Category.svelte';
	import type { TagBeeswarmDatum } from '$lib/types/Visualizations';
	import { getCategoryColor } from '$lib/category-tag-dictionary';
	import { formatAmountString } from '$lib/utils/formatting';

	let { data = [] }: { data: TagBeeswarmDatum[] } = $props();
	let selectedTag = $state<string | null>(null);

	let selectedData = $derived(data.find((d) => d.tag === selectedTag) ?? null);
	let maxCount = $derived(Math.max(1, ...data.map((d) => d.count)));

	let width = $state(0);
	const PLOT_HEIGHT = 650;
	const MIN_RADIUS = 10;
	const MAX_RADIUS = 32;
	const MIN_READABLE_RADIUS = 7;
	const PACKING = 0.35;

	// Radius in pixels, area grows with usage
	const baseRadius = (d: TagBeeswarmDatum) =>
		MIN_RADIUS + Math.sqrt(d.count / maxCount) * (MAX_RADIUS - MIN_RADIUS);

	// Shrink all circles evenly when the swarm needs more space than the plot offers
	let fit = $derived.by(() => {
		if (!width || data.length === 0) return 1;
		const available =
			Math.max(0, width - 2 * MAX_RADIUS) * (PLOT_HEIGHT - 2 * MAX_RADIUS) * PACKING;
		const needed = data.reduce((sum, d) => sum + (2 * baseRadius(d)) ** 2, 0);
		const smallest = Math.min(...data.map(baseRadius));
		const scale = needed > 0 ? Math.sqrt(available / needed) : 1;
		const result = Math.max(MIN_READABLE_RADIUS / smallest, Math.min(1, scale));
		return Number.isFinite(result) ? result : 1;
	});

	// Three bold charracters fit into roughly 1.5 radii
	const radius = (d: TagBeeswarmDatum) => baseRadius(d) * fit;
	const fontSize = (d: TagBeeswarmDatum) => radius(d) * 0.7;
	const label = (d: TagBeeswarmDatum) => d.tag.slice(0, 4);

	const colorFor = (d: TagBeeswarmDatum) => {
		const base = getCategoryColor(d.category);
		const dimmed = selectedTag !== null && selectedTag !== d.tag;
		return dimmed ? `color-mix(in srgb, ${base} 30%, transparent)` : base;
	};

	const toggle = (_: Event, d: TagBeeswarmDatum) => {
		selectedTag = selectedTag === d.tag ? null : d.tag;
	};

	const toUnits = (cents: number) => cents / 100;
</script>

{#if data.length === 0}
	<p>First tag and categorize your data.</p>
{:else}
	<div class="w-full overflow-x-auto" bind:clientWidth={width}>
		<Plot
			height={PLOT_HEIGHT}
			inset={MAX_RADIUS * fit}
			r={{ type: 'linear', domain: [0, MAX_RADIUS], range: [0, MAX_RADIUS] }}
			y={{ type: 'symlog', constant: 1, grid: true, label: 'Ø amount (€)' }}
			x={{ axis: false }}
		>
			<Text
				{data}
				y={(d: TagBeeswarmDatum) => toUnits(d.avgAmount)}
				x={0}
				r={radius}
				dodgeX="middle"
				sort={{ channel: '-r' }}
				text={label}
				{fontSize}
				fontWeight={700}
				lineAnchor="middle"
				textAnchor="middle"
				fill={colorFor}
				class="cursor-pointer"
				onclick={toggle}
			/>
			<Dot
				{data}
				y={(d: TagBeeswarmDatum) => toUnits(d.avgAmount)}
				x={0}
				r={radius}
				dodgeX="middle"
				sort={{ channel: '-r' }}
				stroke={colorFor}
				strokeWidth={(d: TagBeeswarmDatum) => (d.tag === selectedTag ? 3 : 1.5)}
				fill={colorFor}
				fillOpacity={0.2}
				class="cursor-pointer"
				onclick={toggle}
			/>
		</Plot>
	</div>

	{#if selectedData}
		<Card class="mt-3 px-3 py-2 space-y-1.5">
			<div class="flex items-baseline justify-between gap-3 text-sm">
				<Tag>{selectedData.tag}</Tag>
				<span class="text-muted-foreground">
					{selectedData.count} × · Ø
					<span class="font-semibold text-foreground tabular-nums">
						{formatAmountString(selectedData.avgAmount)}
					</span>
				</span>
			</div>
			<div class="flex items-center gap-1.5 text-xs text-muted-foreground">
				Mostly <Category category={selectedData.category} />
			</div>
		</Card>
	{/if}
{/if}
