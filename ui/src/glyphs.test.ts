import { describe, expect, it } from "vitest";
import type { CableNodes } from "./api";
import {
  GLYPH_GENERATORS,
  TOOTH_GENERATORS,
  generators,
  KNOT_DIAMETERS,
  MARKER_FRACTION,
  WRAP_DIAMETERS,
  axialOf,
  drumSpan,
  extendDrum,
  perp,
  planGlyphs,
  rotate,
  toBody,
  type GlyphBody,
  type Quat,
  type V3,
} from "./glyphs";

const I: Quat = [0, 0, 0, 1];
const body = (kind: string, position: V3, hasMesh = false, com: V3 | null = null, quaternion: Quat = I): GlyphBody => ({
  kind,
  hasMesh,
  position,
  quaternion,
  com,
});
const close = (a: number[], b: number[], tol = 1e-12): void => {
  expect(a.length).toBe(b.length);
  a.forEach((x, k) => expect(Math.abs(x - b[k]!)).toBeLessThanOrEqual(tol));
};

// The shipped capstan (1.27.0's examples/capstan.iscene, tests/golden/T1/capstan_180_mu0.3_x1.01 packed): two masses on slides
// hanging from a fixed post, the cord over a 10 mm wrap on the post.
const capstanBodies = [body("fixed", [0, 0, 0]), body("slide", [-0.01, 0, -0.2]), body("slide", [0.01, 0, -0.2])];
const capstanCords: CableNodes[] = [
  {
    name: "rope",
    diameter: 0.0005,
    nodes: [
      { type: "end", body: "M1", body_index: 1, point: [0, 0, 0] },
      { type: "wrap", body: "Post", body_index: 0, point: [0, 0, 0], axis: [0, 1, 0], e1: [1, 0, 0], radius: 0.01, turns: 0 },
      { type: "end", body: "M2", body_index: 2, point: [0, 0, 0] },
    ],
  },
];

