<script lang="ts">
	import { HugeiconsIcon } from '@hugeicons/svelte';
	import TransactionItem from './TransactionItem.svelte';
	import { InformationCircleIcon } from '@hugeicons/core-free-icons';
	import Card from '$lib/components/ui/card/Card.svelte';
	import Button from '$lib/components/ui/button/button.svelte';
	import type { Transaction } from '$lib/types/Transaction';

	interface Props {
		transactions: Transaction[];
	}

	let { transactions = $bindable() }: Props = $props();
</script>

{#if transactions.length === 0}
	<div class="my-8">
		<div class="flex items-center gap-3">
			<HugeiconsIcon size={20} icon={InformationCircleIcon} />
			<p>No transactions available for this period.</p>
		</div>
		<Button class="mt-2 w-full" href="/import">Add transactions</Button>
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
