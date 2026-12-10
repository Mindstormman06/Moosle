const HOUR = 3_600_000;
const DAY = 86_400_000;

export function courseColor(id: number): string {
  // Golden-angle steps keep neighbouring course ids visually distinct.
  return `hsl(${String((id * 137.508) % 360)} 60% 55%)`;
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
