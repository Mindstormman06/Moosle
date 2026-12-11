<!-- @component An assignment: what it asks for, what the site holds of the user's submission, and the form for handing work in. -->
<script lang="ts">
  import HandedInCard from "../components/HandedInCard.svelte";
  import RichText from "../components/RichText.svelte";
  import SubmissionForm from "../components/SubmissionForm.svelte";
  import { useApp } from "../lib/context";
  import { formatDue, relative } from "../lib/format";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();
  const detail = $derived(store.assignment);
  const course = $derived(store.dashboard?.courses.find((c) => c.id === store.assignmentRef?.courseId) ?? null);
  const now = new Date();
</script>

<header class="page-header">
  <span class="swatch" style:background={course ? store.courseColor(course.id) : "transparent"}></span>
  <div class="title">
    <h1>{detail?.name ?? "Assignment"}</h1>
    {#if course}
      <button class="link course" onclick={() => actions.courses.open(course.id)}>{decode(course.shortname)}</button>
    {/if}
  </div>
  <div class="spacer"></div>
  <button id="btn-assignment-refresh" class="ghost" disabled={store.loadingAssignment || store.sending !== null}
    onclick={() => actions.submit.refresh()}>{store.loadingAssignment ? "Loading…" : "Refresh"}</button>
  {#if detail}
    <button class="ghost" onclick={() => actions.openOnSite(detail.url)}>Open on site</button>
  {/if}
</header>

{#if store.assignmentError}
  <p class="error banner" role="alert">{store.assignmentError}</p>
{/if}

<div class="body">
  {#if detail}
    <p class="dates">
      {#if detail.due}
        <span><strong>Due</strong> {formatDue(detail.due)} <span class="muted">({relative(detail.due, now)})</span></span>
      {:else}
        <span class="muted">No due date</span>
      {/if}
      {#if detail.cutoff}
        <span><strong>Closes</strong> {formatDue(detail.cutoff)}</span>
      {/if}
    </p>
    {#if detail.intro}
      <section class="intro"><RichText html={detail.intro} text="" /></section>
    {/if}
    <HandedInCard {detail} receipt={store.receipt?.detail.cmid === detail.cmid ? store.receipt : null} />
    <SubmissionForm {detail} />
  {:else if store.loadingAssignment}
    <div class="empty">Loading the assignment…</div>
  {/if}
</div>

<style>
  .page-header { display: flex; align-items: center; gap: 12px; padding: var(--page-pad) var(--page-pad) 0; }
  .swatch { width: 6px; align-self: stretch; border-radius: 3px; flex-shrink: 0; }
  .title { min-width: 0; display: flex; flex-direction: column; align-items: flex-start; }
  h1 { font-size: 20px; margin: 0; }
  .course { padding: 0; font-size: 13px; }
  .spacer { flex: 1; }
  .banner { margin: 12px var(--page-pad) 0; }
  .body {
    flex: 1; min-height: 0; overflow-y: auto; padding: var(--page-pad); max-width: 960px; box-sizing: border-box;
    display: flex; flex-direction: column; gap: 18px;
  }
  .dates { margin: 0; display: flex; gap: 20px; flex-wrap: wrap; }
  .intro { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 14px 16px; }
</style>
