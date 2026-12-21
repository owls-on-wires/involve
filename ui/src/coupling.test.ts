// coupling.ts (rung U.7, 1.12.0): the pitch circles and lines laid on
// their bodies and turned with them, the radii drawn where the scene
// gives none (and the words saying whose), the band state, and the words
// of the tooltip and the row.  The geometry is the ladder's own
// (tests/cases/coupling_train and coupling_rack, read from there), each
// coupling as `/api/nodes?couplings=1` answers it (ui/e2e/coupling.spec.ts
// holds the drawing against the server's answer and the run's poses).
import { readFileSync } from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import {
  CIRCLE_POINTS,
  DEFAULT_PITCH_SCENE_FRACTION,
  RACK_TICKS,
  RACK_TURNS,
  TICK_FRACTION,
  bandState,
  bandWords,
  couplingShape,
  couplingTip,
  couplingWords,
  couplingsOf,
  decodeCouplings,
  dirIn,
  fmtCouplingD,
  meshPoint,
  pitchRadii,
  radiiWords,
  ratioWords,
  rotate,
  sideAt,
  type CouplingInfo,
} from "./coupling";
import type { BodyPose } from "./rope";
import { COUPLING_PX } from "./viewer";
import { endAt } from "./spring";
import type { V3 } from "./spring";

const ladder = (name: string): { bodies: { name: string; kind: string; position?: V3; axis?: V3 }[]; couplings: Record<string, unknown>[] } =>
  JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", name, "scene.json"), "utf8"));

/** A scene's couplings as the server answers them: the pitch point at the
 *  body's own origin (each ladder body's pitch circle is centred on its
 *  axis through its position: the U.6 answers printed in this rung's
 *  notes), the ratio as given (the train's second by its radii, below). */
function answered(name: string, ratios: Record<string, number> = {}): { info: CouplingInfo[]; lay: (i: number) => BodyPose | null; scene: ReturnType<typeof ladder> } {
  const scene = ladder(name);
  const names = scene.bodies.map((b) => b.name);
  const joint = (n: string): "hinge" | "slide" | null => {
    const k = scene.bodies.find((b) => b.name === n)?.kind;
    return k === "hinge" || k === "slide" ? k : null;
  };
  const axis = (n: string): V3 => scene.bodies.find((b) => b.name === n)?.axis ?? [0, 0, 1];
  const info = couplingsOf({
    couplings: scene.couplings.map((c) => ({
      name: c.name,
      body_a: c.body_a,
      body_a_index: names.indexOf(c.body_a as string),
      joint_a: joint(c.body_a as string),
      body_b: c.body_b,
      body_b_index: names.indexOf(c.body_b as string),
      joint_b: joint(c.body_b as string),
      ratio: (c.ratio as number | undefined) ?? ratios[c.name as string] ?? null,
      efficiency: c.efficiency ?? 1,
      backlash: c.backlash ?? 0,
      pitch_radius_a: c.pitch_radius_a ?? null,
      pitch_radius_b: c.pitch_radius_b ?? null,
      pitch_a: { axis: axis(c.body_a as string), point: [0, 0, 0] },
      pitch_b: { axis: axis(c.body_b as string), point: [0, 0, 0] },
    })),
  });
  const lay = (i: number): BodyPose | null => {
    const b = scene.bodies[i];
    return b ? { X: b.position ?? [0, 0, 0], Q: [0, 0, 0, 1], com: [0, 0, 0] } : null;
  };
  return { info, lay, scene };
}

const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const SIZE = 0.5;
const EPS = 1e-12;

describe("couplingsOf: the answer read", () => {
  it("keeps every well-formed entry and drops one missing its name or bodies", () => {
    const { info } = answered("coupling_train", { second: -0.4 });
    expect(info.map((c) => c.name)).toEqual(["first", "second"]);
    expect(couplingsOf({ couplings: [{ name: 3 }, { name: "x", body_a: "A" }, null] })).toEqual([]);
    expect(couplingsOf({})).toEqual([]);
    expect(couplingsOf(null)).toEqual([]);
  });
  it("reads a null ratio, a missing pitch and a body with no joint as absent, never as zero", () => {
    const [c] = couplingsOf({ couplings: [{ name: "x", body_a: "A", body_b: "B", body_a_index: 1, body_b_index: -1, joint_a: "pin", ratio: null, pitch_a: { axis: [1, 0] } }] });
    expect(c!.ratio).toBeNull();
    expect(c!.pitch_a).toBeNull();
    expect(c!.joint_a).toBeNull();
    expect(c!.body_b_index).toBeNull();
    expect(c!.efficiency).toBe(1);
    expect(c!.backlash).toBe(0);
  });
});

