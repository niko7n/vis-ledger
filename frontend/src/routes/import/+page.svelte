<script lang="ts">
  import { enhance } from "$app/forms";
  import Button from "$lib/components/ui/button/button.svelte";
  import AutoCategorization from "$lib/components/features/auto-categorization/AutoCategorization.svelte";
  import Section from "$lib/components/ui/section/Section.svelte";
  import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
  import Spinner from "$lib/components/ui/spinner/spinner.svelte";
  import { HugeiconsIcon } from "@hugeicons/svelte";
  import {
    FileUploadIcon,
    AlertCircleIcon,
    CheckmarkCircle02Icon,
  } from "@hugeicons/core-free-icons";
  import * as Alert from "$lib/components/ui/alert/index.js";

  let { form } = $props();
  let isUploading = $state(false);
  let fileSelected = $state(false);

  const handleFileChange = (e: Event) => {
    const target = e.target as HTMLInputElement;
    fileSelected = !!(target.files && target.files.length > 0);
    console.log(fileSelected);
  }
</script>

<PageTitle>Import</PageTitle>

<Section title="Upload" description="Here you can upload your bank statements.">
  <form
    method="POST"
    action="?/upload"
    enctype="multipart/form-data"
    use:enhance={() => {
      isUploading = true;
      return async ({ update }) => {
        isUploading = false;
        await update();
      };
    }}
    class="flex flex-col gap-4 pb-5"
  >
    <div class="grid gap-2">
      <label
        class="text-xs font-bold uppercase text-muted-foreground"
        for="upload"
      >
        CSV Upload
      </label>
      <input
        id="upload"
        name="csvFile"
        type="file"
        accept=".csv"
        onchange={handleFileChange}
        class="w-full rounded-base border-border bg-popover px-2 py-1.5 cursor-pointer file:mr-4 file:py-1 file:px-2 file:rounded-md file:border-0 file:text-sm file:bg-secondary file:text-secondary-foreground hover:file:bg-secondary"
      />
    </div>

    <Button
      type="submit"
      disabled={!fileSelected || isUploading}
      class="w-full {fileSelected ? 'cursor-pointer' : 'cursor-not-allowed'}"
    >
      {#if isUploading}
        <Spinner class="mr-2 h-4 w-4" />
        Uploading And Tagging File...
      {:else}
        <HugeiconsIcon
          icon={FileUploadIcon}
          strokeWidth={2}
          class="mr-2 h-4 w-4"
        />
        Upload CSV
      {/if}
    </Button>
  </form>

  {#if form?.success}
    <Alert.Root>
      <HugeiconsIcon icon={CheckmarkCircle02Icon} />
      <Alert.Title
        >Successfully uploaded {form.data.inserted} transactions!</Alert.Title
      >
    </Alert.Root>
  {/if}

  {#if form?.error}
    <Alert.Root variant="destructive">
      <HugeiconsIcon icon={AlertCircleIcon} />
      <Alert.Title>{form.error}</Alert.Title>
    </Alert.Root>
  {/if}
</Section>

<Section
  title="Auto-Tagging"
  description="Let the App auto tag your transactions. For every transaction where it is unsure, you will be aksed to review it."
>
  <AutoCategorization />
</Section>
