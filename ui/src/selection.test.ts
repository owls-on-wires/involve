// The selection model (rung F.8, selection.ts) and what a click chooses
// (pick.ts, clickChooses with the line under the pointer).
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import { clickChooses } from "./pick";
import { quantityKey, quantityOptions } from "./plot";
import { tableColumns } from "./export";
import { STANDARD_UNITS } from "./units";
import { stopSectionHtml } from "./components";
import { loadSectionHtml } from "./loads";
import { HINT_WIDTH_OF, JOINT_SPRING_ROW, kindRows, READOUT_HINT, hintWidthEm, SELECTION_KINDS, clearWords, clickSelection, eventSelection, kindSection, plotAfterSelect, plotDefault, revealScroll, selectionQuantities, sameSelection, selectedOf, selectionKey, toggled, validSelection, type Selection } from "./selection";
import type { RunEvent } from "./api";
import type { EventMark } from "./eventmark";
import { TAP_PIXELS } from "./keys";

const body = (index: number): Selection => ({ kind: "body", index });
const cable = (index: number): Selection => ({ kind: "cable", index });
const spring = (index: number): Selection => ({ kind: "spring", index });

describe("the selection: a kind and an index", () => {
  it("names the same element only for the same kind and index", () => {
    expect(sameSelection(cable(0), cable(0))).toBe(true);
    expect(sameSelection(cable(0), body(0))).toBe(false);
    expect(sameSelection(cable(0), cable(1))).toBe(false);
    expect(sameSelection(null, null)).toBe(true);
    expect(sameSelection(null, spring(0))).toBe(false);
  });
  it("a second choice of the same element lets it go; another replaces it; null clears", () => {
    expect(toggled(null, cable(2))).toEqual(cable(2));
    expect(toggled(cable(2), cable(2))).toBeNull();
    expect(toggled(cable(2), spring(2))).toEqual(spring(2));
    expect(toggled(body(1), body(2))).toEqual(body(2));
    expect(toggled(spring(0), null)).toBeNull();
  });
  it("is kept only while the run has the element", () => {
    const counts = { body: 3, cable: 1, spring: 2, coupling: 1, pin: 2, joint_spring: 1, contact: 1, law: 1, force_law: 2, stop: 1, load: 2 };
    expect(validSelection(spring(1), counts)).toEqual(spring(1));
    expect(validSelection(spring(2), counts)).toBeNull();
    expect(validSelection(cable(-1), counts)).toBeNull();
    expect(validSelection(body(0.5), counts)).toBeNull();
    expect(validSelection({ kind: "damper" as never, index: 0 }, counts)).toBeNull();
    expect(validSelection(null, counts)).toBeNull();
    // rung U.7: a coupling as a spring
    expect(validSelection({ kind: "coupling", index: 0 }, counts)).toEqual({ kind: "coupling", index: 0 });
    expect(validSelection({ kind: "coupling", index: 1 }, counts)).toBeNull();
    // rung X.7: a joint spring as a spring
    expect(validSelection({ kind: "joint_spring", index: 0 }, counts)).toEqual({ kind: "joint_spring", index: 0 });
    expect(validSelection({ kind: "joint_spring", index: 1 }, counts)).toBeNull();
    // rung Z.7: a law as a contact
    expect(validSelection({ kind: "law", index: 0 }, counts)).toEqual({ kind: "law", index: 0 });
    expect(validSelection({ kind: "law", index: 1 }, counts)).toBeNull();
    // rung AD.7: a force law as a spring
    expect(validSelection({ kind: "force_law", index: 1 }, counts)).toEqual({ kind: "force_law", index: 1 });
    expect(validSelection({ kind: "force_law", index: 2 }, counts)).toBeNull();
  });
  it("gives each kind its section in the column, in the column's order", () => {
    expect(SELECTION_KINDS).toEqual(["body", "cable", "spring", "coupling", "pin", "joint_spring", "contact", "law", "force_law", "stop", "load"]);
    // rung X.7: a joint spring's rows are Springs', after the point springs';
    // rung Y.8: a contact's are Contacts', a section of its own; rung Z.7:
    // a law's Laws'; rung AD.7: a force law's Force laws'; rung AH.1: a
    // stop's Stops'
    expect(SELECTION_KINDS.map((k) => kindSection(k).list)).toEqual(["bodyList", "cableList", "springList", "couplingList", "pinList", "springList", "contactList", "lawList", "forceList", "stopList", "loadList"]);
    expect(SELECTION_KINDS.map((k) => kindSection(k).head)).toEqual(["secBodies", "secCables", "secSprings", "secCouplings", "secPins", "secSprings", "secContacts", "secLaws", "secForces", "secStops", "secLoads"]);
    expect(kindRows("stop")).toBe("#stopList .component-item");
    // rung AN.11 (attempt 4): a load's Loads'
    expect(kindRows("load")).toBe("#loadList .component-item");
    expect(kindRows("contact")).toBe("#contactList .component-item");
    expect(kindRows("law")).toBe("#lawList .component-item");
    expect(kindRows("force_law")).toBe("#forceList .component-item");
    // two kinds in one list, each its own rows by the joint spring's class
    expect(kindRows("spring")).toBe(`#springList .component-item:not(.${JOINT_SPRING_ROW})`);
    expect(kindRows("joint_spring")).toBe(`#springList .component-item.${JOINT_SPRING_ROW}`);
    expect(kindRows("pin")).toBe("#pinList .component-item");
    // each id one of index.html's (the Couplings section's there since
    // rung U.9): the section a selection unfolds
    // (rung AH.1: the Stops section's from components.ts stopSectionHtml,
    // which main.ts lays after the Force laws' at start)
    const html = readFileSync(path.resolve(__dirname, "..", "index.html"), "utf8") + stopSectionHtml() + loadSectionHtml();
    for (const k of SELECTION_KINDS) {
      expect(html, kindSection(k).list).toContain(`id="${kindSection(k).list}"`);
      expect(html, kindSection(k).head).toContain(`id="${kindSection(k).head}"`);
    }
  });
  it("is keyed and read by kind", () => {
    expect(selectionKey(spring(1))).toBe("spring:1");
    expect(selectionKey(null)).toBe("");
    expect(selectedOf(cable(3), "cable")).toBe(3);
    expect(selectedOf(cable(3), "body")).toBeNull();
    expect(selectedOf(null, "spring")).toBeNull();
    expect(clearWords(cable(0))).toBe("clear the selected cable");
    expect(clearWords(null)).toBe("clear the selection");
  });
});

