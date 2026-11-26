<script lang="ts">
	import { onMount } from 'svelte';
	import AutoCatBody from './AutoCatBody.svelte';

	let { onClose }: { onClose?: () => void } = $props();

	let unCategorized: number = $state(0);
	let needCategorization = $derived(unCategorized !== null && unCategorized > 0);

	const loadCount = async () => {
		try {
			const response = await fetch(`/api/transactions/untagged`);
			const data = await response.json();
			unCategorized = data.data.length;
		} catch (err) {
			console.error('Failed to fetch untagged count', err);
			unCategorized = 0;
		}
	};

	onMount(loadCount);
</script>

{#if needCategorization}
	<div class="mb-5">
		<AutoCatBody
			pendingCount={unCategorized}
			onClose={() => {
				loadCount();
				onClose?.();
			}}
		/>
	</div>
{/if}
