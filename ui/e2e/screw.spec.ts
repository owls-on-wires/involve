// A screw and a joint spring drawn (rung X.7, 1.14.0; ui/src/screw.ts,
// ui/src/jointspring.ts): the ladder's lead screw (tests/ladders/
// screw_lift/scene.json, read from there: one scene, the ladder's and this
// suite's) and its torsion lid (tests/ladders/torsion_lid), each as its
// run, which this binary writes, and as a scene alone; and the lid laid at
// its rest with a travel it passes (crates/monitors route.rs' `lid`), for
// its spring_travel.
//
// - The screw's pitch line laid at every checked frame: its spoke from the
//   point where the run's own pose (trajectory.npz's X and Q, read here,
//   not the app's) puts the axis's point of the body, turned about the
//   axis from frame 0 by the run's own turn (tendon.npz's `screw_turn`):
//   the helix turns with the body.
// - The joint spring's coil laid at its joint's point by the body's pose,
//   coloured by its moment: its scale the run's largest |moment|
//   (tendon.npz's `joint_spring_moment`), its colour moving with it.
// - Hovered (1400 x 900) and tapped (360 x 740): the screw named with its
//   turn and friction torque, the joint spring with its moment and its
//   joint's coordinate, the run's own numbers at the frame.
// - spring_travel on the joint spring: its row's sentence, chosen, the
//   joint spring selected and the event's dot at its coil.
// - A scene alone: both drawn where the scene lays them, named without
//   the run's numbers.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/screw/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, TURNING, openRun, quatRotate, startServer, type Server, shoot, turningServed } from "./support";

const SHOTS = path.join(OUT, "screw");
const LIFT = path.join(REPO, "tests", "ladders", "screw_lift", "scene.json");
const LID = path.join(REPO, "tests", "ladders", "torsion_lid", "scene.json");
/** The most a drawn point may lie off where the run's pose puts it (m):
 *  the frames are float32 (pin.spec's ON_POSE, the same reasoning). */
const ON_POSE = 1e-6;
/** The most the spoke's turn may differ from the run's `screw_turn` (rad):
 *  the frames' quaternion is float32 (a component rounds at 6e-8, an
 *  angle read from it at about twice that); a wrong hand or a turn not
 *  applied is a turn's fraction off. */
const ON_TURN = 1e-5;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { lift: "", liftAlone: "", lid: "", lidAlone: "", travel: "" };
const lift = JSON.parse(fs.readFileSync(LIFT, "utf8"));
const lid = JSON.parse(fs.readFileSync(LID, "utf8"));
const framesOf: Record<string, number> = {};
const NUT = lift.bodies.findIndex((b: { kind: string }) => b.kind === "screw");
const LID_BODY = lid.bodies.findIndex((b: { name: string }) => b.name === lid.tendons.springs[0].joint);

/** The lid laid at its rest (no `rest`: q0 = 0) with a travel of 0.3 rad
 *  it passes on its way down to about -0.36 rad (crates/monitors route.rs'
 *  `lid`, its test `a_joint_spring_past_its_travel_is_one_event_and_one_
 *  inside_none`): one spring_travel. */
