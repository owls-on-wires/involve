// The side column's builder (components.ts, rung F.5) held to the server's
// own answers, the vitest twin of the e2e test (a) (e2e/components.spec.ts):
// every kind the answers report has its section, with one row per element,
// by name, in order.  The answers are fixtures the server wrote
// (`fixtures/looks_*.json`, held to what it answers now by
// `crates/viewer/tests/springs.rs`' `the_apps_fixtures_are_this_servers_answers`).
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { NodeInfo, RunSummary, SpringInfo } from "./api";
import { CARRIED, COLUMN_KINDS, COMPONENTS_ICON_TITLE, COMPONENTS_TITLE, PAGE_COMPONENTS_ICON_TITLE, PAGE_COMPONENTS_TITLE, SECTION_TITLES, stopSectionHtml, SPRING_MARK_STEP, beltWords, carriedBy, carriers, columnColours, columnSections, cordRunners, elementKinds, hovered, jointMarkShown, jointRowWords, jointRows, listedIn, runnerShown, sectionTitle, springMarkColour, springWords, twistShown, twistWords, twistsOf, unlisted } from "./components";
import { runnersOf as runnersOfScene } from "./runner";
import type { TwistInfo } from "./twist";
import * as path from "node:path";
import { formatStiffness } from "./spring";
import { jointOf } from "./coords";
import { MIN_DELTA_E, PALETTES, colourSpread, colourWords, deltaE } from "./theme";

const here = new URL("./fixtures/", import.meta.url);
const json = (name: string): unknown => JSON.parse(readFileSync(new URL(name, here), "utf8"));

const run = json("looks_run.json") as RunSummary;
const nodes = json("looks_nodes.json") as { springs: SpringInfo[] };

describe("the kinds the server reports", () => {
  const kinds = elementKinds([run, nodes]);

  it("are found in its answers: the run's bodies and cables, the nodes' springs", () => {
    expect(kinds.get("bodies")).toEqual(run.bodies.map((b) => b.name));
    expect(kinds.get("cables")).toEqual(run.cables.map((c) => c.name));
    expect(kinds.get("springs")).toEqual(nodes.springs.map((s) => s.name));
    // the fixtures hold an element of each, or the test would hold nothing
    for (const [k, names] of kinds) expect(names.length, k).toBeGreaterThan(0);
  });

  it("are every one listed by the column", () => {
    expect(unlisted(kinds)).toEqual([]);
  });

  it("would fail the column on a kind it does not list (a damper the server grew)", () => {
    const grown = elementKinds([run, { ...nodes, dampers: [{ name: "d1" }] }]);
    expect(unlisted(grown)).toEqual(["dampers"]);
  });

  it("skip what is not a list of named elements, and keep a key from its first answer", () => {
    const k = elementKinds([{ a: [1, 2], b: [{ x: 1 }], c: [{ name: "c1" }], d: "x" }, { c: [{ name: "other" }] }, null, 3]);
    expect([...k.entries()]).toEqual([["c", ["c1"]]]);
    expect(elementKinds([{ e: [] }]).get("e")).toEqual([]);
  });
});

describe("the column (columnSections)", () => {
  const sections = columnSections(run, nodes.springs);

  it("has a section for every kind the answers report, a row an element, in order", () => {
    for (const [kind, names] of elementKinds([run, nodes])) {
      const s = sections.find((x) => x.title === sectionTitle(kind));
      expect(s, kind).toBeDefined();
      expect(s!.names).toEqual(names);
    }
  });

  it("lists its kinds in COLUMN_KINDS' order, Springs after Cables", () => {
    expect(sections.map((s) => s.kind)).toEqual([...COLUMN_KINDS]);
    expect(sections.map((s) => s.title).indexOf("Springs")).toBe(sections.map((s) => s.title).indexOf("Cables") + 1);
  });

  it("keeps a section for a kind with no element (a run with no spring)", () => {
    const s = columnSections(run, []);
    expect(s.find((x) => x.kind === "springs")!.names).toEqual([]);
  });
});

describe("a spring's row", () => {
  const s = nodes.springs[0]!;
  const fmt = (m: number): string => `${m} m`;

  it("gives its stiffness beside its name, and its ends, damping, rest length and travel in its title", () => {
    const w = springWords(s, fmt);
    expect(w.detail).toBe(`k ${formatStiffness(s.stiffness)}`);
    expect(w.title.startsWith(`${s.name}: spring from ${s.body_a} to ${s.body_b}`)).toBe(true);
    expect(w.title).toContain(`rest length ${fmt(s.rest_length!)}`);
    expect(w.title).toContain(`travel ${fmt(s.min_length!)} to ${fmt(s.max_length!)}`);
    // the fixture's spring is undamped: no c said
    expect(s.damping).toBe(0);
    expect(w.title).not.toContain("N s/m");
  });

  it("names the world for an end on it, a damper, and a travel given one side only", () => {
    const w = springWords({ ...s, body_b: null, body_b_index: null, damping: 2.5, rest_length: null, min_length: null }, fmt);
    expect(w.title).toContain("to the world");
    expect(w.title).toContain("c 2.5 N s/m");
    expect(w.title).not.toContain("rest length");
    expect(w.title).toContain(`travel - to ${fmt(s.max_length!)}`);
  });

  // rung AN.10 (AN.9's verifier's note 3): its drawn form, as a joint spring's row says
  it("says what it is drawn as: a coil with no form, else its form", () => {
    expect(springWords(s, fmt).title).toContain("drawn as a coil between its ends");
    expect(springWords({ ...s, form: "leaf" }, fmt).title).toContain("drawn as a leaf between its ends");
    expect(springWords({ ...s, form: "strut" }, fmt).title).toContain("drawn as a strut, its barrel from its first end");
  });
});

describe("the hover, both ways", () => {
  it("is the row's when the pointer is on a row, else the view's", () => {
    expect(hovered(1, 0)).toBe(1);
    expect(hovered(null, 0)).toBe(0);
    expect(hovered(null, null)).toBeNull();
    expect(hovered(0, null)).toBe(0);
  });
});

