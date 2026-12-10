// Moodle sends names with HTML entities such as "&amp;"; this turns them into plain text.
export function decode(text: string): string {
  return new DOMParser().parseFromString(text, "text/html").documentElement.textContent;
}
