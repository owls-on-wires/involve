import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import type { Palette } from "./theme";
import { BOX_MIN_CONTRAST, jointMarkColours, onBodyFactors, onBodyMark, onBodySurfaces, ON_BODY_LIGHTS, LIGHTING, MARK_EMISSIVE, MARK_SLEEVE_OPACITY, MIN_DELTA_E, PALETTES, SPREAD_LEVELS, bodyColour, bodyMarks, boxColour, boxMark, boxShows, cableColour, closestPair, colourSpread, colourWords, contrast, cordMarks, deltaE, deltaE2000, FALLBACK_HUES, fallbackCandidates, fallbackMargin, fallbackMark, lineMarkColour, lineMarkHolds, lineMarkShows, lineMarkStandsOff, lit, litFactors, markHoldsEdgesLit, rgbToLab, seenOver, springColour, tensionColours, withEmissive } from "./theme";
import { hexToRgb } from "./tension";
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

// ---- the scene's colours (1.7.0) -----------------------------------------------


/** The kinds' colours as the server sends them (crates/viewer/src/app.rs's
 *  table, read, not typed). */
function kindColours(): string[] {
  const src = fs.readFileSync(path.join(__dirname, "..", "..", "crates", "viewer", "src", "app.rs"), "utf8");
  const out = [...src.matchAll(/\("(?:fixed|free|slide|hinge|driven)", "(#[0-9a-f]{6})"\)/g)].map((m) => m[1]!);
  expect(out.length, "the kinds' table in app.rs").toBeGreaterThanOrEqual(5);
  return out;
}

// 1.12.0: a coupling's brass, held to what theme.ts says it
// was searched for: apart from every colour the theme keeps apart (the
// closest pair above holds it with them) and from its marks, the ruler,
// the route and the edges, and as legible as text on its background.
describe("a coupling's colour (1.12.0)", () => {
  for (const name of ["dark", "light"] as const) {
    it(`${name}: told from the marks, the ruler, the route and the edges, and read on the background`, () => {
      const p = PALETTES[name];
      for (const c of [p.selection, p.eventMark, p.ruler, p.route, p.edges, p.spring, ...p.ramp]) expect(deltaE(p.coupling, c), `${p.coupling} against ${c}`).toBeGreaterThanOrEqual(MIN_DELTA_E);
      expect(contrast(p.coupling, p.background)).toBeGreaterThanOrEqual(name === "dark" ? 6 : 4.5);
    });
  }
});

