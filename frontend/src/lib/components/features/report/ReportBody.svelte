<script lang="ts">
	import * as Alert from '$lib/components/ui/alert';
	import type { CashFlowReport } from '$lib/types/Report';
	import type { Transaction } from '$lib/types/Transaction';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Alert02Icon } from '@hugeicons/core-free-icons';
	import { formatDate, formatAmountString, periodLabel } from '$lib/utils/formatting';
	import Section from '$lib/components/ui/section/Section.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import CategoryListReport from './CategoryListReport.svelte';
	import SummaryReport from './SummaryReport.svelte';
	import ForecastReport from './ForecastReport.svelte';

	let { data, transactions }: { data: CashFlowReport; transactions: Transaction[] } = $props();

	const periodLabelString: string = $derived(periodLabel(data.meta.length_days));
	const capitalizedPeriodLabel: string = $derived(
		periodLabelString.charAt(0).toUpperCase() + periodLabelString.slice(1)
	);
</script>

{#if data}
	<div class="mb-6">
		<h3>Period</h3>
		<p class="text-sm text-muted-foreground">
			{formatDate(data.meta.current.start)} – {formatDate(data.meta.current.end)}
			({data.meta.length_days} days)
		</p>
		{#if data.meta.incomplete && data.meta.cut_off_day}
			<Alert.Root variant="warning" class="my-6">
				<HugeiconsIcon icon={Alert02Icon} />
				<Alert.Title>This {periodLabel(data.meta.length_days)} isn't over yet</Alert.Title>
				<Alert.Description>
					This report includes transactions up to {formatDate(data.meta.cut_off_day)}. Numbers may
					change as the month goes on.
				</Alert.Description>
			</Alert.Root>
		{/if}
	</div>

	<Section title="Your {capitalizedPeriodLabel} at a Glance">
		{#snippet description()}
			<SummaryReport {data} {transactions} />
		{/snippet}
	</Section>

	<Section
		title="Spending"
		description="You spent {formatAmountString(
			data.overall.outflow.current.total_cents
		)} this {periodLabelString}, compared with your previous {periodLabelString} and typical last {data
			.meta
			.k_used} {periodLabelString}s. Select any category to look closer and see if there is room to spend less next time."
	>
		<CategoryListReport
			categories={data.categories}
			total={data.overall.outflow.current.total_cents}
			{transactions}
			period={{
				start: data.meta.current.start,
				end: data.meta.cut_off_day ?? data.meta.current.end
			}}
		/>
	</Section>

	<Section
		title="Income"
		description="You earned {formatAmountString(
			data.overall.outflow.current.total_cents
		)} this {periodLabelString}, compared with your previous {periodLabelString} and typical last {data
			.meta
			.k_used} {periodLabelString}s. Select any category to check the details and see how steady your buffer."
	>
		<CategoryListReport
			categories={data.categories}
			total={data.overall.income.current.total_cents}
			outflow={false}
			{transactions}
			period={{
				start: data.meta.current.start,
				end: data.meta.cut_off_day ?? data.meta.current.end
			}}
		/>
	</Section>
	<Section
		title="Looking Ahead"
		description="Set a savings goal and see how this {periodLabel(
			data.meta.length_days
		)}'s pace compares to your usual one."
	>
		<ForecastReport {data} />
	</Section>
{:else}
	<Alert.Root variant="destructive">
		<HugeiconsIcon icon={Alert02Icon} />
		<Alert.Title>Something went wrong</Alert.Title>
		<Alert.Description>We couldn't read the report. The details below may help.</Alert.Description>
	</Alert.Root>
	<Card class="mt-4 max-h-200 overflow-y-auto">
		<h3 class="mb-1">Debug</h3>
		<pre class="text-xs text-muted-foreground">{JSON.stringify(data)}</pre>
	</Card>
{/if}
