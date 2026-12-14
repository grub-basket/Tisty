// The page's text size is a CSS zoom on its root: a measured box comes back already zoomed,
// and a length set in px is zoomed again, so a place read from a box is divided by this first.
export const zoomOf = (page: Document): number =>
  Number.parseFloat(page.documentElement.style.zoom || "1") || 1;
