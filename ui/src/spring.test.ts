// The springs as drawn and named (rung E.3, 1.6.0; spring.ts), and the
// pick between a cord and a spring (pick.ts, cordOrSpring).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import type { SpringInfo } from "./api";
import { cordOrSpring } from "./pick";
import type { BodyPose } from "./rope";
import { LEAF_WIDTH_OF_THICKNESS, ROD_OF_DIAMETER, SPRING_FORM_SIZES, STRUT_BARREL_SHARE, drawnForm, formLines, formatFactor, formLooks, formSize, springTube, type FormLooks } from "./spring";
import { COIL_TURNS, DEFAULT_COIL_SCENE_FRACTION, DEFAULT_SPRING_INDEX, END_TAPER_TURNS, POINTS_PER_TURN, coil, coilLines, coilSize, endAt, formatStiffness, helixRadius, nearestOnSegment, springEnds, springTip, taperAt, type V3 } from "./spring";

const spring = (o: Partial<SpringInfo> = {}): SpringInfo => ({
  name: "hang",
  body_a: "Weight",
  body_a_index: 2,
  point_a: [0, 0, 0],
  body_b: null,
  body_b_index: null,
  point_b: [0, 0, 0],
  stiffness: 50,
  damping: 3,
  rest_length: 0.09,
  min_length: null,
  max_length: null,
  ...o,
});

const near = (a: ArrayLike<number>, b: ArrayLike<number>, tol = 1e-9): void => {
  expect(a.length).toBe(b.length);
  for (let k = 0; k < a.length; k++) expect(Math.abs(a[k]! - b[k]!), `[${k}] ${a[k]} against ${b[k]}`).toBeLessThan(tol);
};

describe("a spring's ends", () => {
  it("a body's point is placed as a mesh vertex is: X + R(Q) (p - com)", () => {
    // a quarter turn about z: x goes to y
    const s = Math.SQRT1_2;
    const pose: BodyPose = { X: [1, 2, 3], Q: [0, 0, s, s], com: [0.1, 0, 0] };
    near(endAt([0.3, 0, 0], pose), [1, 2.2, 3]);
  });

  it("a world end is the point as written, and a body without a pose draws nothing", () => {
    const pose: BodyPose = { X: [0, 0, -0.1], Q: [0, 0, 0, 1], com: [0, 0, 0] };
    const e = springEnds(spring({ point_b: [0, 0, 0.5] }), (i) => (i === 2 ? pose : null));
    expect(e).not.toBeNull();
    near(e![0], [0, 0, -0.1]);
    near(e![1], [0, 0, 0.5]);
    expect(springEnds(spring({ body_b: "Frame", body_b_index: 1 }), (i) => (i === 2 ? pose : null))).toBeNull();
    expect(springEnds(spring({ body_a_index: null }), () => pose)).toBeNull();
  });
});

