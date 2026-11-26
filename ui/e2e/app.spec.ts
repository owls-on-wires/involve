// The web app end to end, in headless Chromium, against the binary's
// `involve serve` (it carries this app, built in): the sample runs of the
// reference set (reference/V/runs) plus a temporary root holding one
// fixture run.  For each sample run: screenshots at the first, middle and
// last frame into out/e2e/ (git-ignored), the bodies' poses or the cords'
// points differ between them, the cable colours change, and the console
// stays clean.  Then: events on the timeline jump to their frame; the
// bodies see-through and cut, a cord hovered; playback starts while later
// chunks are still streaming (the download throttled); and a frame-rate
// measurement of the largest run, written to out/e2e/e2e.json.
//
// The temporary root holds one fixture run: the capstan sample copied
// with an events.csv written here (three events at a quarter, half and
// three quarters of its duration) - the samples' own runs recorded none,
// and the timeline's markers need some.  It is a test fixture, named so.
// Beside it, a scene alone: the capstan's scene and mesh without a run,
// its fixed body's `com` removed (a scene may leave a fixed body's com
// out; the server then sends null, which the app once could not draw).
// And an unreadable run (rung V.5): the capstan's folder with its
// trajectory.npz replaced by bytes that are not a zip, which the app must
// show as its error page - the server's 422 detail naming the file, what
// it means, a retry - not a blank view.
import { test, expect, type Browser, type BrowserContext, type Page as PwPage } from "@playwright/test";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import {
  Npz,
  OUT,
  SAMPLE_NAMES,
  SAMPLE_ROOT,
  g6,
  missing,
  sampleId,
  samplesPresent,
  searchsorted,
  showView,
  startServer,
  type Server,
  shoot,
} from "./support";

/** r4's meshes are decimated on first request (cold cache: minutes). */
const LOAD_TIMEOUT_MS = 600_000;
/** The frame-rate measurement's window (s). */
const FPS_SECONDS = 4.0;
/** The download speed for the streaming check: slow enough that a run of
 *  several chunks takes seconds to arrive, so playback is seen to start first. */
const THROTTLE_BYTES_PER_S = 100_000;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
let eventTimes: number[] = [];
const FIXTURE_ID = "1/capstan-events-fixture/trajectory.npz";

