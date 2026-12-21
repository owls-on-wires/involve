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

import { LOAD_RAMP, SLACK_COLOUR, STORED_COLOUR, TensionScale, hexToRgb, type RGB } from "./tension";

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
  /** A coupling's pitch circles and lines (coupling.ts, rung U.7 of
   *  1.12.0): a brass, the gears' own metal, searched over the sRGB cube
   *  for the most CIEDE2000 from every colour a theme keeps apart
   *  (`distinctColours`) and from its selection, event, ruler, route and
   *  edge colours, at a contrast with the background of at least 6 on
   *  the dark theme and 4.5 on the light (WCAG's text ratio: a line two
   *  pixels wide is read as text is); theme.test.ts holds it apart. */
  coupling: string;
  /** A pin's drawn pin and a slot's line (pin.ts, rung W.7 of 1.13.0):
   *  searched as the coupling's brass was, over an 18-level sRGB grid for
   *  the most CIEDE2000 from every colour a theme keeps apart (the
   *  coupling's now among them) and from its selection, event, ruler,
   *  route and edge colours, at the same contrasts with the background
   *  (6 on the dark theme, 4.5 on the light): a pink on the dark, a deep
   *  green on the light; theme.test.ts holds it apart. */
  pin: string;
  /** The theme's ink and paper (rung F.9): near white and near black,
   *  two of the candidates a mark that no step of its palette colour
   *  shows on falls back to (`fallbackCandidates`, after the palette's
   *  own mark).  The paper is the background's side (the dark theme's is
   *  its black), so it is taken only where it stands off the background
   *  too (`fallbackMark`). */
  ink: string;
  paper: string;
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
    coupling: "#889900",
    pin: "#ffa5b4",
    ink: "#ffffff",
    paper: "#000000",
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
    coupling: "#665500",
    pin: "#002d00",
    ink: "#000000",
    paper: "#ffffff",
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
 *  since rung E.3 a spring's coil, since rung U.7 a coupling's lines,
 *  since rung W.7 a pin. */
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
    // rung U.7: a coupling's pitch circles
    { name: "coupling", colour: p.coupling },
    // rung W.7: a pin and a slot's line
    { name: "pin", colour: p.pin },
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
 *  on a thin line).  `marked`: the marked edges' colour, the palette's
 *  unless a scene's colour chose another (rung F.9, markedEdgesFor). */
export function markHoldsEdges(p: Palette, surface: RGB, emissive: string, floor = 15, marked: string = p.markedEdges): { before: number; after: number; holds: boolean } {
  const before = deltaE(p.edges, surface);
  const after = deltaE(marked, withEmissive(surface, emissive));
  return { before, after, holds: after >= Math.max(before, floor) };
}

// ---- the scene's colours (rung F.9, 1.7.0) ---------------------------------------
//
// A scene may give a body, a cable or a spring its own `color` ("#rrggbb",
// rung F.3; served with `looks=1`, F.4).  It is drawn as given (the owner's
// ruling on question 5, (a)): the viewer never moves a scene's colour, even
// one that would vanish against a background, because a maker who chose a
// part's colour reads it as that part.  What must still show on any colour
// are the marks drawn over it (a hovered or selected body's edges, the
// boxes, a hovered spring, a selected cord's sleeve), so the marks adapt:
// each keeps its palette colour where that holds, and otherwise moves the
// least step toward white or black that holds (the search F.5's
// springMarkColour began).  theme.test.ts and walk5.test.ts measure every
// rule over `colourSpread()` as well as the palettes, in both themes.

/** The 3-D view's lights (viewer.ts adds exactly these): an ambient light
 *  and three directional ones, each its direction (toward the light) and
 *  intensity.  Here so that a lit surface's range of colours is derived
 *  from them, not guessed (`litFactors`). */
export const LIGHTING = {
  ambient: 0.5,
  directional: [
    { dir: [1, 1, 1], intensity: 0.8 },
    { dir: [-1, -1, -1], intensity: 0.4 },
    { dir: [0, 1, 0], intensity: 0.3 },
  ],
} as const;

let litCache: number[] | null = null;

/** The factors (linear light) a body's colour is multiplied by where it is
 *  drawn, darkest, middle and brightest: three.js r160's Phong diffuse,
 *  (ambient + the sum of each light's intensity times max(0, n . l)) / pi
 *  (its lights are physical, not the legacy ones: no pi folded into their
 *  intensities), over 4096 normals spread over the sphere.  The darkest is
 *  the ambient alone, (0.5 / pi) = 0.159; walk5.test's relay plate (a
 *  kind's grey drawn at 79/255) sits inside the range. */
