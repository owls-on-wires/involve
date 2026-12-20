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

import { SEG_STORED } from "./rope";
import { fmtForce } from "./units";

export const SLACK_COLOUR = "#35d0d0";
// Cord wound on a drum (rung N.3): the model keeps no tension for it, so it
// is neither loaded nor slack and must read as neither (the owner's default
// 1, 1.1.0: "a neutral 'stored' colour of its own, in the legend,
// distinct from slack").  A warm grey: no hue of the load ramp's reds and
// yellows, none of slack's cyan, and darker than the light grey of a scene
// alone's route as laid, so on black it reads as cord at rest.
export const STORED_COLOUR = "#9b8f7e";
/** The legend's words for it (rung B.2 of 1.5.0: turns on a drum take
 *  their cable's colour, so this colour is a cable wholly wound). */
export const STORED_TEXT = "wholly wound on a drum: stored (the model keeps no tension on it)";
/** The legend's words for what a cable's colour means (rung B.2).  One
 *  line in the View panel's column: the legend sits above the events list,
 *  which takes the panel's free height (layout.ts, eventListCap), and B.2's
 *  first wording, four lines, cut the faults run's sixth event at 1400 x 860
 *  (walk4.spec's item 2).  The rest is CABLE_COLOUR_HINT, on hover. */
export const CABLE_COLOUR_TEXT = "each cable at its largest tension now";
/** The legend's line for cables drawn in the scene's colours (rung F.9:
 *  the View's "colour cables by: scene", or a scene alone). */
export const SCENE_COLOURS_TEXT = "each cable in its scene colour, the route's grey where it has none";
/** The line's tooltip: what "largest" takes in and where a segment's own
 *  tension is read. */
export const CABLE_COLOUR_HINT =
  "A cable is drawn in one colour: the largest tension along it this frame, its turns on a drum included. Point at a cable for the tension where the pointer is.";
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

/** What the View panel's cord legend shows (rung AN.4, 2.0.0's item 3:
 *  taken out of main.ts's fillLegend so a run with no cord is held by a
 *  test): nothing for a run or a scene with no cord (a scene may have
 *  none since 2.0.0: the panel is empty, not an error); a scene alone's
 *  routes as laid; the scene's colours when the View asks for them; the
 *  slack line alone when no cord carries load; else the tension scale. */
export type LegendMode = "none" | "routes" | "scene" | "noload" | "scale";

export function legendMode(kind: string, cables: number, colouring: string, peak: number): LegendMode {
  if (cables === 0) return "none";
  if (kind !== "trajectory") return "routes";
  if (colouring === "scene") return "scene";
  return hasLoad(peak) ? "scale" : "noload";
}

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

/** What a cable is drawn as in a frame: one look for its whole length
 *  (rung B.2 of 1.5.0).  `loaded`: the colour of its peak segment
 *  tension that frame on the run's scale; `slack`: every segment end
 *  of it slack; `stored`: every segment a turn wound on a drum (the
 *  model keeps no tension there, so a cable wholly wound has nothing
 *  else to show); `route`: no frame (a scene alone, its routes as
 *  laid).  The colour of `stored` and `route` is the theme's, not the
 *  scale's, so it is left to the caller. */
export interface CableLook {
  kind: "loaded" | "slack" | "stored" | "route";
  /** The largest finite tension over its free segments (N), 0 if none. */
  peak: number;
  /** The scale's colour for `loaded` and `slack`. */
  colour: RGB;
}

/** A cable's one look from its drawn segments' end tensions and kinds
 *  (rope.ts: `tA`, `tB`, `kind`).  Why one look, and why the peak (the
 *  owner's decisions 2 and 3 for 1.5.0): a cord over several wraps
 *  loses most of its tension along its length by friction (the
 *  cycle_no_sheath exhibit's long cables, 65 to 73 percent end to end),
 *  and coloured a segment at a time it read as several cords.  The peak
 *  is what the cable carries at its most loaded point, the number that
 *  decides whether it breaks; each segment's own tension is still read
 *  at the pointer.  Turns wound on a drum take the cable's look, so the
 *  stored colour is left for a cable with nothing free. */
export function cableLook(scale: TensionScale, tA: ArrayLike<number>, tB: ArrayLike<number>, kind: ArrayLike<number>, routeOnly: boolean): CableLook {
  if (routeOnly) return { kind: "route", peak: 0, colour: [0, 0, 0] };
  let free = false;
  let peak = 0;
  for (let s = 0; s < kind.length; s++) {
    if (kind[s] === SEG_STORED) continue;
    free = true;
    const a = tA[s]!;
    const b = tB[s]!;
    // a NaN or an infinity is no measurement: never the peak (it reads
    // slack at the pointer too, `isSlack`)
    if (Number.isFinite(a) && a > peak) peak = a;
    if (Number.isFinite(b) && b > peak) peak = b;
  }
  if (!free) return { kind: "stored", peak: 0, colour: [0, 0, 0] };
  return { kind: scale.isSlack(peak) ? "slack" : "loaded", peak, colour: scale.colour(peak) };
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
