// A cord drawn as one continuous tube (rung N.3): rings round its centre
// line joined into one mesh, smooth shading along and around it, mitred
// joints, round ends.
//
// Why.  The viewer drew a cord as a separate open cylinder a segment
// (an instanced mesh): where two met at an angle the outer sides left a
// wedge-shaped gap and the inner sides crossed, each cylinder was shaded
// flat along its length, and a cord's end was an open hole.  On a wrap
// drawn as two chords the joints were hard corners; laid finely round its
// arc (rope.ts) the corners go, but the shading still stepped from one
// cylinder to the next.  Here a ring is laid at each vertex of the centre
// line, in the plane that bisects its two segments (a mitre: the ring is
// stretched across the bend by 1 / cos(bend / 2), so the tube's wall meets
// itself with no gap and no overlap), its normals the ring's radial
// directions, so shading runs on across a joint; the rings are oriented
// by parallel transport, so the tube does not twist.  Consecutive rings
// share their vertices; where the colour or the radius changes at a
// vertex the vertex gets a second ring in the same place: the tube is
// continuous, its colour changes there.  Each end is a hemisphere.
// Since rung B.2 of 1.5.0 the viewer draws a cable at one colour and one
// radius (`addCable`): no ring is doubled, and each cable's vertices are
// one range (`spans`), so a test reads the uploaded arrays a cable at a
// time.
//
// Since rung AH.6 (1.23.0) a cord the scene gives a display `width` is drawn
// as a band (rope.ts cordSection, bandAcross): each ring an ellipse, its
// half width along the band's across direction (taken off the tangent) and
// its half thickness square to it, its normals the ellipse's; its ends
// half-ellipsoids.  A cord without a width passes no band and is drawn as
// before, vertex for vertex (tube.test.ts).
//
// Plain numbers into growable typed arrays (no three.js): tube.test.ts
// holds the mesh to those properties; viewer.ts uploads the arrays.

import type { RGB } from "./tension";

/** A band's look (rung AH.6, rope.ts cordSection and bandAcross): its half
 *  width (m, as drawn) and the direction its width lies along (null: the
 *  tube's own transported frame). */
export interface Band {
  half: number;
  across: V3 | null;
}

/** Segments round the tube. */
export const RADIAL = 8;
/** Rings of a hemispherical end, the equator's excluded (and the pole). */
export const CAP_RINGS = 3;
/** The vertices of one hemispherical end. */
export const CAP_VERTICES = CAP_RINGS * RADIAL + 1;
/** The most a mitre stretches (a cord folded back at a via: its corner is
 *  drawn blunt rather than as a spike reaching far past it). */
export const MITER_MAX = 4;