describe("planGlyphs", () => {
  // rung AN.8 (symbols.ts): a sheave or a barrel as its symbol says, the plan before it
  // without the hook
  it("plans a sheave as its symbol says: off a meshless body, on a meshed one, and as before without the hook", () => {
    const wraps = (p: ReturnType<typeof planGlyphs>): number => p.glyphs.filter((g) => g.role === "wrap").length;
    const meshed = [body("fixed", [0, 0, 0], true), capstanBodies[1]!, capstanBodies[2]!];
    expect(wraps(planGlyphs(capstanBodies, capstanCords))).toBe(1);
    expect(wraps(planGlyphs(meshed, capstanCords))).toBe(0);
    const asked: [number, number, boolean][] = [];
    expect(wraps(planGlyphs(capstanBodies, capstanCords, (ci, k, part) => (asked.push([ci, k, part]), !part)))).toBe(1);
    expect(wraps(planGlyphs(meshed, capstanCords, (_ci, _k, part) => !part))).toBe(0);
    expect(wraps(planGlyphs(capstanBodies, capstanCords, () => false))).toBe(0);
    expect(wraps(planGlyphs(meshed, capstanCords, () => true))).toBe(1);
    // asked of the wrap alone, never of an end
    expect(asked).toEqual([[0, 1, false]]);
  });

  it("draws a wrap on a mesh-less body at its own radius, less half the cord", () => {
    const p = planGlyphs(capstanBodies, capstanCords);
    const w = p.glyphs.filter((g) => g.role === "wrap");
    expect(w).toHaveLength(1);
    expect(w[0]!.body).toBe(0);
    expect(w[0]!.cable).toBe(0);
    expect(w[0]!.node).toBe(1);
    expect(w[0]!.radius).toBeCloseTo(0.01 - 0.00025, 15);
    expect(w[0]!.length).toBe(Math.max(0.01, WRAP_DIAMETERS * 0.0005));
    close(w[0]!.axis, [0, 1, 0]);
    // the post is the wrap: no marker for it; each mass a marker
    const m = p.glyphs.filter((g) => g.role === "marker").map((g) => g.body);
    expect(m.sort()).toEqual([1, 2]);
    // the masses' ends sit at their centres of mass: no knot over the marker
    expect(p.glyphs.filter((g) => g.role === "end")).toHaveLength(0);
  });

  it("sizes a marker to its mechanism, not to the whole scene", () => {
    // the capstan, and a second, unconnected hang 2 m away: each set-up's
    // markers follow its own extent
    const bodies = [...capstanBodies, body("fixed", [2, 0, 0]), body("slide", [2, 0, -0.4])];
    const cords: CableNodes[] = [
      ...capstanCords,
      {
        name: "hang",
        diameter: 0.0005,
        nodes: [
          { type: "end", body: "Top", body_index: 3, point: [0, 0, 0] },
          { type: "end", body: "Load", body_index: 4, point: [0, 0, 0] },
        ],
      },
    ];
    const p = planGlyphs(bodies, cords);
    // the capstan's points: the wrap's centre and two masses 20 mm apart, 0.2 m below
    const capstan = Math.hypot(0.02, 0.2);
    expect(p.scale[1]).toBeCloseTo(capstan, 12);
    expect(p.markerRadius[1]).toBeCloseTo(MARKER_FRACTION * capstan, 12);
    expect(p.scale[4]).toBeCloseTo(0.4, 12);
    expect(p.markerRadius[4]).toBeCloseTo(MARKER_FRACTION * 0.4, 12);
    // the hang's fixed top is drawn as a knot at its end, not a marker
    const top = p.glyphs.filter((g) => g.body === 3);
    expect(top.map((g) => g.role)).toEqual(["end"]);
    expect(top[0]!.radius).toBeGreaterThanOrEqual(KNOT_DIAMETERS * 0.0005);
  });

  it("draws nothing over a body that has a mesh", () => {
    const bodies = capstanBodies.map((b, i) => (i === 0 ? { ...b, hasMesh: true } : b));
    const p = planGlyphs(bodies, capstanCords);
    expect(p.glyphs.some((g) => g.body === 0)).toBe(false);
  });

  it("spans a drum over the cord wound on it at the lay", () => {
    // the shipped drum: r 6 mm, pitch 1.2 mm, four turns wound
    const wound = 8 * Math.PI;
    const cords: CableNodes[] = [
      {
        name: "line",
        diameter: 0.0005,
        nodes: [
          { type: "drum", body: "Drum", body_index: 0, point: [0, 0, 0], axis: [0, -1, 0], e1: [-1, 0, 0], radius: 0.006, pitch: 0.0012, anchor: 0, z: 0, wound, psi: wound },
          { type: "end", body: "Mass", body_index: 1, point: [0, 0, 0] },
        ],
      },
    ];
    const p = planGlyphs([body("driven", [0, 0, 0]), body("slide", [-0.006, -0.0048, -0.15])], cords);
    const d = p.glyphs.find((g) => g.role === "drum")!;
    expect(drumSpan(cords[0]!.nodes[0]!)).toEqual([0, 0.0012 * 4]);
    // the four turns' 4.8 mm, padded 1 mm (2 cord diameters) each side
    expect(d.length).toBeCloseTo(0.0048 + 2 * 0.001, 12);
    // its middle 2.4 mm along the axis (-y) from the node's point
    close(d.centre, [0, -0.0024, 0]);
    // a driven drum is drawn as the drum: no marker
    expect(p.glyphs.some((g) => g.body === 0 && g.role === "marker")).toBe(false);
    // a take-off seen past the span widens it; one inside does not
    expect(extendDrum(d, 0.002, 0.0005)).toBe(d);
    const e = extendDrum(d, 0.01, 0.0005);
    expect(e.span).toEqual([0, 0.01]);
    expect(e.length).toBeCloseTo(0.01 + 0.002, 12);
    close(e.centre, [0, -0.005, 0]);
  });

  it("draws a hole as a ring round its normal, and a body no cord touches as a marker", () => {
    const cords: CableNodes[] = [
      {
        name: "fold",
        diameter: 0.0005,
        nodes: [
          { type: "end", body: "Plate", body_index: 0, point: [0, 0.2, 0.1] },
          { type: "via", body: "Plate", body_index: 0, point: [0, 0.2, 0], normal: [0, 0, -2] },
          { type: "end", body: "Back", body_index: 1, point: [0, -0.1, 0] },
        ],
      },
    ];
    const p = planGlyphs([body("fixed", [0, 0, 0]), body("slide", [0, 0.3, -0.05]), body("fixed", [5, 5, 5])], cords);
    const via = p.glyphs.find((g) => g.role === "via")!;
    close(via.axis, [0, 0, -1]);
    // Back's end is 0.1 m from its origin (its com: none given, so 0): a knot as well as the marker
    expect(p.glyphs.filter((g) => g.body === 1).map((g) => g.role).sort()).toEqual(["end", "marker"]);
    expect(p.glyphs.filter((g) => g.body === 2).map((g) => g.role)).toEqual(["marker"]);
    // the plate: its end and its hole, no marker at its origin
    expect(p.glyphs.filter((g) => g.body === 0).map((g) => g.role).sort()).toEqual(["end", "via"]);
  });

  it("draws no knot at a runner's laid point: its sleeve draws it where the solve puts it (rung K.8)", () => {
    // tests/cases/sleeve_bunch's rough sleeve: an end on the core, three
    // runners on its guide, an end on the tip
    const guide = { name: "sleeve", axis: [0, 0, 1] as V3, point: [0, 0, 0] as V3, radius: 0.01, z0: 0, z1: 0.5 };
    const cords: CableNodes[] = [
      {
        name: "rough",
        diameter: 0.0004,
        nodes: [
          { type: "end", body: "CoreRough", body_index: 0, point: [0.01, 0, 0] },
          ...[0.1, 0.2, 0.3].map((z) => ({ type: "runner" as const, body: "CoreRough", body_index: 0, point: [0.01, 0, z] as V3, guide, z })),
          { type: "end", body: "TipRough", body_index: 1, point: [0.01, 0, 0] },
        ],
      },
    ];
    const p = planGlyphs([body("fixed", [0, 0, 0]), body("slide", [0, 0, 0.4])], cords);
    const onCore = p.glyphs.filter((g) => g.cable === 0 && g.body === 0);
    // the core's own end alone: no glyph names a runner's node
    expect(onCore.map((g) => [g.role, g.node])).toEqual([["end", 0]]);
    expect(p.glyphs.some((g) => g.node !== null && g.node >= 1 && g.node <= 3)).toBe(false);
  });

  it("ignores a node whose body is unknown, and a wrap with no radius", () => {
    const cords: CableNodes[] = [
      {
        name: "x",
        diameter: 0,
        nodes: [
          { type: "end", body: "?", body_index: null, point: [0, 0, 0] },
          { type: "wrap", body: "A", body_index: 0, point: [0, 0, 0], axis: [0, 0, 1], radius: 0 },
          { type: "end", body: "?", body_index: 7, point: [0, 0, 0] },
        ],
      },
    ];
    const p = planGlyphs([body("fixed", [0, 0, 0])], cords);
    expect(p.glyphs.every((g) => g.role !== "wrap")).toBe(true);
    expect(p.markerRadius[0]).toBeGreaterThan(0);
  });
});

