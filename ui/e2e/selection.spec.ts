// Cables and springs selectable as bodies are, the selection shown in the
// side column (rung F.8, 1.7.0; the goal's item 5).
//
// The record of what happened before (rung F.8's report, a throwaway spec
// run against 7cb4c598's binary): a click in the view or on the row chose
// a body; a click on a cord, a spring, a cable's row or a spring's row
// chose nothing; a turn on a drum chose the drum; a double-click chose the
// body under it and fixed the pivot; an event's Frame chose nothing; a
// folded section stayed folded.  Now, for each kind (selection.ts):
//
// - from the view and from its row: chosen (its row `.selected`, its name
//   pressed), a second click lets it go, Escape lets it go;
// - a cable or a spring marked in the view as a body is: a sleeve in the
//   theme's selection colour over its drawn line (the pixels at its middle
//   change), never on a body (boxed, as before);
// - its read-out on the card: a cord's tension and length, a spring's
//   force, length and k at the frame, each number held to the frames (the
//   tension the most along the frame's cord, the spring's force and length
//   the series' own);
// - the plot defaults to it (a cord's tension, a spring's force) and lets
//   it go with it, a quantity the user chose kept; the CSV export's "the
//   plotted quantity" is it, and the read-out table carries its columns;
// - the pinned frame's comparison gives its values both ways;
// - its row revealed whichever way it was chosen: its section unfolded,
//   the column scrolled the least distance that shows it (a short window,
//   where the springs lie below the column's fold), and the 3-D view not
//   moved by it (canvas and camera held);
// - an event's Frame selects the cord or the spring it names (the faults
//   example's route_through_body names its cord; a copy of the spring
//   fixture whose hang passes its travel fires spring_travel);
// - a double-click fixes the pivot and selects nothing;
// - rung L.1 (1.8.0), the pick: what is drawn nearest under the pointer
//   is what a click chooses, cords included (pick.ts).  The top body wins
//   over one behind it at opacity 1, 0.35 and 0.05 (at 0 the one behind);
//   a cord behind a body at 0.35 is not picked until the body is hidden,
//   then it is (1.7.1 picked the cord through the body); a turn wound on
//   the drum, seen, still chooses the drum.  On the relay fixture.
// - rung L.2 (1.8.0's item 2): a click or a tap on the background lets
//   the selection go (until then it changed nothing); an orbit and a pan
//   (a drag past TAP_PIXELS) keep it, the ruler's clicks keep it, and a
//   double-click (a double tap) on the background keeps it and fixes the
//   pivot at the model's centre.  The second click on the chosen element
//   and Escape still let go.  By mouse at 1400 x 900 and by touch at
//   360 x 740 (selection.ts, clickSelection).
// - rung L.3 (1.8.0's item 3): the selection popup for a body (popup.ts).
//   A body clicked brings it up beside the pointer (up and right; above
//   the tap, centred, by touch), its name, its opacity slider and its show
//   box bound to its row's both ways and kept across a reload (the
//   opacity by name, ruling 5 (a)); Hide hides the body and lets go, its
//   row's box brings it back; it goes on Escape, a click on the
//   background, the card's x and a second click, and comes back on the
//   next pick; it follows its part through an orbit; the keyboard reaches
//   it (the first Tab), its controls named; chosen from its row (or the
//   hook), it sits at the box's top-right on screen.  The placement at
//   1400 x 860, 1000 x 700 and 360 x 740 is logged and written to
//   out/e2e/selection/L3_placement.txt for the record.
// - rung J.7 (1.9.0): a twisted segment is selected as its cord, which
//   carries it (components.ts CARRIED): from the view (a click on its tube,
//   a tap at 360 x 740), from its cord's row and from its twist_slack
//   event's Frame, each giving `cable:0`, its tube marked by a see-through
//   sleeve in the selection's colour measured on the tube's (viewer.ts
//   layTwistMarks), the event's sleeve over the tube and every chord of
//   the helix while the event is chosen; the read-out gives its twist and
//   one length, the helix's (the series' own), and the plot's menu its
//   twist and length.  On the ladder's stroke
//   (tests/cases/twist_stroke/scene.json), at frame 51, mid stroke, slack.
//
// Screenshots, in both themes, at 1400 x 900 and 360 x 740, go to
// out/e2e/selection/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, parallelogramThrough, startServer, type Server, shoot, showView, shippedScene } from "./support";
import { parseCsv } from "../src/export";
import { DOUBLE_MS } from "../src/keys";
import { PALETTES, cordMarks, type LineMark } from "../src/theme";
import { POPUP_GAP_PX } from "../src/popup";
import { twistMarkOn } from "../src/twist";
import { PIN_MARK_RADII } from "../src/viewer";

/** A selected line's sleeve as the viewer reports it (viewer.ts
 *  chosenMark), as a measured mark: its colour, opacity and which it is. */
const sleeveOf = (c: { colour: string; opacity: number; chosen: string }): LineMark => ({ colour: c.colour, opacity: c.opacity, chosen: c.chosen as LineMark["chosen"] });

const SHOTS = path.join(OUT, "selection");
const SPRING = path.join(REPO, "ui", "e2e", "fixtures", "spring.json");
/** The shipped faults scene, packed from its source (support.ts `shippedScene`). */
const FAULTS = (): string => shippedScene("faults");
const RELAY = path.join(REPO, "ui", "e2e", "fixtures", "relay.iscene");
/** Rung U.7: the ladder's gear train and its backlash pair. */
const TRAIN = path.join(REPO, "tests", "cases", "coupling_train", "scene.json");
const BACKLASH = path.join(REPO, "tests", "cases", "coupling_backlash", "scene.json");
/** Rung W.7: the ladder's four-bar, and its parallelogram driven through
 *  its flat pose (support.ts parallelogramThrough: its loop_singular). */
const FOURBAR = path.join(REPO, "tests", "cases", "fourbar", "scene.json");
/** Rung X.7: the ladder's lead screw and its torsion lid, and the lid laid
 *  at its rest with a travel it passes (its spring_travel). */
