// 1.7.0: the zoom that stalled and the pan that crawled, in the app as
// a user met them.
//
// 1. The wheel, scrolled in past the inner bound (the one set in 1.1.0: 1/200 of
//    the model), moves the camera on every notch: the vendored OrbitControls'
//    clamp moved it 0 there, and only the keys carried the target ahead.
// 2. After a deep zoom toward the pointer, a right-drag over a body keeps
//    the point it grabbed under the pointer: OrbitControls scaled a pan by
//    the target's distance, which the zooms had shrunk in front of the
//    part, so a long drag barely moved it.
// 3. After the same deep zoom, a middle-drag over a body (a dolly straight
//    ahead, toward the target) closes on the body's depth at the drag's
//    rate, the target kept: it closed on the target's distance, which the
//    zooms had shrunk, and crawled as the pan did.
//
// The arithmetic is held by src/camera.test.ts on the vendored controls
// themselves; this is the app's wiring (the hover's pick handed to the
// controls as the grab's depth).
import { test, expect, type Browser, type BrowserContext, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot } from "./support";

const SHOTS = path.join(OUT, "camera");
// the relay fixture (ui/e2e/fixtures/README.md): bodies large enough at
// the home view to point at, as view.spec's pivot tests do
const RELAY = "0/relay/relay.isim";

let server: Server;
let tmp: string;