describe("frames", () => {
  it("rotates and takes a world point back into its body's frame", () => {
    const q: Quat = [0, 0, Math.SQRT1_2, Math.SQRT1_2]; // 90 deg about z
    close(rotate(q, [1, 0, 0]), [0, 1, 0], 1e-15);
    // a body whose com (body frame) is (0.1, 0, 0), at X with that turn:
    // its body-frame point (0.3, 0, 0) is at X + R (0.3 - 0.1, 0, 0)
    const X: V3 = [1, 2, 3];
    const p: V3 = [1, 2.2, 3];
    close(toBody(p, X, q, [0.1, 0, 0]), [0.3, 0, 0], 1e-15);
    expect(axialOf([0, 0, 5], [0, 0, 1], [0, 0, 1])).toBe(4);
  });

  it("takes the solver's perpendicular", () => {
    close(perp([0, 0, 1]), [1, 0, 0]);
    close(perp([1, 0, 0]), [0, 1, 0]);
  });
});

// A toothed wrap (rung AB.7, 1.18.0): a timing belt's pulley, the node's
// `teeth: true` (/api/nodes, rung AB.6), drawn with its teeth as solid
// ridges across its face; a smooth wrap as before.
describe("a toothed wrap's glyph (AB.7)", () => {
  const hinge = (x: number): GlyphBody => body("hinge", [x, 0, 0], false, [x, 0, 0]);
  const w = (body_index: number, teeth?: boolean) => ({ type: "wrap" as const, body: `P${body_index}`, body_index, point: [0, 0, 0] as V3, axis: [0, 1, 0] as V3, e1: [1, 0, 0] as V3, radius: 0.01, turns: 0, ...(teeth ? { teeth } : {}) });
  const plan = planGlyphs([hinge(0), hinge(0.1)], [{ name: "belt", diameter: 0.001, nodes: [w(0, true), w(1)], closed: true }]);
  it("is planned toothed where the node is, and only there", () => {
    const wraps = plan.glyphs.filter((g) => g.role === "wrap");
    expect(wraps.map((g) => g.teeth ?? false)).toEqual([true, false]);
  });
  it("draws every one of its TOOTH_GENERATORS generators solid; a smooth wrap's GLYPH_GENERATORS dashed", () => {
    const [toothed, smooth] = plan.glyphs.filter((g) => g.role === "wrap");
    const t = generators(toothed!);
    expect(t.length).toBe(TOOTH_GENERATORS);
    expect(t.every((x) => x.solid)).toBe(true);
    // evenly round it
    expect(t[1]!.angle - t[0]!.angle).toBeCloseTo((2 * Math.PI) / TOOTH_GENERATORS, 15);
    const s = generators(smooth!);
    expect(s.length).toBe(GLYPH_GENERATORS);
    expect(s.some((x) => x.solid)).toBe(false);
    // a drum's anchor solid, as before
    expect(generators({ role: "drum", anchor: 0.5 }).map((x) => x.solid)).toEqual([true, ...Array(GLYPH_GENERATORS - 1).fill(false)]);
    expect(generators({ role: "drum", anchor: 0.5 })[0]!.angle).toBe(0.5);
  });
});

