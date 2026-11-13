// The tension colour scale: one fixed, labelled scale per run.
//
// Loaded segments run along a single warm ramp, darkest at the lightest load
// and brightest at the run's peak: on the viewer's black background the
// heavily loaded cords are the ones that stand out.  The ramp's low end is a
// deep red, not near-black, so a lightly loaded cord is still visible.
// Slack is not the bottom of that ramp but a different hue altogether (cool
// cyan): "carries nothing" must never be confused with "carries a little".
//
// The scale's maximum is the run's peak segment tension (the server's
// tension.max, over every cable and frame), so a colour means the same
// force in every frame of a run; frame-by-frame rescaling would make a
// cord's colour change while its tension did not.

import { fmtForce } from "./units";

export const SLACK_COLOUR = "#35d0d0";
// Cord wound on a drum (rung N.3): the model keeps no tension for it, so it
// is neither loaded nor slack and must read as neither (the owner's default
// 1, GOAL.md: "a neutral 'stored' colour of its own, in the legend,
// distinct from slack").  A warm grey: no hue of the load ramp's reds and
// yellows, none of slack's cyan, and darker than the light grey of a scene
// alone's route as laid, so on black it reads as cord at rest.
export const STORED_COLOUR = "#9b8f7e";
/** The legend's words for it. */
export const STORED_TEXT = "wound on a drum: stored (the model keeps no tension on it)";
// Low -> high load.  Lightness rises monotonically (red -> orange -> pale
// yellow), so the order reads without the legend and survives greyscale.
export const LOAD_RAMP: readonly string[] = ["#b2182b", "#e34a33", "#fc8d59", "#fdcc8a", "#ffffd4"];
// A segment is slack at or below this fraction of the run's peak tension.
// Not exactly 0: XPBD leaves a tension of ~1e-9 N on a cord that is merely
// touching its length, and that is slack to anyone looking at it.
export const SLACK_FRACTION = 1e-3;
// Below this peak the run has no loaded cable at all (every segment shows
// slack); it keeps the scale finite.
export const MIN_SCALE_N = 1e-9;

export type RGB = [number, number, number]; // 0..1

export function hexToRgb(hex: string): RGB {
  const v = parseInt(hex.slice(1), 16);
  return [((v >> 16) & 255) / 255, ((v >> 8) & 255) / 255, (v & 255) / 255];
}

export class TensionScale {
  readonly max: number;
  readonly slack: number;
  private readonly slackRgb: RGB;
  private readonly rampRgb: RGB[];

  /** `ramp` and `slackColour`: the theme's (theme.ts; rung N.7: a light
   *  background needs its own, the heaviest load the darkest there); the
   *  dark theme's are this file's. */
  constructor(
    peak: number,
    readonly ramp: readonly string[] = LOAD_RAMP,
    readonly slackColour: string = SLACK_COLOUR,
  ) {
    this.max = Math.max(peak, MIN_SCALE_N);
    this.slack = this.max * SLACK_FRACTION;
    this.slackRgb = hexToRgb(slackColour);
    this.rampRgb = ramp.map(hexToRgb);
  }

  isSlack(t: number): boolean {
    return !(t > this.slack); // NaN reads as slack: never as a load
  }

  /** 0..1 along the loaded ramp (clamped above the peak). */
  fraction(t: number): number {
    return Math.min(1, Math.max(0, (t - this.slack) / (this.max - this.slack)));
  }

  /** The colour of a segment carrying t newtons, into out (0..1 RGB). */
  colour(t: number, out: RGB = [0, 0, 0]): RGB {
    if (this.isSlack(t)) {
      out[0] = this.slackRgb[0];
      out[1] = this.slackRgb[1];
      out[2] = this.slackRgb[2];
      return out;
    }
    const ramp = this.rampRgb;
    const x = this.fraction(t) * (ramp.length - 1);
    const i = Math.min(Math.floor(x), ramp.length - 2);
    const f = x - i;
    const a = ramp[i]!;
    const b = ramp[i + 1]!;
    for (let k = 0; k < 3; k++) out[k] = a[k]! + (b[k]! - a[k]!) * f;
    return out;
  }

  /** The legend's labelled ticks: n evenly spaced values from 0 to the
   *  peak, each with its label in newtons.  From 0, not from the slack
   *  threshold (rung M.3; rounds 3 and 4 of the closing walk-through: the
   *  scale's low end read "17.8 mN" on a run whose peak is 17.8 N, a
   *  number nobody could place).  The ramp starts at the threshold, a
   *  thousandth of the bar's width from its end, so the colours are where
   *  they were; below it the bar is the slack colour (`cssGradient`), and
   *  the legend's slack line says the threshold in words. */
  ticks(n = 5): { value: number; label: string }[] {
    const out: { value: number; label: string }[] = [];
    for (let k = 0; k < n; k++) {
      const v = (this.max * k) / (n - 1);
      out.push({ value: v, label: formatNewtons(v) });
    }
    return out;
  }

  /** A CSS gradient of the legend bar from 0 to the peak: the slack
   *  colour up to the threshold, then the loaded ramp. */
  cssGradient(): string {
    const at = (100 * this.slack) / this.max;
    const ramp = this.ramp.map((c, k) => `${c} ${(at + ((100 - at) * k) / Math.max(this.ramp.length - 1, 1)).toFixed(3)}%`);
    return `linear-gradient(to right, ${this.slackColour} 0%, ${this.slackColour} ${at.toFixed(3)}%, ${ramp.join(", ")})`;
  }
}

/** Whether a run has any loaded cord to scale (rung N.4, fault 3).  A
 *  run whose peak is at or under MIN_SCALE_N has none: the scale would be
 *  its floor, and its ticks ("1.00e-9 mN ... 0.00000100 mN") and its
 *  slack line ("slack: at most 1.00e-9 mN") would print that floor as if
 *  it were a measurement.  The legend then says so in words and shows no
 *  scale. */
export function hasLoad(peak: number): boolean {
  return peak > MIN_SCALE_N; // NaN: no load to scale
}

/** The legend's words for a run with no loaded cord. */
export const NO_LOAD_TEXT = "No cable carries load in this run: every cable is slack throughout.";

/** Newtons at three significant figures, switching to mN below 1 N so a
 *  string pretension of 0.05 N does not read "0.05" - with the settings'
 *  standard units; other units and digits as chosen (units.ts). */
export function formatNewtons(v: number): string {
  return fmtForce(v);
}
