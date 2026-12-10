<!-- @component A course page: its sections in order, each with its activities and resources, from the cached copy until the site answers. -->
<script lang="ts">
  import ModuleRow from "../components/ModuleRow.svelte";
  import NotesPanel from "../components/NotesPanel.svelte";
  import RichText from "../components/RichText.svelte";
  import { useApp } from "../lib/context";
  import { formatTime } from "../lib/format";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();
  const course = $derived(store.course);
  const contents = $derived(store.contents);
</script>

<header class="page-header">
  <span class="swatch" style:background={course ? store.courseColor(course.id) : "transparent"}></span>
  <div class="title">
    <h1>{decode(course?.fullname ?? "")}</h1>
    <div class="muted">{decode(course?.shortname ?? "")}</div>
  </div>
  <div class="spacer"></div>
  {#if contents}
    <span class="muted small">Updated {formatTime(contents.fetchedAt)}</span>
  {/if}
  <button id="btn-course-refresh" class="ghost" disabled={store.loadingContents} onclick={() => actions.courses.refresh()}>
    {store.loadingContents ? "Loading…" : "Refresh"}
  </button>
  <button id="btn-course-notes" class="ghost" aria-pressed={store.notesOpen} title="Notes for this course (Ctrl+Shift+N)"
    onclick={() => { actions.notes.toggle(); }}>Notes</button>
  {#if course}
    <button class="ghost" onclick={() => actions.openOnSite(course.url)}>Open on site</button>
  {/if}
</header>

{#if store.contentsError}
  <p class="error banner" role="alert">{store.contentsError}</p>
{/if}

<div class="body">
<div class="sections">
  {#if contents}
    {#each contents.sections as section (section.id)}
      {#if section.modules.length > 0 || section.summary}
        <section class="course-section">
          {#if section.name}<h2>{section.name}</h2>{/if}
          {#if section.summary}
            <div class="summary"><RichText html={section.summaryHtml} text={section.summary} /></div>
          {/if}
          <div class="modules">
            {#each section.modules as module (module.id)}
              <ModuleRow courseId={contents.courseId} {module} />
            {/each}
          </div>
        </section>
      {/if}
    {:else}
      <div class="empty">This course has nothing in it yet.</div>
    {/each}
  {:else if store.loadingContents}
    <div class="empty">Loading the course…</div>
  {/if}
</div>
{#if store.notesOpen}
  <NotesPanel />
{/if}
</div>

<style>
  .page-header { display: flex; align-items: center; gap: 12px; padding: var(--page-pad) var(--page-pad) 0; }
  .swatch { width: 6px; align-self: stretch; border-radius: 3px; flex-shrink: 0; }
  .title { min-width: 0; }
  h1 { font-size: 20px; margin: 0; }
  .small { font-size: 12px; white-space: nowrap; }
  .spacer { flex: 1; }
  .banner { margin: 12px var(--page-pad) 0; }
  #btn-course-notes[aria-pressed="true"] { color: var(--accent); border-color: var(--accent); }
  .body { flex: 1; min-height: 0; display: flex; }
  .sections { flex: 1; min-width: 0; min-height: 0; overflow-y: auto; padding: var(--page-pad); display: flex; flex-direction: column; gap: 22px; max-width: 960px; }
  h2 { font-size: 15px; margin: 0 0 6px; }
  .summary { margin: 0 0 10px; }
  .modules { display: flex; flex-direction: column; gap: var(--stack-gap); }
</style>
