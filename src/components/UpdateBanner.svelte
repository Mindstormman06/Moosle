<!-- @component A bar across the top of the page when a newer Moosle is out: restart into it, download it where this copy can't install it, or put it off until next launch. -->
<script lang="ts">
  import { useApp } from "../lib/context";

  const { store, actions } = useApp();
</script>

{#if store.update && !store.updateDismissed}
  <div class="banner" role="status">
    <span><strong>Moosle {store.update.version}</strong> is out.</span>
    {#if store.updateMessage}<span class="error">{store.updateMessage}</span>{/if}
    <span class="spacer"></span>
    {#if store.updateStatus?.installable}
      <button class="primary" disabled={store.installingUpdate} onclick={() => actions.updates.install()}>
        {store.installingUpdate ? "Installing…" : "Restart to update"}
      </button>
    {:else if store.updateStatus}
      {@const releases = store.updateStatus.releases}
      <button class="primary" onclick={() => actions.open(releases)}>Download</button>
    {/if}
    <button class="ghost" disabled={store.installingUpdate} onclick={() => { actions.updates.dismiss(); }}>Later</button>
  </div>
{/if}

<style>
  .banner {
    display: flex; align-items: center; gap: 10px; padding: 8px var(--page-pad);
    background: var(--surface); border-bottom: 1px solid var(--border); font-size: 13px;
  }
  .spacer { flex: 1; }
  .primary { padding: 5px 12px; }
  .ghost { padding: 5px 12px; }
</style>
