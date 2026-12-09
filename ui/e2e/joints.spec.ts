// The joints of more than one coordinate drawn (rung AC.9, 1.19.0;
// ui/src/coords.ts): the ladder's gimbal (tests/ladders/gimbal/scene.json,
// a universal driven on its two angles), its dropped part
// (tests/ladders/dropped_part, a free body caught by a cord) and its
// conical pendulum (tests/ladders/conical_pendulum, a bob on a ball under
// a driven spindle), each run by this binary, and the scene crate's
// fixture of every kind (crates/scene/tests/fixtures/joints_scene.json) as
// a scene alone.  The scenes are read from there: one scene, the ladder's
// and this suite's.
//
// - The gimbal's cross laid at every checked frame: arm a along axis_a
//   through the point (the world's: the universal is on the world), arm b
//   through the point and along axis_b turned by the run's own pose
//   (trajectory.npz's Q, read here, not the app's), and that the run's
//   own turn about axis_a (tendon.npz's `q`, its column named by
//   meta.coords) turns axis_b as the universal's map says, R = rot(a,
//   alpha) rot(b, beta): R b = rot(a, alpha) b.
// - The conical pendulum's socket laid at its point turning with the
//   spindle (its first circle's first point R(Q_spindle) (0, r, 0) from
//   the point), its spoke along the bob's centre of mass turned by the
//   bob's pose.
// - The dropped part drawn as a body (its marker) with no joint mark.
// - The ladder's spun shaft (tests/ladders/spun_shaft, a cylindrical joint
//   spun by an angle table; rung AE.5, AC.10's note 6) opened: its bodies
//   drawn, its rail and ring shown in the colour chosen against the
//   shaft's own (theme.ts jointMarkColours) in each theme, no errors.
// - Hovered (1400 x 900) and tapped (360 x 740): the body named with every
//   coordinate, its rate and its drive, the run's own numbers at the
//   frame to the digits shown; read out on its card the same.
// - The scene alone: each kind where the scene lays it (the cylindrical's
//   rail along its axis through its position), named without the run's
//   numbers; the section's references the cylindrical's axis and the
//   universal's axis_a.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/joints/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, quatRotate, startServer, type Server, shoot } from "./support";
import { PALETTES, jointMarkColours } from "../src/theme";

const SHOTS = path.join(OUT, "joints");
const scenePath = (d: string): string => path.join(REPO, "tests", "ladders", d, "scene.json");
const FIXTURE = path.join(REPO, "crates", "scene", "tests", "fixtures", "joints_scene.json");
/** The most a drawn point may lie off where the run's pose puts it (m):
 *  the frames are float32 (pin.spec's ON_POSE, the same reasoning). */
const ON_POSE = 1e-6;
/** The most a drawn direction may lie off the one the run's numbers give
 *  (the sine of the angle between them): a float32 quaternion's component
 *  rounds at 6e-8, a direction turned by it to a few times that; a wrong
 *  frame, a wrong half or a turn not applied is off by a visible angle. */
const ON_DIR = 1e-5;
/** How close a number the tooltip shows is to the file's: the read-out's
 *  five significant figures (readout.ts fmtNumber), half a unit in the
 *  last place of the shown number at most, with the float32-free path
 *  (the coords series is the file's float64). */
const shownClose = (shown: number, want: number): boolean => Math.abs(shown - want) <= Math.max(Math.abs(want) * 1e-4, 1e-3);

