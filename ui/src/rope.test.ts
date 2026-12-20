import { readFileSync } from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import type { NodeInfo } from "./api";
import type { Quat, V3 } from "./glyphs";
import { drumSpan, generators, perp, planGlyphs, rotate, unrotate, type GlyphBody } from "./glyphs";
import {
  BAND_THICKNESS_SHARE,
  LENGTH_ERROR,
  bandAcross,
  bandWords,
  cordSection,
  SEG_FILLET,
  SEG_SPAN,
  SEG_STORED,
  SEG_WRAP,
  angleStep,
  describePlace,
  drumAngle,
  turnsDrawn,
  undrawnNote,
  layRope,
  layRopes,
  parseTurns,
  ropeLength,
  wrapAngle,
  type BodyPose,
  type CordTurns,
  type Rope,
} from "./rope";
import { markedSegments } from "./eventmark";

const I: Quat = [0, 0, 0, 1];
const fixed: BodyPose = { X: [0, 0, 0], Q: I, com: [0, 0, 0] };
const R = 0.01; // a wrap's or drum's cord-centre radius (m)
const D = 0.001; // the cord's diameter
const TOL = 0.1 * (D / 2); // the chord tolerance the viewer uses (CHORD_FRACTION)
const vert = (r: Rope, i: number): V3 => [r.points[3 * i]!, r.points[3 * i + 1]!, r.points[3 * i + 2]!];
const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const node = (n: Partial<NodeInfo> & Pick<NodeInfo, "type">): NodeInfo => ({ body: "B", body_index: 0, point: [0, 0, 0], ...n });
const turnsOf = (theta: [number, number][], wound: [number, number][]): CordTurns => ({ theta: new Map(theta), wound: new Map(wound) });

/** The angle between consecutive segments at each interior vertex (rad). */
function bends(r: Rope, from = 0, to = r.kind.length): number[] {
  const out: number[] = [];
  for (let s = from + 1; s < to; s++) {
    const a = vert(r, s - 1), b = vert(r, s), c = vert(r, s + 1);
    const u: V3 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    const v: V3 = [c[0] - b[0], c[1] - b[1], c[2] - b[2]];
    const cos = (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]) / (Math.hypot(...u) * Math.hypot(...v));
    out.push(Math.acos(Math.max(-1, Math.min(1, cos))));
  }
  return out;
}

// A half wrap round a pulley on the z axis: the cord comes in along -x at
// y = +R, turns positively about z through (-R, 0) and leaves along +x at
// y = -R.  The trajectory's points: end, in-tangent, marker, out-tangent, end.
const wrapNodes: NodeInfo[] = [
  node({ type: "end", point: [0.1, R, 0] }),
  node({ type: "wrap", point: [0, 0, 0], axis: [0, 0, 1], e1: [1, 0, 0], radius: R, turns: 0 }),
  node({ type: "end", point: [0.1, -R, 0] }),
];
const wrapPts = [0.1, R, 0, 0, R, 0, -R, 0, 0, 0, -R, 0, 0.1, -R, 0];
const wrapT = [3, 3, 1, 1];

describe("a wrap", () => {
  it("is an arc on its circle from the in-tangent to the out-tangent", () => {
    const r = layRope({ nodes: wrapNodes, diameter: D, points: wrapPts, tension: wrapT, pose: () => fixed, turns: null, chord: TOL });
    expect(r.exact).toBe(true);
    // the ends are the trajectory's, and so are the tangent points
    expect(vert(r, 0)).toEqual([0.1, R, 0]);
    expect(vert(r, r.points.length / 3 - 1)).toEqual([0.1, -R, 0]);
    const onWrap = r.kind.map((k, s) => (k === SEG_WRAP ? s : -1)).filter((s) => s >= 0);
    expect(onWrap.length).toBeGreaterThan(8);
    for (const s of onWrap) for (const v of [vert(r, s), vert(r, s + 1)]) expect(Math.abs(Math.hypot(v[0], v[1]) - R)).toBeLessThan(1e-15);
    // its length: two spans and half the circle, less the chords' sag
    const L = ropeLength(r).total;
    const want = 0.2 + Math.PI * R;
    expect(L).toBeLessThanOrEqual(want);
    expect((want - L) / want).toBeLessThan(LENGTH_ERROR);
    // no corner on the wrap: each turn between chords is one angle step
    const step = angleStep(R, TOL);
    for (const b of bends(r, onWrap[0]!, onWrap[onWrap.length - 1]! + 1)) expect(b).toBeLessThanOrEqual(step + 1e-9);
    // and none where it meets its spans: they are tangent
    const atIn = bends(r, onWrap[0]! - 1, onWrap[0]! + 1)[0]!;
    expect(atIn).toBeLessThanOrEqual(step / 2 + 1e-9);
  });

  it("runs its tension from the incoming span's to the outgoing span's", () => {
    const r = layRope({ nodes: wrapNodes, diameter: D, points: wrapPts, tension: wrapT, pose: () => fixed, turns: null, chord: TOL });
    const onWrap = r.kind.map((k, s) => (k === SEG_WRAP ? s : -1)).filter((s) => s >= 0);
    expect(r.tA[onWrap[0]!]).toBe(3);
    expect(r.tB[onWrap[onWrap.length - 1]!]).toBe(1);
    for (const s of onWrap) expect(r.tB[s]!).toBeLessThanOrEqual(r.tA[s]!);
    const spans = r.kind.map((k, s) => (k === SEG_SPAN ? s : -1)).filter((s) => s >= 0);
    expect(spans.map((s) => r.tA[s])).toEqual([3, 1]);
    expect(describePlace(r.places[r.place[onWrap[0]!]!]!, wrapNodes)).toBe("on wrap 1 (B)");
    expect(describePlace(r.places[r.place[spans[0]!]!]!, wrapNodes)).toBe("span between end 0 (B) and wrap 1 (B)");
  });

  it("takes its whole turns from the run's theta, or from the scene alone", () => {
    // the same points with one more whole turn: theta 3 pi
    const r = layRope({ nodes: wrapNodes, diameter: D, points: wrapPts, tension: wrapT, pose: () => fixed, turns: turnsOf([[1, 3 * Math.PI]], []), chord: TOL });
    const within = (L: number, want: number): void => expect(Math.abs(L - want) / want).toBeLessThan(LENGTH_ERROR);
    within(ropeLength(r).total, 0.2 + 3 * Math.PI * R);
    const one = wrapNodes.map((n, k) => (k === 1 ? { ...n, turns: 1 } : n));
    const s = layRope({ nodes: one, diameter: D, points: wrapPts, tension: null, pose: () => fixed, turns: null, chord: TOL });
    within(ropeLength(s).total, 0.2 + 3 * Math.PI * R);
    expect(wrapAngle(Math.PI / 2, -Math.PI / 2, 0, R, Math.PI, 0)).toBeCloseTo(Math.PI, 12);
    // a helix: theta is dth / sf, which picks the right turn still
    const dz = 0.05;
    const dth = 5 * Math.PI;
    const cap = dth / Math.sqrt(1 + (dz / (R * dth)) ** 2);
    expect(wrapAngle(0, Math.PI, dz, R, cap, 0)).toBeCloseTo(dth, 12);
    // come off the wrap (theta negative: here the same points with the
    // arc's turn taken as -pi): no arc and no chord between the tangent
    // points, one straight line from end to end, and the model's length
    // there (the spans, 0.1 each, and the arc, -pi R) stated beside it
    const off = layRope({ nodes: wrapNodes, diameter: D, points: wrapPts, tension: wrapT, pose: () => fixed, turns: turnsOf([[1, -0.1]], []), chord: TOL });
    expect(off.kind).toEqual([SEG_SPAN]);
    expect(off.undrawn).toBeCloseTo(0.2 - Math.PI * R - 2 * R, 15);
  });

  it("lies on its circle at the body's pose", () => {
    // the pulley's body turned 30 deg about x and moved: the same points in
    // the world, laid in its frame
    const h = Math.PI / 12;
    const Q: Quat = [Math.sin(h), 0, 0, Math.cos(h)];
    const ps: BodyPose = { X: [1, 2, 3], Q, com: [0.01, 0, 0] };
    const w = (p: V3): V3 => {
      const q = rotate(Q, [p[0] - 0.01, p[1], p[2]]);
      return [q[0] + 1, q[1] + 2, q[2] + 3];
    };
    const pts: number[] = [];
    for (let k = 0; k < 5; k++) pts.push(...w([wrapPts[3 * k]!, wrapPts[3 * k + 1]!, wrapPts[3 * k + 2]!]));
    const r = layRope({ nodes: wrapNodes, diameter: D, points: pts, tension: wrapT, pose: () => ps, turns: null, chord: TOL });
    for (let s = 0; s < r.kind.length; s++) {
      if (r.kind[s] !== SEG_WRAP) continue;
      const v = vert(r, s + 1);
      const b = unrotate(Q, [v[0] - 1, v[1] - 2, v[2] - 3]);
      expect(Math.abs(Math.hypot(b[0] + 0.01, b[1]) - R)).toBeLessThan(1e-12);
    }
  });
});

