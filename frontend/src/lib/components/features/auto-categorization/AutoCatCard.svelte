<script lang="ts">
	import Card from '$lib/components/ui/card/Card.svelte';
	import Button from '$lib/components/ui/button/button.svelte';
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import { WandSparkles } from '@hugeicons/core-free-icons';

	let { missing, triggerProps }: { missing: number; triggerProps?: Record<string, unknown> } =
		$props();
</script>

<Card>
	<div class="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-5">
		<div class="mb-2">
			<h2>Action Required</h2>
			<p class="text-sm text-muted-foreground">
				You have <span class="font-medium text-foreground">{missing}</span> transactions missing categorization.
				For every transaction where the algorithm is unsure, you will be aksed to review it.
			</p>
		</div>
		<Button class="w-full sm:w-auto gap-2 shrink-0" {...triggerProps}>
			<HugeiconsIcon icon={WandSparkles} />
			Auto-Categorize & Tag</Button
		>
	</div>
</Card>
