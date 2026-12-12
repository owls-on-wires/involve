// A body's shape as the viewer draws it (rung AH.9, 1.23.0: goal-v1.23.0's
// item 5, the drawing; AH.8 gave the format and the transport).
//
// What.  A body may say `shape` (`bodies[].shape`, docs/scene-format.md):
// a `box` with its three full sides, or a `cylinder` with its radius and
// its length along its own z, in the body's frame, centred on the body's
// origin or placed by its `offset` (a position and a quaternion, x y z w).
// `/api/run?display=1` gives it on each body as the scene file gives it
// (PROTOCOL.md, "The display fields"), null where it gives none.
//
// How it is drawn.  As a mesh is (the pass line): this module turns the
// shape into the triangles `/api/mesh` would give for it, vertices in the
// body's frame (the offset applied), and main.ts hands them to
// viewer.setMesh, the door every STL comes in by.  So the shape is drawn in
// the body's material (its `color`, or its kind's), with its edges at the
// mesh's crease angle, clipped by the section, boxed when marked, measured
// by the camera's fit, picked by its area and shown and hidden by its
// body's row, by the very code that does each for a mesh (notes: RViz and
// Gazebo draw a URDF primitive as a tessellated mesh visual the same way).
// The vertices are laid as three.js lays a BoxGeometry and a
// CylinderGeometry: a box's four corners once per face (its faces shade
// flat), a cylinder's side ring shared around (its side shades round) and
// each cap's own (flat), its axis along z as the format's, not three.js's y.
//
// Where it is not drawn.  A body with a mesh is its mesh (the format: the
// solid the viewer draws "where it has no mesh"), and a shape this release
// does not know (a later one's `sphere`) or cannot read draws the body as
// if it gave none, its marker, never an error: a newer server's answer is
// read as far as it is understood (decodeShape).
//
// Plain numbers, no three.js and no DOM (ground rule 10): shape.test.ts
// holds the vertices' extents and the offset to the field numbers.

import type { MeshData } from "./decode";

type V3 = [number, number, number];
type Quat = [number, number, number, number];

/** A body's shape, read: a box's full sides or a cylinder's radius and
 *  length, and its offset in the body's frame (the identity where the
 *  scene gives none; the quaternion as given, normalised where used). */
export type BodyShape =
  | { type: "box"; size: V3; position: V3; quaternion: Quat }
  | { type: "cylinder"; radius: number; length: number; position: V3; quaternion: Quat };

/** Segments round a cylinder: its side is a 48-gon, within
 *  r (1 - cos(pi / 48)), 0.21 % of its radius, of the true circle, the
 *  order of the glyphs' sheaves (viewer.ts GLYPH_SEGMENTS). */
export const SHAPE_SEGMENTS = 48;

const num = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
const pos = (v: unknown): number | null => {
  const x = num(v);
  return x !== null && x > 0 ? x : null;
};
function vec<N extends 3 | 4>(v: unknown, n: N): (N extends 3 ? V3 : Quat) | null {
  if (!Array.isArray(v) || v.length !== n) return null;
  const out = v.map(num);
  return out.every((x) => x !== null) ? (out as N extends 3 ? V3 : Quat) : null;
}

/** A body's `shape` as `/api/run?display=1` gives it, read; null where
 *  there is none (absent, null: the server asked without `display`, or
 *  the scene gives none) or where it is not one this release draws (a
 *  later type, a side not a positive number, an offset not of its form),
 *  so the body is drawn as it would be without one.  Keys it does not know
 *  are passed over (a later release's addition). */
export function decodeShape(v: unknown): BodyShape | null {
  if (v === null || typeof v !== "object" || Array.isArray(v)) return null;
  const s = v as Record<string, unknown>;
  let position: V3 = [0, 0, 0];
  let quaternion: Quat = [0, 0, 0, 1];
  if (s.offset !== undefined) {
    if (s.offset === null || typeof s.offset !== "object" || Array.isArray(s.offset)) return null;
    const o = s.offset as Record<string, unknown>;
    if (o.position !== undefined) {
      const p = vec(o.position, 3);
      if (!p) return null;
      position = p;
    }
    if (o.quaternion !== undefined) {
      const q = vec(o.quaternion, 4);
      if (!q || !(Math.hypot(...q) > 0)) return null;
      quaternion = q;
    }
  }
  if (s.type === "box") {
    const size = vec(s.size, 3);
    if (!size || !size.every((x) => x > 0)) return null;
    return { type: "box", size, position, quaternion };
  }
  if (s.type === "cylinder") {
    const radius = pos(s.radius);
    const length = pos(s.length);
    if (radius === null || length === null) return null;
    return { type: "cylinder", radius, length, position, quaternion };
  }
  return null;
}