// A drum on the z axis, pitch 2 mm, anchor at angle 0, z 0, with 2.5 turns
// wound: the take-off at angle pi, z = 2.5 x pitch, the free span leaving
// along -y (the helix's tangent there) to an end.
const PITCH = 0.002;
const CZ = PITCH / (2 * Math.PI);
const XS = Math.hypot(R, CZ);
const W = 5 * Math.PI; // 2.5 turns
const drumNode = node({ type: "drum", point: [0, 0, 0], axis: [0, 0, 1], e1: [1, 0, 0], radius: R, pitch: PITCH, anchor: 0, z: 0, wound: W, psi: W });
const takeoff: V3 = [-R, 0, CZ * W];
const drumPts = (ps: BodyPose): number[] => {
  const w = (p: V3): V3 => {
    const q = rotate(ps.Q, [p[0] - ps.com[0], p[1] - ps.com[1], p[2] - ps.com[2]]);
    return [q[0] + ps.X[0], q[1] + ps.X[1], q[2] + ps.X[2]];
  };
  return [...w(takeoff), -R, -0.1, CZ * W];
};

describe("a drum", () => {
  it("draws every wound turn from its anchor to the take-off", () => {
    const nodes = [drumNode, node({ type: "end", body_index: 1, point: [-R, -0.1, CZ * W] })];
    const r = layRope({ nodes, diameter: D, points: drumPts(fixed), tension: [5, 0], pose: () => fixed, turns: turnsOf([], [[0, XS * W]]), chord: TOL });
    expect(r.drums.length).toBe(1);
    const dd = r.drums[0]!;
    expect(dd.turns).toBeCloseTo(2.5, 12);
    expect(dd.anchorVertex).toBe(0);
    // the anchor, and a whole turn on: one pitch up
    const a = vert(r, 0);
    expect(dist(a, [R, 0, 0])).toBeLessThan(1e-15);
    expect(dist(vert(r, dd.perTurn), [R, 0, PITCH])).toBeLessThan(1e-15);
    // the take-off is the trajectory's point; the stored length is wound
    const ti = r.kind.findIndex((k) => k !== SEG_STORED);
    expect(vert(r, ti)).toEqual(takeoff);
    const L = ropeLength(r);
    expect((XS * W - L.stored) / (XS * W)).toBeLessThan(LENGTH_ERROR);
    expect(L.stored).toBeLessThanOrEqual(XS * W);
    // the wound turns carry no tension (stored); the span its own
    for (let s = 0; s < ti; s++) {
      expect(r.kind[s]).toBe(SEG_STORED);
      expect(r.tA[s]).toBeNaN();
    }
    expect(r.tA[ti]).toBe(5);
    // turn by turn in the tooltip
    expect(describePlace(r.places[r.place[0]!]!, nodes)).toBe("wound on B, turn 1 of 3");
    expect(describePlace(r.places[r.place[ti - 1]!]!, nodes)).toBe("wound on B, turn 3 of 3");
  });

  it("turns with its drum: a material point keeps its place in the drum's frame", () => {
    const nodes = [drumNode, node({ type: "end", body_index: 1, point: [-R, -0.1, CZ * W] })];
    // the drum's body turned by alpha about its axis; the cord paid out by
    // the same angle (the take-off stays where the free span pulls it)
    const anchors: V3[] = [];
    for (const alpha of [0, 0.7, 2.1]) {
      const Q: Quat = [0, 0, Math.sin(alpha / 2), Math.cos(alpha / 2)];
      const ps: BodyPose = { X: [0, 0, 0], Q, com: [0, 0, 0] };
      const omega = W - alpha;
      // the take-off at the same world place: angle pi in the world, pi - alpha on the drum
      const tw: V3 = [-R, 0, CZ * omega];
      const pts = [...tw, -R, -0.1, CZ * omega];
      const r = layRope({ nodes, diameter: D, points: pts, tension: [5, 0], pose: (b) => (b === 0 ? ps : fixed), turns: turnsOf([], [[0, XS * omega]]), chord: TOL });
      const dd = r.drums[0]!;
      expect(dd.angle).toBeCloseTo(omega, 9);
      // the anchor and the point a turn from it, in the drum's frame
      for (const j of [0, dd.perTurn]) {
        const v = vert(r, j);
        const b = unrotate(Q, v);
        anchors.push(b);
      }
    }
    for (let k = 2; k < anchors.length; k += 2) {
      expect(dist(anchors[k]!, anchors[0]!)).toBeLessThan(1e-15);
      expect(dist(anchors[k + 1]!, anchors[1]!)).toBeLessThan(1e-15);
    }
  });

  it("at a route's last node runs from the take-off back to the anchor", () => {
    const nodes = [node({ type: "end", body_index: 1, point: [-R, -0.1, CZ * W] }), drumNode];
    const pts = [-R, -0.1, CZ * W, ...takeoff];
    const r = layRope({ nodes, diameter: D, points: pts, tension: [5, 0], pose: () => fixed, turns: turnsOf([], [[1, XS * W]]), chord: TOL });
    const n = r.points.length / 3;
    expect(r.drums[0]!.anchorVertex).toBe(n - 1);
    expect(dist(vert(r, n - 1), [R, 0, 0])).toBeLessThan(1e-15);
    expect(vert(r, 1)).toEqual(takeoff);
    expect(r.kind[0]).toBe(SEG_SPAN);
    expect(r.kind[r.kind.length - 1]).toBe(SEG_STORED);
  });

  it("picks its turn from the wound length, the lay's psi for a scene alone", () => {
    expect(drumAngle(Math.PI, 0, W + 0.3)).toBeCloseTo(W, 12);
    expect(drumAngle(Math.PI, 0, W - 0.3)).toBeCloseTo(W, 12);
    expect(drumAngle(-Math.PI, 0, W)).toBeCloseTo(W, 12);
    const nodes = [drumNode, node({ type: "end", body_index: 1, point: [-R, -0.1, CZ * W] })];
    const alone = layRope({ nodes, diameter: D, points: drumPts(fixed), tension: null, pose: () => fixed, turns: null, chord: TOL });
    expect(alone.drums[0]!.turns).toBeCloseTo(2.5, 12);
    // unwound to its anchor: nothing wound is drawn
    const none = layRope({ nodes, diameter: D, points: drumPts(fixed), tension: [5, 0], pose: () => fixed, turns: turnsOf([], [[0, -XS * Math.PI]]), chord: TOL });
    expect(none.drums.length).toBe(0);
    expect(none.kind).toEqual([SEG_SPAN]);
  });

  it("draws no sliver: a take-off just past a whole step takes that step's vertex", () => {
    const nodes = [drumNode, node({ type: "end", body_index: 1, point: [-R, -0.1, 0] })];
    // wound one whole turn and a hair (well under the tolerance along the helix)
    const omega = 2 * Math.PI + 1e-7;
    const tw: V3 = [R * Math.cos(omega), R * Math.sin(omega), CZ * omega];
    const pts = [...tw, -R, -0.1, CZ * omega];
    const r = layRope({ nodes, diameter: D, points: pts, tension: [5, 0], pose: () => fixed, turns: turnsOf([], [[0, XS * omega]]), chord: TOL });
    const dd = r.drums[0]!;
    // every stored chord at least most of a step: none a sliver
    for (let s = 0; s < r.kind.length; s++) if (r.kind[s] === SEG_STORED) expect(dist(vert(r, s), vert(r, s + 1))).toBeGreaterThan(0.5 * dd.step * R);
    expect(r.kind.filter((k) => k === SEG_STORED).length).toBe(dd.perTurn);
    // and every chord of it is "turn 1 of 1": the hair is not a second turn
    // (it said "of 2" until N.6)
    const words = new Set<string>();
    for (let s = 0; s < r.kind.length; s++) if (r.kind[s] === SEG_STORED) words.add(describePlace(r.places[r.place[s]!]!, nodes));
    expect([...words]).toEqual(["wound on B, turn 1 of 1"]);
    expect(turnsDrawn([0, 1, 2, 3])).toBe(1);
    expect(turnsDrawn([0, 3, 6, 6.6])).toBe(2);
    expect(turnsDrawn([0])).toBe(1);
    // wound less than the tolerance along the helix: nothing on the drum
    const hair = 0.5 * TOL / XS;
    const th: V3 = [R * Math.cos(hair), R * Math.sin(hair), CZ * hair];
    const r2 = layRope({ nodes, diameter: D, points: [...th, -R, -0.1, 0], tension: [5, 0], pose: () => fixed, turns: turnsOf([], [[0, XS * hair]]), chord: TOL });
    expect(r2.drums.length).toBe(0);
    expect(r2.kind).toEqual([SEG_SPAN]);
  });
});

