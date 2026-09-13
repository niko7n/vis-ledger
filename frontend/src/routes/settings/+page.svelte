<script>
  import SettingList from "$lib/components/features/setting-list/SettingList.svelte";
  import SettingListItem from "$lib/components/features/setting-list/SettingListItem.svelte";
  import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
  import {
    PaintBrush02Icon,
    DatabaseIcon,
    InformationCircleIcon,
  } from "@hugeicons/core-free-icons";
  import { resetMode, setMode, mode } from "mode-watcher";
  import { enhance } from "$app/forms";
  import Button from "$lib/components/ui/button/button.svelte";
  import DrawerClose from "$lib/components/ui/drawer/drawer-close.svelte";

  let { data } = $props();

  let currentDb = $derived(data.dbName.toLocaleLowerCase());
</script>

<PageTitle>Settings</PageTitle>

<div class="mb-10">
  <SettingList>
    <!-- Theme Setting -->
    <SettingListItem
      label="Theme"
      icon={PaintBrush02Icon}
      description="Select the theme."
      value={mode.current}
    >
      {#snippet children()}
        <!-- TODO: This needs heavy refactor -->
        <div class="flex flex-col gap-2">
          <Button
            class="text-left p-2 hover:bg-secondary rounded"
            onclick={() => setMode("light")}>Light</Button
          >
          <Button
            class="text-left p-2 hover:bg-secondary rounded"
            onclick={() => setMode("dark")}>Dark</Button
          >
          <Button
            class="text-left p-2 hover:bg-secondary rounded"
            onclick={() => resetMode()}>System Default</Button
          >
        </div>
      {/snippet}
    </SettingListItem>

    <!-- Database Setting -->
    <SettingListItem
      label="Database Name"
      icon={DatabaseIcon}
      description="The database name specifies which database you are working on. Only lowercase letters, numbers, hyphens, and underscores are allowed."
      value={currentDb}
    >
      {#snippet children()}
        <form
          method="POST"
          action="?/updateDatabase"
          use:enhance={() => {
            return async ({ update }) => {
              await update();
            };
          }}
          class="flex flex-col gap-4 p-2"
        >
          <div class="flex flex-col gap-2">
            <label
              for="dbName"
              class="text-xs font-bold uppercase text-muted-foreground"
              >Database Name</label
            >
            <input
              id="dbName"
              name="dbName"
              type="text"
              value={currentDb}
              required
              pattern="[a-z0-9-_]+"
              title="Only lowercase letters, numbers, hyphens, and underscores are allowed."
              oninput={(e) => {
                const target = e.currentTarget;
                target.value = target.value
                  .toLocaleLowerCase()
                  .replace(/[^a-z0-9-_]/g, "");
              }}
              class="w-full rounded-base border bg-popover cursor-pointer px-3 py-2"
            />
          </div>

          <DrawerClose>
            <Button class="w-full justify-start cursor-pointer" type="submit">
              Apply
            </Button>
          </DrawerClose>
        </form>
      {/snippet}
    </SettingListItem>
  </SettingList>
</div>

<SettingList>
  <SettingListItem label="About" icon={InformationCircleIcon}>
    {#snippet children()}
      <div class="p-4 text-sm text-muted-foreground">
        Name: Vis-Ledger <br />
        Version 0.0.1 <br />
      </div>
    {/snippet}
  </SettingListItem>
</SettingList>
