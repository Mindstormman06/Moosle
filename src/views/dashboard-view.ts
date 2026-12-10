import type { Actions } from "../actions";
import { byId, decode } from "../dom";
import { formatTime } from "../format";
import type { State, Store } from "../store";
import { renderAssignments } from "./assignment-list";
import { renderCourses } from "./course-list";

/**
 * The signed-in screen: a header with the user and refresh/sign-out buttons,
 * the upcoming assignments, and the course list.
 */
export class DashboardView {
  private readonly refresh = byId("btn-refresh", HTMLButtonElement);

  constructor(store: Store, private readonly actions: Actions) {
    this.refresh.addEventListener("click", () => {
      void this.actions.refresh();
    });
    byId("btn-logout", HTMLElement).addEventListener("click", () => {
      void this.actions.logout();
    });
    store.subscribe((state) => {
      this.render(state);
    });
  }

  private render(state: Readonly<State>): void {
    byId("view-dashboard", HTMLElement).hidden = state.view !== "dashboard";
    byId("view-boot", HTMLElement).hidden = state.view !== "boot";
    if (state.view !== "dashboard") return;

    byId("user-name", HTMLElement).textContent = decode(state.user?.fullname ?? "");
    byId("site-name", HTMLElement).textContent = decode(state.user?.sitename ?? "");
    this.refresh.disabled = state.loading;
    this.refresh.textContent = state.loading ? "Loading…" : "Refresh";

    const banner = byId("dash-error", HTMLElement);
    banner.hidden = !state.dashboardError;
    banner.textContent = state.dashboardError ?? "";

    const dashboard = state.dashboard;
    if (!dashboard) return;
    const open = (url: string) => {
      void this.actions.open(url);
    };
    byId("fetched-at", HTMLElement).textContent = `Updated ${formatTime(dashboard.fetchedAt)}`;
    renderAssignments(byId("assignments", HTMLElement), byId("assign-count", HTMLElement), dashboard.assignments, open);
    renderCourses(byId("courses", HTMLElement), byId("course-count", HTMLElement), dashboard, open);
  }
}
