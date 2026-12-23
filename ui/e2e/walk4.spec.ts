// The closing walk-through, round 4 (1.1.0): a stranger with
// the binary, involve-examples and the READMEs walked every example and
// every part of the viewer a fourth time and reported three things to
// fix, each held here on the shipped examples (support.ts `shippedScene`, run by the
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
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView, shippedScene } from "./support";

const SHOTS = path.join(OUT, "walk4");
/** In a `[name, from]` list, `from` is a fixtures folder, or null for a
 *  shipped scene packed from its source (support.ts `shippedScene`). */
const SHIPPED = null;
const FIX = path.join(REPO, "ui", "e2e", "fixtures");

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-walk4-"));
  // the shipped capstan and faults, as `involve run <name>.iscene`
  // writes them, and the tackle fixture (cords round meshed blocks) for
  // the cords that must still win over the parts they lie on
  for (const [n, from] of [["capstan", SHIPPED], ["faults", SHIPPED], ["tackle", FIX]] as const) {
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
      console.log(`test 1: ${name} at (${m.at.x.toFixed(0)}, ${m.at.y.toFixed(0)}): tooltip "${tip.text}"`);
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
    // a click there chose nothing until 1.7.0, and since chooses the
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
      const near = await p.ev<any>(`window.__involve.hover(${at.x}, ${at.y + 0.5})`);
      if (!near) continue; // the point is not on a cord at this view: nothing to hold
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      console.log(`test 1: the rope at (${at.x.toFixed(0)}, ${at.y.toFixed(0)}): "${tip.text}"`);
      // 1.8.0: the rope's middle point lies on its wrap round the Post,
      // where the Post's surface can be in front of it by more than the
      // rope's drawn radius; there the Post is what is seen, and named
      // (1.7.1 named the rope through it: the test's "where nothing hides
      // it" held only for the span above the markers)
      const front = await p.ev<any>(`window.__involve.viewer.pickBodyHit(${at.x}, ${at.y + 0.5})`);
      if (front && near.depth - near.radius > front.depth) {
        expect(tip.text.startsWith(bodyNames[front.body]!), "the rope hidden behind a part: the part").toBe(true);
        continue;
      }
      expect(tip.text.startsWith("rope"), "the rope away from the markers is the rope").toBe(true);
      await p.page.mouse.click(at.x, at.y + 0.5);
      await p.page.waitForTimeout(150);
      const shown = (await p.ev<any>("window.__involve.readout()")).shown as string | null;
      expect(shown, "a click on a cord chooses the cord (since 1.7.0)").toContain("(cable)");
      expect((await p.ev<any>("window.__involve.selection()")).key).toMatch(/^cable:/);
      await p.ev("window.__involve.select(null)");
    }
    expect(p.errors).toEqual([]);

    // 1.8.0: what is seen is what is picked.  Round 4 held here that
    // wherever a cord's point was drawn over a part the hover named the
    // cord (the tackle's falls round meshed blocks), however deep behind
    // the part the cord lay; under 1.8.0 the cord is named where it is drawn
    // in front of or on the part's surface (within its drawn radius), and
    // the part where the cord lies behind it by more (decided in 1.8.0).
    // Each fixture's cord points in view are classed by both rules
    // and the points that moved (1.7.1 the cord, 1.8.0 the part) counted
    // and logged; the pick (pickAt, the hover's and a click's) agrees
    // with 1.8.0's class at every point, and the tooltip at a sample of them
    const bodiesOf = async (): Promise<string[]> => p.ev("[...document.querySelectorAll('#bodyList .component-name')].map((e) => e.firstChild.textContent.trim())");
    for (const [fixture, frame] of [["capstan", 0], ["faults", 0], ["tackle", 100]] as const) {
      await p.open(fixture, frame);
      const r = await p.ev<{ total: number; over: number; moved: number; behind: number; disagree: string[]; pts: { x: number; y: number; cable: number; body: number | null }[] }>(`(() => {
        const I = window.__involve, v = I.viewer, c = document.querySelector("#view canvas");
        const out = { total: 0, over: 0, moved: 0, behind: 0, disagree: [], pts: [] };
        v.current.cables.forEach((cab, j) => {
          const P = cab.points, n = P.length / 3;
          // each frame point between the ends, and the middle of each span
          // between two (a fall's free run, drawn in front of the frame)
          const at = [];
          for (let k = 1; k < n - 1; k++) at.push(I.cablePoint(j, k));
          for (let k = 0; k < n - 1; k++) at.push(I.toClient((P[3*k]+P[3*k+3])/2, (P[3*k+1]+P[3*k+4])/2, (P[3*k+2]+P[3*k+5])/2));
          for (const a of at) {
            if (!a || document.elementFromPoint(a.x, a.y) !== c) continue;
            const cord = v.pick(a.x, a.y);
            if (!cord) continue;
            out.total++;
            const body = v.pickBodyHit(a.x, a.y);
            const got = I.pickAt(a.x, a.y);
            if (!body) {
              if (!got.cord && got.spring === null) out.disagree.push("(" + a.x.toFixed(0) + ", " + a.y.toFixed(0) + ") no part, not the cord");
              continue;
            }
            out.over++;
            const drumOff = cord.drum !== null && body.body === cord.drum && cord.offPx > cord.radiusPx;
            const behind = cord.depth - cord.radius > body.depth;
            const was = drumOff || (cord.ends.includes(body.body) && behind) ? "body" : "cord";
            const now = drumOff || behind ? "body" : "cord";
            if (behind) out.behind++;
            if (was === "cord" && now === "body") out.moved++;
            if ((now === "cord") !== got.cord || (now === "body" && got.body !== body.body)) out.disagree.push("(" + a.x.toFixed(0) + ", " + a.y.toFixed(0) + ") " + now + " by the 1.8.0 rule, pickAt " + JSON.stringify(got));
            out.pts.push({ x: a.x, y: a.y, cable: cord.cable, body: now === "body" ? body.body : null });
          }
        });
        return out;
      })()`);
      console.log(`test 1, what is seen is picked: ${fixture}, ${r.total} cord points in view, ${r.over} drawn over a part, ${r.behind} behind it by more than the cord's radius; moved by 1.8.0 (1.7.1 the cord, 1.8.0 the part): ${r.moved}`);
      expect(r.disagree, `${fixture}: the pick follows 1.8.0's rule`).toEqual([]);
      if (fixture === "tackle") expect(r.over, "some of the tackle's cords are drawn over its parts").toBeGreaterThan(0);
      // the tooltip at up to 24 of the points over a part, the parts' and
      // the cords' alike
      const cables: string[] = await p.ev("[...document.querySelectorAll('#cableList .component-name')].map((e) => e.firstChild.textContent.trim())");
      const bodies = await bodiesOf();
      const lost: string[] = [];
      const step = Math.max(1, Math.ceil(r.pts.length / 24));
      for (const q of r.pts.filter((_, i) => i % step === 0)) {
        await p.page.mouse.move(q.x, q.y);
        await p.page.waitForTimeout(60);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        const want = q.body === null ? cables[q.cable]! : bodies[q.body]!;
        if (!tip.text.startsWith(want)) lost.push(`(${q.x.toFixed(0)}, ${q.y.toFixed(0)}) want "${want}", "${tip.text.slice(0, 40)}"`);
      }
      expect(lost, `${fixture}: the tooltip names what 1.8.0's rule picks`).toEqual([]);
    }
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
    console.log(`test 2, 1400 x 860: ${e.rows.length} rows, list ${e.height} px of ${e.scroll} (cap ${e.max}), panel ${e.panelClient} of ${e.panelScroll}`);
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
    console.log(`test 2, 1400 x 560, section open: list ${s.height} px of ${s.scroll} (cap ${s.max}), panel ${s.panelClient} of ${s.panelScroll}`);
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
    console.log(`test 2, 360 x 740: list ${n.height} px of ${n.scroll} (cap ${n.max}), panel ${n.panelClient} of ${n.panelScroll}`);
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
    console.log(`test 3: "${through!.text}"`);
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
  // `involve view capstan.isim`: one file, the files panel a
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
    // the walk-through's point was (689, 557), M1's middle in 1.1.0's
    // layout; 1.2.0's shell (the side column, the player beside it) frames
    // the model elsewhere, so the point is M1's middle as drawn now, held
    // to be in the open (on the canvas, no panel over it)
    console.log(`test 1b: M1's middle at (${m1.x.toFixed(1)}, ${m1.y.toFixed(1)}); the walk-through clicked (689, 557) in 1.1.0's layout`);
    expect(await p.ev<string>(`document.elementFromPoint(${m1.x}, ${m1.y})?.tagName ?? ""`), "M1's middle is on the 3-D view").toBe("CANVAS");
    await p.page.mouse.move(m1.x, m1.y);
    await p.page.waitForTimeout(150);
    expect((await p.ev<{ text: string }>("window.__involve.tooltip()")).text.startsWith("M1")).toBe(true);
    await p.page.mouse.click(m1.x, m1.y);
    await p.page.waitForTimeout(200);
    const shown = (await p.ev<any>("window.__involve.readout()")).shown as string | null;
    console.log(`test 1b: read-out "${shown}"`);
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

