import { describe as group, expect, it } from "vitest";
import {
  RANGE_INSET,
  basePlane,
  clampOffset,
  defaultReference,
  defaultSettings,
  describe,
  planeConstant,
  referenceOptions,
  rotate,
  sectionBodyOf,
  sectionPlane,
  sectionRange,
  turnAbout,
  unrotate,
  visibleCentre,
  type Extent,
  type PoseSet,
  type Q4,
  type SectionBody,
  type SectionSettings,
  type V3,
} from "./section";

const I: Q4 = [0, 0, 0, 1];
const close = (a: V3, b: V3, tol = 1e-12): void => {
  for (let k = 0; k < 3; k++) expect(Math.abs(a[k]! - b[k]!), `${a} vs ${b}`).toBeLessThan(tol);
};
/** A quaternion turning by `angle` about the unit axis a. */
const quat = (a: V3, angle: number): Q4 => [a[0] * Math.sin(angle / 2), a[1] * Math.sin(angle / 2), a[2] * Math.sin(angle / 2), Math.cos(angle / 2)];
/** The eight corners of a box (its own frame, centred), flat. */
const box = (sx: number, sy: number, sz: number): number[] => {
  const out: number[] = [];
  for (let k = 0; k < 8; k++) out.push((k & 1 ? 0.5 : -0.5) * sx, (k & 2 ? 0.5 : -0.5) * sy, (k & 4 ? 0.5 : -0.5) * sz);
  return out;
};
const settings = (o: Partial<SectionSettings>): SectionSettings => ({
  mode: "contains", reference: { kind: "world", axis: 2 }, turnDeg: 0, offset: 0, flip: false, carried: false, cutCords: false, ...o,
});
const fixedPoses = (bodies: SectionBody[]): PoseSet => bodies.map((b) => ({ origin: b.position, q: b.quaternion }));

