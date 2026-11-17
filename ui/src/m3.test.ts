// Rung M.3's pure parts: the loop, the pin and its words, the table and the
// picture's sizes, the limit's label, the event row's order, the pick among
// a wrap's coils (rung M.3, 1.2.0).
import { describe, expect, it } from "vitest";
import { compareLines, pinTitle, plotCompare, signed, togglePin } from "./compare";
import { ROW_LONG_CHARS, eventValues, rowValues } from "./events";
import {
  IMAGE_MAX_PIXELS,
  column,
  csvField,
  csvNumber,
  fileStem,
  gradientStops,
  imageName,
  imageScales,
  parseCsv,
  scaleLabel,
  tableColumns,
  tableCsv,
  tableName,
  timeUnit,
} from "./export";
import { timelineKey } from "./keys";
import { ON_TUBE_SLACK_PX, chooseSegment } from "./pick";
import { endAction } from "./playback";
import { limitLabelPlace, quantityOptions, yOfValue } from "./plot";
import { readout, type JointBody } from "./readout";
import { N_PER_LBF, M_PER_IN, STANDARD_UNITS, setUnits, type Units } from "./units";
import { MIN_DELTA_E, PALETTES, deltaE } from "./theme";

const slide: JointBody = { name: "Car", kind: "slide", axis: [1, 0, 0], X0: [0, 0, 0], Q0: [1, 0, 0, 0] } as unknown as JointBody;
const hinge: JointBody = { name: "Arm", kind: "hinge", axis: [0, 0, 1], X0: [0, 0, 0], Q0: [1, 0, 0, 0] } as unknown as JointBody;

describe("the loop", () => {
  it("pauses at the last frame, or with the loop on goes back to the first", () => {
    expect(endAction(10, 20, false)).toBeNull();
    expect(endAction(10, 20, true)).toBeNull();
    expect(endAction(20, 20, false)).toBe("pause");
    expect(endAction(20, 20, true)).toBe("wrap");
    // a run of one frame has nowhere to loop to
    expect(endAction(0, 0, true)).toBe("pause");
  });
  it("is L on the keyboard, and the pin P", () => {
    expect(timelineKey("l", false)).toEqual({ kind: "loop" });
    expect(timelineKey("L", true)).toEqual({ kind: "loop" });
    expect(timelineKey("p", false)).toEqual({ kind: "pin" });
    expect(timelineKey("q", false)).toBeNull();
  });
});

describe("two times side by side", () => {
  it("pins, moves the pin, and lets it go on its own frame", () => {
    expect(togglePin(null, 5)).toBe(5);
    expect(togglePin(5, 9)).toBe(9);
    expect(togglePin(9, 9)).toBeNull();
    expect(pinTitle(null, 5)).toMatch(/^pin frame 5/);
    expect(pinTitle(5, 5)).toMatch(/^unpin frame 5/);
    expect(pinTitle(5, 9)).toContain("pin frame 9 instead");
  });
  it("signs a difference: + on a rise, the - a fall has", () => {
    expect(signed("4.0 mm", 4)).toBe("+4.0 mm");
    expect(signed("-4.0 mm", -4)).toBe("-4.0 mm");
    expect(signed("0.0 mm", 0)).toBe("0.0 mm");
  });
  it("gives the read-out both values and the difference, now minus pinned", () => {
    setUnits({ ...STANDARD_UNITS });
    const now = readout(slide, 0.412, 0.1, { drive: 2, driven: true, stops: [{ name: "end", force: 5 }] }, "");
    const then = readout(slide, 0.012, 0, { drive: 1.5, driven: true, stops: [{ name: "end", force: 0 }] }, "");
    const lines = compareLines(slide, now, then, "frame 0, t = 0 s");
    expect(lines[0]).toBe("pinned frame 0, t = 0 s:");
    expect(lines[1]).toBe("travel: 412.00 mm now, 12.000 mm pinned, difference +400.00 mm");
    expect(lines[2]).toBe("speed: 100.00 mm/s now, 0 mm/s pinned, difference +100.00 mm/s");
    expect(lines[3]).toBe("drive: 2.00 N now, 1.50 N pinned, difference +500 mN");
    expect(lines[4]).toBe("stop end: 5.00 N now, 0 N pinned, difference +5.00 N");
    // a value not known at the pinned frame: no difference
    const none = readout(slide, null, null, null, "not loaded yet");
    expect(compareLines(slide, now, none, "frame 3")[1]).toBe("travel: 412.00 mm now, - pinned, difference -");
  });
  it("reads the solver's residue as 0 there as the read-out's own lines do", () => {
    setUnits({ ...STANDARD_UNITS });
    const now = readout(slide, 0.06, 0, { drive: null, driven: false, stops: [{ name: "floor", force: -1.14e-24 }] }, "");
    const then = readout(slide, 0, 0, { drive: null, driven: false, stops: [{ name: "floor", force: 0 }] }, "");
    const lines = compareLines(slide, now, then, "frame 0", { force: 42.8, coordinate: 60 });
    expect(lines.find((l) => l.startsWith("stop floor"))).toBe("stop floor: 0 N now, 0 N pinned, difference 0 N");
    // without the scales the number is as it is
    expect(compareLines(slide, now, then, "frame 0").find((l) => l.startsWith("stop floor"))).toContain("e-21 mN now");
  });
  it("gives the plot the pinned value and the difference", () => {
    setUnits({ ...STANDARD_UNITS });
    expect(plotCompare({ kind: "tension", cable: 0 }, 13.2, 11.1, 40, [])).toBe("pinned frame 40: 11.1 N, difference +2.10 N");
    expect(plotCompare({ kind: "tension", cable: 0 }, null, 11.1, 40, [])).toBe("pinned frame 40: 11.1 N, difference -");
  });
});

