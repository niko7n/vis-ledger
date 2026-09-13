<script>
  import SettingList from "$lib/components/features/setting-list/SettingList.svelte";
  import SettingListItem from "$lib/components/features/setting-list/SettingListItem.svelte";
    import Button from "$lib/components/ui/button/button.svelte";
  import PageTitle from "$lib/components/ui/page-title/PageTitle.svelte";
  import {
    PaintBrush02Icon,
    DatabaseIcon,
    InformationCircleIcon,
  } from "@hugeicons/core-free-icons";
</script>

<PageTitle>Report</PageTitle>

<p>Generate your personal monthly or yearly report of your income and expenses. First select if you want a report for a month or year?</p>
<Button>Month</Button>
<Button>Year</Button>
<p>Next select the specific month/year. After that I will start generating your report.</p>
<p>This will be the generated text here. It will talk about the last month.</p>