export function litFactors(): number[] {
  if (litCache) return litCache;
  const N = 4096;
  const unit = LIGHTING.directional.map((l) => {
    const n = Math.hypot(...l.dir);
    return { d: l.dir.map((v) => v / n), i: l.intensity };
  });
  let lo = Infinity;
  let hi = -Infinity;
  for (let k = 0; k < N; k++) {
    // a Fibonacci sphere: N normals nearly evenly apart
    const z = 1 - (2 * (k + 0.5)) / N;
    const r = Math.sqrt(1 - z * z);
    const phi = k * Math.PI * (3 - Math.sqrt(5));
    const n = [r * Math.cos(phi), r * Math.sin(phi), z];
    let e = LIGHTING.ambient;
    for (const l of unit) e += l.i * Math.max(0, n[0]! * l.d[0]! + n[1]! * l.d[1]! + n[2]! * l.d[2]!);
    lo = Math.min(lo, e);
    hi = Math.max(hi, e);
  }
  litCache = [lo / Math.PI, (lo + hi) / 2 / Math.PI, hi / Math.PI];
  return litCache;
}

/** A colour lit by `factor` (linear light), as drawn (sRGB 0..1). */
export function lit(c: RGB | string, factor: number): RGB {
  const rgb = typeof c === "string" ? hexToRgb(c) : c;
  return rgb.map((v) => Math.min(1, toSrgb(toLinear(v) * factor))) as unknown as RGB;
}

/** sRGB (0..1) to "#rrggbb". */
export function rgbToHex(c: RGB): string {
  return "#" + c.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, "0")).join("");
}

/** A "#rrggbb" mixed `t` of the way toward `to` (sRGB, per channel). */
export function mixHex(from: string, to: string, t: number): string {
  const a = hexToRgb(from);
  const b = hexToRgb(to);
  return rgbToHex(a.map((v, i) => v + t * (b[i]! - v)) as unknown as RGB);
}

/** The levels a channel of `colourSpread`'s grid takes (the owner's
 *  delegate's ruling on attempt 2 of F.9: at least 16, 16 ** 3 = 4096
 *  colours; the 6 levels before it missed the light theme's blue-greys
 *  that defeat every step of the selection blue, #6d92b6 among them). */
export const SPREAD_LEVELS = 16;

/** The colours the tests measure the marks over (rung F.9): every sRGB
 *  colour whose channels are each one of `levels` evenly spaced from 0 to
 *  255 (SPREAD_LEVELS ** 3 colours, black, white and the greys among
 *  them), and each theme's own colours (its background, the kinds' and
 *  the spring's, its marks'), so a scene that copied the palette is
 *  covered too. */
export function colourSpread(levels = SPREAD_LEVELS): string[] {
  const out = new Set<string>();
  const step = (k: number): number => Math.round((255 * k) / (levels - 1));
  for (let r = 0; r < levels; r++)
    for (let g = 0; g < levels; g++)
      for (let b = 0; b < levels; b++) out.add(rgbToHex([step(r) / 255, step(g) / 255, step(b) / 255]));
  for (const p of Object.values(PALETTES)) {
    for (const c of [p.background, p.edges, p.markedEdges, p.route, p.slack, p.stored, p.selection, p.eventMark, p.spring, p.coupling, p.pin, ...p.ramp]) out.add(c.toLowerCase());
  }
  return [...out];
}

/** Where a drawn colour came from: the scene's own `color`, the body's
 *  kind (the server's palette), the cable's tension (the ramp), the
 *  route's grey (a cable drawn by the scene's colours that gives none), or
 *  the viewer's spring colour (a spring that gives none). */
// rung AH.7: "session", a colour the user chose for the row in Components
// for this tab (partchoices.ts), over every other
export type ColourSource = "scene" | "kind" | "tension" | "route" | "viewer" | "moment" | "normal" | "force" | "session";

/** The colour an element is drawn in and where it came from: `colour`
 *  "#rrggbb", null only for `tension` (a colour a frame, the ramp's). */
export interface ColourUse {
  colour: string | null;
  source: ColourSource;
}

const HEX = /^#[0-9a-fA-F]{6}$/;
const sceneHex = (v: unknown): string | null => (typeof v === "string" && HEX.test(v) ? v.toLowerCase() : null);

/** A body's colour: the scene's when it gives one, its kind's otherwise
 *  (`colour`, the server's palette, as before rung F.9). */
export function bodyColour(b: { colour: string; color?: string | null }): ColourUse {
  const c = sceneHex(b.color);
  return c ? { colour: c, source: "scene" } : { colour: b.colour, source: "kind" };
}

/** How the cables are coloured (the View's "colour cables by"): their
 *  tension, a run's main reading and the default, or the scene's colours. */
export type CableColouring = "tension" | "scene";

/** A cable's colour: by tension in a run unless the View says scene; by
 *  the scene's colour in a scene alone (no tension to show) or when the
 *  View says so, the route's grey where the scene gives it none. */
export function cableColour(color: string | null | undefined, by: CableColouring, routeOnly: boolean, p: Palette): ColourUse {
  if (by === "tension" && !routeOnly) return { colour: null, source: "tension" };
  const c = sceneHex(color);
  return c ? { colour: c, source: "scene" } : { colour: p.route, source: "route" };
}

