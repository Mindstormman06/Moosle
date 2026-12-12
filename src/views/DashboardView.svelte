<!-- @component The dashboard page: when data was last synced, and the user's widgets in the columns they chose, each column stacked top to bottom. While arranging, widgets are dragged by their handle or moved with buttons, within a column or across to another, and hidden ones can be added back. -->
<script lang="ts">
  import type { Widget, WidgetSlot } from "../bindings";
  import CourseList from "../components/CourseList.svelte";
  import DeadlineList from "../components/DeadlineList.svelte";
  import TaskForm from "../components/TaskForm.svelte";
  import AnnouncementList from "../components/widgets/AnnouncementList.svelte";
  import GradeList from "../components/widgets/GradeList.svelte";
  import WidgetFrame from "../components/widgets/WidgetFrame.svelte";
  import WorkloadChart from "../components/widgets/WorkloadChart.svelte";
  import { WIDGET_NAMES } from "../lib/actions/dashboard";
  import { useApp } from "../lib/context";
  import { formatTime } from "../lib/format";
  import { columnsOf, MAX_COLUMNS, moveTo } from "../lib/columns";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();

  // The order while a widget is being dragged; saved when it is let go.
  let dragging = $state<{ widget: Widget; order: WidgetSlot[] } | null>(null);
  const layout = $derived(dragging?.order ?? actions.dashboard.layout);
  const columns = $derived(columnsOf(layout));
  const hidden = $derived(
    (Object.keys(WIDGET_NAMES) as Widget[]).filter((w) => !layout.some((s) => s.widget === w)),
  );
  const deadlines = $derived(store.dashboard?.deadlines ?? []);
  const overdue = $derived(deadlines.filter((d) => d.overdue));
  // Overdue work moves to its own widget while that widget is shown, and stays with the rest otherwise.
  const upcoming = $derived(
    layout.some((s) => s.widget === "overdue") ? deadlines.filter((d) => !d.overdue) : deadlines,
  );
  const today = $derived.by(() => {
    const now = new Date();
    const end = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1).getTime();
    return upcoming.filter((d) => !d.done && d.due * 1000 < end);
  });
  const tasks = $derived(deadlines.filter((d) => d.key.startsWith("task:")));
  const features = $derived(store.dashboard?.features);

  // Follows the pointer from a widget's handle, moving the widget to wherever it is over.
  function grab(event: PointerEvent, widget: Widget): void {
    if (event.button !== 0) return;
    event.preventDefault();
    const handle = event.currentTarget as HTMLElement;
    handle.setPointerCapture(event.pointerId);
    dragging = { widget, order: [...actions.dashboard.layout] };
    const scroller = handle.closest<HTMLElement>(".scroll");
    const move = (e: PointerEvent) => {
      if (!dragging) return;
      // Near the top or bottom edge, the page scrolls to reach widgets out of sight.
      const edge = scroller?.getBoundingClientRect();
      if (scroller && edge && e.clientY < edge.top + 40) scroller.scrollBy(0, -24);
      if (scroller && edge && e.clientY > edge.bottom - 40) scroller.scrollBy(0, 24);
      const under = handle.ownerDocument.elementFromPoint(e.clientX, e.clientY);
      const column = under?.closest<HTMLElement>("[data-column]");
      if (!column) return;
      // Over a widget, it goes above or below it, by which half the pointer is in; elsewhere in a column, to its bottom.
      const over = under?.closest<HTMLElement>("[data-widget]");
      const target = over?.dataset.widget as Widget | undefined;
      if (target === dragging.widget) return;
      const box = over?.getBoundingClientRect();
      const anchor = target && box ? { widget: target, after: e.clientY > box.top + box.height / 2 } : null;
      const order = moveTo(dragging.order, dragging.widget, Number(column.dataset.column), anchor);
      if (JSON.stringify(order) !== JSON.stringify(dragging.order)) dragging = { ...dragging, order };
    };
    // The page hears every move, whether or not the handle kept hold of the pointer.
    const page = handle.ownerDocument;
    const drop = () => {
      page.removeEventListener("pointermove", move);
      page.removeEventListener("pointerup", drop);
      page.removeEventListener("pointercancel", drop);
      const order = dragging?.order;
      dragging = null;
      if (order) void actions.dashboard.arrange(order);
    };
    page.addEventListener("pointermove", move);
    page.addEventListener("pointerup", drop);
    page.addEventListener("pointercancel", drop);
  }

  function count(widget: Widget): number | undefined {
    if (widget === "overdue") return overdue.length;
    if (widget === "dueSoon") return upcoming.length;
    if (widget === "today") return today.length;
    if (widget === "courses") return store.dashboard?.courses.length;
    if (widget === "tasks") return tasks.length;
    return undefined;
  }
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
  <button id="btn-arrange" class="ghost" aria-pressed={store.editingDashboard}
    onclick={() => { actions.dashboard.setEditing(!store.editingDashboard); }}>
    {store.editingDashboard ? "Done" : "Arrange"}
  </button>
  <button id="btn-refresh" class="ghost" disabled={store.syncing} title="Ctrl+R" onclick={() => actions.refresh()}>
    {store.syncing ? "Syncing…" : "Refresh"}
  </button>
</header>

