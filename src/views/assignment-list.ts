import type { Assignment, SubmissionStatus } from "../bindings";
import { decode, el } from "../dom";
import { courseColor, dueBucket, formatDue, relative } from "../format";

const BADGES: Record<SubmissionStatus, [className: string, label: string]> = {
  submitted: ["submitted", "Submitted"],
  draft: ["draft", "Draft"],
  reopened: ["todo", "Reopened"],
  new: ["todo", "Not submitted"],
  unknown: ["todo", "Status unknown"],
};

/** Renders the upcoming assignments, grouped under headings by when they are due. */
export function renderAssignments(
  root: HTMLElement,
  counter: HTMLElement,
  assignments: Assignment[],
  open: (url: string) => void,
): void {
  counter.textContent = String(assignments.length);
  if (!assignments.length) {
    root.replaceChildren(el("div", "empty", "Nothing due. Nice."));
    return;
  }
  const now = new Date();
  const nodes: HTMLElement[] = [];
  let heading: string | null = null;
  for (const assignment of assignments) {
    const bucket = dueBucket(assignment.due, assignment.overdue, now);
    if (bucket !== heading) {
      heading = bucket;
      nodes.push(el("div", bucket === "Overdue" ? "group-label overdue" : "group-label", bucket));
    }
    nodes.push(row(assignment, now, open));
  }
  root.replaceChildren(...nodes);
}

function row(assignment: Assignment, now: Date, open: (url: string) => void): HTMLElement {
  const stripe = el("span", "stripe");
  stripe.style.background = courseColor(assignment.courseId);

  const main = el("div");
  main.append(el("div", "name", decode(assignment.name)), el("div", "course-name", decode(assignment.courseName)));

  const [badgeClass, badgeLabel] =
    assignment.overdue && assignment.submission.status !== "submitted"
      ? ["overdue", "Overdue"]
      : BADGES[assignment.submission.status];
  const when = el("div", "when");
  when.append(
    el("div", "due", formatDue(assignment.due)),
    el("div", "muted", relative(assignment.due, now)),
    el("span", `badge ${badgeClass}`, badgeLabel),
  );

  const node = el("div", "assignment");
  node.append(stripe, main, when);
  node.title = "Open in browser";
  node.addEventListener("click", () => {
    open(assignment.url);
  });
  return node;
}
