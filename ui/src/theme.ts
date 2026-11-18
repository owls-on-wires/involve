// The two themes' colours for the 3-D view (rung N.7), and the colour
// arithmetic that holds them apart.  Pure.  The panels' colours are CSS
// tokens (style.css, under [data-theme]); these are the ones three.js
// draws with, which CSS cannot reach.
//
// Both designed, not one inverted (rung N.7, 1.1.0).  The dark theme is the
// viewer's as it always was (Serenity's black, its grid and edges, the
// tension ramp of tension.ts): its committed reference images (rope.spec)
// hold it.  The light theme is chosen for a light background on the same
// rules the dark one follows there:
//
// - The tension ramp runs one hue family, lightness monotonic, so it
//   reads in order without the legend and in greyscale; on black the
//   heaviest load is the brightest, on white the darkest - the loaded cord
//   is the one that stands out on either.  Its light end is a strong
//   orange, not a pale yellow, so a lightly loaded cord is still seen on
//   white (as the dark ramp's dark end is a deep red, not near-black).
// - Slack is another hue altogether (cyan on black, a deeper teal on
//   white), never the bottom of the ramp: "carries nothing" must not read
//   as "carries a little".
// - Stored cord (wound on a drum: no tension in the model) is a warm
//   grey, of neither the ramp's hues nor slack's, at a lightness between
//   the background's and the ramp's.
// - The grid stays quiet (its lines a little off the background), the
//   edges dark on white as they are light on black.
//
// The checks are measured, not judged (1.1.0's pass, N.7): theme.test.ts
// holds every pair of loaded, slack, stored and background in each theme
// at least MIN_DELTA_E apart (CIEDE2000), and polish.spec.ts measures the
// same in the rendered picture.

import { LOAD_RAMP, SLACK_COLOUR, STORED_COLOUR, hexToRgb, type RGB } from "./tension";

export type ThemeName = "dark" | "light";

export interface Palette {
  /** The 3-D view's background. */
  background: string;
  /** The grid's centre lines and its other lines. */
  gridCentre: string;
  gridLines: string;
  /** A mesh's feature edges. */
  edges: string;
  /** A marked body's feature edges (hovered, or chosen for the read-out;
   *  the closing walk-through, round 5, item 3).  The mark lightens a
   *  body's surface (viewer.ts, an emissive colour added to its lighting);
   *  on black the edges are lighter than the surfaces they outline, and a
   *  lightened surface came up to their #666 - the relay's frame, hovered,
   *  lost every sheave and slot its edges draw.  So a marked body's edges
   *  move away from its surface as the surface moves toward them: lighter
   *  still on black, darker still on white (`markHoldsEdges` measures
   *  it). */
  markedEdges: string;
  /** A cord with no tension to show (a scene alone: its route as laid). */
  route: string;
  /** The tension ramp, light load to the run's peak. */
  ramp: readonly string[];
  slack: string;
  stored: string;
  /** What a glyph's outline (glyphs.ts: a wrap or drum drawn from the
   *  scene) is mixed toward from its body's colour: lighter on black,
   *  darker on white. */
  outlineMix: string;
  /** The corner axes (F-5): X, Y, Z and gravity. */
  axes: { X: string; Y: string; Z: string; g: string };
  /** Rung M.2's marks, drawn over everything (no depth test): the box
   *  round the body chosen (the selection blue of the chrome, VS Code's
   *  focus colour), the event chosen (the timeline's event marks' amber,
   *  or on white a violet the light ramp's oranges and reds are not), and
   *  the ruler's points and lines (green, a hue no cord is drawn in). */
  selection: string;
  eventMark: string;
  ruler: string;
  /** A linear spring's coil (spring.ts, rung E.3 of 1.6.0): a magenta no
   *  cord is drawn in (the ramp's reds and oranges, slack's cyan, the
   *  route's grey), so a spring is not taken for a loaded cord. */
  spring: string;
}

