import type { AssignmentRef, Page } from "../store.svelte";

// Pages kept for going back; older ones drop off.
const KEPT = 50;

// A page the user was on, with the course or assignment it showed.
export interface Place {
  page: Page;
  courseId: number | null;
  assignment: AssignmentRef | null;
}

function key(place: Place): string {
  if (place.page === "course") return `course:${String(place.courseId)}`;
  if (place.page === "assignment") return `assignment:${String(place.assignment?.courseId)}:${String(place.assignment?.cmid)}`;
  return place.page;
}

/**
 * Back and forward through the pages the user visited, like a browser's
 * history. The window reports each page it shows; going back or forward
 * shows a page again through `go`, without adding it.
 */
export class NavigationActions {
  private places: Place[] = [];
  private index = -1;
  private going: string | null = null;

  constructor(private readonly go: (place: Place) => Promise<void>) {}

  visited(place: Place): void {
    const visiting = key(place);
    if (this.going === visiting) {
      this.going = null;
      return;
    }
    const current = this.index >= 0 ? this.places[this.index] : undefined;
    if (current && key(current) === visiting) return;
    this.places = [...this.places.slice(0, this.index + 1), place].slice(-KEPT);
    this.index = this.places.length - 1;
  }

  async back(): Promise<void> {
    await this.step(-1);
  }

  async forward(): Promise<void> {
    await this.step(1);
  }

  forget(): void {
    this.places = [];
    this.index = -1;
    this.going = null;
  }

  private async step(by: number): Promise<void> {
    const to = this.index + by;
    if (to < 0 || to >= this.places.length) return;
    const target = this.places[to];
    this.index = to;
    this.going = key(target);
    await this.go(target);
  }
}
