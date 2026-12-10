<!-- @component The dashboard page: when data was last synced, upcoming assignments, and the course list. -->
<script lang="ts">
  import AssignmentList from "../components/AssignmentList.svelte";
  import CourseList from "../components/CourseList.svelte";
  import { useApp } from "../lib/context";
  import { formatTime } from "../lib/format";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();
</script>

<header class="page-header">
  <div>
    <h1>Dashboard</h1>
    <div class="muted">{decode(store.active?.siteName ?? "")}</div>
  </div>
  <div class="spacer"></div>
  {#if store.dashboard}
    <span id="updated" class="muted small">Updated {formatTime(store.dashboard.fetchedAt)}</span>
  {/if}
  <button id="btn-refresh" class="ghost" disabled={store.syncing} title="Ctrl+R" onclick={() => actions.refresh()}>
    {store.syncing ? "Syncing…" : "Refresh"}
  </button>
</header>

{#if store.dashboardError}
  <p class="error banner" role="alert">{store.dashboardError}</p>
{/if}

<div class="columns">
  <section class="panel">
    <h2>Upcoming assignments <span class="count">{store.dashboard?.assignments.length ?? ""}</span></h2>
    {#if store.dashboard}
      <AssignmentList assignments={store.dashboard.assignments} />
    {/if}
  </section>
  <aside class="panel">
    <h2>Courses <span class="count">{store.dashboard?.courses.length ?? ""}</span></h2>
    {#if store.dashboard}
      <CourseList dashboard={store.dashboard} />
    {/if}
  </aside>
</div>

<style>
  .page-header { display: flex; align-items: center; gap: 12px; padding: var(--page-pad) var(--page-pad) 0; }
  h1 { font-size: 20px; margin: 0; }
  .small { font-size: 12px; }
  .spacer { flex: 1; }
  .banner { margin: 12px var(--page-pad) 0; }
  .columns {
    flex: 1; min-height: 0;
    display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: var(--page-pad);
    padding: var(--page-pad);
  }
  .panel { overflow-y: auto; min-height: 0; }
  h2 { font-size: 15px; margin: 0 0 12px; display: flex; align-items: center; gap: 8px; }
</style>
