// Where a key goes (rung N.6: the audit's B-2, U-4 and U-5), pure logic;
// main.ts's one keydown handler asks this and acts.
//
// The timeline's keys (Space plays and pauses, the arrows step a frame,
// Shift ten, Home and End go to the ends) were taken from anywhere but a
// text field, a menu or the file tree, and the default action cancelled.
// So on a focused slider the arrows stepped the frame and the slider did
// not move; on a checkbox or a button Space started playback instead of
// ticking the box or pressing the button (out/next/audit/REPORT.md, B-2).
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
 *  an infinite one, clamped to the run's ends), play or pause, or
 *  nothing. */
export type TimelineAction = { kind: "step"; frames: number } | { kind: "toggle" };

export function timelineKey(key: string, shift: boolean): TimelineAction | null {
  const big = shift ? BIG_STEP : 1;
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
    default:
      return null;
  }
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
/** One key press's zoom: the distance times this (in) or over it (out). */
export const ZOOM_STEP = 0.8;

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
