<script lang="ts">
	import { Plot, BarY, setPlotDefaults } from 'svelteplot';
	import { PERIOD_KEYS, patternUrl, type PeriodDatum } from './periods';

	let { series, color, uid }: { series: PeriodDatum[]; color: string; uid: string } = $props();

	setPlotDefaults({ bar: { borderRadius: 4 } });

	const maxAmount = $derived(Math.max(...series.map((s) => s.amount)) || 1);

	const patterned = $derived(
		series.filter((d) => d.pattern).map((d) => ({ ...d, fill: patternUrl(uid, d.pattern)! }))
	);
</script>

<Plot
	height={48}
	marginTop={4}
	marginBottom={4}
	marginRight={0}
	grid
	x={{ axis: false, domain: PERIOD_KEYS }}
	y={{ domain: [0, maxAmount], label: '' }}
>
	<BarY data={series} x="period" y="amount" fill={color} />
	<!-- pattern overlay, drawn on top; svelteplot uses url(#…) values as-is -->
	<BarY data={patterned} x="period" y="amount" fill={(d) => d.fill} />
</Plot>
