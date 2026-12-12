<!-- @component One dashboard widget: its name, what it shows, and while the dashboard is being arranged, a handle to drag it by and buttons to move it up, down and across columns, widen its column and hide it. `moves` says which ways it can go. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  import type { WidgetSlot } from "../../bindings";
  import { WIDGET_NAMES } from "../../lib/actions/dashboard";
  import { useApp } from "../../lib/context";

  let { place, moves, dragging, ongrab, count, tools, children }: {
    place: WidgetSlot;
    moves: { up: boolean; down: boolean; left: boolean; right: boolean };
    dragging: boolean;
    ongrab: (event: PointerEvent) => void;
    count?: number;
    tools?: Snippet;
    children: Snippet;
  } = $props();
  const { store, actions } = useApp();
  const name = $derived(WIDGET_NAMES[place.widget]);
</script>

<section class="widget" class:wide={place.wide} class:dragging class:editing={store.editingDashboard}
  data-widget={place.widget} aria-label={name}>
  <h2>
    {#if store.editingDashboard}
      <button class="grip" title="Drag to move" aria-label="Drag {name} to move it" onpointerdown={ongrab}>
        <svg viewBox="0 0 10 16" width="10" height="16" aria-hidden="true">
          {#each [3, 8, 13] as y (y)}<circle cx="2.5" cy={y} r="1.4" /><circle cx="7.5" cy={y} r="1.4" />{/each}
        </svg>
      </button>
    {/if}
    <span class="name">{name}</span>
    {#if count !== undefined}<span class="count">{count}</span>{/if}
    <span class="tools">
      {#if store.editingDashboard}
        <button class="ghost tool" disabled={!moves.left} title="Move to the column on the left" aria-label="Move {name} left"
          onclick={() => actions.dashboard.moveAcross(place.widget, -1)}>←</button>
        <button class="ghost tool" disabled={!moves.up} title="Move up" aria-label="Move {name} up"
          onclick={() => actions.dashboard.move(place.widget, -1)}>↑</button>
        <button class="ghost tool" disabled={!moves.down} title="Move down" aria-label="Move {name} down"
          onclick={() => actions.dashboard.move(place.widget, 1)}>↓</button>
        <button class="ghost tool" disabled={!moves.right} title="Move to the column on the right" aria-label="Move {name} right"
          onclick={() => actions.dashboard.moveAcross(place.widget, 1)}>→</button>
        <button class="ghost tool" aria-pressed={place.wide} title="Take twice the width"
          onclick={() => actions.dashboard.toggleWide(place.widget)}>
          {place.wide ? "Narrow" : "Wide"}
        </button>
        <button class="ghost tool" onclick={() => actions.dashboard.hide(place.widget)}>Hide</button>
      {:else}
        {@render tools?.()}
      {/if}
    </span>
  </h2>
  <div class="body">{@render children()}</div>
</section>

<style>
  .widget {
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    padding: 14px 16px; min-width: 0; display: flex; flex-direction: column; max-height: 460px;
    width: var(--widget-width, auto); max-width: 100%;
  }
  .widget.wide { width: var(--wide-width, auto); }
  .widget.editing { border-style: dashed; }
  .widget.dragging { opacity: 0.55; outline: 2px solid var(--accent); }
  h2 { font-size: 15px; margin: 0 0 12px; display: flex; align-items: center; gap: 8px; min-height: 26px; }
  .count { color: var(--muted); font-weight: 400; }
  .tools { margin-left: auto; display: flex; gap: 4px; }
  .tool { padding: 2px 9px; font-size: 12px; }
  .grip {
    background: transparent; padding: 4px; cursor: grab; touch-action: none; display: flex;
    fill: var(--muted); border-radius: 5px;
  }
  .grip:hover { background: var(--bg); }
  .dragging .grip { cursor: grabbing; }
  .body { overflow-y: auto; min-height: 0; flex: 1; }
</style>
