// The closing walk-through, round 2 (GOAL.md, rung N.7): a stranger with
// the binary, involve-examples and the READMEs walked every example and
// every part of the viewer again and reported seven things to fix.  The
// five that are the viewer's behaviour are held here, on the fixtures
// (copied in with their provenance in fixtures/README.md), each run by
// the suite itself:
//
// 1. A tooltip over a panel showed the panel's words through it: over
//    the View panel, the fall's "1.46 N" read with "rid: one square is
//    28.0 mm across" ghosted inside.  The tip's pixels are the same with
//    the panel's words there and gone, in both themes.
// 2. At text size "Larger (130 %)" the file tree cut the run names to
//    "a..", "caps...", "re..." while the meta beside them stayed whole:
//    every name is whole at 130 % with monospaced figures.
// 3. The timeline's track took no focus: a keyboard could seek only frame
//    by frame.  It is a slider in the Tab order, after the plot's menu;
//    the page keys go a tenth of the run, Home and End the ends, its aria
//    value the frame.
// 4. The settings: Tab past the last control went on to the Bodies
//    panel's checkboxes hidden under it, and Escape did nothing unless
//    the focus was in the panel.  Tab stays in it, both ways; Escape
//    closes it from anywhere.
// 5. On a touch screen a body's tooltip stayed after the tap, over the
//    model beside the read-out, even after a tap on the timeline: a press
//    anywhere but the 3-D view lets it go.
// (6 and 7, the counterweight's and the winch's README words, are
// involve-examples' own.)  Of the may-stand items, one done here is held
// in test 2: an event's value no longer splits from its unit at a line's
// end.
//
// Screenshots go to out/e2e/walk2/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot } from "./support";

const SHOTS = path.join(OUT, "walk2");
const FIX = path.join(REPO, "ui", "e2e", "fixtures");
/** [fixture, name in the root, extra run flags]: the names the walk-through
 *  saw cut, and enough of them that the tree starts open */
