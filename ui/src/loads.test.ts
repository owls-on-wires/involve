// loads.ts (rung AN.11, 2.0.0's item 4): each load an arrow at its point,
// along its force, its length its force's share of the run's largest load
// times the scale; and the modelled drum of the same fixture, whose node
// says `draw: true`, planned with its barrel at the scene's `length`.
//
// The answer is the server's own (src/fixtures/loads.json, written by
// crates/viewer/tests/loads.rs over ui/e2e/fixtures/loads.json): a weight
// on a drum, load 1 on the weight from (0, 0, -1) N at t = 0 to (0, 0, -2) N
// at t = 1 s, held after, at (-8, 0, 4) mm on the weight's top beside its cord; load 2 on the drum's rim, (0.9, 0, 1.2) N, 1.5 N,
// at all times.  The fixture's scene runs 1.5 s (ui/e2e/fixtures/loads.json's
// scenario.duration), so a scene alone reads its loads over [0, 1.5]: F_max
// is 2 N (load 1's last row, inside the span).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import answer from "./fixtures/loads.json";
import { LOAD_ARROW_SHARE, LOAD_HEAD_LINES, LOAD_HEAD_SHARE, arrowLength, arrowLines, forceAt, forceSize, loadArrow, loadPeak, loadReadout, loadScale, loadSpan, loadTip, loadWords, loadsOf, peakLoad, type LoadSpan } from "./loads";
import { quantityOptions, series, valueAt } from "./plot";
import { planGlyphs, type GlyphBody } from "./glyphs";
import { decodeDraw, symbolDrawn } from "./symbols";
import type { CableNodes } from "./api";
import type { V3 } from "./spring";

const loads = loadsOf(answer);
// the fixture's span, a scene alone's [0, scenario.duration]
const SPAN: LoadSpan = loadSpan({ kind: "scene", time: { frames: 0, t0: 0, t1: 0, scenario_duration: 1.5 } });
const near = (a: number, b: number, eps = 1e-12): void => expect(Math.abs(a - b), `${a} vs ${b}`).toBeLessThan(eps);
const fmt = { force: (n: number) => `${n.toFixed(2)} N`, length: (m: number) => `${(m * 1000).toFixed(2)} mm` };

