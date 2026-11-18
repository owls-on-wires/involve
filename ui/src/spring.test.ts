// The springs as drawn and named (rung E.3, 1.6.0; spring.ts), and the
// pick between a cord and a spring (pick.ts, cordOrSpring).
import { describe, expect, it } from "vitest";
import type { SpringInfo } from "./api";
import { cordOrSpring } from "./pick";
import type { BodyPose } from "./rope";
import { COIL_FRACTION, COIL_TURNS, LEAD_FRACTION, POINTS_PER_TURN, coil, coilRadius, endAt, formatStiffness, nearestOnSegment, springEnds, springTip, type V3 } from "./spring";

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

describe("the coil", () => {
  const a: V3 = [0, 0, 0];
  const b: V3 = [0, 0, -0.1];
  const L = 0.1;
  const r = coilRadius(L, 1);
  const c = coil(a, b, r);
  const pts = (k: number): V3 => [c[3 * k]!, c[3 * k + 1]!, c[3 * k + 2]!];
  const n = c.length / 3;

  it("its radius is COIL_FRACTION of the length at the lay, or the fallback with none", () => {
    expect(r).toBeCloseTo(COIL_FRACTION * L, 15);
    expect(coilRadius(0, 0.005)).toBe(0.005);
    expect(coilRadius(NaN, 0.005)).toBe(0.005);
  });

  it("runs from one end to the other: a lead, COIL_TURNS turns at the coil's radius, a lead", () => {
    expect(n).toBe(COIL_TURNS * POINTS_PER_TURN + 3);
    // float32, as the tube's arrays are: half an ulp of 0.1 m is 3.7e-9 m
    near(pts(0), a, 1e-8);
    near(pts(n - 1), b, 1e-8);
    // every coil point at the radius from the axis, between the leads
    for (let k = 1; k < n - 1; k++) {
      const p = pts(k);
      expect(Math.hypot(p[0], p[1])).toBeCloseTo(r, 6);
      const along = -p[2];
      expect(along).toBeGreaterThanOrEqual(LEAD_FRACTION * L - 1e-7);
      expect(along).toBeLessThanOrEqual(L - LEAD_FRACTION * L + 1e-7);
    }
    // the turns: the angle about the axis goes round COIL_TURNS times
    let turned = 0;
    for (let k = 2; k < n - 1; k++) {
      const p = pts(k - 1);
      const q = pts(k);
      let d = Math.atan2(q[1], q[0]) - Math.atan2(p[1], p[0]);
      if (d > Math.PI) d -= 2 * Math.PI;
      if (d < -Math.PI) d += 2 * Math.PI;
      turned += d;
    }
    expect(Math.abs(turned) / (2 * Math.PI)).toBeCloseTo(COIL_TURNS, 6);
  });

  it("is laid again for new ends: stretched, its pitch opens and its radius stays", () => {
    const c2 = coil(a, [0, 0, -0.2], r);
    expect(c2.length).toBe(c.length);
    const mid = (x: Float32Array): number => -x[3 * Math.floor(x.length / 6) + 2]!;
    expect(mid(c2)).toBeCloseTo(2 * mid(c), 6);
  });

  it("ends at one point give the two points alone", () => {
    expect(Array.from(coil(a, a, r))).toEqual([0, 0, 0, 0, 0, 0]);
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
