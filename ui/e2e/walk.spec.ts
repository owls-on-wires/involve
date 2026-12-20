// The closing walk-through, round 1 (rung N.7, 1.1.0): a stranger with
// the binary, involve-examples and the READMEs walked every example and
// every part of the viewer and reported six things to fix.  Each is held
// here, on the runs it was seen on (the fixtures, copied in with their
// provenance in fixtures/README.md, and the shipped examples), each run by
// the suite itself:
//
// 1. Float noise shown in scientific notation instead of 0: the
//    carriage's drum at rest read "speed: -1.272e-13 deg/s", the
//    counterweight's buffer stop "-1.14e-21 mN", plots "2.086e-20 mm".
//    No read-out line and no plot label of these runs, at the start and at
//    the end, every body and every quantity, carries a number in
//    e-notation; the counterweight's buffer at the end reads 0.
// 2. The mesh detail menu said "5,000 faces" while the info panel said
//    "12,432 faces drawn": each level's label is the count the info panel
//    gives once that level is drawn.
// 3. An event's values were in the browser's tooltip alone, raw SI
//    ("tension=13.2092 limit=11.1333"): its row shows them in units, a
//    click writes the event under the track, the cord's row shows its
//    limit, and its tension plot draws the limit.
// 4. The wheel zoomed toward the scene's centre, so a part pointed at
//    left the screen: the place under the pointer stays under it as the
//    view closes in (a middle-button drag still dollies to the centre).
// 5. The section's mode menu cut its own words ("plane containing an
//    ax"): every option fits.
// (6, the relay README's numbers, is involve-examples' own.)
//
// Screenshots go to out/e2e/walk/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView, shippedScene } from "./support";

const SHOTS = path.join(OUT, "walk");
const FIX = path.join(REPO, "ui", "e2e", "fixtures");
/** [source (a path, or a function packing it: a shipped scene), name in the root, extra run flags] */
const RUNS: [string | (() => string), string, string[]][] = [
  [path.join(FIX, "carriage.iscene"), "carriage", []],
  [path.join(FIX, "counterweight.iscene"), "counterweight", []],
  [path.join(FIX, "tackle.iscene"), "tackle", []],
  [path.join(FIX, "winch.iscene"), "winch", []],
  [path.join(FIX, "relay.iscene"), "relay", []],
  // the example's own build runs it so: its design check refuses it on purpose
  [path.join(FIX, "faults.iscene"), "faults", ["--no-check"]],
  [() => shippedScene("stop"), "stop", []],
  [() => shippedScene("faults"), "shipped_faults", []],
];
/** A number in e-notation: what the solver's residue looked like. */
const E_NOTATION = /\d(\.\d+)?e[-+]?\d/;

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-walk-"));
  for (const [src, n, flags] of RUNS) {
    fs.copyFileSync(typeof src === "string" ? src : src(), path.join(tmp, `${n}.iscene`));
    try {
      execFileSync(BINARY, ["run", path.join(tmp, `${n}.iscene`), ...flags], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.existsSync(path.join(tmp, `${n}.isim`)), `${n}.isim written`).toBe(true);
  }
  server = await startServer([tmp]);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser, width = 1400, height = 900): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width, height } });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(name: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(`0/${name}.isim`)}&frame=${frame}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(350);
    const s = await this.state();
    expect(s.error).toBeNull();
    return s;
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`window.__involve.state().frame === ${i}`);
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

