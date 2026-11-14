// Rung M.6's first fix round (GOAL.md, the record's "M.6, walk 1" and "M.6,
// fix round 1"): the stranger's walk 1 found, among fourteen things, these
// in the viewer, each held here on the runs it saw them on:
//
// 7. Words cut: the speed menu read "1/100 slow mo..." on every run at
//    1400 px, and at Large (115 %) text the clock's frame counter was cut
//    to "fra...".  The Export menu's size keeps its numbers and its title
//    holds the whole words (cut after the numbers by design).
// 8. Served a folder, the card read "relay/relay": the folder is said once,
//    the whole path its tooltip.
// 10. The counterweight's car, released from rest, read "speed: -5.3018
//    mm/s" at frame 0, in the read-out and the CSV: the one-sided
//    difference.  The run's first and last frames read tendon.npz's v.
// 11. A mistyped run address said the run "was moved or deleted" and the
//    column stayed on View: it says "no run named ..." and opens Files.
//
// Its second fix round, after the stranger's walk 2 (the record's "M.6,
// walk 2" and "M.6, fix round 2"):
//
// walk 2's 1. On the examples' faults run, framing the route_through_body
//    event (lift's segment 0 and the Frame body: mast, arm, brace and
//    base) fitted the whole Frame body and zoomed out to the machine, so
//    the span that runs into the brace was never shown.  It is framed on
//    the sleeved segment; the body's box stays drawn.
//
// Its third fix round, after the stranger's walk 3 (the record's "M.6,
// walk 3" and "M.6, fix round 3"):
//
// walk 3's 2. A scene that `check` refuses (typo3.json, a joint's "muu")
//    was listed as a scene and refused only once opened, under "This run
//    cannot be shown".  The listing reads it as opening does: greyed with
//    the reason; the page says "scene".
// walk 3's 3. The shipped faults run's six events drew four marks; the
//    two at 0 ms (and at 50 ms) shared one place and only the top one took
//    the click.  One mark names both and chooses each in turn.
// walk 3's 5. The events' list and line, the pinned frame's heading and
//    the track's value wrote times their own way ("70.0 ms", "t = 0.000
//    s"): as the clock writes them.
// walk 3's 6. Export's "with panels" box sat above its words' middle.
//
// Its fourth fix round, after the stranger's walk 4 (the record's "M.6,
// walk 4" and "M.6, fix round 4"):
//
// walk 4's 3. The chosen event was not marked in the Events list (no
//    highlight, no aria state): its row carries aria-current and the
//    selected rows' background while it is chosen.
// walk 4's 5. The section's "move" slider said "2e-15": it is spoken as
//    the offset's box writes it.  Export's note said "7 columns" of a CSV
//    of 9: it counts every column the file holds.
//
// Screenshots go to out/e2e/m6/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";
import { parseCsv } from "../src/export";

const SHOTS = path.join(OUT, "m6");
const FIX = path.join(REPO, "ui", "e2e", "fixtures");

/** The stranger's typo3.json (out/next/M.6/walk3/mine/), as written:
 *  `involve check` refuses its joint's "muu" (exit 65). */