// rung L.2 (1.8.0's item 2): until then a click on nothing changed nothing
describe("the selection after a click or a tap on the view (rung L.2)", () => {
  const click = (c: Partial<{ moved: number; ruler: boolean; double: boolean; chooses: Selection | null }>) => ({ moved: 0, ruler: false, double: false, chooses: null, ...c });
  it("the background lets go, as Escape does", () => {
    expect(clickSelection(cable(1), null, click({}))).toBeNull();
    expect(clickSelection(body(0), null, click({ moved: TAP_PIXELS }))).toBeNull();
    expect(clickSelection(null, null, click({}))).toBeNull();
  });
  it("an element chooses it, and the one chosen chosen again lets it go (toggled)", () => {
    expect(clickSelection(null, null, click({ chooses: spring(0) }))).toEqual(spring(0));
    expect(clickSelection(body(2), null, click({ chooses: cable(0) }))).toEqual(cable(0));
    expect(clickSelection(body(2), null, click({ chooses: body(2) }))).toBeNull();
  });
  it("a drag past TAP_PIXELS (an orbit, a pan, a pinch) changes nothing, on the background or on an element", () => {
    expect(clickSelection(body(2), null, click({ moved: TAP_PIXELS + 0.5 }))).toEqual(body(2));
    expect(clickSelection(body(2), null, click({ moved: 4 * TAP_PIXELS, chooses: cable(0) }))).toEqual(body(2));
    expect(clickSelection(null, null, click({ moved: TAP_PIXELS + 1, chooses: cable(0) }))).toBeNull();
  });
  it("with the ruler on, nothing changes", () => {
    expect(clickSelection(spring(1), null, click({ ruler: true }))).toEqual(spring(1));
    expect(clickSelection(spring(1), null, click({ ruler: true, chooses: body(0) }))).toEqual(spring(1));
    expect(clickSelection(null, null, click({ ruler: true, chooses: body(0) }))).toBeNull();
  });
  it("the second click of a double one gives back what was selected before the first", () => {
    // the first click on the background let the cable go; the second
    // gives it back (and fixes the pivot, main.ts)
    const first = clickSelection(cable(0), null, click({}));
    expect(first).toBeNull();
    expect(clickSelection(first, cable(0), click({ double: true }))).toEqual(cable(0));
    // the first chose a body; the second takes it back
    expect(clickSelection(body(1), null, click({ double: true, chooses: body(1) }))).toBeNull();
  });
});

