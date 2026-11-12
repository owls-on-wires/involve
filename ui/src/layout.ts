// The panels' layout (rung N.6a: the audit's U-1 and U-14), pure logic;
// main.ts measures the window and sets the page's classes from it.
//
// Wide, the three panels sit open where they always have: the files at the
// left edge, the bodies and cables beside them, the controls at the right,
// the timeline along the bottom.  In a narrow window (a VS Code editor
// pane, a phone, a browser zoomed to 200 %) they covered each other and
// the clock: at 360 px the controls lay over the bodies list, every
// show/hide box and opacity slider under them, and the timeline's row was
// 697 px wide in a 360 px window, the time and frame scrolled off the side
// (REPORT.md, U-1; at the 950 px VS Code pane the panels covered the top
// half of the view, U-14).
//
// Under NARROW_LAYOUT_PX the panels fold to strips (their button and their
// name, written down the strip) at the window's edges, and open one at a
// time over the view: opening one folds the others.  The timeline wraps
// (the clock on its own line when the buttons fill the row), so nothing
// scrolls sideways and the clock is always on screen.  Wide, each panel
// keeps its own button and opens and folds alone.

/** Under this window width (CSS px) the panels fold to strips and open one
 *  at a time.  The VS Code pane the audit measured was about 950 px; open
 *  side by side the three panels take about 830 px. */
export const NARROW_LAYOUT_PX = 1000;

export type PanelId = "files" | "bodies" | "controls";
export const PANELS: readonly PanelId[] = ["files", "bodies", "controls"];

export function isNarrow(width: number): boolean {
  return width < NARROW_LAYOUT_PX;
}

/** Which panels are open: in a narrow window at most one. */
export type OpenPanels = Record<PanelId, boolean>;

/** The panels as a page starts: wide, each as given (the files panel's
 *  remembered or single-item start: filetree.ts); narrow, all folded. */
export function startPanels(narrow: boolean, filesOpen: boolean): OpenPanels {
  return narrow ? { files: false, bodies: false, controls: false } : { files: filesOpen, bodies: true, controls: true };
}

/** A panel's button pressed: it opens or folds; in a narrow window, opening
 *  one folds the others (one at a time over the view). */
export function togglePanel(open: OpenPanels, id: PanelId, narrow: boolean): OpenPanels {
  const on = !open[id];
  if (!narrow) return { ...open, [id]: on };
  return { files: false, bodies: false, controls: false, [id]: on };
}

/** Where the tooltip goes: below and right of the pointer (`x`, `y`) by
 *  `gap`, moved to its other side where it would leave the window (`W` x
 *  `H`), and never past the window's top left.  Seen on a phone (U-6): a
 *  tap near the right edge put the tooltip half off the screen. */
export function placeTip(x: number, y: number, w: number, h: number, W: number, H: number, gap = 14): { left: number; top: number } {
  let left = x + gap;
  let top = y + gap;
  if (left + w > W) left = x - gap - w;
  if (top + h > H) top = y - gap - h;
  return { left: Math.max(0, Math.min(left, W - w)), top: Math.max(0, Math.min(top, H - h)) };
}

/** The window crossing the width (a resize, a zoom, a pane dragged).
 *  Going narrow, everything folds (a panel left open over the view would
 *  cover it), and the files panel's wide state is kept in `filesWide`;
 *  going wide, the bodies and controls open again and the files panel
 *  is as it was when the window was last wide.  Without the memory a
 *  files panel open at 1400 px came back folded after a trip through
 *  600 px: the fold had overwritten the only record of it.  A panel
 *  opened while narrow is not remembered (as filetree.ts does not
 *  remember a narrow window's strips).  Called only on a crossing:
 *  `current` is the state on the side being left. */
export function relayout(narrow: boolean, current: OpenPanels, filesWide: boolean): { panels: OpenPanels; filesWide: boolean } {
  if (narrow) return { panels: startPanels(true, false), filesWide: current.files };
  return { panels: startPanels(false, filesWide), filesWide };
}
