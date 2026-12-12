// The twisted segment as drawn (rung J.6, 1.9.0; twist.ts): the rings, the
// fibre helices and the folds, derived from the ladder's stroke scene's own
// numbers (tests/ladders/twist_stroke/scene.json, read here, not copied),
// and the colour rules.
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import type { NodeInfo } from "./api";
import type { BodyPose } from "./rope";
import { eventSentence } from "./events";
import { quantityOptions } from "./plot";
import { MIN_DELTA_E, PALETTES, colourSpread, deltaE, lineMarkHolds, lit, litFactors } from "./theme";
import {
  FIBRES,
  FOLD_RINGS,
  FOLD_WAVELENGTH_RADII,
  NO_FOLDS,
  SLEEVE_RADIAL,
  STRETCH_TOP,
  fibre,
  FIBRE_DARK,
  FIBRE_LIGHT,
  fibreColour,
  fibreTurn,
  foldExtra,
  foldHeight,
  foldPlan,
  pitchOf,
  rampAt,
  ringStations,
  sleeveAt,
  sleeveColour,
  sleeveMesh,
  MARK_CAGE_LINES,
  MARK_CAGE_RING_POINTS,
  MARK_CAGE_RINGS,
  markCage,
  twistMarkOn,
  stretchLegend,
  stretchTop,
  stretchWords,
  twistTip,
  wallRadius,
  type SleeveFrame,
  type TwistInfo,
  type V3,
} from "./twist";

const TAU = 2 * Math.PI;
const REPO = path.resolve(__dirname, "..", "..");
const scene = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "ladders", "twist_stroke", "scene.json"), "utf8"));
const cord = scene.tendons.cables[0];
const tw = cord.nodes[0].twist as { radius: number; turns: number; axis: V3 };
const tipBody = scene.bodies[1];
const ringTable = scene.drives[0].angle as [number, number][];
const tipTable = scene.drives[1].angle as [number, number][];
// the reach at the lay: the tie points' places along the axis (both on z)
const S0 = tipBody.position[2] + cord.nodes[1].point[2] - cord.nodes[0].point[2];
const P0 = Math.hypot(S0, tw.radius * TAU * tw.turns);
// laid at its pretension: L0 = P0 / (1 + T0 / EA) (docs/model.md's lay)
const L0 = P0 / (1 + cord.pretension / cord.EA);

const info: TwistInfo = {
  name: `${cord.name}:0`, cable: cord.name, cable_index: 0, segment: 0,
  body: "Ring", body_index: 0, body_b: "Tip", body_b_index: 1,
  point: null, axis: tw.axis, radius: tw.radius, turns: tw.turns,
  max_stretch: null, rest_length: L0, color: null,
};
const nodes: NodeInfo[] = cord.nodes.map((n: { type: "end"; body: string; point: V3 }, k: number) => ({ type: n.type, body: n.body, body_index: k, point: n.point }));

/** The ring turned by `ring` rad about z and the tip slid `slide` m up. */
const poses = (ring: number, slide: number) => (i: number): BodyPose =>
  i === 0
    ? { X: [0, 0, 0], Q: [0, 0, Math.sin(ring / 2), Math.cos(ring / 2)], com: [0, 0, 0] }
    : { X: [0, 0, tipBody.position[2] + slide], Q: [0, 0, 0, 1], com: [0, 0, 0] };

/** The stroke at a fraction of its tables' last row: the ring's angle and
 *  the slide's travel (both tables are linear between their rows). */
const lerp = (tab: [number, number][], t: number): number => {
  for (let k = 1; k < tab.length; k++) {
    const [t0, v0] = tab[k - 1]!;
    const [t1, v1] = tab[k]!;
    if (t <= t1) return v0 + ((v1 - v0) * (t - t0)) / (t1 - t0);
  }
  return tab[tab.length - 1]![1];
};
const at = (t: number): SleeveFrame => {
  const ring = lerp(ringTable, t);
  const slide = lerp(tipTable, t);
  const theta = TAU * tw.turns + ring;
  const S = S0 + slide;
  return sleeveAt(info, nodes, poses(ring, slide), theta, Math.hypot(S, tw.radius * theta))!;
};

