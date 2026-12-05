<script lang="ts">
	import { Plot, AreaY, Line, BarY } from 'svelteplot';
	import type { Transaction } from '$lib/types/Transaction';
	import { formatAmountString } from '$lib/utils/formatting';

	interface Props {
		transactions: Transaction[];
		height?: number;
		width?: number;
		color?: string;
		start?: string;
		end?: string;
		class?: string;
		/** 'cumulative' = running net balance, 'daily' = net per day */
		mode?: 'cumulative' | 'daily';
	}

	let {
		transactions,
		height = 40,
		width,
		color,
		start,
		end,
		class: className = '',
		mode = 'cumulative'
	}: Props = $props();

	// Aggregate net amount per day, sorted chronologically
	const points = $derived.by(() => {
		const perDay: Record<string, number> = {};
		for (const t of transactions) {
			const day = t.booking_date.slice(0, 10);
			perDay[day] = (perDay[day] ?? 0) + t.amount;
		}
		const days = Object.keys(perDay).sort();
		if (!days.length) return [];

		const out: { date: Date; value: number }[] = [];
		let running = 0;
		const last = new Date(end ?? days[days.length - 1]);
		for (let d = new Date(start ?? days[0]); d <= last; d.setUTCDate(d.getUTCDate() + 1)) {
			const key = d.toISOString().slice(0, 10);
			const net = perDay[key] ?? 0;
			running += net;
			out.push({ date: new Date(key), value: mode === 'cumulative' ? running : net });
		}
		return out;
	});

	const net = $derived(transactions.reduce((sum, t) => sum + t.amount, 0));
	const isProfit = $derived(net > 0);
</script>

{#if points.length > 1}
	<span
		class="{width ? 'inline-block align-middle' : 'block w-full'} {color
			? ''
			: isProfit
				? 'text-(--positive)'
				: 'text-(--negative)'} {className}"
		style="{width ? `width: ${width}px;` : ''}{color ? `color:${color};` : ''}"
		title={formatAmountString(net)}
	>
		<Plot {height} margin={0} x={{ axis: false }} y={{ axis: false, grid: false }}>
			{#if mode === 'cumulative'}
				<AreaY data={points} x="date" y="value" fill="currentColor" fillOpacity={0.2} />
				<Line data={points} x="date" y="value" stroke="currentColor" strokeWidth={1.5} />
			{:else}
				<BarY data={points} x="date" y="value" fill="currentColor" />
			{/if}
		</Plot>
	</span>
{/if}
