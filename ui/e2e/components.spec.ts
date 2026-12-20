// The side column's parity with the server (rung F.5, 1.7.0; the goal's
// test (a)): for every kind of element the server reports for a run, the
// column "Components" has its section, with a count and one row per
// element, by name, in the server's order.
//
// The kinds are derived from the server's answers, never typed: every
// top-level array of named objects in `/api/run` (its `bodies` and
// `cables`) and in `/api/nodes?springs=1` (its `cables` again and its
// `springs`), in order of first appearance.  A kind the server grows (a
// damper, a torsion spring) fails here until the column lists it: 1.6.0
// drew a spring and named it on hover, but listed it nowhere, and nothing
// failed (the goal's "Why it was missed").  A section is found by its
// title, the kind's key with its first letter raised ("springs":
// "Springs").  `ui/src/components.test.ts` holds the same rule over the
// column's pure builder.
//
// Since rung F.9 each row also names its colour where it names its kind
// (the swatch's words and the name's title), the colours derived from the
// server's `looks=1` answers and the theme's palette.
//
// Rung J.7 (1.9.0): `/api/nodes?twists=1` reports the twisted segments, a
// list of named objects, so the derivation finds a kind `twists`; a twisted
// segment is carried by its cord (components.ts CARRIED), so it is listed
// through its cord's row, never in a section of its own: every one names a
// cord the Cables section lists, and that row says it carries one.  Its
// tube is hidden and shown with its cord's box (not drawn, not picked).
// On the ladder's stroke (tests/cases/twist_stroke/scene.json), run.
//
// Rung U.7 (1.12.0): `/api/nodes?couplings=1` reports the couplings, a
// list of named objects, the spring's peer: a kind with a section of its
// own after Springs, a row a coupling with show and hide, the hover tied
// both ways.  On the ladder's gear train
// (tests/cases/coupling_train/scene.json), run.
//
// Rung W.7 (1.13.0): `/api/nodes?pins=1` reports the pins and the slots,
// two lists of named objects (each only in a scene with one), the
// spring's peer: one Pins section after the Couplings (so after Springs),
// the pins' rows then the slots' (`slots` a kind listed in the pins'
// section, components.ts LISTED_IN), a row each with show and hide, the
// hover tied both ways.  On the ladder's four-bar
// (tests/cases/fourbar/scene.json), run, and the slotted crank
// (support.ts slottedCrank) as a scene alone.
//
// Rung X.7 (1.14.0): `/api/nodes?screws=1&joint_springs=1` reports the
// screws, named by each one's body, and the joint springs.  A screw is
// carried by its body (components.ts CARRIED, the field `name`): no
// section of its own, its body's row shows and hides its pitch line.  A
// joint spring is the spring's peer, listed in Springs after the point
// springs (LISTED_IN), a row each with show and hide, the hover tied both
// ways.  On the ladder's lead screw and torsion lid
// (tests/cases/screw_lift and torsion_lid), run.
//
// Rung Y.8 (1.15.0): `/api/nodes?contacts=1` reports the contacts, a list
// of named objects (`contacts: []` in every answer for a scene or run with
// none, an empty kind: an empty Contacts section counting 0), the spring's
// peer: one Contacts section after the Pins, a row each with show and
// hide, the hover tied both ways (the row marks the contact's mark and
// outlines its two patches; the mark, drawn only while the contact is
// closed, marks its row), a click on its name choosing it.  On the
// ladder's latch (tests/cases/contact_latch/scene.json), run.
//
// Rung Z.7 (1.16.0): `/api/nodes?laws=1` reports the laws, a list of named
// objects (`laws: []` in every answer for a scene or run with none, an
// empty Laws section counting 0), the contact's peer: one Laws section
// after the Contacts, a row each with show and hide, the hover tied both
// ways (the row marks the law's profile and point; the pointer on its
// follower's point marks its row), a click on its name choosing it.  On
// the ladder's ratchet (tests/cases/ratchet_clicks/scene.json), run.
//
// Rung AB.7 (1.18.0): a belt, a closed cord, is a cable: `/api/run` lists
// it in `cables` (its `closed: true` beside), and no answer names a kind
// of its own, so it is a row in Cables, its detail "belt", its title its
// pulleys and that it has no end, shown and hidden by its box as a cable
// is (its line not drawn, not picked).  On the ladder's belt_slip
// (tests/cases/belt_slip/scene.json), run.
//
// Rung AC.9 (1.19.0): a joint of more than one coordinate's mark is
// carried by its body's row, as a screw's pitch line is (components.ts
// jointRows, jointMarkShown): the body's box shows and hides it, its title
// says what the joint is and how it is drawn, and a click on the mark
// chooses the body.  On the ladder's gimbal (a universal: its cross) and
// conical pendulum (a ball: its socket), run.
//
// The root holds the spring fixture (fixtures/spring.json: two springs) as
// a scene alone and run, and the shipped faults example run (cords, no
// spring: its Springs section counts 0), and the colour fixture run
// (fixtures/colour.json, rung F.9: each kind coloured and not).
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, slottedCrank, startServer, type Server, shoot, shippedScene } from "./support";
import { PALETTES, colourWords, type ColourUse } from "../src/theme";
// the kinds the column lists through another's rows (rung J.7), read from
// the module that lists them
import { CARRIED, carriedBy, listedIn, sectionTitle } from "../src/components";
import { FIBRE_DARK, FIBRE_LIGHT, fibreColour } from "../src/twist";

const SHOTS = path.join(OUT, "components");
const SPRING = path.join(REPO, "ui", "e2e", "fixtures", "spring.json");
/** The shipped faults scene, packed from its source (support.ts `shippedScene`). */
const FAULTS = (): string => shippedScene("faults");
const COLOUR = path.join(REPO, "ui", "e2e", "fixtures", "colour.json");
const TWIST = path.join(REPO, "tests", "cases", "twist_stroke", "scene.json");
/** Rung K.8: the ladder's bunch, three sleeves over runners. */
const SLEEVE = path.join(REPO, "tests", "cases", "sleeve_bunch", "scene.json");
/** Rung U.7: the ladder's gear train, two couplings over three gears. */
const TRAIN = path.join(REPO, "tests", "cases", "coupling_train", "scene.json");
/** Rung W.7: the ladder's four-bar, one pin closing its loop. */
const FOURBAR = path.join(REPO, "tests", "cases", "fourbar", "scene.json");
/** Rung X.7: the ladder's lead screw and its torsion lid. */
const LIFT = path.join(REPO, "tests", "cases", "screw_lift", "scene.json");
const LID = path.join(REPO, "tests", "cases", "torsion_lid", "scene.json");
/** Rung Y.8: the ladder's latch, one contact closed from its first step. */
const LATCH = path.join(REPO, "tests", "cases", "contact_latch", "scene.json");
/** Rung Z.7: the ladder's ratchet, one law (a sawtooth of period 30
 *  degrees), the pawl clicking over its teeth. */
const RATCHET = path.join(REPO, "tests", "cases", "ratchet_clicks", "scene.json");
/** Rung AD.7: the ladder's magnet latch, one force law (a magnet) holding
 *  a door until a rising load pulls it off. */
