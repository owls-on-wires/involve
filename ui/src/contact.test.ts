// contact.ts (rung Y.8, 1.15.0): the contacts read from the server's
// answers, each one's mark (its size and its colour's share from its
// normal force), its patches' outlines, its words, and the surfaces it
// shares with its peers: the stop's comparison (compare.ts, readout.ts),
// the event's mark and selection (eventmark.ts, selection.ts), the view's
// memory.  The contact is the ladder's latch's (tests/cases/
// contact_latch/scene.json, read from there; the answer's shape
// PROTOCOL.md's `contacts`, each guide as the reader holds it).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import {
  CONTACT_MARK_LEAST,
  CONTACT_MARK_SCENE_FRACTION,
  CONTACT_MIN_PX,
  bodyContacts,
  contactOfEvent,
  contactReadout,
  contactTip,
  contactWords,
  contactsOf,
  decodeContacts,
  forceShare,
  frictionSize,
  guideOf,
  guideOutline,
  isClosed,
  markColour,
  markRadius,
  muWords,
  normalPeaks,
  pairWords,
  REF_FALLBACK_X,
  type ContactGuide,
} from "./contact";
import { eventValues } from "./events";
import { N_PER_LBF, STANDARD_UNITS, fmtLength, setUnits } from "./units";
import { compareLines, elementCompareLines } from "./compare";
import { eventMark, markWords } from "./eventmark";
import { contactsLine } from "./info";
import { readout, type JointBody } from "./readout";
import { formatNewtons } from "./tension";
import { eventSelection } from "./selection";
import { readMemory, writeMemory } from "./viewmemory";
import type { V3 } from "./spring";
import { colourWords, contactColour } from "./theme";

const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "contact_latch", "scene.json"), "utf8"));
const names: string[] = scene.bodies.map((b: { name: string }) => b.name);
const sc = scene.contacts[0];
const guide = (body: string, name: string): Record<string, unknown> => scene.bodies[names.indexOf(body)].guides.find((g: { name: string }) => g.name === name);
/** A face guide of the scene as the server answers it: a rectangle, its
 *  directions unit (the scene's are), its kind the scene's. */
const asRect = (g: Record<string, unknown>): Record<string, unknown> => ({ name: g.name, kind: g.kind, shape: "rectangle", point: g.point, normal: g.normal, u: g.u, u0: g.u0, u1: g.u1, v0: g.v0, v1: g.v1 });
/** The latch's contact as `/api/nodes?contacts=1` answers it. */
const answer = {
  cables: [],
  exact: true,
  contacts: [
    {
      name: sc.name,
      body_a: sc.body_a,
      body_a_index: names.indexOf(sc.body_a),
      guide_a: asRect(guide(sc.body_a, sc.guide_a)),
      body_b: sc.body_b,
      body_b_index: names.indexOf(sc.body_b),
      guide_b: asRect(guide(sc.body_b, sc.guide_b)),
      mu: sc.mu,
      mu_given: true,
    },
  ],
};
const fmt = { force: (n: number): string => `${Number(n.toPrecision(4))} N`, length: (m: number): string => `${Number((m * 1000).toPrecision(4))} mm` };
const dot = (a: readonly number[], b: readonly number[]): number => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
const sub = (a: readonly number[], b: readonly number[]): V3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];

