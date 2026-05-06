<script lang="ts">
	import "./layout.css";
	import favicon from "$lib/assets/favicon.svg";
	import { ModeWatcher } from "mode-watcher";
	import Navbar from "$lib/components/ui/navbar/Navbar.svelte";
	import Topbar from "$lib/components/ui/topbar/Topbar.svelte";

	let { children } = $props();
	let mainScrollY = $state(0);
</script>

<svelte:head>
	<link rel="icon" href={favicon} />

	<link rel="manifest" href="/manifest.webmanifest" />

	<meta name="apple-mobile-web-app-capable" content="yes" />
	<meta
		name="apple-mobile-web-app-status-bar-style"
		content="black-translucent"
	/>
	<meta name="apple-mobile-web-app-title" content="VIS-Ledger" />
	<link rel="apple-touch-icon" href="/icon-512x512.png" />
</svelte:head>

<ModeWatcher />

<div class="fixed top-0 left-0 w-full h-dvh flex flex-col overflow-hidden">
	<Topbar yScroll={mainScrollY} />

	<main
		class="flex-1 touch-scroll overflow-y-auto max-w-3xl mx-auto w-full"
		onscroll={(e) => (mainScrollY = e.currentTarget.scrollTop)}
	>
		<div class="p-4 pt-[calc(3rem+env(safe-area-inset-top))]">
			{@render children()}
		</div>
	</main>

	<Navbar />
</div>
