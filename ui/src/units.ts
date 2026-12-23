// Numbers in words (1.1.0, the settings' units and digits): lengths,
// forces, torques and times as the viewer shows them.  Pure.  The
// standard choices (mm, N with mN under 1 N, s with ms for a run under a
// second, standard digits) give exactly the strings the viewer gave
// before the settings existed, so a test that reads one is unchanged.
//
// The choice in force is one module value (`setUnits`), read by every
// formatter that is not handed one: the read-out, the plot, the legend,
// the section and the tree all format through here, and threading the
// choice through each of their signatures would change every caller for
// one value that changes only from the settings panel.

export interface Units {
  length: "mm" | "m" | "in";
  force: "auto" | "N" | "lbf";
  time: "auto" | "s" | "ms";
  /** Digits more (+) or fewer (-) than the standard. */
  lengthDigits: number;
  forceDigits: number;
  timeDigits: number;
}

export const STANDARD_UNITS: Readonly<Units> = { length: "mm", force: "auto", time: "auto", lengthDigits: 0, forceDigits: 0, timeDigits: 0 };

let current: Units = { ...STANDARD_UNITS };

export function setUnits(u: Units): void {
  current = { ...u };
}

export function units(): Units {
  return current;
}

/** Newtons in a pound-force (exact by definition: 0.45359237 kg x 9.80665). */
export const N_PER_LBF = 4.4482216152605;
/** Metres in an inch (exact). */
export const M_PER_IN = 0.0254;

const clampDigits = (d: number): number => Math.min(Math.max(Math.round(d), 0), 20);
const sig = (d: number): number => Math.min(Math.max(Math.round(d), 1), 21);

// ---- forces -----------------------------------------------------------------

/** A force: three significant figures (and the setting's more or fewer);
 *  "auto" in N with mN under 1 N, so a string pretension of 0.05 N does
 *  not read "0.05". */
export function fmtForce(v: number, u: Units = current): string {
  if (!isFinite(v)) return "-";
  const p = sig(3 + u.forceDigits);
  if (u.force === "lbf") {
    const x = v / N_PER_LBF;
    return x === 0 ? "0 lbf" : `${x.toPrecision(p)} lbf`;
  }
  const a = Math.abs(v);
  if (a === 0) return "0 N";
  if (u.force === "auto" && a < 1) return `${(v * 1000).toPrecision(p)} mN`;
  return `${v.toPrecision(p)} N`;
}

/** A torque (a hinge's drive): N m as forces are N (mN m under 1 N m),
 *  or lbf in where forces are lbf. */
export function fmtTorque(v: number, u: Units = current): string {
  if (!Number.isFinite(v)) return "-";
  const p = sig(3 + u.forceDigits);
  if (u.force === "lbf") {
    const x = v / N_PER_LBF / M_PER_IN;
    return x === 0 ? "0 lbf in" : `${x.toPrecision(p)} lbf in`;
  }
  const a = Math.abs(v);
  if (a === 0) return "0 N m";
  if (u.force === "auto" && a < 1) return `${(v * 1000).toPrecision(p)} mN m`;
  return `${v.toPrecision(p)} N m`;
}

/** The unit forces are shown in, for a label (a plot's menu): "auto"
 *  says N, the unit of the scale. */
export function forceUnitName(u: Units = current): string {
  return u.force === "lbf" ? "lbf" : "N";
}

// ---- lengths ----------------------------------------------------------------

/** A length unit's size in metres. */
export function lengthScale(u: Units = current): number {
  return u.length === "mm" ? 1e-3 : u.length === "in" ? M_PER_IN : 1;
}

/** A length in metres in the unit shown. */
export function toLengthUnit(m: number, u: Units = current): number {
  return m / lengthScale(u);
}

// The decimals a length is given for its size are the millimetre's (1
// over 100 mm, 2 over 1 mm, 3 under): an inch is 25 mm, so one more; a
// metre a thousand, so three more.
const EXTRA_DECIMALS: Record<Units["length"], number> = { mm: 0, in: 1, m: 3 };

/** A length's number in the unit shown (no unit): the section's box and
 *  its words. */
export function fmtLengthNumber(m: number, u: Units = current): string {
  const x = toLengthUnit(m, u);
  const a = Math.abs(x) * (lengthScale(u) / 1e-3); // its size in mm
  const d = (a >= 100 ? 1 : a >= 1 ? 2 : 3) + EXTRA_DECIMALS[u.length] + u.lengthDigits;
  return x.toFixed(clampDigits(d));
}

/** A length with its unit. */
export function fmtLength(m: number, u: Units = current): string {
  return `${fmtLengthNumber(m, u)} ${u.length}`;
}

/** A grid cell's size: whole millimetres over 100 mm, one decimal over 10,
 *  three significant figures under (as the legend always said). */