type V3 = [number, number, number];

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const scale = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const len = (a: V3): number => Math.sqrt(dot(a, a));
const unit = (a: V3): V3 | null => {
  const n = len(a);
  return n > 1e-300 && isFinite(n) ? scale(a, 1 / n) : null;
};
/** Any unit vector square to a unit vector t. */
const perp = (t: V3): V3 => {
  const o: V3 = Math.abs(t[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0];
  return unit(sub(o, scale(t, dot(o, t)))) ?? [0, 0, 1];
};

/** The ring's angles, cos and sin: RADIAL of them round a turn. */
const RING_COS = Array.from({ length: RADIAL }, (_, j) => Math.cos((2 * Math.PI * j) / RADIAL));
const RING_SIN = Array.from({ length: RADIAL }, (_, j) => Math.sin((2 * Math.PI * j) / RADIAL));

/** The tubes of a frame, appended one cord after another into arrays that
 *  grow as needed and are reused from frame to frame. */
export class TubeBuffer {
  position = new Float32Array(0);
  normal = new Float32Array(0);
  colour = new Float32Array(0);
  index = new Uint32Array(0);
  vertices = 0;
  indices = 0;
  /** Whether the arrays were made anew since the last `clear` (the GPU
   *  buffers must be made anew too). */
  grew = false;
  /** Each tube added since the last `clear`, as its first vertex and one
   *  past its last: its rings, then its end's cap, then its start's
   *  (`CAP_VERTICES` each). */
  spans: [number, number][] = [];

  clear(): void {
    this.vertices = 0;
    this.indices = 0;
    this.grew = false;
    this.spans = [];
  }

  /** One cable's tube at one colour and one radius along its whole
   *  length (rung B.2): the colour from `tension.ts`'s `cableLook`, the
   *  radius the cable's with the on-screen minimum (camera.ts,
   *  `cordRadius`) already applied to it.  Returns the vertices added. */
  addCable(points: ArrayLike<number>, colour: RGB, radius: number, band: Band | null = null): number {
    const S = Math.max(Math.floor(points.length / 3) - 1, 0);
    const c = Array.from({ length: S }, () => colour);
    const r = Array.from({ length: S }, () => radius);
    return this.add(points, c, c, r, r, band);
  }

  private room(nv: number, ni: number): void {
    if (this.vertices + nv > this.position.length / 3) {
      const cap = Math.max(1024, 2 * (this.vertices + nv));
      for (const k of ["position", "normal", "colour"] as const) {
        const a = new Float32Array(3 * cap);
        a.set(this[k].subarray(0, 3 * this.vertices));
        this[k] = a;
      }
      this.grew = true;
    }
    if (this.indices + ni > this.index.length) {
      const a = new Uint32Array(Math.max(4096, 2 * (this.indices + ni)));
      a.set(this.index.subarray(0, this.indices));
      this.index = a;
      this.grew = true;
    }
  }

  private vertex(p: V3, n: V3, c: RGB): number {
    const v = this.vertices++;
    this.position[3 * v] = p[0];
    this.position[3 * v + 1] = p[1];
    this.position[3 * v + 2] = p[2];
    this.normal[3 * v] = n[0];
    this.normal[3 * v + 1] = n[1];
    this.normal[3 * v + 2] = n[2];
    this.colour[3 * v] = c[0];
    this.colour[3 * v + 1] = c[1];
    this.colour[3 * v + 2] = c[2];
    return v;
  }

  private quad(a: number, b: number, c: number, d: number): void {
    // a-b on one ring, c-d the same two on the next
    this.index[this.indices++] = a;
    this.index[this.indices++] = c;
    this.index[this.indices++] = b;
    this.index[this.indices++] = b;
    this.index[this.indices++] = c;
    this.index[this.indices++] = d;
  }

  /** One cord's tube.  `points` is its centre line (3 a vertex); segment s
   *  (vertices s, s + 1) has the colours `cA[s]`, `cB[s]` and radii
   *  `rA[s]`, `rB[s]` at its two ends.  Returns the vertices added. */
  add(points: ArrayLike<number>, cA: RGB[], cB: RGB[], rA: number[], rB: number[], band: Band | null = null): number {
    const P = Math.floor(points.length / 3);
    const S = P - 1;
    if (S < 1) return 0;
    const v0 = this.vertices;
    const pt = (i: number): V3 => [points[3 * i]!, points[3 * i + 1]!, points[3 * i + 2]!];
    // each segment's direction (a zero-length one borrows its neighbour's)
    const d: (V3 | null)[] = [];
    for (let s = 0; s < S; s++) d.push(unit(sub(pt(s + 1), pt(s))));
    for (let s = 1; s < S; s++) if (!d[s]) d[s] = d[s - 1]!;
    for (let s = S - 2; s >= 0; s--) if (!d[s]) d[s] = d[s + 1]!;
    if (!d[0]) return 0; // every point the same: nothing to draw
    const dir = d as V3[];
    // the worst case: two rings a vertex and both caps
    this.room(2 * P * RADIAL + 2 * CAP_VERTICES, 6 * RADIAL * S + 2 * 6 * RADIAL * (CAP_RINGS + 1));
    let n: V3 = perp(dir[0]!);
    let prevRing = -1; // the ring the next segment starts from
    let firstRing = -1;
    let firstFrame: { t: V3; n: V3; b: V3; p: V3; c: RGB; r: number } | null = null;
    // a ring's vertices written straight into the arrays, its angles from a
    // table: no small arrays made a vertex (rung N.6a, P-1: the tube is
    // rebuilt every frame while playing; this was most of its cost)
    const pos = this.position;
    const nor = this.normal;
    const col = this.colour;
    // a band's half width along nn (rung AH.6), the radius r square to it;
    // a round tube's r both ways
    const half = band && band.half > 0 && Number.isFinite(band.half) ? band.half : null;
    const ring = (p: V3, nn: V3, bb: V3, r: number, c: RGB, miter: V3 | null, stretch: number): number => {
      const start = this.vertices;
      const m = miter && stretch !== 1 ? miter : null;
      const sk = stretch - 1;
      const w = half ?? r;
      for (let j = 0; j < RADIAL; j++) {
        const ca = RING_COS[j]!;
        const sa = RING_SIN[j]!;
        let rx = ca * nn[0] + sa * bb[0];
        let ry = ca * nn[1] + sa * bb[1];
        let rz = ca * nn[2] + sa * bb[2];
        // a round tube's arithmetic as before (no band: vertex for vertex)
        let ox = rx * r;
        let oy = ry * r;
        let oz = rz * r;
        if (half !== null) {
          // a band: w along nn, r along bb; the normal the ellipse's
          // (cos / w, sin / r) in the ring's frame made unit
          ox = ca * nn[0] * w + sa * bb[0] * r;
          oy = ca * nn[1] * w + sa * bb[1] * r;
          oz = ca * nn[2] * w + sa * bb[2] * r;
          if (r > 0) {
            const ex = ca / w;
            const ey = sa / r;
            const el = Math.hypot(ex, ey);
            rx = (ex * nn[0] + ey * bb[0]) / el;
            ry = (ex * nn[1] + ey * bb[1]) / el;
            rz = (ex * nn[2] + ey * bb[2]) / el;
          }
        }
        if (m) {
          const k = (ox * m[0] + oy * m[1] + oz * m[2]) * sk;
          ox += k * m[0];
          oy += k * m[1];
          oz += k * m[2];
        }
        const v3 = 3 * this.vertices++;
        pos[v3] = p[0] + ox;
        pos[v3 + 1] = p[1] + oy;
        pos[v3 + 2] = p[2] + oz;
        nor[v3] = rx;
        nor[v3 + 1] = ry;
        nor[v3 + 2] = rz;
        col[v3] = c[0];
        col[v3 + 1] = c[1];
        col[v3 + 2] = c[2];
      }
      return start;
    };
    const same = (a: RGB, b: RGB): boolean => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[2] - b[2]) < 1e-6;
    let lastFrame: { t: V3; n: V3; b: V3; p: V3; c: RGB; r: number } | null = null;
    for (let i = 0; i < P; i++) {
      const p = pt(i);
      let t: V3;
      let miter: V3 | null = null;
      let stretch = 1;
      if (i === 0) t = dir[0]!;
      else if (i === S) t = dir[S - 1]!;
      else {
        const a = dir[i - 1]!;
        const b = dir[i]!;
        t = unit([a[0] + b[0], a[1] + b[1], a[2] + b[2]]) ?? b;
        const c = dot(t, b);
        stretch = 1 / Math.max(c, 1 / MITER_MAX);
        miter = unit(sub(b, a));
        if (miter) miter = unit(sub(miter, scale(t, dot(miter, t))));
      }
      // parallel transport of the ring's frame; a band's across direction
      // taken off the tangent where it has one (rung AH.6)
      n = unit(sub(n, scale(t, dot(n, t)))) ?? perp(t);
      if (half !== null && band!.across) n = unit(sub(band!.across, scale(t, dot(band!.across, t)))) ?? n;
      const bb = cross(t, n);
      const before = i > 0 ? { c: cB[i - 1]!, r: rB[i - 1]! } : null;
      const after = i < S ? { c: cA[i]!, r: rA[i]! } : null;
      let ringIn = -1;
      let ringOut = -1;
      if (before && after && same(before.c, after.c) && before.r === after.r) {
        ringIn = ringOut = ring(p, n, bb, after.r, after.c, miter, stretch);
      } else {
        if (before) ringIn = ring(p, n, bb, before.r, before.c, miter, stretch);
        if (after) ringOut = ring(p, n, bb, after.r, after.c, miter, stretch);
      }
      if (i > 0) for (let j = 0; j < RADIAL; j++) this.quad(prevRing + j, prevRing + ((j + 1) % RADIAL), ringIn + j, ringIn + ((j + 1) % RADIAL));
      prevRing = ringOut;
      if (i === 0) {
        firstRing = ringOut;
        firstFrame = { t, n, b: bb, p, c: after!.c, r: after!.r };
      }
      if (i === S) lastFrame = { t, n, b: bb, p, c: before!.c, r: before!.r };
      if (i === S) this.cap(ringIn, lastFrame!, 1, half);
    }
    if (firstFrame) this.cap(firstRing, firstFrame, -1, half);
    this.spans.push([v0, this.vertices]);
    return this.vertices - v0;
  }

  /** A hemisphere on the ring at `base`, toward `side` x the tangent; a
   *  band's (`half`, rung AH.6) a half-ellipsoid, `half` along n, its
   *  radius along b and the tangent. */
  private cap(base: number, f: { t: V3; n: V3; b: V3; p: V3; c: RGB; r: number }, side: 1 | -1, half: number | null = null): void {
    let prev = base;
    const w = half ?? f.r;
    for (let k = 1; k <= CAP_RINGS; k++) {
      const phi = (k * Math.PI) / 2 / (CAP_RINGS + 1);
      const cp = Math.cos(phi);
      const sp = Math.sin(phi);
      const start = this.vertices;
      for (let j = 0; j < RADIAL; j++) {
        const a = (2 * Math.PI * j) / RADIAL;
        const rad: V3 = [
          cp * (Math.cos(a) * f.n[0] + Math.sin(a) * f.b[0]) + side * sp * f.t[0],
          cp * (Math.cos(a) * f.n[1] + Math.sin(a) * f.b[1]) + side * sp * f.t[1],
          cp * (Math.cos(a) * f.n[2] + Math.sin(a) * f.b[2]) + side * sp * f.t[2],
        ];
        if (half === null) {
          this.vertex([f.p[0] + f.r * rad[0], f.p[1] + f.r * rad[1], f.p[2] + f.r * rad[2]], rad, f.c);
          continue;
        }
        const ca = cp * Math.cos(a);
        const sb = cp * Math.sin(a);
        const st = side * sp;
        const off: V3 = [0, 1, 2].map((q) => ca * w * f.n[q]! + sb * f.r * f.b[q]! + st * f.r * f.t[q]!) as V3;
        const nrm = unit([0, 1, 2].map((q) => (ca / w) * f.n[q]! + (sb / f.r) * f.b[q]! + (st / f.r) * f.t[q]!) as V3) ?? rad;
        this.vertex([f.p[0] + off[0], f.p[1] + off[1], f.p[2] + off[2]], nrm, f.c);
      }
      for (let j = 0; j < RADIAL; j++) this.quad(prev + j, prev + ((j + 1) % RADIAL), start + j, start + ((j + 1) % RADIAL));
      prev = start;
    }
    const pole = this.vertex([f.p[0] + side * f.r * f.t[0], f.p[1] + side * f.r * f.t[1], f.p[2] + side * f.r * f.t[2]], scale(f.t, side), f.c);
    for (let j = 0; j < RADIAL; j++) {
      this.index[this.indices++] = prev + j;
      this.index[this.indices++] = pole;
      this.index[this.indices++] = prev + ((j + 1) % RADIAL);
    }
  }
}

