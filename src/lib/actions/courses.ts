import { commands, type CourseFile, type MoosleError } from "../../bindings";
import { handled, type Outcome } from "./outcome";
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

  async download(moduleId: number, file: CourseFile): Promise<void> {
    const saved = await this.withFile(file, (courseId) => commands.downloadFile(courseId, moduleId, file.url));
    if (saved.status === "ok") this.store.notice = { text: `Saved ${file.name}`, path: saved.data, error: false };
  }

  async openWithSystem(moduleId: number, file: CourseFile): Promise<void> {
    await this.withFile(file, (courseId) => commands.openFileWithSystem(courseId, moduleId, file.url));
  }

  async showInFolder(path: string): Promise<void> {
    const shown = await handled(commands.showInFolder(path));
    if (shown.status === "error") this.fail(shown.error);
  }

  dismissNotice(): void {
    this.store.notice = null;
  }

  // Runs a command on a file of the course shown, marking the file busy meanwhile.
  private async withFile<T>(
    file: CourseFile,
    call: (courseId: number) => Promise<Outcome<T>>,
  ): Promise<Outcome<T>> {
    const courseId = this.store.courseId;
    if (courseId == null) return { status: "error", error: { kind: "invalidInput", message: "No course is open." } };
    this.store.busyFile = file.url;
    this.store.notice = null;
    const result = await handled(call(courseId));
    this.store.busyFile = null;
    if (result.status === "error") this.fail(result.error);
    return result;
  }

  private fail(error: MoosleError): void {
    this.store.notice = { text: error.message, path: null, error: true };
  }

  close(): void {
    this.store.courseId = null;
    this.store.contents = null;
    this.store.contentsError = null;
    this.store.loadingContents = false;
  }
}
