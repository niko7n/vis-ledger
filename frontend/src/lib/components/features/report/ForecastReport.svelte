<script lang="ts">
	import { Plot, Text, Line, RuleY, Dot } from 'svelteplot';
	import Card from '$lib/components/ui/card/Card.svelte';
	import Slider from '$lib/components/ui/slider/slider.svelte';
	import type { CashFlowReport } from '$lib/types/Report';
	import { formatAmountString, periodLabel } from '$lib/utils/formatting';

	let { data }: { data: CashFlowReport } = $props();

	let goalEuro = $state<number | null>(1000);

	// period
	const days = $derived(data.meta.length_days);

	// paces
	const net = $derived(data.overall.net);
	const typicalPace = $derived(net.baseline ? net.baseline.per_day_cents * days : null);
	const currentPace = $derived(net.current.per_day_cents * days);
	const isGrowing = $derived(currentPace > 0);

	// goal
	const goalCents = $derived(goalEuro && goalEuro > 0 ? goalEuro * 100 : null);

	const sliderMax = $derived.by(() => {
		const pace = Math.max(typicalPace ?? 0, currentPace, 0);
		const yearly = (pace / 100) * Math.max(1, Math.round(365 / days));
		const base = Math.max(1000, Math.ceil(yearly / 500) * 500);
		return Math.max(base, goalEuro ?? 0);
	});

	// fractional periods to reach the goal, null = never
	const reachAt = (pace: number | null) =>
		goalCents && pace && pace > 0 ? goalCents / pace : null;
	const typicalT = $derived(reachAt(typicalPace));
	const currentT = $derived(reachAt(currentPace));

	// chart
	const horizon = $derived(
		Math.min(Math.ceil(Math.max(typicalT ?? 0, currentT ?? 0, 3) * 1.15), 60)
	);

	// two points per line: start and either the goal hit or the edge of the chart
	const lineFor = (pace: number | null, t: number | null) => {
		if (pace == null) return [];
		const end = t ?? horizon;
		return [
			{ period: 0, value: 0 },
			{ period: end, value: (pace * end) / 100 }
		];
	};
	const typicalLine = $derived(lineFor(typicalPace, typicalT));
	const currentLine = $derived(lineFor(currentPace, currentT));

	const yMin = $derived(
		Math.min(0, ...currentLine.map((p) => p.value), ...typicalLine.map((p) => p.value))
	);
	const yMax = $derived(goalEuro ? goalEuro * 1.25 : 0);
	const currentColor = $derived(isGrowing ? 'var(--positive)' : 'var(--negative)');
</script>

<Card>
	<div class="flex flex-col gap-2">
		<label class="text-xs font-bold uppercase text-muted-foreground" for="goal"
			>How much would you like to save?</label
		>
		<div class="flex items-center gap-3">
			<Slider
				type="single"
				min={50}
				max={sliderMax}
				step={50}
				bind:value={() => goalEuro ?? 0, (v) => (goalEuro = v)}
				class="basis-4/6"
			/>
			<div class="flex basis-2/4 shrink-0 items-center gap-1">
				<input
					id="goal"
					type="number"
					min="50"
					placeholder="e.g. 100€"
					bind:value={goalEuro}
					class="w-full min-w-0 rounded-base border bg-popover cursor-pointer"
				/>
				<span class="text-sm">€</span>
			</div>
		</div>
	</div>
	{#if goalCents}
		<p class="text-muted-foreground text-sm mt-2">
			{#if currentT}
				If every {periodLabel(days)} goes like this one, you'll have
				{formatAmountString(goalCents)} in
				<span class="font-bold">{Math.ceil(currentT)} {periodLabel(days)}s</span>.
			{:else}
				This {periodLabel(days)} you spent
				<span class="font-bold">{formatAmountString(Math.abs(currentPace))} more</span> than you earned,
				so you won't get there this way.
			{/if}
			{#if typicalT}
				{currentT ? 'In a usual' : 'But in a usual'}
				{periodLabel(days)}, it would take
				<span class="font-bold">{Math.ceil(typicalT)} {periodLabel(days)}s</span>.
			{:else}
				{currentT ? "That's better than usual:" : 'And that matches'} over the last
				{data.meta.k_used}
				{periodLabel(days)}s, you spent more than you earned{currentT
					? ", so you wouldn't get there at all."
					: '.'}
			{/if}
		</p>

		{#if data.meta.incomplete}
			<p class="mt-1 text-xs text-muted-foreground">
				This period isn't over yet, so its pace is probably lower than it will end up.
			</p>
		{/if}

		<div class="mt-3">
			<Plot
				height={200}
				grid
				x={{ label: `${periodLabel(days)}s →`, domain: [0, horizon] }}
				y={{ label: '€', domain: [yMin, yMax] }}
			>
				<RuleY data={[goalEuro]} stroke="var(--color-muted-foreground)" />
				<Text
					data={[{ period: 0, value: goalEuro }]}
					x="period"
					y="value"
					text={`Goal: ${formatAmountString(goalCents)}`}
					textAnchor="start"
					lineAnchor="bottom"
					dx={4}
					dy={-4}
					fontSize={11}
					fill="currentColor"
				/>

				{#if typicalLine.length}
					<Line
						data={typicalLine}
						x="period"
						y="value"
						stroke="var(--color-muted-foreground)"
						strokeWidth={2}
						strokeDasharray="2 3"
					/>
					{#if typicalT}
						<Dot
							data={[typicalLine[1]]}
							x="period"
							y="value"
							fill="var(--color-muted-foreground)"
							r={4}
						/>
					{/if}
				{/if}

				<Line data={currentLine} x="period" y="value" stroke={currentColor} strokeWidth={2} />
				{#if currentT}
					<Dot data={[currentLine[1]]} x="period" y="value" fill={currentColor} r={4} />
				{/if}
			</Plot>

			<!-- Legend -->
			<div class="mt-1 flex gap-4 text-xs text-muted-foreground">
				<span class="flex items-center gap-1">
					<span class="h-0.5 w-4" style="background: {currentColor}"></span>This {periodLabel(days)}
				</span>
				{#if typicalLine.length}
					<span class="flex items-center gap-1">
						<span class="w-4 border-t-2 border-dotted border-muted-foreground"></span>Typical ({data
							.meta.k_used}
						{periodLabel(days)}s)
					</span>
				{/if}
			</div>
		</div>
	{/if}
</Card>
