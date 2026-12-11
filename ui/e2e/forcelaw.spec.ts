// The force laws drawn (rung AD.7, 1.20.0; ui/src/forcelaw.ts): the
// ladder's three cases, each read from tests/ladders and run by this binary
// - magnet_latch: a door on a slide held against its seat by a magnet, a
//   load rising until the magnet lets go (magnet_release);
// - damper_terminal: a part falling on a slide against an air damper to its
//   terminal speed, the damper's rod running far out of its cylinder;
// - bumper_settle: a part dropped onto a bumper, settling on it
//   (bumper_strike);
// and the bumper's scene alone.
//
// - The glyphs, at the run's own poses (trajectory.npz, read here, not the
//   app's) and lengths (tendon.npz's force_law_length): each glyph's two
//   points where the poses put them; a magnet's two faces exactly the run's
//   gap apart; a damper's cylinder a fixed share of its length at the lay,
//   its piston where forcelaw.ts pistonAt puts it for the run's length, its
//   rod ending on body_b's point; a bumper's pad face at its free length
//   (the server's rest_length) while the run's length is longer, at that
//   length while shorter; each in its kind's colour, the server's.
// - Hovered (1400 x 900) and tapped (360 x 740): named with its kind's law
//   and its force and length, the run's own numbers.
// - Listed (a Force laws section, its count, show and hide, the card's
//   line), selected from its row, read out, its force plotted by default
//   (the file's numbers), compared against a pinned frame.
// - magnet_release and bumper_strike: each one's values in the settings'
//   units, its Frame selecting the force law and drawing the event's dot
//   at the glyph's own place at that frame.
// - A scene alone: listed, its glyph drawn at the scene's poses, no force,
//   read out as none.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/forcelaw/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, openRun, quatRotate, showingServed, startServer, type Server, shoot } from "./support";
import { FORCE_GLYPH_SCENE_FRACTION, forceDisplayWords } from "../src/forcelaw";
import { fmtLength } from "../src/units";
import { DAMPER_CYLINDER_SHARE, SIDE_LINES, pistonAt } from "../src/forcelaw";

const SHOTS = path.join(OUT, "forcelaw");
const CASES = ["magnet_latch", "damper_terminal", "bumper_settle"] as const;
type Case = (typeof CASES)[number];
const sceneFile = (c: string): string => path.join(REPO, "tests", "ladders", c, "scene.json");
/** The most a drawn point may lie off where the run's pose puts it (m):
 *  the glyph is laid from the frames' float32 poses, the run's own lengths
 *  are float64 (law.spec's ON_POSE, the same reasoning). */
const ON_POSE = 1e-6;
/** The most a tooltip's or a row's number may differ from the file's: the
 *  words round to 3 or 4 significant figures. */
const WORDS = 5e-3;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids: Record<Case | "alone", string> = { magnet_latch: "", damper_terminal: "", bumper_settle: "", alone: "" };
const scenes = Object.fromEntries(CASES.map((c) => [c, JSON.parse(fs.readFileSync(sceneFile(c), "utf8"))])) as Record<Case, any>;
const framesOf: Record<string, number> = {};
const bodyIndex = (sc: { bodies: { name: string }[] }, n: string | undefined): number => (n === undefined ? -1 : sc.bodies.findIndex((b) => b.name === n));

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-forcelaw-"));
  const write: [string, string, boolean][] = [...CASES.map((c): [string, string, boolean] => [c, fs.readFileSync(sceneFile(c), "utf8"), true]), ["alone", fs.readFileSync(sceneFile("bumper_settle"), "utf8"), false]];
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
  for (const [d, , run] of write) (ids as Record<string, string>)[d] = list.runs.find((r) => r.path.startsWith(`${d}/`) && (r.kind === "scene") === !run)?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  for (const r of list.runs) framesOf[r.id] = r.frames;
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface ForcesSeen {
  forces: { name: string; kind: string; lines: V3[][] | null; ends: [V3, V3] | null; dot: V3 | null; lay: number; size: number; colour: string | null; force: number | null; length: number | null }[];
  mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  info: { name: string; kind: string; body_a: string; body_a_index: number; body_b: string | null; body_b_index: number | null; point_a: V3; point_b: V3; rest_length: number | null; color: string | null }[];
  names: string[] | null;
  error: string | null;
  marked: number | null;
  visible: boolean[];
  rows: string[];
}

