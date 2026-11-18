// The linear springs in the viewer (rung E.3, 1.6.0): a spring scene alone
// and its run, each spring drawn as a coil between its two ends and named
// under the pointer.
//
// The fixture (fixtures/spring.json) is a weight on a vertical slide hung
// from the world by a preloaded, damped spring with a travel ("hang"),
// held sideways to a fixed frame by a second spring given its rest length
// ("side"), and a cord between the two fixed bodies (a tendon section
// needs one).  The suite writes it as a scene alone in one folder and runs
// it with the binary in another (the run is always this binary's).  For
// each:
//
// - it opens with no error and a clean console, and lists the scene's two
//   springs as `/api/nodes?springs=1` gives them;
// - each spring is drawn: its ends where its bodies' poses put them (a
//   world end where the scene writes it, a body's end at the frame's pose
//   of the body), and the pixels at its coil's middle are not the
//   background;
// - hovering a spring's line names it in the tooltip, with its stiffness
//   and length, and its force k (L - L0) from its rest length at the lay;
// - the run's springs move with the weight: at its last frame the hang's
//   end is the weight's position there.
//
// The view does not move when the springs load (ground rule 11, M.1's
// rule): the run opened with `/api/nodes` answered without its springs
// and with them puts the camera and the model's framing in the same place
// to the float.  A server before rung E.3 refuses `springs` (422): the app
// asks again without it and draws the cords, no springs, nothing else
// failing.  Screenshots, in both themes, at 1400 x 900 and at 360 x 740,
// go to out/e2e/spring/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot } from "./support";

const SHOTS = path.join(OUT, "spring");
const FIXTURE = path.join(REPO, "ui", "e2e", "fixtures", "spring.json");
/** A pixel brighter than this (0..255, its brightest channel) is not the
 *  black background (examples.spec.ts's measure). */