describe("the table", () => {
  const u: Units = { ...STANDARD_UNITS };
  it("quotes a field as RFC 4180 does and reads it back", () => {
    expect(csvField("plain")).toBe("plain");
    expect(csvField("a, b")).toBe('"a, b"');
    expect(csvField('say "x"')).toBe('"say ""x"""');
    const text = `${["t (s)", "rope: tension, the largest along it (N)", 'q"x'].map(csvField).join(",")}\r\n1,2,3\r\n`;
    expect(parseCsv(text)).toEqual([["t (s)", "rope: tension, the largest along it (N)", 'q"x'], ["1", "2", "3"]]);
  });
  it("writes numbers in full, an unknown one as an empty cell", () => {
    expect(csvNumber(0.1 + 0.2)).toBe("0.30000000000000004");
    expect(Number(csvNumber(Math.fround(13.2092)))).toBe(Math.fround(13.2092));
    expect(csvNumber(null)).toBe("");
    expect(csvNumber(NaN)).toBe("");
  });
  it("names each column with its unit, as the settings have it", () => {
    setUnits(u);
    const opts = quantityOptions([slide, hinge], [{ name: "rope" }], { dofs: [{ body: "Car", driven: true }, { body: "Arm", driven: true }], stops: [{ name: "end", body_a: "Car", body_b: "Frame" }] } as never);
    const plot = tableColumns("plot", opts, "tension:0", [slide, hinge], u);
    expect(plot.map((c) => c.header)).toEqual(["rope: tension, the largest along it (N)"]);
    const all = tableColumns("readout", opts, null, [slide, hinge], u);
    expect(all.map((c) => c.header)).toEqual(["Car: travel (mm)", "Car: speed (mm/s)", "Arm: angle (deg)", "Arm: speed (deg/s)", "Car: drive (N)", "Arm: drive (N m)", "stop end: force (N)"]);
    // no plotted quantity: no plot table
    expect(tableColumns("plot", opts, null, [slide, hinge], u)).toEqual([]);
    // pounds: forces and torques converted, the headers say so
    const lb: Units = { ...u, force: "lbf", length: "in" };
    setUnits(lb);
    const optsLb = quantityOptions([slide, hinge], [{ name: "rope" }], { dofs: [{ body: "Car", driven: true }, { body: "Arm", driven: true }], stops: [] } as never);
    const cols = tableColumns("readout", optsLb, null, [slide, hinge], lb);
    expect(cols.map((c) => c.header)).toEqual(["Car: travel (in)", "Car: speed (in/s)", "Arm: angle (deg)", "Arm: speed (deg/s)", "Car: drive (lbf)", "Arm: drive (lbf in)"]);
    expect(cols[4]!.convert(N_PER_LBF)).toBeCloseTo(1, 15);
    expect(cols[5]!.convert(N_PER_LBF * M_PER_IN)).toBeCloseTo(1, 15);
    expect(column(optsLb[0]!, [slide, hinge], lb).convert(N_PER_LBF)).toBeCloseTo(1, 15);
    setUnits(u);
  });
  it("writes a row a frame, time in the clock's unit, unknown frames empty", () => {
    setUnits(u);
    const opts = quantityOptions([], [{ name: "rope" }], null);
    const cols = tableColumns("plot", opts, "tension:0", [], u);
    const vals = [1.5, null, 2.25];
    const text = tableCsv(cols, 3, (k) => k * 0.001, 0.002, u, (_c, k) => vals[k]!);
    expect(timeUnit(0.002, u)).toBe("ms");
    expect(timeUnit(4.4, u)).toBe("s");
    expect(text).toBe('t (ms),frame,"rope: tension, the largest along it (N)"\r\n0,0,1.5\r\n1,1,\r\n2,2,2.25\r\n');
    const back = parseCsv(text);
    expect(back.length).toBe(4);
    expect(back[2]).toEqual(["1", "1", ""]);
  });
  it("names the files from the run", () => {
    expect(fileStem("0/examples/arm/arm.isim")).toBe("arm.isim");
    expect(fileStem("a b/c:d")).toBe("c_d");
    expect(fileStem("///")).toBe("involve");
    expect(fileStem("x".repeat(200)).length).toBe(80);
    expect(imageName("arm/arm.isim", 120, 1)).toBe("arm.isim_frame120.png");
    expect(imageName("arm/arm.isim", 120, 2)).toBe("arm.isim_frame120_2x.png");
    const o = { key: "tension:0", label: "rope: tension, the largest along it, N", quantity: { kind: "tension", cable: 0 } } as const;
    expect(tableName("arm/arm.isim", "plot", o)).toBe("arm.isim_rope_tension.csv");
    expect(tableName("arm/arm.isim", "readout", null)).toBe("arm.isim_readout.csv");
  });
});

