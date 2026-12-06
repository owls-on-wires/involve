// A law drawn (rung Z.7, 1.16.0; ui/src/law.ts): the ladder's cam
// (tests/ladders/cam_lift/scene.json: a driven cam lifting a slide
// follower through a spline table, closed throughout) and ratchet
// (tests/ladders/ratchet_clicks/scene.json: a driven wheel under a hinged
// pawl, a sawtooth table of period 30 degrees, the pawl lifting off each
// tooth's crest and clicking down on the next), each read from there and
// run by this binary; and the cam's scene alone.
//
// - The profile: the server's polyline (`/api/nodes?laws=1`'s `profile`,
//   read here, not the app's) placed by body_a's pose each frame (the
//   run's trajectory.npz X and Q, read here), so it turns with the cam: a
//   polar curve about the cam's axis, each drawn point at its own fixed
//   distance from the axis at every frame, turned by the cam's own angle
//   (tendon.npz's q). The ratchet's tooth repeated about the wheel's axis
//   by -period, a whole wheel of teeth (2 pi / period).
// - The follower's point: `point` on body_b placed by body_b's pose, on
//   the drawn profile at every closed frame (law_gap at or under GAP_HOLD)
//   to within the drawing's chord (derived below), in the profile's colour
//   while closed and not while open.
// - Hovered (1400 x 900) and tapped (360 x 740): named with what it bounds,
//   its state (closed or open) and its force, the run's own numbers.
// - Listed (a Laws section, its count, show and hide), selected from its
//   row, read out, its force plotted by default, compared against a
//   pinned frame.
// - law_close and law_open: each one's Frame selects the law and draws the
//   event's dot at the follower's point at that frame.
// - A scene alone: listed, its profile drawn at the scene's poses, no
//   force, read out as none.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/law/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, quatRotate, startServer, type Server, shoot } from "./support";
import { LAW_GAP_HOLD, turnAbout } from "../src/law";

const SHOTS = path.join(OUT, "law");
const CAM = path.join(REPO, "tests", "ladders", "cam_lift", "scene.json");
const RATCHET = path.join(REPO, "tests", "ladders", "ratchet_clicks", "scene.json");
/** The most a drawn point may lie off where the run's pose puts it (m):
 *  the profile's points are the server's float64, placed by the frames'
 *  float32 pose (pin.spec's ON_POSE, the same reasoning). */
const ON_POSE = 1e-6;
/** The most a tooltip's number may differ from the file's: the words
 *  round to 3 or 4 significant figures. */
