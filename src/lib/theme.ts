import type { Settings } from "../bindings";

// Applies the appearance settings to <html>, whose attributes select the palette and density in app.css.
export function applyAppearance(settings: Settings | null, systemDark: boolean): void {
  const root = document.documentElement;
  const theme = settings?.theme ?? "system";
  root.dataset.theme = theme === "system" ? (systemDark ? "dark" : "light") : theme;
  root.dataset.density = settings?.density ?? "comfortable";
  const accent = settings?.accent;
  if (accent) {
    root.style.setProperty("--accent", accent);
    root.style.setProperty("--accent-ink", inkOn(accent));
  } else {
    root.style.removeProperty("--accent");
    root.style.removeProperty("--accent-ink");
  }
}

// Dark text on light colours and white on dark ones, by relative luminance.
function inkOn(hex: string): string {
  const channel = (offset: number) => {
    const c = parseInt(hex.slice(offset, offset + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  const luminance = 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
  return luminance > 0.4 ? "#111418" : "#ffffff";
}
