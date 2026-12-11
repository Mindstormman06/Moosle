import type {
  Account, AssignmentDetail, Course, CourseContents, CourseFile, Dashboard, FileHit, FileView, News, SessionInfo,
  Settings, SubmissionReceipt, UpdateFound, UpdateStatus,
} from "../bindings";
import { courseKey, defaultCourseColor } from "./format";

export type View = "boot" | "login" | "main";
export type Page = "dashboard" | "course" | "search" | "settings" | "assignment";

// The notes for the course shown: `saved` is false while an edit waits to be
// saved, and `error` says why the last save failed.
export interface CourseNote {
  courseId: number;
  text: string;
  saved: boolean;
  error: string | null;
}

// A course file, with the course and the resource or folder it is in.
export interface FileRef {
  courseId: number;
  moduleId: number;
  file: CourseFile;
}

// A course file shown in Moosle's viewer; `view` is null while the file is
// fetched, and stays null with `error` set if it couldn't be.
export interface Viewing extends FileRef {
  view: FileView | null;
  error: string | null;
}

// An assignment, by its course and course module.
export interface AssignmentRef {
  courseId: number;
  cmid: number;
}

// The user's changes to a submission, not sent yet: the handed-in files that
// stay, by address; files on this computer to add, by path; the online text;
// and whether they accepted the submission statement.
export interface SubmissionDraft {
  keep: string[];
  add: string[];
  text: string;
  accept: boolean;
}

// A short message about something the user did, with the file it is about, if any.
export interface Notice {
  text: string;
  path: string | null;
  error: boolean;
}

/**
 * The single source of UI state. Components read its fields, which are
 * reactive; only the actions module writes to them.
 */
export class Store {
  view = $state<View>("boot");
  page = $state<Page>("dashboard");
  session = $state<SessionInfo | null>(null);
  addingAccount = $state(false);
  loginError = $state<string | null>(null);
  loginNotice = $state<string | null>(null);
  signingIn = $state(false);
  // A sign-in is open in the browser, and Moosle is waiting for the site's link back.
  waitingForBrowser = $state(false);
  dashboard = $state<Dashboard | null>(null);
  dashboardError = $state<string | null>(null);
  syncing = $state(false);
  // The grades and announcements the dashboard's widgets show, cached or fresh.
  news = $state<News | null>(null);
  newsError = $state<string | null>(null);
  loadingNews = $state(false);
  // The dashboard's widgets show controls to move, resize and hide them.
  editingDashboard = $state(false);
  // The form for a new personal task is open on the dashboard.
  addingTask = $state(false);
  // The list of keyboard shortcuts is open.
  showingShortcuts = $state(false);
  // What this copy can do about updates, a newer version found, and the latest word on looking or installing.
  updateStatus = $state<UpdateStatus | null>(null);
  update = $state<UpdateFound | null>(null);
  updateDismissed = $state(false);
  updateMessage = $state<string | null>(null);
  checkingUpdate = $state(false);
  installingUpdate = $state(false);
  settings = $state<Settings | null>(null);
  settingsError = $state<string | null>(null);
  // The course page shows `courseId`; `contents` is its latest copy, cached or fresh.
  courseId = $state<number | null>(null);
  contents = $state<CourseContents | null>(null);
  contentsError = $state<string | null>(null);
  loadingContents = $state(false);
  // The address of a course file being fetched, and the latest word on what happened to one.
  busyFile = $state<string | null>(null);
  notice = $state<Notice | null>(null);
  viewing = $state<Viewing | null>(null);
  // The notes panel is open beside each course shown.
  notesOpen = $state(false);
  note = $state<CourseNote | null>(null);
  searchQuery = $state("");
  searchHits = $state<FileHit[]>([]);
  searchError = $state<string | null>(null);
  // Courses never opened or not fetched for a while are being fetched for the search.
  searchUpdating = $state(false);
  // The assignment page shows `assignmentRef`; `assignment` is the site's latest word on it.
  assignmentRef = $state<AssignmentRef | null>(null);
  assignment = $state<AssignmentDetail | null>(null);
  assignmentError = $state<string | null>(null);
  loadingAssignment = $state(false);
  submissionDraft = $state<SubmissionDraft | null>(null);
  // A submission on its way: saved as a draft, or submitted for grading.
  sending = $state<"save" | "submit" | null>(null);
  // What the site holds after the last submission sent from this page.
  receipt = $state<SubmissionReceipt | null>(null);
  // Files are being dragged over the window.
  dropping = $state(false);

  get accounts(): Account[] {
    return this.session?.accounts ?? [];
  }

  get active(): Account | null {
    return this.accounts.find((a) => a.id === this.session?.active) ?? null;
  }

  // Whether switching to the account needs no password: it is in use now or kept signed in.
  canEnter(account: Account): boolean {
    return account.remembered || (account.id === this.session?.active && this.session.signedIn);
  }

  get course(): Course | null {
    return this.dashboard?.courses.find((c) => c.id === this.courseId) ?? null;
  }

  // Whether the draft differs from what the site holds.
  get draftChanged(): boolean {
    const draft = this.submissionDraft;
    const held = this.assignment?.handedIn;
    if (!draft || !held) return false;
    return draft.add.length > 0 || draft.keep.length !== held.files.length || draft.text.trim() !== held.text.trim();
  }

  courseColor(courseId: number): string {
    const chosen = this.settings?.courseColors[courseKey(this.active?.siteUrl ?? "", courseId)];
    return chosen ?? defaultCourseColor(courseId);
  }
}