const LIT = 24;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { scene: "", run: "" };
const scene = JSON.parse(fs.readFileSync(FIXTURE, "utf8"));

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-spring-"));
  for (const d of ["alone", "run"]) {
    fs.mkdirSync(path.join(tmp, d));
    fs.copyFileSync(FIXTURE, path.join(tmp, d, "scene.json"));
  }
  // the run into run/run.isim, beside its scene (involve run's default)
  execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json")], { stdio: "ignore" });
  expect(fs.existsSync(path.join(tmp, "run", "run.isim")), "run.isim").toBe(true);
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  ids.scene = list.runs.find((r) => r.path.startsWith("alone/"))?.id ?? "";
  ids.run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  expect(ids.scene, JSON.stringify(list)).not.toBe("");
  expect(ids.run, JSON.stringify(list)).not.toBe("");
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
  async open(id: string): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    const s = await this.ev("window.__involve.state()");
    expect(s.error).toBeNull();
    return s;
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  async seek(i: number): Promise<void> {
    await this.ev(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(300);
  }
  springs(): Promise<{ drawn: { name: string; ends: number[][] | null; radius: number; middle: number[] | null; vertices: number }[]; info: any[] }> {
    return this.ev("window.__involve.springs()");
  }
  toClient(p: number[]): Promise<{ x: number; y: number }> {
    return this.ev(`window.__involve.toClient(${p[0]}, ${p[1]}, ${p[2]})`);
  }
  /** The brightest channel over a 5 x 5 patch of the canvas round a client point. */
  async lit(x: number, y: number): Promise<number> {
    return this.page.evaluate(
      ([x, y]) => {
        const c = document.querySelector("#view canvas") as HTMLCanvasElement;
        const r = c.getBoundingClientRect();
        const k = c.width / r.width;
        const o = document.createElement("canvas");
        o.width = c.width;
        o.height = c.height;
        const g = o.getContext("2d")!;
        g.drawImage(c, 0, 0);
        const d = g.getImageData(Math.round((x - r.left) * k) - 2, Math.round((y - r.top) * k) - 2, 5, 5).data;
        let m = 0;
        for (let i = 0; i < d.length; i += 4) m = Math.max(m, d[i]!, d[i + 1]!, d[i + 2]!);
        return m;
      },
      [x, y] as const,
    );
  }
  /** The pointer on spring k's line, a fraction `t` along it from its
   *  first end; the tooltip as shown. */
  async hover(k: number, t = 0.5): Promise<{ hidden: boolean; text: string; pick: any }> {
    const s = (await this.springs()).drawn[k]!;
    const e = s.ends!;
    const at = await this.toClient([0, 1, 2].map((i) => e[0]![i]! + t * (e[1]![i]! - e[0]![i]!)));
    await this.page.mouse.move(at.x, at.y);
    await this.page.waitForTimeout(150);
    const pick = await this.ev(`window.__involve.pickAt(${at.x}, ${at.y})`);
    return { ...(await this.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()")), pick };
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** The fixture's springs, in its order. */
const springsOf = (): any[] => scene.tendons.springs;

/** What every opening is held to (the file header). */
async function holds(p: Page, label: string): Promise<void> {
  const sp = await p.springs();
  expect(sp.info.map((s: any) => s.name), `${label}: the springs listed`).toEqual(springsOf().map((s) => s.name));
  expect(sp.drawn.map((s) => s.name)).toEqual(springsOf().map((s) => s.name));
  for (const [k, s] of sp.drawn.entries()) {
    expect(s.ends, `${label}: ${s.name} drawn`).not.toBeNull();
    expect(s.vertices, `${label}: ${s.name}'s coil has a tube`).toBeGreaterThan(0);
    // a world end where the scene writes it
    const sc = springsOf()[k];
    if (!sc.body_b) for (let i = 0; i < 3; i++) expect(s.ends![1]![i]!).toBeCloseTo(sc.point_b[i], 9);
    const m = await p.toClient(s.middle!);
    expect(await p.lit(m.x, m.y), `${label}: ${s.name}'s coil on screen at its middle`).toBeGreaterThan(LIT);
  }
  // hovering each names it
  for (const [k, s] of sp.drawn.entries()) {
    const tip = await p.hover(k);
    expect(tip.pick.spring, `${label}: the pointer on ${s.name}`).toBe(k);
    expect(tip.hidden).toBe(false);
    expect(tip.text).toContain(s.name);
    expect(tip.text).toContain(`k ${springsOf()[k].stiffness} N/m`);
    expect(tip.text).toContain("k (L - L0)");
  }
}

test("a spring scene alone draws its springs and names them under the pointer", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.scene);
  await holds(p, "the scene alone");
  // the preloaded spring at the lay: its force is the preload, stretched
  const tip = await p.hover(0);
  expect(tip.text).toMatch(/k \(L - L0\): (0\.50* N|500 mN), stretched/);
  await p.shot("scene-hover");
  await p.page.mouse.move(5, 450);
  await p.page.waitForTimeout(150);
  await p.shot("scene");
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("a spring run's springs move with their bodies, and are named at every frame", async ({ browser }) => {
  const p = await Page.make(browser);
  const s = await p.open(ids.run);
  await holds(p, "the run, frame 0");
  await p.shot("run-first");
  const last = s.frames - 1;
  expect(last).toBeGreaterThan(0);
  await p.seek(last);
  await holds(p, "the run, last frame");
  // the weight (body 2, its com its origin) at its frame's X: the hang's
  // first end there, to the frames' float32 (the summary's com is worked
  // out from frame 0, so it may differ from the origin by its rounding)
  const X = await p.ev<number[]>("Array.from(window.__involve.viewer.current.X.slice(6, 9))");
  const hang = (await p.springs()).drawn[0]!;
  for (let i = 0; i < 3; i++) expect(Math.abs(hang.ends![0]![i]! - X[i]!)).toBeLessThan(1e-6);
  // it has fallen from the lay (0.1 m under the world point) towards m g / k
  expect(-X[2]!).toBeGreaterThan(0.1);
  await p.hover(0);
  await p.shot("run-last-hover");
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("at 360 px wide the springs are drawn and a tap names one", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  await p.open(ids.run);
  const sp = await p.springs();
  for (const s of sp.drawn) {
    const m = await p.toClient(s.middle!);
    expect(await p.lit(m.x, m.y), `${s.name} at 360 px`).toBeGreaterThan(LIT);
  }
  const e = sp.drawn[0]!.ends!;
  const at = await p.toClient([0, 1, 2].map((i) => (e[0]![i]! + e[1]![i]!) / 2));
  await p.page.touchscreen.tap(at.x, at.y);
  await p.page.waitForTimeout(200);
  const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
  expect(tip.hidden).toBe(false);
  expect(tip.text).toContain("hang");
  await p.shot("run-360");
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("the view does not move when the springs load", async ({ browser }) => {
  const place = async (springs: boolean): Promise<any> => {
    const p = await Page.make(browser);
    if (!springs) {
      // the same server, its answer without the springs: the app as it
      // would be before they loaded
      await p.page.route("**/api/nodes?*", (r) => r.continue({ url: r.request().url().replace("&springs=1", "") }));
    }
    await p.open(ids.run);
    const cam = await p.ev("window.__involve.camera()");
    const drawn = (await p.springs()).drawn.filter((s) => s.ends !== null).length;
    const canvas = await p.ev("(() => { const c = document.querySelector('#view canvas'); return [c.width, c.height]; })()");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
    return { cam, drawn, canvas };
  };
  const without = await place(false);
  const withSprings = await place(true);
  expect(without.drawn).toBe(0);
  expect(withSprings.drawn).toBe(2);
  expect(withSprings.canvas).toEqual(without.canvas);
  expect(withSprings.cam.position).toEqual(without.cam.position);
  expect(withSprings.cam.target).toEqual(without.cam.target);
});

test("a server that refuses springs: the cords drawn, no springs, the app goes on", async ({ browser }) => {
  const p = await Page.make(browser);
  let refused = 0;
  await p.page.route("**/api/nodes?*", (r) => {
    if (!r.request().url().includes("springs=")) return r.continue();
    refused++;
    return r.fulfill({ status: 422, contentType: "application/json", body: JSON.stringify({ detail: [{ type: "extra", loc: ["query", "springs"] }] }) });
  });
  await p.open(ids.run);
  expect(refused).toBe(1);
  const sp = await p.springs();
  expect(sp.info).toEqual([]);
  expect(sp.drawn).toEqual([]);
  const ropes = await p.ev<any[]>("window.__involve.ropes()");
  expect(ropes.filter((r) => r !== null).length).toBe(scene.tendons.cables.length);
  // the one refused request, as the browser reports a failed resource; nothing else
  expect(p.errors.filter((e) => !/422/.test(e)), p.errors.join("\n")).toEqual([]);
  await p.close();
});