/** A ring's radius as drawn, from its RADIAL vertices and their normals
 *  in the arrays (for the tests: the e2e suite reads it off the arrays
 *  the GPU was given, rung B.2).  A ring's vertex j is the centre plus
 *  `r n_j + q (n_j . m) m`, q = r (stretch - 1), m the mitre's direction
 *  in the ring's plane (`add`), n_j the vertex's normal.  With o_j the
 *  vertex less the ring's mean (the centre: the stretch is symmetric),
 *  `o_j . n_j = r + q cos^2 a_j`, a_j the angle from m to n_j; two pairs
 *  of normals a quarter turn apart, the second an eighth on from the
 *  first, give `q cos 2a` and `q sin 2a` as differences and `2 r + q` as
 *  a sum.  Needs RADIAL a multiple of 8, as it is. */
export function ringRadius(position: ArrayLike<number>, normal: ArrayLike<number>, start: number): number {
  const c = [0, 0, 0];
  for (let j = 0; j < RADIAL; j++) for (let k = 0; k < 3; k++) c[k]! += position[3 * (start + j) + k]! / RADIAL;
  const a = (j: number): number => {
    const v = 3 * (start + j);
    let s = 0;
    for (let k = 0; k < 3; k++) s += (position[v + k]! - c[k]!) * normal[v + k]!;
    return s;
  };
  const e = RADIAL / 8;
  const q = Math.hypot(a(0) - a(2 * e), a(e) - a(3 * e));
  return (a(0) + a(2 * e) - q) / 2;
}