describe("a click chooses a kind (pick.ts)", () => {
  const turn = (drum: number | null) => ({ depth: 1, radius: 0.1, ends: [] as number[], drum, offPx: 0, radiusPx: 2 });
  it("a body under the pointer: the body", () => {
    expect(clickChooses("body", null, { body: 2 }, null)).toEqual(body(2));
    expect(clickChooses("body", turn(null), { body: 2 }, { kind: "cable", index: 0 })).toEqual(body(2));
  });
  it("a turn wound on a drum: still the drum, not the cord", () => {
    expect(clickChooses("cord", turn(4), null, { kind: "cable", index: 0 })).toEqual(body(4));
  });
  it("a cord or a spring the pointer is on: that line", () => {
    expect(clickChooses("cord", turn(null), null, { kind: "cable", index: 1 })).toEqual(cable(1));
    expect(clickChooses("cord", null, null, { kind: "spring", index: 0 })).toEqual(spring(0));
  });
  it("nothing under the pointer: nothing", () => {
    expect(clickChooses(null, null, null, null)).toBeNull();
    expect(clickChooses("cord", turn(null), null, null)).toBeNull();
  });
  it("without the line, the 1.6.0 answer: a body's index or null", () => {
    expect(clickChooses("cord", turn(4), null)).toBe(4);
    expect(clickChooses("cord", turn(null), null)).toBeNull();
  });
});

