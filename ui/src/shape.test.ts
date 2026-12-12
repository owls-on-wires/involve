// shape.ts (rung AH.9): a body's shape read as `/api/run?display=1` gives
// it, and the triangles it is drawn with held to the scene's numbers: the
// vertices' extents to the sides, radius and length, their centre to the
// offset's position, the axis to the offset's quaternion, the winding
// outward (the volume the triangles enclose is the solid's), and a shape
// this release does not draw read as none.
import { describe, expect, it } from "vitest";
import { decodeShape, drawnFromWords, SHAPE_SEGMENTS, shapeMesh, shapeWords, type BodyShape } from "./shape";
import type { MeshData } from "./decode";

/** The mesh's least and greatest coordinate on each axis. */
function extents(m: MeshData): { lo: number[]; hi: number[] } {
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  for (let k = 0; k < m.vertices.length; k++) {
    lo[k % 3] = Math.min(lo[k % 3]!, m.vertices[k]!);
    hi[k % 3] = Math.max(hi[k % 3]!, m.vertices[k]!);
  }
  return { lo, hi };
}

/** The signed volume the triangles enclose (the divergence theorem over
 *  each triangle's tetrahedron with the origin): positive when every
 *  triangle is wound anticlockwise seen from outside. */
function volume(m: MeshData): number {
  const v = (i: number): number[] => [m.vertices[3 * i]!, m.vertices[3 * i + 1]!, m.vertices[3 * i + 2]!];
  let s = 0;
  for (let t = 0; t < m.faces.length; t += 3) {
    const [a, b, c] = [v(m.faces[t]!), v(m.faces[t + 1]!), v(m.faces[t + 2]!)];
    s += a[0]! * (b[1]! * c[2]! - b[2]! * c[1]!) - a[1]! * (b[0]! * c[2]! - b[2]! * c[0]!) + a[2]! * (b[0]! * c[1]! - b[1]! * c[0]!);
  }
  return s / 6;
}

/** The shape's read form, for a test that gives it. */
function read(v: unknown): BodyShape {
  const s = decodeShape(v);
  if (!s) throw new Error(`not read: ${JSON.stringify(v)}`);
  return s;
}

const EPS = 1e-7; // the vertices are float32: a few parts in 1e8 of a 0.2 m part

describe("a box", () => {
  const size: [number, number, number] = [0.12, 0.012, 0.01];
  const position: [number, number, number] = [0.02, -0.03, 0.035];

  it("spans its three sides about the body's origin, 24 corners and 12 triangles", () => {
    const m = shapeMesh(read({ type: "box", size }));
    expect(m.vertices.length / 3).toBe(24);
    expect(m.faces.length / 3).toBe(12);
    const { lo, hi } = extents(m);
    for (let k = 0; k < 3; k++) {
      expect(hi[k]! - lo[k]!).toBeCloseTo(size[k]!, 7);
      expect(hi[k]!).toBeCloseTo(size[k]! / 2, 7);
    }
    // wound outward: the volume enclosed is the box's
    expect(volume(m)).toBeCloseTo(size[0] * size[1] * size[2], 9);
  });

  it("is centred on its offset's position", () => {
    const m = shapeMesh(read({ type: "box", size, offset: { position } }));
    const { lo, hi } = extents(m);
    for (let k = 0; k < 3; k++) {
      expect(Math.abs((lo[k]! + hi[k]!) / 2 - position[k]!)).toBeLessThan(EPS);
      expect(Math.abs(hi[k]! - lo[k]! - size[k]!)).toBeLessThan(EPS);
    }
  });

  it("is turned by its offset's quaternion: a quarter turn about z lays its x side along y", () => {
    const h = Math.SQRT1_2;
    // given unnormalised, as the format allows (its length within QUATERNION)
    const m = shapeMesh(read({ type: "box", size, offset: { position, quaternion: [0, 0, 2 * h, 2 * h] } }));
    const { lo, hi } = extents(m);
    expect(Math.abs(hi[0]! - lo[0]! - size[1])).toBeLessThan(EPS);
    expect(Math.abs(hi[1]! - lo[1]! - size[0])).toBeLessThan(EPS);
    expect(Math.abs(hi[2]! - lo[2]! - size[2])).toBeLessThan(EPS);
    expect(Math.abs((lo[1]! + hi[1]!) / 2 - position[1])).toBeLessThan(EPS);
    // a turn keeps the volume and the winding
    expect(volume(m)).toBeCloseTo(size[0] * size[1] * size[2], 9);
  });
});

