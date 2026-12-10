import { commands } from "../../bindings";
import { handled } from "./outcome";
import type { Store } from "../store.svelte";

/**
 * Finding files by name across the user's courses. Each search runs over the
 * courses' cached contents; opening the search page also fetches the courses
 * a search would miss, then searches again.
 */
export class SearchActions {
  // Counts searches, so an answer for a query no longer typed is dropped.
  private request = 0;

  constructor(private readonly store: Store) {}

  // Brings the course copies up to date, then repeats the search if any changed.
  async refreshStale(): Promise<void> {
    if (this.store.searchUpdating) return;
    this.store.searchUpdating = true;
    const changed = await handled(commands.refreshForSearch());
    this.store.searchUpdating = false;
    if (changed.status === "error") this.store.searchError = changed.error.message;
    else if (changed.data) await this.find(this.store.searchQuery);
  }

  async find(query: string): Promise<void> {
    const request = ++this.request;
    this.store.searchQuery = query;
    if (!query.trim()) {
      this.store.searchHits = [];
      return;
    }
    const hits = await handled(commands.searchFiles(query));
    if (request !== this.request) return;
    if (hits.status === "ok") {
      this.store.searchHits = hits.data;
      this.store.searchError = null;
    } else {
      this.store.searchError = hits.error.message;
    }
  }

  clear(): void {
    this.request += 1;
    this.store.searchQuery = "";
    this.store.searchHits = [];
    this.store.searchError = null;
  }
}