// 1.13.0: a pin's colour, held to what theme.ts says it was
// searched for: apart from every colour the theme keeps apart (the
// coupling's among them; the closest pair above holds it with them) and
// from its marks, the ruler, the route and the edges, at the coupling's
// contrasts with the background.
describe("a pin's colour (1.13.0)", () => {
  for (const name of ["dark", "light"] as const) {
    it(`${name}: told from the marks, the ruler, the route, the edges and the coupling, and read on the background`, () => {
      const p = PALETTES[name];
      for (const c of [p.selection, p.eventMark, p.ruler, p.route, p.edges, p.spring, p.coupling, ...p.ramp]) expect(deltaE(p.pin, c), `${p.pin} against ${c}`).toBeGreaterThanOrEqual(MIN_DELTA_E);
      expect(contrast(p.pin, p.background)).toBeGreaterThanOrEqual(name === "dark" ? 6 : 4.5);
    });
  }
});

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
  it(`the spread: every channel at ${SPREAD_LEVELS} levels (at least 16: a coarser grid missed colours whose marks were lost), black, white and the greys, and each palette's colours`, () => {
    const s = colourSpread();
    expect(SPREAD_LEVELS).toBeGreaterThanOrEqual(16);
    expect(s.length).toBeGreaterThanOrEqual(SPREAD_LEVELS ** 3);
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

describe("the marks over any colour (1.7.0: the colour drawn as given, the mark adapts)", () => {
  // the 16-level grid, with the 8- and 12-level grids where lost marks
  // were first found (their blue-greys, #6d92b6 and #5d8bb9, are on them, not on the
  // 16-level one)
  const spread = [...new Set([...colourSpread(), ...colourSpread(8), ...colourSpread(12)])];
  for (const name of ["dark", "light"] as const) {
    const p = PALETTES[name];
    it(`${name}: the palette's fixed marks lose some of the spread (the red 1.7.0 began from)`, () => {
      const edgesLost = spread.filter((c) => !Object.values(MARK_EMISSIVE).every((e) => markHoldsEdgesLit(p, c, e, p.markedEdges)));
      const boxLost = spread.filter((c) => !boxShows(p, p.selection, c, MARK_EMISSIVE.selected));
      console.log(`${name}: of ${spread.length} colours the fixed marked edges lose ${edgesLost.length}, the fixed selection box ${boxLost.length}`);
      expect(edgesLost.length).toBeGreaterThan(0);
      expect(boxLost.length).toBeGreaterThan(0);
    });
    it(`${name}: the selection box and the event's box show over every colour of the spread (CIEDE2000 >= ${MIN_DELTA_E} off the body, WCAG >= ${BOX_MIN_CONTRAST} off the background; a fallback one of the candidates, opaque, holding both)`, () => {
      const lost: string[] = [];
      const taken: Record<string, number> = {};
      for (const c of spread) {
        for (const [what, mark, emissive] of [["selection", p.selection, MARK_EMISSIVE.selected], ["event", p.eventMark, "#000000"]] as const) {
          const b = boxMark(p, mark, c, emissive);
          if (b.chosen === "fallback") {
            const n = candidateName(p, mark, b.colour);
            taken[n] = (taken[n] ?? 0) + 1;
            if (!fallbackCandidates(p, mark).includes(b.colour)) lost.push(`${what} on ${c} (fallback ${b.colour} not a candidate)`);
          }
          // both conditions, whatever was chosen (boxShows asks both)
          if (!boxShows(p, b.colour, c, emissive)) lost.push(`${what} ${b.colour} (${b.chosen}) on ${c}`);
        }
      }
      console.log(`${name}: of ${spread.length} colours, the boxes' fallbacks by candidate ${JSON.stringify(taken)}`);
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
    it(`${name}: a body by its kind gets the marks measured on its colour, as a scene's colour does (the palettes' kinds hold; the fixed marks' lost boxes and edges do not recur)`, () => {
      // the kinds' colours are measured as any colour: the same drawn
      // colour gets the same marks whatever gave it
      const lost: string[] = [];
      for (const k of kindColours()) {
        const byKind = bodyMarks(p, bodyColour({ colour: k }));
        expect(byKind, `${k}: by its kind as by a scene`).toEqual(bodyMarks(p, { colour: k, source: "scene" }));
        if (!Object.values(MARK_EMISSIVE).every((e) => markHoldsEdgesLit(p, k, e, byKind.edges))) lost.push(`edges on ${k}`);
        if (!boxShows(p, byKind.selection, k, MARK_EMISSIVE.selected)) lost.push(`selection on ${k}`);
        if (!boxShows(p, byKind.event, k, "#000000")) lost.push(`event on ${k}`);
      }
      // what the palette's fixed marks would have given (an earlier version
      // kept them for a kind's colour): the light theme's box 3.3 off a
      // selected slide body
      const fixedLost = kindColours().filter((k) => !boxShows(p, p.selection, k, MARK_EMISSIVE.selected) || !Object.values(MARK_EMISSIVE).every((e) => markHoldsEdgesLit(p, k, e, p.markedEdges)));
      const slide = deltaE(p.selection, withEmissive(lit("#4f8fd8", litFactors()[1]!), MARK_EMISSIVE.selected));
      console.log(`${name}: the kinds' marks ${JSON.stringify(kindColours().map((k) => [k, bodyMarks(p, bodyColour({ colour: k }))]))}; the fixed marks would lose ${JSON.stringify(fixedLost)}; the fixed box off a selected slide body ${slide.toFixed(1)}`);
      expect(lost).toEqual([]);
    });
    it(`${name}: a line's marks (the selection's sleeve, the event's sleeve and dot) hold over every colour of the spread and every colour a tension gives a cord, as a tube and as a hairline, measured as seen (a sleeve on its ${MARK_SLEEVE_OPACITY} blend), a fallback one of the candidates, opaque, ${MIN_DELTA_E} off the line and ${BOX_MIN_CONTRAST}:1 off the background`, () => {
      const lost: string[] = [];
      const tension = tensionColours(p);
      const report: string[] = [];
      const marks = { selection: p.selection, event: p.eventMark, eventDot: p.eventMark } as const;
      for (const drawn of ["tube", "hairline"] as const) {
        const taken = { selection: {} as Record<string, number>, event: {} as Record<string, number>, eventDot: {} as Record<string, number> };
        let moved = 0;
        let opaqueWouldPass = 0;
        for (const c of [...spread, ...tension]) {
          const m = cordMarks(p, c, drawn);
          for (const k of ["selection", "event", "eventDot"] as const) {
            if (!lineMarkHolds(p, m[k], marks[k], c, drawn)) lost.push(`${k} ${m[k].colour} (${m[k].chosen}) on ${c} (${drawn})`);
            // both conditions asked of every mark as drawn: off the line as
            // seen (on its blend) and off the background (on its blend)
            if (!lineMarkShows(p, m[k].colour, c, drawn, m[k].opacity)) lost.push(`${k} ${m[k].colour} (${m[k].chosen}) on ${c} (${drawn}): not seen`);
            if (m[k].chosen === "fallback") {
              const n = candidateName(p, marks[k], m[k].colour);
              taken[k][n] = (taken[k][n] ?? 0) + 1;
              expect(m[k].opacity, "a fallback is drawn opaque").toBe(1);
            }
          }
          expect(m.selection.opacity === MARK_SLEEVE_OPACITY || m.selection.chosen === "fallback").toBe(true);
          expect(m.eventDot.opacity).toBe(1);
          // a sleeve measured opaque would pass where its blend, as seen, fails
          if (lineMarkShows(p, p.selection, c, drawn, 1) && !lineMarkShows(p, p.selection, c, drawn)) opaqueWouldPass++;
        }
        for (const c of tension) if (cordMarks(p, c, drawn).selection.chosen !== "palette" || cordMarks(p, c, drawn).event.chosen !== "palette") moved++;
        const fixedLost = [...spread, ...tension].filter((c) => !lineMarkShows(p, p.eventMark, c, drawn) || !lineMarkShows(p, p.selection, c, drawn));
        report.push(`${drawn}: the palette's fixed sleeves lose ${fixedLost.length}; the selection's blue measured opaque would pass on ${opaqueWouldPass} where its blend fails; the measured marks move off the palette's on ${moved} of the tension's; fallbacks by candidate: selection ${JSON.stringify(taken.selection)}, event ${JSON.stringify(taken.event)}, event's dot ${JSON.stringify(taken.eventDot)}`);
        expect(fixedLost.length).toBeGreaterThan(0);
      }
      console.log(`${name}: of ${spread.length} spread and ${tension.length} tension colours: ${report.join("; ")}`);
      // the palette's own event colour as a cable's, a hairline: the fixed
      // mark is ΔE 0 off it, so it vanishes; the measured one does not
      expect(lineMarkShows(p, p.eventMark, p.eventMark, "hairline")).toBe(false);
      expect(cordMarks(p, p.eventMark, "hairline").event.colour).not.toBe(p.eventMark);
      expect(lost).toEqual([]);
    });
  }
});

describe("the lost marks: a sleeve on a blue-grey tube, and a sleeve measured on its blend", () => {
  const p = PALETTES.light;
  it("the light selection blue over a blue-grey tube: no step shows, so a candidate, opaque, stands off it at every light and off the background", () => {
    for (const c of ["#6d92b6", "#5d8bb9", "#4992b6"]) {
      const m = cordMarks(p, c, "tube").selection;
      const seen = litFactors().map((f) => lit(c, f));
      console.log(`${c}: the selection's sleeve ${m.colour} (${m.chosen}, opacity ${m.opacity}); ΔE off the tube at the three lights ${seen.map((u) => deltaE(seenOver(m.colour, u, m.opacity), u).toFixed(1)).join("/")}; contrast off the background ${contrast(m.colour, p.background).toFixed(2)}`);
      expect(m.chosen).toBe("fallback");
      expect(m.opacity).toBe(1);
      expect(fallbackCandidates(p, p.selection)).toContain(m.colour);
      expect(lineMarkStandsOff(m.colour, c, "tube", 1)).toBe(true);
      expect(contrast(m.colour, p.background)).toBeGreaterThanOrEqual(BOX_MIN_CONTRAST);
      expect(lineMarkHolds(p, m, p.selection, c, "tube")).toBe(true);
    }
  });
  it("a sleeve is measured on its blend: the palette's blue over a tube nearer it seen at 0.55 than opaque", () => {
    const c = "#6d92b6";
    for (const f of litFactors()) {
      const u = lit(c, f);
      expect(deltaE(seenOver(p.selection, u, MARK_SLEEVE_OPACITY), u)).toBeLessThan(deltaE(p.selection, u));
    }
    // opaque, the blend is the mark; transparent, the line
    expect(seenOver(p.selection, lit(c, 1), 1)).toEqual(hexToRgb(p.selection));
    expect(seenOver(p.selection, hexToRgb(c), 0)).toEqual(hexToRgb(c));
  });
});

describe("the fallback's candidates (a fixed list: the first that stands off both the cord and the background)", () => {
  it("are, in order, the palette's mark, the ink, the paper, the event mark, then the hues", () => {
    for (const p of Object.values(PALETTES)) {
      expect([p.ink, p.paper].sort()).toEqual(["#000000", "#ffffff"]);
      expect(fallbackCandidates(p, p.selection)).toEqual([...new Set([p.selection, p.ink, p.paper, p.eventMark, ...FALLBACK_HUES])]);
    }
  });
  it("the first that stands off the line and the background, not the paper on its own background (which once hid the cord)", () => {
    const d = PALETTES.dark;
    const l = PALETTES.light;
    // the cases where the paper was taken: a black cable on the light theme, a white one on
    // the dark, both as tubes; the paper was drawn and hid the cord
    for (const [p, c] of [[l, "#000000"], [d, "#ffffff"]] as const) {
      for (const drawn of ["tube", "hairline"] as const) {
        const m = cordMarks(p, c, drawn);
        for (const [k, mark] of [["selection", p.selection], ["event", p.eventMark], ["eventDot", p.eventMark]] as const) {
          console.log(`${p === d ? "dark" : "light"} ${c} ${drawn} ${k}: ${m[k].colour} (${m[k].chosen}, opacity ${m[k].opacity})`);
          expect(m[k].colour, `${c} ${drawn} ${k}`).not.toBe(p.paper);
          expect(lineMarkHolds(p, m[k], mark, c, drawn)).toBe(true);
        }
      }
    }
    // the order: on a dark colour on the dark theme, the palette's blue
    // first; the ink only where the blue is too near
    expect(fallbackMark(d, d.selection, [hexToRgb("#101040")])).toBe(d.selection);
    expect(fallbackMark(d, d.selection, [hexToRgb(d.selection)])).toBe(d.ink);
    // the paper is never taken where it is the background's colour
    for (const p of [d, l]) expect(fallbackMargin(p, p.paper, [hexToRgb("#808080")])).toBeLessThan(1);
  });
});

/** A fallback's name in the printout: which candidate it is. */
function candidateName(p: (typeof PALETTES)["dark"], mark: string, colour: string): string {
  if (colour === mark) return "palette's mark";
  if (colour === p.ink) return "ink";
  if (colour === p.paper) return "paper";
  if (colour === p.eventMark) return "event mark";
  return `hue ${colour}`;
}

describe("the README's words on the marks' grid", () => {
  it("say the grid the tests measure over (SPREAD_LEVELS), not a number typed beside it", () => {
    const readme = fs.readFileSync(path.join(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
    expect(readme).toContain(`a grid of ${SPREAD_LEVELS ** 3} colours (${SPREAD_LEVELS} levels a channel)`);
  });
  it("name the fallback's hues (FALLBACK_HUES) and hold their two examples", () => {
    const readme = fs.readFileSync(path.join(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
    for (const h of FALLBACK_HUES) expect(readme).toContain(`(${h})`);
    expect(readme).toContain("on a black cable in the light theme the selection's blue, on a light blue-grey one the red");
    const l = PALETTES.light;
    expect(cordMarks(l, "#000000", "tube").selection).toEqual({ colour: l.selection, opacity: 1, chosen: "fallback" });
    expect(cordMarks(l, "#6d92b6", "tube").selection).toEqual({ colour: FALLBACK_HUES[0], opacity: 1, chosen: "fallback" });
    expect(PALETTES.dark.ink).toBe("#ffffff");
    expect(l.ink).toBe("#000000");
  });
});

// ---- a joint's mark over its own body (1.21.0; drawn in its body's own colour before) ----

/** Every body colour the server's palette gives (crates/viewer/src/app.rs's
 *  KIND_COLOURS, every row: the five protocol 1 lists, the screw and the
 *  joints of more than one coordinate), read, not typed. */
function allKindColours(): Map<string, string> {
  const src = fs.readFileSync(path.join(__dirname, "..", "..", "crates", "viewer", "src", "app.rs"), "utf8");
  const table = /pub const KIND_COLOURS: \[\(&str, &str\); (\d+)\] = \[([\s\S]*?)\];/.exec(src);
  expect(table, "KIND_COLOURS in app.rs").not.toBeNull();
  const rows = [...table![2]!.matchAll(/\(\s*("([a-z_]+)"|[A-Z_]+)\s*,\s*"(#[0-9a-f]{6})"\s*\)/g)].map((m) => [m[2] ?? m[1]!, m[3]!] as const);
  expect(rows.length, "every row of the table read").toBe(Number(table![1]));
  return new Map(rows);
}

describe("a joint's mark over its own body (1.21.0: chosen against the body's colour, every joint kind alike)", () => {
  const kinds = allKindColours();
  const spread = colourSpread();
  /** The lights the test sweeps, independent of the code's ON_BODY_LIGHTS
   *  (three samples missed a dip below the floor between them). */
  const ON_BODY_SWEEP = 201;
  const sweep = onBodyFactors(ON_BODY_SWEEP);
  /** The least CIEDE2000 between a line and its body as drawn at each
   *  light of the sweep, with `emissive` added (the hovered body). */
  const leastOff = (line: string, body: string, emissive?: string): number => Math.min(...onBodySurfaces(body, emissive, sweep).map((u) => deltaE(line, u)));
  /** Whether a mark holds the floor at every light of the sweep. */
  const holds = (p: Palette, c: string, body: string, apart: readonly string[], emissive?: string): boolean =>
    contrast(c, p.background) >= BOX_MIN_CONTRAST && leastOff(c, body, emissive) >= MIN_DELTA_E && apart.every((a) => deltaE(c, a) >= MIN_DELTA_E);
  it(`the code's ${ON_BODY_LIGHTS} lights span litFactors' darkest to brightest, and the sweep's ${ON_BODY_SWEEP} too`, () => {
    const [lo, , hi] = litFactors();
    for (const f of [onBodyFactors(), sweep]) {
      expect(f[0]).toBe(lo);
      expect(f.at(-1)).toBeCloseTo(hi!, 12);
    }
    expect(onBodyFactors()).toHaveLength(ON_BODY_LIGHTS);
  });
  for (const name of ["dark", "light"] as const) {
    const p = PALETTES[name];
    it(`${name}: the mark stands ${MIN_DELTA_E} off its body at every light and ${BOX_MIN_CONTRAST} off the background, on every kind's colour (the universal's olive among them); hovered, off the body as drawn hovered (${MARK_EMISSIVE.hovered} added) and off the line`, () => {
      for (const [kind, body] of kinds) {
        const { line, hovered } = jointMarkColours(p, body);
        console.log(`${name} ${kind} ${body}: drawn ${line.colour} (${line.chosen}) least ΔE ${leastOff(line.colour, body).toFixed(1)} (its body's colour ${leastOff(body, body).toFixed(1)}), contrast ${contrast(line.colour, p.background).toFixed(2)}; hovered ${hovered.colour} (${hovered.chosen}) ${leastOff(hovered.colour, body, MARK_EMISSIVE.hovered).toFixed(1)} off the hovered body (the line ${leastOff(line.colour, body, MARK_EMISSIVE.hovered).toFixed(1)}), ${deltaE(hovered.colour, line.colour).toFixed(1)} off the line`);
        expect(leastOff(line.colour, body), `${kind}'s mark off its body`).toBeGreaterThanOrEqual(MIN_DELTA_E);
        expect(contrast(line.colour, p.background), `${kind}'s mark off the background`).toBeGreaterThanOrEqual(BOX_MIN_CONTRAST);
        expect(leastOff(hovered.colour, body, MARK_EMISSIVE.hovered), `${kind}'s hovered mark off its hovered body`).toBeGreaterThanOrEqual(MIN_DELTA_E);
        expect(deltaE(hovered.colour, line.colour), `${kind}'s hovered mark off its line`).toBeGreaterThanOrEqual(MIN_DELTA_E);
        expect(contrast(hovered.colour, p.background), `${kind}'s hovered mark off the background`).toBeGreaterThanOrEqual(BOX_MIN_CONTRAST);
      }
    });
    it(`${name}: over every colour of the ${SPREAD_LEVELS}-level spread the mark (off the body) and its hover (off the body as drawn hovered) hold the floor at all ${ON_BODY_SWEEP} lights (a fallback one of the candidates)`, () => {
      const lost: string[] = [];
      const taken: Record<string, number> = {};
      for (const body of spread) {
        const { line, hovered } = jointMarkColours(p, body);
        for (const [what, m, apart, emissive] of [["line", line, [], undefined], ["hovered", hovered, [line.colour], MARK_EMISSIVE.hovered]] as const) {
          if (m.chosen === "fallback") taken[`${what} ${m.colour}`] = (taken[`${what} ${m.colour}`] ?? 0) + 1;
          if (!holds(p, m.colour, body, apart, emissive)) lost.push(`${what} ${m.colour} (${m.chosen}) on ${body}`);
        }
      }
      console.log(`${name}: of ${spread.length} body colours, the joint mark's fallbacks ${JSON.stringify(taken)}`);
      expect(lost).toEqual([]);
    });
  }
  it("the hover's red case: the light theme's hovered universal mark measured against the body unhovered loses its body as drawn hovered", () => {
    const olive = kinds.get("universal")!;
    const p = PALETTES.light;
    const line = onBodyMark(p, olive).colour;
    const unhoveredRule = onBodyMark(p, olive, lineMarkColour(line, p), [line]).colour;
    expect(leastOff(unhoveredRule, olive, MARK_EMISSIVE.hovered)).toBeLessThan(MIN_DELTA_E);
    expect(leastOff(jointMarkColours(p, olive).hovered.colour, olive, MARK_EMISSIVE.hovered)).toBeGreaterThanOrEqual(MIN_DELTA_E);
  });
  it("the red 1.21.0 began from: the gimbal's cross in its body's own colour, the universal's olive, loses its brightest face in the dark theme", () => {
    const olive = kinds.get("universal")!;
    expect(leastOff(olive, olive)).toBeLessThan(MIN_DELTA_E);
    // the box's measure, the body at the middle light, passes it: why the
    // mark is measured at every light
    expect(deltaE(olive, lit(olive, litFactors()[1]!))).toBeGreaterThanOrEqual(MIN_DELTA_E);
    expect(jointMarkColours(PALETTES.dark, olive).line.colour).not.toBe(olive);
  });
});