describe("the answer's contacts (contactsOf)", () => {
  it("reads each one's bodies, guides and friction coefficient as given", () => {
    const [c] = contactsOf(answer);
    expect(c!.name).toBe("nose_on_tooth");
    // rung AN.6: the migration to version 19 dropped the latch's stay (its
    // cord "tie" from Frame to Anchor) and the Anchor only it named, so the
    // bar and the hook are bodies 2 and 1, not 3 and 2
    expect([c!.body_a, c!.body_a_index, c!.body_b, c!.body_b_index]).toEqual(["Bar", 2, "Hook", 1]);
    expect(c!.guide_a).toEqual({ name: "nose", kind: "face", shape: "rectangle", point: [0.002, 0, 0], normal: [1, 0, 0], u: [0, 0, 1], u0: -0.002, u1: 0.002, v0: -0.005, v1: 0.005 });
    expect(c!.guide_b!.name).toBe("tooth");
    expect([c!.mu, c!.mu_given]).toEqual([0.2, true]);
  });
  it("drops an entry not of its kind, never draws one half, and reads a scene with none as none", () => {
    expect(contactsOf({ contacts: [{ name: 3 }, null, { name: "x", body_a: "A" }] })).toEqual([]);
    expect(contactsOf({ contacts: [] })).toEqual([]);
    expect(contactsOf({ cables: [] })).toEqual([]);
    // a guide without a point is not outlined, its contact still read
    const [c] = contactsOf({ contacts: [{ ...answer.contacts[0], guide_b: { name: "t", kind: "face", shape: "rectangle" } }] });
    expect(c!.guide_b).toBeNull();
    expect(c!.guide_a).not.toBeNull();
    // a mu that is not a number is not known
    expect(contactsOf({ contacts: [{ ...answer.contacts[0], mu: null }] })[0]!.mu).toBeNull();
  });
});

describe("the contacts' series (decodeContacts)", () => {
  // the shape of /api/turns?contacts=1 (PROTOCOL.md): a value a frame,
  // friction and point [x, y, z] a frame, a number not finite null
  const turns = { count: 2, contacts: [{ name: "nose_on_tooth", normal: [0, 20], friction: [[0, 0, 0], [0, 0, -1.6]], gap: [0, null], point: [[0.01, 0, 0.002], null] }] };
  it("gives a frame each, the names in the series' order, null as NaN", () => {
    const d = decodeContacts(turns)!;
    expect(d.names).toEqual(["nose_on_tooth"]);
    expect(d.frames).toHaveLength(2);
    expect(d.frames[1]!.normal).toEqual([20]);
    expect(d.frames[1]!.friction).toEqual([[0, 0, -1.6]]);
    expect(d.frames[1]!.gap[0]).toBeNaN();
    expect(d.frames[1]!.point[0]!.every(Number.isNaN)).toBe(true);
    expect(d.frames[0]!.point).toEqual([[0.01, 0, 0.002]]);
  });
  it("is none for an answer without the list (a server before Y.7)", () => {
    expect(decodeContacts({ count: 2 })).toBeNull();
    expect(decodeContacts({ count: 0, contacts: [] })).toEqual({ names: [], frames: [] });
  });
});

describe("the mark: drawn while closed, its size and colour its normal force", () => {
  const size = 0.5;
  const full = CONTACT_MARK_SCENE_FRACTION * size;
  it("is drawn only while the normal force is above zero", () => {
    expect(isClosed(20)).toBe(true);
    expect(isClosed(0)).toBe(false);
    expect(isClosed(NaN)).toBe(false);
    expect(isClosed(null)).toBe(false);
    expect(markRadius(size, 0, 20)).toBeNull();
    expect(markRadius(size, NaN, 20)).toBeNull();
  });
  it("is the full radius at its largest force, its area in proportion to the force, never under CONTACT_MARK_LEAST of the full area", () => {
    expect(markRadius(size, 20, 20)).toBeCloseTo(full, 15);
    // a force at 0.64 of its peak: an area 0.64 of the full, a radius 0.8
    expect(markRadius(size, 12.8, 20)! / full).toBeCloseTo(Math.sqrt(12.8 / 20), 12);
    // a force under the least share: held at it
    const least = full * Math.sqrt(CONTACT_MARK_LEAST);
    expect(markRadius(size, 0.01, 20)).toBeCloseTo(least, 15);
    expect(markRadius(size, CONTACT_MARK_LEAST * 20, 20)).toBeCloseTo(least, 15);
    // no peak known yet: the force is its own largest
    expect(markRadius(size, 3, 0)).toBeCloseTo(full, 15);
    expect(forceShare(5, 20)).toBe(0.25);
    expect(forceShare(25, 20)).toBe(1);
    expect(forceShare(0, 20)).toBeNull();
  });
  it("takes each contact's largest force over the frames loaded as its scale's top", () => {
    expect(normalPeaks(2, [{ normal: [1, 0] }, undefined, { normal: [3, NaN] }, { normal: [2, 0.5] }])).toEqual([3, 0.5]);
    expect(normalPeaks(1, [])).toEqual([0]);
  });
  it("names the friction by the size of its world vector", () => {
    expect(frictionSize([3, 0, -4])).toBe(5);
    expect(frictionSize(null)).toBeNaN();
  });
});