export const PALETTES: Readonly<Record<ThemeName, Palette>> = {
  dark: {
    background: "#000000",
    gridCentre: "#444444",
    gridLines: "#222222",
    edges: "#666666",
    markedEdges: "#c4c4c4",
    route: "#bbbbbb",
    ramp: LOAD_RAMP,
    slack: SLACK_COLOUR,
    stored: STORED_COLOUR,
    outlineMix: "#ffffff",
    axes: { X: "#ff5a5a", Y: "#5ad25a", Z: "#5a9bff", g: "#f0c040" },
    selection: "#4daafc",
    eventMark: "#ffd23f",
    ruler: "#7cf29a",
    spring: "#e879f9",
  },
  light: {
    background: "#f4f5f7",
    gridCentre: "#aab1bb",
    gridLines: "#d9dde3",
    edges: "#3d434b",
    markedEdges: "#1b1e22",
    route: "#59606a",
    ramp: ["#f08c00", "#e8590c", "#c92a2a", "#8f1838", "#4a0a2c"],
    slack: "#0a8fa3",
    stored: "#9a8d7a",
    outlineMix: "#000000",
    axes: { X: "#d42a2a", Y: "#1f8a32", Z: "#1f5fd6", g: "#a86e00" },
    selection: "#005fb8",
    eventMark: "#7a3ad6",
    ruler: "#1a7f37",
    spring: "#b5179e",
  },
};

/** The least colour difference (CIEDE2000) between any two of a theme's
 *  loaded (the ramp's ends and middle), slack, stored, spring (rung E.3)
 *  and background colours.  20 is two colours no one takes for one another at a glance
 *  (a just-noticeable difference is about 2.3). */
export const MIN_DELTA_E = 20;

// ---- colour arithmetic ----------------------------------------------------------

export type Lab = [number, number, number];

/** sRGB (0..1) to CIE L*a*b* (D65). */
export function rgbToLab(c: RGB): Lab {
  const lin = (v: number): number => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  const [r, g, b] = [lin(c[0]), lin(c[1]), lin(c[2])];
  const x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
  const y = 0.2126729 * r + 0.7151522 * g + 0.072175 * b;
  const z = (0.0193339 * r + 0.119192 * g + 0.9503041 * b) / 1.08883;
  const f = (t: number): number => (t > 216 / 24389 ? Math.cbrt(t) : (24389 / 27 * t + 16) / 116);
  const [fx, fy, fz] = [f(x), f(y), f(z)];
  return [116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz)];
}

/** CIEDE2000 colour difference of two L*a*b* colours (Sharma, Wu and
 *  Dalal's formulation; unit weights). */
export function deltaE2000(p: Lab, q: Lab): number {
  const [L1, a1, b1] = p;
  const [L2, a2, b2] = q;
  const rad = Math.PI / 180;
  const C1 = Math.hypot(a1, b1);
  const C2 = Math.hypot(a2, b2);
  const Cm = (C1 + C2) / 2;
  const G = 0.5 * (1 - Math.sqrt(Cm ** 7 / (Cm ** 7 + 25 ** 7)));
  const a1p = (1 + G) * a1;
  const a2p = (1 + G) * a2;
  const C1p = Math.hypot(a1p, b1);
  const C2p = Math.hypot(a2p, b2);
  const hue = (b: number, a: number): number => {
    if (a === 0 && b === 0) return 0;
    const h = Math.atan2(b, a) / rad;
    return h < 0 ? h + 360 : h;
  };
  const h1p = hue(b1, a1p);
  const h2p = hue(b2, a2p);
  const dLp = L2 - L1;
  const dCp = C2p - C1p;
  let dhp = 0;
  if (C1p * C2p !== 0) {
    dhp = h2p - h1p;
    if (dhp > 180) dhp -= 360;
    else if (dhp < -180) dhp += 360;
  }
  const dHp = 2 * Math.sqrt(C1p * C2p) * Math.sin((dhp / 2) * rad);
  const Lpm = (L1 + L2) / 2;
  const Cpm = (C1p + C2p) / 2;
  let hpm = h1p + h2p;
  if (C1p * C2p !== 0) {
    if (Math.abs(h1p - h2p) > 180) hpm = h1p + h2p < 360 ? (h1p + h2p + 360) / 2 : (h1p + h2p - 360) / 2;
    else hpm = (h1p + h2p) / 2;
  }
  const T = 1 - 0.17 * Math.cos((hpm - 30) * rad) + 0.24 * Math.cos(2 * hpm * rad) + 0.32 * Math.cos((3 * hpm + 6) * rad) - 0.2 * Math.cos((4 * hpm - 63) * rad);
  const dTheta = 30 * Math.exp(-(((hpm - 275) / 25) ** 2));
  const Rc = 2 * Math.sqrt(Cpm ** 7 / (Cpm ** 7 + 25 ** 7));
  const Sl = 1 + (0.015 * (Lpm - 50) ** 2) / Math.sqrt(20 + (Lpm - 50) ** 2);
  const Sc = 1 + 0.045 * Cpm;
  const Sh = 1 + 0.015 * Cpm * T;
  const Rt = -Math.sin(2 * dTheta * rad) * Rc;
  return Math.sqrt((dLp / Sl) ** 2 + (dCp / Sc) ** 2 + (dHp / Sh) ** 2 + Rt * (dCp / Sc) * (dHp / Sh));
}

