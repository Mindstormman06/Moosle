<!-- @component What the site holds of the user's submission: where it stands, when it last changed, and its files and text. After a send from this page, each file sent is checked off as arrived or missing. -->
<script lang="ts">
  import type { AssignmentDetail, SubmissionReceipt, SubmissionStatus } from "../bindings";
  import { formatDue, formatSize, formatTime } from "../lib/format";

  let { detail, receipt }: { detail: AssignmentDetail; receipt: SubmissionReceipt | null } = $props();

  const LABELS: Record<SubmissionStatus, string> = {
    new: "Nothing handed in yet",
    draft: "Draft, not submitted for grading",
    submitted: "Submitted for grading",
    reopened: "Reopened for another attempt",
    unknown: "Status unknown",
  };

  const held = $derived(detail.handedIn);
  const label = $derived(held.graded ? "Graded" : LABELS[held.status]);
  const missing = $derived(receipt ? receipt.files.filter((f) => !f.arrived) : []);
  const allArrived = $derived(receipt !== null && missing.length === 0 && receipt.textArrived !== false);
</script>

<section class="card" aria-label="Your submission">
  <div class="head">
    <h2>Your submission</h2>
    <span class="badge {held.graded || held.status === 'submitted' ? 'done' : held.status === 'draft' ? 'draft' : 'todo'}">{label}</span>
  </div>

  {#if receipt}
    <div class="receipt" class:bad={!allArrived} role="status">
      {#if allArrived}
        <strong>✓ The site has everything you sent</strong>
      {:else}
        <strong>Something you sent isn't on the site</strong>
      {/if}
      <span class="muted">Sent at {formatTime(receipt.sentAt)}</span>
      {#if held.status === "draft"}
        <span class="muted">It's saved as a draft, and still needs submitting for grading.</span>
      {/if}
      {#if receipt.files.length > 0 || receipt.textArrived !== null}
        <ul class="checks">
          {#each receipt.files as file (file.name)}
            <li class:missing={!file.arrived}>
              <span class="mark">{file.arrived ? "✓" : "✗"}</span> {file.name}
              <span class="muted">{formatSize(file.size)}{file.arrived ? "" : " · not on the site"}</span>
            </li>
          {/each}
          {#if receipt.textArrived !== null}
            <li class:missing={!receipt.textArrived}>
              <span class="mark">{receipt.textArrived ? "✓" : "✗"}</span> Online text
            </li>
          {/if}
        </ul>
      {/if}
      {#if !allArrived}
        <span>Refresh to look again, or check on the site.</span>
      {/if}
    </div>
  {/if}

  {#if held.modified}
    <p class="muted when">Last changed {formatDue(held.modified)}</p>
  {/if}
  {#if held.files.length > 0}
    <ul class="files">
      {#each held.files as file (file.url)}
        <li>
          <span class="name">{file.name}</span>
          <span class="muted">{formatSize(file.size)}{file.modified ? ` · ${formatDue(file.modified)}` : ""}</span>
        </li>
      {/each}
    </ul>
  {/if}
  {#if held.text.trim()}
    <div class="text">
      <span class="muted small">Online text</span>
      <p>{held.text}</p>
    </div>
  {/if}
  {#if held.files.length === 0 && !held.text.trim() && !receipt}
    <p class="muted when">The site holds no files or text for you here.</p>
  {/if}
</section>

<style>
  .card { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: 14px 16px; display: flex; flex-direction: column; gap: 10px; }
  .head { display: flex; align-items: center; gap: 12px; }
  h2 { font-size: 15px; margin: 0; }
  .badge { font-size: 12px; font-weight: 600; border-radius: 999px; padding: 2px 10px; border: 1px solid var(--border); }
  .badge.done { color: var(--ok); border-color: var(--ok); }
  .badge.draft { color: var(--warn); border-color: var(--warn); }
  .badge.todo { color: var(--muted); }
  .receipt { display: flex; flex-direction: column; gap: 4px; padding: 10px 12px; border-radius: 8px; border: 1px solid var(--ok); }
  .receipt.bad { border-color: var(--danger); background: var(--danger-bg); }
  .checks { list-style: none; margin: 4px 0 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .mark { display: inline-block; width: 16px; color: var(--ok); font-weight: 700; }
  .missing .mark { color: var(--danger); }
  .when { margin: 0; font-size: 13px; }
  .files { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
  .files li { display: flex; gap: 10px; align-items: baseline; }
  .name { font-weight: 600; overflow-wrap: anywhere; }
  .small { font-size: 12px; }
  .text p { margin: 4px 0 0; white-space: pre-wrap; overflow-wrap: anywhere; }
</style>
