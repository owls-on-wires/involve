// coords.ts (rung AC.9, 1.19.0): the joints of more than one coordinate
// read from the run's summary, each one's mark (a ball's socket, a
// universal's cross, a cylindrical's rail and ring; a free body's none) in
// its two bodies' frames and laid by their poses, the coords series
// decoded, and the hover's and the read-out's lines: every coordinate, its
// rate and its drive.  The joints are the scene crate's fixture of every
// kind (crates/scene/tests/fixtures/joints_scene.json, read from there,
// each joint off the origin) and the ladder's gimbal and conical pendulum
// (tests/ladders/), each `joint` built as `/api/run` gives it
// (ui/PROTOCOL.md, "The joints of more than one coordinate": the scene's
// point and axes, null where its kind has none).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import {
  JOINT_MARK_SCENE_FRACTION,
  JOINT_RING_POINTS,
  RAIL_RADII,
  coordKind,
  coordLabel,
  coordLine,
  coordLines,
  coordName,
  coordReadings,
  decodeCoords,
  dirIntoFrame,
  intoFrame,
  jointMark,
  jointMarkRadius,
  jointOf,
  jointWords,
  layMark,
  markInFrames,
  markWords,
  rotate,
  withCoordLines,
  type FrameBody,
} from "./coords";
import { fmtNumber, parseJoints, type Q4 } from "./readout";
import { endAt, type V3 } from "./spring";
import { fmtTorque } from "./units";

const read = (p: string[]): any => JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", ...p), "utf8"));
const fixture = read(["crates", "scene", "tests", "fixtures", "joints_scene.json"]);
const gimbal = read(["tests", "ladders", "gimbal", "scene.json"]);
const conical = read(["tests", "ladders", "conical_pendulum", "scene.json"]);
/** Each kind's coordinates' names in q's order (ui/PROTOCOL.md's `joint`
 *  schema, the protocol's words). */
const COORDS: Record<string, string[]> = { ball: ["rx", "ry", "rz"], cylindrical: ["turn", "travel"], universal: ["a", "b"], free: ["x", "y", "z", "rx", "ry", "rz"] };
/** A scene body as the summary gives it: its pose, its com, and `joint`
 *  where its kind has several coordinates. */
function summary(b: any): { name: string; kind: string; position: V3; quaternion: Q4; com: V3; axis: V3 | null; parent: string | null; joint?: unknown } {
  const out: any = { name: b.name, kind: b.kind, position: b.position ?? [0, 0, 0], quaternion: b.quaternion ?? [0, 0, 0, 1], com: b.com ?? [0, 0, 0], axis: b.axis ?? null, parent: b.parent ?? null };
  if (COORDS[b.kind]) out.joint = { kind: b.kind, coords: COORDS[b.kind], point: b.point ?? null, axis: b.kind === "cylindrical" ? b.axis : null, axis_a: b.axis_a ?? null, axis_b: b.axis_b ?? null };
  return out;
}
const bodiesOf = (scene: any): ReturnType<typeof summary>[] => scene.bodies.map(summary);
const fx = bodiesOf(fixture);
const byName = (list: ReturnType<typeof summary>[], n: string): ReturnType<typeof summary> => list.find((b) => b.name === n)!;

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a: V3): number => Math.hypot(...a);
const quat = (axis: V3, a: number): Q4 => [axis[0] * Math.sin(a / 2), axis[1] * Math.sin(a / 2), axis[2] * Math.sin(a / 2), Math.cos(a / 2)];
const mulQ = (a: Q4, b: Q4): Q4 => [
  a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
  a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
  a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
  a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
];
const near = (a: V3, b: V3, tol = 1e-12): void => expect(len(sub(a, b)), `${a} against ${b}`).toBeLessThanOrEqual(tol);

