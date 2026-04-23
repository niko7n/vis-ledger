<script lang="ts">
	import Button from "$lib/components/ui/button/button.svelte";
	import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
	import { toggleMode } from "mode-watcher";
</script>

<PageTitle>Overview</PageTitle>
<Button onclick={toggleMode} variant="outline">Temp Toggle</Button>