describe("the plot's default follows the selection", () => {
  const all = (): boolean => true;
  it("a cord plots its tension, a spring its force, a body nothing", () => {
    expect(plotDefault(cable(1))).toEqual({ kind: "tension", cable: 1 });
    expect(plotDefault(spring(1))).toEqual({ kind: "spring_force", spring: 1 });
    expect(plotDefault(body(1))).toBeNull();
    expect(plotDefault(null)).toBeNull();
  });
  it("a coupling (rung U.7) plots its force or torque by its index in the turns' series, and reads out its three", () => {
    const coupling = (index: number): Selection => ({ kind: "coupling", index });
    const at = (k: number): { index: number; linear: boolean } | null => [{ index: 1, linear: false }, { index: 0, linear: true }][k] ?? null;
    expect(plotDefault(coupling(0), undefined, at)).toEqual({ kind: "coupling_force", coupling: 1, linear: false });
    expect(plotDefault(coupling(1), undefined, at)).toEqual({ kind: "coupling_force", coupling: 0, linear: true });
    expect(plotDefault(coupling(2), undefined, at)).toBeNull();
    expect(plotDefault(coupling(0))).toBeNull(); // the series not come
    expect(selectionQuantities(coupling(0), undefined, undefined, undefined, at)).toEqual(["coupling_force:1", "coupling_d:1", "coupling_loss:1"]);
    expect(selectionQuantities(coupling(2), undefined, undefined, undefined, at)).toEqual([]);
    expect(plotAfterSelect(coupling(1), null, false, all, undefined, at)).toEqual({ plot: { kind: "coupling_force", coupling: 0, linear: true }, auto: true });
    expect(clearWords(coupling(0))).toBe("clear the selected coupling");
  });
  it("a pin (rung W.7) plots its reaction's first component by its index in the turns' series, and reads out every component; a slot its one", () => {
    const pin = (index: number): Selection => ({ kind: "pin", index });
    const at = (k: number) => ([{ index: 1, kind: "pin" as const, components: 2 }, { index: 0, kind: "slot" as const, components: 1 }][k] ?? null);
    expect(plotDefault(pin(0), undefined, undefined, at)).toEqual({ kind: "pin_reaction", pin: 1, component: 0 });
    expect(plotDefault(pin(1), undefined, undefined, at)).toEqual({ kind: "slot_reaction", pin: 0 });
    expect(plotDefault(pin(2), undefined, undefined, at)).toBeNull();
    expect(plotDefault(pin(0))).toBeNull(); // the series not come
    expect(selectionQuantities(pin(0), undefined, undefined, undefined, undefined, at)).toEqual(["pin_reaction:1:0", "pin_reaction:1:1"]);
    expect(selectionQuantities(pin(1), undefined, undefined, undefined, undefined, at)).toEqual(["slot_reaction:0"]);
    expect(plotAfterSelect(pin(0), null, false, all, undefined, undefined, at)).toEqual({ plot: { kind: "pin_reaction", pin: 1, component: 0 }, auto: true });
    expect(clearWords(pin(0))).toBe("clear the selected pin");
  });
  it("a joint spring (rung X.7) plots its moment by its index in the turns' series, and reads out its moment and q", () => {
    const js = (index: number): Selection => ({ kind: "joint_spring", index });
    const at = (k: number) => ([{ index: 1, linear: false }, { index: 0, linear: true }][k] ?? null);
    expect(plotDefault(js(0), undefined, undefined, undefined, at)).toEqual({ kind: "joint_spring_moment", spring: 1, linear: false });
    expect(plotDefault(js(1), undefined, undefined, undefined, at)).toEqual({ kind: "joint_spring_moment", spring: 0, linear: true });
    expect(plotDefault(js(2), undefined, undefined, undefined, at)).toBeNull();
    expect(plotDefault(js(0))).toBeNull(); // the series not come
    expect(selectionQuantities(js(0), undefined, undefined, undefined, undefined, undefined, at)).toEqual(["joint_spring_moment:1", "joint_spring_q:1"]);
    expect(plotAfterSelect(js(1), null, false, all, undefined, undefined, undefined, at)).toEqual({ plot: { kind: "joint_spring_moment", spring: 0, linear: true }, auto: true });
    expect(clearWords(js(0))).toBe("clear the selected joint spring");
  });
  it("a spring's force by its index in the turns' series, none where the series does not name it", () => {
    expect(plotDefault(spring(0), (k) => [1, 0][k] ?? null)).toEqual({ kind: "spring_force", spring: 1 });
    expect(plotDefault(spring(2), (k) => [1, 0][k] ?? null)).toBeNull();
  });
  it("the plot showing nothing takes the selection's default, marked as the selection's", () => {
    expect(plotAfterSelect(cable(0), null, false, all)).toEqual({ plot: { kind: "tension", cable: 0 }, auto: true });
    expect(plotAfterSelect(spring(1), null, false, all)).toEqual({ plot: { kind: "spring_force", spring: 1 }, auto: true });
  });
  it("a quantity the selection put there follows the next selection, and goes with it", () => {
    const was = { kind: "tension", cable: 0 } as const;
    expect(plotAfterSelect(spring(0), was, true, all)).toEqual({ plot: { kind: "spring_force", spring: 0 }, auto: true });
    expect(plotAfterSelect(null, was, true, all)).toEqual({ plot: null, auto: false });
    expect(plotAfterSelect(body(2), was, true, all)).toEqual({ plot: null, auto: false });
  });
  it("a quantity the user chose is never replaced", () => {
    const mine = { kind: "coordinate", body: 2 } as const;
    expect(plotAfterSelect(cable(0), mine, false, all)).toEqual({ plot: mine, auto: false });
    expect(plotAfterSelect(null, mine, false, all)).toEqual({ plot: mine, auto: false });
  });
  it("a default the menu does not offer (a scene alone, the springs' series not come) plots nothing", () => {
    const offered = (k: string): boolean => k === quantityKey({ kind: "tension", cable: 0 });
    expect(plotAfterSelect(spring(0), null, false, offered)).toEqual({ plot: null, auto: false });
    expect(plotAfterSelect(cable(0), null, false, () => false)).toEqual({ plot: null, auto: false });
  });
  it("a body's selection leaves a plot showing nothing as it was (1.6.0's behaviour)", () => {
    expect(plotAfterSelect(body(0), null, false, all)).toEqual({ plot: null, auto: false });
  });
});

