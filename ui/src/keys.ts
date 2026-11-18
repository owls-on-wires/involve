// Where a key goes (rung N.6: the audit's B-2, U-4 and U-5), pure logic;
// main.ts's one keydown handler asks this and acts.
//
// The timeline's keys (Space plays and pauses, the arrows step a frame,
// Shift ten, Home and End go to the ends) were taken from anywhere but a
// text field, a menu or the file tree, and the default action cancelled.
// So on a focused slider the arrows stepped the frame and the slider did
// not move; on a checkbox or a button Space started playback instead of
// ticking the box or pressing the button (N.6's audit, 1.1.0, B-2).
// With the keyboard alone a body could not be hidden, nor an opacity, the
// cable width or the section's turn changed.
//
// Now a focused control keeps the keys it uses itself, and only those: a
// button or a checkbox Space and Enter, a slider its arrows, Home, End and
// the page keys, a menu or a text field every key, the file tree its own
// (filetree.ts stops them there).  Any other key on a control (an arrow on
// a button) still reaches the timeline, as it does with the focus on the
// page itself or on the timeline's track.
//
// The 3-D view takes the focus too (U-4: the camera could not be moved
// from the keyboard at all): on it the arrows orbit the camera, Shift and
// an arrow pans, + and - zoom; Space still plays, Home and End still go
// to the ends.  Shift and + or - are not special: + is often Shift and =.

/** What has the focus, as far as a key's route depends on it: the
 *  element's tag (any case), an input's `type`, whether it is inside the
 *  file tree (whose rows handle their own keys) or editable. */
export interface KeyTarget {
  tag: string;
  type?: string;
  inTree?: boolean;
  editable?: boolean;
}

/** Who takes a key: the focused control (the app does nothing), the
 *  timeline, or the camera (the 3-D view's canvas has the focus). */
export type KeyOwner = "control" | "timeline" | "camera";

const TEXT_INPUTS = new Set(["text", "number", "search", "email", "password", "tel", "url"]);
const SLIDER_KEYS = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"]);
const PRESS_KEYS = new Set([" ", "Enter"]);
const CAMERA_KEYS = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "+", "=", "-", "_", "PageUp", "PageDown"]);

export function keyOwner(t: KeyTarget, key: string): KeyOwner {
  if (t.inTree || t.editable) return "control";
  const tag = t.tag.toUpperCase();
  const type = (t.type ?? "").toLowerCase();
  switch (tag) {
    case "CANVAS":
      return CAMERA_KEYS.has(key) ? "camera" : "timeline";
    case "SELECT":
    case "TEXTAREA":
      return "control";
    case "INPUT":
      if (TEXT_INPUTS.has(type)) return "control";
      if (type === "range") return SLIDER_KEYS.has(key) ? "control" : "timeline";
      // a checkbox, a radio, a button input: Space and Enter are theirs
      return PRESS_KEYS.has(key) ? "control" : "timeline";
    case "BUTTON":
    case "A":
    case "SUMMARY":
      return PRESS_KEYS.has(key) ? "control" : "timeline";
    default:
      return "timeline";
  }
}

/** Shift and an arrow steps this many frames. */
export const BIG_STEP = 10;

/** What a key does to the timeline: a step of some frames (Home and End
 *  an infinite one, clamped to the run's ends), play or pause, the loop
 *  on or off (L), the frame shown pinned or let go (P), the chosen event
 *  framed in the view (F, the events' line's control: rung M.5), or
 *  nothing. */
export type TimelineAction = { kind: "step"; frames: number } | { kind: "toggle" } | { kind: "loop" } | { kind: "pin" } | { kind: "frameEvent" };

export function timelineKey(key: string, shift: boolean, slider?: { page: number }): TimelineAction | null {
  const big = shift ? BIG_STEP : 1;
  if (slider) {
    // the track itself focused (the closing walk-through, round 2, item 3:
    // it took no focus, so a keyboard could seek only frame by frame): a
    // slider's keys as ARIA's slider pattern gives them, up and right
    // forward, the page keys a page at a time
    switch (key) {
      case "ArrowUp":
        return { kind: "step", frames: big };
      case "ArrowDown":
        return { kind: "step", frames: -big };
      case "PageUp":
        return { kind: "step", frames: slider.page };
      case "PageDown":
        return { kind: "step", frames: -slider.page };
    }
  }
  switch (key) {
    case "ArrowLeft":
      return { kind: "step", frames: -big };
    case "ArrowRight":
      return { kind: "step", frames: big };
    case "Home":
      return { kind: "step", frames: -Infinity };
    case "End":
      return { kind: "step", frames: Infinity };
    case " ":
      return { kind: "toggle" };
    // the player's two toggles of rung M.3, as their titles name them
    case "l":
    case "L":
      return { kind: "loop" };
    case "p":
    case "P":
      return { kind: "pin" };
    // the "Frame" control on the events' line, as its title names it
    case "f":
    case "F":
      return { kind: "frameEvent" };
    default:
      return null;
  }
}

