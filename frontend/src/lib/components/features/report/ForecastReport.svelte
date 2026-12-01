<script lang="ts">
	import Card from '$lib/components/ui/card/Card.svelte';
	import type { CashFlowReport } from '$lib/types/Report';
	import type { Transaction } from '$lib/types/Transaction';

	let { data, transactions }: { data: CashFlowReport; transactions: Transaction[] } = $props();
</script>

<Card>
	I would like to have <input type="number" />€. How many of my selected time period do I need for
	this?
</Card>