describe("the reveal scrolls the column the least distance", () => {
  const box = { top: 100, bottom: 400 };
  it("a row in sight: no scroll", () => {
    expect(revealScroll({ top: 120, bottom: 142 }, box, 50)).toBe(50);
    expect(revealScroll({ top: 100, bottom: 400 }, box, 0)).toBe(0);
  });
  it("a row below: its bottom brought to the box's bottom", () => {
    expect(revealScroll({ top: 500, bottom: 522 }, box, 10)).toBe(10 + 122);
  });
  it("a row above: its top brought to the box's top, never past 0", () => {
    expect(revealScroll({ top: 60, bottom: 82 }, box, 100)).toBe(60);
    expect(revealScroll({ top: -500, bottom: -478 }, box, 100)).toBe(0);
  });
  it("a row taller than the box: its top", () => {
    expect(revealScroll({ top: 450, bottom: 900 }, box, 0)).toBe(350);
  });
  it("the \"more below\" cue over the box's bottom: a row under it is brought above it", () => {
    // a 22 px row 10 px above the box's bottom, the cue 30 px, more below
    expect(revealScroll({ top: 368, bottom: 390 }, box, 0, { max: 500, cue: 30 })).toBe(20);
    // the same row with the box scrolled to its end: no cue, in sight
    expect(revealScroll({ top: 368, bottom: 390 }, box, 500, { max: 500, cue: 30 })).toBe(500);
  });
  it("what is left below the row no more than the cue: scrolled to the end, where the cue is gone", () => {
    // rung F.8's case: 185 px of 210 shown, the last row's bottom 4 px
    // short of the content's end, the cue 30 px
    expect(revealScroll({ top: 381, bottom: 403 }, box, 0, { max: 25, cue: 30 })).toBe(25);
  });
  it("never past the box's end, nor above its start", () => {
    expect(revealScroll({ top: 900, bottom: 922 }, box, 0, { max: 300, cue: 30 })).toBe(300);
    expect(revealScroll({ top: 60, bottom: 82 }, box, 100, { max: 50, cue: 30 })).toBe(50);
  });
});

