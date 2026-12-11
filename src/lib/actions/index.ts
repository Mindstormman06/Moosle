import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { error as logError } from "@tauri-apps/plugin-log";

import {
  commands,
  events,
  type BrowserLoginFinished,
  type DashboardChanged,
  type MoosleError,
  type SessionInfo,
  type Settings,
  type SiteCheck,
  type SyncStatus,
} from "../../bindings";
import { CourseActions } from "./courses";
import { DashboardActions } from "./dashboard";
import { NavigationActions, type Place } from "./navigation";
import { NoteActions } from "./notes";
import { SearchActions } from "./search";
import { SubmitActions } from "./submit";
import { UpdateActions } from "./updates";
import { courseKey } from "../format";
import { handled, type Outcome } from "./outcome";
import type { Page, Store } from "../store.svelte";

export interface LoginForm {
  siteUrl: string;
  username: string;
  password: string;
  remember: boolean;
}

/**
 * Everything the UI can ask the backend to do. Calls the generated command
 * bindings, writes the results into the store, and logs every error it shows.
 */
export class Actions {
  readonly courses: CourseActions;
  readonly dashboard: DashboardActions;
  readonly navigation: NavigationActions;
  readonly search: SearchActions;
  readonly notes: NoteActions;
  readonly submit: SubmitActions;
  readonly updates: UpdateActions;

  constructor(private readonly store: Store) {
    this.notes = new NoteActions(store);
    this.courses = new CourseActions(store, this.notes);
    this.search = new SearchActions(store);
    this.submit = new SubmitActions(store);
    this.updates = new UpdateActions(store);
    this.dashboard = new DashboardActions(store, (change) => this.updateSettings(change));
    this.navigation = new NavigationActions((place) => this.show(place));
  }

  async boot(): Promise<void> {
    await events.dashboardChanged.listen((e) => { this.onDashboard(e.payload); });
    await events.syncStatusChanged.listen((e) => { this.onSyncStatus(e.payload); });
    await events.browserLoginFinished.listen((e) => { this.onBrowserLogin(e.payload); });
    await this.submit.listenForDrops();
    await this.updates.listen();
    this.store.settings = await commands.settings();
    await this.changeAccount(commands.start());
  }

  showPage(page: Page): void {
    this.courses.closeViewer();
    this.store.page = page;
    if (page === "search") void this.search.refreshStale();
    if (page === "dashboard") void this.dashboard.refreshNews();
  }

  // Goes back (-1) or forward (1) through the pages visited.
  async go(by: number): Promise<void> {
    await (by < 0 ? this.navigation.back() : this.navigation.forward());
  }

  toggleShortcuts(): void {
    this.store.showingShortcuts = !this.store.showingShortcuts;
  }

  // Closes the topmost thing open over the page; false if nothing was.
  dismiss(): boolean {
    if (this.store.showingShortcuts) this.store.showingShortcuts = false;
    else if (this.store.addingTask) this.store.addingTask = false;
    else if (this.store.editingDashboard) this.store.editingDashboard = false;
    else return false;
    return true;
  }

