import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import { couplingTip, couplingsOf } from "./coupling";
import { forceTip, forcesOf } from "./forcelaw";
import { bodiesLine, brandText, cablesLine, couplingsLine, forcesLine, pinsLine, stopsLine, loadsLine, detailLabel, emptyRootText, meshFailure, meshProgress, peakTensionLine, springsLine, widthNote } from "./info";

describe("the info panel's lines (B-9)", () => {
  it("counts what is shown, not what is hidden", () => {
    expect(bodiesLine(5, 5, 7922, 0)).toBe("Bodies: 5 (7,922 faces drawn)");
    expect(bodiesLine(5, 0, 0, 0)).toBe("Bodies: 5 (0 of 5 shown, 0 faces drawn)");
    expect(bodiesLine(5, 2, 100, 1)).toBe("Bodies: 5 (2 of 5 shown, 100 faces drawn, 1 mesh loading)");
    expect(cablesLine(3, 3, 15)).toBe("Cables: 3 (15 points drawn)");
    expect(cablesLine(3, 0, 0)).toBe("Cables: 3 (0 of 3 shown)");
  });
  // rung F.5 (1.7.0): the springs counted as the cables are, the shown
  // ones only when some are hidden; no line for a run without a spring
  it("counts the springs shown, as the cables", () => {
    expect(springsLine(2, 2)).toBe("Springs: 2");
    expect(springsLine(2, 1)).toBe("Springs: 2 (1 of 2 shown)");
    expect(springsLine(2, 0)).toBe("Springs: 2 (0 of 2 shown)");
    expect(springsLine(0, 0)).toBe("");
  });
  // rung W.7 (1.13.0): the pins and slots counted as the springs, their peer
  it("counts the pins and slots shown, as the springs", () => {
    expect(pinsLine(2, 2)).toBe("Pins: 2");
    expect(pinsLine(2, 1)).toBe("Pins: 2 (1 of 2 shown)");
    expect(pinsLine(0, 0)).toBe("");
  });
  // rung U.7 (1.12.0): the couplings counted as the springs, their peer
  it("counts the couplings shown, as the springs", () => {
    expect(couplingsLine(2, 2)).toBe("Couplings: 2");
    expect(couplingsLine(2, 1)).toBe("Couplings: 2 (1 of 2 shown)");
    expect(couplingsLine(1, 0)).toBe("Couplings: 1 (0 of 1 shown)");
    expect(couplingsLine(0, 0)).toBe("");
  });

  // rung F.7: every cable and spring at its true size; the card says so
  // when the width control draws them wider
  it("says when the width control draws the cables and the springs' wire wider than they are", () => {
    expect(cablesLine(3, 3, 15, 1)).toBe("Cables: 3 (15 points drawn)");
    expect(cablesLine(3, 3, 15, 3)).toBe("Cables: 3 (15 points drawn), drawn 3× their diameter");
    expect(cablesLine(1, 1, 0, 1.5)).toBe("Cables: 1, drawn 1.5× its diameter");
    expect(cablesLine(0, 0, 0, 4)).toBe("Cables: 0");
    expect(springsLine(2, 2, 1)).toBe("Springs: 2");
    expect(springsLine(2, 1, 8)).toBe("Springs: 2 (1 of 2 shown), wire drawn 8× its diameter");
    expect(springsLine(0, 0, 8)).toBe("");
    expect(widthNote(2, 1)).toBe("");
  });
});

describe("the mesh words (U-10, U-11, B-8)", () => {
  it("names a level short enough for its menu", () => {
    expect(detailLabel(50000, true)).toBe("50,000 faces (full)");
    expect(detailLabel(5000, false)).toBe("5,000 faces");
    expect(detailLabel(null, false)).toBe("-");
    expect(detailLabel(50000, true).length).toBeLessThanOrEqual(20);
  });
  it("gives progress as n of m, and says what is drawn after a failure", () => {
    expect(meshProgress(3, 5, "5,000 faces")).toContain("3 of 5");
    const f = meshFailure(5, 5, "20,000 faces", "50,000 faces (full)", true);
    expect(f).toContain("5 meshes not loaded at 20,000 faces");
    expect(f).toContain("drawn as before (50,000 faces (full))");
    expect(f).toContain("menu is back");
    expect(meshFailure(1, 0, "5,000 faces", null, false)).toContain("drawn as markers");
  });
});