describe("a cylinder", () => {
  const radius = 0.019;
  const length = 0.008;

  it("is its radius across and its length along its own z, wound outward", () => {
    const m = shapeMesh(read({ type: "cylinder", radius, length }));
    const n = SHAPE_SEGMENTS;
    expect(m.vertices.length / 3).toBe(2 * n + 2 * (n + 1));
    expect(m.faces.length / 3).toBe(4 * n);
    const { lo, hi } = extents(m);
    // a vertex at angle 0 and one at pi (n even): the extent along x is the
    // diameter exactly; along y the polygon's, within its facet
    expect(hi[0]! - lo[0]!).toBeCloseTo(2 * radius, 7);
    expect(hi[1]! - lo[1]!).toBeGreaterThan(2 * radius * Math.cos(Math.PI / n) - EPS);
    expect(hi[1]! - lo[1]!).toBeLessThanOrEqual(2 * radius + EPS);
    expect(hi[2]! - lo[2]!).toBeCloseTo(length, 7);
    expect(hi[2]!).toBeCloseTo(length / 2, 7);
    // every rim vertex at the radius from the axis
    for (let k = 0; k < m.vertices.length; k += 3) {
      const rho = Math.hypot(m.vertices[k]!, m.vertices[k + 1]!);
      expect(rho < EPS || Math.abs(rho - radius) < EPS).toBe(true);
    }
    // the n-gon prism's volume, n/2 r^2 sin(2 pi/n) L: within its facet
    // error of the cylinder's
    expect(volume(m)).toBeCloseTo((n / 2) * radius * radius * Math.sin((2 * Math.PI) / n) * length, 11);
  });

  it("is laid along y by a quarter turn about x, at its offset's position", () => {
    const h = Math.SQRT1_2;
    const position: [number, number, number] = [0.02, 0, -0.3];
    const m = shapeMesh(read({ type: "cylinder", radius, length, offset: { position, quaternion: [-h, 0, 0, h] } }));
    const { lo, hi } = extents(m);
    expect(Math.abs(hi[1]! - lo[1]! - length)).toBeLessThan(EPS);
    expect(Math.abs(hi[0]! - lo[0]! - 2 * radius)).toBeLessThan(EPS);
    for (let k = 0; k < 3; k++) expect(Math.abs((lo[k]! + hi[k]!) / 2 - position[k]!)).toBeLessThan(EPS);
  });
});

describe("decodeShape", () => {
  it("reads none where the answer gives none (null, absent: asked without display)", () => {
    expect(decodeShape(null)).toBeNull();
    expect(decodeShape(undefined)).toBeNull();
  });

  it("reads a shape this release does not draw as none, so the body is its marker", () => {
    // a later release's sphere (the format names it a later addition)
    expect(decodeShape({ type: "sphere", radius: 0.01 })).toBeNull();
    expect(decodeShape({ type: "box", size: [0.1, 0.1] })).toBeNull();
    expect(decodeShape({ type: "box", size: [0.1, 0.1, 0] })).toBeNull();
    expect(decodeShape({ type: "cylinder", radius: 0.01 })).toBeNull();
    expect(decodeShape({ type: "cylinder", radius: -0.01, length: 0.1 })).toBeNull();
    expect(decodeShape({ type: "box", size: [0.1, 0.1, 0.1], offset: { position: [0, 0] } })).toBeNull();
    expect(decodeShape({ type: "box", size: [0.1, 0.1, 0.1], offset: { quaternion: [0, 0, 0, 0] } })).toBeNull();
    expect(decodeShape({ type: "box", size: [0.1, 0.1, 0.1], offset: null })).toBeNull();
    expect(decodeShape("box")).toBeNull();
  });

  it("passes over keys it does not know (a later release's)", () => {
    const s = decodeShape({ type: "box", size: [0.1, 0.2, 0.3], fillet: 0.01, offset: { position: [1, 2, 3], frame: "x" } });
    expect(s).toEqual({ type: "box", size: [0.1, 0.2, 0.3], position: [1, 2, 3], quaternion: [0, 0, 0, 1] });
  });
});

describe("the words", () => {
  const mm = (m: number): string => `${(m * 1000).toFixed(2)} mm`;
  const n = (m: number): string => (m * 1000).toFixed(2);

  it("name the shape's sides, radius and length, the unit once", () => {
    expect(shapeWords(read({ type: "box", size: [0.05, 0.03, 0.02] }), mm, n)).toBe("a box 50.00 x 30.00 x 20.00 mm");
    expect(shapeWords(read({ type: "cylinder", radius: 0.019, length: 0.008 }), mm, n)).toBe("a cylinder 19.00 mm in radius, 8.00 mm long");
  });

  it("say a body without a shape is drawn from the scene, as before", () => {
    expect(drawnFromWords(null, mm, n)).toBe("no mesh: drawn from the scene");
    expect(drawnFromWords(read({ type: "cylinder", radius: 0.008, length: 0.08 }), mm, n)).toBe("no mesh: drawn as its shape, a cylinder 8.00 mm in radius, 80.00 mm long");
  });
});

describe("the guide's quote of the shapes fixture", () => {
  // ui/README.md's "Using the viewer" (docs/viewer.md) quotes the car's
  // tooltip: made here from ui/e2e/fixtures/shapes.json's own fields by the
  // app's words (info.ts bodyTip, drawnFromWords) and its length formatter
  // (units.ts, the default units), so the quote stays what the app says
  it("quotes the car's tooltip as the app writes it", async () => {
    const fs = await import("node:fs");
    const path = await import("node:path");
    const { fmtLength, fmtLengthNumber } = await import("./units");
    const { bodyTip } = await import("./info");
    const repo = path.resolve(__dirname, "..", "..");
    const scene = JSON.parse(fs.readFileSync(path.join(repo, "ui", "e2e", "fixtures", "shapes.json"), "utf8")) as { bodies: { name: string; kind: string; shape: unknown }[] };
    const guide = fs.readFileSync(path.join(repo, "ui", "README.md"), "utf8").replace(/\s+/g, " ");
    const car = scene.bodies.find((b) => b.name === "Car")!;
    const t = bodyTip(car.name, car.kind, false, drawnFromWords(read(car.shape), (m) => fmtLength(m), (m) => fmtLengthNumber(m)));
    expect(guide).toContain(`("${t.name}: ${t.detail}")`);
  });
});