{#if store.dashboardError}
  <p class="error banner" role="alert">{store.dashboardError}</p>
{/if}

<div class="scroll">
  {#if store.editingDashboard}
    <div class="arrange" role="region" aria-label="Arrange the dashboard">
      <span class="muted">Drag widgets by their handle, or move them with the arrows.</span>
      {#if hidden.length > 0}
        <span class="add">
          Add:
          {#each hidden as widget (widget)}
            <button class="ghost chip" onclick={() => actions.dashboard.show(widget)}>+ {WIDGET_NAMES[widget]}</button>
          {/each}
        </span>
      {/if}
      <button class="link" onclick={() => actions.dashboard.reset()}>Reset to the default</button>
    </div>
  {/if}
  {#if store.addingTask}
    <div class="task-form"><TaskForm onclose={() => { actions.dashboard.closeTaskForm(); }} /></div>
  {/if}

  <div class="columns" class:moving={dragging !== null}>
    {#each columns as column, c (c)}
      <div class="column" data-column={c}>
        {#each column as place, i (place.widget)}
          <WidgetFrame {place} count={count(place.widget)} dragging={dragging?.widget === place.widget}
            moves={{ up: i > 0, down: i < column.length - 1, left: c > 0,
                     right: c < columns.length - 1 || (column.length > 1 && columns.length < MAX_COLUMNS) }}
            ongrab={(e: PointerEvent) => { grab(e, place.widget); }}>
            {#snippet tools()}{@render widgetTools(place)}{/snippet}
            {@render content(place)}
          </WidgetFrame>
        {/each}
      </div>
    {:else}
      <p class="muted">Every widget is hidden. Choose Arrange to add some back.</p>
    {/each}
    {#if dragging && columns.length < MAX_COLUMNS}
      <div class="column new" data-column={columns.length}><p class="muted">Drop here for a new column</p></div>
    {/if}
  </div>
</div>

{#snippet widgetTools(place: WidgetSlot)}
  {#if (place.widget === "dueSoon" || place.widget === "tasks") && features?.calendarEvents && !store.addingTask}
    <button class="ghost tool" title="Ctrl+N" onclick={() => { actions.dashboard.addTask(); }}>+ Task</button>
  {:else if (place.widget === "grades" || place.widget === "announcements") && store.loadingNews}
    <span class="muted small">Checking…</span>
  {/if}
{/snippet}

{#snippet content(place: WidgetSlot)}
  {#if !store.dashboard}
    <p class="muted">Loading…</p>
  {:else if place.widget === "overdue"}
    <DeadlineList deadlines={overdue} grouped={false} empty="Nothing overdue." />
  {:else if place.widget === "dueSoon"}
    <DeadlineList deadlines={upcoming} />
  {:else if place.widget === "today"}
    {#if today.length > 0}<DeadlineList deadlines={today} />{:else}<p class="muted">Nothing left for today.</p>{/if}
  {:else if place.widget === "workload"}
    <WorkloadChart {deadlines} />
  {:else if place.widget === "courses"}
    <CourseList dashboard={store.dashboard} />
  {:else if place.widget === "tasks"}
    {#if !features?.calendarEvents}
      <p class="muted">This site doesn't let apps keep personal tasks.</p>
    {:else if tasks.length > 0}
      <DeadlineList deadlines={tasks} />
    {:else}
      <p class="muted">No personal tasks. Add one with + Task.</p>
    {/if}
  {:else if place.widget === "grades" && !features?.recentGrades}
    <p class="muted">This site doesn't share grades with apps.</p>
  {:else if place.widget === "announcements" && !features?.announcements}
    <p class="muted">This site doesn't share forums with apps.</p>
  {:else if !store.news}
    <p class="muted">{store.newsError ?? "Loading…"}</p>
  {:else}
    {#if store.newsError}<p class="error small" role="alert">{store.newsError}</p>{/if}
    {#if place.widget === "grades"}
      <GradeList grades={store.news.grades} />
    {:else}
      <AnnouncementList announcements={store.news.announcements} />
    {/if}
  {/if}
{/snippet}

<style>
  .page-header { display: flex; align-items: center; gap: 12px; padding: var(--page-pad) var(--page-pad) 0; }
  h1 { font-size: 20px; margin: 0; }
  .small { font-size: 12px; }
  .spacer { flex: 1; }
  .banner { margin: 12px var(--page-pad) 0; }
  .scroll { flex: 1; min-height: 0; overflow-y: auto; padding: var(--page-pad); container: dashboard / inline-size; }
  .arrange {
    display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; margin-bottom: 14px;
    padding: 10px 14px; border: 1px dashed var(--border); border-radius: var(--radius); font-size: 13px;
  }
  .add { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .chip { padding: 3px 10px; font-size: 12px; }
  .task-form { margin-bottom: 14px; }
  /* Widgets keep their own width, narrow or twice that, and the columns sit side by side from the left. */
  .columns {
    --widget-width: 360px; --wide-width: calc(2 * var(--widget-width) + var(--page-pad));
    display: flex; flex-wrap: wrap; align-items: stretch; gap: var(--page-pad);
  }
  .column { display: flex; flex-direction: column; align-items: flex-start; gap: var(--page-pad); min-width: 0; }
  .column.new {
    width: var(--widget-width); border: 1px dashed var(--accent); border-radius: var(--radius);
    align-items: center; justify-content: center; min-height: 120px;
  }
  @container dashboard (width < 760px) {
    .columns { flex-direction: column; --widget-width: 100%; --wide-width: 100%; }
    .column { align-items: stretch; }
  }
  .columns.moving { user-select: none; cursor: grabbing; }
  .tool { padding: 2px 10px; font-size: 12px; }
</style>