describe("pitchRadii: the radius drawn, and whose", () => {
  const { info, lay, scene } = answered("coupling_train", { second: -0.4 });
  const pos = (n: string): V3 => scene.bodies.find((b) => b.name === n)!.position!;

  it("the scene's radii where it gives them (the train's second)", () => {
    const second = info[1]!;
    const r = pitchRadii(second, lay, SIZE);
    expect(r.a).toEqual({ radius: second.pitch_radius_a, from: "scene" });
    expect(r.b).toEqual({ radius: second.pitch_radius_b, from: "scene" });
    // they meet: the scene's radii sum to the centre distance (the design
    // check's rule, ruling 2 (a))
    expect(r.a!.radius + r.b!.radius).toBeCloseTo(dist(pos("B"), pos("C")), 12);
  });

  it("a typed ratio between two hinges: the centre distance split by it, an external mesh", () => {
    const first = info[0]!;
    const r = pitchRadii(first, lay, SIZE);
    const c = dist(pos("A"), pos("B"));
    expect(r.a!.from).toBe("centres");
    expect(r.b!.from).toBe("centres");
    expect(r.a!.radius + r.b!.radius).toBeCloseTo(c, 15);
    // B turns ratio of A: r_a = ratio r_b
    expect(r.a!.radius / r.b!.radius).toBeCloseTo(first.ratio!, 15);
  });

  it("one radius given: the other by the ratio", () => {
    const first = { ...info[0]!, pitch_radius_a: 0.004 };
    const r = pitchRadii(first, lay, SIZE);
    expect(r.a).toEqual({ radius: 0.004, from: "scene" });
    expect(r.b!.from).toBe("ratio");
    expect(r.b!.radius).toBeCloseTo(0.004 / first.ratio!, 15);
    const back = pitchRadii({ ...info[0]!, pitch_radius_b: 0.02 }, lay, SIZE);
    expect(back.a!.radius).toBeCloseTo(0.02 * info[0]!.ratio!, 15);
  });

  it("two gears on one axis: the viewer's radius, the other by the ratio", () => {
    const first = info[0]!;
    const same = (i: number): BodyPose | null => ({ ...lay(i)!, X: pos("A") });
    const r = pitchRadii(first, same, SIZE);
    expect(r.b).toEqual({ radius: DEFAULT_PITCH_SCENE_FRACTION * SIZE, from: "viewer" });
    expect(r.a!.radius).toBeCloseTo(DEFAULT_PITCH_SCENE_FRACTION * SIZE * first.ratio!, 15);
  });

  it("a rack's pinion: the scene's radius, or the typed ratio itself (m a radian), or its inverse written slide first", () => {
    const rack = answered("coupling_rack", { mesh: -0.01 });
    const mesh = rack.info[0]!;
    expect(mesh.joint_b).toBe("slide");
    expect(pitchRadii(mesh, rack.lay, SIZE)).toEqual({ a: { radius: mesh.pitch_radius_a, from: "scene" }, b: null });
    const typed = { ...mesh, pitch_radius_a: null, ratio: -0.02 };
    expect(pitchRadii(typed, rack.lay, SIZE).a).toEqual({ radius: 0.02, from: "ratio" });
    const flipped: CouplingInfo = { ...typed, body_a: mesh.body_b, body_a_index: mesh.body_b_index, joint_a: "slide", pitch_a: mesh.pitch_b, body_b: mesh.body_a, body_b_index: mesh.body_a_index, joint_b: "hinge", pitch_b: mesh.pitch_a, ratio: -50 };
    const fr = pitchRadii(flipped, rack.lay, SIZE);
    expect(fr.a).toBeNull();
    expect(fr.b!.radius).toBeCloseTo(0.02, 15);
  });

  it("says whose the radii are", () => {
    const mm = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;
    expect(radiiWords(pitchRadii(info[1]!, lay, SIZE), mm)).toBe("pitch radii 10 mm and 25 mm, the scene's");
    expect(radiiWords(pitchRadii(info[0]!, lay, SIZE), mm)).toBe("pitch radii drawn 10 mm and 20 mm, from the centre distance and the ratio: the scene gives none");
    expect(radiiWords({ a: null, b: null }, mm)).toBeNull();
  });
});

describe("couplingShape: the circles and lines laid on their bodies", () => {
  const { info, lay, scene } = answered("coupling_train", { second: -0.4 });
  const pos = (n: string): V3 => scene.bodies.find((b) => b.name === n)!.position!;

  it("each hinge a closed pitch circle of its radius across its axis, and a spoke toward the other at the lay", () => {
    const c = info[1]!;
    const r = pitchRadii(c, lay, SIZE);
    const sides = couplingShape(c, r, lay, SIZE);
    expect(sides.map((s) => s.kind)).toEqual(["circle", "circle"]);
    sides.forEach((s, k) => {
      const radius = (k === 0 ? r.a : r.b)!.radius;
      const [ring, spoke] = s.lines;
      expect(ring!.length).toBe(CIRCLE_POINTS + 1);
      expect(dist(ring![0]!, ring![CIRCLE_POINTS]!)).toBeLessThan(EPS);
      for (const p of ring!) {
        expect(Math.hypot(p[1], p[2])).toBeCloseTo(radius, 15); // about the x axis through its point
        expect(Math.abs(p[0])).toBeLessThan(EPS); // across the axis
      }
      expect(spoke![0]).toEqual([0, 0, 0]);
      expect(dist(spoke![0]!, spoke![1]!)).toBeCloseTo(radius, 15);
    });
    // the spokes point at one another at the lay (B at +y of A, C at +y of B)
    expect(sides[0]!.lines[1]![1]![1]).toBeGreaterThan(0);
    expect(sides[1]!.lines[1]![1]![1]).toBeLessThan(0);
    // and the circles touch: a's rim point toward b is b's rim point toward a
    const tipA = sideAt(sides[0]!, lay(c.body_a_index!))[1]![1]!;
    const tipB = sideAt(sides[1]!, lay(c.body_b_index!))[1]![1]!;
    expect(dist(tipA, tipB)).toBeLessThan(1e-15);
    expect(dist(tipA, meshPoint(c, r, lay)!)).toBeLessThan(1e-15);
    expect(meshPoint(c, r, lay)![1]).toBeCloseTo(pos("B")[1] + c.pitch_radius_a!, 15);
  });

  it("turns with its body: the centre stays, the spoke turns by the body's own angle", () => {
    const c = info[1]!;
    const r = pitchRadii(c, lay, SIZE);
    const [a] = couplingShape(c, r, lay, SIZE);
    const th = 0.7;
    const q: [number, number, number, number] = [Math.sin(th / 2), 0, 0, Math.cos(th / 2)]; // about x, the hinge's axis
    const turned: BodyPose = { ...lay(c.body_a_index!)!, Q: q };
    const before = sideAt(a!, lay(c.body_a_index!));
    const after = sideAt(a!, turned);
    expect(dist(before[1]![0]!, after[1]![0]!)).toBeLessThan(EPS); // the centre
    const u = (s: V3[][]): V3 => {
      const [p0, p1] = s[1]!;
      return [p1![0] - p0![0], p1![1] - p0![1], p1![2] - p0![2]];
    };
    const [b0, b1] = [u(before), u(after)];
    const cos = (b0[0] * b1[0] + b0[1] * b1[1] + b0[2] * b1[2]) / (Math.hypot(...b0) * Math.hypot(...b1));
    expect(Math.acos(Math.min(1, cos))).toBeCloseTo(th, 12);
  });

  it("a rack: its pitch line RACK_TURNS turns of its pinion long, ticked across toward the pinion", () => {
    const rack = answered("coupling_rack", { mesh: -0.01 });
    const c = rack.info[0]!;
    const r = pitchRadii(c, rack.lay, SIZE);
    const sides = couplingShape(c, r, rack.lay, SIZE);
    expect(sides.map((s) => s.kind)).toEqual(["circle", "line"]);
    const line = sides[1]!;
    expect(line.lines.length).toBe(1 + RACK_TICKS);
    const [p0, p1] = line.lines[0]!;
    expect(dist(p0!, p1!)).toBeCloseTo(RACK_TURNS * 2 * Math.PI * r.a!.radius, 15);
    for (const t of line.lines.slice(1)) expect(dist(t[0]!, t[1]!)).toBeCloseTo(TICK_FRACTION * r.a!.radius, 15);
    // the rack slides with its body: every point moved by its travel
    const slid: BodyPose = { ...rack.lay(c.body_b_index!)!, X: [0.05, 0, 0] };
    const base = rack.lay(c.body_b_index!)!.X;
    const moved = sideAt(line, slid)[0]![0]!;
    const was = sideAt(line, rack.lay(c.body_b_index!))[0]![0]!;
    expect(dist(moved, [was[0] + 0.05 - base[0], was[1] - base[1], was[2] - base[2]])).toBeLessThan(EPS);
  });

  it("draws nothing of a side with no body, joint or pitch", () => {
    const c = { ...info[0]!, pitch_b: null };
    const sides = couplingShape(c, pitchRadii(c, lay, SIZE), lay, SIZE);
    expect(sides.map((s) => s.body)).toEqual([c.body_a_index]);
    expect(meshPoint(c, pitchRadii(c, lay, SIZE), lay)).toBeNull();
  });

  it("rotate and its inverse are one another's undoing", () => {
    const q: [number, number, number, number] = [0.1, -0.3, 0.2, Math.sqrt(1 - 0.14)];
    const v: V3 = [0.3, -1.2, 2];
    const back = rotate(q, rotate(q, v), true);
    expect(dist(back, v)).toBeLessThan(1e-14);
    expect(dirIn(v, null)).toEqual(v);
  });
});

