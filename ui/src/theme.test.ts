import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import { BOX_MIN_CONTRAST, LIGHTING, MARK_EMISSIVE, MIN_DELTA_E, PALETTES, bodyColour, bodyMarks, boxColour, boxShows, cableColour, closestPair, colourSpread, colourWords, contrast, deltaE, deltaE2000, lineMarkColour, lit, litFactors, markHoldsEdgesLit, markedEdgesFor, rgbToLab, springColour } from "./theme";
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

// ---- the scene's colours (rung F.9) -----------------------------------------------


/** The kinds' colours as the server sends them (crates/viewer/src/app.rs's
 *  table, read, not typed). */
function kindColours(): string[] {
  const src = fs.readFileSync(path.join(__dirname, "..", "..", "crates", "viewer", "src", "app.rs"), "utf8");
  const out = [...src.matchAll(/\("(?:fixed|free|slide|hinge|driven)", "(#[0-9a-f]{6})"\)/g)].map((m) => m[1]!);
  expect(out.length, "the kinds' table in app.rs").toBeGreaterThanOrEqual(5);
  return out;
}

describe("a lit surface's range (litFactors, from the viewer's lights)", () => {
  it("the darkest is the ambient light alone over pi; the relay plate's measured grey is inside", () => {
    const [lo, mid, hi] = litFactors();
    expect(lo).toBeCloseTo(LIGHTING.ambient / Math.PI, 3);
    expect(mid).toBeCloseTo((lo! + hi!) / 2, 12);
    // walk5.test's plate: the fixed kind's #8a8f98 drawn at 79/255
    const lin = (v: number): number => ((v / 255 + 0.055) / 1.055) ** 2.4;
    const f = lin(79) / lin(0x8a);
    expect(f).toBeGreaterThan(lo!);
    expect(f).toBeLessThan(hi!);
    expect(lit("#000000", hi!)).toEqual([0, 0, 0]);
  });
  it("the spread: every channel at six levels, black, white and the greys, and each palette's colours", () => {
    const s = colourSpread();
    expect(s.length).toBeGreaterThanOrEqual(6 ** 3);
    for (const c of ["#000000", "#ffffff", "#333333", "#ff0000", PALETTES.dark.selection, PALETTES.light.spring]) expect(s).toContain(c);
  });
});

describe("the colour used and its source", () => {
  const p = PALETTES.dark;
  it("a body: the scene's when given (any case of hex), its kind's otherwise or for a malformed one", () => {
    expect(bodyColour({ colour: "#8a8f98", color: "#C0FFEE" })).toEqual({ colour: "#c0ffee", source: "scene" });
    expect(bodyColour({ colour: "#8a8f98" })).toEqual({ colour: "#8a8f98", source: "kind" });
    expect(bodyColour({ colour: "#8a8f98", color: null })).toEqual({ colour: "#8a8f98", source: "kind" });
    expect(bodyColour({ colour: "#8a8f98", color: "red" }).source).toBe("kind");
  });
  it("a cable: by tension in a run by default; the scene's when the View says so or a scene alone; the route's grey where it has none", () => {
    expect(cableColour("#123456", "tension", false, p)).toEqual({ colour: null, source: "tension" });
    expect(cableColour("#123456", "scene", false, p)).toEqual({ colour: "#123456", source: "scene" });
    expect(cableColour(null, "scene", false, p)).toEqual({ colour: p.route, source: "route" });
    expect(cableColour("#123456", "tension", true, p)).toEqual({ colour: "#123456", source: "scene" });
    expect(cableColour(undefined, "tension", true, PALETTES.light)).toEqual({ colour: PALETTES.light.route, source: "route" });
  });
  it("a spring: the scene's, else the theme's magenta", () => {
    expect(springColour("#00ff00", p)).toEqual({ colour: "#00ff00", source: "scene" });
    expect(springColour(null, p)).toEqual({ colour: p.spring, source: "viewer" });
    expect(springColour(null, PALETTES.light).colour).toBe(PALETTES.light.spring);
  });
  it("the words name the colour and where it came from", () => {
    expect(colourWords({ colour: "#c0ffee", source: "scene" })).toBe("colour #c0ffee from the scene");
    expect(colourWords({ colour: "#8a8f98", source: "kind" })).toBe("colour #8a8f98 by its kind");
    expect(colourWords({ colour: null, source: "tension" })).toBe("coloured by its tension");
    expect(colourWords({ colour: p.route, source: "route" })).toContain(p.route);
    expect(colourWords({ colour: p.spring, source: "viewer" })).toContain("the viewer's");
  });
});