/** A coupling's colour (rung U.7): the palette's brass; since rung AH.5
 *  (1.23.0) the scene's `color` where it gives one (its display field). */
export function couplingColour(p: Palette, color: string | null | undefined = null): ColourUse {
  const c = sceneHex(color);
  return c ? { colour: c, source: "scene" } : { colour: p.coupling, source: "viewer" };
}

/** A pin's or slot's colour (rung W.7): the palette's; the scene gives a
 *  pin none. */
export function pinColour(p: Palette): ColourUse {
  return { colour: p.pin, source: "viewer" };
}

/** A joint spring's colour (rung X.7, 1.14.0): in a run, a colour a frame
 *  on the cords' ramp at its moment (jointspring.ts); in a scene alone (no
 *  moment), a spring's: the scene's, else the palette's magenta. */
export function jointSpringColour(color: string | null | undefined, run: boolean, p: Palette): ColourUse {
  return run ? { colour: null, source: "moment" } : springColour(color, p);
}

/** A contact's colour (rung Y.8, 1.15.0): a colour a frame on the cords'
 *  ramp at its normal force (contact.ts), as a joint spring's at its
 *  moment; a scene alone draws no contact (no force), so its row shows the
 *  ramp either way; since rung AH.6 the scene's `color` where it gives one
 *  (its display field; contact.ts markColour), its mark's size still its
 *  force's. */
export function contactColour(color: string | null | undefined = null): ColourUse {
  const c = sceneHex(color);
  return c ? { colour: c, source: "scene" } : { colour: null, source: "normal" };
}

/** A law's colour (rung Z.7, 1.16.0): in a run, a colour a frame on the
 *  cords' ramp at its force (law.ts), as a joint spring's at its moment;
 *  in a scene alone (no force), the palette's coupling colour (the scene
 *  gives a law none). */
export function lawColour(run: boolean, p: Palette): ColourUse {
  return run ? { colour: null, source: "force" } : couplingColour(p);
}

/** A force law's colour (rung AD.7, 1.20.0, the spring's peer): its kind's,
 *  the server's (`/api/nodes?forces=1&looks=1`'s `color`, `FORCE_COLOURS`),
 *  as a body's kind colour is; the palette's spring colour where the answer
 *  gives none; since rung AH.6 the scene's own `color` before either
 *  (`display=1`'s `scene_color`), as a body's scene colour comes before its
 *  kind's. */
export function forceLawColour(color: string | null | undefined, p: Palette, sceneColor: string | null | undefined = null): ColourUse {
  const own = sceneHex(sceneColor);
  if (own) return { colour: own, source: "scene" };
  const c = sceneHex(color);
  return c ? { colour: c, source: "kind" } : { colour: p.spring, source: "viewer" };
}

/** A stop's colour (rung AH.1, 1.23.0): in a run, a colour a frame on the
 *  cords' ramp at its force (stop.ts stopShare, the law's rule); in a scene
 *  alone (no force), the palette's route grey, the viewer's; since rung
 *  AH.6 the scene's `color` where it gives one (its display field), in a
 *  run and a scene alone alike. */
export function stopColour(run: boolean, p: Palette, color: string | null | undefined = null): ColourUse {
  const c = sceneHex(color);
  if (c) return { colour: c, source: "scene" };
  return run ? { colour: null, source: "force" } : { colour: p.route, source: "viewer" };
}

/** A load's colour (rung AN.11): the scene's `color` when it gives one,
 *  else the loads' colour, the corner's gravity arrow's (the scene's other
 *  load), the viewer's. */
export function loadColour(p: Palette, color: string | null | undefined = null): ColourUse {
  const c = sceneHex(color);
  return c ? { colour: c, source: "scene" } : { colour: p.axes.g, source: "viewer" };
}

/** A spring's colour: the scene's when it gives one, the palette's
 *  magenta otherwise. */
export function springColour(color: string | null | undefined, p: Palette): ColourUse {
  const c = sceneHex(color);
  return c ? { colour: c, source: "scene" } : { colour: p.spring, source: "viewer" };
}

/** What the side column, the hover and the export say of a colour used
 *  (rung F.9: wherever they name the kind, they name the colour). */
export function colourWords(u: ColourUse): string {
  switch (u.source) {
    case "scene":
      return `colour ${u.colour} from the scene`;
    case "kind":
      return `colour ${u.colour} by its kind`;
    case "tension":
      return "coloured by its tension";
    case "route":
      return `colour ${u.colour}, the route's grey (the scene gives it none)`;
    case "viewer":
      return `colour ${u.colour}, the viewer's (the scene gives it none)`;
    // rung X.7: a joint spring in a run, its coil on the tension ramp at
    // its moment (jointspring.ts)
    case "moment":
      return "coloured by its moment";
    // rung Y.8: a contact's mark on the tension ramp at its normal force
    case "normal":
      return "coloured by its normal force";
    // rung Z.7: a law's profile on the tension ramp at its force
    case "force":
      return "coloured by its force";
    // rung AH.7: the row's own choice in Components, for this tab only;
    // the scene is not changed
    case "session":
      return `colour ${u.colour}, chosen for this session (the scene is not changed)`;
  }
}