describe("the band state and the words", () => {
  const deg = (v: number): string => `${Number(((v * 180) / Math.PI).toPrecision(3))} deg`;
  const mm = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;
  const N = (n: number): string => `${Number(n.toPrecision(3))} N`;
  const Nm = (n: number): string => `${Number(n.toPrecision(3))} N m`;

  it("meshed with no backlash; in the band where the row is open (force 0); else the edge d names", () => {
    expect(bandState(0, 1, 0)).toBe("meshed");
    expect(bandState(0, null, null)).toBe("meshed");
    expect(bandState(0.05, 0, 0.01)).toBe("in the band");
    expect(bandState(0.05, -0.002, 0.025)).toBe("at the upper edge");
    expect(bandState(0.05, 0.002, -0.025)).toBe("at the lower edge");
    expect(bandState(0.05, null, 0.01)).toBeNull();
    expect(bandState(0.05, NaN, 0.01)).toBeNull();
    expect(bandWords(null, 0.05, deg)).toBe("backlash 2.86 deg");
    expect(bandWords("in the band", 0.05, deg)).toBe("in its backlash of 2.86 deg: the teeth apart, nothing carried");
    expect(bandWords("at the upper edge", 0.05, deg)).toBe("at the upper edge of its backlash of 2.86 deg: the teeth touching");
  });

  it("the ratio: a number between hinges, a length a radian for a rack, its inverse written slide first", () => {
    expect(ratioWords({ ratio: 0.5, joint_a: "hinge", joint_b: "hinge" }, mm)).toBe("ratio 0.5");
    expect(ratioWords({ ratio: -0.39999999999999997, joint_a: "hinge", joint_b: "hinge" }, mm)).toBe("ratio -0.4");
    expect(ratioWords({ ratio: 0.01, joint_a: "hinge", joint_b: "slide" }, mm)).toBe("ratio 10 mm a radian");
    expect(ratioWords({ ratio: -100, joint_a: "slide", joint_b: "hinge" }, mm)).toBe("ratio -100 rad a metre");
    expect(ratioWords({ ratio: null, joint_a: "hinge", joint_b: "hinge" }, mm)).toBe("ratio from the pitch radii");
  });

  it("the tooltip names its bodies, ratio, efficiency, what it carries (a torque or a force) and its band state", () => {
    const { info, lay } = answered("coupling_train", { second: -0.4 });
    const fmt = { length: mm, force: N, torque: Nm, d: deg };
    const t = couplingTip(info[0]!, { force: 0.0126, d: 0 }, fmt, pitchRadii(info[0]!, lay, SIZE));
    expect(t.name).toBe("first");
    expect(t.lines).toEqual(["coupling, A to B, ratio 0.5, efficiency 95 %", "torque 0.0126 N m on B", "meshed, no backlash", "pitch radii drawn 10 mm and 20 mm, from the centre distance and the ratio: the scene gives none"]);
    const rack = answered("coupling_rack", { mesh: -0.01 }).info[0]!;
    expect(couplingTip({ ...rack, backlash: 0.002 }, { force: 0, d: 0.0004 }, fmt).lines).toEqual([`coupling, ${rack.body_a} to ${rack.body_b}, ratio -10 mm a radian, efficiency 100 %`, `force 0 N on ${rack.body_b}`, "in its backlash of 0.115 deg: the teeth apart, nothing carried"]);
    // a scene alone: no frame's numbers
    expect(couplingTip(info[0]!, null, fmt).lines).toEqual(["coupling, A to B, ratio 0.5, efficiency 95 %", "meshed, no backlash"]);
  });

  it("the row: its ratio beside its name, its bodies, joints, efficiency and backlash in its title", () => {
    const { info } = answered("coupling_train", { second: -0.4 });
    expect(couplingWords(info[0]!, mm, deg)).toEqual({ detail: "ratio 0.5", title: "first: coupling from A (hinge) to B (hinge), ratio 0.5, efficiency 95 %, no backlash" });
    expect(couplingWords({ ...info[0]!, backlash: 0.05 }, mm, deg).title).toContain("backlash 2.86 deg");
  });

  it("d in the driven body's unit: degrees to three figures on a hinge, the settings' length on a slide (rung U.8)", () => {
    const gear = answered("coupling_train", { second: -0.4 }).info[0]!;
    const rack = answered("coupling_rack", { mesh: -0.01 }).info[0]!;
    expect([gear.joint_b, rack.joint_b]).toEqual(["hinge", "slide"]);
    expect(fmtCouplingD(gear, mm)(0.05)).toBe("2.86 deg");
    expect(fmtCouplingD(gear, mm)(-Math.PI)).toBe("-180 deg");
    expect(fmtCouplingD(gear, mm)(0)).toBe("0 deg");
    expect(fmtCouplingD(rack, mm)(0.0125)).toBe("12.5 mm");
    // the row's backlash through it, as main.ts wires it
    expect(couplingWords({ ...gear, backlash: 0.05 }, mm, fmtCouplingD(gear, mm)).title).toContain("backlash 2.86 deg");
  });
});