const close = (a: number, b: number, tol: number, what = ""): void => expect(Math.abs(a - b), `${what} ${a} against ${b}`).toBeLessThanOrEqual(tol);
const pt = (a: ArrayLike<number>, k: number): V3 => [a[3 * k]!, a[3 * k + 1]!, a[3 * k + 2]!];
const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

describe("the sleeve at a frame (sleeveAt)", () => {
  it("a scene alone lays it at 2 pi turns, the helix of the scene's reach, the rest length's stretch", () => {
    const f = sleeveAt(info, nodes, poses(0, 0))!;
    close(f.theta, TAU * tw.turns, 1e-12, "theta");
    close(f.reach, S0, 1e-12, "reach");
    close(f.length, P0, 1e-12, "length");
    close(f.stretch!, 1 + cord.pretension / cord.EA, 1e-12, "stretch");
    expect(f.slack).toBe(0);
    // the tie points agree with the twist at the lay: the fibre turns back
    // by theta exactly (off is the rounding's)
    close(f.turn, -f.theta, 1e-9, "turn");
  });

  it("the ring turned against the slide: the run's twist, the fibre still ends on the far tie point", () => {
    for (const t of [0.1, 0.3, 0.5, 0.7, 0.9]) {
      const f = at(t);
      const theta = TAU * tw.turns + lerp(ringTable, t);
      close(f.theta, theta, 1e-12, `theta at ${t}`);
      close(f.turn, -theta, 1e-9, `turn at ${t}`);
      const fb = fibre(f, NO_FOLDS, 0);
      const n = fb.length / 3 - 1;
      const tieA: V3 = [tw.radius * Math.cos(lerp(ringTable, t)), tw.radius * Math.sin(lerp(ringTable, t)), 0];
      const tieB: V3 = [cord.nodes[1].point[0], 0, S0 + lerp(tipTable, t)];
      close(dist(pt(fb, 0), tieA), 0, 1e-6, `fibre 0 starts on the ring's tie point at ${t}`);
      close(dist(pt(fb, n), tieB), 0, 1e-6, `fibre 0 ends on the tip's tie point at ${t}`);
    }
  });

  it("a first node with no pose or a cord of one node is not drawn", () => {
    expect(sleeveAt(info, nodes, () => null)).toBeNull();
    expect(sleeveAt(info, nodes.slice(0, 1), poses(0, 0))).toBeNull();
  });
});

describe("the rings (sleeveMesh)", () => {
  it("a ring at each end of the reach at the twist's radius, open at the ring's end, closed by a disc at the far end", () => {
    const f = at(1);
    const m = sleeveMesh(f, NO_FOLDS);
    expect(m.rings.map((r) => r.z)).toEqual([0, Math.abs(f.reach)]);
    for (const r of m.rings) {
      for (let j = 0; j < SLEEVE_RADIAL; j++) {
        const p = pt(m.position, r.start + j);
        close(Math.hypot(p[0], p[1]), tw.radius, 1e-7, "on the wall");
        close(p[2], f.za + r.z, 1e-7, "at its place");
      }
    }
    // the disc's centre on the axis at the far tie point's place, its
    // normal the axis outward; nothing at the first end but the ring
    const c = pt(m.position, m.capCentre);
    close(Math.hypot(c[0], c[1]), 0, 1e-9, "the disc's centre on the axis");
    close(c[2], f.zb, 1e-7, "at the far end");
    expect(Array.from(pt(m.normal, m.capCentre))).toEqual([0, 0, 1]);
    const onAxis = Array.from({ length: m.position.length / 3 }, (_, v) => pt(m.position, v)).filter((p) => Math.hypot(p[0], p[1]) < 1e-9);
    expect(onAxis.length, "one vertex on the axis: the far disc's").toBe(1);
    // triangles: the wall's quads and the disc's fan, every index a vertex
    expect(m.index.length).toBe(6 * SLEEVE_RADIAL * (m.rings.length - 1) + 3 * SLEEVE_RADIAL);
    expect(Math.max(...m.index)).toBeLessThan(m.position.length / 3);
  });

  it("the wall's normals point out of it, tilted by the folds' slope", () => {
    const f = at(0.5);
    const plan = foldPlan(L0 - f.length, f.radius, f.reach);
    expect(plan.count).toBeGreaterThan(0);
    const m = sleeveMesh(f, plan);
    for (const r of m.rings) {
      const p = pt(m.position, r.start);
      const n = pt(m.normal, r.start);
      close(Math.hypot(...n), 1, 1e-6, "unit");
      expect(n[0] * p[0] + n[1] * p[1], "outward").toBeGreaterThan(0);
    }
  });
});

