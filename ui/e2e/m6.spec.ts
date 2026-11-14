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
// Screenshots go to out/e2e/m6/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";

const SHOTS = path.join(OUT, "m6");
const FIX = path.join(REPO, "ui", "e2e", "fixtures");

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-m6-"));
  // each run in a folder of its own name, as involve-examples' out/ is
  // (the walk served that folder and read "relay/relay")
  for (const n of ["relay", "counterweight"]) {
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
