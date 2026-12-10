import type { Account, Course, CourseContents, CourseFile, Dashboard, FileHit, FileView, SessionInfo, Settings } from "../bindings";
import { courseKey, defaultCourseColor } from "./format";

export type View = "boot" | "login" | "main";
export type Page = "dashboard" | "course" | "search" | "settings";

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

  courseColor(courseId: number): string {
    const chosen = this.settings?.courseColors[courseKey(this.active?.siteUrl ?? "", courseId)];
    return chosen ?? defaultCourseColor(courseId);
  }
}
