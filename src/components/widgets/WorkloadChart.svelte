<!-- @component How much is due on each of the next two weeks' days: one bar per day for what isn't done yet, with the day's items on hover or focus. -->
<script lang="ts">
  import type { Deadline } from "../../bindings";
  import { decode } from "../../lib/text";

  const DAYS = 14;
  const SHOWN = 4;
  let { deadlines }: { deadlines: Deadline[] } = $props();

  const days = $derived.by(() => {
    const now = new Date();
    return Array.from({ length: DAYS }, (_, i) => {
      const start = new Date(now.getFullYear(), now.getMonth(), now.getDate() + i);
      const end = new Date(now.getFullYear(), now.getMonth(), now.getDate() + i + 1);
      const items = deadlines.filter((d) => !d.done && d.due * 1000 >= start.getTime() && d.due * 1000 < end.getTime());
      const weekend = start.getDay() === 0 || start.getDay() === 6;
      return { start, items, weekend, today: i === 0 };
    });
  });
  const most = $derived(Math.max(1, ...days.map((d) => d.items.length)));
  const total = $derived(days.reduce((sum, d) => sum + d.items.length, 0));
  const busiest = $derived(days.reduce((a, b) => (b.items.length > a.items.length ? b : a)));
  let shown = $state<number | null>(null);
  const hovered = $derived(shown === null ? null : days[shown]);

  const dayName = (d: Date) => d.toLocaleDateString([], { weekday: "short", month: "short", day: "numeric" });
  const letter = (d: Date) => d.toLocaleDateString([], { weekday: "narrow" });
</script>

<p class="summary">
  {#if total === 0}
    Nothing due in the next two weeks.
  {:else}
    <strong>{total}</strong> due in the next two weeks.
    {#if busiest.items.length > 1}The busiest day is {dayName(busiest.start)}, with {busiest.items.length}.{/if}
  {/if}
</p>
<div class="plot" role="group" aria-label="Items due each day for the next two weeks">
  <span class="top" aria-hidden="true">{most}</span>
  <div class="grid" aria-hidden="true"></div>
  {#each days as day, i (day.start.getTime())}
    <button type="button" class="day" class:weekend={day.weekend}
      aria-label="{dayName(day.start)}: {day.items.length} due"
      onpointerenter={() => (shown = i)} onpointerleave={() => (shown = null)}
      onfocus={() => (shown = i)} onblur={() => (shown = null)}>
      <span class="track">
        <span class="bar" class:zero={day.items.length === 0}
          style:height={day.items.length === 0 ? "2px" : `${String((day.items.length / most) * 100)}%`}></span>
      </span>
      <span class="label" class:today={day.today}>{letter(day.start)}<br />{day.start.getDate()}</span>
    </button>
  {/each}
  {#if hovered && shown !== null}
    <div class="tip" role="status" style:left="{String(((shown + 0.5) / DAYS) * 100)}%"
      class:left={shown < 3} class:right={shown > DAYS - 4}>
      <strong>{dayName(hovered.start)}</strong> · {hovered.items.length} due
      {#each hovered.items.slice(0, SHOWN) as item (item.key)}
        <div class="item">{decode(item.name)}</div>
      {/each}
      {#if hovered.items.length > SHOWN}<div class="item muted">and {hovered.items.length - SHOWN} more</div>{/if}
    </div>
  {/if}
</div>

<style>
  .summary { margin: 0 0 14px; font-size: 13px; color: var(--muted); }
  .summary strong { color: var(--text); }
  .plot {
    position: relative; display: grid; grid-template-columns: repeat(14, minmax(0, 1fr)); gap: 2px;
    height: 150px; padding-left: 18px;
  }
  .top { position: absolute; left: 0; top: -6px; font-size: 11px; color: var(--muted); }
  .grid { position: absolute; left: 18px; right: 0; top: 0; height: 110px; border-top: 1px dashed var(--border); border-bottom: 1px solid var(--border); pointer-events: none; }
  .day { background: transparent; padding: 0; border-radius: 4px; display: flex; flex-direction: column; height: 150px; min-width: 0; }
  .day:hover .bar:not(.zero), .day:focus-visible .bar:not(.zero) { filter: brightness(1.15); }
  .track { height: 110px; display: flex; flex-direction: column; justify-content: flex-end; }
  .bar { display: block; margin: 0 3px; background: var(--accent); border-radius: 4px 4px 0 0; }
  .bar.zero { background: var(--border); border-radius: 0; }
  .label { height: 40px; padding-top: 6px; font-size: 11px; line-height: 1.25; color: var(--muted); text-align: center; }
  .weekend .label { opacity: 0.7; }
  .label.today { color: var(--text); font-weight: 700; }
  .tip {
    position: absolute; top: 4px; transform: translateX(-50%); z-index: 2; pointer-events: none;
    background: var(--surface); border: 1px solid var(--border); box-shadow: var(--shadow); border-radius: 8px;
    padding: 8px 10px; font-size: 12px; width: max-content; max-width: 240px;
  }
  .tip.left { transform: translateX(-12%); }
  .tip.right { transform: translateX(-88%); }
  .item { margin-top: 3px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