group("the plane", () => {
  // a box-shaped part on a slide along x, its frame at (1, 2, 3)
  const slide: SectionBody = { name: "Shuttle", kind: "slide", axis: [1, 0, 0], position: [1, 2, 3], quaternion: I };
  const bodies = [slide];
  const poses = fixedPoses(bodies);
  const centre: V3 = [0, 0, 0];

  it("normal to a body's axis: through its position, moved along the axis", () => {
    const p = sectionPlane(settings({ mode: "normal", reference: { kind: "body", body: 0 }, offset: 0.05 }), bodies, poses, centre)!;
    close(p.normal, [1, 0, 0]);
    close(p.point, [1.05, 2, 3]);
    expect(planeConstant(p)).toBeCloseTo(-1.05, 12);
  });

  it("containing a body's axis: square to its frame at 0 and 90 deg (its x along the axis: its y)", () => {
    const at = (turnDeg: number, offset = 0) => sectionPlane(settings({ reference: { kind: "body", body: 0 }, turnDeg, offset }), bodies, poses, centre)!;
    // axis x body-x is zero here, so the zero is axis x body-y = z
    close(at(0).normal, [0, 0, 1]);
    close(at(0, -0.01).point, [1, 2, 2.99]);
    close(at(90).normal, [0, -1, 0]);
    close(at(180).normal, [0, 0, -1]);
  });

  it("the turn's zero is the body's own frame x, turned with the body", () => {
    // a hinge along world z, its frame turned 30 deg about z: at turn 0 the
    // plane contains the axis and the body's x, (cos 30, sin 30, 0)
    const q = quat([0, 0, 1], Math.PI / 6);
    const b: SectionBody = { name: "Arm", kind: "hinge", axis: [0, 0, 1], position: [0, 0, 0], quaternion: q };
    const p = basePlane(settings({ reference: { kind: "body", body: 0 } }), [b], fixedPoses([b]), centre)!;
    close(p.normal, [-Math.sin(Math.PI / 6), Math.cos(Math.PI / 6), 0]);
  });

  it("a world axis: its plane through the centre given; the old cut's zero (world x across, y for an axis near x)", () => {
    const c: V3 = [0.1, 0.2, 0.3];
    const z = basePlane(settings({ reference: { kind: "world", axis: 2 } }), bodies, poses, c)!;
    close(z.normal, [0, 1, 0]); // z x x
    close(z.point, c);
    const x = basePlane(settings({ reference: { kind: "world", axis: 0 } }), bodies, poses, c)!;
    close(x.normal, [0, 0, 1]); // x x y
    const n = basePlane(settings({ mode: "normal", reference: { kind: "world", axis: 1 } }), bodies, poses, c)!;
    close(n.normal, [0, 1, 0]);
  });

  it("the view direction is a reference like a world axis", () => {
    const d: V3 = [0, -3, 4];
    const p = basePlane(settings({ mode: "normal", reference: { kind: "view", direction: d } }), bodies, poses, centre)!;
    close(p.normal, [0, -0.6, 0.8]);
    expect(basePlane(settings({ reference: { kind: "view", direction: [0, 0, 0] } }), bodies, poses, centre)).toBeNull();
  });

  it("flipped: the same plane, the other half kept", () => {
    const s = settings({ mode: "normal", reference: { kind: "body", body: 0 }, offset: 0.02 });
    const a = sectionPlane(s, bodies, poses, centre)!;
    const b = sectionPlane({ ...s, flip: true }, bodies, poses, centre)!;
    close(b.normal, [-1, 0, 0]);
    close(a.point, b.point);
  });

  it("a known box cut at a known offset gives the known plane, and keeps what it should", () => {
    // a 0.2 x 0.1 x 0.1 box on a slide along x at (1, 2, 3); normal to the
    // axis, moved +0.04: the plane x = 1.04; of the box's corners those at
    // x = 0.9 are kept (n . (x - p) <= 0), those at 1.1 are cut away
    const s = settings({ mode: "normal", reference: { kind: "body", body: 0 }, offset: 0.04 });
    const p = sectionPlane(s, bodies, poses, centre)!;
    const corners = box(0.2, 0.1, 0.1);
    for (let k = 0; k < 24; k += 3) {
      const w: V3 = [1 + corners[k]!, 2 + corners[k + 1]!, 3 + corners[k + 2]!];
      const side = p.normal[0] * (w[0] - p.point[0]) + p.normal[1] * (w[1] - p.point[1]) + p.normal[2] * (w[2] - p.point[2]);
      expect(side <= 0).toBe(w[0] < 1.04);
    }
  });

  it("carried: a hinged body's plane keeps its place on the body as it turns; fixed: it stays where the scene put it", () => {
    // a hinge about world y through (0.5, 0, 0); the plane contains its axis
    const b: SectionBody = { name: "Crank", kind: "hinge", axis: [0, -1, 0], position: [0.5, 0, 0], quaternion: I };
    const s = settings({ reference: { kind: "body", body: 0 }, turnDeg: 30, offset: 0.01, carried: true });
    const at = (angle: number, carried: boolean) => {
      const q = quat([0, -1, 0], angle);
      return { q, p: sectionPlane({ ...s, carried }, [b], [{ origin: [0.5, 0, 0], q }], centre)! };
    };
    const ref = at(0, true);
    for (const angle of [0.3, 1.0, -0.7]) {
      const { q, p } = at(angle, true);
      // in the body's own frame the plane does not move
      close(unrotate(q, p.normal), unrotate(ref.q, ref.p.normal));
      close(unrotate(q, [p.point[0] - 0.5, p.point[1], p.point[2]]), unrotate(ref.q, [ref.p.point[0] - 0.5, ref.p.point[1], ref.p.point[2]]));
      // fixed, it does not move in the world
      close(at(angle, false).p.normal, ref.p.normal);
    }
  });

  it("a body's axis is a world direction at the scene's pose, whatever its frame's turn", () => {
    // a slide along world z whose frame is turned: the plane normal to it is z
    const b: SectionBody = { name: "S", kind: "slide", axis: [0, 0, 2], position: [0, 0, 0], quaternion: quat([1, 0, 0], 0.4) };
    const p = basePlane(settings({ mode: "normal", reference: { kind: "body", body: 0 } }), [b], fixedPoses([b]), centre)!;
    close(p.normal, [0, 0, 1]);
  });
});