describe("the coil's size (rung F.7, issue 0002)", () => {
  it("is the scene's diameter, wire and turns when given", () => {
    const z = coilSize({ diameter: 0.006, wire_diameter: 0.0006, turns: 12 }, 1.3);
    expect(z).toEqual({ diameter: 0.006, wire: 0.0006, turns: 12, from: { diameter: "scene", wire: "scene", turns: "scene" } });
    // the wire's centre line inside the outer diameter by half a wire, so
    // the coil's outside is the scene's diameter / 2
    expect(helixRadius(z) + z.wire / 2).toBeCloseTo(0.006 / 2, 15);
  });

  it("without sizes, the viewer's: a share of the scene's size, never of the length at the lay", () => {
    const z = coilSize(null, 1.3);
    expect(z.diameter).toBeCloseTo(DEFAULT_COIL_SCENE_FRACTION * 1.3, 15);
    expect(z.wire).toBeCloseTo(z.diameter / DEFAULT_SPRING_INDEX, 15);
    expect(z.turns).toBe(COIL_TURNS);
    expect(z.from).toEqual({ diameter: "viewer", wire: "viewer", turns: "viewer" });
    // the length at the lay is not an input: two springs of one scene, laid
    // 4 mm and 84 mm long, are drawn alike (1.6.0 drew them 0.32 mm and
    // 6.7 mm in radius)
    expect(coilSize({ diameter: null, wire_diameter: null, turns: null }, 1.3)).toEqual(z);
  });

  it("fills each size it lacks on its own, the wire and the diameter kept in proportion", () => {
    const w = coilSize({ diameter: null, wire_diameter: 0.001, turns: null }, 1.3);
    expect(w.diameter).toBeCloseTo(DEFAULT_SPRING_INDEX * 0.001, 15);
    expect(w.from).toEqual({ diameter: "viewer", wire: "scene", turns: "viewer" });
    const d = coilSize({ diameter: 0.02, wire_diameter: null, turns: 7.5 }, 1.3);
    expect(d.wire).toBeCloseTo(0.02 / DEFAULT_SPRING_INDEX, 15);
    expect(d.turns).toBe(7.5);
    expect(d.from).toEqual({ diameter: "scene", wire: "viewer", turns: "scene" });
    // a wire as thick as the coil leaves no helix, never a negative radius
    expect(helixRadius({ diameter: 0.001, wire: 0.002 })).toBe(0);
  });
});

describe("the coil", () => {
  const a: V3 = [0, 0, 0];
  const b: V3 = [0, 0, -0.1];
  const L = 0.1;
  const size = coilSize({ diameter: 0.006, wire_diameter: 0.0006, turns: 12 }, 1);
  const R = helixRadius(size);
  const c = coil(a, b, R, size.turns);
  const pts = (x: Float32Array, k: number): V3 => [x[3 * k]!, x[3 * k + 1]!, x[3 * k + 2]!];
  const n = c.length / 3;
  const radial = (p: V3): number => Math.hypot(p[0], p[1]);

  it("runs from one attachment point to the other: its first and last points the ends", () => {
    expect(n).toBe(Math.ceil(size.turns * POINTS_PER_TURN) + 1);
    // exactly, to float32 (the tube's arrays): the ends are written, not summed
    expect(pts(c, 0)).toEqual(Array.from(Float32Array.from(a)));
    expect(pts(c, n - 1)).toEqual(Array.from(Float32Array.from(b)));
  });

  it("has no straight leg: the radius closes to the axis over the end turn, no segment longer than a turn's chord", () => {
    // a chord of a full-radius turn at the pitch (the length over the turns)
    const step = Math.hypot(2 * R * Math.sin(Math.PI / POINTS_PER_TURN), L / size.turns / POINTS_PER_TURN);
    let longest = 0;
    for (let k = 1; k < n; k++) {
      const p = pts(c, k - 1);
      const q = pts(c, k);
      longest = Math.max(longest, Math.hypot(q[0] - p[0], q[1] - p[1], q[2] - p[2]));
    }
    // 1.6.0's lead was 8 % of the length (8 mm here), 20 times a chord
    expect(longest).toBeLessThanOrEqual(step * (1 + 1e-5));
    // the radius rises from the axis to the coil's over END_TAPER_TURNS of
    // a turn at each end, without a step, and holds between
    const taperPts = END_TAPER_TURNS * POINTS_PER_TURN;
    for (let k = 1; k <= taperPts; k++) {
      expect(radial(pts(c, k))).toBeGreaterThan(radial(pts(c, k - 1)));
      expect(radial(pts(c, n - 1 - k))).toBeGreaterThan(radial(pts(c, n - k)));
    }
    for (let k = taperPts; k <= n - 1 - taperPts; k++) expect(radial(pts(c, k))).toBeCloseTo(R, 6);
    expect(taperAt(0, 0.1)).toBe(0);
    expect(taperAt(1, 0.1)).toBe(0);
    expect(taperAt(0.05, 0.1)).toBeCloseTo(Math.SQRT1_2, 12);
    expect(taperAt(0.5, 0.1)).toBe(1);
  });

  it("goes round the scene's turns, its pitch the length now over them", () => {
    let turned = 0;
    for (let k = 2; k < n - 1; k++) {
      const p = pts(c, k - 1);
      const q = pts(c, k);
      let d = Math.atan2(q[1], q[0]) - Math.atan2(p[1], p[0]);
      if (d > Math.PI) d -= 2 * Math.PI;
      if (d < -Math.PI) d += 2 * Math.PI;
      turned += d;
    }
    // the first and last steps leave and reach the axis (no angle there)
    expect(Math.abs(turned) / (2 * Math.PI)).toBeCloseTo(size.turns - 2 / POINTS_PER_TURN, 6);
    // a whole turn on: the same angle, a pitch further along the axis
    const k = Math.floor(n / 2);
    const p = pts(c, k);
    const q = pts(c, k + POINTS_PER_TURN);
    expect(-(q[2] - p[2])).toBeCloseTo(L / size.turns, 6);
    near([q[0], q[1]], [p[0], p[1]], 1e-7);
  });

  it("is laid again for new ends: stretched, its pitch opens and its radius stays", () => {
    const c2 = coil(a, [0, 0, -0.2], R, size.turns);
    expect(c2.length).toBe(c.length);
    const mid = (x: Float32Array): number => -x[3 * Math.floor(x.length / 6) + 2]!;
    expect(mid(c2)).toBeCloseTo(2 * mid(c), 6);
    const k = Math.floor(n / 2);
    expect(radial(pts(c2, k))).toBeCloseTo(radial(pts(c, k)), 7);
  });

  it("ends at one point give the two points alone", () => {
    expect(Array.from(coil(a, a, R))).toEqual([0, 0, 0, 0, 0, 0]);
  });
});