describe("the empty root (U-12)", () => {
  it("names the roots and says what to put there", () => {
    const t = emptyRootText(["/data/runs"]);
    expect(t).toContain("/data/runs");
    expect(t).toContain(".isim");
    expect(t).toContain("Refresh");
    expect(emptyRootText(["/a", "/b"])).toContain("roots: /a, /b");
  });
});

import { bodyTip, gridText } from "./info";

describe("bodyTip and gridText (F-3, F-5)", () => {
  it("names a body and its kind, and says when it has no mesh", () => {
    expect(bodyTip("LoadB", "slide", true)).toEqual({ name: "LoadB", detail: "slide" });
    expect(bodyTip("Post", "fixed", false).detail).toBe("fixed (no mesh: drawn from the scene)");
    // rung AH.9: a body drawn as its shape says so, in the words given
    expect(bodyTip("Car", "slide", false, "no mesh: drawn as its shape, a box 30.00 x 30.00 x 80.00 mm").detail).toBe("slide (no mesh: drawn as its shape, a box 30.00 x 30.00 x 80.00 mm)");
  });
  it("gives the grid's square in mm", () => {
    expect(gridText(0.048)).toBe("Grid: one square is 48.0 mm across.");
    expect(gridText(0.25)).toBe("Grid: one square is 250 mm across.");
    expect(gridText(0.00123)).toBe("Grid: one square is 1.23 mm across.");
    expect(gridText(0)).toBe("");
  });
});

// rung N.7: the title's version is the server's, never the app's own
describe("brandText", () => {
  it("names the version and the commit; says when the server did not", () => {
    expect(brandText("1.1.0", "abc123def456")).toEqual({ version: "1.1.0", title: "Involve 1.1.0, commit abc123def456" });
    expect(brandText("1.1.0", null)).toEqual({ version: "1.1.0", title: "Involve 1.1.0" });
    expect(brandText(null, null).version).toBe("");
  });
});

// Rung U.7 (1.12.0): a coupling under the pointer is named with its ratio,
// what it carries at the frame shown and its band state (coupling.ts
// couplingTip; main.ts writes it into the tooltip, the e2e coupling.spec
// reads it there).  The ladder's backlash pair, as the server answers it.
describe("a coupling's tooltip (rung U.7)", () => {
  const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "coupling_backlash", "scene.json"), "utf8"));
  const c0 = scene.couplings[0];
  const [c] = couplingsOf({ couplings: [{ ...c0, body_a_index: 2, body_b_index: 3, joint_a: "hinge", joint_b: "hinge", pitch_a: null, pitch_b: null }] });
  const fmt = { length: (m: number) => `${m * 1000} mm`, force: (n: number) => `${n} N`, torque: (n: number) => `${n} N m`, d: (v: number) => `${v} rad` };
  it("names its ratio, its torque and its band state: in the band while the multiplier is 0, at an edge while it carries", () => {
    const apart = couplingTip(c!, { force: 0, d: 0.01 }, fmt);
    expect(apart.name).toBe(c0.name);
    expect(apart.lines[0]).toBe(`coupling, ${c0.body_a} to ${c0.body_b}, ratio ${c0.ratio}, efficiency ${c0.efficiency * 100} %`);
    expect(apart.lines[1]).toBe(`torque 0 N m on ${c0.body_b}`);
    expect(apart.lines[2]).toBe(`in its backlash of ${c0.backlash} rad: the teeth apart, nothing carried`);
    const touching = couplingTip(c!, { force: -0.002, d: c0.backlash / 2 }, fmt);
    expect(touching.lines[1]).toBe(`torque -0.002 N m on ${c0.body_b}`);
    expect(touching.lines[2]).toBe(`at the upper edge of its backlash of ${c0.backlash} rad: the teeth touching`);
  });
});

