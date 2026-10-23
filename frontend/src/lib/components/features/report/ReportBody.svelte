<script lang="ts">
	import * as Alert from '$lib/components/ui/alert';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Alert02Icon } from '@hugeicons/core-free-icons';
	import Widget from '$lib/components/ui/widget/Widget.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import { WidgetRegistry } from '$lib/registry/Widgets';
	import type { RawReport } from '$lib/types/RawReport';
	import type { Transaction } from '$lib/types/Transaction';
	import { reportStore } from './reportState.svelte';

	let { data }: { data: RawReport } = $props();

	const isIsoDay = (v: unknown): v is string => typeof v === 'string' && ISO_DAY.test(v);
	const maxDay = (a: string, b: string) => (a > b ? a : b);
	const minDay = (a: string, b: string) => (a < b ? a : b);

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

	const ISO_DAY = /^\d{4}-\d{2}-\d{2}/;
	const toDay = (value: string | Date) =>
		typeof value === 'string' ? value.slice(0, 10) : new Date(value).toISOString().slice(0, 10);

	type Range = { from: string; to: string };

	// Each insight has it's own time range. Fall back to report-wide range if LLM output misses or is false
	const resolveInsightRange = (insight: { from?: string; to?: string }): Range | null => {
		const reportRange = reportStore.range;
		if (!reportRange) return null;
		if (!isIsoDay(insight.from) || !isIsoDay(insight.to)) return reportRange;

		const from = maxDay(toDay(insight.from), toDay(reportRange.from));
		const to = minDay(toDay(insight.to), toDay(reportRange.to));
		return from <= to ? { from, to } : reportRange;
	};

	const filterByRange = (list: Transaction[], range: Range | null) =>
		range
			? list.filter((t: Transaction) => {
					const day = toDay(t.booking_date);
					return day >= toDay(range.from) && day <= toDay(range.to);
				})
			: list;
</script>

{#if report}
	<p class="text-xs text-muted-foreground mb-5">
		Thought for {formatDuration(data.total_duration)}
	</p>

	<!-- SUMMARY -->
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

	{#if reportStore.txError}
		<p class="text-xs text-destructive">{reportStore.txError}</p>
	{/if}

	<!-- INSIGHTS -->
	{#each report.insights ?? [] as insight}
		<div class="mt-5">
			<h2>{insight.title}</h2>
			<p class="text-sm">{insight.description}</p>
			{#if WidgetRegistry[insight.visualization]}
				{@const widget = WidgetRegistry[insight.visualization]}
				{@const insightRange = resolveInsightRange(insight)}
				{#if insightRange}
					<p class="text-xs text-muted-foreground mt-1">
						{insightRange.from} – {insightRange.to}
					</p>
				{/if}
				<Widget
					id={insight.visualization}
					VisComponent={widget.component}
					data={widget.transformer(filterByRange(reportStore.transactions, insightRange))}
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
