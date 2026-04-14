<script lang="ts">
	import Button from "$lib/components/ui/button/button.svelte";
	import { toggleMode } from "mode-watcher";

	let status = $state("Not checked");

	async function checkHealth() {
		try {
			const response = await fetch(
				"/api/health",
			);
			const data = await response.json();

			// Log it to the console as requested
			console.log("Health Check Result:", data);

			// Update the UI state just so you know it worked
			status = `${data.status}: ${data.message}`;
		} catch (error) {
			console.error("Fetch failed:", error);
			status = "Error: Could not reach server";
		}
	}
	let { data } = $props();
</script>

<h1 class="scroll-m-20 text-4xl font-extrabold tracking-tight text-balance">
	Welcome to SvelteKit
</h1>
<p>
	Visit <a href="https://svelte.dev/docs/kit">svelte.dev/docs/kit</a> to read
	the documentation
</p>
<Button onclick={toggleMode} variant="outline">Toggle</Button>
<Button onclick={checkHealth}>Check Server</Button>

<p>Result : {status}</p>