describe("decodeCouplings: the series a frame at a time", () => {
  it("reads each coupling's force, d and loss, NaN for a gap, null for no list", () => {
    const j = { count: 2, couplings: [{ name: "first", force: [0, 0.5], d: [0, null], loss: [0, 1e-4] }, { name: "second", force: [1], d: "x", loss: [0, 2] }] };
    const s = decodeCouplings(j)!;
    expect(s.names).toEqual(["first", "second"]);
    expect(s.frames[1]!.force).toEqual([0.5, NaN]);
    expect(s.frames[1]!.d).toEqual([NaN, NaN]);
    expect(s.frames[1]!.loss).toEqual([1e-4, 2]);
    expect(decodeCouplings({ count: 1 })).toBeNull();
    expect(decodeCouplings(null)).toBeNull();
  });
});

// The viewer's guide (ui/README.md, copied to docs/viewer.md) says what is
// drawn; its numbers are these constants' (ground rule 9), so a change to
// one fails here until the words follow (rung U.7's block, restored at U.8
// with the paragraph, U.7's verifier's note 2).
describe("the guide's coupling sentences", () => {
  const text = readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  it("states the rack's length and ticks, the lines' width and the viewer's radius from the constants", () => {
    expect(text).toContain(`a rack's line is drawn ${RACK_TURNS} ${RACK_TURNS === 1 ? "turn" : "turns"} of its pinion long and carries ${RACK_TICKS} ticks`);
    expect(text).toContain(`The lines are ${COUPLING_PX} px wide at any zoom`);
    expect(text).toContain(`two gears on one axis at ${DEFAULT_PITCH_SCENE_FRACTION * 100} % of the scene's size`);
  });
  // rung AH.5: the gears' numbers from the constants that draw them
  it("states the teeth's addendum and dedendum and the faces' joining lines from the constants", () => {
    const modules = (n: number): string => (n === 1 ? "one module" : `${n} modules`);
    expect(text).toContain(`each reaching ${modules(gears.ADDENDUM_MODULES)} past the circle and ${modules(gears.DEDENDUM_MODULES)} inside it`);
    expect(text).toContain(`joined by ${gears.GEAR_GENERATORS} lines along it`);
  });
});

// ---- rung AH.5: the gears (the display fields) ------------------------------------

import * as gears from "./coupling";
import { decodeDisplay } from "./api";
import { COUPLING_POSITIONS, SIZES, defaults, layOf, part, recorded } from "./turningcases";
import { couplingColour, PALETTES } from "./theme";

