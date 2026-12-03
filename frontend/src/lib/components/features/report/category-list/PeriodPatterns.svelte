<script lang="ts">
	import { patternId } from './periods';

	let { uid }: { uid: string } = $props();
</script>

<!-- width/height 0 rather than display:none: Chrome won't draw patterns from a display:none SVG -->
<svg width="0" height="0" class="pointer-events-none absolute" aria-hidden="true">
	<defs>
		<pattern
			id={patternId(uid, 'stripes')}
			width="4"
			height="4"
			patternUnits="userSpaceOnUse"
			patternTransform="rotate(45)"
		>
			<line
				x1="0"
				y1="0"
				x2="0"
				y2="4"
				stroke-width="1.5"
				style="stroke: var(--color-background)"
			/>
		</pattern>
		<pattern id={patternId(uid, 'dots')} width="4" height="4" patternUnits="userSpaceOnUse">
			<circle cx="2" cy="2" r="0.9" style="fill: var(--color-background)" />
		</pattern>
	</defs>
</svg>