/** The page keys' step on the focused track: a tenth of the run, never
 *  under BIG_STEP.  A run of 1,761 frames goes 176 a press, so any place
 *  in it is at most five presses and a few arrows away (with Shift and an
 *  arrow alone it was up to 176 presses). */
export function pageStep(frames: number): number {
  return Math.max(BIG_STEP, Math.round(Math.max(frames - 1, 0) / 10));
}

/** Where Tab goes inside a dialog that keeps the focus (the settings: the
 *  closing walk-through, round 2, item 4, where Tab past the last control
 *  went on to the Bodies panel hidden under it): from the last control
 *  forward to the first, from the first back to the last; anywhere else
 *  null, the browser's own order.  `at` is the focused control's index
 *  among the dialog's `count` (-1 when the focus is not on one of them,
 *  which goes to the first, or with Shift the last). */
export function wrapFocus(at: number, count: number, shift: boolean): number | null {
  if (count <= 0) return null;
  if (at < 0) return shift ? count - 1 : 0;
  if (!shift && at === count - 1) return 0;
  if (shift && at === 0) return count - 1;
  return null;
}

/** A camera move from a key on the 3-D view: an orbit (radians about the
 *  target, across and up), a pan (fractions of the distance to the
 *  target), or a zoom (the distance multiplied by `factor`). */
export type CameraMove =
  | { kind: "orbit"; across: number; up: number }
  | { kind: "pan"; right: number; up: number }
  | { kind: "zoom"; factor: number };

/** One key press's orbit step (rad): 5 degrees, 72 presses a turn. */
export const ORBIT_STEP = Math.PI / 36;
/** One key press's pan: a twentieth of the distance to the target. */
export const PAN_STEP = 0.05;
/** One key press's zoom: the distance times this (in) or over it (out).
 *  A tenth a press (rung M.2; walk 6: at 0.8 "four presses go from the
 *  whole winch to the carriage filling the window", 0.8^4 = 0.41 of the
 *  distance); ten presses still close in to about a third. */
export const ZOOM_STEP = 0.9;

export function cameraKey(key: string, shift: boolean): CameraMove | null {
  const dir: Record<string, [number, number]> = {
    ArrowLeft: [-1, 0],
    ArrowRight: [1, 0],
    ArrowUp: [0, 1],
    ArrowDown: [0, -1],
  };
  const d = dir[key];
  if (d) {
    return shift ? { kind: "pan", right: d[0] * PAN_STEP, up: d[1] * PAN_STEP } : { kind: "orbit", across: d[0] * ORBIT_STEP, up: d[1] * ORBIT_STEP };
  }
  if (key === "+" || key === "=" || key === "PageUp") return { kind: "zoom", factor: ZOOM_STEP };
  if (key === "-" || key === "_" || key === "PageDown") return { kind: "zoom", factor: 1 / ZOOM_STEP };
  return null;
}

/** What Escape does (rung M.2; rounds 1 and 3: Escape did not clear a
 *  body's read-out), the innermost thing first: inside the side column it
 *  closes the column (M.1's, the focus given back to its icon); elsewhere
 *  a measure under way loses its points, then the ruler is put away, then
 *  the chosen body is let go, then the column closes.  Null: nothing to
 *  do (the key is the page's). */
export type EscapeAction = "rulerPoints" | "rulerOff" | "selection" | "column" | null;

export function escapeAction(s: { inColumn: boolean; columnOpen: boolean; rulerOn: boolean; rulerPoints: number; selected: boolean }): EscapeAction {
  if (s.inColumn && s.columnOpen) return "column";
  if (s.rulerOn && s.rulerPoints > 0) return "rulerPoints";
  if (s.rulerOn) return "rulerOff";
  if (s.selected) return "selection";
  return s.columnOpen ? "column" : null;
}