describe("a hovered spring's colour (springMarkColour)", () => {
  for (const [name, p] of Object.entries(PALETTES)) {
    it(`is told from an unmarked spring and from the background, ${name}`, () => {
      const m = springMarkColour(p);
      expect(m).toMatch(/^#[0-9a-f]{6}$/);
      expect(deltaE(m, p.spring), `${m} against the spring's ${p.spring}`).toBeGreaterThanOrEqual(MIN_DELTA_E);
      expect(deltaE(m, p.background), `${m} against the background`).toBeGreaterThanOrEqual(MIN_DELTA_E);
    });
  }

  it("takes the least step that is told apart: one step less is not", () => {
    const hex = (c: string): number[] => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
    for (const p of Object.values(PALETTES)) {
      const m = hex(springMarkColour(p));
      const s = hex(p.spring);
      const dark = hex(p.background).reduce((a, b) => a + b, 0) < (3 * 255) / 2;
      const to = dark ? 255 : 0;
      // the share taken, read back from the channel that moved most
      const i = [0, 1, 2].reduce((a, b) => (Math.abs(to - s[b]!) > Math.abs(to - s[a]!) ? b : a), 0);
      const t = (m[i]! - s[i]!) / (to - s[i]!);
      const k = Math.round(t / SPRING_MARK_STEP);
      const less = "#" + s.map((v) => Math.round(v + (k - 1) * SPRING_MARK_STEP * (to - v)).toString(16).padStart(2, "0")).join("");
      expect(deltaE(less, p.spring)).toBeLessThan(MIN_DELTA_E);
    }
  });
});

describe("each row's colour and its source (rung F.9)", () => {
  const p = PALETTES.dark;
  const run = {
    bodies: [{ colour: "#8a8f98", color: "#C0FFEE" }, { colour: "#4f8fd8", color: null }, { colour: "#5cb85c" }],
    cables: [{ color: "#112233" }, { color: null }],
  };
  const springs = [{ color: "#00ff00" }, { color: null }];
  it("a run by tension: bodies the scene's or the kind's, cables by tension, springs the scene's or the viewer's", () => {
    const c = columnColours(run, springs, "tension", false, p);
    expect(Object.keys(c)).toEqual([...COLUMN_KINDS]);
    expect(c.bodies.map((u) => u.source)).toEqual(["scene", "kind", "kind"]);
    expect(c.bodies.map((u) => u.colour)).toEqual(["#c0ffee", "#4f8fd8", "#5cb85c"]);
    expect(c.cables).toEqual([{ colour: null, source: "tension" }, { colour: null, source: "tension" }]);
    expect(c.springs).toEqual([{ colour: "#00ff00", source: "scene" }, { colour: p.spring, source: "viewer" }]);
  });
  it("cables by the scene, and a scene alone whatever the View says: the route's grey where none is given", () => {
    for (const [by, alone] of [["scene", false], ["tension", true], ["scene", true]] as const) {
      expect(columnColours(run, springs, by, alone, p).cables).toEqual([{ colour: "#112233", source: "scene" }, { colour: p.route, source: "route" }]);
    }
  });
  it("a hovered spring in any colour stands off it (springMarkColour over the spread)", () => {
    for (const name of ["dark", "light"] as const) for (const c of colourSpread()) expect(deltaE(springMarkColour(PALETTES[name], c), c)).toBeGreaterThanOrEqual(MIN_DELTA_E);
  });
});

// Rung J.7 (1.9.0): a twisted segment is carried by its cord.  The
// server's `/api/nodes?twists=1` reports `twists`, a list of named objects
// (`"sleeve:0"`), each naming its cord (PROTOCOL.md), so the derivation
// finds a kind; the column lists it through its cord's row, hidden and
// shown with it.  The twist is the ladder's stroke's
// (tests/cases/twist_stroke/scene.json, read from there), as the server
// gives it (e2e/components.spec.ts holds the same against the server).
describe("a twisted segment, carried by its cord", () => {
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "twist_stroke", "scene.json"), "utf8"));
  const cord = scene.cords[0];
  const tw = cord.nodes[0].twist as { radius: number; turns: number; axis: [number, number, number] };
  const names: string[] = scene.bodies.map((b: { name: string }) => b.name);
  const info: TwistInfo = {
    name: `${cord.name}:0`, cable: cord.name, cable_index: 0, segment: 0,
    body: cord.nodes[0].body, body_index: names.indexOf(cord.nodes[0].body), body_b: cord.nodes[1].body, body_b_index: names.indexOf(cord.nodes[1].body),
    point: null, axis: tw.axis, radius: tw.radius, turns: tw.turns, max_stretch: null, rest_length: null, color: null,
  };
  const twRun = { bodies: names.map((name) => ({ name })), cables: [{ name: cord.name }] };
  const answers = [twRun, { cables: [{ name: cord.name, nodes: [] }], springs: [], twists: [info] }];

  it("the derivation finds the kind, and names it carried by its cord", () => {
    const kinds = elementKinds(answers);
    expect(kinds.get("twists")).toEqual([info.name]);
    expect(carriedBy("twists")).toBe("cables");
    expect(CARRIED.twists.by).toBe("cables");
    expect(carriers(answers).get("twists")).toEqual([cord.name]);
    // listed, through its cord's row: no section of its own
    expect(unlisted(kinds, carriers(answers))).toEqual([]);
    expect(columnSections(twRun, []).map((x) => x.kind)).not.toContain("twists");
    // a kind nothing carries is still unlisted, and an own kind carried by nothing
    expect(carriedBy("springs")).toBeNull();
    expect(carriedBy("dampers")).toBeNull();
  });

  it("fails the column on a twist whose cord it does not list, or one naming none", () => {
    const stray = [twRun, { twists: [{ ...info, cable: "elsewhere" }] }];
    expect(unlisted(elementKinds(stray), carriers(stray))).toEqual(["twists"]);
    const bare = [twRun, { twists: [{ name: info.name }] }];
    expect(unlisted(elementKinds(bare), carriers(bare))).toEqual(["twists"]);
    // the carriers not given: not listed
    expect(unlisted(elementKinds(answers))).toEqual(["twists"]);
  });

  it("is hidden and shown with its cord", () => {
    expect(twistShown(info, [true])).toBe(true);
    expect(twistShown(info, [false])).toBe(false);
    // a cord the viewer has not laid yet (no box) is shown, as a cable is
    expect(twistShown(info, [])).toBe(true);
    // a second cord's box says nothing of it
    expect(twistShown(info, [true, false])).toBe(true);
    expect(twistsOf([info], 0)).toEqual([0]);
    expect(twistsOf([info], 1)).toEqual([]);
  });

  it("its cord's row says it carries it, in the settings' units", () => {
    const w = twistWords([info], (m) => `${m * 1000} mm`);
    expect(w.detail).toBe("twisted");
    expect(w.title).toBe(`twisted segment 0: ${tw.turns} turns laid at radius ${tw.radius * 1000} mm about ${info.body}'s axis, drawn as a tube`);
    expect(twistWords([], String)).toEqual({ detail: "", title: "" });
  });
});

