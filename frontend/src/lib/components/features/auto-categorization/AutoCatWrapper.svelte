<script lang="ts">
	import { onMount } from "svelte";
	import AutoCatCard from "$lib/components/features/auto-categorization/AutoCatCard.svelte";
	import AutoCatMain from "./AutoCatMain.svelte";

	let unCategorized: number = $state(0);
	let needCategorization = $derived(unCategorized !== null && unCategorized > 0);
	let layoverOpen = $state(false);

	onMount(async () => {
		try {
			const response = await fetch(`/api/transactions/untagged`);
			const data = await response.json();
			unCategorized = data.data.length;
		} catch (err) {
			console.error("Failed to fetch untagged count", err);
			unCategorized = 0;
		}
	});
</script>

{#if needCategorization}
	<div class="mb-5">
		<AutoCatCard missing={unCategorized} onOpen={() => (layoverOpen = true)} />
		<AutoCatMain bind:isLayoverOpen={layoverOpen} pendingCount={unCategorized} />
	</div>
{/if}
