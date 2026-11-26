<script lang="ts">
	import * as Alert from '$lib/components/ui/alert';
	import type { CashFlowReport } from '$lib/types/Report';
	import type { Transaction } from '$lib/types/Transaction';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Alert02Icon } from '@hugeicons/core-free-icons';
	import { formatDate } from '$lib/utils/formatting';
	import Section from '$lib/components/ui/section/Section.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';
	import CategoryListReport from './CategoryListReport.svelte';
	import SummaryReport from './SummaryReport.svelte';

	let { data, transactions }: { data: CashFlowReport; transactions: Transaction[] } = $props();
</script>

{#if data}
	<div class="mb-6">
		<h3>Period</h3>
		<p class="text-sm text-muted-foreground">
			{formatDate(data.meta.current.start)} – {formatDate(data.meta.current.end)}
			({data.meta.length_days} days)
		</p>
	</div>

	<Section title="Summary">
		{#snippet description()}
			<SummaryReport {data} {transactions} />
		{/snippet}
	</Section>

	<Section
		title="Where your {data.overall.outflow.current.total_cents / 100}€ were spent on:"
		description="See how your spending across each category compares to last month and your typical average."
	>
		<Card>
			<CategoryListReport
				categories={data.categories}
				total={data.overall.outflow.current.total_cents}
			/>
		</Card>
	</Section>

	<Section
		title="Where Your Money Came From"
		description="See how your income across each category compares to last month and your typical average."
	>
		<Card>
			<CategoryListReport
				categories={data.categories}
				total={data.overall.outflow.current.total_cents}
				outflow={false}
			/>
		</Card>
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
