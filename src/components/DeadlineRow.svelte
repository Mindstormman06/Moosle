<!-- @component One deadline: a box to mark it done, its course colour, name, kind, due date, and a badge for where it stands. An assignment opens its page in Moosle where the site takes submissions from apps; anything else opens in the browser. -->
<script lang="ts">
  import type { Deadline, SubmissionStatus } from "../bindings";
  import { useApp } from "../lib/context";
  import { formatDue, relative } from "../lib/format";
  import { decode } from "../lib/text";

  let { deadline, now }: { deadline: Deadline; now: Date } = $props();
  const { store, actions } = useApp();

  const BADGES: Record<SubmissionStatus, [className: string, label: string]> = {
    submitted: ["submitted", "Submitted"],
    draft: ["draft", "Draft"],
    reopened: ["todo", "Reopened"],
    new: ["todo", "Not submitted"],
    unknown: ["todo", "Status unknown"],
  };

  const badge = $derived.by((): [string, string] => {
    if (deadline.overdue && !deadline.done) return ["overdue", "Overdue"];
    if (deadline.submission) return BADGES[deadline.submission.status];
    return deadline.done ? ["submitted", "Done"] : ["todo", "To do"];
  });
  const submitted = $derived(deadline.submission?.status === "submitted" || deadline.submission?.graded === true);
  const checkTitle = $derived(
    submitted
      ? "Submitted"
      : deadline.done
        ? "Mark not done"
        : deadline.marking === "site"
          ? "Mark done on the site"
          : "Mark done",
  );
  const inApp = $derived(deadline.module === "assign" && deadline.cmid != null && deadline.courseId != null
    && store.dashboard?.features.submitting === true);

  function open(): void {
    if (inApp && deadline.courseId != null && deadline.cmid != null) void actions.submit.open(deadline.courseId, deadline.cmid);
    else void actions.openOnSite(deadline.url);
  }
  const about = $derived([deadline.kind, decode(deadline.courseName)].filter(Boolean).join(" · "));
</script>

<div class="deadline" class:done={deadline.done}>
  <span class="stripe" style:background={deadline.courseId == null ? "var(--border)" : store.courseColor(deadline.courseId)}></span>
  <button class="check" role="checkbox" aria-checked={deadline.done} aria-label={checkTitle} title={checkTitle}
    disabled={submitted} onclick={() => actions.markDone(deadline.key, !deadline.done)}>
    {#if deadline.done}✓{/if}
  </button>
  <button class="open" title={inApp ? "Open the assignment" : (deadline.action ?? "Open in browser")} onclick={open}>
    <span class="main">
      <span class="name">{decode(deadline.name)}</span>
      <span class="course-name">{about}</span>
    </span>
    <span class="when">
      <span class="due">{formatDue(deadline.due)}</span>
      <span class="muted">{relative(deadline.due, now)}</span>
      {#if deadline.moved}
        <span class="moved" title="The site changed this due date">Moved from {formatDue(deadline.moved.from)}</span>
      {/if}
      <span class="badge {badge[0]}">{badge[1]}</span>
    </span>
  </button>
  {#if deadline.module === "user"}
    <button class="remove" title="Remove task" aria-label="Remove task" onclick={() => actions.removeTask(deadline.key)}>×</button>
  {/if}
</div>

<style>
  .deadline {
    display: grid; grid-template-columns: 4px auto 1fr auto; gap: 12px; align-items: center;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    margin-bottom: var(--stack-gap); overflow: hidden;
  }
  .deadline:hover { border-color: var(--accent); }
  .deadline.done .name { text-decoration: line-through; color: var(--muted); }
  .stripe { align-self: stretch; }
  .check {
    width: 20px; height: 20px; padding: 0; border-radius: 50%;
    border: 2px solid var(--border); background: transparent; color: var(--ok);
    font-size: 12px; font-weight: 700; line-height: 1; display: grid; place-items: center;
  }
  .check:hover:not(:disabled) { border-color: var(--ok); }
  .deadline.done .check { border-color: var(--ok); }
  .check:disabled { cursor: default; opacity: 0.7; }
  .remove {
    background: none; border: 0; color: var(--muted); font-size: 18px; line-height: 1;
    padding: 0 12px 0 0; margin-left: -12px;
  }
  .remove:hover { color: var(--danger); }
  .open {
    text-align: left; color: inherit; background: none; border: 0; border-radius: 0;
    display: grid; grid-template-columns: 1fr auto; gap: 12px; align-items: center;
    padding: var(--row-pad) 14px var(--row-pad) 0;
  }
  .main, .when { display: flex; flex-direction: column; }
  .name { font-weight: 600; }
  .course-name { color: var(--muted); font-size: 12px; margin-top: 2px; }
  .when { align-items: flex-end; font-size: 12px; white-space: nowrap; }
  .due { font-weight: 600; }
  .moved { color: var(--warn); }
  .badge {
    display: inline-block; font-size: 11px; font-weight: 600; padding: 1px 7px;
    border-radius: 999px; margin-top: 4px; border: 1px solid currentColor;
  }
  .badge.submitted { color: var(--ok); }
  .badge.draft { color: var(--warn); }
  .badge.todo { color: var(--muted); }
  .badge.overdue { color: var(--danger); }
</style>
