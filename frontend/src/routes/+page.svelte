<script lang="ts">
	import Button from "$lib/components/ui/button/button.svelte";
	import { toggleMode } from "mode-watcher";

	let status = $state("Not checked");

	async function checkHealth() {
		try {
			const response = await fetch("/api/health");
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
</script>

<h1 class="text-4xl font-extrabold tracking-tight text-balance mb-10">
	Overview
</h1>

<Button onclick={toggleMode} variant="outline">Toggle</Button>
<Button onclick={checkHealth}>Check Server</Button>
<p>Result : {status}</p>

<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
<div>test</div>
