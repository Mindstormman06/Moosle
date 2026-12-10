<!-- @component The active account's name, opening a menu to switch accounts, add one, or sign out. -->
<script lang="ts">
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();
  let open = $state(false);
  let root: HTMLElement | undefined = $state();

  function closeOnOutside(event: MouseEvent) {
    if (open && root && event.target instanceof Node && !root.contains(event.target)) open = false;
  }

  function closeOnEscape(event: KeyboardEvent) {
    if (event.key === "Escape") open = false;
  }

  function choose(action: () => unknown) {
    open = false;
    void action();
  }
</script>

<svelte:window onclick={closeOnOutside} onkeydown={closeOnEscape} />

<div class="menu-root" bind:this={root}>
  <button id="btn-account" class="ghost trigger" aria-haspopup="menu" aria-expanded={open} onclick={() => (open = !open)}>
    {decode(store.active?.fullname ?? "")}
  </button>
  {#if open}
    <div class="menu" role="menu">
      {#each store.accounts as account (account.id)}
        <button role="menuitemradio" aria-checked={account.id === store.active?.id}
          class="item account" onclick={() => { choose(() => actions.switchAccount(account.id)); }}>
          <span class="check">{account.id === store.active?.id ? "✓" : ""}</span>
          <span class="who">
            <span>{decode(account.fullname)}</span>
            <span class="muted small">{decode(account.siteName)} · {account.username}{store.canEnter(account) ? "" : " · signed out"}</span>
          </span>
        </button>
      {/each}
      <hr />
      <button role="menuitem" class="item" onclick={() => { choose(() => { actions.addAccount(); }); }}>Add account…</button>
      <button id="btn-logout" role="menuitem" class="item" onclick={() => { choose(() => actions.logout()); }}>Sign out</button>
    </div>
  {/if}
</div>

<style>
  .menu-root { position: relative; }
  .trigger { font-weight: 600; }
  .menu {
    position: absolute; right: 0; top: calc(100% + 6px); z-index: 10; min-width: 260px;
    display: flex; flex-direction: column; padding: 6px;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.18);
  }
  .item { text-align: left; background: transparent; color: var(--text); padding: 8px 10px; }
  .item:hover { background: var(--bg); }
  .account { display: flex; gap: 8px; align-items: flex-start; }
  .check { width: 14px; color: var(--accent); }
  .who { display: flex; flex-direction: column; }
  .small { font-size: 12px; }
  hr { border: none; border-top: 1px solid var(--border); margin: 6px 0; width: 100%; }
</style>
