import { describe, expect, it } from "vitest";
import type { NodeInfo } from "./api";
import type { Quat, V3 } from "./glyphs";
import { rotate, unrotate } from "./glyphs";
import {
  LENGTH_ERROR,
  SEG_FILLET,
  SEG_SPAN,
  SEG_STORED,
  SEG_WRAP,
  angleStep,
  describePlace,
  drumAngle,
  turnsDrawn,
  layRope,
  layRopes,
  parseTurns,
  ropeLength,
  wrapAngle,
  type BodyPose,
  type CordTurns,
  type Rope,
} from "./rope";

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
    // come off the wrap (theta negative): a straight chord, no arc
    const off = layRope({ nodes: wrapNodes, diameter: D, points: wrapPts, tension: wrapT, pose: () => fixed, turns: turnsOf([[1, -0.1]], []), chord: TOL });
    expect(off.kind.filter((k) => k === SEG_WRAP).length).toBe(1);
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
  });

  it("never reaches past half a span: the radius shrinks to fit", () => {
    const r = layRope({ nodes: nodes(10), diameter: D, points: pts, tension: [2, 1], pose: () => fixed, turns: null, chord: TOL });
    const f = r.kind.map((k, s) => (k === SEG_FILLET ? s : -1)).filter((s) => s >= 0);
    expect(dist(vert(r, f[0]!), [-0.5, 0, 0])).toBeLessThan(1e-12);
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
