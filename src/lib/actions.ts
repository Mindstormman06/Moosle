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
    await this.changeAccount(commands.start());
  }

  async login(form: LoginForm): Promise<void> {
    this.store.signingIn = true;
    this.store.loginError = null;
    const result = await this.handled(commands.login(form.siteUrl, form.username, form.password, form.remember));
    this.store.signingIn = false;
    if (result.status === "error") this.store.loginError = result.error.message;
    else this.enter(result.data);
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
    this.store.view = "login";
  }

  cancelAddAccount(): void {
    this.store.addingAccount = false;
    this.store.view = this.store.session?.signedIn ? "main" : "login";
  }

  async refresh(): Promise<void> {
    this.store.loading = true;
    this.store.dashboardError = null;
    const result = await this.handled(commands.loadDashboard());
    this.store.loading = false;
    if (result.status === "ok") this.store.dashboard = result.data;
    else if (result.error.kind === "sessionExpired") await this.changeAccount(commands.start(), result.error.message);
    else this.store.dashboardError = result.error.message;
  }

  async open(url: string): Promise<void> {
    const result = await this.handled(commands.openExternal(url));
    if (result.status === "error") this.store.dashboardError = result.error.message;
  }

  // Runs a command that returns the new account state, and shows `notice` on the login screen if it lands there.
  private async changeAccount(call: Promise<Outcome<SessionInfo>>, notice: string | null = null): Promise<void> {
    const result = await this.handled(call);
    if (result.status === "error") {
      this.store.loginError = result.error.message;
      this.store.view = "login";
      return;
    }
    this.store.loginError = notice;
    this.enter(result.data);
  }

  private enter(session: SessionInfo): void {
    const switched = session.active !== this.store.session?.active;
    this.store.session = session;
    this.store.addingAccount = false;
    this.store.signingIn = false;
    if (switched) {
      this.store.dashboard = null;
      this.store.dashboardError = null;
    }
    if (!session.signedIn) {
      this.store.view = "login";
      return;
    }
    this.store.loginError = null;
    this.store.view = "main";
    void this.refresh();
  }

  private async handled<T>(call: Promise<Outcome<T>>): Promise<Outcome<T>> {
    const result = await call;
    if (result.status === "error") {
      await logError(`${result.error.kind}: ${result.error.message}`);
    }
    return result;
  }
}
