<script lang="ts">
	import * as Alert from '$lib/components/ui/alert';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { Alert02Icon } from '@hugeicons/core-free-icons';
	import Spinner from '$lib/components/ui/spinner/spinner.svelte';
	import ReportBody from './ReportBody.svelte';
	import ReportSetup from './ReportSetup.svelte';
	import { reportStore } from './reportState.svelte';
	import Button from '$lib/components/ui/button/button.svelte';
	import Card from '$lib/components/ui/card/Card.svelte';

	const onGenerate = (config: { from: string; to: string; k: number }) => {
		reportStore.generate(config);
	};

	const onClear = () => {
		reportStore.clear();
	};
</script>

{#if !reportStore.reportData && !reportStore.isGenerating}
	<div class="mb-6">
		<p class="text-muted-foreground">
			See how your money moved and how it compares to what's typical for you.
		</p>
	</div>
{/if}

{#if reportStore.errorMsg}
	<Alert.Root variant="destructive">
		<HugeiconsIcon icon={Alert02Icon} />
		<Alert.Title>Something went wrong</Alert.Title>
		<Alert.Description>
			{reportStore.errorMsg}
		</Alert.Description>
	</Alert.Root>
{/if}

{#if reportStore.isGenerating}
	<div class="flex flex-col items-center justify-center py-12 fade-in">
		<Spinner class="size-6 text-muted-foreground mb-4" />
		<p class="text-muted-foreground text-sm">Analyzing data...</p>
	</div>
{:else if reportStore.reportData}
	<ReportBody data={reportStore.reportData} transactions={reportStore.transactions} />
	<Card class="mt-6">
		<h3>Create a new report</h3>
		<p class="text-sm text-muted-foreground">
			Want to review a different time period? Start a new report by selecting another date range.
			Your current report will be replaced.
		</p>
		<Button class="mt-2 w-full" onclick={onClear}>Create new report</Button>
	</Card>
{:else}
	<ReportSetup {onGenerate} />
{/if}
