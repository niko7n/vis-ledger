<script lang="ts">
  import NavbarItem from "./NavbarItem.svelte";
  import {
    Settings01Icon,
    TransactionHistoryIcon,
    DashboardSquare01Icon,
    Upload01Icon,
    BitcoinPresentationIcon,
  } from "@hugeicons/core-free-icons";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";

  const navigate = (event: MouseEvent, path: string) => {
    event.preventDefault();
    goto(path, { replaceState: true });
  };
</script>

<footer class="pt-2 border-t border-border z-100">
  <div class="flex items-center justify-around">
    <a href="/transactions" onclick={(e) => navigate(e, "/transactions")}>
      <NavbarItem
        icon={TransactionHistoryIcon}
        text="Transactions"
        active={page.route.id === "/transactions"}
      />
    </a>
    <a href="/import" onclick={(e) => navigate(e, "/import")}>
      <NavbarItem
        icon={Upload01Icon}
        text="Import"
        active={page.route.id === "/import"}
      />
    </a>
    <a href="/report" onclick={(e) => navigate(e, "/report")}>
      <NavbarItem
        icon={BitcoinPresentationIcon}
        text="Report"
        active={page.route.id === "/report"}
      />
    </a>
    <a href="/" onclick={(e) => navigate(e, "/")}>
      <NavbarItem
        icon={DashboardSquare01Icon}
        text="Overview"
        active={page.route.id === "/"}
      />
    </a>
    <a href="/settings" onclick={(e) => navigate(e, "/settings")}>
      <NavbarItem
        icon={Settings01Icon}
        text="Settings"
        active={page.route.id === "/settings"}
      />
    </a>
  </div>
</footer>
