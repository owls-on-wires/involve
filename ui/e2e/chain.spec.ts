// Serial joints in the viewer (rung M.4b, 1.2.0, the viewer's item):
// a body whose joint is on another body, drawn and read in the app as it
// runs, each number against the run's own files read here (support.ts's
// Npz), not through the server.
//
// - The frames carry world poses (PROTOCOL.md), so the view composes
//   nothing: a chained body is drawn at its frame's X and Q, and its body
//   frame (the ruler's snap point, X - R(Q) com) is where its parent's
//   pose carries its joint - the elbow's pivot fixed in the upper arm, the
//   upper arm's frame and the forearm's the scene's distance apart at
//   every frame.
// - The read-out and the Bodies view name the parent ("hinge on Upper");
//   the coordinate is the joint's own on its parent: the elbow's angle,
//   and a chained slide's travel in its parent's frame, both against
//   tendon.npz's `q` (the plot the same numbers).
// - The section carried by a chained body stays on it, the pinned frame's
//   ghost draws it at frame 0's pose, and an event's mark on a cord tied
//   to a chained body ends where that body's pose puts the tie.
//
// The runs: the elbow fixture (`fixtures/elbow.iscene`, involve-examples'
// two-link arm, meshes included) and `tests/fixtures/chain/moved_start.json` (a
// hinge on the world, a slide on it, a hinge on the slide, each starting
// away from its scene pose; a cord with a break load low enough to report
// an overload), each run by the suite.  Screenshots go to out/e2e/chain/,
// in both themes, and at 360 px.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, startServer, unzip, type Server, shoot, showView, quatRotate } from "./support";

const SHOTS = path.join(OUT, "chain");
const FIXTURE = process.env.INVOLVE_CHAIN_FIXTURE ?? path.join(REPO, "ui", "e2e", "fixtures", "elbow.iscene");
const ELBOW = "0/elbow.isim";
const MOVED = "0/moved/trajectory.npz";
/** float32's relative rounding: the frames' X, Q and angle are float32. */
const F32 = 2 ** -24;

type V3 = [number, number, number];
type Q4 = [number, number, number, number];

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-chain-"));
  fs.copyFileSync(FIXTURE, path.join(tmp, "elbow.iscene"));
  execFileSync(BINARY, ["run", path.join(tmp, "elbow.iscene")], { stdio: "ignore" });
  const moved = path.join(tmp, "moved");
  fs.mkdirSync(moved);
  fs.copyFileSync(path.join(REPO, "tests", "fixtures", "chain", "moved_start.json"), path.join(moved, "scene.json"));
  // --no-pack (rung AG.2): the folder run alone; a run folder holding its
  // NAME.isim is listed twice by the viewer until the next goal's index
  execFileSync(BINARY, ["run", path.join(moved, "scene.json"), "--out", moved, "--force", "--no-pack"], { stdio: "ignore" });
  server = await startServer([tmp]);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

/** Every Bodies row's name and kind words read whole: nothing past its
 * button's edge, nothing cut by an ellipsis (rung M.5, M.4b's verifier's
 * fault 1: "Carriage slide on ..." at 1400 px). */
async function rowsWhole(p: Page): Promise<void> {
  const cut = await p.ev<string[]>(`[...document.querySelectorAll("#bodyList .component-item")].flatMap((row) => {
    const name = row.querySelector(".component-name"), kind = row.querySelector(".component-kind");
    if (!name || !kind) return [];
    const n = name.getBoundingClientRect(), k = kind.getBoundingClientRect();
    const out = [];
    if (name.scrollWidth > name.clientWidth + 0.5) out.push(name.textContent + ": the name overflows its button");
    if (kind.scrollWidth > kind.clientWidth + 0.5) out.push(name.textContent + ": the kind words cut (" + kind.scrollWidth + " > " + kind.clientWidth + ")");
    if (k.right > n.right + 0.5 || k.left < n.left - 0.5 || k.bottom > n.bottom + 0.5) out.push(name.textContent + ": the kind words outside the button");
    return out;
  })`);
  expect(cut).toEqual([]);
}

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
  async open(id: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(350);
    const s = await this.ev<any>("window.__involve.state()");
    expect(s.error).toBeNull();
    return s;
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`window.__involve.state().frame === ${i}`);
    await this.frames();
  }
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  /** The summary as the app has it (with each body's parent: chain=1). */
  summary(id: string): Promise<any> {
    return this.ev(`fetch("api/run?run=" + encodeURIComponent(${JSON.stringify(id)}) + "&chain=1").then((r) => r.json())`);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

// ---- the files and the chain's arithmetic, in float64 ----------------------------

function files(id: string): { traj: Npz; tendon: Npz } {
  if (id === ELBOW) {
    const f = path.join(tmp, "elbow.isim");
    return { traj: new Npz(f, "trajectory.npz"), tendon: new Npz(f, "tendon.npz") };
  }
  const d = path.join(tmp, "moved");
  return { traj: new Npz(path.join(d, "trajectory.npz")), tendon: new Npz(path.join(d, "tendon.npz")) };
}

/** Body `b`'s X and Q at frame `f` as the frames carry them (float32). */
function pose(traj: Npz, b: number, f: number): { X: V3; Q: Q4 } {
  const X = traj.num("X");
  const Q = traj.num("Q");
  const n = traj.num("t").length;
  const B = X.length / (3 * n);
  const x = (k: number): number => Math.fround(X[3 * (f * B + b) + k]!);
  const q = (k: number): number => Math.fround(Q[4 * (f * B + b) + k]!);
  return { X: [x(0), x(1), x(2)], Q: [q(0), q(1), q(2), q(3)] };
}

const sub = (a: number[], b: number[]): V3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];
const add = (a: number[], b: number[]): V3 => [a[0]! + b[0]!, a[1]! + b[1]!, a[2]! + b[2]!];
const dist = (a: number[], b: number[]): number => Math.hypot(...sub(a, b));
const conj = (q: number[]): Q4 => [-q[0]!, -q[1]!, -q[2]!, q[3]!];
const rot = (q: number[], v: number[]): V3 => quatRotate(q, v) as V3;