// Rung AH.2 (1.23.0): item 1's drum, from a scene's own numbers.  AH.0's
// audit found the drum's wound turns already drawn from its fields (by the
// cord, rope.ts `winding`: a helix of `radius` rising `pitch` a turn, from
// the anchor's angle and place, `wound` / 2 pi turns of it), and its barrel
// on a mesh-less body at its radius (glyphs.ts `planGlyphs`), so the rung
// adds no drawing.  This test ties that to the shipped mesh-less example
// docs/examples/5-drum: every number it expects is computed from that
// file's fields, read at test time, so a change to the example or to the
// drawing that parts them fails here.
describe("a drum from docs/examples/5-drum's numbers (rung AH.2)", () => {
  interface SceneNode { type: string; body: string; point: V3; axis: V3; radius: number; pitch: number; wound: number; anchor?: number; z?: number }
  interface SceneBody { name: string; kind: string; position?: V3 }
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "docs", "examples", "5-drum", "scene.json"), "utf8")) as {
    bodies: SceneBody[];
    tendons: { cables: { diameter: number; nodes: SceneNode[] }[] };
  };
  const cable = scene.tendons.cables[0]!;
  const sd = cable.nodes[0]!;
  const send = cable.nodes[1]!;
  const di = scene.bodies.findIndex((b) => b.name === sd.body);
  const wi = scene.bodies.findIndex((b) => b.name === send.body);
  // the server's lay (lay.rs `basis`): the axis made unit, e1 the solver's
  // own perpendicular where the scene gives no `ref`; anchor and z default 0
  const a0 = Math.hypot(...sd.axis);
  const axis: V3 = [sd.axis[0] / a0, sd.axis[1] / a0, sd.axis[2] / a0];
  const e1 = perp(axis);
  const e2: V3 = [axis[1] * e1[2] - axis[2] * e1[1], axis[2] * e1[0] - axis[0] * e1[2], axis[0] * e1[1] - axis[1] * e1[0]];
  const anchor = sd.anchor ?? 0;
  const z0 = sd.z ?? 0;
  const Rs = sd.radius;
  const cz = sd.pitch / (2 * Math.PI);
  const xs = Math.hypot(Rs, cz);
  const W = sd.wound;
  // the helix's point at angle t from the anchor (body frame)
  const helix = (t: number): V3 => {
    const c = Math.cos(anchor + t), s = Math.sin(anchor + t), h = z0 + cz * t;
    return [0, 1, 2].map((k) => sd.point[k]! + Rs * (c * e1[k]! + s * e2[k]!) + h * axis[k]!) as V3;
  };
  const drumNodeOf: NodeInfo = { type: "drum", body: sd.body, body_index: di, point: sd.point, axis, e1, radius: Rs, pitch: sd.pitch, anchor, z: z0, wound: W };
  const endNode: NodeInfo = { type: "end", body: send.body, body_index: wi, point: send.point };
  const weightAt = scene.bodies[wi]!.position ?? [0, 0, 0];
  // the drum's body at the scene's pose (its origin, unturned); the weight
  // body's node at its position
  const pts = [...helix(W), ...weightAt];
  const pose = (b: number): BodyPose => (b === di ? fixed : { X: weightAt, Q: I, com: [0, 0, 0] });

  it("winds wound / 2 pi turns rising `pitch` a turn along its axis from the anchor, at `radius`", () => {
    // a scene alone (no run: the scene's `wound`) and a run that read the
    // same wound length (tendon.npz's wound is xs x the angle)
    for (const turns of [null, turnsOf([], [[0, xs * W]])]) {
      const r = layRope({ nodes: [drumNodeOf, endNode], diameter: cable.diameter, points: pts, tension: null, pose, turns, chord: TOL });
      expect(r.drums.length).toBe(1);
      const dd = r.drums[0]!;
      expect(dd.turns).toBeCloseTo(W / (2 * Math.PI), 12);
      expect(dd.anchorVertex).toBe(0);
      // the anchor's vertex, and each whole turn on before the take-off:
      // `pitch` further along the axis.  (5-drum's `wound` is a hair over
      // whole turns, under the chord tolerance along the helix, so the
      // take-off takes the last whole turn's vertex: checked below.)
      const ti = r.kind.findIndex((k) => k !== SEG_STORED);
      expect(ti).toBeGreaterThan(0);
      for (let j = 0; j * dd.perTurn < ti; j++) {
        const v = vert(r, j * dd.perTurn);
        expect(dist(v, helix(2 * Math.PI * j))).toBeLessThan(1e-12);
        const along = (v[0] - sd.point[0]) * axis[0] + (v[1] - sd.point[1]) * axis[1] + (v[2] - sd.point[2]) * axis[2];
        expect(Math.abs(along - (z0 + sd.pitch * j))).toBeLessThan(1e-12);
      }
      // every wound vertex on the drum's circle at `radius` from its axis
      for (let s = 0; s <= ti; s++) {
        const v = vert(r, s);
        const d: V3 = [v[0] - sd.point[0], v[1] - sd.point[1], v[2] - sd.point[2]];
        const h = d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2];
        expect(Math.abs(Math.hypot(d[0] - h * axis[0], d[1] - h * axis[1], d[2] - h * axis[2]) - Rs)).toBeLessThan(1e-12);
      }
      // the take-off at `pitch` x wound / 2 pi along the axis from the anchor's place
      expect(dist(vert(r, ti), helix(W))).toBeLessThan(1e-12);
      // turn by turn in the tooltip, as many as are wound
      const n = Math.round(W / (2 * Math.PI));
      expect(describePlace(r.places[r.place[0]!]!, [drumNodeOf, endNode])).toBe(`wound on ${sd.body}, turn 1 of ${n}`);
      expect(describePlace(r.places[r.place[ti - 1]!]!, [drumNodeOf, endNode])).toBe(`wound on ${sd.body}, turn ${n} of ${n}`);
    }
  });

  it("is drawn on its mesh-less body as a barrel at its radius over the wound span, its anchor's generator solid", () => {
    const bodies: GlyphBody[] = scene.bodies.map((b) => ({ kind: b.kind, hasMesh: false, position: b.position ?? [0, 0, 0], quaternion: I, com: null }));
    const plan = planGlyphs(bodies, [{ name: "cord", diameter: cable.diameter, nodes: [drumNodeOf, endNode] }]);
    const g = plan.glyphs.find((x) => x.role === "drum")!;
    expect(g.body).toBe(di);
    // the surface the cord's centre runs on: radius less half the cord
    expect(g.radius).toBeCloseTo(Rs - cable.diameter / 2, 15);
    expect(g.axis).toEqual(axis);
    expect(g.e1).toEqual(e1);
    expect(g.anchor).toBe(anchor);
    // the winding's span along the axis: from z to z + pitch x wound / 2 pi
    expect(g.span![0]).toBeCloseTo(z0, 15);
    expect(g.span![1]).toBeCloseTo(z0 + sd.pitch * (W / (2 * Math.PI)), 15);
    expect(drumSpan(drumNodeOf)).toEqual(g.span);
    // the barrel covers the span
    const half = g.length / 2;
    const mid = (g.centre[0] - sd.point[0]) * axis[0] + (g.centre[1] - sd.point[1]) * axis[1] + (g.centre[2] - sd.point[2]) * axis[2];
    expect(mid - half).toBeLessThanOrEqual(g.span![0]);
    expect(mid + half).toBeGreaterThanOrEqual(g.span![1]);
    const gs = generators(g);
    expect(gs[0]).toEqual({ angle: anchor, solid: true });
    expect(gs.slice(1).every((x) => !x.solid)).toBe(true);
    // the drum is its glyph: no marker on its body
    expect(plan.glyphs.some((x) => x.role === "marker" && x.body === di)).toBe(false);
  });
});

