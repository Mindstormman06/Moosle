<!-- @component The signed-in screen: the header, upcoming assignments, and the course list. -->
<script lang="ts">
  import AssignmentList from "../components/AssignmentList.svelte";
  import CourseList from "../components/CourseList.svelte";
  import { useApp } from "../lib/context";
  import { formatTime } from "../lib/format";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();
</script>

<section class="screen">
  <header class="topbar">
    <div class="brand">Moosle</div>
    <div class="site">{decode(store.user?.sitename ?? "")}</div>
    <div class="spacer"></div>
    {#if store.dashboard}
      <span class="muted small">Updated {formatTime(store.dashboard.fetchedAt)}</span>
    {/if}
    <button id="btn-refresh" class="ghost" disabled={store.loading} onclick={() => actions.refresh()}>
      {store.loading ? "Loading…" : "Refresh"}
    </button>
    <span class="user">{decode(store.user?.fullname ?? "")}</span>
    <button id="btn-logout" class="ghost" onclick={() => actions.logout()}>Sign out</button>
  </header>

  {#if store.dashboardError}
    <p class="error banner" role="alert">{store.dashboardError}</p>
  {/if}

  <main>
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
  </main>
</section>

<style>
  .screen { height: 100vh; display: flex; flex-direction: column; }
  .topbar {
    display: flex; align-items: center; gap: 12px;
    padding: 10px 20px; background: var(--surface); border-bottom: 1px solid var(--border);
  }
  .topbar .brand { font-size: 18px; }
  .site { color: var(--muted); }
  .user { font-weight: 600; }
  .small { font-size: 12px; }
  .spacer { flex: 1; }
  .banner { margin: 12px 20px 0; }
  main {
    flex: 1; min-height: 0;
    display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 20px;
    padding: 20px;
  }
  .panel { overflow-y: auto; min-height: 0; }
  h2 { font-size: 15px; margin: 0 0 12px; display: flex; align-items: center; gap: 8px; }
</style>