describe("the patches' outlines (guideOutline), in the body's frame", () => {
  const reach = 0.01;
  it("draws a face's rectangle round its four corners, on its plane, within its extents", () => {
    const g = guideOf(asRect(guide("Hook", "tooth")))!;
    const [loop] = guideOutline(g, reach);
    expect(loop).toHaveLength(5);
    expect(loop![0]).toEqual(loop![4]);
    for (const p of loop!) {
      const d = sub(p, g.point);
      expect(Math.abs(dot(d, g.normal!))).toBeLessThan(1e-15);
      // u is z here; normal x u = (-1, 0, 0) x (0, 0, 1) = (0, 1, 0)
      expect(Math.abs(dot(d, g.u!))).toBeCloseTo(g.u1!, 12);
      expect(Math.abs(dot(d, [0, 1, 0]))).toBeCloseTo(g.v1!, 12);
    }
  });
  it("draws a cylinder's two end arcs at its radius from its axis, and its span's edges where less than a turn", () => {
    const cyl: ContactGuide = { name: "tip", kind: "cylinder", shape: "cylinder", point: [0.1, 0, 0], axis: [0, 1, 0], ref: [1, 0, 0], radius: 0.002, z0: -0.003, z1: 0.003, a0: 0, a1: 2 * Math.PI };
    const whole = guideOutline(cyl, reach);
    // two arcs and one line along the axis (a whole turn: no span's edge)
    expect(whole).toHaveLength(3);
    for (const line of whole)
      for (const p of line) {
        const d = sub(p, cyl.point);
        const along = dot(d, cyl.axis!);
        expect(Math.hypot(d[0] - along * 0, d[2])).toBeCloseTo(cyl.radius!, 12);
        expect(Math.abs(along)).toBeLessThanOrEqual(0.003 + 1e-15);
      }
    const half = guideOutline({ ...cyl, a1: Math.PI }, reach);
    expect(half).toHaveLength(4);
    // the arc starts at ref (angle 0) and ends at pi, measured toward k x ref
    expect(half[0]![0]![0]).toBeCloseTo(0.1 + 0.002, 12);
    expect(half[0]![half[0]!.length - 1]![0]).toBeCloseTo(0.1 - 0.002, 12);
  });
  it("draws a torus's rings on its surface, (R + rho cos b) from the axis and rho sin b along it", () => {
    const tor: ContactGuide = { name: "rim", kind: "edge", shape: "torus", point: [0, 0, 0], axis: [0, 0, 1], ref: [1, 0, 0], radius_major: 0.01, radius_minor: 0.001, a0: 0, a1: Math.PI / 2, b0: -Math.PI / 2, b1: Math.PI / 2 };
    const lines = guideOutline(tor, reach);
    // three rings, two tube arcs at the span's ends
    expect(lines).toHaveLength(5);
    for (const line of lines)
      for (const p of line) {
        const rho = Math.hypot(p[0], p[1]);
        expect(Math.hypot(rho - 0.01, p[2])).toBeCloseTo(0.001, 12);
      }
  });
  it("draws an unbounded annulus as a circle of its reach about its point, and knows no other shape", () => {
    const ann: ContactGuide = { name: "floor", kind: "face", shape: "annulus", point: [0, 0, 0], normal: [0, 0, 1], ref: [1, 0, 0], radius_in: 0, radius_out: 1e30, a0: 0, a1: 2 * Math.PI };
    const [c] = guideOutline(ann, reach);
    for (const p of c!) expect(Math.hypot(p[0], p[1])).toBeCloseTo(reach, 12);
    expect(guideOutline({ ...ann, radius_in: 0.002, radius_out: 0.004 }, reach)).toHaveLength(2);
    expect(guideOutline({ name: "h", kind: "helix", shape: "helix", point: [0, 0, 0] }, reach)).toEqual([]);
  });
});