describe("a via", () => {
  const nodes = (bend: number | null): NodeInfo[] => [
    node({ type: "end", point: [-1, 0, 0] }),
    node({ type: "via", point: [0, 0, 0], bend_radius: bend }),
    node({ type: "end", point: [0, 1, 0] }),
  ];
  const pts = [-1, 0, 0, 0, 0, 0, 0, 1, 0];

  it("with no radius stays a corner: the model's own angle", () => {
    const r = layRope({ nodes: nodes(null), diameter: D, points: pts, tension: [2, 2], pose: () => fixed, turns: null, chord: TOL });
    expect(r.kind).toEqual([SEG_SPAN, SEG_SPAN]);
    expect(bends(r)[0]).toBeCloseTo(Math.PI / 2, 12);
  });

  it("with a radius is a fillet of it, tangent to both spans", () => {
    const Rb = 0.05;
    const r = layRope({ nodes: nodes(Rb), diameter: D, points: pts, tension: [2, 1], pose: () => fixed, turns: null, chord: TOL });
    const f = r.kind.map((k, s) => (k === SEG_FILLET ? s : -1)).filter((s) => s >= 0);
    expect(f.length).toBeGreaterThan(4);
    const c: V3 = [-Rb, Rb, 0];
    for (const s of f) expect(Math.abs(dist(vert(r, s + 1), c) - Rb)).toBeLessThan(1e-12);
    expect(dist(vert(r, f[0]!), [-Rb, 0, 0])).toBeLessThan(1e-12);
    expect(dist(vert(r, f[f.length - 1]! + 1), [0, Rb, 0])).toBeLessThan(1e-12);
    for (const b of bends(r)) expect(b).toBeLessThanOrEqual(angleStep(Rb, TOL) + 1e-9);
    // its length: the corner's less 2 R tan(45) - R pi / 2
    const want = 2 - (2 * Rb - (Rb * Math.PI) / 2);
    expect(ropeLength(r).total).toBeLessThanOrEqual(want);
    expect((want - ropeLength(r).total) / want).toBeLessThan(LENGTH_ERROR);
    expect(r.tA[f[0]!]).toBe(2);
    expect(r.tB[f[f.length - 1]!]).toBe(1);
    expect(describePlace(r.places[r.place[f[0]!]!]!, nodes(Rb))).toBe("round via 1 (B)");
    // the model's length is the corner's (route.rs: a via is a point):
    // what the fillet cuts off is stated, and the drawn line plus it is
    // the corner's length
    const cut = 2 * Rb - (Rb * Math.PI) / 2;
    expect(r.undrawn).toBeCloseTo(cut, 15);
    expect(r.places[r.place[f[0]!]!]).toEqual({ kind: "via", node: 1, undrawn: r.undrawn });
    expect(Math.abs(ropeLength(r).total + r.undrawn - 2) / 2).toBeLessThan(LENGTH_ERROR);
    const mm = (m: number): string => `${(m * 1000).toFixed(3)} mm`;
    expect(undrawnNote(r.places[r.place[f[0]!]!]!, mm)).toBe(`the model's length here is the sharp corner's, ${mm(cut)} longer than drawn`);
    // a corner and a span state nothing
    expect(undrawnNote({ kind: "span", from: 0, to: 1 }, mm)).toBeNull();
    const sharp = layRope({ nodes: nodes(null), diameter: D, points: pts, tension: [2, 2], pose: () => fixed, turns: null, chord: TOL });
    expect(sharp.undrawn).toBe(0);
  });

  it("never reaches past half a span: the radius shrinks to fit", () => {
    const r = layRope({ nodes: nodes(10), diameter: D, points: pts, tension: [2, 1], pose: () => fixed, turns: null, chord: TOL });
    const f = r.kind.map((k, s) => (k === SEG_FILLET ? s : -1)).filter((s) => s >= 0);
    expect(dist(vert(r, f[0]!), [-0.5, 0, 0])).toBeLessThan(1e-12);
  });
});