test("1: the solver's residue reads 0, never in e-notation, in the read-out and the plot", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    let lines = 0;
    let labels = 0;
    for (const name of ["carriage", "counterweight", "stop", "shipped_faults", "faults"]) {
      const s = await p.open(name);
      // the joints' forces come with the frames' first chunk
      await p.page.waitForFunction("window.__involve.jointsMeta() !== null || window.__involve.turnsErrors().turns !== null");
      const bodies: { name: string; kind: string }[] = await p.ev("fetch('api/run?run=' + encodeURIComponent(window.__involve.state().run)).then((r) => r.json()).then((j) => j.bodies)");
      for (const frame of [0, s.frames - 1]) {
        await p.seek(frame);
        for (let i = 0; i < bodies.length; i++) {
          await p.ev(`window.__involve.select(${i})`);
          const r = await p.ev("window.__involve.readout()");
          expect(r.shown, `${name} frame ${frame} ${bodies[i]!.name}`).not.toBeNull();
          expect(r.shown, `${name} frame ${frame} ${bodies[i]!.name}: ${r.shown}`).not.toMatch(E_NOTATION);
          lines += r.value.lines.length;
        }
        await p.ev("window.__involve.select(null)");
        const opts: { key: string; label: string }[] = (await p.ev("window.__involve.plot()")).options.filter((o: any) => o.key);
        for (const o of opts) {
          await p.page.selectOption("#plotQuantity", o.key);
          const words = await p.ev("[document.getElementById('plotHi').textContent, document.getElementById('plotLo').textContent, document.getElementById('plotValue').textContent].join(' | ')");
          expect(words, `${name} frame ${frame} ${o.label}: ${words}`).not.toMatch(E_NOTATION);
          labels++;
        }
        await p.page.selectOption("#plotQuantity", "");
      }
      if (name === "counterweight") {
        // the walk-through's case: at the end, the car's buffer stop has
        // let go, and its force (the README's claim) reads 0
        await p.seek(s.frames - 1);
        const car = bodies.findIndex((b) => b.name === "Car");
        await p.ev(`window.__involve.select(${car})`);
        const r = await p.ev("window.__involve.readout()");
        console.log(`counterweight at the end, Car: ${r.value.lines.join(" / ")}`);
        expect(r.value.lines).toContain("stop Frame.buffer|Car.floor: 0 N");
        await p.shot("item1_counterweight_end_car");
      }
      if (name === "carriage") {
        await p.seek(s.frames - 1);
        const drum = bodies.findIndex((b) => b.name === "Drum");
        await p.ev(`window.__involve.select(${drum})`);
        const r = await p.ev("window.__involve.readout()");
        console.log(`carriage at the end, Drum: ${r.value.lines.join(" / ")}`);
        expect(r.value.lines).toContain("speed: 0 deg/s");
        await p.shot("item1_carriage_end_drum");
      }
    }
    console.log(`item 1: ${lines} read-out lines and ${labels} plots read, none in e-notation`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("2: each mesh detail level is named by the faces the info panel counts drawn", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    for (const name of ["tackle", "relay"]) {
      await p.open(name);
      const seen: string[] = [];
      for (const level of [0, 1, 2]) {
        await p.ev(`window.__involve.setDetail(${level})`);
        await p.page.waitForFunction("window.__involve.state().ready && window.__involve.state().meshesPending === 0");
        await p.page.waitForTimeout(200);
        // the level as the menu shows it: since round 3 (item 2) a level
        // that draws what a finer one does is not listed, and is shown as
        // that one (walk3.spec.ts)
        const label: string = await p.ev("document.querySelector('#detail').selectedOptions[0].textContent");
        const info: string = await p.ev("document.getElementById('infoText').textContent");
        const want = Number(label.replace(/ faces.*/, "").replace(/,/g, ""));
        const drawn = Number((/([\d,]+) faces drawn/.exec(info)?.[1] ?? "").replace(/,/g, ""));
        seen.push(`${label} = ${drawn}`);
        expect(drawn, `${name} level ${level}: menu "${label}", info "${info}"`).toBe(want);
      }
      console.log(`item 2, ${name}: ${seen.join("; ")}`);
      if (name === "tackle") await p.shot("item2_tackle_coarsest");
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("3: an event's values in units in its row and under the track; the cord's limit in its row and on its plot", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open("faults");
    const events: any[] = await p.ev("fetch('api/events?run=' + encodeURIComponent(window.__involve.state().run)).then((r) => r.json()).then((j) => j.events)");
    expect(events.length).toBeGreaterThan(0);
    const rows: string[] = await p.ev("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    expect(rows.length).toBe(events.length);
    for (const r of rows) expect(r, r).not.toMatch(/=/);
    const over = events.findIndex((e) => e.kind === "cable_overload");
    const through = events.findIndex((e) => e.kind === "route_through_body");
    expect(over).toBeGreaterThanOrEqual(0);
    expect(rows[over]).toMatch(/tension \d+(\.\d+)? N, limit \d+(\.\d+)? N/);
    if (through >= 0) expect(rows[through]).toMatch(/depth \d\.\d+ mm, clearance \d\.\d+ mm/);
    console.log(`item 3, the rows: ${rows.join(" | ")}`);
    // a mark clicked (a tap is a click) goes to its frame and writes the
    // event under the track
    await p.page.locator(`#eventMarks button[data-events~="${over}"]`).click();
    await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
    const note: string = await p.ev("document.getElementById('eventNote').textContent");
    console.log(`item 3, the note: ${note}`);
    expect(note).toMatch(/^event: .*cable_overload.*tension \d+(\.\d+)? N, limit \d+(\.\d+)? N/);
    // the cord's limit in its row, and across its tension's plot
    const cable = String(events[over].where).split("/")[0];
    const cables: any[] = await p.ev("fetch('api/run?run=' + encodeURIComponent(window.__involve.state().run)).then((r) => r.json()).then((j) => j.cables)");
    const j = cables.findIndex((c) => c.name === cable);
    const limit = cables[j].break_load / (cables[j].safety_factor ?? 1);
    const row: string = await p.ev(`document.querySelectorAll('#cableList .component-name')[${j}].textContent`);
    expect(row).toContain(`limit ${limit.toPrecision(3)} N`);
    await p.page.selectOption("#plotQuantity", `tension:${j}`);
    const lim = await p.ev("({ label: document.getElementById('plotLimitLabel').textContent, hidden: document.getElementById('plotLimitLabel').hidden, vis: document.getElementById('plotLimit').getAttribute('visibility'), y: Number(document.getElementById('plotLimit').getAttribute('y1')) })");
    expect(lim.hidden).toBe(false);
    expect(lim.vis).toBe("visible");
    expect(lim.label).toBe(`limit ${limit.toPrecision(3)} N`);
    // the line at the limit's height in the plot's range
    const plot = await p.ev("window.__involve.plot()");
    expect(lim.y).toBeCloseTo(100 - ((limit - plot.range[0]) / (plot.range[1] - plot.range[0])) * 100, 1);
    await p.shot("item3_faults_event_note_limit");
    // a step away: the note no longer says what is shown, and goes
    const f = (await p.state()).frame;
    await p.seek(f === s.frames - 1 ? f - 1 : f + 1);
    await p.page.waitForFunction("document.getElementById('eventNote').hidden");
    // a cord with no break load has no limit: no line
    const free = cables.findIndex((c) => !c.break_load);
    if (free >= 0) {
      await p.page.selectOption("#plotQuantity", `tension:${free}`);
      expect(await p.ev("document.getElementById('plotLimitLabel').hidden")).toBe(true);
    }
    // and at 360 px, where the events list is in the folded View panel
    await p.page.selectOption("#plotQuantity", "");
    expect(p.errors).toEqual([]);
    const q = await Page.make(browser, 360, 740);
    try {
      await q.open("faults");
      await q.page.locator(`#eventMarks button[data-events~="${over}"]`).click();
      await q.page.waitForFunction("!document.getElementById('eventNote').hidden");
      const box = await q.ev("document.getElementById('eventNote').getBoundingClientRect().toJSON()");
      expect(box.right).toBeLessThanOrEqual(360);
      expect(box.bottom).toBeLessThanOrEqual(740);
      await q.shot("item3_faults_event_note_360");
      expect(q.errors).toEqual([]);
    } finally {
      await q.close();
    }
  } finally {
    await p.close();
  }
});

test("4: the wheel zooms toward the place under the pointer; a middle drag to the centre", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("winch");
    const bodies: { name: string }[] = await p.ev("fetch('api/run?run=' + encodeURIComponent(window.__involve.state().run)).then((r) => r.json()).then((j) => j.bodies)");
    const drum = bodies.findIndex((b) => b.name === "Drum");
    const X: number[] = (await p.ev("window.__involve.digest()")).X.slice(7 * drum, 7 * drum + 3); // its frame's origin, world
    const at = (): Promise<{ x: number; y: number }> => p.ev(`window.__involve.toClient(${X[0]}, ${X[1]}, ${X[2]})`);
    const a = await at();
    const d0 = (await p.ev("window.__involve.layout()")).zoom.distance;
    const centre = await p.ev("window.__involve.view()");
    // the drum is off the view's centre, so a zoom to the centre moves it
    // the free part in the canvas's pixels, moved onto the page (M.1: the
    // canvas starts right of the activity bar, under the title)
    const vb = (await p.page.locator("#view").boundingBox())!;
    const fr = { x: vb.x + centre.free.x, y: vb.y + centre.free.y, w: centre.free.w, h: centre.free.h };
    const off = Math.hypot(a.x - (fr.x + fr.w / 2), a.y - (fr.y + fr.h / 2));
    console.log(`item 4: the drum at (${a.x.toFixed(0)}, ${a.y.toFixed(0)}), ${off.toFixed(0)} px off the view's centre, distance ${d0.toFixed(3)}`);
    expect(off).toBeGreaterThan(50);
    await p.shot("item4_winch_before");
    await p.page.mouse.move(a.x, a.y);
    for (let k = 0; k < 12; k++) {
      await p.page.mouse.wheel(0, -200);
      await p.page.waitForTimeout(60);
    }
    await p.page.waitForTimeout(500);
    const b = await at();
    const d1 = (await p.ev("window.__involve.layout()")).zoom.distance;
    console.log(`item 4: after 12 wheel steps the drum at (${b.x.toFixed(1)}, ${b.y.toFixed(1)}), distance ${d1.toFixed(3)} (${((d1 / d0) * 100).toFixed(0)} %)`);
    expect(d1).toBeLessThan(d0 * 0.5);
    // a zoom to the view's centre would have carried the drum off by its
    // offset times the zoom's (d0 / d1 - 1): some 380 px here.  Under the
    // pointer it stays, but for the pointer's rounding to a whole pixel,
    // magnified as the view closes in (by the drum's depth's ratio, near
    // the zoom's 3.4 times): a few pixels
    const drift = Math.hypot(b.x - a.x, b.y - a.y);
    const centreShift = off * (d0 / d1 - 1);
    console.log(`item 4: the drum moved ${drift.toFixed(1)} px; a zoom to the centre would have moved it ${centreShift.toFixed(0)} px`);
    expect(drift).toBeLessThan(Math.min(10, 0.05 * centreShift));
    await p.shot("item4_winch_zoomed_to_drum");
    // a middle-button drag dollies toward the orbit's centre, as before
    // (three r160 reads that drag's pointer wrongly): the centre stays put
    const t0: number[] = (await p.ev("window.__involve.camera()")).target;
    await p.page.mouse.move(700, 400);
    await p.page.mouse.down({ button: "middle" });
    for (let k = 1; k <= 10; k++) await p.page.mouse.move(700, 400 - 6 * k);
    await p.page.mouse.up({ button: "middle" });
    await p.page.waitForTimeout(300);
    const t1: number[] = (await p.ev("window.__involve.camera()")).target;
    expect(Math.hypot(t1[0]! - t0[0]!, t1[1]! - t0[1]!, t1[2]! - t0[2]!)).toBeLessThan(1e-9);
    // and the wheel after it is the pointer's again
    const c = await at();
    await p.page.mouse.move(c.x, c.y);
    await p.page.mouse.wheel(0, -200);
    await p.page.waitForTimeout(300);
    const e = await at();
    expect(Math.hypot(e.x - c.x, e.y - c.y)).toBeLessThan(5);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("5: the section's mode menu and the detail menu show their words whole", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("relay");
    await showView(p.page, "controls");
    await p.page.selectOption("#clipMode", "contains");
    await p.page.waitForTimeout(200);
    for (const id of ["clipMode", "detail"]) {
      const fit = await p.ev(`(() => {
        const s = document.getElementById(${JSON.stringify(id)});
        const g = document.createElement("canvas").getContext("2d");
        g.font = getComputedStyle(s).font;
        return { widest: Math.max(...[...s.options].map((o) => g.measureText(o.text).width)), room: s.clientWidth - 24, texts: [...s.options].map((o) => o.text) };
      })()`);
      console.log(`item 5: #${id} ${fit.texts.join(" / ")}: widest ${fit.widest.toFixed(0)} px in ${fit.room} px`);
      expect(fit.widest).toBeLessThanOrEqual(fit.room);
    }
    await p.shot("item5_relay_section_mode");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