describe("the words", () => {
  const [c] = contactsOf(answer);
  it("names the pair, its friction coefficient and whose it is", () => {
    expect(pairWords(c!)).toBe("Bar's nose (a face) on Hook's tooth (a face)");
    expect(muWords(c!)).toBe("mu 0.2, its own");
    expect(muWords({ mu: 0.3, mu_given: false })).toBe("mu 0.3, the friction table's");
    expect(muWords({ mu: 0, mu_given: false })).toBe("no friction (mu 0)");
    expect(contactWords(c!).detail).toBe("mu 0.2");
    expect(contactWords(c!).title).toContain("nose_on_tooth: Bar's nose (a face) on Hook's tooth (a face)");
  });
  it("gives its state, normal force, friction and gap under the pointer, and what it holds in a scene alone", () => {
    expect(contactTip(c!, { normal: 20, friction: 1.6, gap: 0 }, fmt).lines).toEqual(["Bar's nose (a face) on Hook's tooth (a face)", "mu 0.2, its own", "closed: normal 20 N, friction 1.6 N", "gap 0 mm"]);
    expect(contactTip(c!, { normal: 0, friction: 0, gap: 8.3e-5 }, fmt).lines[2]).toBe("open: normal 0 N, friction 0 N");
    expect(contactTip(c!, { normal: null, friction: null, gap: null }, fmt).lines[2]).toBe("a normal force never negative, Coulomb friction up to mu times it");
  });
  it("reads out its three values, compared as an element is", () => {
    const now = contactReadout(c!, { scene: false, normal: 20, friction: 1.6, gap: 0 }, fmt);
    expect(now.title).toBe("nose_on_tooth (contact)");
    expect(now.values.map((v) => v.label)).toEqual(["normal", "friction", "gap"]);
    const then = contactReadout(c!, { scene: false, normal: 0, friction: 0, gap: 8e-5 }, fmt);
    expect(elementCompareLines(now, then, "frame 600")).toEqual(["pinned frame 600:", "normal: 20 N now, 0 N pinned, difference +20 N", "friction: 1.6 N now, 0 N pinned, difference +1.6 N", "gap: 0 mm now, 0.08 mm pinned, difference -0.08 mm"]);
    expect(contactReadout(c!, { scene: true, normal: null, friction: null, gap: null }, fmt).lines[0]).toBe("normal: none in a scene alone (open its run to see it)");
  });
  it("counts the contacts on the card", () => {
    expect(contactsLine(0, 0)).toBe("");
    expect(contactsLine(1, 1)).toBe("Contacts: 1");
    expect(contactsLine(2, 1)).toBe("Contacts: 2 (1 of 2 shown)");
  });
});