test.beforeAll(async () => {
  test.skip(missing() !== null, missing() ?? "");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-"));
  // tmp/capstan-events-fixture: the capstan sample with three events
  const dst = path.join(tmp, "capstan-events-fixture");
  fs.cpSync(path.join(SAMPLE_ROOT, "capstan"), dst, { recursive: true });
  const t = new Npz(path.join(dst, "trajectory.npz")).num("t");
  const t0 = t[0] as number;
  const t1 = t[t.length - 1] as number;
  eventTimes = [0.25, 0.5, 0.75].map((f) => t0 + f * (t1 - t0));
  const rows = ["time,kind,where,value", ...eventTimes.map((s, k) => `${g6(s)},test_fixture_event,cable,n=${k}`)];
  fs.writeFileSync(path.join(dst, "events.csv"), rows.join("\r\n") + "\r\n");
  // tmp/scene-alone-fixture: the capstan's scene alone, no com on its fixed body
  const alone = path.join(tmp, "scene-alone-fixture");
  fs.mkdirSync(alone);
  const sc = JSON.parse(fs.readFileSync(path.join(SAMPLE_ROOT, "capstan", "capstan.json"), "utf8"));
  for (const b of sc.bodies) if (b.kind === "fixed") delete b.com;
  fs.writeFileSync(path.join(alone, "scene.json"), JSON.stringify(sc, null, 1));
  for (const b of sc.bodies) if (b.mesh) fs.copyFileSync(path.join(SAMPLE_ROOT, "capstan", b.mesh), path.join(alone, b.mesh));
  // tmp/unreadable-fixture: the capstan run, its trajectory not a zip
  const bad = path.join(tmp, "unreadable-fixture");
  fs.cpSync(path.join(SAMPLE_ROOT, "capstan"), bad, { recursive: true });
  fs.writeFileSync(path.join(bad, "trajectory.npz"), "this is not a zip: an e2e fixture\n");
  server = await startServer([SAMPLE_ROOT, tmp]);
  fs.mkdirSync(OUT, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

/** A page with its console watched: every error and page error kept. */
class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 900 } });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(runId: string, frame = 0): Promise<void> {
    await this.page.goto(`${server.url}?run=${runId}&frame=${frame}`);
    await this.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.ready && s.complete; })()",
      undefined,
      { timeout: LOAD_TIMEOUT_MS },
    );
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  digest(): Promise<any> {
    return this.page.evaluate("window.__involve.digest()");
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(300); // two animation frames and then some: drawn
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

function maxAbsDiff(a: number[], b: number[]): number {
  let m = 0;
  for (let i = 0; i < Math.min(a.length, b.length); i++) m = Math.max(m, Math.abs((a[i] as number) - (b[i] as number)));
  return m;
}

function flat(v: unknown): number[] {
  return Array.isArray(v) ? v.flatMap(flat) : [Number(v)];
}

function largest(): string {
  return samplesPresent().reduce((a, b) =>
    fs.statSync(path.join(SAMPLE_ROOT, b, "trajectory.npz")).size > fs.statSync(path.join(SAMPLE_ROOT, a, "trajectory.npz")).size ? b : a,
  );
}

for (const name of SAMPLE_NAMES) {
  test(`sample run plays: ${name}`, async ({ browser }) => {
    test.skip(!samplesPresent().includes(name), `sample ${name} not in the reference set`);
    const p = await Page.make(browser);
    try {
      await p.open(sampleId(name));
      const n: number = (await p.state()).frames;
      expect(n).toBeGreaterThan(2);
      const shots: Record<string, any> = {};
      for (const [label, i] of [
        ["start", 0],
        ["middle", Math.floor(n / 2)],
        ["end", n - 1],
      ] as const) {
        await p.seek(i);
        shots[label] = await p.digest();
        await shoot(p.page, path.join(OUT, `${name}_${label}_f${i}.png`));
      }
      const { start: a, middle: b, end: c } = shots;
      expect(a.segments).toBeGreaterThan(0);
      const moved = (u: any, v: any) => maxAbsDiff(flat(u.X), flat(v.X)) > 1e-6 || Math.abs(u.pointSum - v.pointSum) > 1e-6;
      expect(moved(a, b) && moved(b, c), "nothing moved between start, middle and end").toBe(true);
      const recoloured = (u: any, v: any) => maxAbsDiff(flat(u.colourSum), flat(v.colourSum)) > 1e-3;
      expect(recoloured(a, b) || recoloured(b, c), "the cable colours never changed").toBe(true);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("a scene alone draws its bodies", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.page.goto(`${server.url}?run=${encodeURIComponent("1/scene-alone-fixture/scene.json")}`);
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.ready; })()", undefined, {
      timeout: 60_000, // one small mesh: seconds; the app that failed on a null com never got ready
    });
    const s = await p.state();
    expect(s.frames).toBe(0);
    expect(s.meshesPending).toBe(0);
    await shoot(p.page, path.join(OUT, "scene-alone-fixture.png"));
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("an unreadable run shows the error page", async ({ browser }) => {
  const p = await Page.make(browser);
  const id = "1/unreadable-fixture/trajectory.npz";
  try {
    await p.page.goto(`${server.url}?run=${encodeURIComponent(id)}`);
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.error; })()", undefined, {
      timeout: 60_000,
    });
    const page = p.page.locator("#runError");
    await expect(page).toBeVisible();
    await expect(page.locator("h2")).toHaveText("This run cannot be shown");
    await expect(page.locator("#runErrorRun")).toHaveText(id);
    // the server's own words: the status and the file named
    const detail = (await page.locator("#runErrorDetail").textContent()) ?? "";
    expect(detail).toMatch(/^422 /);
    expect(detail).toContain("unreadable-fixture/trajectory.npz");
    await expect(page.locator("#runErrorHint")).toContainText("refused it");
    await expect(p.page.locator("#status")).toBeHidden();
    await shoot(p.page, path.join(OUT, "unreadable-fixture.png"));
    // a retry asks again and shows the same page
    await page.locator("#runErrorRetry").click();
    await p.page.waitForFunction("(() => window.__involve.state().error !== null)()");
    await expect(page).toBeVisible();
    // another run hides it
    await p.open(sampleId("capstan"));
    await expect(page).toBeHidden();
    expect((await p.state()).error).toBeNull();
    // the console's only errors are Chromium's own line for each refused
    // fetch (the first load and the retry); the app logs a warning
    const refused = "Failed to load resource: the server responded with a status of 422 (Unprocessable Entity)";
    expect(p.errors).toEqual([refused, refused]);
  } finally {
    await p.close();
  }
});

