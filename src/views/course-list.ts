import type { Dashboard } from "../bindings";
import { decode, el } from "../dom";
import { courseColor } from "../format";

/** Renders the current courses, each with how many of its assignments still need submitting. */
export function renderCourses(
  root: HTMLElement,
  counter: HTMLElement,
  dashboard: Dashboard,
  open: (url: string) => void,
): void {
  counter.textContent = String(dashboard.courses.length);
  if (!dashboard.courses.length) {
    root.replaceChildren(el("li", "empty", "No current courses."));
    return;
  }
  const pending = new Map<number, number>();
  for (const a of dashboard.assignments) {
    if (a.submission.status !== "submitted") pending.set(a.courseId, (pending.get(a.courseId) ?? 0) + 1);
  }
  root.replaceChildren(
    ...dashboard.courses.map((course) => {
      const swatch = el("span", "swatch");
      swatch.style.background = courseColor(course.id);
      const text = el("div");
      text.append(el("div", "title", decode(course.fullname)), el("div", "meta", decode(course.shortname)));

      const node = el("li", "course");
      node.append(swatch, text);
      const count = pending.get(course.id);
      if (count) node.append(el("span", "n", `${String(count)} due`));
      node.title = "Open in browser";
      node.addEventListener("click", () => {
        open(course.url);
      });
      return node;
    }),
  );
}