type V3 = [number, number, number];
type Seg = [V3, V3];
interface Joints {
  drawn: { body: number; kind: string; parent: number; segments: Seg[] | null; parentSegments: number; radius: number; colour: string; chosen: boolean }[];
  bodies: { body: string; kind: string; names: string[] }[] | null;
  error: string | null;
  frame: { q: number[][]; v: number[][] } | null;
  dofs: { body: string; driven: boolean; coord?: string }[] | null;
}

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { gimbal: "", dropped: "", conical: "", spun: "", alone: "" };
const framesOf: Record<string, number> = {};
const gimbal = JSON.parse(fs.readFileSync(scenePath("gimbal"), "utf8"));
const fixture = JSON.parse(fs.readFileSync(FIXTURE, "utf8"));

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-joints-"));
  const write: [keyof typeof ids, string, boolean][] = [
    ["gimbal", fs.readFileSync(scenePath("gimbal"), "utf8"), true],
    ["dropped", fs.readFileSync(scenePath("dropped_part"), "utf8"), true],
    ["conical", fs.readFileSync(scenePath("conical_pendulum"), "utf8"), true],
    ["spun", fs.readFileSync(scenePath("spun_shaft"), "utf8"), true],
    ["alone", fs.readFileSync(FIXTURE, "utf8"), false],
  ];
  for (const [d, text, run] of write) {
    fs.mkdirSync(path.join(tmp, d));
    fs.writeFileSync(path.join(tmp, d, "scene.json"), text);
    if (!run) continue;
    try {
      // --no-check: the ladder's bodies carry no mesh, which the start
      // checks refuse for a moving body (examples/README.md)
      execFileSync(BINARY, ["run", path.join(tmp, d, "scene.json"), "--no-check"], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.readdirSync(path.join(tmp, d)).some((f) => f.endsWith(".isim")), `${d}: the run written`).toBe(true);
  }
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string; frames: number }[] };
  for (const [d, , run] of write) ids[d] = list.runs.find((r) => r.path.startsWith(`${d}/`) && (r.kind === "scene") === !run)?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  for (const r of list.runs) framesOf[r.id] = r.frames;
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
  async open(id: string, frame = 0): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    expect((await this.ev("window.__involve.state()")).error).toBeNull();
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  async seek(i: number, settle = 200): Promise<void> {
    await this.ev(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(settle);
  }
  async look(at: V3, d: number): Promise<void> {
    await this.ev(`window.__involve.focus(${at[0]}, ${at[1]}, ${at[2]}, ${d})`);
    await this.page.waitForTimeout(150);
  }
  joints(): Promise<Joints> {
    return this.ev("window.__involve.joints()");
  }
  toClient(p: V3): Promise<{ x: number; y: number }> {
    return this.ev(`window.__involve.toClient(${p[0]}, ${p[1]}, ${p[2]})`);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const dist = (a: V3, b: V3): number => Math.hypot(...sub(a, b));
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 => mul(a, 1 / Math.hypot(...a));
const mid = ([a, b]: Seg): V3 => mul(add(a, b), 0.5);
/** The sine of the angle between two lines' directions. */
const offDir = (a: V3, b: V3): number => Math.hypot(...cross(unit(a), unit(b)));
/** v turned by `angle` about the unit axis a (Rodrigues). */
const turnAbout = (v: V3, a: V3, angle: number): V3 => add(add(mul(v, Math.cos(angle)), mul(cross(a, v), Math.sin(angle))), mul(a, dot(a, v) * (1 - Math.cos(angle))));

/** The run's files, from its .isim. */
function files(dir: string): { traj: Npz; tendon: Npz } {
  const f = path.join(tmp, dir, fs.readdirSync(path.join(tmp, dir)).find((x) => x.endsWith(".isim"))!);
  return { traj: new Npz(f, "trajectory.npz"), tendon: new Npz(f, "tendon.npz") };
}

/** A run's poses and coordinates, read from its files here (not the
 *  app's): body b's rotation at frame f, and a coordinate's q and v by its
 *  meta.coords name (`Body:coord`). */
function runOf(dir: string): { Q: (f: number, b: number) => number[]; X: (f: number, b: number) => V3; q: (f: number, name: string) => number; v: (f: number, name: string) => number; drive: (f: number, name: string) => number; names: string[] } {
  const { traj, tendon } = files(dir);
  const X = traj.num("X");
  const Q = traj.num("Q");
  const B = traj.get("X").shape[1]!;
  const names = tendon.meta().coords as string[];
  const nq = tendon.get("q").shape[1]!;
  const col = (name: string): number => {
    const k = names.indexOf(name);
    expect(k, `${name} in meta.coords ${names}`).toBeGreaterThanOrEqual(0);
    return k;
  };
  const [q, v, d] = [tendon.num("q"), tendon.num("v"), tendon.num("drive")];
  return {
    Q: (f, b) => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!],
    X: (f, b) => [X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!],
    q: (f, name) => q[f * nq + col(name)]!,
    v: (f, name) => v[f * nq + col(name)]!,
    drive: (f, name) => d[f * nq + col(name)]!,
    names,
  };
}

/** A coordinate's line among the tooltip's or the card's lines: its
 *  value, rate and drive as shown (coords.ts coordLine). */
function lineOf(lines: readonly string[], name: string): { q: number; v: number; drive: string } {
  const re = new RegExp(`^${name}: (-?[\\d.]+) (deg|mm), rate (-?[\\d.]+) (?:deg|mm)/s, (drive .+|no drive)$`);
  const m = lines.map((l) => re.exec(l)).find((x) => x !== null) ?? null;
  expect(m, `${name} in ${JSON.stringify(lines)}`).not.toBeNull();
  return { q: Number(m![1]), v: Number(m![3]), drive: m![4]! };
}

/** The tooltip's lines (its `<br>`-separated words) and whether it shows. */
async function tipLines(p: Page): Promise<{ hidden: boolean; lines: string[] }> {
  return p.ev("(() => { const t = document.getElementById('tooltip'); return { hidden: t.hidden, lines: t.innerHTML.split('<br>').map((x) => { const d = document.createElement('div'); d.innerHTML = x; return d.textContent; }) }; })()");
}

test("the gimbal's universal drawn as its cross: arm a along axis_a, arm b along axis_b turned by the run's pose and by its own angle a", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.gimbal);
    const n = framesOf[ids.gimbal]!;
    const run = runOf("gimbal");
    const P = gimbal.bodies.findIndex((b: { name: string }) => b.name === "Platform");
    const [point, axisA, axisB] = [gimbal.bodies[P].point as V3, gimbal.bodies[P].axis_a as V3, gimbal.bodies[P].axis_b as V3];
    const first = await p.joints();
    expect(first.error, "the coords series is not refused").toBeNull();
    expect(first.bodies).toEqual([{ body: "Platform", kind: "universal", names: ["Platform:a", "Platform:b"] }]);
    expect(first.drawn.map((d) => [d.body, d.kind, d.parent, d.parentSegments])).toEqual([[P, "universal", -1, 1]]);
    // the joints' columns named by their coordinates, each driven
    expect(first.dofs).toEqual([
      { body: "Platform", driven: true, coord: "a" },
      { body: "Platform", driven: true, coord: "b" },
    ]);
    await p.look(point, 0.08);
    let worstAt = 0;
    let worstDir = 0;
    for (const i of [0, Math.round(n / 4), Math.round(n / 2), Math.round((3 * n) / 4), n - 1]) {
      await p.seek(i);
      const j = await p.joints();
      const d = j.drawn[0]!;
      expect(d.segments, `frame ${i}: drawn`).not.toBeNull();
      const [armA, armB] = d.segments as [Seg, Seg];
      // the frame's own coordinates the file's, number for number
      expect(j.frame, `frame ${i}`).toEqual({ q: [[run.q(i, "Platform:a"), run.q(i, "Platform:b")]], v: [[run.v(i, "Platform:a"), run.v(i, "Platform:b")]] });
      // arm a: the world's, along axis_a through the point, 2 r long
      worstAt = Math.max(worstAt, dist(mid(armA), point), dist(mid(armB), point));
      worstDir = Math.max(worstDir, offDir(sub(armA[1], armA[0]), axisA));
      expect(dist(armA[0], armA[1])).toBeCloseTo(2 * d.radius, 9);
      // arm b: the body's, axis_b turned by its pose (q0 the identity)...
      const Rb = quatRotate(run.Q(i, P), axisB) as V3;
      worstDir = Math.max(worstDir, offDir(sub(armB[1], armB[0]), Rb));
      // ...which is axis_b turned about axis_a by the run's own angle a
      worstDir = Math.max(worstDir, offDir(Rb, turnAbout(axisB, unit(axisA), run.q(i, "Platform:a"))));
    }
    console.log(`gimbal: the cross's middle ${worstAt.toExponential(2)} m off the point, its arms ${worstDir.toExponential(2)} off their directions`);
    expect(worstAt).toBeLessThanOrEqual(ON_POSE);
    expect(worstDir).toBeLessThanOrEqual(ON_DIR);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the conical pendulum's ball drawn as its socket: its circles turned with the spindle about the point, its spoke along the bob's turned hang", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.conical);
    const n = framesOf[ids.conical]!;
    const conical = JSON.parse(fs.readFileSync(scenePath("conical_pendulum"), "utf8"));
    const run = runOf("conical");
    const S = conical.bodies.findIndex((b: { name: string }) => b.name === "Spindle");
    const B = conical.bodies.findIndex((b: { name: string }) => b.name === "Bob");
    const point = conical.bodies[B].point as V3;
    const com = conical.bodies[B].com as V3;
    const d0 = (await p.joints()).drawn[0]!;
    expect([d0.body, d0.kind, d0.parent]).toEqual([B, "ball", S]);
    await p.look(point, 0.3);
    let worstAt = 0;
    let worstDir = 0;
    for (const i of [0, Math.round(n / 3), Math.round((2 * n) / 3), n - 1]) {
      await p.seek(i);
      const d = (await p.joints()).drawn[0]!;
      const segs = d.segments!;
      const socket = segs.slice(0, d.parentSegments);
      // every point of the socket r from the point, the first circle's
      // first point turned with the spindle
      for (const [a] of socket) worstAt = Math.max(worstAt, Math.abs(dist(a, point) - d.radius));
      worstAt = Math.max(worstAt, dist(socket[0]![0], add(point, quatRotate(run.Q(i, S), [0, d.radius, 0]) as V3)));
      // the spoke from the point along the hang the bob's pose turns
      const [foot, tip] = segs[d.parentSegments]!;
      worstAt = Math.max(worstAt, dist(foot, point));
      worstDir = Math.max(worstDir, offDir(sub(tip, foot), quatRotate(run.Q(i, B), com) as V3));
    }
    console.log(`conical_pendulum: the socket ${worstAt.toExponential(2)} m off, its spoke ${worstDir.toExponential(2)} off the bob's hang`);
    expect(worstAt).toBeLessThanOrEqual(ON_POSE);
    expect(worstDir).toBeLessThanOrEqual(ON_DIR);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`the gimbal's cross hovered and its body read out name every coordinate, its rate and its drive, the run's numbers, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      const n = framesOf[ids.gimbal]!;
      const i = Math.round(n / 2);
      await p.open(ids.gimbal, i);
      const run = runOf("gimbal");
      const P = gimbal.bodies.findIndex((b: { name: string }) => b.name === "Platform");
      await p.look(gimbal.bodies[P].point as V3, w < 600 ? 0.12 : 0.08);
      const armB = (await p.joints()).drawn[0]!.segments![1]!;
      const at = await p.toClient(add(armB[0], mul(sub(armB[1], armB[0]), 0.8)));
      if (tap) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(250);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.joint, JSON.stringify(pick)).toBe(0);
      expect(pick.chooses, "a click chooses its body").toEqual({ kind: "body", index: P });
      const tip = await tipLines(p);
      expect(tip.hidden).toBe(false);
      console.log(`${w} px, the gimbal: ${tip.lines.join(" | ")}`);
      expect(tip.lines[0]!.startsWith("Platform")).toBe(true);
      expect(tip.lines).toContain("universal joint: a about (0 0 1), b about (1 0 0), through (0 0 0)");
      const deg = 180 / Math.PI;
      for (const c of ["a", "b"]) {
        const l = lineOf(tip.lines, c);
        expect(shownClose(l.q, run.q(i, `Platform:${c}`) * deg), `${c}: ${l.q} against ${run.q(i, `Platform:${c}`) * deg}`).toBe(true);
        expect(shownClose(l.v, run.v(i, `Platform:${c}`) * deg), `${c} rate: ${l.v} against ${run.v(i, `Platform:${c}`) * deg}`).toBe(true);
        expect(l.drive.startsWith("drive "), "a drive names each").toBe(true);
      }
      await p.shot(`gimbal_hover_${w}`);
      // read out on its card: the same lines (a tap has chosen it already:
      // let go first, so choosing it is not a second tap letting it go)
      await p.ev("window.__involve.choose(null)");
      await p.ev(`window.__involve.choose('body', ${P})`);
      await p.page.waitForTimeout(200);
      const r = await p.ev<{ value: { title: string; lines: string[] } | null; shown: string | null }>("window.__involve.readout()");
      expect(r.value!.title).toBe("Platform (universal)");
      expect(r.value!.lines.join("\n")).not.toContain("no joint to measure");
      for (const c of ["a", "b"]) {
        const l = lineOf(r.value!.lines, c);
        expect(shownClose(l.q, run.q(i, `Platform:${c}`) * deg)).toBe(true);
        expect(shownClose(l.v, run.v(i, `Platform:${c}`) * deg)).toBe(true);
      }
      expect((await p.joints()).drawn[0]!.chosen, "its cross marked with its body").toBe(true);
      await p.shot(`gimbal_readout_${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("the dropped part drawn as a body with no joint mark, hovered and read out with its six coordinates, the run's numbers", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const n = framesOf[ids.dropped]!;
    const i = Math.round(n / 2);
    await p.open(ids.dropped, i);
    const run = runOf("dropped");
    const j = await p.joints();
    expect(j.bodies).toEqual([{ body: "Part", kind: "free", names: ["x", "y", "z", "rx", "ry", "rz"].map((c) => `Part:${c}`) }]);
    expect(j.drawn.map((d) => [d.kind, d.segments, d.parentSegments])).toEqual([["free", null, 0]]);
    const B = j.drawn[0]!.body;
    // drawn as a body: its marker (no mesh) at its centre of mass
    const markers = await p.ev<{ body: number }[]>("window.__involve.markers()");
    expect(markers.map((m) => m.body)).toContain(B);
    await p.look(run.X(i, B), 0.1);
    await p.ev(`window.__involve.choose('body', ${B})`);
    await p.page.waitForTimeout(200);
    const r = await p.ev<{ value: { title: string; lines: string[] } }>("window.__involve.readout()");
    const text = r.value.lines;
    console.log(`dropped_part, frame ${i}: ${text.join(" | ")}`);
    expect(r.value.lines[0]).toBe("free body: x y z its centre of mass's travel, rx ry rz its turn");
    for (const c of ["x", "y", "z", "rx", "ry", "rz"]) {
      const l = lineOf(text, c);
      const scale = ["x", "y", "z"].includes(c) ? 1000 : 180 / Math.PI;
      expect(shownClose(l.q, run.q(i, `Part:${c}`) * scale), `${c}: ${l.q} against ${run.q(i, `Part:${c}`) * scale}`).toBe(true);
      expect(shownClose(l.v, run.v(i, `Part:${c}`) * scale), `${c} rate: ${l.v} against ${run.v(i, `Part:${c}`) * scale}`).toBe(true);
      expect(l.drive).toBe("no drive");
    }
    // the centre of mass's travel is what the frames say it is: X - X0
    expect(shownClose(lineOf(text, "z").q, (run.X(i, B)[2] - run.X(0, B)[2]) * 1000)).toBe(true);
    // hovered at its marker: the same lines in its tooltip
    const at = await p.toClient(run.X(i, B));
    let tipText: string[] = [];
    search: for (let rr = 0; rr <= 16; rr += 2)
      for (let a = 0; a < 8; a++) {
        await p.page.mouse.move(at.x + rr * Math.cos((a * Math.PI) / 4), at.y + rr * Math.sin((a * Math.PI) / 4));
        await p.page.waitForTimeout(120);
        const tip = await tipLines(p);
        tipText = tip.hidden ? [] : tip.lines;
        if (tipText[0]?.startsWith("Part")) break search;
      }
    expect(tipText[0]?.startsWith("Part"), tipText.join(" | ")).toBe(true);
    for (const c of ["x", "rz"]) expect(lineOf(tipText, c).q).toBe(lineOf(text, c).q);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the spun shaft's run opened: its bodies drawn, its cylindrical joint's rail and ring shown in a colour chosen against the shaft's in each theme, no errors", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const n = framesOf[ids.spun]!;
    expect(n, "the run has frames").toBeGreaterThan(1);
    const i = Math.round(n / 2);
    await p.open(ids.spun, i);
    const run = runOf("spun");
    const scene = JSON.parse(fs.readFileSync(scenePath("spun_shaft"), "utf8"));
    const S = scene.bodies.findIndex((b: { kind: string }) => b.kind === "cylindrical");
    const shaft = scene.bodies[S].name as string;
    // the bodies drawn: one a body of the scene, each shown, the shaft's
    // marker (the ladder's bodies carry no mesh) at its pose
    const bodies = await p.ev<{ name: string; visible: boolean }[]>("window.__involve.viewer.bodies.map((b) => ({ name: b.info.name, visible: b.visible }))");
    expect(bodies).toEqual(scene.bodies.map((b: { name: string }) => ({ name: b.name, visible: true })));
    const markers = await p.ev<{ body: number }[]>("window.__involve.markers()");
    expect(markers.map((m) => m.body)).toContain(S);
    // the joint: its coordinates the file's names, its mark drawn, the
    // parent's half (the rail) and its own (the ring and spoke)
    const j = await p.joints();
    expect(j.error, "the coords series is not refused").toBeNull();
    expect(j.bodies).toEqual([{ body: shaft, kind: "cylindrical", names: run.names.filter((c) => c.startsWith(`${shaft}:`)) }]);
    const d = j.drawn.find((x) => x.body === S)!;
    expect([d.kind, d.parent], JSON.stringify(j.drawn)).toEqual(["cylindrical", -1]);
    expect(d.segments, "the mark drawn").not.toBeNull();
    expect(d.parentSegments, "the rail").toBeGreaterThan(0);
    expect(d.segments!.length, "the ring and its spoke").toBeGreaterThan(d.parentSegments);
    for (const [a, b] of d.segments!) for (const v of [...a, ...b]) expect(Number.isFinite(v)).toBe(true);
    // the frame's coordinates are the file's
    expect(j.frame!.q[0]).toEqual(run.names.filter((c) => c.startsWith(`${shaft}:`)).map((c) => run.q(i, c)));
    // the mark's colour chosen against the shaft's own, in each theme
    const body = await p.ev<string>(`window.__involve.viewer.bodies[${S}].info.color ?? window.__involve.viewer.bodies[${S}].info.colour`);
    for (const t of ["dark", "light"] as const) {
      await p.ev(`window.__involve.showTheme(${JSON.stringify(t)})`);
      await p.page.waitForTimeout(150);
      const drawn = (await p.joints()).drawn.find((x) => x.body === S)!;
      const want = jointMarkColours(PALETTES[t], body).line.colour;
      console.log(`spun_shaft, ${t}: the shaft ${body}, its mark drawn ${drawn.colour} (theme.ts: ${want})`);
      expect(drawn.colour, t).toBe(want);
      expect(drawn.colour, `${t}: not the body's own colour`).not.toBe(body);
    }
    await p.ev("window.__involve.showTheme(null)");
    const r = d.radius;
    await p.look(d.segments![d.parentSegments]![0], 8 * r);
    await p.shot("spun_shaft");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a scene alone: each kind where the scene lays it, named without a run's numbers; the section takes the cylindrical's axis and the universal's axis_a", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.alone);
    const names: string[] = fixture.bodies.map((b: { name: string }) => b.name);
    const at = (n: string): any => fixture.bodies[names.indexOf(n)];
    const j = await p.joints();
    expect(j.bodies, "no run, no series").toBeNull();
    const by = new Map(j.drawn.map((d) => [names[d.body]!, d]));
    expect([...by.keys()].sort()).toEqual(["Cross", "Part", "Shaft", "Socket"]);
    expect(by.get("Part")!.segments, "a free body: no mark").toBeNull();
    // the universal's cross at its point, its arms along its axes
    const cross0 = by.get("Cross")!.segments!;
    expect(dist(mid(cross0[0]!), at("Cross").point)).toBeLessThanOrEqual(ON_POSE);
    expect(offDir(sub(cross0[0]![1], cross0[0]![0]), at("Cross").axis_a)).toBeLessThanOrEqual(ON_DIR);
    expect(offDir(sub(cross0[1]![1], cross0[1]![0]), at("Cross").axis_b)).toBeLessThanOrEqual(ON_DIR);
    // the ball's socket at its point, on its parent the universal
    const sock = by.get("Socket")!;
    expect(names[sock.parent]).toBe("Cross");
    for (const [a] of sock.segments!.slice(0, sock.parentSegments)) expect(Math.abs(dist(a, at("Socket").point) - sock.radius)).toBeLessThanOrEqual(ON_POSE);
    // the cylindrical's rail along its axis through its position
    const rail = by.get("Shaft")!.segments![0]!;
    expect(dist(mid(rail), at("Shaft").position)).toBeLessThanOrEqual(ON_POSE);
    expect(offDir(sub(rail[1], rail[0]), at("Shaft").axis)).toBeLessThanOrEqual(ON_DIR);
    // read out without a run's numbers
    await p.ev(`window.__involve.choose('body', ${names.indexOf("Shaft")})`);
    await p.page.waitForTimeout(150);
    const r = await p.ev<{ value: { lines: string[] } }>("window.__involve.readout()");
    expect(r.value.lines).toEqual(["cylindrical joint: turns about and travels along (0 1 0)", "turn, travel: none in a scene alone (open its run to see them)"]);
    // the section's references: the cylindrical's and the universal's
    const sec = await p.ev<{ options: { key: string; label: string }[] }>("window.__involve.section()");
    expect(sec.options.map((o) => o.label)).toEqual(expect.arrayContaining(["Cross (universal)", "Shaft (cylindrical)"]));
    expect(sec.options.map((o) => o.label)).not.toContain("Socket (ball)");
    expect(sec.options.map((o) => o.label)).not.toContain("Part (free)");
    await p.ev(`window.__involve.focus(0.2, 0, 0.05, 0.6)`);
    await p.page.waitForTimeout(150);
    await p.shot("alone");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    test(`screenshots of the gimbal and the dropped part, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        await p.open(ids.gimbal, Math.round(framesOf[ids.gimbal]! / 2));
        const P = gimbal.bodies.findIndex((b: { name: string }) => b.name === "Platform");
        await p.look(gimbal.bodies[P].point as V3, w < 600 ? 0.12 : 0.08);
        await p.shot(`shot_gimbal_${w}_${scheme}`);
        // its body chosen: the cross marked with it
        await p.ev(`window.__involve.choose('body', ${P})`);
        await p.page.waitForTimeout(150);
        expect((await p.joints()).drawn[0]!.chosen).toBe(true);
        await p.shot(`shot_gimbal_chosen_${w}_${scheme}`);
        const i = Math.round(framesOf[ids.dropped]! / 2);
        await p.open(ids.dropped, i);
        const run = runOf("dropped");
        const B = (await p.joints()).drawn[0]!.body;
        await p.look(run.X(i, B), w < 600 ? 0.4 : 0.3);
        await p.shot(`shot_dropped_${w}_${scheme}`);
        await p.ev(`window.__involve.choose('body', ${B})`);
        await p.page.waitForTimeout(150);
        await p.shot(`shot_dropped_chosen_${w}_${scheme}`);
        await p.open(ids.conical, Math.round(framesOf[ids.conical]! / 2));
        await p.look([0, 0, -0.05], w < 600 ? 0.4 : 0.3);
        await p.shot(`shot_conical_${w}_${scheme}`);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
      } finally {
        await p.close();
      }
    });
  }
}
