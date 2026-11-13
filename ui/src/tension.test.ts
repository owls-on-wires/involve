import { describe, expect, it } from "vitest";
import { LOAD_RAMP, MIN_SCALE_N, SLACK_COLOUR, SLACK_FRACTION, TensionScale, formatNewtons, hasLoad, type RGB } from "./tension";

const rgb = (hex: string): RGB => {
  const v = parseInt(hex.slice(1), 16);
  return [((v >> 16) & 255) / 255, ((v >> 8) & 255) / 255, (v & 255) / 255];
};
const lum = (c: RGB): number => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];

describe("TensionScale", () => {
  const s = new TensionScale(2.0);

  it("takes its maximum from the run's peak", () => {
    expect(s.max).toBe(2.0);
    expect(s.slack).toBeCloseTo(2.0 * SLACK_FRACTION);
  });

  it("shows zero, the solver's residue and NaN as slack, in the slack colour", () => {
    for (const t of [0, -0.1, 1e-9, s.slack, NaN]) {
      expect(s.isSlack(t)).toBe(true);
      expect(s.colour(t)).toEqual(rgb(SLACK_COLOUR));
    }
  });

  it("puts the least load at the ramp's first colour and the peak at its last", () => {
    const lo = s.colour(s.slack * 1.0000001);
    rgb(LOAD_RAMP[0]!).forEach((v, k) => expect(lo[k]).toBeCloseTo(v, 4));
    expect(s.colour(2.0)).toEqual(rgb(LOAD_RAMP[LOAD_RAMP.length - 1]!));
    expect(s.colour(50)).toEqual(s.colour(2.0)); // clamped above the peak
  });

  it("keeps slack visibly apart from the lightest load", () => {
    const a = rgb(SLACK_COLOUR);
    const b = s.colour(s.slack * 1.01);
    const d = Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    expect(d).toBeGreaterThan(0.5);
  });

  it("brightens monotonically with load", () => {
    let prev = -1;
    for (let k = 1; k <= 100; k++) {
      const l = lum(s.colour((2.0 * k) / 100));
      expect(l).toBeGreaterThanOrEqual(prev - 1e-12);
      prev = l;
    }
  });

  it("labels its ticks from 0 to the peak (rung M.3: the low end read the slack threshold)", () => {
    const t = s.ticks(5);
    expect(t.length).toBe(5);
    expect(t[0]!.value).toBe(0);
    expect(t[0]!.label).toBe("0 N");
    expect(t[2]!.value).toBe(1.0);
    expect(t[4]!.value).toBe(2.0);
    expect(t[4]!.label).toBe("2.00 N");
    // the bar: slack's colour to the threshold, then the ramp to its end
    const g = s.cssGradient();
    expect(g.startsWith(`linear-gradient(to right, ${SLACK_COLOUR} 0%, ${SLACK_COLOUR} 0.100%, ${LOAD_RAMP[0]} 0.100%`)).toBe(true);
    expect(g.endsWith(`${LOAD_RAMP[LOAD_RAMP.length - 1]} 100.000%)`)).toBe(true);
  });

  it("stays finite for a run with no load at all", () => {
    const z = new TensionScale(0);
    expect(Number.isFinite(z.max)).toBe(true);
    expect(z.isSlack(0)).toBe(true);
  });
});

describe("formatNewtons", () => {
  it("switches to mN below a newton", () => {
    expect(formatNewtons(0.0523)).toBe("52.3 mN");
    expect(formatNewtons(12.345)).toBe("12.3 N");
    expect(formatNewtons(0)).toBe("0 N");
  });
});

describe("hasLoad", () => {
  it("tells a run with a loaded cord from one where every cord is slack", () => {
    expect(hasLoad(2.54)).toBe(true);
    expect(hasLoad(1e-6)).toBe(true);
    expect(hasLoad(MIN_SCALE_N)).toBe(false);
    expect(hasLoad(0)).toBe(false);
    expect(hasLoad(NaN)).toBe(false);
  });
});