describe("an event's Frame selects the cord or the spring it names", () => {
  const ev = (where: string, values: Record<string, number | string> = {}): RunEvent => ({ t: 0, kind: "x", cable: null, body: null, where, values });
  const mark = (cableIx: number | null, bodyIx: number | null = null): EventMark => ({ body: bodyIx, cable: cableIx, segment: null, node: null, point: null });
  it("a spring_travel event: the spring its value names (its where names the body)", () => {
    expect(eventSelection(ev("Weight", { spring: "hang", length: 0.4 }), mark(null, 2), ["hang", "side"])).toEqual(spring(0));
  });
  // attempt 2's verifier: a name is unique only within its kind
  // (validate.rs duplicate, per list), and no monitor writes a spring's
  // name into `where` (route.rs: spring_travel's where is its body, the
  // spring in its values), so a part of `where` that equals a spring's
  // name is a body's or a cable's, never the spring's
  it("a body or a cord sharing a spring's name in the where: never the spring", () => {
    expect(eventSelection(ev("B"), mark(null, 1), ["B"])).toBeNull();
    expect(eventSelection(ev("tie/Plate", { segment: 0 }), mark(0, 1), ["tie"])).toEqual(cable(0));
    expect(eventSelection(ev("side/Frame"), mark(null, 1), ["hang", "side"])).toBeNull();
  });
  it("a loop_singular event (rung W.7): the first pin or slot its pins value names, by that value alone", () => {
    const p = (index: number): Selection => ({ kind: "pin", index });
    const loop = (pins: string, where = "Coupler"): RunEvent => ({ t: 0, kind: "loop_singular", cable: null, body: null, where, values: { pins, sigma: 0.003, bound: 0.003 } });
    expect(eventSelection(loop("coupler_rocker"), null, [], [], ["coupler_rocker"])).toEqual(p(0));
    expect(eventSelection(loop("gone|slot"), null, [], [], ["coupler_rocker", "slot"])).toEqual(p(1));
    // another kind's `pins` value is not a loop's; a body named as a pin is not the pin
    expect(eventSelection({ ...loop("coupler_rocker"), kind: "x" }, null, [], [], ["coupler_rocker"])).toBeNull();
    expect(eventSelection(ev("coupler_rocker"), null, [], [], ["coupler_rocker"])).toBeNull();
  });
  it("a spring_travel on a joint spring (rung X.7): the joint spring its value names, by that value alone", () => {
    const travel = ev("Lid", { spring: "torsion", q: -0.31, deflection: -0.31, max_deflection: 0.3 });
    expect(eventSelection({ ...travel, kind: "spring_travel" }, null, [], [], [], ["torsion"])).toEqual({ kind: "joint_spring", index: 0 });
    // a point spring of the name is the point spring's (one tendons.springs
    // list: a name is not both)
    expect(eventSelection({ ...travel, kind: "spring_travel" }, null, ["torsion"], [], [], [])).toEqual(spring(0));
    // its body named in the where is not the spring
    expect(eventSelection(ev("torsion"), mark(null, 1), [], [], [], ["torsion"])).toBeNull();
  });
  it("a coupling_band event (rung U.7): the coupling its value names, by that value alone", () => {
    const c = (index: number): Selection => ({ kind: "coupling", index });
    expect(eventSelection(ev("Driven", { coupling: "mesh", edge: "upper", d: 0.025 }), null, [], ["first", "mesh"])).toEqual(c(1));
    // a body named as a coupling in the where is not the coupling
    expect(eventSelection(ev("mesh"), mark(null, 1), [], ["mesh"])).toBeNull();
    expect(eventSelection(ev("Driven", { coupling: "gone" }), null, [], ["mesh"])).toBeNull();
  });
  it("a cord's event: the cord its mark is on", () => {
    expect(eventSelection(ev("lift/Wall", { segment: 0 }), mark(0, 3), [])).toEqual(cable(0));
  });
  // rung J.7 (1.9.0): a twisted segment is carried by its cord, so its
  // twist_slack (where "cord/body", as the server sends the ladder's
  // stroke's: e2e/selection.spec.ts) selects the cord, never its body
  it("a twist_slack event: the cord carrying the twisted segment", () => {
    const e = { ...ev("sleeve/Ring", { segment: 0, length: 0.298985, rest: 0.300107, slack: 0.00112167 }), kind: "twist_slack" };
    expect(eventSelection(e, { ...mark(0, 0), segment: 0, twist: 0 }, [])).toEqual(cable(0));
  });
  it("an event naming a body alone: nothing", () => {
    expect(eventSelection(ev("B"), mark(null, 1), ["hang"])).toBeNull();
    expect(eventSelection(null, null, [])).toBeNull();
  });
  it("a joint_past_stop (rung AH.1): the stop its `stop` value names, by that value alone", () => {
    const past: RunEvent = { t: 0, kind: "joint_past_stop", cable: null, body: "B", where: "B", values: { stop: "A.land|B.collar", gap: -0.001 } };
    expect(eventSelection(past, mark(null, 1), [], [], [], [], [], [], [], ["A.land|B.collar"])).toEqual({ kind: "stop", index: 0 });
    // a stop the run does not list: nothing, as before (its body boxed)
    expect(eventSelection(past, mark(null, 1), [], [], [], [], [], [], [], ["A.x|B.y"])).toBeNull();
    // a name shared with a spring never chooses the spring: the stop wins on its own kind
    expect(eventSelection({ ...past, kind: "x" }, mark(null, 1), [], [], [], [], [], [], [], ["A.land|B.collar"])).toBeNull();
  });
});