/** `v` turned by the unit quaternion `q` (x y z w). */
function turn(q: Quat, v: V3): V3 {
  const [x, y, z, w] = q;
  // t = 2 q.xyz x v; v' = v + w t + q.xyz x t
  const tx = 2 * (y * v[2] - z * v[1]);
  const ty = 2 * (z * v[0] - x * v[2]);
  const tz = 2 * (x * v[1] - y * v[0]);
  return [v[0] + w * tx + (y * tz - z * ty), v[1] + w * ty + (z * tx - x * tz), v[2] + w * tz + (x * ty - y * tx)];
}

/** The shape's own frame's points (`local`, flat x y z) placed in the
 *  body's frame by its offset. */
function placed(s: BodyShape, local: number[]): Float32Array {
  const n = Math.hypot(...s.quaternion);
  const q = s.quaternion.map((c) => c / n) as Quat;
  const out = new Float32Array(local.length);
  for (let k = 0; k < local.length; k += 3) {
    const p = turn(q, [local[k]!, local[k + 1]!, local[k + 2]!]);
    out[k] = p[0] + s.position[0];
    out[k + 1] = p[1] + s.position[1];
    out[k + 2] = p[2] + s.position[2];
  }
  return out;
}

/** A box's faces: for each, its outward axis and sign, and the two axes
 *  its corners run along, ordered so the corners go anticlockwise seen
 *  from outside (u x v is the outward normal). */
const BOX_FACES: readonly { axis: 0 | 1 | 2; sign: 1 | -1; u: 0 | 1 | 2; v: 0 | 1 | 2 }[] = [
  { axis: 0, sign: 1, u: 1, v: 2 },
  { axis: 0, sign: -1, u: 2, v: 1 },
  { axis: 1, sign: 1, u: 2, v: 0 },
  { axis: 1, sign: -1, u: 0, v: 2 },
  { axis: 2, sign: 1, u: 0, v: 1 },
  { axis: 2, sign: -1, u: 1, v: 0 },
];

/** The shape as a triangle mesh in the body's frame (metres), its
 *  triangles wound anticlockwise seen from outside, as an STL's are: a
 *  box's 24 corners (four a face) and 12 triangles; a cylinder's
 *  `segments` side vertices round each rim, shared (`2 segments`), and each
 *  cap's centre and rim of its own (`2 (segments + 1)`), and `4 segments`
 *  triangles. */
export function shapeMesh(s: BodyShape, segments = SHAPE_SEGMENTS): MeshData {
  const local: number[] = [];
  const faces: number[] = [];
  if (s.type === "box") {
    const h = s.size.map((x) => x / 2);
    for (const f of BOX_FACES) {
      const base = local.length / 3;
      for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]] as const) {
        const p: V3 = [0, 0, 0];
        p[f.axis] = f.sign * h[f.axis]!;
        p[f.u] = a * h[f.u]!;
        p[f.v] = b * h[f.v]!;
        local.push(...p);
      }
      faces.push(base, base + 1, base + 2, base, base + 2, base + 3);
    }
  } else {
    const n = Math.max(3, Math.floor(segments));
    const r = s.radius;
    const hz = s.length / 2;
    const ring = (z: number): void => {
      for (let k = 0; k < n; k++) {
        const a = (2 * Math.PI * k) / n;
        local.push(r * Math.cos(a), r * Math.sin(a), z);
      }
    };
    // the side: ring 0 at -z, ring 1 at +z, shared round
    ring(-hz);
    ring(hz);
    for (let k = 0; k < n; k++) {
      const k1 = (k + 1) % n;
      faces.push(k, k1, n + k1, k, n + k1, n + k);
    }
    // the caps: a centre and a rim of their own each
    for (const z of [-hz, hz]) {
      const c = local.length / 3;
      local.push(0, 0, z);
      ring(z);
      for (let k = 0; k < n; k++) {
        const a = c + 1 + k;
        const b = c + 1 + ((k + 1) % n);
        if (z > 0) faces.push(c, a, b);
        else faces.push(c, b, a);
      }
    }
  }
  return { vertices: placed(s, local), faces: new Uint32Array(faces) };
}

/** The shape in words, its sizes by `fmtLength` (units.ts): "a box
 *  50.00 x 30.00 x 20.00 mm" (each side by `fmtLength` but the last, which
 *  carries the unit once), "a cylinder 19.00 mm in radius, 8.00 mm long";
 *  an offset is not said (it is seen). */
export function shapeWords(s: BodyShape, fmtLength: (m: number) => string, fmtNumber: (m: number) => string): string {
  if (s.type === "box") return `a box ${fmtNumber(s.size[0])} x ${fmtNumber(s.size[1])} x ${fmtLength(s.size[2])}`;
  return `a cylinder ${fmtLength(s.radius)} in radius, ${fmtLength(s.length)} long`;
}

/** A body's detail line's words for how it is drawn without a mesh: its
 *  shape, the scene's, or (none) what the rule draws, as info.ts bodyTip
 *  said before 1.23.0. */
export function drawnFromWords(s: BodyShape | null, fmtLength: (m: number) => string, fmtNumber: (m: number) => string): string {
  return s ? `no mesh: drawn as its shape, ${shapeWords(s, fmtLength, fmtNumber)}` : "no mesh: drawn from the scene";
}