/** Whether a mark keeps a body's edges seen wherever its surface is lit
 *  (each of `litFactors`), with `marked` as the marked edges' colour. */
export function markHoldsEdgesLit(p: Palette, colour: string, emissive: string, marked: string): boolean {
  return litFactors().every((f) => markHoldsEdges(p, lit(colour, f), emissive, 15, marked).holds);
}

/** Which a mark is (rung F.9, the owner's delegate's ruling on attempt
 *  2): the palette's own colour where it shows, a step of it toward white
 *  or black, or, where no step shows, the first of the fallback's
 *  candidates that stands off both what it is drawn over and the
 *  background (`fallbackMark`; never silent: the tests count the
 *  fallbacks by candidate). */
export type MarkChoice = "palette" | "step" | "fallback";

/** A mark's colour and which it is. */
export interface ChosenMark {
  colour: string;
  chosen: MarkChoice;
}

/** The candidates a mark's last resort is taken from (rung F.9, the
 *  owner's delegate's ruling on attempt 3's question 4), each drawn
 *  opaque, in this order: the palette's mark (`mark`: the selection blue,
 *  the event's colour or the marked edges' grey), the theme's ink, its
 *  paper, its event mark, then FALLBACK_HUES.  Attempt 3 offered only ink
 *  and paper: where neither stood off both the line and the background
 *  it took the paper, the background's own colour, and the opaque sleeve
 *  hid the selected cord (a black cable on the light theme). */
export function fallbackCandidates(p: Palette, mark: string): string[] {
  return [...new Set([mark, p.ink, p.paper, p.eventMark, ...FALLBACK_HUES])];
}

/** Saturated hues appended to the candidates (the ruling allows it "if
 *  the grid needs them"); theme.test prints how many colours take each.
 *  The four ruled candidates left unserved 58 of the dark theme's grid
 *  colours (pale yellows as a hairline: the white ink too near, the blue
 *  and the amber too) and 149 of the light theme's (blue-greys lit as a
 *  tube, from about L 30 to 70: the black too near the darkest light, the
 *  white paper the background's, the blue and the violet the tube's own
 *  hues).  Searched over the 16-level grid (rung F.9, attempt 4's scratch
 *  probe), the one pure red serves every one of them in both themes: a
 *  hue no blue-grey or pale yellow is near, light enough on black and
 *  dark enough on the light grey.  It is taken only where the four fail. */
export const FALLBACK_HUES: readonly string[] = ["#ff0000"];

/** How far an opaque `candidate` stands from `seen` (the colours a line or
 *  a body is seen in) and from the background, as the smaller of the two
 *  margins, each over its own threshold: least CIEDE2000 / MIN_DELTA_E,
 *  WCAG contrast / BOX_MIN_CONTRAST.  At least 1: it shows on both. */
export function fallbackMargin(p: Palette, candidate: string, seen: readonly RGB[]): number {
  const dE = Math.min(...seen.map((u) => deltaE(candidate, u)));
  return Math.min(dE / MIN_DELTA_E, contrast(candidate, p.background) / BOX_MIN_CONTRAST);
}

/** A mark's last resort (rung F.9, the ruling on attempt 3's question 4):
 *  the first of `fallbackCandidates` that stands, opaque, MIN_DELTA_E off
 *  every colour in `seen` and BOX_MIN_CONTRAST off the background
 *  (`fallbackMargin` >= 1); where none does, the one with the largest
 *  margin, which the tests catch (they ask both conditions of every
 *  mark).  Like CSS Color 6's `color-contrast()`: the first of a list that
 *  meets the target, else the best. */
export function fallbackMark(p: Palette, mark: string, seen: readonly RGB[]): string {
  const list = fallbackCandidates(p, mark);
  const first = list.find((c) => fallbackMargin(p, c, seen) >= 1);
  if (first !== undefined) return first;
  return list.reduce((best, c) => (fallbackMargin(p, c, seen) > fallbackMargin(p, best, seen) ? c : best));
}

/** A marked body's edges (rung F.9), and which they are: the palette's
 *  `markedEdges` where they hold on the body's colour lit every way, for
 *  both marks; else white or black, whichever holds (the one farther from
 *  the colour lit at its middle first: the step); else the first of the
 *  fallback's candidates that stands off the body lit at its middle and
 *  the background (`fallbackMark`; walk5.test counts the fallbacks by
 *  candidate and fails on one that does not hold).  Asked for every body's colour, a
 *  kind's as well as a scene's (bodyMarks). */