describe("the loads as the server answers them", () => {
  it("decodes the two loads, their points and tables as the scene gives them", () => {
    expect(loads.map((l) => [l.name, l.body, l.body_index, l.at_com, l.color, l.draw])).toEqual([
      ["load 1", "Weight", 1, false, null, null],
      ["load 2", "Drum", 0, false, "#2a9d8f", null],
    ]);
    expect(loads[0]!.point).toEqual([-0.008, 0, 0.004]);
    expect(loads[1]!.force).toEqual([[0, 0.9, 0, 1.2]]);
    // an entry the app cannot read is left out, never drawn half
    expect(loadsOf({ loads: [{ ...answer.loads[0], point: [0, 0] }, { ...answer.loads[1], force: [[0, 1, 2]] }, null] })).toEqual([]);
    expect(loadsOf(null)).toEqual([]);
  });

  it("reads each table as the solver does: linear between rows, held at its ends", () => {
    expect(forceAt(loads[0]!, -1)).toEqual([0, 0, -1]);
    expect(forceAt(loads[0]!, 0)).toEqual([0, 0, -1]);
    near(forceAt(loads[0]!, 0.25)[2], -1.25);
    near(forceAt(loads[0]!, 0.5)[2], -1.5);
    expect(forceAt(loads[0]!, 1)).toEqual([0, 0, -2]);
    expect(forceAt(loads[0]!, 7)).toEqual([0, 0, -2]);
    expect(forceAt(loads[1]!, 3)).toEqual([0.9, 0, 1.2]);
    near(forceSize(forceAt(loads[1]!, 0)), 1.5);
  });

  it("gives each arrow F / F_max times the scale, F_max the largest |F| over the run", () => {
    const peak = peakLoad(loads, SPAN);
    expect(peak).toBe(2);
    // the scale for a scene 0.4 m across: LOAD_ARROW_SHARE of it
    const size = 0.4;
    const scale = loadScale(size);
    near(scale, LOAD_ARROW_SHARE * 0.4);
    // by hand, with LOAD_ARROW_SHARE = 0.15: the scale 0.06 m
    expect(LOAD_ARROW_SHARE).toBe(0.15);
    near(scale, 0.06);
    const rows: [string, number, number][] = [];
    for (const [k, t, f] of [
      [0, 0, 1],
      [0, 0.5, 1.5],
      [0, 1, 2],
      [0, 3, 2],
      [1, 0, 1.5],
      [1, 1, 1.5],
    ] as const) {
      const l = loads[k]!;
      const F = forceSize(forceAt(l, t));
      near(F, f);
      const len = arrowLength(F, peak, scale);
      near(len, (f / 2) * 0.06);
      rows.push([`${l.name} at ${t} s`, F, len]);
    }
    for (const [what, F, len] of rows) console.log(`${what}: |F| ${F.toFixed(3)} N, arrow ${(len * 1000).toFixed(3)} mm = ${F.toFixed(3)} / 2 x 60 mm`);
    // a run with no load of any size draws none
    expect(arrowLength(1, 0, scale)).toBe(0);
    expect(peakLoad([], SPAN)).toBe(0);
  });

  it("ends the arrow at its point, its tail back along the force, its head a wire cone", () => {
    const peak = peakLoad(loads, SPAN);
    const scale = 0.06;
    // load 2 on the drum, its body turned a quarter about y and moved
    const q = Math.SQRT1_2;
    const pose = { X: [1, 2, 3] as V3, Q: [0, q, 0, q] as [number, number, number, number], com: [0, 0, 0] as V3 };
    const a = loadArrow(loads[1]!, 0, peak, scale, pose)!;
    // (0, 0, 0.016) turned a quarter about +y is (0.016, 0, 0)
    near(a.tip[0], 1.016);
    near(a.tip[1], 2);
    near(a.tip[2], 3);
    near(a.length, 0.75 * 0.06);
    // the force is the world's, not turned with the body: the tail is back along (0.6, 0, 0.8)
    near(a.tail[0], a.tip[0] - 0.6 * a.length);
    near(a.tail[2], a.tip[2] - 0.8 * a.length);
    expect(a.lines.length).toBe(1 + LOAD_HEAD_LINES + 1);
    expect(a.lines[0]).toEqual([a.tail, a.tip]);
    for (const l of a.lines.slice(1, 1 + LOAD_HEAD_LINES)) expect(l[0]).toEqual(a.tip);
    // the head LOAD_HEAD_SHARE of the scale back from the tip, along the shaft
    const h = LOAD_HEAD_SHARE * scale;
    const ring = a.lines.at(-1)!;
    expect(ring.length).toBe(LOAD_HEAD_LINES + 1);
    const along = (p: V3): number => (a.tip[0] - p[0]) * 0.6 + (a.tip[2] - p[2]) * 0.8;
    for (const p of ring) near(along(p), h);
    // a small arrow's head is never more than half of it
    const small = arrowLines([0, 0, 0], [0, 0, -0.1], 2, scale)!;
    near(small.length, 0.003);
    // a downward force: the head back up the shaft, 1.5 mm above the tip
    for (const p of small.lines.at(-1)!) near(p[2], 0.0015);
    // no pose (the body hidden), no arrow; no force, no arrow
    expect(loadArrow(loads[1]!, 0, peak, scale, null)).toBeNull();
    expect(arrowLines([0, 0, 0], [0, 0, 0], 2, scale)).toBeNull();
  });

  it("says where, how big and how drawn", () => {
    const peak = peakLoad(loads, SPAN);
    const w = loadWords(loads[0]!, peak, fmt, SPAN);
    expect(w.detail).toBe("Weight");
    expect(w.title).toBe("load 1: a force on Weight at (-8.00 mm, 0.00 mm, 4.00 mm) in Weight's frame, from a table of 2 rows, at most 2.00 N over the run (the run's largest load 2.00 N); drawn as an arrow along the force, its head on the point");
    // a span unknown says what F_max is the largest over (no silent fallback)
    expect(loadWords(loads[0]!, peak, fmt, null).title).toContain("at most 2.00 N over the table (the table's largest load 2.00 N)");
    const t = loadTip(loads[1]!, 0, peak, fmt);
    expect(t).toEqual({
      name: "load 2",
      lines: ["on Drum at (0.00 mm, 0.00 mm, 16.00 mm) in Drum's frame", "force 1.50 N: (0.90 N, 0.00 N, 1.20 N) world", "arrow 0.75 of the largest load's (2.00 N), its length the force's share"],
    });
    expect(loadTip({ ...loads[0]!, at_com: true }, 0, peak, fmt).lines[0]).toBe("on Weight at Weight's centre of mass");
  });
});