test("events on the timeline", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(FIXTURE_ID);
    await p.page.waitForFunction("(() => window.__involve.state().events === 3)()");
    const marks = p.page.locator("#eventMarks button");
    expect(await marks.count()).toBe(3);
    const t = new Npz(path.join(SAMPLE_ROOT, "capstan", "trajectory.npz")).num("t");
    for (let k = 0; k < eventTimes.length; k++) {
      await marks.nth(k).click();
      const s = Number(g6(eventTimes[k] as number)); // as events.csv holds it
      const tol = 0.5 * 10 ** (Math.floor(Math.log10(Math.abs(s))) - 5);
      const want = searchsorted(t, s - tol); // the first frame at or after
      await p.page.waitForFunction(`(() => window.__involve.state().frame === ${want})()`);
    }
    await shoot(p.page, path.join(OUT, "events_fixture.png"));
    // the arrow keys step one frame
    const f0: number = (await p.state()).frame;
    await p.page.locator("#view canvas").click({ position: { x: 700, y: 300 } });
    await p.page.keyboard.press("ArrowRight");
    await p.page.waitForFunction(`(() => window.__involve.state().frame === ${f0 + 1})()`);
    await p.page.keyboard.press("ArrowLeft");
    await p.page.waitForFunction(`(() => window.__involve.state().frame === ${f0})()`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("section, opacity and hover", async ({ browser }) => {
  // the largest run at its middle frame: the bodies see-through and cut by
  // a plane containing the default axis (the slides' shared one: lengthwise
  // down a telescoping part; screenshot), then a cord hovered: the tooltip
  // names it and gives its tension at this frame
  const name = largest();
  const p = await Page.make(browser);
  try {
    await p.open(sampleId(name));
    const n: number = (await p.state()).frames;
    await p.seek(Math.floor(n / 2));
    // the View shown for its section, then the Bodies for the opacities
    // (rung M.1: one view in the column at a time)
    await showView(p.page, "controls");
    await p.page.selectOption("#clipMode", "contains");
    await showView(p.page, "bodies");
    const op = p.page.locator("#bodyList .component-opacity");
    const nb = await op.count();
    for (let i = 0; i < nb; i++) await op.nth(i).fill("0.35");
    await p.page.waitForTimeout(500);
    await shoot(p.page, path.join(OUT, `${name}_section_f${Math.floor(n / 2)}.png`));
    // hover the middle point of the most loaded cable
    const summary: any = await (await fetch(`${server.url}api/run?run=${encodeURIComponent(sampleId(name))}`)).json();
    let j = 0;
    summary.cables.forEach((c: any, k: number) => {
      if ((c.tension_max ?? 0) > (summary.cables[j].tension_max ?? 0)) j = k;
    });
    const m: number = summary.cables[j].points;
    // rung L.1: what is seen is what is picked, at any opacity above 0,
    // so a cord behind a part at 0.35 is the part's (the owner's ruling
    // 1); the bodies are hidden by their boxes to reach the cord, as a
    // user would.  1.7.1 named the cord through the parts at 0.35
    const shown = p.page.locator("#bodyList .component-item input[type=checkbox]");
    for (let i = 0; i < (await shown.count()); i++) await shown.nth(i).uncheck();
    await p.page.waitForTimeout(200);
    const pt: any = await p.page.evaluate(`window.__involve.cablePoint(${j}, ${Math.floor(m / 2)})`);
    await p.page.mouse.move(pt.x, pt.y);
    const tip = p.page.locator("#tooltip");
    await tip.waitFor({ state: "visible", timeout: 5000 });
    const text = await tip.innerText();
    expect(summary.cables.some((c: any) => text.includes(c.name)), text).toBe(true);
    expect(text.includes(" N") || text.includes("slack"), text).toBe(true);
    await shoot(p.page, path.join(OUT, `${name}_hover.png`));
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("plays while streaming", async ({ browser }) => {
  // throttled to THROTTLE_BYTES_PER_S: playback starts, and frames advance,
  // while later chunks are still on their way
  const chunks = async (n: string) => {
    const d: any = await (await fetch(`${server.url}api/run?run=${encodeURIComponent(sampleId(n))}`)).json();
    return Math.ceil(d.time.frames / d.frames.chunk_frames);
  };
  let name = samplesPresent()[0] as string;
  let most = 0;
  for (const n of samplesPresent()) {
    const c = await chunks(n);
    if (c > most) [name, most] = [n, c]; // the run that streams in the most chunks
  }
  expect(most, "no sample run spans three chunks").toBeGreaterThanOrEqual(3);
  const p = await Page.make(browser);
  try {
    const cdp = await p.ctx.newCDPSession(p.page);
    await cdp.send("Network.enable");
    await cdp.send("Network.emulateNetworkConditions", {
      offline: false,
      latency: 20,
      downloadThroughput: THROTTLE_BYTES_PER_S,
      uploadThroughput: THROTTLE_BYTES_PER_S,
    });
    await p.page.goto(`${server.url}?run=${sampleId(name)}&frame=0`);
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.loaded > 0; })()",
      undefined,
      { timeout: 120_000 },
    );
    // every frame, watched from inside the page each animation frame, until
    // playback has moved on a few frames
    const s: any = await p.page.evaluate(`new Promise((resolve) => {
      window.__involve.setSpeed(5); window.__involve.play();
      const tick = () => { const s = window.__involve.state();
        if (s.frame > 3) resolve(s); else requestAnimationFrame(tick); };
      requestAnimationFrame(tick); })`);
    expect(s.loaded, `all ${s.frames} frames were in before playback was seen`).toBeLessThan(s.frames);
    expect(await p.page.locator("#loaded div").count()).toBeGreaterThanOrEqual(1);
    await shoot(p.page, path.join(OUT, `${name}_streaming.png`));
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("frame rate", async ({ browser }) => {
  // playback at one frame per refresh over the largest sample run, at each
  // mesh detail level: the drawn frames per second and the JavaScript time
  // per frame, written to out/e2e/e2e.json with the machine's load (a
  // software renderer shares the CPU with whatever else is running)
  const name = largest();
  const p = await Page.make(browser);
  const out: any = { run: name, loadavg_1min: os.loadavg()[0], cpus: os.cpus().length, renderer: null, levels: [] };
  try {
    await p.open(sampleId(name));
    out.renderer = await p.page.evaluate(`(() => { const gl = document.querySelector('#view canvas').getContext('webgl2');
      const e = gl.getExtension('WEBGL_debug_renderer_info');
      return e ? gl.getParameter(e.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER); })()`);
    // the levels the menu offers (since round 3 of the closing
    // walk-through, only those that draw differently)
    const levels: number[] = await p.page.evaluate("[...document.querySelector('#detail').options].map((o) => Number(o.value))");
    for (const level of levels) {
      await p.page.evaluate(`window.__involve.setDetail(${level})`);
      await p.page.waitForFunction("(() => window.__involve.state().ready)()", undefined, { timeout: LOAD_TIMEOUT_MS });
      out.levels.push(await measure(p, level));
      console.log(`frame rate, ${name}: ${JSON.stringify(out.levels[out.levels.length - 1])}`);
    }
    fs.writeFileSync(path.join(OUT, "e2e.json"), JSON.stringify(out, null, 1));
    expect(out.levels.every((r: any) => r.framesAdvanced > 0)).toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

async function measure(p: Page, level: number): Promise<any> {
  await p.page.evaluate("(() => { window.__involve.pause(); window.__involve.setSpeed(5); window.__involve.seek(0); })()");
  await p.page.waitForFunction("(() => window.__involve.state().frame === 0)()");
  await p.page.evaluate("window.__involve.play()");
  const res: any = await p.page.evaluate(
    (secs) =>
      new Promise((resolve) => {
        const inv = (window as any).__involve;
        const t0 = performance.now();
        const f0 = inv.state().frame;
        let n = 0;
        const tick = () => {
          n++;
          const dt = performance.now() - t0;
          if (dt < secs * 1000) requestAnimationFrame(tick);
          else {
            const s = inv.state();
            resolve({ seconds: dt / 1000, rafs: n, framesAdvanced: s.frame - f0, fps: (s.frame - f0) / (dt / 1000), jsMsPerFrame: s.renderMs, frames: s.frames });
          }
        };
        requestAnimationFrame(tick);
      }),
    FPS_SECONDS,
  );
  res.level = level;
  res.detail = await p.page.evaluate("document.querySelector('#detail').selectedOptions[0].textContent");
  res.cable_segments = (await p.digest()).segments;
  res.info = (await p.page.locator("#info").innerText()).split(/\s+/).join(" ");
  await shoot(p.page, path.join(OUT, `playing_detail${level}.png`));
  return res;
}
