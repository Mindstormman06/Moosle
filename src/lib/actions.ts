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
} from "../bindings";
import { courseKey } from "./format";
import type { Page, Store } from "./store.svelte";

export interface LoginForm {
  siteUrl: string;
  username: string;
  password: string;
  remember: boolean;
}

type Outcome<T> = { status: "ok"; data: T } | { status: "error"; error: MoosleError };

/**
 * Everything the UI can ask the backend to do. Calls the generated command
 * bindings, writes the results into the store, and logs every error it shows.
 */
export class Actions {
  constructor(private readonly store: Store) {}

  async boot(): Promise<void> {
    await events.dashboardChanged.listen((e) => { this.onDashboard(e.payload); });
    await events.syncStatusChanged.listen((e) => { this.onSyncStatus(e.payload); });
    await events.browserLoginFinished.listen((e) => { this.onBrowserLogin(e.payload); });
    this.store.settings = await commands.settings();
    await this.changeAccount(commands.start());
  }

  showPage(page: Page): void {
    this.store.page = page;
  }

  // Shows the change at once, and puts the old settings back if saving fails.
  async updateSettings(change: Partial<Settings>): Promise<void> {
    const before = this.store.settings;
    if (!before) return;
    this.store.settings = { ...before, ...change };
    this.store.settingsError = null;
    const result = await this.handled(commands.saveSettings(this.store.settings));
    if (result.status === "ok") {
      this.store.settings = result.data;
    } else {
      this.store.settings = before;
      this.store.settingsError = result.error.message;
    }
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
    const result = await this.handled(commands.checkSite(address));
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
    const result = await this.handled(commands.login(form.siteUrl, form.username, form.password, form.remember));
    this.store.signingIn = false;
    if (result.status === "error") this.store.loginError = result.error.message;
    else this.enter(result.data);
  }

  // Opens the site's sign-in page in the browser; the site's link back finishes it.
  async browserLogin(siteUrl: string, provider: string | null, remember: boolean): Promise<void> {
    this.store.loginError = null;
    const started = await this.handled(commands.startBrowserLogin(siteUrl, provider, remember));
    if (started.status === "error") {
      this.store.loginError = started.error.message;
      return;
    }
    const opened = await this.handled(commands.openExternal(started.data));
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

  async logout(): Promise<void> {
    await this.changeAccount(commands.logout());
  }

  async switchAccount(id: string): Promise<void> {
    await this.changeAccount(commands.switchAccount(id));
  }

  async removeAccount(id: string): Promise<void> {
    await this.changeAccount(commands.removeAccount(id));
  }

  addAccount(): void {
    this.store.addingAccount = true;
    this.store.loginError = null;
    this.store.loginNotice = null;
    this.store.view = "login";
  }

  cancelAddAccount(): void {
    this.store.addingAccount = false;
    this.store.view = this.store.session?.signedIn ? "main" : "login";
  }

  // The result arrives as sync events, which also come from background syncs.
  async refresh(): Promise<void> {
    await commands.syncNow();
  }

  async open(url: string): Promise<void> {
    const result = await this.handled(commands.openExternal(url));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // The new list arrives as a dashboard event.
  async markDone(key: string, done: boolean): Promise<void> {
    const result = await this.handled(commands.markDone(key, done));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // `due` is a datetime-local value, in the user's time zone. Returns why it failed, or null.
  async addTask(name: string, due: string): Promise<string | null> {
    const time = new Date(due).getTime();
    if (Number.isNaN(time)) return "Pick when it's due.";
    const result = await this.handled(commands.addTask(name, Math.floor(time / 1000)));
    return result.status === "error" ? result.error.message : null;
  }

  async removeTask(key: string): Promise<void> {
    const result = await this.handled(commands.removeTask(key));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // The calendar subscription address, or why there is none.
  async calendarFeed(): Promise<{ link: string } | { error: string }> {
    const result = await this.handled(commands.calendarFeed());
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
    const result = await this.handled(commands.openOnSite(url));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // Runs a command that returns the new account state, and shows `notice` on the sign-in screen if it lands there.
  private async changeAccount(call: Promise<Outcome<SessionInfo>>, notice: string | null = null): Promise<void> {
    const result = await this.handled(call);
    if (result.status === "error") {
      this.store.loginError = result.error.message;
      this.store.view = "login";
      return;
    }
    this.store.loginError = null;
    this.store.loginNotice = notice;
    this.enter(result.data);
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
  }

  private async showCached(): Promise<void> {
    const result = await this.handled(commands.cachedDashboard());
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
    }
    if (!session.signedIn) {
      this.store.view = "login";
      return;
    }
    this.store.loginError = null;
    this.store.loginNotice = null;
    this.store.view = "main";
    void this.showCached().then(() => this.refresh());
  }

  private async handled<T>(call: Promise<Outcome<T>>): Promise<Outcome<T>> {
    const result = await call;
    if (result.status === "error") {
      await logError(`${result.error.kind}: ${result.error.message}`);
    }
    return result;
  }
}

// What a failed sync means for the user, on top of what went wrong.
function describeSyncError(error: MoosleError): string {
  if (error.kind === "unavailable") return `${error.message} Showing what was last synced; Moosle will check less often until the site is back.`;
  return error.message;
}