describe("compared as the stop is (ruling 2 (a))", () => {
  const [c] = contactsOf(answer);
  const bar: JointBody = { name: "Bar", kind: "slide", axis: [1, 0, 0], position: [0.008, 0, 0.002], quaternion: [0, 0, 0, 1], com: [0, 0, 0] };
  it("lists each contact on a body, either side of it, with its normal force at the frame", () => {
    expect(bodyContacts("Bar", [c!], () => 0, { normal: [20] })).toEqual([{ name: "nose_on_tooth", force: 20 }]);
    expect(bodyContacts("Hook", [c!], () => 0, { normal: [20] })).toEqual([{ name: "nose_on_tooth", force: 20 }]);
    expect(bodyContacts("Frame", [c!], () => 0, { normal: [20] })).toEqual([]);
    // not in the series yet, or the frame not loaded: not a number
    expect(bodyContacts("Bar", [c!], () => -1, { normal: [20] })[0]!.force).toBeNaN();
    expect(bodyContacts("Bar", [c!], () => 0, undefined)[0]!.force).toBeNaN();
  });
  it("reads a contact's force in its body's read-out after its stops, and compares it as a stop's", () => {
    const now = readout(bar, 0, 0, { drive: null, driven: false, stops: [{ name: "end", force: 1 }] }, "", false, {}, [{ name: "nose_on_tooth", force: 20 }]);
    // the stop's words, the force's own (tension.ts formatNewtons)
    expect(now.lines.slice(-2)).toEqual([`stop end: ${formatNewtons(1)}`, `contact nose_on_tooth: ${formatNewtons(20)}`]);
    const then = readout(bar, 0, 0, { drive: null, driven: false, stops: [{ name: "end", force: 0 }] }, "", false, {}, [{ name: "nose_on_tooth", force: 0 }]);
    const lines = compareLines(bar, now, then, "frame 0");
    const both = (a: number, b: number): string => `${formatNewtons(a)} now, ${formatNewtons(b)} pinned, difference +${formatNewtons(a - b)}`;
    expect(lines.slice(-2)).toEqual([`stop end: ${both(1, 0)}`, `contact nose_on_tooth: ${both(20, 0)}`]);
    // a scene alone reads none
    expect(readout(bar, null, null, null, "", true, {}, [{ name: "nose_on_tooth", force: 20 }]).contacts).toEqual([]);
  });
});

describe("its events: contact_close, contact_open and contact_past", () => {
  const NAMES = { bodies: names, cables: ["tie"], starts: [null], nodes: [null], contacts: ["nose_on_tooth"] };
  const ev = (kind: string, values: Record<string, string | number>) => ({ t: 0.521, kind, cable: null, body: "Bar", where: "Bar", values });
  it("marks the contact its `contact` value names, its dot at its point, no box", () => {
    for (const kind of ["contact_close", "contact_open", "contact_past"]) {
      const m = eventMark(ev(kind, { contact: "nose_on_tooth", gap: 8.28155e-5 }), NAMES);
      expect(m).toEqual({ body: null, cable: null, segment: null, node: null, point: null, contact: 0 });
      expect(markWords(m!, names, ["tie"], [], [], [], ["nose_on_tooth"])).toBe("marked in the view: nose_on_tooth, at its point");
    }
    expect(contactOfEvent({ contact: "nose_on_tooth" }, ["nose_on_tooth"])).toBe(0);
    expect(contactOfEvent({ contact: "other" }, ["nose_on_tooth"])).toBe(-1);
    // a contact the run does not list: its body's, as any event on a body
    expect(eventMark(ev("contact_open", { contact: "gone" }), NAMES)!.contact).toBeUndefined();
  });
  it("selects the contact its event names (its Frame), by that value alone", () => {
    expect(eventSelection(ev("contact_open", { contact: "nose_on_tooth" }), null, [], [], [], [], ["nose_on_tooth"])).toEqual({ kind: "contact", index: 0 });
    expect(eventSelection(ev("contact_open", { contact: "gone" }), null, [], [], [], [], ["nose_on_tooth"])).toBeNull();
  });
});

describe("kept hidden across a reload, as a spring is", () => {
  it("reads and writes the contacts hidden by name, and a memory without them as it was", () => {
    const m = { run: "r", hiddenBodies: [], hiddenCables: [], camera: null, orthographic: false, hiddenContacts: ["nose_on_tooth"] };
    expect(readMemory(writeMemory(m), "r")).toEqual(m);
    const old = { run: "r", hiddenBodies: [], hiddenCables: [], camera: null, orthographic: false };
    expect(readMemory(writeMemory(old), "r")).toEqual(old);
    expect(readMemory(JSON.stringify({ ...old, hiddenContacts: [3] }), "r")).toBeNull();
  });
});