test.describe.configure({ mode: "serial" });

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-camera-"));
  const dir = path.join(tmp, "relay");
  fs.mkdirSync(dir, { recursive: true });
  fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", "relay.iscene"), path.join(dir, "relay.iscene"));
  try {
    execFileSync(BINARY, ["run", path.join(dir, "relay.iscene")], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  expect(fs.existsSync(path.join(dir, "relay.isim")), "relay.isim written").toBe(true);
  server = await startServer([tmp]);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

type V3 = [number, number, number];
interface Pt {
  x: number;
  y: number;
}

class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 860 } });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(id: string): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=0`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(300);
    expect((await this.ev<any>("window.__involve.state()")).error).toBeNull();
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  /** The camera's place and its target (display units). */
  camera(): Promise<{ position: V3; target: V3 }> {
    return this.ev("({ position: window.__involve.viewer.camera.position.toArray(), target: window.__involve.viewer.controls.target.toArray() })");
  }
  /** The camera once its damping has died away (its change over 100 ms
   *  under a millionth of the distance). */
  async settled(): Promise<{ position: V3; target: V3 }> {
    let a = await this.camera();
    for (let k = 0; k < 60; k++) {
      await this.page.waitForTimeout(100);
      const b = await this.camera();
      const r = Math.hypot(...b.position.map((v, i) => v - b.target[i]!));
      if (Math.max(...[...b.position, ...b.target].map((v, i) => Math.abs(v - [...a.position, ...a.target][i]!))) < 1e-6 * r) return b;
      a = b;
    }
    return a;
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** Points of the free view, each with the body the pointer is on there
 *  (its hit's world point and depth) or null. */
async function viewHits(p: Page): Promise<{ x: number; y: number; hit: { body: number; depth: number; world: V3 } | null }[]> {
  return p.ev(`(() => {
    const c = document.querySelector("#view canvas");
    const r = c.getBoundingClientRect();
    const out = [];
    for (let y = r.top + 6; y < r.bottom - 6; y += 8)
      for (let x = r.left + 6; x < r.right - 6; x += 8)
        if (document.elementFromPoint(x, y) === c) out.push({ x, y, hit: window.__involve.viewer.pickBodyHit(x, y) });
    return out;
  })()`);
}

/** A point on a body's surface (a body under every point 8 px round it),
 *  the one nearest the view's centre: what a user points at. */
async function surfacePoint(p: Page): Promise<Pt> {
  const pts = await viewHits(p);
  const on = new Set(pts.filter((q) => q.hit !== null).map((q) => `${q.x},${q.y}`));
  const inner = pts.filter((q) => q.hit !== null && [[8, 0], [-8, 0], [0, 8], [0, -8]].every(([dx, dy]) => on.has(`${q.x + dx!},${q.y + dy!}`)));
  console.log(`the view's sample points: ${pts.length} points of the view, ${on.size} on a body, ${inner.length} inside one`);
  expect(inner.length, "points on a body's surface").toBeGreaterThan(0);
  const c = await p.ev<Pt>(`(() => { const r = document.querySelector("#view canvas").getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  inner.sort((a, b) => Math.hypot(a.x - c.x, a.y - c.y) - Math.hypot(b.x - c.x, b.y - c.y));
  return inner[0]!;
}

const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

test("1: the wheel scrolled in past the inner bound moves the camera on every notch", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY);
    const at = await surfacePoint(p);
    await p.page.mouse.move(at.x, at.y);
    const z0 = await p.ev<{ min: number; distance: number }>("window.__involve.layout().zoom");
    // in until the target's distance is on the inner bound (0.95 a notch:
    // from the home distance, some 120 notches)
    let n = 0;
    for (; n < 400; n++) {
      await p.page.mouse.wheel(0, -100);
      if (n % 20 === 19 && (await p.ev<number>("window.__involve.layout().zoom.distance")) <= z0.min * 1.0001) break;
    }
    const zb = await p.ev<{ min: number; distance: number }>("window.__involve.layout().zoom");
    console.log(`the wheel to the inner bound: the home distance ${z0.distance.toFixed(2)}, the inner bound ${zb.min} reached after ${n + 1} notches (distance ${zb.distance.toFixed(4)})`);
    expect(zb.distance).toBeLessThanOrEqual(zb.min * 1.0001);
    await p.shot("1_at_the_inner_bound");
    // 50 notches more: every one moves the camera, the distance on the bound
    const moves: number[] = [];
    for (let k = 0; k < 50; k++) {
      const a = await p.camera();
      await p.page.mouse.wheel(0, -100);
      await p.page.waitForTimeout(20);
      const b = await p.camera();
      moves.push(dist(a.position, b.position));
      const d = dist(b.position, b.target);
      expect(d, `notch ${k}: on the bound`).toBeGreaterThanOrEqual(zb.min * 0.9999);
    }
    const least = Math.min(...moves);
    console.log(`the wheel past the inner bound: 50 notches past the bound moved the camera ${moves.reduce((s, m) => s + m, 0).toFixed(4)} in all, at least ${least.toExponential(3)} a notch (the bound x 0.05: ${(zb.min * 0.05).toExponential(3)})`);
    // each notch at least the bound's step (min (1 - 0.95)), never 0
    expect(least).toBeGreaterThan(zb.min * 0.05 * 0.999);
    await p.shot("1_past_the_inner_bound");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("2: after a deep zoom a right-drag over a body keeps the grabbed point under the pointer", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY);
    // a user's way in: the wheel toward a point beside the model first
    // (the target closes on the camera, nothing under the pointer: the
    // original arithmetic), then toward a part
    const pts = await viewHits(p);
    const at0 = await surfacePoint(p);
    const empty = pts.find((q) => q.hit === null && pts.every((o) => o.hit === null || Math.hypot(o.x - q.x, o.y - q.y) > 60) && Math.hypot(q.x - at0.x, q.y - at0.y) < 400);
    expect(empty, "an empty point near the model").toBeDefined();
    await p.page.mouse.move(empty!.x, empty!.y);
    for (let k = 0; k < 40; k++) await p.page.mouse.wheel(0, -100);
    await p.settled();
    const at = await surfacePoint(p);
    await p.page.mouse.move(at.x, at.y);
    for (let k = 0; k < 10; k++) await p.page.mouse.wheel(0, -100);
    await p.settled();
    await p.shot("2_deep_zoom");
    const grab = await surfacePoint(p);
    const hit = (await p.ev<any>(`window.__involve.viewer.pickBodyHit(${grab.x}, ${grab.y})`)) as { depth: number; world: V3 };
    const c0 = await p.camera();
    const r = dist(c0.position, c0.target);
    console.log(`the right-drag's depths: the target ${r.toFixed(3)} ahead, the grabbed surface ${hit.depth.toFixed(3)} ahead (the original pan would move it ${((r / hit.depth) * 100).toFixed(0)} % of the pointer)`);
    // a pan from there, in steps as a hand drags
    const to: Pt = { x: grab.x + 220, y: grab.y + 140 };
    await p.page.mouse.move(grab.x, grab.y);
    await p.page.mouse.down({ button: "right" });
    for (let k = 1; k <= 20; k++) await p.page.mouse.move(grab.x + (220 * k) / 20, grab.y + (140 * k) / 20);
    await p.page.mouse.up({ button: "right" });
    await p.settled();
    const q = await p.ev<Pt>(`window.__involve.toClient(${hit.world.join(", ")})`);
    const off = Math.hypot(q.x - to.x, q.y - to.y);
    console.log(`the right-drag: a ${Math.hypot(220, 140).toFixed(0)} px right-drag: the grabbed point ${off.toFixed(2)} px from the pointer`);
    await p.shot("2_after_the_pan");
    // the model followed the pointer (the pointer's place is a whole
    // pixel's, the damping's tail under a millionth of the distance); the
    // original pan left it (1 - r / depth) of the drag behind
    expect(off).toBeLessThan(2);
    expect(r / hit.depth, "the target well in front of the part: the case that crawled").toBeLessThan(0.75);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

/** A middle-button drag from `at`, 10 moves of 6 px up (a dolly in, as
 *  walk.spec 4 drags it). */
async function middleDrag(p: Page, at: Pt): Promise<void> {
  await p.page.mouse.move(at.x, at.y);
  await p.page.mouse.down({ button: "middle" });
  for (let k = 1; k <= 10; k++) await p.page.mouse.move(at.x, at.y - 6 * k);
  await p.page.mouse.up({ button: "middle" });
}

const sub3 = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot3 = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

test("3: after a deep zoom a middle-drag over a body closes on the body's depth, the target kept", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY);
    // the drag's factor, measured where nothing is under the pointer (the
    // original arithmetic: the target's distance times it, the target kept)
    const pts = await viewHits(p);
    const empty = pts.find((q) => q.hit === null && pts.every((o) => o.hit === null || Math.hypot(o.x - q.x, o.y - q.y) > 60));
    expect(empty, "an empty point of the view").toBeDefined();
    const e0 = await p.settled();
    await middleDrag(p, empty!);
    const e1 = await p.settled();
    const f = dist(e1.position, e1.target) / dist(e0.position, e0.target);
    console.log(`the middle-drag over empty space: over empty space the drag took the distance x${f.toFixed(5)}, the target ${dist(e0.target, e1.target).toExponential(2)} off`);
    expect(dist(e0.target, e1.target)).toBeLessThan(1e-6 * dist(e0.position, e0.target));
    expect(f).toBeLessThan(0.99);
    // the deep zoom of test 2: the wheel beside the model, then at a part
    const at0 = await surfacePoint(p);
    const beside = (await viewHits(p)).find((q) => q.hit === null && pts.every((o) => o.hit === null || Math.hypot(o.x - q.x, o.y - q.y) > 60) && Math.hypot(q.x - at0.x, q.y - at0.y) < 400);
    expect(beside, "an empty point near the model").toBeDefined();
    await p.page.mouse.move(beside!.x, beside!.y);
    for (let k = 0; k < 40; k++) await p.page.mouse.wheel(0, -100);
    await p.settled();
    const at = await surfacePoint(p);
    await p.page.mouse.move(at.x, at.y);
    for (let k = 0; k < 10; k++) await p.page.mouse.wheel(0, -100);
    const c0 = await p.settled();
    const grab = await surfacePoint(p);
    const hit = (await p.ev<any>(`window.__involve.viewer.pickBodyHit(${grab.x}, ${grab.y})`)) as { depth: number; world: V3 };
    const r = dist(c0.position, c0.target);
    // the same drag over the body
    await middleDrag(p, grab);
    const c1 = await p.settled();
    const view = sub3(c0.target, c0.position).map((v) => v / r) as V3;
    const travel = dot3(sub3(c1.position, c0.position), view);
    const want = Math.max(hit.depth, (await p.ev<{ min: number }>("window.__involve.layout().zoom")).min) * (1 - f);
    console.log(`the middle-drag over a body: the target ${r.toFixed(3)} ahead, the body ${hit.depth.toFixed(3)}: the drag moved the camera ${travel.toFixed(4)} ahead (the body's depth x (1 - ${f.toFixed(5)}) = ${want.toFixed(4)}; the target's rate would be ${(r * (1 - f)).toFixed(4)}), the target ${dist(c0.target, c1.target).toExponential(2)} off`);
    await p.shot("3_after_the_middle_drag");
    expect(r / hit.depth, "the target well in front of the part: the case that crawled").toBeLessThan(0.75);
    expect(Math.abs(travel / want - 1)).toBeLessThan(0.01);
    // straight ahead, the target kept (the camera stays outside the bound)
    expect(dist(c0.target, c1.target)).toBeLessThan(1e-6 * r);
    const side = sub3(sub3(c1.position, c0.position), view.map((v) => v * travel) as V3);
    expect(Math.hypot(...side)).toBeLessThan(1e-6 * r);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
