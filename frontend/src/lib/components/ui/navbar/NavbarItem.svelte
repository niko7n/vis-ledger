<script lang="ts">
    import { HugeiconsIcon } from "@hugeicons/svelte";

    let {
        icon,
        text,
        active = false,
    } = $props<{ icon: any; text: string; active?: boolean }>();
</script>

<div
    class="flex flex-col items-center"
    class:active-style={active}
    class:inactive-style={!active}
>
    <HugeiconsIcon {icon} strokeWidth={2} size={30} />
    <p class="text-xs font-normal">{text}</p>
</div>

<style>
    .active-style {
        color: var(--color-primary);
    }

    .inactive-style {
        color: var(--color-secondary-foreground);
    }
</style>