const MAGNET = path.join(REPO, "tests", "cases", "magnet_latch", "scene.json");
/** Rung AB.7: the ladder's belt_slip, two belts of two pulleys each. */
const BELT = path.join(REPO, "tests", "cases", "belt_slip", "scene.json");

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { scene: "", run: "", faults: "", colour: "", twist: "", sleeve: "", train: "", fourbar: "", slot: "", lift: "", lid: "", latch: "", ratchet: "", belt: "", gimbal: "", conical: "", magnet: "" };
/** Rung Y.8: the latch run's frames, as the server lists them. */
let latchFrames = 0;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-components-"));
  for (const d of ["alone", "run", "faults", "colour", "twist", "sleeve", "train", "fourbar", "slot", "lift", "lid", "latch", "ratchet", "belt", "gimbal", "conical", "magnet"]) fs.mkdirSync(path.join(tmp, d));
  // rung X.7: the lead screw and the lid, run (--no-check: no mesh);
  // rung Y.8: and the latch (--no-check: its bodies carry no mesh)
  for (const [d, from] of [
    ["lift", LIFT],
    ["lid", LID],
    ["latch", LATCH],
    // rung Z.7: and the ratchet (--no-check: no mesh)
    ["ratchet", RATCHET],
    // rung AB.7: and the belts (--no-check: no mesh)
    ["belt", BELT],
    // rung AC.9: and the gimbal and the conical pendulum (--no-check: no mesh)
    ["gimbal", path.join(REPO, "tests", "cases", "gimbal", "scene.json")],
    ["conical", path.join(REPO, "tests", "cases", "conical_pendulum", "scene.json")],
    // rung AD.7: and the magnet latch (--no-check: no mesh)
    ["magnet", MAGNET],
  ] as const) {
    fs.copyFileSync(from, path.join(tmp, d, "scene.json"));
    try {
      execFileSync(BINARY, ["run", path.join(tmp, d, "scene.json"), "--no-check"], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
  }
  fs.copyFileSync(FOURBAR, path.join(tmp, "fourbar", "scene.json"));
  try {
    // --no-check: the ladder's links carry no mesh
    execFileSync(BINARY, ["run", path.join(tmp, "fourbar", "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  // the slotted crank as a scene alone (its slot listed beside the pins)
  fs.writeFileSync(path.join(tmp, "slot", "scene.json"), slottedCrank());
  fs.copyFileSync(TRAIN, path.join(tmp, "train", "scene.json"));
  try {
    // --no-check: the ladder's gears carry no mesh
    execFileSync(BINARY, ["run", path.join(tmp, "train", "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  fs.copyFileSync(SLEEVE, path.join(tmp, "sleeve", "scene.json"));
  try {
    // --no-check: the ladder's cores carry guides and no mesh, which the
    // start checks refuse (rung K.4, docs/examples.md)
    execFileSync(BINARY, ["run", path.join(tmp, "sleeve", "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  fs.copyFileSync(TWIST, path.join(tmp, "twist", "scene.json"));
  execFileSync(BINARY, ["run", path.join(tmp, "twist", "scene.json")], { stdio: "ignore" });
  fs.copyFileSync(COLOUR, path.join(tmp, "colour", "scene.json"));
  execFileSync(BINARY, ["run", path.join(tmp, "colour", "scene.json")], { stdio: "ignore" });
  fs.copyFileSync(SPRING, path.join(tmp, "alone", "scene.json"));
  fs.copyFileSync(SPRING, path.join(tmp, "run", "scene.json"));
  fs.copyFileSync(FAULTS(), path.join(tmp, "faults", "faults.iscene"));
  execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json")], { stdio: "ignore" });
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "faults", "faults.iscene")], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string; frames: number }[] };
  ids.scene = list.runs.find((r) => r.path.startsWith("alone/"))?.id ?? "";
  ids.run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  ids.faults = list.runs.find((r) => r.path.startsWith("faults/") && r.kind !== "scene")?.id ?? "";
  ids.colour = list.runs.find((r) => r.path.startsWith("colour/") && r.kind !== "scene")?.id ?? "";
  ids.twist = list.runs.find((r) => r.path.startsWith("twist/") && r.kind !== "scene")?.id ?? "";
  ids.sleeve = list.runs.find((r) => r.path.startsWith("sleeve/") && r.kind !== "scene")?.id ?? "";
  ids.train = list.runs.find((r) => r.path.startsWith("train/") && r.kind !== "scene")?.id ?? "";
  ids.fourbar = list.runs.find((r) => r.path.startsWith("fourbar/") && r.kind !== "scene")?.id ?? "";
  ids.slot = list.runs.find((r) => r.path.startsWith("slot/"))?.id ?? "";
  ids.lift = list.runs.find((r) => r.path.startsWith("lift/") && r.kind !== "scene")?.id ?? "";
  ids.lid = list.runs.find((r) => r.path.startsWith("lid/") && r.kind !== "scene")?.id ?? "";
  const lr = list.runs.find((r) => r.path.startsWith("latch/") && r.kind !== "scene");
  ids.latch = lr?.id ?? "";
  latchFrames = lr?.frames ?? 0;
  ids.ratchet = list.runs.find((r) => r.path.startsWith("ratchet/") && r.kind !== "scene")?.id ?? "";
  ids.belt = list.runs.find((r) => r.path.startsWith("belt/") && r.kind !== "scene")?.id ?? "";
  ids.gimbal = list.runs.find((r) => r.path.startsWith("gimbal/") && r.kind !== "scene")?.id ?? "";
  ids.conical = list.runs.find((r) => r.path.startsWith("conical/") && r.kind !== "scene")?.id ?? "";
  ids.magnet = list.runs.find((r) => r.path.startsWith("magnet/") && r.kind !== "scene")?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  expect(latchFrames, "the latch run's frames").toBeGreaterThan(2);
  fs.mkdirSync(SHOTS, { recursive: true });
});

// Rung K.8 (1.10.0): a sleeve's runners are carried by its cord too.  On
// the ladder's bunch, the rough sleeve's row: its detail "sleeve", its
// title counting its runners; its box hides the whole cord, its line, its
// tubes and its runners' collars, the other sleeves' kept; a runner under
// the pointer chooses its cord; ticked again, all drawn as before.  At 1400
// x 900 and 360 x 740, screenshots in both themes.
for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a sleeve's runners are hidden and shown with their cord's row, the whole cord, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.page.goto(`${server.url}?run=${encodeURIComponent(ids.sleeve)}`);
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
    await p.page.waitForTimeout(300);
    const lay = await p.ev<any>("window.__involve.layout()");
    if (!lay.panels.bodies) await p.ev(`window.__involve.togglePanel("bodies")`);
    type R = { drawn: { runners: { cable: number; place: number[] | null; centre: number[] | null }[]; vertices: number }; info: { cable_index: number; guide: { name: string } }[] };
    const rn = (): Promise<R> => p.ev("window.__involve.runners()");
    const tw = (): Promise<{ drawn: { axis: number[][] | null }[]; info: { cable_index: number }[] }> => p.ev("window.__involve.twists()");
    const j = 0;
    const row = `#cableList .component-item:nth-child(${j + 1})`;
    const r0 = await rn();
    const mine = r0.info.map((x, k) => ({ x, k })).filter((y) => y.x.cable_index === j).map((y) => y.k);
    expect(mine.length, "the rough sleeve's runners").toBeGreaterThan(0);
    expect(r0.drawn.runners.every((d) => d.place !== null), "every runner drawn").toBe(true);
    const name = p.page.locator(`${row} .component-name`);
    expect(await name.locator(".component-kind").textContent(), "the row's detail says it is a sleeve").toContain("sleeve");
    const title = (await name.getAttribute("title")) ?? "";
    expect(title).toContain(`${mine.length} runners on `);
    expect(title).toContain(`'s guide ${r0.info[mine[0]!]!.guide.name}, laid at `);
    await p.shot(`sleeve-row-${w}`);
    // a runner under the pointer chooses its cord (at 1400 the column
    // leaves the view beside it)
    const c = r0.drawn.runners[mine[mine.length - 1]!]!.centre!;
    if (w === 1400) {
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${c.join(", ")})`);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.runner, "the runner under the pointer").toBe(mine[mine.length - 1]);
      expect(pick.chooses, "and it chooses its cord").toEqual({ kind: "cable", index: j });
    }
    // its cord's box hides the whole cord: line, tubes, runners
    await p.page.click(`${row} input[type=checkbox]`);
    const r1 = await rn();
    const t1 = await tw();
    expect(await p.ev<boolean>(`window.__involve.viewer.cableVisible[${j}]`)).toBe(false);
    for (const k of mine) expect(r1.drawn.runners[k]!.place, `runner ${k} hidden with its cord`).toBeNull();
    t1.info.forEach((t, k) => expect(t1.drawn[k]!.axis === null, `tube ${k}`).toBe(t.cable_index === j));
    r1.drawn.runners.forEach((d, k) => expect(d.place === null, `runner ${k}`).toBe(r1.info[k]!.cable_index === j));
    expect(r1.drawn.vertices, "the other sleeves' collars kept").toBeLessThan(r0.drawn.vertices);
    expect(r1.drawn.vertices).toBeGreaterThan(0);
    if (w === 1400) {
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${c.join(", ")})`);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.runner, "not picked while hidden").toBeNull();
    }
    await p.shot(`sleeve-hidden-${w}`);
    // and shows it again, as it was
    await p.page.click(`${row} input[type=checkbox]`);
    const r2 = await rn();
    expect(r2.drawn.vertices).toBe(r0.drawn.vertices);
    expect(r2.drawn.runners.map((d) => d.place)).toEqual(r0.drawn.runners.map((d) => d.place));
    console.log(`${w} x ${h}: the collars ${r0.drawn.vertices} vertices shown, ${r1.drawn.vertices} with the rough sleeve hidden, ${r2.drawn.vertices} shown again; its row "${title}"`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser, opts: BrowserContextOptions = {}): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 900 }, ...opts });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  /** The run opened, at a frame when given (rung Y.8: the latch's contact
   *  is drawn only at a frame where it is closed). */
  async open(id: string, frame?: number): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}${frame === undefined ? "" : `&frame=${frame}`}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    const s = await this.ev<any>("window.__involve.state()");
    expect(s.error).toBeNull();
    const lay = await this.ev<any>("window.__involve.layout()");
    if (!lay.panels.bodies) await this.ev(`window.__involve.togglePanel("bodies")`);
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  /** The column's sections as the page shows them: each one's title, the
   *  count in its head, and its rows' names (a row's name is the first
   *  text of its `.component-name`, before the detail's span). */
  column(): Promise<{ title: string; count: string; names: string[] }[]> {
    return this.ev(`[...document.querySelectorAll("#componentsBody .section")].map((s) => ({
      title: s.querySelector(".section-head > span:not(.section-count)")?.textContent ?? "",
      count: s.querySelector(".section-count")?.textContent ?? "",
      names: [...s.querySelectorAll(".section-body .component-item .component-name")].map((n) => (n.firstChild?.textContent ?? "").trim()),
    }))`);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** The kinds of element the server reports for a run, from its own
 *  answers: every top-level array whose items are objects with a string
 *  `name`, keyed by the field, its names in order; a key met twice (the
 *  cords, in both answers) is kept from its first answer, and the two
 *  must agree. */
function kindsOf(answers: Record<string, unknown>[]): Map<string, string[]> {
  const kinds = new Map<string, string[]>();
  for (const a of answers) {
    for (const [key, v] of Object.entries(a)) {
      if (!Array.isArray(v) || !v.every((x) => x !== null && typeof x === "object" && typeof (x as { name?: unknown }).name === "string")) continue;
      const names = v.map((x) => (x as { name: string }).name);
      const was = kinds.get(key);
      if (was) expect(names, `${key}: the two answers agree`).toEqual(was);
      else kinds.set(key, names);
    }
  }
  return kinds;
}

// the section's title as the column gives it: its key's first letter raised,
// or its own (rung AD.7: `forces`, "Force laws"; components.ts SECTION_TITLES)
const title = (kind: string): string => sectionTitle(kind);

for (const which of ["scene", "run", "faults", "colour", "twist", "train", "fourbar", "slot", "lift", "lid", "latch", "ratchet", "belt", "magnet"] as const) {
  test(`the column lists every kind the server reports, a row an element: ${which}`, async ({ browser }) => {
    const id = ids[which];
    const q = `run=${encodeURIComponent(id)}`;
    const run = (await (await fetch(`${server.url}api/run?${q}`)).json()) as Record<string, unknown>;
    // rung J.7: with the twisted segments (`twists=1`), a kind of its own
    // in the answers, carried by the cords
    // rung U.7: and the couplings (`couplings=1`), a kind of their own
    // rung W.7: and the pins and slots (`pins=1`), each only in a scene with one
    // rung X.7: and the screws and joint springs, each only in a scene with one
    // rung Y.8: and the contacts (`contacts=1`), in every answer (none or some)
    // rung Z.7: and the laws (`laws=1`), in every answer (none or some)
    // rung AD.7: and the force laws (`forces=1`), in every answer (none or some)
    // rung AH.1: and the stops (`stops=1`), in every answer (none or some)
    const nodes = (await (await fetch(`${server.url}api/nodes?${q}&bends=1&springs=1&twists=1&couplings=1&pins=1&screws=1&joint_springs=1&contacts=1&laws=1&forces=1&stops=1`)).json()) as Record<string, unknown>;
    const kinds = kindsOf([run, nodes]);
    expect(kinds.has("couplings"), `${which}: the answers report the couplings (none or some)`).toBe(true);
    if (which === "train") expect(kinds.get("couplings"), "the train's couplings").toEqual(JSON.parse(fs.readFileSync(TRAIN, "utf8")).tendons.couplings.map((c: { name: string }) => c.name));
    if (which === "fourbar") expect(kinds.get("pins"), "the four-bar's pin").toEqual(JSON.parse(fs.readFileSync(FOURBAR, "utf8")).tendons.pins.map((x: { name: string }) => x.name));
    if (which === "slot") expect(kinds.get("slots"), "the slotted crank's slot").toEqual(["rod_slot"]);
    expect(kinds.has("pins") || kinds.has("slots"), `${which}: pins or slots reported only in a scene with one`).toBe(which === "fourbar" || which === "slot");
    if (which === "lift") expect(kinds.get("screws"), "the lead screw, named by its body").toEqual(["Nut"]);
    if (which === "lid") expect(kinds.get("joint_springs"), "the lid's torsion spring").toEqual(JSON.parse(fs.readFileSync(LID, "utf8")).tendons.springs.map((x: { name: string }) => x.name));
    expect(kinds.has("screws"), `${which}: screws reported only in a scene with one`).toBe(which === "lift");
    // rung Z.7: the ratchet's pawl held down by a spring on its hinge
    expect(kinds.has("joint_springs"), `${which}: joint springs reported only in a scene with one`).toBe(which === "lid" || which === "ratchet");
    expect(kinds.has("twists"), `${which}: the answers report the twisted segments (none or some)`).toBe(true);
    // rung Y.8: an empty list where the scene has no contact, so an empty
    // Contacts section (count 0) as the column draws it, checked below
    expect(kinds.has("contacts"), `${which}: the answers report the contacts (none or some)`).toBe(true);
    expect(kinds.get("contacts"), `${which}: the scene's contacts`).toEqual(which === "latch" ? JSON.parse(fs.readFileSync(LATCH, "utf8")).scenario.contacts.map((x: { name: string }) => x.name) : []);
    // rung Z.7: likewise the laws, an empty Laws section where none
    expect(kinds.has("laws"), `${which}: the answers report the laws (none or some)`).toBe(true);
    expect(kinds.get("laws"), `${which}: the scene's laws`).toEqual(which === "ratchet" ? JSON.parse(fs.readFileSync(RATCHET, "utf8")).tendons.laws.map((x: { name: string }) => x.name) : []);
    // rung AD.7: likewise the force laws, an empty Force laws section where none
    expect(kinds.has("forces"), `${which}: the answers report the force laws (none or some)`).toBe(true);
    expect(kinds.get("forces"), `${which}: the scene's force laws`).toEqual(which === "magnet" ? JSON.parse(fs.readFileSync(MAGNET, "utf8")).tendons.forces.map((x: { name: string }) => x.name) : []);
    // rung AH.1: likewise the stops, an empty Stops section where none; the
    // magnet latch's door held on its seat by one, named as the run names it
    expect(kinds.has("stops"), `${which}: the answers report the stops (none or some)`).toBe(true);
    if (which === "magnet") expect(kinds.get("stops"), "the magnet latch's stop").toEqual(JSON.parse(fs.readFileSync(MAGNET, "utf8")).scenario.stops.map((x: { body_a: string; face_a: string; body_b: string; face_b: string }) => `${x.body_a}.${x.face_a}|${x.body_b}.${x.face_b}`));
    if (which === "scene" || which === "run" || which === "train") expect(kinds.get("stops"), `${which}: no stop`).toEqual([]);
    if (which === "twist") expect(kinds.get("twists"), "the stroke's twisted segment").toEqual(["sleeve:0"]);
    // the derivation finds something: the summary's bodies at least
    expect(kinds.get("bodies")?.length, "the bodies the summary reports").toBeGreaterThan(0);
    if (which !== "faults" && which !== "twist" && which !== "train" && which !== "fourbar" && which !== "slot" && which !== "lift" && which !== "lid" && which !== "latch" && which !== "ratchet" && which !== "belt" && which !== "magnet") expect(kinds.get("springs")?.length, "the fixture's springs").toBeGreaterThan(0);
    const p = await Page.make(browser);
    await p.open(id);
    const column = await p.column();
    for (const [kind, names] of kinds) {
      // a carried kind: no section of its own; each of its elements names
      // (CARRIED's field) a row of its carrier's section
      const by = carriedBy(kind);
      if (by !== null) {
        expect(column.find((c) => c.title === title(kind)), `${which}: ${kind} carried by ${by}, no section of its own`).toBeUndefined();
        const field = CARRIED[kind as keyof typeof CARRIED].field;
        const carrier = column.find((c) => c.title === title(by))!;
        for (const el of nodes[kind] as Record<string, unknown>[]) expect(carrier.names, `${which}: ${String(el.name)} carried by the ${by} row "${String(el[field])}"`).toContain(el[field]);
        continue;
      }
      // a kind listed in another's section (rung W.7: the slots in the
      // Pins section): its rows after that kind's own, in order
      const into = listedIn(kind);
      if (into !== null) {
        expect(column.find((c) => c.title === title(kind)), `${which}: ${kind} listed in ${into}, no section of its own`).toBeUndefined();
        const host = column.find((c) => c.title === title(into))!;
        expect(host.names.slice(host.names.length - names.length), `${which}: ${kind}' rows after the ${into}' in their section`).toEqual(names);
        continue;
      }
      // and a kind's own section holds the kinds listed in it after its rows
      const withListed = [...names, ...[...kinds].filter(([k]) => listedIn(k) === kind).flatMap(([, n]) => n)];
      const s = column.find((c) => c.title === title(kind));
      expect(s, `${which}: a section "${title(kind)}" for the ${names.length} ${kind} the server reports (${names.join(", ")}); the column has ${column.map((c) => `"${c.title}"`).join(", ")}`).toBeDefined();
      expect(s!.count, `${which}: ${kind}' count`).toBe(String(withListed.length));
      expect(s!.names, `${which}: ${kind}' rows, one an element, in order`).toEqual(withListed);
    }
    // rung F.9: each row names its colour where it names its kind, from
    // the server's colours (`looks=1`) and the theme's palette: a body's
    // scene colour or its kind's, a cable by tension in a run (the
    // default) or its scene colour or the route's grey alone, a spring's
    // scene colour or the theme's magenta
    const lrun = (await (await fetch(`${server.url}api/run?${q}&chain=1&looks=1`)).json()) as { kind: string; bodies: { colour: string; color: string | null }[]; cables: { color: string | null }[] };
    const lnodes = (await (await fetch(`${server.url}api/nodes?${q}&bends=1&springs=1&looks=1`)).json()) as { springs: { color: string | null }[] };
    // rung AD.7: the force laws' kind colours (`forces=1&looks=1`)
    const fnodes = (await (await fetch(`${server.url}api/nodes?${q}&forces=1&looks=1`)).json()) as { forces: { color: string | null }[] };
    const pal = PALETTES[(await p.ev<string>("document.documentElement.dataset.theme")) === "light" ? "light" : "dark"];
    const alone = lrun.kind !== "trajectory";
    const want: Record<string, ColourUse[]> = {
      bodyList: lrun.bodies.map((b) => (b.color ? { colour: b.color, source: "scene" } : { colour: b.colour, source: "kind" })),
      cableList: lrun.cables.map((c) => (!alone ? { colour: null, source: "tension" } : c.color ? { colour: c.color, source: "scene" } : { colour: pal.route, source: "route" })),
      // rung X.7: a joint spring's row after the point springs', coloured
      // by its moment in a run
      springList: [
        ...lnodes.springs.map((sp): ColourUse => (sp.color ? { colour: sp.color, source: "scene" } : { colour: pal.spring, source: "viewer" })),
        ...((nodes.joint_springs as { color: string | null }[]) ?? []).map((js): ColourUse => (!alone ? { colour: null, source: "moment" } : js.color ? { colour: js.color, source: "scene" } : { colour: pal.spring, source: "viewer" })),
      ],
      // rung U.7: a coupling in the theme's brass, the viewer's
      couplingList: ((nodes.couplings as unknown[]) ?? []).map(() => ({ colour: pal.coupling, source: "viewer" })),
      // rung W.7: a pin or slot in the theme's pin colour, the viewer's
      pinList: [...((nodes.pins as unknown[]) ?? []), ...((nodes.slots as unknown[]) ?? [])].map(() => ({ colour: pal.pin, source: "viewer" })),
      // rung Y.8: a contact on the ramp at its normal force (it has no colour
      // of its own), scene or run
      contactList: ((nodes.contacts as unknown[]) ?? []).map(() => ({ colour: null, source: "normal" })),
      // rung Z.7: a law on the ramp at its force in a run, in the theme's
      // coupling colour in a scene alone (it has no colour of its own)
      lawList: ((nodes.laws as unknown[]) ?? []).map((): ColourUse => (!alone ? { colour: null, source: "force" } : { colour: pal.coupling, source: "viewer" })),
      // rung AD.7: a force law in its kind's colour, the server's (the scene
      // gives it none), scene or run
      forceList: fnodes.forces.map((f): ColourUse => (f.color ? { colour: f.color, source: "kind" } : { colour: pal.spring, source: "viewer" })),
      // rung AH.1: a stop on the ramp at its force in a run, the route's grey
      // in a scene alone, the viewer's (it has no colour of its own)
      stopList: ((nodes.stops as unknown[]) ?? []).map((): ColourUse => (!alone ? { colour: null, source: "force" } : { colour: pal.route, source: "viewer" })),
    };
    const rows = (await p.ev<any>("window.__involve.colours()")).rows as Record<string, { colour: string; source: string; words: string; name: string }[]>;
    for (const [list, uses] of Object.entries(want)) {
      expect(rows[list]!.length, `${which}: ${list}`).toBe(uses.length);
      uses.forEach((u, i) => {
        expect(rows[list]![i]!.source, `${which}: ${list} ${i}`).toBe(u.source);
        expect(rows[list]![i]!.words, `${which}: ${list} ${i}: the swatch names its colour`).toBe(colourWords(u));
        expect(rows[list]![i]!.name, `${which}: ${list} ${i}: the name's title names its colour`).toContain(colourWords(u));
      });
    }
    await p.shot(`column-${which}`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- the springs' rows (rung F.5, item 3) ------------------------------------
//
// A spring's row in the column, as a cable's: its box shows and hides the
// drawn spring (not drawn, not picked), and the hover is tied both ways:
// the pointer on a row marks its coil in the view (drawn in the mark's
// colour: the pixels at the coil's middle change), the pointer on the coil
// marks its row.  At 1400 x 900 and at 360 x 740, screenshots in both
// themes (support.ts, shoot) to out/e2e/components/.

/** The RGB mean over a 5 x 5 patch of the canvas round a client point. */
async function rgb(p: Page, x: number, y: number): Promise<number[]> {
  return p.page.evaluate(
    ([x, y]) => {
      const c = document.querySelector("#view canvas") as HTMLCanvasElement;
      const r = c.getBoundingClientRect();
      const k = c.width / r.width;
      const o = document.createElement("canvas");
      o.width = c.width;
      o.height = c.height;
      const g = o.getContext("2d")!;
      g.drawImage(c, 0, 0);
      const d = g.getImageData(Math.round((x - r.left) * k) - 2, Math.round((y - r.top) * k) - 2, 5, 5).data;
      const m = [0, 0, 0];
      for (let i = 0; i < d.length; i += 4) for (let j = 0; j < 3; j++) m[j]! += d[i + j]! / 25;
      return m;
    },
    [x, y] as const,
  );
}

const marks = (p: Page): Promise<{ marked: number | null; visible: boolean[]; rows: string[] }> => p.ev("window.__involve.springMarks()");
const drawn = (p: Page): Promise<{ name: string; ends: number[][] | null; middle: number[] | null; vertices: number }[]> => p.ev("window.__involve.springs().drawn");
const row = (k: number): string => `#springList .component-item:nth-child(${k + 1})`;
/** A row's painted background (its `hovered` mark is a background:
 *  style.css, `.component-item.hovered`). */
const rowBg = (p: Page, k: number): Promise<string> => p.ev(`getComputedStyle(document.querySelector(${JSON.stringify(row(k))})).backgroundColor`);

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a spring's row shows and hides it, and its hover marks the coil and the coil's its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.open(ids.run);
    const names = (await drawn(p)).map((s) => s.name);
    expect(names.length).toBeGreaterThan(1);
    expect((await marks(p)).rows.length, "a row a spring").toBe(names.length);
    await p.shot(`springs-${w}`);
    for (const [k, name] of names.entries()) {
      // the row's title says what it is
      const title = await p.page.getAttribute(`${row(k)} .component-name`, "title");
      expect(title, `${name}'s row title`).toMatch(new RegExp(`^${name}: spring from `));
      // the pointer on the row marks the drawn spring, and its row
      const mid = (await drawn(p))[k]!.middle!;
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid[0]}, ${mid[1]}, ${mid[2]})`);
      const before = await rgb(p, at.x, at.y);
      const plain = await rowBg(p, k);
      await p.page.hover(row(k));
      // waited for, not slept on (attempt 1's verifier: the 360 px mark was
      // held only by a 150 ms wait)
      await expect.poll(async () => (await marks(p)).marked, { message: `${name}: its row pointed at marks it` }).toBe(k);
      let m = await marks(p);
      expect(m.rows[k]).toContain("hovered");
      expect(m.rows.filter((r) => r.includes("hovered")).length).toBe(1);
      // the row's mark is painted, at either width: its background is not
      // an unmarked row's
      expect(await rowBg(p, k), `${name}: its row drawn marked (unmarked: ${plain})`).not.toBe(plain);
      await p.shot(`spring-row-hover-${w}-${name}`);
      if (w === 1400) {
        // the coil's pixels change with the mark (the column leaves the
        // view beside it at this width)
        const after = await rgb(p, at.x, at.y);
        expect(Math.max(...after.map((v, i) => Math.abs(v - before[i]!))), `${name}: its coil drawn marked`).toBeGreaterThan(8);
      }
      // its box hides it: not drawn, not picked; and shows it again
      await p.page.click(`${row(k)} input[type=checkbox]`);
      m = await marks(p);
      expect(m.visible[k], `${name} hidden`).toBe(false);
      const gone = (await drawn(p))[k]!;
      expect(gone.ends, `${name}: not drawn while hidden`).toBeNull();
      expect(gone.vertices).toBe(0);
      if (w === 1400) {
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.spring, `${name}: not picked while hidden`).not.toBe(k);
        await p.shot(`spring-hidden-${w}-${name}`);
      }
      await p.page.click(`${row(k)} input[type=checkbox]`);
      expect((await marks(p)).visible[k]).toBe(true);
      expect((await drawn(p))[k]!.vertices).toBeGreaterThan(0);
      // off the row: the mark goes, and its paint with it
      await p.page.mouse.move(2, h - 2);
      await expect.poll(async () => (await marks(p)).marked, { message: `${name}: the pointer off its row` }).toBeNull();
      expect(await rowBg(p, k)).toBe(plain);
    }
    // the other way: the pointer on a drawn spring marks its row.  At 360
    // px the column covers the view, so it is closed first and the row's
    // mark is read from the page while the pointer is on the coil: opening
    // the column again would put it under the pointer, and the browser's
    // boundary event after the layout then (rightly) takes the coil's hover
    // away - attempt 1 read the row in that race and its screenshot showed
    // the row unmarked.  The row's mark that is seen at 360 px is the one
    // above, the pointer on the row.
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    for (const [k, name] of names.entries()) {
      const e = (await drawn(p))[k]!.ends!;
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${[0, 1, 2].map((i) => e[0]![i]! + 0.5 * (e[1]![i]! - e[0]![i]!)).join(", ")})`);
      await p.page.mouse.move(at.x, at.y);
      await expect.poll(async () => (await marks(p)).marked, { message: `${name}: the pointer on its coil marks it` }).toBe(k);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.spring, `${name} under the pointer`).toBe(k);
      const m = await marks(p);
      expect(m.rows[k], `${name}: its row marked from the view`).toContain("hovered");
      expect(m.rows.filter((r) => r.includes("hovered")).length).toBe(1);
      if (w === 1400) expect(await rowBg(p, k), `${name}: its row drawn marked from the view`).not.toBe(await rowBg(p, (k + 1) % names.length));
      await p.shot(`spring-view-hover-${w}-${name}`);
    }
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await marks(p)).marked).toBeNull();
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// The owner's rulings on attempt 1 (defect 3 and question 4): the run's
// card counts the springs shown, as it counts the cables, redrawn when one
// is hidden; and a hidden spring stays hidden across a reload, as a hidden
// cable does (viewmemory.ts), its box unticked and nothing drawn.
test("the card counts the springs shown, and a reload keeps a spring hidden", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.run);
  const names = (await drawn(p)).map((s) => s.name);
  const n = names.length;
  expect(n).toBeGreaterThan(1);
  const card = (): Promise<string[]> => p.ev("[...document.querySelectorAll('#infoText .count')].map((e) => e.textContent)");
  expect(await card()).toContain(`Springs: ${n}`);
  const k = n - 1;
  await p.page.click(`${row(k)} input[type=checkbox]`);
  expect((await marks(p)).visible[k]).toBe(false);
  // redrawn by the box's change, no frame or pointer between
  expect(await card()).toContain(`Springs: ${n} (${n - 1} of ${n} shown)`);
  await p.shot("card-spring-hidden");
  // the memory is written at the next frame (main.ts, saveMemory)
  await expect.poll(async () => JSON.parse((await p.ev<string | null>("window.__involve.memory()")) ?? "{}").hiddenSprings).toEqual([names[k]]);
  await p.page.reload();
  await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.ready && s.complete; })()", undefined, { timeout: 120_000 });
  const lay = await p.ev<any>("window.__involve.layout()");
  if (!lay.panels.bodies) await p.ev(`window.__involve.togglePanel("bodies")`);
  const m = await marks(p);
  expect(m.visible, `${names[k]} hidden after the reload, the others shown`).toEqual(names.map((_, j) => j !== k));
  expect((await drawn(p))[k]!.vertices, `${names[k]}: not drawn after the reload`).toBe(0);
  expect(await p.page.isChecked(`${row(k)} input[type=checkbox]`)).toBe(false);
  expect(await card()).toContain(`Springs: ${n} (${n - 1} of ${n} shown)`);
  await p.shot("reload-spring-hidden");
  // a run without a spring has no Springs line
  await p.open(ids.faults);
  expect((await card()).some((t) => t.startsWith("Springs"))).toBe(false);
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