export function fmtCell(m: number, u: Units = current): string {
  const x = toLengthUnit(m, u);
  const a = Math.abs(x) * (lengthScale(u) / 1e-3);
  const extra = EXTRA_DECIMALS[u.length] + u.lengthDigits;
  if (a >= 100) return x.toFixed(clampDigits(0 + extra));
  if (a >= 10) return x.toFixed(clampDigits(1 + extra));
  return x.toPrecision(sig(3 + u.lengthDigits));
}

/** The least magnitude `fmtNumber` writes as a plain decimal: a
 *  millionth (0.000001234 reads so; a length in metres that small is a
 *  thousandth of a millimetre, and the solver's residue under it is read
 *  as 0 by `quiet` before it gets here). */
export const SMALL_FIXED = 1e-6;

/** A number of the read-out and the plot (a travel, an angle, a speed):
 *  about five significant figures, at least one decimal, so a joint
 *  creeping by hundredths of a mm still reads and a stage at 1300 mm reads
 *  to 0.1.  `digits` is the setting's more or fewer. */
export function fmtNumber(v: number, digits = 0): string {
  if (!Number.isFinite(v)) return "-";
  const a = Math.abs(v);
  if (a === 0) return "0";
  if (a >= 1e6 || a < SMALL_FIXED) return v.toExponential(clampDigits(3 + digits));
  // under a thousandth, as many decimals as give four significant figures
  // (1.2.0; found walking through the app: "-3.785e-4 m/s", a
  // speed in metres read in exponent form where every other number of the
  // read-out is a plain decimal).  Down to SMALL_FIXED; smaller than that
  // a plain decimal is a row of zeros to count, and exponent form stays
  if (a < 1e-3) {
    const lead = -Math.floor(Math.log10(a)); // the first figure's decimal place
    const t = v.toFixed(clampDigits(lead + 3 + digits));
    // a rounding up to the next power of ten (0.00099996 to 0.0010000)
    // keeps four figures, not five
    return Math.abs(Number(t)) >= 10 ** (1 - lead) ? v.toFixed(clampDigits(lead + 2 + digits)) : t;
  }
  const before = Math.floor(Math.log10(a)) + 1; // digits before the point
  const s = v.toFixed(clampDigits(Math.max(1, 5 - before) + digits));
  // a rounding that carries into another digit before the point keeps the
  // figures the same (found walking through the app: 999.996 mm/s
  // read "1000.00 mm/s" beside "1500.0 mm/s"): given the decimals of the
  // number it rounded to
  if (Math.abs(Number(s)) >= 10 ** before) return v.toFixed(clampDigits(Math.max(1, 5 - before - 1) + digits));
  return s;
}

/** An angle in degrees as an event gives it (events.ts): to a thousandth
 *  of a degree, trailing zeros dropped, so a fold's "in 0 deg, out 90 deg"
 *  and an unwrap's "-0.194 deg" read in one manner (found walking
 *  through the app: "in 0 deg, out 90.000 deg" beside each other).
 *  The file gives six significant figures; a thousandth of a degree is
 *  finer than any check on an angle the monitors make.  `digits` is more
 *  or fewer decimals. */
export function fmtAngle(v: number, digits = 0): string {
  if (!Number.isFinite(v)) return "-";
  const s = v.toFixed(clampDigits(3 + digits));
  const t = s.includes(".") ? s.replace(/0+$/, "").replace(/\.$/, "") : s;
  return t === "-0" ? "0" : t;
}

// ---- times ------------------------------------------------------------------

/** Whether times are shown in ms: "auto" for a run shorter than a second
 *  (most of them), else as chosen. */
export function timeInMs(span: number, u: Units = current): boolean {
  return u.time === "ms" || (u.time === "auto" && !(span >= 1));
}

/** The decimals a time is given in its unit: as many as the run's frame
 *  step needs (`step` in s), at most the standard 3 in ms or 4 in s; the
 *  settings' more or fewer on top.
 *
 *  Why.  Every time was given 3 decimals in ms or 4 in s, whatever the
 *  frames: "t = 250.000 ms / 250.000 ms" for a run whose frames are 5 ms
 *  apart, "1300.000 ms" (found walking through the app).  Every frame
 *  time, and every event's (the monitors fire at frames), is a whole
 *  number of steps from the start, so the step's own decimals tell every
 *  frame apart and say no more than the run has: 5 ms -> "250 ms", 0.01 s
 *  -> "0.54 s".  A step that needs more than the standard (1/30000 s)
 *  keeps the standard, as before; a run of one frame or none has no step
 *  (null) and keeps it too. */
export function timeDecimals(span: number, step: number | null, u: Units = current): number {
  const ms = timeInMs(span, u);
  const standard = ms ? 3 : 4;
  let d = standard;
  if (step !== null && step > 0 && Number.isFinite(step)) {
    const x = ms ? step * 1000 : step;
    for (let k = 0; k <= standard; k++) {
      const v = x * 10 ** k;
      if (Math.abs(v - Math.round(v)) <= 1e-6 * Math.max(1, v)) {
        d = k;
        break;
      }
    }
  }
  return clampDigits(d + u.timeDigits);
}

