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
//
// Screenshots, in both themes, at 1400 x 900 and 360 x 740, go to
// out/e2e/selection/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";
import { parseCsv } from "../src/export";
import { DOUBLE_MS } from "../src/keys";
import { PALETTES, cordMarks, type LineMark } from "../src/theme";

/** A selected line's sleeve as the viewer reports it (viewer.ts
 *  chosenMark), as a measured mark: its colour, opacity and which it is. */
const sleeveOf = (c: { colour: string; opacity: number; chosen: string }): LineMark => ({ colour: c.colour, opacity: c.opacity, chosen: c.chosen as LineMark["chosen"] });

const SHOTS = path.join(OUT, "selection");
const SPRING = path.join(REPO, "ui", "e2e", "fixtures", "spring.json");
const FAULTS = path.join(REPO, "examples", "faults.iscene");
const RELAY = path.join(REPO, "ui", "e2e", "fixtures", "relay.iscene");

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { run: "", travel: "", faults: "", scene: "", named: "", relay: "" };

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-selection-"));
  for (const d of ["run", "travel", "faults", "alone", "relay"]) fs.mkdirSync(path.join(tmp, d));
  fs.copyFileSync(RELAY, path.join(tmp, "relay", "relay.iscene"));
  fs.copyFileSync(SPRING, path.join(tmp, "run", "scene.json"));
  fs.copyFileSync(SPRING, path.join(tmp, "alone", "scene.json"));
  // the hang's travel ends under its length at the lay: the run's
  // spring_travel monitor fires on it
  const scene = JSON.parse(fs.readFileSync(SPRING, "utf8"));
  const hang = scene.tendons.springs.find((s: { name: string }) => s.name === "hang");
  hang.max_length = 0.05;
  fs.writeFileSync(path.join(tmp, "travel", "scene.json"), JSON.stringify(scene, null, 2));
  fs.copyFileSync(FAULTS, path.join(tmp, "faults", "faults.iscene"));
  // attempt 2 of rung F.8 (the verifier's probe): the faults example with
  // a spring named as each of its bodies and its cords (a name is unique
  // only within its kind; validate.rs, duplicate), each on a fixed body to
  // the world, so the run's events are the example's: Frame on an event
  // must select its cord or nothing, never the spring that shares a name
  // in its `where`
  execFileSync(BINARY, ["unpack", FAULTS, "-o", path.join(tmp, "named")], { stdio: "ignore" });
  const named = JSON.parse(fs.readFileSync(path.join(tmp, "named", "scene.json"), "utf8"));
  const fixed = named.bodies.find((b: { kind: string }) => b.kind === "fixed").name as string;
  const shared = [...named.bodies.map((b: { name: string }) => b.name), ...named.tendons.cables.map((c: { name: string }) => c.name)] as string[];
  named.tendons.springs = shared.map((n, i) => ({ name: n, body_a: fixed, point_a: [0, 0, 0], point_b: [0, 0, 0.01 * (i + 1)], stiffness: 1, rest_length: 0.01 * (i + 1) }));
  fs.writeFileSync(path.join(tmp, "named", "scene.json"), JSON.stringify(named, null, 1));
  for (const f of [path.join(tmp, "run", "scene.json"), path.join(tmp, "travel", "scene.json"), path.join(tmp, "faults", "faults.iscene"), path.join(tmp, "named", "scene.json"), path.join(tmp, "relay", "relay.iscene")]) {
    try {
      execFileSync(BINARY, ["run", "--no-check", f], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
  }
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  for (const k of ["run", "travel", "faults", "named", "relay"] as const) ids[k] = list.runs.find((r) => r.path.startsWith(`${k}/`) && r.kind !== "scene")?.id ?? "";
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
      expect(key, `${evs[k]}: Frame's selection`).toBe(mark && mark.cable !== null ? `cable:${mark.cable}` : "");
    }
    console.log(`named after bodies and cords: ${seen.join(" | ")}`);
    expect(seen.some((l) => l.includes("joint_past_stop")), "a joint's event among them").toBe(true);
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