// Rung J.7 (1.9.0): the twisted segment's row is its cord's.  The row says
// it carries a twisted segment (its detail "twisted", its title the
// segment's turns and radius), and its box hides the tube with the cord:
// not drawn, not picked; ticked again, drawn.  At 1400 x 900 and 360 x 740,
// screenshots in both themes.
for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a twisted segment is hidden and shown with its cord's row, and the row says it carries it, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.page.goto(`${server.url}?run=${encodeURIComponent(ids.twist)}&frame=51`);
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
    await p.page.waitForTimeout(300);
    const lay = await p.ev<any>("window.__involve.layout()");
    if (!lay.panels.bodies) await p.ev(`window.__involve.togglePanel("bodies")`);
    const tw = (): Promise<{ drawn: { cable: string; axis: number[][] | null; vertices: number }[]; info: { cable: string; cable_index: number; segment: number; turns: number }[] }> => p.ev("window.__involve.twists()");
    const t0 = await tw();
    expect(t0.drawn.length).toBe(1);
    const j = t0.info[0]!.cable_index;
    const row = `#cableList .component-item:nth-child(${j + 1})`;
    expect(t0.drawn[0]!.axis, "the tube drawn").not.toBeNull();
    expect(t0.drawn[0]!.vertices).toBeGreaterThan(0);
    const name = await p.page.locator(`${row} .component-name`);
    expect(await name.locator(".component-kind").textContent(), "the row's detail says it carries a twist").toContain("twisted");
    const title = (await name.getAttribute("title")) ?? "";
    expect(title).toContain(`twisted segment ${t0.info[0]!.segment}: ${t0.info[0]!.turns} turns laid at radius`);
    await p.shot(`twist-row-${w}`);
    // the pick reaches it before (at 1400 the column leaves the view beside it)
    const e = t0.drawn[0]!.axis!;
    const mid = [0, 1, 2].map((i) => (e[0]![i]! + e[1]![i]!) / 2);
    if (w === 1400) {
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(", ")})`);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.twist, "the tube under the pointer").toBe(0);
      expect(pick.chooses, "and it chooses its cord").toEqual({ kind: "cable", index: j });
    }
    // its cord's box hides it with the cord
    await p.page.click(`${row} input[type=checkbox]`);
    const t1 = await tw();
    expect(t1.drawn[0]!.axis, "the tube not drawn while its cord is hidden").toBeNull();
    expect(t1.drawn[0]!.vertices).toBe(0);
    expect(await p.ev<boolean>(`window.__involve.viewer.cableVisible[${j}]`)).toBe(false);
    if (w === 1400) {
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(", ")})`);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.twist, "not picked while hidden").toBeNull();
    }
    await p.shot(`twist-hidden-${w}`);
    // and shows it again
    await p.page.click(`${row} input[type=checkbox]`);
    const t2 = await tw();
    expect(t2.drawn[0]!.axis, "the tube drawn again").not.toBeNull();
    expect(t2.drawn[0]!.vertices).toBe(t0.drawn[0]!.vertices);
    console.log(`${w} x ${h}: the sleeve's tube ${t0.drawn[0]!.vertices} vertices shown, 0 hidden, ${t2.drawn[0]!.vertices} shown again; its row "${title}"`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- a belt's row (rung AB.7, 1.18.0) -----------------------------------------
//
// A belt's row is a cable's (its peer): in Cables, its detail "belt"
// beside its peak, its title naming its pulleys and that it has no end;
// its box hides its drawn line (no rope laid, not picked) and the other
// belt's is kept; ticked again, drawn as before; its name chooses it.  On
// the ladder's belt_slip, at 1400 x 900 and 360 x 740, screenshots in both
// themes.
for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a belt's row is a cable's: it says it is a belt, and shows and hides it, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.page.goto(`${server.url}?run=${encodeURIComponent(ids.belt)}&frame=400`);
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
    await p.page.waitForTimeout(300);
    const lay = await p.ev<any>("window.__involve.layout()");
    if (!lay.panels.bodies) await p.ev(`window.__involve.togglePanel("bodies")`);
    const scene = JSON.parse(fs.readFileSync(BELT, "utf8"));
    const cords: { name: string; nodes: { body: string }[] }[] = scene.tendons.cables;
    // listed in Cables, by name, the count the scene's
    expect(await p.page.locator("#cableList .component-name").evaluateAll((els) => els.map((e) => e.firstChild?.textContent ?? ""))).toEqual(cords.map((c) => c.name));
    expect(await p.page.locator("#cableCount").textContent()).toBe(String(cords.length));
    for (const [j, c] of cords.entries()) {
      const name = p.page.locator(`#cableList .component-item:nth-child(${j + 1}) .component-name`);
      expect(await name.locator(".component-kind").textContent(), `${c.name}: the row's detail`).toMatch(/^peak [\d.]+ N, belt$/);
      expect((await name.getAttribute("title")) ?? "").toContain(`a belt: a closed cord over 2 pulleys, ${c.nodes[0]!.body} and ${c.nodes[1]!.body}, with no end`);
    }
    await p.shot(`belt-row-${w}`);
    const ropes = (): Promise<(object | null)[]> => p.ev("window.__involve.ropes()");
    const r0 = await ropes();
    expect(r0.every((r) => r !== null), "both belts drawn").toBe(true);
    // the slip belt's box hides it, the hold belt kept
    const row = "#cableList .component-item:nth-child(2)";
    await p.page.click(`${row} input[type=checkbox]`);
    const r1 = await ropes();
    expect(r1[1], "slip not laid while hidden").toBeNull();
    expect(r1[0], "hold kept").not.toBeNull();
    expect(await p.ev<boolean>("window.__involve.viewer.cableVisible[1]")).toBe(false);
    await p.shot(`belt-hidden-${w}`);
    await p.page.click(`${row} input[type=checkbox]`);
    const r2 = await ropes();
    expect(r2[1], "drawn again").not.toBeNull();
    expect(JSON.stringify(r2[1])).toBe(JSON.stringify(r0[1]));
    // its name chooses it, as a cable's does; again, it lets go
    await p.page.click(`${row} .component-name`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe("cable:1");
    await p.page.click(`${row} .component-name`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- the couplings' rows (rung U.7, 1.12.0) ----------------------------------
//
// A coupling's row, as a spring's: its title says what it is; its box
// shows and hides its drawn lines (not drawn, not picked); the pointer on
// a row marks its lines (drawn in the mark's colour) and the pointer on
// its lines marks its row; the card counts the couplings shown.  On the
// ladder's train, at 1400 x 900 and 360 x 740, screenshots in both themes.
type CouplingsDrawn = { couplings: { name: string; lines: number[][][] | null; colour: string | null }[]; marked: number | null; visible: boolean[]; rows: string[] };
const couplings = (p: Page): Promise<CouplingsDrawn> => p.ev("window.__involve.couplings()");
const crow = (k: number): string => `#couplingList .component-item:nth-child(${k + 1})`;

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a coupling's row shows and hides it, and its hover marks its lines and its lines' its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.open(ids.train);
    const scene = JSON.parse(fs.readFileSync(TRAIN, "utf8"));
    // the camera on the gears: the ladder's frame holds a far anchor
    const B = scene.bodies.find((b: { name: string }) => b.name === "B").position;
    await p.ev(`window.__involve.focus(${B[0]}, ${B[1]}, ${B[2]}, ${w < 600 ? 0.4 : 0.25})`);
    const d0 = await couplings(p);
    const names = d0.couplings.map((c) => c.name);
    expect(names).toEqual(scene.tendons.couplings.map((c: { name: string }) => c.name));
    expect(d0.rows.length, "a row a coupling").toBe(names.length);
    const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
    expect(await card()).toContain(`Couplings: ${names.length}`);
    await p.shot(`couplings-${w}`);
    for (const [k, name] of names.entries()) {
      const title = await p.page.getAttribute(`${crow(k)} .component-name`, "title");
      expect(title, `${name}'s row title`).toMatch(new RegExp(`^${name}: coupling from `));
      const plain = await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(crow(k))})).backgroundColor`);
      await p.page.hover(crow(k));
      await expect.poll(async () => (await couplings(p)).marked, { message: `${name}: its row pointed at marks it` }).toBe(k);
      const m = await couplings(p);
      expect(m.rows[k]).toContain("hovered");
      expect(m.rows.filter((r) => r.includes("hovered")).length).toBe(1);
      expect(m.couplings[k]!.colour, `${name}: drawn in the mark's colour`).not.toBe(m.couplings[(k + 1) % names.length]!.colour);
      expect(await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(crow(k))})).backgroundColor`), `${name}: its row drawn marked`).not.toBe(plain);
      await p.shot(`coupling-row-hover-${w}-${name}`);
      // its box hides it: not drawn, not picked, counted; and shows it again
      const ring = m.couplings[k]!.lines![0]!;
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${ring[16]!.join(", ")})`);
      await p.page.click(`${crow(k)} input[type=checkbox]`);
      const hidden = await couplings(p);
      expect(hidden.visible[k], `${name} hidden`).toBe(false);
      expect(hidden.couplings[k]!.lines, `${name}: not drawn while hidden`).toBeNull();
      expect(await card()).toContain(`Couplings: ${names.length} (${names.length - 1} of ${names.length} shown)`);
      if (w === 1400) {
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.coupling, `${name}: not picked while hidden`).not.toBe(k);
        await p.shot(`coupling-hidden-${w}-${name}`);
      }
      await p.page.click(`${crow(k)} input[type=checkbox]`);
      expect((await couplings(p)).visible[k]).toBe(true);
      expect((await couplings(p)).couplings[k]!.lines).not.toBeNull();
      await p.page.mouse.move(2, h - 2);
      await expect.poll(async () => (await couplings(p)).marked, { message: `${name}: the pointer off its row` }).toBeNull();
    }
    // the other way: the pointer on its lines marks its row (at 360 px the
    // column, which covers the view, closed first, as the springs' test does)
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    for (const [k, name] of names.entries()) {
      const d = await couplings(p);
      // a point of b's ring away from the mesh (the ring's middle point)
      const ring = d.couplings[k]!.lines![2]!;
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${ring[Math.floor(ring.length / 2)]!.join(", ")})`);
      await p.page.mouse.move(at.x, at.y);
      await expect.poll(async () => (await couplings(p)).marked, { message: `${name}: the pointer on its lines marks it` }).toBe(k);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.coupling, `${name} under the pointer`).toBe(k);
      const m = await couplings(p);
      expect(m.rows[k], `${name}: its row marked from the view`).toContain("hovered");
      await p.shot(`coupling-view-hover-${w}-${name}`);
    }
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await couplings(p)).marked).toBeNull();
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- the pins' rows (rung W.7, 1.13.0) ---------------------------------------
//
// A pin's row, as a spring's: its title says what it is; its box shows and
// hides its drawn pin (not drawn, not picked); the pointer on a row marks
// its pin (drawn in the mark's colour) and the pointer on its pin marks its
// row; the card counts the pins shown.  On the ladder's four-bar, at 1400 x
// 900 and 360 x 740, screenshots in both themes.
type PinsDrawn = { pins: { name: string; centre: number[] | null; colour: string | null }[]; marked: number | null; visible: boolean[]; rows: string[] };
const pinsNow = (p: Page): Promise<PinsDrawn> => p.ev("window.__involve.pins()");
const prow = (k: number): string => `#pinList .component-item:nth-child(${k + 1})`;

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a pin's row shows and hides it, and its hover marks its pin and its pin's its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.open(ids.fourbar);
    const scene = JSON.parse(fs.readFileSync(FOURBAR, "utf8"));
    // the camera on the linkage: the ladder's frame holds a far anchor
    await p.ev(`window.__involve.focus(0.035, 0, 0.025, ${w < 600 ? 0.3 : 0.15})`);
    const d0 = await pinsNow(p);
    const names = d0.pins.map((x) => x.name);
    expect(names).toEqual(scene.tendons.pins.map((x: { name: string }) => x.name));
    expect(d0.rows.length, "a row a pin").toBe(names.length);
    const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
    expect(await card()).toContain(`Pins: ${names.length}`);
    await p.shot(`pins-${w}`);
    for (const [k, name] of names.entries()) {
      const title = await p.page.getAttribute(`${prow(k)} .component-name`, "title");
      expect(title, `${name}'s row title`).toMatch(new RegExp(`^${name}: pin joining `));
      const plain = await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(prow(k))})).backgroundColor`);
      const before = (await pinsNow(p)).pins[k]!.colour;
      await p.page.hover(prow(k));
      await expect.poll(async () => (await pinsNow(p)).marked, { message: `${name}: its row pointed at marks it` }).toBe(k);
      const m = await pinsNow(p);
      expect(m.rows[k]).toContain("hovered");
      expect(m.rows.filter((r) => r.includes("hovered")).length).toBe(1);
      expect(m.pins[k]!.colour, `${name}: drawn in the mark's colour`).not.toBe(before);
      expect(await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(prow(k))})).backgroundColor`), `${name}: its row drawn marked`).not.toBe(plain);
      await p.shot(`pin-row-hover-${w}-${name}`);
      // its box hides it: not drawn, not picked, counted; and shows it again
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${m.pins[k]!.centre!.join(", ")})`);
      await p.page.click(`${prow(k)} input[type=checkbox]`);
      const hidden = await pinsNow(p);
      expect(hidden.visible[k], `${name} hidden`).toBe(false);
      expect(hidden.pins[k]!.centre, `${name}: not drawn while hidden`).toBeNull();
      expect(await card()).toContain(`Pins: ${names.length} (${names.length - 1} of ${names.length} shown)`);
      if (w === 1400) {
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.pin, `${name}: not picked while hidden`).not.toBe(k);
        await p.shot(`pin-hidden-${w}-${name}`);
      }
      await p.page.click(`${prow(k)} input[type=checkbox]`);
      expect((await pinsNow(p)).visible[k]).toBe(true);
      expect((await pinsNow(p)).pins[k]!.centre).not.toBeNull();
      await p.page.mouse.move(2, h - 2);
      await expect.poll(async () => (await pinsNow(p)).marked, { message: `${name}: the pointer off its row` }).toBeNull();
    }
    // the other way: the pointer on its pin marks its row (at 360 px the
    // column, which covers the view, closed first, as the springs' test does)
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    for (const [k, name] of names.entries()) {
      const d = await pinsNow(p);
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${d.pins[k]!.centre!.join(", ")})`);
      await p.page.mouse.move(at.x, at.y);
      await expect.poll(async () => (await pinsNow(p)).marked, { message: `${name}: the pointer on its pin marks it` }).toBe(k);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.pin, `${name} under the pointer`).toBe(k);
      expect((await pinsNow(p)).rows[k], `${name}: its row marked from the view`).toContain("hovered");
      await p.shot(`pin-view-hover-${w}-${name}`);
    }
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await pinsNow(p)).marked).toBeNull();
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- a screw carried by its body's row, a joint spring a row in Springs (rung X.7)

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a screw's pitch line shows and hides with its body's row, and a click on it chooses the body, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.open(ids.lift);
    type S = { drawn: { body: number; helix: unknown; spoke: number[][] | null }[]; info: { name: string; index: number }[] };
    const sc = (): Promise<S> => p.ev("window.__involve.screws()");
    const s0 = await sc();
    const b = s0.info[0]!.index;
    expect(s0.drawn[0]!.helix, "drawn").not.toBeNull();
    // its body's row says it carries it
    const brow = `#bodyList .component-item:nth-child(${b + 1})`;
    const title = (await p.page.getAttribute(`${brow} .component-name`, "title")) ?? "";
    expect(title).toContain("screw, pitch ");
    expect(title).toContain("drawn as its pitch line, shown and hidden with the body");
    expect(await p.page.locator(`${brow} .component-kind`).textContent()).toBe("screw");
    // a click on its spoke chooses the body (1400: the column beside the view)
    if (w === 1400) {
      const sp = s0.drawn[0]!.spoke!;
      await p.ev(`window.__involve.focus(${sp[0]!.join(", ")}, 0.03)`);
      const d = (await sc()).drawn[0]!.spoke!;
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(d[0]![0]! + d[1]![0]!) / 2}, ${(d[0]![1]! + d[1]![1]!) / 2}, ${(d[0]![2]! + d[1]![2]!) / 2})`);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.screw).toBe(0);
      expect(pick.chooses).toEqual({ kind: "body", index: b });
    }
    // the body's box hides the pitch line, and shows it again
    await p.page.click(`${brow} input[type=checkbox]`);
    expect((await sc()).drawn[0]!.helix, "hidden with its body").toBeNull();
    await p.shot(`screw-hidden-${w}`);
    await p.page.click(`${brow} input[type=checkbox]`);
    expect((await sc()).drawn[0]!.helix, "shown with its body").not.toBeNull();
    await p.shot(`screw-shown-${w}`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });

  test(`a joint spring's row in Springs shows and hides it, and its hover marks its coil and its coil's its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    await p.open(ids.lid);
    type J = { springs: { name: string; centre: number[] | null; first: number[] | null; colour: string | null }[]; marked: number | null; visible: boolean[]; rows: string[] };
    const js = (): Promise<J> => p.ev("window.__involve.jointSprings()");
    const j0 = await js();
    const name = j0.springs[0]!.name;
    expect(j0.rows.length, "a row a joint spring").toBe(1);
    // its row in Springs, after the point springs' (the lid has none)
    const column = await p.column();
    expect(column.find((c) => c.title === "Springs")!.names).toEqual([name]);
    const jrow = "#springList .component-item.joint-spring";
    const title = (await p.page.getAttribute(`${jrow} .component-name`, "title")) ?? "";
    expect(title).toMatch(new RegExp(`^${name}: torsion spring on Lid's hinge, k 0\\.2 N m/rad`));
    expect(title).toContain("coloured by its moment");
    const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
    expect(await card()).toContain("Springs: 1");
    await p.ev(`window.__involve.focus(${j0.springs[0]!.centre!.join(", ")}, ${w < 600 ? 0.06 : 0.03})`);
    // the pointer on its row marks the coil and the row
    const before = (await js()).springs[0]!.colour;
    await p.page.hover(jrow);
    await expect.poll(async () => (await js()).marked, { message: "its row pointed at marks it" }).toBe(0);
    expect((await js()).rows[0]).toContain("hovered");
    expect((await js()).springs[0]!.colour, "drawn in the mark's colour").not.toBe(before);
    await p.shot(`joint-spring-row-hover-${w}`);
    // its box hides it: not drawn, not picked, counted; and shows it again
    const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(await js()).springs[0]!.first!.join(", ")})`);
    await p.page.click(`${jrow} input[type=checkbox]`);
    expect((await js()).visible[0]).toBe(false);
    expect((await js()).springs[0]!.centre, "not drawn while hidden").toBeNull();
    expect(await card()).toContain("Springs: 1 (0 of 1 shown)");
    if (w === 1400) {
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.jointSpring, "not picked while hidden").toBeNull();
    }
    await p.shot(`joint-spring-hidden-${w}`);
    await p.page.click(`${jrow} input[type=checkbox]`);
    expect((await js()).visible[0]).toBe(true);
    expect((await js()).springs[0]!.centre).not.toBeNull();
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await js()).marked).toBeNull();
    // the other way: the pointer on its coil marks its row (at 360 px the
    // column, which covers the view, closed first)
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    const on = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(await js()).springs[0]!.first!.join(", ")})`);
    await p.page.mouse.move(on.x, on.y);
    await expect.poll(async () => (await js()).marked, { message: "the pointer on its coil marks it" }).toBe(0);
    expect((await js()).rows[0], "its row marked from the view").toContain("hovered");
    await p.shot(`joint-spring-view-hover-${w}`);
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- the contacts' rows (rung Y.8, 1.15.0) -----------------------------------
//
// A contact's row, as a pin's: its title says what it is; its box shows and
// hides its drawn mark (not drawn, not picked, counted on the card); the
// pointer on its row marks it and outlines its two patches, and the pointer
// on its mark marks its row; a click on its name chooses it.  On the
// ladder's latch at its middle frame (the mark is drawn only while the
// contact is closed, and it is from the run's first step), at 1400 x 900
// and 360 x 740, screenshots in both themes.
type ContactsDrawn = { contacts: { name: string; centre: number[] | null; colour: string | null }[]; outline: { segments: number }; marked: number | null; visible: boolean[]; rows: string[] };
const contactsNow = (p: Page): Promise<ContactsDrawn> => p.ev("window.__involve.contacts()");
const krow = (k: number): string => `#contactList .component-item:nth-child(${k + 1})`;

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a contact's row shows and hides it, and its hover marks its mark and its mark's its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    const mid = Math.round(latchFrames / 2);
    await p.open(ids.latch, mid);
    expect((await p.ev<any>("window.__involve.state()")).frame, "at the middle frame").toBe(mid);
    const scene = JSON.parse(fs.readFileSync(LATCH, "utf8"));
    const d0 = await contactsNow(p);
    const names = d0.contacts.map((x) => x.name);
    expect(names).toEqual(scene.scenario.contacts.map((x: { name: string }) => x.name));
    expect(d0.rows.length, "a row a contact").toBe(names.length);
    expect(await p.page.locator("#contactCount").textContent()).toBe(String(names.length));
    // the camera on the mark: the ladder's anchor lies half a metre off
    const c0 = d0.contacts[0]!.centre;
    expect(c0, "the contact closed at the middle frame: its mark drawn").not.toBeNull();
    await p.ev(`window.__involve.focus(${c0!.join(", ")}, ${w < 600 ? 0.06 : 0.03})`);
    const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
    expect(await card()).toContain(`Contacts: ${names.length}`);
    await p.shot(`contacts-${w}`);
    for (const [k, name] of names.entries()) {
      const title = await p.page.getAttribute(`${krow(k)} .component-name`, "title");
      expect(title, `${name}'s row title`).toMatch(new RegExp(`^${name}: ${scene.scenario.contacts[k].body_a}'s ${scene.scenario.contacts[k].guide_a} `));
      expect((await contactsNow(p)).outline.segments, `${name}: no patch outlined unhovered`).toBe(0);
      const plain = await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(krow(k))})).backgroundColor`);
      await p.page.hover(krow(k));
      await expect.poll(async () => (await contactsNow(p)).marked, { message: `${name}: its row pointed at marks it` }).toBe(k);
      const m = await contactsNow(p);
      expect(m.rows[k]).toContain("hovered");
      expect(m.rows.filter((r) => r.includes("hovered")).length).toBe(1);
      // its two patches outlined: two rectangles, four edges each
      expect(m.outline.segments, `${name}: its two patches outlined`).toBe(8);
      expect(await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(krow(k))})).backgroundColor`), `${name}: its row drawn marked`).not.toBe(plain);
      await p.shot(`contact-row-hover-${w}-${name}`);
      // its box hides it: not drawn, not picked, counted; and shows it again
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${m.contacts[k]!.centre!.join(", ")})`);
      await p.page.click(`${krow(k)} input[type=checkbox]`);
      const hidden = await contactsNow(p);
      expect(hidden.visible, `${name} hidden`).toEqual(names.map((_, j) => j !== k));
      expect(hidden.contacts[k]!.centre, `${name}: not drawn while hidden`).toBeNull();
      expect(await card()).toContain(`Contacts: ${names.length} (${names.length - 1} of ${names.length} shown)`);
      if (w === 1400) {
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.contact, `${name}: not picked while hidden`).not.toBe(k);
        await p.shot(`contact-hidden-${w}-${name}`);
      }
      await p.page.click(`${krow(k)} input[type=checkbox]`);
      expect((await contactsNow(p)).visible[k]).toBe(true);
      expect((await contactsNow(p)).contacts[k]!.centre).toEqual(m.contacts[k]!.centre);
      await p.page.mouse.move(2, h - 2);
      await expect.poll(async () => (await contactsNow(p)).marked, { message: `${name}: the pointer off its row` }).toBeNull();
    }
    // the other way: the pointer on its mark marks its row (at 360 px the
    // column, which covers the view, closed first, as the springs' test does)
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    for (const [k, name] of names.entries()) {
      const d = await contactsNow(p);
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${d.contacts[k]!.centre!.join(", ")})`);
      await p.page.mouse.move(at.x, at.y);
      await expect.poll(async () => (await contactsNow(p)).marked, { message: `${name}: the pointer on its mark marks it` }).toBe(k);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.contact, `${name} under the pointer`).toBe(k);
      expect(pick.chooses, `${name}: a click chooses it`).toEqual({ kind: "contact", index: k });
      expect((await contactsNow(p)).rows[k], `${name}: its row marked from the view`).toContain("hovered");
      await p.shot(`contact-view-hover-${w}-${name}`);
    }
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await contactsNow(p)).marked).toBeNull();
    // a click on its row's name chooses it
    for (const [k, name] of names.entries()) {
      await p.page.click(`${krow(k)} .component-name`);
      await expect.poll(async () => (await p.ev<any>("window.__involve.selection()")).key, { message: `${name} chosen from its row` }).toBe(`contact:${k}`);
      await p.shot(`contact-chosen-${w}-${name}`);
    }
    console.log(`${w} x ${h}: the latch's contact at frame ${mid} of ${latchFrames}, its mark at ${c0!.map((v) => v.toFixed(5)).join(", ")} m; its row "${await p.page.getAttribute(`${krow(0)} .component-name`, "title")}"`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- the laws' rows (rung Z.7, 1.16.0) ---------------------------------------
//
// A law's row, as a contact's: its title says what it bounds; its box shows
// and hides its drawn profile and point (not drawn, not picked, counted on
// the card); the pointer on its row marks it, and the pointer on its
// follower's point marks its row; a click on its name chooses it.  On the
// ladder's ratchet at a third of its run (its pawl riding a tooth), at 1400
// x 900 and 360 x 740, screenshots in both themes.
type LawsDrawn = { laws: { name: string; lines: number[][][] | null; point: number[] | null; colour: string | null }[]; marked: number | null; visible: boolean[]; rows: string[] };
const lawsNow = (p: Page): Promise<LawsDrawn> => p.ev("window.__involve.laws()");
const lrow = (k: number): string => `#lawList .component-item:nth-child(${k + 1})`;

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a law's row shows and hides it, and its hover marks its profile and its point's its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    const scene = JSON.parse(fs.readFileSync(RATCHET, "utf8"));
    const at3 = Math.round((scene.scenario.duration * scene.scenario.output_rate) / 3);
    await p.open(ids.ratchet, at3);
    const d0 = await lawsNow(p);
    const names = d0.laws.map((x) => x.name);
    expect(names).toEqual(scene.tendons.laws.map((x: { name: string }) => x.name));
    expect(d0.rows.length, "a row a law").toBe(names.length);
    expect(await p.page.locator("#lawCount").textContent()).toBe(String(names.length));
    const pt = d0.laws[0]!.point;
    expect(pt, "the law drawn: its follower's point").not.toBeNull();
    await p.ev(`window.__involve.focus(${pt!.join(", ")}, ${w < 600 ? 0.2 : 0.12})`);
    const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
    expect(await card()).toContain(`Laws: ${names.length}`);
    await p.shot(`laws-${w}`);
    for (const [k, name] of names.entries()) {
      const l = scene.tendons.laws[k];
      const title = await p.page.getAttribute(`${lrow(k)} .component-name`, "title");
      expect(title, `${name}'s row title`).toMatch(new RegExp(`^${name}: ${l.body_b} ${l.sense} f\\(${l.body_a}\\)`));
      const plain = await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(lrow(k))})).backgroundColor`);
      await p.page.hover(lrow(k));
      await expect.poll(async () => (await lawsNow(p)).marked, { message: `${name}: its row pointed at marks it` }).toBe(k);
      const m = await lawsNow(p);
      expect(m.rows[k]).toContain("hovered");
      expect(m.rows.filter((r) => r.includes("hovered")).length).toBe(1);
      expect(m.laws[k]!.colour, `${name}: drawn in its mark colour`).not.toBe(d0.laws[k]!.colour);
      expect(await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(lrow(k))})).backgroundColor`), `${name}: its row drawn marked`).not.toBe(plain);
      await p.shot(`law-row-hover-${w}-${name}`);
      // its box hides it: not drawn, not picked, counted; and shows it again
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${m.laws[k]!.point!.join(", ")})`);
      await p.page.click(`${lrow(k)} input[type=checkbox]`);
      const hidden = await lawsNow(p);
      expect(hidden.visible, `${name} hidden`).toEqual(names.map((_, j) => j !== k));
      expect(hidden.laws[k]!.lines, `${name}: not drawn while hidden`).toBeNull();
      expect(await card()).toContain(`Laws: ${names.length} (${names.length - 1} of ${names.length} shown)`);
      if (w === 1400) {
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.law, `${name}: not picked while hidden`).not.toBe(k);
        await p.shot(`law-hidden-${w}-${name}`);
      }
      await p.page.click(`${lrow(k)} input[type=checkbox]`);
      expect((await lawsNow(p)).visible[k]).toBe(true);
      expect((await lawsNow(p)).laws[k]!.point).toEqual(m.laws[k]!.point);
      await p.page.mouse.move(2, h - 2);
      await expect.poll(async () => (await lawsNow(p)).marked, { message: `${name}: the pointer off its row` }).toBeNull();
    }
    // the other way: the pointer on its follower's point marks its row (at
    // 360 px the column, which covers the view, closed first)
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    for (const [k, name] of names.entries()) {
      const d = await lawsNow(p);
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${d.laws[k]!.point!.join(", ")})`);
      await p.page.mouse.move(at.x, at.y);
      await expect.poll(async () => (await lawsNow(p)).marked, { message: `${name}: the pointer on its point marks it` }).toBe(k);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.law, `${name} under the pointer`).toBe(k);
      expect(pick.chooses, `${name}: a click chooses it`).toEqual({ kind: "law", index: k });
      expect((await lawsNow(p)).rows[k], `${name}: its row marked from the view`).toContain("hovered");
      await p.shot(`law-view-hover-${w}-${name}`);
    }
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await lawsNow(p)).marked).toBeNull();
    // a click on its row's name chooses it
    for (const [k, name] of names.entries()) {
      await p.page.click(`${lrow(k)} .component-name`);
      await expect.poll(async () => (await p.ev<any>("window.__involve.selection()")).key, { message: `${name} chosen from its row` }).toBe(`law:${k}`);
      await p.shot(`law-chosen-${w}-${name}`);
    }
    console.log(`${w} x ${h}: the ratchet's law at frame ${at3}, its follower's point at ${pt!.map((v) => v.toFixed(5)).join(", ")} m; its row "${await p.page.getAttribute(`${lrow(0)} .component-name`, "title")}"`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- the force laws' rows (rung AD.7, 1.20.0) ---------------------------------
//
// A force law's row, as a spring's: its title says its law and its ends;
// its box shows and hides its drawn glyph (not drawn, not picked, counted on
// the card); the pointer on its row marks it, and the pointer on its glyph
// marks its row; a click on its name chooses it.  On the ladder's magnet
// latch at a third of its run (the door held), at 1400 x 900 and 360 x 740.
type ForcesDrawn = { forces: { name: string; kind: string; lines: number[][][] | null; dot: number[] | null; colour: string | null }[]; marked: number | null; visible: boolean[]; rows: string[] };
const forcesNow = (p: Page): Promise<ForcesDrawn> => p.ev("window.__involve.forces()");
const frow = (k: number): string => `#forceList .component-item:nth-child(${k + 1})`;

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a force law's row shows and hides it, and its hover marks its glyph and its glyph's its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    const scene = JSON.parse(fs.readFileSync(MAGNET, "utf8"));
    const at3 = Math.round((scene.scenario.duration * scene.scenario.output_rate) / 3);
    await p.open(ids.magnet, at3);
    const d0 = await forcesNow(p);
    const names = d0.forces.map((x) => x.name);
    expect(names).toEqual(scene.tendons.forces.map((x: { name: string }) => x.name));
    expect(d0.rows.length, "a row a force law").toBe(names.length);
    expect(await p.page.locator("#forceCount").textContent()).toBe(String(names.length));
    expect(await p.page.locator("#secForces").textContent()).toContain(sectionTitle("forces"));
    const dot = d0.forces[0]!.dot;
    expect(dot, "the force law drawn: its glyph's dot").not.toBeNull();
    // looked at from three times its glyph's reach (the glyph's size is the
    // scene's share, forcelaw.ts FORCE_GLYPH_SCENE_FRACTION)
    let reach = 0;
    for (const line of d0.forces[0]!.lines!) for (const q of line) reach = Math.max(reach, Math.hypot(q[0]! - dot![0]!, q[1]! - dot![1]!, q[2]! - dot![2]!));
    await p.ev(`window.__involve.focus(${dot!.join(", ")}, ${3 * reach * (w < 600 ? 1.5 : 1)})`);
    const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
    expect(await card()).toContain(`Force laws: ${names.length}`);
    await p.shot(`forces-${w}`);
    for (const [k, name] of names.entries()) {
      const f = scene.tendons.forces[k];
      const title = await p.page.getAttribute(`${frow(k)} .component-name`, "title");
      expect(title, `${name}'s row title`).toMatch(new RegExp(`^${name}: ${f.kind}, .*, ${f.body_a} to ${f.body_b}; drawn as `));
      const plain = await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(frow(k))})).backgroundColor`);
      await p.page.hover(frow(k));
      await expect.poll(async () => (await forcesNow(p)).marked, { message: `${name}: its row pointed at marks it` }).toBe(k);
      const m = await forcesNow(p);
      expect(m.rows[k]).toContain("hovered");
      expect(m.rows.filter((r) => r.includes("hovered")).length).toBe(1);
      expect(m.forces[k]!.colour, `${name}: drawn in its mark colour`).not.toBe(d0.forces[k]!.colour);
      expect(await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(frow(k))})).backgroundColor`), `${name}: its row drawn marked`).not.toBe(plain);
      await p.shot(`force-row-hover-${w}-${name}`);
      // its box hides it: not drawn, not picked, counted; and shows it again
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${m.forces[k]!.dot!.join(", ")})`);
      await p.page.click(`${frow(k)} input[type=checkbox]`);
      const hidden = await forcesNow(p);
      expect(hidden.visible, `${name} hidden`).toEqual(names.map((_, j) => j !== k));
      expect(hidden.forces[k]!.lines, `${name}: not drawn while hidden`).toBeNull();
      expect(await card()).toContain(`Force laws: ${names.length} (${names.length - 1} of ${names.length} shown)`);
      if (w === 1400) {
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.force, `${name}: not picked while hidden`).not.toBe(k);
        await p.shot(`force-hidden-${w}-${name}`);
      }
      await p.page.click(`${frow(k)} input[type=checkbox]`);
      expect((await forcesNow(p)).visible[k]).toBe(true);
      expect((await forcesNow(p)).forces[k]!.dot).toEqual(m.forces[k]!.dot);
      await p.page.mouse.move(2, h - 2);
      await expect.poll(async () => (await forcesNow(p)).marked, { message: `${name}: the pointer off its row` }).toBeNull();
    }
    // the other way: the pointer on its glyph marks its row (at 360 px the
    // column, which covers the view, closed first)
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    for (const [k, name] of names.entries()) {
      const d = await forcesNow(p);
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${d.forces[k]!.dot!.join(", ")})`);
      await p.page.mouse.move(at.x, at.y);
      await expect.poll(async () => (await forcesNow(p)).marked, { message: `${name}: the pointer on its glyph marks it` }).toBe(k);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.force, `${name} under the pointer`).toBe(k);
      expect(pick.chooses, `${name}: a click chooses it`).toEqual({ kind: "force_law", index: k });
      expect((await forcesNow(p)).rows[k], `${name}: its row marked from the view`).toContain("hovered");
      await p.shot(`force-view-hover-${w}-${name}`);
    }
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await forcesNow(p)).marked).toBeNull();
    // a click on its row's name chooses it
    for (const [k, name] of names.entries()) {
      await p.page.click(`${frow(k)} .component-name`);
      await expect.poll(async () => (await p.ev<any>("window.__involve.selection()")).key, { message: `${name} chosen from its row` }).toBe(`force_law:${k}`);
      await p.shot(`force-chosen-${w}-${name}`);
    }
    console.log(`${w} x ${h}: the magnet at frame ${at3}; its row "${await p.page.getAttribute(`${frow(0)} .component-name`, "title")}"`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// ---- the stops' rows (rung AH.1, 1.23.0) -------------------------------------
//
// A stop's row, as a contact's: its title says its two faces and how it is
// drawn; its box shows and hides its blocks (not drawn, not picked, counted
// on the card); the pointer on its row marks it, and the pointer on a block
// marks its row; a click on its name chooses it and its read-out gives its
// stop_force, the joints series' value at the frame.  On the ladder's magnet
// latch at a third of its run (the door held on its seat), at 1400 x 900
// and 360 x 740.
type StopsDrawn = { stops: { name: string; lines: number[][][] | null; centres: number[][] | null; colour: string | null; force: number | null }[]; names: string[] | null; marked: number | null; visible: boolean[]; rows: string[] };
const stopsNow = (p: Page): Promise<StopsDrawn> => p.ev("window.__involve.stops()");
const strow = (k: number): string => `#stopList .component-item:nth-child(${k + 1})`;
/** A point on a stop's drawn edges: its first edge's middle, where the
 *  pointer finds the edge (viewer.ts pickStop picks the edges). */
const onEdge = (d: StopsDrawn["stops"][number]): number[] => {
  const l = d.lines![0]!;
  return [0, 1, 2].map((i) => (l[0]![i]! + l[1]![i]!) / 2);
};

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a stop's row shows and hides it, and its hover marks its blocks and its blocks' its row, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    const scene = JSON.parse(fs.readFileSync(MAGNET, "utf8"));
    const at3 = Math.round((scene.scenario.duration * scene.scenario.output_rate) / 3);
    await p.open(ids.magnet, at3);
    const d0 = await stopsNow(p);
    const names = d0.stops.map((x) => x.name);
    expect(names).toEqual(scene.scenario.stops.map((x: { body_a: string; face_a: string; body_b: string; face_b: string }) => `${x.body_a}.${x.face_a}|${x.body_b}.${x.face_b}`));
    expect(d0.names, "the joints series names the same stops").toEqual(names);
    expect(d0.rows.length, "a row a stop").toBe(names.length);
    expect(await p.page.locator("#stopCount").textContent()).toBe(String(names.length));
    expect(await p.page.locator("#secStops").textContent()).toContain(sectionTitle("stops"));
    const c0 = d0.stops[0]!.centres![0]!;
    expect(d0.stops[0]!.lines, "the stop drawn: its blocks").not.toBeNull();
    // the door held on its seat: the stop carries a force, its colour the ramp's
    expect(d0.stops[0]!.force, "the stop's force at the frame").toBeGreaterThan(0);
    let reach = 0;
    for (const line of d0.stops[0]!.lines!) for (const q of line) reach = Math.max(reach, Math.hypot(q[0]! - c0[0]!, q[1]! - c0[1]!, q[2]! - c0[2]!));
    await p.ev(`window.__involve.focus(${c0.join(", ")}, ${4 * reach * (w < 600 ? 1.5 : 1)})`);
    const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
    expect(await card()).toContain(`Stops: ${names.length}`);
    await p.shot(`stops-${w}`);
    for (const [k, name] of names.entries()) {
      const st = scene.scenario.stops[k];
      const title = await p.page.getAttribute(`${strow(k)} .component-name`, "title");
      expect(title, `${name}'s row title`).toMatch(new RegExp(`^${name.replace(/[|.]/g, "\\$&")}: ${st.body_a}'s ${st.face_a} \\(.*\\) against ${st.body_b}'s ${st.face_b} \\(.*\\); drawn as a block behind each face`));
      const plain = await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(strow(k))})).backgroundColor`);
      await p.page.hover(strow(k));
      await expect.poll(async () => (await stopsNow(p)).marked, { message: `${name}: its row pointed at marks it` }).toBe(k);
      const m = await stopsNow(p);
      expect(m.rows[k]).toContain("hovered");
      expect(m.stops[k]!.colour, `${name}: drawn in its mark colour`).not.toBe(d0.stops[k]!.colour);
      expect(await p.ev<string>(`getComputedStyle(document.querySelector(${JSON.stringify(strow(k))})).backgroundColor`), `${name}: its row drawn marked`).not.toBe(plain);
      await p.shot(`stop-row-hover-${w}-${k}`);
      // its box hides it: not drawn, not picked, counted; and shows it again
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${onEdge(m.stops[k]!).join(", ")})`);
      await p.page.click(`${strow(k)} input[type=checkbox]`);
      const hidden = await stopsNow(p);
      expect(hidden.visible, `${name} hidden`).toEqual(names.map((_, j) => j !== k));
      expect(hidden.stops[k]!.lines, `${name}: not drawn while hidden`).toBeNull();
      expect(await card()).toContain(`Stops: ${names.length} (${names.length - 1} of ${names.length} shown)`);
      if (w === 1400) {
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.stop, `${name}: not picked while hidden`).not.toBe(k);
        await p.shot(`stop-hidden-${w}-${k}`);
      }
      await p.page.click(`${strow(k)} input[type=checkbox]`);
      expect((await stopsNow(p)).visible[k]).toBe(true);
      expect((await stopsNow(p)).stops[k]!.lines).toEqual(m.stops[k]!.lines);
      await p.page.mouse.move(2, h - 2);
      await expect.poll(async () => (await stopsNow(p)).marked, { message: `${name}: the pointer off its row` }).toBeNull();
    }
    // the other way: the pointer on a block's edge marks its row (at 360 px
    // the column, which covers the view, closed first)
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    for (const [k, name] of names.entries()) {
      const d = await stopsNow(p);
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${onEdge(d.stops[k]!).join(", ")})`);
      await p.page.mouse.move(at.x, at.y);
      await expect.poll(async () => (await stopsNow(p)).marked, { message: `${name}: the pointer on its block marks it` }).toBe(k);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.stop, `${name} under the pointer`).toBe(k);
      expect(pick.chooses, `${name}: a click chooses it`).toEqual({ kind: "stop", index: k });
      expect((await stopsNow(p)).rows[k], `${name}: its row marked from the view`).toContain("hovered");
      // its tooltip: its two faces and its stop_force at the frame
      const tip = await p.page.locator("#tooltip").textContent();
      expect(tip, `${name}'s tooltip`).toContain(name);
      expect(tip, `${name}'s tooltip names its force`).toContain("closed: stop_force");
      await p.shot(`stop-view-hover-${w}-${k}`);
    }
    if (w === 360) await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.mouse.move(2, h - 2);
    await expect.poll(async () => (await stopsNow(p)).marked).toBeNull();
    // a click on its row's name chooses it: its blocks drawn again in the
    // selection's colour, its read-out its stop_force
    for (const [k, name] of names.entries()) {
      await p.page.click(`${strow(k)} .component-name`);
      await expect.poll(async () => (await p.ev<any>("window.__involve.selection()")).key, { message: `${name} chosen from its row` }).toBe(`stop:${k}`);
      const chosen = await p.ev<any>("window.__involve.stops()");
      expect(chosen.mark?.index, `${name}: its mark drawn`).toBe(k);
      await p.shot(`stop-chosen-${w}-${k}`);
    }
    console.log(`${w} x ${h}: the magnet at frame ${at3}; its stop's force ${d0.stops[0]!.force} N; its row "${await p.page.getAttribute(`${strow(0)} .component-name`, "title")}"`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// A stop hidden is kept hidden by a reload, as a contact is (viewmemory.ts
// hiddenStops).
test("a reload keeps a stop hidden", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.magnet);
  await p.page.click(`${strow(0)} input[type=checkbox]`);
  expect((await stopsNow(p)).visible).toEqual([false]);
  await p.page.reload();
  await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.ready && s.complete; })()", undefined, { timeout: 120_000 });
  await expect.poll(async () => (await stopsNow(p)).visible).toEqual([false]);
  expect(await p.page.locator(`${strow(0)} input[type=checkbox]`).isChecked()).toBe(false);
  expect((await stopsNow(p)).stops[0]!.lines).toBeNull();
  await p.page.click(`${strow(0)} input[type=checkbox]`);
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

