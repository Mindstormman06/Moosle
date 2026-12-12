import type { Widget, WidgetSlot } from "../bindings";

// The most columns the dashboard can be split into, as `DASHBOARD_COLUMNS` in moosle-core.
export const MAX_COLUMNS = 5;

// Numbers the columns in use from 0, so none is left empty.
export function compact(layout: WidgetSlot[]): WidgetSlot[] {
  const used = [...new Set(layout.map((s) => s.column))].sort((a, b) => a - b);
  return layout.map((s) => ({ ...s, column: used.indexOf(s.column) }));
}

// The layout's widgets by column, left to right, each listed top to bottom.
export function columnsOf(layout: WidgetSlot[]): WidgetSlot[][] {
  const count = layout.reduce((most, s) => Math.max(most, s.column + 1), 0);
  const columns: WidgetSlot[][] = Array.from({ length: count }, () => []);
  for (const slot of layout) columns.at(slot.column)?.push(slot);
  return columns;
}

// Moves `widget` into `column`, just before or after `anchor`, or to the
// bottom of the column when there is no anchor. A column it leaves empty stays
// until the layout is compacted, so columns don't shift under the pointer.
export function moveTo(
  layout: WidgetSlot[],
  widget: Widget,
  column: number,
  anchor: { widget: Widget; after: boolean } | null = null,
): WidgetSlot[] {
  const slot = layout.find((s) => s.widget === widget);
  if (!slot || column < 0 || column >= MAX_COLUMNS) return layout;
  const rest = layout.filter((s) => s.widget !== widget);
  const near = anchor ? rest.findIndex((s) => s.widget === anchor.widget) : -1;
  let at = rest.length;
  if (anchor && near >= 0) at = near + (anchor.after ? 1 : 0);
  else {
    const below = rest.map((s) => s.column).lastIndexOf(column);
    if (below >= 0) at = below + 1;
  }
  rest.splice(at, 0, { ...slot, column });
  return rest;
}

// Moves a widget `by` places up (negative) or down its column.
export function step(layout: WidgetSlot[], widget: Widget, by: number): WidgetSlot[] {
  const slot = layout.find((s) => s.widget === widget);
  if (!slot) return layout;
  const column = layout.filter((s) => s.column === slot.column);
  const next = column.at(column.indexOf(slot) + by);
  if (!next || column.indexOf(slot) + by < 0) return layout;
  return moveTo(layout, widget, slot.column, { widget: next.widget, after: by > 0 });
}

// Moves a widget to the bottom of the column `by` columns to the right (or left when negative).
export function shift(layout: WidgetSlot[], widget: Widget, by: number): WidgetSlot[] {
  const slot = layout.find((s) => s.widget === widget);
  return slot ? moveTo(layout, widget, slot.column + by) : layout;
}
