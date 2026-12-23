// The closing walk-through's round 5 (1.1.0): the pure parts
// of its fixes.  Must-fix: a flag and an angle in an event's words, a
// marked body's edges kept seen (the other, the Bodies panel at 360 px, is
// CSS and held in walk5.spec.ts).  Of the may-stand items: the
// time's decimals from the frame step, the speed at rest, the track's
// ends, the events' line held, the "more below" cue.  The numbers are the
// ones the walk-through saw.
import { afterEach, describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import { eventHint, eventLine, eventValueWords, eventValues, flagOf } from "./events";
import { STANDARD_UNITS, fmtAngle, fmtNumber, fmtTime, frameStep, setUnits, timeDecimals } from "./units";
import { MARK_EMISSIVE, PALETTES, SPREAD_LEVELS, bodyMarks, colourSpread, deltaE, fallbackCandidates, fallbackMargin, lit, litFactors, markHoldsEdges, markedEdgesMark, withEmissive } from "./theme";
import { axisSum, f32Ulp, rate, rateFloor, readout, type JointBody } from "./readout";
import { END_SNAP_PX, frameAtX } from "./plot";
import { moreBelow } from "./layout";
import type { RGB } from "./tension";

afterEach(() => setUnits(STANDARD_UNITS));

// the shipped faults run's last two events as the server sends them
// (events.csv "node=1 wrap_deg=-0.194301 inside=False", "node=1 in_deg=0
// out_deg=90")
const UNWRAP = { kind: "route_unwrap", where: "unwrap/Post", values: { node: 1, wrap_deg: -0.194301, inside: "False" } };
const FOLD = { kind: "route_fold", where: "fold/Plate", values: { node: 1, in_deg: 0, out_deg: 90 } };

describe("an event's flag and angles in words", () => {
  it("no bare True or False: the unwrap reads what `inside` means", () => {
    expect(eventValues(UNWRAP.values)).toBe("node 1, wrap -0.194 deg, no neighbouring point inside the circle");
    expect(eventLine("140 ms", UNWRAP)).toBe("140 ms  route_unwrap  unwrap/Post: node 1, wrap -0.194 deg, no neighbouring point inside the circle");
    expect(eventLine("140 ms", UNWRAP)).not.toMatch(/False|True/);
    expect(eventValueWords("inside", "True")).toBe("a neighbouring point inside the circle");
    expect(eventValueWords("inside", false)).toBe("no neighbouring point inside the circle");
  });
  it("a flag it does not know reads yes or no, by its key", () => {
    expect(eventValueWords("stuck", "False")).toBe("stuck: no");
    expect(eventValueWords("stuck", true)).toBe("stuck: yes");
    expect(flagOf(" true ")).toBe(true);
    expect(flagOf("Falsey")).toBe(null);
    expect(flagOf(0)).toBe(null);
  });
  it("the fold's angles in one manner: not 'in 0 deg, out 90.000 deg'", () => {
    expect(eventValues(FOLD.values)).toBe("node 1, in 0 deg, out 90 deg");
    expect(fmtAngle(0)).toBe("0");
    expect(fmtAngle(90)).toBe("90");
    expect(fmtAngle(-0.194301)).toBe("-0.194");
    expect(fmtAngle(181.25)).toBe("181.25");
    expect(fmtAngle(-0.0001)).toBe("0");
    expect(fmtAngle(12.3456, 1)).toBe("12.3456");
  });
});

describe("a marked body's edges", () => {
  // the relay's Frame at frame 130, 1400 x 900, as drawn (both themes
  // light it alike): 79, 82, 87; hovered, 101, 103, 107 (the walk-through's
  // and walk5.spec's screenshots)
  const PLATE: RGB = [79 / 255, 82 / 255, 87 / 255];
  it("the emissive adds in linear light: the hovered plate as drawn", () => {
    const h = withEmissive(PLATE, MARK_EMISSIVE.hovered).map((v) => Math.round(v * 255));
    const want = [101, 103, 107];
    h.forEach((v, i) => expect(Math.abs(v - want[i]!)).toBeLessThanOrEqual(1));
  });
  it("in the old dark palette the hovered plate came to its edges' #666: lost", () => {
    // the precondition: the case the walk-through saw
    const old = { ...PALETTES.dark, markedEdges: PALETTES.dark.edges };
    const r = markHoldsEdges(old, PLATE, MARK_EMISSIVE.hovered);
    expect(r.after).toBeLessThan(3);
    expect(r.holds).toBe(false);
  });
  it("each theme's marked edges stand off a marked surface at least as far as its edges off an unmarked one", () => {
    for (const theme of ["dark", "light"] as const)
      for (const mark of ["hovered", "selected"] as const) {
        const r = markHoldsEdges(PALETTES[theme], PLATE, MARK_EMISSIVE[mark]);
        expect(r.holds, `${theme} ${mark}: ${r.before.toFixed(1)} -> ${r.after.toFixed(1)}`).toBe(true);
      }
    // and over the kinds' colours as a lit surface might show them
    for (const c of ["#3a3d42", "#2f5f9a", "#2e7d3a", "#8a3a8a", "#5f6670"])
      for (const theme of ["dark", "light"] as const) {
        const s = [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255) as unknown as RGB;
        expect(markHoldsEdges(PALETTES[theme], s, MARK_EMISSIVE.hovered).after, `${theme} ${c}`).toBeGreaterThanOrEqual(15);
      }
  });
  it("the marked edges are not a cord's colour", () => {
    for (const theme of ["dark", "light"] as const) {
      const p = PALETTES[theme];
      for (const c of [p.ramp[0]!, p.ramp[p.ramp.length - 1]!, p.slack, p.stored]) expect(deltaE(p.markedEdges, c)).toBeGreaterThan(10);
    }
  });
  // 1.7.0: a scene may colour a body anything (drawn as given, question
  // 5 ruled (a)), so the marked edges are measured over a generated spread
  // of colours, each lit across the view's range (theme.ts litFactors),
  // as well as over the palettes' colours the spread holds
  it(`over the generated spread of colours (${SPREAD_LEVELS} levels a channel) and the kinds' colours, lit every way, each theme's marked edges hold (markedEdgesMark, any source), the fallbacks counted by candidate`, () => {
    // the kinds' colours from the server's table (crates/viewer/src/app.rs), read, not typed
    const app = fs.readFileSync(path.join(__dirname, "..", "..", "crates", "viewer", "src", "app.rs"), "utf8");
    const kinds = [...app.matchAll(/\("(?:fixed|free|slide|hinge|driven)", "(#[0-9a-f]{6})"\)/g)].map((m) => m[1]!);
    expect(kinds.length).toBeGreaterThanOrEqual(5);
    const spread = [...colourSpread(), ...kinds];
    for (const theme of ["dark", "light"] as const) {
      const p = PALETTES[theme];
      const lost: string[] = [];
      let moved = 0;
      const fallbacks: Record<string, number> = {};
      for (const c of spread) {
        const edges = bodyMarks(p, { colour: c, source: kinds.includes(c) ? "kind" : "scene" }).edges;
        if (edges !== p.markedEdges) moved++;
        // a fallback is a candidate (the first of a fixed list to stand off
        // the drawn colour and the background, 1.7.0) where neither white
        // nor black held: counted by candidate, and lost if it is not one,
        // does not stand off the body lit at its middle and the background,
        // or does not hold the edges below
        const m = markedEdgesMark(p, c);
        if (m.chosen === "fallback") {
          fallbacks[m.colour] = (fallbacks[m.colour] ?? 0) + 1;
          if (!fallbackCandidates(p, p.markedEdges).includes(m.colour) || fallbackMargin(p, m.colour, [lit(c, litFactors()[1]!)]) < 1) lost.push(`${c}: fallback ${m.colour} not seen`);
        }
        for (const mark of ["hovered", "selected"] as const)
          for (const f of litFactors()) {
            const r = markHoldsEdges(p, lit(c, f), MARK_EMISSIVE[mark], 15, edges);
            if (!r.holds) lost.push(`${c} ${mark} lit ${f.toFixed(3)}: ${r.before.toFixed(1)} -> ${r.after.toFixed(1)}`);
          }
      }
      console.log(`${theme}: ${spread.length} colours, ${moved} given other marked edges than the palette's, fallbacks by candidate ${JSON.stringify(fallbacks)}`);
      expect(lost, theme).toEqual([]);
      // and the palette's own edges would have lost some: the rule is needed
      expect(moved).toBeGreaterThan(0);
    }
  });
});

describe("a time in as many decimals as the frames need", () => {
  it("the shipped capstan, frames 5 ms apart: 250 ms, not 250.000 ms", () => {
    expect(fmtTime(0.25, 0.25, STANDARD_UNITS, 0.005)).toBe("250 ms");
    expect(fmtTime(0.25, 0.25)).toBe("250.000 ms"); // no step: as before
  });
  it("the relay in ms (1.3 s, 5 ms apart): 1300 ms; in s: 0.650 s; a 0.01 s step: 0.54 s", () => {
    expect(fmtTime(1.3, 1.3, { ...STANDARD_UNITS, time: "ms" }, 0.005)).toBe("1300 ms");
    expect(fmtTime(0.65, 1.3, STANDARD_UNITS, 0.005)).toBe("0.650 s");
    expect(fmtTime(0.54, 3.09, STANDARD_UNITS, 0.01)).toBe("0.54 s");
  });
  it("a step finer than the standard keeps the standard; the digits setting on top", () => {
    expect(timeDecimals(1, 1 / 30000)).toBe(4);
    expect(timeDecimals(0.4, 1 / 30000)).toBe(3);
    expect(timeDecimals(2.7, 0.005, { ...STANDARD_UNITS, timeDigits: -1 })).toBe(2);
    expect(timeDecimals(2.7, 0.005, { ...STANDARD_UNITS, timeDigits: 2 })).toBe(5);
    expect(timeDecimals(0.2, 0.005, { ...STANDARD_UNITS, timeDigits: -1 })).toBe(0);
  });
  it("the step only where every frame lies on it", () => {
    expect(frameStep(41, null, 0, 0.2)).toBeCloseTo(0.005, 12);
    expect(frameStep(5, [0, 0.1, 0.2, 0.3, 0.4], 0, 0.4)).toBeCloseTo(0.1, 12);
    expect(frameStep(4, [0, 0.1, 0.25, 0.4], 0, 0.4)).toBe(null);
    expect(frameStep(1, null, 0, 0)).toBe(null);
  });
});

describe("a speed at rest is the files' rounding, not a motion", () => {
  const carriage: JointBody = { name: "Carriage", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0.24], quaternion: [0, 0, 0, 1], com: [0, 0, 0] };
  it("the winch's carriage at frame 155: -0.0014901 mm/s is one float32 step over its neighbours' 0.02 s", () => {
    // its centre of mass 0.4825 m up (0.24 + the travel 242.50 mm): a
    // float32 there steps by 2^-25 m
    expect(f32Ulp(0.4825)).toBe(2 ** -25);
    const z = [Math.fround(0.4825), Math.fround(0.4825), Math.fround(0.4825) - 2 ** -25];
    const t = (k: number): number => 1.54 + 0.01 * k;
    const s = rate(1, 3, (k) => z[k]! - 0.24, t)!;
    expect(s * 1000).toBeCloseTo(-0.0014901, 6);
    const floor = rateFloor(1, 3, (k) => Math.abs(z[k]!), t, axisSum(carriage));
    expect(Math.abs(s)).toBeLessThanOrEqual(floor);
    const r = readout(carriage, 0.2425, s, null, "x", false, { speedFloor: floor });
    expect(r.lines).toContain("speed: 0 mm/s");
    expect(r.speed! / 1000).toBeCloseTo(s, 15); // the number itself is the files' (in mm/s)
    // without the floor, as the walk-through read it
    expect(readout(carriage, 0.2425, s, null, "x").lines).toContain("speed: -0.0014901 mm/s");
  });
  it("a slow motion over the rounding still reads (the relay settling: -0.0119 mm/s at about 0.1 m)", () => {
    const floor = rateFloor(1, 3, () => 0.1, (k) => 0.01 * k, 1);
    expect(floor).toBeLessThan(1.19e-5 / 10);
    const r = readout(carriage, 0.05, -1.19e-5, null, "x", false, { speedFloor: floor });
    expect(r.lines).toContain("speed: -0.011900 mm/s");
  });
  it("an oblique axis sums its components; a hinge is its angle's own", () => {
    expect(axisSum({ ...carriage, axis: [1, 1, 0] })).toBeCloseTo(Math.SQRT2, 12);
    expect(axisSum({ ...carriage, kind: "hinge" })).toBe(1);
    expect(rateFloor(0, 1, () => 1, (k) => k)).toBe(0); // one frame: no rate, no floor
  });
});