describe("the fibre helices", () => {
  it("each turns by the frame's turn, so its pitch is the reach over the twist's turns", () => {
    for (const t of [0, 0.3, 0.5, 1]) {
      const f = at(t);
      for (let i = 0; i < FIBRES; i++) {
        const fb = fibre(f, NO_FOLDS, i);
        close(fibreTurn(fb, f.centre, f.u), f.turn, 1e-5, `fibre ${i} at ${t}`);
      }
      close(pitchOf(f), (TAU * Math.abs(f.reach)) / Math.abs(f.theta), 1e-9, `pitch at ${t}`);
    }
  });

  it("the fibres start a FIBRES-th of a turn apart, on the wall", () => {
    const f = at(1);
    for (let i = 0; i < FIBRES; i++) {
      const p = pt(fibre(f, NO_FOLDS, i), 0);
      const a = Math.atan2(p[1], p[0]) - Math.atan2(f.e1[1], f.e1[0]);
      close(Math.abs(Math.atan2(Math.sin(a - (TAU * i) / FIBRES), Math.cos(a - (TAU * i) / FIBRES))), 0, 1e-6, `fibre ${i}`);
      close(Math.hypot(p[0], p[1]), tw.radius, 1e-7, `fibre ${i} on the wall`);
    }
  });

  it("stowed nearly circumferential, untwisted straight", () => {
    // stowed: five turns over the 50 mm reach, each fibre's slope off the
    // ring's plane atan(pitch / (2 pi r)) under 15 degrees
    const stowed = at(0);
    expect(Math.atan(pitchOf(stowed) / (TAU * tw.radius))).toBeLessThan((15 * Math.PI) / 180);
    // untwisted: the ring turned back 5 turns; each fibre a straight line
    // parallel to the axis
    const straight = sleeveAt(info, nodes, poses(-TAU * tw.turns, 0.2), 0, Math.hypot(S0 + 0.2, 0))!;
    expect(pitchOf(straight)).toBe(Infinity);
    const fb = fibre(straight, NO_FOLDS, 3);
    const a = pt(fb, 0);
    for (let k = 0; k < fb.length / 3; k++) {
      const p = pt(fb, k);
      close(Math.hypot(p[0] - a[0], p[1] - a[1]), 0, 1e-7, `point ${k} over the first`);
    }
  });
});