describe("the gears drawn from the scene's display fields (rung AH.5)", () => {
  const mm = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;
  it("draws a coupling without them as before, point for point (the record, a8a50c37's)", () => {
    expect(part(defaults(), "coupling@")).toEqual(part(recorded(), "coupling@"));
    expect(part(defaults(true), "coupling@")).toEqual(part(recorded(), "coupling@"));
    expect(Object.keys(part(recorded(), "coupling@")).length).toBe(SIZES.length);
  });

  // the ladder train's first pair, given its gears: a typed ratio 0.5 with
  // the radii drawn beside it (ruling Q2 (a)), 20 and 40 teeth, a face
  // width, a colour; as /api/nodes?couplings=1&display=1 answers it
  const lay = layOf(COUPLING_POSITIONS);
  const RA = 0.01;
  const RB = 0.02;
  const ZA = 20;
  const ZB = 40;
  const W = 0.006;
  const entry = { name: "first", body_a: "A", body_a_index: 0, joint_a: "hinge", body_b: "B", body_b_index: 1, joint_b: "hinge", ratio: 0.5, efficiency: 0.95, backlash: 0, pitch_radius_a: null, pitch_radius_b: null, pitch_a: { axis: [1, 0, 0], point: [0, 0, 0] }, pitch_b: { axis: [1, 0, 0], point: [0, 0, 0] }, face_width: W, teeth_a: ZA, teeth_b: ZB, drawn_radius_a: RA, drawn_radius_b: RB, color: "#2e8b57" };
  const c = couplingsOf({ couplings: [entry] })[0]!;
  const dist = (p: V3, q: V3): number => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]);

  it("reads the fields into the coupling (api.ts decodeDisplay)", () => {
    expect(c.display).toEqual({ face_width: W, teeth_a: ZA, teeth_b: ZB, radius_a: RA, radius_b: RB, color: "#2e8b57" });
    expect(c.pitch_radius_a).toBeNull();
  });

  it("takes the pitch radii the scene draws beside its typed ratio, the other from the ratio where one is given", () => {
    expect(pitchRadii(c, lay, 0.3)).toEqual({ a: { radius: RA, from: "scene" }, b: { radius: RB, from: "scene" } });
    const one = { ...c, display: { ...c.display!, radius_b: null } };
    expect(pitchRadii(one, lay, 0.3)).toEqual({ a: { radius: RA, from: "scene" }, b: { radius: RA / 0.5, from: "ratio" } });
  });

  it("draws each side as a gear: its circle, spoke and teeth on both faces face_width apart, joined along its axis", () => {
    const radii = pitchRadii(c, lay, 0.3);
    const sides = couplingShape(c, radii, lay, 0.3);
    expect(sides.length).toBe(2);
    for (const [k, side] of sides.entries()) {
      const r = k === 0 ? RA : RB;
      const z = k === 0 ? ZA : ZB;
      const { module, tip, root } = gears.gearCircles(r, z);
      expect(module).toBeCloseTo((2 * RA) / ZA, 15); // one module for the pair
      expect(tip).toBeCloseTo(r + gears.ADDENDUM_MODULES * module, 15);
      expect(root).toBeCloseTo(r - gears.DEDENDUM_MODULES * module, 15);
      // per face: the ring, the spoke, the teeth; then the generators
      expect(side.lines.length).toBe(2 * 3 + gears.GEAR_GENERATORS);
      const centre = (x: number): V3 => [x, 0, 0]; // the pitch point, its axis x
      for (const [f, x] of [-W / 2, W / 2].entries()) {
        const [ring, spoke, teeth] = side.lines.slice(3 * f, 3 * f + 3) as [V3[], V3[], V3[]];
        expect(ring.length).toBe(CIRCLE_POINTS + 1);
        for (const p of ring) {
          expect(p[0]).toBeCloseTo(x, 15);
          expect(dist(p, centre(x))).toBeCloseTo(r, 12);
        }
        expect(dist(spoke[1]!, centre(x))).toBeCloseTo(r, 12);
        expect(teeth.length).toBe(4 * z + 1);
        expect(teeth[teeth.length - 1]).toEqual(teeth[0]);
        // every point of the outline on the tip or the root circle, in the face
        teeth.forEach((p, i) => {
          expect(p[0]).toBeCloseTo(x, 15);
          expect(dist(p, centre(x))).toBeCloseTo(i % 4 === 1 || i % 4 === 2 ? tip : root, 12);
        });
      }
      for (const g of side.lines.slice(6)) {
        expect(g.length).toBe(2);
        expect(g[0]![0]).toBeCloseTo(-W / 2, 15);
        expect(g[1]![0]).toBeCloseTo(W / 2, 15);
        expect(Math.hypot(g[0]![1], g[0]![2])).toBeCloseTo(tip, 12);
      }
    }
  });

  it("meshes the pair at the lay: a's first tooth on its spoke toward b, b's gap on its spoke toward a", () => {
    const sides = couplingShape(c, pitchRadii(c, lay, 0.3), lay, 0.3);
    // in body frames: a's toward b is +y, b's toward a is -y (B at y 0.03)
    const tipMid = (teeth: V3[]): V3 => {
      const [p, q] = [teeth[1]!, teeth[2]!];
      return [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2];
    };
    const a = tipMid(sides[0]!.lines[2]!);
    expect(a[2]).toBeCloseTo(0, 15);
    expect(a[1]).toBeGreaterThan(0);
    const b = tipMid(sides[1]!.lines[2]!);
    // b's first tooth half a pitch round from its spoke: not on it
    const angle = Math.atan2(b[2], -b[1]);
    expect(Math.abs(angle)).toBeCloseTo(Math.PI / ZB, 12);
  });

  it("draws no teeth where its axes cross (a worm's are its starts), and says so", () => {
    const worm = couplingsOf({ couplings: [{ ...entry, pitch_b: { axis: [0, 0, 1], point: [0, 0, 0] }, face_width: undefined }] })[0]!;
    expect(gears.crossedAxes(worm, lay)).toBe(true);
    expect(gears.crossedAxes(c, lay)).toBe(false);
    const sides = couplingShape(worm, pitchRadii(worm, lay, 0.3), lay, 0.3);
    for (const s of sides) expect(s.lines.length).toBe(2);
    expect(gears.drawnWords(worm, mm, true)).toBe("drawn as gears, the scene's: teeth 20 on A and 40 on B (not drawn: its axes cross), colour #2e8b57");
  });

  it("lays a rack's line and ticks on both faces, across its slide", () => {
    const rack = couplingsOf({ couplings: [{ ...entry, joint_b: "slide", ratio: null, pitch_radius_a: RA, pitch_b: { axis: [0, 0, 1], point: [0, 0.01, 0] }, teeth_b: null }] })[0]!;
    const sides = couplingShape(rack, pitchRadii(rack, lay, 0.3), lay, 0.3);
    const line = sides.find((s) => s.kind === "line")!;
    const plain = couplingShape({ ...rack, display: undefined }, pitchRadii(rack, lay, 0.3), lay, 0.3).find((s) => s.kind === "line")!;
    expect(line.lines.length).toBe(2 * plain.lines.length);
    const n = plain.lines.length;
    // the faces apart along the pinion's axis (x), each the plain line moved
    for (let i = 0; i < n; i++)
      for (let j = 0; j < plain.lines[i]!.length; j++) {
        expect(line.lines[i]![j]![0] - plain.lines[i]![j]![0]).toBeCloseTo(-W / 2, 15);
        expect(line.lines[n + i]![j]![0] - plain.lines[i]![j]![0]).toBeCloseTo(W / 2, 15);
      }
  });

  it("is drawn in the scene's colour, the palette's brass without it", () => {
    expect(couplingColour(PALETTES.dark, c.display!.color)).toEqual({ colour: "#2e8b57", source: "scene" });
    expect(couplingColour(PALETTES.dark, null)).toEqual({ colour: PALETTES.dark.coupling, source: "viewer" });
  });

  it("names the fields under the pointer, in its read-out and in its row; nothing new without them", () => {
    const fmt = { length: mm, force: (n: number) => `${n} N`, torque: (n: number) => `${n} N m`, d: (v: number) => `${v}` };
    const radii = pitchRadii(c, lay, 0.3);
    const words = "drawn as gears, the scene's: teeth 20 on A and 40 on B, face width 6 mm, colour #2e8b57";
    expect(gears.drawnWords(c, mm)).toBe(words);
    const tip = couplingTip(c, null, fmt, radii);
    // the tooltip's last line (main.ts colourWords) says the colour and whose
    expect(tip.lines).toContain("drawn as gears, the scene's: teeth 20 on A and 40 on B, face width 6 mm");
    expect(tip.lines).toContain("pitch radii 10 mm and 20 mm, the scene's");
    const ro = gears.couplingReadout(c, { scene: true, force: null, d: null, loss: null }, fmt, radii);
    expect(ro.lines).toContain(words);
    expect(ro.lines).toContain("pitch radii 10 mm and 20 mm, the scene's");
    expect(gears.couplingWords(c, mm, fmt.d).title).toContain(words);
    const bare = { ...c, display: decodeDisplay("coupling", {}) };
    expect(gears.drawnWords(bare, mm)).toBeNull();
    expect(couplingTip(bare, null, fmt, pitchRadii(bare, lay, 0.3)).lines).toEqual(couplingTip({ ...bare, display: undefined }, null, fmt, pitchRadii(bare, lay, 0.3)).lines);
    expect(gears.couplingReadout(bare, { scene: true, force: null, d: null, loss: null }, fmt, pitchRadii(bare, lay, 0.3)).lines).toEqual(gears.couplingReadout(bare, { scene: true, force: null, d: null, loss: null }, fmt).lines);
  });
});