describe("the tooltip's words", () => {
  const mm = (m: number): string => `${(m * 1000).toFixed(1)} mm`;
  const N = (f: number): string => `${f.toFixed(3)} N`;

  it("names the spring, its k and its length, and k (L - L0) where L0 is known", () => {
    const t = springTip(spring(), 0.1, mm, N);
    expect(t.name).toBe("hang");
    expect(t.lines[0]).toBe("spring, k 50 N/m, length 100.0 mm");
    // 50 N/m x (0.1 - 0.09) m = 0.5 N, stretched
    expect(t.lines[1]).toBe("k (L - L0): 0.500 N, stretched (rest length 90.0 mm)");
    expect(springTip(spring(), 0.08, mm, N).lines[1]).toContain("compressed");
  });

  it("says nothing of a force with no rest length, and says when the travel is passed", () => {
    expect(springTip(spring({ rest_length: null }), 0.1, mm, N).lines).toHaveLength(1);
    const t = springTip(spring({ rest_length: null, min_length: 0.02, max_length: 0.05 }), 0.1, mm, N);
    expect(t.lines[1]).toBe("longer than its travel's 50.0 mm");
    expect(springTip(spring({ rest_length: null, min_length: 0.02 }), 0.01, mm, N).lines[1]).toBe("shorter than its travel's 20.0 mm");
  });

  it("names the coil's sizes and whether they are the scene's or the viewer's (rung F.7)", () => {
    const given = coilSize({ diameter: 0.006, wire_diameter: 0.0006, turns: 12 }, 1);
    const t = springTip(spring({ rest_length: null }), 0.1, mm, N, given);
    expect(t.lines.slice(1)).toEqual(["drawn 6.0 mm across, wire 0.6 mm, 12 turns", "the scene's sizes"]);
    const none = coilSize(null, 1);
    expect(coilLines(none, mm)).toEqual(["drawn 10.0 mm across, wire 1.3 mm, 8 turns", "the viewer's size: the scene gives none"]);
    const mixed = coilSize({ diameter: 0.006, wire_diameter: null, turns: null }, 1);
    expect(coilLines(mixed, mm)[1]).toBe("the scene's diameter; the viewer's wire, turns");
    // the width control: said when it is not 1x
    expect(coilLines(given, mm, 1)).toHaveLength(2);
    expect(coilLines(given, mm, 3)[2]).toBe("wire drawn 3× its diameter");
    expect(springTip(spring({ rest_length: null }), 0.1, mm, N, given, 1.5).lines.at(-1)).toBe("wire drawn 1.5× its diameter");
  });

  it("writes a stiffness in N/m, kN/m or MN/m", () => {
    expect(formatStiffness(50)).toBe("50 N/m");
    expect(formatStiffness(12345)).toBe("12.3 kN/m");
    expect(formatStiffness(2.5e6)).toBe("2.5 MN/m");
  });
});