export function markedEdgesMark(p: Palette, colour: string): ChosenMark {
  const holds = (m: string): boolean => Object.values(MARK_EMISSIVE).every((e) => markHoldsEdgesLit(p, colour, e, m));
  if (holds(p.markedEdges)) return { colour: p.markedEdges, chosen: "palette" };
  const mid = lit(colour, litFactors()[1]!);
  const ends = ["#ffffff", "#000000"].sort((a, b) => deltaE(b, mid) - deltaE(a, mid));
  const step = ends.find(holds);
  return step ? { colour: step, chosen: "step" } : { colour: fallbackMark(p, p.markedEdges, [mid]), chosen: "fallback" };
}

/** `markedEdgesMark`'s colour. */
export function markedEdgesFor(p: Palette, colour: string): string {
  return markedEdgesMark(p, colour).colour;
}

/** The least WCAG contrast a box's lines keep against the background
 *  (1.4.11's 3:1 for a graphical object). */
export const BOX_MIN_CONTRAST = 3;
/** The step a mark's colour is searched in. */
export const MARK_STEP = 0.05;

/** Whether a box in `box` shows over a body of `colour` (marked with
 *  `emissive`) and over the background: CIEDE2000 at least MIN_DELTA_E
 *  from the body lit at the middle of its range (`litFactors`), WCAG at
 *  least BOX_MIN_CONTRAST from the background.  The middle, not every
 *  light: the box's lines are one pixel, crossing the body wherever its
 *  projection falls, and no one colour stands MIN_DELTA_E off the whole
 *  range of a light body (white lit from L 47 to L 75 on the dark theme:
 *  rung F.9's probe); the box's outer outline is always on what lies
 *  beyond the body, which the background's contrast holds. */
export function boxShows(p: Palette, box: string, colour: string, emissive: string): boolean {
  if (contrast(box, p.background) < BOX_MIN_CONTRAST) return false;
  return deltaE(box, withEmissive(lit(colour, litFactors()[1]!), emissive)) >= MIN_DELTA_E;
}

/** A box's colour round a body of `colour` (rung F.9), and which it is:
 *  `mark` (the palette's selection blue or event colour) where it shows
 *  (`boxShows`), else `mark` moved the least multiple of MARK_STEP toward
 *  white or black that shows, so the box keeps its hue's meaning, else the
 *  first candidate that shows (`fallbackMark`, opaque, off the body as
 *  seen and the background; none is taken over the 16-level grid,
 *  theme.test counts them).  `emissive`:
 *  the body's mark under the box (the selected body is lit toward blue). */
export function boxMark(p: Palette, mark: string, colour: string, emissive = "#000000"): ChosenMark {
  for (let k = 0; k * MARK_STEP <= 1 + 1e-9; k++) {
    for (const to of ["#ffffff", "#000000"]) {
      const c = mixHex(mark, to, k * MARK_STEP);
      if (boxShows(p, c, colour, emissive)) return { colour: c, chosen: k === 0 ? "palette" : "step" };
    }
  }
  return { colour: fallbackMark(p, mark, [withEmissive(lit(colour, litFactors()[1]!), emissive)]), chosen: "fallback" };
}

/** `boxMark`'s colour. */
export function boxColour(p: Palette, mark: string, colour: string, emissive = "#000000"): string {
  return boxMark(p, mark, colour, emissive).colour;
}

/** A line's mark colour (rung F.9; F.5's springMarkColour for any base):
 *  `base` moved away from the background (lighter on black, darker on
 *  white) the least multiple of MARK_STEP that sets it MIN_DELTA_E from
 *  `base`, and where that way runs out (a white spring on black) toward
 *  the background instead. */
export function lineMarkColour(base: string, p: Palette): string {
  const dark = hexToRgb(p.background).reduce((a, v) => a + v, 0) < 1.5;
  const ways = dark ? ["#ffffff", "#000000"] : ["#000000", "#ffffff"];
  for (const to of ways) {
    for (let k = 1; k * MARK_STEP <= 1 + 1e-9; k++) {
      const c = mixHex(base, to, k * MARK_STEP);
      if (deltaE(c, base) >= MIN_DELTA_E) return c;
    }
  }
  return mixHex(base, ways[0]!, 1);
}

/** The marks drawn over a body (rung F.9): its marked edges, the
 *  selection box and the event's box, each measured on the colour the body
 *  is drawn in (`markedEdgesFor`, `boxColour`), whatever that colour's
 *  source.  A kind's colour is a colour like any other: attempt 1 of F.9
 *  kept 1.6.0's fixed marks for it, and by these same measures they were
 *  lost (the light theme's #005fb8 box ΔE 3.3 off a selected slide body's
 *  #4f8fd8, the dark free kind's #e0a040 edges at its brightest light), so
 *  one drawn colour got a box that showed when a scene gave it and one
 *  that did not when its kind did.  Where the palette's marks hold they
 *  are kept (the fixed kind's grey keeps them in both themes: walk5.test's
 *  plate). */