const TYPO3 =
  '{"involve_scene": 3, "bodies": [{"name": "Anchor", "kind": "fixed"}, {"name": "Block", "kind": "slide", "position": [0.173205, 0.0, -0.1], "axis": [0.866025, 0.0, -0.5], "mass": 0.5}], "scenario": {"duration": 0.5, "output_rate": 400}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "tether", "EA": 100.0, "diameter": 0.001, "slack": 0.005, "break_load": 3.0, "nodes": [{"type": "end", "body": "Anchor", "point": [0, 0, 0]}, {"type": "end", "body": "Block", "point": [0, 0, 0]}]}], "joints": [{"body": "Block", "parent": "Anchor", "mu": 0.3, "muu": 0.3}]}}';

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-m6-"));
  // each run in a folder of its own name, as involve-examples' out/ is
  // (the walk served that folder and read "relay/relay")
  // (and the examples' faults run, walk 2's finding 1: it fires its
  // monitors and exits non-zero, writing its .isim)
  for (const n of ["relay", "counterweight", "faults"]) {
    const dir = path.join(tmp, n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(path.join(FIX, `${n}.iscene`), path.join(dir, `${n}.iscene`));
    try {
      execFileSync(BINARY, ["run", path.join(dir, `${n}.iscene`)], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.existsSync(path.join(dir, `${n}.isim`)), `${n}.isim written`).toBe(true);
  }
  // the shipped faults run (walk 3's 3: two events at 0 ms, two at 50 ms),
  // run as the stranger ran it
  const ship = path.join(tmp, "shipfaults");
  fs.mkdirSync(ship, { recursive: true });
  fs.copyFileSync(path.join(REPO, "examples", "faults.iscene"), path.join(ship, "shipfaults.iscene"));
  try {
    execFileSync(BINARY, ["run", path.join(ship, "shipfaults.iscene")], { stdio: "ignore" });
  } catch {
    // its monitors fire: non-zero, the .isim written
  }
  expect(fs.existsSync(path.join(ship, "shipfaults.isim")), "shipfaults.isim written").toBe(true);
  // walk 3's 2: the stranger's typo3.json, at the root's top
  fs.writeFileSync(path.join(tmp, "typo3.json"), TYPO3);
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
  static async make(browser: Browser, opts: BrowserContextOptions = {}): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 860 }, ...opts });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(name: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(`0/${name}/${name}.isim`)}&frame=${frame}`);
    await this.settled();
    const s = await this.state();
    expect(s.error).toBeNull();
    return s;
  }
  async settled(): Promise<void> {
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(350);
  }
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  text(sel: string): Promise<string> {
    return this.page.evaluate((s) => document.querySelector(s)?.textContent ?? "", sel);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  async close(): Promise<void> {
    await this.ctx.close();
  }
}

/** Each of a select's choices against the room its box gives the words
 *  (its width less its padding and the arrow, 20 px as Chromium draws it),
 *  in its own font: the widths in px. */
const FITS = `((sel) => {
  const el = document.querySelector(sel);
  const cs = getComputedStyle(el);
  const g = document.createElement("canvas").getContext("2d");
  g.font = cs.fontWeight + " " + cs.fontSize + " " + cs.fontFamily;
  const room = el.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight) - 20;
  return { room, words: [...el.options].map((o) => ({ text: o.textContent, width: g.measureText(o.textContent).width })) };
})`;

test("7: the speed menu's words and the clock's frame counter read whole", async ({ browser }) => {
  // whole at 1400 px at every text size, and at 1200 px up to Large; at
  // 1000 px with the column open the row has not the room (logged: the
  // clock is cut there, its title holding it whole, as before)
  for (const [width, height] of [[1400, 860], [1200, 800], [1000, 700]] as const) {
    const p = await Page.make(browser, { viewport: { width, height } });
    try {
      await p.open("counterweight");
      for (const size of ["100", "115", "130"]) {
        await p.ev(`window.__involve.setSetting('textSize', '${size}')`);
        await p.frames();
        await p.page.waitForTimeout(200);
        const speed = await p.ev<any>(`${FITS}('#speed')`);
        for (const w of speed.words) {
          expect(w.width, `${width} px, ${size} %: "${w.text}" in ${speed.room.toFixed(1)} px`).toBeLessThanOrEqual(speed.room);
        }
        // the clock (time and frame counter) not cut, with the column open
        // on the served folder's Files and the plot's menu beside it
        const clock = await p.ev<any>("(() => { const c = document.querySelector('#clock'); return { text: c.textContent, sw: c.scrollWidth, cw: c.clientWidth }; })()");
        console.log(`7: ${width} px ${size} %: speed room ${speed.room.toFixed(1)} px for "${speed.words.map((w: any) => w.text).join('", "')}"; clock ${clock.sw}/${clock.cw} px "${clock.text}"`);
        if (width === 1400 || (width === 1200 && size !== "130")) {
          expect(clock.sw, `${width} px, ${size} %: the clock "${clock.text}" cut`).toBeLessThanOrEqual(clock.cw + 1);
          expect(clock.text).toMatch(/frame 0 \/ \d+/);
        }
        expect(await p.ev("document.querySelector('#clock').title")).toBe(clock.text);
        // the speed in full in the menu's title
        expect(await p.ev("document.querySelector('#speed').title")).toMatch(/^playback speed: (real time \(1x\)|1\/\d+ slow motion|every frame \(one per refresh\))$/);
        if (size === "115") await p.shot(`item7_${width}_large`);
      }
      await p.ev("window.__involve.setSetting('textSize', '100')");
      // the Export menu: its numbers read whole, its words whole in its title
      if (width === 1400) {
        await showView(p.page, "controls");
        await p.page.click("#exportToggle");
        await p.page.waitForFunction("!document.getElementById('exportBox').hidden && document.getElementById('imageScale').options.length > 0");
        await p.page.evaluate(() => (document.querySelector("#exportBox") as HTMLElement).scrollIntoView());
        await p.page.waitForTimeout(300);
        const ex = await p.ev<any>(`${FITS}('#imageScale')`);
        const title: string = await p.ev("document.querySelector('#imageScale').title");
        const first = ex.words[0];
        expect(title, "the size's title").toBe(`the picture's size: ${first.text}`);
        const numbers = /^\d+ x \d+ px/.exec(first.text)![0];
        const g = await p.ev<number>(`((t) => { const el = document.querySelector('#imageScale'); const cs = getComputedStyle(el); const g = document.createElement('canvas').getContext('2d'); g.font = cs.fontWeight + ' ' + cs.fontSize + ' ' + cs.fontFamily; return g.measureText(t).width; })(${JSON.stringify(numbers)})`);
        console.log(`7: Export's size "${first.text}" (${first.width.toFixed(1)} px, the numbers ${g.toFixed(1)} px) in ${ex.room.toFixed(1)} px; title "${title}"`);
        expect(g, "the size's numbers").toBeLessThanOrEqual(ex.room);
        await p.shot("item7_export");
      }
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

