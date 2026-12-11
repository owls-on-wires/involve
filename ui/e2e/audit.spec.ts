// The UI audit's findings (rung N.6, 1.1.0; the audit's report, not kept),
// each held here to what the audit saw go wrong, in the app as it runs:
// the test that would have caught it.  Named by the finding (B- a bug,
// U- usability, P- performance), so the record's table of findings can
// point at its test.  Logic the findings needed is unit-tested beside its
// module (address, camera, clock, info, keys, layout, retry .test.ts);
// here is what only the page shows: keys reaching a control, a narrow
// window's panels, the camera's framing, a failure and its recovery.
//
// The root is the general-mechanism fixture run by the suite
// (relay.isim), the shipped faults example run likewise (its events),
// and the reference set's mk2 cycle when present (its frames come in many
// chunks: a gap and a scrub ahead of the stream).  A failing or slow
// server is the browser's: requests are held, refused or failed by
// Playwright's routing, so nothing needs stopping.  Screenshots go to
// out/e2e/audit/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, SAMPLE_ROOT, startServer, type Server, shoot, showView } from "./support";
import { HAIRLINE_PX } from "../src/camera";

const SHOTS = path.join(OUT, "audit");
const RELAY = "0/relay.isim";
const FAULTS = "0/faults.isim";
// a run whose detail levels draw differently (relay's meshes are all under
// the coarser caps, so since round 3 of the closing walk-through its menu
// offers the full level alone): tackle's coarsest draws fewer faces
const TACKLE = "0/tackle.isim";
const MK2 = "1/mk2_cycle/trajectory.npz";
const mk2 = fs.existsSync(path.join(SAMPLE_ROOT, "mk2_cycle", "trajectory.npz"));
/** A pixel is a cord's when it differs from the cords-hidden picture by
 *  more than this (RGB summed, 0..765). */