describe("the picture", () => {
  it("offers the multiples the GPU can draw and the pixel cap allows", () => {
    expect(imageScales(1400, 830, 16384)).toEqual([1, 2, 3, 4]);
    expect(imageScales(1400, 830, 4096)).toEqual([1, 2]);
    expect(imageScales(1400, 830, 16384, 1400 * 830 * 4)).toEqual([1, 2]);
    expect(imageScales(0, 830, 16384)).toEqual([]);
    // under Chromium's drawing-buffer budget of about 2^25 pixels (the
    // verifier's 8145 x 4072 for a request of 8192 x 4096)
    expect(IMAGE_MAX_PIXELS).toBeLessThan(8145 * 4072);
    expect(IMAGE_MAX_PIXELS).toBeGreaterThan(0.9 * 8145 * 4072);
    // a 2560 x 1600 window: 3x (7680 x 4800, 36.9 M) is not offered, 2x is
    expect(imageScales(2560, 1600, 16384)).toEqual([1, 2]);
    expect(scaleLabel(1, 1400, 830)).toBe("1400 x 830 px (window size)");
    expect(scaleLabel(2, 1400, 830.4)).toBe("2800 x 1661 px (2x)");
  });
  it("reads the legend's gradient back into stops", () => {
    expect(gradientStops("linear-gradient(to right, rgb(53, 208, 208) 0%, rgb(53, 208, 208) 0.1%, rgb(178, 24, 43) 0.1%, rgb(255, 255, 212) 100%)")).toEqual([
      { colour: "rgb(53, 208, 208)", at: 0 },
      { colour: "rgb(53, 208, 208)", at: 0.001 },
      { colour: "rgb(178, 24, 43)", at: 0.001 },
      { colour: "rgb(255, 255, 212)", at: 1 },
    ]);
    expect(gradientStops("linear-gradient(90deg, #000, #888, #fff)")).toEqual([
      { colour: "#000", at: 0 },
      { colour: "#888", at: 0.5 },
      { colour: "#fff", at: 1 },
    ]);
    expect(gradientStops("linear-gradient(to bottom, #000, #fff)")).toBeNull();
    expect(gradientStops("none")).toBeNull();
  });
});