// A stop's blocks placed by their bodies' poses each frame: at the magnet
// latch's first frame, a third in (the door held) and its last (the door
// pulled off), each face's drawn centre, taken back into its body's own
// frame at that frame (viewer.ts bodyLocal), is the face's centre as the
// server gives it (`/api/nodes?stops=1`: a rectangle's point + u (u0 + u1)
// / 2 + v (v0 + v1) / 2), and the door's block moves with the door.
test("a stop's blocks are placed by their bodies' poses each frame", async ({ browser }) => {
  const p = await Page.make(browser);
  const scene = JSON.parse(fs.readFileSync(MAGNET, "utf8"));
  const n = Math.round(scene.scenario.duration * scene.scenario.output_rate);
  type Face = { point: number[]; normal: number[]; u: number[]; u0: number; u1: number; v0: number; v1: number };
  type Info = { body_a_index: number; face_a: Face; body_b_index: number; face_b: Face };
  const centre = (f: Face): number[] => {
    const v = [f.normal[1]! * f.u[2]! - f.normal[2]! * f.u[1]!, f.normal[2]! * f.u[0]! - f.normal[0]! * f.u[2]!, f.normal[0]! * f.u[1]! - f.normal[1]! * f.u[0]!];
    return [0, 1, 2].map((i) => f.point[i]! + (f.u[i]! * (f.u0 + f.u1)) / 2 + (v[i]! * (f.v0 + f.v1)) / 2);
  };
  const doorAt: number[][] = [];
  let worst = 0;
  for (const frame of [0, Math.round(n / 3), n - 1]) {
    await p.open(ids.magnet, frame);
    const d = await p.ev<{ info: Info[]; stops: { centres: number[][] | null }[] }>("window.__involve.stops()");
    const info = d.info[0]!;
    const cs = d.stops[0]!.centres!;
    expect(cs.length, "both faces drawn").toBe(2);
    for (const [k, i, f] of [
      [0, info.body_a_index, info.face_a],
      [1, info.body_b_index, info.face_b],
    ] as const) {
      const local = await p.ev<number[]>(`window.__involve.bodyLocal(${i}, ${cs[k]!.join(", ")})`);
      const want = centre(f);
      const off = Math.hypot(local[0]! - want[0]!, local[1]! - want[1]!, local[2]! - want[2]!);
      worst = Math.max(worst, off);
      expect(off, `frame ${frame}, face ${k}: its centre in its body's frame`).toBeLessThan(1e-6);
    }
    doorAt.push(cs[1]!);
  }
  const moved = Math.hypot(doorAt[2]![0]! - doorAt[0]![0]!, doorAt[2]![1]! - doorAt[0]![1]!, doorAt[2]![2]! - doorAt[0]![2]!);
  expect(moved, "the door's block moved with the door, pulled off its seat").toBeGreaterThan(1e-4);
  console.log(`the magnet latch: each face's centre within ${worst.toExponential(2)} m of its body's frame's at frames 0, ${Math.round(n / 3)} and ${n - 1}; the door's block moved ${(moved * 1000).toFixed(3)} mm`);
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

// ---- a joint's mark carried by its body's row (rung AC.9)

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a joint's mark shows and hides with its body's row, and a click on it chooses the body, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    type J = { drawn: { body: number; kind: string; segments: number[][][] | null; chosen: boolean }[] };
    const jd = (): Promise<J> => p.ev("window.__involve.joints()");
    for (const [run, kind, words] of [
      [ids.gimbal, "universal", "universal joint: a about (0 0 1), b about (1 0 0), through (0 0 0); drawn as its cross at the point, shown and hidden with the body"],
      [ids.conical, "ball", "ball joint: turns every way about (0 0 0) (rx ry rz, its turn's rotation vector); drawn as its socket at the point, shown and hidden with the body"],
    ] as const) {
      await p.open(run, 100);
      const j0 = await jd();
      expect(j0.drawn.map((d) => d.kind)).toEqual([kind]);
      expect(j0.drawn[0]!.segments, "drawn").not.toBeNull();
      const b = j0.drawn[0]!.body;
      // its body's row says what it carries
      const brow = `#bodyList .component-item:nth-child(${b + 1})`;
      const title = (await p.page.getAttribute(`${brow} .component-name`, "title")) ?? "";
      expect(title).toContain(words);
      expect(await p.page.locator(`${brow} .component-kind`).textContent()).toContain(kind);
      // a click on its mark chooses the body (1400: the column beside the
      // view); its last segment, clear of the body's marker's middle
      if (w === 1400) {
        const seg = j0.drawn[0]!.segments!.at(-1)!;
        const pt = [0, 1, 2].map((k) => seg[0]![k]! + 0.9 * (seg[1]![k]! - seg[0]![k]!));
        await p.ev(`window.__involve.focus(${pt.join(", ")}, ${kind === "ball" ? 0.3 : 0.08})`);
        const seg2 = (await jd()).drawn[0]!.segments!.at(-1)!;
        const pt2 = [0, 1, 2].map((k) => seg2[0]![k]! + 0.9 * (seg2[1]![k]! - seg2[0]![k]!));
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${pt2.join(", ")})`);
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.joint, JSON.stringify(pick)).toBe(0);
        expect(pick.chooses).toEqual({ kind: "body", index: b });
      }
      // the body's box hides the mark, and shows it again
      await p.page.click(`${brow} input[type=checkbox]`);
      expect((await jd()).drawn[0]!.segments, "hidden with its body").toBeNull();
      await p.shot(`joint-${kind}-hidden-${w}`);
      await p.page.click(`${brow} input[type=checkbox]`);
      expect((await jd()).drawn[0]!.segments, "shown with its body").not.toBeNull();
      await p.shot(`joint-${kind}-shown-${w}`);
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}

// Rung AH.7 (1.23.0, the batch's item 4, the owner's ruling Q3 (a)): the
// panel's choices for every kind it lists.  On the runs above, one of each
// kind (a body, a cable and a spring on the spring run, a belt, a coupling,
// a pin, a slot, a joint spring, a contact at the latch's middle frame, a
// law, a force law and a stop): each row's colour control picks a colour,
// and the part is drawn in it (each kind's own test hook), its swatch and
// words say it is the session's, the choice is held (`choices()`); the
// reset at Components' head gives each its own colour again, drawn as it
// was.  Every request the page made meanwhile is searched for the colours
// picked: none carries one (the choices are never sent).  At 1400 x 900 and
// 360 x 740 in both themes, the panel shot with the colours chosen.
//
// Attempt 2 (the verifier's defect 1): a carried kind (components.ts
// CARRIED) goes with its carrier's row, so the colour picked on the row
// colours it too: the stroke's twisted segment (and the runners on such a
// segment, drawn in its fibres' colour off the tube's) in its cord's colour
// picked, the lead screw's line in its body's (jointMarkColours of the
// body's colour, not the hex itself: it moves off its own and comes back).
// Rung AH.9 (AH.7's verifier's note 4): the runners, which the twist
// fixture lacks, by a test of their own below.
type Carried = { what: string; drawn: (p: Page) => Promise<string | null>; same: boolean };
type ChoiceCase = { run: keyof typeof ids; frame?: () => number; parts: { list: string; section: string; name: (p: Page) => Promise<string>; drawn: (p: Page) => Promise<string | null>; carried?: Carried }[] };
const first = (hook: string, field: string): ((p: Page) => Promise<string>) => async (p) => (await p.ev<any>(`window.__involve.${hook}()`))[field][0].name;
const CHOICE_CASES: ChoiceCase[] = [
  {
    run: "run",
    parts: [
      { list: "#bodyList", section: "bodies", name: async (p) => (await p.ev<any>("window.__involve.state()")).run ? (await p.ev<string>("document.querySelector('#bodyList .component-item:last-child .component-pick').dataset.row")) : "", drawn: async (p) => (await p.ev<any>("window.__involve.colours()")).drawn.bodies.at(-1) },
      { list: "#cableList", section: "cables", name: async (p) => p.ev<string>("document.querySelector('#cableList .component-pick').dataset.row"), drawn: async (p) => (await p.ev<any>("window.__involve.colours()")).drawn.cables[0] },
      { list: "#springList", section: "springs", name: first("springs", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.colours()")).drawn.springs[0] },
    ],
  },
  {
    run: "twist",
    frame: () => TWIST_FRAME,
    parts: [{ list: "#cableList", section: "cables", name: async (p) => (await p.ev<any>("window.__involve.twists()")).info[0].cable, drawn: cordDrawn, carried: { what: "its twisted segment", drawn: async (p) => (await p.ev<any>("window.__involve.twists()")).drawn[0].colour, same: true } }],
  },
  {
    run: "lift",
    parts: [{ list: "#bodyList", section: "bodies", name: async (p) => (await p.ev<any>("window.__involve.screws()")).info[0].name, drawn: async (p) => (await p.ev<any>("window.__involve.colours()")).drawn.bodies[(await p.ev<any>("window.__involve.screws()")).drawn[0].body], carried: { what: "its screw", drawn: async (p) => (await p.ev<any>("window.__involve.screws()")).drawn[0].colour, same: false } }],
  },
  { run: "belt", parts: [{ list: "#cableList", section: "cables", name: async (p) => p.ev<string>("document.querySelector('#cableList .component-pick').dataset.row"), drawn: async (p) => (await p.ev<any>("window.__involve.colours()")).drawn.cables[0] }] },
  { run: "train", parts: [{ list: "#couplingList", section: "couplings", name: first("couplings", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.couplings()")).couplings[0].colour }] },
  { run: "fourbar", parts: [{ list: "#pinList", section: "pins", name: first("pins", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.pins()")).pins[0].colour }] },
  { run: "slot", parts: [{ list: "#pinList", section: "pins", name: first("pins", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.pins()")).pins[0].colour }] },
  { run: "lid", parts: [{ list: "#springList", section: "springs", name: first("jointSprings", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.jointSprings()")).springs[0].colour }] },
  { run: "latch", frame: () => Math.round(latchFrames / 2), parts: [{ list: "#contactList", section: "contacts", name: first("contacts", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.contacts()")).contacts[0].colour }] },
  { run: "ratchet", parts: [{ list: "#lawList", section: "laws", name: first("laws", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.laws()")).laws[0].colour }] },
  {
    run: "magnet",
    parts: [
      { list: "#forceList", section: "forces", name: first("forces", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.forces()")).forces[0].colour },
      { list: "#stopList", section: "stops", name: first("stops", "info"), drawn: async (p) => (await p.ev<any>("window.__involve.stops()")).stops[0].colour },
    ],
  },
];
/** The stroke's frame at which its twisted segment is drawn (the run's
 *  series hold its twist and length; the verifier's probe's frame). */
const TWIST_FRAME = 5;
/** The twist run's cord as drawn, by its index among the cables. */
async function cordDrawn(p: Page): Promise<string | null> {
  const t = await p.ev<any>("window.__involve.twists()");
  return (await p.ev<any>("window.__involve.colours()")).drawn.cables[t.info[0].cable_index];
}
/** A colour for the `n`th part picked, apart from every palette's. */
const picked = (n: number): string => `#${(0x13a5c7 + n * 0x0b1f29).toString(16).slice(-6).padStart(6, "0")}`;
/** The row of `list` whose colour control is the element `name`'s. */
async function rowOf(p: Page, list: string, name: string): Promise<string> {
  const names = await p.ev<string[]>(`[...document.querySelectorAll(${JSON.stringify(`${list} .component-item`)})].map((r) => r.querySelector(".component-pick")?.dataset.row ?? "")`);
  const k = names.indexOf(name);
  expect(k, `${list}: a row for ${name} among ${JSON.stringify(names)}`).toBeGreaterThanOrEqual(0);
  return `${list} .component-item:nth-child(${k + 1})`;
}
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    test(`every kind's row in Components takes a colour for the session, drawn and said, given back by the reset and never sent, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      let n = 0;
      for (const c of CHOICE_CASES) {
        const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
        const sent: string[] = [];
        p.page.on("request", (r) => sent.push(`${r.method()} ${r.url()} ${r.postData() ?? ""}`));
        await p.open(ids[c.run], c.frame?.());
        const chosen: { row: string; section: string; name: string; before: string | null; hex: string; drawn: (p: Page) => Promise<string | null>; carried?: Carried; carriedBefore: string | null }[] = [];
        expect(await p.page.locator("#resetColours").isHidden(), `${c.run}: no reset while none is chosen`).toBe(true);
        for (const part of c.parts) {
          const name = await part.name(p);
          const row = await rowOf(p, part.list, name);
          const before = await part.drawn(p);
          expect(before, `${c.run} ${name}: drawn`).not.toBeNull();
          const hex = picked(n++);
          expect(hex).not.toBe(before);
          const carriedBefore = part.carried ? await part.carried.drawn(p) : null;
          if (part.carried) expect(carriedBefore, `${c.run} ${name}: ${part.carried.what} drawn`).not.toBeNull();
          // its control named by its element (a label where the kind has a name)
          expect(await p.page.getAttribute(`${row} .component-pick`, "aria-label")).toBe(`colour of ${name} for this session`);
          await p.page.hover("#componentsTitle");
          await p.page.locator(`${row} .component-pick`).fill(hex);
          await expect.poll(() => part.drawn(p), { message: `${c.run} ${name}: drawn in the colour picked` }).toBe(hex);
          if (part.carried?.same) await expect.poll(() => part.carried!.drawn(p), { message: `${c.run} ${name}: ${part.carried.what} in the colour picked` }).toBe(hex);
          else if (part.carried) await expect.poll(() => part.carried!.drawn(p), { message: `${c.run} ${name}: ${part.carried.what} off its own colour` }).not.toBe(carriedBefore);
          const ch = await p.ev<any>("window.__involve.choices()");
          expect(ch.colours[part.section][name], `${c.run} ${name}: held`).toBe(hex);
          const sw = await p.ev<any>(`(() => { const s = document.querySelector(${JSON.stringify(`${row} .component-color`)}); return { colour: s.dataset.colour, source: s.dataset.source, words: s.title }; })()`);
          expect(sw).toEqual({ colour: hex, source: "session", words: colourWords({ colour: hex, source: "session" }) });
          expect(await p.page.getAttribute(`${row} .component-name`, "title"), `${name}: its row's title says it`).toContain(colourWords({ colour: hex, source: "session" }));
          chosen.push({ row, section: part.section, name, before, hex, drawn: part.drawn, carried: part.carried, carriedBefore });
        }
        expect(await p.page.locator("#resetColours").isVisible(), `${c.run}: the reset shown`).toBe(true);
        await p.shot(`choices-${c.run}-${w}-${scheme}`);
        await p.page.click("#resetColours");
        for (const x of chosen) {
          await expect.poll(() => x.drawn(p), { message: `${c.run} ${x.name}: its own colour again` }).toBe(x.before);
          if (x.carried) await expect.poll(() => x.carried!.drawn(p), { message: `${c.run} ${x.name}: ${x.carried.what} in its own colour again` }).toBe(x.carriedBefore);
          expect(await p.ev<string>(`document.querySelector(${JSON.stringify(`${x.row} .component-color`)}).dataset.source`)).not.toBe("session");
        }
        expect((await p.ev<any>("window.__involve.choices()")).colours).toEqual({});
        expect(await p.page.locator("#resetColours").isHidden(), `${c.run}: the reset gone`).toBe(true);
        // nothing the panel chose went to the server
        for (const x of chosen) for (const r of sent) expect(r.toLowerCase(), `a request carrying ${x.hex}`).not.toContain(x.hex.slice(1));
        for (const r of sent) expect(r, "a request carrying the choices").not.toMatch(/colours|partsDrawn|session/);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
        await p.close();
      }
    });
  }
}