describe("the summary's joint (jointOf)", () => {
  it("reads each kind of the fixture with its coordinates, point and axes as the summary gives them, and no joint on a hinge or a fixed body", () => {
    expect(jointOf(byName(fx, "Cross"))).toEqual({ kind: "universal", coords: ["a", "b"], point: [0, 0, 0.1], axis: null, axis_a: [0, 0, 1], axis_b: [1, 0, 0] });
    expect(jointOf(byName(fx, "Socket"))).toEqual({ kind: "ball", coords: ["rx", "ry", "rz"], point: [0.1, 0, 0.1], axis: null, axis_a: null, axis_b: null });
    expect(jointOf(byName(fx, "Shaft"))).toEqual({ kind: "cylindrical", coords: ["turn", "travel"], point: null, axis: [0, 1, 0], axis_a: null, axis_b: null });
    expect(jointOf(byName(fx, "Part"))!.kind).toBe("free");
    expect(jointOf(byName(fx, "Lid"))).toBeNull();
    expect(jointOf(byName(fx, "Frame"))).toBeNull();
  });
  it("drops a joint not of its shape, never draws one half: an unknown kind, a field its kind needs missing, names not strings, one coordinate", () => {
    const j = byName(fx, "Cross").joint as Record<string, unknown>;
    for (const bad of [{ ...j, kind: "planar" }, { ...j, point: null }, { ...j, axis_b: [1, 0] }, { ...j, coords: ["a", 2] }, { ...j, coords: ["a"] }, "universal", null]) expect(jointOf({ joint: bad })).toBeNull();
    expect(jointOf({ joint: { ...(byName(fx, "Shaft").joint as object), axis: null } })).toBeNull();
    expect(jointOf({ joint: { ...(byName(fx, "Socket").joint as object), point: null } })).toBeNull();
    expect(jointOf(null)).toBeNull();
  });
  it("tells a travel from a turn: a cylindrical's travel and a free body's x y z are lengths, every other coordinate a turn", () => {
    for (const c of ["travel", "x", "y", "z"]) expect(coordKind(c)).toBe("slide");
    for (const c of ["turn", "a", "b", "rx", "ry", "rz", "angle"]) expect(coordKind(c)).toBe("hinge");
  });
});

describe("the mark (jointMark), at the scene's pose", () => {
  const size = 0.4;
  const r = jointMarkRadius(size);
  it("has its radius at JOINT_MARK_SCENE_FRACTION of the scene, whatever the scene", () => {
    expect(r).toBeCloseTo(JOINT_MARK_SCENE_FRACTION * size, 15);
    expect(jointMarkRadius(0)).toBe(JOINT_MARK_SCENE_FRACTION);
    expect(jointMarkRadius(NaN)).toBe(JOINT_MARK_SCENE_FRACTION);
  });
  it("draws a ball as its socket, three great circles of radius r about its point, the parent's, and a spoke towards its centre of mass, its own", () => {
    const b = byName(fx, "Socket");
    const j = jointOf(b)!;
    const m = jointMark(b, j, r);
    expect(m.parent.length).toBe(3 * JOINT_RING_POINTS);
    for (const [s, e] of m.parent) {
      expect(len(sub(s, j.point!))).toBeCloseTo(r, 12);
      expect(len(sub(e, j.point!))).toBeCloseTo(r, 12);
    }
    // each circle about one world axis: its points square to it
    const axes: V3[] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    axes.forEach((a, c) => {
      for (const [s] of m.parent.slice(c * JOINT_RING_POINTS, (c + 1) * JOINT_RING_POINTS)) expect(Math.abs(dot(sub(s, j.point!), a))).toBeLessThanOrEqual(1e-15);
    });
    // the spoke from the point along the hang: the com is 0.05 m below
    expect(m.own.length).toBe(1);
    near(m.own[0]![0], j.point!);
    const d = sub(m.own[0]![1], j.point!);
    expect(len(cross(d, [0, 0, -1]))).toBeLessThanOrEqual(1e-15);
    expect(d[2]).toBeLessThan(0);
  });
  it("draws a universal as its cross: arm a along axis_a through its point, the parent's, arm b along axis_b, its own, each 2 r long", () => {
    const b = byName(fx, "Cross");
    const j = jointOf(b)!;
    const m = jointMark(b, j, r);
    expect(m.parent.length).toBe(1);
    expect(m.own.length).toBe(1);
    const check = ([s, e]: [V3, V3], axis: V3): void => {
      near([(s[0] + e[0]) / 2, (s[1] + e[1]) / 2, (s[2] + e[2]) / 2], j.point!);
      expect(len(sub(e, s))).toBeCloseTo(2 * r, 12);
      expect(len(cross(sub(e, s), axis))).toBeLessThanOrEqual(1e-15);
    };
    check(m.parent[0]!, j.axis_a!);
    check(m.own[0]!, j.axis_b!);
  });
  it("draws a cylindrical as the slide's rail along its axis through its position, the parent's, and the hinge's ring with a spoke about it, its own", () => {
    const b = byName(fx, "Shaft");
    const j = jointOf(b)!;
    const m = jointMark(b, j, r);
    expect(m.parent.length).toBe(1);
    const [s, e] = m.parent[0]!;
    expect(len(sub(e, s))).toBeCloseTo(2 * RAIL_RADII * r, 12);
    expect(len(cross(sub(e, s), j.axis!))).toBeLessThanOrEqual(1e-15);
    near([(s[0] + e[0]) / 2, (s[1] + e[1]) / 2, (s[2] + e[2]) / 2], b.position);
    expect(m.own.length).toBe(JOINT_RING_POINTS + 1);
    for (const [p] of m.own.slice(0, JOINT_RING_POINTS)) {
      expect(len(sub(p, b.position))).toBeCloseTo(r, 12);
      expect(Math.abs(dot(sub(p, b.position), j.axis!))).toBeLessThanOrEqual(1e-15);
    }
    const [c, t] = m.own[JOINT_RING_POINTS]!;
    near(c, b.position);
    expect(len(sub(t, c))).toBeCloseTo(r, 12);
  });
  it("draws a free body as itself: no mark", () => {
    const b = byName(fx, "Part");
    expect(jointMark(b, jointOf(b)!, r)).toEqual({ parent: [], own: [] });
  });
});

