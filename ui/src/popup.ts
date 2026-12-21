// The selection popup (rung L.3, 1.8.0's item 3).  The owner's words
// (2026-11-25): "When the user selects something, a small popup appears to
// the upper right of the cursor that lets the user adjust the transparency
// and show or hide the selected part easily, with a hide button; if the
// user clicks off an object, on the background, it is unselected, and when
// they select an object again the popup shows again."
//
// Until 1.8.0 opacity and show or hide lived only on the element's row in
// the side column: a person who had just clicked a part in the view had to
// find its row to fade or hide it.  The popup carries the row's own
// controls beside the part, bound to the same state (main.ts), so the row,
// the popup and the view memory agree.
//
// Pure: where the popup goes (placePopup), what it shows for each kind
// (popupContent), when it comes and goes (popupAfter) and when Tab moves
// into it (tabIntoPopup).  main.ts only wires them, from choose().
//
// Placement borrows Floating UI's order (offset, flip, shift): the box at a
// gap from its anchor on the preferred side, flipped to the other side
// when it would leave the view's free box, then slid inside it; and, as
// layout.ts placeTip has since rung N.7, kept clear of the info panel when
// another side allows.

import type { Box } from "./layout";
import type { Selection, SelectionKind } from "./selection";

/** The gap between the anchor (the pointer, the tap, the box's corner) and
 *  the popup's nearest edges, CSS px.  Under the tooltip's 14 (main.ts
 *  placeTip's), so the popup sits closer to the part than the tip does. */
export const POPUP_GAP_PX = 10;

/** The opacity slider's step, the row's and the popup's alike (the row's
 *  since rung F.5's column; one value for both so the two agree). */
export const OPACITY_STEP = 0.05;

/** The kinds that get the popup: bodies at rung L.3; a cable and a spring
 *  at rung L.4 (the batch's item 4, the peer rule: each with its row's
 *  controls, show or hide and Hide, no opacity; popupContent says what
 *  each shows); a coupling at rung U.7 (1.12.0), the spring's peer, and
 *  a pin or slot at rung W.7 (1.13.0), its peer too.  At
 *  L.3 a cord or a spring chosen had no popup.  A joint spring at rung X.7
 *  (1.14.0), the spring's peer; a contact at rung Y.8 (1.15.0), its peer
 *  too; a law at rung Z.7 (1.16.0), the contact's peer; a force law at rung
 *  AD.7 (1.20.0), the spring's; a stop at rung AH.1 (1.23.0), the
 *  contact's; a load at rung AN.11 (2.0.0), the stop's. */
export const POPUP_KINDS: readonly SelectionKind[] = ["body", "cable", "spring", "coupling", "pin", "joint_spring", "contact", "law", "force_law", "stop", "load"];

/** How the popup was asked for: by a mouse (a pen), or by a touch, which
 *  places it above the tap so the finger does not cover it (ruling 4 (b)
 *  on rung L.3: centred above the tap point and clamped). */
export type PopupPointer = "mouse" | "touch";

/** What the popup is placed beside, followed each drawn frame (ruling 6
 *  (a)): a point on the part, kept in the body's own frame so it moves
 *  with the part (a click in the view: where the ray met it); or the
 *  top-right corner on screen of the part's selection box (chosen from
 *  its row, the hook, or a click that met no part of it, as a turn wound
 *  on a drum chooses the drum). */
export type PopupAnchor = { kind: "point"; local: [number, number, number] } | { kind: "box" } | { kind: "along"; f: number };
// Rung L.4: a cable's or a spring's anchor.  A click on it: "along", the
// fraction of the way along its drawn points (by index, 0 at its first, 1
// at its last; nearestOnLine) of its point nearest the click, so the popup
// follows the cord as it moves and is laid again with more or fewer points
// (wound on a drum), where a body's point is kept in its own frame.  From
// its row or an event's Frame: "box", for a line the point of the sleeve
// (the line drawn) nearest its box's anchor, the top-right corner of its
// screen box (lineCorner), as a body's is its box's corner.

/** The popup as open: for which element, beside what, asked how. */
export interface PopupState {
  sel: Selection;
  anchor: PopupAnchor;
  pointer: PopupPointer;
}

/** A point on the page (CSS px, the client's). */
export interface Pt {
  x: number;
  y: number;
}

const inside = (b: Box, left: number, top: number, w: number, h: number): boolean => left >= b.x && top >= b.y && left + w <= b.x + b.w && top + h <= b.y + b.h;

