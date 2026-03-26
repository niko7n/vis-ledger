<script lang="ts">
	import Button from "$lib/components/ui/button/button.svelte";
	import { toggleMode } from "mode-watcher";
</script>

<h1 class="scroll-m-20 text-4xl font-extrabold tracking-tight text-balance">Welcome to SvelteKit</h1>
<p>Visit <a href="https://svelte.dev/docs/kit">svelte.dev/docs/kit</a> to read the documentation</p>
<Button onclick={toggleMode} variant="outline">Toggle</Button>