// A wrap come off (rung M.4a): a pulley of radius R on the z axis, the
// cord's ends at (-d, -h) and (d, -h) with h > R, the line between them
// clear of the pulley.  route.rs's `wrap` then finds its tangent points on
// the far side (tin from A, tout to B, dth = tout - tin < 0), and the
// model's length is the tangent spans plus a negative arc, ha + hb + R dth.
describe("a wrap come off", () => {
  const d = 0.03;
  const lay = (h: number, dzOut = 0) => {
    const A: V3 = [-d, -h, 0];
    const B: V3 = [d, -h, 0];
    const ra = Math.hypot(A[0], A[1]);
    const tin = Math.atan2(A[1], A[0]) + Math.acos(R / ra);
    const tout = Math.atan2(B[1], B[0]) - Math.acos(R / ra);
    let dth = tout - tin;
    dth -= 2 * Math.PI * Math.round(dth / (2 * Math.PI));
    const at = (t: number, z: number): V3 => [R * Math.cos(t), R * Math.sin(t), z];
    const pin = at(tin, 0);
    const pout = at(tin + dth, dzOut);
    const pts = [...A, ...pin, ...at(tin + dth / 2, dzOut / 2), ...pout, ...B];
    const ns: NodeInfo[] = [
      node({ type: "end", point: A }),
      node({ type: "wrap", point: [0, 0, 0], axis: [0, 0, 1], e1: [1, 0, 0], radius: R, turns: 0 }),
      node({ type: "end", point: B }),
    ];
    const cap = dth === 0 ? 0 : dth / Math.sqrt(1 + (dzOut / (R * dth)) ** 2);
    const r = layRope({ nodes: ns, diameter: D, points: pts, tension: [3, 3, 1, 1], pose: () => fixed, turns: turnsOf([[1, cap]], []), chord: TOL });
    const model = dist(A, pin) + Math.sign(dth) * Math.hypot(R * dth, dzOut) + dist(pout, B);
    return { r, dth, model, A, B, ns };
  };

  it("is drawn straight from the node before it to the node after it, no fold", () => {
    const { r, dth, A, B } = lay(1.1 * R);
    expect(dth).toBeLessThan(0);
    expect(r.exact).toBe(true);
    expect(r.kind).toEqual([SEG_SPAN]);
    expect(vert(r, 0)).toEqual(A);
    expect(vert(r, 1)).toEqual(B);
    expect(bends(r)).toEqual([]);
    // its tension runs from the span in to the span out
    expect([r.tA[0], r.tB[0]]).toEqual([3, 1]);
  });

  it("states what the model has beyond the line: drawn plus stated is the model's length", () => {
    for (const h of [1.001, 1.1, 1.5, 3]) {
      const { r, model, dth } = lay(h * R);
      expect(dth).toBeLessThan(0);
      expect(Math.abs(ropeLength(r).total + r.undrawn - model)).toBeLessThan(1e-15);
      // the model's length is more than the straight line's, the
      // shortest between the two points: no straight line draws it
      expect(r.undrawn).toBeGreaterThan(0);
      expect(r.undrawn).toBeCloseTo(model - 2 * d, 15);
    }
    // and on a helix: the arc's length is hypot(R dth, dz)
    const { r, model } = lay(1.2 * R, 0.002);
    expect(Math.abs(ropeLength(r).total + r.undrawn - model)).toBeLessThan(1e-15);
  });

  it("names the place and states the difference in the hover's words", () => {
    const { r, ns } = lay(1.1 * R);
    const p = r.places[r.place[0]!]!;
    expect(p).toEqual({ kind: "off", from: 0, to: 2, nodes: [1], undrawn: r.undrawn });
    expect(describePlace(p, ns)).toBe("off wrap 1 (B), straight between end 0 (B) and end 2 (B)");
    const mm = (m: number): string => `${(m * 1000).toFixed(4)} mm`;
    expect(undrawnNote(p, mm)).toBe(`the model's length here, a negative arc on the wrap, is ${mm(r.undrawn)} longer than drawn`);
  });

  it("is an arc again once the wrap's turn is above zero", () => {
    // the line from A to B through the pulley: tangent points on the near
    // side, dth > 0, an arc and nothing stated
    const { r, dth, model } = lay(0.9 * R);
    expect(dth).toBeGreaterThan(0);
    expect(r.kind.includes(SEG_WRAP)).toBe(true);
    expect(r.undrawn).toBe(0);
    expect(Math.abs(ropeLength(r).total - model) / model).toBeLessThan(LENGTH_ERROR);
  });
});

// A belt (rung AB.7, 1.18.0): a closed cord over two pulleys on the z axis,
// A at the origin and B at SPAN along x, each of radius R, the cord turning
// positively about z round each (the half wrap above, twice).  The
// polyline is the server's (PROTOCOL.md, "A belt"): each wrap's
// in-tangent, marker and out-tangent, then the first point again; its
// tensions one a polyline segment, a wrap's in-tangent starting a piece of
// the segment before it (the closing one, B to A, for A).
const SPAN = 0.1;
const beltNodes: NodeInfo[] = [
  node({ type: "wrap", body: "A", body_index: 0, point: [0, 0, 0], axis: [0, 0, 1], e1: [1, 0, 0], radius: R, turns: 0 }),
  node({ type: "wrap", body: "B", body_index: 1, point: [SPAN, 0, 0], axis: [0, 0, 1], e1: [1, 0, 0], radius: R, turns: 0 }),
];
const beltPts = [0, R, 0, -R, 0, 0, 0, -R, 0, SPAN, -R, 0, SPAN + R, 0, 0, SPAN, R, 0, 0, R, 0];
/** The tight side's (segment 0, A to B) and the slack side's (segment 1,
 *  B back to A) tensions, and each polyline segment's. */
const TIGHT = 5;
const SLACK = 2;
const beltT = [SLACK, TIGHT, TIGHT, TIGHT, SLACK, SLACK];
const belt = (extra: Partial<Parameters<typeof layRope>[0]> = {}): Rope =>
  layRope({ nodes: beltNodes, diameter: D, points: beltPts, tension: beltT, pose: () => fixed, turns: null, chord: TOL, closed: true, ...extra });

