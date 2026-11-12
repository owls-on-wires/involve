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

/** Whether a tap's tooltip outlives a press (the closing walk-through,
 *  round 2, item 5): on a touch screen a tap shows what hover shows and
 *  the tip stays until the next tap in the 3-D view, which picks again;
 *  a press anywhere else (the timeline, a panel, a button) is the user
 *  turned to something else, and the tip goes.  It stayed, over the
 *  model and beside the read-out, after a tap on the timeline.  A
 *  mouse's tip follows the pointer and is not a tap's. */
export function tapTipStays(tapped: boolean, pressOnView: boolean): boolean {
  return tapped && pressOnView;
}

/** Where the tooltip goes: below and right of the pointer (`x`, `y`) by
 *  `gap`, moved to its other side where it would leave the window (`W` x
 *  `H`), and never past the window's top left.  Seen on a phone (U-6): a
 *  tap near the right edge put the tooltip half off the screen. */
export function placeTip(
  x: number, y: number, w: number, h: number, W: number, H: number, gap = 14, avoid: Box | null = null,
): { left: number; top: number } {
  let left = x + gap;
  let top = y + gap;
  if (left + w > W) left = x - gap - w;
  if (top + h > H) top = y - gap - h;
  // rung N.7: a tip that would lie over `avoid` (the info panel, whose
  // read-out a tap's tip covered at 390 px: N.6's second pass) goes above
  // the pointer instead; and where the pointer is itself under the panel
  // (a tap whose read-out then opened over the place tapped), above the
  // panel, else below it - whichever is in the window first
  const over = (t: number): boolean => !!avoid && left < avoid.x + avoid.w && left + w > avoid.x && t < avoid.y + avoid.h && t + h > avoid.y;
  if (avoid && over(top)) {
    const tries = [y - gap - h, avoid.y - gap - h, avoid.y + avoid.h + gap];
    const ok = tries.find((t) => t >= 0 && t + h <= H && !over(t));
    if (ok !== undefined) top = ok;
  }
  return { left: Math.max(0, Math.min(left, W - w)), top: Math.max(0, Math.min(top, H - h)) };
}

/** A rectangle on the page (CSS px). */
export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Where a corner mark of `size` goes (the axis triad, F-5): in the lower
 *  right of `free` (the part of the view no panel covers) inset by
 *  `inset`; moved up clear of `avoid` (the info panel, which the free
 *  part leaves out) when the two would overlap, as long as it stays in
 *  `free`.  At 360 and 420 px the triad's box lay 20 and 9 px over the
 *  info panel's (N.6's second pass, S-2). */
export function placeCorner(free: Box, size: number, inset: number, avoid: Box | null): { left: number; top: number } {
  const left = free.x + free.w - size - inset;
  let top = free.y + free.h - size - inset;
  if (avoid && left < avoid.x + avoid.w && left + size > avoid.x && top < avoid.y + avoid.h && top + size > avoid.y) {
    const above = avoid.y - size - inset;
    if (above >= free.y) top = above;
  }
  return { left: Math.round(left), top: Math.round(top) };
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

/** The events list's height cap before this round, kept as its floor
 *  (style.css gives it until the page has measured the panel). */
export const EVENT_LIST_MIN_PX = 160;

/** The events list's height cap (the closing walk-through, round 4, item
 *  2).  The list scrolls inside the View panel, and was capped at 160 px
 *  whatever the panel had free: in the shipped faults run, at 1400 x 860,
 *  its sixth event was cut in half (the scroll bar an overlay, unseen)
 *  with about 180 px of the panel's height unused below it.  Now it takes
 *  what the panel can give: its height now (`list`) plus the panel's
 *  height limit (`limit`, its max-height, or its height where top and
 *  bottom fix it) less the height the panel's content needs (`need`).
 *  Where the panel is already full (a short window, the section's rows
 *  open) the list keeps the old floor and the panel scrolls, as before.
 *  The cap does not depend on the list's own height (a taller list adds
 *  as much to `need`), so applying it settles at once. */
export function eventListCap(list: number, limit: number, need: number, floor = EVENT_LIST_MIN_PX): number {
  if (!(Number.isFinite(list) && Number.isFinite(limit) && Number.isFinite(need))) return floor;
  return Math.max(floor, Math.floor(list + limit - need));
}

/** Whether a panel that scrolls has more of itself below what is shown
 *  (the closing walk-through, round 5: the Settings panel was cut mid-row
 *  at its edge, the browser's scroll bar an overlay that shows only while
 *  scrolling, and nothing said that it scrolls).  `top`, `client` and
 *  `height` are the panel's scrollTop, clientHeight and scrollHeight;
 *  within `slack` px of the end counts as at it (a fractional height
 *  rounds). */
export function moreBelow(top: number, client: number, height: number, slack = 2): boolean {
  if (!(Number.isFinite(top) && Number.isFinite(client) && Number.isFinite(height))) return false;
  return height - (top + client) > slack;
}
