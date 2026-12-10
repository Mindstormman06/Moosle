<!-- @component The dashboard page: when data was last synced, upcoming deadlines, and the course list. -->
<script lang="ts">
  import CourseList from "../components/CourseList.svelte";
  import DeadlineList from "../components/DeadlineList.svelte";
  import TaskForm from "../components/TaskForm.svelte";
  import { useApp } from "../lib/context";
  import { formatTime } from "../lib/format";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();
  let addingTask = $state(false);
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
    <h2>
      Upcoming <span class="count">{store.dashboard?.deadlines.length ?? ""}</span>
      {#if store.dashboard?.features.calendarEvents && !addingTask}
        <button id="btn-add-task" class="ghost small-button" onclick={() => (addingTask = true)}>+ Task</button>
      {/if}
    </h2>
    {#if addingTask}
      <TaskForm onclose={() => (addingTask = false)} />
    {/if}
    {#if store.dashboard}
      <DeadlineList deadlines={store.dashboard.deadlines} />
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
  .small-button { margin-left: auto; padding: 2px 10px; font-size: 12px; }
</style>