describe("the folds (foldPlan)", () => {
  it("none where the helix is not shorter than the rest length", () => {
    expect(foldPlan(0, tw.radius, S0)).toEqual(NO_FOLDS);
    expect(foldPlan(-1e-3, tw.radius, S0)).toEqual(NO_FOLDS);
    expect(foldPlan(NaN, tw.radius, S0)).toEqual(NO_FOLDS);
    expect(foldPlan(1e-3, tw.radius, 0)).toEqual(NO_FOLDS);
  });

  it("a fold's extra length is its meridian's, rising with its height", () => {
    // a small ridge: sqrt(1 + h'^2) - 1 ~ h'^2 / 2, h' = (pi A / lambda)
    // sin(...), so the extra is (pi A / lambda)^2 lambda / 4
    const lam = 0.01;
    const A = 1e-4;
    close(foldExtra(A, lam), ((Math.PI * A) / lam) ** 2 * (lam / 4), 1e-3 * ((Math.PI * A) / lam) ** 2 * (lam / 4), "small fold");
    let prev = 0;
    for (const a of [1e-4, 1e-3, 5e-3, 1e-2, 3e-2]) {
      const e = foldExtra(a, lam);
      expect(e).toBeGreaterThan(prev);
      prev = e;
    }
  });

  it("over the stroke's slack window the folds fill the segment's own span, the drawn wall longer than it by the slack (rung K.8: 1.9.0's gathering at the ring's end removed)", () => {
    // the window: where the helix sqrt(S^2 + (r theta)^2) is under L0
    let seen = 0;
    for (let k = 0; k <= 100; k++) {
      const t = k / 100;
      const f = at(t);
      const d = L0 - f.length;
      const plan = foldPlan(d, f.radius, f.reach);
      if (!(d > 0)) {
        expect(plan.count, `no folds at ${t}`).toBe(0);
        continue;
      }
      seen++;
      expect(plan.count).toBeGreaterThan(0);
      // the zone is the whole span, its folds about FOLD_WAVELENGTH_RADII
      // radii each, stretched to fill it
      const S = Math.abs(f.reach);
      close(plan.zone, S, 1e-15 * S, "the zone is the span");
      expect(plan.count).toBe(Math.max(1, Math.round(S / (FOLD_WAVELENGTH_RADII * f.radius))));
      close(plan.wavelength * plan.count, S, 1e-12 * S, "the folds fill the span");
      // the meridian of the wall as drawn, integrated finely, less the zone
      const N = 20000;
      let arc = 0;
      for (let i = 0; i < N; i++) {
        const z0 = (plan.zone * i) / N;
        const z1 = (plan.zone * (i + 1)) / N;
        arc += Math.hypot(z1 - z0, wallRadius(z1, f.radius, plan) - wallRadius(z0, f.radius, plan));
      }
      close(arc - plan.zone, d, 1e-4 * d, `the folds' extra length at ${t}`);
      // every ring follows the folds, from end to end of the span, and the
      // sections at its two ends are the plain wall's
      const m = sleeveMesh(f, plan);
      expect(m.rings.length).toBe(plan.count * FOLD_RINGS + 1);
      for (const r of m.rings.slice(1, -1)) close(r.radius, tw.radius + foldHeight(r.z % plan.wavelength, plan.amplitude, plan.wavelength), 1e-12, "ring radius");
      expect(Math.max(...m.rings.map((r) => r.radius))).toBeGreaterThan(tw.radius);
      expect(m.rings[0]!.radius).toBe(tw.radius);
      expect(m.rings[m.rings.length - 1]!.radius).toBe(tw.radius);
      // a fibre rides over the folds
      const fb = fibre(f, plan, 0);
      let high = 0;
      for (let q = 0; q < fb.length / 3; q++) high = Math.max(high, Math.hypot(fb[3 * q]!, fb[3 * q + 1]!));
      // sampled at FOLD_RINGS points a fold or more, its crest is missed by
      // at most A (1 - cos(pi / FOLD_RINGS)) / 2
      close(high, tw.radius + plan.amplitude, (plan.amplitude * (1 - Math.cos(Math.PI / FOLD_RINGS))) / 2 + 1e-7, "the fibre's highest over a fold");
    }
    expect(seen, "the stroke has a slack window").toBeGreaterThan(10);
  });

  it("the stations: both ends and FOLD_RINGS a fold, rising, the folds filling the span", () => {
    const plan = foldPlan(5e-3, tw.radius, 0.2);
    const st = ringStations(0.2, plan);
    expect(st[0]).toBe(0);
    expect(st[st.length - 1]).toBe(0.2);
    expect(st.length).toBe(plan.count * FOLD_RINGS + 1);
    for (let k = 1; k < st.length; k++) expect(st[k]!).toBeGreaterThan(st[k - 1]!);
    expect(ringStations(0.2, NO_FOLDS)).toEqual([0, 0.2]);
  });

  it("a reach shorter than a fold takes one fold as long as the reach", () => {
    const plan = foldPlan(1e-3, tw.radius, tw.radius / 2);
    expect(plan.count).toBe(1);
    close(plan.wavelength, tw.radius / 2, 1e-15, "wavelength");
    close(plan.count * foldExtra(plan.amplitude, plan.wavelength), 1e-3, 1e-9, "extra");
  });
});