// Attempt 3's verifier, defect 1: F_max is the largest load the run
// applies, over its span, not the largest row of a table that runs past it
// (docs/examples/20-belt's table reaches 3.0 N where its 1.2 s run reaches
// 2.1 N).
describe("the run's largest load, over the run's span", () => {
  // 1 N at 0 s, 2 N at 1 s, 6 N at 3 s: a run of 2 s reaches 4 N at its
  // end (halfway from 2 to 6), never the 6 N row past it
  const past = { force: [[0, 0, 0, -1], [1, 0, 0, -2], [3, 0, 0, -6]] as [number, number, number, number][] };
  const steady = { force: [[0, 1.5, 0, 2]] as [number, number, number, number][] };
  it("reads |F| at the span's ends and its rows inside, never a row past its end", () => {
    near(loadPeak(past, [0, 2]), 4);
    near(peakLoad([past, steady], [0, 2]), 4);
    // a span inside the first two rows: its end, 1.5 N, and its start's 1 N
    near(loadPeak(past, [0, 0.5]), 1.5);
    // a run starting late: its start, between the rows
    near(loadPeak(past, [2, 2.5]), 5);
    // a row exactly at the end is read; the steady load's 2.5 N wins a short run
    near(loadPeak(past, [0, 1]), 2);
    near(peakLoad([past, steady], [0, 1]), 2.5);
    // the span unknown: every row (the words say "the table")
    near(loadPeak(past, null), 6);
    // the arrows drawn against it: the 2 s run's 4 N load reaches the scale
    const scale = 0.06;
    near(arrowLength(forceSize(forceAt(past, 2)), peakLoad([past], [0, 2]), scale), scale);
    console.log(`a table to 6 N at 3 s, a run of 2 s: F_max ${loadPeak(past, [0, 2])} N (every row: ${loadPeak(past, null)} N)`);
  });

  it("holds for the repository's scenes whose tables run past their duration", () => {
    const repo = path.resolve(__dirname, "..", "..");
    // attempt 3's verifier's probe: [scene, the largest over the run, the largest row]
    for (const [file, run, rows] of [
      ["docs/examples/20-belt/scene.json", 2.1, 3],
      ["tests/cases/contact_detent/scene.json", 5, 10],
      ["tests/cases/magnet_latch/scene.json", 10, 16],
    ] as const) {
      const scene = JSON.parse(fs.readFileSync(path.join(repo, file), "utf8")) as { scenario: { duration: number }; loads: { force: [number, number, number, number][] }[] };
      const span = loadSpan({ kind: "scene", time: { frames: 0, t0: 0, t1: 0, scenario_duration: scene.scenario.duration } });
      near(peakLoad(scene.loads, span), run, 1e-9);
      near(peakLoad(scene.loads, null), rows, 1e-9);
      console.log(`${file}: ${scene.scenario.duration} s, F_max ${peakLoad(scene.loads, span)} N over the run (every row ${peakLoad(scene.loads, null)} N)`);
    }
  });

  it("takes a run's span from its frames and a scene alone's from its duration", () => {
    // a run whose `--duration` moved its end off the scene's: the frames'
    expect(loadSpan({ kind: "trajectory", time: { frames: 61, t0: 0, t1: 1.2, scenario_duration: 2.5 } })).toEqual([0, 1.2]);
    expect(loadSpan({ kind: "scene", time: { frames: 0, t0: 0, t1: 0, scenario_duration: 2.5 } })).toEqual([0, 2.5]);
    expect(loadSpan({ kind: "scene", time: { frames: 0, t0: 0, t1: 0, scenario_duration: null } })).toBeNull();
  });
});

describe("a load selected (attempt 4, the stop's peer)", () => {
  it("reads out its force at the frame's time from the table, where and how big", () => {
    const peak = peakLoad(loads, SPAN);
    const r = loadReadout(loads[0]!, 0.5, peak, SPAN, fmt);
    expect(r.title).toBe("load 1 (load)");
    expect(r.lines).toEqual([
      "force: 1.50 N, (0.00 N, 0.00 N, -1.50 N) world, from the scene's table",
      "on Weight at (-8.00 mm, 0.00 mm, 4.00 mm) in Weight's frame",
      "arrow 0.75 of the largest load's (2.00 N), its length the force's share; at most 2.00 N over the run",
    ]);
    expect(r.values.map((v) => [v.label, v.value])).toEqual([["force", 1.5]]);
  });

  it("is plotted from its table at each frame's time and offered in the menu", () => {
    const opts = quantityOptions([], [], null, null, null, null, null, null, null, null, null, null, null, null, loads);
    expect(opts.map((o) => [o.key, o.label])).toEqual([
      ["load:0", "load 1 on Weight: force, N"],
      ["load:1", "load 2 on Drum: force, N"],
    ]);
    const q = opts[0]!.quantity;
    // frames at 0, 0.5, 1 and 1.5 s: no frame need be loaded to read it
    const time = (k: number): number => k * 0.5;
    const v = series(q, 4, () => undefined, time, []);
    expect([...v]).toEqual([1, 1.5, 2, 2]);
    expect(valueAt(q, 4, 4, () => undefined, time, [])).toBeNull();
  });
});