// Rung K.8 (1.10.0): a sleeve's runners are carried by its cord as its
// twisted segments are: no list of their own in the answers (they are
// nodes of the cord's route), shown and hidden with the cord's row, the
// whole cord, and counted in its row's title.  The sleeve is
// tests/cases/sleeve_bunch's, read from there.
describe("a sleeve's runners, carried by its cord", () => {
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "sleeve_bunch", "scene.json"), "utf8"));
  const cables = (scene.cords as { name: string; nodes: { type: string; body: string; point: [number, number, number] }[] }[]).map((c) => ({
    name: c.name,
    nodes: c.nodes.map((n) => {
      const body = scene.bodies.find((b: { name: string }) => b.name === n.body);
      const g = body.guides?.[0];
      return n.type === "runner"
        ? { type: "runner" as const, body: n.body, body_index: null, point: n.point, guide: { name: g.name, axis: g.axis, point: g.point, radius: g.radius, z0: g.z0, z1: g.z1 }, z: n.point[2] - g.point[2] }
        : { type: "end" as const, body: n.body, body_index: null, point: n.point };
    }),
  }));
  const runners = runnersOfScene(cables);
  const each = cables.map((c) => c.nodes.filter((n) => n.type === "runner").length);

  it("are no kind of the answers: the column lists none, and fails none", () => {
    const answers = [{ bodies: [], cables: cables.map((c) => ({ name: c.name })) }, { cables, springs: [] }];
    expect([...elementKinds(answers).keys()]).not.toContain("runners");
    expect(unlisted(elementKinds(answers), carriers(answers))).toEqual([]);
  });

  it("are each cord's own, hidden and shown with it: the whole cord, runners included", () => {
    cables.forEach((_, j) => expect(cordRunners(runners, j).map((k) => runners[k]!.cable_index)).toEqual(new Array(each[j]).fill(j)));
    // the second cord hidden: its runners alone hidden, with its tubes
    const vis = cables.map((_, j) => j !== 1);
    expect(runners.map((r) => runnerShown(r, vis))).toEqual(runners.map((r) => r.cable_index !== 1));
    expect(runners.every((r) => runnerShown(r, []))).toBe(true);
    // and its tubes with them (twistShown, the same rule)
    expect(runnerShown(runners[0]!, vis)).toBe(twistShown({ cable_index: runners[0]!.cable_index }, vis));
  });

  it("are counted in their cord's row, with their guide and laid places", () => {
    const j = 0;
    const own = cordRunners(runners, j).map((k) => runners[k]!);
    const fmt = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;
    const tw = { name: `${cables[j]!.name}:0`, cable: cables[j]!.name, cable_index: j, segment: 0, body: own[0]!.body, body_index: null, body_b: own[0]!.body, body_b_index: null, point: null, axis: [0, 0, 1] as [number, number, number], radius: own[0]!.guide.radius, turns: 1, max_stretch: null, rest_length: null, color: null };
    const w = twistWords([tw], fmt, own);
    expect(w.detail).toBe("sleeve");
    const at = own.map((r) => fmt(r.z));
    expect(w.title.endsWith(`; ${own.length} runners on ${own[0]!.body}'s guide ${own[0]!.guide.name}, laid at ${at.slice(0, -1).join(", ")} and ${at[at.length - 1]}, drawn as collars where the solve puts them`)).toBe(true);
    // a cord without runners says what 1.9.0's did
    expect(twistWords([tw], fmt).detail).toBe("twisted");
  });
});

// Rung U.7 (1.12.0): a coupling is an element of its own, the spring's
// peer: `/api/nodes?couplings=1` reports `couplings`, a list of named
// objects, so the derivation finds a kind, and the column lists it in a
// section of its own after Springs, a row each, in the server's order.
// The couplings are the ladder's train's (tests/cases/coupling_train,
// read from there); e2e/components.spec.ts holds the same against the
// server's own answer.
describe("the couplings, a section after Springs (rung U.7)", () => {
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "coupling_train", "scene.json"), "utf8"));
  const couplings = (scene.couplings as { name: string }[]).map((c) => ({ name: c.name }));
  const trainRun = { bodies: (scene.bodies as { name: string }[]).map((b) => ({ name: b.name })), cables: ((scene.cords ?? []) as { name: string }[]).map((c) => ({ name: c.name })) };
  const answers = [trainRun, { cables: [], springs: [], couplings }];

  it("the derivation finds the kind and the column lists it: no kind unlisted", () => {
    const kinds = elementKinds(answers);
    expect(kinds.get("couplings")).toEqual(couplings.map((c) => c.name));
    expect(unlisted(kinds, carriers(answers))).toEqual([]);
    expect(carriedBy("couplings")).toBeNull();
  });

  it("is a section after Springs, titled by its key, a row a coupling in the server's order", () => {
    const sections = columnSections(trainRun, [], couplings);
    expect(COLUMN_KINDS).toEqual(["bodies", "cables", "springs", "couplings", "pins", "contacts", "laws", "forces", "stops", "loads"]);
    const titles = sections.map((s) => s.title);
    expect(titles.indexOf("Couplings")).toBe(titles.indexOf("Springs") + 1);
    expect(sections.find((s) => s.kind === "couplings")!.names).toEqual(couplings.map((c) => c.name));
    // a run with none keeps the section, empty (its count 0)
    expect(columnSections(trainRun, []).find((s) => s.kind === "couplings")!.names).toEqual([]);
  });

  it("colours each row in the theme's brass, the viewer's (the scene gives a coupling none)", () => {
    for (const p of Object.values(PALETTES)) {
      const c = columnColours({ bodies: [], cables: [] }, [], "tension", false, p, couplings);
      expect(c.couplings).toEqual(couplings.map(() => ({ colour: p.coupling, source: "viewer" })));
      // and its hovered mark stands off it (the lines' rule)
      expect(deltaE(springMarkColour(p, p.coupling), p.coupling)).toBeGreaterThanOrEqual(MIN_DELTA_E);
    }
  });
});

// rung U.7: the Couplings section is the springs' markup with the
// couplings' ids and title, so the two fold, count and list alike; rung U.9
// wrote it into index.html after the springs' (U.7 laid it from the script)
// and the page's titles name the couplings.
describe("index.html's Couplings section", () => {
  const html = readFileSync(path.resolve(__dirname, "..", "index.html"), "utf8");
  const section = (id: string, list: string) =>
    new RegExp(`<div class="section">\\s*<h3 class="section-title"><button id="${id}"[\\s\\S]*?<div id="${list}" class="section-body"><\\/div>\\s*<\\/div>`).exec(html);
  const springs = section("secSprings", "springList");
  const couplings = section("secCouplings", "couplingList");
  it("is index.html's Springs section, its ids and title the couplings', after it", () => {
    expect(springs, "index.html's Springs section found").not.toBeNull();
    expect(couplings, "index.html's Couplings section found").not.toBeNull();
    const asCouplings = springs![0]
      .replaceAll("secSprings", "secCouplings")
      .replaceAll("springList", "couplingList")
      .replaceAll("springCount", "couplingCount")
      .replace("<span>Springs</span>", "<span>Couplings</span>");
    expect(couplings![0]).toBe(asCouplings);
    expect(couplings!.index).toBeGreaterThan(springs!.index);
    expect(html.match(/id="couplingList"/g)).toHaveLength(1);
  });
  it("and the page's titles name the couplings", () => {
    // rung AH.1: the page's own (it may not change the page), main.ts
    // setting the module's, which add the stops, over them
    expect(html).toContain(`<h2 id="componentsTitle" title="${PAGE_COMPONENTS_TITLE}">`);
    expect(html).toContain(`title="${PAGE_COMPONENTS_ICON_TITLE}"`);
    // rung AN.11: and the loads after the stops
    expect(COMPONENTS_TITLE).toBe(PAGE_COMPONENTS_TITLE.replace(" and force laws", ", force laws, stops and loads"));
    expect(COMPONENTS_ICON_TITLE).toBe(`${PAGE_COMPONENTS_ICON_TITLE}, stops, loads`);
  });
});