// The viewer's guide (ui/README.md, copied to docs/viewer.md) gives the
// mark's sizes in words: held to the constants they come from, so a change
// to one fails here (a number on a docs page comes from the code).
describe("the guide's words for the contact's mark", () => {
  const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  it("names its full radius, its least area and its least size on screen as the code has them", () => {
    const pct = (f: number): string => `${Number((f * 100).toPrecision(3))} %`;
    expect(text).toContain(`a disc ${pct(CONTACT_MARK_SCENE_FRACTION)} of the scene's size in radius, its area in proportion to the force, never under ${pct(CONTACT_MARK_LEAST)} of that area (so a contact just closed is seen) nor under ${CONTACT_MIN_PX} px in radius on screen`);
  });
});

// Y.8 attempt 2 (the verifier's defect 1): a contact event's normal and
// friction are forces and its gap a length, in the settings' units as the
// runner's `runner_end` says its own (RUNNER_UNITS), never bare newtons.
describe("its events' values in the settings' units, as the runner's", () => {
  const values = { contact: "nose_on_tooth", gap: 0, normal: 20.004, friction: 1.0201 };
  const where = "Bar";
  it("says contact_close's normal and friction as forces and its gap as a length, in N and in lbf", () => {
    try {
      setUnits({ ...STANDARD_UNITS });
      const n = eventValues(values, { kind: "contact_close", where });
      expect(n).toBe(`contact nose_on_tooth, gap ${fmtLength(0)}, normal ${formatNewtons(20.004)}, friction ${formatNewtons(1.0201)}`);
      expect(n).toContain("normal 20.0 N");
      expect(n).toContain("friction 1.02 N");
      // the same values as the runner's event read alike
      const runner = eventValues({ normal: 20.004, friction: 1.0201 }, { kind: "runner_end", where });
      expect(n.endsWith(runner)).toBe(true);
      setUnits({ ...STANDARD_UNITS, force: "lbf", length: "in" });
      const l = eventValues(values, { kind: "contact_close", where });
      expect(l).toContain(`normal ${formatNewtons(20.004)}`);
      expect(l).toContain("lbf");
      expect(l).not.toContain(" N");
      expect(formatNewtons(20.004)).toContain((20.004 / N_PER_LBF).toFixed(2));
      expect(l).toContain(`gap ${fmtLength(0)}`);
      expect(fmtLength(0)).toContain("in");
    } finally {
      setUnits({ ...STANDARD_UNITS });
    }
  });
  it("says contact_open's and contact_past's gap as a length, and leaves another kind's normal as it was", () => {
    setUnits({ ...STANDARD_UNITS });
    expect(eventValues({ contact: "c", gap: 0.0098 }, { kind: "contact_open", where: "Bar" })).toBe(`contact c, gap ${fmtLength(0.0098)}`);
    expect(eventValues({ contact: "c", gap: -0.002 }, { kind: "contact_past", where: "Bar" })).toBe(`contact c, gap ${fmtLength(-0.002)}`);
    const other = eventValues({ normal: 1.5 }, { kind: "slip_start", where: "Bar" });
    expect(other).toMatch(/^normal 1\.5/);
    expect(other).not.toMatch(/ N$|lbf/);
  });
});

// The verifier's note 3: the outline's fallback perpendicular takes y where
// crates/geom's pose::perp does, its threshold read from the Rust source.
describe("the fallback ref's threshold is crates/geom's REF_FALLBACK_X", () => {
  it("equals the constant in crates/geom/src/consts.rs", () => {
    const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "geom", "src", "consts.rs"), "utf8");
    const m = /pub const REF_FALLBACK_X: f64 = ([0-9.eE+-]+);/.exec(src);
    expect(m).not.toBeNull();
    expect(REF_FALLBACK_X).toBe(Number(m![1]));
  });
});

