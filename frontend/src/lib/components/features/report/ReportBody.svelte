<script lang="ts">
	let { data }: { data: any } = $props();

	const formatDuration = (nanoseconds: number) => {
		const seconds = nanoseconds / 1_000_000_000;

		if (seconds < 60) {
			return `${seconds.toFixed(2)} seconds`;
		}

		const minutes = Math.floor(seconds / 60);
		const remainingSeconds = (seconds % 60).toFixed(0);
		return `${minutes} min ${remainingSeconds} sec`;
	};
</script>

<p class="text-xs text-muted-foreground">
	Thought for {formatDuration(data.total_duration)}
</p>
<div class="mt-2">
	<p class="text-sm">{JSON.stringify(data.report, null, 2)}</p>
</div>
