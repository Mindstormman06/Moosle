import type { Dashboard, User } from "../bindings";

export type View = "boot" | "login" | "dashboard";

/**
 * The single source of UI state. Components read its fields, which are
 * reactive; only the actions module writes to them.
 */
export class Store {
  view = $state<View>("boot");
  siteUrl = $state("");
  username = $state("");
  loginError = $state<string | null>(null);
  signingIn = $state(false);
  user = $state<User | null>(null);
  dashboard = $state<Dashboard | null>(null);
  dashboardError = $state<string | null>(null);
  loading = $state(false);
}
