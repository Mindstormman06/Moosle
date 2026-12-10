<!-- @component The navigation column: the app's pages, and the account menu at the bottom. -->
<script lang="ts">
  import moose from "../assets/moose.png";
  import { useApp } from "../lib/context";
  import type { Page } from "../lib/store.svelte";
  import AccountMenu from "./AccountMenu.svelte";

  const { store, actions } = useApp();
  const pages: { page: Page; label: string; keys: string }[] = [
    { page: "dashboard", label: "Dashboard", keys: "Ctrl+1" },
    { page: "settings", label: "Settings", keys: "Ctrl+," },
  ];
</script>

<nav>
  <div class="brand"><img src={moose} alt="" />Moosle</div>
  {#each pages as item (item.page)}
    <button id="nav-{item.page}" class="item" class:current={store.page === item.page}
      aria-current={store.page === item.page ? "page" : undefined} title={item.keys}
      onclick={() => { actions.showPage(item.page); }}>
      {item.label}
    </button>
  {/each}
  <div class="spacer"></div>
  <AccountMenu />
</nav>

<style>
  nav {
    display: flex; flex-direction: column; gap: 2px; padding: 14px 10px;
    background: var(--surface); border-right: 1px solid var(--border);
  }
  .brand { display: flex; align-items: center; gap: 8px; font-size: 18px; padding: 0 6px 14px; }
  .brand img { width: 30px; height: 30px; }
  .item { text-align: left; background: transparent; color: var(--text); padding: 8px 10px; }
  .item:hover { background: var(--bg); }
  .item.current { background: var(--bg); color: var(--accent); font-weight: 600; }
  .spacer { flex: 1; }
</style>
