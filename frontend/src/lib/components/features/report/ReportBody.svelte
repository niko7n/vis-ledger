<script lang="ts">
	import * as Alert from '$lib/components/ui/alert';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Alert02Icon } from '@hugeicons/core-free-icons';
	import Widget from '$lib/components/ui/widget/Widget.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import { WidgetRegistry } from '$lib/registry/Widgets';
	import type { RawReport } from '$lib/types/RawReport';
	import type { Transaction } from '$lib/types/Transaction';

	let { data, transactions = [] }: { data: RawReport; transactions: Transaction[] } = $props();

	const parseReport = (raw: unknown) => {
		if (typeof raw !== 'string') return raw;
		try {
			return JSON.parse(raw);
		} catch {
			return null;
		}
	};

	const formatDuration = (nanoseconds: number) => {
		const seconds = nanoseconds / 1_000_000_000;

		if (seconds < 60) {
			return `${seconds.toFixed(2)} seconds`;
		}

		const minutes = Math.floor(seconds / 60);
		const remainingSeconds = (seconds % 60).toFixed(0);
		return `${minutes} min ${remainingSeconds} sec`;
	};

	let report = $derived(parseReport(data.report));

	// TODO: Add time range and expense property to the report
	// TODO: Led the transformers decide for themselve if expense or income
</script>

{#if report}
	<p class="text-xs text-muted-foreground mb-5">
		Thought for {formatDuration(data.total_duration)}
	</p>

	{#if report.summary}
		<p class="text-sm">{report.summary}</p>
	{:else}
		<Alert.Root variant="destructive">
			<HugeiconsIcon icon={Alert02Icon} />
			<Alert.Title>Something went wrong</Alert.Title>
			<Alert.Description>
				The response couldn't be processed as the returned data isn't valid. Check the Debug window
				for more details.
			</Alert.Description>
		</Alert.Root>
		<Card class="mt-4 max-h-200 overflow-y-auto">
			<h3 class="mb-1">Debug</h3>
			<pre class="text-xs text-muted-foreground">{data.report}</pre>
		</Card>
	{/if}
	{#each report.insights as insight}
		<div class="mt-5">
			<h2>{insight.title}</h2>
			<p class="text-sm">{insight.description}</p>
			{#if WidgetRegistry[insight.visualization]}
				{@const widget = WidgetRegistry[insight.visualization]}
				<Widget
					id={insight.visualization}
					VisComponent={widget.component}
					data={widget.transformer(transactions, { expense: true })}
				/>
			{:else}
				<p class="text-xs text-destructive">
					Could not find visualization: {insight.visualization}
				</p>
			{/if}
		</div>
	{/each}
{:else}
	<Alert.Root variant="destructive">
		<HugeiconsIcon icon={Alert02Icon} />
		<Alert.Title>Something went wrong</Alert.Title>
		<Alert.Description>
			The response couldn't be processed as the returned data isn't valid. Check the Debug window
			for more details.
		</Alert.Description>
	</Alert.Root>
	<Card class="mt-4 max-h-200 overflow-y-auto">
		<h3 class="mb-1">Debug</h3>
		<pre class="text-xs text-muted-foreground">{data.report}</pre>
	</Card>
{/if}