group("the range and the centre", () => {
  // a 10:1 part: 1.0 along its slide's axis (z), 0.1 across, its frame at
  // its middle; a second, small part beside it, hidden
  const long: SectionBody = { name: "Rod", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0.5], quaternion: I };
  const other: SectionBody = { name: "Other", kind: "slide", axis: [1, 0, 0], position: [3, 0, 0], quaternion: I };
  const bodies = [long, other];
  const ext: Extent = { points: [box(0.1, 0.1, 1.0), box(0.2, 0.2, 0.2)], visible: [true, false] };
  const samples = [fixedPoses(bodies)];
  const inset = (lo: number, hi: number): [number, number] => [lo + (hi - lo) * RANGE_INSET, hi - (hi - lo) * RANGE_INSET];

  it("across a 10:1 part's axis the range is its width, not its length", () => {
    const r = sectionRange(settings({ reference: { kind: "body", body: 0 } }), bodies, samples, ext, [0, 0, 0])!;
    const want = inset(-0.05, 0.05);
    expect(r[0]).toBeCloseTo(want[0], 12);
    expect(r[1]).toBeCloseTo(want[1], 12);
  });

  it("along it, its length", () => {
    const r = sectionRange(settings({ mode: "normal", reference: { kind: "body", body: 0 } }), bodies, samples, ext, [0, 0, 0])!;
    const want = inset(-0.5, 0.5);
    expect(r[0]).toBeCloseTo(want[0], 12);
    expect(r[1]).toBeCloseTo(want[1], 12);
  });

  it("the whole slider cuts something: both ends strictly inside the extent", () => {
    const r = sectionRange(settings({ reference: { kind: "body", body: 0 } }), bodies, samples, ext, [0, 0, 0])!;
    expect(r[0]).toBeGreaterThan(-0.05);
    expect(r[1]).toBeLessThan(0.05);
  });

  it("over the stroke: a part that moves widens the range by its travel", () => {
    const moved = [fixedPoses(bodies), [{ origin: [0, 0, 0.8] as V3, q: I }, { origin: [3, 0, 0] as V3, q: I }]];
    // world Z normal through the centre of what is visible over both
    const c = visibleCentre(moved, ext)!;
    close(c, [0, 0, 0.65]);
    const r = sectionRange(settings({ mode: "normal" }), bodies, moved, ext, c)!;
    const want = inset(-0.65, 0.65);
    expect(r[0]).toBeCloseTo(want[0], 12);
    expect(r[1]).toBeCloseTo(want[1], 12);
  });

  it("a hidden body is left out; nothing visible gives no range", () => {
    const shown: Extent = { ...ext, visible: [true, true] };
    const c = visibleCentre(samples, shown)!;
    expect(c[0]).toBeCloseTo((3.1 - 0.05) / 2, 12);
    expect(sectionRange(settings({}), bodies, samples, { ...ext, visible: [false, false] }, [0, 0, 0])).toBeNull();
    expect(visibleCentre(samples, { ...ext, visible: [false, false] })).toBeNull();
  });

  it("a carried plane's range is measured with the plane at each sample", () => {
    // the rod turned 90 deg about x between samples on a hinge: carried, the
    // plane containing its axis turns with it and the range stays its width
    const h: SectionBody = { name: "Rod", kind: "hinge", axis: [1, 0, 0], position: [0, 0, 0], quaternion: I };
    const e: Extent = { points: [box(1.0, 0.1, 0.1)], visible: [true] };
    const turned = [[{ origin: [0, 0, 0] as V3, q: I }], [{ origin: [0, 0, 0] as V3, q: quat([1, 0, 0], Math.PI / 2) }]];
    const s = settings({ reference: { kind: "body", body: 0 }, carried: true });
    const r = sectionRange(s, [h], turned, e, [0, 0, 0])!;
    expect(r[1] - r[0]).toBeCloseTo(0.1 * (1 - 2 * RANGE_INSET), 12);
  });
});

