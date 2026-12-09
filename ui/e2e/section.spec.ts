// The section tool (rung N.1, 1.1.0) on the general-mechanism fixture
// (e2e/fixtures/relay.iscene: a lift on a slide along z, a shuttle on a
// slide along x, both boxes; a crank on a hinge; a hoist over a wrap of
// more than half a turn onto a drum of several turns) and on r4.
//
// "Cuts where it says" is checked on the pixels, not by eye: the camera is
// put IN the section's plane, so the plane is seen edge-on and projects to
// a straight line on the screen.  The bodies are drawn alone (cords
// hidden) against a picture with every body hidden; the pixels that differ
// are the bodies'.  Uncut, they lie on both sides of the line (the plane
// passes through them); cut, none lie on the removed side (beyond a margin
// for anti-aliasing) and those on the kept side remain.  The plane itself
// is checked against the scene the suite reads for itself (`involve
// unpack`): a body's plane through the body's own axis line, along or
// across its axis; a world axis's normal is that axis.
//
// Then: the reference menu (every body with an axis, the world axes, the
// view; the default and why); a plane carried by the crank stays on it
// through the run (in the crank's own frame it does not move, and seen
// edge-on at the start, middle and end it still cuts the crank); the
// hinge-only variant (the fixture with its slides made fixed, a scene
// alone) offers no slide and defaults to a world axis; the "move"
// slider's ends both cut something; the settings survive a change of
// frame and of mesh detail; the cords are cut only when asked.  On r4 (the
// reference set's sample, when present): the default cut is the first
// cut's (the slides' shared axis, world x across, through the framing's
// centre) - the same plane, and the same picture within a pixel
// tolerance - and the slider's ends stay inside the part.
//
// Screenshots go to out/e2e/section/.
import { test, expect, type Browser, type BrowserContext, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, RUNNER_MARGIN, SAMPLE_ROOT, hostBound, sampleId, samplesPresent, showView, startServer, type Server, shoot } from "./support";

type V3 = [number, number, number];
const SHOTS = path.join(OUT, "section");
const FIXTURE = path.join(REPO, "ui", "e2e", "fixtures", "relay.iscene");
/** A pixel is the bodies' when its RGB differs from the bodies-hidden
 *  picture's by more than this (summed over the channels, 0..765). */
const DIFF = 30;
/** Pixels this close to the plane's line are not counted on either side
 *  (anti-aliasing, the edges' 1-pixel lines). */
const MARGIN = 3;
/** "Material on this side": at least this many pixels. */
const SOME = 40;
/** The camera's distance from the plane's point when looking along it. */
const EDGE_DISTANCE = { relay: 1.2, r4: 0.5 };
/** The default cut against the first cut on r4: the share of pixels that
 *  may differ between the two pictures (the planes agree to 1e-9 m; what
 *  is left is the renderer's own noise), per host (rung AE.4, issue 0005).
 *  On the development machine, nixpkgs' chromium 143 with SwiftShader,
 *  AD.9's, AC.11's and AE.0's gate runs measured 0.0000 % (no pixel), so
 *  today's 0.002 stays and a regression there still fails.  CI's runner,
 *  the Ubuntu snap's chromium on its own GL, measured 0.27 % (0.00272) in
 *  run 48186832515 (2026-12-08, issue 0005); the owner ruled that day that
 *  the bound may rise so the runner passes, and (Q3) that the runner's
 *  bound is its measurement times RUNNER_MARGIN (support.ts).  Which one
 *  holds is `process.env.CI`'s, printed in the test's log line; there is
 *  no retry. */
const SAME_PICTURE_DEV = 0.002;
/** The runner's share of differing pixels, run 48186832515 (issue 0005). */
const SAME_PICTURE_RUNNER_MEASURED = 0.00272;
const SAME_PICTURE_RUNNER = SAME_PICTURE_RUNNER_MEASURED * RUNNER_MARGIN;