// ---- rung AN.10: sizes from the scene ------------------------------------------------------
//
// The scene of every size (ui/e2e/fixtures/sizes.json, which the e2e spec
// draws) as this server answers it with `sizes=1` (src/fixtures/sizes.json,
// held to the server by crates/viewer/tests/sizes.rs), each body at its
// position with no turn (the lay).  Every number checked below is worked by
// hand from the scene's file, not read back from the module.
describe("the sizes from the scene (rung AN.10)", () => {
  type SceneBody = { name: string; position: V3 };
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "e2e", "fixtures", "sizes.json"), "utf8")) as { bodies: SceneBody[]; couplings: Record<string, unknown>[] };
  const answer = JSON.parse(readFileSync(path.resolve(__dirname, "fixtures", "sizes.json"), "utf8"));
  const info = couplingsOf(answer);
  const byName = (n: string): CouplingInfo => info.find((c) => c.name === n)!;
  const at = (n: string): V3 => scene.bodies.find((b) => b.name === n)!.position;
  const lay = (i: number): BodyPose | null => {
    const b = scene.bodies[i];
    return b ? { X: b.position, Q: [0, 0, 0, 1], com: [0, 0, 0] } : null;
  };
  const mm = (m: number): string => `${Number((m * 1000).toFixed(3))} mm`;
  const add3 = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
  const near = (a: V3, b: V3, eps = 1e-12): void => {
    expect(dist(a, b), `${a} against ${b}`).toBeLessThan(eps);
  };
  /** A coupling drawn as the viewer draws it: its kind, placed, its radii
   *  and its sides in the world at the lay. */
  const drawn = (c: CouplingInfo): { kd: gears.KindDrawn; p: CouplingInfo; radii: ReturnType<typeof pitchRadii>; world: V3[][][] } => {
    const kd = gears.drawnKind(c, lay);
    const p = gears.placed(c, lay, kd.kind);
    const radii = pitchRadii(p, lay, SIZE, kd.kind);
    const world = couplingShape(p, radii, lay, SIZE, kd.kind).map((s) => sideAt(s, lay(s.body)));
    return { kd, p, radii, world };
  };

  it("reads each coupling's kind, length, z and point from the answer, nothing where the scene gives none", () => {
    for (const c of scene.couplings) {
      const got = byName(c.name as string).sizes!;
      expect(got, c.name as string).toEqual({ kind: c.kind ?? null, length: c.length ?? null, z: c.z ?? null, point: c.point ?? null });
    }
    // an answer asked without sizes reads none (every size the rule's)
    const { kind: _k, length: _l, z: _z, point: _p, ...asked } = answer.couplings[0];
    expect(couplingsOf({ couplings: [asked] })[0]!.sizes).toBeUndefined();
  });

  it("a compound arbor: the second pair drawn at its z, 20 mm up the arbor, the first in the plane of the arbor's origin", () => {
    const second = drawn(byName("second"));
    expect(second.kd).toEqual({ kind: "gear", from: "scene", given: "gear" });
    // the arbor's second gear about (0.05, 0, 0) + 0.02 z, the output's at its foot on its own axis
    const z = 0.02;
    near(endAt(second.p.pitch_a!.point, lay(second.p.body_a_index!)), add3(at("Arbor"), [0, 0, z]));
    near(endAt(second.p.pitch_b!.point, lay(second.p.body_b_index!)), add3(at("Output"), [0, 0, z]));
    // every line on its gears' two faces, face_width (6 mm) apart about the plane
    const half = 0.006 / 2;
    const faces = (world: V3[][][], at: number): number[] => [...new Set(world.flat(2).map((q) => Number((q[2] - at).toFixed(12))))].sort((x, y) => x - y);
    expect(faces(second.world, z)).toEqual([-half, half]);
    // the scene's radii, touching: the centres 35 mm apart, 10 mm + 25 mm
    expect([second.radii.a!.radius, second.radii.b!.radius]).toEqual([0.01, 0.025]);
    const first = drawn(byName("first"));
    expect(faces(first.world, 0)).toEqual([-half, half]);
    // without its z the second pair lies on the first (the bug the field fixes)
    const unplaced = drawn({ ...byName("second"), sizes: { ...byName("second").sizes!, z: null } });
    expect(faces(unplaced.world, 0)).toEqual([-half, half]);
  });

  it("a belt: two pulleys and the two spans tangent to both, worked by hand (cos phi = (r_a - r_b) / d)", () => {
    const belt = drawn(byName("belt"));
    expect(belt.kd.kind).toBe("belt");
    // Driver at (0.2, 0, 0) r 30 mm, Driven at (0.3, 0, 0) r 10 mm: d = 0.1, cos phi = 0.2
    const s = Math.sqrt(1 - 0.2 * 0.2);
    expect(gears.beltCrossed(belt.p, lay)).toBe(false);
    const spans = gears.beltAt(belt.p, belt.radii, lay, false);
    expect(spans.length).toBe(2);
    near(spans[0]![0], [0.2 + 0.03 * 0.2, 0.03 * s, 0], 1e-15);
    near(spans[0]![1], [0.3 + 0.01 * 0.2, 0.01 * s, 0], 1e-15);
    near(spans[1]![0], [0.2 + 0.03 * 0.2, -0.03 * s, 0], 1e-15);
    near(spans[1]![1], [0.3 + 0.01 * 0.2, -0.01 * s, 0], 1e-15);
    // each span square to the radius at both its ends: tangent
    for (const [p, q] of spans) {
      const u: V3 = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
      expect(Math.abs(u[0] * (p[0] - 0.2) + u[1] * p[1])).toBeLessThan(1e-15);
      expect(Math.abs(u[0] * (q[0] - 0.3) + u[1] * q[1])).toBeLessThan(1e-15);
    }
    // crossed where the ratio reverses the turn: cos phi = (r_a + r_b) / d = 0.4, b's point opposite
    const crossed = { ...belt.p, ratio: -3 };
    expect(gears.beltCrossed(crossed, lay)).toBe(true);
    const c2 = Math.sqrt(1 - 0.4 * 0.4);
    const x = gears.beltAt(crossed, belt.radii, lay, true);
    near(x[0]![0], [0.2 + 0.03 * 0.4, 0.03 * c2, 0], 1e-15);
    near(x[0]![1], [0.3 - 0.01 * 0.4, -0.01 * c2, 0], 1e-15);
    // the pulleys carry no teeth: a circle and a spoke each
    for (const side of belt.world) expect(side.length).toBe(2);
  });

  it("a worm: its axis across its wheel in the wheel's mid-plane, r_worm + r_wheel from its centre, its cylinder its length long", () => {
    const worm = drawn(byName("worm"));
    expect(worm.kd.kind).toBe("worm");
    // the worm's axis along x through (0.2, -0.112, 0); the wheel's z through (0.2, -0.15, 0):
    // their common perpendicular's feet are the two positions, 38 mm apart = 8 mm + 30 mm
    near(endAt(worm.p.pitch_a!.point, lay(worm.p.body_a_index!)), at("Worm"));
    near(endAt(worm.p.pitch_b!.point, lay(worm.p.body_b_index!)), at("Wheel"));
    expect([worm.radii.a!.radius, worm.radii.b!.radius]).toEqual([0.008, 0.03]);
    const [cyl, wheel] = worm.world;
    // the worm's every point within its pitch radius of its axis (y = -0.112, z = 0), x from 0.18 to 0.22
    const xs = cyl!.flat().map((q) => q[0]);
    expect(Math.min(...xs)).toBeCloseTo(0.2 - 0.04 / 2, 15);
    expect(Math.max(...xs)).toBeCloseTo(0.2 + 0.04 / 2, 15);
    for (const q of cyl!.flat()) {
      const r = Math.hypot(q[1] + 0.112, q[2]);
      expect(Math.min(Math.abs(r - 0.008), r)).toBeLessThan(1e-12);
    }
    // its axis drawn: a line at y = -0.112, z = 0, in the wheel's mid-plane, 38 mm from its centre
    const axis = cyl!.find((l) => l.length === 2 && l.every((q) => Math.abs(q[1] + 0.112) < 1e-12 && Math.abs(q[2]) < 1e-12))!;
    expect(axis).toBeDefined();
    expect(Math.abs(axis[0]![1] - at("Wheel")[1])).toBeCloseTo(0.008 + 0.03, 15);
    // the wheel's circle 30 mm about its centre in z = 0; the mesh point on it toward the worm
    for (const q of wheel![0]!) expect(dist(q, at("Wheel"))).toBeCloseTo(0.03, 12);
    near(meshPoint(worm.p, worm.radii, lay, "worm")!, [0.2, -0.12, 0]);
    // by the rule: WORM_LENGTH_RADII wheel radii long
    expect(gears.wormLength({ sizes: undefined }, 0.03)).toBeCloseTo(gears.WORM_LENGTH_RADII * 0.03, 15);
  });

  it("a bevel pair: the cones' apex where the axes meet, each pitch circle at Shigley's cone distance (90 deg, r 20 and 40 mm)", () => {
    const bevel = drawn(byName("bevel"));
    expect(bevel.kd.kind).toBe("bevel");
    const apex = at("Crown");
    const g = gears.bevelCones(bevel.p, bevel.radii, lay)!;
    near(g.apex, apex);
    // tan(gamma_a) = r_a / r_b at 90 deg: a's centre r_b = 40 mm up z from the apex, b's r_a = 20 mm along x
    near(g.centreA, add3(apex, [0, 0, 0.04]));
    near(g.centreB, add3(apex, [0.02, 0, 0]));
    // the generator they share: the mesh point on both circles
    near(g.mesh, add3(apex, [0.02, 0, 0.04]));
    near(meshPoint(bevel.p, bevel.radii, lay, "bevel")!, g.mesh);
    for (const [side, centre, r] of [
      [bevel.world[0]!, g.centreA, 0.02],
      [bevel.world[1]!, g.centreB, 0.04],
    ] as const) {
      for (const q of side[0]!) expect(dist(q, centre)).toBeCloseTo(r, 12);
      // every cone line from the apex to its circle
      const cone = side.slice(2);
      expect(cone.length).toBe(gears.GEAR_GENERATORS);
      for (const l of cone) {
        near(l[0]!, apex);
        expect(dist(l[1]!, centre)).toBeCloseTo(r, 12);
      }
    }
  });

  it("a rack: its line the scene's length at its z, the rule's one turn of its pinion without it", () => {
    const rack = drawn(byName("rack"));
    expect(rack.kd.kind).toBe("rack");
    const line = rack.world[1]![0]!;
    expect(dist(line[0]!, line[1]!)).toBeCloseTo(0.15, 15);
    // the pinion at z = 5 mm on its axis, the rack's line moved there (y = 0.17)
    near(endAt(rack.p.pitch_a!.point, lay(rack.p.body_a_index!)), add3(at("Pinion"), [0, 0, 0.005]));
    for (const q of line) expect([q[1], q[2]]).toEqual([0.17, 0.005]);
    const bare = drawn({ ...byName("rack"), sizes: { ...byName("rack").sizes!, length: null } });
    const l2 = bare.world[1]![0]!;
    expect(dist(l2[0]!, l2[1]!)).toBeCloseTo(RACK_TURNS * 2 * Math.PI * 0.02, 15);
  });

  it("coaxial typed ratio: two concentric circles at the parts' radii the scene gives, at its z", () => {
    const motion = drawn(byName("motion"));
    // no kind given: two hinges on parallel (one) axes, a gear pair by the rule
    expect(motion.kd).toEqual({ kind: "gear", from: "rule", given: null });
    expect([motion.radii.a, motion.radii.b]).toEqual([
      { radius: 0.006, from: "scene" },
      { radius: 0.02, from: "scene" },
    ]);
    const centre = add3(at("Minute"), [0, 0, 0.004]);
    for (const [side, r] of [
      [motion.world[0]!, 0.006],
      [motion.world[1]!, 0.02],
    ] as const)
      for (const q of side[0]!) expect(dist(q, centre)).toBeCloseTo(r, 12);
  });

  it("a kind its axes do not fit is drawn by the rule, and the read-out says so", () => {
    const wrong = { ...byName("worm"), sizes: { ...byName("worm").sizes!, kind: "gear" as const } };
    expect(gears.drawnKind(wrong, lay)).toEqual({ kind: "circles", from: "rule", given: "gear" });
    expect(gears.couplingSizesLine(wrong, gears.drawnKind(wrong, lay), null, mm)).toContain(`as two pitch circles (its kind "gear" does not fit its joints' axes), the rule's`);
  });

  it("the read-out names each size and whose: the scene's where given, the rule's where left out", () => {
    const line = (n: string, c: CouplingInfo = byName(n)): string => {
      const d = drawn(c);
      return gears.couplingSizesLine(c, d.kd, d.radii, mm)!;
    };
    expect(line("second")).toBe("drawn at: as a gear pair, the scene's; plane 20 mm along Arbor's axis, the scene's");
    expect(line("first")).toBe("drawn at: as a gear pair, the scene's; plane through Arbor's origin, the rule's");
    expect(line("motion")).toBe("drawn at: as a gear pair, the rule's; plane 4 mm along Minute's axis, the scene's");
    expect(line("bevel")).toBe("drawn at: as a bevel pair, the scene's; plane through (30 mm, 0 mm, 30 mm) in Crown's frame, the scene's");
    expect(line("worm")).toBe("drawn at: as a worm and its wheel, the scene's; plane where its axes pass closest, the rule's; worm 40 mm long, the scene's");
    expect(line("rack")).toBe("drawn at: as a rack and its pinion, the scene's; plane 5 mm along Pinion's axis, the scene's; rack line 150 mm, the scene's");
    const bare = { ...byName("rack"), sizes: undefined };
    expect(line("rack", bare)).toBe(`drawn at: as a rack and its pinion, the rule's; plane through Rack's origin, the rule's; rack line ${mm(RACK_TURNS * 2 * Math.PI * 0.02)}, the rule's`);
    // under the pointer and on the card, its last line
    const fmt = { length: mm, force: (n: number) => `${n} N`, torque: (n: number) => `${n} N m`, d: (v: number) => `${v}` };
    const sizes = line("rack", bare);
    expect(couplingTip(bare, null, fmt, null, false, sizes).lines.at(-1)).toBe(sizes);
    expect(gears.couplingReadout(bare, { scene: true, force: null, d: null, loss: null }, fmt, null, false, sizes).lines.at(-1)).toBe(sizes);
  });
});