describe("the pick", () => {
  it("the nearest point of a segment on screen", () => {
    expect(nearestOnSegment([0, 0], [10, 0], [5, 3])).toEqual({ t: 0.5, d: 3 });
    expect(nearestOnSegment([0, 0], [10, 0], [-4, 3])).toEqual({ t: 0, d: 5 });
    expect(nearestOnSegment([2, 2], [2, 2], [2, 5])).toEqual({ t: 0, d: 3 });
  });

  it("a cord or a spring: the one the pointer is on, the front one of two, else the nearer", () => {
    const at = (offPx: number, radiusPx: number, depth: number) => ({ offPx, radiusPx, depth });
    expect(cordOrSpring(null, null)).toBeNull();
    expect(cordOrSpring(at(3, 1, 5), null)).toBe("cord");
    expect(cordOrSpring(null, at(3, 1, 5))).toBe("spring");
    // on the spring's coil, beside the cord
    expect(cordOrSpring(at(4, 1, 1), at(2, 6, 9))).toBe("spring");
    // on both: the one in front
    expect(cordOrSpring(at(0.5, 1, 1), at(2, 6, 9))).toBe("cord");
    expect(cordOrSpring(at(0.5, 1, 9), at(2, 6, 1))).toBe("spring");
    // on neither: the nearer on the screen
    expect(cordOrSpring(at(5, 1, 1), at(7, 1, 9))).toBe("cord");
    expect(cordOrSpring(at(7, 1, 1), at(5, 1, 9))).toBe("spring");
  });
});

// rung F.7: the viewer's guide (ui/README.md, copied to docs/viewer.md)
// says what is drawn; its numbers are these constants', so a change to one
// fails here until the words follow
describe("the guide's coil sentence", () => {
  it("states the viewer's default size and the taper from the constants", () => {
    const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
    const share: Record<number, string> = { 2: "a half", 4: "a quarter", 8: "an eighth", 10: "a tenth" };
    const half: Record<number, string> = { 0.5: "half turn", 0.25: "quarter turn", 1: "turn" };
    expect(text).toContain(`a diameter of ${DEFAULT_COIL_SCENE_FRACTION * 100} % of the scene's size`);
    expect(text).toContain(`a wire of ${share[DEFAULT_SPRING_INDEX]} of that, and ${COIL_TURNS} turns`);
    expect(text).toContain(`tapering to the axis over the last ${half[END_TAPER_TURNS]}`);
  });
});

// ---- the real spring (rung AN.9, 2.0.0's item 4) ---------------------------------------


describe("a spring's form as the app reads it (formLooks, drawnForm)", () => {
  it("reads the four fields, null for anything it cannot draw", () => {
    expect(formLooks({ form: "leaf", length: 0.03, width: 0.004, rod: null })).toEqual({ form: "leaf", length: 0.03, width: 0.004, rod: null });
    expect(formLooks({ form: "coil", length: -1, width: "x", rod: NaN })).toEqual({ form: null, length: null, width: null, rod: null });
    expect(formLooks(undefined)).toEqual({ form: null, length: null, width: null, rod: null });
  });
  it("draws no form as a coil, and as a damper on a joint spring of stiffness 0", () => {
    const none = { form: null };
    expect(drawnForm(none, false, 10)).toBe("helical");
    expect(drawnForm(none, true, 0.2)).toBe("helical");
    expect(drawnForm(none, true, 0)).toBe("damper");
    expect(drawnForm({ form: "strut" }, true, 0)).toBe("strut");
    // a spiral between two points (the reader refuses it) is drawn as a coil
    expect(drawnForm({ form: "spiral" }, false, 10)).toBe("helical");
    expect(drawnForm({ form: "spiral" }, true, 1)).toBe("spiral");
  });
});

