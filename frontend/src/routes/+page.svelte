<script lang="ts">
	import Button from "$lib/components/ui/button/button.svelte";
	import { toggleMode } from "mode-watcher";
</script>

<h1 class="text-4xl font-extrabold tracking-tight text-balance mb-10">
	Overview
</h1>

<Button onclick={toggleMode} variant="outline">Temp Toggle</Button>
