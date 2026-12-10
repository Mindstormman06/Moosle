import { save as saveDialog } from "@tauri-apps/plugin-dialog";

import { commands } from "../../bindings";
import { decode } from "../text";
import { handled } from "./outcome";
import type { Store } from "../store.svelte";

// How long typing must pause before the notes are saved.
const SAVE_AFTER_MS = 600;

/**
 * The notes for the course shown. Edits save a moment after typing pauses,
 * and at once before the course changes or the notes are exported, so none
 * are lost.
 */
export class NoteActions {
  private timer: ReturnType<typeof setTimeout> | null = null;
  // Counts loads, so notes for a course no longer shown are dropped.
  private request = 0;

  constructor(private readonly store: Store) {}

  toggle(): void {
    this.store.notesOpen = !this.store.notesOpen;
    const courseId = this.store.courseId;
    if (!this.store.notesOpen) void this.flush().then(() => { this.reset(); });
    else if (courseId != null) void this.show(courseId);
  }

  // Loads the course's notes, if the notes are open, after saving the last course's.
  async show(courseId: number): Promise<void> {
    if (!this.store.notesOpen || this.store.note?.courseId === courseId) return;
    await this.flush();
    const request = ++this.request;
    this.store.note = null;
    const text = await handled(commands.courseNote(courseId));
    if (request !== this.request) return;
    if (text.status === "ok") {
      this.store.note = { courseId, text: text.data, saved: true, error: null };
    } else {
      this.store.notice = { text: text.error.message, path: null, error: true };
    }
  }

  edit(text: string): void {
    if (!this.store.note) return;
    this.store.note.text = text;
    this.store.note.saved = false;
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.flush(), SAVE_AFTER_MS);
  }

  // Saves any edit not saved yet.
  async flush(): Promise<void> {
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
    const note = this.store.note;
    if (!note || note.saved) return;
    const { courseId, text } = note;
    const saved = await handled(commands.saveCourseNote(courseId, text));
    const current = this.store.note;
    if (current?.courseId !== courseId) return;
    if (saved.status === "error") {
      current.error = saved.error.message;
    } else if (current.text === text) {
      current.saved = true;
      current.error = null;
    }
  }

  // Saves the notes as a Markdown file where the user chooses.
  async export(): Promise<void> {
    await this.flush();
    const note = this.store.note;
    const course = this.store.course;
    if (!note || !course) return;
    const name = `${decode(course.shortname).replace(/[<>:"/\\|?*]/g, "_").trim() || "Course"} notes.md`;
    const path = await saveDialog({
      title: "Export notes",
      defaultPath: name,
      filters: [{ name: "Markdown", extensions: ["md"] }],
    });
    if (typeof path !== "string") return;
    const exported = await handled(commands.exportCourseNotes(note.courseId, path));
    this.store.notice = exported.status === "ok"
      ? { text: "Exported the notes", path, error: false }
      : { text: exported.error.message, path: null, error: true };
  }

  // Forgets the notes shown. The account may have changed already, so an
  // edit not yet saved is dropped rather than saved to the wrong account;
  // account changes save first.
  reset(): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
    this.request += 1;
    this.store.note = null;
  }
}