describe("the mark laid by its bodies' poses (markInFrames, layMark)", () => {
  it("lays it at the scene's pose where it was drawn, a parent on the world or a body", () => {
    for (const name of ["Cross", "Socket", "Shaft"]) {
      const b = byName(fx, name);
      const parent = b.parent ? byName(fx, b.parent) : null;
      const m = jointMark(b, jointOf(b)!, 0.01);
      const pose = (x: FrameBody): { X: V3; Q: Q4; com: V3 } => ({ X: endAt(x.com ?? [0, 0, 0], { X: x.position, Q: x.quaternion, com: [0, 0, 0] }), Q: x.quaternion, com: x.com ?? [0, 0, 0] });
      const laid = layMark(markInFrames(m, b, parent), parent ? pose(parent) : null, pose(b))!;
      const want = [...m.parent, ...m.own];
      expect(laid.length).toBe(want.length);
      laid.forEach(([s, e], k) => {
        near(s, want[k]![0]);
        near(e, want[k]![1]);
      });
    }
  });
  it("carries the parent's half with the parent and its own with the body: the conical pendulum's socket turns with the spindle, its spoke with the bob", () => {
    const list = bodiesOf(conical);
    const bob = byName(list, "Bob");
    const spindle = byName(list, "Spindle");
    const j = jointOf(bob)!;
    const m = jointMark(bob, j, 0.01);
    const frames = markInFrames(m, bob, spindle);
    // the spindle turned 0.7 rad about z, the bob turned again on it
    const qs = quat([0, 0, 1], 0.7);
    const qb = mulQ(mulQ(qs, quat([1, 0, 0], 0.3)), bob.quaternion);
    const poseS = { X: [0, 0, 0] as V3, Q: qs, com: spindle.com };
    // the bob's centre of mass where its frame turned about the point puts it
    const poseB = { X: rotate(qb, bob.com), Q: qb, com: bob.com };
    const laid = layMark(frames, poseS, poseB)!;
    // the socket's circles are the scene's turned by the spindle's turn
    m.parent.forEach(([s], k) => near(laid[k]![0], rotate(qs, s)));
    // the spoke's foot at the point, its tip along the bob's turned hang
    const [foot, tip] = laid[m.parent.length]!;
    near(foot, j.point!);
    near(sub(tip, foot), rotate(mulQ(qb, [-bob.quaternion[0], -bob.quaternion[1], -bob.quaternion[2], bob.quaternion[3]]), sub(m.own[0]![1], m.own[0]![0])));
    // its body hidden: not drawn
    expect(layMark(frames, poseS, null)).toBeNull();
  });
  it("puts a point and a direction into a body's frame by its scene pose, the world's unchanged", () => {
    const q = quat([0, 1, 0], 0.9);
    const b: FrameBody = { position: [0.1, 0.2, 0.3], quaternion: q, com: null };
    const w: V3 = [0.4, -0.1, 0.25];
    near(endAt(intoFrame(w, b), { X: b.position, Q: q, com: [0, 0, 0] }), w);
    near(rotate(q, dirIntoFrame([0, 0, 1], b)), [0, 0, 1]);
    expect(intoFrame(w, null)).toEqual(w);
  });
});

