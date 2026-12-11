<!-- @component The form for handing in work: files dropped on the window or chosen, online text with links, the submission statement, and buttons to save a draft or submit for grading. Says so when the site isn't taking changes. -->
<script lang="ts">
  import type { AssignmentDetail } from "../bindings";
  import { useApp } from "../lib/context";
  import { formatSize } from "../lib/format";

  let { detail }: { detail: AssignmentDetail } = $props();
  const { store, actions } = useApp();

  const rules = $derived(detail.rules);
  const held = $derived(detail.handedIn);
  const draft = $derived(store.submissionDraft);
  const kept = $derived(held.files.filter((f) => draft?.keep.includes(f.url)));
  const words = $derived(draft?.text.trim() ? draft.text.trim().split(/\s+/).length : 0);
  const busy = $derived(store.sending !== null);
  // A draft the site won't let the user change can still be submitted as it is.
  const submitOnly = $derived(!held.canEdit && held.canSubmit && rules.drafts);

  const limits = $derived([
    rules.maxFiles > 0 ? `Up to ${String(rules.maxFiles)} ${rules.maxFiles === 1 ? "file" : "files"}` : null,
    rules.maxBytes > 0 ? `${formatSize(rules.maxBytes)} each` : null,
    rules.fileTypes.length > 0 ? rules.fileTypes.join(", ") : null,
  ].filter(Boolean).join(" · "));

  let textarea = $state<HTMLTextAreaElement>();
  let linking = $state(false);
  let linkTitle = $state("");
  let linkUrl = $state("");

  const nameOf = (path: string) => path.split(/[\\/]/).pop() ?? path;

  // Puts a Markdown link where the cursor is, or at the end.
  function insertLink(event: SubmitEvent): void {
    event.preventDefault();
    if (!draft || !/^https?:\/\/\S+$/i.test(linkUrl.trim())) return;
    const url = linkUrl.trim();
    const link = `[${linkTitle.trim() || url}](${url})`;
    const at = textarea?.selectionStart ?? draft.text.length;
    const before = draft.text.slice(0, at);
    const gap = before && !/\s$/.test(before) ? " " : "";
    actions.submit.editText(before + gap + link + draft.text.slice(at));
    linking = false;
    linkTitle = "";
    linkUrl = "";
  }
</script>