/** A time on the clock, an event, the plot: in ms (`timeInMs`) or s, to
 *  `timeDecimals`; with no step, 3 decimals in ms and 4 in s. */
export function fmtTime(t: number, span: number, u: Units = current, step: number | null = null): string {
  const d = timeDecimals(span, step, u);
  return timeInMs(span, u) ? `${(t * 1000).toFixed(d)} ms` : `${t.toFixed(d)} s`;
}

/** The clock's time (1.2.0; found walking through the app: "t = 0.0000
 *  s / 4.4000 s" on the arm, whose frames are 2.5 ms apart).  The decimals are the frame
 *  step's (`timeDecimals`), so neighbouring frames still read apart, but
 *  the zeros a time ends in say nothing: they are dropped, and the clock
 *  is padded back to its width with spaces as wide as what was dropped (a
 *  figure space for a digit, a punctuation space for the point), so the
 *  words after it do not move as the time plays ("t = 0 s" and
 *  "t = 1.2375 s" take the same room).  `end`: the run's end, which
 *  nothing follows, is not padded. */
export function clockTime(t: number, span: number, u: Units = current, step: number | null = null, end = false): string {
  const s = fmtTime(t, span, u, step);
  const m = /^(-?\d+)(\.\d*?)(0*) (\S+)$/.exec(s);
  if (!m) return s;
  const [, whole, kept, zeros, unit] = m;
  const point = kept === "." ? "." : "";
  const shown = `${whole}${kept === "." ? "" : kept} ${unit}`;
  if (end) return shown;
  // U+2007 FIGURE SPACE is a digit's width in tabular figures, U+2008
  // PUNCTUATION SPACE a point's
  return `${shown}${"\u2007".repeat(zeros!.length)}${point ? "\u2008" : ""}`;
}

/** A time written as the clock writes it, unpadded (`clockTime`'s end):
 *  the plot's line under its strip (1.2.0, found by a first-time user: the clock
 *  read "t = 2.5 s" and the line under it "t = 2.50 s"; "0 s" beside
 *  "t = 0.0000 s"). */
export function playheadTime(t: number, span: number, u: Units = current, step: number | null = null): string {
  return clockTime(t, span, u, step, true);
}

/** A run's frame step (s) when every frame lies on it from t0 (to a part
 *  in a million of a step), else null: the server's `t` if it sent it,
 *  else the frames evenly spaced from t0 to t1. */
export function frameStep(frames: number, t: ArrayLike<number> | null, t0: number, t1: number): number | null {
  if (frames < 2) return null;
  const step = (t1 - t0) / (frames - 1);
  if (!(step > 0) || !Number.isFinite(step)) return null;
  if (t) {
    for (let i = 0; i < Math.min(frames, t.length); i++) {
      const k = ((t[i] as number) - t0) / step;
      if (Math.abs(k - Math.round(k)) > 1e-6) return null;
    }
  }
  return step;
}

/** A duration in a list (the file tree): three significant figures,
 *  trailing zeros dropped; "auto" in ms under a second. */
export function fmtDuration(s: number, u: Units = current): string {
  const p = sig(3 + u.timeDigits);
  return timeInMs(s, u) ? `${Number((s * 1000).toPrecision(p))} ms` : `${Number(s.toPrecision(p))} s`;
}

// ---- float noise --------------------------------------------------------------

/** A value under this fraction of its quantity's size in the run is shown
 *  as 0 (`quiet`). */
export const NOISE_FRACTION = 1e-6;

/** A value with the solver's floating-point residue taken for what it is
 *  (found walking through the app): 0 where |v| is no more than
 *  NOISE_FRACTION of `scale`, the size the quantity has in the run (plot.ts,
 *  `quantityScale`), else v as it is.
 *
 *  Why.  A drum come to rest read "speed: -1.272e-13 deg/s", a stop
 *  that had let go "-1.14e-21 mN", a plot's floor "2.086e-20 mm": numbers
 *  that look like measurements and are rounding left over from a solve
 *  in doubles, in exactly the place a user reads a claim (the stop's force
 *  once it has let go).  The read-out and the plot give about five
 *  significant figures of a value; a value a millionth of its quantity's
 *  size in the run is below the fifth figure of anything else that
 *  quantity reads, so nothing a user could read is lost.  The scale is not
 *  the quantity's own largest alone but at least the model's size (or the
 *  run's largest force; `quantityScale`): a quantity that is residue all
 *  through the run (a body that never moves, a drive nothing applies)
 *  reads 0, where a scale of its own would blow its residue up into a
 *  curve.  The value is only shown so: the files and the frames keep it. */
export function quiet(v: number, scale: number): number {
  if (!Number.isFinite(v) || !(scale > 0) || !Number.isFinite(scale)) return v;
  return Math.abs(v) <= scale * NOISE_FRACTION ? 0 : v;
}
