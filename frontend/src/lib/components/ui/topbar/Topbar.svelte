<script lang="ts">
    import { page } from "$app/state";
    let { yScroll = 0 } = $props();

    let isScrolled = $derived(yScroll > 50);

    const routeTitles: Record<string, string> = {
        "/": "Overview",
        "/transactions": "Transactions",
        "/settings": "Settings",
        "/upload": "Upload",
    };

    let currentTitle = $derived(routeTitles[page.route.id ?? ""]);
</script>

<header
    class="absolute top-0 left-0 w-full z-20 pt-[env(safe-area-inset-top)] border-transparent transition-all duration-100"
    class:scrolled-header={isScrolled}
>
    <div class="flex items-center justify-center h-12 px-4">
        <h3
            class="font-bold transition-opacity duration-200"
            class:opacity-100={isScrolled}
            class:opacity-0={!isScrolled}
        >
            {currentTitle}
        </h3>
    </div>
</header>

<style>
    .scrolled-header {
        backdrop-filter: blur(12px);
        -webkit-backdrop-filter: blur(12px);
        background-color: color-mix(
            in srgb,
            var(--background),
            transparent 20%
        );
        border-bottom: 1px solid var(--border);
    }
</style>