describe("a closed cord (a belt, AB.7)", () => {
  it("is laid round both pulleys, its first and last points joined, with no end", () => {
    const r = belt();
    expect(r.exact).toBe(true);
    const n = r.points.length / 3;
    // joined: the same point, not near it (the lay starts at node 0's
    // out-tangent and ends there after node 0's arc)
    expect(vert(r, n - 1)).toEqual(vert(r, 0));
    expect(vert(r, 0)).toEqual([0, -R, 0]);
    // every wrap an arc on its circle, the spans straight between
    const onWrap = r.kind.map((k, s) => (k === SEG_WRAP ? s : -1)).filter((s) => s >= 0);
    expect(onWrap.length).toBeGreaterThan(16);
    for (const s of onWrap)
      for (const v of [vert(r, s), vert(r, s + 1)]) {
        const c = v[0] > SPAN / 2 ? SPAN : 0;
        expect(Math.abs(Math.hypot(v[0] - c, v[1]) - R)).toBeLessThan(1e-15);
      }
    expect(r.kind.filter((k) => k === SEG_SPAN).length).toBe(2);
    // its length: two spans and a whole circle (two halves), less the sag
    const L = ropeLength(r).total;
    const want = 2 * SPAN + 2 * Math.PI * R;
    expect(L).toBeLessThanOrEqual(want);
    expect((want - L) / want).toBeLessThan(LENGTH_ERROR);
    // no corner anywhere, the join included: the last segment turns into
    // the first by no more than an angle step
    const step = angleStep(R, TOL);
    for (const b of bends(r)) expect(b).toBeLessThanOrEqual(step + 1e-9);
    const a = vert(r, n - 2), b0 = vert(r, 0), c = vert(r, 1);
    const u: V3 = [b0[0] - a[0], b0[1] - a[1], b0[2] - a[2]];
    const v: V3 = [c[0] - b0[0], c[1] - b0[1], c[2] - b0[2]];
    const cos = (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]) / (Math.hypot(...u) * Math.hypot(...v));
    expect(Math.acos(Math.min(1, cos))).toBeLessThanOrEqual(step + 1e-9);
    // no drum, nothing stored, nothing undrawn
    expect(r.drums).toEqual([]);
    expect(r.undrawn).toBe(0);
  });

  it("names its closing span by its two nodes, and each arc by its pulley", () => {
    const r = belt();
    const words = r.places.map((p) => describePlace(p, beltNodes));
    // in the order laid: from node 0's out-tangent, node 0's arc last
    expect(words).toEqual(["span between wrap 0 (A) and wrap 1 (B)", "on wrap 1 (B)", "span between wrap 1 (B) and wrap 0 (A)", "on wrap 0 (A)"]);
    // the closing span: from the last node to the first
    expect(r.places).toContainEqual({ kind: "span", from: 1, to: 0 });
    expect(r.places).toContainEqual({ kind: "span", from: 0, to: 1 });
    // hovered span by span: each drawn segment has a place, the closing
    // span's segments the last before node 0's arc
    const closing = r.places.findIndex((p) => p.kind === "span" && p.from === 1);
    const arc0 = r.places.findIndex((p) => p.kind === "wrap" && p.node === 0);
    const segs = r.place.map((p, s) => (p === closing ? s : -1)).filter((s) => s >= 0);
    expect(segs.length).toBe(1);
    expect(r.place.slice(segs[0]! + 1).every((p) => p === arc0)).toBe(true);
    expect(r.place[0]).not.toBe(arc0);
  });

  it("carries each side's tension: the tight span, the slack closing span, each arc between", () => {
    const r = belt();
    const spanOf = (from: number): number => r.place.findIndex((p) => r.places[p]!.kind === "span" && (r.places[p] as { from: number }).from === from);
    expect([r.tA[spanOf(0)], r.tB[spanOf(0)]]).toEqual([TIGHT, TIGHT]);
    expect([r.tA[spanOf(1)], r.tB[spanOf(1)]]).toEqual([SLACK, SLACK]);
    // node 0's arc from the slack side into the tight, node 1's back
    const arc = (k: number): number[] => r.place.map((p, s) => (r.places[p]!.kind === "wrap" && (r.places[p] as { node: number }).node === k ? s : -1)).filter((s) => s >= 0);
    const a0 = arc(0), a1 = arc(1);
    expect([r.tA[a0[0]!], r.tB[a0[a0.length - 1]!]]).toEqual([SLACK, TIGHT]);
    expect([r.tA[a1[0]!], r.tB[a1[a1.length - 1]!]]).toEqual([TIGHT, SLACK]);
  });

  it("is drawn through its points where it is not said to be closed, or its points are not a closed route's", () => {
    // an answer without the summary's `closed` (a server before AB.6): the
    // polyline holds one point more than the nodes' and is drawn as given
    const open = layRope({ nodes: beltNodes, diameter: D, points: beltPts, tension: beltT, pose: () => fixed, turns: null, chord: TOL });
    expect(open.exact).toBe(false);
    expect(open.points).toEqual(beltPts);
    // closed, but the points one short (not the server's closed polyline)
    const short = belt({ points: beltPts.slice(0, -3), tension: beltT.slice(0, -1) });
    expect(short.exact).toBe(false);
  });

  it("draws no end knot: a closed route has no end node", () => {
    const bodies = [0, 1].map((i): GlyphBody => ({ kind: "hinge", hasMesh: false, position: [i * SPAN, 0, 0], quaternion: I, com: [0, 0, 0] }));
    const plan = planGlyphs(bodies, [{ name: "belt", diameter: D, nodes: beltNodes, closed: true }]);
    expect(plan.glyphs.filter((g) => g.role === "end")).toEqual([]);
    expect(plan.glyphs.filter((g) => g.role === "wrap").map((g) => g.node)).toEqual([0, 1]);
  });
});