test("8: a served folder's run is named once on its card, its path the tooltip", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("relay");
    const name = await p.ev<any>("(() => { const s = document.querySelector('#infoText strong'); return { text: s.textContent, title: s.title }; })()");
    console.log(`8: card "${name.text}", title "${name.title}", tab "${await p.page.title()}"`);
    expect(name).toEqual({ text: "relay", title: "relay/relay" });
    expect(await p.page.title()).toBe("relay - Involve");
    await p.shot("item8_relay");
    // the scene alone, from the same folder
    await p.page.goto(`${server.url}?run=${encodeURIComponent("0/relay/relay.iscene")}`);
    await p.settled();
    expect((await p.state()).error).toBeNull();
    expect(await p.text("#infoText strong")).toBe("relay");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("11: a mistyped run address names the run and opens Files", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // the column left on View, as the walk had it
    await p.open("relay");
    await showView(p.page, "controls");
    expect((await p.ev<any>("window.__involve.layout()")).panels.controls).toBe(true);
    await p.page.goto(`${server.url}?run=${encodeURIComponent("0/relai/relay.isim")}`);
    await p.settled();
    const s = await p.state();
    expect(s.error).toMatch(/404/);
    const hint = await p.text("#runErrorHint");
    console.log(`11: ${await p.text("#runErrorDetail")} / ${hint}`);
    expect(hint).toMatch(/^There is no run named "relai\/relay.isim" here/);
    expect(hint).not.toMatch(/^.*: it was moved or deleted\./);
    const layout = await p.ev<any>("window.__involve.layout()");
    expect(layout.panels.files, "Files open").toBe(true);
    // the tree lists the runs the server has
    await expect(p.page.locator("#tree")).toContainText("relay");
    await p.shot("item11_mistyped");
    // narrow, the column stays closed: open it would cover the page
    const q = await Page.make(browser, { viewport: { width: 360, height: 740 } });
    try {
      await q.page.goto(`${server.url}?run=${encodeURIComponent("0/relai/relay.isim")}`);
      await q.settled();
      expect((await q.ev<any>("window.__involve.layout()")).column).toBeNull();
      expect(await q.text("#runErrorHint")).toMatch(/^There is no run named/);
      await q.shot("item11_mistyped_360");
    } finally {
      await q.close();
    }
    expect(p.errors.filter((e) => !e.includes("404"))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("10: a body released from rest reads speed 0 at frame 0, in the read-out, the plot and the CSV", async ({ browser }) => {
  const p = await Page.make(browser, { acceptDownloads: true });
  try {
    await p.open("counterweight", 0);
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const car = names.indexOf("Car");
    expect(car).toBeGreaterThanOrEqual(0);
    await p.ev(`window.__involve.select(${car})`);
    await p.page.waitForFunction("window.__involve.jointsMeta() !== null");
    const r = (await p.ev<any>("window.__involve.readout()")).value;
    console.log(`10: frame 0: ${r.lines.join(" | ")}`);
    expect(Math.abs(r.speed)).toBe(0);
    expect(r.lines).toContain("speed: 0 mm/s");
    // the next frame still the frames' own difference, moving
    await p.ev("window.__involve.seek(1)");
    await p.page.waitForFunction("window.__involve.state().frame === 1");
    await p.frames();
    const r1 = (await p.ev<any>("window.__involve.readout()")).value;
    expect(Math.abs(r1.speed)).toBeGreaterThan(1);
    await p.ev("window.__involve.seek(0)");
    await p.page.waitForFunction("window.__involve.state().frame === 0");
    await p.frames();
    // the plot of the car's speed and the CSV of it start at 0
    const key = await p.ev<string>(`[...document.querySelector('#plotQuantity').options].map((o) => o.value).find((v) => v === "speed:${car}")`);
    expect(key).toBe(`speed:${car}`);
    await p.page.selectOption("#plotQuantity", key);
    await p.page.waitForTimeout(300);
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    await p.page.waitForFunction("!document.getElementById('exportBox').hidden");
    await p.page.selectOption("#tableWhat", { index: 0 });
    const [dl] = await Promise.all([p.page.waitForEvent("download"), p.page.click("#saveTable")]);
    const csv = fs.readFileSync((await dl.path())!, "utf8").trim().split(/\r?\n/);
    console.log(`10: CSV ${csv[0]} / ${csv[1]} / ${csv[2]}`);
    expect(csv[0]).toMatch(/^t \(s\),frame,Car: speed \(mm\/s\)/);
    expect(Math.abs(Number(csv[1]!.split(",")[2]))).toBe(0);
    expect(Math.abs(Number(csv[2]!.split(",")[2]))).toBeGreaterThan(1);
    await p.shot("item10_car_frame0");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("walk 2, 1: the examples' faults run's route_through_body event framed on its sleeved segment, not the Frame body", async ({ browser }) => {
  const p = await Page.make(browser);
  const cam = (): Promise<any> => p.ev("window.__involve.camera()");
  const settle = async (): Promise<void> => {
    await p.page.waitForFunction("!window.__involve.camera().easing");
    await p.frames();
  };
  try {
    await p.open("faults", 0);
    await showView(p.page, "controls");
    await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length > 0", undefined, { timeout: 60_000 });
    const items = p.page.locator("#eventList .event-item");
    const texts = await items.allTextContents();
    const k = texts.findIndex((t) => t.includes("route_through_body"));
    expect(k, `the route_through_body event among ${JSON.stringify(texts)}`).toBeGreaterThanOrEqual(0);
    await p.page.click("#home");
    await settle();
    const home = await cam();
    await items.nth(k).scrollIntoViewIfNeeded();
    await items.nth(k).click();
    await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
    await p.frames();
    const mark = await p.ev<any>("window.__involve.eventMark()");
    const names = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    expect(mark.mark.body, "the event names the Frame body").toBe(names.indexOf("Frame"));
    expect(mark.mark.segment, "and the lift cord's segment 0").toBe(0);
    const ef = await p.ev<any>("window.__involve.eventFrame()");
    expect(ef.parts.box.length, "the body's box drawn").toBe(2);
    expect(ef.parts.sleeve.length, "the segment sleeved").toBeGreaterThan(0);
    // the points framed are the sleeve's alone
    expect(ef.points).toEqual(ef.parts.sleeve);
    const boxHalf = Math.hypot(...[0, 1, 2].map((a) => ef.parts.box[1][a] - ef.parts.box[0][a])) / 2;
    console.log(`walk 2, 1: the sphere ${(ef.frame.radius * 1000).toFixed(1)} mm round the span against the Frame box's half diagonal ${(boxHalf * 1000).toFixed(1)} mm`);
    // the old framing fitted the box: the new sphere is the span's, well inside it
    expect(ef.frame.radius).toBeLessThan(boxHalf / 2);
    await p.page.click("#eventFrame");
    await settle();
    const framed = await cam();
    const dist = (c: any): number => Math.hypot(...c.position.map((x: number, i: number) => x - c.target[i]));
    expect(dist(framed), "Frame zooms in, not out to the machine").toBeLessThan(dist(home));
    // the sphere centred in the part of the view no panel covers, filling
    // it as the home view fills it with the model (as view.spec.ts holds
    // for the shipped faults run's events), and the span's ends on screen
    const view = await p.ev<any>("window.__involve.view()");
    const free = view.free;
    const vb = (await p.page.locator("#view").boundingBox())!;
    const s = await p.ev<any>(`(() => {
      const f = window.__involve.eventFrame();
      const v = window.__involve.viewer;
      const d = v.viewDirection();
      const a = Math.abs(d[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0];
      const x = [d[1] * a[2] - d[2] * a[1], d[2] * a[0] - d[0] * a[2], d[0] * a[1] - d[1] * a[0]];
      const xn = Math.hypot(...x);
      const c = f.frame.centre, r = f.frame.radius;
      const c2 = window.__involve.toClient(...c);
      const e2 = window.__involve.toClient(...c.map((q, i) => q + (r * x[i]) / xn));
      return { centre: c2, radius: Math.hypot(e2.x - c2.x, e2.y - c2.y), pts: f.parts.sleeve.map((q) => window.__involve.toClient(...q)) };
    })()`);
    const fc = { x: vb.x + free.x + free.w / 2, y: vb.y + free.y + free.h / 2 };
    const fov = await p.ev<number>("window.__involve.viewer.camera.fov");
    const t = Math.tan((fov * Math.PI) / 360);
    const half = Math.min(Math.atan((t * free.h) / vb.height), Math.atan((t * free.w) / vb.height));
    const want = ((vb.height / 2) * Math.sin(half) * 0.8) / t;
    expect(Math.hypot(s.centre.x - fc.x, s.centre.y - fc.y), "centred in the free part").toBeLessThan(2);
    expect(Math.abs(s.radius / want - 1), "the sphere fills the view as the home view fills it with the model").toBeLessThan(0.01);
    for (const q of s.pts) {
      expect(q.x, "the span inside the free part").toBeGreaterThanOrEqual(vb.x + free.x - 0.5);
      expect(q.x).toBeLessThanOrEqual(vb.x + free.x + free.w + 0.5);
      expect(q.y).toBeGreaterThanOrEqual(vb.y + free.y - 0.5);
      expect(q.y).toBeLessThanOrEqual(vb.y + free.y + free.h + 0.5);
    }
    // the span fills the view: its drawn extent on screen against the free part
    const xs = s.pts.map((q: any) => q.x);
    const ys = s.pts.map((q: any) => q.y);
    const extent = Math.hypot(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
    console.log(`walk 2, 1: framed, the span ${extent.toFixed(1)} px across on screen in a free part of ${free.w} x ${free.h} px (the sphere ${(2 * s.radius).toFixed(1)} px)`);
    expect(extent / Math.min(free.w, free.h), "the contact span fills the view").toBeGreaterThan(0.5);
    // the box still drawn, the event still chosen
    expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventBox).not.toBeNull();
    expect(await p.ev("window.__involve.viewer.cameraTouched")).toBe(true);
    await p.shot("walk2_1_framed");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("walk 3, 2: a scene the server refuses is greyed in the tree with its reason, and its page says scene", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.page.goto(server.url);
    await p.page.waitForFunction("(() => window.__involve && window.__involve.tree().rows.some((r) => r.id === '0/typo3.json'))()", undefined, { timeout: 120_000 });
    const row = (await p.ev<any>("window.__involve.tree()")).rows.find((r: any) => r.id === "0/typo3.json");
    console.log(`walk 3, 2: the row ${row.label} ${row.mark} ${row.meta}: ${row.title}`);
    expect(row.meta).toBe("unreadable");
    expect(row.error).toMatch(/^SceneError: tendons\.joints\[0\]\(Block\)/);
    expect(row.error).toContain("muu");
    expect(row.title).not.toContain("a scene alone");
    expect(await p.ev<boolean>("document.querySelector('[data-id=\"0/typo3.json\"]').classList.contains('unreadable')")).toBe(true);
    // the good runs beside it are listed as before
    const rel = (await p.ev<any>("window.__involve.tree()")).rows.find((r: any) => r.id === "0/relay/relay.isim");
    if (rel) expect(rel.error).toBeNull();
    await p.shot("walk3_2_tree");
    // opened: the scene's page
    await p.page.click('[data-id="0/typo3.json"]');
    await p.page.waitForFunction("!document.getElementById('runError').hidden");
    expect(await p.text("#runErrorTitle")).toBe("This scene cannot be shown");
    expect(await p.text("#runErrorDetail")).toContain("muu");
    expect(await p.text("#runErrorHint")).toMatch(/Correct the scene file/);
    await p.shot("walk3_2_page");
    // a run's refusal is still a run's (a mistyped address)
    await p.page.goto(`${server.url}?run=${encodeURIComponent("0/relai/relay.isim")}`);
    await p.settled();
    expect(await p.text("#runErrorTitle")).toBe("This run cannot be shown");
    expect(p.errors.filter((e) => !/\b(404|422)\b/.test(e))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("walk 3, 3 and 5: events at one time share a mark that chooses each in turn; times as the clock writes them", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("shipfaults");
    await p.page.waitForFunction("window.__involve.state().events === 6");
    const marks = await p.ev<any[]>("[...document.querySelectorAll('#eventMarks > button')].map((m) => ({ title: m.title, events: m.dataset.events, left: m.style.left, label: m.getAttribute('aria-label') }))");
    console.log(`walk 3, 3: ${marks.map((m) => `[${m.events}] at ${m.left}`).join(", ")}`);
    expect(marks.map((m) => m.events)).toEqual(["0 1", "2", "3 4", "5"]);
    expect(new Set(marks.map((m) => m.left)).size, "one mark a place").toBe(4);
    const first = marks[0];
    expect(first.title).toMatch(/^2 events at this time/);
    expect(first.title).toContain("joint_past_stop");
    expect(first.title).toContain("route_through_body");
    expect(first.label).not.toContain("\n");
    // a click chooses each of the shared mark's events in turn
    const note = (): Promise<string> => p.text("#eventNote");
    const mark = p.page.locator('#eventMarks > button[data-events="0 1"]');
    for (const want of ["joint_past_stop", "route_through_body", "joint_past_stop"]) {
      await mark.click();
      await p.page.waitForFunction(`(document.getElementById('eventNote').textContent || '').includes(${JSON.stringify(want)})`);
      expect(await note()).toMatch(new RegExp(`^event: 0 ms  ${want}`));
    }
    await p.shot("walk3_3_shared_mark");
    // finding 5: the events' rows, the line and the track's value as the clock
    const rows = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item b')].map((e) => e.textContent)");
    expect(rows).toEqual(["0 ms", "0 ms", "10 ms", "50 ms", "50 ms", "140 ms"]);
    await p.page.locator('#eventMarks > button[data-events="2"]').click();
    await p.page.waitForFunction("(document.getElementById('eventNote').textContent || '').startsWith('event: 10 ms  cable_overload')");
    const clock = await p.text("#clock");
    expect(clock.replace(/[\u2007\u2008]/g, "")).toMatch(/^t = 10 ms \//);
    expect(await p.ev<string>("document.getElementById('track').getAttribute('aria-valuetext')")).toMatch(/, t = 10 ms$/);
    // the pinned frame's heading: pinned at 10 ms, read at the end
    await p.page.click("#pin");
    const n = (await p.state()).frames ?? 0;
    await p.page.focus("#track");
    await p.page.keyboard.press("End");
    await p.page.waitForFunction("(() => { const s = window.__involve.state(); return s.frame > 2 && s.frame === s.want; })()");
    const names = await p.ev<string[]>("[...document.querySelectorAll('#bodyList .component-name')].map((e) => e.firstChild.textContent.trim())");
    await p.ev(`window.__involve.select(${names.indexOf("B")})`);
    const shown: string = (await p.ev<any>("window.__involve.readout()")).shown;
    console.log(`walk 3, 5: ${shown} (${n} frames)`);
    expect(shown).toContain("pinned frame 2, t = 10 ms");
    expect(shown).not.toMatch(/\d\.\d*0 m?s\b/);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("walk 3, 6: Export's with-panels box centred on its words", async ({ browser }) => {
  for (const scale of ["100", "130"]) {
    const p = await Page.make(browser);
    try {
      await p.open("relay");
      if (scale !== "100") {
        await showView(p.page, "settings");
        await p.page.selectOption("#set-textSize", scale);
      }
      await showView(p.page, "controls");
      await p.page.click("#exportToggle");
      await p.page.waitForFunction("!document.getElementById('exportBox').hidden");
      await p.frames();
      const m = await p.ev<any>(`(() => {
        const box = document.getElementById('imagePanels').getBoundingClientRect();
        const label = document.getElementById('imagePanels').parentElement;
        const r = document.createRange();
        const text = [...label.childNodes].find((n) => n.nodeType === 3 && n.textContent.trim());
        r.selectNodeContents(text);
        const t = r.getBoundingClientRect();
        return { box: (box.top + box.bottom) / 2, text: (t.top + t.bottom) / 2, boxH: box.height, textH: t.height };
      })()`);
      console.log(`walk 3, 6 at ${scale} %: the box's middle ${m.box.toFixed(2)}, the words' ${m.text.toFixed(2)}`);
      expect(Math.abs(m.box - m.text), "the box centred on its words").toBeLessThanOrEqual(1);
      await p.shot(`walk3_6_export_${scale}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

test("walk 4, 3: the chosen event's row carries aria-current and the selected background", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("shipfaults");
    await p.page.waitForFunction("window.__involve.state().events === 6");
    await showView(p.page, "controls");
    const current = (): Promise<{ k: string | undefined; bg: string }[]> =>
      p.ev("[...document.querySelectorAll('#eventList .event-item')].filter((r) => r.getAttribute('aria-current') !== null).map((r) => ({ k: r.dataset.event, v: r.getAttribute('aria-current'), bg: getComputedStyle(r).backgroundColor }))");
    expect(await current(), "none before one is chosen").toEqual([]);
    const plainBg = await p.ev<string>("getComputedStyle(document.querySelector('#eventList .event-item')).backgroundColor");
    // a row chosen in the list
    await p.page.locator('#eventList .event-item[data-event="3"]').click();
    await p.page.waitForFunction("document.querySelector('#eventList .event-item[data-event=\"3\"]').getAttribute('aria-current') === 'true'");
    let cur = await current();
    console.log(`walk 4, 3: rows marked ${JSON.stringify(cur)}, an unmarked row's background ${plainBg}`);
    expect(cur.map((c) => c.k)).toEqual(["3"]);
    expect(cur[0]!.bg).not.toBe(plainBg);
    expect(await p.text("#eventNote")).toMatch(/^event: 50 ms/);
    // the row of a mark's event chosen on the track: the 0 ms mark's first, then its second
    const mark = p.page.locator('#eventMarks > button[data-events="0 1"]');
    for (const want of ["0", "1"]) {
      await mark.click();
      await p.page.waitForFunction(`(() => { const r = [...document.querySelectorAll('#eventList .event-item[aria-current]')]; return r.length === 1 && r[0].dataset.event === ${JSON.stringify(want)}; })()`);
    }
    cur = await current();
    expect(cur.map((c) => c.k)).toEqual(["1"]);
    await p.shot("walk4_3_current_row");
    // a step away: the event no longer says what is shown, and no row is marked
    await p.page.focus("#track");
    await p.page.keyboard.press("End");
    await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item[aria-current]').length === 0");
    expect(await p.ev<boolean>("document.getElementById('eventNote').hidden")).toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("walk 4, 5: the section slider spoken as its box writes it; Export's note counts the CSV's columns", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("relay");
    await showView(p.page, "controls");
    await p.page.selectOption("#clipMode", "contains");
    await p.frames();
    const slider = async (): Promise<{ text: string | null; value: string; box: string }> =>
      p.ev("(() => { const s = document.getElementById('clipOffset'); return { text: s.getAttribute('aria-valuetext'), value: s.value, box: document.getElementById('clipOffsetMm').value }; })()");
    for (const key of ["Home", "End", "ArrowLeft"]) {
      await p.page.focus("#clipOffset");
      await p.page.keyboard.press(key);
      await p.frames();
      const s = await slider();
      console.log(`walk 4, 5 (${key}): the slider's value ${s.value}, spoken "${s.text}", the box ${s.box}`);
      expect(s.text).toBe(`${s.box} mm`);
      expect(s.text).not.toMatch(/e[-+]?\d/);
    }
    // the offset at 0 again (the reference chosen afresh), the slider on its nearest step
    await p.page.locator("#clipOffsetMm").fill("0");
    await p.page.locator("#clipOffsetMm").press("Enter");
    await p.frames();
    const zero = await slider();
    console.log(`walk 4, 5 (0): the slider's value ${zero.value}, spoken "${zero.text}"`);
    expect(zero.text).toMatch(/^0\.0+ mm$/);
    // Export: the note's columns are the CSV's
    await p.page.click("#exportToggle");
    await p.page.waitForFunction("!document.getElementById('exportBox').hidden");
    await p.page.selectOption("#tableWhat", "readout");
    await p.frames();
    const note = await p.text("#tableNote");
    const [dl] = await Promise.all([p.page.waitForEvent("download"), p.page.click("#saveTable")]);
    const rows = parseCsv(fs.readFileSync((await dl.path())!, "utf8"));
    const header = rows[0]!;
    console.log(`walk 4, 5: the note "${note}", the CSV's header ${header.length} fields, ${rows.length - 1} rows`);
    expect(note).toBe(`${rows.length - 1} rows, ${header.length} columns`);
    expect(header[0]).toMatch(/^t \((s|ms)\)$/);
    expect(header[1]).toBe("frame");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
