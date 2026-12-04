// coupling.ts (rung U.7, 1.12.0): the pitch circles and lines laid on
// their bodies and turned with them, the radii drawn where the scene
// gives none (and the words saying whose), the band state, and the words
// of the tooltip and the row.  The geometry is the ladder's own
// (tests/ladders/coupling_train and coupling_rack, read from there), each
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
import type { V3 } from "./spring";

const ladder = (name: string): { bodies: { name: string; kind: string; position?: V3; axis?: V3 }[]; tendons: { couplings: Record<string, unknown>[] } } =>
  JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "ladders", name, "scene.json"), "utf8"));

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
    couplings: scene.tendons.couplings.map((c) => ({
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
});
