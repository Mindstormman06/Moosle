<!-- @component One deadline: its course colour, name, kind, due date, and a badge for where it stands. Opens in the browser on click. -->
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
  const about = $derived([deadline.kind, decode(deadline.courseName)].filter(Boolean).join(" · "));
</script>

<button class="deadline" title={deadline.action ?? "Open in browser"} onclick={() => actions.openOnSite(deadline.url)}>
  <span class="stripe" style:background={deadline.courseId == null ? "var(--border)" : store.courseColor(deadline.courseId)}></span>
  <span class="main">
    <span class="name">{decode(deadline.name)}</span>
    <span class="course-name">{about}</span>
  </span>
  <span class="when">
    <span class="due">{formatDue(deadline.due)}</span>
    <span class="muted">{relative(deadline.due, now)}</span>
    <span class="badge {badge[0]}">{badge[1]}</span>
  </span>
</button>

<style>
  .deadline {
    width: 100%; text-align: left; color: inherit;
    display: grid; grid-template-columns: 4px 1fr auto; gap: 12px; align-items: center;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    padding: var(--row-pad) 14px var(--row-pad) 0; margin-bottom: var(--stack-gap); overflow: hidden;
  }
  .deadline:hover { border-color: var(--accent); }
  .stripe { align-self: stretch; margin: calc(-1 * var(--row-pad)) 0; }
  .main, .when { display: flex; flex-direction: column; }
  .name { font-weight: 600; }
  .course-name { color: var(--muted); font-size: 12px; margin-top: 2px; }
  .when { align-items: flex-end; font-size: 12px; white-space: nowrap; }
  .due { font-weight: 600; }
  .badge {
    display: inline-block; font-size: 11px; font-weight: 600; padding: 1px 7px;
    border-radius: 999px; margin-top: 4px; border: 1px solid currentColor;
  }
  .badge.submitted { color: var(--ok); }
  .badge.draft { color: var(--warn); }
  .badge.todo { color: var(--muted); }
  .badge.overdue { color: var(--danger); }
</style>
