import { describe, expect, it } from "vitest";
import { LOAD_RAMP, MIN_SCALE_N, SLACK_COLOUR, SLACK_FRACTION, TensionScale, cableLook, formatNewtons, hasLoad, legendMode, type RGB } from "./tension";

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

// Rung B.2 of 1.5.0: a cable drawn at one colour a frame (the owner,
// IDEAS.md: "a cable one colour and diameter along its length").
describe("cableLook", () => {
  const s = new TensionScale(2.0);
  const SPAN = 0;
  const STORED = 2;
  const WRAP = 1;

  it("colours the whole cable by its peak segment tension that frame", () => {
    // a span at 1.6 N falling over a wrap to 0.5 N: one colour, the peak's
    const l = cableLook(s, [1.6, 1.6, 0.9], [1.6, 0.9, 0.5], [SPAN, WRAP, SPAN], false);
    expect(l.kind).toBe("loaded");
    expect(l.peak).toBe(1.6);
    expect(l.colour).toEqual(s.colour(1.6));
  });

  it("is slack only when every segment is slack", () => {
    expect(cableLook(s, [0, 0], [0, NaN], [SPAN, SPAN], false).kind).toBe("slack");
    expect(cableLook(s, [0, 0], [0, NaN], [SPAN, SPAN], false).colour).toEqual(s.colour(0));
    // one loaded end makes the cable loaded, coloured by it
    const one = cableLook(s, [0, 0], [0, 0.4], [SPAN, SPAN], false);
    expect(one.kind).toBe("loaded");
    expect(one.colour).toEqual(s.colour(0.4));
  });

  it("gives the turns wound on a drum the cable's colour; the stored colour only to a cable wholly wound", () => {
    // stored turns carry no tension (NaN or 0 in the rope): the free part decides
    const part = cableLook(s, [NaN, NaN, 1.2], [NaN, NaN, 1.0], [STORED, STORED, SPAN], false);
    expect(part.kind).toBe("loaded");
    expect(part.peak).toBe(1.2);
    const slackFree = cableLook(s, [NaN, 0], [NaN, 0], [STORED, SPAN], false);
    expect(slackFree.kind).toBe("slack");
    expect(cableLook(s, [NaN, NaN], [NaN, NaN], [STORED, STORED], false).kind).toBe("stored");
  });

  it("draws a scene alone's cable as laid, and an empty one as nothing loaded", () => {
    expect(cableLook(s, [1], [1], [SPAN], true).kind).toBe("route");
    expect(cableLook(s, [], [], [], false).kind).toBe("stored");
  });

  it("never takes a NaN or an infinite tension for the peak", () => {
    const l = cableLook(s, [NaN, 0.3], [Infinity, 0.2], [SPAN, SPAN], false);
    expect(l.peak).toBe(0.3);
  });
});

// rung AN.4 (2.0.0's item 3): a scene may have no cord, and the cord
// legend of its run or of the scene alone is then empty, not an error
describe("legendMode", () => {
  it("shows nothing for a run or a scene with no cord, whatever the colouring or the peak", () => {
    for (const kind of ["trajectory", "scene"]) {
      for (const colouring of ["tension", "scene"]) {
        for (const peak of [0, 1e-12, 2.0, NaN]) {
          expect(legendMode(kind, 0, colouring, peak)).toBe("none");
        }
      }
    }
  });

  it("keeps every other legend as it was", () => {
    expect(legendMode("scene", 1, "tension", 0)).toBe("routes");
    expect(legendMode("trajectory", 2, "scene", 2.0)).toBe("scene");
    expect(legendMode("trajectory", 1, "tension", 0)).toBe("noload");
    expect(legendMode("trajectory", 1, "tension", MIN_SCALE_N / 2)).toBe("noload");
    expect(legendMode("trajectory", 1, "tension", 2.0)).toBe("scale");
  });
});