// Rung W.7 (1.13.0): a pin and a slot are elements of one section, the
// spring's peer: `/api/nodes?pins=1` reports `pins` and `slots` (each only
// in a scene with one), and the column lists both in a Pins section after
// the Couplings (so after Springs), the pins' rows first; `slots` is a
// kind listed in another's section (LISTED_IN), so no kind is unlisted.
// The pins are the ladder's four-bar's (tests/cases/fourbar, read from
// there); e2e/components.spec.ts holds the same against the server's own
// answer.
describe("the pins and slots, a section after Springs (rung W.7)", () => {
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "fourbar", "scene.json"), "utf8"));
  const pins = (scene.pins as { name: string }[]).map((p) => ({ name: p.name }));
  const slots = [{ name: "slot" }];
  const run = { bodies: (scene.bodies as { name: string }[]).map((b) => ({ name: b.name })), cables: ((scene.cords ?? []) as { name: string }[]).map((c) => ({ name: c.name })) };
  const answers = [run, { cables: [], pins, slots }];

  it("the derivation finds both kinds and the column lists them: no kind unlisted", () => {
    const kinds = elementKinds(answers);
    expect(kinds.get("pins")).toEqual(pins.map((p) => p.name));
    expect(kinds.get("slots")).toEqual(["slot"]);
    expect(unlisted(kinds, carriers(answers))).toEqual([]);
    expect(listedIn("slots")).toBe("pins");
    expect(listedIn("pins")).toBeNull();
    expect(carriedBy("slots")).toBeNull();
    // a kind listed nowhere is still caught
    expect(unlisted(new Map([...kinds, ["dampers", ["d"]]]), carriers(answers))).toEqual(["dampers"]);
  });

  it("is a section after Springs and after the Couplings, a row a pin then a row a slot", () => {
    const sections = columnSections(run, [], [], [...pins, ...slots]);
    const titles = sections.map((s) => s.title);
    expect(titles.indexOf("Pins")).toBeGreaterThan(titles.indexOf("Springs"));
    expect(titles.indexOf("Pins")).toBe(titles.indexOf("Couplings") + 1);
    expect(sections.find((s) => s.kind === "pins")!.names).toEqual([...pins.map((p) => p.name), "slot"]);
    expect(columnSections(run, []).find((s) => s.kind === "pins")!.names).toEqual([]);
  });

  it("colours each row in the theme's pin colour, the viewer's (the scene gives a pin none), its hover mark standing off it", () => {
    for (const p of Object.values(PALETTES)) {
      const c = columnColours({ bodies: [], cables: [] }, [], "tension", false, p, [], pins);
      expect(c.pins).toEqual(pins.map(() => ({ colour: p.pin, source: "viewer" })));
      expect(deltaE(springMarkColour(p, p.pin), p.pin)).toBeGreaterThanOrEqual(MIN_DELTA_E);
    }
  });
});

describe("index.html's Pins section", () => {
  const html = readFileSync(path.resolve(__dirname, "..", "index.html"), "utf8");
  const section = (id: string, list: string) =>
    new RegExp(`<div class="section">\\s*<h3 class="section-title"><button id="${id}"[\\s\\S]*?<div id="${list}" class="section-body"><\\/div>\\s*<\\/div>`).exec(html);
  it("is index.html's Springs section, its ids and title the pins', after the Couplings'", () => {
    const springs = section("secSprings", "springList");
    const couplings = section("secCouplings", "couplingList");
    const pinsSec = section("secPins", "pinList");
    expect(pinsSec, "index.html's Pins section found").not.toBeNull();
    const asPins = springs![0].replaceAll("secSprings", "secPins").replaceAll("springList", "pinList").replaceAll("springCount", "pinCount").replace("<span>Springs</span>", "<span>Pins</span>");
    expect(pinsSec![0]).toBe(asPins);
    expect(pinsSec!.index).toBeGreaterThan(couplings!.index);
    expect(html.match(/id="pinList"/g)).toHaveLength(1);
    expect(COMPONENTS_TITLE).toContain("pins");
    expect(COMPONENTS_ICON_TITLE).toContain("pins");
  });
});

