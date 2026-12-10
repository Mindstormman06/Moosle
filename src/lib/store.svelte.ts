import type { Account, Dashboard, SessionInfo } from "../bindings";

export type View = "boot" | "login" | "main";

/**
 * The single source of UI state. Components read its fields, which are
 * reactive; only the actions module writes to them.
 */
export class Store {
  view = $state<View>("boot");
  session = $state<SessionInfo | null>(null);
  addingAccount = $state(false);
  loginError = $state<string | null>(null);
  signingIn = $state(false);
  dashboard = $state<Dashboard | null>(null);
  dashboardError = $state<string | null>(null);
  loading = $state(false);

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
}