{#if draft && held.canEdit}
  <section class="card" aria-label="Hand in work">
    <h2>Hand in work</h2>

    {#if rules.files}
      <div class="drop" class:over={store.dropping}>
        <p><strong>Drop files here</strong> or <button class="link" disabled={busy} onclick={() => { void actions.submit.chooseFiles(); }}>choose files</button></p>
        {#if limits}<p class="muted small">{limits}</p>{/if}
      </div>
      {#if kept.length > 0 || draft.add.length > 0}
        <ul class="files">
          {#each kept as file (file.url)}
            <li>
              <span class="name">{file.name}</span>
              <span class="muted small">{formatSize(file.size)} · on the site</span>
              <button class="link remove" disabled={busy} aria-label="Remove {file.name}" onclick={() => { actions.submit.removeKept(file.url); }}>Remove</button>
            </li>
          {/each}
          {#each draft.add as path (path)}
            <li>
              <span class="name">{nameOf(path)}</span>
              <span class="muted small" title={path}>New</span>
              <button class="link remove" disabled={busy} aria-label="Remove {nameOf(path)}" onclick={() => { actions.submit.removeAdded(path); }}>Remove</button>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}

    {#if rules.onlineText}
      <div class="text">
        <div class="text-head">
          <label for="submission-text">Online text</label>
          <span class="muted small" class:over={rules.wordLimit > 0 && words > rules.wordLimit}>
            {words} {words === 1 ? "word" : "words"}{rules.wordLimit > 0 ? ` of ${String(rules.wordLimit)}` : ""}
          </span>
          <span class="spacer"></span>
          <button class="link" disabled={busy} aria-expanded={linking} onclick={() => { linking = !linking; }}>Add a link</button>
        </div>
        {#if linking}
          <form class="link-form" onsubmit={insertLink}>
            <input type="url" placeholder="https://…" aria-label="Link address" bind:value={linkUrl} required />
            <input type="text" placeholder="Text to show (optional)" aria-label="Link text" bind:value={linkTitle} />
            <button class="ghost" type="submit">Insert</button>
          </form>
        {/if}
        <textarea id="submission-text" bind:this={textarea} value={draft.text} disabled={busy} rows="8" spellcheck="true"
          oninput={(e) => { actions.submit.editText(e.currentTarget.value); }}></textarea>
        <span class="muted small">Markdown works here: **bold**, *italic*, and [text](https://link).</span>
      </div>
    {/if}

    {#if rules.statement}
      <label class="statement">
        <input type="checkbox" checked={draft.accept} disabled={busy} onchange={(e) => { actions.submit.setAccepted(e.currentTarget.checked); }} />
        <span>{rules.statement}</span>
      </label>
    {/if}

    <div class="buttons">
      {#if rules.drafts}
        <button id="btn-save-draft" class="ghost" disabled={busy || !store.draftChanged} onclick={() => { void actions.submit.send(false); }}>
          {store.sending === "save" ? "Saving…" : "Save draft"}
        </button>
        <button id="btn-submit" class="primary" disabled={busy || (!store.draftChanged && !held.canSubmit)} onclick={() => { void actions.submit.send(true); }}>
          {store.sending === "submit" ? "Submitting…" : "Submit for grading"}
        </button>
      {:else}
        <button id="btn-submit" class="primary" disabled={busy || !store.draftChanged} onclick={() => { void actions.submit.send(false); }}>
          {store.sending ? "Submitting…" : "Submit"}
        </button>
      {/if}
      {#if store.draftChanged}
        <button class="link" disabled={busy} onclick={() => { actions.submit.discard(); }}>Discard changes</button>
      {/if}
    </div>
    {#if rules.drafts}
      <p class="muted small">A draft stays yours to change. Once submitted for grading, it can't be changed unless your instructor reopens it.</p>
    {/if}
  </section>
{:else if draft && submitOnly}
  <section class="card">
    {#if rules.statement}
      <label class="statement">
        <input type="checkbox" checked={draft.accept} disabled={busy} onchange={(e) => { actions.submit.setAccepted(e.currentTarget.checked); }} />
        <span>{rules.statement}</span>
      </label>
    {/if}
    <div class="buttons">
      <button id="btn-submit" class="primary" disabled={busy} onclick={() => { void actions.submit.send(true); }}>
        {busy ? "Submitting…" : "Submit for grading"}
      </button>
    </div>
  </section>
{:else if draft}
  <p class="muted locked">
    {held.status === "submitted"
      ? "This is submitted for grading, so it can't be changed unless your instructor reopens it."
      : "The site isn't taking changes to this submission now."}
  </p>
{/if}

<style>
  .card { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 14px 16px; display: flex; flex-direction: column; gap: 12px; }
  h2 { font-size: 15px; margin: 0; }
  .drop { border: 2px dashed var(--border); border-radius: var(--radius); padding: 18px; text-align: center; }
  .drop.over { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, transparent); }
  .drop p { margin: 0; }
  .drop .small { margin-top: 4px; }
  .small { font-size: 12px; }
  .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
  .files li { display: flex; gap: 10px; align-items: baseline; padding: 6px 10px; border: 1px solid var(--border); border-radius: 8px; }
  .name { font-weight: 600; overflow-wrap: anywhere; }
  .remove { margin-left: auto; font-size: 12px; }
  .text { display: flex; flex-direction: column; gap: 6px; }
  .text-head { display: flex; align-items: baseline; gap: 10px; }
  .text-head label { font-weight: 600; }
  .spacer { flex: 1; }
  .over { color: var(--danger); }
  textarea {
    font: inherit; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: 8px;
    padding: 8px 10px; resize: vertical; min-height: 120px;
  }
  textarea:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
  .link-form { display: flex; gap: 8px; }
  .link-form input {
    flex: 1; font: inherit; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: 7px; padding: 6px 8px;
  }
  .statement { display: flex; gap: 8px; align-items: flex-start; }
  .statement input { margin-top: 3px; }
  .buttons { display: flex; gap: 10px; align-items: center; }
  .buttons .primary { padding: 8px 16px; }
  .locked { margin: 0; }
</style>