group("the references offered and the default", () => {
  const coaxial: SectionBody[] = [
    { name: "A", kind: "fixed", axis: null, position: [0, 0, 0.106], quaternion: I },
    { name: "B", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0.106], quaternion: I },
    { name: "C", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0.2], quaternion: I },
    { name: "Drum", kind: "driven", axis: [0, 0, 1], position: [0, 0, 0.08], quaternion: quat([0, 0, 1], 0.58) },
  ];

  it("lists the world axes, every body with an axis, and the view", () => {
    expect(referenceOptions(coaxial).map((o) => o.key)).toEqual(["world:0", "world:1", "world:2", "body:1", "body:2", "body:3", "view"]);
    expect(referenceOptions(coaxial)[3]!.label).toBe("B (slide)");
    // nothing with an axis: the same list without body entries
    expect(referenceOptions([coaxial[0]!]).map((o) => o.key)).toEqual(["world:0", "world:1", "world:2", "view"]);
  });

  it("a screw (rung X.7): a body with an axis, and a sliding one, its axis the default's", () => {
    const lift: SectionBody[] = [coaxial[0]!, { name: "Nut", kind: "screw", axis: [0, 0, 1], position: [0, 0, 0.1], quaternion: I }];
    expect(referenceOptions(lift).map((o) => o.key)).toEqual(["world:0", "world:1", "world:2", "body:1", "view"]);
    expect(referenceOptions(lift)[3]!.label).toBe("Nut (screw)");
    expect(defaultReference(lift, [0, 1, 0]).reference).toEqual({ kind: "body", body: 1 });
  });

  it("slides sharing one axis: that axis, so a telescoping mechanism opens as it did", () => {
    const d = defaultReference(coaxial, [0, 0, 1]);
    expect(d.reference).toEqual({ kind: "body", body: 1 });
    expect(d.reason).toContain("shared by both sliding bodies"); // two: "both", not "all 2" (N.6)
  });

  it("parallel slides on different lines, or slides on different axes: world up, and says why", () => {
    const parallel = [...coaxial.slice(0, 2), { ...coaxial[2]!, position: [0.1, 0, 0.2] as V3 }];
    expect(defaultReference(parallel, [0, 0, 1]).reference).toEqual({ kind: "world", axis: 2 });
    // rung M.3 (walk 6, the mast): parallel side by side is said so, not
    // "do not share one axis"
    expect(defaultReference(parallel, [0, 0, 1]).reason).toBe("world Z (up), the direction both sliding bodies share (side by side, not on one line)");
    // along a world axis that is not up: that axis
    const level = parallel.map((b) => (b.kind === "slide" ? { ...b, axis: [1, 0, 0] as V3 } : b));
    const lv = defaultReference(level, [0, 0, 1]);
    expect(lv.reference).toEqual({ kind: "world", axis: 0 });
    expect(lv.reason).toBe("world X, the direction both sliding bodies share (side by side, not on one line)");
    // along no world axis: the first slide's own axis, said so
    const skew = parallel.map((b) => (b.kind === "slide" ? { ...b, axis: [1, 1, 0] as V3 } : b));
    const sk = defaultReference(skew, [0, 0, 1]);
    expect(sk.reference).toEqual({ kind: "body", body: 1 });
    expect(sk.reason).toBe("B's axis, parallel to both sliding bodies' (side by side, not on one line)");
    const crossed = [...coaxial.slice(0, 2), { ...coaxial[2]!, axis: [1, 0, 0] as V3 }];
    const d = defaultReference(crossed, [0, 0, 1]);
    expect(d.reference).toEqual({ kind: "world", axis: 2 });
    expect(d.reason).toBe("world Z (up), as its slides do not share one axis");
  });

  it("no slide (a hinge alone): world up, and says so; up follows gravity", () => {
    const hinge: SectionBody[] = [{ name: "Crank", kind: "hinge", axis: [0, -1, 0], position: [0, 0, 0], quaternion: I }];
    const d = defaultReference(hinge, [0, 0, 1]);
    expect(d.reference).toEqual({ kind: "world", axis: 2 });
    expect(d.reason).toContain("no sliding body");
    expect(defaultReference(hinge, [0, -1, 0]).reference).toEqual({ kind: "world", axis: 1 });
    expect(referenceOptions(hinge).map((o) => o.key)).toEqual(["world:0", "world:1", "world:2", "body:0", "view"]);
  });

  it("the default cut on coaxial slides is the old one: containing the axis, through it, world x across", () => {
    // the first cut: normal = axis x world-x through the model's box centre.
    // The default reference's plane at offset 0 is that plane when the
    // centre lies on the slides' line (a round telescoping part)
    const s = { ...defaultSettings(coaxial, [0, 0, 1]), mode: "contains" as const };
    const p = sectionPlane(s, coaxial, fixedPoses(coaxial), [9, 9, 9])!;
    close(p.normal, [0, 1, 0]); // z x x
    const centre: V3 = [0, 0, 0.3];
    expect(p.normal[0] * (centre[0] - p.point[0]) + p.normal[1] * (centre[1] - p.point[1]) + p.normal[2] * (centre[2] - p.point[2])).toBeCloseTo(0, 12);
  });
});

group("words and helpers", () => {
  const bodies: SectionBody[] = [{ name: "Crank", kind: "hinge", axis: [0, -1, 0], position: [0, 0, 0], quaternion: I }];

  it("names the plane by what defines it", () => {
    expect(describe(settings({ mode: "off" }), bodies)).toBe("no section");
    expect(describe(settings({ mode: "normal" }), bodies)).toBe("normal to world Z");
    expect(describe(settings({ reference: { kind: "body", body: 0 }, turnDeg: 30, offset: 0.004, carried: true }), bodies)).toBe(
      "containing Crank's axis, turned 30 deg, moved +4.00 mm, carried by Crank",
    );
    expect(describe(settings({ mode: "normal", reference: { kind: "view", direction: [0, 0, 1] }, offset: -0.0005, flip: true, cutCords: true }), bodies)).toBe(
      "normal to the view direction, moved -0.500 mm, the other half kept, cables cut too",
    );
  });

  it("turns vectors the right-handed way", () => {
    close(turnAbout([1, 0, 0], [0, 0, 1], Math.PI / 2), [0, 1, 0]);
    close(rotate(quat([0, 0, 1], Math.PI / 2), [1, 0, 0]), [0, 1, 0]);
    close(unrotate(quat([0, 0, 1], Math.PI / 2), [0, 1, 0]), [1, 0, 0]);
  });
});

