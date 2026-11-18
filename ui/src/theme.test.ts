import { describe, expect, it } from "vitest";
import { MIN_DELTA_E, PALETTES, closestPair, contrast, deltaE, deltaE2000, rgbToLab } from "./theme";
import { LOAD_RAMP, SLACK_COLOUR, STORED_COLOUR } from "./tension";

describe("colour arithmetic", () => {
  it("CIEDE2000 matches Sharma, Wu and Dalal's test data", () => {
    // pairs 1, 7, 17 and 25 of the paper's table
    expect(deltaE2000([50, 2.6772, -79.7751], [50, 0, -82.7485])).toBeCloseTo(2.0425, 4);
    expect(deltaE2000([50, 0, 0], [50, -1, 2])).toBeCloseTo(2.3669, 4);
    expect(deltaE2000([50, 2.5, 0], [73, 25, -18])).toBeCloseTo(27.1492, 4);
    expect(deltaE2000([60.2574, -34.0099, 36.2677], [60.4626, -34.1751, 39.4387])).toBeCloseTo(1.2644, 4);
  });

  it("sRGB to Lab: white, black, a primary", () => {
    const w = rgbToLab([1, 1, 1]);
    expect(w[0]).toBeCloseTo(100, 2);
    expect(Math.abs(w[1]) + Math.abs(w[2])).toBeLessThan(0.05);
    expect(rgbToLab([0, 0, 0])[0]).toBeCloseTo(0, 6);
    const red = rgbToLab([1, 0, 0]);
    expect(red[0]).toBeCloseTo(53.24, 1);
    expect(red[1]).toBeCloseTo(80.09, 0);
  });

  it("contrast: WCAG's black on white is 21", () => {
    expect(contrast("#000000", "#ffffff")).toBeCloseTo(21, 6);
    expect(contrast("#777777", "#ffffff")).toBeCloseTo(4.48, 2);
  });
});

describe("the themes", () => {
  it("the dark theme is the viewer's as it was (its reference images hold it)", () => {
    const d = PALETTES.dark;
    expect(d.background).toBe("#000000");
    expect(d.ramp).toBe(LOAD_RAMP);
    expect(d.slack).toBe(SLACK_COLOUR);
    expect(d.stored).toBe(STORED_COLOUR);
  });

  for (const name of ["dark", "light"] as const) {
    it(`${name}: loaded, slack, stored, a spring and the background are told apart (CIEDE2000 >= ${MIN_DELTA_E})`, () => {
      const c = closestPair(PALETTES[name]);
      expect(c.dE, `${c.a} against ${c.b}`).toBeGreaterThanOrEqual(MIN_DELTA_E);
    });

    it(`${name}: the ramp's lightness runs one way, the peak the most apart from the background`, () => {
      const p = PALETTES[name];
      const L = p.ramp.map((c) => rgbToLab([parseInt(c.slice(1, 3), 16) / 255, parseInt(c.slice(3, 5), 16) / 255, parseInt(c.slice(5, 7), 16) / 255])[0]);
      const sign = name === "dark" ? 1 : -1;
      for (let k = 1; k < L.length; k++) expect(sign * (L[k]! - L[k - 1]!)).toBeGreaterThan(0);
      const toBg = p.ramp.map((c) => deltaE(c, p.background));
      expect(toBg[toBg.length - 1]!).toBeGreaterThan(toBg[0]!);
    });

    it(`${name}: the grid stays quieter than the edges, which are seen`, () => {
      const p = PALETTES[name];
      expect(contrast(p.gridLines, p.background)).toBeLessThan(contrast(p.gridCentre, p.background));
      expect(contrast(p.edges, p.background)).toBeGreaterThan(2.5);
      // the triad's axes: graphics against the background, WCAG's 3:1
      for (const c of Object.values(p.axes)) expect(contrast(c, p.background)).toBeGreaterThanOrEqual(3);
    });
  }
});