// A closed cord's every node an inner node (rung AB.7, attempt 2): the
// lay starts at the first node it can draw with no neighbour's help (not a
// wrap come off, not a via with a fillet), so node 0 is laid as any inner
// node is.  Attempt 1 started at node 0 whatever it was: its verifier's
// probes, a node 0 come off drawn as a chord across its pulley and a node
// 0 with a bend radius drawn as a corner, are the first two cases here.
describe("a closed cord's node 0 is an inner node (AB.7)", () => {
  // A closed route from a list of nodes: a via's point, or a pulley of
  // radius R at a centre, the cord turning positively about z round it
  // (its tangent points from the drawn neighbours either side).  Its
  // polyline as the server sends it: each node's points, the first again.
  type Spec = { via: V3; bend?: number } | { wrap: V3 };
  const tangent = (from: V3, C: V3, leaving: boolean): V3 => {
    // the point p on the circle with (p - from) square to (p - C), the
    // centre on the cord's left as it runs (positive turning)
    const dx = from[0] - C[0], dy = from[1] - C[1];
    const a0 = Math.atan2(dy, dx);
    const da = Math.acos(R / Math.hypot(dx, dy));
    for (const a of [a0 + da, a0 - da]) {
      const p: V3 = [C[0] + R * Math.cos(a), C[1] + R * Math.sin(a), 0];
      const run: V3 = leaving ? [from[0] - p[0], from[1] - p[1], 0] : [p[0] - from[0], p[1] - from[1], 0];
      const toC: V3 = [C[0] - p[0], C[1] - p[1], 0];
      if (run[0] * toC[1] - run[1] * toC[0] > 0) return p;
    }
    return [NaN, NaN, NaN];
  };
  const route = (specs: Spec[], theta: [number, number][] = [], drawnAs?: (k: number) => V3) => {
    const n = specs.length;
    const ref = (k: number): V3 => {
      const sp = specs[((k % n) + n) % n]!;
      return "via" in sp ? sp.via : drawnAs!(((k % n) + n) % n);
    };
    const ns: NodeInfo[] = specs.map((sp, k) =>
      "via" in sp
        ? node({ type: "via", body: `V${k}`, point: sp.via, ...(sp.bend ? { bend_radius: sp.bend } : {}) })
        : node({ type: "wrap", body: `W${k}`, point: sp.wrap, axis: [0, 0, 1], e1: [1, 0, 0], radius: R, turns: 0 }),
    );
    const pts: number[] = [];
    const per: V3[][] = specs.map((sp, k) => {
      if ("via" in sp) return [sp.via];
      const C = sp.wrap;
      const pin = tangent(ref(k - 1), C, false);
      const pout = tangent(ref(k + 1), C, true);
      const ai = Math.atan2(pin[1] - C[1], pin[0] - C[0]);
      let ao = Math.atan2(pout[1] - C[1], pout[0] - C[0]);
      while (ao < ai) ao += 2 * Math.PI;
      const am = (ai + ao) / 2;
      return [pin, [C[0] + R * Math.cos(am), C[1] + R * Math.sin(am), 0], pout];
    });
    for (const q of per) for (const p of q) pts.push(...p);
    pts.push(...per[0]![0]!);
    const tension = Array.from({ length: pts.length / 3 - 1 }, (_, i) => 1 + i);
    const r = layRope({ nodes: ns, diameter: D, points: pts, tension, pose: () => fixed, turns: turnsOf(theta, []), chord: TOL, closed: true });
    return { r, ns, per };
  };
  const words = (r: Rope, ns: NodeInfo[]): string[] => r.places.map((p) => describePlace(p, ns));
  const last = (r: Rope): V3 => vert(r, r.points.length / 3 - 1);

  // A pulley clear of the line between its neighbours (the M.4a case
  // above, closed by a third via below): A and B at h = 1.1 R under it, so
  // its tangent points are on the far side and its arc negative.
  const d = 0.03;
  const h = 1.1 * R;
  const A: V3 = [-d, -h, 0];
  const B: V3 = [d, -h, 0];
  const Q: V3 = [0, -0.08, 0];
  const offRoute = (at: number) => {
    // the route A, pulley, B, Q round, rotated so the pulley is node `at`
    const ring: Spec[] = [{ wrap: [0, 0, 0] }, { via: B }, { via: Q }, { via: A }];
    const specs = Array.from({ length: 4 }, (_, k) => ring[(k - at + 4) % 4]!);
    // the far-side tangent points (route.rs's lay for a wrap come off)
    const ra = Math.hypot(A[0], A[1]);
    const tin = Math.atan2(A[1], A[0]) + Math.acos(R / ra);
    const tout = Math.atan2(B[1], B[0]) - Math.acos(R / ra);
    let dth = tout - tin;
    dth -= 2 * Math.PI * Math.round(dth / (2 * Math.PI));
    const on = (t: number): V3 => [R * Math.cos(t), R * Math.sin(t), 0];
    const ns: NodeInfo[] = specs.map((sp, k) => ("via" in sp ? node({ type: "via", body: `V${k}`, point: sp.via }) : node({ type: "wrap", body: "P", point: [0, 0, 0], axis: [0, 0, 1], e1: [1, 0, 0], radius: R, turns: 0 })));
    const pts: number[] = [];
    for (const sp of specs) pts.push(...("via" in sp ? sp.via : [...on(tin), ...on(tin + dth / 2), ...on(tin + dth)]));
    pts.push(...pts.slice(0, 3));
    const tension = Array.from({ length: pts.length / 3 - 1 }, (_, i) => 1 + i);
    const r = layRope({ nodes: ns, diameter: D, points: pts, tension, pose: () => fixed, turns: turnsOf([[at, dth]], []), chord: TOL, closed: true });
    const model = dist(A, on(tin)) + R * dth + dist(on(tin + dth), B);
    return { r, ns, dth, model };
  };

  it("passes over a node 0 come off as an inner wrap is: an off place, its arc stated, not a chord across it", () => {
    for (const at of [0, 1, 2, 3]) {
      const { r, ns, dth, model } = offRoute(at);
      expect(dth).toBeLessThan(0);
      expect(r.exact).toBe(true);
      // its neighbours A (node at - 1) and B (node at + 1), by their own indices
      const from = (at + 3) % 4, to = (at + 1) % 4;
      const off = r.places.filter((p) => p.kind === "off");
      expect(off).toEqual([{ kind: "off", from, to, nodes: [at], undrawn: r.undrawn }]);
      expect(describePlace(off[0]!, ns)).toBe(`off wrap ${at} (P), straight between via ${from} (V${from}) and via ${to} (V${to})`);
      // nothing drawn on the pulley, and the model's length stated
      expect(r.kind.includes(SEG_WRAP)).toBe(false);
      expect(r.places.some((p) => p.kind === "wrap")).toBe(false);
      expect(r.undrawn).toBeCloseTo(model - 2 * d, 15);
      expect(r.undrawn).toBeGreaterThan(0);
      const drawn = 2 * d + dist(B, Q) + dist(Q, A);
      expect(Math.abs(ropeLength(r).total - drawn)).toBeLessThan(1e-15);
      // joined, the same entry: the lay's first point and its last
      expect(last(r)).toEqual(vert(r, 0));
      // every segment the route has is drawn: three lines
      expect(r.kind).toEqual([SEG_SPAN, SEG_SPAN, SEG_SPAN]);
    }
  });

  it("marks an event on either segment beside a wrap come off, the closing one included (the line holds both)", () => {
    // the pulley the last node (3): the off line from node 2 (A) round to
    // node 0 (B), over segment 2 (A to the pulley) and 3 (the closing one)
    for (const at of [0, 1, 2, 3]) {
      const { r, ns } = offRoute(at);
      const offLine = r.place.findIndex((p) => r.places[p]!.kind === "off");
      for (let seg = 0; seg < 4; seg++) {
        const marked = markedSegments({ body: null, cable: 0, segment: seg, node: null, point: null }, r.place, r.places, ns);
        // segment at - 1 runs into the pulley, segment at out of it
        const beside = seg === at || seg === (at + 3) % 4;
        expect(marked.length).toBe(1);
        expect(marked.includes(offLine)).toBe(beside);
      }
      // the pulley's own route_unwrap: the line past it
      expect(markedSegments({ body: null, cable: 0, segment: null, node: at, point: null }, r.place, r.places, ns)).toEqual([offLine]);
    }
  });

  it("rounds a via 0 with a bend radius as an inner via is", () => {
    // via 0 and via 2 either side of a pulley, both with a bend radius:
    // the lay starts at the pulley (node 1), the first node drawn alone
    const Rb = 0.005;
    const C: V3 = [0.1, 0.05, 0];
    const { r, ns, per } = route([{ via: [0, 0, 0], bend: Rb }, { wrap: C }, { via: [0, 0.1, 0], bend: Rb }]);
    expect(r.exact).toBe(true);
    expect(words(r, ns)).toEqual(["span between wrap 1 (W1) and via 2 (V2)", "round via 2 (V2)", "span between via 2 (V2) and via 0 (V0)", "round via 0 (V0)", "span between via 0 (V0) and wrap 1 (W1)", "on wrap 1 (W1)"]);
    expect(last(r)).toEqual(vert(r, 0));
    expect(vert(r, 0)).toEqual(per[1]![2]!);
    // each fillet its corner's: both a right-angle-and-a-bit bend, the
    // room a span's half, R tan(beta / 2) under it; drawn plus stated
    // is the model's corners
    const corners = dist([0, 0, 0], per[1]![0]!) + dist(per[1]![2]!, [0, 0.1, 0]) + 0.1;
    const ai = Math.atan2(per[1]![0]![1] - C[1], per[1]![0]![0] - C[0]);
    let ao = Math.atan2(per[1]![2]![1] - C[1], per[1]![2]![0] - C[0]);
    while (ao < ai) ao += 2 * Math.PI;
    const model = corners + R * (ao - ai);
    expect(Math.abs(ropeLength(r).total + r.undrawn - model) / model).toBeLessThan(LENGTH_ERROR);
    const fillet = (k: number) => r.places.find((p) => p.kind === "via" && p.node === k) as { undrawn: number };
    for (const k of [0, 2]) expect(fillet(k).undrawn).toBeGreaterThan(0);
    // no corner anywhere, the join included
    const step = Math.max(angleStep(R, TOL), angleStep(Rb, TOL));
    for (const b of bends(r)) expect(b).toBeLessThanOrEqual(step + 1e-9);
  });

  it("starts at a via's fillet where every node is one, its fillet laid last and its last point the first", () => {
    const Rb = 0.005;
    const V: V3[] = [[0, 0, 0], [0.1, 0, 0], [0, 0.1, 0]];
    const { r, ns } = route(V.map((v) => ({ via: v, bend: Rb })));
    expect(r.exact).toBe(true);
    expect(words(r, ns)).toEqual(["span between via 0 (V0) and via 1 (V1)", "round via 1 (V1)", "span between via 1 (V1) and via 2 (V2)", "round via 2 (V2)", "span between via 2 (V2) and via 0 (V0)", "round via 0 (V0)"]);
    expect(last(r)).toEqual(vert(r, 0));
    // the start: via 0's fillet's out point, t = Rb tan(beta / 2) along
    // the span to via 1 (beta a right angle there, the room not binding)
    expect(dist(vert(r, 0), [Rb, 0, 0])).toBeLessThan(1e-15);
    // each fillet the size it is when inner: 2 t - R beta, t = R tan(beta / 2)
    const cut = (beta: number): number => 2 * Rb * Math.tan(beta / 2) - Rb * beta;
    const by = (k: number) => (r.places.find((p) => p.kind === "via" && p.node === k) as { undrawn: number }).undrawn;
    expect(by(0)).toBeCloseTo(cut(Math.PI / 2), 15);
    expect(by(1)).toBeCloseTo(cut((3 * Math.PI) / 4), 15);
    expect(by(2)).toBeCloseTo(cut((3 * Math.PI) / 4), 15);
    const perimeter = 0.2 + 0.1 * Math.SQRT2;
    expect(Math.abs(ropeLength(r).total + r.undrawn - perimeter) / perimeter).toBeLessThan(LENGTH_ERROR);
    const step = angleStep(Rb, TOL);
    for (const b of bends(r)) expect(b).toBeLessThanOrEqual(step + 1e-9);
  });

  it("is drawn through its points where every wrap has come off (no node to lay from)", () => {
    const r = belt({ turns: turnsOf([[0, -0.1], [1, -0.1]], []) });
    expect(r.exact).toBe(false);
    expect(r.points).toEqual(beltPts);
    // one come off, the other drawn: the lay starts at it and the line
    // from it round to itself holds every segment
    const one = belt({ turns: turnsOf([[0, -0.1]], []) });
    expect(one.exact).toBe(true);
    expect(one.places.find((p) => p.kind === "off")).toMatchObject({ from: 1, to: 1, nodes: [0] });
    for (const seg of [0, 1]) expect(markedSegments({ body: null, cable: 0, segment: seg, node: null, point: null }, one.place, one.places, beltNodes).length).toBe(1);
  });

  it("lays a belt whose every node is plain from node 0, as before", () => {
    // the ladder's belts (two pulleys, both wrapped): s = 0
    const r = belt();
    expect(r.places[0]).toEqual({ kind: "span", from: 0, to: 1 });
    expect(r.places[r.places.length - 1]).toEqual({ kind: "wrap", node: 0 });
  });
});

