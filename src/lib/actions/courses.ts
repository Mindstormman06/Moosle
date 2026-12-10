import { convertFileSrc } from "@tauri-apps/api/core";

import { commands, type CourseFile, type FileView, type MoosleError } from "../../bindings";
import { handled, type Outcome } from "./outcome";
import type { Store } from "../store.svelte";

/**
 * What the UI can ask about a course's contents. Shows the cached copy at
 * once, then the site's; an answer for a course no longer shown is dropped.
 */
export class CourseActions {
  // Counts requests to show a file, so an answer for one no longer wanted is dropped.
  private viewRequest = 0;

  constructor(private readonly store: Store) {}

  async open(courseId: number): Promise<void> {
    this.closeViewer();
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

  // Shows the file in Moosle's viewer, or in the system's app if Moosle can't show it.
  async view(moduleId: number, file: CourseFile): Promise<void> {
    const request = ++this.viewRequest;
    this.store.viewing = { moduleId, file, view: null, error: null };
    const shown = await this.withFile(file, (courseId) => commands.viewFile(courseId, moduleId, file.url), false);
    if (request !== this.viewRequest) return;
    if (shown.status === "error") {
      this.store.viewing = { moduleId, file, view: null, error: shown.error.message };
    } else if (shown.data.viewer === "external") {
      this.store.viewing = null;
      await this.openWithSystem(moduleId, file);
    } else {
      this.store.viewing = { moduleId, file, view: shown.data, error: null };
    }
  }

  // Plays a YouTube video in a window of its own.
  async playVideo(id: string, title: string): Promise<void> {
    const played = await handled(commands.playVideo(id, title));
    if (played.status === "error") this.fail(played.error);
  }

  closeViewer(): void {
    this.viewRequest += 1;
    this.store.viewing = null;
  }

  // The bytes of a file the viewer shows, read from its kept copy.
  async bytes(view: FileView): Promise<ArrayBuffer> {
    const response = await fetch(this.address(view));
    if (!response.ok) throw new Error(`Could not read ${view.name} (${String(response.status)}).`);
    return response.arrayBuffer();
  }

  // An address the window can load a kept file from, such as for an image.
  address(view: FileView): string {
    return convertFileSrc(view.path);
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
  // A failure shows as a notice unless `notify` is false, for when the caller shows it itself.
  private async withFile<T>(
    file: CourseFile,
    call: (courseId: number) => Promise<Outcome<T>>,
    notify = true,
  ): Promise<Outcome<T>> {
    const courseId = this.store.courseId;
    if (courseId == null) return { status: "error", error: { kind: "invalidInput", message: "No course is open." } };
    this.store.busyFile = file.url;
    this.store.notice = null;
    const result = await handled(call(courseId));
    this.store.busyFile = null;
    if (result.status === "error" && notify) this.fail(result.error);
    return result;
  }

  private fail(error: MoosleError): void {
    this.store.notice = { text: error.message, path: null, error: true };
  }

  close(): void {
    this.store.viewing = null;
    this.store.courseId = null;
    this.store.contents = null;
    this.store.contentsError = null;
    this.store.loadingContents = false;
  }
}
