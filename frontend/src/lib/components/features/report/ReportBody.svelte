<script lang="ts">
	import * as Alert from '$lib/components/ui/alert';
	import type { CashFlowReport } from '$lib/types/Report';
	import type { Transaction } from '$lib/types/Transaction';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Alert02Icon } from '@hugeicons/core-free-icons';
	import { formatDate } from '$lib/utils/formatting';
	import { formatAmountString } from '$lib/utils/formatting';
	import Section from '$lib/components/ui/section/Section.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import CategoryListReport from './CategoryListReport.svelte';
	import SummaryReport from './SummaryReport.svelte';
	import ForecastReport from './ForecastReport.svelte';

	let { data, transactions }: { data: CashFlowReport; transactions: Transaction[] } = $props();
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
				<Alert.Title>This period isn't over yet</Alert.Title>
				<Alert.Description>
					All figures only include transactions up to {formatDate(data.meta.cut_off_day)}.
					Transactions scheduled after that date aren't included, and comparisons with previous
					periods are based on an incomplete period.
				</Alert.Description>
			</Alert.Root>
		{/if}
	</div>

	<Section title="Summary">
		{#snippet description()}
			<SummaryReport {data} {transactions} />
		{/snippet}
	</Section>

	<Section
		title="Where your {formatAmountString(data.overall.outflow.current.total_cents)} were spent on:"
		description="See how your spending across each category compares to last month and your typical average."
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
		title="Where Your {formatAmountString(data.overall.income.current.total_cents)} came From"
		description="See how your income across each category compares to last month and your typical average."
	>
		<CategoryListReport
			categories={data.categories}
			total={data.overall.income.current.total_cents}
			outflow={false}
		/>
	</Section>
	<Section
		title="Where this gets you in the future"
		description="Set a savings goal and see how this period's pace compares to your usual one."
	>
		<ForecastReport {data} />
	</Section>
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
		<pre class="text-xs text-muted-foreground">{JSON.stringify(data)}</pre>
	</Card>
{/if}
