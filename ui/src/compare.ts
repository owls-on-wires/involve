// Two times side by side (rung M.3, 1.2.0): a frame pinned, its bodies
// drawn as a ghost with the frame shown (viewer.ts), and the read-out and
// the plot giving both values and their difference.  Pure: the words;
// main.ts keeps the pinned frame and reads both frames' values.
//
// The difference is the frame shown minus the pinned one, signed ("+" on
// a rise), in the unit of the values, so "travel: 412.0 mm now, 0.0 mm
// pinned, +412.0 mm" reads as how far the body went from the pinned
// moment to now.  A value not known at either frame (not loaded yet, or
// not in the run's files) makes the difference "-".

import { fmtDrive, fmtNumber, coordinateUnit, isLinear, lawForceWords, type ElementReadout, type Readout, type ReadoutScales } from "./readout";
import { fmtValue, type Quantity } from "./plot";
import type { JointBody } from "./readout";
import { formatNewtons } from "./tension";
import { quiet } from "./units";

/** A difference's words with its sign: "+" before a rise, the "-" a fall
 *  has already, none for 0. */
export function signed(words: string, v: number): string {
  return v > 0 && !words.startsWith("+") ? `+${words}` : words;
}

/** Both values and the difference, worded by `fmt` (null: not known);
 *  each value, and the difference, with the solver's residue read as 0
 *  against `scale` as the read-out's own lines read it (units.ts `quiet`;
 *  undefined: as it is). */
function both(now: number | null, then: number | null, fmt: (v: number) => string, scale?: number): string {
  const q = (v: number): number => (scale === undefined ? v : quiet(v, scale));
  const w = (v: number | null): string => (v === null || !Number.isFinite(v) ? "-" : fmt(q(v)));
  const d = now !== null && then !== null && Number.isFinite(now) && Number.isFinite(then) ? q(q(now) - q(then)) : null;
  return `${w(now)} now, ${w(then)} pinned, difference ${d === null ? "-" : signed(fmt(d), d)}`;
}

/** The read-out's lines for the pinned frame against the frame shown:
 *  a heading naming the pinned frame (`at`: "frame 120, t = 0.3 s"), then
 *  the body's travel or angle, speed, drive and each stop's force, each
 *  with both values and the difference, the residue read as 0 against
 *  `scales` (the read-out's).  Empty for a body with nothing to compare
 *  (no joint, no forces). */
export function compareLines(b: JointBody, now: Readout, pinned: Readout, at: string, scales: ReadoutScales = {}): string[] {
  const lines: string[] = [];
  const unit = coordinateUnit(b.kind);
  const num = (v: number): string => `${fmtNumber(v, b.kind)} ${unit}`;
  if (now.coordinate !== null || pinned.coordinate !== null) lines.push(`${isLinear(b.kind) ? "travel" : "angle"}: ${both(now.coordinate, pinned.coordinate, num, scales.coordinate)}`);
  if (now.speed !== null || pinned.speed !== null) lines.push(`speed: ${both(now.speed, pinned.speed, (v) => `${num(v)}/s`, scales.speed)}`);
  // no drive compared for a body nothing drives at either frame: its own
  // line says "none" (M.6, walk 2's finding 7)
  if ((now.drive !== null || pinned.drive !== null) && (now.driven || pinned.driven)) lines.push(`drive: ${both(now.drive, pinned.drive, (v) => fmtDrive(b.kind, v), scales.drive)}`);
  for (const s of now.stops) {
    const p = pinned.stops.find((x) => x.name === s.name);
    lines.push(`stop ${s.name}: ${both(s.force, p?.force ?? null, formatNewtons, scales.force)}`);
  }
  // rung Y.8 (ruling 2 (a)): each contact on the body as a stop is, its
  // normal force both ways and the difference
  for (const c of now.contacts ?? []) {
    const p = pinned.contacts?.find((x) => x.name === c.name);
    lines.push(`contact ${c.name}: ${both(c.force, p?.force ?? null, formatNewtons, scales.force)}`);
  }
  // rung Z.7: each law on the body as its peer the contact is, its force
  // both ways and the difference in body_b's unit
  for (const l of now.laws ?? []) {
    const p = pinned.laws?.find((x) => x.name === l.name);
    lines.push(`law ${l.name}: ${both(l.force, p?.force ?? null, (v) => lawForceWords({ slideB: l.slideB, on: null }, v), scales.force)}${l.on === null ? "" : ` on ${l.on}`}`);
  }
  return lines.length ? [`pinned ${at}:`, ...lines] : [];
}

/** The read-out's lines for the pinned frame against the frame shown for
 *  a cable or a spring selected (rung F.8): a heading naming the pinned
 *  frame, then each of its values (a cord's tension and length, a spring's
 *  force and length) with both and the difference, as a body's lines are.
 *  Empty when neither frame knows any of them. */
export function elementCompareLines(now: ElementReadout, pinned: ElementReadout, at: string): string[] {
  const lines: string[] = [];
  for (const v of now.values) {
    const p = pinned.values.find((x) => x.label === v.label);
    if (v.value === null && (p?.value ?? null) === null) continue;
    lines.push(`${v.label}: ${both(v.value, p?.value ?? null, v.fmt)}`);
  }
  return lines.length ? [`pinned ${at}:`, ...lines] : [];
}

/** The plot's line under its strip with a frame pinned: the value at the
 *  playhead (or the pointer), the pinned frame's and the difference. */
export function plotCompare(q: Quantity, now: number | null, pinned: number | null, pinnedFrame: number, bodies: JointBody[]): string {
  const d = now !== null && pinned !== null && Number.isFinite(now) && Number.isFinite(pinned) ? now - pinned : null;
  return `pinned frame ${pinnedFrame}: ${fmtValue(q, pinned, bodies)}, difference ${d === null ? "-" : signed(fmtValue(q, d, bodies), d)}`;
}

/** The pin button's words: what pressing it does now. */
export function pinTitle(pinned: number | null, frame: number): string {
  if (pinned === null) return `pin frame ${frame}: its bodies stay drawn as a ghost, and the read-out and the plot give its values beside the frame shown (P)`;
  if (pinned === frame) return `unpin frame ${pinned} (P)`;
  return `frame ${pinned} pinned: press to pin frame ${frame} instead; press again on frame ${pinned} to unpin (P)`;
}

/** The pinned frame after the pin button: pinned when none is or another
 *  is (the frame shown taking its place), let go when it is the frame
 *  shown. */
export function togglePin(pinned: number | null, frame: number): number | null {
  return pinned === frame ? null : frame;
}