function lidTravel(): string {
  const sc = JSON.parse(JSON.stringify(lid));
  delete sc.tendons.springs[0].rest;
  sc.tendons.springs[0].max_deflection = 0.3;
  sc.scenario.duration = 1;
  return JSON.stringify(sc, null, 1);
}

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-screw-"));
  const write: [string, string, boolean][] = [
    ["lift", fs.readFileSync(LIFT, "utf8"), true],
    ["liftAlone", fs.readFileSync(LIFT, "utf8"), false],
    ["lid", fs.readFileSync(LID, "utf8"), true],
    ["lidAlone", fs.readFileSync(LID, "utf8"), false],
    ["travel", lidTravel(), true],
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

interface Screws {
  drawn: { name: string; body: number; helix: { first: V3; last: V3; points: number } | null; spoke: [V3, V3] | null; radius: number; turns: number; colour: string; chosen: boolean }[];
  info: { name: string; index: number; axis: V3; point: V3; pitch: number; hand: string; radius: number | null }[];
  names: string[] | null;
  error: string | null;
  frame: { turn: number[]; torque: number[] } | null;
}
interface Springs {
  springs: { name: string; centre: V3 | null; first: V3 | null; points: number; colour: string | null; diameter: number; wire: number; turns: number }[];
  mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  info: { name: string; body_index: number; axis: V3; point: V3; rest: number }[];
  names: string[] | null;
  peaks: number[] | null;
  error: string | null;
  frame: { moment: number[]; q: number[] } | null;
  marked: number | null;
  visible: boolean[];
  rows: string[];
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
  async seek(i: number, settle = 200): Promise<void> {
    await this.ev(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(settle);
  }
  async look(at: V3, d: number): Promise<void> {
    await this.ev(`window.__involve.focus(${at[0]}, ${at[1]}, ${at[2]}, ${d})`);
    await this.page.waitForTimeout(150);
  }
  screws(): Promise<Screws> {
    return this.ev("window.__involve.screws()");
  }
  springs(): Promise<Springs> {
    return this.ev("window.__involve.jointSprings()");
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
const dist = (a: V3, b: V3): number => Math.hypot(...sub(a, b));
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** The angle about the unit axis a from u to v. */
const angleAbout = (a: V3, u: V3, v: V3): number => Math.atan2(dot(cross(u, v), a), dot(u, v));
const wrap = (x: number): number => Math.atan2(Math.sin(x), Math.cos(x));

/** The run's files, from its .isim. */
function files(dir: string): { traj: Npz; tendon: Npz } {
  const f = path.join(tmp, dir, fs.readdirSync(path.join(tmp, dir)).find((x) => x.endsWith(".isim"))!);
  return { traj: new Npz(f, "trajectory.npz"), tendon: new Npz(f, "tendon.npz") };
}

/** A body's pose at a frame, from trajectory.npz (read here, not the
 *  app's): a body-frame point placed (X + R(Q) (p - com)). */
async function poses(dir: string, id: string): Promise<{ point: (f: number, b: number, p: V3) => V3 }> {
  const { traj } = files(dir);
  const X = traj.num("X");
  const Q = traj.num("Q");
  const B = traj.get("X").shape[1]!;
  const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(id)}&chain=1`)).json()) as { bodies: { com: V3 | null }[] };
  const q = (f: number, b: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
  return { point: (f, b, p) => add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(q(f, b), sub(p, run.bodies[b]!.com ?? [0, 0, 0])) as V3) };
}

/** A number and its unit from the tooltip's words: N m, mN m, N, mN. */
const valueOf = (s: string): number => {
  const m = /^(-?[\d.e+-]+) (mN m|N m|mN|N)$/.exec(s.trim());
  expect(m, s).not.toBeNull();
  return Number(m![1]) / (m![2]!.startsWith("mN") ? 1000 : 1);
};

test("the screw's pitch line laid by the run's pose, turning with the body by the run's own turn", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.lift);
    const n = framesOf[ids.lift]!;
    const pose = await poses("lift", ids.lift);
    const first = await p.screws();
    expect(first.error, "the screws' series is not refused").toBeNull();
    expect(first.names).toEqual([lift.bodies[NUT].name]);
    expect(first.info.map((s) => [s.name, s.index, s.pitch, s.hand, s.radius])).toEqual([[lift.bodies[NUT].name, NUT, lift.bodies[NUT].pitch, lift.bodies[NUT].hand, lift.tendons.joints[0].radius]]);
    const info = first.info[0]!;
    const { tendon } = files("lift");
    const turn = tendon.num("screw_turn");
    expect(turn.length).toBe(n);
    await p.look(pose.point(0, NUT, info.point), 0.08);
    let worst = 0;
    let worstTurn = 0;
    let spoke0: V3 | null = null;
    for (const i of [0, Math.round(n / 4), Math.round(n / 2), n - 1]) {
      await p.seek(i);
      const d = (await p.screws()).drawn[0]!;
      expect(d.helix, `frame ${i}: drawn`).not.toBeNull();
      expect(d.helix!.points).toBe(Math.ceil(d.turns * 24) + 1);
      // the spoke from the axis's point of the body, placed by its pose
      const at = pose.point(i, NUT, info.point);
      worst = Math.max(worst, dist(d.spoke![0], at));
      expect(dist(d.spoke![0], at), `frame ${i}: the spoke at the axis's point`).toBeLessThanOrEqual(ON_POSE);
      // its far end the body's point at the thread's radius
      const tip = pose.point(i, NUT, [info.radius!, 0, 0]);
      expect(dist(d.spoke![1], tip), `frame ${i}: the spoke's end`).toBeLessThanOrEqual(ON_POSE);
      // turned about the axis from frame 0 by the run's screw_turn
      const dir = sub(d.spoke![1], d.spoke![0]);
      if (i === 0) spoke0 = dir;
      const got = angleAbout(info.axis, spoke0!, dir);
      const want = wrap(turn[i]! - turn[0]!);
      worstTurn = Math.max(worstTurn, Math.abs(wrap(got - want)));
      expect(Math.abs(wrap(got - want)), `frame ${i}: turned ${got} against the run's ${want}`).toBeLessThanOrEqual(ON_TURN);
      // the helix's length its turns' pitch along the axis, centred on the point
      expect(Math.abs(dot(sub(d.helix!.last, d.helix!.first), info.axis) - d.turns * info.pitch)).toBeLessThanOrEqual(ON_POSE);
      await p.shot(`lift-frame-${i}`);
    }
    console.log(`screw: the largest drawn point off the run's pose ${worst.toExponential(2)} m, the largest turn off the run's ${worstTurn.toExponential(2)} rad; ${turn[n - 1]!.toPrecision(6)} rad turned over ${n} frames`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the joint spring's coil laid at its joint by the body's pose, coloured by its moment over the run's largest", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.lid);
    const n = framesOf[ids.lid]!;
    const pose = await poses("lid", ids.lid);
    const first = await p.springs();
    expect(first.error).toBeNull();
    expect(first.names).toEqual([lid.tendons.springs[0].name]);
    const info = first.info[0]!;
    expect(info.rest).toBe(lid.tendons.springs[0].rest);
    const { tendon } = files("lid");
    const M = tendon.num("joint_spring_moment");
    expect(M.length).toBe(n);
    // the scale's top: the run's largest |moment|, the file's own
    let peak = 0;
    for (const m of M) peak = Math.max(peak, Math.abs(m));
    expect(first.peaks).toEqual([peak]);
    await p.look(pose.point(0, LID_BODY, info.point), 0.08);
    const colours = new Set<string>();
    for (const i of [0, Math.round(n / 8), Math.round(n / 2), n - 1]) {
      await p.seek(i);
      const d = await p.springs();
      const s = d.springs[0]!;
      expect(dist(s.centre!, pose.point(i, LID_BODY, info.point)), `frame ${i}: the coil at the joint's point`).toBeLessThanOrEqual(ON_POSE);
      expect(d.frame!.moment[0], "the frame's moment the file's, number for number").toBe(M[i]);
      colours.add(s.colour!);
      await p.shot(`lid-frame-${i}`);
    }
    console.log(`joint spring: the largest |moment| ${peak.toPrecision(6)} N m over ${n} frames; colours at four frames ${[...colours].join(", ")}`);
    expect(colours.size, "the colour moves with the moment").toBeGreaterThan(1);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`the screw hovered names its turn and friction torque, the joint spring its moment and q, the run's numbers, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      // the screw: the spoke's end, at a frame part way up
      const n = framesOf[ids.lift]!;
      const i = Math.round(n / 2);
      await p.open(ids.lift, i);
      const pose = await poses("lift", ids.lift);
      const info = (await p.screws()).info[0]!;
      await p.look(pose.point(i, NUT, info.point), w < 600 ? 0.06 : 0.03);
      const d = (await p.screws()).drawn[0]!;
      const mid: V3 = [(d.spoke![0][0] + d.spoke![1][0]) / 2, (d.spoke![0][1] + d.spoke![1][1]) / 2, (d.spoke![0][2] + d.spoke![1][2]) / 2];
      const at = await p.toClient(mid);
      if (tap) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(250);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.screw, JSON.stringify(pick)).toBe(0);
      expect(pick.chooses, "a click chooses its body").toEqual({ kind: "body", index: NUT });
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      console.log(`${w} px, the screw: ${tip.text}`);
      const { tendon } = files("lift");
      const turn = tendon.num("screw_turn")[i]!;
      const torque = tendon.num("screw_torque")[i]!;
      expect((await p.screws()).frame, "the frame's numbers the file's").toEqual({ turn: [turn], torque: [torque] });
      expect(tip.text.startsWith(info.name)).toBe(true);
      // the pitch in the settings' length (fmtLength: "2.00 mm")
      const pm = /screw, pitch ([\d.]+) mm a turn, right hand, along \(0 0 1\) in (\w+)'s frame/.exec(tip.text);
      expect(pm, tip.text).not.toBeNull();
      expect(Number(pm![1]) / 1000).toBeCloseTo(info.pitch, 12);
      expect(pm![2]).toBe(info.name);
      const tm = /turn (-?[\d.]+) rad \((-?[\d.]+) deg, (-?[\d.]+) turns?\)/.exec(tip.text);
      expect(tm, tip.text).not.toBeNull();
      expect(Math.abs(Number(tm![1]) - turn) / Math.abs(turn), `turn ${tm![1]} against the run's ${turn}`).toBeLessThanOrEqual(5e-3);
      const fm = /friction torque (-?[\d.e+-]+ m?N m)/.exec(tip.text);
      expect(fm, tip.text).not.toBeNull();
      expect(Math.abs(valueOf(fm![1]!) - torque), `torque ${fm![1]} against the run's ${torque}`).toBeLessThanOrEqual(Math.max(5e-3 * Math.abs(torque), 1e-9));
      await p.shot(`hover_screw_${w}`);
      // the joint spring: a point of its coil
      const m = framesOf[ids.lid]!;
      const j = Math.round(m / 4);
      await p.open(ids.lid, j);
      const lpose = await poses("lid", ids.lid);
      const sinfo = (await p.springs()).info[0]!;
      await p.look(lpose.point(j, LID_BODY, sinfo.point), w < 600 ? 0.06 : 0.03);
      const s = (await p.springs()).springs[0]!;
      const sat = await p.toClient(s.first!);
      if (tap) await p.page.touchscreen.tap(sat.x, sat.y);
      else await p.page.mouse.move(sat.x, sat.y);
      await p.page.waitForTimeout(250);
      const spick = await p.ev<any>(`window.__involve.pickAt(${sat.x}, ${sat.y})`);
      expect(spick.jointSpring, JSON.stringify(spick)).toBe(0);
      const stip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(stip.hidden).toBe(false);
      console.log(`${w} px, the joint spring: ${stip.text}`);
      const lt = files("lid").tendon;
      const mom = lt.num("joint_spring_moment")[j]!;
      const q = lt.num("joint_spring_q")[j]!;
      expect(stip.text.startsWith(sinfo.name)).toBe(true);
      expect(stip.text).toContain("torsion spring on Lid's hinge, k 0.2 N m/rad");
      const mm = /moment (-?[\d.e+-]+ m?N m)/.exec(stip.text);
      expect(mm, stip.text).not.toBeNull();
      expect(Math.abs(valueOf(mm![1]!) - mom), `moment ${mm![1]} against the run's ${mom}`).toBeLessThanOrEqual(Math.max(5e-3 * Math.abs(mom), 1e-9));
      const qm = /q (-?[\d.]+) deg/.exec(stip.text);
      expect(qm, stip.text).not.toBeNull();
      expect(Math.abs(Number(qm![1]) - (q * 180) / Math.PI), `q ${qm![1]} deg against the run's ${q} rad`).toBeLessThanOrEqual(5e-3);
      expect((await p.springs()).marked, "its coil marked as hovered").toBe(0);
      expect((await p.springs()).rows[0], "and its row").toContain("hovered");
      await p.shot(`hover_spring_${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("spring_travel on the joint spring: its row, the joint spring selected, the event's dot at its coil", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.travel);
    const sinfo = (await p.springs()).info[0]!;
    await p.ev(`window.__involve.togglePanel("controls")`);
    const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    const k = evs.findIndex((t) => t.includes("spring_travel"));
    expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
    await p.page.locator("#eventList .event-item").nth(k).click();
    await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
    await p.page.click("#eventFrame");
    await p.page.waitForTimeout(400);
    expect((await p.ev<any>("window.__involve.selection()")).key, "the joint spring selected").toBe("joint_spring:0");
    const em = await p.ev<any>("window.__involve.eventMark()");
    expect(em.mark.jointSpring, JSON.stringify(em.mark)).toBe(0);
    expect(em.mark.body, "no body boxed: the dot says where").toBeNull();
    const dot = em.drawn.eventDot as V3 | null;
    expect(dot, "its dot").not.toBeNull();
    const s = (await p.springs()).springs[0]!;
    expect(dist(dot!, s.centre!), "the dot at the coil's centre").toBeLessThanOrEqual(ON_POSE);
    expect((await p.springs()).mark, "the selected coil marked").not.toBeNull();
    expect(em.title).toContain(`${sinfo.name}, at its coil`);
    await p.shot("travel_event");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a scene alone: the pitch line and the coil where the scene lays them, named without the run's numbers", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.liftAlone);
    const sc = await p.screws();
    const nut = lift.bodies[NUT];
    expect(dist(sc.drawn[0]!.spoke![0], nut.position), "the spoke at the body's position").toBeLessThanOrEqual(ON_POSE);
    await p.look(nut.position, 0.03);
    await p.shot("lift_alone");
    await p.open(ids.lidAlone);
    const js = await p.springs();
    expect(js.springs[0]!.centre).not.toBeNull();
    expect(js.peaks, "no run, no moment").toBeNull();
    await p.ev("window.__involve.choose('joint_spring', 0)");
    const ro = await p.ev<string>("document.getElementById('readout').textContent");
    expect(ro).toContain("none in a scene alone");
    await p.shot("lid_alone");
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
    test(`screenshots of the lead screw and the lid, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        await p.open(ids.lift, Math.round(framesOf[ids.lift]! / 2));
        const info = (await p.screws()).info[0]!;
        const pose = await poses("lift", ids.lift);
        await p.look(pose.point(Math.round(framesOf[ids.lift]! / 2), NUT, info.point), w < 600 ? 0.06 : 0.04);
        await p.shot(`shot_lift_${w}_${scheme}`);
        // its body chosen: the pitch line marked with it
        await p.ev(`window.__involve.choose('body', ${NUT})`);
        await p.page.waitForTimeout(150);
        expect((await p.screws()).drawn[0]!.chosen).toBe(true);
        await p.shot(`shot_lift_chosen_${w}_${scheme}`);
        await p.open(ids.lid, Math.round(framesOf[ids.lid]! / 4));
        const sinfo = (await p.springs()).info[0]!;
        const lpose = await poses("lid", ids.lid);
        await p.look(lpose.point(Math.round(framesOf[ids.lid]! / 4), LID_BODY, sinfo.point), w < 600 ? 0.3 : 0.2);
        await p.shot(`shot_lid_${w}_${scheme}`);
        await p.ev("window.__involve.choose('joint_spring', 0)");
        await p.page.waitForTimeout(150);
        expect((await p.springs()).mark).not.toBeNull();
        await p.shot(`shot_lid_chosen_${w}_${scheme}`);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
      } finally {
        await p.close();
      }
    });
  }
}