// Rung X.7 (1.14.0): a screw is carried by its body (its pitch line shown
// and hidden with the body's row, chosen as the body), a joint spring is a
// row in Springs after the point springs', the spring's peer.  The scenes
// are the ladder's lead screw and torsion lid (tests/cases/screw_lift
// and torsion_lid), their answers' shapes PROTOCOL.md's.
describe("a screw, carried by its body, and a joint spring, a row in Springs (rung X.7)", () => {
  const read = (name: string) => JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", name, "scene.json"), "utf8"));
  const lift = read("screw_lift");
  const lid = read("torsion_lid");
  const runOf = (sc: { bodies: { name: string; kind: string }[]; cords?: { name: string }[] }) => ({ bodies: sc.bodies.map((b) => ({ name: b.name })), cables: (sc.cords ?? []).map((c) => ({ name: c.name })) });
  const screws = (lift.bodies as { name: string; kind: string }[]).filter((b) => b.kind === "screw").map((b) => ({ name: b.name, index: 2 }));
  const jointSprings = (lid.springs as { name: string; joint: string }[]).map((s) => ({ name: s.name, body: s.joint }));

  it("the derivation finds both kinds and the column lists them: no kind unlisted", () => {
    const answers = [runOf(lift), { cables: [], screws }];
    const kinds = elementKinds(answers);
    expect(kinds.get("screws")).toEqual(["Nut"]);
    expect(carriedBy("screws")).toBe("bodies");
    expect(CARRIED.screws.field).toBe("name");
    expect(unlisted(kinds, carriers(answers))).toEqual([]);
    // a screw naming a body the answers do not list still fails the column
    const stray = [runOf(lift), { cables: [], screws: [{ name: "Gone", index: 9 }] }];
    expect(unlisted(elementKinds(stray), carriers(stray))).toEqual(["screws"]);
    const lidAnswers = [runOf(lid), { cables: [], joint_springs: jointSprings }];
    const lk = elementKinds(lidAnswers);
    expect(lk.get("joint_springs")).toEqual(["torsion"]);
    expect(listedIn("joint_springs")).toBe("springs");
    expect(carriedBy("joint_springs")).toBeNull();
    expect(unlisted(lk, carriers(lidAnswers))).toEqual([]);
  });

  it("lists a joint spring in Springs after the point springs, a row each", () => {
    const sections = columnSections(runOf(lid), [{ name: "hang" }], [], [], jointSprings);
    expect(sections.find((s) => s.kind === "springs")!.names).toEqual(["hang", "torsion"]);
    expect(sections.map((s) => s.kind)).toEqual([...COLUMN_KINDS]);
    // a screw is no row of its own: the bodies' section lists its body once
    const ls = columnSections(runOf(lift), []);
    expect(ls.find((s) => s.kind === "bodies")!.names.filter((n) => n === "Nut")).toHaveLength(1);
  });

  it("colours a joint spring's row by its moment in a run, its scene colour or the spring magenta in a scene alone", () => {
    for (const p of Object.values(PALETTES)) {
      const inRun = columnColours({ bodies: [], cables: [] }, [{ color: null }], "tension", false, p, [], [], [{ color: null }, { color: "#AABBCC" }]);
      expect(inRun.springs).toEqual([{ colour: p.spring, source: "viewer" }, { colour: null, source: "moment" }, { colour: null, source: "moment" }]);
      const alone = columnColours({ bodies: [], cables: [] }, [], "tension", true, p, [], [], [{ color: null }, { color: "#AABBCC" }]);
      expect(alone.springs).toEqual([{ colour: p.spring, source: "viewer" }, { colour: "#aabbcc", source: "scene" }]);
    }
  });
});

// Rung Y.8 (1.15.0): a contact is an element of its own, the spring's
// peer: `/api/nodes?contacts=1` reports `contacts` (`[]` in a scene with
// none), and the column lists it in a Contacts section after the Pins, a
// row each, coloured by its normal force on the cords' ramp.  The contact
// is the ladder's latch's (tests/cases/contact_latch, read from there);
// e2e/components.spec.ts holds the same against the server's own answer.
describe("the contacts, a section after the Pins (rung Y.8)", () => {
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "contact_latch", "scene.json"), "utf8"));
  const contacts = (scene.contacts as { name: string }[]).map((c) => ({ name: c.name }));
  const run = { bodies: (scene.bodies as { name: string }[]).map((b) => ({ name: b.name })), cables: ((scene.cords ?? []) as { name: string }[]).map((c) => ({ name: c.name })) };
  const answers = [run, { cables: [], contacts }];

  it("the derivation finds the kind and the column lists it: no kind unlisted", () => {
    const kinds = elementKinds(answers);
    expect(kinds.get("contacts")).toEqual(["nose_on_tooth"]);
    expect(unlisted(kinds, carriers(answers))).toEqual([]);
    expect(listedIn("contacts")).toBeNull();
    expect(carriedBy("contacts")).toBeNull();
    // a scene with none still reports the kind, an empty section
    expect(unlisted(elementKinds([run, { cables: [], contacts: [] }]))).toEqual([]);
  });

  it("is a section after the Pins, a row a contact in the server's order", () => {
    const sections = columnSections(run, [], [], [], [], contacts);
    const titles = sections.map((s) => s.title);
    expect(titles.indexOf("Contacts")).toBe(titles.indexOf("Pins") + 1);
    expect(sections.find((s) => s.kind === "contacts")!.names).toEqual(["nose_on_tooth"]);
    expect(columnSections(run, []).find((s) => s.kind === "contacts")!.names).toEqual([]);
  });

  it("colours each row by its normal force (the ramp's, as a cord's tension), its words saying so", () => {
    for (const p of Object.values(PALETTES)) {
      const c = columnColours({ bodies: [], cables: [] }, [], "tension", false, p, [], [], [], contacts);
      expect(c.contacts).toEqual([{ colour: null, source: "normal" }]);
    }
  });
});

describe("index.html's Contacts section", () => {
  const html = readFileSync(path.resolve(__dirname, "..", "index.html"), "utf8");
  const section = (id: string, list: string) =>
    new RegExp(`<div class="section">\\s*<h3 class="section-title"><button id="${id}"[\\s\\S]*?<div id="${list}" class="section-body"><\\/div>\\s*<\\/div>`).exec(html);
  it("is index.html's Springs section, its ids and title the contacts', after the Pins'", () => {
    const springs = section("secSprings", "springList");
    const pins = section("secPins", "pinList");
    const sec = section("secContacts", "contactList");
    expect(sec, "index.html's Contacts section found").not.toBeNull();
    const as = springs![0].replaceAll("secSprings", "secContacts").replaceAll("springList", "contactList").replaceAll("springCount", "contactCount").replace("<span>Springs</span>", "<span>Contacts</span>");
    expect(sec![0]).toBe(as);
    expect(sec!.index).toBeGreaterThan(pins!.index);
    expect(html.match(/id="contactList"/g)).toHaveLength(1);
    expect(COMPONENTS_TITLE).toContain("contacts");
    expect(COMPONENTS_ICON_TITLE).toContain("contacts");
  });
});

