<script lang="ts">
  import { HugeiconsIcon } from "@hugeicons/svelte";
  import Separator from "$lib/components/ui/separator/separator.svelte";
  import * as Drawer from "$lib/components/ui/drawer/index.js";
  import Button, {
    buttonVariants,
  } from "$lib/components/ui/button/button.svelte";
  import type { Snippet } from "svelte";

  // Define the interface for our props
  interface Props {
    icon?: any;
    label: string;
    description?: string;
    value?: string | Snippet;
    children: Snippet;
  }

  // Destructure props with Svelte 5 runes
  let { icon, label, description, value, children }: Props = $props();
</script>

<li class="group relative flex flex-col px-1">
  <Drawer.Root>
    <Drawer.Trigger>
      <div
        class="flex w-full items-center justify-between py-3 group-first:pt-0 group-last:pb-0 cursor-pointer"
      >
        <div class="flex items-center gap-3">
          <span
            class="flex h-5 w-5 items-center justify-center text-muted-foreground"
          >
            <HugeiconsIcon {icon} strokeWidth={2} class="w-full h-full" />
          </span>
          <span class="leading-none text-foreground">{label}</span>
        </div>

        <!-- Display the current value preview -->
        <div class="text-sm text-muted-foreground">
          {#if typeof value === "function"}
            {@render value()}
          {:else}
            {value || ""}
          {/if}
        </div>
      </div>
    </Drawer.Trigger>
    <Drawer.Content>
      <div class="mx-auto w-full max-w-sm">
        <Drawer.Header>
          <Drawer.Title>{label}</Drawer.Title>
          {#if description}<Drawer.Description>{description}</Drawer.Description
            >{/if}
        </Drawer.Header>

        <div class="space-y-6 p-5 mx-auto max-w-3xl">
          {@render children?.()}
        </div>
      </div>
    </Drawer.Content>
  </Drawer.Root>

  <Separator class="group-last:hidden" />
</li>