describe("a spring between two points drawn as its form (springTube): hand values", () => {
  const a: V3 = [0, 0, 0];
  const b: V3 = [0.1, 0, 0];
  const looks = (o: Partial<FormLooks>): FormLooks => ({ form: null, length: null, width: null, rod: null, ...o });
  it("a strut: the barrel 20 mm across for 60 mm from a, the 8 mm rod on to b", () => {
    const coil = coilSize({ diameter: 0.02, wire_diameter: null, turns: null }, 1);
    const z = formSize("strut", coil, looks({ form: "strut", length: 0.06, rod: 0.008 }), false, 0.1);
    const t = springTube(a, b, z);
    near(t.points, [0, 0, 0, 0.06, 0, 0, 0.1, 0, 0], 1e-7);
    near(t.radii, [0.01, 0.004]);
    expect(t.band).toBeNull();
    expect(z.from).toMatchObject({ length: "scene", rod: "scene" });
  });
  it("a strut's rule: its barrel half the rest length, its rod 0.4 of its diameter, never past b", () => {
    const coil = coilSize({ diameter: 0.02, wire_diameter: null, turns: null }, 1);
    const z = formSize("strut", coil, looks({ form: "strut" }), false, 0.1);
    expect(z.length).toBeCloseTo(STRUT_BARREL_SHARE * 0.1, 15);
    expect(z.rod).toBeCloseTo(ROD_OF_DIAMETER * 0.02, 15);
    expect(z.from).toMatchObject({ length: "viewer", rod: "viewer" });
    near(springTube(a, b, z).points, [0, 0, 0, 0.05, 0, 0, 0.1, 0, 0], 1e-7);
    // a barrel longer than the ends' distance is the whole line
    const long = formSize("strut", coil, looks({ form: "strut", length: 0.5 }), false, 0.1);
    const t = springTube(a, b, long);
    near(t.points, [0, 0, 0, 0.1, 0, 0], 1e-7);
    near(t.radii, [0.01]);
  });
  it("a leaf: one band from a to b, 12 mm wide across the line, 1 mm thick", () => {
    const coil = coilSize({ diameter: null, wire_diameter: 0.001, turns: null }, 1);
    const z = formSize("leaf", coil, looks({ form: "leaf", width: 0.012 }), false);
    const t = springTube(a, b, z);
    near(t.points, [0, 0, 0, 0.1, 0, 0], 1e-7);
    near(t.radii, [0.0005]);
    expect(t.band!.half).toBeCloseTo(0.006, 15);
    // square to the line (x): perp's choice, +y
    near(t.band!.across, [0, 1, 0]);
    // a leaf with no wire given: its width over LEAF_WIDTH_OF_THICKNESS thick
    const rule = formSize("leaf", coilSize(null, 1), looks({ form: "leaf", width: 0.012 }), false);
    expect(rule.thickness).toBeCloseTo(0.012 / LEAF_WIDTH_OF_THICKNESS, 15);
    expect(rule.from.thickness).toBe("viewer");
  });
  it("a helical coil: the coil as before, the wire's radius each segment", () => {
    const coilZ = coilSize({ diameter: 0.012, wire_diameter: 0.0012, turns: 8 }, 1);
    const t = springTube(a, b, formSize("helical", coilZ, looks({}), false));
    near(t.points, coil(a, b, helixRadius(coilZ), 8));
    expect(t.radii.every((r) => r === 0.0006)).toBe(true);
  });
  it("names its form and its sizes, the scene's or the rule's", () => {
    const fmt = (m: number): string => `${Number((m * 1000).toPrecision(3))} mm`;
    const coilZ = coilSize({ diameter: 0.02, wire_diameter: null, turns: null }, 1);
    expect(formLines(formSize("strut", coilZ, looks({ form: "strut", rod: 0.008 }), false, 0.1), fmt)).toEqual(["a strut: barrel 20 mm across (the scene's), 50 mm long (the rule's); rod 8 mm (the scene's)"]);
    expect(formLines(formSize("helical", coilZ, looks({}), false), fmt)).toEqual([]);
    // the width control's factor beside the sizes it scales (AN.9's verifier's note 4): a strut's
    // barrel and rod, a leaf's band; a coil's is coilLines' own line, a factor of 1 says nothing
    const strut = formSize("strut", coilZ, looks({ form: "strut", rod: 0.008 }), false, 0.1);
    expect(formLines(strut, fmt, 2).at(-1)).toBe(`barrel and rod drawn ${formatFactor(2)}× their diameters`);
    expect(formLines(strut, fmt, 1)).toEqual(formLines(strut, fmt));
    expect(formLines(formSize("leaf", coilZ, looks({ form: "leaf", width: 0.004 }), false), fmt, 1.5).at(-1)).toBe(`drawn ${formatFactor(1.5)}× its width and thickness`);
    expect(formLines(formSize("helical", coilZ, looks({}), false), fmt, 2)).toEqual([]);
  });
});