export function bodyMarks(p: Palette, use: ColourUse): { edges: string; selection: string; event: string } {
  if (use.colour === null) return { edges: p.markedEdges, selection: p.selection, event: p.eventMark };
  return {
    edges: markedEdgesFor(p, use.colour),
    selection: boxColour(p, p.selection, use.colour, MARK_EMISSIVE.selected),
    event: boxColour(p, p.eventMark, use.colour),
  };
}

/** The samples a ramp step is cut into by `tensionColours`. */
export const TENSION_SAMPLES = 64;

/** Colours a cord takes by its tension (the test's spread of them): the
 *  ramp sampled TENSION_SAMPLES times a step, as TensionScale interpolates
 *  it, with slack, stored and the route's grey. */
export function tensionColours(p: Palette): string[] {
  const scale = new TensionScale(1, p.ramp, p.slack);
  const n = TENSION_SAMPLES * (p.ramp.length - 1);
  const out = new Set<string>([p.slack, p.stored, p.route]);
  for (let k = 0; k <= n; k++) out.add(rgbToHex(scale.colour(scale.slack + ((scale.max - scale.slack) * k) / n)));
  return [...out];
}

/** How a line is seen where a mark is laid over it (rung F.7): a tube
 *  lit as a body is, or, where the tube is under HAIRLINE_BELOW_PX across
 *  on screen, the unlit hairline in its colour as given. */
export type LineDrawn = "tube" | "hairline";

/** The opacity a sleeve is drawn at (the selection's over a cable or a
 *  spring, the event's over a cord; rung M.2): see-through, so the line's
 *  own colour reads through it.  Here, not in viewer.ts, since a sleeve is
 *  measured as it is seen, blended at this opacity (`lineMarkShows`). */
export const MARK_SLEEVE_OPACITY = 0.55;

/** `mark` at `opacity` over `under`, as the canvas blends it (rung F.9):
 *  Porter-Duff "over", per channel in sRGB-encoded values (three.js r160
 *  draws straight to the canvas, its shaders encode to sRGB before the
 *  GPU's blend). */
export function seenOver(mark: string, under: RGB, opacity: number): RGB {
  const m = hexToRgb(mark);
  return under.map((v, i) => opacity * m[i]! + (1 - opacity) * v) as unknown as RGB;
}

/** A line of `colour` as seen where a mark lies over it: a tube at each
 *  light of its range (`litFactors`), a hairline as given. */
export function lineSeen(colour: string, drawn: LineDrawn): RGB[] {
  return drawn === "tube" ? litFactors().map((f) => lit(colour, f)) : [hexToRgb(colour)];
}

/** Whether `mark` drawn at `opacity` over a line of `colour` stands
 *  CIEDE2000 at least MIN_DELTA_E off the line wherever it is seen
 *  (`lineSeen`), measured on the blend (`seenOver`), not on the mark. */
export function lineMarkStandsOff(mark: string, colour: string, drawn: LineDrawn, opacity: number): boolean {
  return lineSeen(colour, drawn).every((u) => deltaE(seenOver(mark, u, opacity), u) >= MIN_DELTA_E);
}

/** Whether a mark in `mark`, drawn at `opacity` (a sleeve's
 *  MARK_SLEEVE_OPACITY by default; 1 for the event's dot), shows over a
 *  line (a cord or a coil) of `colour` drawn as `drawn`: blended over the
 *  background, WCAG at least BOX_MIN_CONTRAST off it, and blended over the
 *  line, CIEDE2000 at least MIN_DELTA_E off the line as it is seen, a tube
 *  at every light of its range (stricter than a body's box, measured at
 *  the middle, since a sleeve lies along the whole tube), a hairline off
 *  `colour` as given (`lineMarkStandsOff`).  Measured as it is seen, on
 *  the blend (the owner's delegate's ruling on attempt 2's question 2: the
 *  opaque mark measured 17.3 off #6d92b6 where its 0.55 blend is nearer
 *  still).  On what is drawn, not on both at once: over the dark ramp's
 *  pale yellows no step of the event's amber stands MIN_DELTA_E off both
 *  the colour as given and lit (rung F.9's probe: #fedea3 as given is L
 *  89, lit at the middle L 57). */
export function lineMarkShows(p: Palette, mark: string, colour: string, drawn: LineDrawn, opacity = MARK_SLEEVE_OPACITY): boolean {
  if (contrast(seenOver(mark, hexToRgb(p.background), opacity), p.background) < BOX_MIN_CONTRAST) return false;
  return lineMarkStandsOff(mark, colour, drawn, opacity);
}

/** A line's mark as drawn: its colour, its opacity and which it is. */
export interface LineMark extends ChosenMark {
  opacity: number;
}

