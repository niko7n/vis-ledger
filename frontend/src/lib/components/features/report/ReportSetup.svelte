<script lang="ts">
	import Button from '$lib/components/ui/button/button.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import DateRangeSelector from '$lib/components/ui/date-range/DateRangeSelector.svelte';
	import Slider from '$lib/components/ui/slider/slider.svelte';

	let {
		onGenerate
	}: {
		onGenerate: (config: any) => void;
	} = $props();

	let k = $state(3);
	let from = $state('');
	let to = $state('');
	let isReady = $derived(from !== '' && to !== '');

	const submitReport = () => {
		onGenerate({ from, to, k });
	};
</script>

<Card>
	<h2>Setup</h2>

	<h3 class="mt-4">Time Period</h3>
	<DateRangeSelector bind:startDate={from} bind:endDate={to} />

	<h3 class="mt-3">Baseline Period [{k}]</h3>
	<p class="text-muted-foreground mb-2 text-sm">
		Choose how many periods (months if selected a month or the length of the days that you selected
		with the date range above) to use as a reference.
	</p>
	<Slider class="cursor-pointer" type="single" bind:value={k} min={1} max={6} step={1} />

	<Button class="mt-6 w-full cursor-pointer" onclick={submitReport} disabled={!isReady}>
		Generate Report
	</Button>
</Card>
