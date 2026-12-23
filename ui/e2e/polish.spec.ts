// Polish (1.1.0): what can be measured of it, measured.
//
// - The title's version is the server's, equal to `involve version`'s.
// - Both themes: the tension legend (its stored swatch included) and a
//   loaded and a slack cable told apart in each, by the colour difference
//   (CIEDE2000) of the pixels drawn, not by eye.  (A drawn stored colour
//   until 1.5.0; since then a turn on a drum takes its
//   cable's colour, and only a cable wholly wound, in no run here, is
//   drawn stored.)
// - Each setting changes what it says, survives a reload and resets; the
//   app works with the browser's storage refused.
// - An automated accessibility pass (axe-core) with no serious or critical
//   finding, both themes, wide and narrow, with the settings open (and,
//   since 1.8.0, with a body's selection popup open).
// - The keyboard reaches every control (as 1.1.0 made it reach them, the
//   new controls with it).
// - Motion: no transition delays an action, and under reduced motion
//   nothing animates; the camera's ease lands exactly on the view.
//
// The rest of the suite runs in the dark theme with motion reduced
// (playwright.config.ts); every screenshot it takes is taken in both
// themes (support.ts, shoot).  This file sets what it tests itself.
// Screenshots in out/e2e/polish/, looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";
import { deltaE, type Lab } from "../src/theme";
import { DEFAULT_SETTINGS } from "../src/settings";
import { EASE_MS } from "../src/motion";

const SHOTS = path.join(OUT, "polish");
const RELAY = "0/relay.isim";
const CW = "0/counterweight.isim";
const FAULTS = "0/faults.isim";
/** A frame of the counterweight's run with its rope slack (every span: the
 *  car resting on its buffer between bounces; found by the test below,
 *  checked there, not assumed). */
const CW_SLACK_FRAME = 70;
/** The least colour difference (CIEDE2000) between the pixels of a loaded
 *  and a slack cable and the background, in either theme.  Ten is
 *  four just-noticeable differences (about 2.3 each): no one reads one for
 *  another.  The drawn colours are the palette's lit and shaded, so they
 *  sit closer than theme.test.ts's 20 between the palette's own. */
const MIN_DRAWN_DELTA_E = 10;
/** The same for the legend's swatches (flat colours, as the palette's). */
const MIN_LEGEND_DELTA_E = 20;
/** WCAG's impact levels axe-core reports; these two fail the pass. */
const BLOCKING = ["serious", "critical"];

const require_ = createRequire(import.meta.url);
const AXE = require_.resolve("axe-core/axe.min.js");

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-polish-"));
  for (const n of ["relay", "counterweight"]) {
    fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", `${n}.iscene`), path.join(tmp, `${n}.iscene`));
    execFileSync(BINARY, ["run", path.join(tmp, `${n}.iscene`)], { stdio: "ignore" });
  }
  // a run with events, so the axe pass sees the track's event marks (since
  // 1.2.0: the relay has none, and the marks nested in the
  // track's slider were a serious finding the pass never met)
  fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", "faults.iscene"), path.join(tmp, "faults.iscene"));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "faults.iscene")], { stdio: "ignore" });
  } catch {
    // its monitors fire: the run is written and exits non-zero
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
  static async make(browser: Browser, opts: BrowserContextOptions = {}, init?: string): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 900 }, ...opts });
    if (init) await p.ctx.addInitScript(init);
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(id: string, frame = 0): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.ready();
  }
  async ready(): Promise<void> {
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.frames();
  }
  /** Two animation frames: what was changed is drawn. */
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  async set(id: string, value: string): Promise<void> {
    await this.page.evaluate(([i, v]) => (window as any).__involve.setSetting(i, v), [id, value]);
    await this.frames();
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  /** The page's pixels (a screenshot decoded in the page), RGB 0..1 at
   *  each point, averaged over a 3 x 3 patch. */
  async pixels(points: { x: number; y: number }[]): Promise<[number, number, number][]> {
    const png = (await this.page.screenshot()).toString("base64");
    return this.page.evaluate(
      async ([b64, pts]) => {
        const img = new Image();
        img.src = `data:image/png;base64,${b64}`;
        await img.decode();
        const c = document.createElement("canvas");
        c.width = img.width;
        c.height = img.height;
        const g = c.getContext("2d")!;
        g.drawImage(img, 0, 0);
        const d = g.getImageData(0, 0, c.width, c.height).data;
        const s = img.width / window.innerWidth;
        return (pts as { x: number; y: number }[]).map(({ x, y }) => {
          const acc = [0, 0, 0];
          for (let dy = -1; dy <= 1; dy++)
            for (let dx = -1; dx <= 1; dx++) {
              const k = 4 * (Math.round(y * s + dy) * c.width + Math.round(x * s + dx));
              for (let q = 0; q < 3; q++) acc[q] += d[k + q]! / 255;
            }
          return acc.map((v) => v / 9) as [number, number, number];
        });
      },
      [png, points] as const,
    );
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

test("the suite's own pages are dark with motion reduced (playwright.config.ts)", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY);
    const s = await p.ev<any>("window.__involve.settings()");
    expect(s.settings.theme).toBe("system");
    expect(s.theme).toBe("dark");
    expect(s.reduced).toBe(true);
  } finally {
    await p.close();
  }
});