const RUNS: [string, string, string[]][] = [
  ["carriage.iscene", "carriage", []],
  ["counterweight.iscene", "counterweight", []],
  ["tackle.iscene", "tackle", []],
  ["winch.iscene", "winch", []],
  ["relay.iscene", "relay", []],
  // the example's own build runs it so: its design check refuses it on purpose
  ["faults.iscene", "faults", ["--no-check"]],
];

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-walk2-"));
  // laid out as involve-examples' build lays them (out/<name>/<name>.isim),
  // the tree as deep as the walk-through saw it
  for (const [src, n, flags] of RUNS) {
    const dir = path.join(tmp, "out", n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(path.join(FIX, src), path.join(dir, `${n}.iscene`));
    try {
      execFileSync(BINARY, ["run", path.join(dir, `${n}.iscene`), ...flags], { stdio: "ignore" });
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
    await this.page.goto(`${server.url}?run=${encodeURIComponent(`0/out/${name}/${name}.isim`)}&frame=${frame}`);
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
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  focused(): Promise<string> {
    return this.ev<string>("(() => { const e = document.activeElement; return e ? (e.id || e.getAttribute('aria-label') || e.tagName) : ''; })()");
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

test("1: a tooltip over a panel is opaque: the panel's words never show through it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("tackle");
    // a place on a cord whose tip lands over the View panel: the
    // walk-through's was the rightmost fall, left of the panel
    const at = await p.ev<{ x: number; y: number } | null>(`(() => {
      const I = window.__involve;
      const c = document.getElementById("controls").getBoundingClientRect();
      for (let x = Math.floor(c.left) - 40; x > c.left - 260; x -= 2)
        for (let y = Math.ceil(c.top) + 20; y < c.bottom - 120; y += 3)
          if (I.hover(x, y)) return { x, y };
      return null;
    })()`);
    expect(at, "a cord left of the View panel").not.toBeNull();
    await p.page.mouse.move(at!.x, at!.y);
    await p.page.waitForFunction("!window.__involve.tooltip().hidden");
    await p.page.waitForTimeout(200);
    const tip = (await p.page.locator("#tooltip").boundingBox())!;
    const panel = (await p.page.locator("#controls").boundingBox())!;
    const overlap = Math.max(0, Math.min(tip.x + tip.width, panel.x + panel.width) - Math.max(tip.x, panel.x));
    console.log(`item 1: the tip at ${at!.x},${at!.y}, ${overlap.toFixed(0)} px of it over the View panel`);
    expect(overlap, "the tip lies over the View panel").toBeGreaterThan(40);
    for (const theme of ["dark", "light"] as const) {
      await p.ev(`window.__involve.showTheme("${theme}")`);
      await p.page.waitForTimeout(150);
      // the tip's insides with the panel's words there, and with them gone:
      // alike pixel for pixel (inset off the border and the shadow)
      const clip = { x: tip.x + 3, y: tip.y + 3, width: tip.width - 6, height: tip.height - 6 };
      const withWords = await p.page.screenshot({ clip });
      await p.ev("document.getElementById('controlsBody').style.visibility = 'hidden'");
      await p.page.waitForTimeout(100);
      const without = await p.page.screenshot({ clip });
      await p.ev("document.getElementById('controlsBody').style.visibility = ''");
      expect(withWords.equals(without), `${theme}: the tip's pixels change with the panel's words under it`).toBe(true);
      const bg = await p.ev<string>("getComputedStyle(document.getElementById('tooltip')).backgroundColor");
      expect(bg, `${theme}: the tip's ground is opaque`).toMatch(/^rgb\(/);
      await p.page.screenshot({ path: path.join(SHOTS, `item1_tip_over_panel-${theme}.png`), clip: { x: tip.x - 20, y: tip.y - 20, width: tip.width + 40, height: tip.height + 40 } });
    }
    await p.ev("window.__involve.showTheme(null)");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("2: at the largest text with monospaced figures every name in the file tree is whole", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("faults");
    await p.ev("window.__involve.setSetting('textSize', '130')");
    await p.ev("window.__involve.setSetting('numbers', 'mono')");
    // every folder opened, as the walk-through had them
    for (let k = 0; k < 20; k++) {
      const shut = p.page.locator('#tree .tree-row[aria-expanded="false"]').first();
      if ((await shut.count()) === 0) break;
      await shut.click();
    }
    await p.page.waitForTimeout(300);
    const rows = await p.ev<{ name: string; whole: boolean; meta: string }[]>(`[...document.querySelectorAll("#tree .tree-row")].map((r) => {
      const n = r.querySelector(".tree-name"), m = r.querySelector(".tree-meta");
      return { name: n.textContent, whole: n.scrollWidth <= n.clientWidth + 1, meta: m ? m.textContent : "" };
    })`);
    console.log(`item 2: ${rows.length} rows, files panel ${(await p.page.locator("#files").boundingBox())!.width.toFixed(0)} px wide`);
    expect(rows.filter((r) => r.meta).length, "every run and scene listed, its folder open").toBe(RUNS.length * 2);
    expect(rows.filter((r) => !r.whole).map((r) => r.name), "names cut at 130 %").toEqual([]);
    // the meta still says something beside each run
    const shown = await p.ev<number>(`[...document.querySelectorAll("#tree .tree-meta")].filter((m) => m.clientWidth > 20).length`);
    expect(shown).toBe(rows.filter((r) => r.meta).length);
    // and, of the may-stand items done: at this size each event value is
    // whole on its line ("clearance 0.500" and its "mm" fell on two)
    const values = await p.ev<{ text: string; lines: number }[]>(`[...document.querySelectorAll("#eventList .event-value")].map((v) => ({ text: v.textContent, lines: new Set([...v.getClientRects()].map((r) => Math.round(r.top))).size }))`);
    expect(values.length, "the faults run's event values").toBeGreaterThan(0);
    expect(values.filter((v) => v.lines !== 1).map((v) => v.text), "event values split over lines").toEqual([]);
    await p.shot("item2_tree_130_mono");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("3: the timeline's track is a slider the keyboard reaches and moves", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open("carriage");
    const n: number = s.frames;
    // by Tab presses from the top, as a keyboard user would: the stop
    // after the plot's menu
    await p.ev("document.activeElement && document.activeElement.blur()");
    const order: string[] = [];
    for (let k = 0; k < 120 && order[order.length - 1] !== "track"; k++) {
      await p.page.keyboard.press("Tab");
      order.push(await p.focused());
    }
    expect(order[order.length - 1], "the track reached by Tab").toBe("track");
    expect(order[order.length - 2], "the stop before the track").toBe("plotQuantity");
    const ring = await p.ev<any>("(() => { const s = getComputedStyle(document.activeElement); return [s.outlineStyle, s.outlineWidth]; })()");
    expect(ring).toEqual(["solid", "2px"]);
    expect(await p.ev("document.getElementById('track').getAttribute('role')")).toBe("slider");
    await p.shot("item3_track_focused");
    const frame = async (): Promise<number> => (await p.state()).frame;
    const page = Math.round((n - 1) / 10);
    const now = (await p.ev<string>("document.getElementById('track').getAttribute('aria-valuenow')"));
    expect(now).toBe("0");
    await p.page.keyboard.press("PageUp");
    await p.page.waitForFunction(`window.__involve.state().frame === ${page}`);
    await p.page.keyboard.press("PageUp");
    await p.page.waitForFunction(`window.__involve.state().frame === ${2 * page}`);
    await p.page.keyboard.press("PageDown");
    await p.page.waitForFunction(`window.__involve.state().frame === ${page}`);
    await p.page.keyboard.press("ArrowUp");
    await p.page.waitForFunction(`window.__involve.state().frame === ${page + 1}`);
    await p.page.keyboard.press("Shift+ArrowDown");
    await p.page.waitForFunction(`window.__involve.state().frame === ${page - 9}`);
    await p.page.keyboard.press("End");
    await p.page.waitForFunction(`window.__involve.state().frame === ${n - 1}`);
    const aria = await p.ev<any>("(() => { const t = document.getElementById('track'); return [t.getAttribute('aria-valuenow'), t.getAttribute('aria-valuemax'), t.getAttribute('aria-valuetext')]; })()");
    expect(aria[0]).toBe(String(n - 1));
    expect(aria[1]).toBe(String(n - 1));
    expect(aria[2]).toMatch(new RegExp(`^frame ${n - 1} of ${n - 1}, t = `));
    await p.page.keyboard.press("Home");
    await p.page.waitForFunction("window.__involve.state().frame === 0");
    expect(await frame()).toBe(0);
    console.log(`item 3: the track the ${order.length}th Tab stop, a page ${page} frames of ${n}`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("4: the settings keep Tab inside and Escape closes them from anywhere", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("relay");
    await p.page.focus("#settingsOpen");
    await p.page.keyboard.press("Enter");
    await expect(p.page.locator("#settings")).toBeVisible();
    // the walk-through's 45 presses, and more: the focus never leaves the panel
    const outside: string[] = [];
    for (let k = 0; k < 60; k++) {
      await p.page.keyboard.press("Tab");
      if (!(await p.ev<boolean>("document.getElementById('settings').contains(document.activeElement)"))) outside.push(await p.focused());
    }
    expect(outside, "Tab left the settings for").toEqual([]);
    for (let k = 0; k < 60; k++) {
      await p.page.keyboard.press("Shift+Tab");
      if (!(await p.ev<boolean>("document.getElementById('settings').contains(document.activeElement)"))) outside.push(await p.focused());
    }
    expect(outside, "Shift+Tab left the settings for").toEqual([]);
    // from the first control back to the last, from the last on to the first
    await p.page.focus("#set-theme");
    const first = await p.focused();
    await p.page.keyboard.press("Shift+Tab");
    const last = await p.focused();
    expect(last).not.toBe(first);
    await p.page.keyboard.press("Tab");
    expect(await p.focused()).toBe(first);
    await p.shot("item4_settings_tab");
    // Escape in the panel closes it and gives the focus back
    await p.page.keyboard.press("Escape");
    await expect(p.page.locator("#settings")).toBeHidden();
    expect(await p.focused()).toBe("settingsOpen");
    // opened by the mouse, the focus then elsewhere on the page: Escape
    // still closes it, and the focus stays where it was
    await p.page.click("#settingsOpen");
    await expect(p.page.locator("#settings")).toBeVisible();
    await p.page.focus("#play");
    await p.page.keyboard.press("Escape");
    await expect(p.page.locator("#settings")).toBeHidden();
    expect(await p.focused()).toBe("play");
    // and with nothing focused
    await p.page.click("#settingsOpen");
    await p.ev("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("Escape");
    await expect(p.page.locator("#settings")).toBeHidden();
    // closed, Escape is the page's as before (the frame and the panels kept)
    const before = await p.state();
    await p.page.keyboard.press("Escape");
    expect((await p.state()).frame).toBe(before.frame);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("5: on a touch screen a tap's tooltip goes at a press anywhere but the 3-D view", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 });
  try {
    await p.open("tackle");
    const bodies: string[] = await p.ev("window.__involve.viewer.bodies.map((b) => b.info ? b.info.name : '')");
    const block = bodies.indexOf("Block4");
    expect(block, "tackle's Block4").toBeGreaterThanOrEqual(0);
    const at = await p.ev<{ x: number; y: number } | null>(`(() => {
      const I = window.__involve;
      const o = I.viewer.bodies[${block}].object;
      o.updateWorldMatrix(true, false);
      const v = o.getWorldPosition(o.position.clone()).project(I.viewer.camera);
      const r = I.viewer.renderer.domElement.getBoundingClientRect();
      const c = { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height };
      for (let d = 0; d <= 150; d += 3)
        for (let a = 0; a < 32; a++) {
          const x = c.x + d * Math.cos((a * Math.PI) / 16), y = c.y + d * Math.sin((a * Math.PI) / 16);
          if (I.pickBody(x, y) === ${block} && !I.hover(x, y)) return { x, y };
        }
      return null;
    })()`);
    expect(at, "a pixel on Block4 with no cord over it").not.toBeNull();
    // the tap: chosen, its tip shown (as N.6 ruled), clear of the read-out
    await p.page.touchscreen.tap(at!.x, at!.y);
    await p.page.waitForTimeout(300);
    expect((await p.ev<any>("window.__involve.marks()")).selected).toBe(block);
    expect((await p.ev<any>("window.__involve.tooltip()")).hidden).toBe(false);
    await p.shot("item5_tap_body");
    // a tap on the timeline: the frame moves, the tip goes, the read-out stays
    const track = (await p.page.locator("#track").boundingBox())!;
    await p.page.touchscreen.tap(track.x + track.width * 0.5, track.y + track.height / 2);
    await p.page.waitForFunction("window.__involve.state().frame > 0");
    await p.page.waitForTimeout(300);
    expect((await p.ev<any>("window.__involve.tooltip()")).hidden, "the tip after a tap on the timeline").toBe(true);
    expect(await p.page.locator("#readout").isVisible()).toBe(true);
    await p.shot("item5_tap_timeline");
    // and after a tap on a panel's button
    await p.page.touchscreen.tap(at!.x, at!.y);
    await p.page.waitForTimeout(300);
    const shown = (await p.ev<any>("window.__involve.tooltip()")).hidden === false;
    await p.page.locator("#fwd").tap();
    await p.page.waitForTimeout(200);
    expect((await p.ev<any>("window.__involve.tooltip()")).hidden, `the tip after a tap on a button (shown before: ${shown})`).toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
