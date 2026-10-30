<script lang="ts">
	import Button from '$lib/components/ui/button/button.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import DateRangeSelector from '$lib/components/ui/date-range/DateRangeSelector.svelte';

	let {
		onGenerate
	}: {
		onGenerate: (config: any) => void;
	} = $props();

	let think = $state(false);
	let from = $state('');
	let to = $state('');
	let isReady = $derived(from !== '' && to !== '');

	const submitReport = () => {
		onGenerate({ from, to, think });
	};
</script>

<Card>
	<h2>Setup</h2>

	<h3 class="mt-4">Time Period</h3>
	<DateRangeSelector bind:startDate={from} bind:endDate={to} />

	<h3 class="mt-3">Reasoning</h3>
	<p class="text-muted-foreground mb-2 text-sm">
		Enable deeper AI analysis. May exceed context limits.
	</p>
	<div class="flex gap-2 mb-6">
		<Button variant={think ? 'default' : 'outline'} onclick={() => (think = true)}>On</Button>
		<Button variant={!think ? 'default' : 'outline'} onclick={() => (think = false)}>Off</Button>
	</div>

	<Button class="w-full cursor-pointer" onclick={submitReport} disabled={!isReady}>
		Generate Report
	</Button>
</Card>