describe("SPRING_FORM_SIZES is what each form's drawing reads (the viewer.md table's sizes)", () => {
  const all: Record<string, number> = { diameter: 0.02, wire_diameter: 0.001, turns: 5, length: 0.06, width: 0.01, rod: 0.008 };
  /** The tube of form `form` with every size given, `k` moved. */
  const tube = (form: "helical" | "leaf" | "strut", moved: string | null): number[] => {
    const v = (key: string): number => all[key]! * (key === moved ? 1.25 : 1);
    const coil = coilSize({ diameter: v("diameter"), wire_diameter: v("wire_diameter"), turns: v("turns") }, 1);
    const z = formSize(form, coil, { form, length: v("length"), width: v("width"), rod: v("rod") }, false, 0.1);
    const t = springTube([0, 0, 0], [0.1, 0, 0], z);
    return [...t.points, ...t.radii, t.band?.half ?? -1];
  };
  for (const [form, sizes] of Object.entries(SPRING_FORM_SIZES.points) as ["helical" | "leaf" | "strut", readonly string[]][]) {
    it(`a ${form} between two points reads ${sizes.join(", ")} and nothing else`, () => {
      const base = tube(form, null);
      for (const k of Object.keys(all)) {
        const moved = tube(form, k);
        const same = moved.length === base.length && moved.every((x, i) => x === base[i]);
        expect(same, `${form}: ${k} ${sizes.includes(k) ? "moves" : "does not move"} the drawing`).toBe(!sizes.includes(k));
      }
    });
  }
});

describe("the server's answer with form=1 (ui/src/fixtures/forms.json, crates/viewer/tests/forms.rs)", () => {
  const answer = JSON.parse(fs.readFileSync(path.join(__dirname, "fixtures", "forms.json"), "utf8"));
  const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "e2e", "fixtures", "forms.json"), "utf8"));
  it("decodes each spring's and joint spring's form as the scene gives it, and draws each as its form", async () => {
    const { jointSpringsOf } = await import("./jointspring");
    const byName = new Map<string, Record<string, unknown>>(scene.springs.map((x: Record<string, unknown>) => [x.name as string, x]));
    const drawn: string[] = [];
    for (const s of answer.springs as SpringInfo[]) {
      const given = byName.get(s.name)!;
      expect(formLooks(s), s.name).toEqual(formLooks(given));
      drawn.push(`${s.name} ${drawnForm(formLooks(s), false, s.stiffness)}`);
    }
    for (const js of jointSpringsOf(answer)) {
      expect(js.form, js.name).toEqual(formLooks(byName.get(js.name)!));
      drawn.push(`${js.name} ${drawnForm(js.form, true, js.stiffness)}`);
    }
    expect(drawn.sort()).toEqual(["blade leaf", "clock spiral", "coil helical", "dashpot damper", "gas strut", "lift strut", "pull helical", "reed leaf"]);
  });
});