// B-6: a typed offset was taken unbounded (1e9 mm).
group("clampOffset (B-6)", () => {
  it("bounds a typed offset to the visible extent, the slider's range with its inset given back", () => {
    const range: [number, number] = [-0.096, 0.096]; // an extent of +-0.1 inset 2 %
    expect(RANGE_INSET).toBe(0.02);
    expect(clampOffset(1e6, range)).toBeCloseTo(0.1, 12);
    expect(clampOffset(-1e6, range)).toBeCloseTo(-0.1, 12);
    expect(clampOffset(0.05, range)).toBe(0.05);
    expect(clampOffset(NaN, range)).toBe(0);
    expect(clampOffset(7, null)).toBe(7);
  });
});

// Rung AC.9 (1.19.0): the hinge's peer surfaces.  The section tool takes a
// cylindrical joint's axis (the body's own `axis`, through its position, as
// a hinge's) and a universal's `axis_a` through its `point` (the summary's
// `joint`, rung AC.8); a ball and a free body have no axis to offer.  The
// bodies are the scene crate's fixture of every kind (crates/scene/tests/
// fixtures/joints_scene.json), its universal off the origin.
group("a cylindrical's axis and a universal's axis_a (rung AC.9)", () => {
  const shaft = sectionBodyOf({ name: "Shaft", kind: "cylindrical", axis: [0, 1, 0], position: [0.3, 0, 0], quaternion: I, joint: { kind: "cylindrical", coords: ["turn", "travel"], point: null, axis: [0, 1, 0], axis_a: null, axis_b: null } });
  // the universal's frame and its point apart, so the line is seen to run
  // through the point, not the position
  const cross = sectionBodyOf({ name: "Cross", kind: "universal", axis: null, position: [0, 0, 0.2], quaternion: quat([0, 0, 1], 0.4), joint: { kind: "universal", coords: ["a", "b"], point: [0, 0.1, 0.1], axis: null, axis_a: [0, 0, 1], axis_b: [1, 0, 0] } });
  const ball = sectionBodyOf({ name: "Socket", kind: "ball", axis: null, position: [0.1, 0, 0.1], quaternion: I, joint: { kind: "ball", coords: ["rx", "ry", "rz"], point: [0.1, 0, 0.1], axis: null, axis_a: null, axis_b: null } });
  const free = sectionBodyOf({ name: "Part", kind: "free", axis: null, position: [0, 0, -0.2], quaternion: I, joint: { kind: "free", coords: ["x", "y", "z", "rx", "ry", "rz"], point: null, axis: null, axis_a: null, axis_b: null } });
  const bodies = [shaft, cross, ball, free];
  const centre: V3 = [0, 0, 0];

  it("offers the cylindrical and the universal as references, not the ball or the free body", () => {
    expect(referenceOptions(bodies).filter((o) => o.reference?.kind === "body").map((o) => o.label)).toEqual(["Shaft (cylindrical)", "Cross (universal)"]);
  });
  it("cuts normal to the cylindrical's axis through its position", () => {
    const p = sectionPlane(settings({ mode: "normal", reference: { kind: "body", body: 0 } }), bodies, fixedPoses(bodies), centre)!;
    close(p.normal, [0, 1, 0]);
    close(p.point, [0.3, 0, 0]);
  });
  it("cuts normal to the universal's axis_a through its point, fixed and carried by its body's pose", () => {
    const at = (poses: PoseSet) => sectionPlane(settings({ mode: "normal", reference: { kind: "body", body: 1 }, carried: true }), bodies, poses, centre)!;
    const p = at(fixedPoses(bodies));
    close(p.normal, [0, 0, 1]);
    close(p.point, [0, 0.1, 0.1]);
    // carried: the body turned by a about axis_a (z) about its point, its
    // frame's origin turned with it; the plane through the point still
    const turn = quat([0, 0, 1], 0.9);
    const origin = rotate(turn, [0, -0.1, 0.1]).map((x, k) => x + [0, 0.1, 0.1][k]!) as V3;
    const poses = fixedPoses(bodies);
    // its scene turn of 0.4 about z and the 0.9 after it: 1.3 about z
    poses[1] = { origin, q: quat([0, 0, 1], 1.3) };
    const c = at(poses);
    close(c.normal, [0, 0, 1], 1e-12);
    close(c.point, [0, 0.1, 0.1], 1e-12);
  });
});