/** A mark over a line of `colour` (rung F.9): `mark` where it shows at
 *  `opacity` (`lineMarkShows`), else `mark` moved the least multiple of
 *  MARK_STEP toward white or black that does, so it keeps its hue's
 *  meaning; and where no step does, the first of the fallback's candidates
 *  that stands MIN_DELTA_E off the line as seen and BOX_MIN_CONTRAST off
 *  the background, drawn opaque (`fallbackMark`; the owner's delegate's
 *  rulings on attempt 2's defect 1, some light-theme blue-greys, #6d92b6,
 *  defeat every step of the selection blue, and on attempt 3's question
 *  4).  The sleeve then covers the line in that colour and stands off both
 *  it and the background (theme.test asks both of every grid colour). */
export function lineMarkOn(p: Palette, mark: string, colour: string, drawn: LineDrawn, opacity = MARK_SLEEVE_OPACITY): LineMark {
  for (let k = 0; k * MARK_STEP <= 1 + 1e-9; k++) {
    for (const to of ["#ffffff", "#000000"]) {
      const c = mixHex(mark, to, k * MARK_STEP);
      if (lineMarkShows(p, c, colour, drawn, opacity)) return { colour: c, opacity, chosen: k === 0 ? "palette" : "step" };
    }
  }
  return { colour: fallbackMark(p, mark, lineSeen(colour, drawn)), opacity: 1, chosen: "fallback" };
}

/** Whether a line's mark as chosen holds (what the tests ask of every
 *  colour): the palette's or a step shows by `lineMarkShows` at its
 *  opacity; the fallback is one of `fallbackCandidates`, opaque, and
 *  stands MIN_DELTA_E off the line as seen and BOX_MIN_CONTRAST off the
 *  background (`fallbackMargin` >= 1: both, the ruling on attempt 3's
 *  question 4; attempt 3 asked the line alone, and passed a sleeve in the
 *  background's colour). */
export function lineMarkHolds(p: Palette, m: LineMark, mark: string, colour: string, drawn: LineDrawn): boolean {
  if (m.chosen === "fallback") return m.opacity === 1 && fallbackCandidates(p, mark).includes(m.colour) && fallbackMargin(p, m.colour, lineSeen(colour, drawn)) >= 1;
  return lineMarkShows(p, m.colour, colour, drawn, m.opacity);
}

/** The marks drawn over a line of `colour` drawn as `drawn` (rung F.9):
 *  the sleeve over a selected cable or spring and the event's sleeve on a
 *  cord, each at MARK_SLEEVE_OPACITY (opaque where it fell back), and the
 *  event's dot (where no segment is drawn round the event's point), which
 *  is opaque and so measured opaque.  `colour` is the one the line is
 *  drawn in at the frame shown: a cord is one colour a frame (tension.ts
 *  cableLook), the scene's, the route's grey or its tension's, so a cord
 *  by its tension gets the marks measured on the colour its load gives it
 *  now.  The palette's marks where they show (theme.test prints how many
 *  of the tension's colours move them, and how many fall back). */
export function cordMarks(p: Palette, colour: string, drawn: LineDrawn): { selection: LineMark; event: LineMark; eventDot: LineMark } {
  return {
    selection: lineMarkOn(p, p.selection, colour, drawn),
    event: lineMarkOn(p, p.eventMark, colour, drawn),
    eventDot: lineMarkOn(p, p.eventMark, colour, drawn, 1),
  };
}

// ---- a line drawn over its own body (rung AE.5, 1.21.0) ---------------------------
//
// A joint's mark (coords.ts jointMark: a ball's socket, a universal's cross,
// a cylindrical's rail and ring) and a screw's pitch line are drawn over
// everything, at the joint's point, where what lies behind them is mostly
// their own body.  Before AE.5 each was drawn in its body's colour, so on
// the body it read only where the body's lighting set the two apart: the
// gimbal's cross over the olive Platform (the universal kind's #9a8a30)
// in the dark theme stood 16.3 (CIEDE2000; deltaE(olive, lit(olive,
// litFactors()[2]))) off the Platform's brightest face, below MIN_DELTA_E
// (goal-v1.19.0, AC.9's note 3).  The box's rule (`boxShows`, the body lit
// at the middle of its range) passes that olive at 22.9 (deltaE(olive,
// lit(olive, litFactors()[1]))), which is why the mark is measured here at
// every light of the range instead (theme.test's AE.5 red holds both
// sides of MIN_DELTA_E and prints the first): a box crosses its body as one pixel's outline, a joint's
// mark sits on it.

/** How many lights, evenly spaced from the darkest to the brightest of
 *  `litFactors`, a line over its own body is measured at (rung AE.5,
 *  attempt 2).  Three (`litFactors` itself) missed a dip between them: the
 *  light theme's hovered ball mark stood 20.19 off at the three and 19.99
 *  at a light between (AE.5's verifier, minor note 3).  theme.test sweeps
 *  ON_BODY_SWEEP lights, independent of this count, over every kind and
 *  the spread, and fails if the floor is lost at any of them. */
