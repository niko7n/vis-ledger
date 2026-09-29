<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import TransactionItem from './TransactionItem.svelte';
	import { InformationCircleIcon } from '@hugeicons/core-free-icons';
	import Card from '$lib/components/ui/card/Card.svelte';
	import type { Transaction } from '$lib/types/Transaction';

	interface Props {
		transactions: Transaction[];
	}

	let { transactions = $bindable() }: Props = $props();
</script>

{#if transactions.length === 0}
	<div class="flex pt-4 items-center gap-3">
		<HugeiconsIcon size={20} icon={InformationCircleIcon} />
		<p>No transactions found.</p>
	</div>
{:else}
	<Card>
		<ul>
			{#each transactions as _, i}
				<TransactionItem bind:transaction={transactions[i]} />
			{/each}
		</ul>
	</Card>
{/if}
