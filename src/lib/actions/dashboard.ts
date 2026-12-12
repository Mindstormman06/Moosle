import { commands, type Settings, type Widget, type WidgetSlot } from "../../bindings";
import { compact, moveTo, shift, step } from "../columns";
import { handled } from "./outcome";
import type { Store } from "../store.svelte";

// News older than this is fetched again when the dashboard asks for it.
const STALE_MS = 10 * 60_000;

// The dashboard a new user sees, the same as `WidgetSlot::defaults` in moosle-core.
export const DEFAULT_LAYOUT: WidgetSlot[] = [
  { widget: "overdue", wide: true, column: 0 },
  { widget: "dueSoon", wide: true, column: 0 },
  { widget: "courses", wide: true, column: 0 },
  { widget: "grades", wide: false, column: 1 },
  { widget: "announcements", wide: false, column: 1 },
  { widget: "workload", wide: false, column: 1 },
];

export const WIDGET_NAMES: Record<Widget, string> = {
  overdue: "Overdue",
  dueSoon: "Due soon",
  today: "Today",
  workload: "Workload",
  grades: "Recent grades",
  announcements: "Announcements",
  courses: "Courses",
  tasks: "Personal tasks",
};

/**
 * What the dashboard can ask for: the news its widgets show, cached first,
 * and changes to which widgets it shows and in what order, which are saved
 * in the settings.
 */
export class DashboardActions {
  // Counts news requests, so an answer for an account no longer shown is dropped.
  private newsRequest = 0;

  constructor(
    private readonly store: Store,
    private readonly save: (change: Partial<Settings>) => Promise<void>,
  ) {}

  get layout(): WidgetSlot[] {
    return this.store.settings?.dashboard ?? [];
  }

  async showCachedNews(): Promise<void> {
    const request = this.newsRequest;
    const cached = await handled(commands.cachedNews());
    if (request === this.newsRequest && cached.status === "ok" && !this.store.news) this.store.news = cached.data;
  }

  // Asks the site again when the news shown is missing or old, or always when `force` is set.
  async refreshNews(force = false): Promise<void> {
    const news = this.store.news;
    if (this.store.loadingNews) return;
    if (!force && news && Date.now() - news.fetchedAt * 1000 < STALE_MS) return;
    const request = ++this.newsRequest;
    this.store.loadingNews = true;
    const result = await handled(commands.refreshNews());
    if (request !== this.newsRequest) return;
    this.store.loadingNews = false;
    if (result.status === "ok") {
      this.store.news = result.data;
      this.store.newsError = null;
    } else {
      this.store.newsError = result.error.message;
    }
  }

  forget(): void {
    this.newsRequest++;
    this.store.news = null;
    this.store.newsError = null;
    this.store.loadingNews = false;
    this.store.editingDashboard = false;
    this.store.addingTask = false;
  }

  setEditing(editing: boolean): void {
    this.store.editingDashboard = editing;
  }

  async arrange(layout: WidgetSlot[]): Promise<void> {
    await this.save({ dashboard: compact(layout) });
  }

  // Moves a widget `by` places up its column, or down when positive.
  async move(widget: Widget, by: number): Promise<void> {
    await this.arrange(step(this.layout, widget, by));
  }

  // Moves a widget to the bottom of the column `by` columns to the right, or left when negative.
  async moveAcross(widget: Widget, by: number): Promise<void> {
    await this.arrange(shift(this.layout, widget, by));
  }

  async toggleWide(widget: Widget): Promise<void> {
    await this.arrange(this.layout.map((s) => (s.widget === widget ? { ...s, wide: !s.wide } : s)));
  }

  async hide(widget: Widget): Promise<void> {
    await this.arrange(this.layout.filter((s) => s.widget !== widget));
  }

  async show(widget: Widget): Promise<void> {
    if (this.layout.some((s) => s.widget === widget)) return;
    // It goes to the bottom of the column a new dashboard has it in, or the last column there is.
    const columns = Math.max(1, ...this.layout.map((s) => s.column + 1));
    const column = Math.min(DEFAULT_LAYOUT.find((s) => s.widget === widget)?.column ?? 0, columns - 1);
    await this.arrange(moveTo([...this.layout, { widget, wide: false, column }], widget, column));
  }

  async reset(): Promise<void> {
    await this.arrange(DEFAULT_LAYOUT);
  }

  // Opens the form for a new personal task, on the dashboard.
  addTask(): void {
    if (!this.store.dashboard?.features.calendarEvents) return;
    this.store.page = "dashboard";
    this.store.addingTask = true;
  }

  closeTaskForm(): void {
    this.store.addingTask = false;
  }
}
