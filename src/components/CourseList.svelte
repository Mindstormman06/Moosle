<!-- @component The current courses, each with how many of its assignments still need submitting. Opens in the browser on click. -->
<script lang="ts">
  import type { Dashboard } from "../bindings";
  import { useApp } from "../lib/context";
  import { courseColor } from "../lib/format";
  import { decode } from "../lib/text";

  let { dashboard }: { dashboard: Dashboard } = $props();
  const { actions } = useApp();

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
    <li>
      <button class="course" title="Open in browser" onclick={() => actions.open(course.url)}>
        <span class="swatch" style:background={courseColor(course.id)}></span>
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
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
  .course {
    width: 100%; text-align: left; color: inherit;
    display: flex; gap: 10px; align-items: center;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    padding: 10px 12px;
  }
  .course:hover { border-color: var(--accent); }
  .swatch { width: 10px; height: 34px; border-radius: 4px; flex-shrink: 0; }
  .text { display: flex; flex-direction: column; }
  .title { font-weight: 600; line-height: 1.25; }
  .meta { color: var(--muted); font-size: 12px; }
  .n { margin-left: auto; font-size: 12px; color: var(--muted); white-space: nowrap; }
</style>
