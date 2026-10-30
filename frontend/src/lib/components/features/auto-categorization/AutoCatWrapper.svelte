<script lang="ts">
	import { onMount } from 'svelte';
	import AutoCatCard from '$lib/components/features/auto-categorization/AutoCatCard.svelte';
	import AutoCatBody from './AutoCatBody.svelte';

	let { onClose }: { onClose?: () => void } = $props();

	let unCategorized: number = $state(0);
	let needCategorization = $derived(unCategorized !== null && unCategorized > 0);
	let layoverOpen = $state(false);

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

	let wasOpen = false;
	$effect(() => {
		if (wasOpen && !layoverOpen) {
			loadCount();
			onClose?.();
		}
		wasOpen = layoverOpen;
	});
</script>

{#if needCategorization}
	<div class="mb-5">
		<AutoCatCard missing={unCategorized} onOpen={() => (layoverOpen = true)} />
		<AutoCatBody bind:isLayoverOpen={layoverOpen} pendingCount={unCategorized} />
	</div>
{/if}
