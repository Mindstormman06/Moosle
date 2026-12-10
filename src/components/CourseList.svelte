<!-- @component The current courses, each with how many of its assignments still need submitting. A course opens in the browser on click; its colour swatch opens a colour picker. -->
<script lang="ts">
  import type { Dashboard } from "../bindings";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  let { dashboard }: { dashboard: Dashboard } = $props();
  const { store, actions } = useApp();

  const pending = $derived.by(() => {
    const counts: Partial<Record<number, number>> = {};
    for (const a of dashboard.assignments) {
      if (a.submission.status !== "submitted") counts[a.courseId] = (counts[a.courseId] ?? 0) + 1;
    }
    return counts;
  });
</script>

<ul>
  {#each dashboard.courses as course (course.id)}
    <li class="course">
      <label class="swatch" title="Change colour" style:background={store.courseColor(course.id)}>
        <input type="color" value={store.courseColor(course.id)}
          onchange={(e) => actions.setCourseColor(course.id, e.currentTarget.value)} />
      </label>
      <button class="open" title="Open in browser" onclick={() => actions.open(course.url)}>
        <span class="text">
          <span class="title">{decode(course.fullname)}</span>
          <span class="meta">{decode(course.shortname)}</span>
        </span>
        {#if pending[course.id]}
          <span class="n">{pending[course.id]} due</span>
        {/if}
      </button>
    </li>
  {:else}
    <li class="empty">No current courses.</li>
  {/each}
</ul>

<style>
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--stack-gap); }
  .course {
    display: flex; align-items: stretch;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
  }
  .course:hover { border-color: var(--accent); }
  .swatch { width: 10px; margin: var(--row-pad) 0 var(--row-pad) 12px; border-radius: 4px; flex-shrink: 0; cursor: pointer; position: relative; }
  .swatch:hover { outline: 2px solid var(--border); }
  .swatch input { position: absolute; inset: 0; opacity: 0; width: 100%; height: 100%; cursor: pointer; border: none; padding: 0; }
  .open {
    flex: 1; min-width: 0; display: flex; gap: 10px; align-items: center;
    text-align: left; color: inherit; background: transparent; padding: var(--row-pad) 12px var(--row-pad) 10px;
  }
  .text { display: flex; flex-direction: column; }
  .title { font-weight: 600; line-height: 1.25; }
  .meta { color: var(--muted); font-size: 12px; }
  .n { margin-left: auto; font-size: 12px; color: var(--muted); white-space: nowrap; }
</style>
