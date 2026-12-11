<!-- @component The grades given most recently across the user's courses, each opening its activity on the site. -->
<script lang="ts">
  import type { RecentGrade } from "../../bindings";
  import { useApp } from "../../lib/context";
  import { relative } from "../../lib/format";
  import { decode } from "../../lib/text";

  let { grades }: { grades: RecentGrade[] } = $props();
  const { store, actions } = useApp();
  const now = $derived(new Date());
  const shortname = (id: number) => decode(store.dashboard?.courses.find((c) => c.id === id)?.shortname ?? "");
</script>

<ul>
  {#each grades as grade (`${String(grade.courseId)}:${grade.name}:${String(grade.graded)}`)}
    <li>
      <span class="dot" style:background={store.courseColor(grade.courseId)}></span>
      <button class="row" disabled={!grade.url} title={grade.url ? "Open on the site" : undefined}
        onclick={() => { if (grade.url) void actions.openOnSite(grade.url); }}>
        <span class="text">
          <span class="title">{grade.name || "Grade"}</span>
          <span class="meta">{shortname(grade.courseId)} · {relative(grade.graded, now)}</span>
        </span>
        <span class="grade">
          {grade.grade}
          {#if grade.percent != null}<span class="percent">{Math.round(grade.percent)}%</span>{/if}
        </span>
      </button>
    </li>
  {:else}
    <li class="empty muted">No grades yet.</li>
  {/each}
</ul>

<style>
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  li { display: flex; align-items: center; gap: 10px; }
  .dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
  .row {
    flex: 1; min-width: 0; display: flex; align-items: center; gap: 10px; text-align: left;
    background: transparent; color: var(--text); padding: var(--row-pad) 6px;
  }
  .row:hover:not(:disabled) { background: var(--bg); }
  .row:disabled { cursor: default; }
  .text { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .title { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .meta { font-size: 12px; color: var(--muted); }
  .grade { font-weight: 600; white-space: nowrap; text-align: right; display: flex; flex-direction: column; }
  .percent { font-size: 12px; font-weight: 400; color: var(--muted); }
  .empty { padding: 8px 0; }
</style>
