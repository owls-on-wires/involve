// The workbench shell's layout (rung M.1, the work list's items 1 and 1a;
// before it rung N.6a's panels, U-1 and U-14), pure logic; main.ts
// measures the window and sets the page's classes from it.
//
// The shell is VS Code's: a header across the top, an activity bar at the
// far left with one icon per view (Files, Bodies, View, Settings), one side
// column beside it showing the active view, the 3-D view filling the rest,
// and the player (the transport, the track) along the bottom right of the
// column, as VS Code's terminal panel sits right of its side bar.  One view
// is shown at a time; pressing the active view's icon closes the column.
// The column lies over the 3-D view (the owner's item 1: nothing but the
// user's own view controls moves the view), so opening, switching or
// closing a view never resizes the canvas or moves the camera.
//
// Until M.1 the three panels floated over the view, each opening and
// folding alone to an edge strip with its name written down it, and the
// home fit followed them (N.6a, U-2): a panel opened moved the model.  The
// strips, the vertical text and the refit are gone; what N.6a found about
// a narrow window holds - there the column opens over the whole view, and
// nothing scrolls sideways.

/** Under this window width (CSS px) the window is narrow: the column
 *  starts closed and opens over the player as well as the view (beside
 *  the player it would leave the transport a sliver).  The VS Code pane
 *  the audit measured was about 950 px (U-14). */
export const NARROW_LAYOUT_PX = 1000;

/** The activity bar's views, in its order (the test hook's names: the
 *  bodies and cables were the "components" panel, the View the
 *  "controls"). */
export type PanelId = "files" | "bodies" | "controls" | "settings";
export const PANELS: readonly PanelId[] = ["files", "bodies", "controls", "settings"];

export function isNarrow(width: number): boolean {
  return width < NARROW_LAYOUT_PX;
}

/** Which view is shown in the column: at most one is true. */
export type OpenPanels = Record<PanelId, boolean>;

/** No view shown, or `id` alone. */
export function only(id: PanelId | null): OpenPanels {
  return { files: id === "files", bodies: id === "bodies", controls: id === "controls", settings: id === "settings" };
}

/** The view shown, or null when the column is closed. */
export function activeOf(open: OpenPanels): PanelId | null {
  return PANELS.find((id) => open[id]) ?? null;
}

/** The column as a page starts: narrow, closed; wide, the view given
 *  (`startView`'s). */
export function startPanels(narrow: boolean, view: PanelId | null): OpenPanels {
  return only(narrow ? null : view);
}

/** The view a wide page opens with: the one this browser left open (or
 *  none, if it closed the column: "none"), else the files where there is
 *  more than one item to open, else the bodies (a page opened on one item,
 *  `involve view FILE`, has no tree worth showing: filetree.ts). */
export function startView(remembered: string | null, items: number): PanelId | null {
  if (remembered === "none") return null;
  const r = PANELS.find((id) => id === remembered);
  if (r) return r;
  return items > 1 ? "files" : "bodies";
}

/** A view's icon pressed: its view shown alone, or the column closed if it
 *  was the one shown (VS Code's activity bar).  One at a time at every
 *  width (until M.1 a wide window's panels opened and folded each alone). */
export function togglePanel(open: OpenPanels, id: PanelId): OpenPanels {
  return only(open[id] ? null : id);
}

/** The window crossing the narrow width (a resize, a zoom, a pane
 *  dragged).  Going narrow the column closes (open, it would cover the
 *  whole view) and the wide view is kept in `wide`; going wide the view
 *  shown when the window was last wide comes back.  A view opened while
 *  narrow is not remembered.  Called only on a crossing: `current` is the
 *  state on the side being left. */
export function relayout(narrow: boolean, current: OpenPanels, wide: PanelId | null): { panels: OpenPanels; wide: PanelId | null } {
  if (narrow) return { panels: only(null), wide: activeOf(current) };
  return { panels: only(wide), wide };
}

/** The side column's width (CSS px): the one asked for (the sash's, or
 *  the default) held between a floor that keeps a tree row's name and
 *  meta readable and a ceiling that leaves the player its transport
 *  beside it (wide), or the window less the activity bar (narrow, where
 *  the column lies over the player).  `scale` is the text size (1.3 at
 *  "Larger"): the floor and the default grow with it, as the rows do. */
export function columnWidth(want: number | null, windowW: number, barW: number, scale: number, narrow: boolean): number {
  const floor = Math.round(COLUMN_MIN_PX * scale);
  const asked = want !== null && Number.isFinite(want) ? want : COLUMN_DEFAULT_PX * scale;
  const all = Math.max(windowW - barW, 0);
  // narrow, a column that would leave the view a sliver beside it (a
  // phone: 12 px at 360) takes the whole width: the sliver shows nothing
  if (narrow) return Math.round(all - asked < NARROW_SLIVER_PX ? all : Math.max(Math.min(asked, all), Math.min(floor, all)));
  const room = all - Math.round(PLAYER_MIN_PX * scale);
  return Math.round(Math.max(Math.min(asked, room), Math.min(floor, all)));
}

/** Narrow, a strip of view narrower than this beside the column is not
 *  left: the column takes it. */
export const NARROW_SLIVER_PX = 160;

/** The column's default width at the standard text size (VS Code's side
 *  bar opens near this). */
export const COLUMN_DEFAULT_PX = 300;
/** The narrowest the sash makes it. */
export const COLUMN_MIN_PX = 200;
/** What the player keeps beside an open column in a wide window: its
 *  transport, speed, plot menu and clock on one row. */
export const PLAYER_MIN_PX = 560;

/** A key on the activity bar's focused icon (`at` of `n`): the arrows move
 *  between the icons (Up and Left back, Down and Right on, round the
 *  ends), Home and End to the first and last; Enter and Space are the
 *  button's own.  The index to focus, or null for a key it does not take. */
export function activityKey(key: string, at: number, n: number): number | null {
  if (n <= 0) return null;
  if (key === "ArrowDown" || key === "ArrowRight") return (at + 1) % n;
  if (key === "ArrowUp" || key === "ArrowLeft") return (at - 1 + n) % n;
  if (key === "Home") return 0;
  if (key === "End") return n - 1;
  return null;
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