// Rung Z.7 (1.16.0): a law is an element of its own, the contact's peer:
// `/api/nodes?laws=1` reports `laws` (`[]` in a scene with none), and the
// column lists it in a Laws section after the Contacts, a row each,
// coloured by its force on the cords' ramp in a run and in the coupling's
// colour in a scene alone.  The laws are the ladder's cam's and ratchet's
// (tests/cases/cam_lift and ratchet_clicks, read from there);
// e2e/components.spec.ts holds the same against the server's own answer.
describe("the laws, a section after the Contacts (rung Z.7)", () => {
  const read = (c: string) => JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", c, "scene.json"), "utf8"));
  for (const c of ["cam_lift", "ratchet_clicks"]) {
    const scene = read(c);
    const laws = (scene.laws as { name: string }[]).map((l) => ({ name: l.name }));
    const run = { bodies: (scene.bodies as { name: string }[]).map((b) => ({ name: b.name })), cables: ((scene.cords ?? []) as { name: string }[]).map((x) => ({ name: x.name })) };
    const answers = [run, { cables: [], contacts: [], laws }];

    it(`${c}: the derivation finds the kind and the column lists it: no kind unlisted`, () => {
      const kinds = elementKinds(answers);
      expect(kinds.get("laws")).toEqual(laws.map((l) => l.name));
      expect(unlisted(kinds, carriers(answers))).toEqual([]);
      expect(listedIn("laws")).toBeNull();
      expect(carriedBy("laws")).toBeNull();
      // a scene with none still reports the kind, an empty section
      expect(unlisted(elementKinds([run, { cables: [], laws: [] }]))).toEqual([]);
    });

    it(`${c}: is a section after the Contacts, a row a law in the server's order`, () => {
      const sections = columnSections(run, [], [], [], [], [], laws);
      const titles = sections.map((s) => s.title);
      expect(titles.indexOf("Laws")).toBe(titles.indexOf("Contacts") + 1);
      // rung AD.7: the Force laws after it (rung AH.1: and the Stops; rung
      // AN.11: the Loads last)
      expect(titles.at(-1)).toBe("Loads");
      expect(titles.indexOf("Force laws")).toBe(titles.indexOf("Laws") + 1);
      expect(sections.find((s) => s.kind === "laws")!.names).toEqual(laws.map((l) => l.name));
      expect(columnSections(run, []).find((s) => s.kind === "laws")!.names).toEqual([]);
    });
  }

  it("colours each row by its force in a run (the ramp's), the coupling's colour in a scene alone, its words saying so", () => {
    for (const p of Object.values(PALETTES)) {
      const inRun = columnColours({ bodies: [], cables: [] }, [], "tension", false, p, [], [], [], [], [{ name: "pawl" }]);
      expect(inRun.laws).toEqual([{ colour: null, source: "force" }]);
      expect(colourWords(inRun.laws[0]!)).toBe("coloured by its force");
      const alone = columnColours({ bodies: [], cables: [] }, [], "tension", true, p, [], [], [], [], [{ name: "pawl" }]);
      expect(alone.laws).toEqual([{ colour: p.coupling, source: "viewer" }]);
    }
  });
});

describe("index.html's Laws section", () => {
  const html = readFileSync(path.resolve(__dirname, "..", "index.html"), "utf8");
  const section = (id: string, list: string) =>
    new RegExp(`<div class="section">\\s*<h3 class="section-title"><button id="${id}"[\\s\\S]*?<div id="${list}" class="section-body"><\\/div>\\s*<\\/div>`).exec(html);
  it("is index.html's Springs section, its ids and title the laws', after the Contacts'", () => {
    const springs = section("secSprings", "springList");
    const contacts = section("secContacts", "contactList");
    const sec = section("secLaws", "lawList");
    expect(sec, "index.html's Laws section found").not.toBeNull();
    const as = springs![0].replaceAll("secSprings", "secLaws").replaceAll("springList", "lawList").replaceAll("springCount", "lawCount").replace("<span>Springs</span>", "<span>Laws</span>");
    expect(sec![0]).toBe(as);
    expect(sec!.index).toBeGreaterThan(contacts!.index);
    expect(html.match(/id="lawList"/g)).toHaveLength(1);
    expect(COMPONENTS_TITLE).toContain("laws");
    expect(COMPONENTS_ICON_TITLE).toContain("laws");
  });
});

// Rung AD.7 (1.20.0): a force law is an element of its own, the spring's
// peer: `/api/nodes?forces=1` reports `forces` (`[]` in a scene with none),
// and the column lists it in a Force laws section after the Laws (its title
// SECTION_TITLES', not its key's "Forces"), a row each in its kind's colour
// (the server's, `/api/nodes?forces=1&looks=1`; the palette's spring colour
// where it gives none).  The force laws are the ladder's magnet's, damper's
// and bumper's (tests/cases/magnet_latch, damper_terminal and
// bumper_settle, read from there); e2e/components.spec.ts holds the same
// against the server's own answer.
describe("the force laws, a section after the Laws (rung AD.7)", () => {
  const read = (c: string) => JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", c, "scene.json"), "utf8"));
  for (const c of ["magnet_latch", "damper_terminal", "bumper_settle"]) {
    const scene = read(c);
    const forces = (scene.forces as { name: string }[]).map((f) => ({ name: f.name }));
    const run = { bodies: (scene.bodies as { name: string }[]).map((b) => ({ name: b.name })), cables: ((scene.cords ?? []) as { name: string }[]).map((x) => ({ name: x.name })) };
    const answers = [run, { cables: [], laws: [], forces }];

    it(`${c}: the derivation finds the kind and the column lists it: no kind unlisted`, () => {
      const kinds = elementKinds(answers);
      expect(kinds.get("forces")).toEqual(forces.map((f) => f.name));
      expect(unlisted(kinds, carriers(answers))).toEqual([]);
      expect(listedIn("forces")).toBeNull();
      expect(carriedBy("forces")).toBeNull();
      expect(unlisted(elementKinds([run, { cables: [], forces: [] }]))).toEqual([]);
    });

    it(`${c}: is a section titled Force laws after the Laws, a row a force law in the server's order`, () => {
      const sections = columnSections(run, [], [], [], [], [], [], forces);
      const titles = sections.map((s) => s.title);
      expect(sectionTitle("forces")).toBe(SECTION_TITLES.forces);
      expect(titles.indexOf("Force laws")).toBe(titles.indexOf("Laws") + 1);
      expect(sections.find((s) => s.kind === "forces")!.names).toEqual(forces.map((f) => f.name));
      expect(columnSections(run, []).find((s) => s.kind === "forces")!.names).toEqual([]);
    });
  }

  it("colours each row by its kind's colour, the server's, in a run and a scene alone; the palette's spring colour without one", () => {
    for (const p of Object.values(PALETTES)) {
      for (const routeOnly of [false, true]) {
        const u = columnColours({ bodies: [], cables: [] }, [], "tension", routeOnly, p, [], [], [], [], [], [{ color: "#D0453A" }, { color: null }]);
        expect(u.forces).toEqual([
          { colour: "#d0453a", source: "kind" },
          { colour: p.spring, source: "viewer" },
        ]);
        expect(colourWords(u.forces[0]!)).toBe("colour #d0453a by its kind");
      }
    }
  });
});

describe("index.html's Force laws section", () => {
  const html = readFileSync(path.resolve(__dirname, "..", "index.html"), "utf8");
  const section = (id: string, list: string) =>
    new RegExp(`<div class="section">\\s*<h3 class="section-title"><button id="${id}"[\\s\\S]*?<div id="${list}" class="section-body"><\\/div>\\s*<\\/div>`).exec(html);
  it("is index.html's Springs section, its ids and title the force laws', after the Laws'", () => {
    const springs = section("secSprings", "springList");
    const laws = section("secLaws", "lawList");
    const sec = section("secForces", "forceList");
    expect(sec, "index.html's Force laws section found").not.toBeNull();
    const as = springs![0].replaceAll("secSprings", "secForces").replaceAll("springList", "forceList").replaceAll("springCount", "forceCount").replace("<span>Springs</span>", `<span>${SECTION_TITLES.forces}</span>`);
    expect(sec![0]).toBe(as);
    expect(sec!.index).toBeGreaterThan(laws!.index);
    expect(html.match(/id="forceList"/g)).toHaveLength(1);
    expect(COMPONENTS_TITLE).toContain("force laws");
    expect(COMPONENTS_ICON_TITLE).toContain("force laws");
  });
});

