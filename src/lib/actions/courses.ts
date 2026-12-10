import { commands } from "../../bindings";
import { handled } from "./outcome";
import type { Store } from "../store.svelte";

/**
 * What the UI can ask about a course's contents. Shows the cached copy at
 * once, then the site's; an answer for a course no longer shown is dropped.
 */
export class CourseActions {
  constructor(private readonly store: Store) {}

  async open(courseId: number): Promise<void> {
    this.store.page = "course";
    if (this.store.courseId === courseId && this.store.contents) return;
    this.store.courseId = courseId;
    this.store.contents = null;
    this.store.contentsError = null;
    const cached = await handled(commands.cachedCourse(courseId));
    if (this.store.courseId !== courseId) return;
    if (cached.status === "ok") this.store.contents = cached.data;
    await this.refresh();
  }

  async refresh(): Promise<void> {
    const courseId = this.store.courseId;
    if (courseId == null) return;
    this.store.loadingContents = true;
    const result = await handled(commands.refreshCourse(courseId));
    if (this.store.courseId !== courseId) return;
    this.store.loadingContents = false;
    if (result.status === "ok") {
      this.store.contents = result.data;
      this.store.contentsError = null;
    } else {
      this.store.contentsError = result.error.message;
    }
  }

  close(): void {
    this.store.courseId = null;
    this.store.contents = null;
    this.store.contentsError = null;
    this.store.loadingContents = false;
  }
}