test("the title: Involve and the server's version, equal to involve version's, the commit on hover", async ({ browser }) => {
  const out = execFileSync(BINARY, ["version"], { encoding: "utf8" });
  const version = /^involve (\S+)$/m.exec(out)?.[1];
  const commit = /^commit (\S+)$/m.exec(out)?.[1];
  expect(version).toMatch(/^\d+\.\d+\.\d+/);
  const p = await Page.make(browser);
  try {
    await p.open(RELAY);
    await p.page.waitForFunction("document.querySelector('#brandVersion').textContent !== ''");
    expect(await p.page.locator(".brand-name").textContent()).toBe("Involve");
    expect(await p.page.locator("#brandVersion").textContent()).toBe(version);
    const title = (await p.page.locator("#brandVersion").getAttribute("title")) ?? "";
    expect(title).toBe(`Involve ${version}, commit ${commit}`);
    // the top left: nothing above it or left of it but the window's margin
    const r = (await p.page.locator("#brand").boundingBox())!;
    expect(r.x).toBeLessThan(20);
    expect(r.y).toBeLessThan(20);
    // clicking the name does nothing: no run opened, no address changed
    const before = p.page.url();
    await p.page.locator(".brand-name").click();
    await p.frames();
    expect(p.page.url()).toBe(before);
    expect((await p.ev<any>("window.__involve.state()")).run).toBe(RELAY);
    expect(await p.page.title()).toBe("relay - Involve");
    await p.shot("title");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

/** The midpoint of a drawn segment of a cable that `pick` chooses, on the
 *  page, after the camera is brought close to it with the bodies and the
 *  grid hidden (nothing in front of it, nothing behind it but the
 *  background). */
async function cableColour(p: Page, pick: string, label: string): Promise<{ colour: [number, number, number]; bg: [number, number, number]; tension: number | null }> {
  const at = await p.ev<any>(`(() => {
    const I = window.__involve;
    const ropes = I.ropes();
    const pick = ${pick};
    let best = null;
    ropes.forEach((r, j) => {
      if (!r) return;
      for (let s = 0; s < r.kind.length; s++) {
        if (!pick(r, s)) continue;
        const a = r.points.slice(3 * s, 3 * s + 3), b = r.points.slice(3 * s + 3, 3 * s + 6);
        const len = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        if (!best || len > best.len) best = { j, s, len, mid: [0, 1, 2].map((k) => (a[k] + b[k]) / 2), t: r.tA[s] };
      }
    });
    return best;
  })()`);
  expect(at, `a segment for ${label}`).not.toBeNull();
  await p.ev(`window.__involve.focus(${at.mid.join(",")}, 0.05)`);
  await p.frames();
  const c = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${at.mid.join(",")})`);
  const [colour] = await p.pixels([c]);
  // the background: the same pixel with that cable hidden (what is behind it)
  await p.ev(`window.__involve.setCableVisible(${at.j}, false)`);
  await p.frames();
  const [bg] = await p.pixels([c]);
  await p.ev(`window.__involve.setCableVisible(${at.j}, true)`);
  await p.frames();
  return { colour: colour!, bg: bg!, tension: Number.isFinite(at.t) ? at.t : null };
}

test("both themes: a loaded and a slack cable, the background and the legend told apart, measured", async ({ browser }) => {
  const report: string[] = [];
  for (const theme of ["dark", "light"] as const) {
    const p = await Page.make(browser);
    try {
      await p.open(RELAY);
      await p.set("theme", theme);
      await p.set("grid", "off");
      await p.set("cordWidth", "8");
      expect(await p.ev("document.documentElement.dataset.theme")).toBe(theme);
      // the legend's flat colours, from the picture: the ramp's two ends,
      // the slack and the stored swatches (the View shown: since 1.2.0 the
      // column shows one view at a time)
      await showView(p.page, "controls");
      await p.frames();
      const lg = await p.ev<any>(`(() => {
        const r = (sel) => { const b = document.querySelector(sel).getBoundingClientRect(); return { x: b.left, y: b.top, w: b.width, h: b.height }; };
        return { bar: r("#legend .bar"), slack: r("#legend .slack i"), stored: r("#legend .stored i") };
      })()`);
      const [lo, hi, slackSw, storedSw, panel] = await p.pixels([
        { x: lg.bar.x + 3, y: lg.bar.y + lg.bar.h / 2 },
        { x: lg.bar.x + lg.bar.w - 3, y: lg.bar.y + lg.bar.h / 2 },
        { x: lg.slack.x + lg.slack.w / 2, y: lg.slack.y + lg.slack.h / 2 },
        { x: lg.stored.x + lg.stored.w / 2, y: lg.stored.y + lg.stored.h / 2 },
        { x: lg.bar.x + 3, y: lg.bar.y - 4 },
      ]);
      const legend = { "light load": lo!, peak: hi!, slack: slackSw!, stored: storedSw!, panel: panel! };
      for (const [a, ca] of Object.entries(legend))
        for (const [b, cb] of Object.entries(legend)) {
          if (a >= b || (a === "light load" && b === "peak")) continue;
          const d = deltaE(ca, cb);
          report.push(`${theme} legend ${a} / ${b}: dE ${d.toFixed(1)}`);
          expect(d, `${theme}: legend ${a} against ${b}`).toBeGreaterThanOrEqual(MIN_LEGEND_DELTA_E);
        }
      await p.shot(`legend_${theme}`);
      // the cables, the bodies hidden
      const n = (await p.ev<any>("window.__involve.state()")).frames;
      expect(n).toBeGreaterThan(0);
      await p.ev("(() => { const I = window.__involve; I.viewer.bodies.forEach((_, i) => I.setBodyVisible(i, false)); })()");
      const loaded = await cableColour(p, "(r, s) => r.kind[s] === 0 && !window.__involve.viewer.tensionScale.isSlack(r.tA[s])", "a loaded span");
      await p.shot(`loaded_${theme}`);
      // a turn wound on a drum is drawn in its cable's colour since 1.5.0
      // (rope.spec.ts, "one colour and one diameter a cable"):
      // the stored colour is a cable wholly wound, which no run here has,
      // so it is held apart by the legend's swatch above, not by a drawn
      // pixel; the turn is still shot, to be looked at
      await cableColour(p, "(r, s) => r.kind[s] === 2", "a turn on the drum");
      await p.shot(`stored_${theme}`);
      // slack: the counterweight's rope at rest on the buffer
      await p.open(CW, CW_SLACK_FRAME);
      await p.ev("(() => { const I = window.__involve; I.viewer.bodies.forEach((_, i) => I.setBodyVisible(i, false)); })()");
      const slack = await cableColour(p, "(r, s) => r.kind[s] === 0 && window.__involve.viewer.tensionScale.isSlack(r.tA[s])", "a slack span");
      await p.shot(`slack_${theme}`);
      const drawn = { loaded: loaded.colour, slack: slack.colour, background: loaded.bg };
      for (const [a, ca] of Object.entries(drawn))
        for (const [b, cb] of Object.entries(drawn)) {
          if (a >= b) continue;
          const d = deltaE(ca, cb);
          report.push(`${theme} drawn ${a} / ${b}: dE ${d.toFixed(1)}`);
          expect(d, `${theme}: drawn ${a} against ${b}`).toBeGreaterThanOrEqual(MIN_DRAWN_DELTA_E);
        }
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
  fs.writeFileSync(path.join(SHOTS, "colour_differences.txt"), report.join("\n") + "\n");
  console.log(report.join("\n"));
});

/** What each setting is seen to change: a value read off the page that
 *  differs between the default and `value`. */
const SETTING_CHECKS: { id: string; value: string; read: string }[] = [
  { id: "theme", value: "light", read: "document.documentElement.dataset.theme" },
  { id: "font", value: "serif", read: "getComputedStyle(document.body).fontFamily" },
  { id: "textSize", value: "130", read: "getComputedStyle(document.querySelector('#clock')).fontSize" },
  { id: "numbers", value: "mono", read: "getComputedStyle(document.querySelector('#clock')).fontFamily" },
  { id: "motion", value: "full", read: "String(document.documentElement.classList.contains('reduce-motion'))" },
  { id: "lengthUnit", value: "in", read: "document.querySelector('#gridNote').textContent" },
  { id: "lengthDigits", value: "2", read: "document.querySelector('#gridNote').textContent" },
  { id: "forceUnit", value: "lbf", read: "document.querySelector('#cableList').textContent" },
  { id: "forceDigits", value: "2", read: "document.querySelector('#cableList').textContent" },
  { id: "timeUnit", value: "ms", read: "document.querySelector('#clock').textContent" },
  // one more, not one fewer: since round 5 of the closing walk-through a
  // time has the decimals its frame step needs, and this run's 5 ms
  // frames in ms (timeUnit, set above) need none, so one fewer is the same
  { id: "timeDigits", value: "1", read: "document.querySelector('#clock').textContent" },
  { id: "speed", value: "5", read: "document.querySelector('#speed').value" },
  { id: "cordWidth", value: "3", read: "document.querySelector('#thicknessVal').textContent + ' ' + window.__involve.viewer.thickness" },
  // the level asked for: the menu shows it as the offered level that draws
  // the same (round 3 of the closing walk-through, walk3.spec.ts's test 2), which on this
  // run's small meshes is the full one whatever is asked
  { id: "detail", value: "2", read: "window.__involve.state().detail + ' ' + document.querySelector('#detail').value" },
  { id: "edges", value: "off", read: "String(document.querySelector('#edges').checked) + ' ' + window.__involve.viewer.showEdges" },
  // 1.7.0: the cables' colouring, the View's menu and what the viewer draws by
  { id: "cableColours", value: "scene", read: "document.querySelector('#cableColours').value + ' ' + window.__involve.viewer.cableColouring" },
  // 1.23.0: the parts drawn, read as the open run was last drawn (the
  // counterweight gives no display field, so its picture is the same either
  // way: components.spec holds the sizes on fixtures that give them)
  { id: "partsDrawn", value: "rule", read: "String(window.__involve.choices().drawn)" },
  { id: "up", value: "x", read: "JSON.stringify(window.__involve.triad().rot.map((v) => v.toFixed(3)))" },
  { id: "grid", value: "off", read: "String(window.__involve.viewer.grid.visible)" },
  // 1.5.0: the mouse's scheme, read as the buttons OrbitControls is given
  { id: "mouse", value: "fusion", read: "window.__involve.viewer.mouseScheme + ' ' + JSON.stringify(window.__involve.viewer.controls.mouseButtons)" },
];

test("each setting changes what it says, survives a reload, and resets", async ({ browser }) => {
  // every setting has its check
  const fields = Object.keys(DEFAULT_SETTINGS).sort();
  expect(SETTING_CHECKS.map((c) => c.id).sort()).toEqual(fields);
  const p = await Page.make(browser);
  try {
    await p.open(CW, 60);
    await showView(p.page, "settings");
    await expect(p.page.locator("#settings")).toBeVisible();
    await p.shot("settings_open");
    for (const c of SETTING_CHECKS) {
      const before = await p.ev<string>(c.read);
      // as a person does it: the panel's menu
      await p.page.selectOption(`#set-${c.id}`, c.value);
      await p.frames();
      if (c.id === "detail") await p.ready();
      const after = await p.ev<string>(c.read);
      expect(after, `${c.id} = ${c.value} changes what it says`).not.toBe(before);
      expect(await p.page.locator(`[data-reset="${c.id}"]`).isDisabled()).toBe(false);
    }
    const set = (await p.ev<any>("window.__involve.settings()")).settings;
    for (const c of SETTING_CHECKS) expect(set[c.id]).toBe(c.value);
    await p.shot("settings_all_changed");
    // a reload: every one as it was set, and seen so
    const seen: Record<string, string> = {};
    for (const c of SETTING_CHECKS) seen[c.id] = await p.ev<string>(c.read);
    await p.page.reload();
    await p.ready();
    expect((await p.ev<any>("window.__involve.settings()")).settings).toEqual({ ...DEFAULT_SETTINGS, ...Object.fromEntries(SETTING_CHECKS.map((c) => [c.id, c.value])) });
    for (const c of ["theme", "font", "textSize", "numbers", "motion", "lengthUnit", "forceUnit", "timeUnit", "speed", "cordWidth", "detail", "edges", "grid", "mouse"])
      expect(await p.ev<string>(SETTING_CHECKS.find((x) => x.id === c)!.read), `${c} after a reload`).toBe(seen[c]);
    // each reset by its own button, back to its default (the Settings view
    // shown: since 1.2.0 a page opens on the view its browser left)
    await showView(p.page, "settings");
    for (const c of SETTING_CHECKS) {
      await p.page.click(`[data-reset="${c.id}"]`);
      await p.frames();
      expect((await p.ev<any>("window.__involve.settings()")).settings[c.id], `${c.id} reset`).toBe((DEFAULT_SETTINGS as any)[c.id]);
      expect(await p.page.locator(`[data-reset="${c.id}"]`).isDisabled()).toBe(true);
    }
    await p.ready();
    expect(await p.page.locator("#settingsReset").isDisabled()).toBe(true);
    // and all at once
    await p.page.selectOption("#set-theme", "light");
    await p.page.selectOption("#set-lengthUnit", "m");
    await p.page.click("#settingsReset");
    expect((await p.ev<any>("window.__involve.settings()")).settings).toEqual(DEFAULT_SETTINGS);
    // Escape closes the panel and gives the focus back to its button
    await p.page.focus("#set-theme");
    await p.page.keyboard.press("Escape");
    await expect(p.page.locator("#settings")).toBeHidden();
    expect(await p.ev("document.activeElement.id")).toBe("settingsOpen");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the settings with the browser's storage refused: the app works, the panel says so", async ({ browser }) => {
  // reading window.localStorage throws, as in a sandboxed frame
  const refuse = `Object.defineProperty(window, "localStorage", { configurable: true, get() { throw new DOMException("storage is off", "SecurityError"); } });`;
  const p = await Page.make(browser, {}, refuse);
  try {
    await p.open(RELAY, 30);
    expect((await p.ev<any>("window.__involve.state()")).frame).toBe(30);
    await showView(p.page, "settings");
    await p.page.selectOption("#set-theme", "light");
    await p.frames();
    expect(await p.ev("document.documentElement.dataset.theme")).toBe("light");
    expect((await p.ev<any>("window.__involve.settings()")).kept).toBe(false);
    await expect(p.page.locator("#settingsNote")).toBeVisible();
    await p.shot("settings_no_storage");
    // the tree, the timeline and the view still work
    await p.page.click("#fwd");
    expect((await p.ev<any>("window.__involve.state()")).frame).toBe(31);
    await p.page.reload();
    await p.ready();
    // nothing kept: the default again, and no error
    expect((await p.ev<any>("window.__involve.settings()")).settings.theme).toBe("system");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

/** axe-core over the page: the violations of impact serious or critical. */
async function axe(p: Page): Promise<string[]> {
  await p.page.addScriptTag({ path: AXE });
  const r = await p.ev<any[]>(`axe.run(document, { resultTypes: ["violations"] }).then((x) => x.violations.map((v) => ({ id: v.id, impact: v.impact, nodes: v.nodes.map((n) => n.target.join(" ")).slice(0, 6) })))`);
  return r.filter((v) => BLOCKING.includes(v.impact)).map((v) => `${v.id} (${v.impact}): ${v.nodes.join(", ")}`);
}

test("an accessibility pass (axe-core): nothing serious, both themes, wide and narrow, settings open, a run with events", async ({ browser }) => {
  const found: string[] = [];
  for (const theme of ["dark", "light"] as const)
    for (const width of [1400, 360]) {
      const p = await Page.make(browser, { viewport: { width, height: 800 }, colorScheme: theme });
      try {
        await p.open(RELAY, 20);
        await p.set("theme", "system");
        expect(await p.ev("document.documentElement.dataset.theme")).toBe(theme);
        await p.ev("window.__involve.select(1)");
        // 1.8.0: with the body's popup open and seen (its slider, box and
        // Hide named: popup.ts popupContent)
        await p.frames();
        const pop = await p.ev<any>("window.__involve.popup()");
        expect(pop.open && pop.seen, `${theme} ${width}: the popup open for the axe pass`).toBe(true);
        for (const v of await axe(p)) found.push(`${theme} ${width} run: ${v}`);
        await showView(p.page, "settings");
        await p.frames();
        for (const v of await axe(p)) found.push(`${theme} ${width} settings: ${v}`);
        // a run with events on its track, one chosen, the View open
        await p.open(FAULTS, 0);
        expect(await p.ev<number>("document.querySelectorAll('#eventMarks button').length"), "the faults run's marks on the track").toBeGreaterThan(0);
        await p.ev("document.querySelector('#eventMarks button').click()");
        await showView(p.page, "controls");
        await p.frames();
        for (const v of await axe(p)) found.push(`${theme} ${width} events: ${v}`);
      } finally {
        await p.close();
      }
    }
  console.log(found.join("\n") || "axe: no serious or critical finding");
  expect(found).toEqual([]);
});

test("the keyboard reaches every control: each one Tab stops at, in both widths", async ({ browser }) => {
  for (const width of [1400, 360]) {
    const p = await Page.make(browser, { viewport: { width, height: 900 } });
    try {
      await p.open(RELAY);
      if (width === 360) {
        // narrow: the column starts closed; the View shown as a person would
        await showView(p.page, "controls");
      }
      // every control a Tab should stop at: shown, enabled, in the order
      const want = await p.ev<string[]>(`[...document.querySelectorAll("button, select, input, [tabindex]")]
        .filter((e) => e.tabIndex >= 0 && !e.disabled && e.offsetParent !== null && getComputedStyle(e).visibility !== "hidden")
        .map((e) => e.id || e.getAttribute("aria-label") || e.dataset.key || e.className)`);
      const reached = new Set<string>();
      await p.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
      for (let k = 0; k < want.length + 40; k++) {
        await p.page.keyboard.press("Tab");
        const id = await p.ev<string>(`(() => { const e = document.activeElement; return e ? (e.id || e.getAttribute("aria-label") || e.dataset.key || e.className) : ""; })()`);
        reached.add(id);
      }
      // the tree is one stop (roving tab index, 1.1.0); every other control its own
      const missed = want.filter((w) => !reached.has(w));
      expect(missed, `${width} px: not reached by Tab`).toEqual([]);
      // the new controls are among them; the activity bar is one Tab stop
      // (a toolbar, 1.2.0), and the Settings icon is reached from it by
      // the keys alone (End from the stop)
      for (const id of ["play", "first", "last", "speed", "plotQuantity"]) expect(reached.has(id), id).toBe(true);
      const bar = await p.ev<string>("[...document.querySelectorAll('#activity .act')].find((b) => b.tabIndex === 0).id");
      expect(reached.has(bar), `the activity bar's stop ${bar}`).toBe(true);
      await p.page.focus(`#${bar}`);
      await p.page.keyboard.press("End");
      expect(await p.ev<string>("document.activeElement.id"), "the Settings icon by the keys").toBe("settingsOpen");
    } finally {
      await p.close();
    }
  }
});

test("motion: the camera eases to a view, lands on it exactly, delays nothing; reduced, nothing moves", async ({ browser }) => {
  // full motion (the system's choice)
  const p = await Page.make(browser, { reducedMotion: "no-preference" });
  try {
    await p.open(RELAY, 10);
    expect((await p.ev<any>("window.__involve.settings()")).reduced).toBe(false);
    await showView(p.page, "controls");
    await p.page.click("#viewX");
    const now = await p.ev<any>("window.__involve.camera()");
    // the view is decided at the click: its pose is final at once
    expect(now.easing).toBe(true);
    // read off the pose the camera eases to (camera().pose), which is the
    // view's.  This line read the camera's own direction (view()), which
    // is the end pose's only until the first eased frame is drawn (the
    // controls aim the camera at the end pose before the ease puts it
    // back at its start): a race on the frame's timing, which the suite
    // lost in three runs of five once the closing walk-through's round 2
    // moved that timing (no slower: the same ease times and frame rate
    // measured either side).  The 0.99 had been found weak in 1.1.0.
    const pose = now.pose as { position: number[]; target: number[] };
    const dir = [0, 1, 2].map((k) => pose.position[k]! - pose.target[k]!);
    const len = Math.hypot(dir[0]!, dir[1]!, dir[2]!);
    expect(Math.abs(dir[0]! / len)).toBeGreaterThan(1 - 1e-9);
    // and an action during the ease is not kept waiting
    const t0 = Date.now();
    await p.page.click("#fwd");
    expect((await p.ev<any>("window.__involve.state()")).frame).toBe(11);
    expect(Date.now() - t0).toBeLessThan(EASE_MS + 1000);
    await p.page.waitForTimeout(EASE_MS + 200);
    await p.frames();
    const end = await p.ev<any>("window.__involve.camera()");
    expect(end.easing).toBe(false);
    for (let k = 0; k < 3; k++) {
      expect(end.position[k]).toBeCloseTo(end.pose.position[k], 9);
      expect(end.target[k]).toBeCloseTo(end.pose.target[k], 9);
    }
    // views and folders animate in when motion is full (the Bodies view
    // shown, from closed: 1.2.0's column shows one view at a time) ...
    if ((await p.ev<any>("window.__involve.layout()")).panels.bodies) await p.page.click("#componentsToggle");
    await p.page.click("#componentsToggle");
    expect(await p.ev<number>("document.getAnimations().length")).toBeGreaterThan(0);
    await p.page.waitForTimeout(400);
    // ... and a close answers in the click itself: the view is gone at once
    const fold = await p.ev<number>(`(() => { const t = performance.now(); document.querySelector("#componentsToggle").click(); const ok = document.querySelector("#paneBodies").hidden && document.querySelector("#components").offsetParent === null; return ok ? performance.now() - t : -1; })()`);
    expect(fold).toBeGreaterThanOrEqual(0);
    expect(fold).toBeLessThan(100);
    // the simulation is never eased: a frame shown is the frame's own poses
    await showView(p.page, "controls");
    await p.page.click("#viewY");
    const drawn = await p.ev<any>("window.__involve.digest().X");
    await p.page.click("#fwd");
    await p.page.click("#back");
    expect(await p.ev<any>("window.__involve.digest().X")).toEqual(drawn);
  } finally {
    await p.close();
  }
  // reduced (the suite's own setting): no ease, no animation
  const q = await Page.make(browser);
  try {
    await q.open(RELAY, 10);
    await showView(q.page, "controls");
    await q.page.click("#viewX");
    const c = await q.ev<any>("window.__involve.camera()");
    expect(c.easing).toBe(false);
    for (let k = 0; k < 3; k++) expect(c.position[k]).toBe(c.pose.position[k]);
    await q.page.click("#componentsToggle");
    await q.page.click("#componentsToggle");
    // a folder opened in the tree
    const closed = q.page.locator("#tree [role=treeitem][aria-expanded=false]");
    if (await closed.count()) await closed.first().click();
    expect(await q.ev<number>("document.getAnimations().length")).toBe(0);
    // the setting overrides the system's either way
    await q.set("motion", "full");
    expect((await q.ev<any>("window.__involve.settings()")).reduced).toBe(false);
    await q.set("motion", "reduce");
    expect((await q.ev<any>("window.__involve.settings()")).reduced).toBe(true);
  } finally {
    await q.close();
  }
});