describe("the marks over any colour (question 5 ruled (a): the colour drawn as given, the mark adapts)", () => {
  const spread = colourSpread();
  for (const name of ["dark", "light"] as const) {
    const p = PALETTES[name];
    it(`${name}: the palette's fixed marks lose some of the spread (the red F.9 began from)`, () => {
      const edgesLost = spread.filter((c) => !Object.values(MARK_EMISSIVE).every((e) => markHoldsEdgesLit(p, c, e, p.markedEdges)));
      const boxLost = spread.filter((c) => !boxShows(p, p.selection, c, MARK_EMISSIVE.selected));
      console.log(`${name}: of ${spread.length} colours the fixed marked edges lose ${edgesLost.length}, the fixed selection box ${boxLost.length}`);
      expect(edgesLost.length).toBeGreaterThan(0);
      expect(boxLost.length).toBeGreaterThan(0);
    });
    it(`${name}: the selection box and the event's box show over every colour of the spread (CIEDE2000 >= ${MIN_DELTA_E} off the body, WCAG >= ${BOX_MIN_CONTRAST} off the background)`, () => {
      const lost: string[] = [];
      for (const c of spread) {
        if (!boxShows(p, boxColour(p, p.selection, c, MARK_EMISSIVE.selected), c, MARK_EMISSIVE.selected)) lost.push(`selection on ${c}`);
        if (!boxShows(p, boxColour(p, p.eventMark, c), c, "#000000")) lost.push(`event on ${c}`);
      }
      expect(lost).toEqual([]);
    });
    it(`${name}: the box keeps its palette colour where that shows, and its hue's side of the background`, () => {
      for (const c of spread) {
        const b = boxColour(p, p.selection, c, MARK_EMISSIVE.selected);
        if (boxShows(p, p.selection, c, MARK_EMISSIVE.selected)) expect(b).toBe(p.selection);
        expect(contrast(b, p.background)).toBeGreaterThanOrEqual(BOX_MIN_CONTRAST);
      }
    });
    it(`${name}: a hovered or selected line's mark stands ${MIN_DELTA_E} off its colour for every colour of the spread`, () => {
      const lost = spread.filter((c) => deltaE(lineMarkColour(c, p), c) < MIN_DELTA_E);
      expect(lost).toEqual([]);
    });
    it(`${name}: a scene without colours keeps the palette's marks (the kinds' colours are drawn as before)`, () => {
      for (const k of kindColours()) expect(bodyColour({ colour: k }).source).toBe("kind");
      // markedEdgesFor and boxColour are asked only for a scene's colour
      // (viewer.ts): a kind's colour keeps 1.6.0's marks (walk5.test holds
      // its edges), though on the dark theme the free kind's orange would
      // be given white edges over its brightest light, and on the light
      // theme a darker box over a selected fixed or slide body
      const asked = kindColours().map((k) => [markedEdgesFor(p, k), boxColour(p, p.selection, k, MARK_EMISSIVE.selected)]);
      console.log(`${name}: the kinds' colours would get ${JSON.stringify(asked)}`);
      for (const k of kindColours()) expect(bodyMarks(p, bodyColour({ colour: k }))).toEqual({ edges: p.markedEdges, selection: p.selection, event: p.eventMark });
      // the same colour given by a scene is measured
      for (const k of kindColours()) {
        const m = bodyMarks(p, { colour: k, source: "scene" });
        expect(m.edges).toBe(markedEdgesFor(p, k));
        expect(boxShows(p, m.selection, k, MARK_EMISSIVE.selected)).toBe(true);
      }
    });
  }
});
