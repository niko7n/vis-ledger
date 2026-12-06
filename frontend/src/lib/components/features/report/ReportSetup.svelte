<script lang="ts">
	import Button from '$lib/components/ui/button/button.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import DateRangeSelector from '$lib/components/ui/date-range/DateRangeSelector.svelte';
	import Slider from '$lib/components/ui/slider/slider.svelte';
	import { periodLabel } from '$lib/utils/formatting';

	let {
		onGenerate
	}: {
		onGenerate: (config: { from: string; to: string; k: number }) => void;
	} = $props();

	const MIN_K = 2;
	const MAX_K = 12;
	const ticks = Array.from({ length: MAX_K - MIN_K + 1 }, (_, i) => MIN_K + i);

	let k = $state(4);
	let from = $state('');
	let to = $state('');
	let isReady = $derived(from !== '' && to !== '');

	let days = $derived(
		isReady ? Math.round((Date.parse(to) - Date.parse(from)) / 86_400_000) + 1 : 0
	);

	const submitReport = () => {
		onGenerate({ from, to, k });
	};
</script>

<Card>
	<h2>Create a Report</h2>

	<h3 class="mt-4">Time Period</h3>
	<DateRangeSelector bind:startDate={from} bind:endDate={to} />

	<div class="mt-3 flex items-baseline justify-between gap-2">
		<h3 id="compare-heading">Compare With</h3>
		{#if isReady}
			<span class="text-sm text-muted-foreground tabular-nums">{k} {periodLabel(days)}s</span>
		{/if}
	</div>
	<p class="text-muted-foreground mb-3 text-sm">
		To show what's typical, the report averages this many earlier periods of the same length.
	</p>

	<div role="group" aria-labelledby="compare-heading">
		<Slider
			class="cursor-pointer py-2"
			type="single"
			bind:value={k}
			min={MIN_K}
			max={MAX_K}
			step={1}
		/>
		<div class="text-muted-foreground flex justify-between text-xs tabular-nums" aria-hidden="true">
			{#each ticks as tick (tick)}
				<span class="w-4 text-center">{tick}</span>
			{/each}
		</div>
	</div>

	<Button class="mt-6 w-full cursor-pointer" onclick={submitReport} disabled={!isReady}>
		Create Report
	</Button>
</Card>