describe("the CSV export's read-out table carries the selected cable or spring (export.ts)", () => {
  const bodies = [{ name: "Car", kind: "slide", axis: [0, 0, 1] as [number, number, number], position: [0, 0, 0] as [number, number, number], quaternion: [0, 0, 0, 1] as [number, number, number, number], com: [0, 0, 0] as [number, number, number] }];
  const opts = () => quantityOptions(bodies, [{ name: "lift" }], null, { names: ["hang"] });
  it("a cord: its tension after the bodies' columns", () => {
    const cols = tableColumns("readout", opts(), null, bodies, STANDARD_UNITS, selectionQuantities(cable(0)));
    expect(cols.map((c) => c.header)).toEqual(["Car: travel (mm)", "Car: speed (mm/s)", "lift: tension, the largest along it (N)"]);
  });
  it("a spring: its force and length, by its index in the series", () => {
    const keys = selectionQuantities(spring(0), (k) => (k === 0 ? 0 : null));
    expect(keys).toEqual(["spring_force:0", "spring_length:0"]);
    const cols = tableColumns("readout", opts(), null, bodies, STANDARD_UNITS, keys);
    expect(cols.map((c) => c.header).slice(2)).toEqual(["hang: spring force (N)", "hang: spring length (mm)"]);
  });
  it("a cord carrying a twisted segment: its tension, then the twist and the twisted length (rung J.7)", () => {
    const twisted = quantityOptions(bodies, [{ name: "lift" }], null, { names: ["hang"] }, [{ name: "lift:0", cable: "lift" }]);
    const keys = selectionQuantities(cable(0), undefined, (j) => (j === 0 ? [0] : []));
    expect(keys).toEqual(["tension:0", "twist_angle:0", "twist_length:0"]);
    expect(tableColumns("readout", twisted, null, bodies, STANDARD_UNITS, keys).map((c) => c.header)).toEqual([
      "Car: travel (mm)",
      "Car: speed (mm/s)",
      "lift: tension, the largest along it (N)",
      "lift: twist (turns)",
      "lift: twisted length (mm)",
    ]);
    // the twist's columns are a line's: not a body's, so not in the
    // read-out table unless its cord is selected
    expect(tableColumns("readout", twisted, null, bodies, STANDARD_UNITS).map((c) => c.header)).toEqual(["Car: travel (mm)", "Car: speed (mm/s)"]);
    // a cord with no twist: its tension alone
    expect(selectionQuantities(cable(1), undefined, (j) => (j === 0 ? [0] : []))).toEqual(["tension:1"]);
  });
  it("a body, or nothing: the bodies' columns alone, as 1.6.0's", () => {
    expect(selectionQuantities(body(0))).toEqual([]);
    expect(selectionQuantities(null)).toEqual([]);
    expect(tableColumns("readout", opts(), null, bodies, STANDARD_UNITS).map((c) => c.header)).toEqual(["Car: travel (mm)", "Car: speed (mm/s)"]);
  });
  it("the plotted quantity's table is the plotted quantity alone", () => {
    expect(tableColumns("plot", opts(), "tension:0", bodies, STANDARD_UNITS, selectionQuantities(spring(0))).map((c) => c.header)).toEqual(["lift: tension, the largest along it (N)"]);
  });
});

// Rung AD.7 (1.20.0): a force law selected as a spring is, from its glyph,
// its row or its event's Frame: its force plotted by default, its force and
// length carried by the read-out table, a magnet_release or bumper_strike
// selecting the force law its `force_law` value names (its `where` is
// body_a, a body the event does not select).
describe("a force law selected (rung AD.7)", () => {
  const fl = (index: number): Selection => ({ kind: "force_law", index });
  // the series names the column's second force law first
  const at = (k: number): number | null => (k === 1 ? 0 : k === 0 ? 1 : null);
  it("plots its force by default and carries its force and length in the read-out table", () => {
    expect(plotDefault(fl(1), undefined, undefined, undefined, undefined, undefined, undefined, at)).toEqual({ kind: "force_law_force", force: 0 });
    expect(plotDefault(fl(2), undefined, undefined, undefined, undefined, undefined, undefined, at)).toBeNull();
    // the series not come
    expect(plotDefault(fl(0))).toBeNull();
    expect(selectionQuantities(fl(0), undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, at)).toEqual(["force_law_force:1", "force_law_length:1"]);
    expect(selectionQuantities(fl(0))).toEqual([]);
    const offered = new Set(["force_law_force:0"]);
    expect(plotAfterSelect(fl(1), null, false, (k) => offered.has(k), undefined, undefined, undefined, undefined, undefined, undefined, at)).toEqual({ plot: { kind: "force_law_force", force: 0 }, auto: true });
  });
  it("is chosen by its events' force_law value, never by their body", () => {
    const ev = (kind: string, name: string): RunEvent => ({ t: 2.03, kind, cable: null, body: "Door", where: "Door", values: { force_law: name, pull: 6.12 } });
    const names = ["catch", "pad"];
    expect(eventSelection(ev("magnet_release", "catch"), null, [], [], [], [], [], [], names)).toEqual(fl(0));
    expect(eventSelection(ev("bumper_strike", "pad"), null, [], [], [], [], [], [], names)).toEqual(fl(1));
    // a name the run does not list selects nothing of the kind
    expect(eventSelection(ev("bumper_strike", "other"), null, [], [], [], [], [], [], names)).toBeNull();
  });
});