// Attempt 2 (the verifier's defect 1, its probe's second half): with the
// cables coloured by the scene (Settings' "Cable colours"), the twisted
// segment takes its cord's picked colour as under tension, and its own (the
// cord's scene colour or the route's grey) again after the reset.
test("a twisted segment takes its cord's session colour with the cables coloured by the scene too", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.page.addInitScript(() => localStorage.setItem("involve.settings", JSON.stringify({ cableColours: "scene" })));
  await p.open(ids.twist, TWIST_FRAME);
  expect((await p.ev<any>("window.__involve.colours()")).by).toBe("scene");
  const tw = async (): Promise<string | null> => (await p.ev<any>("window.__involve.twists()")).drawn[0].colour;
  const name = (await p.ev<any>("window.__involve.twists()")).info[0].cable;
  const row = await rowOf(p, "#cableList", name);
  const before = { cord: await cordDrawn(p), twist: await tw() };
  expect(before.twist, "drawn at the frame").not.toBeNull();
  await p.page.locator(`${row} .component-pick`).fill("#13a5c7");
  await expect.poll(() => cordDrawn(p)).toBe("#13a5c7");
  await expect.poll(tw, { message: "the twisted segment in its cord's colour" }).toBe("#13a5c7");
  expect((await p.ev<any>("window.__involve.twists()")).drawn[0].source).toBe("session");
  await p.page.click("#resetColours");
  await expect.poll(async () => ({ cord: await cordDrawn(p), twist: await tw() })).toEqual(before);
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

// Rung AH.9 (AH.7's verifier's note 4: the runner's following of its
// cord's session colour checked by a test, not by reading the code; the
// twist fixture has no runner, so the ladder's sleeve bunch, three sleeves
// over runners).  A runner is drawn in its sleeve's fibres' colour, the
// light or the dark one, whichever stands off the tube drawn
// (twist.ts fibreColour): so a colour picked on its cord's row moves it
// only where the tube's colour crosses that line.  A light colour and a
// dark one are picked: with each, every runner of the cord is drawn in the
// fibres' colour of its segment's tube as drawn, the session's; the light
// one flips it from its own to the dark fibre; the other cords' runners
// keep theirs; the reset gives each its own again.
test("a sleeve's runners take their fibres' colour off their cord's session colour, light and dark, and their own again after the reset", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.sleeve);
  type Rn = { drawn: { runners: { cable: number; colour: string | null }[] }; info: { cable: string; cable_index: number; node: number }[] };
  type Tw = { drawn: { colour: string | null; source: string }[]; info: { cable_index: number; segment: number }[] };
  const now = async (): Promise<{ rn: Rn; tw: Tw }> => ({ rn: await p.ev<Rn>("window.__involve.runners()"), tw: await p.ev<Tw>("window.__involve.twists()") });
  /** Each runner's colour and its segment's tube's (the one ending at its node). */
  const pairs = (x: { rn: Rn; tw: Tw }): { cable: number; runner: string | null; tube: string | null; source: string | null }[] =>
    x.rn.info.map((r, k) => {
      const t = x.tw.info.findIndex((ti) => ti.cable_index === r.cable_index && ti.segment + 1 === r.node);
      return { cable: r.cable_index, runner: x.rn.drawn.runners[k]!.colour, tube: t < 0 ? null : x.tw.drawn[t]!.colour, source: t < 0 ? null : x.tw.drawn[t]!.source };
    });
  const before = pairs(await now());
  expect(before.length, "the bunch's runners").toBeGreaterThan(0);
  for (const b of before) expect(b.runner, "drawn in its tube's fibres' colour").toBe(fibreColour(b.tube!));
  const cord = (await now()).rn.info[0]!;
  const row = await rowOf(p, "#cableList", cord.cable);
  for (const hex of ["#f4efc2", "#1c2b6e"]) {
    await p.page.locator(`${row} .component-pick`).fill(hex);
    await expect.poll(async () => pairs(await now()).filter((x) => x.cable === cord.cable_index).every((x) => x.tube === hex && x.source === "session"), { message: `${hex}: its tubes in the colour picked` }).toBe(true);
    const after = pairs(await now());
    for (const [k, a] of after.entries()) {
      if (a.cable === cord.cable_index) expect(a.runner, `${hex}: runner ${k} in the fibres' colour off the session's`).toBe(fibreColour(hex));
      else expect(a, `${hex}: runner ${k} of another cord as it was`).toEqual(before[k]);
    }
    console.log(`${cord.cable} coloured ${hex}: its runners ${fibreColour(hex)} (their own ${before.find((b) => b.cable === cord.cable_index)!.runner})`);
  }
  // the light pick drew them in the dark fibre: off their own (the light)
  expect(fibreColour("#f4efc2")).toBe(FIBRE_DARK);
  expect(before.find((b) => b.cable === cord.cable_index)!.runner).toBe(FIBRE_LIGHT);
  await p.page.click("#resetColours");
  await expect.poll(async () => pairs(await now())).toEqual(before);
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

// Rung AH.7: a colour chosen is the tab's: a reload of the run keeps it (the
// view's memory, session storage), another tab does not.
test("a colour chosen for the session is kept by a reload of the run, and not by another tab", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.run);
  const name = await p.ev<string>("document.querySelector('#springList .component-pick').dataset.row");
  await p.page.locator("#springList .component-item:nth-child(1) .component-pick").fill("#2266aa");
  await expect.poll(async () => (await p.ev<any>("window.__involve.colours()")).drawn.springs[0]).toBe("#2266aa");
  await p.page.waitForTimeout(100);
  await p.page.reload();
  await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.ready && s.complete; })()", undefined, { timeout: 120_000 });
  await expect.poll(async () => (await p.ev<any>("window.__involve.choices()")).colours).toEqual({ springs: { [name]: "#2266aa" } });
  await expect.poll(async () => (await p.ev<any>("window.__involve.colours()")).drawn.springs[0]).toBe("#2266aa");
  // the settings hold no colour
  expect((await p.ev<string | null>("localStorage.getItem('involve.settings')")) ?? "").not.toContain("2266aa");
  const q = await Page.make(browser);
  await q.open(ids.run);
  expect((await q.ev<any>("window.__involve.choices()")).colours).toEqual({});
  expect((await q.ev<any>("window.__involve.colours()")).drawn.springs[0]).not.toBe("#2266aa");
  expect([...p.errors, ...q.errors]).toEqual([]);
  await p.close();
  await q.close();
});