  async closeWindow(): Promise<void> {
    const result = await handled(commands.closeWindow());
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  async quit(): Promise<void> {
    await this.notes.flush();
    await commands.quit();
  }

  // Shows the change at once, and puts the old settings back if saving fails.
  async updateSettings(change: Partial<Settings>): Promise<void> {
    const before = this.store.settings;
    if (!before) return;
    this.store.settings = { ...before, ...change };
    this.store.settingsError = null;
    const result = await handled(commands.saveSettings(this.store.settings));
    if (result.status === "ok") {
      this.store.settings = result.data;
    } else {
      this.store.settings = before;
      this.store.settingsError = result.error.message;
    }
  }

  // Asks for a folder with the system's picker; cancelling changes nothing.
  async chooseDownloadFolder(): Promise<void> {
    const folder = await openDialog({ directory: true, title: "Download course files to" });
    if (typeof folder === "string") await this.updateSettings({ downloadFolder: folder });
  }

  async setCourseColor(courseId: number, color: string): Promise<void> {
    const key = courseKey(this.store.active?.siteUrl ?? "", courseId);
    const others = Object.entries(this.store.settings?.courseColors ?? {}).filter(([k]) => k !== key);
    await this.updateSettings({ courseColors: Object.fromEntries([...others, [key, color]]) });
  }

  // The site's own address and how it signs in, or null with the reason in the store.
  async checkSite(address: string): Promise<SiteCheck | null> {
    this.store.signingIn = true;
    this.store.loginError = null;
    const result = await handled(commands.checkSite(address));
    this.store.signingIn = false;
    if (result.status === "ok") return result.data;
    this.store.loginError = result.error.message;
    return null;
  }

  clearLoginError(): void {
    this.store.loginError = null;
  }

  async login(form: LoginForm): Promise<void> {
    this.store.signingIn = true;
    this.store.loginError = null;
    const result = await handled(commands.login(form.siteUrl, form.username, form.password, form.remember));
    this.store.signingIn = false;
    if (result.status === "error") this.store.loginError = result.error.message;
    else this.enter(result.data);
  }

  // Opens the site's sign-in page in the browser; the site's link back finishes it.
  async browserLogin(siteUrl: string, provider: string | null, remember: boolean): Promise<void> {
    this.store.loginError = null;
    const started = await handled(commands.startBrowserLogin(siteUrl, provider, remember));
    if (started.status === "error") {
      this.store.loginError = started.error.message;
      return;
    }
    const opened = await handled(commands.openExternal(started.data));
    if (opened.status === "error") {
      this.store.loginError = opened.error.message;
      return;
    }
    this.store.waitingForBrowser = true;
  }

  async cancelBrowserLogin(): Promise<void> {
    this.store.waitingForBrowser = false;
    await commands.cancelBrowserLogin();
  }

  // Each account change saves the notes being typed first, while they still belong to this account.
  async logout(): Promise<void> {
    await this.notes.flush();
    await this.changeAccount(commands.logout());
  }

  async switchAccount(id: string): Promise<void> {
    await this.notes.flush();
    await this.changeAccount(commands.switchAccount(id));
  }

  async removeAccount(id: string): Promise<void> {
    await this.notes.flush();
    await this.changeAccount(commands.removeAccount(id));
  }

  addAccount(): void {
    void this.notes.flush();
    this.store.addingAccount = true;
    this.store.loginError = null;
    this.store.loginNotice = null;
    this.store.view = "login";
  }

  cancelAddAccount(): void {
    this.store.addingAccount = false;
    this.store.view = this.store.session?.signedIn ? "main" : "login";
  }

  // The result arrives as sync events, which also come from background syncs. The dashboard's news is asked for again too.
  async refresh(): Promise<void> {
    const synced = commands.syncNow();
    if (this.store.page === "dashboard") void this.dashboard.refreshNews(true);
    await synced;
  }

  async open(url: string): Promise<void> {
    const result = await handled(commands.openExternal(url));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // The new list arrives as a dashboard event.
  async markDone(key: string, done: boolean): Promise<void> {
    const result = await handled(commands.markDone(key, done));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // `due` is a datetime-local value, in the user's time zone. Returns why it failed, or null.
  async addTask(name: string, due: string): Promise<string | null> {
    const time = new Date(due).getTime();
    if (Number.isNaN(time)) return "Pick when it's due.";
    const result = await handled(commands.addTask(name, Math.floor(time / 1000)));
    return result.status === "error" ? result.error.message : null;
  }

  async removeTask(key: string): Promise<void> {
    const result = await handled(commands.removeTask(key));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // The calendar subscription address, or why there is none.
  async calendarFeed(): Promise<{ link: string } | { error: string }> {
    const result = await handled(commands.calendarFeed());
    return result.status === "ok" ? { link: result.data } : { error: result.error.message };
  }

  // Puts text on the clipboard; false if the system refused, which is logged.
  async copy(text: string): Promise<boolean> {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch (error) {
      await logError(`could not copy to the clipboard: ${String(error)}`);
      return false;
    }
  }

  // For pages on the signed-in site: the browser arrives signed in where the site allows it.
  async openOnSite(url: string): Promise<void> {
    const result = await handled(commands.openOnSite(url));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // Runs a command that returns the new account state, and shows `notice` on the sign-in screen if it lands there.
  private async changeAccount(call: Promise<Outcome<SessionInfo>>, notice: string | null = null): Promise<void> {
    const result = await handled(call);
    if (result.status === "error") {
      this.store.loginError = result.error.message;
      this.store.view = "login";
      return;
    }
    this.store.loginError = null;
    this.store.loginNotice = notice;
    this.enter(result.data);
  }

  private async show(place: Place): Promise<void> {
    if (place.page === "course" && place.courseId != null) await this.courses.open(place.courseId);
    else if (place.page === "assignment" && place.assignment) await this.submit.open(place.assignment.courseId, place.assignment.cmid);
    else this.showPage(place.page);
  }

  private onDashboard(change: DashboardChanged): void {
    if (change.account === this.store.session?.active) this.store.dashboard = change.dashboard;
  }

  private onBrowserLogin(finished: BrowserLoginFinished): void {
    this.store.waitingForBrowser = finished.waiting;
    if (finished.session) {
      this.enter(finished.session);
      return;
    }
    if (finished.error) void logError(`browser sign-in ${finished.error.kind}: ${finished.error.message}`);
    this.store.loginError = finished.error?.message ?? null;
    this.store.view = "login";
  }

  private onSyncStatus(status: SyncStatus): void {
    if (status.account !== this.store.session?.active) return;
    this.store.syncing = status.syncing;
    if (status.syncing) return;
    this.store.dashboardError = status.error ? describeSyncError(status.error) : null;
    if (status.error) void logError(`sync ${status.error.kind}: ${status.error.message}`);
    if (status.error?.kind === "sessionExpired") void this.changeAccount(commands.start(), status.error.message);
    // The first sync makes news possible, and later ones keep it fresh while the dashboard is up.
    if (!status.error && this.store.page === "dashboard" && this.store.view === "main") void this.dashboard.refreshNews();
  }

  private async showCached(): Promise<void> {
    const result = await handled(commands.cachedDashboard());
    if (result.status === "ok") this.store.dashboard = result.data;
    else this.store.dashboardError = result.error.message;
  }

  private enter(session: SessionInfo): void {
    const switched = session.active !== this.store.session?.active;
    this.store.session = session;
    this.store.addingAccount = false;
    this.store.signingIn = false;
    this.store.waitingForBrowser = false;
    if (switched) {
      this.store.dashboard = null;
      this.store.dashboardError = null;
      this.store.page = "dashboard";
      this.courses.close();
      this.search.clear();
      this.submit.close();
      this.dashboard.forget();
      this.navigation.forget();
    }
    if (!session.signedIn) {
      this.store.view = "login";
      return;
    }
    this.store.loginError = null;
    this.store.loginNotice = null;
    this.store.view = "main";
    void this.dashboard.showCachedNews();
    void this.showCached().then(() => this.refresh());
  }
}

// What a failed sync means for the user, on top of what went wrong.
function describeSyncError(error: MoosleError): string {
  if (error.kind === "unavailable") return `${error.message} Showing what was last synced; Moosle will check less often until the site is back.`;
  return error.message;
}