// Rung AD.7 (1.20.0): a force law, the spring's peer, counted on the card
// as the springs are and named under the pointer with its kind's law, its
// ends, its state, force and length at the frame shown (forcelaw.ts
// forceTip, main.ts writing it under the pointer).  The ladder's three force
// laws, read from tests/cases; the numbers each case's frame shows.
describe("a force law counted and hovered (rung AD.7)", () => {
  it("counts the force laws shown, as the springs", () => {
    expect(forcesLine(3, 3)).toBe("Force laws: 3");
    expect(forcesLine(3, 1)).toBe("Force laws: 3 (1 of 3 shown)");
    expect(forcesLine(0, 0)).toBe("");
  });
  // rung AH.1: the stops counted as the contacts
  it("counts the stops shown, as the contacts", () => {
    expect(stopsLine(2, 2)).toBe("Stops: 2");
    expect(stopsLine(2, 1)).toBe("Stops: 2 (1 of 2 shown)");
    expect(stopsLine(0, 0)).toBe("");
    // rung AN.11: the loads counted as their peer the stops are
    expect(loadsLine(2, 2)).toBe("Loads: 2");
    expect(loadsLine(2, 1)).toBe("Loads: 2 (1 of 2 shown)");
    expect(loadsLine(0, 0)).toBe("");
  });
  const fmt = { force: (n: number) => `${n.toFixed(3)} N`, length: (m: number) => `${(m * 1000).toFixed(3)} mm` };
  const read = (c: string) => {
    const sc = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", c, "scene.json"), "utf8"));
    const f = sc.forces[0];
    const at = (n: string | undefined): number | null => (n === undefined ? null : sc.bodies.findIndex((b: { name: string }) => b.name === n));
    return forcesOf({ forces: [{ ...f, body_a_index: at(f.body_a), body_b_index: at(f.body_b) }] })[0]!;
  };
  it("names each kind with its law, its ends, its force and its length or gap", () => {
    const m = read("magnet_latch");
    const t = forceTip(m, { force: 6.12094, length: 0.00171618 }, fmt);
    expect(t.name).toBe(m.name);
    expect(t.lines).toEqual([`magnet, F0 ${fmt.force(m.F0!)} at g0 ${fmt.length(m.g0!)}`, `${m.body_a} to ${m.body_b}`, `pulling: force ${fmt.force(6.12094)}, gap ${fmt.length(0.00171618)}`]);
    const d = read("damper_terminal");
    // its terminal force m g, from the scene, lengthening as the part falls
    const g = 9.81 * 0.05;
    expect(forceTip(d, { force: g, length: 2 }, fmt).lines.at(-1)).toBe(`lengthening: force ${fmt.force(g)}, length ${fmt.length(2)}`);
    const b = read("bumper_settle");
    const w = -9.81 * 0.1;
    const L = b.rest_length! + w / b.stiffness!;
    const tb = forceTip(b, { force: w, length: L }, fmt);
    expect(tb.lines[0]).toBe(`bumper, k ${b.stiffness! / 1000} kN/m, c ${b.damping} N s/m, free length ${fmt.length(b.rest_length!)}`);
    expect(tb.lines.at(-1)).toBe(`closed: force ${fmt.force(w)}, length ${fmt.length(L)}`);
    // a scene alone: what its law does, no reading
    expect(forceTip(b, { force: null, length: null }, fmt).lines.at(-1)).toBe("a push while shorter than its free length, never a pull");
  });
});

// rung AN.4 (2.0.0's item 3): a scene may have no cord
describe("the peak tension line", () => {
  const n = (v: number): string => `${v} N`;
  it("states the run's peak, or none for a scene alone, where there is a cord", () => {
    expect(peakTensionLine("trajectory", 2, 3.5, n)).toBe("Peak tension: 3.5 N");
    expect(peakTensionLine("scene", 1, 0, n)).toBe("Peak tension: none (a scene alone)");
  });
  it("is left out for a run or a scene with no cord", () => {
    expect(peakTensionLine("trajectory", 0, 0, n)).toBe("");
    expect(peakTensionLine("scene", 0, 0, n)).toBe("");
  });
});