// The stops (rung AH.1, 1.23.0): the ladder's scenes with a stop, each as
// `/api/nodes?stops=1` names it (`A.fa|B.fb`, the run's name), cut to what
// the column reads.
describe("the stops, a section after the Force laws (rung AH.1)", () => {
  const read = (c: string) => JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", c, "scene.json"), "utf8"));
  for (const c of ["drawer_slide", "spring_stop", "magnet_latch"]) {
    const scene = read(c);
    const stops = (scene.stops as { body_a: string; face_a: string; body_b: string; face_b: string }[]).map((s) => ({ name: `${s.body_a}.${s.face_a}|${s.body_b}.${s.face_b}` }));
    const run = { bodies: (scene.bodies as { name: string }[]).map((b) => ({ name: b.name })), cables: ((scene.cords ?? []) as { name: string }[]).map((x) => ({ name: x.name })) };
    const answers = [run, { cables: [], forces: [], stops }];

    it(`${c}: the derivation finds the kind and the column lists it: no kind unlisted`, () => {
      const kinds = elementKinds(answers);
      expect(kinds.get("stops")).toEqual(stops.map((s) => s.name));
      expect(unlisted(kinds, carriers(answers))).toEqual([]);
      expect(listedIn("stops")).toBeNull();
      expect(carriedBy("stops")).toBeNull();
      expect(unlisted(elementKinds([run, { cables: [], stops: [] }]))).toEqual([]);
    });

    it(`${c}: is a section titled Stops after the Force laws, before the Loads, a row a stop in the server's order`, () => {
      const sections = columnSections(run, [], [], [], [], [], [], [], stops);
      const titles = sections.map((s) => s.title);
      expect(sectionTitle("stops")).toBe("Stops");
      expect(titles.indexOf("Stops")).toBe(titles.indexOf("Force laws") + 1);
      // rung AN.11: the Loads after it, the last
      expect(titles.indexOf("Loads")).toBe(titles.indexOf("Stops") + 1);
      expect(titles.at(-1)).toBe("Loads");
      expect(sections.find((s) => s.kind === "stops")!.names).toEqual(stops.map((s) => s.name));
      expect(columnSections(run, []).find((s) => s.kind === "stops")!.names).toEqual([]);
    });
  }

  it("colours each row by its force in a run (the ramp's), the route's grey in a scene alone, its words saying so", () => {
    for (const p of Object.values(PALETTES)) {
      const run = columnColours({ bodies: [], cables: [] }, [], "tension", false, p, [], [], [], [], [], [], [{}, {}]);
      expect(run.stops).toEqual([
        { colour: null, source: "force" },
        { colour: null, source: "force" },
      ]);
      expect(colourWords(run.stops[0]!)).toBe("coloured by its force");
      const alone = columnColours({ bodies: [], cables: [] }, [], "tension", true, p, [], [], [], [], [], [], [{}]);
      expect(alone.stops).toEqual([{ colour: p.route, source: "viewer" }]);
      expect(colourWords(alone.stops[0]!)).toBe(`colour ${p.route}, the viewer's (the scene gives it none)`);
    }
  });
});

// Rung AN.11, attempt 4 (its verifier's defect 2: the stop's peer
// surfaces): the loads a section of the column, after the Stops, the last;
// derived from the server's own answer (src/fixtures/loads.json), each row
// in the scene's colour or the loads' own, so its swatch carries a picker.
describe("the loads, a section after the Stops (rung AN.11)", () => {
  const nd = JSON.parse(readFileSync(path.resolve(__dirname, "fixtures", "loads.json"), "utf8")) as { loads: { name: string; color?: string | null }[] };
  const run = { bodies: [{ name: "Drum" }, { name: "Weight" }], cables: [{ name: "cord" }] };
  const answers = [run, { cables: [], loads: nd.loads }];

  it("the derivation finds the kind and the column lists it: no kind unlisted", () => {
    const kinds = elementKinds(answers);
    expect(kinds.get("loads")).toEqual(["load 1", "load 2"]);
    expect(unlisted(kinds, carriers(answers))).toEqual([]);
    expect(listedIn("loads")).toBeNull();
    expect(carriedBy("loads")).toBeNull();
  });

  it("is a section titled Loads after the Stops, the last, a row a load in the server's order", () => {
    const sections = columnSections(run, [], [], [], [], [], [], [], [], nd.loads);
    const titles = sections.map((s) => s.title);
    expect(sectionTitle("loads")).toBe("Loads");
    expect(titles.indexOf("Loads")).toBe(titles.indexOf("Stops") + 1);
    expect(titles.at(-1)).toBe("Loads");
    expect(sections.find((s) => s.kind === "loads")!.names).toEqual(["load 1", "load 2"]);
    expect(columnSections(run, []).find((s) => s.kind === "loads")!.names).toEqual([]);
  });

  it("colours each row by the scene's colour, else the loads' own, in a run and a scene alone", () => {
    for (const p of Object.values(PALETTES)) {
      for (const routeOnly of [true, false]) {
        const uses = columnColours({ bodies: [], cables: [] }, [], "tension", routeOnly, p, [], [], [], [], [], [], [], nd.loads).loads;
        expect(uses).toEqual([
          { colour: p.axes.g, source: "viewer" },
          { colour: "#2a9d8f", source: "scene" },
        ]);
        expect(colourWords(uses[1]!)).toBe("colour #2a9d8f from the scene");
      }
    }
  });
});

describe("the Stops section's markup, laid by main.ts (rung AH.1)", () => {
  const html = readFileSync(path.resolve(__dirname, "..", "index.html"), "utf8");
  const section = (id: string, list: string) =>
    new RegExp(`<div class="section">\\s*<h3 class="section-title"><button id="${id}"[\\s\\S]*?<div id="${list}" class="section-body"><\\/div>\\s*<\\/div>`).exec(html);
  it("is index.html's Springs section, its ids and title the stops', laid after the Force laws'", () => {
    const springs = section("secSprings", "springList");
    expect(section("secForces", "forceList"), "the Force laws' section it follows").not.toBeNull();
    // the page's markup with its whitespace between tags taken out, the
    // module's written without it
    const as = springs![0].replaceAll("secSprings", "secStops").replaceAll("springList", "stopList").replaceAll("springCount", "stopCount").replace("<span>Springs</span>", "<span>Stops</span>").replace(/>\s+</g, "><");
    expect(stopSectionHtml()).toBe(as);
    // not in the page (the rung may not change it): main.ts lays it once
    expect(html).not.toContain('id="stopList"');
    expect(COMPONENTS_TITLE).toContain("stops");
    expect(COMPONENTS_ICON_TITLE).toContain("stops");
  });
});