const overlaps = (a: Box | null, left: number, top: number, w: number, h: number): boolean => !!a && left < a.x + a.w && left + w > a.x && top < a.y + a.h && top + h > a.y;

// slid to `lo`, then back to `hi`: where the bound is narrower than the
// popup its far edge is kept (the window's right, the view's bottom), so
// it never runs off the page
const clamp = (v: number, lo: number, hi: number): number => Math.min(Math.max(v, lo), hi);

/** The part of the view a person sees: the view's box less the open side
 *  column, which lies over the view's left (wide) or all of it but a strip
 *  (narrow; rung M.1).  A part under the column is not seen, so its popup
 *  is hidden; and the popup is kept off the column where the rest of the
 *  view can hold it.  `column` null: closed. */
export function seenBox(view: Box, column: Box | null): Box {
  if (!column) return view;
  const right = Math.min(view.x + view.w, Math.max(view.x, column.x + column.w));
  return { x: right, y: view.y, w: view.x + view.w - right, h: view.h };
}

/** Two boxes' common part (empty: zero wide or tall, at `a`'s corner). */
export function within(a: Box, b: Box): Box {
  const x = Math.max(a.x, b.x);
  const y = Math.max(a.y, b.y);
  const r = Math.min(a.x + a.w, b.x + b.w);
  const t = Math.min(a.y + a.h, b.y + b.h);
  return { x, y, w: Math.max(0, r - x), h: Math.max(0, t - y) };
}

/** Where the popup of size `w` x `h` goes for an anchor at `at` (client
 *  px): its top-left corner, or null while the anchor is off the view's
 *  box `view` (it is hidden then: ruling 6 (a)).
 *
 *  By mouse, wholly up and to the right of the anchor: its left edge
 *  `gap` right of it, its bottom edge `gap` above it (the top-left corner
 *  up and right of the pointer, as the batch has it, and the hover
 *  tooltip, `gap` down and right of the pointer, clear of it).  Flipped to
 *  the left where its right edge would leave `free`, below where its top
 *  would.  By touch, centred above the tap, below it where there is no
 *  room above.
 *
 *  `view` is the part of the view seen (seenBox: less the open column),
 *  `free` the part of it no panel covers (main.ts freeRect, in client px);
 *  where the popup does not fit in `free`, `view` is the bound.  The sides are tried in order: one that fits untouched and is
 *  clear of `avoid` (the info panel); one that fits once slid along the
 *  horizontal (the anchor's vertical side kept, so the box never covers
 *  the anchor) and is clear (above the info panel too, for an anchor
 *  under its top); then the same two allowing the overlap; and
 *  failing all, the first side clamped into the bound. */
export function placePopup(at: Pt, w: number, h: number, view: Box, free: Box, avoid: Box | null, pointer: PopupPointer, gap = POPUP_GAP_PX): { left: number; top: number } | null {
  if (!(at.x >= view.x && at.x <= view.x + view.w && at.y >= view.y && at.y <= view.y + view.h)) return null;
  const bound = free.w >= w && free.h >= h ? free : view;
  const above = at.y - gap - h;
  const below = at.y + gap;
  const sides: [number, number][] =
    pointer === "touch"
      ? [
          [at.x - w / 2, above],
          [at.x - w / 2, below],
        ]
      : [
          [at.x + gap, above],
          [at.x - gap - w, above],
          [at.x + gap, below],
          [at.x - gap - w, below],
        ];
  // an anchor under the info panel's top (a box's corner projected there):
  // the first side again, above the panel (placeTip's last resort, N.7)
  if (avoid && at.y >= avoid.y) sides.push([sides[0]![0], avoid.y - gap - h]);
  const slid = (left: number): number => clamp(left, bound.x, bound.x + bound.w - w);
  const fitsUpright = (top: number): boolean => top >= bound.y && top + h <= bound.y + bound.h;
  const tiers: ((s: [number, number]) => [number, number] | null)[] = [
    ([l, t]) => (inside(bound, l, t, w, h) && !overlaps(avoid, l, t, w, h) ? [l, t] : null),
    ([l, t]) => (fitsUpright(t) && !overlaps(avoid, slid(l), t, w, h) ? [slid(l), t] : null),
    ([l, t]) => (inside(bound, l, t, w, h) ? [l, t] : null),
    ([l, t]) => (fitsUpright(t) ? [slid(l), t] : null),
  ];
  for (const tier of tiers) {
    for (const s of sides) {
      const p = tier(s);
      if (p) return { left: p[0], top: p[1] };
    }
  }
  const [l, t] = sides[0]!;
  return { left: slid(l), top: clamp(t, bound.y, bound.y + bound.h - h) };
}

