// The closing walk-through, round 5 (1.1.0): a stranger with
// the binary, involve-examples and the READMEs walked every example and
// every part of the viewer a fifth time and reported three things to fix,
// each held here:
//
// 1. The shipped faults run's unwrap read "inside False" (a
//    capitalised boolean, as events.csv writes it) in its row, its title and the line
//    under the track, and its fold "in 0 deg, out 90.000 deg" (the shipped
//    faults run, run by the suite into its root as the README's first run
//    does).
// 2. At 360 px the Bodies panel cut every body name ("Carriag...") while
//    the opacity slider and "100%" kept their width (the winch fixture).
// 3. On black, hovering a large body (the relay's frame) lightened it to
//    its own edges' colour: its sheaves and slots, drawn by its edges,
//    vanished (the relay fixture at mid-run).
//
// And the may-stand items done here (test 4 on): times in as many decimals
// as the frames need, a speed at rest read as 0, the track's right end its
// last frame, the Settings panel's "more below", the View panel under the
// title at 360 px, the events' line held so choosing an event does not
// grow the bar.  Screenshots go to out/e2e/walk5/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView, shippedScene } from "./support";

const SHOTS = path.join(OUT, "walk5");
/** In a `[name, from]` list, `from` is a fixtures folder, or null for a
 *  shipped scene packed from its source (support.ts `shippedScene`). */