/** The difference of two sRGB colours (0..1 or "#rrggbb"). */
export function deltaE(a: RGB | string, b: RGB | string): number {
  const rgb = (c: RGB | string): RGB => (typeof c === "string" ? hexToRgb(c) : c);
  return deltaE2000(rgbToLab(rgb(a)), rgbToLab(rgb(b)));
}

/** WCAG 2's contrast ratio of two sRGB colours. */
export function contrast(a: RGB | string, b: RGB | string): number {
  const rgb = (c: RGB | string): RGB => (typeof c === "string" ? hexToRgb(c) : c);
  const lum = (c: RGB): number => {
    const lin = (v: number): number => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
    return 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]);
  };
  const [x, y] = [lum(rgb(a)), lum(rgb(b))];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

/** The colours a theme must keep apart, by name: the ramp's light end,
 *  middle and peak (each a loaded cord), slack, stored, background, and
 *  since rung E.3 a spring's coil. */
export function distinctColours(p: Palette): { name: string; colour: string }[] {
  const r = p.ramp;
  return [
    { name: "loaded (light load)", colour: r[0]! },
    { name: "loaded (half the peak)", colour: r[Math.floor(r.length / 2)]! },
    { name: "loaded (the peak)", colour: r[r.length - 1]! },
    { name: "slack", colour: p.slack },
    { name: "stored", colour: p.stored },
    { name: "background", colour: p.background },
    { name: "spring", colour: p.spring },
  ];
}

/** The closest pair of a theme's distinct colours, and how close: loaded
 *  against loaded is not a pair (the ramp's own steps are meant to be
 *  near; its ends are held apart by its monotonic lightness). */
export function closestPair(p: Palette): { a: string; b: string; dE: number } {
  const cs = distinctColours(p);
  let best = { a: "", b: "", dE: Infinity };
  for (let i = 0; i < cs.length; i++)
    for (let j = i + 1; j < cs.length; j++) {
      if (cs[i]!.name.startsWith("loaded") && cs[j]!.name.startsWith("loaded")) continue;
      const d = deltaE(cs[i]!.colour, cs[j]!.colour);
      if (d < best.dE) best = { a: cs[i]!.name, b: cs[j]!.name, dE: d };
    }
  return best;
}

// ---- a marked body ---------------------------------------------------------------

/** The emissive colours that mark a body (viewer.ts): the pointer on it
 *  or on its row, and the body chosen for the read-out (lightened toward
 *  blue, so the two are told apart).  Emissive is a uniform read at each
 *  draw: no shader is rebuilt to mark or unmark (P-3's lesson). */
export const MARK_EMISSIVE = { hovered: "#404040", selected: "#1c3c78" } as const;

const toLinear = (v: number): number => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const toSrgb = (v: number): number => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);

/** A surface's colour as drawn (sRGB, 0..1) with an emissive colour added:
 *  three.js adds it to the lit colour in linear light, before the output's
 *  sRGB encoding, so a grey plate drawn at 79/255 comes to 101/255 under
 *  #404040, not to 143. */
export function withEmissive(surface: RGB, emissive: string): RGB {
  const e = hexToRgb(emissive);
  return [0, 1, 2].map((i) => Math.min(1, toSrgb(toLinear(surface[i]!) + toLinear(e[i]!)))) as unknown as RGB;
}

/** Whether a mark keeps a surface's edges seen: the marked edges at least
 *  as far (CIEDE2000) from the marked surface as the edges are from the
 *  surface unmarked, and at least `floor` (a difference seen at a glance
 *  on a thin line). */
export function markHoldsEdges(p: Palette, surface: RGB, emissive: string, floor = 15): { before: number; after: number; holds: boolean } {
  const before = deltaE(p.edges, surface);
  const after = deltaE(p.markedEdges, withEmissive(surface, emissive));
  return { before, after, holds: after >= Math.max(before, floor) };
}
