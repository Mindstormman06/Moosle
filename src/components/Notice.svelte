<!-- @component The latest word on something the user did with a file, such as where a download went, until it is dismissed. -->
<script lang="ts">
  import { useApp } from "../lib/context";

  const { store, actions } = useApp();
</script>

{#if store.notice}
  {@const notice = store.notice}
  <div class="notice" class:error={notice.error} role={notice.error ? "alert" : "status"}>
    <span class="text">{notice.text}</span>
    {#if notice.path}
      <button class="link" onclick={() => notice.path && actions.courses.showInFolder(notice.path)}>Show in folder</button>
    {/if}
    <button class="link close" aria-label="Dismiss" onclick={() => { actions.courses.dismissNotice(); }}>✕</button>
  </div>
{/if}

<style>
  .notice {
    position: fixed; right: 18px; bottom: 18px; max-width: min(560px, calc(100vw - 260px)); z-index: 20;
    display: flex; align-items: center; gap: 10px; padding: 10px 12px;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    box-shadow: 0 6px 24px rgb(0 0 0 / 0.25); font-size: 13px;
  }
  .notice.error { border-color: var(--danger); color: var(--danger); }
  .text { overflow-wrap: anywhere; }
  .close { color: var(--muted); }
</style>
