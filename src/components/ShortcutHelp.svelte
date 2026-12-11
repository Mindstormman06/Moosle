<!-- @component The keyboard shortcuts, in a dialog over the window. Esc, F1 or the close button shut it. -->
<script lang="ts">
  import { useApp } from "../lib/context";
  import { SHORTCUTS } from "../lib/shortcuts";

  const { actions } = useApp();
  let close = $state<HTMLButtonElement | null>(null);
  $effect(() => { close?.focus(); });
</script>

<div class="backdrop" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) actions.toggleShortcuts(); }}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="shortcuts-title">
    <header>
      <h2 id="shortcuts-title">Keyboard shortcuts</h2>
      <button bind:this={close} class="ghost" onclick={() => { actions.toggleShortcuts(); }}>Close</button>
    </header>
    {#each SHORTCUTS as section (section.group)}
      <h3>{section.group}</h3>
      <dl>
        {#each section.keys as [keys, what] (keys)}
          <dt><kbd>{keys}</kbd></dt>
          <dd>{what}</dd>
        {/each}
      </dl>
    {/each}
    <p class="muted small">Your mouse's back and forward buttons go back and forward too.</p>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgb(0 0 0 / 0.35); display: grid; place-items: center; z-index: 20; }
  .dialog {
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); box-shadow: var(--shadow);
    padding: 18px 22px; width: min(560px, calc(100vw - 40px)); max-height: calc(100vh - 60px); overflow-y: auto;
  }
  header { display: flex; align-items: center; justify-content: space-between; }
  h2 { font-size: 17px; margin: 0; }
  h3 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); margin: 18px 0 8px; }
  dl { display: grid; grid-template-columns: 190px 1fr; gap: 8px 16px; margin: 0; align-items: baseline; }
  dt { margin: 0; }
  dd { margin: 0; }
  kbd {
    font: inherit; font-size: 12px; padding: 2px 7px; border: 1px solid var(--border); border-bottom-width: 2px;
    border-radius: 5px; background: var(--bg); white-space: nowrap;
  }
  .small { font-size: 12px; margin: 16px 0 0; }
</style>