const SHIPPED = null;
const FIX = path.join(REPO, "ui", "e2e", "fixtures");

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-walk5-"));
  // the shipped faults, as `involve run faults.iscene` writes it,
  // and the winch, relay and counterweight fixtures
  for (const [n, from] of [["faults", SHIPPED], ["winch", FIX], ["relay", FIX], ["counterweight", FIX]] as const) {
    const dir = path.join(tmp, n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(from === SHIPPED ? shippedScene(n) : path.join(from, `${n}.iscene`), path.join(dir, `${n}.iscene`));
    try {
      execFileSync(BINARY, ["run", path.join(dir, `${n}.iscene`)], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.existsSync(path.join(dir, `${n}.isim`)), `${n}.isim written`).toBe(true);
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
  /** The events list filled (it comes after the first frame). */
  async events(n: number): Promise<void> {
    await this.page.waitForFunction(`document.querySelectorAll('#eventList .event-item').length === ${n}`, undefined, { timeout: 60_000 });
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
  rect(sel: string): Promise<{ x: number; y: number; width: number; height: number; top: number; bottom: number; left: number; right: number }> {
    return this.page.evaluate((s) => document.querySelector(s)!.getBoundingClientRect().toJSON(), sel);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  /** Pixels in `box` (page px) that differ from the box's commonest
   *  colour (a body's face) and from the background `bg` by more than
   *  `tol` (summed over R, G and B, 0..255): with the body alone shown,
   *  what is drawn on its face - its edges - with the tooltip out of the
   *  picture. */
  async distinct(box: { x: number; y: number; width: number; height: number }, bg: number[], tol = 24): Promise<{ count: number; mode: number[] }> {
    await this.page.evaluate(() => ((document.getElementById("tooltip") as HTMLElement).style.visibility = "hidden"));
    const png = (await this.page.screenshot({ clip: box })).toString("base64");
    await this.page.evaluate(() => ((document.getElementById("tooltip") as HTMLElement).style.visibility = ""));
    return this.page.evaluate(
      async ([b64, t, back]) => {
        const img = new Image();
        img.src = `data:image/png;base64,${b64}`;
        await img.decode();
        const c = document.createElement("canvas");
        c.width = img.width;
        c.height = img.height;
        const g = c.getContext("2d")!;
        g.drawImage(img, 0, 0);
        const d = g.getImageData(0, 0, c.width, c.height).data;
        const freq = new Map<number, number>();
        for (let k = 0; k < d.length; k += 4) {
          const key = (d[k]! << 16) | (d[k + 1]! << 8) | d[k + 2]!;
          freq.set(key, (freq.get(key) ?? 0) + 1);
        }
        let mode = 0;
        let best = -1;
        for (const [key, n] of freq) if (n > best) [mode, best] = [key, n];
        const m = [(mode >> 16) & 255, (mode >> 8) & 255, mode & 255];
        let count = 0;
        const off = (k: number, c: number[]): number => Math.abs(d[k]! - c[0]!) + Math.abs(d[k + 1]! - c[1]!) + Math.abs(d[k + 2]! - c[2]!);
        for (let k = 0; k < d.length; k += 4) if (off(k, m) > (t as number) && off(k, back as number[]) > (t as number)) count++;
        return { count, mode: m };
      },
      [png, tol, bg] as const,
    );
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

test("1: the faults run's events in words: no True/False boolean, angles in one manner", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("faults");
    await p.events(6);
    const rows = await p.ev<{ text: string; title: string }[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => ({ text: e.textContent, title: e.title }))");
    const marks = await p.ev<string[]>("[...document.querySelectorAll('#eventMarks > button')].map((e) => e.title)");
    console.log(`test 1, the rows: ${rows.map((r) => r.text).join(" | ")}`);
    expect(rows.length, "the README's six events").toBe(6);
    const unwrap = rows.find((r) => r.text.includes("route_unwrap"));
    const fold = rows.find((r) => r.text.includes("route_fold"));
    expect(unwrap, "the unwrap's row").toBeTruthy();
    expect(fold, "the fold's row").toBeTruthy();
    for (const s of [...rows.map((r) => r.text), ...rows.map((r) => r.title), ...marks]) {
      expect(s, "no True/False boolean").not.toMatch(/\b(True|False|true|false)\b/);
      expect(s, "no angle given three zero decimals").not.toMatch(/\.000 deg/);
    }
    expect(unwrap!.text).toContain("wrap -0.194 deg, no neighbouring point inside the circle");
    expect(unwrap!.title).toContain("no neighbouring point inside the circle");
    expect(fold!.text).toContain("in 0 deg, out 90 deg");
    // chosen: the line under the track says it in the same words
    await showView(p.page, "controls");
    await p.page.locator("#eventList .event-item", { hasText: "route_unwrap" }).click();
    await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
    const note = await p.ev<string>("document.getElementById('eventNote').textContent");
    console.log(`test 1, the line: ${note}`);
    expect(note).toContain("no neighbouring point inside the circle");
    expect(note).not.toMatch(/\b(True|False)\b/);
    await p.shot("item1_faults_unwrap");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("2: at 360 px every body's name whole in the Bodies panel, its slider under it", async ({ browser }) => {
  for (const scheme of ["dark", "light"] as const) {
    const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true, colorScheme: scheme });
    try {
      await p.open("winch");
      await p.page.tap("#componentsToggle");
      await p.frames();
      const names = (): Promise<{ text: string; scroll: number; client: number }[]> =>
        p.ev("[...document.querySelectorAll('#bodyList .component-name')].map((e) => ({ text: e.textContent, scroll: e.scrollWidth, client: e.clientWidth }))");
      const now = await names();
      console.log(`test 2 (${scheme}): ${now.map((n) => `${n.text} ${n.scroll}/${n.client}`).join(", ")}`);
      expect(now.length).toBe(3);
      for (const n of now) expect(n.scroll, `"${n.text}" whole`).toBeLessThanOrEqual(n.client);
      // each slider usable, under its name, inside the panel
      const panel = await p.rect("#components");
      const rows = await p.ev<any[]>(`[...document.querySelectorAll('#bodyList .component-item')].map((r) => ({
        name: r.querySelector('.component-name').getBoundingClientRect().toJSON(),
        slider: r.querySelector('.component-opacity').getBoundingClientRect().toJSON(),
        value: r.querySelector('.component-opacity-value').getBoundingClientRect().toJSON() }))`);
      for (const r of rows) {
        expect(r.slider.width).toBeGreaterThanOrEqual(60);
        expect(r.slider.top).toBeGreaterThanOrEqual(r.name.bottom - 1);
        expect(r.value.right).toBeLessThanOrEqual(panel.right);
      }
      await p.shot(`item2_bodies_360_${scheme}`);
      // the precondition: on one line, as before, the names were cut
      await p.ev("document.querySelectorAll('#bodyList .component-item').forEach((r) => (r.style.display = 'flex'))");
      const old = await names();
      expect(old.filter((n) => n.scroll > n.client).length, "on one line the names are cut").toBeGreaterThan(0);
      await p.ev("document.querySelectorAll('#bodyList .component-item').forEach((r) => (r.style.display = ''))");
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

test("3: a large body hovered keeps what its edges draw, in both themes", async ({ browser }) => {
  for (const scheme of ["dark", "light"] as const) {
    const p = await Page.make(browser, { colorScheme: scheme });
    try {
      await p.open("relay", 130);
      // the Frame's (body 0's) place on the screen, from the pick
      const hits = await p.ev<{ x: number; y: number }[]>(`(() => {
        const out = [];
        for (let y = 100; y < 700; y += 10) for (let x = 400; x < 1100; x += 10) if (window.__involve.pickBody(x, y) === 0) out.push({ x, y });
        return out;
      })()`);
      expect(hits.length, "the frame is on the screen").toBeGreaterThan(100);
      const xs = hits.map((h) => h.x);
      const ys = hits.map((h) => h.y);
      const box = { x: Math.min(...xs) + 10, y: Math.min(...ys) + 10, width: Math.max(...xs) - Math.min(...xs) - 20, height: Math.max(...ys) - Math.min(...ys) - 20 };
      const bg = scheme === "dark" ? [0, 0, 0] : [0xf4, 0xf5, 0xf7];
      // the frame alone, so what is counted on it is its edges (and its
      // faces' shading), not the parts and cords in front of it
      const counts = { bodies: 0, cables: 0 };
      const run = await p.ev<any>("fetch('api/run?run=' + encodeURIComponent(window.__involve.state().run)).then((r) => r.json())");
      counts.bodies = run.bodies.length;
      counts.cables = run.cables.length;
      const alone = async (on: boolean): Promise<void> => {
        for (let i = 1; i < counts.bodies; i++) await p.ev(`window.__involve.setBodyVisible(${i}, ${on})`);
        for (let j = 0; j < counts.cables; j++) await p.ev(`window.__involve.setCableVisible(${j}, ${on})`);
        await p.frames();
      };
      // the pixels the frame's edges add: drawn with them less drawn
      // without (the edges box clicked from script: the pointer stays)
      const edgesSeen = async (): Promise<{ seen: number; mode: number[] }> => {
        const on = await p.distinct(box, bg);
        await p.ev("document.getElementById('edges').click()");
        await p.frames();
        const off = await p.distinct(box, bg);
        await p.ev("document.getElementById('edges').click()");
        await p.frames();
        return { seen: on.count - off.count, mode: on.mode };
      };
      await alone(false);
      const before = await edgesSeen();
      // the pointer on the plate (a hit nearest the box's middle that the
      // pick gives to the frame and no cord takes)
      const cx = box.x + box.width / 2;
      const cy = box.y + box.height / 2;
      hits.sort((a, b) => Math.hypot(a.x - cx, a.y - cy) - Math.hypot(b.x - cx, b.y - cy));
      let on = false;
      for (const h of hits.slice(0, 40)) {
        await p.page.mouse.move(h.x, h.y);
        await p.frames();
        if ((await p.ev<any>("window.__involve.marks()")).hovered === 0) {
          on = true;
          break;
        }
      }
      expect(on, "the frame hovered").toBe(true);
      const after = await edgesSeen();
      expect((await p.ev<any>("window.__involve.marks()")).hovered, "still hovered").toBe(0);
      console.log(`test 3 (${scheme}): plate ${before.mode} -> ${after.mode}; its edges ${before.seen} -> ${after.seen} pixels seen on it`);
      expect(before.seen, "the frame's edges draw on it").toBeGreaterThan(100);
      expect(after.mode.join(), "the mark lightens the plate").not.toBe(before.mode.join());
      expect(after.seen, "its edges still seen on it, hovered").toBeGreaterThanOrEqual(0.8 * before.seen);
      await alone(true);
      await p.shot(`item3_relay_hover_${scheme}`);
      await alone(false);
      // the precondition: the edges in their unmarked colour, as before
      if (scheme === "dark") {
        await p.ev("(() => { const b = window.__involve.viewer.bodies[0]; b.edges.material.color.set('#666666'); window.__involve.viewer.needsRender = true; })()");
        await p.frames();
        const old = await edgesSeen();
        console.log(`test 3, the edges as before: ${old.seen} pixels`);
        expect(old.seen, "with #666 edges the hovered plate swallows them").toBeLessThan(0.3 * before.seen);
      }
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

test("4: times in the frames' decimals; a speed at rest reads 0", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("faults");
    await p.events(6);
    // the shipped faults: frames 5 ms apart
    expect(await p.ev<string>("document.getElementById('clock').textContent")).toMatch(/^t = 0 ms \/ 200 ms/);
    const rows = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item b')].map((e) => e.textContent)");
    expect(rows).toEqual(["0 ms", "0 ms", "10 ms", "50 ms", "50 ms", "140 ms"]);
    // the winch at frame 155: frames 0.01 s apart, its carriage at rest
    await p.open("winch", 155);
    expect(await p.ev<string>("document.getElementById('clock').textContent")).toMatch(/^t = 1\.55 s \/ 3\.09 s/);
    const names = await p.ev<string[]>("[...document.querySelectorAll('#bodyList .component-name')].map((e) => e.firstChild.textContent.trim())");
    await p.ev(`window.__involve.select(${names.indexOf("Carriage")})`);
    const r = await p.ev<any>("window.__involve.readout()");
    console.log(`may-stand, the carriage at rest: ${r.value.lines.join(" | ")} (the frames' ${r.value.speed} mm/s)`);
    expect(r.value.lines).toContain("speed: 0 mm/s");
    // the precondition: the frames' difference is not 0, it is rounding
    expect(Math.abs(r.value.speed)).toBeGreaterThan(0);
    expect(Math.abs(r.value.speed)).toBeLessThan(0.002);
    // a motion reads: the relay's lift mid-run
    await p.open("relay", 130);
    await p.ev("window.__involve.select(1)");
    expect((await p.ev<any>("window.__involve.readout()")).value.lines.find((l: string) => l.startsWith("speed"))).toMatch(/^speed: 1\d\d\.\d+ mm\/s$/);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("5: the track's ends; choosing an event does not grow the bar", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open("counterweight");
    const tr = await p.rect("#track");
    // frames 2.5 px apart: 2 px from the right end is the last frame
    expect(tr.width / (s.frames - 1)).toBeLessThan(3);
    await p.page.mouse.click(tr.right - 2, tr.top + tr.height / 2);
    await p.frames();
    expect((await p.state()).want).toBe(s.frames - 1);
    await p.page.mouse.click(tr.left + 2, tr.top + tr.height / 2);
    await p.frames();
    expect((await p.state()).want).toBe(0);
    // the faults run: its events' line there before one is chosen
    await p.open("faults");
    await p.events(6);
    const hint = await p.ev<any>("({ hidden: document.getElementById('eventLine').hidden, text: document.getElementById('eventHint').textContent })");
    expect(hint.hidden).toBe(false);
    expect(hint.text).toBe("6 events: choose one in the Events list or on the track to go to its frame");
    const bar = await p.rect("#timeline");
    const view = await p.rect("#controls");
    await p.shot("item5_events_line_hint");
    for (const k of [1, 5]) {
      await p.page.locator(`#eventMarks > button[data-events~="${k}"]`).click();
      await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
      await p.frames();
      const now = await p.rect("#timeline");
      expect(now.height, "the bar keeps its height").toBe(bar.height);
      expect(now.top).toBe(bar.top);
      expect((await p.rect("#controls")).bottom, "the panel above stays").toBe(view.bottom);
      expect(await p.ev<boolean>("document.getElementById('eventHint').hidden")).toBe(true);
    }
    await p.shot("item5_events_line_chosen");
    // a run with no events has no line
    await p.open("relay");
    expect(await p.ev<boolean>("document.getElementById('eventLine').hidden")).toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("6: the Settings panel says it scrolls; at 360 px the View panel is under the title", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("counterweight");
    await p.page.selectOption("#plotQuantity", "tension:0");
    await p.page.click("#settingsOpen");
    await p.frames();
    const m = await p.ev<any>("(() => { const s = document.getElementById('settings'); return { top: s.scrollTop, client: s.clientHeight, height: s.scrollHeight }; })()");
    console.log(`may-stand, the Settings panel: ${m.client} of ${m.height} px`);
    expect(m.height, "the panel scrolls (the walk-through's case)").toBeGreaterThan(m.client + 2);
    const cue = (): Promise<boolean> => p.ev<boolean>("!document.querySelector('#settings .scroll-more').hidden");
    expect(await cue(), "'more below' shown").toBe(true);
    const r = await p.rect("#settings .scroll-more");
    const s = await p.rect("#settings");
    expect(r.bottom).toBeLessThanOrEqual(s.bottom);
    expect(r.bottom).toBeGreaterThan(s.bottom - 20);
    await p.shot("item6_settings_more");
    await p.ev("document.getElementById('settings').scrollTop = 1e6");
    await p.frames();
    expect(await cue(), "at its end, gone").toBe(false);
    await p.shot("item6_settings_end");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
  const q = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  try {
    await q.open("winch");
    await q.page.tap("#controlsToggle");
    await q.frames();
    const brand = await q.rect("#brand");
    const view = await q.rect("#controls");
    console.log(`may-stand, at 360 px: the title ${JSON.stringify(brand)}, the View panel ${JSON.stringify(view)}`);
    const overlap = Math.max(0, Math.min(brand.right, view.right) - Math.max(brand.left, view.left)) * Math.max(0, Math.min(brand.bottom, view.bottom) - Math.max(brand.top, view.top));
    expect(overlap, "the open View panel clear of the title").toBe(0);
    expect(await q.ev<string>("document.querySelector('#brand').innerText")).toContain("Involve");
    await q.shot("item6_view_360");
    // and its "more below", the panel full at 360 px
    expect(await q.ev<boolean>("!document.querySelector('#controls .scroll-more').hidden")).toBe(true);
    await q.page.tap("#controlsToggle");
    await q.page.tap("#settingsOpen");
    await q.frames();
    expect(await q.ev<boolean>("!document.querySelector('#settings .scroll-more').hidden")).toBe(true);
    await q.shot("item6_settings_360");
    expect(q.errors).toEqual([]);
  } finally {
    await q.close();
  }
});