/** The server's own answer for the force law (read here, not through the
 *  app). */
async function forceAnswer(id: string): Promise<{ name: string; kind: string; rest_length?: number | null; color: string }> {
  const a = (await (await fetch(`${server.url}api/nodes?run=${encodeURIComponent(id)}&forces=1&looks=1`)).json()) as { forces: { name: string; kind: string; rest_length?: number | null; color: string }[] };
  expect(a.forces).toHaveLength(1);
  return a.forces[0]!;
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
  async seek(i: number, settle = 150): Promise<void> {
    await this.ev(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(settle);
  }
  async look(at: V3, d: number): Promise<void> {
    await this.ev(`window.__involve.focus(${at[0]}, ${at[1]}, ${at[2]}, ${d})`);
    await this.page.waitForTimeout(150);
  }
  forces(): Promise<ForcesSeen> {
    return this.ev("window.__involve.forces()");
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
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const dist = (a: V3, b: V3): number => Math.hypot(...sub(a, b));

/** A closed circle's centre: its points' mean, the closing one left out. */
const centre = (pts: V3[]): V3 => {
  const ring = pts.slice(0, -1);
  return [0, 1, 2].map((i) => ring.reduce((s, p) => s + p[i]!, 0) / ring.length) as V3;
};

/** The run's tendon.npz force law arrays, a frame each, and its
 *  trajectory. */
function series(c: Case): { force: (i: number) => number; length: (i: number) => number; frames: number; traj: Npz } {
  const f = path.join(tmp, c, fs.readdirSync(path.join(tmp, c)).find((x) => x.endsWith(".isim"))!);
  const t = new Npz(f, "tendon.npz");
  const force = t.num("force_law_force");
  const length = t.num("force_law_length");
  return { force: (i) => force[i]!, length: (i) => length[i]!, frames: force.length, traj: new Npz(f, "trajectory.npz") };
}

/** A body's pose at a frame, from trajectory.npz (read here, not the
 *  app's): a body-frame point placed (X + R(Q) (p - com)); a world point
 *  (no body) as written. */
async function poses(traj: Npz, id: string): Promise<(f: number, b: number, p: V3) => V3> {
  const X = traj.num("X");
  const Q = traj.num("Q");
  const B = traj.get("X").shape[1]!;
  const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(id)}&chain=1`)).json()) as { bodies: { com: V3 | null }[] };
  const q = (f: number, b: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
  return (f, b, p) => (b < 0 ? p : add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(q(f, b), sub(p, run.bodies[b]!.com ?? [0, 0, 0])) as V3));
}

/** A distance to look at a glyph from that shows it whole: three times
 *  its farthest drawn point from its dot (the glyph's size follows the
 *  scene's, the spring's rule, so no fixed distance frames every run). */
function framing(d: { lines: V3[][] | null; dot: V3 | null }): number {
  let r = 0;
  for (const line of d.lines ?? []) for (const q of line) r = Math.max(r, dist(q, d.dot!));
  return 3 * Math.max(r, 1e-3);
}

/** The run's events of a kind (`/api/events`). */
async function eventsOf(id: string): Promise<{ t: number; kind: string; values: Record<string, number | string> }[]> {
  return ((await (await fetch(`${server.url}api/events?run=${encodeURIComponent(id)}`)).json()) as { events: { t: number; kind: string; values: Record<string, number | string> }[] }).events;
}

/** A force from words: N or mN. */
const newtons = (s: string): number => {
  const m = /^(-?[\d.e+-]+) (mN|N)$/.exec(s.trim());
  expect(m, s).not.toBeNull();
  return Number(m![1]) / (m![2] === "mN" ? 1000 : 1);
};
/** A length from words: mm (the settings' default). */
const metres = (s: string): number => {
  const m = /^(-?[\d.e+-]+) mm$/.exec(s.trim());
  expect(m, s).not.toBeNull();
  return Number(m![1]) / 1000;
};
const near = (got: number, want: number): boolean => Math.abs(got - want) <= Math.max(WORDS * Math.abs(want), 1e-9);

/** Frames to look at: the first, a third in, the event's (or the middle)
 *  and the last. */
async function framesToCheck(c: Case): Promise<number[]> {
  const n = framesOf[ids[c]]!;
  const ev = (await eventsOf(ids[c])).find((e) => e.kind === "magnet_release" || e.kind === "bumper_strike");
  const at = ev ? Math.round(ev.t * scenes[c].scenario.output_rate) : Math.round(n / 2);
  return [...new Set([0, Math.round(n / 3), at, n - 1])].filter((i) => i >= 0 && i < n);
}

for (const c of CASES) {
  test(`${c}: its glyph between the run's points every frame looked at, shaped by the run's length, in its kind's colour`, async ({ browser }) => {
    const p = await Page.make(browser);
    try {
      await p.open(ids[c]);
      const sc = scenes[c];
      const law = sc.tendons.forces[0];
      const A = bodyIndex(sc, law.body_a);
      const B = bodyIndex(sc, law.body_b);
      const s = series(c);
      const n = framesOf[ids[c]]!;
      expect(s.frames).toBe(n);
      const pose = await poses(s.traj, ids[c]);
      const ans = await forceAnswer(ids[c]);
      const first = await p.forces();
      expect(first.error, "the force laws' series is not refused").toBeNull();
      expect(first.names).toEqual([law.name]);
      expect(first.info.map((f) => [f.name, f.kind, f.body_a, f.body_a_index, f.body_b, f.body_b_index])).toEqual([[law.name, law.kind, law.body_a, A, law.body_b ?? null, B < 0 ? null : B]]);
      // its length at the scene's lay: the run's frame 0 is the scene's lay
      const lay = dist(pose(0, A, law.point_a), pose(0, B, law.point_b));
      expect(Math.abs(first.forces[0]!.lay - lay), `its lay ${first.forces[0]!.lay} against the run's ${lay}`).toBeLessThanOrEqual(ON_POSE);
      for (const i of await framesToCheck(c)) {
        await p.seek(i);
        const d = (await p.forces()).forces[0]!;
        expect(d.lines, `frame ${i}: drawn`).not.toBeNull();
        const a = pose(i, A, law.point_a);
        const b = pose(i, B, law.point_b);
        expect(dist(d.ends![0], a), `frame ${i}: body_a's point`).toBeLessThanOrEqual(ON_POSE);
        expect(dist(d.ends![1], b), `frame ${i}: body_b's point`).toBeLessThanOrEqual(ON_POSE);
        // the reading drawn for is the file's, number for number
        expect(d.force).toBe(s.force(i));
        expect(d.length).toBe(s.length(i));
        const L = s.length(i);
        expect(Math.abs(dist(a, b) - L), `frame ${i}: the run's length between the points`).toBeLessThanOrEqual(ON_POSE);
        const u = mul(sub(b, a), 1 / dist(a, b));
        const along = (q: V3): number => dot(sub(q, a), u);
        if (law.kind === "magnet") {
          // the two faces exactly the run's gap apart
          const fa = centre(d.lines![0]!);
          const fb = centre(d.lines![2 + SIDE_LINES]!);
          expect(Math.abs(along(fa)), `frame ${i}: body_a's face at its point`).toBeLessThanOrEqual(ON_POSE);
          expect(Math.abs(along(fb) - along(fa) - L), `frame ${i}: the faces ${along(fb) - along(fa)} apart, the gap ${L}`).toBeLessThanOrEqual(ON_POSE);
          console.log(`${c}: frame ${i}, gap ${L} m, the faces ${along(fb) - along(fa)} m apart`);
        } else if (law.kind === "damper") {
          const want = pistonAt(L, lay);
          const mouth = centre(d.lines![1]!);
          const piston = centre(d.lines![2 + SIDE_LINES]!);
          const rod = d.lines![3 + SIDE_LINES]!;
          expect(Math.abs(along(mouth) - DAMPER_CYLINDER_SHARE * lay), `frame ${i}: the cylinder's mouth`).toBeLessThanOrEqual(ON_POSE);
          expect(Math.abs(along(piston) - want.piston), `frame ${i}: the piston at ${along(piston)}, pistonAt's ${want.piston}`).toBeLessThanOrEqual(ON_POSE);
          expect(dist(rod[rod.length - 1]!, b), `frame ${i}: the rod on body_b's point`).toBeLessThanOrEqual(ON_POSE);
          console.log(`${c}: frame ${i}, length ${L} m, the cylinder ${along(mouth)} m, the piston at ${along(piston)} m, the rod ${L - along(piston)} m`);
        } else {
          const L0 = ans.rest_length!;
          const face = centre(d.lines![1]!);
          const want = Math.min(L, L0);
          expect(Math.abs(along(face) - want), `frame ${i}: the pad's face at ${along(face)}, ${L < L0 ? "pressed to the length" : "its free length"} ${want}`).toBeLessThanOrEqual(ON_POSE);
          console.log(`${c}: frame ${i}, length ${L} m, L0 ${L0} m, the face at ${along(face)} m (${L < L0 ? "closed" : "open"})`);
        }
        expect(d.colour, "its kind's colour, the server's").toBe(ans.color);
      }
      const end = (await p.forces()).forces[0]!;
      await p.look(end.dot!, framing(end));
      await p.shot(`${c}_end`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`each force law hovered names its law, its force and its length, the run's numbers, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      for (const c of CASES) {
        const sc = scenes[c];
        const law = sc.tendons.forces[0];
        const s = series(c);
        const n = framesOf[ids[c]]!;
        const i = Math.round((2 * n) / 3);
        await p.open(ids[c], i);
        const d0 = (await p.forces()).forces[0]!;
        await p.look(d0.dot!, framing(d0) * (w < 600 ? 1.5 : 1));
        const d = (await p.forces()).forces[0]!;
        const at = await p.toClient(d.dot!);
        if (tap) await p.page.touchscreen.tap(at.x, at.y);
        else await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(250);
        const pk = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pk.force, JSON.stringify(pk)).toBe(0);
        expect(pk.chooses, "a click chooses the force law").toEqual({ kind: "force_law", index: 0 });
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden).toBe(false);
        console.log(`${w} px, ${c} at frame ${i}: ${tip.text}`);
        expect(tip.text.startsWith(law.name)).toBe(true);
        expect(tip.text).toContain(`${law.kind}, `);
        expect(tip.text).toContain(`${law.body_a} to ${law.body_b ?? "the world"}`);
        const m = new RegExp(`: force (-?[\\d.e+-]+ m?N), (gap|length) (-?[\\d.e+-]+ mm)`).exec(tip.text);
        expect(m, tip.text).not.toBeNull();
        expect(near(newtons(m![1]!), s.force(i)), `force ${m![1]} against the run's ${s.force(i)}`).toBe(true);
        expect(m![2]).toBe(law.kind === "magnet" ? "gap" : "length");
        expect(near(metres(m![3]!), s.length(i)), `length ${m![3]} against the run's ${s.length(i)}`).toBe(true);
        expect(tip.text).toContain("by its kind");
        const fs2 = await p.forces();
        expect(fs2.marked, "marked as hovered").toBe(0);
        expect(fs2.rows[0], "and its row").toContain("hovered");
        await p.shot(`hover_${c}_${w}`);
      }
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("listed with show and hide, selected from its row, read out, its force plotted, compared against a pinned frame", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const c = "bumper_settle";
    const sc = scenes[c];
    const law = sc.tendons.forces[0];
    const s = series(c);
    const n = framesOf[ids[c]]!;
    const i = n - 1;
    await p.open(ids[c], i);
    await p.ev(`window.__involve.togglePanel("bodies")`);
    const head = p.page.locator("#secForces");
    await expect(head).toContainText("Force laws");
    const row = p.page.locator("#forceList .component-item").first();
    await expect(row).toBeVisible();
    expect(await p.page.locator("#forceCount").textContent()).toBe("1");
    const title = await row.locator(".component-name").getAttribute("title");
    expect(title).toMatch(new RegExp(`^${law.name}: bumper, k `));
    const card = (): Promise<string[]> => p.ev("[...document.querySelectorAll('#infoText .count')].map((e) => e.textContent)");
    expect(await card()).toContain("Force laws: 1");
    // hidden and shown by its box
    await row.locator("input[type=checkbox]").uncheck();
    await p.page.waitForTimeout(100);
    expect((await p.forces()).forces[0]!.lines, "hidden: not drawn").toBeNull();
    expect((await p.forces()).visible).toEqual([false]);
    expect(await card()).toContain("Force laws: 1 (0 of 1 shown)");
    await p.shot("force_hidden");
    await row.locator("input[type=checkbox]").check();
    await p.page.waitForTimeout(100);
    expect((await p.forces()).forces[0]!.lines, "shown again").not.toBeNull();
    // the pointer on its row marks it in the view
    await row.hover();
    await p.page.waitForTimeout(100);
    expect((await p.forces()).marked).toBe(0);
    // chosen from its row: read out, its force plotted (a spring's rule)
    await row.locator(".component-name").click();
    await p.page.waitForTimeout(250);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe("force_law:0");
    const mk = (await p.forces()).mark;
    expect(mk, "the selected force law's glyph drawn again").not.toBeNull();
    expect(mk!.index).toBe(0);
    const ro = await p.ev<{ shown: string }>("window.__involve.readout()");
    console.log(`the bumper's read-out: ${ro.shown}`);
    expect(ro.shown).toContain(`${law.name} (bumper)`);
    expect(ro.shown).toMatch(/force: -?[\d.]+ m?N, closed/);
    expect(ro.shown).toMatch(/length: [\d.]+ mm/);
    const plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key).toBe("force_law_force:0");
    for (const k of [0, Math.round(n / 2), i]) expect(plot.values[k]).toBe(s.force(k));
    // pinned at frame 0 and compared: its force and length
    await p.ev("window.__involve.setPin(0)");
    await p.page.waitForTimeout(250);
    const cmp = await p.ev<string>("document.getElementById('readoutLines').textContent");
    expect(cmp).toContain("pinned frame 0");
    expect(cmp).toMatch(/force: .* now, .* pinned, difference/);
    expect(cmp).toMatch(/length: .* now, .* pinned, difference/);
    await p.shot("force_chosen_compared");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [c, kind] of [
  ["magnet_latch", "magnet_release"],
  ["bumper_settle", "bumper_strike"],
] as const) {
  test(`${kind}: its values in the settings' units, its Frame selecting the force law, the event's dot at its glyph`, async ({ browser }) => {
    const p = await Page.make(browser);
    try {
      const sc = scenes[c];
      const law = sc.tendons.forces[0];
      const A = bodyIndex(sc, law.body_a);
      const B = bodyIndex(sc, law.body_b);
      const s = series(c);
      const pose = await poses(s.traj, ids[c]);
      const ans = await forceAnswer(ids[c]);
      await p.open(ids[c]);
      const ev = (await eventsOf(ids[c])).filter((e) => e.kind === kind);
      expect(ev.length, `${c}: its ${kind}`).toBeGreaterThan(0);
      const e = ev[0]!;
      expect(e.values.force_law).toBe(law.name);
      await p.ev(`window.__involve.togglePanel("controls")`);
      const rows = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
      const k = rows.findIndex((t) => t.includes(kind));
      expect(k, JSON.stringify(rows)).toBeGreaterThanOrEqual(0);
      console.log(`${kind}'s row: ${rows[k]}`);
      // its forces in N and its lengths in mm, the file's numbers turned
      for (const [key, v] of Object.entries(e.values)) {
        if (typeof v !== "number") continue;
        const m = new RegExp(`${key} (-?[\\d.e+-]+ (?:m?N|mm))`).exec(rows[k]!);
        if (["pull", "threshold"].includes(key)) expect(near(newtons(m![1]!), v), `${key} ${m?.[1]} against ${v}`).toBe(true);
        if (["gap", "length", "rest_length"].includes(key)) expect(near(metres(m![1]!), v), `${key} ${m?.[1]} against ${v}`).toBe(true);
      }
      await p.page.locator("#eventList .event-item").nth(k).click();
      await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
      await p.page.click("#eventFrame");
      await p.page.waitForTimeout(400);
      expect((await p.ev<any>("window.__involve.selection()")).key, `${kind}: the force law selected`).toBe("force_law:0");
      const em = await p.ev<any>("window.__involve.eventMark()");
      expect(em.mark.force, JSON.stringify(em.mark)).toBe(0);
      expect(em.mark.body, "no body boxed: the dot says where").toBeNull();
      const f = (await p.ev<any>("window.__involve.state()")).frame as number;
      const dotAt = em.drawn.eventDot as V3 | null;
      expect(dotAt, `${kind}: its dot`).not.toBeNull();
      // where the glyph puts it at that frame, from the run's poses: a
      // magnet's gap's middle, a bumper's pad face
      const a = pose(f, A, law.point_a);
      const b = pose(f, B, law.point_b);
      const L = dist(a, b);
      const u = mul(sub(b, a), 1 / L);
      const want = law.kind === "magnet" ? add(a, mul(u, L / 2)) : add(a, mul(u, Math.min(L, ans.rest_length!)));
      expect(dist(dotAt!, want), `${kind}: the dot at its glyph at frame ${f}`).toBeLessThanOrEqual(ON_POSE);
      expect(em.title).toContain(`${law.name}, at its glyph`);
      await p.look(want, framing((await p.forces()).forces[0]!));
      await p.shot(`event_${kind}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("a scene alone: listed, its glyph drawn at the scene's poses, no force, read out as none", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.alone);
    const sc = scenes.bumper_settle;
    const law = sc.tendons.forces[0];
    const ans = await forceAnswer(ids.alone);
    const f = await p.forces();
    expect(f.info.map((x) => x.name)).toEqual([law.name]);
    expect(f.names, "no run").toBeNull();
    const d = f.forces[0]!;
    expect(d.lines, "its glyph drawn where the scene lays it").not.toBeNull();
    // the part at its scene pose (the origin, unturned): its points the
    // scene's own
    expect(dist(d.ends![0], law.point_a)).toBeLessThanOrEqual(ON_POSE);
    expect(dist(d.ends![1], law.point_b)).toBeLessThanOrEqual(ON_POSE);
    // laid open: its face at its free length, the server's
    const L = dist(law.point_a, law.point_b);
    expect(L).toBeGreaterThan(ans.rest_length!);
    const u = mul(sub(law.point_b, law.point_a), 1 / L);
    expect(Math.abs(dot(sub(centre(d.lines![1]!), law.point_a), u) - ans.rest_length!)).toBeLessThanOrEqual(ON_POSE);
    expect(d.force, "no run, no force").toBeNull();
    await p.ev("window.__involve.choose('force_law', 0)");
    await p.page.waitForTimeout(150);
    const ro = await p.ev<string>("document.getElementById('readout').textContent");
    expect(ro).toContain("none in a scene alone");
    await p.look(d.dot!, framing(d));
    await p.shot("bumper_alone");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a server that refuses forces: the rest drawn, no force law, the app goes on", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // a server before 1.20.0 refuses the parameter by name (422), on the
    // nodes and on the turns alike: each refused once, never asked again
    const refused = { nodes: 0, turns: 0 };
    for (const ep of ["nodes", "turns"] as const) {
      await p.page.route(`**/api/${ep}?*`, (r) => {
        if (!/[?&]forces=/.test(r.request().url())) return r.continue();
        refused[ep]++;
        return r.fulfill({ status: 422, contentType: "application/json", body: JSON.stringify({ detail: [{ type: "extra", loc: ["query", "forces"] }] }) });
      });
    }
    await p.open(ids.bumper_settle);
    expect(refused.nodes, "the force laws' nodes asked once").toBe(1);
    expect(refused.turns, "their series never asked: no force law to ask it for").toBe(0);
    const f = await p.forces();
    expect(f.info).toEqual([]);
    expect(f.forces).toEqual([]);
    await p.ev(`window.__involve.togglePanel("bodies")`);
    expect(await p.page.locator("#forceList").textContent()).toBe("none");
    expect(await p.page.locator("#forceCount").textContent()).toBe("0");
    // the part's body still drawn and plotted as before
    expect((await p.ev<any>("window.__involve.state()")).error).toBeNull();
    // the one refused request, as the browser reports a failed resource; nothing else
    expect(p.errors.filter((e) => !/422/.test(e)), p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    test(`screenshots of the magnet, the damper and the bumper, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        for (const c of CASES) {
          const id = ids[c];
          const n = framesOf[id]!;
          await p.open(id, Math.round((2 * n) / 3));
          const d = (await p.forces()).forces[0]!;
          expect(d.lines).not.toBeNull();
          await p.look(d.dot!, framing(d) * (w < 600 ? 1.5 : 1));
          await p.shot(`shot_${c}_${w}_${scheme}`);
          await p.ev("window.__involve.choose('force_law', 0)");
          await p.page.waitForTimeout(150);
          expect((await p.forces()).mark).not.toBeNull();
          await p.shot(`shot_${c}_chosen_${w}_${scheme}`);
        }
        expect(p.errors, p.errors.join("\n")).toEqual([]);
      } finally {
        await p.close();
      }
    });
  }
}

// Rung AH.6 (goal-v1.23.0's item 3): a force law's glyph at the scene's
// `size` across its line and in its `color`, each where given, the rule's
// where not: docs/examples/22-lid with the showing fixture's fields
// (fixtures/showing.json: the damper's size and colour, the bumper's size,
// the magnet's colour), drawn at a frame of its run and in its scene alone;
// named under the pointer, in its row and on its card.
for (const [w, h, theme] of [
  [1400, 900, "dark"],
  [360, 740, "light"],
] as const) {
  test(`a force law's glyph at the scene's size and in its colour, the rule's where not given, ${w} x ${h} (rung AH.6)`, async ({ browser }) => {
    const served = await showingServed("22-lid");
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, colorScheme: theme });
    const page = await ctx.newPage();
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    try {
      const given = (served.scene.tendons as any).forces as { name: string; kind: string; size?: number; color?: string }[];
      for (const [id, tag] of [
        [served.run, "run"],
        [served.alone, "scene"],
      ] as const) {
        await openRun(page, served.url, id, 400);
        const d = (await page.evaluate("window.__involve.forces()")) as any;
        for (const [k, f] of given.entries()) {
          const at = d.forces[k];
          expect(at.name).toBe(f.name);
          // the first circle: a damper's bottom, a magnet's face, a bumper's
          // pad (open here or pressed: its first circle is the pad's, so
          // the striker disc, the last line, is the size's own share)
          const ring = at.lines[f.kind === "bumper" ? at.lines.length - 1 : 0] as V3[];
          const c = [0, 1, 2].map((q) => ring.slice(0, -1).reduce((s2, p) => s2 + p[q]!, 0) / (ring.length - 1)) as V3;
          const r = Math.hypot(ring[0]![0] - c[0], ring[0]![1] - c[1], ring[0]![2] - c[2]);
          const half = f.size !== undefined ? f.size / 2 : FORCE_GLYPH_SCENE_FRACTION * at.size;
          const want = f.kind === "bumper" ? 0.5 * half : half;
          expect(Math.abs(r - want), `${tag} ${f.name}: radius ${r} against ${want}`).toBeLessThan(1e-12);
          if (f.color) expect(at.colour, `${tag} ${f.name}`).toBe(f.color);
          else expect(at.colour, `${tag} ${f.name}: its kind's`).toBe(d.info[k].color);
        }
        console.log(`${w} x ${h} ${tag}: ${given.map((f, k) => `${f.name} ${d.forces[k].colour}`).join(", ")}`);
      }
      // named: the damper's size in its row, under the pointer and on its card
      const damper = given.findIndex((f) => f.size !== undefined && f.color);
      const words = forceDisplayWords({ display: { size: given[damper]!.size!, color: null } }, (m) => fmtLength(m))!;
      await openRun(page, served.url, served.run, 400);
      const rows = (await page.evaluate(`[...document.querySelectorAll("#forceList .component-name")].map((e) => e.title)`)) as string[];
      expect(rows[damper], "its row").toContain(words);
      expect(rows[damper], "its row's colour").toContain(`colour ${given[damper]!.color} from the scene`);
      const d = (await page.evaluate("window.__involve.forces()")) as any;
      const p0 = d.forces[damper].lines[0][0] as V3;
      const xy = (await page.evaluate(`window.__involve.toClient(${p0.join(",")})`)) as { x: number; y: number };
      await page.mouse.move(xy.x, xy.y);
      await page.waitForTimeout(250);
      const pk = (await page.evaluate(`window.__involve.pickAt(${xy.x}, ${xy.y})`)) as any;
      expect(pk.force, JSON.stringify(pk)).toBe(damper);
      const tip = (await page.evaluate("window.__involve.tooltip()")) as { text: string };
      expect(tip.text, "its tooltip").toContain(words);
      await page.evaluate(`window.__involve.choose("force_law", ${damper})`);
      await page.waitForTimeout(200);
      const ro = (await page.evaluate("window.__involve.readout()")) as { shown: string | null };
      expect(ro.shown ?? "", "its card").toContain(words);
      await page.evaluate("window.__involve.choose(null)");
      await shoot(page, path.join(SHOTS, `showing-glyphs-${w}-${theme}.png`));
      expect(errors).toEqual([]);
    } finally {
      await ctx.close();
      await served.stop();
    }
  });
}
