import { describe, expect, it } from "vitest";
import type { RGB } from "./tension";
import * as fs from "node:fs";
import * as path from "node:path";
import { CAP_RINGS, CAP_VERTICES, RADIAL, TubeBuffer, ringRadius } from "./tube";
import { TUBE_DEFAULT_CASES } from "./tubecases";
import { bandAcross, cordSection } from "./rope";

type V3 = [number, number, number];
const RED: RGB = [1, 0, 0];
const GREY: RGB = [0.5, 0.5, 0.5];
const r = 0.002;

const vtx = (t: TubeBuffer, i: number): V3 => [t.position[3 * i]!, t.position[3 * i + 1]!, t.position[3 * i + 2]!];
/** A point's distance from the line through a along u (unit). */
function fromLine(p: V3, a: V3, u: V3): number {
  const d: V3 = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
  const k = d[0] * u[0] + d[1] * u[1] + d[2] * u[2];
  return Math.hypot(d[0] - k * u[0], d[1] - k * u[1], d[2] - k * u[2]);
}
const caps = 2 * (CAP_RINGS * RADIAL + 1);
const add = (t: TubeBuffer, pts: number[], c: RGB[] = [], rad: number[] = []): number => {
  const S = pts.length / 3 - 1;
  const cs = c.length ? c : Array.from({ length: S }, () => RED);
  const rs = rad.length ? rad : Array.from({ length: S }, () => r);
  return t.add(pts, cs, cs, rs, rs);
};

describe("a cord's tube", () => {
  it("is one ring a vertex, shared by the segments either side, and two round ends", () => {
    const t = new TubeBuffer();
    const n = add(t, [0, 0, 0, 1, 0, 0, 2, 0, 0, 3, 0, 0]);
    expect(n).toBe(4 * RADIAL + caps);
    // every ring vertex on the tube's wall
    for (let i = 0; i < 4 * RADIAL; i++) expect(fromLine(vtx(t, i), [0, 0, 0], [1, 0, 0])).toBeCloseTo(r, 9); // float32 positions
    // the ends' poles a radius past the ends: round, not open
    const poles = [...Array(t.vertices).keys()].map((i) => vtx(t, i)[0]);
    expect(Math.min(...poles)).toBeCloseTo(-r, 9);
    expect(Math.max(...poles)).toBeCloseTo(3 + r, 6);
    // normals are unit and radial (smooth shading round and along)
    for (let i = 0; i < t.vertices; i++) expect(Math.hypot(t.normal[3 * i]!, t.normal[3 * i + 1]!, t.normal[3 * i + 2]!)).toBeCloseTo(1, 6);
    // every index a vertex of this tube
    for (let k = 0; k < t.indices; k++) expect(t.index[k]!).toBeLessThan(t.vertices);
  });

  it("meets itself at a corner with no gap and no overlap (a mitre)", () => {
    const t = new TubeBuffer();
    add(t, [-1, 0, 0, 0, 0, 0, 0, 1, 0]);
    // the corner's ring lies on both segments' walls at once: on the
    // incoming cylinder and on the outgoing one, and in the bisecting plane
    const ring = RADIAL; // the second ring: the corner's
    for (let j = 0; j < RADIAL; j++) {
      const p = vtx(t, ring + j);
      expect(fromLine(p, [-1, 0, 0], [1, 0, 0])).toBeCloseTo(r, 9);
      expect(fromLine(p, [0, 1, 0], [0, 1, 0])).toBeCloseTo(r, 9);
    }
  });

  it("does not twist along a curve (parallel transport)", () => {
    const t = new TubeBuffer();
    const pts: number[] = [];
    const N = 64;
    for (let i = 0; i <= N; i++) pts.push(Math.cos((Math.PI * i) / N), Math.sin((Math.PI * i) / N), 0);
    add(t, pts);
    // ring vertex 0 stays on the same side of the curve's plane all along
    const side = (i: number): number => Math.sign(Math.round(t.normal[3 * i * RADIAL + 2]! * 1e9));
    for (let i = 1; i <= N; i++) expect(side(i)).toBe(side(0));
  });

  it("changes colour or radius at a vertex with a second ring in the same place", () => {
    const t = new TubeBuffer();
    const n = t.add([0, 0, 0, 1, 0, 0, 2, 0, 0], [GREY, RED], [GREY, RED], [r, r], [r, r]);
    expect(n).toBe(4 * RADIAL + caps);
    for (let j = 0; j < RADIAL; j++) expect(vtx(t, RADIAL + j)).toEqual(vtx(t, 2 * RADIAL + j));
    const t2 = new TubeBuffer();
    expect(t2.add([0, 0, 0, 1, 0, 0, 2, 0, 0], [RED, RED], [RED, RED], [r, r / 2], [r, r / 2])).toBe(4 * RADIAL + caps);
  });

  it("appends cords one after another into arrays that grow", () => {
    const t = new TubeBuffer();
    for (let k = 0; k < 200; k++) add(t, [k, 0, 0, k, 1, 0, k, 2, 1]);
    expect(t.vertices).toBe(200 * (3 * RADIAL + caps));
    expect(t.grew).toBe(true);
    t.clear();
    expect(t.vertices).toBe(0);
    add(t, [0, 0, 0, 1, 1, 1]);
    expect(t.grew).toBe(false);
  });

  it("draws nothing for a cord of one point", () => {
    const t = new TubeBuffer();
    expect(t.add([1, 2, 3], [], [], [], [])).toBe(0);
    expect(t.add([1, 2, 3, 1, 2, 3], [RED], [RED], [r], [r])).toBe(0);
  });
});