const BODY = { Frame: 0, Lift: 1, Shuttle: 2, Crank: 3, Drum: 4 } as const;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
let scene: any;
const r4 = samplesPresent().includes("r4");

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-section-"));
  fs.copyFileSync(FIXTURE, path.join(tmp, "relay.iscene"));
  execFileSync(BINARY, ["run", path.join(tmp, "relay.iscene")], { stdio: "ignore" });
  // the scene as written, read here rather than through the server
  const un = path.join(tmp, "unpacked");
  execFileSync(BINARY, ["unpack", FIXTURE, "-o", un], { stdio: "ignore" });
  scene = JSON.parse(fs.readFileSync(path.join(un, "scene.json"), "utf8"));
  // the hinge-only variant: the fixture's slides made fixed, a scene alone
  const hinge = path.join(tmp, "hinge-only");
  fs.mkdirSync(hinge);
  const h = JSON.parse(JSON.stringify(scene));
  for (const b of h.bodies)
    if (b.kind === "slide") {
      b.kind = "fixed";
      delete b.axis;
    }
  fs.writeFileSync(path.join(hinge, "scene.json"), JSON.stringify(h, null, 1));
  fs.cpSync(path.join(un, "meshes"), path.join(hinge, "meshes"), { recursive: true });
  fs.rmSync(un, { recursive: true, force: true });
  server = await startServer(r4 ? [tmp, SAMPLE_ROOT] : [tmp]);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

// ---- vectors ------------------------------------------------------------------

const dot = (a: number[], b: number[]): number => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
const cross = (a: number[], b: number[]): V3 => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];
const add = (a: number[], b: number[]): V3 => [a[0]! + b[0]!, a[1]! + b[1]!, a[2]! + b[2]!];
const sub = (a: number[], b: number[]): V3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];
const scale = (a: number[], s: number): V3 => [a[0]! * s, a[1]! * s, a[2]! * s];
const unit = (a: number[]): V3 => scale(a, 1 / Math.hypot(a[0]!, a[1]!, a[2]!));
/** v turned back by the quaternion q (x y z w). */
const unrotate = (q: number[], v: number[]): V3 => {
  const [x, y, z, w] = [-q[0]!, -q[1]!, -q[2]!, q[3]!];
  const t = [2 * (y * v[2]! - z * v[1]!), 2 * (z * v[0]! - x * v[2]!), 2 * (x * v[1]! - y * v[0]!)];
  return [v[0]! + w * t[0]! + (y * t[2]! - z * t[1]!), v[1]! + w * t[1]! + (z * t[0]! - x * t[2]!), v[2]! + w * t[2]! + (x * t[1]! - y * t[0]!)];
};