// Rung AH.7 (ruling Q3 (a)): Settings' "Parts drawn".  On the turning
// fixture (every display field of the turning parts) and the showing
// fixture's latch and lid (a stop's depth, the force laws' sizes): "As the
// rule sizes" draws each part as a scene without the fields is drawn, the
// camera not moved; the choice is kept in the browser's settings and a run
// opened again draws as it says, the same as the switch drew; "As the scene
// says" draws the scene's sizes again exactly; no request carries it.  Both
// themes, 1400 x 900 and 360 x 740.
async function sizesDrawn(p: Page): Promise<string> {
  return p.ev<string>(`JSON.stringify((() => {
    const i = window.__involve;
    return {
      couplings: i.couplings().couplings.map((c) => c.radii),
      pins: i.pins().pins.map((x) => [x.radius, x.length, x.walls]),
      screws: i.screws().drawn,
      stops: i.stops().stops.map((s) => [s.size, s.lines]),
      forces: i.forces().forces.map((f) => [f.size, f.lines]),
      glyphs: i.glyphs(),
    };
  })())`);
}
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    test(`Parts drawn as the rule sizes draws every part as a scene without its fields, where it is, kept and never sent, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const { turningServed, showingServed } = await import("./support");
      for (const which of ["turning", "17-latch", "22-lid"] as const) {
        const served = which === "turning" ? await turningServed() : await showingServed(which);
        const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
        const sent: string[] = [];
        p.page.on("request", (r) => sent.push(`${r.method()} ${r.url()} ${r.postData() ?? ""}`));
        try {
          const open = async (): Promise<void> => {
            await p.page.goto(`${served.url}?run=${encodeURIComponent(served.run)}&frame=0`);
            await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
            await p.page.waitForTimeout(300);
            expect((await p.ev<any>("window.__involve.state()")).error).toBeNull();
          };
          await open();
          // the stroke's framing widens a drum once the run is in: read
          // once nothing changes
          const settled = async (): Promise<string> => {
            let a = await sizesDrawn(p);
            for (;;) {
              await p.page.waitForTimeout(400);
              const b = await sizesDrawn(p);
              if (b === a) return b;
              a = b;
            }
          };
          const scene = await settled();
          const cam = JSON.stringify(await p.ev("window.__involve.camera()"));
          const settingsShown = async (): Promise<void> => {
            if (!(await p.ev<any>("window.__involve.layout()")).panels.settings) await p.ev(`window.__involve.togglePanel("settings")`);
          };
          await settingsShown();
          await p.page.selectOption("#set-partsDrawn", "rule");
          const rule = await settled();
          expect(rule, `${which}: the parts drawn at the rule's sizes`).not.toBe(scene);
          expect(JSON.stringify(await p.ev("window.__involve.camera()")), `${which}: the camera where it was`).toBe(cam);
          expect((await p.ev<any>("window.__involve.choices()")).parts).toBe("rule");
          expect(await p.ev<string | null>("localStorage.getItem('involve.settings')")).toContain('"partsDrawn":"rule"');
          await p.shot(`parts-rule-${which}-${w}-${scheme}`);
          // a run opened again draws as the setting says, as the switch drew
          await open();
          expect(await settled(), `${which}: opened as the rule sizes`).toBe(rule);
          await settingsShown();
          await p.page.selectOption("#set-partsDrawn", "scene");
          expect(await settled(), `${which}: the scene's sizes again`).toBe(scene);
          expect(await p.ev<string | null>("localStorage.getItem('involve.settings')") ?? "").not.toContain("partsDrawn");
          for (const r of sent) expect(r, "a request carrying the setting").not.toMatch(/partsDrawn|parts=|rule/);
          expect(p.errors, p.errors.join("\n")).toEqual([]);
        } finally {
          await p.close();
          await served.stop();
        }
      }
    });
  }
}
