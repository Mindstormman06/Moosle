const HOUR = 3_600_000;
const DAY = 86_400_000;

// The colour a course has until the user picks one, as #rrggbb.
export function defaultCourseColor(id: number): string {
  // Golden-angle steps keep neighbouring course ids visually distinct.
  const hue = (id * 137.508) % 360;
  const saturation = 0.6;
  const lightness = 0.55;
  const a = saturation * Math.min(lightness, 1 - lightness);
  const channel = (n: number) => {
    const k = (n + hue / 30) % 12;
    const value = lightness - a * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    return Math.round(value * 255).toString(16).padStart(2, "0");
  };
  return `#${channel(0)}${channel(8)}${channel(4)}`;
}

// The key a course's colour is saved under in the settings; Settings documents the format.
export function courseKey(siteUrl: string, courseId: number): string {
  return `${siteUrl}#${String(courseId)}`;
}

export function formatDue(unixSeconds: number): string {
  return new Date(unixSeconds * 1000).toLocaleString([], {
    weekday: "short",
    month: "short",
    day: "numeric",
    hour: "numeric",
    minute: "2-digit",
  });
}

export function formatTime(unixSeconds: number): string {
  return new Date(unixSeconds * 1000).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
}

export function relative(unixSeconds: number, now: Date): string {
  const diff = unixSeconds * 1000 - now.getTime();
  const rtf = new Intl.RelativeTimeFormat([], { numeric: "auto" });
  if (Math.abs(diff) < HOUR) return rtf.format(Math.round(diff / 60_000), "minute");
  if (Math.abs(diff) < 2 * DAY) return rtf.format(Math.round(diff / HOUR), "hour");
  return rtf.format(Math.round(diff / DAY), "day");
}

export function dueBucket(unixSeconds: number, overdue: boolean, now: Date): string {
  if (overdue) return "Overdue";
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const days = Math.floor((unixSeconds * 1000 - startOfToday) / DAY);
  if (days === 0) return "Today";
  if (days === 1) return "Tomorrow";
  if (days < 7) return "This week";
  if (days < 14) return "Next week";
  return "Later";
}

// Tomorrow at 9:00 in the user's time zone, as a datetime-local input wants it.
export function tomorrowMorning(now = new Date()): string {
  const d = new Date(now);
  d.setDate(d.getDate() + 1);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${String(d.getFullYear())}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T09:00`;
}

export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${String(bytes)} B`;
  const units = ["KB", "MB", "GB"];
  let size = bytes / 1024;
  let unit = 0;
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  return `${size.toFixed(size < 10 ? 1 : 0)} ${units[unit] ?? "GB"}`;
}

// A short label for a file's type, from its name: "PDF", "DOCX" and so on.
export function fileType(name: string): string {
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot + 1).toUpperCase() : "File";
}
