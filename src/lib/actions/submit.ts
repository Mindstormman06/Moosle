import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";

import { commands, type AssignmentDetail } from "../../bindings";
import { handled } from "./outcome";
import type { Store } from "../store.svelte";

/**
 * The assignment page: reading an assignment, gathering the user's files and
 * text, and handing them in. Files come from the system's picker or are
 * dropped on the window. After sending, the site's answer is kept as a
 * receipt that says which files arrived.
 */
export class SubmitActions {
  // Counts loads, so an answer about an assignment no longer shown is dropped.
  private request = 0;

  constructor(private readonly store: Store) {}

  // Files dropped on the window go into the submission while one can be changed.
  async listenForDrops(): Promise<void> {
    await getCurrentWebview().onDragDropEvent((event) => {
      const takesFiles = this.store.page === "assignment" && this.store.assignment?.rules.files === true
        && this.store.assignment.handedIn.canEdit && this.store.sending === null;
      const kind = event.payload.type;
      this.store.dropping = takesFiles && (kind === "enter" || kind === "over");
      if (takesFiles && kind === "drop") this.add(event.payload.paths);
    });
  }

  async open(courseId: number, cmid: number): Promise<void> {
    this.store.page = "assignment";
    const same = this.store.assignmentRef?.courseId === courseId && this.store.assignmentRef.cmid === cmid;
    if (!same) {
      this.store.assignmentRef = { courseId, cmid };
      this.store.assignment = null;
      this.store.submissionDraft = null;
      this.store.receipt = null;
    }
    await this.refresh();
  }

  async refresh(): Promise<void> {
    const ref = this.store.assignmentRef;
    if (!ref) return;
    const request = ++this.request;
    this.store.loadingAssignment = true;
    this.store.assignmentError = null;
    const detail = await handled(commands.assignment(ref.courseId, ref.cmid));
    if (request !== this.request) return;
    this.store.loadingAssignment = false;
    if (detail.status === "error") {
      this.store.assignmentError = detail.error.message;
      return;
    }
    // Unsent changes outlive a refresh, unless the site's copy changed under them.
    const before = this.store.assignment?.handedIn.modified;
    this.store.assignment = detail.data;
    if (!this.store.submissionDraft || before !== detail.data.handedIn.modified) this.reset(detail.data);
  }

  async chooseFiles(): Promise<void> {
    const chosen = await openDialog({ multiple: true, title: "Add files to your submission" });
    if (chosen) this.add(Array.isArray(chosen) ? chosen : [chosen]);
  }

  add(paths: string[]): void {
    const draft = this.store.submissionDraft;
    if (!draft) return;
    draft.add = [...draft.add, ...paths.filter((p) => !draft.add.includes(p))];
  }

  removeAdded(path: string): void {
    const draft = this.store.submissionDraft;
    if (draft) draft.add = draft.add.filter((p) => p !== path);
  }

  removeKept(url: string): void {
    const draft = this.store.submissionDraft;
    if (draft) draft.keep = draft.keep.filter((u) => u !== url);
  }

  editText(text: string): void {
    if (this.store.submissionDraft) this.store.submissionDraft.text = text;
  }

  setAccepted(accept: boolean): void {
    if (this.store.submissionDraft) this.store.submissionDraft.accept = accept;
  }

  discard(): void {
    if (this.store.assignment) this.reset(this.store.assignment);
  }

  // Hands the draft in: saved as a draft, or `submit`ted for grading.
  async send(submit: boolean): Promise<void> {
    const ref = this.store.assignmentRef;
    const draft = this.store.submissionDraft;
    const rules = this.store.assignment?.rules;
    if (!ref || !draft || !rules || this.store.sending) return;
    this.store.sending = submit ? "submit" : "save";
    this.store.assignmentError = null;
    const result = await handled(commands.sendSubmission(ref.courseId, ref.cmid, {
      keep: draft.keep,
      add: draft.add,
      text: rules.onlineText ? draft.text : null,
      // Without drafts, saving is submitting, so it must meet what submitting needs.
      submit: submit || !rules.drafts,
      acceptStatement: draft.accept,
    }));
    this.store.sending = null;
    if (result.status === "error") {
      this.store.assignmentError = result.error.message;
      return;
    }
    this.store.receipt = result.data;
    this.store.assignment = result.data.detail;
    this.reset(result.data.detail);
  }

  // Forgets the assignment shown, as when the account changes.
  close(): void {
    this.request++;
    this.store.assignmentRef = null;
    this.store.assignment = null;
    this.store.assignmentError = null;
    this.store.loadingAssignment = false;
    this.store.submissionDraft = null;
    this.store.receipt = null;
  }

  private reset(detail: AssignmentDetail): void {
    this.store.submissionDraft = {
      keep: detail.handedIn.files.map((f) => f.url),
      add: [],
      text: detail.handedIn.text,
      accept: false,
    };
  }
}
