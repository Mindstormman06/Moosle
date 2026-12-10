<!-- @component The notes for the course shown, beside its contents: a text box that saves as you type, and Markdown export. -->
<script lang="ts">
  import { useApp } from "../lib/context";

  const { store, actions } = useApp();
  const note = $derived(store.note);
  const status = $derived(note?.error ? "Not saved" : note?.saved === false ? "Saving…" : "Saved");
</script>

<aside class="notes" aria-label="Course notes">
  <div class="bar">
    <h2>Notes</h2>
    {#if note}
      <span class="status" class:error={!!note.error} title={note.error ?? undefined}>{status}</span>
    {/if}
    <div class="spacer"></div>
    <button class="ghost small" disabled={!note} onclick={() => actions.notes.export()}>Export…</button>
  </div>
  {#if note}
    <textarea id="course-notes" value={note.text} spellcheck="true" aria-label="Notes for this course"
      placeholder="Write notes for this course. They're kept on this computer, and Export saves them as Markdown."
      oninput={(e) => { actions.notes.edit(e.currentTarget.value); }}
      onblur={() => actions.notes.flush()}></textarea>
  {:else}
    <div class="empty">Loading notes…</div>
  {/if}
</aside>

<style>
  .notes { width: 340px; flex-shrink: 0; display: flex; flex-direction: column; border-left: 1px solid var(--border); background: var(--surface); min-height: 0; }
  .bar { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-bottom: 1px solid var(--border); }
  h2 { font-size: 14px; margin: 0; }
  .status { font-size: 12px; color: var(--muted); }
  .status.error { color: var(--danger, #e5534b); }
  .spacer { flex: 1; }
  .small { padding: 4px 10px; font-size: 13px; }
  textarea {
    flex: 1; min-height: 0; resize: none; border: 0; border-radius: 0; margin: 0; padding: 12px 14px; box-sizing: border-box;
    background: transparent; color: var(--text); font: inherit; font-size: 14px; line-height: 1.55; outline: none;
  }
  .empty { padding: 12px 14px; }
</style>