// rung AN.10: the guide's sentence on the rule's sizes, each number from the
// constant that draws it (ground rule 9)
describe("the guide's sentence on the rule's sizes (rung AN.10)", () => {
  const text = readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  const share = (x: number): string => (x === 0.5 ? "half" : x === 0.25 ? "a quarter" : `${x}`);
  const turns = (n: number): string => (n === 1 ? "one turn" : `${n} turns`);
  it("states each rule's size from its constant", async () => {
    const { SLOT_SCENE_FRACTION } = await import("./pin");
    const { CONTACT_MARK_SCENE_FRACTION } = await import("./contact");
    const { LAW_POINT_SCENE_FRACTION } = await import("./law");
    const { DAMPER_CYLINDER_SHARE } = await import("./forcelaw");
    // the two marks share one rule, said once
    expect(LAW_POINT_SCENE_FRACTION).toBe(CONTACT_MARK_SCENE_FRACTION);
    expect(text).toContain(
      `(a slot's line ${share(SLOT_SCENE_FRACTION)} the scene's size; a contact's and a law's mark ${2 * CONTACT_MARK_SCENE_FRACTION * 100} % of it across; ` +
        `a damper's barrel ${share(DAMPER_CYLINDER_SHARE)} its length at the lay; a rack's line ${turns(RACK_TURNS)} of its pinion; ` +
        `a worm ${gears.WORM_LENGTH_RADII} wheel radii long, its pitch radius ${share(gears.WORM_RADIUS_SHARE)} of its axis's distance from the wheel's; ` +
        `a belt's two pulleys ${share(gears.BELT_RADII_SHARE)} their centre distance together;`,
    );
  });
});
