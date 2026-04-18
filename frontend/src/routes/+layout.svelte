<script lang="ts">
	import "./layout.css";
	import favicon from "$lib/assets/favicon.svg";
	import { ModeWatcher } from "mode-watcher";
	import Navbar from "$lib/components/ui/navbar/Navbar.svelte";
	import Topbar from "$lib/components/ui/topbar/Topbar.svelte";

	let { children } = $props();
</script>

<svelte:head
	><link rel="icon" href={favicon} />
	<meta
		name="viewport"
		content="width=device-width, initial-scale=1, viewport-fit=cover"
	/>
	<meta name="apple-mobile-web-app-capable" content="yes" />

	<meta
		name="apple-mobile-web-app-status-bar-style"
		content="black-translucent"
	/>

	<!-- TODO: (18.04.2026) Add PWA Icon-->
	<!-- <link rel="apple-touch-icon" href="/apple-touch-icon.png" /> -->
</svelte:head>

<ModeWatcher />

<div class="flex flex-col h-dvh w-full overflow-hidden bg-background">
	<Topbar />

	<main class="flex-1 touch-scroll">
		{@render children()}
	</main>

	<Navbar />
</div>