// Rung AH.1 (1.23.0): a stop selected as a contact is, from its blocks or
// its row: its force (the joints series' `stop_force`, the plot's `stop`
// quantity) plotted by default and carried by the read-out table.
describe("a stop selected (rung AH.1)", () => {
  const st = (index: number): Selection => ({ kind: "stop", index });
  // the joints series names the column's second stop first
  const at = (k: number): number | null => (k === 1 ? 0 : k === 0 ? 1 : null);
  it("plots its force by default and carries it in the read-out table", () => {
    expect(plotDefault(st(1), undefined, undefined, undefined, undefined, undefined, undefined, undefined, at)).toEqual({ kind: "stop", stop: 0 });
    expect(plotDefault(st(2), undefined, undefined, undefined, undefined, undefined, undefined, undefined, at)).toBeNull();
    expect(plotDefault(st(0))).toBeNull();
    expect(selectionQuantities(st(0), undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, at)).toEqual(["stop:1"]);
    expect(selectionQuantities(st(0))).toEqual([]);
    const offered = new Set(["stop:0"]);
    expect(plotAfterSelect(st(1), null, false, (k) => offered.has(k), undefined, undefined, undefined, undefined, undefined, undefined, undefined, at)).toEqual({ plot: { kind: "stop", stop: 0 }, auto: true });
  });
});

// Rung AN.11, attempt 4: a load selected as its peer the stop is, from its
// arrow or its row: its force from the scene's table (the plot's `load`
// quantity) plotted by default and carried by the read-out table.
describe("a load selected (rung AN.11)", () => {
  const ld = (index: number): Selection => ({ kind: "load", index });
  const force = [[0, 0, 0, -1], [1, 0, 0, -2]] as const;
  const q = (k: number) => (k === 1 ? { kind: "load" as const, load: 1, force } : null);
  it("plots its force by default and carries it in the read-out table", () => {
    expect(plotDefault(ld(1), undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, q)).toEqual({ kind: "load", load: 1, force });
    expect(plotDefault(ld(0), undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, q)).toBeNull();
    expect(plotDefault(ld(1))).toBeNull();
    expect(selectionQuantities(ld(1), undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, q)).toEqual(["load:1"]);
    expect(selectionQuantities(ld(1))).toEqual([]);
    const offered = new Set(["load:1"]);
    expect(plotAfterSelect(ld(1), null, false, (k) => offered.has(k), undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, q)).toEqual({ plot: { kind: "load", load: 1, force }, auto: true });
  });
});

describe("the read-out's hint", () => {
  it("names the contact, runner, screw and joint spring too, nine kinds a click reads (rung AH.6)", () => {
    // rung U.8: the coupling (U.7's verifier's note 1), the spring's peer;
    // rung W.7: the pin, its peer too; rung AH.6: the contact, the runner,
    // the screw and the joint spring (goal-v1.23.0's item 3).  Until AH.6
    // it was held no longer than index.html's 1.6.0 hint, the card's
    // height framing the home view; since AH.6 the card keeps its height
    // by the hint staying on one line in the wide layout (style.css), which
    // view.spec.ts holds on the page
    for (const w of ["body", "cable", "spring", "coupling", "pin", "contact", "runner", "screw", "joint spring"]) expect(READOUT_HINT).toContain(w);
    const html = readFileSync(fileURLToPath(new URL("../index.html", import.meta.url)), "utf8");
    const old = /<div id="readoutHint"[^>]*>([^<]*)<\/div>/.exec(html)?.[1] ?? "";
    expect(old.length, "index.html's hint found").toBeGreaterThan(0);
  });
  it("wraps within the width 1.22.0's took: that hint kept as the measure, as em", () => {
    // 1.22.0's hint, the five kinds (git show 34c172d1:ui/src/selection.ts)
    for (const w of ["body", "cable", "spring", "coupling", "pin"]) expect(HINT_WIDTH_OF).toContain(w);
    expect(HINT_WIDTH_OF.length).toBeLessThan(READOUT_HINT.length);
    expect(hintWidthEm(291, 11)).toBe(`${291 / 11}em`);
    expect(hintWidthEm(0, 11)).toBeNull();
    expect(hintWidthEm(291, NaN)).toBeNull();
  });
});