/** Where body `b`'s pose at a frame puts a point of its body frame `v`. */
function onBody(body: any, P: { X: V3; Q: Q4 }, v: number[]): V3 {
  return add(P.X, rot(P.Q, sub(v, body.com ?? [0, 0, 0])));
}

/** Where body `p`'s motion since its scene pose carries the scene-pose
 *  world point `y`. */
function carried(parent: any, P: { X: V3; Q: Q4 }, y: number[]): V3 {
  return onBody(parent, P, rot(conj(parent.quaternion), sub(y, parent.position)));
}

/** tendon.npz's column of `name` in its meta's dofs. */
function qOf(tendon: Npz, name: string): Float64Array {
  const names: string[] = tendon.meta().dofs.map((d: any) => (typeof d === "string" ? d : d.body ?? d.name));
  const k = names.indexOf(name);
  expect(k, `${name} in dofs ${names}`).toBeGreaterThanOrEqual(0);
  const a = tendon.num("q");
  const n = tendon.num("t").length;
  return Float64Array.from({ length: n }, (_, f) => a[f * names.length + k]!);
}

// ---- the tests ----------------------------------------------------------------------

test("a chained body is drawn where the file's pose puts it, its frame carried by its parent", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const st = await p.open(ELBOW, 0);
    const sum = await p.summary(ELBOW);
    const bodies: any[] = sum.bodies;
    const child = bodies.findIndex((b) => b.parent);
    expect(child, "the elbow has a chained body").toBeGreaterThanOrEqual(0);
    const parent = bodies.findIndex((b) => b.name === bodies[child].parent);
    console.log(`elbow: ${bodies[child].name} on ${bodies[parent].name}`);
    const { traj } = files(ELBOW);
    const reach = dist(bodies[child].position, bodies[parent].position);
    const last = st.frames - 1;
    let worst = 0;
    let worstReach = 0;
    for (const f of [0, Math.floor(last / 4), Math.floor(last / 2), Math.floor((3 * last) / 4), last]) {
      await p.seek(f);
      const P = pose(traj, parent, f);
      const C = pose(traj, child, f);
      // drawn at the frame's own X and Q: nothing composed in the app
      const drawn = await p.ev<{ x: number[]; q: number[] }>(
        `(() => { const o = window.__involve.viewer.bodies[${child}].object; return { x: o.position.toArray(), q: o.quaternion.toArray() }; })()`,
      );
      expect(drawn.x, `frame ${f}: X`).toEqual(C.X);
      expect(drawn.q, `frame ${f}: Q`).toEqual(C.Q);
      // its body frame as the viewer computes it (the ruler's snap point):
      // where the parent's pose carries the elbow's pivot
      const frameOf = async (i: number): Promise<V3> =>
        p.ev(`window.__involve.viewer.rulerCandidates().find((c) => c.kind === "frame" && c.body === ${i}).world`);
      const at = await frameOf(child);
      const want = carried(bodies[parent], P, bodies[child].position);
      const e = dist(at, want);
      const r = Math.abs(dist(at, await frameOf(parent)) - reach);
      console.log(`elbow frame ${f}: ${bodies[child].name}'s X ${C.X.map((x) => x.toFixed(6)).join(", ")}; its frame ${e.toExponential(2)} m from where ${bodies[parent].name} carries it, ${r.toExponential(2)} m off the scene's ${reach} m between the two`);
      worst = Math.max(worst, e);
      worstReach = Math.max(worstReach, r);
    }
    // the float32 poses: a few float32 steps of the 0.3 m the arm reaches
    expect(worst).toBeLessThan(1e-6);
    expect(worstReach).toBeLessThan(1e-6);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the read-out names the parent and reads the chained coordinate on it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // the elbow: the forearm's angle on the upper arm
    let st = await p.open(ELBOW, 0);
    let bodies: any[] = (await p.summary(ELBOW)).bodies;
    const fore = bodies.findIndex((b) => b.parent);
    const up = bodies[fore].parent as string;
    await showView(p.page, "bodies");
    const rows = await p.ev<string[]>("[...document.querySelectorAll('#bodyList .component-kind')].map((e) => e.textContent)");
    expect(rows[fore]).toBe(`hinge on ${up}`);
    expect(rows.filter((r) => r.includes(" on ")).length, "only the chained body says what it is on").toBe(1);
    await p.ev(`window.__involve.select(${fore})`);
    let { tendon } = files(ELBOW);
    let q = qOf(tendon, bodies[fore].name);
    const last = st.frames - 1;
    for (const f of [0, Math.floor(last / 3), Math.floor((2 * last) / 3), last]) {
      await p.seek(f);
      const r = await p.ev<any>("window.__involve.readout()");
      expect(r.value.title).toBe(`${bodies[fore].name} (hinge on ${up})`);
      expect(r.value.lines[0]).toMatch(new RegExp(`^angle on ${up}: `));
      expect(r.shown).toContain(`angle on ${up}`);
      const want = (q[f]! * 180) / Math.PI;
      const tol = ((2 * Math.max(Math.abs(q[f]!), 1) * F32) * 180) / Math.PI;
      console.log(`elbow frame ${f}: the read-out's angle on ${up} ${r.value.coordinate} deg, tendon.npz's q ${want} deg`);
      expect(Math.abs(r.value.coordinate - want)).toBeLessThanOrEqual(tol);
    }
    await p.seek(Math.floor(last / 2));
    await p.shot("elbow_readout");
    // the moved chain: the carriage's travel on the arm, and the plot's
    st = await p.open(MOVED, 0);
    bodies = (await p.summary(MOVED)).bodies;
    const car = bodies.findIndex((b) => b.name === "Carriage");
    await p.ev(`window.__involve.select(${car})`);
    ({ tendon } = files(MOVED));
    q = qOf(tendon, "Carriage");
    const { traj } = files(MOVED);
    for (let f = 0; f < st.frames; f++) {
      await p.seek(f);
      const r = await p.ev<any>("window.__involve.readout()");
      expect(r.value.title).toBe("Carriage (slide on Arm)");
      expect(r.value.lines[0]).toMatch(/^travel on Arm: /);
      // float32 positions of about half a metre, through the arm's turn
      const tol = 4 * 0.6 * F32 * 1000;
      const world = (() => {
        const C = pose(traj, car, f);
        const C0 = pose(traj, car, 0);
        const a = bodies[car].axis;
        const n = Math.hypot(a[0], a[1], a[2]);
        return ((C.X[0] - C0.X[0]) * a[0] + (C.X[1] - C0.X[1]) * a[1] + (C.X[2] - C0.X[2]) * a[2]) / n * 1000;
      })();
      console.log(`moved frame ${f}: the read-out's travel on Arm ${r.value.coordinate} mm, tendon.npz's q ${q[f]! * 1000} mm (along the world axis from frame 0: ${world.toFixed(3)} mm)`);
      expect(Math.abs(r.value.coordinate - q[f]! * 1000)).toBeLessThanOrEqual(tol);
    }
    // the plot of its travel: the same numbers
    await p.ev(`(() => { const s = document.getElementById("plotQuantity"); s.value = "coordinate:${car}"; s.dispatchEvent(new Event("change")); })()`);
    await p.frames();
    const pl = await p.ev<any>("window.__involve.plot()");
    expect(pl.key).toBe(`coordinate:${car}`);
    for (let f = 0; f < st.frames; f++) expect(Math.abs(pl.values[f] - q[f]! * 1000), `plot f${f}`).toBeLessThanOrEqual(4 * 0.6 * F32 * 1000);
    await showView(p.page, "bodies");
    expect(await p.ev<string[]>("[...document.querySelectorAll('#bodyList .component-kind')].map((e) => e.textContent)")).toContain("slide on Arm");
    await rowsWhole(p);
    await p.shot("moved_readout");
    // a phone: the rows and the read-out at 360 px
    const n = await Page.make(browser, { viewport: { width: 360, height: 740 }, isMobile: true, hasTouch: true });
    try {
      await n.open(ELBOW, Math.floor(last / 2));
      await showView(n.page, "bodies", true);
      await n.ev(`window.__involve.select(${fore})`);
      await n.frames();
      const w = await n.ev<number>("document.documentElement.scrollWidth");
      expect(w, "no sideways scroll at 360 px").toBeLessThanOrEqual(360);
      await rowsWhole(n);
      await n.shot("elbow_readout_360");
      // the column put away: the read-out over the view
      await n.ev(`window.__involve.togglePanel("bodies")`);
      await n.frames();
      expect((await n.ev<any>("window.__involve.readout()")).shown).toContain(`angle on ${up}`);
      await n.shot("elbow_readout_360_view");
      expect(n.errors).toEqual([]);
    } finally {
      await n.close();
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the section, the ghost and an event's mark on a chained body follow it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    let st = await p.open(ELBOW, 0);
    let bodies: any[] = (await p.summary(ELBOW)).bodies;
    const fore = bodies.findIndex((b) => b.parent);
    const last = st.frames - 1;
    let { traj } = files(ELBOW);
    // a plane carried by the forearm: in its own frame it does not move,
    // and it passes through the elbow's pivot
    await p.ev(`window.__involve.setSection({ mode: "contains", ref: "body:${fore}", turnDeg: 90, offset: 0, carried: true })`);
    let ref: V3 | null = null;
    for (const f of [0, Math.floor(last / 2), last]) {
      await p.seek(f);
      const s = await p.ev<any>("window.__involve.section()");
      const C = pose(traj, fore, f);
      const nb = rot(conj(C.Q), s.plane.normal);
      ref = ref ?? nb;
      const turned = dist(nb, ref);
      const P = pose(traj, bodies.findIndex((b) => b.name === bodies[fore].parent), f);
      const pivot = carried(bodies.find((b) => b.name === bodies[fore].parent), P, bodies[fore].position);
      const off = Math.abs(s.plane.normal.reduce((a: number, x: number, k: number) => a + x * (s.plane.point[k] - pivot[k]!), 0));
      console.log(`elbow frame ${f}: the carried plane's normal ${turned.toExponential(2)} off in the forearm's frame, ${off.toExponential(2)} m off the elbow's pivot`);
      expect(turned).toBeLessThan(1e-6);
      expect(off).toBeLessThan(1e-6);
      if (f === Math.floor(last / 2)) await p.shot("elbow_section_carried");
    }
    await p.ev(`window.__involve.setSection({ mode: "off" })`);
    // the ghost of frame 0 at the middle frame (the arm raised; the run
    // ends where it began): the forearm at frame 0's pose
    await p.seek(0);
    await p.ev("window.__involve.setPin(0)");
    await p.seek(Math.floor(last / 2));
    const pin = await p.ev<any>("window.__involve.pin()");
    const g = pin.ghost.find((x: any) => x.body === bodies[fore].name);
    expect(g, "the forearm's ghost").toBeTruthy();
    const C0 = pose(traj, fore, 0);
    console.log(`elbow frame ${Math.floor(last / 2)}: the forearm's ghost at ${g.position.join(", ")}, frame 0's X ${C0.X.join(", ")}`);
    expect(g.position).toEqual(C0.X);
    await p.shot("elbow_ghost");
    await p.ev("window.__involve.setPin(null)");
    // the moved chain's overload: its mark on the cord tied to Tip ends at Tip's tie
    st = await p.open(MOVED, 0);
    bodies = (await p.summary(MOVED)).bodies;
    ({ traj } = files(MOVED));
    const tip = bodies.findIndex((b) => b.name === "Tip");
    await showView(p.page, "controls");
    await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length > 0", undefined, { timeout: 60_000 });
    const events = await p.ev<any[]>(`fetch("api/events?run=" + encodeURIComponent(${JSON.stringify(MOVED)}) + "&cords=1").then((r) => r.json()).then((j) => j.events)`);
    const k = events.findIndex((e) => e.kind === "cable_overload" && e.t > 0);
    expect(k, "an overload after the start").toBeGreaterThanOrEqual(0);
    await p.page.locator("#eventList .event-item").nth(k).click();
    await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
    await p.frames();
    const m = await p.ev<any>("window.__involve.eventMark()");
    expect(m.mark.segment).toBe(0);
    expect(m.drawn.eventSegments?.length).toBeGreaterThan(0);
    const f = (await p.ev<any>("window.__involve.state()")).frame;
    const rope = (await p.ev<any[]>("window.__involve.ropes()"))[m.mark.cable];
    const end = rope.points.slice(-3);
    const tie = onBody(bodies[tip], pose(traj, tip, f), [0.1, 0, 0]);
    const e = dist(end, tie);
    console.log(`moved frame ${f}: the marked cord's end ${e.toExponential(2)} m from Tip's tie as its pose puts it`);
    expect(e).toBeLessThan(1e-6);
    await p.shot("moved_event");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
