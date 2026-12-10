import { error as logError } from "@tauri-apps/plugin-log";

import { commands, type MoosleError, type SessionInfo } from "../bindings";
import type { Store } from "./store.svelte";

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
    const result = await this.handled(commands.restoreSession());
    if (result.status === "error") this.showLogin(result.error.message);
    else this.enter(result.data);
  }

  async login(form: LoginForm): Promise<void> {
    this.store.signingIn = true;
    this.store.loginError = null;
    const result = await this.handled(commands.login(form.siteUrl, form.username.trim(), form.password, form.remember));
    this.store.signingIn = false;
    if (result.status === "error") this.showLogin(result.error.message);
    else this.enter(result.data);
  }

  async logout(): Promise<void> {
    const result = await this.handled(commands.logout());
    this.store.user = null;
    this.store.dashboard = null;
    this.showLogin(result.status === "error" ? result.error.message : null);
  }

  async refresh(): Promise<void> {
    this.store.loading = true;
    this.store.dashboardError = null;
    const result = await this.handled(commands.loadDashboard());
    this.store.loading = false;
    if (result.status === "ok") this.store.dashboard = result.data;
    else if (result.error.kind === "sessionExpired") this.showLogin(result.error.message);
    else this.store.dashboardError = result.error.message;
  }

  async open(url: string): Promise<void> {
    const result = await this.handled(commands.openExternal(url));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  private enter(session: SessionInfo): void {
    this.store.siteUrl = session.siteUrl;
    this.store.username = session.username;
    if (!session.user) {
      this.showLogin(null);
      return;
    }
    this.store.user = session.user;
    this.store.loginError = null;
    this.store.view = "dashboard";
    void this.refresh();
  }

  private showLogin(error: string | null): void {
    this.store.loginError = error;
    this.store.signingIn = false;
    this.store.view = "login";
  }

  private async handled<T>(call: Promise<Outcome<T>>): Promise<Outcome<T>> {
    const result = await call;
    if (result.status === "error") {
      await logError(`${result.error.kind}: ${result.error.message}`);
    }
    return result;
  }
}