describe("the limit's label", () => {
  const range: [number, number] = [0, 20];
  it("sits right above its line where the trace is clear", () => {
    const flat = new Float64Array(100).fill(2);
    expect(limitLabelPlace(flat, range, 11, 0.2, 0.15)).toMatchObject({ side: "right", above: true, crossings: 0 });
  });
  it("moves off a trace that spikes through it at the right (walk 6, the faults run)", () => {
    const v = new Float64Array(100).fill(2);
    // a spike up through the line in the last tenth
    v[95] = 19;
    const above = limitLabelPlace(v, range, 11, 0.2, 0.15);
    // the spike crosses both boxes at the right: the label goes left
    expect(above.side).toBe("left");
    expect(above.crossings).toBe(0);
    // a trace that sits above the line at the right: below it
    const w = new Float64Array(100).fill(2);
    for (let i = 70; i < 100; i++) w[i] = 12;
    expect(limitLabelPlace(w, range, 11, 0.2, 0.15)).toMatchObject({ side: "right", above: false, crossings: 0 });
    expect(yOfValue(11, range, 1)).toBeCloseTo(0.45, 12);
  });
  it("takes the place crossed least when none is clear", () => {
    const v = new Float64Array(10).map((_x, i) => (i % 2 ? 0 : 20));
    const p = limitLabelPlace(v, range, 10, 1, 0.5);
    expect(p.crossings).toBeGreaterThan(0);
    expect(p).toMatchObject({ side: "right", above: true });
  });
});

describe("the event row", () => {
  it("puts the short values first and the long ones after (the faults run's route_through_body)", () => {
    setUnits({ ...STANDARD_UNITS });
    const values = { segment: 0, depth: "inf", clearance: 0.00025 };
    expect(rowValues(values)).toEqual(["segment 0", "clearance 0.250 mm", "depth over 4 cord radii (deep inside the part)"]);
    // the title and the line keep the file's order
    expect(eventValues(values)).toBe("segment 0, depth over 4 cord radii (deep inside the part), clearance 0.250 mm");
    // values all short: the file's order
    expect(rowValues({ segment: 0, tension: 13.2092, limit: 11.1333 })).toEqual(["segment 0", "tension 13.2 N", "limit 11.1 N"]);
    expect(ROW_LONG_CHARS).toBe(24);
  });
});

describe("the pick among a wrap's coils", () => {
  it("takes the coil in front among those the pointer is on, and counts them", () => {
    // two coils under the pointer: the nearer the eye wins even though the
    // other's centre line is nearer the pointer on screen
    expect(chooseSegment([{ offPx: 0.5, radiusPx: 3, depth: 2 }, { offPx: 2, radiusPx: 3, depth: 1 }])).toEqual({ index: 1, under: 2 });
    // on none of them as drawn: the nearest on screen, as before
    expect(chooseSegment([{ offPx: 5, radiusPx: 1, depth: 2 }, { offPx: 4, radiusPx: 1, depth: 3 }])).toEqual({ index: 1, under: 0 });
    // the tube's edge pixel counts as on it
    expect(chooseSegment([{ offPx: 3 + ON_TUBE_SLACK_PX, radiusPx: 3, depth: 5 }])).toEqual({ index: 0, under: 1 });
    expect(chooseSegment([])).toEqual({ index: -1, under: 0 });
  });
});

describe("the stored swatch against every step of the load ramp (walk 6)", () => {
  it("is told apart from each, the dark ramp's top included, by CIEDE2000", () => {
    // measured at M.3: dark #ffffd4 (the top) 29.21, #fdcc8a 23.37,
    // #fc8d59 23.14, #e34a33 27.18, #b2182b 34.64; light, 23.83 the least.
    // The finding was the top's pale yellow beside the stored grey-brown in
    // the legend: 29 is well past MIN_DELTA_E, so the palette stands and
    // this holds every step to it, not only the ends and the middle
    for (const name of ["dark", "light"] as const) {
      const p = PALETTES[name];
      for (const c of p.ramp) expect(deltaE(c, p.stored), `${name} ${c}`).toBeGreaterThanOrEqual(MIN_DELTA_E);
    }
    expect(deltaE(PALETTES.dark.ramp[PALETTES.dark.ramp.length - 1]!, PALETTES.dark.stored)).toBeCloseTo(29.21, 1);
  });
});
