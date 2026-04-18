<script lang="ts">
    import NavbarItem from "./NavbarItem.svelte";
    import { Settings01Icon } from "@hugeicons/core-free-icons";
    import { TransactionHistoryIcon } from "@hugeicons/core-free-icons";

    let activeTab = $state("transactions");
</script>

<footer class="bg-card/80 border-t flex-none backdrop-blur-md pt-1">
    <div class="flex items-center justify-around">
        <button class="hover:cursor-pointer" onclick={() => (activeTab = "transactions")}>
            <NavbarItem
                icon={TransactionHistoryIcon}
                text="Transactions"
                active={activeTab === "transactions"}
            />
        </button>

        <button class="hover:cursor-pointer" onclick={() => (activeTab = "settings")}>
            <NavbarItem
                icon={Settings01Icon}
                text="Settings"
                active={activeTab === "settings"}
            />
        </button>
    </div>
</footer>