// ---- the page -----------------------------------------------------------------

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
  async open(id: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 600_000 },
    );
    await this.drawn();
    return this.page.evaluate("window.__involve.state()");
  }
  /** Long enough for the change to be drawn (two animation frames and some). */
  drawn(): Promise<void> {
    return this.page.waitForTimeout(350);
  }
  section(): Promise<any> {
    return this.page.evaluate("window.__involve.section()");
  }
  async set(o: Record<string, unknown>): Promise<any> {
    await this.page.evaluate((x) => (window as any).__involve.setSection(x), o);
    await this.drawn();
    return this.section();
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.drawn();
  }
  async show(bodies: number[] | "all", nbodies: number, cords: number): Promise<void> {
    await this.page.evaluate(
      ([want, nb, nc]) => {
        const inv = (window as any).__involve;
        for (let i = 0; i < nb; i++) inv.setBodyVisible(i, want === "all" || (want as number[]).includes(i));
        for (let j = 0; j < nc; j++) inv.setCableVisible(j, false);
      },
      [bodies, nbodies, cords] as const,
    );
    await this.drawn();
  }
  /** The canvas kept under a name, for `sides`. */
  async snap(name: string): Promise<void> {
    await this.page.evaluate((n) => {
      const c = document.querySelector("#view canvas") as HTMLCanvasElement;
      const o = document.createElement("canvas");
      o.width = c.width;
      o.height = c.height;
      const g = o.getContext("2d")!;
      g.drawImage(c, 0, 0);
      const w = window as any;
      w.__snaps = w.__snaps ?? {};
      w.__snaps[n] = g.getImageData(0, 0, c.width, c.height);
    }, name);
  }
  /** The pixels where `a` differs from `b`, counted on each side of the
   *  screen line through p0 and p1 (client pixels): `kept` on the side the
   *  point `k` is on, `removed` on the other, MARGIN pixels either side of
   *  the line left out.  And the share of all pixels that differ. */
  sides(a: string, b: string, p0: any, p1: any, k: any): Promise<{ kept: number; removed: number; differ: number }> {
    return this.page.evaluate(
      ([a, b, p0, p1, k, diff, margin]) => {
        const w = window as any;
        const A = w.__snaps[a] as ImageData;
        const B = w.__snaps[b] as ImageData;
        const r = (document.querySelector("#view canvas") as HTMLCanvasElement).getBoundingClientRect();
        const sc = A.width / r.width;
        const dx = (p1.x - p0.x) * sc;
        const dy = (p1.y - p0.y) * sc;
        const len = Math.hypot(dx, dy);
        const ox = (p0.x - r.left) * sc;
        const oy = (p0.y - r.top) * sc;
        const side = (x: number, y: number): number => (dx * (y - oy) - dy * (x - ox)) / len;
        const ks = Math.sign(side((k.x - r.left) * sc, (k.y - r.top) * sc));
        let kept = 0;
        let removed = 0;
        let differ = 0;
        for (let y = 0; y < A.height; y++)
          for (let x = 0; x < A.width; x++) {
            const i = 4 * (y * A.width + x);
            const d = Math.abs(A.data[i]! - B.data[i]!) + Math.abs(A.data[i + 1]! - B.data[i + 1]!) + Math.abs(A.data[i + 2]! - B.data[i + 2]!);
            if (d <= diff) continue;
            differ++;
            const s = side(x, y) * ks;
            if (s > margin) kept++;
            else if (s < -margin) removed++;
          }
        return { kept, removed, differ: differ / (A.width * A.height) };
      },
      [a, b, p0, p1, k, DIFF, MARGIN] as const,
    );
  }
  toClient(p: number[]): Promise<{ x: number; y: number }> {
    return this.page.evaluate(([x, y, z]) => (window as any).__involve.toClient(x, y, z), p);
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** The section seen edge-on: the camera in the plane, looking at its
 *  point from `distance` along an in-plane direction (horizontal where it
 *  can be, raised a little so the parts are seen in depth).  Pictures of
 *  the visible bodies with no section, with it, and of nothing, and the
 *  pixels counted either side of the plane's line. */
async function edgeOn(p: Page, distance: number, label: string): Promise<{ uncut: any; cut: any; plane: any }> {
  const sec = await p.section();
  const plane = sec.plane;
  expect(plane, `${label}: a plane`).not.toBeNull();
  const n: V3 = plane.normal;
  const flat = Math.hypot(...cross(n, [0, 0, 1])) > 0.1 ? cross(n, [0, 0, 1]) : cross(n, [1, 0, 0]);
  const d = unit(add(unit(flat), scale(unit(cross(n, unit(flat))), 0.35)));
  const target: V3 = plane.point;
  await p.page.evaluate(([f, t]) => (window as any).__involve.lookFrom(f, t), [add(target, scale(d, distance)), target]);
  await p.drawn();
  // the plane's line on screen: its point and one along it across the view
  const across = unit(cross(n, d));
  const p0 = await p.toClient(sub(target, scale(across, distance / 4)));
  const p1 = await p.toClient(add(target, scale(across, distance / 4)));
  const k = await p.toClient(sub(target, scale(n, distance / 20))); // the kept side: n . (x - point) < 0
  await p.snap("cut");
  const settings = sec.settings;
  await p.set({ mode: "off" });
  await p.snap("uncut");
  const visible: boolean[] = await p.page.evaluate("window.__involve.viewer.bodies.map((b) => b.visible)");
  await p.page.evaluate("window.__involve.viewer.bodies.forEach((b, i) => window.__involve.viewer.setBodyVisible(i, false))");
  await p.drawn();
  await p.snap("none");
  await p.page.evaluate((v) => (window as any).__involve.viewer.bodies.forEach((_: unknown, i: number) => (window as any).__involve.viewer.setBodyVisible(i, v[i])), visible);
  await p.set({ mode: settings.mode });
  await p.drawn();
  const uncut = await p.sides("uncut", "none", p0, p1, k);
  const cut = await p.sides("cut", "none", p0, p1, k);
  return { uncut, cut, plane };
}

/** It cuts where it says: material on both sides of the plane uncut; cut,
 *  nothing on the removed side and the kept side's material still there. */
function cutsWhereItSays(label: string, e: { uncut: any; cut: any }): void {
  expect(e.uncut.kept, `${label}: material on the kept side (uncut)`).toBeGreaterThan(SOME);
  expect(e.uncut.removed, `${label}: material on the removed side (uncut)`).toBeGreaterThan(SOME);
  expect(e.cut.removed, `${label}: nothing drawn beyond the plane`).toBeLessThanOrEqual(Math.max(3, 0.002 * e.uncut.removed));
  expect(e.cut.kept, `${label}: the kept side still drawn`).toBeGreaterThan(0.5 * e.uncut.kept);
}

/** At a slider's end the plane is a sliver from the edge of what is
 *  visible, too thin to resolve edge-on: there "cuts something" is read
 *  from the side the plane cuts away (the camera on the normal's side,
 *  looking at the plane's point obliquely, so neither a sliver kept nor
 *  one taken is hidden behind the rest) - the cut picture differs from the
 *  uncut one (the plane took something away) and from the bodies-hidden
 *  one (it left something), each by at least SLIVER pixels. */
const SLIVER = 20;
async function cutsSomething(p: Page, distance: number, label: string): Promise<void> {
  const sec = await p.section();
  const n: V3 = sec.plane.normal;
  const flat = Math.hypot(...cross(n, [0, 0, 1])) > 0.1 ? cross(n, [0, 0, 1]) : cross(n, [1, 0, 0]);
  const from = add(sec.plane.point, scale(unit(add(scale(n, 0.8), scale(unit(flat), 0.6))), distance));
  await p.page.evaluate(([f, t]) => (window as any).__involve.lookFrom(f, t), [from, sec.plane.point]);
  await p.drawn();
  const settings = sec.settings;
  await p.snap("cut");
  await p.set({ mode: "off" });
  await p.snap("uncut");
  const visible: boolean[] = await p.page.evaluate("window.__involve.viewer.bodies.map((b) => b.visible)");
  await p.page.evaluate("window.__involve.viewer.bodies.forEach((b, i) => window.__involve.viewer.setBodyVisible(i, false))");
  await p.drawn();
  await p.snap("none");
  await p.page.evaluate((v) => (window as any).__involve.viewer.bodies.forEach((_: unknown, i: number) => (window as any).__involve.viewer.setBodyVisible(i, v[i])), visible);
  await p.set({ mode: settings.mode });
  const line = [{ x: 0, y: 0 }, { x: 1, y: 0 }, { x: 0, y: 1 }] as const;
  const pixels = 1400 * 900;
  const took = (await p.sides("cut", "uncut", ...line)).differ * pixels;
  const left = (await p.sides("cut", "none", ...line)).differ * pixels;
  console.log(`${label}: ${Math.round(took)} pixels taken away, ${Math.round(left)} left`);
  expect(took, `${label}: the plane took something away`).toBeGreaterThan(SLIVER);
  expect(left, `${label}: the plane left something`).toBeGreaterThan(SLIVER);
  await shoot(p.page, path.join(SHOTS, `${label.replace(/-/g, "minus ").replace(/[^A-Za-z0-9]+/g, "_")}.png`));
}

const bodyOf = (name: string): any => scene.bodies.find((b: any) => b.name === name);

test("the fixture offers every axis, and says why its default is world Z", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("0/relay.isim");
    const s = await p.section();
    expect(s.options.map((o: any) => o.key)).toEqual(["world:0", "world:1", "world:2", "body:1", "body:2", "body:3", "body:4", "view"]);
    expect(s.options.map((o: any) => o.label).slice(3, 7)).toEqual(["Lift (slide)", "Shuttle (slide)", "Crank (hinge)", "Drum (driven)"]);
    expect(s.settings.mode).toBe("off");
    expect(s.settings.reference).toEqual({ kind: "world", axis: 2 });
    expect(s.default.reason).toBe("world Z (up), as its slides do not share one axis");
    const on = await p.set({ mode: "contains" });
    expect(on.controls.defaultText).toBe("Default axis: world Z (up), as its slides do not share one axis.");
    expect(on.controls.name).toBe("The plane: containing world Z.");
    expect(on.controls.ref).toBe("world:2");
    await shoot(p.page, path.join(SHOTS, "relay_default_contains.png"));
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("each reference cuts where it says, on the fixture", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const st = await p.open("0/relay.isim", 130);
    expect(st.frame).toBe(130);
    await p.show("all", 5, 3);
    const checks: [string, Record<string, unknown>, (plane: any, s: any) => void][] = [];
    for (const k of [0, 1, 2] as const) {
      const e: V3 = [k === 0 ? 1 : 0, k === 1 ? 1 : 0, k === 2 ? 1 : 0];
      checks.push([`normal to world ${"XYZ"[k]}`, { mode: "normal", ref: `world:${k}` }, (pl, s) => {
        expect(Math.abs(dot(pl.normal, e) - 1)).toBeLessThan(1e-12);
        // through the centre of what is visible
        expect(Math.hypot(...sub(pl.point, s.centre))).toBeLessThan(1e-12);
      }]);
    }
    for (const name of ["Lift", "Shuttle", "Crank", "Drum"] as const) {
      const b = bodyOf(name);
      const a = unit(b.axis);
      const onLine = (pl: any): void => {
        // the plane goes through the body's own axis line (fixed: as the scene placed it)
        const off = sub(pl.point, b.position);
        expect(Math.hypot(...cross(off, a)), `${name}: off its axis line`).toBeLessThan(1e-9);
      };
      checks.push([`normal to ${name}'s axis`, { mode: "normal", ref: `body:${BODY[name]}` }, (pl) => {
        expect(Math.abs(dot(pl.normal, a) - 1)).toBeLessThan(1e-12);
        onLine(pl);
      }]);
      checks.push([`containing ${name}'s axis`, { mode: "contains", ref: `body:${BODY[name]}`, turnDeg: 0 }, (pl) => {
        expect(Math.abs(dot(pl.normal, a))).toBeLessThan(1e-12);
        // turn 0: the body's own x in the plane (its frame is the world's
        // here), or its y when x is the axis
        const x: V3 = Math.hypot(...cross(a, [1, 0, 0])) > 1e-6 ? [1, 0, 0] : [0, 1, 0];
        expect(Math.abs(dot(pl.normal, x))).toBeLessThan(1e-12);
        onLine(pl);
      }]);
    }
    for (const [label, set, verify] of checks) {
      const s = await p.set({ ...set, offset: 0, carried: false, flip: false });
      verify(s.plane, s);
      const e = await edgeOn(p, EDGE_DISTANCE.relay, label);
      console.log(`${label}: ${JSON.stringify(e.uncut)} -> ${JSON.stringify(e.cut)}`);
      cutsWhereItSays(label, e);
      await p.page.evaluate("window.__involve.viewer.home()");
      await p.drawn();
      // the sign kept in the name ("-" as "minus"): normal to +x and to -x
      // were one file, the second over the first (N.6)
      await shoot(p.page, path.join(SHOTS, `relay_${label.replace(/-/g, "minus ").replace(/[^A-Za-z]+/g, "_")}.png`));
    }
    // the view direction: taken when chosen, the plane normal to it
    await p.page.evaluate("window.__involve.viewer.home()");
    await p.drawn();
    const s = await p.set({ mode: "normal", ref: "view", offset: 0 });
    expect(Math.abs(dot(s.plane.normal, s.viewDirection) - 1)).toBeLessThan(1e-9);
    expect(s.controls.name).toBe("The plane: normal to the view direction.");
    const e = await edgeOn(p, EDGE_DISTANCE.relay, "normal to the view");
    cutsWhereItSays("normal to the view", e);
    // moving the camera does not move a view plane already taken
    expect((await p.section()).settings.reference.direction).toEqual(s.settings.reference.direction);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a plane carried by the crank stays on it through the run", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const st = await p.open("0/relay.isim");
    const last = st.frames - 1;
    await p.show([BODY.Crank], 5, 3);
    // containing the crank's axis, turned 90 deg from its frame's x: the
    // plane along its lug arm, which hangs plumb from the pivot at the lay
    await p.set({ mode: "contains", ref: `body:${BODY.Crank}`, turnDeg: 90, offset: 0, carried: true });
    const pivot = bodyOf("Crank").position;
    let ref: V3 | null = null;
    for (const f of [0, Math.floor(last / 2), last]) {
      await p.seek(f);
      const s = await p.section();
      const dg = await p.page.evaluate("window.__involve.digest()");
      const q = dg.X.slice(7 * BODY.Crank + 3, 7 * BODY.Crank + 7);
      // in the crank's own frame the plane does not move: its normal the
      // same, and it still passes through the pivot (on the hinge's line)
      const nb = unrotate(q, s.plane.normal);
      ref = ref ?? nb;
      expect(Math.hypot(...sub(nb, ref)), `frame ${f}: the plane turned on the crank`).toBeLessThan(1e-6);
      // (to the trajectory's float32 poses: 6e-8 of a 0.25 m reach, 1e-7 m)
      expect(Math.abs(dot(s.plane.normal, sub(s.plane.point, pivot)))).toBeLessThan(1e-7);
      const e = await edgeOn(p, 0.3, `carried, frame ${f}`);
      console.log(`carried, frame ${f}: ${JSON.stringify(e.uncut)} -> ${JSON.stringify(e.cut)}`);
      cutsWhereItSays(`carried by the crank, frame ${f}`, e);
      await p.page.evaluate("window.__involve.viewer.home()");
      await p.show("all", 5, 3);
      await shoot(p.page, path.join(SHOTS, `relay_carried_by_crank_f${f}.png`));
      await p.show([BODY.Crank], 5, 3);
    }
    // fixed, at the last frame it is where the scene put it: the crank has
    // turned away from it (its turn, about 47 deg, between the normals)
    const fixed = await p.set({ carried: false });
    const dg = await p.page.evaluate("window.__involve.digest()");
    const nb = unrotate(dg.X.slice(7 * BODY.Crank + 3, 7 * BODY.Crank + 7), fixed.plane.normal);
    expect(Math.acos(Math.min(1, Math.abs(dot(nb, ref!)))), "the crank turned off a fixed plane").toBeGreaterThan(0.6);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the hinge-only variant offers no slide and defaults to a world axis", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const st = await p.open("0/hinge-only/scene.json");
    expect(st.frames).toBe(0);
    const s = await p.set({ mode: "contains" });
    const labels: string[] = s.options.map((o: any) => o.label);
    expect(labels.some((l) => l.includes("(slide)")), labels.join(", ")).toBe(false);
    expect(s.options.map((o: any) => o.key)).toEqual(["world:0", "world:1", "world:2", "body:3", "body:4", "view"]);
    expect(s.settings.reference).toEqual({ kind: "world", axis: 2 });
    expect(s.controls.defaultText).toBe("Default axis: world Z (up), as the scene has no sliding body.");
    await p.show("all", 5, 3);
    const e = await edgeOn(p, EDGE_DISTANCE.relay, "hinge-only, containing world Z");
    cutsWhereItSays("hinge-only, containing world Z", e);
    await p.page.evaluate("window.__involve.viewer.home()");
    await p.drawn();
    await shoot(p.page, path.join(SHOTS, "hinge-only_default.png"));
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the move slider's whole travel cuts something, and reads in mm", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("0/relay.isim", 130);
    await p.show("all", 5, 3);
    for (const set of [{ mode: "contains", ref: `body:${BODY.Shuttle}`, turnDeg: 90 }, { mode: "normal", ref: `body:${BODY.Lift}` }]) {
      const s = await p.set({ ...set, offset: 0 });
      const [lo, hi] = s.range;
      expect(lo).toBeLessThan(0);
      expect(hi).toBeGreaterThan(0);
      // the slider spans the range in mm
      expect(s.controls.sliderMin).toBeCloseTo(lo * 1000, 6);
      expect(s.controls.sliderMax).toBeCloseTo(hi * 1000, 6);
      for (const end of [lo, hi]) {
        const at = await p.set({ offset: end });
        expect(Number(at.controls.offsetMm)).toBeCloseTo(end * 1000, 1);
        await cutsSomething(p, EDGE_DISTANCE.relay, `relay ${set.mode} ${set.ref} at ${(end * 1000).toFixed(2)} mm`);
      }
    }
    // an exact offset typed in the box
    await p.set({ mode: "normal", ref: `body:${BODY.Lift}`, offset: 0 });
    await showView(p.page, "controls");
    await p.page.locator("#clipOffsetMm").fill("-4.25");
    await p.page.locator("#clipOffsetMm").press("Enter");
    await p.drawn();
    expect((await p.section()).settings.offset).toBeCloseTo(-0.00425, 12);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the section's settings survive a change of frame and of mesh detail; cords cut only when asked", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("0/relay.isim", 40);
    const want = { mode: "contains", ref: `body:${BODY.Crank}`, turnDeg: 30, offset: 0.004, flip: true, carried: true, cutCords: false };
    let s = await p.set(want);
    expect(s.cordsCut).toBe(false);
    s = await p.set({ cutCords: true });
    expect(s.cordsCut).toBe(true);
    const before = s.settings;
    await p.seek(200);
    await p.page.evaluate("window.__involve.setDetail(2)");
    await p.page.waitForFunction("(() => window.__involve.state().ready)()", undefined, { timeout: 120_000 });
    await p.drawn();
    const after = await p.section();
    expect(after.settings).toEqual(before);
    expect(after.cordsCut).toBe(true);
    expect(after.controls).toMatchObject({ mode: "contains", ref: `body:${BODY.Crank}`, turn: 30, offsetMm: "4.00", carried: true, flip: true, cords: true });
    expect(after.controls.name).toBe("The plane: containing Crank's axis, turned 30 deg, moved +4.00 mm, the other half kept, carried by Crank, cables cut too.");
    await shoot(p.page, path.join(SHOTS, "relay_settings_after_detail.png"));
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("r4: the default cut is the first cut, and the slider stays inside the part", async ({ browser }) => {
  test.skip(!r4, "r4 not in the reference set");
  const p = await Page.make(browser);
  try {
    const st = await p.open(`1/${sampleId("r4").slice(2)}`, 15);
    expect(st.error).toBeNull();
    const s = await p.set({ mode: "contains" });
    // the default reference is the slides' shared axis (B's)
    expect(s.settings.reference).toEqual({ kind: "body", body: 1 });
    expect(s.default.reason).toBe("B's axis, shared by all 3 sliding bodies");
    // the first cut: normal = axis x world x, through the framing's centre
    const b = s.options; // (listed for the record)
    expect(b.length).toBeGreaterThan(4);
    const run: any = await (await fetch(`${server.url}api/run?run=${encodeURIComponent(st.run)}`)).json();
    const axis = unit(run.bodies[1].axis);
    const n0 = unit(cross(axis, [1, 0, 0]));
    const old = { normal: n0, point: s.framingCentre };
    expect(Math.hypot(...sub(s.plane.normal, n0))).toBeLessThan(1e-12);
    const gap = Math.abs(dot(n0, sub(s.framingCentre, s.plane.point)));
    console.log(`r4: the default plane is ${gap.toExponential(3)} m from the first cut's`);
    expect(gap).toBeLessThan(1e-6);
    await p.snap("default");
    await shoot(p.page, path.join(SHOTS, "r4_default_contains.png"));
    await p.page.evaluate((pl) => (window as any).__involve.overridePlane(pl), old);
    await p.drawn();
    await p.snap("first");
    await shoot(p.page, path.join(SHOTS, "r4_first_cut.png"));
    await p.page.evaluate("window.__involve.overridePlane(null)");
    await p.drawn();
    const cmp = await p.sides("default", "first", { x: 0, y: 0 }, { x: 1, y: 0 }, { x: 0, y: 1 });
    // rung AE.4: the bound is the host's (SAME_PICTURE_DEV, SAME_PICTURE_RUNNER)
    const same = hostBound("r4's SAME_PICTURE", SAME_PICTURE_DEV, SAME_PICTURE_RUNNER, SAME_PICTURE_RUNNER_MEASURED);
    console.log(`r4: the default cut against the first: ${(cmp.differ * 100).toFixed(4)} % of pixels differ; bound ${(same.bound * 100).toFixed(4)} % (${same.host})`);
    expect(cmp.differ).toBeLessThanOrEqual(same.bound);
    // the slider's ends: each still cuts the part (something either side)
    const nb = run.bodies.length;
    await p.show("all", nb, run.cables.length);
    const r = (await p.section()).range;
    for (const end of r) {
      await p.set({ offset: end });
      await cutsSomething(p, EDGE_DISTANCE.r4, `r4 at ${(end * 1000).toFixed(2)} mm`);
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