describe("a modelled drum whose node says draw: true", () => {
  const bodies: GlyphBody[] = [
    { kind: "driven", hasMesh: true, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
    { kind: "slide", hasMesh: false, position: [0.01, 0.002, -0.12], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  ];
  const cables = answer.cables as unknown as CableNodes[];
  const node = (answer.cables[0]!.nodes[0] as { draw?: unknown }).draw;

  it("is drawn on its meshed body, its barrel the scene's length, as the scene says", () => {
    expect(decodeDraw(node)).toBe(true);
    const plan = planGlyphs(bodies, cables, (ci, k, part) => symbolDrawn([{ row: "barrel", body: 0 }], decodeDraw((answer.cables[ci]!.nodes[k] as { draw?: unknown }).draw), "scene", () => part)[0]!);
    const drum = plan.glyphs.find((g) => g.role === "drum")!;
    expect(drum.body).toBe(0);
    // the scene's 30 mm, at its radius less half the cord, centred on the winding at the lay
    expect(drum.barrel).toBe(0.03);
    expect(drum.length).toBe(0.03);
    near(drum.radius, 0.01 - 0.001 / 2);
    // wound 12.566371 rad (two turns) at pitch 2 mm from z 0: the span 0 to 4 mm along +y,
    // the barrel centred on its middle
    near(drum.centre[1], 0.002, 1e-6);
    console.log(`the drum's barrel on its mesh: length ${drum.length} m, radius ${drum.radius} m, centre y ${drum.centre[1].toFixed(6)} m`);
    // without the scene's word its default on a mesh holds: not drawn
    const plain = planGlyphs(bodies, cables, (_ci, _k, part) => symbolDrawn([{ row: "barrel", body: 0 }], null, "scene", () => part)[0]!);
    expect(plain.glyphs.some((g) => g.role === "drum")).toBe(false);
  });

  // attempt 3's verifier, note 4: a wrap's sheave on a meshed body takes
  // the same branch, at the node's `width`
  it("draws a wrap's sheave on its meshed body at the scene's width", () => {
    const pulley = { ...answer.cables[0]!.nodes[0]!, type: "wrap", radius: 0.012, width: 0.008, draw: true, turns: 0 } as unknown as CableNodes["nodes"][number];
    const wrapped = [{ ...cables[0]!, nodes: [pulley, cables[0]!.nodes[1]!] }] as CableNodes[];
    const draws = (on: boolean | null) => planGlyphs(bodies, wrapped, (_ci, _k, part) => symbolDrawn([{ row: "sheave", body: 0 }], on, "scene", () => part)[0]!);
    const sheave = draws(true).glyphs.find((g) => g.role === "wrap")!;
    expect(sheave.body).toBe(0);
    expect(sheave.width).toBe(0.008);
    expect(sheave.length).toBe(0.008);
    near(sheave.radius, 0.012 - 0.001 / 2);
    // without the scene's word its default on a mesh holds: not drawn
    expect(draws(null).glyphs.some((g) => g.role === "wrap")).toBe(false);
  });
});

// The page says the rule's numbers (ground rule 9): ui/README.md's "What the
// scene controls", copied into docs/viewer.md, from this module's constants.
describe("the page's numbers are the module's", () => {
  it("states the arrow's scale and head from their constants", () => {
    const repo = path.resolve(__dirname, "..", "..");
    for (const page of [path.join(repo, "ui", "README.md"), path.join(repo, "docs", "viewer.md")]) {
      const text = fs.readFileSync(page, "utf8").replace(/\s+/g, " ");
      expect(text, page).toContain(`is drawn ${Math.round(LOAD_ARROW_SHARE * 100)} % of the scene's size`);
      expect(text, page).toContain(`a wire cone ${Math.round(LOAD_HEAD_SHARE * 100)} % of that length deep (never more than half the arrow)`);
    }
  });
});

describe("the request", () => {
  it("asks the loads alone, with their colours and draws", async () => {
    const { loadsUrl } = await import("./api");
    expect(loadsUrl("0/a b.json", true)).toBe("/api/nodes?run=0%2Fa%20b.json&loads=1&display=1&draw=1");
    expect(loadsUrl("x")).toBe("/api/nodes?run=x&loads=1");
  });
});