/** The gimbal's answer at frames 100 and 101 as `/api/turns?coords=1&
 *  joints=1&rates=1` gave it on the ladder's packed run (rung AC.8's
 *  shape; the numbers are what the run wrote). */
const answer = {
  count: 2,
  joints: {
    dofs: [
      { body: "Platform", coord: "a", driven: true, drive: [-8.407970135753015e-7, 2.9855888798602414e-6], rate: [1.000000000000112, 1.5000000000000568] },
      { body: "Platform", coord: "b", driven: true, drive: [0.001722658817213355, 0.0017348415018658108], rate: [0.500000000000056, -1.1999999999998678] },
    ],
    stops: [],
  },
  coords: [{ body: "Platform", kind: "universal", names: ["Platform:a", "Platform:b"], q: [[1.0, 0.5], [1.0150000000000001, 0.488]], v: [[1.000000000000112, 0.500000000000056], [1.5000000000000568, -1.1999999999998678]] }],
};

describe("the coordinates' series (decodeCoords, coordReadings)", () => {
  it("decodes each body's q and v a frame, its names its columns' meta.coords; a run with none answers no bodies", () => {
    const c = decodeCoords(answer)!;
    expect(c.bodies).toEqual([{ body: "Platform", kind: "universal", names: ["Platform:a", "Platform:b"] }]);
    expect(c.frames.length).toBe(2);
    expect(c.frames[1]).toEqual({ q: [[1.0150000000000001, 0.488]], v: [[1.5000000000000568, -1.1999999999998678]] });
    expect(decodeCoords({ count: 3, coords: [] })).toEqual({ bodies: [], frames: [{ q: [], v: [] }, { q: [], v: [] }, { q: [], v: [] }] });
    expect(decodeCoords({ count: 1 })).toBeNull();
    // a value JSON could not carry (null) is NaN, never a zero
    expect(decodeCoords({ count: 1, coords: [{ body: "B", kind: "ball", names: ["B:rx", "B:ry", "B:rz"], q: [[null, 1, 2]], v: [[0, 0]] }] })!.frames[0]).toEqual({ q: [[NaN, 1, 2]], v: [[0, 0, NaN]] });
  });
  it("keeps each joints column's coordinate (parseJoints, rung AC.8's coord), and none on a run without it", () => {
    expect(parseJoints(answer)!.meta.dofs).toEqual([
      { body: "Platform", driven: true, coord: "a" },
      { body: "Platform", driven: true, coord: "b" },
    ]);
    expect(parseJoints({ count: 1, joints: { dofs: [{ body: "Arm", driven: true, drive: [0] }], stops: [] } })!.meta.dofs[0]).toEqual({ body: "Arm", driven: true });
  });
  it("reads each coordinate's q, rate and its own drive at a frame, the columns matched by body and coordinate", () => {
    const j = jointOf(summary(gimbal.bodies.find((b: any) => b.name === "Platform")))!;
    const c = decodeCoords(answer)!;
    const jt = parseJoints(answer)!;
    const rd = coordReadings("Platform", j, c.bodies, c.frames[1], jt.meta, jt.frames[1]);
    expect(rd).toEqual([
      { name: "a", q: 1.0150000000000001, v: 1.5000000000000568, drive: 2.9855888798602414e-6, driven: true },
      { name: "b", q: 0.488, v: -1.1999999999998678, drive: 0.0017348415018658108, driven: true },
    ]);
    // not read yet: its names still listed, each value null
    expect(coordReadings("Platform", j, null, undefined, null, undefined)).toEqual([
      { name: "a", q: null, v: null, drive: null, driven: false },
      { name: "b", q: null, v: null, drive: null, driven: false },
    ]);
  });
});