/** What the element is, as the popup reads it: its kind and name, whether
 *  it is shown, and a body's opacity (the row's). */
export interface PopupSubject {
  kind: SelectionKind;
  name: string;
  shown: boolean;
  /** A body's opacity, 0 to 1; ignored for a cable or a spring. */
  opacity: number;
}

/** What the popup shows: its title, the opacity slider (null: none), the
 *  show box and the Hide button, each with the name assistive technology
 *  reads (the row's own words: "<name> opacity", "show <name>"). */
export interface PopupContent {
  title: string;
  /** The slider's value and its words, or null where the kind has none: a
   *  cord has a thickness, not an opacity, and the popup does not invent
   *  one (the batch's item 4). */
  opacity: { value: number; text: string; label: string } | null;
  shown: { checked: boolean; label: string };
  hide: { label: string };
}

/** The popup's content for an element (the rows' controls: a body's
 *  slider and box; a cable's and a spring's box). */
export function popupContent(s: PopupSubject): PopupContent {
  const o = Math.max(0, Math.min(1, s.opacity));
  return {
    title: s.name,
    opacity: s.kind === "body" ? { value: o, text: `${Math.round(o * 100)}%`, label: `${s.name} opacity` } : null,
    shown: { checked: s.shown, label: `show ${s.name}` },
    hide: { label: `Hide ${s.name}` },
  };
}

/** The popup after a choice (main.ts choose): gone with the selection,
 *  whichever way it went (a click on the background, Escape, the card's x,
 *  a second click, Hide, the row's name pressed again); opened again with
 *  the next selection made by a "chosen" choice, at `anchor` asked `how`;
 *  left as it is by a "kept" choice of the same element (a list come in,
 *  the selection checked again); a "kept" choice of another (the double
 *  click giving the selection before it back) opens it at that element's
 *  box.  None for a kind POPUP_KINDS does not hold. */
export function popupAfter(
  open: PopupState | null, sel: Selection | null, how: "chosen" | "kept", anchor: PopupAnchor = { kind: "box" }, pointer: PopupPointer = "mouse",
): PopupState | null {
  if (!sel || !POPUP_KINDS.includes(sel.kind)) return null;
  const same = open !== null && open.sel.kind === sel.kind && open.sel.index === sel.index;
  if (how === "kept") return same ? open : { sel, anchor: { kind: "box" }, pointer: "mouse" };
  return { sel, anchor, pointer };
}

/** Whether a key press moves the focus into the popup: the first Tab (no
 *  Shift, no modifier) after it opened, while the focus is outside it.
 *  Later Tabs go on through the page in its order (the popup is not a
 *  trap: it is a non-modal dialog, WAI-ARIA's). */
export function tabIntoPopup(pending: boolean, key: string, mods: { shift: boolean; other: boolean }, focusInside: boolean): boolean {
  return pending && key === "Tab" && !mods.shift && !mods.other && !focusInside;
}

/** The anchor of a box anchor on screen: the top-right corner of the box's
 *  corners projected (client px), the largest x and the smallest y; null
 *  when none is given (the box not drawn). */
export function boxCorner(corners: readonly Pt[]): Pt | null {
  if (!corners.length) return null;
  let x = -Infinity;
  let y = Infinity;
  for (const c of corners) {
    x = Math.max(x, c.x);
    y = Math.min(y, c.y);
  }
  return { x, y };
}

/** The point of a line drawn on screen (its points in client px; null: a
 *  point behind the camera, whose segments are not on the view) nearest
 *  `to`, and its fraction along the points (by index: segment k at t is
 *  (k + t) / (n - 1)), or null where no segment is on the view.  A lone
 *  point is its own nearest, at 0 (rung L.4). */
export function nearestOnLine(line: readonly (Pt | null)[], to: Pt): (Pt & { f: number }) | null {
  if (line.length === 1) return line[0] ? { x: line[0].x, y: line[0].y, f: 0 } : null;
  let best: (Pt & { f: number }) | null = null;
  let bestD = Infinity;
  for (let k = 0; k + 1 < line.length; k++) {
    const a = line[k];
    const b = line[k + 1];
    if (!a || !b) continue;
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    const len2 = dx * dx + dy * dy;
    const t = len2 > 0 ? Math.min(1, Math.max(0, ((to.x - a.x) * dx + (to.y - a.y) * dy) / len2)) : 0;
    const x = a.x + t * dx;
    const y = a.y + t * dy;
    const d = (x - to.x) ** 2 + (y - to.y) ** 2;
    if (d < bestD) {
      bestD = d;
      best = { x, y, f: (k + t) / (line.length - 1) };
    }
  }
  return best;
}