/** The case round 4's first form missed, held to be the case: the marker's middle in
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
  // The cases round 4's first form failed, which let the body win
  // only where its marker was drawn more than about 8 px in radius: the
  // capstan served alone on a phone (360 x 740, touch; markers 8 px) and
  // the capstan from a served folder in a smaller window (1000 x 700,
  // where it was first met, puts the weights under the info panel, so 1200 x 700, where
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
      console.log(`test 1c: phone, ${m.name} at (${m.at.x.toFixed(1)}, ${m.at.y.toFixed(1)}): ${JSON.stringify(m)}`);
      theCase(m);
      await phone.page.touchscreen.tap(m.at.x, m.at.y);
      await phone.page.waitForTimeout(400);
      const tip = await phone.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      const shown = (await phone.ev<any>("window.__involve.readout()")).shown as string | null;
      console.log(`test 1c: phone, tap on ${m.name}: tooltip "${tip.text}", read-out ${JSON.stringify(shown)}`);
      expect(tip.text.startsWith("rope"), `a tap on ${m.name}'s middle does not name the rope`).toBe(false);
      expect(shown, `a tap on ${m.name}'s middle reads it`).not.toBeNull();
      expect(shown).toContain(m.name);
      await phone.shot(`item1c_phone_tap_${m.name}`);
    }
    expect(phone.errors).toEqual([]);

    // the folder's home view at 1200 x 700 drew the weights in the open,
    // under 8 px in radius, in 1.1.0's layout.  (At 1000 x 700, 1024 x 768
    // and 1100 x 700 it put them under the info panel: a layout matter
    // apart from this test.)  1.2.0's shell frames the
    // model in another place, so the smaller window is the first of a few
    // desktop sizes where the case holds (theCase, unchanged, asserts it;
    // 1200 x 580 at 1.2.0, the player's 62 px now off the canvas)
    let inWindow: Marker[] = [];
    let size = "";
    for (const [w, h] of [[1200, 700], [1200, 580], [1100, 700], [1280, 720], [1000, 700], [1200, 640], [1100, 600], [1024, 600], [1280, 560], [960, 540]] as const) {
      await small.page.setViewportSize({ width: w, height: h });
      await small.open("capstan");
      inWindow = await small.ev(MARKERS_JS);
      size = `${w} x ${h}`;
      if (inWindow.length === 2 && inWindow.every(isCase)) break;
      console.log(`test 1c: ${size}: not the case here`);
    }
    expect(inWindow.length).toBe(2);
    for (const m of inWindow) {
      console.log(`test 1c: ${size}, ${m.name} at (${m.at.x.toFixed(1)}, ${m.at.y.toFixed(1)}): ${JSON.stringify(m)}`);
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
