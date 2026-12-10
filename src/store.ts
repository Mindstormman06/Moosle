import type { Dashboard, User } from "./bindings";

export type View = "boot" | "login" | "dashboard";

export interface State {
  view: View;
  siteUrl: string;
  username: string;
  loginError: string | null;
  signingIn: boolean;
  user: User | null;
  dashboard: Dashboard | null;
  dashboardError: string | null;
  loading: boolean;
}

type Listener = (state: Readonly<State>) => void;

/**
 * The single source of UI state. Views read it and re-render on every change;
 * only the actions module writes to it.
 */
export class Store {
  private state: State = {
    view: "boot",
    siteUrl: "",
    username: "",
    loginError: null,
    signingIn: false,
    user: null,
    dashboard: null,
    dashboardError: null,
    loading: false,
  };
  private readonly listeners = new Set<Listener>();

  get(): Readonly<State> {
    return this.state;
  }

  update(patch: Partial<State>): void {
    this.state = { ...this.state, ...patch };
    for (const listener of this.listeners) listener(this.state);
  }

  subscribe(listener: Listener): void {
    this.listeners.add(listener);
    listener(this.state);
  }
}