// Rung B.2 of 1.5.0: a cable at one colour and one diameter along its
// whole length, its turns on a drum included.
describe("a cable's tube (addCable)", () => {
  const BLUE: RGB = [0.1, 0.2, 0.9];

  it("is one colour at every vertex, rings and ends, one ring a vertex", () => {
    const t = new TubeBuffer();
    // a span, a bend and a helix-like run: every joint mitred
    const pts = [0, 0, 0, 1, 0, 0, 1, 1, 0, 1, 1, 1, 0.5, 1.5, 1.2];
    const n = t.addCable(pts, BLUE, r);
    expect(n).toBe(5 * RADIAL + 2 * CAP_VERTICES);
    for (let v = 0; v < t.vertices; v++) expect([t.colour[3 * v], t.colour[3 * v + 1], t.colour[3 * v + 2]]).toEqual([...BLUE].map(Math.fround));
  });

  it("records each cable's vertices as one range, in order", () => {
    const t = new TubeBuffer();
    t.addCable([0, 0, 0, 1, 0, 0], RED, r);
    t.addCable([0, 1, 0], RED, r); // one point: nothing, no range
    t.addCable([0, 2, 0, 1, 2, 0, 2, 3, 0], GREY, r);
    expect(t.spans).toEqual([
      [0, 2 * RADIAL + 2 * CAP_VERTICES],
      [2 * RADIAL + 2 * CAP_VERTICES, 5 * RADIAL + 4 * CAP_VERTICES],
    ]);
    t.clear();
    expect(t.spans).toEqual([]);
  });

  it("has every ring at the cable's radius, read back off the arrays, mitres included", () => {
    const t = new TubeBuffer();
    // a right-angle corner (stretch sqrt 2), a shallow one, a fold blunted at MITER_MAX
    const pts = [0, 0, 0, 1, 0, 0, 1, 1, 0, 1.2, 2, 0.1, 1.2, 0, 0.1];
    t.addCable(pts, RED, r);
    const rings = 5;
    for (let i = 0; i < rings; i++) expect(ringRadius(t.position, t.normal, i * RADIAL) / r).toBeCloseTo(1, 4);
  });

  it("reads a ring drawn thinner as thinner (the measure tells radii apart)", () => {
    const t = new TubeBuffer();
    t.add([0, 0, 0, 1, 0, 0, 1, 1, 0], [RED, RED], [RED, RED], [r, 0.6 * r], [r, 0.6 * r]);
    // the corner doubled: ring 1 the first segment's end, ring 2 the second's start
    expect(ringRadius(t.position, t.normal, RADIAL) / r).toBeCloseTo(1, 4);
    expect(ringRadius(t.position, t.normal, 2 * RADIAL) / r).toBeCloseTo(0.6, 4);
  });
});