// A belt (rung AB.7, 1.18.0): the ladder's belt_slip as the server answers
// it (`/api/run`'s cables, each `closed: true` after its `tension_max`;
// `/api/nodes`' cords, each `closed: true` after its `nodes`), cut to what
// the column reads.  Its peer is the cable: a row in Cables, no kind of its
// own.
describe("a belt's row (AB.7)", () => {
  const wrap = (body: string, body_index: number, radius: number, teeth?: boolean): NodeInfo => ({ type: "wrap", body, body_index, point: [0, 0, 0], axis: [0, 1, 0], e1: [1, 0, 0], radius, turns: 0, ...(teeth ? { teeth } : {}) });
  const beltRun = {
    bodies: ["Frame", "SmallHold", "LargeHold", "SmallSlip", "LargeSlip"].map((name) => ({ name })),
    cables: [
      { index: 0, name: "hold", diameter: 0.001, route: null, start: 0, end: 7, points: 7, break_load: null, safety_factor: null, tension_max: 13.85, closed: true },
      { index: 1, name: "slip", diameter: 0.001, route: null, start: 7, end: 14, points: 7, break_load: null, safety_factor: null, tension_max: 13.92, closed: true },
    ],
  };
  const beltNodes = {
    cables: [
      { name: "hold", diameter: 0.001, nodes: [wrap("SmallHold", 1, 0.01), wrap("LargeHold", 2, 0.025)], closed: true },
      { name: "slip", diameter: 0.001, nodes: [wrap("SmallSlip", 3, 0.01), wrap("LargeSlip", 4, 0.025)], closed: true },
    ],
    springs: [],
  };
  it("is a cable's row: listed in Cables by name, no kind of its own, none unlisted", () => {
    const kinds = elementKinds([beltRun, beltNodes]);
    expect([...kinds.keys()]).toEqual(["bodies", "cables", "springs"]);
    expect(unlisted(kinds)).toEqual([]);
    const sections = columnSections(beltRun, []);
    expect(sections.find((x) => x.kind === "cables")!.names).toEqual(["hold", "slip"]);
  });
  it("says it is a belt: beside its name, and in its title its pulleys and that it has no end", () => {
    expect(beltWords(beltRun.cables[1]!, beltNodes.cables[1]!.nodes)).toEqual({ detail: "belt", title: "a belt: a closed cord over 2 pulleys, SmallSlip and LargeSlip, with no end" });
    // a toothed pulley named (a timing belt's: no slip there), and a via
    const toothed = [wrap("Motor", 1, 0.006, true), wrap("Idler", 2, 0.006), { type: "via", body: "Guide", body_index: 3, point: [0, 0, 0] } as NodeInfo, wrap("Table", 4, 0.03, true)];
    expect(beltWords({ closed: true }, toothed).title).toBe("a belt: a closed cord over 3 pulleys, Motor, Idler and Table and 1 via, toothed on Motor and Table (no slip there), with no end");
    // its route not known (a sketch): still a belt
    expect(beltWords({ closed: true }, null)).toEqual({ detail: "belt", title: "a belt: a closed cord, with no end" });
  });
  it("says nothing of an open cord", () => {
    expect(beltWords({}, beltNodes.cables[0]!.nodes)).toEqual({ detail: "", title: "" });
    expect(beltWords({ closed: false }, null)).toEqual({ detail: "", title: "" });
    expect(beltWords(run.cables[0]!, null)).toEqual({ detail: "", title: "" });
  });
});

// Rung AC.9 (1.19.0): a joint of more than one coordinate's mark is carried
// by its body's row, as a screw's pitch line is: the row's box shows and
// hides it, and the row's title says what the joint is and how it is
// drawn.  A free body is drawn as itself, so its row carries no mark.  The
// bodies are the scene crate's fixture of every kind (crates/scene/tests/
// fixtures/joints_scene.json), each `joint` as `/api/run` gives it.
describe("a joint's mark carried by its body's row (rung AC.9)", () => {
  const scene = JSON.parse(readFileSync(path.resolve(__dirname, "..", "..", "crates", "scene", "tests", "fixtures", "joints_scene.json"), "utf8"));
  const COORDS: Record<string, string[]> = { ball: ["rx", "ry", "rz"], cylindrical: ["turn", "travel"], universal: ["a", "b"], free: ["x", "y", "z", "rx", "ry", "rz"] };
  const bodies = (scene.bodies as Record<string, any>[]).map((b) => (COORDS[b.kind] ? { name: b.name, joint: { kind: b.kind, coords: COORDS[b.kind], point: b.point ?? null, axis: b.kind === "cylindrical" ? b.axis : null, axis_a: b.axis_a ?? null, axis_b: b.axis_b ?? null } } : { name: b.name }));
  const index = (n: string): number => bodies.findIndex((b) => b.name === n);

  it("lists the rows carrying a mark: the ball's, the cylindrical's and the universal's, not the free body's, the hinge's or the fixed one's", () => {
    expect(jointRows(bodies)).toEqual([index("Cross"), index("Socket"), index("Shaft")]);
  });
  it("shows a mark with its body's row and hides it with it", () => {
    const row = index("Socket");
    const visible: (boolean | undefined)[] = bodies.map(() => true);
    expect(jointMarkShown(row, visible)).toBe(true);
    visible[row] = false;
    expect(jointMarkShown(row, visible)).toBe(false);
    // another body's box leaves it as it was
    visible[row] = true;
    visible[index("Cross")] = false;
    expect(jointMarkShown(row, visible)).toBe(true);
    // a row not yet drawn (no box set) shows it
    expect(jointMarkShown(row, [])).toBe(true);
  });
  it("says on its row what the joint is and how it is drawn", () => {
    expect(jointRowWords(jointOf(bodies[index("Cross")])!)).toBe("universal joint: a about (0 0 1), b about (1 0 0), through (0 0 0.1); drawn as its cross at the point, shown and hidden with the body");
    expect(jointRowWords(jointOf(bodies[index("Socket")])!)).toBe("ball joint: turns every way about (0.1 0 0.1) (rx ry rz, its turn's rotation vector); drawn as its socket at the point, shown and hidden with the body");
    expect(jointRowWords(jointOf(bodies[index("Shaft")])!)).toBe("cylindrical joint: turns about and travels along (0 1 0); drawn as the slide's rail and the hinge's ring on its axis, shown and hidden with the body");
    expect(jointRowWords(jointOf(bodies[index("Part")])!)).toContain("drawn as the body alone, no joint mark");
  });
});