const LIFT = path.join(REPO, "tests", "cases", "screw_lift", "scene.json");
const LID = path.join(REPO, "tests", "cases", "torsion_lid", "scene.json");

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { run: "", travel: "", faults: "", scene: "", named: "", relay: "", train: "", backlash: "", fourbar: "", flat: "", lift: "", lid: "", lidtravel: "" };

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-selection-"));
  for (const d of ["run", "travel", "faults", "alone", "relay", "train", "backlash", "fourbar", "flat", "lift", "lid", "lidtravel"]) fs.mkdirSync(path.join(tmp, d));
  fs.copyFileSync(LIFT, path.join(tmp, "lift", "scene.json"));
  fs.copyFileSync(LID, path.join(tmp, "lid", "scene.json"));
  // the lid at its rest (q0 = 0) with a travel of 0.3 rad it passes on its
  // way down (crates/monitors route.rs' `lid`): one spring_travel
  const lidScene = JSON.parse(fs.readFileSync(LID, "utf8"));
  delete lidScene.tendons.springs[0].rest;
  lidScene.tendons.springs[0].max_deflection = 0.3;
  lidScene.scenario.duration = 1;
  fs.writeFileSync(path.join(tmp, "lidtravel", "scene.json"), JSON.stringify(lidScene, null, 1));
  fs.copyFileSync(FOURBAR, path.join(tmp, "fourbar", "scene.json"));
  fs.writeFileSync(path.join(tmp, "flat", "scene.json"), parallelogramThrough());
  fs.copyFileSync(TRAIN, path.join(tmp, "train", "scene.json"));
  fs.copyFileSync(BACKLASH, path.join(tmp, "backlash", "scene.json"));
  fs.copyFileSync(RELAY, path.join(tmp, "relay", "relay.iscene"));
  fs.copyFileSync(SPRING, path.join(tmp, "run", "scene.json"));
  fs.copyFileSync(SPRING, path.join(tmp, "alone", "scene.json"));
  // the hang's travel ends under its length at the lay: the run's
  // spring_travel monitor fires on it
  const scene = JSON.parse(fs.readFileSync(SPRING, "utf8"));
  const hang = scene.tendons.springs.find((s: { name: string }) => s.name === "hang");
  hang.max_length = 0.05;
  fs.writeFileSync(path.join(tmp, "travel", "scene.json"), JSON.stringify(scene, null, 2));
  fs.copyFileSync(FAULTS(), path.join(tmp, "faults", "faults.iscene"));
  // attempt 2 of rung F.8 (the verifier's probe): the faults example with
  // a spring named as each of its bodies and its cords (a name is unique
  // only within its kind; validate.rs, duplicate), each on a fixed body to
  // the world, so the run's events are the example's: Frame on an event
  // must select its cord or nothing, never the spring that shares a name
  // in its `where`
  execFileSync(BINARY, ["unpack", FAULTS(), "-o", path.join(tmp, "named")], { stdio: "ignore" });
  const named = JSON.parse(fs.readFileSync(path.join(tmp, "named", "scene.json"), "utf8"));
  const fixed = named.bodies.find((b: { kind: string }) => b.kind === "fixed").name as string;
  const shared = [...named.bodies.map((b: { name: string }) => b.name), ...named.tendons.cables.map((c: { name: string }) => c.name)] as string[];
  named.tendons.springs = shared.map((n, i) => ({ name: n, body_a: fixed, point_a: [0, 0, 0], point_b: [0, 0, 0.01 * (i + 1)], stiffness: 1, rest_length: 0.01 * (i + 1) }));
  fs.writeFileSync(path.join(tmp, "named", "scene.json"), JSON.stringify(named, null, 1));
  for (const f of [path.join(tmp, "run", "scene.json"), path.join(tmp, "travel", "scene.json"), path.join(tmp, "faults", "faults.iscene"), path.join(tmp, "named", "scene.json"), path.join(tmp, "relay", "relay.iscene"), path.join(tmp, "train", "scene.json"), path.join(tmp, "backlash", "scene.json"), path.join(tmp, "fourbar", "scene.json"), path.join(tmp, "flat", "scene.json"), path.join(tmp, "lift", "scene.json"), path.join(tmp, "lid", "scene.json"), path.join(tmp, "lidtravel", "scene.json")]) {
    try {
      execFileSync(BINARY, ["run", "--no-check", f], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
  }
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  for (const k of ["run", "travel", "faults", "named", "relay", "train", "backlash", "fourbar", "flat", "lift", "lid", "lidtravel"] as const) ids[k] = list.runs.find((r) => r.path.startsWith(`${k}/`) && r.kind !== "scene")?.id ?? "";
  ids.scene = list.runs.find((r) => r.path.startsWith("alone/"))?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

type Pt = { x: number; y: number };

class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser, opts: BrowserContextOptions = {}): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 900 }, acceptDownloads: true, ...opts });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(id: string, frame = 0): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    expect((await this.ev<any>("window.__involve.state()")).error).toBeNull();
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  }
  sel(): Promise<any> {
    return this.ev("window.__involve.selection()");
  }
  /** A click in the view, after the double-click's time from the last. */
  async click(at: Pt): Promise<void> {
    await this.page.waitForTimeout(DOUBLE_MS + 100);
    await this.page.mouse.click(at.x, at.y);
    await this.frames();
  }
  /** The middle of cord `j`'s middle segment, on screen. */
  cablePoint(j: number): Promise<Pt> {
    return this.ev(`(() => { const p = window.__involve.viewer.current.cables[${j}].points; const n = p.length / 3; const a = Math.floor((n - 1) / 2);
      return window.__involve.toClient((p[3*a]+p[3*a+3])/2, (p[3*a+1]+p[3*a+4])/2, (p[3*a+2]+p[3*a+5])/2); })()`);
  }
  /** The middle of spring `k`'s axis, on screen. */
  springPoint(k: number): Promise<Pt> {
    return this.ev(`(() => { const e = window.__involve.springs().drawn[${k}].ends; return window.__involve.toClient((e[0][0]+e[1][0])/2, (e[0][1]+e[1][1])/2, (e[0][2]+e[1][2])/2); })()`);
  }
  /** Body `i`'s centre of mass at the frame shown, on screen. */
  bodyPoint(i: number): Promise<Pt> {
    return this.ev(`(() => { const X = window.__involve.viewer.current.X; return window.__involve.toClient(X[${3 * i}], X[${3 * i + 1}], X[${3 * i + 2}]); })()`);
  }
  /** The canvas's RGB at a client point. */
  pixel(at: Pt): Promise<number[]> {
    return this.ev(`(() => {
      const c = document.querySelector("#view canvas"); const r = c.getBoundingClientRect();
      const o = document.createElement("canvas"); o.width = c.width; o.height = c.height;
      const g = o.getContext("2d"); g.drawImage(c, 0, 0);
      const k = c.width / r.width;
      const d = g.getImageData(Math.round((${at.x} - r.left) * k), Math.round((${at.y} - r.top) * k), 1, 1).data;
      return [d[0], d[1], d[2]];
    })()`);
  }
  /** The camera and canvas: what a selection must not move. */
  still(): Promise<number[]> {
    return this.ev(`(() => { const c = document.querySelector("#view canvas"); const r = c.getBoundingClientRect(); const v = window.__involve.viewer; const cam = v.camera; cam.updateMatrixWorld();
      return [c.width, c.height, r.left, r.top, r.width, r.height, ...cam.position.toArray(), ...v.controls.target.toArray(), ...cam.quaternion.toArray(), ...cam.projectionMatrix.elements]; })()`);
  }
  readout(): Promise<string | null> {
    return this.ev<any>("window.__involve.readout()").then((r) => r.shown);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** Whether row `k` of a list is in sight in the column: inside its box
 *  and not under the "more below" cue while there is more below (the cue
 *  lies over the box's bottom: style.css .scroll-more). */
const inSightJs = (list: string, k: number): string =>
  `(() => { const box = document.getElementById('components'); const b = box.getBoundingClientRect(); const r = document.querySelectorAll('#LIST .component-item')[K].getBoundingClientRect(); const cue = box.querySelector(':scope > .scroll-more'); const more = box.scrollHeight - (box.scrollTop + box.clientHeight) > 2; const bottom = more && cue ? b.bottom - parseFloat(getComputedStyle(cue).height) : b.bottom; return r.top >= b.top - 0.5 && r.bottom <= bottom + 0.5; })()`.replace("LIST", list).replace("K", String(k));

const rowsOf = (s: any, kind: string): number[] => (s.rows[kind] as boolean[]).flatMap((on, i) => (on ? [i] : []));

/** A number and its unit from a read-out's words, in SI (N, m). */
function si(words: string): number {
  const m = /(-?[\d.]+) (mN|N|kN|mm|m)\b/.exec(words);
  expect(m, words).not.toBeNull();
  const scale: Record<string, number> = { mN: 1e-3, N: 1, kN: 1e3, mm: 1e-3, m: 1 };
  return Number(m![1]) * scale[m![2]!]!;
}
/** The last place of a number in words, in SI. */
function place(words: string): number {
  const m = /(-?[\d.]+) (mN|N|kN|mm|m)\b/.exec(words)!;
  const scale: Record<string, number> = { mN: 1e-3, N: 1, kN: 1e3, mm: 1e-3, m: 1 };
  return 10 ** -(m[1]!.split(".")[1]?.length ?? 0) * scale[m[2]!]!;
}

test("a body: chosen from the view and from its row, let go by a second click and by Escape; the plot left as it was", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const w = names.indexOf("Weight");
    await p.click(await p.bodyPoint(w));
    let s = await p.sel();
    expect(s.key, "a click on the weight").toBe(`body:${w}`);
    expect(rowsOf(s, "body")).toEqual([w]);
    expect(s.chosen, "a body is boxed, not sleeved").toBeNull();
    expect((await p.ev<any>("window.__involve.eventMark()")).drawn.selection?.body).toBe(w);
    expect(await p.readout()).toContain("Weight (slide)");
    expect((await p.ev<any>("window.__involve.plot()")).key, "a body's selection leaves the plot").toBeNull();
    await p.click(await p.bodyPoint(w));
    expect((await p.sel()).key, "a second click lets it go").toBe("");
    // from its row
    await showView(p.page, "bodies");
    await p.page.locator("#bodyList .component-name").nth(w).click();
    s = await p.sel();
    expect(s.key).toBe(`body:${w}`);
    expect(await p.page.locator("#bodyList .component-name").nth(w).getAttribute("aria-pressed")).toBe("true");
    await p.ev("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("Escape");
    expect((await p.sel()).key, "Escape lets it go").toBe("");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a cable: chosen from the view and from its row, marked, read out, plotted by default, exported, compared with the pinned frame, let go", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const at = await p.cablePoint(0);
    const before = await p.pixel(at);
    const view0 = await p.still();
    await p.click(at);
    let s = await p.sel();
    expect(s.key, "a click on the cord").toBe("cable:0");
    expect(rowsOf(s, "cable")).toEqual([0]);
    expect(rowsOf(s, "body")).toEqual([]);
    // marked in the view: the sleeve, the theme's selection colour as
    // measured on the cord as drawn (rung F.9, theme.ts cordMarks: on its
    // blend, a fallback candidate where no step shows), at least MARK_SLEEVE_PX
    // across where the cord is thinner
    expect(s.chosen?.kind).toBe("cable");
    expect(sleeveOf(s.chosen)).toEqual(cordMarks(PALETTES.dark, s.chosen.under.colour, s.chosen.under.drawn).selection);
    expect(s.chosen.radius).toBeGreaterThanOrEqual(4 * s.chosen.pixelM * 0.999);
    const after = await p.pixel(at);
    console.log(`the cord's middle: ${before} unselected, ${after} selected (the sleeve ${s.chosen.colour}, ${s.chosen.chosen}, opacity ${s.chosen.opacity}, over ${s.chosen.under.colour} as a ${s.chosen.under.drawn})`);
    expect(after, "the mark drawn over the cord").not.toEqual(before);
    expect(await p.still(), "the view did not move").toEqual(view0);
    // read out: the tension the most along the frame's cord, its length
    const text = (await p.readout())!;
    expect(text).toContain("frame (cable)");
    const lines: string[] = await p.ev("[...document.querySelectorAll('#readoutLines > div')].map((d) => d.textContent)");
    console.log(`cable read-out: ${lines.join(" | ")}`);
    const tLine = lines.find((l) => l.startsWith("tension"))!;
    const T = await p.ev<number>("Math.max(...window.__involve.viewer.current.cables[0].tension)");
    expect(Math.abs(si(tLine) - T)).toBeLessThanOrEqual(place(tLine) / 2 + Math.abs(T) * 1e-6);
    const lLine = lines.find((l) => l.startsWith("length"))!;
    const L = await p.ev<number>("(() => { const r = window.__involve.ropes()[0]; let s = 0; for (let k = 0; k + 5 < r.points.length; k += 3) s += Math.hypot(r.points[k+3]-r.points[k], r.points[k+4]-r.points[k+1], r.points[k+5]-r.points[k+2]); return s + r.undrawn; })()");
    expect(Math.abs(si(lLine) - L)).toBeLessThanOrEqual(place(lLine) / 2 + 1e-9);
    // the plot defaults to its tension; the export's plotted quantity is it
    let plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key).toBe("tension:0");
    expect(plot.hidden).toBe(false);
    expect((await p.sel()).plotAuto).toBe(true);
    const tPlot = (await p.ev<any>("window.__involve.table('plot')"))!;
    expect(parseCsv(tPlot.text)[0]!.slice(1)).toEqual(["frame", "frame: tension, the largest along it (N)"]);
    const tRead = (await p.ev<any>("window.__involve.table('readout')"))!;
    expect(parseCsv(tRead.text)[0]!.at(-1), "the read-out table carries the cord").toBe("frame: tension, the largest along it (N)");
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    expect(await p.page.locator("#tableWhat option").nth(1).textContent()).toBe("every body's read-out and frame's");
    await p.page.click("#exportToggle");
    await p.shot("cable_view_dark_1400");
    // a second click lets it go, and the plot it put there with it
    await p.click(at);
    s = await p.sel();
    expect(s.key).toBe("");
    expect(s.chosen).toBeNull();
    expect((await p.ev<any>("window.__involve.plot()")).key).toBeNull();
    expect(await p.pixel(at), "the mark gone").toEqual(before);
    // from its row; the pinned frame compared; Escape lets it go
    await showView(p.page, "bodies");
    await p.page.locator("#cableList .component-name").first().click();
    expect((await p.sel()).key).toBe("cable:0");
    expect(await p.page.locator("#cableList .component-item").first().getAttribute("class")).toContain("selected");
    const n = (await p.ev<any>("window.__involve.state()")).frames as number;
    await p.ev("window.__involve.setPin(0)");
    await p.ev(`window.__involve.seek(${n - 1})`);
    await p.page.waitForFunction(`window.__involve.state().frame === ${n - 1}`);
    await p.frames();
    const cmp: string[] = await p.ev("[...document.querySelectorAll('#readoutLines > div.compare')].map((d) => d.textContent)");
    console.log(`cable compared: ${cmp.join(" | ")}`);
    expect(cmp[0]).toMatch(/^pinned frame 0, t = /);
    expect(cmp.some((l) => /^tension: .+ now, .+ pinned, difference /.test(l))).toBe(true);
    expect(cmp.some((l) => /^length: .+ now, .+ pinned, difference /.test(l))).toBe(true);
    await p.shot("cable_row_pinned_dark_1400");
    await p.ev("window.__involve.setPin(null)");
    await p.ev("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("Escape");
    expect((await p.sel()).key).toBe("");
    // a quantity the user chose is kept through a selection
    await p.page.selectOption("#plotQuantity", "spring_length:1");
    await p.page.locator("#cableList .component-name").first().click();
    plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key, "the user's quantity kept").toBe("spring_length:1");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a spring: chosen from the view and from its row, marked, read out, plotted by default, exported, compared, let go", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const at = await p.springPoint(0);
    const before = await p.pixel(at);
    await p.click(at);
    let s = await p.sel();
    expect(s.key, "a click on the hang").toBe("spring:0");
    expect(rowsOf(s, "spring")).toEqual([0]);
    expect(s.chosen?.kind).toBe("spring");
    expect(await p.pixel(at), "the coil marked").not.toEqual(before);
    const lines: string[] = await p.ev("[...document.querySelectorAll('#readoutLines > div')].map((d) => d.textContent)");
    console.log(`spring read-out: ${lines.join(" | ")}`);
    expect(await p.readout()).toContain("hang (spring)");
    // its force and length the series' own at the frame (tendon.npz through
    // /api/turns?springs=1), k the scene's
    const plotted = await p.ev<any>("window.__involve.plot()");
    expect(plotted.key, "the plot defaults to its force").toBe("spring_force:0");
    const F = plotted.values[0] as number;
    const fLine = lines.find((l) => l.startsWith("force"))!;
    expect(Math.abs(si(fLine) - F)).toBeLessThanOrEqual(place(fLine) / 2 + Math.abs(F) * 1e-6);
    expect(lines.some((l) => l.startsWith("k: 50 N/m"))).toBe(true);
    const lLine = lines.find((l) => l.startsWith("length"))!;
    const drawnL = await p.ev<number>("(() => { const e = window.__involve.springs().drawn[0].ends; return Math.hypot(e[1][0]-e[0][0], e[1][1]-e[0][1], e[1][2]-e[0][2]); })()");
    // the series' length is float32, the drawn one from the frame's float32 pose
    expect(Math.abs(si(lLine) - drawnL)).toBeLessThanOrEqual(place(lLine) / 2 + 1e-6);
    const tRead = (await p.ev<any>("window.__involve.table('readout')"))!;
    expect(parseCsv(tRead.text)[0]!.slice(-2)).toEqual(["hang: spring force (N)", "hang: spring length (mm)"]);
    await p.shot("spring_view_dark_1400");
    await p.click(at);
    expect((await p.sel()).key, "a second click lets it go").toBe("");
    expect((await p.ev<any>("window.__involve.plot()")).key).toBeNull();
    // from its row, compared with the pinned frame, Escape
    await showView(p.page, "bodies");
    await p.page.locator("#springList .component-name").nth(1).click();
    s = await p.sel();
    expect(s.key).toBe("spring:1");
    expect(await p.page.locator("#springList .component-name").nth(1).getAttribute("aria-pressed")).toBe("true");
    expect((await p.ev<any>("window.__involve.plot()")).key).toBe("spring_force:1");
    const n = (await p.ev<any>("window.__involve.state()")).frames as number;
    await p.ev("window.__involve.setPin(0)");
    await p.ev(`window.__involve.seek(${n - 1})`);
    await p.page.waitForFunction(`window.__involve.state().frame === ${n - 1}`);
    await p.frames();
    const cmp: string[] = await p.ev("[...document.querySelectorAll('#readoutLines > div.compare')].map((d) => d.textContent)");
    console.log(`spring compared: ${cmp.join(" | ")}`);
    expect(cmp.some((l) => /^force: .+ now, .+ pinned, difference /.test(l))).toBe(true);
    expect(cmp.some((l) => /^length: .+ now, .+ pinned, difference /.test(l))).toBe(true);
    await p.ev("window.__involve.setPin(null)");
    await p.ev("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("Escape");
    expect((await p.sel()).key).toBe("");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a scene alone: a cable and a spring read out with what a scene has (lengths as laid, no tension)", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.scene);
    await p.ev("window.__involve.choose('cable', 0)");
    let t = (await p.readout())!;
    expect(t).toContain("tension: none in a scene alone");
    expect(t).toContain("length as laid: ");
    await p.ev("window.__involve.choose('spring', 1)");
    t = (await p.readout())!;
    expect(t).toContain("side (spring)");
    expect(t).toContain("k: 20 N/m, rest length 50.00 mm");
    // with a rest length, the force the lay implies, k (L - L0), said so
    // (rung F.8, attempt 3): derived from the card's own length and k
    const laid = /length as laid: ([0-9.]+) mm/.exec(t);
    expect(laid, "the spring's length as laid").not.toBeNull();
    const f = 20 * (Number(laid![1]) / 1000 - 0.05);
    expect(t).toMatch(/force: k \(L - L0\) -?[0-9.]+ m?N, (stretched|compressed|at rest) at the lay/);
    expect(t).toContain(f > 0 ? "stretched at the lay" : f < 0 ? "compressed at the lay" : "at rest at the lay");
    expect((await p.ev<any>("window.__involve.plot()")).key, "no plot for a scene alone").toBeNull();
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the row revealed whichever way chosen: its section unfolded and the column scrolled to it, the view held", async ({ browser }) => {
  // a short window: the column holds the Bodies and Cables, the Springs
  // lie under its fold
  const p = await Page.make(browser, { viewport: { width: 1400, height: 250 } });
  try {
    await p.open(ids.run);
    await showView(p.page, "bodies");
    const box = await p.ev<any>("(() => { const b = document.getElementById('components'); return { client: b.clientHeight, scroll: b.scrollHeight }; })()");
    console.log(`the column: ${box.client} px shown of ${box.scroll}`);
    expect(box.scroll, "the column scrolls at this height").toBeGreaterThan(box.client);
    await p.page.click("#secSprings"); // folded
    expect((await p.sel()).sections.spring).toBe(false);
    const view0 = await p.still();
    // from the view
    await p.click(await p.springPoint(1));
    let s = await p.sel();
    expect(s.key).toBe("spring:1");
    expect(s.sections.spring, "its section unfolded").toBe(true);
    const inSight = (): Promise<boolean> => p.ev(inSightJs("springList", 1));
    expect(await inSight(), "its row in sight").toBe(true);
    expect(s.scroll, "the column scrolled").toBeGreaterThan(0);
    expect(await p.still(), "the view did not move").toEqual(view0);
    expect(await p.ev<number>("document.scrollingElement.scrollTop"), "the page did not scroll").toBe(0);
    await p.shot("reveal_spring_from_view");
    // back to the top, then a body from the view: scrolled up to it
    await p.ev("window.__involve.choose(null)");
    await p.ev("document.getElementById('components').scrollTop = 1e6");
    await p.click(await p.bodyPoint(2));
    s = await p.sel();
    expect(s.key).toBe("body:2");
    expect(await p.ev<boolean>(inSightJs("bodyList", 2))).toBe(true);
    expect(await p.still()).toEqual(view0);
    // the column closed: a choice opens nothing; opened, it shows the row
    await p.ev("window.__involve.choose(null)");
    await p.ev(`window.__involve.togglePanel("bodies")`); // closes it
    expect((await p.ev<any>("window.__involve.layout()")).panels.bodies).toBe(false);
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.click(await p.cablePoint(0));
    expect((await p.sel()).key).toBe("cable:0");
    expect((await p.ev<any>("window.__involve.layout()")).panels.bodies, "the column not opened").toBe(false);
    await p.ev("document.getElementById('components').scrollTop = 1e6");
    await showView(p.page, "bodies");
    expect(await p.ev<boolean>(inSightJs("cableList", 0)), "opened, the row in sight").toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("an event's Frame selects the cord or the spring it names, and reveals its row", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    for (const [id, kind, want] of [
      [ids.travel, "spring_travel", "spring:0"],
      [ids.faults, "route_through_body", null],
    ] as const) {
      await p.open(id);
      await showView(p.page, "bodies");
      await p.page.click(want ? "#secSprings" : "#secCables"); // folded
      await showView(p.page, "controls");
      const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
      const k = evs.findIndex((t) => t.includes(kind));
      expect(k, `${kind} among ${evs.length} events`).toBeGreaterThanOrEqual(0);
      await p.page.locator("#eventList .event-item").nth(k).click();
      await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
      expect((await p.sel()).key, "choosing the event selects nothing").toBe("");
      await p.page.click("#eventFrame");
      await p.frames();
      const s = await p.sel();
      const mark = (await p.ev<any>("window.__involve.eventMark()")).mark;
      const expected = want ?? `cable:${mark.cable}`;
      console.log(`${kind}: Frame selected ${s.key} (${s.name})`);
      expect(s.key).toBe(expected);
      expect(s.sections[want ? "spring" : "cable"], "its section unfolded").toBe(true);
      if (!want) {
        // a loaded cord's read-out: its tension the most along the frame's
        // cord (the spring fixture's cord is slack throughout, and so is
        // the event's): the run's most loaded cord (its peak by /api/run)
        // chosen by its row, at the frame where the plot, its tension by
        // default, is largest
        const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(id)}`)).json()) as { cables: { name: string; tension_max: number | null }[] };
        const j = run.cables.reduce((a, c, i) => ((c.tension_max ?? -1) > (run.cables[a]!.tension_max ?? -1) ? i : a), 0);
        await showView(p.page, "bodies");
        await p.page.locator("#cableList .component-name").nth(j).click();
        expect((await p.sel()).key).toBe(`cable:${j}`);
        const plot = await p.ev<any>("window.__involve.plot()");
        expect(plot.key).toBe(`tension:${j}`);
        const vals = plot.values as (number | null)[];
        const top = vals.reduce<number>((a, v, i) => (v !== null && v > (vals[a] ?? -Infinity) ? i : a), 0);
        await p.ev(`window.__involve.seek(${top})`);
        await p.page.waitForFunction(`window.__involve.state().frame === ${top}`);
        await p.frames();
        const lines: string[] = await p.ev("[...document.querySelectorAll('#readoutLines > div')].map((d) => d.textContent)");
        console.log(`${run.cables[j]!.name} at frame ${top}: ${lines.join(" | ")}`);
        const tLine = lines.find((l) => l.startsWith("tension"))!;
        const T = await p.ev<number>(`Math.max(...window.__involve.viewer.current.cables[${j}].tension)`);
        expect(T, "a loaded cord").toBeGreaterThan(0);
        expect(Math.abs(si(tLine) - T)).toBeLessThanOrEqual(place(tLine) / 2 + Math.abs(T) * 1e-6);
        // attempt 2 of rung F.8 (the verifier's probe): its box unticked,
        // the card's length goes with the laid rope ("-"), at this frame
        // and the next; ticked again, the length comes back, at once
        const lengthLine = async (): Promise<string> => (await p.ev<string[]>("[...document.querySelectorAll('#readoutLines > div')].map((d) => d.textContent)")).find((l) => l.startsWith("length"))!;
        const shownLength = await lengthLine();
        const box = p.page.locator("#cableList .component-item").nth(j).locator("input[type=checkbox]");
        await box.click();
        const hidden = await lengthLine();
        const next = top + 1 < vals.length ? top + 1 : top - 1;
        await p.ev(`window.__involve.seek(${next})`);
        await p.page.waitForFunction(`window.__involve.state().frame === ${next}`);
        const hiddenNext = await lengthLine();
        await box.click();
        const again = await lengthLine();
        const laid = await p.ev<number>(`window.__involve.viewer.cordLength(${j}).total`);
        console.log(`${run.cables[j]!.name} hidden and shown: ${shownLength} | hidden: ${hidden} | next frame: ${hiddenNext} | shown again: ${again}`);
        expect(hidden, "hidden: the length gone with the rope").toBe("length: -");
        expect(hiddenNext).toBe("length: -");
        expect(again, "shown again: the length back").not.toBe("length: -");
        expect(Math.abs(si(again) - laid)).toBeLessThanOrEqual(place(again) / 2 + 1e-9);
      }
      await p.shot(`event_frame_${kind}`);
    }
    expect(p.errors.filter((e) => !/404/.test(e))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("an event's Frame never selects a spring that only shares a name with its body or its cord", async ({ browser }) => {
  // attempt 2 of rung F.8: eventSelection matched every part of `where`
  // against the springs' names, so Frame on a joint's event at body B
  // selected a spring named B, and a cord's event the spring named as
  // the cord.  Every event of the run framed in turn: a cord's selects its
  // cord (its mark's), any other selects nothing (no spring here passes a
  // travel: spring_travel, the one event naming a spring, does not fire)
  const p = await Page.make(browser);
  try {
    await p.open(ids.named);
    const springs = await p.ev<number>("document.querySelectorAll('#springList .component-item').length");
    const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(ids.named)}`)).json()) as { bodies: unknown[]; cables: unknown[] };
    expect(springs, "a spring named as each body and each cord").toBe(run.bodies.length + run.cables.length);
    await showView(p.page, "controls");
    const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    expect(evs.some((t) => t.includes("spring_travel")), "no spring_travel event").toBe(false);
    const seen: string[] = [];
    for (let k = 0; k < evs.length; k++) {
      await p.ev("window.__involve.choose(null)");
      await p.page.locator("#eventList .event-item").nth(k).click();
      if (await p.page.locator("#eventFrame").isHidden()) {
        seen.push(`${evs[k]}: nothing to frame`);
        continue;
      }
      await p.page.click("#eventFrame");
      await p.frames();
      const mark = (await p.ev<any>("window.__involve.eventMark()")).mark;
      const key = (await p.sel()).key as string;
      seen.push(`${evs[k]}: ${key || "nothing"}`);
      // a stop's event chooses its stop (rung AH.1), a cord's its cord
      expect(key, `${evs[k]}: Frame's selection`).toBe(mark && mark.stop !== undefined ? `stop:${mark.stop}` : mark && mark.cable !== null ? `cable:${mark.cable}` : "");
    }
    console.log(`named after bodies and cords: ${seen.join(" | ")}`);
    expect(seen.some((l) => l.includes("joint_past_stop")), "a stop's event among them").toBe(true);
    expect(seen.some((l) => /: cable:\d+$/.test(l)), "a cord's event among them").toBe(true);
    expect(p.errors.filter((e) => !/404/.test(e))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a double-click fixes the pivot and selects nothing", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const at = await p.cablePoint(0);
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.page.mouse.dblclick(at.x, at.y);
    await p.frames();
    expect((await p.ev<any>("window.__involve.pivot()")).fixed).toBe("model");
    expect((await p.sel()).key, "nothing selected").toBe("");
    // with a spring selected, a double-click on the cord leaves it so
    await p.click(await p.springPoint(0));
    expect((await p.sel()).key).toBe("spring:0");
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.page.mouse.dblclick(at.x, at.y);
    await p.frames();
    expect((await p.sel()).key, "the spring still selected").toBe("spring:0");
    expect((await p.ev<any>("window.__involve.plot()")).key, "and its plot").toBe("spring_force:0");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("screenshots: a cable and a spring selected, in both themes, at 1400 and 360 px", async ({ browser }) => {
  for (const scheme of ["dark", "light"] as const) {
    for (const [w, h] of [
      [1400, 900],
      [360, 740],
    ] as const) {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        await p.open(ids.run);
        await p.ev("window.__involve.choose('cable', 0)");
        let s = await p.sel();
        expect(sleeveOf(s.chosen)).toEqual(cordMarks(PALETTES[scheme], s.chosen.under.colour, s.chosen.under.drawn).selection);
        if (w > 400) await showView(p.page, "bodies");
        await p.frames();
        await p.shot(`cable_${scheme}_${w}`);
        await p.ev("window.__involve.choose('spring', 0)");
        s = await p.sel();
        expect(s.key).toBe("spring:0");
        await p.frames();
        await p.shot(`spring_${scheme}_${w}`);
        if (w < 400) {
          await showView(p.page, "bodies");
          await p.frames();
          await p.shot(`spring_${scheme}_${w}_column`);
        }
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
      }
    }
  }
});

// ---- rung L.1: the pick takes what is seen ------------------------------------

/** Every 6th pixel of the view's canvas where the canvas is what the
 *  pointer is over (no panel on it), with the body the ray meets first. */
const FRONT_JS = `(() => {
  const v = window.__involve.viewer, c = document.querySelector("#view canvas"), r = c.getBoundingClientRect(), out = [];
  for (let y = r.top + 3; y < r.bottom; y += 6)
    for (let x = r.left + 3; x < r.right; x += 6)
      if (document.elementFromPoint(x, y) === c) out.push({ x, y, body: v.pickBodyHit(x, y)?.body ?? null });
  return out;
})()`;

test("L.1: the top body wins over one behind it at opacity 1, 0.35 and 0.05; at 0 the one behind", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.relay, 130);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    // a point where body F is in front of body B: F made unseen (opacity
    // 0) for the search alone, the body met there then is B
    let found: { at: Pt; front: number; behind: number } | null = null;
    const all = await p.ev<{ x: number; y: number; body: number | null }[]>(FRONT_JS);
    for (let f = 0; f < names.length && !found; f++) {
      const on = all.filter((q) => q.body === f);
      if (!on.length) continue;
      await p.ev(`window.__involve.setOpacity(${f}, 0)`);
      await p.frames();
      for (const q of on) {
        const b = await p.ev<number | null>(`window.__involve.pickBody(${q.x}, ${q.y})`);
        if (b !== null && b !== f) {
          found = { at: { x: q.x, y: q.y }, front: f, behind: b };
          break;
        }
      }
      await p.ev(`window.__involve.setOpacity(${f}, 1)`);
      await p.frames();
    }
    expect(found, "a body in front of another in the relay's view").not.toBeNull();
    const { at, front, behind } = found!;
    console.log(`L.1: ${names[front]} in front of ${names[behind]} at (${at.x}, ${at.y})`);
    await showView(p.page, "bodies");
    const slider = p.page.locator("#bodyList .component-opacity").nth(front);
    for (const o of ["1", "0.35", "0.05"]) {
      await slider.fill(o);
      await p.frames();
      await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(150);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.text.startsWith(names[front]!), `the hover at opacity ${o} names ${names[front]}`).toBe(true);
      await p.click(at);
      expect((await p.sel()).key, `a click at opacity ${o} chooses the top body`).toBe(`body:${front}`);
      if (o === "0.35") await p.shot("L1_top_body_035");
      await p.ev("window.__involve.select(null)");
    }
    // at 0 it is not drawn, and the body behind is reached (rung M.5, kept)
    await slider.fill("0");
    await p.frames();
    await p.click(at);
    expect((await p.sel()).key, "at opacity 0 the body behind").toBe(`body:${behind}`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("L.1: a cord behind a body at 0.35 is not picked until the body is hidden, then it is", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.relay, 130);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const cables = await p.ev<string[]>("[...document.querySelectorAll('#cableList .component-name')].map((e) => e.firstChild.textContent.trim())");
    // a pixel on a cord as drawn (within its drawn radius on screen) where
    // a body's surface is in front of it by more than its drawn radius
    const found = await p.ev<{ at: Pt; cable: number; body: number } | null>(`(() => {
      const v = window.__involve.viewer, c = document.querySelector("#view canvas"), r = c.getBoundingClientRect();
      for (let y = r.top + 2; y < r.bottom; y += 2)
        for (let x = r.left + 2; x < r.right; x += 2) {
          if (document.elementFromPoint(x, y) !== c) continue;
          const cord = v.pick(x, y);
          if (!cord || cord.drum !== null || cord.offPx > cord.radiusPx) continue;
          const b = v.pickBodyHit(x, y);
          if (b && cord.depth - cord.radius > b.depth) return { at: { x, y }, cable: cord.cable, body: b.body };
        }
      return null;
    })()`);
    expect(found, "a cord behind a body in the relay's view").not.toBeNull();
    const { at, cable, body } = found!;
    console.log(`L.1: ${cables[cable]} behind ${names[body]} at (${at.x}, ${at.y})`);
    await showView(p.page, "bodies");
    await p.page.locator("#bodyList .component-opacity").nth(body).fill("0.35");
    await p.frames();
    await p.page.mouse.move(at.x, at.y);
    await p.page.waitForTimeout(150);
    let tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
    expect(tip.text.startsWith(names[body]!), `the hover names ${names[body]} at 0.35, not the cord behind it`).toBe(true);
    await p.click(at);
    expect((await p.sel()).key, "a click chooses the body seen through").toBe(`body:${body}`);
    await p.shot("L1_cord_behind_035");
    await p.ev("window.__involve.select(null)");
    // hidden by its box: the cord behind is reached
    await p.page.locator("#bodyList .component-item input[type=checkbox]").nth(body).uncheck();
    await p.frames();
    await p.page.mouse.move(at.x + 1, at.y);
    await p.page.mouse.move(at.x, at.y);
    await p.page.waitForTimeout(150);
    tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
    expect(tip.text.startsWith(cables[cable]!), `the hover names ${cables[cable]} with ${names[body]} hidden`).toBe(true);
    await p.click(at);
    expect((await p.sel()).key, "a click chooses the cord once the body is hidden").toBe(`cable:${cable}`);
    await p.shot("L1_cord_behind_hidden");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("L.1: a turn wound on the drum, seen, still chooses the drum", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.relay, 130);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    // close up on the drum (small in the whole view), then a pixel on a
    // turn as drawn that the pick takes as the cord (the turn is seen:
    // nothing in front of it by more than its radius)
    const d = names.indexOf("Drum");
    await p.ev(`(() => { const X = window.__involve.viewer.current.X; window.__involve.focus(X[${3 * d}], X[${3 * d + 1}], X[${3 * d + 2}], 0.05); })()`);
    await p.page.waitForTimeout(400);
    const found = await p.ev<{ at: Pt; drum: number } | null>(`(() => {
      const I = window.__involve, v = I.viewer, c = document.querySelector("#view canvas"), r = c.getBoundingClientRect();
      for (let y = r.top + 2; y < r.bottom; y += 2)
        for (let x = r.left + 2; x < r.right; x += 2) {
          if (document.elementFromPoint(x, y) !== c) continue;
          const cord = v.pick(x, y);
          if (!cord || cord.drum === null || cord.offPx > cord.radiusPx) continue;
          if (I.pickAt(x, y).cord) return { at: { x, y }, drum: cord.drum };
        }
      return null;
    })()`);
    expect(found, "a turn on the drum seen in the relay's view").not.toBeNull();
    const { at, drum } = found!;
    await p.page.mouse.move(at.x, at.y);
    await p.page.waitForTimeout(150);
    const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
    console.log(`L.1: a turn at (${at.x}, ${at.y}): "${tip.text}"`);
    expect(tip.text).toContain(`wound on ${names[drum]}`);
    expect(tip.text).toContain(`click: chooses ${names[drum]}`);
    await p.click(at);
    expect((await p.sel()).key, "a click on the turn chooses the drum").toBe(`body:${drum}`);
    await p.shot("L1_drum_turn");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- rung L.2: a click on the background lets go ------------------------------

/** Every 12th pixel of the canvas, where the canvas is what the pointer is
 *  over, with what a click there chooses (main.ts's pickAt: the hook) and
 *  the body the ray meets first. */
const CHOICES_JS = `(() => {
  const v = window.__involve.viewer, c = document.querySelector("#view canvas"), r = c.getBoundingClientRect(), out = [];
  for (let y = r.top + 6; y < r.bottom - 6; y += 12)
    for (let x = r.left + 6; x < r.right - 6; x += 12)
      if (document.elementFromPoint(x, y) === c) {
        const k = window.__involve.pickAt(x, y);
        out.push({ x, y, key: k.chooses ? k.chooses.kind + ":" + k.chooses.index : "", cord: k.cord, body: v.pickBodyHit(x, y)?.body ?? null });
      }
  return out;
})()`;
type Choice = { x: number; y: number; key: string; cord: boolean; body: number | null };

/** Where a click chooses `key`, the one nearest the middle of those, and a
 *  point of the background: nothing chosen, no cord, no body hit and none
 *  within 24 px (so a wobble of the pointer stays on the background).
 *  Found once the view holds still (`steady`). */
async function places(p: Page, key: string): Promise<{ on: Pt; bg: Pt; body: Pt }> {
  await steady(p);
  const all = await p.ev<Choice[]>(CHOICES_JS);
  const mid = all.reduce((a, q) => ({ x: a.x + q.x / all.length, y: a.y + q.y / all.length }), { x: 0, y: 0 });
  const d = (q: Pt): number => Math.hypot(q.x - mid.x, q.y - mid.y);
  const on = all.filter((q) => q.key === key).sort((a, b) => d(a) - d(b))[0];
  const filled = all.filter((q) => q.body !== null || q.cord || q.key !== "");
  const bg = all.filter((q) => q.key === "" && !q.cord && q.body === null && filled.every((f) => Math.hypot(f.x - q.x, f.y - q.y) > 24)).sort((a, b) => d(a) - d(b))[0];
  // a body's surface, with no cord within reach: the pivot's point
  const body = all.filter((q) => q.key.startsWith("body:") && !q.cord && q.body !== null).sort((a, b) => d(a) - d(b))[0];
  expect(on, `a point that chooses ${key}`).toBeDefined();
  expect(bg, "a point of the background").toBeDefined();
  expect(body, "a point on a body").toBeDefined();
  return { on: { x: on!.x, y: on!.y }, bg: { x: bg!.x, y: bg!.y }, body: { x: body!.x, y: body!.y } };
}

/** Until the canvas's box and the camera hold still: a panel opened or
 *  closed resizes the view over a few frames, and an orbit's damping turns
 *  it on after the drag, decaying (about half every 200 ms here) without
 *  ever stopping to the last bit, so "still" is a change under STILL
 *  display units in 200 ms.  STILL = 0.01: a pixel is about 0.1 display
 *  units on the spring fixture's home view at 1400 x 900 (its distance of
 *  about 120 times the view's 0.8 rad, over 900 px), and the points below
 *  are kept 24 px off anything drawn. */
const STILL = 0.01;
async function steady(p: Page): Promise<void> {
  const js = "(() => { const r = document.querySelector('#view canvas').getBoundingClientRect(); const v = window.__involve.viewer; return [r.left, r.top, r.width, r.height, ...v.camera.projectionMatrix.elements, ...v.camera.position.toArray(), ...v.controls.target.toArray()]; })()";
  let last: number[] | null = null;
  for (let i = 0; i < 50; i++) {
    const now = await p.ev<number[]>(js);
    if (last && moved(last, now) < STILL) return;
    last = now;
    await p.page.waitForTimeout(200);
  }
  throw new Error("the view did not hold still in 10 s");
}

/** The camera's position and target, to tell that a drag moved the view. */
const poseJs = "(() => { const v = window.__involve.viewer; return [...v.camera.position.toArray(), ...v.controls.target.toArray()]; })()";
const moved = (a: number[], b: number[]): number => Math.max(...a.map((x, i) => Math.abs(x - b[i]!)));

test("L.2: by mouse, a click on the background lets go; an orbit, a pan, the ruler's clicks and a double-click on the background keep it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const { on, bg } = await places(p, "cable:0");
    console.log(`L.2 mouse: cable:0 at (${on.x}, ${on.y}), the background at (${bg.x}, ${bg.y})`);
    await p.click(on);
    expect((await p.sel()).key, "a click on the cord chooses it").toBe("cable:0");
    await p.click(bg);
    expect((await p.sel()).key, "a click on the background lets it go").toBe("");
    expect(await p.readout(), "and its read-out").toBeNull();
    await p.click(bg);
    expect((await p.sel()).key, "a click on the background with nothing chosen chooses nothing").toBe("");

    // an orbit (left drag) and two pans (Shift + left drag, right drag)
    // from the background: the view moves, the selection stays
    await p.click(on);
    expect((await p.sel()).key).toBe("cable:0");
    for (const [what, button, key] of [
      ["an orbit", "left", null],
      ["a pan (Shift + left)", "left", "Shift"],
      ["a pan (right)", "right", null],
    ] as const) {
      await p.page.waitForTimeout(DOUBLE_MS + 100);
      const a = await p.ev<number[]>(poseJs);
      await p.page.mouse.move(bg.x, bg.y);
      if (key) await p.page.keyboard.down(key);
      await p.page.mouse.down({ button });
      await p.page.mouse.move(bg.x + 30, bg.y + 15, { steps: 6 });
      await p.page.mouse.move(bg.x + 60, bg.y + 30, { steps: 6 });
      await p.page.mouse.up({ button });
      if (key) await p.page.keyboard.up(key);
      await p.frames();
      expect(moved(a, await p.ev<number[]>(poseJs)), `${what} moved the view`).toBeGreaterThan(0);
      expect((await p.sel()).key, `${what} keeps the selection`).toBe("cable:0");
    }
    // the ruler on: its clicks, on the background, on a body and on the
    // cord, take its points and keep the selection.  The points found
    // again: the drags moved the model, and the column narrows the view
    await showView(p.page, "controls");
    await p.page.click("#rulerDistance");
    expect((await p.ev<any>("window.__involve.ruler()")).mode).toBe("distance");
    let at = await places(p, "cable:0");
    // and a point the ruler snaps to (a body's frame, ruler.ts snap), which
    // with the ruler off chooses that body
    const n = await p.ev<number>("window.__involve.viewer.bodies.length");
    let snapAt: Pt | null = null;
    for (let i = 0; i < n && !snapAt; i++) {
      const q = await p.bodyPoint(i);
      const ok = await p.ev<boolean>(`document.elementFromPoint(${q.x}, ${q.y}) === document.querySelector("#view canvas") && window.__involve.rulerSnap(${q.x}, ${q.y}) !== null && window.__involve.pickAt(${q.x}, ${q.y}).chooses !== null`);
      if (ok) snapAt = q;
    }
    expect(snapAt, "a point the ruler snaps to, on a part").not.toBeNull();
    for (const q of [at.bg, at.body, at.on, snapAt!]) {
      await p.click(q);
      expect((await p.sel()).key, `the ruler's click at (${q.x.toFixed(0)}, ${q.y.toFixed(0)}) keeps the selection`).toBe("cable:0");
    }
    expect((await p.ev<any>("window.__involve.ruler()")).points.length, "the ruler took its points").toBeGreaterThan(0);
    await p.page.click("#rulerDistance");
    expect((await p.ev<any>("window.__involve.ruler()")).mode).toBe("off");
    at = await places(p, "cable:0");

    // a double-click on a body fixes the pivot there and keeps the cable;
    // one on the background fixes it at the model's centre and keeps it
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.page.mouse.dblclick(at.body.x, at.body.y);
    await p.frames();
    expect((await p.ev<any>("window.__involve.pivot()")).fixed, "a double-click on the body: the pivot on the model").toBe("model");
    expect((await p.sel()).key, "the cable kept").toBe("cable:0");
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.page.mouse.dblclick(at.bg.x, at.bg.y);
    await p.frames();
    expect((await p.ev<any>("window.__involve.pivot()")).fixed, "a double-click on the background: the model's centre").toBe("centre");
    expect((await p.sel()).key, "a double-click on the background keeps the selection").toBe("cable:0");
    expect(await p.readout(), "and its read-out").not.toBeNull();

    // the second click on the chosen element and Escape still let go
    await p.click(at.on);
    expect((await p.sel()).key, "a second click lets go").toBe("");
    await p.click(at.on);
    expect((await p.sel()).key).toBe("cable:0");
    await p.ev("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("Escape");
    expect((await p.sel()).key, "Escape lets go").toBe("");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("L.2: by touch, a tap on the background lets go; a one-finger orbit, a two-finger pan, the ruler's taps and a double tap on the background keep it", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  try {
    await p.open(ids.run);
    for (const id of ["files", "bodies", "controls", "settings"]) {
      if ((await p.ev<any>("window.__involve.layout()")).panels[id]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
    }
    await p.frames();
    const cdp = await p.ctx.newCDPSession(p.page);
    /** Fingers from `pts`, each moved by (dx, dy) in 12 steps. */
    const swipe = async (pts: Pt[], dx: number, dy: number): Promise<void> => {
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: pts.map((a) => ({ x: a.x, y: a.y })) });
      for (let i = 1; i <= 12; i++) {
        await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: pts.map((a) => ({ x: a.x + (dx * i) / 12, y: a.y + (dy * i) / 12 })) });
      }
      await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await p.frames();
    };
    const tap = async (q: Pt): Promise<void> => {
      await p.page.waitForTimeout(DOUBLE_MS + 100);
      await p.page.touchscreen.tap(q.x, q.y);
      await p.frames();
    };
    const double = async (q: Pt): Promise<void> => {
      await p.page.waitForTimeout(DOUBLE_MS + 100);
      await p.page.touchscreen.tap(q.x, q.y);
      await p.page.waitForTimeout(120);
      await p.page.touchscreen.tap(q.x, q.y);
      await p.frames();
    };
    let at = await places(p, "cable:0");
    console.log(`L.2 touch: cable:0 at (${at.on.x}, ${at.on.y}), the background at (${at.bg.x}, ${at.bg.y})`);
    await tap(at.on);
    expect((await p.sel()).key, "a tap on the cord chooses it").toBe("cable:0");
    await p.shot("L2_touch_cable_chosen");
    await tap(at.bg);
    expect((await p.sel()).key, "a tap on the background lets it go").toBe("");
    expect(await p.readout()).toBeNull();
    await p.shot("L2_touch_background_let_go");

    await tap(at.on);
    expect((await p.sel()).key).toBe("cable:0");
    // one finger: an orbit; two: a pan (and a pinch, as the fingers keep
    // their distance it is a pan alone).  The second finger is placed on
    // the background too, 40 px below the first
    for (const [what, fingers] of [
      ["a one-finger orbit", [at.bg]],
      ["a two-finger pan", [at.bg, { x: at.bg.x, y: at.bg.y + 40 }]],
    ] as const) {
      await p.page.waitForTimeout(DOUBLE_MS + 100);
      const a = await p.ev<number[]>(poseJs);
      await swipe([...fingers], 50, 30);
      expect(moved(a, await p.ev<number[]>(poseJs)), `${what} moved the view`).toBeGreaterThan(0);
      expect((await p.sel()).key, `${what} keeps the selection`).toBe("cable:0");
    }
    at = await places(p, "cable:0");

    // the ruler on (its button tapped, the panel closed again): its taps
    // keep the selection
    await showView(p.page, "controls", true);
    await p.page.locator("#rulerDistance").scrollIntoViewIfNeeded();
    await p.page.tap("#rulerDistance");
    await p.ev("window.__involve.togglePanel('controls')");
    await p.frames();
    expect((await p.ev<any>("window.__involve.ruler()")).mode).toBe("distance");
    at = await places(p, "cable:0");
    for (const q of [at.bg, at.on]) {
      await tap(q);
      expect((await p.sel()).key, `the ruler's tap at (${q.x.toFixed(0)}, ${q.y.toFixed(0)}) keeps the selection`).toBe("cable:0");
    }
    expect((await p.ev<any>("window.__involve.ruler()")).points.length, "the ruler took its points").toBeGreaterThan(0);
    await showView(p.page, "controls", true);
    await p.page.locator("#rulerDistance").scrollIntoViewIfNeeded();
    await p.page.tap("#rulerDistance");
    await p.ev("window.__involve.togglePanel('controls')");
    await p.frames();
    expect((await p.ev<any>("window.__involve.ruler()")).mode).toBe("off");

    // a double tap on a body fixes the pivot on the model, the selection
    // kept; one on the background, the model's centre, the selection kept
    at = await places(p, "cable:0");
    await double(at.body);
    expect((await p.ev<any>("window.__involve.pivot()")).fixed, "a double tap on a body: the pivot on the model").toBe("model");
    expect((await p.sel()).key, "the cable kept").toBe("cable:0");
    await double(at.bg);
    expect((await p.ev<any>("window.__involve.pivot()")).fixed, "a double tap on the background: the model's centre").toBe("centre");
    expect((await p.sel()).key, "a double tap on the background keeps the selection").toBe("cable:0");

    // the second tap on the chosen element lets go
    await tap(at.on);
    expect((await p.sel()).key, "a second tap lets go").toBe("");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- rung L.3: the selection popup for a body ---------------------------------

/** The popup as the hook reports it (main.ts, popup()). */
type Popup = { open: boolean; seen: boolean; key: string; anchor: string | null; pointer: string | null; at: Pt | null; rect: { x: number; y: number; w: number; h: number }; title: string; opacity: number | null; opacityText: string; shown: boolean; labels: string[]; focusIn: boolean };
const popupOf = (p: Page): Promise<Popup> => p.frames().then(() => p.ev<Popup>("window.__involve.popup()"));

/** The view's box as seen (the canvas less the open column), the free part
 *  of it (layout().free, view-relative), and the info card's box: what the
 *  popup is placed in and kept clear of, measured on the page. */
async function boxes(p: Page): Promise<{ view: Box; free: Box; info: Box | null }> {
  return p.ev(`(() => {
    const c = document.querySelector("#view canvas").getBoundingClientRect();
    const col = document.getElementById("column");
    const cr = col.hidden ? null : col.getBoundingClientRect();
    const left = cr && cr.width ? Math.min(c.right, Math.max(c.left, cr.right)) : c.left;
    const view = { x: left, y: c.top, w: c.right - left, h: c.height };
    const f = window.__involve.layout().free;
    const fx = Math.max(c.left + f.x, view.x), fy = Math.max(c.top + f.y, view.y);
    const free = { x: fx, y: fy, w: Math.max(0, Math.min(c.left + f.x + f.w, view.x + view.w) - fx), h: Math.max(0, Math.min(c.top + f.y + f.h, view.y + view.h) - fy) };
    const i = document.getElementById("info"); const ir = i.getBoundingClientRect();
    const info = i.hidden || getComputedStyle(i).display === "none" || !ir.width || !ir.height ? null : { x: ir.left, y: ir.top, w: ir.width, h: ir.height };
    return { view, free, info };
  })()`);
}
type Box = { x: number; y: number; w: number; h: number };
const overlap = (a: Box, b: Box | null): boolean => !!b && a.x < b.x + b.w - 0.5 && a.x + a.w > b.x + 0.5 && a.y < b.y + b.h - 0.5 && a.y + a.h > b.y + 0.5;
const holds = (outer: Box, a: Box): boolean => a.x >= outer.x - 0.5 && a.y >= outer.y - 0.5 && a.x + a.w <= outer.x + outer.w + 0.5 && a.y + a.h <= outer.y + outer.h + 0.5;
const covers = (a: Box, q: Pt): boolean => q.x > a.x + 0.5 && q.x < a.x + a.w - 0.5 && q.y > a.y + 0.5 && q.y < a.y + a.h - 0.5;

/** The top-right corner on screen of the chosen body's box as drawn: its
 *  line's points, through the world (metres) and toClient, the largest x
 *  and the smallest y.  Measured apart from the popup's own projection. */
const BOX_CORNER_JS = `(() => {
  const v = window.__involve.viewer, l = v.selectBox;
  if (!l) return null;
  l.updateWorldMatrix(true, false);
  const inv = v.world.matrixWorld.clone().invert(), pos = l.geometry.getAttribute("position");
  let x = -Infinity, y = Infinity;
  for (let k = 0; k < pos.count; k++) {
    const q = v.camera.position.clone().fromBufferAttribute(pos, k).applyMatrix4(l.matrixWorld).applyMatrix4(inv);
    const c = window.__involve.toClient(q.x, q.y, q.z);
    x = Math.max(x, c.x); y = Math.min(y, c.y);
  }
  return { x, y };
})()`;

/** The popup's place beside its anchor, as the record states it: by mouse,
 *  up and right of it (its left edge POPUP_GAP_PX right, its bottom the
 *  gap above), or flipped to the other side; by touch, centred above it
 *  (or below), slid to stay in; never over the anchor, inside the seen
 *  view, and clear of the info card.  Logs the measurement. */
async function besideAnchor(p: Page, label: string, pop: Popup, at: Pt, pointer: "mouse" | "touch"): Promise<string> {
  const { view, free, info } = await boxes(p);
  const r = pop.rect;
  const G = POPUP_GAP_PX;
  expect(pop.at, `${label}: the anchor placed`).not.toBeNull();
  expect(Math.hypot(pop.at!.x - at.x, pop.at!.y - at.y), `${label}: the popup's anchor is the point`).toBeLessThan(1.5);
  expect(holds(view, r), `${label}: inside the seen view ${JSON.stringify(view)}: ${JSON.stringify(r)}`).toBe(true);
  expect(covers(r, at), `${label}: not over its anchor`).toBe(false);
  expect(overlap(r, info), `${label}: clear of the info card ${JSON.stringify(info)}`).toBe(false);
  const near = (a: number, b: number): boolean => Math.abs(a - b) <= 1;
  const side = near(r.y + r.h, at.y - G) ? "above" : near(r.y, at.y + G) ? "below" : "slid";
  const hside = pointer === "touch" ? (near(r.x + r.w / 2, at.x) ? "centred" : "slid") : near(r.x, at.x + G) ? "right" : near(r.x + r.w, at.x - G) ? "left" : "slid";
  // up-right where that fits in the free box (above, centred by touch)
  const upRight = pointer === "touch" ? { x: at.x - r.w / 2, y: at.y - G - r.h, w: r.w, h: r.h } : { x: at.x + G, y: at.y - G - r.h, w: r.w, h: r.h };
  if (holds(free, upRight) && !overlap(upRight, info)) expect(`${side} ${hside}`, `${label}: the preferred side, room there`).toBe(pointer === "touch" ? "above centred" : "above right");
  const line = `${label}: anchor (${at.x.toFixed(1)}, ${at.y.toFixed(1)}), popup ${r.w.toFixed(0)} x ${r.h.toFixed(0)} at (${r.x.toFixed(1)}, ${r.y.toFixed(1)}): ${side} ${hside}; view ${JSON.stringify(view)}, free ${JSON.stringify(free)}, info ${JSON.stringify(info)}`;
  console.log(line);
  return line;
}

/** The side column's view closed, if it is shown (showView only opens). */
async function hideView(p: Page, id: string): Promise<void> {
  if (await p.ev<boolean>(`window.__involve.layout().panels[${JSON.stringify(id)}] === true`)) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
  await p.frames();
}

/** Until the page is reloaded and the run ready again. */
async function reloaded(p: Page): Promise<void> {
  await p.page.reload();
  await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.ready && s.complete; })()", undefined, { timeout: 120_000 });
  await p.page.waitForTimeout(300);
}

test("L.3: a body clicked brings up the popup beside the pointer; its slider and box are the row's both ways; Hide hides and lets go; it goes on Escape, the background, the card's x and a second click, and returns on the next pick", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const w = names.indexOf("Weight");
    const { on, bg } = await places(p, `body:${w}`);
    expect((await popupOf(p)).open, "no popup before a pick").toBe(false);
    // a click on the weight: the popup beside the pointer, its name, its
    // row's opacity and box, each control named
    await p.click(on);
    expect((await p.sel()).key).toBe(`body:${w}`);
    let pop = await popupOf(p);
    expect(pop.open && pop.seen, "the popup up").toBe(true);
    expect(pop.key).toBe(`body:${w}`);
    expect(pop.anchor, "anchored where the click met the part").toBe("point");
    expect(pop.pointer).toBe("mouse");
    expect(pop.title).toBe("Weight");
    expect(pop.opacity).toBe(1);
    expect(pop.opacityText).toBe("100%");
    expect(pop.shown).toBe(true);
    expect(pop.labels).toEqual(["Weight opacity", "show Weight", "Hide Weight"]);
    await besideAnchor(p, "L.3 1400 x 900 click", pop, on, "mouse");
    await p.shot("L3_body_popup_click");
    // its slider moves the row's and the drawn opacity
    await showView(p.page, "bodies");
    const row = p.page.locator("#bodyList .component-item").nth(w);
    await p.page.locator("#popupOpacity").fill("0.35");
    expect(await row.locator(".component-opacity").inputValue(), "the row's slider").toBe("0.35");
    expect(await row.locator(".component-opacity-value").textContent()).toBe("35%");
    expect((await p.ev<number[]>("window.__involve.bodyOpacity()"))[w], "drawn at 0.35").toBe(0.35);
    expect(await p.ev<number>(`window.__involve.viewer.bodies[${w}].material.opacity`)).toBe(0.35);
    expect((await popupOf(p)).opacityText).toBe("35%");
    // the row's slider moves the popup's
    await row.locator(".component-opacity").fill("0.6");
    pop = await popupOf(p);
    expect(pop.opacity, "the popup's slider follows the row's").toBe(0.6);
    expect(pop.opacityText).toBe("60%");
    expect((await p.ev<number[]>("window.__involve.bodyOpacity()"))[w]).toBe(0.6);
    // its box and the row's agree, both ways; the box keeps the selection
    await p.page.locator("#popupShown").uncheck();
    expect(await row.locator("input[type=checkbox]").isChecked(), "the row's box unticked").toBe(false);
    expect(await p.ev<boolean>(`window.__involve.viewer.bodies[${w}].visible`)).toBe(false);
    expect((await p.sel()).key, "the box keeps the selection").toBe(`body:${w}`);
    expect((await popupOf(p)).open).toBe(true);
    await row.locator("input[type=checkbox]").check();
    expect((await popupOf(p)).shown, "the popup's box ticked by the row's").toBe(true);
    expect(await p.ev<boolean>(`window.__involve.viewer.bodies[${w}].visible`)).toBe(true);
    await row.locator("input[type=checkbox]").uncheck();
    expect((await popupOf(p)).shown, "and unticked by it").toBe(false);
    // both survive a reload (ruling 5 (a): the opacity by name)
    await p.page.locator("#popupOpacity").fill("0.35");
    await p.frames();
    const kept = await p.ev<string>("sessionStorage.getItem('involve.view')");
    expect(JSON.parse(kept).opacity, "the opacity kept by name").toEqual({ Weight: 0.35 });
    expect(JSON.parse(kept).hiddenBodies).toEqual(["Weight"]);
    await reloaded(p);
    await showView(p.page, "bodies");
    const row2 = p.page.locator("#bodyList .component-item").nth(w);
    expect(await row2.locator("input[type=checkbox]").isChecked(), "hidden after the reload").toBe(false);
    expect(await p.ev<boolean>(`window.__involve.viewer.bodies[${w}].visible`)).toBe(false);
    expect(await row2.locator(".component-opacity").inputValue(), "the row's opacity after the reload").toBe("0.35");
    expect((await p.ev<number[]>("window.__involve.bodyOpacity()"))[w], "drawn at 0.35 after the reload").toBe(0.35);
    await row2.locator("input[type=checkbox]").check();
    // chosen from its row: the popup has what was kept
    await row2.locator(".component-name").click();
    pop = await popupOf(p);
    expect(pop.open && pop.key === `body:${w}`).toBe(true);
    expect(pop.opacity, "the popup's opacity after the reload").toBe(0.35);
    expect(pop.shown).toBe(true);
    // set back to 1: the memory's field left out again
    await p.page.locator("#popupOpacity").fill("1");
    await p.frames();
    expect(JSON.parse(await p.ev<string>("sessionStorage.getItem('involve.view')")).opacity, "nothing faded, no field").toBeUndefined();
    await hideView(p, "bodies");
    await p.ev("window.__involve.select(null)");
    // Hide hides the body and lets go; the row's box brings it back
    const again = await places(p, `body:${w}`);
    expect(again.on, "the same point after the reload (the view framed as before)").toEqual(on);
    await p.click(on);
    expect((await popupOf(p)).open).toBe(true);
    await p.page.locator("#popupHide").click();
    expect(await p.ev<boolean>(`window.__involve.viewer.bodies[${w}].visible`), "Hide hides").toBe(false);
    expect((await p.sel()).key, "Hide lets go").toBe("");
    expect((await popupOf(p)).open, "and the popup goes").toBe(false);
    await showView(p.page, "bodies");
    expect(await p.page.locator("#bodyList .component-item").nth(w).locator("input[type=checkbox]").isChecked()).toBe(false);
    await p.page.locator("#bodyList .component-item").nth(w).locator("input[type=checkbox]").check();
    expect(await p.ev<boolean>(`window.__involve.viewer.bodies[${w}].visible`), "the row's box brings it back").toBe(true);
    await hideView(p, "bodies");
    await steady(p);
    // it goes on Escape, on a background click, on the card's x and on a
    // second click, and returns on the next pick each time
    const ways: [string, () => Promise<void>][] = [
      ["Escape", async () => {
        await p.ev("document.activeElement && document.activeElement.blur()");
        await p.page.keyboard.press("Escape");
      }],
      ["a background click", () => p.click(bg)],
      ["the card's x", () => p.page.locator("#readoutClear").click()],
      ["a second click", () => p.click(on)],
    ];
    for (const [how, go] of ways) {
      await p.click(on);
      pop = await popupOf(p);
      expect(pop.open && pop.key === `body:${w}`, `the popup returns on the next pick (before ${how})`).toBe(true);
      await go();
      expect((await p.sel()).key, `${how} lets go`).toBe("");
      expect((await popupOf(p)).open, `the popup goes on ${how}`).toBe(false);
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("L.3: the popup follows its part through an orbit (an orbit keeps the selection), and is named and reached by the keyboard", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const w = names.indexOf("Weight");
    const { on, bg } = await places(p, `body:${w}`);
    await p.click(on);
    const before = await popupOf(p);
    expect(before.open).toBe(true);
    // an orbit from the background: the selection and the popup kept, the
    // popup moved with its anchor's projection
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.page.mouse.move(bg.x, bg.y);
    await p.page.mouse.down();
    await p.page.mouse.move(bg.x + 60, bg.y + 10, { steps: 6 });
    await p.page.mouse.up();
    await steady(p);
    const after = await popupOf(p);
    expect((await p.sel()).key, "an orbit keeps the selection").toBe(`body:${w}`);
    expect(after.open, "and the popup").toBe(true);
    expect(Math.hypot(after.at!.x - before.at!.x, after.at!.y - before.at!.y), "the anchor moved with the view").toBeGreaterThan(2);
    if (after.seen) await besideAnchor(p, "L.3 after an orbit", after, after.at!, "mouse");
    // the keyboard: the first Tab moves into the popup, its controls named
    // (the points found again in the view the orbit left)
    const q = await places(p, `body:${w}`);
    await p.click(q.bg);
    expect((await popupOf(p)).open, "a click on the background: gone").toBe(false);
    await p.click(q.on);
    expect((await popupOf(p)).open).toBe(true);
    await p.page.keyboard.press("Tab");
    expect(await p.ev<string>("document.activeElement.id"), "the first Tab into the popup").toBe("popupOpacity");
    expect(await p.ev<string>("document.activeElement.getAttribute('aria-label')")).toBe("Weight opacity");
    await p.page.keyboard.press("ArrowLeft");
    expect((await p.ev<number[]>("window.__involve.bodyOpacity()"))[w], "an arrow on the slider fades it").toBeCloseTo(0.95, 9);
    expect((await p.ev<any>("window.__involve.state()")).frame, "the arrow is the slider's, not the timeline's").toBe(0);
    await p.page.keyboard.press("Tab");
    expect(await p.ev<string>("document.activeElement.id")).toBe("popupShown");
    await p.page.keyboard.press("Space");
    expect(await p.ev<boolean>(`window.__involve.viewer.bodies[${w}].visible`), "Space on the box hides it").toBe(false);
    await p.page.keyboard.press("Space");
    expect(await p.ev<boolean>(`window.__involve.viewer.bodies[${w}].visible`)).toBe(true);
    await p.page.keyboard.press("Tab");
    expect(await p.ev<string>("document.activeElement.id")).toBe("popupHide");
    expect(await p.ev<string>("document.activeElement.getAttribute('aria-label')")).toBe("Hide Weight");
    await p.page.keyboard.press("Shift+Tab");
    expect(await p.ev<string>("document.activeElement.id")).toBe("popupShown");
    // Escape in the popup lets go and closes it
    await p.page.keyboard.press("Escape");
    expect((await p.sel()).key, "Escape in the popup lets go").toBe("");
    expect((await popupOf(p)).open).toBe(false);
    expect(await p.ev<boolean>("document.getElementById('popup').contains(document.activeElement)"), "the focus out of the closed popup").toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("L.3: chosen from its row (or the hook), the popup sits at the box's top-right on screen", async ({ browser }) => {
  for (const [vw, vh] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: vw, height: vh } });
    try {
      await p.open(ids.run);
      const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
      const w = names.indexOf("Weight");
      await showView(p.page, "bodies");
      await p.page.locator("#bodyList .component-name").nth(w).click();
      // narrow, the column covers the view: closed, the box is seen
      if (vw < 1000) await hideView(p, "bodies");
      await p.frames();
      let pop = await popupOf(p);
      expect(pop.open && pop.key === `body:${w}`, `${vw}: the popup up from the row`).toBe(true);
      expect(pop.anchor).toBe("box");
      const corner = await p.ev<Pt>(BOX_CORNER_JS);
      expect(pop.seen, `${vw}: seen`).toBe(true);
      await besideAnchor(p, `L.3 ${vw} x ${vh} from the row`, pop, corner, "mouse");
      // and by the hook (as a test or the console chooses)
      await p.ev("window.__involve.select(null)");
      expect((await popupOf(p)).open).toBe(false);
      await p.ev(`window.__involve.select(${w})`);
      pop = await popupOf(p);
      expect(pop.anchor).toBe("box");
      await besideAnchor(p, `L.3 ${vw} x ${vh} by the hook`, pop, await p.ev<Pt>(BOX_CORNER_JS), "mouse");
      if (vw > 1000) {
        // the column opened over the box: the popup hidden while its part
        // is under the column, kept, and seen again when it closes
        await hideView(p, "bodies");
        await showView(p.page, "bodies");
        await p.frames();
        const under = await popupOf(p);
        const col = await p.ev<Box>("(() => { const r = document.getElementById('column').getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; })()");
        if (under.at && under.at.x < col.x + col.w) expect(under.seen, "hidden under the column").toBe(false);
        else expect(under.seen).toBe(true);
        expect(under.open).toBe(true);
        await hideView(p, "bodies");
      }
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

test("L.3: by touch at 360 x 740, a tap on a body brings the popup up above the tap, centred and clamped; a tap on the background lets it go", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  try {
    await p.open(ids.run);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const w = names.indexOf("Weight");
    const { on } = await places(p, `body:${w}`);
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.page.touchscreen.tap(on.x, on.y);
    await p.frames();
    const pop = await popupOf(p);
    expect(pop.open && pop.key === `body:${w}`, "a tap brings it up").toBe(true);
    expect(pop.pointer).toBe("touch");
    await besideAnchor(p, "L.3 360 x 740 tap", pop, on, "touch");
    // its controls large enough for a finger (the coarse pointer's 32 px)
    const hide = await p.page.locator("#popupHide").boundingBox();
    expect(hide!.height, "Hide's height").toBeGreaterThanOrEqual(32);
    await p.shot("L3_body_popup_tap_360");
    // a point of the background the popup and the read-out it opened left
    // uncovered (places looks only where the canvas is under the pointer)
    const free = await places(p, `body:${w}`);
    await p.page.waitForTimeout(DOUBLE_MS + 100);
    await p.page.touchscreen.tap(free.bg.x, free.bg.y);
    await p.frames();
    expect((await p.sel()).key, "a tap on the background lets go").toBe("");
    expect((await popupOf(p)).open, "and the popup goes").toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("L.3: placement measured at 1400 x 860, 1000 x 700 and 360 x 740, by a click (a tap at 360) and from the row, in the record", async ({ browser }) => {
  const lines: string[] = [];
  for (const [vw, vh] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    const touch = vw < 400;
    const p = await Page.make(browser, { viewport: { width: vw, height: vh }, ...(touch ? { hasTouch: true, isMobile: true } : {}) });
    try {
      await p.open(ids.relay, 130);
      const all = await p.ev<Choice[]>(CHOICES_JS);
      // every body a click there chooses, at the point of it nearest the
      // view's middle
      const mid = all.reduce((a, q) => ({ x: a.x + q.x / all.length, y: a.y + q.y / all.length }), { x: 0, y: 0 });
      const bodies = [...new Set(all.filter((q) => q.key.startsWith("body:")).map((q) => q.key))];
      expect(bodies.length, "bodies to click").toBeGreaterThan(0);
      for (const key of bodies) {
        const at = all.filter((q) => q.key === key).sort((a, b) => Math.hypot(a.x - mid.x, a.y - mid.y) - Math.hypot(b.x - mid.x, b.y - mid.y))[0]!;
        await p.ev("window.__involve.select(null)");
        await p.page.waitForTimeout(DOUBLE_MS + 100);
        if (touch) await p.page.touchscreen.tap(at.x, at.y);
        else await p.page.mouse.click(at.x, at.y);
        await p.frames();
        const pop = await popupOf(p);
        expect(pop.open && pop.key === key, `${vw}: ${key} clicked`).toBe(true);
        // a click on a turn wound on the drum chooses the drum where the ray
        // met no part of it: the popup goes to the drum's box (popup.ts)
        const turn = pop.anchor === "box";
        if (turn) expect(at.cord, `${vw}: ${key} anchored at its box only from a cord's turn`).toBe(true);
        lines.push(await besideAnchor(p, `${vw} x ${vh} ${touch ? "tap" : "click"} ${key}${turn ? " (a turn on it: its box)" : ""}`, pop, turn ? await p.ev<Pt>(BOX_CORNER_JS) : at, touch ? "touch" : "mouse"));
        await p.ev("window.__involve.select(null)");
        await p.ev(`window.__involve.choose("body", ${key.split(":")[1]})`);
        const box = await popupOf(p);
        if (box.seen) lines.push(await besideAnchor(p, `${vw} x ${vh} row ${key}`, box, await p.ev<Pt>(BOX_CORNER_JS), "mouse"));
        else lines.push(`${vw} x ${vh} row ${key}: the box's corner off the view, hidden`);
      }
      if (vw === 1400 || vw === 360) await p.shot(`L3_placement_${vw}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
  fs.writeFileSync(path.join(SHOTS, "L3_placement.txt"), lines.join("\n") + "\n");
});

test("L.3: screenshots: a body's popup in both themes, at 1400 and 360 px", async ({ browser }) => {
  for (const scheme of ["dark", "light"] as const) {
    for (const [w, h] of [
      [1400, 900],
      [360, 740],
    ] as const) {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme, ...(w < 400 ? { hasTouch: true, isMobile: true } : {}) });
      try {
        await p.open(ids.relay, 130);
        const all = await p.ev<Choice[]>(CHOICES_JS);
        const mid = all.reduce((a, q) => ({ x: a.x + q.x / all.length, y: a.y + q.y / all.length }), { x: 0, y: 0 });
        const at = all.filter((q) => q.key.startsWith("body:")).sort((a, b) => Math.hypot(a.x - mid.x, a.y - mid.y) - Math.hypot(b.x - mid.x, b.y - mid.y))[0]!;
        if (w < 400) await p.page.touchscreen.tap(at.x, at.y);
        else await p.page.mouse.click(at.x, at.y);
        await p.frames();
        const pop = await popupOf(p);
        expect(pop.open && pop.seen).toBe(true);
        await p.page.locator("#popupOpacity").fill("0.5");
        await p.frames();
        await p.shot(`L3_body_popup_${scheme}_${w}`);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
      }
    }
  }
});

// ---- rung L.4: the popup for a cable and a spring ------------------------------

/** Cable or spring `i`'s drawn points on screen, measured apart from the
 *  popup's own projection (viewer.ts lineAnchorPoints): a cable's laid
 *  rope (ropes()), a spring's coil (springs().drawn[k].line), each point
 *  through toClient. */
const lineJs = (kind: "cable" | "spring", i: number): string =>
  `(() => { const pts = ${kind === "cable" ? `(window.__involve.ropes()[${i}] || { points: [] }).points` : `window.__involve.springs().drawn[${i}].line`};
    const out = []; for (let k = 0; k + 2 < pts.length; k += 3) out.push(window.__involve.toClient(pts[k], pts[k + 1], pts[k + 2])); return out; })()`;

/** The point of a line on screen nearest `q` (each segment's foot, clamped
 *  to its ends): what the popup is placed beside after a click on it. */
function nearestOn(line: Pt[], q: Pt): Pt {
  let best = line[0]!;
  let d = Infinity;
  for (let k = 0; k + 1 < line.length; k++) {
    const a = line[k]!;
    const b = line[k + 1]!;
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    const l2 = dx * dx + dy * dy;
    const t = l2 > 0 ? Math.min(1, Math.max(0, ((q.x - a.x) * dx + (q.y - a.y) * dy) / l2)) : 0;
    const f = { x: a.x + t * dx, y: a.y + t * dy };
    const e = Math.hypot(f.x - q.x, f.y - q.y);
    if (e < d) {
      d = e;
      best = f;
    }
  }
  return best;
}

/** Where the popup of a line chosen from its row or an event's Frame sits:
 *  the point of its sleeve (the line drawn) nearest its box's anchor, the
 *  top-right corner of the line's box on screen (the largest x, the
 *  smallest y), as a body's sits at its box's; both of the part of the
 *  line inside the seen view (framed close, a coil runs far off it).  Each
 *  segment is cut to the view by stepping it finely (apart from popup.ts's
 *  exact clip): the cut ends are within a step of the exact ones. */
function sleeveCorner(line: Pt[], view: Box): Pt {
  const inView = (q: Pt): boolean => q.x >= view.x && q.x <= view.x + view.w && q.y >= view.y && q.y <= view.y + view.h;
  const pieces: Pt[][] = [];
  for (let k = 0; k + 1 < line.length; k++) {
    const a = line[k]!;
    const b = line[k + 1]!;
    const n = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / 0.25));
    const kept = Array.from({ length: n + 1 }, (_, m) => ({ x: a.x + ((b.x - a.x) * m) / n, y: a.y + ((b.y - a.y) * m) / n })).filter(inView);
    if (kept.length) pieces.push([kept[0]!, kept[kept.length - 1]!]);
  }
  const all = pieces.flat();
  expect(all.length, "a part of the line in sight").toBeGreaterThan(0);
  const corner = { x: Math.max(...all.map((q) => q.x)), y: Math.min(...all.map((q) => q.y)) };
  return pieces.map((q) => nearestOn(q, corner)).sort((a, b) => Math.hypot(a.x - corner.x, a.y - corner.y) - Math.hypot(b.x - corner.x, b.y - corner.y))[0]!;
}

/** The peer rule's e2e for a cable or a spring (rung L.4): picked in the
 *  view, the popup up beside the point clicked, its name, its row's box
 *  and Hide, no slider; its box and the row's one state both ways and kept
 *  across a reload (`hiddenCables`, `hiddenSprings`); chosen from its row,
 *  at the sleeve's point nearest its box's corner; Hide hides and lets go,
 *  the row's box brings it back; Escape and the background let go, and
 *  the next pick brings it back. */
async function linePopup(browser: Browser, kind: "cable" | "spring", i: number): Promise<void> {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const { bg } = await places(p, `body:${names.indexOf("Weight")}`);
    const list = kind === "cable" ? "#cableList" : "#springList";
    const field = kind === "cable" ? "hiddenCables" : "hiddenSprings";
    const visible = `window.__involve.viewer.${kind}Visible[${i}] !== false`;
    const key = `${kind}:${i}`;
    const on = kind === "cable" ? await p.cablePoint(i) : await p.springPoint(i);
    expect((await popupOf(p)).open, "no popup before a pick").toBe(false);
    await p.click(on);
    expect((await p.sel()).key, "a view pick").toBe(key);
    let pop = await popupOf(p);
    const name = (await p.sel()).name as string;
    expect(pop.open && pop.seen, `${key}: the popup up on a view pick`).toBe(true);
    expect(pop.key).toBe(key);
    expect(pop.anchor, "anchored along the line, where the click met it").toBe("along");
    expect(pop.title).toBe(name);
    expect(pop.opacity, "no slider: a cord has a thickness, not an opacity").toBeNull();
    expect(pop.shown).toBe(true);
    expect(pop.labels, "its row's controls, named as the row's").toEqual([`show ${name}`, `Hide ${name}`]);
    const clicked = nearestOn(await p.ev<Pt[]>(lineJs(kind, i)), on);
    await besideAnchor(p, `L.4 ${key} click`, pop, clicked, "mouse");
    await p.shot(`L4_${kind}_popup_click`);
    // its box and the row's: one state, both ways; the box keeps the
    // selection, and the popup where it was (its cord hidden)
    await showView(p.page, "bodies");
    const row = p.page.locator(`${list} .component-item`).nth(i);
    await p.page.locator("#popupShown").uncheck();
    expect(await row.locator("input[type=checkbox]").isChecked(), "the row's box unticked by the popup's").toBe(false);
    expect(await p.ev<boolean>(visible), "hidden").toBe(false);
    expect((await p.sel()).key, "the box keeps the selection").toBe(key);
    pop = await popupOf(p);
    expect(pop.open, "the popup kept").toBe(true);
    await row.locator("input[type=checkbox]").check();
    expect((await popupOf(p)).shown, "the popup's box ticked by the row's").toBe(true);
    expect(await p.ev<boolean>(visible)).toBe(true);
    await row.locator("input[type=checkbox]").uncheck();
    expect((await popupOf(p)).shown, "and unticked by it").toBe(false);
    expect(await p.ev<boolean>(visible)).toBe(false);
    await p.page.locator("#popupShown").check();
    expect(await row.locator("input[type=checkbox]").isChecked(), "the row's box ticked by the popup's").toBe(true);
    expect(await p.ev<boolean>(visible)).toBe(true);
    // kept across a reload, as the row's box always was
    await p.page.locator("#popupShown").uncheck();
    await p.frames();
    expect(JSON.parse(await p.ev<string>("sessionStorage.getItem('involve.view')"))[field], `${field} kept by name`).toEqual([name]);
    await reloaded(p);
    await showView(p.page, "bodies");
    const row2 = p.page.locator(`${list} .component-item`).nth(i);
    expect(await row2.locator("input[type=checkbox]").isChecked(), "hidden after the reload").toBe(false);
    expect(await p.ev<boolean>(visible)).toBe(false);
    await row2.locator("input[type=checkbox]").check();
    await p.frames(); // the memory is written at the next frame (saveMemory)
    expect(JSON.parse(await p.ev<string>("sessionStorage.getItem('involve.view')"))[field] ?? [], "shown again, its name dropped").toEqual([]);
    // chosen from its row: the popup at the sleeve's point nearest its
    // box's corner
    await row2.locator(".component-name").click();
    await hideView(p, "bodies");
    await steady(p);
    pop = await popupOf(p);
    expect(pop.open && pop.seen && pop.key === key, `${key}: the popup up from its row`).toBe(true);
    expect(pop.anchor).toBe("box");
    await besideAnchor(p, `L.4 ${key} from the row`, pop, sleeveCorner(await p.ev<Pt[]>(lineJs(kind, i)), (await boxes(p)).view), "mouse");
    await p.ev("window.__involve.select(null)");
    // Hide hides it and lets go; the row's box brings it back
    await p.click(on);
    expect((await popupOf(p)).key).toBe(key);
    await p.page.locator("#popupHide").click();
    expect(await p.ev<boolean>(visible), "Hide hides").toBe(false);
    expect((await p.sel()).key, "Hide lets go").toBe("");
    expect((await popupOf(p)).open, "and the popup goes").toBe(false);
    await showView(p.page, "bodies");
    const box = p.page.locator(`${list} .component-item`).nth(i).locator("input[type=checkbox]");
    expect(await box.isChecked()).toBe(false);
    await box.check();
    expect(await p.ev<boolean>(visible), "the row's box brings it back").toBe(true);
    await hideView(p, "bodies");
    await steady(p);
    // Escape and a background click let go; the next pick brings it back
    for (const [how, go] of [
      ["Escape", async () => {
        await p.ev("document.activeElement && document.activeElement.blur()");
        await p.page.keyboard.press("Escape");
      }],
      ["a background click", () => p.click(bg)],
    ] as [string, () => Promise<void>][]) {
      await p.click(on);
      pop = await popupOf(p);
      expect(pop.open && pop.key === key, `the popup returns on the next pick (before ${how})`).toBe(true);
      await go();
      expect((await p.sel()).key, `${how} lets go`).toBe("");
      expect((await popupOf(p)).open, `the popup goes on ${how}`).toBe(false);
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
}

test("L.4: a cable's popup: up on a view pick, its box the row's both ways and kept across a reload, Hide hides and lets go, from its row at the sleeve's point nearest its box's corner", async ({ browser }) => {
  await linePopup(browser, "cable", 0);
});

test("L.4: a spring's popup: up on a view pick, its box the row's both ways and kept across a reload, Hide hides and lets go, from its row at the sleeve's point nearest its box's corner", async ({ browser }) => {
  await linePopup(browser, "spring", 0);
});

test("L.4: chosen by an event's Frame, a spring's and a cable's popup sit at the sleeve's point nearest its box's corner", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    for (const [id, kind] of [
      [ids.travel, "spring_travel"],
      [ids.faults, "route_through_body"],
    ] as const) {
      await p.open(id);
      await showView(p.page, "controls");
      const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
      await p.page.locator("#eventList .event-item").nth(evs.findIndex((t) => t.includes(kind))).click();
      await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
      await p.page.click("#eventFrame");
      await hideView(p, "controls");
      await steady(p);
      const s = await p.sel();
      const [k, idx] = (s.key as string).split(":") as ["cable" | "spring", string];
      expect(["cable", "spring"]).toContain(k);
      const pop = await popupOf(p);
      expect(pop.open && pop.seen && pop.key === s.key, `${kind}: Frame chose ${s.key} and its popup is up: ${JSON.stringify(pop)} ${JSON.stringify(await p.ev("window.__involve.layout().panels"))}`).toBe(true);
      expect(pop.anchor).toBe("box");
      expect(pop.opacity).toBeNull();
      await besideAnchor(p, `L.4 ${kind} Frame ${s.key}`, pop, sleeveCorner(await p.ev<Pt[]>(lineJs(k, Number(idx))), (await boxes(p)).view), "mouse");
    }
    expect(p.errors.filter((e) => !/404/.test(e))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("L.4: screenshots: a cable's and a spring's popup in both themes, at 1400 and 360 px", async ({ browser }) => {
  for (const scheme of ["dark", "light"] as const) {
    for (const [w, h] of [
      [1400, 900],
      [360, 740],
    ] as const) {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme, ...(w < 400 ? { hasTouch: true, isMobile: true } : {}) });
      try {
        await p.open(ids.run);
        for (const kind of ["cable", "spring"] as const) {
          const at = kind === "cable" ? await p.cablePoint(0) : await p.springPoint(0);
          await p.page.waitForTimeout(DOUBLE_MS + 100);
          if (w < 400) await p.page.touchscreen.tap(at.x, at.y);
          else await p.page.mouse.click(at.x, at.y);
          await p.frames();
          expect((await p.sel()).key, `${scheme} ${w}: a ${kind} picked`).toBe(`${kind}:0`);
          const pop = await popupOf(p);
          expect(pop.open && pop.seen, `${scheme} ${w}: its popup up`).toBe(true);
          await p.shot(`L4_${kind}_popup_${scheme}_${w}`);
          await p.ev("window.__involve.select(null)");
        }
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
      }
    }
  }
});

// ---- rung J.7: a twisted segment, selected as its cord --------------------------

const TWIST_SCENE = path.join(REPO, "tests", "cases", "twist_stroke", "scene.json");

test("J.7: a twisted segment is selected as its cord, from the view, from its row and from its twist_slack's Frame; its tube marked, its twist read out", async ({ browser }) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-selection-twist-"));
  fs.copyFileSync(TWIST_SCENE, path.join(dir, "scene.json"));
  execFileSync(BINARY, ["run", path.join(dir, "scene.json")], { stdio: "ignore" });
  const own = await startServer([dir]);
  const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
  const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
  expect(id, JSON.stringify(list)).not.toBe("");
  const q = `run=${encodeURIComponent(id)}`;
  const nodes = (await (await fetch(`${own.url}api/nodes?${q}&twists=1`)).json()) as { twists: { cable: string; cable_index: number; rest_length: number }[] };
  const cord = nodes.twists[0]!.cable;
  const j = nodes.twists[0]!.cable_index;
  const FRAME = 51;
  const turns = (await (await fetch(`${own.url}api/turns?${q}&start=${FRAME}&count=1&twists=1`)).json()) as { twists: { angle: number[]; length: number[] }[] };
  const theta = turns.twists[0]!.angle[0]!;
  const helix = turns.twists[0]!.length[0]!;
  const tubeMarks = (p: Page): Promise<{ twist: number; as: string; colour: string; opacity: number; chosen: string; under: string; radius: number }[]> => p.ev("window.__involve.twistMarks()");
  for (const [w, h, touch] of [
    [1400, 900, false],
    [360, 740, true],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, ...(touch ? { hasTouch: true, isMobile: true } : {}) });
    try {
      await p.page.goto(`${own.url}?${q}&frame=${FRAME}`);
      await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
      await p.page.waitForTimeout(300);
      // the panels closed: at 360 the column covers the view
      const lay = await p.ev<any>("window.__involve.layout()");
      for (const [v, on] of Object.entries(lay.panels)) if (on) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
      const label = `${w} x ${h}`;
      // 1. from the view: a click (a tap) on the tube's middle
      const e = (await p.ev<any>("window.__involve.twists()")).drawn[0].axis as number[][];
      const at = await p.ev<Pt>(`window.__involve.toClient(${[0, 1, 2].map((i) => (e[0]![i]! + e[1]![i]!) / 2).join(", ")})`);
      const view0 = await p.still();
      const before = await p.pixel(at);
      await p.page.waitForTimeout(DOUBLE_MS + 100);
      if (touch) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.click(at.x, at.y);
      await p.frames();
      let s = await p.sel();
      expect(s.key, `${label}: the tube chooses its cord`).toBe(`cable:${j}`);
      let m = await tubeMarks(p);
      expect(m.map((x) => [x.twist, x.as]), `${label}: the tube marked as selected`).toEqual([[0, "selection"]]);
      // the mark's colour the theme's selection measured on the tube's own
      // (theme.ts cordMarks, as a cord's sleeve is on the cord's)
      const pal = PALETTES[(await p.ev<string>("document.documentElement.dataset.theme")) === "light" ? "light" : "dark"];
      expect(sleeveOf(m[0]!)).toEqual(twistMarkOn(pal, "selection", m[0]!.under));
      expect(m[0]!.segments, "the cage drawn").toBeGreaterThan(0);
      const after = await p.pixel(at);
      console.log(`${label}: the tube's middle ${before} unselected, ${after} selected (the cord's sleeve over its helix; the tube's cage ${m[0]!.colour}, ${m[0]!.chosen}, ${m[0]!.segments} lines, over ${m[0]!.under}, radius ${(m[0]!.radius * 1000).toFixed(2)} mm)`);
      expect(after, `${label}: the mark drawn over the tube`).not.toEqual(before);
      expect(await p.still(), `${label}: the view did not move`).toEqual(view0);
      // read out with its cord: the twist in turns, and one length, the
      // helix's (J.6's record: the card's 279.8 mm against the tube's 279.9)
      const lines: string[] = await p.ev("[...document.querySelectorAll('#readoutLines > div')].map((d) => d.textContent)");
      console.log(`${label}: ${lines.join(" | ")}`);
      const tw = lines.find((l) => l.startsWith("twisted segment 0:"))!;
      expect(tw, lines.join(" | ")).toBeDefined();
      expect(tw).toContain(`${Number((theta / (2 * Math.PI)).toPrecision(3))} turns`);
      expect(tw).toContain("slack by");
      const len = lines.find((l) => l.startsWith("length"))!;
      expect(Math.abs(si(len) - helix)).toBeLessThanOrEqual(place(len) / 2 + 1e-12);
      expect(Math.abs(si(tw.split("length ")[1]!) - helix)).toBeLessThanOrEqual(place(tw.split("length ")[1]!) / 2 + 1e-12);
      // the plot: its tension by default; its twist and length offered
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(`tension:${j}`);
      expect(plot.options.map((o: { key: string }) => o.key)).toEqual(expect.arrayContaining(["twist_angle:0", "twist_length:0"]));
      await p.shot(`J7-twist-chosen-view-${w}`);
      // a second click lets it go, and its mark
      await p.page.waitForTimeout(DOUBLE_MS + 100);
      if (touch) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.click(at.x, at.y);
      await p.frames();
      expect((await p.sel()).key).toBe("");
      expect(await tubeMarks(p)).toEqual([]);
      // 2. from its cord's row
      await showView(p.page, "bodies");
      await p.page.locator("#cableList .component-name").nth(j).click();
      await p.frames();
      s = await p.sel();
      expect(s.key, `${label}: its cord's row`).toBe(`cable:${j}`);
      expect(rowsOf(s, "cable")).toEqual([j]);
      expect((await tubeMarks(p)).map((x) => x.as)).toEqual(["selection"]);
      await p.shot(`J7-twist-chosen-row-${w}`);
      await p.page.locator("#cableList .component-name").nth(j).click();
      expect((await p.sel()).key).toBe("");
      // 3. from its twist_slack event's Frame (the Cables section folded,
      // so the reveal unfolds it)
      await p.page.click("#secCables");
      await showView(p.page, "controls");
      const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
      const k = evs.findIndex((t) => t.includes("twist_slack"));
      expect(k, `twist_slack among ${JSON.stringify(evs)}`).toBeGreaterThanOrEqual(0);
      // the event strip's row reads it as a sentence (events.ts)
      expect(evs[k]).toContain(`cord ${cord}'s twisted segment 0 went slack`);
      await p.page.locator("#eventList .event-item").nth(k).click();
      await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
      expect((await p.sel()).key, "choosing the event selects nothing").toBe("");
      const em = await p.ev<any>("window.__involve.eventMark()");
      expect(em.mark.twist, "the event names the twisted segment").toBe(0);
      expect(em.mark.cable).toBe(j);
      // the whole helix sleeved, every chord of the cord's polyline
      const chords = (await p.ev<number>(`window.__involve.viewer.current.cables[${j}].points.length`)) / 3 - 1;
      expect(em.drawn.eventSegments?.length, "every chord of the helix").toBe(chords);
      m = await tubeMarks(p);
      expect(m.map((x) => x.as), "the tube marked as the event's").toEqual(["event"]);
      expect(sleeveOf(m[0]!)).toEqual(twistMarkOn(pal, "event", m[0]!.under));
      expect(em.title).toContain(`${cord}, twisted segment 0`);
      console.log(`${label}: twist_slack marks ${em.drawn.eventSegments.length} of ${chords} chords and the tube (${m[0]!.colour}); "${em.title}"`);
      await p.shot(`J7-twist-event-${w}`);
      // at 360 the column covers the dock: closed, as a user closes it to
      // reach the event's line under the track
      if (w === 360) await p.ev(`window.__involve.togglePanel("controls")`);
      await p.page.click("#eventFrame", { timeout: 15_000 });
      await p.frames();
      s = await p.sel();
      expect(s.key, `${label}: Frame selects the cord carrying the twist`).toBe(`cable:${j}`);
      expect(s.sections.cable, "its section unfolded").toBe(true);
      expect((await tubeMarks(p)).map((x) => x.as).sort()).toEqual(["event", "selection"]);
      await p.shot(`J7-twist-event-frame-${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  }
  await own.stop();
  fs.rmSync(dir, { recursive: true, force: true });
});

// Rung U.7 (1.12.0): a coupling, the spring's peer, selected as a spring
// is: by a click on its lines in the view, a click on its row's name, or
// its coupling_band event's Frame; marked (its lines drawn again over
// everything in the selection's colour, measured on its brass as a
// spring's sleeve is on its coil: theme.ts cordMarks), its row selected
// and revealed, read out on the card (what it carries, its band state,
// its loss), its force or torque the plot's quantity; a second click lets
// it go; nothing moves the view.  On the ladder's train and backlash pair.
test("a coupling is selected from the view, its row and its event's Frame: marked, its row selected, read out and plotted, the view still", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.train, 6);
    const train = JSON.parse(fs.readFileSync(TRAIN, "utf8"));
    const B = train.bodies.find((b: { name: string }) => b.name === "B").position;
    await p.ev(`window.__involve.focus(${B[0]}, ${B[1]}, ${B[2]}, 0.25)`);
    await p.frames();
    type Drawn = { couplings: { name: string; lines: number[][][] | null }[]; mark: { index: number; colour: string; opacity: number; chosen: string } | null };
    const drawn = (): Promise<Drawn> => p.ev("window.__involve.couplings()");
    const k = 1;
    const name = train.tendons.couplings[k].name as string;
    const ring = (await drawn()).couplings[k]!.lines![2]!;
    const at = await p.ev<Pt>(`window.__involve.toClient(${ring[Math.floor(ring.length / 2)]!.join(", ")})`);
    const still = await p.still();
    // from the view
    await p.click(at);
    let s = await p.sel();
    expect(s.key, "a click on its lines").toBe(`coupling:${k}`);
    expect(s.name).toBe(name);
    expect(s.rows.coupling[k], "its row selected").toBe(true);
    expect(s.sections.coupling).toBe(true);
    const m = (await drawn()).mark!;
    expect(m.index).toBe(k);
    const want = cordMarks(PALETTES.dark, PALETTES.dark.coupling, "hairline").selection;
    expect({ colour: m.colour, opacity: m.opacity, chosen: m.chosen }, "marked in the selection's colour").toEqual(want);
    const ro = await p.readout();
    console.log(`selected ${name}: ${ro}`);
    expect(ro).toContain(`${name} (coupling)`);
    expect(ro).toMatch(/torque on C: -?[\d.]+ m?N m/);
    expect(ro).toContain("meshed, no backlash");
    expect(ro).toContain("loss since t = 0");
    const plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key, "the plot's quantity its torque").toBe(`coupling_force:${k}`);
    expect(await p.still(), "the view did not move").toEqual(still);
    await p.shot("coupling-selected");
    // a second click lets it go
    await p.click(at);
    s = await p.sel();
    expect(s.key).toBe("");
    expect((await drawn()).mark).toBeNull();
    // from its row
    await showView(p.page, "bodies");
    await p.page.locator("#couplingList .component-name").nth(0).click();
    await p.frames();
    s = await p.sel();
    expect(s.key, "a click on its row").toBe("coupling:0");
    expect((await drawn()).mark?.index).toBe(0);
    expect(await p.page.locator("#couplingList .component-name").nth(0).getAttribute("aria-pressed")).toBe("true");
    await p.shot("coupling-row-selected");
    // its event's Frame (the backlash pair's coupling_band)
    await p.open(ids.backlash);
    await showView(p.page, "controls");
    const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    const e = evs.findIndex((t) => t.includes("coupling_band"));
    expect(e, `coupling_band among ${evs.length} events`).toBeGreaterThanOrEqual(0);
    await p.page.locator("#eventList .event-item").nth(e).click();
    await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
    expect((await p.sel()).key, "choosing the event selects nothing").toBe("");
    await p.page.click("#eventFrame");
    await p.frames();
    s = await p.sel();
    console.log(`coupling_band: Frame selected ${s.key} (${s.name})`);
    expect(s.key).toBe("coupling:0");
    expect(s.sections.coupling, "its section unfolded").toBe(true);
    expect((await drawn()).mark?.index).toBe(0);
    await p.shot("coupling-event-selected");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung W.7 (1.13.0): a pin, the spring's peer, selected as a spring is: by
// a click on its pin in the view, a click on its row's name, or its
// loop_singular event's Frame; marked (a see-through pin about it over
// everything in the selection's colour, measured on the pin's colour as a
// spring's sleeve is on its coil: theme.ts cordMarks), its row selected
// and revealed, read out on the card (its reaction's size and components),
// its reaction's first component the plot's quantity; a second click lets
// it go; nothing moves the view.  On the ladder's four-bar and the
// parallelogram through its flat pose.
test("a pin is selected from the view, its row and its event's Frame: marked, its row selected, read out and plotted, the view still", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.fourbar, 60);
    const fourbar = JSON.parse(fs.readFileSync(FOURBAR, "utf8"));
    await p.ev("window.__involve.focus(0.035, 0, 0.025, 0.15)");
    await p.frames();
    type Drawn = { pins: { name: string; centre: number[] | null; radius: number }[]; mark: { index: number; colour: string; opacity: number; chosen: string; centre: number[]; radius: number } | null };
    const drawn = (): Promise<Drawn> => p.ev("window.__involve.pins()");
    const name = fourbar.tendons.pins[0].name as string;
    const at = await p.ev<Pt>(`window.__involve.toClient(${(await drawn()).pins[0]!.centre!.join(", ")})`);
    const still = await p.still();
    // from the view
    await p.click(at);
    let s = await p.sel();
    expect(s.key, "a click on its pin").toBe("pin:0");
    expect(s.name).toBe(name);
    expect(s.rows.pin[0], "its row selected").toBe(true);
    expect(s.sections.pin).toBe(true);
    const m = (await drawn()).mark!;
    expect(m.index).toBe(0);
    expect(m.centre, "the mark about the pin").toEqual((await drawn()).pins[0]!.centre);
    const want = cordMarks(PALETTES.dark, PALETTES.dark.pin, "tube").selection;
    expect({ colour: m.colour, opacity: m.opacity, chosen: m.chosen }, "marked in the selection's colour").toEqual(want);
    const ro = await p.readout();
    console.log(`selected ${name}: ${ro}`);
    expect(ro).toContain(`${name} (pin)`);
    expect(ro).toMatch(/reaction on Coupler: -?[\d.]+ m?N/);
    expect(ro).toMatch(/along \(0 0 1\)/);
    const plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key, "the plot's quantity its reaction's first component").toBe("pin_reaction:0:0");
    expect(await p.still(), "the view did not move").toEqual(still);
    await p.shot("pin-selected");
    // a second click lets it go
    await p.click(at);
    s = await p.sel();
    expect(s.key).toBe("");
    expect((await drawn()).mark).toBeNull();
    // from its row
    await showView(p.page, "bodies");
    await p.page.locator("#pinList .component-name").nth(0).click();
    await p.frames();
    s = await p.sel();
    expect(s.key, "a click on its row").toBe("pin:0");
    expect((await drawn()).mark?.index).toBe(0);
    expect(await p.page.locator("#pinList .component-name").nth(0).getAttribute("aria-pressed")).toBe("true");
    await p.shot("pin-row-selected");
    // its event's Frame (the parallelogram through its flat pose)
    await p.open(ids.flat);
    await showView(p.page, "controls");
    const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    const e = evs.findIndex((t) => t.includes("loop_singular"));
    expect(e, `loop_singular among ${evs.length} events`).toBeGreaterThanOrEqual(0);
    await p.page.locator("#eventList .event-item").nth(e).click();
    await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
    expect((await p.sel()).key, "choosing the event selects nothing").toBe("");
    await p.page.click("#eventFrame");
    await p.frames();
    s = await p.sel();
    console.log(`loop_singular: Frame selected ${s.key} (${s.name})`);
    expect(s.key).toBe("pin:0");
    expect(s.sections.pin, "its section unfolded").toBe(true);
    expect((await drawn()).mark?.index).toBe(0);
    await p.shot("pin-event-selected");
    // the mark stands round the pin at any zoom: PIN_MARK_RADII its radius,
    // also where the pin is held at its least size on screen far out
    for (const d of [0.2, 20]) {
      await p.ev(`window.__involve.focus(0.03, 0, 0.02, ${d})`);
      await p.frames();
      const now = await drawn();
      console.log(`from ${d} m: the pin drawn ${(now.pins[0]!.radius * 1000).toFixed(3)} mm in radius, its mark ${(now.mark!.radius * 1000).toFixed(3)} mm`);
      expect(now.mark!.radius, `from ${d} m: the mark round the pin`).toBeGreaterThanOrEqual(PIN_MARK_RADII * now.pins[0]!.radius * (1 - 1e-9));
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung X.7 (1.14.0): a screw is carried by its body, a joint spring is the
// spring's peer.  A click on the screw's pitch line selects its body (the
// body's row selected, its box drawn, the pitch line drawn again wider in
// the selection's colour measured on the body's: theme.ts cordMarks), read
// out as a slide with its turn and friction torque; a joint spring is
// selected by a click on its coil, its row's name in Springs, or its
// spring_travel's Frame: marked (its coil drawn again wider in the
// selection's colour measured on its colour now), its row selected, read
// out (its moment and q), its moment the plot's quantity; nothing moves
// the view.  On the ladder's lead screw and torsion lid.
test("a screw selects its body from its pitch line, marked and read out with its turn; a joint spring from its coil, its row and its event's Frame: marked, read out and plotted, the view still", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.lift, 50);
    type Sc = { drawn: { body: number; spoke: number[][] | null; colour: string; chosen: boolean }[] };
    const sc = (): Promise<Sc> => p.ev("window.__involve.screws()");
    const sp = (await sc()).drawn[0]!.spoke!;
    await p.ev(`window.__involve.focus(${sp[0]!.join(", ")}, 0.03)`);
    await p.frames();
    const d = (await sc()).drawn[0]!.spoke!;
    const at = await p.ev<Pt>(`window.__involve.toClient(${(d[0]![0]! + d[1]![0]!) / 2}, ${(d[0]![1]! + d[1]![1]!) / 2}, ${(d[0]![2]! + d[1]![2]!) / 2})`);
    let still = await p.still();
    await p.click(at);
    let s = await p.sel();
    const nut = (await sc()).drawn[0]!.body;
    expect(s.key, "a click on its pitch line selects its body").toBe(`body:${nut}`);
    expect(s.rows.body[nut], "its body's row selected").toBe(true);
    expect((await sc()).drawn[0]!.chosen, "its pitch line marked").toBe(true);
    let ro = await p.readout();
    console.log(`selected the screw's body: ${ro}`);
    expect(ro).toMatch(/travel from frame 0: -?[\d.]+ mm/);
    expect(ro).toMatch(/turn: -?[\d.]+ rad \(/);
    expect(ro).toMatch(/friction torque: -?[\d.]+ m?N m/);
    expect(await p.still(), "the view did not move").toEqual(still);
    await p.shot("screw-selected");
    await p.click(at);
    expect((await p.sel()).key).toBe("");
    expect((await sc()).drawn[0]!.chosen).toBe(false);
    // the joint spring, from its coil
    await p.open(ids.lid, 50);
    type Js = { springs: { centre: number[] | null; first: number[] | null; colour: string | null }[]; mark: { index: number; colour: string; opacity: number; chosen: string } | null };
    const js = (): Promise<Js> => p.ev("window.__involve.jointSprings()");
    await p.ev(`window.__involve.focus(${(await js()).springs[0]!.centre!.join(", ")}, 0.03)`);
    await p.frames();
    const on = await p.ev<Pt>(`window.__involve.toClient(${(await js()).springs[0]!.first!.join(", ")})`);
    still = await p.still();
    await p.click(on);
    s = await p.sel();
    expect(s.key, "a click on its coil").toBe("joint_spring:0");
    expect(s.name).toBe("torsion");
    expect(s.rows.joint_spring[0], "its row selected").toBe(true);
    expect(s.rows.spring, "no point spring's row").toEqual([]);
    expect(s.sections.joint_spring).toBe(true);
    const m = (await js()).mark!;
    expect(m.index).toBe(0);
    const want = cordMarks(PALETTES.dark, (await js()).springs[0]!.colour!, "hairline").selection;
    expect({ colour: m.colour, opacity: m.opacity, chosen: m.chosen }, "marked in the selection's colour measured on its colour").toEqual(want);
    ro = await p.readout();
    console.log(`selected the joint spring: ${ro}`);
    expect(ro).toContain("torsion (joint spring)");
    expect(ro).toMatch(/moment: -?[\d.]+ m?N m/);
    expect(ro).toMatch(/q: -?[\d.]+ deg, -?[\d.]+ deg from its rest/);
    expect((await p.ev<any>("window.__involve.plot()")).key, "the plot's quantity its moment").toBe("joint_spring_moment:0");
    expect(await p.still(), "the view did not move").toEqual(still);
    await p.shot("joint-spring-selected");
    await p.click(on);
    expect((await p.sel()).key).toBe("");
    expect((await js()).mark).toBeNull();
    // from its row in Springs
    await showView(p.page, "bodies");
    await p.page.locator("#springList .joint-spring .component-name").nth(0).click();
    await p.frames();
    expect((await p.sel()).key, "a click on its row").toBe("joint_spring:0");
    expect((await js()).mark?.index).toBe(0);
    expect(await p.page.locator("#springList .joint-spring .component-name").nth(0).getAttribute("aria-pressed")).toBe("true");
    await p.shot("joint-spring-row-selected");
    // its spring_travel's Frame
    await p.open(ids.lidtravel);
    await showView(p.page, "controls");
    const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    const e = evs.findIndex((t) => t.includes("spring_travel"));
    expect(e, `spring_travel among ${evs.length} events`).toBeGreaterThanOrEqual(0);
    await p.page.locator("#eventList .event-item").nth(e).click();
    await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
    await p.page.click("#eventFrame");
    await p.frames();
    s = await p.sel();
    console.log(`spring_travel: Frame selected ${s.key} (${s.name})`);
    expect(s.key).toBe("joint_spring:0");
    expect(s.sections.joint_spring, "its section unfolded").toBe(true);
    expect((await js()).mark?.index).toBe(0);
    await p.shot("joint-spring-event-selected");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});
