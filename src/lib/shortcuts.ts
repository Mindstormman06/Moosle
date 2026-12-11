import type { Actions } from "./actions";
import type { Store } from "./store.svelte";

export const MAC = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.userAgent);
const MOD = MAC ? "⌘" : "Ctrl";

// The app's shortcuts as the help lists them, in groups.
export const SHORTCUTS: { group: string; keys: [string, string][] }[] = [
  {
    group: "Go to",
    keys: [
      [`${MOD}+1`, "Dashboard"],
      [`${MOD}+2 … ${MOD}+9`, "Your courses, in the sidebar's order"],
      [`${MOD}+K`, "Search files"],
      [`${MOD}+,`, "Settings"],
      [MAC ? "⌘+[ or ⌘+]" : "Alt+← or Alt+→", "Back or forward"],
    ],
  },
  {
    group: "Do",
    keys: [
      [`${MOD}+R or F5`, "Sync now"],
      [`${MOD}+N`, "New personal task"],
      [`${MOD}+Shift+N`, "Course notes"],
      [`${MOD}+= / ${MOD}+- / ${MOD}+0`, "Zoom in, out, or back to normal"],
      ["Esc", "Close what's open"],
    ],
  },
  {
    group: "Window",
    keys: [
      [`${MOD}+W`, "Close the window (Moosle keeps running in the tray if Settings says so)"],
      [`${MOD}+Q`, "Quit Moosle"],
      [`F1 or ${MOD}+/`, "Show these shortcuts"],
    ],
  },
];

// Whether the key press is typing into a field, where arrows and letters belong to the field.
function typing(event: KeyboardEvent): boolean {
  const target = event.target;
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName);
}

// Handles a key press anywhere in the signed-in window; true if it was a shortcut.
export function shortcut(event: KeyboardEvent, store: Store, actions: Actions): boolean {
  const mod = event.ctrlKey || event.metaKey;
  const key = event.key.toLowerCase();
  if (event.key === "F1" || (mod && key === "/")) actions.toggleShortcuts();
  else if (event.key === "F5" || (mod && !event.shiftKey && key === "r")) void actions.refresh();
  else if (mod && key === ",") actions.showPage("settings");
  else if (mod && key === "k" && store.dashboard?.features.courseContents) actions.showPage("search");
  else if (mod && event.shiftKey && key === "n" && store.page === "course") actions.notes.toggle();
  else if (mod && !event.shiftKey && key === "n") actions.dashboard.addTask();
  else if (mod && key === "1") actions.showPage("dashboard");
  else if (mod && /^[2-9]$/.test(key)) openCourse(Number(key) - 2, store, actions);
  else if (mod && key === "w") void actions.closeWindow();
  else if (mod && key === "q") void actions.quit();
  else if (backOrForward(event) !== 0 && !typing(event)) void actions.go(backOrForward(event));
  else if (event.key === "Escape" && !store.viewing) return actions.dismiss();
  else return false;
  event.preventDefault();
  return true;
}

// -1 for back, 1 for forward, or 0: Alt+arrows, or ⌘+[ and ⌘+] on macOS.
function backOrForward(event: KeyboardEvent): number {
  const alt = event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey;
  if (alt && event.key === "ArrowLeft") return -1;
  if (alt && event.key === "ArrowRight") return 1;
  if (MAC && event.metaKey && event.key === "[") return -1;
  if (MAC && event.metaKey && event.key === "]") return 1;
  return 0;
}

function openCourse(index: number, store: Store, actions: Actions): void {
  if (!store.dashboard?.features.courseContents) return;
  const course = store.dashboard.courses.at(index);
  if (course) void actions.courses.open(course.id);
}