// ---- the mouse's and the touch screen's bindings (rung B.3) -------------------
//
// Two schemes, chosen in Settings: Involve's, the bindings 1.4.1 had
// (three's OrbitControls' defaults: a drag orbits, a right-drag pans, a
// middle-drag dollies), and Fusion 360's (its default "Pan, Zoom, Orbit
// shortcuts": a middle-drag pans, Shift and a middle-drag orbits, the left
// button never moves the camera; a click still chooses a body).  The
// wheel zooms toward the pointer in both; a touch screen is the same in
// both (Fusion has no touch binding to copy).  A double-click (or a double
// tap) fixes the point the view turns about: on a body or a cord, at the
// point under the pointer on what is drawn in front there (pick.ts's
// pickWinner, as the hover and a click read it; attempt 2's defect 1: a
// cord over a body gave the body behind); on empty space, at the model's
// centre.
//
// OrbitControls swaps an orbit and a pan while Shift, Ctrl or Meta (Cmd)
// is held (its onMouseDown); a dolly ignores them.  That swap is a binding
// like any other (attempt 1's verifier, defect 2: Shift and a right-drag
// orbited and no row said so), so every scheme has a row for each button
// with and without a modifier held (`mod`), and keys.test.ts holds the
// table to `dragAction` both ways: every row does what it says, and every
// (button, modifier) pair is exactly one row.
//
// The middle-drag's dolly moves the camera along its line of sight toward
// the point the view looks at (OrbitControls' target), not toward a pivot
// fixed elsewhere (defect 3: "toward the orbit's centre" was false once a
// pivot was fixed).  Its words say so; dollying toward the pivot instead
// would have changed 1.4.1's binding in the scheme that keeps them.
//
// This table is the one place the bindings are written: the controls are
// set from it (`mouseButtons`), the Settings panel and README say it in
// its words (`bindingsText`; readme.test.ts holds README to them).

export type MouseScheme = "involve" | "fusion";

/** What an input does to the camera. */
export type CameraAction = "orbit" | "pan" | "zoom" | "zoomCursor" | "pivot" | "pivotCentre" | "none";

/** The modifier keys OrbitControls reads, in the table's words. */
export const MODIFIERS = "Shift, Ctrl or Cmd";

/** One binding: the input (`button` 0 left, 1 middle, 2 right; `mod`
 *  whether Shift, Ctrl or Cmd is held: "none", "held", or "either" for a
 *  row that holds both ways; `kind` a drag, the wheel, a double-click, a
 *  touch gesture), what it does, and its words. */
export interface Binding {
  kind: "drag" | "wheel" | "double" | "touch";
  button?: 0 | 1 | 2;
  mod?: "none" | "held" | "either";
  /** For a double-click: on the model or on empty space; for a touch:
   *  the gesture. */
  on?: "model" | "empty" | "one" | "two" | "doubleTap";
  action: CameraAction;
  words: string;
}

const COMMON: Binding[] = [
  { kind: "wheel", action: "zoomCursor", words: "the wheel zooms toward the pointer" },
  { kind: "double", on: "model", action: "pivot", words: "a double-click on a body or a cord fixes the point the view turns about there" },
  { kind: "double", on: "empty", action: "pivotCentre", words: "a double-click on empty space, or Reset view, returns it to the model's centre" },
];

/** The touch screen's, in either scheme. */
export const TOUCH_BINDINGS: readonly Binding[] = [
  { kind: "touch", on: "one", action: "orbit", words: "one finger orbits" },
  { kind: "touch", on: "two", action: "zoomCursor", words: "two fingers pinch to zoom and move together to pan" },
  { kind: "touch", on: "doubleTap", action: "pivot", words: "a double tap fixes the point the view turns about, as a double-click does" },
];