describe("a cord whose points are not the model's", () => {
  it("is drawn through its points as given", () => {
    const r = layRope({ nodes: wrapNodes, diameter: D, points: [0, 0, 0, 1, 0, 0], tension: [4], pose: () => fixed, turns: null, chord: TOL });
    expect(r.exact).toBe(false);
    expect(r.points).toEqual([0, 0, 0, 1, 0, 0]);
    expect(r.tA).toEqual([4]);
    expect(describePlace(r.places[0]!, wrapNodes)).toBe("segment 0");
  });
});

describe("the point cap", () => {
  it("widens the tolerance of every cord together", () => {
    const nodes = [drumNode, node({ type: "end", body_index: 1, point: [-R, -0.1, CZ * W] })];
    const one = { nodes, diameter: D, points: drumPts(fixed), tension: [5, 0], pose: () => fixed, turns: null, chord: 1e-6 };
    const fine = layRopes([one, one], 1e9);
    const n = fine.reduce((a, r) => a + r.points.length / 3, 0);
    const capped = layRopes([one, one], n / 2);
    const m = capped.reduce((a, r) => a + r.points.length / 3, 0);
    expect(m).toBeLessThanOrEqual(n / 2);
    expect(capped[0]!.drums[0]!.turns).toBeCloseTo(2.5, 12);
  });
});

describe("/api/turns", () => {
  it("parses a chunk into each cord's turns a frame, by name", () => {
    const j = {
      first: 10, count: 2, frames: 20,
      cables: [
        { name: "b", wraps: [1], theta: [[3.1], [3.2]], drums: [0], wound: [[0.5], [0.4]] },
        { name: "a", wraps: [], theta: [], drums: [], wound: [] },
      ],
    };
    const f = parseTurns(j, ["a", "b", "c"]);
    expect(f.length).toBe(2);
    expect(f[1]![1]!.theta.get(1)).toBe(3.2);
    expect(f[1]![1]!.wound.get(0)).toBe(0.4);
    expect(f[0]![0]!.theta.size).toBe(0);
    expect(f[0]![2]).toBeNull();
  });
});

// Rung AH.6 (goal-v1.23.0's item 3, the owner's ruling Q6 (a)): a cord's
// spans at the scene's `width`, a band; without it round at its diameter,
// as N.3 drew it (radius half the diameter, none for no diameter).
describe("a cord's section: round, or a band at its width (rung AH.6)", () => {
  it("is round at half its diameter without a width, absent or null, as before", () => {
    for (const w of [undefined, null, 0, -1, NaN]) {
      expect(cordSection(0.003, w)).toEqual({ radius: 0.0015, half: null });
      expect(cordSection(null, w)).toEqual({ radius: 0, half: null });
    }
  });
  it("is a band its width wide and its diameter thick, or a share of its width thick without one", () => {
    expect(cordSection(0.003, 0.012)).toEqual({ radius: 0.0015, half: 0.006 });
    expect(cordSection(null, 0.012)).toEqual({ radius: (BAND_THICKNESS_SHARE * 0.012) / 2, half: 0.006 });
  });
  it("names the band where the scene gives a width, nothing without one", () => {
    expect(bandWords(0.01, (m) => `${m * 1000} mm`)).toBe("drawn as a band 10 mm wide, the scene's");
    for (const w of [undefined, null, 0, NaN]) expect(bandWords(w, String)).toBeNull();
  });
  it("lays a band's width along the normal of its path's plane, none for a straight cord", () => {
    // docs/examples/20-belt's belt round its three pulleys in the xy plane
    const belt = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "docs", "examples", "20-belt", "scene.json"), "utf8"));
    const centres: number[][] = belt.tendons.cables[0].nodes.map((n: { body: string; point: number[] }) => {
      const b = belt.bodies.find((x: { name: string; position?: number[] }) => x.name === n.body);
      const at = b.position ?? [0, 0, 0];
      return [0, 1, 2].map((k) => at[k] + n.point[k]);
    });
    const a = bandAcross([...centres.flat(), ...centres[0]!])!;
    expect(Math.abs(a[2])).toBeCloseTo(1, 12);
    expect(bandAcross([0, 0, 0, 1, 0, 0, 2, 0, 0])).toBeNull();
    expect(bandAcross([0, 0, 0, 1, 1, 1])).toBeNull();
  });
});

// rung AN.4 (2.0.0's item 3): a run with no cord.  /api/turns answers its
// chunks with `cables: []` and /api/nodes with `cables: []`; each frame then
// has no cord's turns, and no rope is laid: nothing drawn, nothing refused.
describe("a run with no cord", () => {
  it("parses /api/turns' empty cords to a frame of nothing each", () => {
    const answer = { first: 0, count: 3, frames: 401, cables: [] };
    expect(parseTurns(answer, [])).toEqual([[], [], []]);
  });

  it("lays no rope", () => {
    expect(layRopes([])).toEqual([]);
  });
});