// Rung AH.6: a cord the scene gives a `width` is drawn as a band; one it
// does not is drawn as before, vertex for vertex: each case's arrays as
// 34c172d1's tube.ts made them (fixtures/tube_defaults.json, written by
// that file before the band), with no band passed and with null.
describe("a cord's band at the scene's width (rung AH.6)", () => {
  const record = JSON.parse(fs.readFileSync(path.join(__dirname, "fixtures", "tube_defaults.json"), "utf8")) as { name: string; position: number[]; normal: number[]; index: number[] }[];
  it("draws a cord without a width as before, vertex for vertex", () => {
    expect(record.map((r) => r.name)).toEqual(TUBE_DEFAULT_CASES.map((c) => c.name));
    for (const c of TUBE_DEFAULT_CASES) {
      const want = record.find((r) => r.name === c.name)!;
      for (const band of [undefined, null]) {
        const t = new TubeBuffer();
        t.addCable(c.points, c.colour, cordSection(2 * c.radius, null).radius, band);
        // through JSON as the record was (a -0 written as 0)
        const json = (a: ArrayLike<number>, n: number): number[] => JSON.parse(JSON.stringify(Array.from(a).slice(0, n))) as number[];
        expect(json(t.position, 3 * t.vertices), c.name).toEqual(want.position);
        expect(json(t.normal, 3 * t.vertices), c.name).toEqual(want.normal);
        expect(json(t.index, t.indices), c.name).toEqual(want.index);
      }
    }
  });

  it("lays each ring as an ellipse, its width along the band's across direction, its thickness square to it", () => {
    // the belt's shape: a loop in the xy plane, its across z
    const c = TUBE_DEFAULT_CASES.find((x) => x.name === "loop")!;
    const flat = c.points.map((v, i) => (i % 3 === 2 ? 0 : v));
    const across = bandAcross(flat)!;
    expect(Math.abs(across[2])).toBeCloseTo(1, 12);
    const W = 0.01;
    const T = 0.002;
    const t = new TubeBuffer();
    t.addCable(flat, c.colour, T / 2, { half: W / 2, across });
    // ring 3 (a vertex of the loop, a mitre: stretched in the loop's plane
    // only, so the z extent is the width's exactly)
    const ring = Array.from({ length: RADIAL }, (_, j) => vtx(t, 3 * RADIAL + j));
    const zs = ring.map((p) => p[2]);
    expect(Math.max(...zs) - Math.min(...zs)).toBeCloseTo(W, 9);
    // in the plane its extent is the thickness, times the mitre's stretch
    // (1 / cos of half the bend, tube.ts: the ring in the bisecting plane)
    const centre: V3 = [flat[9]!, flat[10]!, 0];
    const inPlane = ring.map((p) => Math.hypot(p[0] - centre[0], p[1] - centre[1]));
    const dirAt = (i: number): V3 => {
      const d: V3 = [flat[3 * i + 3]! - flat[3 * i]!, flat[3 * i + 4]! - flat[3 * i + 1]!, 0];
      const l = Math.hypot(...d);
      return [d[0] / l, d[1] / l, 0];
    };
    const a = dirAt(2);
    const b = dirAt(3);
    const tl = Math.hypot(a[0] + b[0], a[1] + b[1]);
    const stretch = 1 / (((a[0] + b[0]) * b[0] + (a[1] + b[1]) * b[1]) / tl);
    // (the arrays are float32: 1e-9 m of a millimetre)
    expect(Math.max(...inPlane)).toBeCloseTo((T / 2) * stretch, 8);
    // every normal unit and pointing out of the ellipse
    for (let j = 0; j < RADIAL; j++) {
      const v = 3 * (3 * RADIAL + j);
      const n: V3 = [t.normal[v]!, t.normal[v + 1]!, t.normal[v + 2]!];
      expect(Math.hypot(...n)).toBeCloseTo(1, 6);
      const o: V3 = [ring[j]![0] - centre[0], ring[j]![1] - centre[1], ring[j]![2]];
      expect(o[0] * n[0] + o[1] * n[1] + o[2] * n[2]).toBeGreaterThan(0);
    }
  });
});