describe("the words (coordLine, coordLines, withCoordLines): every coordinate, its rate and its drive", () => {
  const j = jointOf(summary(gimbal.bodies.find((b: any) => b.name === "Platform")))!;
  const deg = (rad: number): number => (rad * 180) / Math.PI;
  it("says each coordinate in degrees or the length unit, its rate, and its drive in its own unit", () => {
    const line = coordLine({ name: "b", q: 0.488, v: -1.2, drive: 0.0017348415018658108, driven: true });
    // readout.ts's own formatting, a hinge's (five figures, degrees)
    expect(line).toBe(`b: ${fmtNumber(deg(0.488))} deg, rate ${fmtNumber(deg(-1.2))} deg/s, drive ${fmtTorque(0.0017348415018658108)}`);
    expect(line).toBe("b: 27.960 deg, rate -68.755 deg/s, drive 1.73 mN m");
    expect(coordLine({ name: "x", q: 0.012, v: -0.5, drive: 0, driven: false })).toBe(`x: ${fmtNumber(12, "slide")} mm, rate ${fmtNumber(-500, "slide")} mm/s, no drive`);
    expect(coordLine({ name: "travel", q: null, v: null, drive: null, driven: true })).toBe("travel: -, rate -, drive -");
  });
  it("lists every coordinate after what the joint is; a scene alone says it has no run", () => {
    const rd = [
      { name: "a", q: 1, v: 1, drive: 0, driven: true },
      { name: "b", q: 0.5, v: 0.5, drive: 0.0017, driven: true },
    ];
    const lines = coordLines(j, rd, false);
    expect(lines[0]).toBe(jointWords(j));
    expect(lines[0]).toBe("universal joint: a about (0 0 1), b about (1 0 0), through (0 0 0)");
    expect(lines.slice(1)).toEqual(rd.map(coordLine));
    expect(coordLines(j, rd, true)).toEqual([jointWords(j), "a, b: none in a scene alone (open its run to see them)"]);
  });
  it("puts the coordinates where the read-out said it had no joint, its stops and contacts kept", () => {
    const r = { title: "Platform (universal)", lines: ["universal: no joint to measure", "stop s: 1 N"], coordinate: null };
    const rd = [
      { name: "a", q: 1, v: 1, drive: 0, driven: true },
      { name: "b", q: 0.5, v: 0.5, drive: 0.0017, driven: true },
    ];
    expect(withCoordLines(r, j, rd, false)).toEqual({ ...r, lines: [...coordLines(j, rd, false), "stop s: 1 N"] });
  });
  it("names each kind and how it is drawn", () => {
    for (const b of fx) {
      const jj = jointOf(b);
      if (!jj) continue;
      expect(jointWords(jj)).toMatch(new RegExp(`^${jj.kind === "free" ? "free body" : `${jj.kind} joint`}`));
      expect(markWords(jj)).toBe(
        { ball: "drawn as its socket at the point, shown and hidden with the body", universal: "drawn as its cross at the point, shown and hidden with the body", cylindrical: "drawn as the slide's rail and the hinge's ring on its axis, shown and hidden with the body", free: "drawn as the body alone, no joint mark" }[jj.kind],
      );
    }
  });
  it("labels a coordinate's plotted quantities in its unit", () => {
    expect(coordName("Platform:a")).toBe("a");
    expect(coordLabel("a", false)).toBe("a, deg");
    expect(coordLabel("travel", true)).toBe("travel rate, mm/s");
  });
});

// The viewer's guide (ui/README.md, copied to docs/viewer.md) gives the
// mark's size in words: held here to the constants that draw it, so a
// change to one cannot leave the page's number stale.
describe("the guide's words on the marks' sizes", () => {
  const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  it("says the mark's radius and the rail's length as the code draws them", () => {
    expect(text).toContain(`The mark's radius is ${Math.round(JOINT_MARK_SCENE_FRACTION * 100)} % of the scene's size`);
    expect(text).toContain(`the rail ${RAIL_RADII} times that each way`);
  });
});