// ---- rung AH.5: the sheave's width, the drum's barrel, their colours --------------

import * as glyphs from "./glyphs";
import { GLYPH_BODIES, GLYPH_CABLES, defaults, part, recorded } from "./turningcases";

describe("a sheave and a drum drawn from the scene's display fields (rung AH.5)", () => {
  const mm = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;

  it("draws a scene without them as before, point for point (the record, a8a50c37's)", () => {
    expect(part(defaults(), "glyphs")).toEqual(part(recorded(), "glyphs"));
    expect(part(defaults(true), "glyphs")).toEqual(part(recorded(), "glyphs"));
  });

  // the record's hoist: a drum on Drum (body 1) to a sheave on body 0, each
  // given its display fields as /api/nodes?display=1 answers them
  const WIDTH = 0.008;
  const LENGTH = 0.02;
  const given = GLYPH_CABLES.map((c, ci) =>
    ci !== 0 ? c : { ...c, nodes: c.nodes.map((n) => (n.type === "wrap" ? { ...n, width: WIDTH, color: "#2e8b57" } : n.type === "drum" ? { ...n, length: LENGTH, color: "#b8860b" } : n)) },
  );
  const plain = glyphs.planGlyphs(GLYPH_BODIES, GLYPH_CABLES).glyphs;
  const drawn = glyphs.planGlyphs(GLYPH_BODIES, given as CableNodes[]).glyphs;
  const of = (list: glyphs.Glyph[], role: string): glyphs.Glyph => list.find((g) => g.role === role && g.cable === 0)!;

  it("draws the sheave at its width along its axis, centred where the rule's is, in its colour", () => {
    const g = of(drawn, "wrap");
    const p = of(plain, "wrap");
    expect(g.length).toBe(WIDTH);
    expect(p.length).not.toBe(WIDTH);
    expect(g.width).toBe(WIDTH);
    expect(g.colour).toBe("#2e8b57");
    expect({ ...g, length: p.length, width: undefined, colour: undefined }).toEqual({ ...p, width: undefined, colour: undefined });
  });

  it("draws the drum's barrel at its length about the winding's middle, never widened in a run", () => {
    const g = of(drawn, "drum");
    const p = of(plain, "drum");
    expect(g.length).toBe(LENGTH);
    expect(g.barrel).toBe(LENGTH);
    expect(g.colour).toBe("#b8860b");
    const [lo, hi] = g.span!;
    expect(g.centre).toEqual([g.point[0], g.point[1] + (lo + hi) / 2, g.point[2]]); // its axis y
    expect(glyphs.extendDrum(g, hi + 1, 0.001)).toBe(g);
    expect(glyphs.fitDrum(g, 0.004)).toEqual(g);
    // the rule's barrel, as before, is widened
    expect(glyphs.extendDrum(p, hi + 1, 0.001).length).toBeGreaterThan(p.length);
  });

  it("is what the guide says of it, the rule's width from its constant", async () => {
    const fs = await import("node:fs");
    const path = await import("node:path");
    const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
    expect(text).toContain(`a wrap's \`width\` is its sheave's width along its axis (otherwise its radius, and never under ${glyphs.WRAP_DIAMETERS} cord diameters)`);
  });

  it("names the fields in its body's hover and read-out; nothing for a glyph the rule sizes", () => {
    const names = GLYPH_CABLES.map((c) => c.name);
    expect(glyphs.glyphWords(drawn, 0, names, mm)).toEqual(["sheave of hoist: width 8 mm, colour #2e8b57, the scene's"]);
    expect(glyphs.glyphWords(drawn, 1, names, mm)).toEqual(["drum's barrel of hoist: length 20 mm, colour #b8860b, the scene's"]);
    for (let b = 0; b < GLYPH_BODIES.length; b++) expect(glyphs.glyphWords(plain, b, names, mm)).toEqual([]);
  });
});