describe("the colours", () => {
  for (const theme of ["dark", "light"] as const) {
    const p = PALETTES[theme];
    it(`${theme}: slack in the slack colour, loaded on the ramp at its stretch, a scene alone and "by scene" in the cord's`, () => {
      const top = stretchTop(info);
      expect(top).toEqual({ top: STRETCH_TOP, from: "viewer" });
      expect(sleeveColour(info, 0.95, "tension", false, p)).toEqual({ colour: p.slack, source: "stretch", fraction: null, slack: true });
      expect(sleeveColour(info, 1, "tension", false, p).slack).toBe(true);
      expect(sleeveColour(info, null, "tension", false, p).slack).toBe(true);
      const mid = 1 + (STRETCH_TOP - 1) / 2;
      expect(sleeveColour(info, mid, "tension", false, p)).toEqual({ colour: rampAt(p.ramp, 0.5), source: "stretch", fraction: 0.5, slack: false });
      expect(sleeveColour(info, 9, "tension", false, p).colour).toBe(p.ramp[p.ramp.length - 1]!.toLowerCase());
      // the ramp's ends are its own colours
      expect(rampAt(p.ramp, 0)).toBe(p.ramp[0]!.toLowerCase());
      // a declared max_stretch is the ramp's top
      const capped = { ...info, max_stretch: 1.2 };
      expect(stretchTop(capped)).toEqual({ top: 1.2, from: "scene" });
      close(sleeveColour(capped, 1.1, "tension", false, p).fraction!, 0.5, 1e-12, "fraction");
      // a scene alone, and the View's "by scene": the cord's colour, the
      // route's grey where it has none
      expect(sleeveColour(info, 1.06, "tension", true, p)).toEqual({ colour: p.route, source: "route", fraction: null, slack: false });
      expect(sleeveColour({ ...info, color: "#3366ff" }, 1.06, "tension", true, p).colour).toBe("#3366ff");
      expect(sleeveColour({ ...info, color: "#3366ff" }, 1.06, "scene", false, p).source).toBe("scene");
      expect(stretchWords(info, sleeveColour(info, mid, "tension", false, p))).toMatch(/the viewer's/);
    });

    it(`${theme}: a colour the cord's row was given for the session (rung AH.7) over the stretch's, the scene's and the route's`, () => {
      const hex = "#13a5c7";
      const want = { colour: hex, source: "session", fraction: null, slack: false };
      // loaded, slack, a scene alone, by the scene with a colour of its own
      expect(sleeveColour(info, 1 + (STRETCH_TOP - 1) / 2, "tension", false, p, hex)).toEqual(want);
      expect(sleeveColour(info, 0.95, "tension", false, p, hex)).toEqual(want);
      expect(sleeveColour(info, 1.06, "tension", true, p, hex)).toEqual(want);
      expect(sleeveColour({ ...info, color: "#3366ff" }, 1.06, "scene", false, p, hex)).toEqual(want);
      // none chosen: the rule as before
      expect(sleeveColour(info, 0.95, "tension", false, p, null)).toEqual(sleeveColour(info, 0.95, "tension", false, p));
    });

    it(`${theme}: the fibres stand off every colour the sleeve takes, as the wall is lit`, () => {
      // the wall is Phong-lit, the fibres unlit lines: what the eye
      // compares is the fibre against the wall lit darkest, at its middle
      // and brightest (the first attempt held the unlit colour, and the
      // dark slack's fibres were ΔE 10 off its lit middle)
      const colours = [p.slack, p.route, ...p.ramp, rampAt(p.ramp, 0.5), "#3366ff"];
      for (const c of colours) {
        for (const f of litFactors()) expect(deltaE(fibreColour(c), lit(c, f)), `fibres on ${c} lit ${f}`).toBeGreaterThanOrEqual(MIN_DELTA_E);
      }
      expect(fibreColour(PALETTES.dark.slack), "the dark slack's lit teal takes white fibres").toBe(FIBRE_LIGHT);
    });
  }

  it("the fibres stand MIN_DELTA_E off every colour of the spread, over the whole lit range", () => {
    let least = Infinity;
    let on = "";
    for (const c of colourSpread()) {
      const fc = fibreColour(c);
      expect([FIBRE_LIGHT, FIBRE_DARK]).toContain(fc);
      for (const f of litFactors()) {
        const d = deltaE(fc, lit(c, f));
        if (d < least) [least, on] = [d, c];
      }
    }
    expect(least, `the least, on ${on}`).toBeGreaterThanOrEqual(MIN_DELTA_E);
  });
});

describe("the tooltip (twistTip)", () => {
  const fmt = (m: number): string => `${(m * 1000).toFixed(1)} mm`;
  it("names the cord, the segment's bodies, its stretch and its twist", () => {
    const f = at(1);
    const t = twistTip(info, f, fmt);
    expect(t.name).toBe(cord.name);
    expect(t.lines[0]).toContain("Ring to Tip");
    expect(t.lines[1]).toMatch(/^stretch 1\.\d+: length/);
    expect(t.lines[2]).toMatch(/^twist 0\.225 turns \(1\.42 rad\), pitch/);
  });
  it("in the slack window, its slack and that the folds are drawn over its span", () => {
    const f = { ...at(0.5) };
    f.slack = L0 - f.length;
    const t = twistTip(info, f, fmt);
    expect(t.lines[1]).toMatch(/^slack by .* mm: length .*; drawn as folds over its span$/);
  });
});

describe("ui/README.md's words for the twisted tube", () => {
  // the numbers the README quotes come from this module's constants: a
  // change to one fails here until the words follow it
  const text = fs.readFileSync(path.join(REPO, "ui", "README.md"), "utf8").replace(/\s+/g, " ");
  const WORDS = ["", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve"];
  it("states the fibres' count, the viewer's stretch top and the folds' length as the code has them", () => {
    expect(text).toContain(`${WORDS[FIBRES]} fibres run on its wall`);
    expect(text).toContain(`or up to ${STRETCH_TOP} (the viewer's)`);
    expect(FOLD_WAVELENGTH_RADII, "the README says a fold is about the sleeve's radius long").toBe(1);
    expect(text).toContain("round ridges of the wall about the sleeve's radius long, as many as fit the span");
  });
  // rung J.7: the peer surfaces' words held to the code that makes them
  it("names the cage, the plot's quantities and the event as the code has them", () => {
    expect(text).toContain(`rings at both ends and between, ${WORDS[MARK_CAGE_LINES]!.toLowerCase()} lines along it`);
    expect(MARK_CAGE_RINGS, "the README's rings: both ends and one between").toBe(3);
    const opts = quantityOptions([], [{ name: "sleeve" }], null, null, [{ name: "sleeve:0", cable: "sleeve" }]);
    for (const k of ["twist_angle:0", "twist_length:0"]) expect(text).toContain(`"${opts.find((o) => o.key === k)!.label}"`);
    const e = { kind: "twist_slack", where: "sleeve/Ring", values: { segment: 0 } };
    expect(text).toContain(`("${eventSentence(e)}", then its length, rest and slack)`);
  });
  it("says what the colour is past the ramp's top and what the fibres are, as the code does", () => {
    // the first attempt said "the brightest past it", false on the light
    // ramp (#f08c00 to #4a0a2c, darkest at its top): sleeveColour clamps to
    // the ramp's last colour in both themes
    expect(text).toContain("the ramp's last colour past it");
    expect(text).not.toContain("the brightest past it");
    for (const p of Object.values(PALETTES)) expect(sleeveColour({ color: null, max_stretch: null }, STRETCH_TOP * 4, "tension", false, p).colour).toBe(p.ramp[p.ramp.length - 1]!.toLowerCase());
    expect(text).toContain("The fibres are white or black, whichever stands further from the tube as it is lit.");
    expect([FIBRE_LIGHT, FIBRE_DARK]).toEqual(["#ffffff", "#000000"]);
  });
  it("states that the folds' shape is a drawing, their span and slack the run's, and no longer gathers them (rung K.8)", () => {
    expect(text).toContain("**Each segment's slack is drawn in its own span.**");
    expect(text).toContain("**the folds' shape is a drawing**");
    // 1.9.0's convention, gone from the words as from the code (foldPlan's
    // zone is the span: "over the stroke's slack window", above)
    expect(text).not.toContain("gathered at the first");
    expect(text).not.toContain("the folds' place and shape are the viewer's convention");
  });
});

// Rung J.7 (1.9.0): the legend says the tube's stretch scale beside the
// cables' tension, the colours the view draws (sleeveColour) at its ends.
describe("the legend's stretch scale (stretchLegend)", () => {
  for (const [name, p] of Object.entries(PALETTES)) {
    it(`runs the theme's ramp from no stretch to the top, slack in its colour, ${name}`, () => {
      const l = stretchLegend([info], p)!;
      expect(l.title).toBe("Twisted segment stretch");
      // the bar's ends are the colours a sleeve is drawn in at a stretch of
      // just over 1 and at the top (sleeveColour), the ramp's ends
      expect(l.gradient.startsWith(`linear-gradient(to right, ${p.ramp[0]} 0.000%`)).toBe(true);
      expect(l.gradient.endsWith(`${p.ramp[p.ramp.length - 1]} 100.000%)`)).toBe(true);
      expect(sleeveColour(info, STRETCH_TOP, "tension", false, p).colour).toBe(rampAt(p.ramp, 1));
      expect(l.ticks).toEqual(["1", String((1 + STRETCH_TOP) / 2), `top ${STRETCH_TOP}`]);
      expect(l.means).toContain("the viewer's");
      expect(l.slackColour).toBe(p.slack);
      expect(sleeveColour(info, 0.99, "tension", false, p).colour).toBe(l.slackColour);
    });
  }
  it("names the scene's max_stretch as its top, each one's where they differ, and is none for a run with none", () => {
    const own = stretchLegend([{ ...info, max_stretch: 1.3 }], PALETTES.dark)!;
    expect(own.ticks[2]).toBe("top 1.3");
    expect(own.means).toContain("the scene's max_stretch");
    const two = stretchLegend([{ ...info, max_stretch: 1.3 }, { ...info, cable: "other" }], PALETTES.dark)!;
    expect(two.means).toBe(`length over rest length, to each one's top: ${info.cable} 1.3 (max_stretch), other ${STRETCH_TOP} (the viewer's)`);
    expect(stretchLegend([], PALETTES.dark)).toBeNull();
  });
});

// Rung J.7: a marked tube's cage (the selection's, the event's), lines
// round the wall as a selected body's box is.
describe("a marked tube's cage (markCage, twistMarkOn)", () => {
  const a = at(0.5);
  const r = 1.2 * (a.radius + foldPlan(a.slack, a.radius, a.reach).amplitude);
  const cage = markCage(a, r);
  it("rings at both tie points' places and between, lines along the axis between them, every point at the radius", () => {
    expect(cage.length).toBe(6 * (MARK_CAGE_RINGS * MARK_CAGE_RING_POINTS + MARK_CAGE_LINES));
    const zs = new Set<number>();
    for (let k = 0; k < cage.length; k += 3) {
      const d: V3 = [cage[k]! - a.centre[0], cage[k + 1]! - a.centre[1], cage[k + 2]! - a.centre[2]];
      const z = d[0] * a.u[0] + d[1] * a.u[1] + d[2] * a.u[2];
      const rho = Math.hypot(d[0] - z * a.u[0], d[1] - z * a.u[1], d[2] - z * a.u[2]);
      expect(rho).toBeCloseTo(r, 12);
      zs.add(Math.round(z * 1e9));
    }
    // the ends and the middle, nothing past either tie point
    expect([...zs].sort((x, y) => x - y)).toEqual([a.za, (a.za + a.zb) / 2, a.zb].map((z) => Math.round(z * 1e9)));
  });
  for (const [name, p] of Object.entries(PALETTES)) {
    it(`shows on every colour a tube is drawn in, the selection's and the event's, ${name}`, () => {
      // the tube's colours: the slack's, the ramp's and the spread's (a scene's own)
      for (const tube of [p.slack, ...p.ramp, ...colourSpread()]) {
        for (const which of ["selection", "event"] as const) {
          const m = twistMarkOn(p, which, tube);
          expect(m.opacity).toBe(1);
          expect(lineMarkHolds(p, m, which === "selection" ? p.selection : p.eventMark, tube, "tube"), `${which} on ${tube}`).toBe(true);
        }
      }
    });
  }
});
