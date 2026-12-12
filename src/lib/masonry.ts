// Packs a grid's children into its columns like bricks, so each one sits just
// below the one above it instead of below the tallest one in its row. The grid
// needs 1px rows and no row gap; each child spans as many rows as it is tall,
// plus the column gap, and is measured again whenever its size changes.
export function masonry(grid: HTMLElement): { destroy: () => void } {
  const view = grid.ownerDocument.defaultView;
  if (!view) return { destroy: () => undefined };
  const place = (item: HTMLElement) => {
    const gap = parseFloat(view.getComputedStyle(grid).columnGap) || 0;
    item.style.gridRowEnd = `span ${String(Math.ceil(item.getBoundingClientRect().height + gap))}`;
  };
  const sizes = new view.ResizeObserver((entries) => {
    for (const entry of entries) place(entry.target as HTMLElement);
  });
  // Widgets come and go as they are added, hidden and moved.
  const watch = () => {
    sizes.disconnect();
    for (const child of Array.from(grid.children)) sizes.observe(child);
  };
  const children = new view.MutationObserver(watch);
  children.observe(grid, { childList: true });
  watch();
  return {
    destroy: () => {
      sizes.disconnect();
      children.disconnect();
    },
  };
}