const DIFF = 30;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-audit-"));
  fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", "relay.iscene"), path.join(tmp, "relay.iscene"));
  fs.copyFileSync(path.join(REPO, "examples", "faults.iscene"), path.join(tmp, "faults.iscene"));
  fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", "tackle.iscene"), path.join(tmp, "tackle.iscene"));
  for (const n of ["relay", "faults", "tackle"]) execFileSync(BINARY, ["run", path.join(tmp, `${n}.iscene`)], { stdio: "ignore" });
  server = await startServer(mk2 ? [tmp, SAMPLE_ROOT] : [tmp]);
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
  /** Opens an address (`?run=..&frame=..` or anything) and waits for the
   *  run to be shown (or its error page). */
  async goto(query: string, ready = true): Promise<any> {
    await this.page.goto(`${server.url}${query}`);
    return this.settle(ready);
  }
  async settle(ready = true): Promise<any> {
    await this.page.waitForFunction(
      ready
        ? "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()"
        : "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.frames > 0; })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.drawn();
    return this.state();
  }
  open(id: string, frame = 0, ready = true): Promise<any> {
    return this.goto(`?run=${encodeURIComponent(id)}&frame=${frame}`, ready);
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  drawn(): Promise<void> {
    return this.page.waitForTimeout(350);
  }
  layout(): Promise<any> {
    return this.page.evaluate("window.__involve.layout()");
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  rect(sel: string): Promise<{ x: number; y: number; w: number; h: number } | null> {
    return this.page.evaluate((s) => {
      const e = document.querySelector(s) as HTMLElement | null;
      if (!e || e.hidden || getComputedStyle(e).display === "none") return null;
      const r = e.getBoundingClientRect();
      return { x: r.left, y: r.top, w: r.width, h: r.height };
    }, sel);
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

const overlap = (a: any, b: any): number => {
  const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x);
  const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
  return w > 0 && h > 0 ? w * h : 0;
};

// ---- bugs ------------------------------------------------------------------------

test("B-1: a garbled or fractional frame in the address opens the run", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    for (const [raw, want] of [
      ["abc", 0],
      ["12.7", 13],
      ["", 0],
      ["-5", 0],
      ["99999", 260],
    ] as const) {
      const s = await p.goto(`?run=${encodeURIComponent(RELAY)}&frame=${raw}`);
      expect(s.error, raw).toBeNull();
      expect(s.frame, `frame=${raw}`).toBe(want);
      expect(new URL(p.page.url()).searchParams.get("frame"), `the address after frame=${raw}`).toBe(String(want));
    }
    await p.shot("B1_frame_abc");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-2, U-5: keys go to the focused control, the timeline's elsewhere", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 100);
    const frame = async (): Promise<number> => (await p.state()).frame;
    // a slider takes its arrows (the View shown: rung M.1)
    await showView(p.page, "controls");
    await p.page.focus("#thickness");
    await p.page.keyboard.press("ArrowRight");
    expect(await p.page.inputValue("#thickness")).toBe("1.5");
    expect(await frame()).toBe(100);
    // a body's opacity slider (the Bodies view shown)
    await showView(p.page, "bodies");
    const op = p.page.locator("#bodyList .component-opacity").first();
    // P-3: each needsUpdate on a material bumps its version and makes
    // three re-pick (on a cache miss, compile) its shader program at the
    // next draw; before the fix every step of the slider did it.  Now only
    // a step that turns the body see-through or opaque may.  The steps are
    // made in one script task, so no frame is drawn between them: three
    // itself bumps a see-through two-sided material twice a draw (its
    // back-then-front passes), which a step-by-step count would mistake
    // for the slider's
    const bumps: number[] = await p.page.evaluate(() => {
      const el = document.querySelector<HTMLInputElement>("#bodyList .component-opacity")!;
      const m = (window as any).__involve.viewer.bodies[0].material;
      const out: number[] = [];
      for (const v of [0.95, 0.9, 0.85, 0.6, 0.3, 0.05, 0.5, 1, 1, 0.9]) {
        const before = m.version;
        el.value = String(v);
        el.dispatchEvent(new Event("input"));
        out.push(m.version - before);
      }
      return out;
    });
    expect(bumps, "a rebuild only on 1 -> 0.95, 0.5 -> 1 and 1 -> 0.9").toEqual([1, 0, 0, 0, 0, 0, 0, 1, 0, 1]);
    // and no new program from moving within see-through, once drawn
    await p.drawn();
    const programs: number = await p.page.evaluate("window.__involve.viewer.renderer.info.programs.length");
    await p.page.evaluate(() => {
      const el = document.querySelector<HTMLInputElement>("#bodyList .component-opacity")!;
      el.value = "0.3";
      el.dispatchEvent(new Event("input"));
    });
    await p.drawn();
    expect(await p.page.evaluate("window.__involve.viewer.renderer.info.programs.length"), "no new shader program").toBe(programs);
    // the slider by key, back to opaque
    await p.page.evaluate(() => {
      const el = document.querySelector<HTMLInputElement>("#bodyList .component-opacity")!;
      el.value = "1";
      el.dispatchEvent(new Event("input"));
    });
    await op.focus();
    await p.page.keyboard.press("ArrowLeft");
    expect(Number(await op.inputValue())).toBeCloseTo(0.95, 9);
    expect(await frame()).toBe(100);
    await p.page.keyboard.press("End");
    expect(Number(await op.inputValue())).toBe(1);
    expect(await frame()).toBe(100);
    // the section's turn (no number box: the keyboard is its only way)
    await p.page.evaluate("window.__involve.setSection({ mode: 'contains' })");
    await showView(p.page, "controls");
    await p.page.focus("#clipAngle");
    await p.page.keyboard.press("ArrowRight");
    expect(await p.page.inputValue("#clipAngle")).toBe("1");
    expect(await frame()).toBe(100);
    // a checkbox takes Space: a body hidden, nothing played
    await showView(p.page, "bodies");
    const box = p.page.locator("#bodyList input[type=checkbox]").nth(1);
    await box.focus();
    await p.page.keyboard.press(" ");
    expect(await box.isChecked()).toBe(false);
    expect((await p.state()).playing).toBe(false);
    expect(await p.page.evaluate("window.__involve.viewer.bodies[1].visible")).toBe(false);
    // a button takes Space: Reset view pressed, nothing played
    await p.page.evaluate("window.__involve.lookFrom([1, -1, 1], [0, 0, 0])");
    await showView(p.page, "controls");
    await p.page.focus("#home");
    await p.page.keyboard.press(" ");
    expect((await p.state()).playing).toBe(false);
    expect(await p.page.evaluate("window.__involve.viewer.cameraTouched")).toBe(false);
    // an arrow on a button still steps (the button has no use for it)
    await p.page.keyboard.press("ArrowRight");
    expect(await frame()).toBe(101);
    // with the focus on the page: the timeline's keys, as before
    await p.page.evaluate("document.activeElement.blur()");
    await p.page.keyboard.press("Shift+ArrowLeft");
    expect(await frame()).toBe(91);
    await p.page.keyboard.press("End");
    expect(await frame()).toBe(260);
    await p.page.keyboard.press("Home");
    expect(await frame()).toBe(0);
    await p.page.keyboard.press(" ");
    expect((await p.state()).playing).toBe(true);
    await p.page.keyboard.press(" ");
    expect((await p.state()).playing).toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-3: after playback the clock says no frame is loading", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 50);
    await p.page.evaluate("window.__involve.setSpeed(0)");
    await p.page.evaluate("window.__involve.play()");
    await p.page.waitForTimeout(1200);
    await p.page.evaluate("window.__involve.pause()");
    await p.drawn();
    const s = await p.state();
    expect(s.frame).toBeGreaterThan(50);
    expect(s.want).toBe(s.frame);
    const clock = await p.page.locator("#clock").innerText();
    expect(clock).not.toContain("loading");
    expect(await p.rect("#wanthead")).toBeNull();
    await p.shot("B3_after_play");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-4, P-5: framing a run again frees the old grid; ten opens leave the GPU as they found it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    const g0 = (await p.page.evaluate("window.__involve.gpu()")).geometries;
    for (let k = 0; k < 10; k++) await p.page.evaluate("window.__involve.viewer.refit([])");
    await p.drawn();
    expect((await p.page.evaluate("window.__involve.gpu()")).geometries, "ten refits").toBe(g0);
    const counts: number[] = [];
    for (let k = 0; k < 10; k++) {
      for (const id of [FAULTS, RELAY]) {
        await p.page.evaluate((i) => (window as any).__involve.openRun(i, 0, "user"), id);
        await p.settle();
      }
      counts.push((await p.page.evaluate("window.__involve.gpu()")).geometries);
    }
    console.log(`B-4: GPU geometries after each of ten open cycles: ${counts.join(" ")}`);
    expect(Math.max(...counts) - Math.min(...counts), "no growth over ten cycles").toBe(0);
    // rung M.5, the audit's A-3: the same ten cycles with a body chosen and
    // an event chosen in each run before the next is opened (a box round
    // each), so a box a cleared run kept is counted
    const boxed: number[] = [];
    for (let k = 0; k < 10; k++) {
      for (const id of [FAULTS, RELAY]) {
        await p.page.evaluate((i) => (window as any).__involve.openRun(i, 0, "user"), id);
        await p.settle();
        await p.page.evaluate("window.__involve.select(1)");
        if (id === FAULTS) await p.page.evaluate("document.querySelector('#eventMarks button').click()");
        await p.settle();
        expect(await p.page.evaluate("window.__involve.viewer.marksDrawn().selection !== null"), "a body boxed").toBe(true);
      }
      boxed.push((await p.page.evaluate("window.__involve.gpu()")).geometries);
    }
    console.log(`A-3: GPU geometries after each of ten cycles with a body and an event boxed: ${boxed.join(" ")}`);
    expect(Math.max(...boxed) - Math.min(...boxed), "no growth over ten cycles with boxes drawn").toBe(0);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-5: the tooltip is picked again when the camera moves", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 130);
    // a point of the drag cord away from the view's centre
    let at: { x: number; y: number } | null = null;
    for (let k = 0; k < 4 && !at; k++) {
      const q = await p.page.evaluate((k) => (window as any).__involve.cablePoint(1, k), k);
      const hit = q && (await p.page.evaluate(([x, y]) => (window as any).__involve.hover(x, y), [q.x, q.y]));
      if (hit) at = q;
    }
    expect(at, "a point on a cord").not.toBeNull();
    await p.page.mouse.move(at!.x, at!.y);
    await p.page.waitForFunction("!window.__involve.tooltip().hidden");
    // zoom out far with the wheel: the cord leaves the pointer
    for (let k = 0; k < 15; k++) await p.page.mouse.wheel(0, 400);
    await p.page.waitForTimeout(1500);
    const tip = await p.page.evaluate("window.__involve.tooltip()");
    const now = await p.page.evaluate(([x, y]) => (window as any).__involve.hover(x, y), [at!.x, at!.y]);
    // the tooltip shows what is under the pointer now: nothing, or another
    // place, never the stale one
    expect(tip.hidden).toBe(now === null);
    await p.shot("B5_after_zoom");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-6: an offset typed into the section's box is bounded to what there is to cut", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    await p.page.evaluate("window.__involve.setSection({ mode: 'normal', ref: 'world:2' })");
    const range: [number, number] = (await p.page.evaluate("window.__involve.section()")).range;
    await showView(p.page, "controls");
    for (const typed of ["1e9", "-1e9"]) {
      await p.page.fill("#clipOffsetMm", typed);
      await p.page.press("#clipOffsetMm", "Enter");
      await p.drawn();
      const s = await p.page.evaluate("window.__involve.section()");
      const span = range[1] - range[0];
      expect(Math.abs(s.settings.offset)).toBeLessThan(Math.max(Math.abs(range[0]), Math.abs(range[1])) + 0.05 * span);
      expect(s.controls.name).not.toContain("1000000000");
    }
    await p.shot("B6_offset_bounded");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-7: Try again opens a run at its own frame, not the last run's", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 31);
    let refuse = true;
    await p.page.route("**/api/run?run=0%2Ffaults.isim*", (r) => (refuse ? r.fulfill({ status: 503, body: '{"detail":"busy"}' }) : r.continue()));
    await p.page.evaluate((i) => (window as any).__involve.openRun(i, 0, "user"), FAULTS);
    await p.page.waitForFunction("window.__involve.state().error !== null");
    refuse = false;
    await p.page.click("#runErrorRetry");
    const s = await p.settle();
    expect(s.run).toBe(FAULTS);
    expect(s.error).toBeNull();
    expect(s.frame).toBe(0);
    // the console's one line for the refused request is the browser's
    expect(p.errors.filter((e) => !e.includes("503"))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-8, U-11: a detail level that does not come keeps what is drawn, says so, and the menu goes back", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // on tackle, whose levels the menu offers are the full one and the
    // coarsest ("2"); relay's are alike, so its menu offers one (round 3).
    // Since rung M.3 a level within a tenth of the faces of a finer one is
    // not offered (walk 6: the tackle's coarsest is 0.8 % under full), so
    // the summary is answered with a display level of 10,000 faces a body
    // (the server's is 50,000): then the coarsest (1,000 a body, 5,000 in
    // all against 12,536) is a level, the middle one (11,432) is not, and
    // the menu is again "0" and "2".  Only the summary's number is changed;
    // the meshes are the server's, decimated to the caps asked for.
    await p.page.route("**/api/run?*", async (r) => {
      const res = await r.fetch();
      const doc = await res.json();
      for (const b of doc.bodies) if (b.mesh && b.mesh.url) b.mesh.display_faces = 10000;
      await r.fulfill({ response: res, json: doc });
    });
    await p.open(TACKLE, 0);
    expect(await p.page.evaluate("[...document.querySelector('#detail').options].map((o) => o.value)")).toEqual(["0", "2"]);
    const faces0: number = (await p.page.evaluate("window.__involve.viewer.bodies.reduce((a, b) => a + b.faces, 0)"));
    // U-11: progress while the meshes come (each held a moment)
    await p.page.route("**/api/mesh?*faces=*", async (r) => {
      await new Promise((res) => setTimeout(res, 700));
      await r.continue();
    });
    await showView(p.page, "controls");
    await p.page.selectOption("#detail", "2");
    await p.page.waitForFunction("/meshes at .*: \\d+ of \\d+ in/.test(document.querySelector('#status').textContent)");
    const during = await p.page.locator("#status").innerText();
    console.log(`U-11: ${during}`);
    await p.shot("U11_progress");
    await p.page.waitForFunction("window.__involve.state().ready");
    await p.drawn();
    expect(await p.rect("#status")).toBeNull();
    await p.page.unroute("**/api/mesh?*faces=*");
    // back to the full level, drawn
    await p.page.selectOption("#detail", "0");
    await p.page.waitForFunction("window.__involve.state().ready");
    await p.drawn();
    // B-8: the coarsest refused for every mesh (a 500: not asked again)
    await p.page.route("**/api/mesh?*faces=*", (r) => r.fulfill({ status: 500, body: '{"detail":"no"}' }));
    const before: number = await p.page.evaluate("window.__involve.viewer.bodies.reduce((a, b) => a + b.faces, 0)");
    await p.page.selectOption("#detail", "2");
    await p.page.waitForFunction("window.__involve.state().ready");
    await p.drawn();
    const msg = await p.page.locator("#status").innerText();
    console.log(`B-8: ${msg}`);
    expect(msg).toContain("not loaded at");
    expect(msg).toContain("drawn as before");
    expect(await p.page.inputValue("#detail"), "the menu shows the level drawn").toBe("0");
    expect(await p.page.locator("#bodyList .component-item.mesh-failed").count()).toBeGreaterThan(0);
    expect(await p.page.evaluate("window.__involve.viewer.bodies.reduce((a, b) => a + b.faces, 0)")).toBe(before);
    expect(faces0).toBeGreaterThan(0);
    await p.shot("B8_detail_failed");
    expect(p.errors.filter((e) => !e.includes("500"))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-9: the info panel counts what is shown", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    const nb: number = await p.page.evaluate("window.__involve.viewer.bodies.length");
    for (let i = 0; i < nb; i++) await p.page.evaluate((i) => (window as any).__involve.setBodyVisible(i, false), i);
    await showView(p.page, "bodies");
    for (const b of await p.page.locator("#cableList input[type=checkbox]").all()) await b.uncheck();
    await p.page.evaluate("window.__involve.seek(1)");
    await p.drawn();
    const info = await p.page.locator("#info").innerText();
    expect(info).toContain(`0 of ${nb} shown, 0 faces drawn`);
    expect(info).toMatch(/Cables: 3 \(0 of 3 shown\)/);
    await p.shot("B9_all_hidden");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-10: the status line stays inside the window, however long", async ({ browser }) => {
  for (const width of [1400, 360]) {
    const p = await Page.make(browser, { viewport: { width, height: 800 } });
    try {
      await p.open(RELAY, 0);
      await p.page.evaluate(() => {
        const s = document.querySelector("#status") as HTMLElement;
        s.hidden = false;
        s.classList.add("error");
        s.textContent = "frames 3928..4418: 503 Service Unavailable - ".repeat(6);
      });
      const r = (await p.rect("#status"))!;
      expect(r.y).toBeGreaterThanOrEqual(0);
      expect(r.x).toBeGreaterThanOrEqual(0);
      expect(r.x + r.w).toBeLessThanOrEqual(width);
      await p.shot(`B10_status_${width}`);
    } finally {
      await p.close();
    }
  }
});

test("B-11: the address follows playback", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    // a tenth of real time: the 1.3 s run takes 13 s
    await p.page.evaluate("window.__involve.setSpeed(1)");
    await p.page.evaluate("window.__involve.play()");
    await p.page.waitForTimeout(2600);
    const s = await p.state();
    const inAddress = Number(new URL(p.page.url()).searchParams.get("frame"));
    console.log(`B-11: playing at frame ${s.frame}, the address says ${inAddress}`);
    expect(s.playing).toBe(true);
    expect(inAddress).toBeGreaterThan(0);
    // written at most a second ago: within a second's frames of the frame shown
    const perSecond = (0.1 * 260) / 1.3; // the relay's frames a second at a tenth
    expect(s.frame - inAddress).toBeLessThanOrEqual(perSecond * 1.2);
    await p.page.evaluate("window.__involve.pause()");
    expect(Number(new URL(p.page.url()).searchParams.get("frame"))).toBe((await p.state()).frame);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("B-12: frames and a mesh that failed while the server was away are asked for again", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // a mesh refused as unavailable twice, then served: drawn, nothing left loading
    let meshFails = 2;
    await p.page.route("**/api/mesh?*", (r) => (meshFails-- > 0 ? r.fulfill({ status: 503, body: '{"detail":"stopped"}' }) : r.continue()));
    await p.open(RELAY, 0);
    await p.page.waitForFunction("document.querySelectorAll('#bodyList .mesh-failed').length === 0", undefined, { timeout: 20_000 });
    await p.page.waitForFunction("document.querySelector('#status').hidden", undefined, { timeout: 20_000 });
    expect((await p.state()).meshesPending).toBe(0);
    await p.page.unroute("**/api/mesh?*");
    if (mk2) {
      // mk2's frames: every chunk after the first fails twice, as a server
      // stopped mid-stream and started again would
      const tries = new Map<string, number>();
      await p.page.route("**/api/mesh?*", (r) => r.fulfill({ status: 404, body: '{"detail":"not needed here"}' }));
      await p.page.route("**/api/frames?*", (r) => {
        const start = new URL(r.request().url()).searchParams.get("start") ?? "0";
        const n = tries.get(start) ?? 0;
        tries.set(start, n + 1);
        return start !== "0" && n < 2 ? r.abort("connectionrefused") : r.continue();
      });
      await p.open(MK2, 0, false);
      await p.page.waitForFunction("window.__involve.state().complete", undefined, { timeout: 120_000 });
      await p.drawn();
      const s = await p.state();
      console.log(`B-12: mk2 complete after ${[...tries.values()].reduce((a, b) => a + b, 0)} frame requests for ${tries.size} chunks`);
      expect(s.loaded).toBe(s.frames);
      expect(tries.size).toBeGreaterThan(2);
      const status = await p.page.locator("#status").innerText();
      expect(status).not.toContain("frames");
    }
    await p.shot("B12_recovered");
  } finally {
    await p.close();
  }
});

// ---- usability -------------------------------------------------------------------

test("U-1, U-14: a narrow window folds the panels to strips; one opens at a time; nothing scrolls sideways", async ({ browser }) => {
  for (const [w, h] of [
    [360, 740],
    [420, 800],
    [700, 450],
    [950, 700],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(RELAY, 100);
      const lay = await p.layout();
      expect(lay.narrow, `${w} px is narrow`).toBe(true);
      expect(lay.panels).toEqual({ files: false, bodies: false, controls: false, settings: false });
      // no sideways scroll; the clock whole on screen
      expect(await p.page.evaluate("document.documentElement.scrollWidth")).toBeLessThanOrEqual(w);
      const clock = (await p.rect("#clock"))!;
      expect(clock.x).toBeGreaterThanOrEqual(0);
      expect(clock.x + clock.w).toBeLessThanOrEqual(w);
      expect(clock.y + clock.h).toBeLessThanOrEqual(h);
      expect(await p.page.locator("#clock").innerText()).toContain("frame 100");
      await p.shot(`U1_${w}_folded`);
      // each panel opens alone, in the one side column over the view,
      // covering neither the activity bar nor the player (M.1: the
      // column is the only place a panel opens)
      for (const id of ["bodies", "controls", "files"] as const) {
        await p.page.evaluate((i) => (window as any).__involve.togglePanel(i), id);
        await p.drawn();
        const l = await p.layout();
        expect(Object.values(l.panels).filter((x) => x).length, `${id} open alone`).toBe(1);
        const rs = (await Promise.all(["#activity", "#column", "#timeline"].map((s) => p.rect(s)))).filter((r) => r);
        expect(rs.length, `${id} open: bar, column and player all shown`).toBe(3);
        for (let i = 0; i < rs.length; i++) for (let j = i + 1; j < rs.length; j++) expect(overlap(rs[i], rs[j]), `${w} px, ${id} open: panels ${i} and ${j}`).toBe(0);
        expect(await p.page.evaluate("document.documentElement.scrollWidth")).toBeLessThanOrEqual(w);
        await p.shot(`U1_${w}_${id}_open`);
        if (id === "bodies") {
          // a body hidden and an opacity changed: reachable, not under anything
          for (const sel of ["#bodyList input[type=checkbox]", "#bodyList .component-opacity"]) {
            const r = (await p.rect(sel))!;
            const top = await p.page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.closest(".component-item") !== null, [r.x + r.w / 2, r.y + r.h / 2]);
            expect(top, `${w} px: ${sel} is on top`).toBe(true);
          }
          await p.page.locator("#bodyList input[type=checkbox]").nth(2).click();
          expect(await p.page.evaluate("window.__involve.viewer.bodies[2].visible")).toBe(false);
        }
      }
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

test("U-1: a trip through a narrow window gives the wide panel back, as it was", async ({ browser }) => {
  // seen by N.6a's verifier: the files panel open at 1400 px came back
  // folded after 600 px (the fold had overwritten its state).  M.1: one
  // panel at a time, so "as it was" is the one the column showed, or none
  const none = { files: false, bodies: false, controls: false, settings: false };
  const p = await Page.make(browser, { viewport: { width: 1400, height: 900 } });
  try {
    await p.open(RELAY, 0);
    const wide = (await p.layout()).panels;
    expect(Object.values(wide).filter((x) => x).length, "one panel open wide").toBe(1);
    await p.page.setViewportSize({ width: 600, height: 900 });
    await p.page.waitForFunction("window.__involve.layout().narrow === true");
    expect((await p.layout()).panels).toEqual(none);
    // a panel opened while narrow is not what comes back
    await p.page.evaluate("window.__involve.togglePanel('controls')");
    expect((await p.layout()).panels.controls).toBe(true);
    await p.page.setViewportSize({ width: 1400, height: 900 });
    await p.page.waitForFunction("window.__involve.layout().narrow === false");
    expect((await p.layout()).panels).toEqual(wide);
    expect(await p.page.locator("#column").isVisible()).toBe(true);
    // closed wide by its icon: closed again after the trip
    const open = (Object.keys(wide) as (keyof typeof wide)[]).find((k) => wide[k])!;
    await p.page.evaluate((i) => (window as any).__involve.togglePanel(i), open);
    expect((await p.layout()).panels).toEqual(none);
    await p.page.setViewportSize({ width: 600, height: 900 });
    await p.page.waitForFunction("window.__involve.layout().narrow === true");
    await p.page.setViewportSize({ width: 1400, height: 900 });
    await p.page.waitForFunction("window.__involve.layout().narrow === false");
    expect((await p.layout()).panels).toEqual(none);
    expect(await p.page.locator("#column").isVisible()).toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("U-2: the home view fits the model into the part of the window no panel covers", async ({ browser }) => {
  for (const [w, h] of [
    [1400, 900],
    [1280, 720],
    [420, 800],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(RELAY, 0);
      await p.page.evaluate("window.__involve.viewer.home()");
      await p.drawn();
      // the free part is in the canvas's own pixels, the points in the
      // page's: since M.1 the canvas starts right of the activity bar and
      // under the title, so the free part is moved onto the page
      const local = (await p.layout()).free;
      const view = (await p.page.locator("#view").boundingBox())!;
      const free = { x: view.x + local.x, y: view.y + local.y, w: local.w, h: local.h };
      const c = await p.page.evaluate("(() => { const c = window.__involve.viewer.framingCentre; return window.__involve.toClient(c[0], c[1], c[2]); })()");
      // the picture's centre is the free part's (whole pixels)
      expect(Math.abs(c.x - (free.x + free.w / 2)), `${w} px: centre x`).toBeLessThanOrEqual(1);
      expect(Math.abs(c.y - (free.y + free.h / 2)), `${w} px: centre y`).toBeLessThanOrEqual(1);
      // every body's mesh box, at its pose, inside the free part
      const corners: { x: number; y: number }[] = await p.page.evaluate(() => {
        const inv = (window as any).__involve;
        const out: { x: number; y: number }[] = [];
        for (const b of inv.viewer.bodies) {
          if (!b.mesh) continue;
          b.mesh.geometry.computeBoundingBox();
          const bb = b.mesh.geometry.boundingBox;
          b.object.updateMatrixWorld(true);
          const wm = inv.viewer.world.matrixWorld.clone().invert();
          for (let k = 0; k < 8; k++) {
            const v = bb.min.clone();
            if (k & 1) v.x = bb.max.x;
            if (k & 2) v.y = bb.max.y;
            if (k & 4) v.z = bb.max.z;
            v.applyMatrix4(b.mesh.matrixWorld).applyMatrix4(wm);
            out.push(inv.toClient(v.x, v.y, v.z));
          }
        }
        return out;
      });
      expect(corners.length).toBeGreaterThan(0);
      for (const q of corners) {
        expect(q.x, `${w} px`).toBeGreaterThanOrEqual(free.x - 1);
        expect(q.x).toBeLessThanOrEqual(free.x + free.w + 1);
        expect(q.y).toBeGreaterThanOrEqual(free.y - 1);
        expect(q.y).toBeLessThanOrEqual(free.y + free.h + 1);
      }
      await p.shot(`U2_home_${w}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

// U-3 (rung N.6a) promised a cord at least 3 px wide at the home view, by
// drawing its tube fatter than the cord; rung F.7 removed that floor (every
// tube at its true diameter, camera.ts cordRadius) and carries the colour
// with the hairline instead (HAIRLINE_PX wide, where the tube is under
// HAIRLINE_BELOW_PX on screen).  So U-3 now holds the hairline: at the home
// view each cord is drawn as it, and measures its width across, with the
// anti-aliasing allowed for: LineMaterial's smoothstep edge and the
// canvas's multisampling partly cover at most one pixel each side.
const AA_FRINGE_PX = 1;

test("U-3: at the home view a cord is drawn as the hairline, HAIRLINE_PX wide with its anti-aliasing", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 130);
    const nb: number = await p.page.evaluate("window.__involve.viewer.bodies.length");
    for (let i = 0; i < nb; i++) await p.page.evaluate((i) => (window as any).__involve.setBodyVisible(i, false), i);
    await p.page.evaluate("window.__involve.viewer.home()");
    await p.drawn();
    const snap = (name: string) =>
      p.page.evaluate((n) => {
        const c = document.querySelector("#view canvas") as HTMLCanvasElement;
        const o = document.createElement("canvas");
        o.width = c.width;
        o.height = c.height;
        const g = o.getContext("2d")!;
        g.drawImage(c, 0, 0);
        ((window as any).__snaps ??= {})[n] = g.getImageData(0, 0, c.width, c.height);
      }, name);
    await snap("with");
    await shoot(p.page, path.join(SHOTS, "U3_home_cords.png"));
    for (let j = 0; j < 3; j++) await p.page.evaluate((j) => (window as any).__involve.setCableVisible(j, false), j);
    await p.drawn();
    await snap("without");
    for (let j = 0; j < 3; j++) await p.page.evaluate((j) => (window as any).__involve.setCableVisible(j, true), j);
    // the hairline as the viewer lays it now (rung F.7): segments per cable
    const hair: { byCable: number[]; width: number } = await p.page.evaluate("window.__involve.hairlines()");
    // across each cord's first span at its middle: the pixels that differ
    const widths: number[] = [];
    const measured: number[] = [];
    for (let j = 0; j < 3; j++) {
      const a = await p.page.evaluate((j) => (window as any).__involve.cablePoint(j, 0), j);
      const b = await p.page.evaluate((j) => (window as any).__involve.cablePoint(j, 1), j);
      if (!a || !b || Math.hypot(b.x - a.x, b.y - a.y) < 20) continue;
      const wpx = await p.page.evaluate(
        ([a, b, diff]) => {
          const s = (window as any).__snaps;
          const A = s.with as ImageData;
          const B = s.without as ImageData;
          // the points are the page's, the snaps the canvas's own pixels
          // (since M.1 the canvas starts right of the activity bar, under
          // the title): moved onto the canvas
          const cv = document.querySelector("#view canvas")!.getBoundingClientRect();
          a = { x: a.x - cv.left, y: a.y - cv.top };
          b = { x: b.x - cv.left, y: b.y - cv.top };
          const L = Math.hypot(b.x - a.x, b.y - a.y);
          const nx = -(b.y - a.y) / L;
          const ny = (b.x - a.x) / L;
          let best = 0;
          // a few places along the middle of the span, the widest kept (a
          // place may pass behind another cord or the grid)
          for (const f of [0.4, 0.45, 0.5, 0.55, 0.6]) {
            const mx = a.x + f * (b.x - a.x);
            const my = a.y + f * (b.y - a.y);
            let n = 0;
            for (let k = -12; k <= 12; k++) {
              const x = Math.round(mx + k * nx);
              const y = Math.round(my + k * ny);
              const i = 4 * (y * A.width + x);
              const d = Math.abs(A.data[i]! - B.data[i]!) + Math.abs(A.data[i + 1]! - B.data[i + 1]!) + Math.abs(A.data[i + 2]! - B.data[i + 2]!);
              if (d > (diff as number)) n++;
            }
            best = Math.max(best, n);
          }
          return best;
        },
        [a, b, DIFF] as const,
      );
      widths.push(wpx);
      measured.push(j);
    }
    // the bounds in canvas pixels, from the constant: at least the whole
    // pixels a HAIRLINE_PX line covers (the cord is seen), at most the line
    // and a partly covered pixel each side (no tube drawn fatter than it)
    const dpr: number = await p.page.evaluate("window.devicePixelRatio");
    const lo = Math.max(1, Math.floor(HAIRLINE_PX * dpr));
    const hi = Math.ceil((HAIRLINE_PX + 2 * AA_FRINGE_PX) * dpr);
    console.log(`U-3: cords at the home view, pixels across: ${widths.join(", ")} (the hairline ${HAIRLINE_PX} px at ${dpr}x: ${lo} to ${hi}); hairline segments by cable ${hair.byCable.join(", ")}, width ${hair.width}`);
    expect(widths.length).toBeGreaterThan(0);
    expect(hair.width, "the hairline's width is HAIRLINE_PX").toBe(HAIRLINE_PX);
    for (const j of measured) expect(hair.byCable[j], `cable ${j} drawn as the hairline at the home view`).toBeGreaterThan(0);
    for (const x of widths) {
      expect(x).toBeGreaterThanOrEqual(lo);
      expect(x).toBeLessThanOrEqual(hi);
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("U-4: the 3-D view takes the focus and its keys move the camera; event items are buttons; every box is named; the focus ring shows", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(FAULTS, 0);
    const cam = () => p.page.evaluate("window.__involve.layout().zoom");
    const pos = () => p.page.evaluate("window.__involve.viewer.camera.position.toArray()");
    // U-4's cause was a canvas with tabIndex -1: a script can focus it, a
    // keyboard cannot.  So the view is reached the way a keyboard user
    // reaches it, by Tab presses from the top of the page, never by
    // page.focus (which focuses a tabIndex -1 element and so passed with
    // the bug in place)
    expect(await p.page.evaluate("document.querySelector('#view canvas').tabIndex")).toBeGreaterThanOrEqual(0);
    await p.page.evaluate("document.activeElement && document.activeElement.blur()");
    let presses = 0;
    for (; presses < 80; presses++) {
      if ((await p.page.evaluate("document.activeElement ? document.activeElement.tagName : ''")) === "CANVAS") break;
      await p.page.keyboard.press("Tab");
    }
    expect(await p.page.evaluate("document.activeElement.tagName"), "the 3-D view is in the Tab order").toBe("CANVAS");
    expect(presses).toBeGreaterThan(0);
    const p0: number[] = await pos();
    await p.page.keyboard.press("ArrowLeft");
    const p1: number[] = await pos();
    expect(Math.hypot(p1[0]! - p0[0]!, p1[1]! - p0[1]!, p1[2]! - p0[2]!)).toBeGreaterThan(1e-3);
    expect((await p.state()).frame, "an arrow on the view orbits, it does not step").toBe(0);
    const d0 = (await cam()).distance;
    await p.page.keyboard.press("+");
    // a tenth closer a press since rung M.2 (keys.ts, ZOOM_STEP; it was a
    // fifth, and this read "under 0.9"): the step itself, to 1e-9
    expect((await cam()).distance / d0).toBeCloseTo(0.9, 9);
    await p.page.keyboard.press("-");
    await p.page.keyboard.press("-");
    expect((await cam()).distance).toBeGreaterThan(d0 * 1.1);
    await p.page.keyboard.press("Shift+ArrowUp");
    // Space on the view still plays
    await p.page.keyboard.press(" ");
    expect((await p.state()).playing).toBe(true);
    await p.page.keyboard.press(" ");
    // the event list: buttons in the Tab order; Enter jumps (the View shown)
    await showView(p.page, "controls");
    await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length > 0");
    const ev = p.page.locator("#eventList .event-item").last();
    expect(await ev.evaluate((e) => e.tagName)).toBe("BUTTON");
    await ev.focus();
    await p.page.keyboard.press("Enter");
    await p.drawn();
    expect((await p.state()).frame).toBeGreaterThan(0);
    // every checkbox named by its body or cord
    const unnamed = await p.page.evaluate(() =>
      [...document.querySelectorAll<HTMLInputElement>("#bodyList input[type=checkbox], #cableList input[type=checkbox]")].filter((b) => !b.getAttribute("aria-label")).length,
    );
    expect(unnamed).toBe(0);
    const labels: string[] = await p.page.evaluate(() => [...document.querySelectorAll("#bodyList input[type=checkbox]")].map((b) => b.getAttribute("aria-label")!));
    expect(new Set(labels).size).toBe(labels.length);
    // the focus ring on an opacity slider reached by Tab (past the body's
    // name, a button since N.6's F-3, ringed the same; the Bodies view
    // shown for it, M.1's column showing one view at a time)
    await showView(p.page, "bodies");
    await p.page.locator("#bodyList input[type=checkbox]").first().focus();
    // rung AH.7: past the row's colour control (its swatch's colour input,
    // named by its body), the swatch ringed while it has the focus
    await p.page.keyboard.press("Tab");
    const pickRing = await p.page.evaluate(() => {
      const e = document.activeElement as HTMLElement;
      const s = getComputedStyle(e.parentElement!);
      return { cls: e.className, label: e.getAttribute("aria-label"), style: s.outlineStyle, width: s.outlineWidth };
    });
    expect(pickRing).toEqual({ cls: "component-pick", label: `colour of ${labels[0]!.replace(/^show /, "")} for this session`, style: "solid", width: "2px" });
    await p.page.keyboard.press("Tab");
    const nameRing = await p.page.evaluate(() => {
      const e = document.activeElement as HTMLElement;
      const s = getComputedStyle(e);
      return { cls: e.className, style: s.outlineStyle, width: s.outlineWidth };
    });
    expect(nameRing).toEqual({ cls: "component-name", style: "solid", width: "2px" });
    await p.page.keyboard.press("Tab");
    const style = await p.page.evaluate(() => {
      const e = document.activeElement as HTMLElement;
      const s = getComputedStyle(e);
      return { cls: e.className, style: s.outlineStyle, width: s.outlineWidth, colour: s.outlineColor };
    });
    expect(style.cls).toContain("component-opacity");
    expect(style.style).toBe("solid");
    expect(style.width).toBe("2px");
    expect(style.colour).toBe("rgb(106, 167, 255)");
    const r = (await p.rect(".component-opacity:focus"))!;
    const png = await p.page.screenshot({ path: path.join(SHOTS, "U4_opacity_focus.png"), clip: { x: r.x - 6, y: r.y - 8, width: r.w + 12, height: r.h + 16 } });
    expect(png.length).toBeGreaterThan(0);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("U-6: on a touch screen a tap on a cord shows what hover shows; controls are 32 px tall", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 820, height: 1180 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 });
  try {
    await p.open(RELAY, 130);
    expect(await p.page.evaluate("matchMedia('(pointer: coarse)').matches")).toBe(true);
    for (const sel of ["#play", "#first", "#speed"]) expect((await p.rect(sel))!.h, sel).toBeGreaterThanOrEqual(32);
    await p.page.evaluate("window.__involve.togglePanel('bodies')");
    await p.drawn();
    expect((await p.rect("#bodyList .component-opacity"))!.h).toBeGreaterThanOrEqual(32);
    await p.page.evaluate("window.__involve.togglePanel('bodies')");
    await p.drawn();
    let at: { x: number; y: number } | null = null;
    for (let j = 0; j < 3 && !at; j++)
      for (let k = 0; k < 3 && !at; k++) {
        const q = await p.page.evaluate(([j, k]) => (window as any).__involve.cablePoint(j, k), [j, k]);
        if (q && (await p.page.evaluate(([x, y]) => (window as any).__involve.hover(x, y), [q.x, q.y]))) {
          const top = await p.page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.tagName, [q.x, q.y]);
          if (top === "CANVAS") at = q;
        }
      }
    expect(at, "a cord's point on the canvas").not.toBeNull();
    await p.page.touchscreen.tap(at!.x, at!.y);
    await p.page.waitForFunction("!window.__involve.tooltip().hidden", undefined, { timeout: 5000 });
    const tip = await p.page.evaluate("window.__involve.tooltip()");
    console.log(`U-6: the tap shows "${tip.text}"`);
    expect(tip.text.length).toBeGreaterThan(0);
    // in the window, whole (it ran off the right edge before)
    const tr = (await p.rect("#tooltip"))!;
    expect(tr.x).toBeGreaterThanOrEqual(0);
    expect(tr.x + tr.w).toBeLessThanOrEqual(820);
    await p.shot("U6_tap_cord");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("U-7, U-19: Back and Forward move between the runs opened; reload keeps the run and the frame", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.page.goto("about:blank");
    await p.open(RELAY, 40);
    // the tree's item opens the run: a new history entry (the Files shown)
    await showView(p.page, "files");
    await p.page.locator("#tree [role=treeitem]", { hasText: /faults\s*isim/ }).first().click();
    let s = await p.settle();
    expect(s.run).toBe(FAULTS);
    await p.page.goBack();
    await p.page.waitForFunction((id) => (window as any).__involve.state().run === id, RELAY);
    s = await p.settle();
    expect(s.run).toBe(RELAY);
    expect(s.frame).toBe(40);
    await p.page.goForward();
    await p.page.waitForFunction((id) => (window as any).__involve.state().run === id, FAULTS);
    s = await p.settle();
    expect(s.run).toBe(FAULTS);
    await p.page.evaluate("window.__involve.seek(7)");
    await p.drawn();
    await p.page.reload();
    s = await p.settle();
    expect([s.run, s.frame]).toEqual([FAULTS, 7]);
    // two Backs leave the viewer for the page before it
    await p.page.goBack();
    await p.page.waitForFunction((id) => (window as any).__involve.state().run === id, RELAY);
    await p.settle();
    await p.page.goBack();
    await p.page.waitForURL("about:blank");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("U-8: the zoom is bounded both ways; the model never leaves the far plane", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    const z0 = (await p.layout()).zoom;
    await p.page.mouse.move(900, 400);
    for (let k = 0; k < 60; k++) await p.page.mouse.wheel(0, 2000);
    await p.page.waitForTimeout(1500);
    const out = (await p.layout()).zoom;
    expect(out.distance).toBeLessThanOrEqual(out.max * 1.0001);
    expect(out.far).toBeGreaterThan(out.max + 50);
    // something is still drawn: the model, a few pixels
    await p.shot("U8_zoomed_out");
    for (let k = 0; k < 250; k++) await p.page.mouse.wheel(0, -2000);
    await p.page.waitForTimeout(1500);
    const inn = (await p.layout()).zoom;
    expect(inn.distance).toBeGreaterThanOrEqual(inn.min * 0.9999);
    // the keys at the inner bound carry the target forward
    await p.page.focus("#view canvas");
    const t0: number[] = await p.page.evaluate("window.__involve.viewer.controls.target.toArray()");
    for (let k = 0; k < 5; k++) await p.page.keyboard.press("+");
    const t1: number[] = await p.page.evaluate("window.__involve.viewer.controls.target.toArray()");
    expect(Math.hypot(t1[0]! - t0[0]!, t1[1]! - t0[1]!, t1[2]! - t0[2]!)).toBeGreaterThan(0);
    console.log(`U-8: home ${z0.distance.toFixed(1)}, bounds ${inn.min} .. ${out.max.toFixed(0)}, far ${out.far}`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("U-10: the detail menu's words fit; the error page leaves no empty lists", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    // the menu is in the View (M.1: shown for it, one view at a time)
    await showView(p.page, "controls");
    const fit = await p.page.evaluate(() => {
      const s = document.querySelector("#detail") as HTMLSelectElement;
      const g = document.createElement("canvas").getContext("2d")!;
      g.font = getComputedStyle(s).font;
      const widest = Math.max(...[...s.options].map((o) => g.measureText(o.text).width));
      return { widest, room: s.clientWidth - 24, texts: [...s.options].map((o) => o.text) };
    });
    console.log(`U-10: the menu's levels ${fit.texts.join(" / ")}`);
    expect(fit.widest).toBeLessThanOrEqual(fit.room);
    await p.page.route("**/api/run?run=0%2Ffaults.isim*", (r) => r.fulfill({ status: 422, body: '{"detail":"refused"}' }));
    await p.page.evaluate((i) => (window as any).__involve.openRun(i, 0, "user"), FAULTS);
    await p.page.waitForFunction("window.__involve.state().error !== null");
    await p.drawn();
    expect(await p.rect("#components")).toBeNull();
    expect(await p.rect("#info")).toBeNull();
    await p.shot("U10_error_page");
    expect(p.errors.filter((e) => !e.includes("422"))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("U-12: an empty root says which root and what to put there", async ({ browser }) => {
  const empty = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-empty-"));
  const s = await startServer([empty]);
  const p = await Page.make(browser);
  try {
    await p.page.goto(s.url);
    await p.page.waitForFunction("!document.querySelector('#status').hidden");
    const text = await p.page.locator("#status").innerText();
    expect(text).toContain(fs.realpathSync(empty));
    expect(text).toContain(".isim");
    expect(text).toContain("Refresh");
    await p.shot("U12_empty_root");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
    await s.stop();
    fs.rmSync(empty, { recursive: true, force: true });
  }
});

test("U-17: a scrub ahead of the loaded frames shows where it went", async ({ browser }) => {
  test.skip(!mk2, "mk2_cycle not in the reference set");
  const p = await Page.make(browser);
  try {
    let hold = true;
    await p.page.route("**/api/mesh?*", (r) => r.fulfill({ status: 404, body: '{"detail":"not needed here"}' }));
    await p.page.route("**/api/frames?*", async (r) => {
      const start = Number(new URL(r.request().url()).searchParams.get("start") ?? "0");
      while (hold && start > 0) await new Promise((res) => setTimeout(res, 100));
      await r.continue();
    });
    const st = await p.open(MK2, 0, false);
    const target = Math.round(0.9 * (st.frames - 1));
    const tr = (await p.rect("#track"))!;
    await p.page.mouse.click(tr.x + 0.9 * tr.w, tr.y + tr.h / 2);
    await p.drawn();
    const s = await p.state();
    expect(s.frame).toBe(0);
    expect(Math.abs(s.want - target)).toBeLessThanOrEqual(2);
    const wh = (await p.rect("#wanthead"))!;
    expect(Math.abs(wh.x - (tr.x + 0.9 * tr.w))).toBeLessThanOrEqual(4);
    expect(await p.page.locator("#clock").innerText()).toContain(`going to frame ${s.want}`);
    await p.shot("U17_scrub_ahead");
    hold = false;
    await p.page.waitForFunction(`window.__involve.state().frame === ${s.want}`, undefined, { timeout: 60_000 });
    expect(await p.rect("#wanthead")).toBeNull();
  } finally {
    await p.close();
  }
});