export const CAMERA_SCHEMES: Readonly<Record<MouseScheme, { label: string; bindings: readonly Binding[] }>> = {
  involve: {
    label: "Involve",
    bindings: [
      { kind: "drag", button: 0, mod: "none", action: "orbit", words: "a drag orbits" },
      { kind: "drag", button: 0, mod: "held", action: "pan", words: `with ${MODIFIERS} held a drag pans` },
      { kind: "drag", button: 2, mod: "none", action: "pan", words: "a right-drag pans" },
      { kind: "drag", button: 2, mod: "held", action: "orbit", words: `with ${MODIFIERS} held a right-drag orbits` },
      { kind: "drag", button: 1, mod: "either", action: "zoom", words: "a middle-drag zooms straight ahead, toward the point the view looks at (not the pivot), whatever key is held" },
      ...COMMON,
    ],
  },
  fusion: {
    label: "Fusion 360",
    bindings: [
      { kind: "drag", button: 1, mod: "none", action: "pan", words: "a middle-drag pans" },
      { kind: "drag", button: 1, mod: "held", action: "orbit", words: `Shift and a middle-drag orbits (so does Ctrl or Cmd and a middle-drag)` },
      { kind: "drag", button: 0, mod: "either", action: "none", words: `a left-drag does not move the view, with or without ${MODIFIERS} (a click chooses a body)` },
      { kind: "drag", button: 2, mod: "either", action: "none", words: "nor does a right-drag" },
      ...COMMON,
    ],
  },
};

/** The scheme's bindings in a sentence (the Settings panel's words and
 *  README's, which readme.test.ts holds to these). */
export function bindingsText(scheme: MouseScheme): string {
  const s = CAMERA_SCHEMES[scheme];
  return `${s.label}: ${s.bindings.map((b) => b.words).join("; ")}.`;
}

/** The touch screen's bindings in a sentence. */
export function touchText(): string {
  return `On a touch screen, in either: ${TOUCH_BINDINGS.map((b) => b.words).join("; ")}.`;
}

/** The buttons as OrbitControls takes them (its `mouseButtons`): the
 *  scheme's drag with no modifier for each button.  The rows with one
 *  held are OrbitControls' own swap, which `dragAction` states. */
export function mouseButtons(scheme: MouseScheme): { LEFT: CameraAction; MIDDLE: CameraAction; RIGHT: CameraAction } {
  const at = (button: 0 | 1 | 2): CameraAction =>
    CAMERA_SCHEMES[scheme].bindings.find((b) => b.kind === "drag" && b.button === button && b.mod !== "held")?.action ?? "none";
  return { LEFT: at(0), MIDDLE: at(1), RIGHT: at(2) };
}

/** What a drag with `button` does under OrbitControls set from
 *  `mouseButtons(scheme)`, with Shift, Ctrl or Cmd held or not
 *  (OrbitControls' onMouseDown: an orbit becomes a pan and a pan an orbit;
 *  a dolly stays one). */
export function dragAction(scheme: MouseScheme, button: 0 | 1 | 2, held: boolean): CameraAction {
  const base = mouseButtons(scheme)[(["LEFT", "MIDDLE", "RIGHT"] as const)[button]];
  if (!held) return base;
  return base === "orbit" ? "pan" : base === "pan" ? "orbit" : base;
}

/** A press that moves no further than this (CSS px) is a click or a tap,
 *  not a drag (main.ts's, before rung B.3). */
export const TAP_PIXELS = 10;

/** Two presses that are one double-click (or double tap): the second
 *  within DOUBLE_MS of the first and DOUBLE_PX of where it was.  500 ms
 *  is Windows' default double-click time and the longest the common
 *  systems default to; the distance is a click's own. */
export const DOUBLE_MS = 500;
export const DOUBLE_PX = TAP_PIXELS;

export function isDouble(prev: { x: number; y: number; t: number } | null, cur: { x: number; y: number; t: number }): boolean {
  if (!prev) return false;
  const dt = cur.t - prev.t;
  return dt >= 0 && dt <= DOUBLE_MS && Math.hypot(cur.x - prev.x, cur.y - prev.y) <= DOUBLE_PX;
}

/** The double-click (or double tap) on the view, as main.ts feeds it:
 *  `click` at each click or tap, true on the second of a double one;
 *  `cancel` at anything between that is not a click (a drag, a press of
 *  another button), so the next click is a first one.  Attempt 1's
 *  verifier, note 7: a click, an orbit, then a click back at the first
 *  place within DOUBLE_MS was taken for a double-click and fixed a pivot. */
export class DoubleClick {
  private last: { x: number; y: number; t: number } | null = null;

  click(x: number, y: number, t: number): boolean {
    const cur = { x, y, t };
    if (isDouble(this.last, cur)) {
      this.last = null;
      return true;
    }
    this.last = cur;
    return false;
  }

  cancel(): void {
    this.last = null;
  }
}