const WORDS = 5e-3;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { cam: "", ratchet: "", alone: "" };
const scenes = { cam: JSON.parse(fs.readFileSync(CAM, "utf8")), ratchet: JSON.parse(fs.readFileSync(RATCHET, "utf8")) };
const framesOf: Record<string, number> = {};
const bodyIndex = (sc: { bodies: { name: string }[] }, n: string): number => sc.bodies.findIndex((b) => b.name === n);

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-law-"));
  const write: [string, string, boolean][] = [
    ["cam", fs.readFileSync(CAM, "utf8"), true],
    ["ratchet", fs.readFileSync(RATCHET, "utf8"), true],
    ["alone", fs.readFileSync(CAM, "utf8"), false],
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
  for (const [d, , run] of write) (ids as Record<string, string>)[d] = list.runs.find((r) => r.path.startsWith(`${d}/`) && (r.kind === "scene") === !run)?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  for (const r of list.runs) framesOf[r.id] = r.frames;
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface LawsSeen {
  laws: { name: string; lines: V3[][] | null; point: V3 | null; colour: string | null; ball: string | null; open: boolean | null; force: number | null; gap: number | null }[];
  mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  info: { name: string; body_a: string; body_a_index: number; body_b: string; body_b_index: number; axis: V3; axis_point: V3; period: number | null; point: V3 | null; profile: V3[] | null; sense: string }[];
  names: string[] | null;
  peaks: number[] | null;
  error: string | null;
  marked: number | null;
  visible: boolean[];
  rows: string[];
}

/** The server's own answer for the law (read here, not through the app). */
interface LawAnswer {
  name: string;
  axis: V3;
  axis_point: V3;
  period: number | null;
  point: V3 | null;
  profile: V3[];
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
  laws(): Promise<LawsSeen> {
    return this.ev("window.__involve.laws()");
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
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const dist = (a: V3, b: V3): number => Math.hypot(...sub(a, b));

/** The distance from `p` to the polyline's nearest chord. */
function toPolyline(p: V3, lines: V3[][]): { d: number; line: number } {
  let best = { d: Infinity, line: -1 };
  lines.forEach((line, k) => {
    for (let j = 1; j < line.length; j++) {
      const a = line[j - 1]!;
      const ab = sub(line[j]!, a);
      const t = Math.max(0, Math.min(1, dot(sub(p, a), ab) / (dot(ab, ab) || 1)));
      const d = dist(p, add(a, [ab[0] * t, ab[1] * t, ab[2] * t]));
      if (d < best.d) best = { d, line: k };
    }
  });
  return best;
}

/** The run's tendon.npz law arrays and body_a's coordinate, a frame each. */
function series(dir: string, bodyA: string): { force: (i: number) => number; gap: (i: number) => number; qa: (i: number) => number; frames: number; traj: Npz } {
  const f = path.join(tmp, dir, fs.readdirSync(path.join(tmp, dir)).find((x) => x.endsWith(".isim"))!);
  const t = new Npz(f, "tendon.npz");
  const force = t.num("law_force");
  const gap = t.num("law_gap");
  const q = t.num("q");
  const dofs = (t.meta().dofs as string[]) ?? [];
  const D = dofs.length;
  const a = dofs.indexOf(bodyA);
  expect(a, `${bodyA} among the run's dofs ${JSON.stringify(dofs)}`).toBeGreaterThanOrEqual(0);
  return { force: (i) => force[i]!, gap: (i) => gap[i]!, qa: (i) => q[i * D + a]!, frames: force.length, traj: new Npz(f, "trajectory.npz") };
}

/** A body's pose at a frame, from trajectory.npz (read here, not the
 *  app's): a body-frame point placed (X + R(Q) (p - com)). */
async function poses(traj: Npz, id: string): Promise<(f: number, b: number, p: V3) => V3> {
  const X = traj.num("X");
  const Q = traj.num("Q");
  const B = traj.get("X").shape[1]!;
  const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(id)}&chain=1`)).json()) as { bodies: { com: V3 | null }[] };
  const q = (f: number, b: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
  return (f, b, p) => add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(q(f, b), sub(p, run.bodies[b]!.com ?? [0, 0, 0])) as V3);
}

async function lawAnswer(id: string): Promise<LawAnswer> {
  const a = (await (await fetch(`${server.url}api/nodes?run=${encodeURIComponent(id)}&laws=1`)).json()) as { laws: LawAnswer[] };
  expect(a.laws).toHaveLength(1);
  return a.laws[0]!;
}

/** The farthest a point of the true profile can lie from the drawn chord
 *  through its two neighbours (m): the server splits each piece so no
 *  chord turns a hinge coordinate by more than LAW_DRAW_TURN (pi / 180,
 *  PROTOCOL.md, `crates/viewer/src/lay.rs`), so a chord of length L of the
 *  smooth locus bows by at most L tan(LAW_DRAW_TURN / 2) (an arc whose
 *  tangent turns by twice the chord's own turn), plus the pose's float32. */
const LAW_DRAW_TURN = Math.PI / 180;
function chordBow(lines: V3[][]): number {
  let longest = 0;
  for (const line of lines) for (let j = 1; j < line.length; j++) longest = Math.max(longest, dist(line[j - 1]!, line[j]!));
  return longest * Math.tan(LAW_DRAW_TURN / 2) + ON_POSE;
}

/** A force (or moment) from the tooltip's words: N, mN, N m or mN m. */
const reading = (s: string): number => {
  const m = /^(-?[\d.e+-]+) (mN m|N m|mN|N)$/.exec(s.trim());
  expect(m, s).not.toBeNull();
  return Number(m![1]) / (m![2]!.startsWith("mN") ? 1000 : 1);
};

test("the cam's profile drawn as its polar plot about the cam's axis, turning with it, the follower's point on it every frame", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.cam);
    const sc = scenes.cam;
    const law = sc.tendons.laws[0];
    const A = bodyIndex(sc, law.body_a);
    const B = bodyIndex(sc, law.body_b);
    const s = series("cam", law.body_a);
    const n = framesOf[ids.cam]!;
    expect(s.frames).toBe(n);
    const pose = await poses(s.traj, ids.cam);
    const ans = await lawAnswer(ids.cam);
    const first = await p.laws();
    expect(first.error, "the laws' series is not refused").toBeNull();
    expect(first.names).toEqual([law.name]);
    expect(first.info.map((l) => [l.name, l.body_a, l.body_a_index, l.body_b, l.body_b_index, l.sense])).toEqual([[law.name, law.body_a, A, law.body_b, B, law.sense]]);
    let peak = 0;
    for (let i = 0; i < n; i++) peak = Math.max(peak, Math.abs(s.force(i)));
    expect(first.peaks).toEqual([peak]);
    // the cam's axis in the world: its joint's (the scene's), through its
    // point placed at frame 0 (the cam turns about it, fixed)
    const axis: V3 = sc.bodies[A].axis;
    const centre = pose(0, A, ans.axis_point);
    const radial = (x: V3): number => {
      const v = sub(x, centre);
      const along = dot(v, axis);
      return Math.hypot(v[0] - along * axis[0], v[1] - along * axis[1], v[2] - along * axis[2]);
    };
    await p.look(pose(0, B, ans.point ?? [0, 0, 0]), 0.12);
    let worstPose = 0;
    let worstOn = 0;
    let bow = 0;
    for (const i of [0, Math.round(n / 4), Math.round(n / 2), Math.round((3 * n) / 4), n - 1]) {
      await p.seek(i);
      const l = (await p.laws()).laws[0]!;
      expect(l.lines, `frame ${i}: drawn`).not.toBeNull();
      // no period: the server's polyline once
      expect(l.lines!.length).toBe(1);
      expect(l.lines![0]!.length).toBe(ans.profile.length);
      ans.profile.forEach((q, j) => {
        const want = pose(i, A, q);
        const got = l.lines![0]![j]!;
        worstPose = Math.max(worstPose, dist(got, want));
        expect(dist(got, want), `frame ${i}: the profile's point ${j} where the cam's pose puts it`).toBeLessThanOrEqual(ON_POSE);
        // a polar curve about the axis: each point keeps its own distance
        // from it as the cam turns
        expect(Math.abs(radial(got) - Math.hypot(q[0], q[2])), `frame ${i}: point ${j} at its radius`).toBeLessThanOrEqual(ON_POSE);
      });
      // turned with the cam: the drawn first point's angle about the axis
      // from frame 0's is the cam's own coordinate's change (tendon.npz q)
      const at0 = sub(pose(0, A, ans.profile[0]!), centre);
      const now = sub(l.lines![0]![0]!, centre);
      const turned = Math.atan2(dot(axis, [at0[1] * now[2] - at0[2] * now[1], at0[2] * now[0] - at0[0] * now[2], at0[0] * now[1] - at0[1] * now[0]]), dot(at0, now));
      const dq = s.qa(i) - s.qa(0);
      expect(Math.abs(Math.atan2(Math.sin(turned - dq), Math.cos(turned - dq))), `frame ${i}: the profile turned by the cam's ${dq} rad`).toBeLessThanOrEqual(1e-5);
      // the follower's point where the follower's pose puts it, on the
      // drawn profile (closed throughout), in the profile's colour
      const fp = pose(i, B, ans.point ?? [0, 0, 0]);
      expect(dist(l.point!, fp), `frame ${i}: the follower's point`).toBeLessThanOrEqual(ON_POSE);
      expect(s.gap(i), `frame ${i}: the cam's follower riding`).toBeLessThanOrEqual(LAW_GAP_HOLD);
      expect(l.open).toBe(false);
      expect(l.ball).toBe(l.colour);
      expect(l.force).toBe(s.force(i));
      bow = chordBow(l.lines!);
      const on = toPolyline(l.point!, l.lines!).d;
      worstOn = Math.max(worstOn, on);
      expect(on, `frame ${i}: the follower's point on its profile, within a chord's bow ${bow}`).toBeLessThanOrEqual(bow);
      await p.shot(`cam-frame-${i}`);
    }
    console.log(`law: the cam's profile at most ${worstPose.toExponential(2)} m off its pose; the follower's point at most ${worstOn.toExponential(2)} m off the drawn profile (bound ${bow.toExponential(2)}); peak force ${peak} N`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the ratchet's tooth repeated about the wheel's axis by -period, turning with it, the pawl's point on a tooth while closed and off while open", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.ratchet);
    const sc = scenes.ratchet;
    const law = sc.tendons.laws[0];
    const A = bodyIndex(sc, law.body_a);
    const B = bodyIndex(sc, law.body_b);
    const s = series("ratchet", law.body_a);
    const n = framesOf[ids.ratchet]!;
    const pose = await poses(s.traj, ids.ratchet);
    const ans = await lawAnswer(ids.ratchet);
    const P: number = law.period;
    expect(ans.period).toBe(P);
    const teeth = Math.round((2 * Math.PI) / P);
    // closed frames spread over the run (the wheel turned past more than a
    // turn by its end, so the pawl rides teeth other than the drawn one),
    // and open ones (the pawl off a crest)
    const closed: number[] = [];
    const open: number[] = [];
    for (let i = 1; i < n; i++) (s.gap(i) > LAW_GAP_HOLD ? open : closed).push(i);
    expect(open.length, "the pawl lifts off").toBeGreaterThan(0);
    expect(Math.abs(s.qa(n - 1) - s.qa(0)), "the wheel turns past a whole turn").toBeGreaterThan(2 * Math.PI);
    const pick = (xs: number[], k: number): number[] => Array.from({ length: k }, (_, j) => xs[Math.floor(((j + 0.5) * xs.length) / k)]!);
    await p.look(pose(0, A, ans.axis_point), 0.25);
    let worstPose = 0;
    let worstOn = 0;
    const onTooth: number[] = [];
    for (const i of [...pick(closed, 8), ...pick(open, 3)]) {
      await p.seek(i);
      const l = (await p.laws()).laws[0]!;
      expect(l.lines!.length, "a whole wheel of teeth").toBe(teeth);
      l.lines!.forEach((line, k) => {
        expect(line.length).toBe(ans.profile.length);
        ans.profile.forEach((q, j) => {
          const want = pose(i, A, turnAbout(q, ans.axis_point, ans.axis, -k * P));
          worstPose = Math.max(worstPose, dist(line[j]!, want));
        });
      });
      expect(worstPose, `frame ${i}: each tooth where the wheel's pose puts its copy`).toBeLessThanOrEqual(ON_POSE);
      const fp = pose(i, B, ans.point ?? [0, 0, 0]);
      expect(dist(l.point!, fp), `frame ${i}: the pawl's point`).toBeLessThanOrEqual(ON_POSE);
      expect(l.force).toBe(s.force(i));
      const near = toPolyline(l.point!, l.lines!);
      if (s.gap(i) > LAW_GAP_HOLD) {
        expect(l.open, `frame ${i}: open`).toBe(true);
        expect(l.ball, `frame ${i}: open, its ball not the profile's colour`).not.toBe(l.colour);
        continue;
      }
      expect(l.open, `frame ${i}: closed`).toBe(false);
      expect(l.ball).toBe(l.colour);
      const bow = chordBow(l.lines!);
      worstOn = Math.max(worstOn, near.d);
      expect(near.d, `frame ${i}: the pawl's point on a tooth, within a chord's bow ${bow}`).toBeLessThanOrEqual(bow);
      onTooth.push(near.line);
    }
    // the pawl rode more than the drawn tooth: the copies are where it rides
    expect(new Set(onTooth).size, `the teeth ridden: ${onTooth.join(", ")}`).toBeGreaterThan(1);
    await p.shot("ratchet");
    console.log(`law: the ratchet's ${teeth} teeth at most ${worstPose.toExponential(2)} m off the wheel's pose; the pawl's point at most ${worstOn.toExponential(2)} m off a tooth while closed, on teeth ${[...new Set(onTooth)].join(", ")}`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`the law hovered names what it bounds, its state and force, the run's numbers, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      const sc = scenes.ratchet;
      const law = sc.tendons.laws[0];
      const s = series("ratchet", law.body_a);
      const n = framesOf[ids.ratchet]!;
      // a closed frame and an open one
      let shut = Math.round(n / 3);
      while (s.gap(shut) > LAW_GAP_HOLD || !(Math.abs(s.force(shut)) > 0)) shut++;
      let lifted = shut;
      while (!(s.gap(lifted) > LAW_GAP_HOLD)) lifted++;
      for (const [i, state] of [
        [shut, "closed"],
        [lifted, "open"],
      ] as const) {
        await p.open(ids.ratchet, i);
        const l0 = (await p.laws()).laws[0]!;
        await p.look(l0.point!, w < 600 ? 0.2 : 0.12);
        const l = (await p.laws()).laws[0]!;
        const at = await p.toClient(l.point!);
        if (tap) await p.page.touchscreen.tap(at.x, at.y);
        else await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(250);
        const pk = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pk.law, JSON.stringify(pk)).toBe(0);
        expect(pk.chooses, "a click chooses the law").toEqual({ kind: "law", index: 0 });
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden).toBe(false);
        console.log(`${w} px, the law at frame ${i} (${state}): ${tip.text}`);
        expect(tip.text.startsWith(law.name)).toBe(true);
        expect(tip.text).toContain(`${law.body_b} ${law.sense} f(${law.body_a})`);
        const m = new RegExp(`${state}: force (-?[\\d.e+-]+ m?N m), gap`).exec(tip.text);
        expect(m, tip.text).not.toBeNull();
        const F = s.force(i);
        expect(Math.abs(reading(m![1]!) - F), `force ${m![1]} against the run's ${F}`).toBeLessThanOrEqual(Math.max(WORDS * Math.abs(F), 1e-12));
        expect(tip.text).toContain("coloured by its force");
        const ls = await p.laws();
        expect(ls.marked, "marked as hovered").toBe(0);
        expect(ls.rows[0], "and its row").toContain("hovered");
        await p.shot(`hover_law_${w}_${state}`);
      }
      // its profile hovered away from the point: a tooth's crest on the
      // drawn copy farthest from the pawl
      const l = (await p.laws()).laws[0]!;
      const far = l.lines!.map((line) => line[line.length - 2]!).reduce((a, b) => (dist(b, l.point!) > dist(a, l.point!) ? b : a));
      await p.look(far, w < 600 ? 0.2 : 0.12);
      const at = await p.toClient(far);
      if (!tap) {
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(200);
      }
      const pk = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pk.law, `its profile picked: ${JSON.stringify(pk)}`).toBe(0);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("listed with show and hide, selected from its row, read out, its force plotted, compared against a pinned frame", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const sc = scenes.ratchet;
    const law = sc.tendons.laws[0];
    const s = series("ratchet", law.body_a);
    const n = framesOf[ids.ratchet]!;
    let i = Math.round(n / 2);
    while (s.gap(i) > LAW_GAP_HOLD || !(Math.abs(s.force(i)) > 0)) i++;
    await p.open(ids.ratchet, i);
    await p.ev(`window.__involve.togglePanel("bodies")`);
    const row = p.page.locator("#lawList .component-item").first();
    await expect(row).toBeVisible();
    expect(await p.page.locator("#lawCount").textContent()).toBe("1");
    const title = await row.locator(".component-name").getAttribute("title");
    expect(title).toMatch(new RegExp(`^${law.name}: ${law.body_b} >= f\\(${law.body_a}\\)`));
    const card = (): Promise<string[]> => p.ev("[...document.querySelectorAll('#infoText .count')].map((e) => e.textContent)");
    expect(await card()).toContain("Laws: 1");
    // hidden and shown by its box
    await row.locator("input[type=checkbox]").uncheck();
    await p.page.waitForTimeout(100);
    expect((await p.laws()).laws[0]!.lines, "hidden: not drawn").toBeNull();
    expect((await p.laws()).visible).toEqual([false]);
    expect(await card()).toContain("Laws: 1 (0 of 1 shown)");
    await p.shot("law_hidden");
    await row.locator("input[type=checkbox]").check();
    await p.page.waitForTimeout(100);
    expect((await p.laws()).laws[0]!.lines, "shown again").not.toBeNull();
    // the pointer on its row marks it in the view
    await row.hover();
    await p.page.waitForTimeout(100);
    expect((await p.laws()).marked).toBe(0);
    // chosen from its row: read out, its force plotted (the contact's
    // normal force's rule)
    await row.locator(".component-name").click();
    await p.page.waitForTimeout(250);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe("law:0");
    const mk = (await p.laws()).mark;
    expect(mk, "the selected law's profile drawn again").not.toBeNull();
    expect(mk!.index).toBe(0);
    const ro = await p.ev<{ shown: string }>("window.__involve.readout()");
    expect(ro.shown).toContain(`${law.name} (law)`);
    expect(ro.shown).toMatch(/force: -?[\d.]+ m?N m, closed/);
    expect(ro.shown).toMatch(/gap: -?[\d.e+-]+ deg/);
    const plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key).toBe("law_force:0");
    expect(plot.values[i]).toBe(s.force(i));
    // pinned at frame 0 and compared: the law's three values
    await p.ev("window.__involve.setPin(0)");
    await p.page.waitForTimeout(250);
    const cmp = await p.ev<string>("document.getElementById('readoutLines').textContent");
    expect(cmp).toContain("pinned frame 0");
    expect(cmp).toMatch(/force: .* now, .* pinned, difference/);
    await p.shot("law_chosen_compared");
    // its bodies' read-out list it as a stop is (the contact's peer; the
    // Z.7 verifier's defect 2), and compare it as a stop's: on the pawl
    // (body_b) its force a moment, on the wheel (body_a) said to be the
    // one on the pawl
    for (const [name, on] of [
      [law.body_b, ""],
      [law.body_a, ` on ${law.body_b}`],
    ] as const) {
      await p.ev(`window.__involve.choose('body', ${bodyIndex(sc, name)})`);
      await p.page.waitForTimeout(250);
      const bro = await p.ev<string>("document.getElementById('readoutLines').textContent");
      console.log(`law: ${name}'s read-out: ${bro}`);
      expect(bro).toMatch(new RegExp(`law ${law.name}: -?[\\d.]+ m?N m${on}`));
      expect(bro).toMatch(new RegExp(`law ${law.name}: -?[\\d.]+ m?N m now, -?[\\d.]+ m?N m pinned, difference [^,]*m?N m${on}`));
      await p.shot(`law_body_${name}_compared`);
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("law_close and law_open: each one's Frame selects the law, the event's dot at the follower's point", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const sc = scenes.ratchet;
    const law = sc.tendons.laws[0];
    const B = bodyIndex(sc, law.body_b);
    const s = series("ratchet", law.body_a);
    const pose = await poses(s.traj, ids.ratchet);
    await p.open(ids.ratchet);
    const ev = (await (await fetch(`${server.url}api/events?run=${encodeURIComponent(ids.ratchet)}`)).json()) as { events: { kind: string }[] };
    const kinds = new Set(ev.events.map((e) => e.kind));
    expect([...kinds].sort()).toEqual(["law_close", "law_open"]);
    await p.ev(`window.__involve.togglePanel("controls")`);
    for (const kind of ["law_open", "law_close"]) {
      const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
      const k = evs.findIndex((t) => t.includes(kind));
      expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
      console.log(`law: ${kind}'s row: ${evs[k]}`);
      // its q_a in body_a's unit (the wheel's degrees, the read-out's), the
      // file's radians turned (the Z.7 verifier's defect 1: it read
      // "q_a 0.59062")
      const qa = (ev.events as { kind: string; values: Record<string, unknown> }[]).find((e) => e.kind === kind)!.values.q_a as number;
      const m = /q_a (-?[\d.]+) deg/.exec(evs[k]!);
      expect(m, evs[k]).not.toBeNull();
      expect(Math.abs(Number(m![1]) - (qa * 180) / Math.PI), `${kind}: q_a ${qa} rad in degrees`).toBeLessThanOrEqual(WORDS * Math.max(1, Math.abs((qa * 180) / Math.PI)));
      await p.page.locator("#eventList .event-item").nth(k).click();
      await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
      await p.page.click("#eventFrame");
      await p.page.waitForTimeout(400);
      expect((await p.ev<any>("window.__involve.selection()")).key, `${kind}: the law selected`).toBe("law:0");
      const em = await p.ev<any>("window.__involve.eventMark()");
      expect(em.mark.law, JSON.stringify(em.mark)).toBe(0);
      expect(em.mark.body, "no body boxed: the dot says where").toBeNull();
      const f = (await p.ev<any>("window.__involve.state()")).frame as number;
      const dot = em.drawn.eventDot as V3 | null;
      expect(dot, `${kind}: its dot`).not.toBeNull();
      const want = pose(f, B, law.point);
      expect(dist(dot!, want), `${kind}: the dot at the follower's point at frame ${f}`).toBeLessThanOrEqual(ON_POSE);
      expect(em.title).toContain(`${law.name}, at its follower's point`);
      await p.look(want, 0.12);
      await p.shot(`event_${kind}`);
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a scene alone: listed, its profile drawn at the scene's poses, no force, read out as none", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.alone);
    const sc = scenes.cam;
    const law = sc.tendons.laws[0];
    const ans = await lawAnswer(ids.alone);
    const l = await p.laws();
    expect(l.info.map((x) => x.name)).toEqual([law.name]);
    expect(l.peaks, "no run").toBeNull();
    const d = l.laws[0]!;
    expect(d.lines, "its profile drawn where the scene lays the cam").not.toBeNull();
    // the cam at its scene pose (at the origin, unturned): its points the
    // answer's own
    ans.profile.forEach((q, j) => expect(dist(d.lines![0]![j]!, q)).toBeLessThanOrEqual(ON_POSE));
    expect(d.force, "no run, no force").toBeNull();
    await p.ev("window.__involve.choose('law', 0)");
    await p.page.waitForTimeout(150);
    const ro = await p.ev<string>("document.getElementById('readout').textContent");
    expect(ro).toContain("none in a scene alone");
    await p.look(d.point!, 0.12);
    await p.shot("cam_alone");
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
    test(`screenshots of the cam's and the ratchet's laws, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        for (const which of ["cam", "ratchet"] as const) {
          const id = ids[which];
          const n = framesOf[id]!;
          await p.open(id, Math.round(n / 3));
          const l = (await p.laws()).laws[0]!;
          expect(l.lines).not.toBeNull();
          await p.look(l.point!, which === "cam" ? (w < 600 ? 0.16 : 0.1) : w < 600 ? 0.3 : 0.2);
          await p.shot(`shot_${which}_${w}_${scheme}`);
          await p.ev("window.__involve.choose('law', 0)");
          await p.page.waitForTimeout(150);
          expect((await p.laws()).mark).not.toBeNull();
          await p.shot(`shot_${which}_chosen_${w}_${scheme}`);
        }
        expect(p.errors, p.errors.join("\n")).toEqual([]);
      } finally {
        await p.close();
      }
    });
  }
}