/** The point at fraction `f` along a line's points (nearestOnLine's f,
 *  clamped to 0..1), or null where it lies on a segment not on the view or
 *  there is no line (rung L.4: a cord's click anchor, each drawn frame). */
export function alongLine(line: readonly (Pt | null)[], f: number): Pt | null {
  if (!line.length) return null;
  if (line.length === 1) return line[0] ? { x: line[0].x, y: line[0].y } : null;
  const u = Math.min(1, Math.max(0, f)) * (line.length - 1);
  const k = Math.min(line.length - 2, Math.floor(u));
  const t = u - k;
  const a = line[k];
  const b = line[k + 1];
  if (!a || !b) return null;
  return { x: a.x + t * (b.x - a.x), y: a.y + t * (b.y - a.y) };
}

/** Segment a-b clipped to box `b` (Liang-Barsky), or null where none of it
 *  lies in the box. */
export function clipSegment(a: Pt, c: Pt, b: Box): [Pt, Pt] | null {
  const dx = c.x - a.x;
  const dy = c.y - a.y;
  let t0 = 0;
  let t1 = 1;
  for (const [p, q] of [
    [-dx, a.x - b.x],
    [dx, b.x + b.w - a.x],
    [-dy, a.y - b.y],
    [dy, b.y + b.h - a.y],
  ] as const) {
    if (p === 0) {
      if (q < 0) return null;
      continue;
    }
    const r = q / p;
    if (p < 0) t0 = Math.max(t0, r);
    else t1 = Math.min(t1, r);
    if (t0 > t1) return null;
  }
  return [
    { x: a.x + t0 * dx, y: a.y + t0 * dy },
    { x: a.x + t1 * dx, y: a.y + t1 * dy },
  ];
}

/** A line's box anchor (rung L.4, chosen from its row or an event's
 *  Frame): the point of the line nearest the top-right corner of its box
 *  on screen (boxCorner, a body's anchor so chosen), so the popup sits up
 *  and right on the cord itself; null when none of it is on the view.
 *  With `view`, the box and the point are those of the part of the line
 *  inside it: framed close (an event's Frame), a coil or a cord runs far
 *  off the view, and its whole box's corner, thousands of pixels off,
 *  would hide the popup though the part framed is in sight (seen at rung
 *  L.4 on the spring fixture's spring_travel). */
export function lineCorner(line: readonly (Pt | null)[], view: Box | null = null): (Pt & { f: number }) | null {
  if (!view) {
    const corner = boxCorner(line.filter((q): q is Pt => q !== null));
    return corner ? nearestOnLine(line, corner) : null;
  }
  // the pieces in the view, each with the fractions of its ends
  const n = line.length;
  const pieces: { a: Pt; b: Pt; k: number; ta: number; tb: number }[] = [];
  if (n === 1 && line[0] && inside(view, line[0].x, line[0].y, 0, 0)) return { x: line[0].x, y: line[0].y, f: 0 };
  for (let k = 0; k + 1 < n; k++) {
    const a = line[k];
    const b = line[k + 1];
    if (!a || !b) continue;
    const c = clipSegment(a, b, view);
    if (!c) continue;
    const len = Math.hypot(b.x - a.x, b.y - a.y);
    const t = (q: Pt): number => (len > 0 ? Math.hypot(q.x - a.x, q.y - a.y) / len : 0);
    pieces.push({ a: c[0], b: c[1], k, ta: t(c[0]), tb: t(c[1]) });
  }
  const corner = boxCorner(pieces.flatMap((q) => [q.a, q.b]));
  if (!corner) return null;
  let best: (Pt & { f: number }) | null = null;
  let bestD = Infinity;
  for (const q of pieces) {
    const hit = nearestOnLine([q.a, q.b], corner)!;
    const d = (hit.x - corner.x) ** 2 + (hit.y - corner.y) ** 2;
    if (d < bestD) {
      bestD = d;
      best = { x: hit.x, y: hit.y, f: (q.k + q.ta + hit.f * (q.tb - q.ta)) / (n - 1) };
    }
  }
  return best;
}
