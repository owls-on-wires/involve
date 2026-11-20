// The closing walk-through, round 4 (rung N.7, 1.1.0): a stranger with
// the binary, involve-examples and the READMEs walked every example and
// every part of the viewer a fourth time and reported three things to
// fix, each held here on the shipped examples (examples/, run by the
// suite itself into a temporary root, as the README's first run does):
//
// 1. Clicking the middle of a body drawn as a marker (a body with no
//    mesh) chose nothing, and hovering there named the rope: the cord's
//    end sits on the marker's centre, a cord within reach won the pick,
//    and a click on a cord does nothing.  The README's first run says
//    "click M1 to read it" (the shipped capstan, 1400 x 860, the left
//    dot's middle).
// 2. The events list cut its last row in half with no scroll bar to be
//    seen, about 180 px of the View panel free below it: the shipped
//    faults run, whose README promises six events.
// 3. "depth inf" with nothing to say what it means (the faults run's
//    route_through_body).
// (summary.md's "deepest inf mm" is an output file and keeps its bytes:
// docs/outputs.md and the README say what it means.)  Of the may-stand
// items, one done here is held in test 4: with Settings > Grid hidden the
// legend no longer says "Grid: one square is ... across".
//
// Screenshots go to out/e2e/walk4/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";

const SHOTS = path.join(OUT, "walk4");
const EXAMPLES = path.join(REPO, "examples");
const FIX = path.join(REPO, "ui", "e2e", "fixtures");

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-walk4-"));
  // the shipped capstan and faults, as `involve run examples/<name>.iscene`
  // writes them, and the tackle fixture (cords round meshed blocks) for
  // the cords that must still win over the parts they lie on
  for (const [n, from] of [["capstan", EXAMPLES], ["faults", EXAMPLES], ["tackle", FIX]] as const) {
    const dir = path.join(tmp, n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(path.join(from, `${n}.iscene`), path.join(dir, `${n}.iscene`));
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
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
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

test("1: the middle of a marker is its body's, to hover and to click; a cord in front still wins", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("capstan");
    // each marker's centre on the screen (the cord's end sits there)
    const markers: { body: number; at: { x: number; y: number } }[] = await p.ev(`(() => {
      const I = window.__involve;
      return I.glyphs().filter((g) => g.role === "marker").map((g) => ({ body: g.body, at: I.toClient(...g.world) }));
    })()`);
    const bodyNames: string[] = await p.ev("[...document.querySelectorAll('#bodyList .component-name')].map((e) => e.firstChild.textContent.trim())");
    expect(markers.length, "the capstan's two weights are markers").toBe(2);
    for (const m of markers) {
      const name = bodyNames[m.body]!;
      // the case the walk-through met: a cord is within reach of the
      // marker's centre (the hover hook is the cord pick alone)
      const cord = await p.ev(`window.__involve.hover(${m.at.x}, ${m.at.y})`);
      expect(cord, `${name}: a cord's end within reach of its marker's centre`).not.toBeNull();
      await p.page.mouse.move(m.at.x, m.at.y);
      await p.page.waitForTimeout(150);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      console.log(`item 1: ${name} at (${m.at.x.toFixed(0)}, ${m.at.y.toFixed(0)}): tooltip "${tip.text}"`);
      expect(tip.hidden).toBe(false);
      expect(tip.text.startsWith(name), `hovering ${name}'s middle names it`).toBe(true);
      await p.shot(`item1_hover_${name}`);
      await p.page.mouse.click(m.at.x, m.at.y);
      await p.page.waitForTimeout(200);
      const r = await p.ev<any>("window.__involve.readout()");
      expect(r.shown, `a click on ${name}'s middle reads it`).not.toBeNull();
      expect(r.shown).toContain(name);
      await p.shot(`item1_click_${name}`);
      await p.ev("window.__involve.select(null)");
    }
    // the rope above the markers, where nothing hides it: still the rope;
    // a click there chose nothing until rung F.8, and since chooses the
    // rope itself (selection.ts: cables selectable as bodies are)
    const mid = await p.ev<{ x: number; y: number }>(`(() => {
      const I = window.__involve;
      const n = I.viewer.current.cables[0].points.length / 3;
      return I.cablePoint(0, Math.floor(n / 2));
    })()`);
    const span = await p.ev<{ x: number; y: number }>(`(() => {
      const I = window.__involve;
      const m = I.glyphs().filter((g) => g.role === "marker")[0];
      const a = I.toClient(...m.world);
      return { x: a.x, y: a.y - 60 };
    })()`);
    for (const at of [mid, span]) {
      await p.page.mouse.move(at.x, at.y + 0.5);
      await p.page.waitForTimeout(150);
      const near = await p.ev(`window.__involve.hover(${at.x}, ${at.y + 0.5})`);
      if (!near) continue; // the point is not on a cord at this view: nothing to hold
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      console.log(`item 1: the rope at (${at.x.toFixed(0)}, ${at.y.toFixed(0)}): "${tip.text}"`);
      expect(tip.text.startsWith("rope"), "the rope away from the markers is the rope").toBe(true);
      await p.page.mouse.click(at.x, at.y + 0.5);
      await p.page.waitForTimeout(150);
      const shown = (await p.ev<any>("window.__involve.readout()")).shown as string | null;
      expect(shown, "a click on a cord chooses the cord (rung F.8)").toContain("(cable)");
      expect((await p.ev<any>("window.__involve.selection()")).key).toMatch(/^cable:/);
      await p.ev("window.__involve.select(null)");
    }
    expect(p.errors).toEqual([]);

    // the tackle: its falls run round meshed blocks.  Wherever a cord's
    // point is drawn over a part, the cord is in front of it and the hover
    // names the cord, as before this round
    await p.open("tackle", 100);
    const pts: { j: number; x: number; y: number }[] = await p.ev(`(() => {
      const I = window.__involve;
      const out = [];
      I.viewer.current.cables.forEach((c, j) => {
        const n = c.points.length / 3;
        for (let k = 1; k < n - 1; k++) {
          const a = I.cablePoint(j, k);
          if (a && a.x > 600 && a.x < 1100 && a.y > 60 && a.y < 700) out.push({ j, x: a.x, y: a.y });
        }
      });
      return out;
    })()`);
    const cables: string[] = await p.ev("[...document.querySelectorAll('#cableList .component-name')].map((e) => e.firstChild.textContent.trim())");
    let over = 0;
    let cordWon = 0;
    const lost: string[] = [];
    for (const q of pts) {
      const body = await p.ev(`window.__involve.pickBody(${q.x}, ${q.y})`);
      const cord = await p.ev(`window.__involve.hover(${q.x}, ${q.y})`);
      if (body === null || cord === null) continue;
      over++;
      await p.page.mouse.move(q.x, q.y);
      await p.page.waitForTimeout(60);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      if (cables.some((c) => tip.text.startsWith(c))) cordWon++;
      else lost.push(`(${q.x.toFixed(0)}, ${q.y.toFixed(0)}) "${tip.text.slice(0, 40)}"`);
    }
    console.log(`item 1: tackle, ${pts.length} cord points in view, ${over} drawn over a part, the cord named at ${cordWon}; lost: ${lost.join("; ") || "none"}`);
    expect(over, "some of the tackle's cords are drawn over its parts").toBeGreaterThan(0);
    expect(lost, "a cord drawn over a part is the cord").toEqual([]);
    await p.shot("item1_tackle");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

/** The events list and the View panel as laid out: each row's box against
 *  the list's, and whether either scrolls. */
const EVENTS_JS = `(() => {
  const list = document.querySelector('#eventList');
  const panel = document.querySelector('#controls');
  const lr = list.getBoundingClientRect();
  const rows = [...list.querySelectorAll('.event-item')].map((e) => {
    const r = e.getBoundingClientRect();
    return { top: r.top, bottom: r.bottom, text: e.textContent };
  });
  return {
    rows, top: lr.top, bottom: lr.bottom, height: list.clientHeight, scroll: list.scrollHeight,
    max: parseFloat(getComputedStyle(list).maxHeight),
    panelScroll: panel.scrollHeight, panelClient: panel.clientHeight, panelBottom: panel.getBoundingClientRect().bottom,
  };
})()`;

test("2: the events list takes the View panel's free height; every event of the faults run shown whole", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // the walk-through's view: 1400 x 860, the event at 50 ms chosen
    await p.open("faults", 10);
    await showView(p.page, "controls");
    await p.page.waitForTimeout(300);
    const e = await p.ev<any>(EVENTS_JS);
    console.log(`item 2, 1400 x 860: ${e.rows.length} rows, list ${e.height} px of ${e.scroll} (cap ${e.max}), panel ${e.panelClient} of ${e.panelScroll}`);
    expect(e.rows.length).toBe(6);
    expect(e.scroll, "the list does not scroll: every row in it").toBeLessThanOrEqual(e.height);
    for (const r of e.rows) expect(r.bottom, `"${r.text}" shown whole`).toBeLessThanOrEqual(e.bottom + 0.5);
    expect(e.panelScroll, "nor does the panel").toBeLessThanOrEqual(e.panelClient);
    expect(e.max).toBeGreaterThan(160);
    await p.shot("item2_faults_1400x860");

    // a short window with the section's rows open: the panel full, the
    // list keeps the old 160 px and the panel scrolls, as before
    await p.page.setViewportSize({ width: 1400, height: 560 });
    await showView(p.page, "controls");
    await p.page.selectOption("#clipMode", "contains");
    await p.page.waitForTimeout(400);
    const s = await p.ev<any>(EVENTS_JS);
    console.log(`item 2, 1400 x 560, section open: list ${s.height} px of ${s.scroll} (cap ${s.max}), panel ${s.panelClient} of ${s.panelScroll}`);
    expect(s.max).toBe(160);
    expect(s.panelScroll).toBeGreaterThan(s.panelClient);
    await p.page.evaluate("document.querySelector('#controls').scrollTop = 1e6");
    await p.page.waitForTimeout(200);
    await p.shot("item2_faults_short_section");
    // the window back to its size, the section off: the free height again
    await p.page.selectOption("#clipMode", "off");
    await p.page.setViewportSize({ width: 1400, height: 860 });
    await p.page.waitForTimeout(400);
    const back = await p.ev<any>(EVENTS_JS);
    expect(back.scroll).toBeLessThanOrEqual(back.height);
    expect(back.panelScroll).toBeLessThanOrEqual(back.panelClient);

    // 360 px: the View panel open over the view, from top to timeline
    await p.page.setViewportSize({ width: 360, height: 740 });
    await p.page.waitForTimeout(400);
    await p.page.click("#controlsToggle");
    await p.page.waitForTimeout(500);
    const n = await p.ev<any>(EVENTS_JS);
    console.log(`item 2, 360 x 740: list ${n.height} px of ${n.scroll} (cap ${n.max}), panel ${n.panelClient} of ${n.panelScroll}`);
    expect(n.max).toBeGreaterThanOrEqual(160);
    expect(n.panelScroll - n.panelClient, "the panel scrolls no more than it must").toBeLessThanOrEqual(Math.max(0, n.scroll - n.height) + n.panelScroll);
    await p.page.evaluate("document.querySelector('#controls').scrollTop = 1e6");
    await p.page.waitForTimeout(200);
    await p.shot("item2_faults_360");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("3: an infinite depth is worded, in the list, the mark's title and the line under the track", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("faults");
    const rows: { text: string; title: string }[] = await p.ev(
      "[...document.querySelectorAll('#eventList .event-item')].map((e) => ({ text: e.textContent, title: e.title }))",
    );
    const through = rows.find((r) => r.text.includes("route_through_body"));
    expect(through, "the faults run has its cord through the wall").toBeTruthy();
    console.log(`item 3: "${through!.text}"`);
    expect(through!.text).toContain("depth over 4 cord radii (deep inside the part)");
    expect(through!.title).toContain("depth over 4 cord radii (deep inside the part)");
    for (const r of rows) expect(r.text, "no 'inf' left in a row").not.toMatch(/\binf\b/);
    const marks: string[] = await p.ev("[...document.querySelectorAll('#eventMarks > button')].map((e) => e.title)");
    expect(marks.some((m) => m.includes("deep inside the part"))).toBe(true);
    // chosen: the line under the track
    await showView(p.page, "controls");
    await p.page.locator("#eventList .event-item", { hasText: "route_through_body" }).click();
    await p.page.waitForTimeout(300);
    const line = await p.ev<string>("document.querySelector('#eventNote').textContent");
    expect(line).toContain("deep inside the part");
    await p.shot("item3_faults_depth");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("4: the grid's note goes with the grid", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("capstan");
    const note = (): Promise<string> => p.ev<string>("document.querySelector('#gridNote').textContent");
    const grid = async (v: string): Promise<void> => {
      await p.page.click("#settingsOpen");
      await p.page.selectOption("#set-grid", v);
      await p.page.keyboard.press("Escape");
      await p.page.waitForTimeout(250);
    };
    expect(await note()).toMatch(/^Grid: one square is .* across\.$/);
    await grid("off");
    expect(await p.ev("String(window.__involve.viewer.grid.visible)")).toBe("false");
    expect(await note(), "no note for a grid not drawn").toBe("");
    await p.shot("item4_grid_hidden");
    await grid("on");
    expect(await note()).toMatch(/^Grid: one square is .* across\.$/);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("1b: the walk-through's own steps: the capstan served alone, M1's middle clicked", async ({ browser }) => {
  // `involve view examples/capstan.isim`: one file, the files panel a
  // strip, the walk-through's 1400 x 860 and its point (689, 557)
  const alone = await startServer([path.join(tmp, "capstan", "capstan.isim")]);
  const p = await Page.make(browser);
  try {
    await p.page.goto(alone.url);
    await p.settled();
    const m1 = await p.ev<{ x: number; y: number }>(`(() => {
      const I = window.__involve;
      const names = [...document.querySelectorAll('#bodyList .component-name')].map((e) => e.firstChild.textContent.trim());
      const g = I.glyphs().find((g) => g.role === "marker" && names[g.body] === "M1");
      return I.toClient(...g.world);
    })()`);
    // the walk-through's point was (689, 557), M1's middle in N.7's
    // layout; M.1's shell (the side column, the player beside it) frames
    // the model elsewhere, so the point is M1's middle as drawn now, held
    // to be in the open (on the canvas, no panel over it)
    console.log(`item 1b: M1's middle at (${m1.x.toFixed(1)}, ${m1.y.toFixed(1)}); the walk-through clicked (689, 557) in N.7's layout`);
    expect(await p.ev<string>(`document.elementFromPoint(${m1.x}, ${m1.y})?.tagName ?? ""`), "M1's middle is on the 3-D view").toBe("CANVAS");
    await p.page.mouse.move(m1.x, m1.y);
    await p.page.waitForTimeout(150);
    expect((await p.ev<{ text: string }>("window.__involve.tooltip()")).text.startsWith("M1")).toBe(true);
    await p.page.mouse.click(m1.x, m1.y);
    await p.page.waitForTimeout(200);
    const shown = (await p.ev<any>("window.__involve.readout()")).shown as string | null;
    console.log(`item 1b: read-out "${shown}"`);
    expect(shown).toContain("M1");
    await p.shot("item1b_capstan_alone_M1");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
    await alone.stop();
  }
});

/** Each marker's centre on the screen with its body's name, and what the
 *  cord pick finds there (its depth and drawn radius, logged: the numbers
 *  pick.ts weighs). */
const MARKERS_JS = `(() => {
  const I = window.__involve;
  const names = [...document.querySelectorAll('#bodyList .component-name')].map((e) => e.firstChild.textContent.trim());
  return I.glyphs().filter((g) => g.role === "marker").map((g) => {
    const at = I.toClient(...g.world);
    const c = I.hover(at.x, at.y);
    const b = I.viewer.pickBodyHit(at.x, at.y);
    // round 4's first form: the cord's radius and HOVER_PIXELS (8) at its
    // depth, a pixel there 2 w / (P[5] H)
    const H = I.viewer.renderer.domElement.getBoundingClientRect().height;
    const firstReach = c && c.radius + (8 * 2 * c.depth) / (I.viewer.camera.projectionMatrix.elements[5] * H);
    return {
      name: names[g.body], at, body: b && b.depth, firstReach,
      on: document.elementFromPoint(at.x, at.y)?.tagName,
      cord: c && { depth: c.depth, radius: c.radius, ends: c.ends },
    };
  });
})()`;

interface Marker {
  name: string;
  at: { x: number; y: number };
  body: number | null;
  firstReach: number | null;
  on: string | undefined;
  cord: { depth: number; radius: number; ends: number[] } | null;
}

/** The case the verifier met, held to be the case: the marker's middle in
 *  the open (the canvas there, not a panel), a cord's end within reach of
 *  it, buried behind the marker's front by more than the cord's radius but
 *  by less than round 4's first reach (which gave the pointer to the cord). */
function theCase(m: Marker): void {
  expect(m.on, `${m.name}'s middle is on the 3-D view, not under a panel`).toBe("CANVAS");
  expect(m.cord, `${m.name}: a cord's end within reach of its marker's centre`).not.toBeNull();
  expect(m.body, `${m.name}: the ray meets its marker`).not.toBeNull();
  expect(m.cord!.depth - m.cord!.radius, `${m.name}: the cord's end hidden in the marker`).toBeGreaterThan(m.body!);
  expect(m.cord!.depth - m.firstReach!, `${m.name}: a marker the first form gave to the cord`).toBeLessThan(m.body!);
}

/** theCase() as a question, to choose a window where it holds. */
function isCase(m: Marker): boolean {
  return m.on === "CANVAS" && m.cord !== null && m.body !== null && m.firstReach !== null
    && m.cord.depth - m.cord.radius > m.body && m.cord.depth - m.firstReach < m.body;
}

test("1c: a marker drawn small is still its body's: a phone's tap, a smaller window's click", async ({ browser }) => {
  // The verifier's cases for round 4's first form, which let the body win
  // only where its marker was drawn more than about 8 px in radius: the
  // capstan served alone on a phone (360 x 740, touch; markers 8 px) and
  // the capstan from a served folder in a smaller window (the verifier's
  // 1000 x 700 puts the weights under the info panel, so 1200 x 700, where
  // the first form failed too).  theCase() holds that each is the case.
  const alone = await startServer([path.join(tmp, "capstan", "capstan.isim")]);
  const phone = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 });
  const small = await Page.make(browser, { viewport: { width: 1200, height: 700 } });
  try {
    await phone.page.goto(alone.url);
    await phone.settled();
    const onPhone: Marker[] = await phone.ev(MARKERS_JS);
    expect(onPhone.length, "the capstan's two weights are markers").toBe(2);
    for (const m of onPhone) {
      console.log(`item 1c: phone, ${m.name} at (${m.at.x.toFixed(1)}, ${m.at.y.toFixed(1)}): ${JSON.stringify(m)}`);
      theCase(m);
      await phone.page.touchscreen.tap(m.at.x, m.at.y);
      await phone.page.waitForTimeout(400);
      const tip = await phone.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      const shown = (await phone.ev<any>("window.__involve.readout()")).shown as string | null;
      console.log(`item 1c: phone, tap on ${m.name}: tooltip "${tip.text}", read-out ${JSON.stringify(shown)}`);
      expect(tip.text.startsWith("rope"), `a tap on ${m.name}'s middle does not name the rope`).toBe(false);
      expect(shown, `a tap on ${m.name}'s middle reads it`).not.toBeNull();
      expect(shown).toContain(m.name);
      await phone.shot(`item1c_phone_tap_${m.name}`);
    }
    expect(phone.errors).toEqual([]);

    // the folder's home view at 1200 x 700 drew the weights in the open,
    // under 8 px in radius, in N.7's layout.  (At 1000 x 700, 1024 x 768
    // and 1100 x 700 it put them under the info panel: a layout note left
    // for the owner in the record, not this item.)  M.1's shell frames the
    // model in another place, so the smaller window is the first of a few
    // desktop sizes where the case holds (theCase, unchanged, asserts it;
    // 1200 x 580 at M.1, the player's 62 px now off the canvas)
    let inWindow: Marker[] = [];
    let size = "";
    for (const [w, h] of [[1200, 700], [1200, 580], [1100, 700], [1280, 720], [1000, 700], [1200, 640], [1100, 600], [1024, 600], [1280, 560], [960, 540]] as const) {
      await small.page.setViewportSize({ width: w, height: h });
      await small.open("capstan");
      inWindow = await small.ev(MARKERS_JS);
      size = `${w} x ${h}`;
      if (inWindow.length === 2 && inWindow.every(isCase)) break;
      console.log(`item 1c: ${size}: not the case here`);
    }
    expect(inWindow.length).toBe(2);
    for (const m of inWindow) {
      console.log(`item 1c: ${size}, ${m.name} at (${m.at.x.toFixed(1)}, ${m.at.y.toFixed(1)}): ${JSON.stringify(m)}`);
      theCase(m);
      await small.page.mouse.move(m.at.x, m.at.y);
      await small.page.waitForTimeout(150);
      const tip = await small.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.text.startsWith(m.name), `hovering ${m.name}'s middle names it`).toBe(true);
      await small.page.mouse.click(m.at.x, m.at.y);
      await small.page.waitForTimeout(200);
      const shown = (await small.ev<any>("window.__involve.readout()")).shown as string | null;
      expect(shown, `a click on ${m.name}'s middle reads it`).not.toBeNull();
      expect(shown).toContain(m.name);
      await small.shot(`item1c_1200_click_${m.name}`);
      await small.ev("window.__involve.select(null)");
    }
    expect(small.errors).toEqual([]);
  } finally {
    await phone.close();
    await small.close();
    await alone.stop();
  }
});