export const ON_BODY_LIGHTS = 17;

/** The lights a line over its own body is measured at (`ON_BODY_LIGHTS`
 *  of them, or `n`), from the darkest to the brightest of `litFactors`. */
export function onBodyFactors(n: number = ON_BODY_LIGHTS): number[] {
  const [lo, , hi] = litFactors() as [number, number, number];
  return Array.from({ length: n }, (_, k) => lo + ((hi - lo) * k) / (n - 1));
}

/** The body of `body` as drawn under a line over it: lit at each of
 *  `factors`, with `emissive` added where the body is marked while the
 *  line is drawn in that colour (a hovered body, MARK_EMISSIVE.hovered;
 *  rung AE.5, attempt 2: the hovered mark had been measured against the
 *  body unhovered, and on the light theme stood 12.2 to 16.5 off the body
 *  as it is drawn hovered). */
export function onBodySurfaces(body: string, emissive?: string, factors: readonly number[] = onBodyFactors()): RGB[] {
  return factors.map((f) => (emissive === undefined ? lit(body, f) : withEmissive(lit(body, f), emissive)));
}

/** Whether `c`, a line drawn unlit over a body of `body`, stands
 *  MIN_DELTA_E (CIEDE2000) off the body as drawn at every light of its
 *  range (`onBodySurfaces`, with `emissive` where the body is marked while
 *  the line is drawn in `c`) and off each of `apart`, and BOX_MIN_CONTRAST
 *  (WCAG) off the background (the mark's parent half and its ends lie
 *  beyond the body). */
export function onBodyShows(p: Palette, c: string, body: string, apart: readonly string[] = [], emissive?: string): boolean {
  if (contrast(c, p.background) < BOX_MIN_CONTRAST) return false;
  return [...onBodySurfaces(body, emissive), ...apart.map(hexToRgb)].every((u) => deltaE(c, u) >= MIN_DELTA_E);
}

/** A line's colour over its own body of `body`, starting from `start`
 *  (the body's colour by default, so the line keeps its body's hue): the
 *  least multiple of MARK_STEP toward white or black that shows
 *  (`onBodyShows`, against the body with `emissive` added where given),
 *  the body's colour itself where it already does; and where no step
 *  does, the first of the fallback's candidates that stands MIN_DELTA_E
 *  off the body at every light (and `apart`) and BOX_MIN_CONTRAST off the
 *  background (`fallbackMark`).  The search the box's colour is chosen by
 *  (`boxMark`), on the stricter measure. */
export function onBodyMark(p: Palette, body: string, start: string = body, apart: readonly string[] = [], emissive?: string): ChosenMark {
  for (let k = 0; k * MARK_STEP <= 1 + 1e-9; k++) {
    for (const to of ["#ffffff", "#000000"]) {
      const c = mixHex(start, to, k * MARK_STEP);
      if (onBodyShows(p, c, body, apart, emissive)) return { colour: c, chosen: k === 0 ? "palette" : "step" };
    }
  }
  const seen = [...onBodySurfaces(body, emissive), ...apart.map(hexToRgb)];
  return { colour: fallbackMark(p, start, seen), chosen: "fallback" };
}

/** `jointMarkColours`' answers by palette and body colour: the viewer
 *  lays the joints' lines at every frame, and the answer depends on these
 *  two alone (AE.5's verifier, note 8). */
const jointMarkCache = new WeakMap<Palette, Map<string, { line: ChosenMark; hovered: ChosenMark }>>();

/** A joint's mark's colours over its body of `body` (rung AE.5), for every
 *  joint kind alike and for a screw's pitch line (the screw's rule: drawn
 *  in its body's colour, the hovered one in its line's mark colour, the
 *  chosen one sleeved by `cordMarks` as a hairline): `line` the mark as
 *  drawn (`onBodyMark`), `hovered` the mark while its body is hovered,
 *  started from the line's mark colour (`lineMarkColour`, a hovered
 *  spring's search) and held off the body as drawn hovered (its lights
 *  with MARK_EMISSIVE.hovered added, as viewer.ts draws a hovered body)
 *  and off `line` alike, so hovering never brings the mark back onto its
 *  body.  A body both hovered and chosen is drawn with the chosen
 *  emissive, and its mark is then sleeved by the selection's mark. */
export function jointMarkColours(p: Palette, body: string): { line: ChosenMark; hovered: ChosenMark } {
  let byBody = jointMarkCache.get(p);
  if (!byBody) jointMarkCache.set(p, (byBody = new Map()));
  const known = byBody.get(body);
  if (known) return known;
  const line = onBodyMark(p, body);
  const out = { line, hovered: onBodyMark(p, body, lineMarkColour(line.colour, p), [line.colour], MARK_EMISSIVE.hovered) };
  byBody.set(body, out);
  return out;
}
