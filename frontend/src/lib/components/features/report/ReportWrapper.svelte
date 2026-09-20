<script lang="ts">
	import Spinner from '$lib/components/ui/spinner/spinner.svelte';
	import ReportBody from './ReportBody.svelte';
	import ReportSetup from './ReportSetup.svelte';
	import { WidgetRegistry } from '$lib/registry/Widgets';
	let isGenerating = $state(false);
	let reportData = $state<any>(null);
	let errorMsg = $state<string | null>(null);

	const onGenerate = async (config: { from: string; to: string; think: boolean }) => {
		isGenerating = true;
		errorMsg = null;
		reportData = null;

		const availableVis = Object.keys(WidgetRegistry);
		const payload = {
			...config,
			available_vis: availableVis
		};

		try {
			const response = await fetch('api/generate-report', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify(payload)
			});

			if (!response.ok) {
				const errData = await response.json().catch(() => ({}));
				throw new Error(errData.message || 'Failed to generate report.');
			}

			reportData = await response.json();
		} catch (err: any) {
			errorMsg = err.message;
		} finally {
			isGenerating = false;
		}
	};
</script>

{#if !reportData && !isGenerating}
	<div class="mb-6">
		<p class="text-muted-foreground text-sm mt-1">
			AI-driven analysis of your financial data. Processd entirely on your device for complete
			privacy.
		</p>
	</div>
{/if}

{#if errorMsg}
	<p class="text-destructive mb-4 text-sm">{errorMsg}</p>
{/if}

{#if isGenerating}
	<div class="flex flex-col items-center justify-center py-12 fade-in">
		<Spinner class="size-6 text-muted-foreground mb-4" />
		<p class="text-muted-foreground text-sm">Analyzing data...</p>
	</div>
{:else if reportData}
	<ReportBody data={reportData} />
{:else}
	<ReportSetup {onGenerate} />
{/if}
