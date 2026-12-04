<script lang="ts">
	import { Plot, AreaY, Line } from 'svelteplot';
	import type { Transaction } from '$lib/types/Transaction';
	import { formatAmountString } from '$lib/utils/formatting';

	interface Props {
		transactions: Transaction[];
		height?: number;
		width?: number;
		class?: string;
		/** 'cumulative' = running net balance, 'daily' = net per day */
		mode?: 'cumulative' | 'daily';
	}

	let {
		transactions,
		height = 40,
		width,
		class: className = '',
		mode = 'cumulative'
	}: Props = $props();

	// Aggregate net amount per day, sorted chronologically
	const points = $derived.by(() => {
		const perDay = new Map<string, number>();
		for (const t of transactions) {
			const day = t.booking_date.slice(0, 10);
			perDay.set(day, (perDay.get(day) ?? 0) + t.amount);
		}

		let running = 0;
		return [...perDay.entries()]
			.sort(([a], [b]) => a.localeCompare(b))
			.map(([day, net]) => {
				running += net;
				return { date: new Date(day), value: mode === 'cumulative' ? running : net };
			});
	});

	const net = $derived(transactions.reduce((sum, t) => sum + t.amount, 0));
	const isProfit = $derived(net > 0);
</script>

{#if points.length > 1}
	<span
		class="{width ? 'inline-block align-middle' : 'block w-full'} {isProfit
			? 'text-(--positive)'
			: 'text-(--negative)'} {className}"
		style={width ? `width: ${width}px` : undefined}
		title={formatAmountString(net)}
	>
		<Plot {height} margin={0} x={{ axis: false }} y={{ axis: false, grid: false }}>
			<AreaY data={points} x="date" y="value" fill="currentColor" fillOpacity={0.2} />
			<Line data={points} x="date" y="value" stroke="currentColor" strokeWidth={1.5} />
		</Plot>
	</span>
{/if}