// ---- rung AH.5: the thread at its diameter (fixtures/turning.json) ----------------------

const turning = JSON.parse(fs.readFileSync(TURNING, "utf8"));

for (const [w, h, tap, theme] of [
  [1400, 900, false, "dark"],
  [360, 740, true, "light"],
] as const) {
  test(`the turning parts: the thread drawn at its diameter by the run's pose, named under the pointer and in its body's read-out, ${w} x ${h}, ${theme}`, async ({ browser }) => {
    const served = await turningServed();
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap, colorScheme: theme });
    try {
      await openRun(p.page, served.url, served.run);
      const joint = turning.tendons.joints.find((j: { diameter?: number }) => j.diameter !== undefined) as { body: string; radius: number; diameter: number };
      const X = served.traj.num("X");
      const Q = served.traj.num("Q");
      const B = served.traj.get("X").shape[1]!;
      const nf = served.traj.get("X").shape[0]!;
      const run = (await (await fetch(`${served.url}api/run?run=${encodeURIComponent(served.run)}&chain=1`)).json()) as { bodies: { name: string; com: V3 | null }[] };
      const b = run.bodies.findIndex((x) => x.name === joint.body);
      const q = (f: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
      const point = (f: number, pt: V3): V3 => add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(q(f), sub(pt, run.bodies[b]!.com ?? [0, 0, 0])) as V3);
      for (const i of [0, nf - 1]) {
        await p.seek(i);
        const s0 = await p.screws();
        const info = s0.info[0]!;
        const d = s0.drawn[0]!;
        expect(d.radius, "at half its diameter, not its mean radius").toBe(joint.diameter / 2);
        const centre = point(i, info.point);
        expect(dist(d.spoke![0], centre), `frame ${i}: its spoke from the axis by the run's pose`).toBeLessThanOrEqual(1e-6);
        expect(Math.abs(dist(d.spoke![1], d.spoke![0]) - joint.diameter / 2)).toBeLessThanOrEqual(1e-6);
        // the helix's ends at the crest, off the axis by half the diameter
        const axis = quatRotate(q(i), info.axis) as V3;
        for (const e of [d.helix!.first, d.helix!.last]) {
          const v = sub(e, centre);
          const along = v[0] * axis[0] + v[1] * axis[1] + v[2] * axis[2];
          expect(Math.abs(Math.sqrt(Math.max(0, v[0] ** 2 + v[1] ** 2 + v[2] ** 2 - along * along)) - joint.diameter / 2), "a helix end at its crest").toBeLessThanOrEqual(1e-6);
        }
      }
      // under the pointer: the spoke's middle
      await p.look(point(nf - 1, (await p.screws()).info[0]!.point), w < 600 ? 0.08 : 0.04);
      const d = (await p.screws()).drawn[0]!;
      const mid: V3 = [(d.spoke![0][0] + d.spoke![1][0]) / 2, (d.spoke![0][1] + d.spoke![1][1]) / 2, (d.spoke![0][2] + d.spoke![1][2]) / 2];
      const at = await p.toClient(mid);
      expect((await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`)).screw).toBe(0);
      if (tap) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(250);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      console.log(`${w} px, the thread: ${tip.text}`);
      const words = new RegExp(`thread diameter ${joint.diameter * 1000}(\\.0+)? mm, the scene's \\(drawn at it\\)`);
      expect(tip.text).toMatch(words);
      await p.shot(`turning-thread-hover-${w}-${theme}`);
      // its body chosen (a tap has chosen it): the read-out names it
      if ((await p.ev<{ key: string }>("window.__involve.selection()")).key !== `body:${b}`) await p.ev(`window.__involve.choose("body", ${b})`);
      await p.page.waitForTimeout(150);
      const r = await p.ev<{ value: { lines: string[] } | null }>("window.__involve.readout()");
      expect(r.value!.lines.some((l) => words.test(l)), JSON.stringify(r.value)).toBe(true);
      await p.shot(`turning-thread-readout-${w}-${theme}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
      await served.stop();
    }
  });
}
