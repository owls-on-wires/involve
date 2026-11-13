// The closing walk-through's round 3 (GOAL.md, rung N.7): the pure parts
// of its fixes - the plot made again in new units (item 1), the detail
// menu's levels (item 2), the file tree's scroll that leaves the Tab
// order alone (item 3), and the error page's hint for a 400 (item 4).
// The numbers in the tests are the ones the walk-through saw.
import { afterEach, describe, expect, it } from "vitest";
import { STANDARD_UNITS, setUnits, units } from "./units";
import { fmtValue, menuKey, plotExtent, quantityOptions, series, seriesKey, type PlotFrame, type Quantity } from "./plot";
import type { JointBody } from "./readout";
import { detailLabel, detailSettingLabel, errorHint, levelFaces, offeredLevels, shownLevel } from "./info";
import { nearestScroll } from "./tree";

afterEach(() => setUnits(STANDARD_UNITS));

const bodies: JointBody[] = [
  { name: "Frame", kind: "fixed", axis: null, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: null },
  { name: "Car", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
];

describe("the plot in the units now in force (item 1)", () => {
  // the counterweight's car: 60 mm up to 80 mm down
  const zs = [0, 0.06, -0.08];
  const frame = (k: number): PlotFrame | undefined => ({ X: [0, 0, 0, 0, 0, zs[k]!], angle: [0, 0], cables: [] });
  const travel: Quantity = { kind: "coordinate", body: 1 };
  const label = (): string => {
    const v = series(travel, 3, frame, (k) => k, bodies);
    return `max ${fmtValue(travel, plotExtent(v)![1], bodies)}`;
  };
  it("keys the values by the units, so a change of unit makes them again", () => {
    const mm = seriesKey(1, travel, 3, units());
    expect(label()).toBe("max 60.000 mm");
    setUnits({ ...STANDARD_UNITS, length: "in" });
    expect(seriesKey(1, travel, 3, units())).not.toBe(mm);
    // made again: the walk-through's 2.3622 in, not "60.000 in"
    expect(label()).toBe("max 2.3622 in");
    // each unit and each digits setting is in the key
    const keys = new Set(
      [
        STANDARD_UNITS,
        { ...STANDARD_UNITS, length: "m" as const },
        { ...STANDARD_UNITS, lengthDigits: 2 },
        { ...STANDARD_UNITS, force: "lbf" as const },
        { ...STANDARD_UNITS, forceDigits: 2 },
        { ...STANDARD_UNITS, time: "s" as const },
        { ...STANDARD_UNITS, timeDigits: 2 },
      ].map((u) => seriesKey(1, travel, 3, u)),
    );
    expect(keys.size).toBe(7);
    // and the run, the quantity, the frames loaded as before
    expect(seriesKey(2, travel, 3, STANDARD_UNITS)).not.toBe(seriesKey(1, travel, 3, STANDARD_UNITS));
    expect(seriesKey(1, { kind: "speed", body: 1 }, 3, STANDARD_UNITS)).not.toBe(seriesKey(1, travel, 3, STANDARD_UNITS));
    expect(seriesKey(1, travel, 2, STANDARD_UNITS)).not.toBe(seriesKey(1, travel, 3, STANDARD_UNITS));
  });
  it("makes the menu again when its words change with the units", () => {
    const meta = { dofs: [{ body: "Car", driven: true }], stops: [{ name: "Frame.buffer|Car.floor" }] } as never;
    const before = quantityOptions(bodies, [{ name: "rope" }], meta);
    expect(before.map((o) => o.label)).toContain("Car: travel, mm");
    expect(before.map((o) => o.label)).toContain("rope: tension, the largest along it, N");
    setUnits({ ...STANDARD_UNITS, length: "in", force: "lbf" });
    const after = quantityOptions(bodies, [{ name: "rope" }], meta);
    // the same choices (the plot stays on its quantity), other words
    expect(after.map((o) => o.key)).toEqual(before.map((o) => o.key));
    expect(after.map((o) => o.label)).toContain("Car: travel, in");
    expect(after.map((o) => o.label)).toContain("rope: tension, the largest along it, lbf");
    expect(after.map((o) => o.label)).toContain("stop Frame.buffer|Car.floor: force, lbf");
    expect(menuKey(after)).not.toBe(menuKey(before));
    expect(menuKey(quantityOptions(bodies, [{ name: "rope" }], meta))).toBe(menuKey(after));
    expect(menuKey([])).toBe("none");
  });
});

describe("the detail menu offers only levels that differ (item 2)", () => {
  // the meshes' faces as the server lists them, its display level 50,000
  const relay = [4372, 12, 12, 276, 1092];
  const tackle = [5104, 1548, 1416, 3052, 1416];
  const big = [120000, 30000];
  const F = [1, 0.4, 0.1];
  it("drops a level that draws what a finer one does", () => {
    const r = levelFaces(relay, 50000, F);
    expect(r).toEqual([5764, 5764, 5764]);
    expect(offeredLevels(r)).toEqual([0]);
    const t = levelFaces(tackle, 50000, F);
    expect(t).toEqual([12536, 12536, 12432]);
    // rung M.3 (walk 6): 12,432 is 0.8 % under full, near-alike, not offered
    // (it was [0, 2] until then)
    expect(offeredLevels(t)).toEqual([0]);
    expect(offeredLevels([10000, 9001, 9000])).toEqual([0, 2]);
    expect(offeredLevels([10000, 9000, 8200])).toEqual([0, 1]);
    const b = levelFaces(big, 50000, F);
    expect(b).toEqual([80000, 40000, 10000]);
    expect(offeredLevels(b)).toEqual([0, 1, 2]);
    // the menu's words: no two alike
    for (const faces of [r, t, b]) {
      const words = offeredLevels(faces).map((i) => detailLabel(faces[i]!, i === 0));
      expect(new Set(words.map((w) => w.replace(" (full)", ""))).size).toBe(words.length);
    }
  });
  it("shows a level asked for as the offered one that draws the same", () => {
    const r = levelFaces(relay, 50000, F);
    expect([0, 1, 2].map((l) => shownLevel(r, l))).toEqual([0, 0, 0]);
    const t = levelFaces(tackle, 50000, F);
    // near-alike (rung M.3): drawn and shown as full ([0, 0, 2] until then)
    expect([0, 1, 2].map((l) => shownLevel(t, l))).toEqual([0, 0, 0]);
    expect([0, 1, 2].map((l) => shownLevel([10000, 9001, 9000], l))).toEqual([0, 0, 2]);
    const b = levelFaces(big, 50000, F);
    expect([0, 1, 2].map((l) => shownLevel(b, l))).toEqual([0, 1, 2]);
    // out of range or a run with no decimated mesh: the full level
    expect(shownLevel(t, 7)).toBe(0);
    expect(shownLevel(b, 7)).toBe(2);
    expect(shownLevel(t, -1)).toBe(0);
    const none = levelFaces([], null, F);
    expect(none).toEqual([null, null, null]);
    expect(offeredLevels(none)).toEqual([0]);
    expect(shownLevel(none, 2)).toBe(0);
  });
  it("names the settings' levels in plain words", () => {
    expect(F.map(detailSettingLabel)).toEqual(["Full (the server's level)", "At most 40 % of full", "At most 10 % of full"]);
  });
});

describe("the tree scrolls to the open run by the least movement (item 3)", () => {
  // a box from 100 to 400 on the page, scrolled 50; rows 22 px
  it("leaves an item in view where it is", () => {
    expect(nearestScroll(50, 100, 300, 150, 22)).toBe(50);
    expect(nearestScroll(50, 100, 300, 100, 22)).toBe(50);
    expect(nearestScroll(50, 100, 300, 378, 22)).toBe(50);
  });
  it("brings the nearer edge in", () => {
    // above: its top to the box's
    expect(nearestScroll(50, 100, 300, 80, 22)).toBe(30);
    // below: its bottom to the box's
    expect(nearestScroll(50, 100, 300, 500, 22)).toBe(172);
    // taller than the box: its top
    expect(nearestScroll(50, 100, 300, 500, 400)).toBe(450);
  });
});

describe("the error page's hint for a 400 (item 4)", () => {
  it("says a malformed id is one, not a request past the limits", () => {
    const h = errorHint(400, "400 bad run id 'nope/x.isim'");
    expect(h).not.toMatch(/limits/);
    expect(h).toMatch(/no run the server can look up/);
  });
  it("says a request past a bound is one, and what else is malformed", () => {
    expect(errorHint(400, "400 a run id of 3000 bytes: at most 2048")).toMatch(/larger than its limits/);
    expect(errorHint(400, "400 17 query parameters: at most 16")).toMatch(/larger than its limits/);
    expect(errorHint(414, "414 a URL of 9000 bytes")).toMatch(/larger than its limits/);
    expect(errorHint(400, "400 something else")).toMatch(/malformed/);
  });
  it("keeps the other statuses' words", () => {
    expect(errorHint(404)).toMatch(/^There is no such run/);
    expect(errorHint(422)).toMatch(/^The server read the file and refused it/);
    expect(errorHint(503)).toMatch(/busy/);
    expect(errorHint(null)).toBe("The server could not be reached.");
    expect(errorHint(500)).toBe("The server failed to answer; its log says why.");
  });
});