// Rung AH.6 (goal-v1.23.0's item 3): the scene's `color` of the mark; its
// size stays its force's.  Without it the mark is on the ramp as before.
describe("a contact's display field, its mark's colour (rung AH.6)", () => {
  const ramp = (x: number): string => `ramp(${x})`;
  const plain = contactsOf(answer)[0]!;
  const nulls = contactsOf({ contacts: [{ ...answer.contacts[0], color: null }] })[0]!;
  const given = contactsOf({ contacts: [{ ...answer.contacts[0], color: "#1abc9c" }] })[0]!;
  const { display: _d, ...bare } = plain;
  it("colours a mark without it on the ramp at its share, as before, absent or null", () => {
    expect(nulls.display).toEqual({ color: null });
    for (const c of [plain, nulls, bare as typeof plain]) {
      for (const x of [0.25, 0.64, 1]) expect(markColour(c, x, ramp)).toBe(ramp(x));
      expect(contactColour(c.display?.color)).toEqual(contactColour());
    }
    expect(contactColour()).toEqual({ colour: null, source: "normal" });
    // the words without it: nothing new
    expect(contactTip(nulls, { normal: 3, friction: 0, gap: 0 }, fmt)).toEqual(contactTip(bare as typeof plain, { normal: 3, friction: 0, gap: 0 }, fmt));
    expect(contactWords(nulls)).toEqual(contactWords(bare as typeof plain));
  });
  it("draws the mark in the scene's colour at any share, its size its force's", () => {
    expect(given.display).toEqual({ color: "#1abc9c" });
    for (const x of [0.25, 0.64, 1]) expect(markColour(given, x, ramp)).toBe("#1abc9c");
    // its size: markRadius takes no contact, only the scene and its force
    expect(markRadius.length).toBe(3);
    const use = contactColour(given.display?.color);
    expect(use).toEqual({ colour: "#1abc9c", source: "scene" });
    // named on the colour's own line under the pointer and in the row
    expect(colourWords(use)).toBe("colour #1abc9c from the scene");
  });
});

// rung AN.10: a contact's mark is its `size` across at its largest force
// (the scene of every size as this server answers it: src/fixtures/sizes.json)
describe("a contact's mark size from the scene (rung AN.10)", () => {
  const answer = JSON.parse(fs.readFileSync(path.resolve(__dirname, "fixtures", "sizes.json"), "utf8"));
  const touch = contactsOf(answer).find((c) => c.name === "touch")!;
  const mm = (m: number): string => `${Number((m * 1000).toFixed(3))} mm`;

  it("draws its mark the scene's size across at its largest force, its area the force's share; the rule's without it", async () => {
    const { markSize, contactSizeWords } = await import("./contact");
    expect(touch.sizes).toEqual({ size: 0.01 });
    // 10 mm across at the peak: radius 5 mm; at a quarter of the peak, half that (area in proportion)
    expect(markRadius(0.5, 8, 8, touch.sizes!.size)).toBeCloseTo(0.005, 15);
    expect(markRadius(0.5, 2, 8, touch.sizes!.size)).toBeCloseTo(0.005 * Math.sqrt(0.25), 15);
    // the rule's: CONTACT_MARK_SCENE_FRACTION of the scene in radius, as before
    expect(markRadius(0.5, 8, 8)).toBe(CONTACT_MARK_SCENE_FRACTION * 0.5);
    expect(markSize(touch, 0.5)).toEqual({ value: 0.01, from: "scene" });
    expect(markSize({ sizes: undefined }, 0.5)).toEqual({ value: 2 * CONTACT_MARK_SCENE_FRACTION * 0.5, from: "rule" });
    expect(contactSizeWords(touch, 0.5, mm)).toBe("drawn at: mark 10 mm across at its largest force, the scene's");
    const words = contactSizeWords({ sizes: undefined }, 0.5, mm);
    expect(words).toBe(`drawn at: mark ${mm(2 * CONTACT_MARK_SCENE_FRACTION * 0.5)} across at its largest force, the rule's`);
    const fmt = { force: (n: number) => `${n} N`, length: mm };
    expect(contactTip(touch, { normal: null, friction: null, gap: null }, fmt, words).lines.at(-1)).toBe(words);
    expect(contactReadout(touch, { scene: true, normal: null, friction: null, gap: null }, fmt, words).lines.at(-1)).toBe(words);
  });
});
