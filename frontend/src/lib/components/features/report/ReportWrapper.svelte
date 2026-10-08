<script lang="ts">
	import Spinner from '$lib/components/ui/spinner/spinner.svelte';
	import ReportBody from './ReportBody.svelte';
	import ReportSetup from './ReportSetup.svelte';
	import { reportStore } from './reportState.svelte';

	const onGenerate = (config: { from: string; to: string; think: boolean }) => {
		reportStore.generate(config);
	};
</script>

{#if !reportStore.reportData && !reportStore.isGenerating}
	<div class="mb-6">
		<p class="text-muted-foreground">
			AI-driven analysis of your financial data. Processd entirely in the backend for complete
			self-hosted privacy.
		</p>
	</div>
{/if}

{#if reportStore.errorMsg}
	<p class="text-destructive mb-4 text-sm">{reportStore.errorMsg}</p>
{/if}

{#if reportStore.isGenerating}
	<div class="flex flex-col items-center justify-center py-12 fade-in">
		<Spinner class="size-6 text-muted-foreground mb-4" />
		<p class="text-muted-foreground text-sm">Analyzing data...</p>
	</div>
{:else if reportStore.reportData}
	<ReportBody data={reportStore.reportData} />
	<h2 class="mt-10">Generate a new report</h2>
	<ReportSetup {onGenerate} />
{:else}
	<ReportSetup {onGenerate} />
{/if}