describe("a number whose rounding carries keeps its figures", () => {
  it("999.996 reads 1000.0 beside 1500.0, not 1000.00", () => {
    expect(fmtNumber(999.996)).toBe("1000.0");
    expect(fmtNumber(1500)).toBe("1500.0");
    expect(fmtNumber(99.9996)).toBe("100.00");
    expect(fmtNumber(-9.99996)).toBe("-10.000");
    expect(fmtNumber(999.94)).toBe("999.94");
    expect(fmtNumber(999.9996, 1)).toBe("1000.00");
  });
});

describe("the track's ends", () => {
  it("a click 2 px from the right of the counterweight's track (541 frames, 1354 px) is its last frame", () => {
    const w = 1354;
    // the precondition: by position alone it was the one before
    expect(Math.round(((w - 2) / w) * 540)).toBe(539);
    expect(frameAtX(w - 2, 541, w)).toBe(540);
    expect(frameAtX(w - END_SNAP_PX, 541, w)).toBe(540);
    expect(frameAtX(2, 541, w)).toBe(0);
    expect(frameAtX(w / 2, 541, w)).toBe(270);
    // a short run's frames are wider than the snap: unchanged
    expect(frameAtX(w - 10, 41, w)).toBe(40);
    expect(frameAtX(w - 10, 41, w, 0)).toBe(40);
    expect(frameAtX(w - 20, 41, w)).toBe(39);
  });
});

describe("the events' line and the 'more below' cue", () => {
  it("the line's words before an event is chosen", () => {
    expect(eventHint(6)).toBe("6 events: choose one in the Events list or on the track to go to its frame");
    expect(eventHint(1)).toBe("1 event: choose one in the Events list or on the track to go to its frame");
    expect(eventHint(0)).toBe(null);
  });
  it("more below while the panel's end is not shown", () => {
    // the Settings panel at 1400 x 900 with the plot open: 684 of 656 px
    expect(moreBelow(0, 656, 684)).toBe(true);
    expect(moreBelow(28, 656, 684)).toBe(false);
    expect(moreBelow(26.5, 656, 684)).toBe(false);
    expect(moreBelow(0, 600, 600)).toBe(false);
    expect(moreBelow(NaN, 600, 700)).toBe(false);
  });
});
