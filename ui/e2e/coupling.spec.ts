// A coupling drawn (rung U.7, 1.12.0; ui/src/coupling.ts): the ladder's
// gear train (tests/cases/coupling_train/scene.json, read from there:
// one scene, the ladder's and this suite's) as its run, which this binary
// writes, and as a scene alone; and the ladder's backlash pair
// (coupling_backlash) for its band state and its coupling_band event.
//
// - Each pitch circle laid on its body at every frame checked: its centre
//   where the run's own pose (trajectory.npz's X and Q, read here, not the
//   app's) puts the server's pitch point, its spoke turned by that body's
//   own rotation since frame 0, and the two circles of a pair touching
//   (their centres the sum of their radii apart).  The spokes' angles
//   give the ratios: B's over A's the first coupling's typed ratio, C's
//   over B's the second's from its radii (no backlash: d stays 0).
// - Hovered (1400 x 900) and tapped (360 x 740): named with its bodies,
//   its ratio and efficiency, the torque it carries at the frame shown
//   (the run's coupling_force, tendon.npz's own), its band state and its
//   radii and whose.
// - The backlash pair: "in its backlash" while the multiplier is 0, "at
//   the upper edge" or "lower" while it carries; the coupling_band
//   event's dot where its teeth mesh at the frame shown.
// - A rack (the ladder's hoist): its pitch line slides with its body by the
//   run's own travel, tangent to its pinion's pitch circle at every frame,
//   and its travel is the pinion's radius times the pinion's spoke's turn:
//   the line rolls on the circle without slipping.
// - A scene alone: the circles where the scene lays them, touching.
//
// - The turning parts (rung AH.5, 1.23.0; fixtures/turning.json, every
//   display field of item 3 given): the gear pair drawn at its pitch radii
//   drawn beside its typed ratio, its teeth on both faces its face width
//   apart, laid on each body by the run's own pose at frames 0 and last, in
//   the scene's colour in both themes; the sheave at its width and the
//   drum's barrel at its length, each in its colour; each field named under
//   the pointer and in the read-out, at 1400 x 900 and 360 x 740.
//
// - Sizes from the scene (rung AN.10, 2.0.0's item 4; fixtures/sizes.json,
//   a scene alone of every size): at 1400 x 900 and 360 x 740 in both
//   themes, each coupling drawn as its kind where the scene places it (a
//   compound arbor's second pair at its z, 20 mm up the arbor, on its gear
//   and not over the first; a belt's spans tangent to both pulleys at the
//   hand-worked points; a worm's axis across its wheel in its mid-plane; a
//   bevel pair's cone lines from their apex; a rack's line its length at its
//   z; a motion work's concentric circles at the scene's radii), a slot's
//   line its length, a law's mark its size, a damper's barrel its length;
//   the card and the tooltip naming each size the scene's or the rule's;
//   the screenshots sizes-1400 and sizes-360 (the whole scene), kinds-1400
//   and kinds-360 (the belt, the worm and the bevel pair, closer), and
//   arbor-1400 and arbor-360 (the compound arbor made of its parts, its
//   gears' discs written by the suite from the scene's numbers, each
//   pitch circle on its disc), each in both themes.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/coupling/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, TURNING, openRun, quatRotate, startServer, type Server, shoot, turningServed } from "./support";

const SHOTS = path.join(OUT, "coupling");
const TRAIN = path.join(REPO, "tests", "cases", "coupling_train", "scene.json");
const BACKLASH = path.join(REPO, "tests", "cases", "coupling_backlash", "scene.json");
const HOIST = path.join(REPO, "tests", "cases", "coupling_hoist", "scene.json");
/** The most a drawn point may lie off where the run's pose puts it (m):
 *  the frames are float32 (a pose at 0.2 m rounds at about 1.5e-8 m, a
 *  quaternion's component at 6e-8, which moves a 25 mm radius's rim by
 *  about 3e-9 m); a micrometre is far below what a wrong transform makes
 *  (a pitch point taken about the body's origin instead of its centre of
 *  mass, or a spoke not turned, is millimetres off).  The test prints the
 *  largest met. */
const ON_POSE = 1e-6;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { alone: "", run: "", backlash: "", hoist: "", sizes: "", arbor: "" };
/** Rung AN.10: the scene of every size, a scene alone (fixtures/README.md). */
const SIZES = path.join(REPO, "ui", "e2e", "fixtures", "sizes.json");
const sized = JSON.parse(fs.readFileSync(SIZES, "utf8"));

/** An ASCII STL of solid cylinders about z (each `r` across from `z0` to
 *  `z1`, m), CIRCLE_SIDES a turn: the compound arbor's parts, written by the
 *  suite from the scene's own numbers (nothing committed). */
function cylindersStl(parts: { r: number; z0: number; z1: number }[]): string {
  const n = 48;
  const facets: string[] = [];
  const v = (p: number[]): string => `   vertex ${p.join(" ")}`;
  const tri = (a: number[], b: number[], c: number[]): void => {
    facets.push(`facet normal 0 0 0\n  outer loop\n${v(a)}\n${v(b)}\n${v(c)}\n  endloop\nendfacet`);
  };
  for (const { r, z0, z1 } of parts)
    for (let i = 0; i < n; i++) {
      const t0 = (2 * Math.PI * i) / n;
      const t1 = (2 * Math.PI * (i + 1)) / n;
      const at = (t: number, z: number): number[] => [r * Math.cos(t), r * Math.sin(t), z];
      tri(at(t0, z0), at(t1, z0), at(t1, z1));
      tri(at(t0, z0), at(t1, z1), at(t0, z1));
      tri([0, 0, z0], at(t1, z0), at(t0, z0));
      tri([0, 0, z1], at(t0, z1), at(t1, z1));
    }
  return `solid parts\n${facets.join("\n")}\nendsolid parts\n`;
}

/** The compound arbor of the scene of every size made of its parts: the
 *  motor's gear, the arbor's two gears on its shaft and the output's gear,
 *  each a disc at its pitch radius and face width where the couplings' z
 *  places it (a mesh each), the two couplings `draw: true` (a coupling's
 *  pitch circles are not drawn on a meshed body by default, rung AN.8): the
 *  screenshot of the second gear drawn on its gear. */
function arborScene(dir: string): void {
  const [first, second] = ["first", "second"].map((n) => sized.couplings.find((c: { name: string }) => c.name === n));
  const fw = first.face_width / 2;
  const shaft = 0.003;
  const meshes: Record<string, { r: number; z0: number; z1: number }[]> = {
    Motor: [{ r: first.pitch_radius_a, z0: -fw, z1: fw }],
    Arbor: [
      { r: first.pitch_radius_b, z0: -fw, z1: fw },
      { r: shaft, z0: fw, z1: second.z - fw },
      { r: second.pitch_radius_a, z0: second.z - fw, z1: second.z + fw },
    ],
    Output: [
      { r: shaft, z0: 0, z1: second.z - fw },
      { r: second.pitch_radius_b, z0: second.z - fw, z1: second.z + fw },
    ],
  };
  const bodies = sized.bodies
    .filter((b: { name: string }) => b.name === "Frame" || b.name in meshes)
    .map((b: { name: string }) => (b.name in meshes ? { ...b, mesh: `${b.name.toLowerCase()}.stl` } : b));
  for (const [name, parts] of Object.entries(meshes)) fs.writeFileSync(path.join(dir, `${name.toLowerCase()}.stl`), cylindersStl(parts));
  const scene = { ...sized, bodies, couplings: [first, second].map((c) => ({ ...c, draw: true })), slots: [], laws: [], forces: [], contacts: [] };
  fs.writeFileSync(path.join(dir, "scene.json"), JSON.stringify(scene, null, 1));
}
const scene = JSON.parse(fs.readFileSync(TRAIN, "utf8"));
const lash = JSON.parse(fs.readFileSync(BACKLASH, "utf8"));
let frames = 0;
/** The middle of the train's three gears (B's place: A and C either side). */
const GEARS = (scene.bodies.find((b: { name: string }) => b.name === "B").position ?? [0, 0, 0]) as V3;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-coupling-"));
  for (const d of ["alone", "run", "backlash", "hoist", "sizes", "arbor"]) fs.mkdirSync(path.join(tmp, d));
  fs.copyFileSync(SIZES, path.join(tmp, "sizes", "scene.json"));
  arborScene(path.join(tmp, "arbor"));
  fs.copyFileSync(HOIST, path.join(tmp, "hoist", "scene.json"));
  fs.copyFileSync(TRAIN, path.join(tmp, "alone", "scene.json"));
  fs.copyFileSync(TRAIN, path.join(tmp, "run", "scene.json"));
  fs.copyFileSync(BACKLASH, path.join(tmp, "backlash", "scene.json"));
  for (const d of ["run", "backlash", "hoist"]) {
    try {
      // --no-check: the ladder's bodies carry no mesh, which the start
      // checks refuse for a moving body (docs/examples.md)
      execFileSync(BINARY, ["run", path.join(tmp, d, "scene.json"), "--no-check"], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.readdirSync(path.join(tmp, d)).some((f) => f.endsWith(".isim")), `${d}: the run written`).toBe(true);
  }
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string; frames: number }[] };
  const find = (dir: string, alone: boolean): string => list.runs.find((r) => r.path.startsWith(`${dir}/`) && (r.kind === "scene") === alone)?.id ?? "";
  ids.alone = find("alone", true);
  ids.run = find("run", false);
  ids.backlash = find("backlash", false);
  ids.hoist = find("hoist", false);
  ids.sizes = find("sizes", true);
  ids.arbor = find("arbor", true);
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  frames = list.runs.find((r) => r.id === ids.run)!.frames;
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface Drawn {
  couplings: { name: string; radii: { a: { radius: number; from: string } | null; b: { radius: number; from: string } | null }; lines: V3[][] | null; mesh: V3 | null; colour: string | null }[];
  mark: { index: number; colour: string; opacity: number; width: number; chosen: string } | null;
  width: number;
  info: { name: string; body_a_index: number; body_b_index: number; ratio: number; backlash: number; pitch_a: { axis: V3; point: V3 }; pitch_b: { axis: V3; point: V3 } }[];
  names: string[] | null;
  error: string | null;
  frame: { force: number[]; d: number[]; loss: number[] } | null;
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
  /** The camera on the gears (the ladder's frame holds a far anchor, so
   *  the home view shows them small): looking at `at` from `d` metres. */
  async look(at: V3, d: number): Promise<void> {
    await this.ev(`window.__involve.focus(${at[0]}, ${at[1]}, ${at[2]}, ${d})`);
    await this.page.waitForTimeout(150);
  }
  couplings(): Promise<Drawn> {
    return this.ev("window.__involve.couplings()");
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
/** The angle from u to v about `axis`, signed by the right hand. */
const angleAbout = (u: V3, v: V3, axis: V3): number => Math.atan2(dot(cross(u, v), axis), dot(u, v));

/** The run's files, from its .isim. */
function files(dir: string): { traj: Npz; tendon: Npz } {
  const f = path.join(tmp, dir, fs.readdirSync(path.join(tmp, dir)).find((x) => x.endsWith(".isim"))!);
  return { traj: new Npz(f, "trajectory.npz"), tendon: new Npz(f, "tendon.npz") };
}

test("each pitch circle laid on its body by the run's pose, turned with it, the pairs touching, the spokes' angles the ratios", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    await p.look(GEARS, 0.25);
    const { traj } = files("run");
    const X = traj.num("X");
    const Q = traj.num("Q");
    const B = traj.get("X").shape[1]!;
    const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(ids.run)}&chain=1`)).json()) as { bodies: { com: V3 | null; axis: V3 | null }[] };
    const poseOf = (f: number, b: number, pt: V3): V3 => {
      const com = run.bodies[b]!.com ?? [0, 0, 0];
      const q = [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
      const r = quatRotate(q, sub(pt, com)) as V3;
      return add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], r);
    };
    const first = await p.couplings();
    expect(first.error, "the couplings' series is not refused").toBeNull();
    expect(first.names).toEqual(scene.couplings.map((c: { name: string }) => c.name));
    expect(first.couplings.map((c) => c.name)).toEqual(first.names);
    // the spokes at frame 0, each side's: [ring, spoke] a hinge
    const spokes0 = first.couplings.map((c) => [c.lines![1]!, c.lines![3]!].map((s) => sub(s[1]!, s[0]!)));
    let worst = 0;
    const log: string[] = [];
    const checked = [0, Math.round(frames / 3), Math.round((2 * frames) / 3), frames - 1];
    const turned: number[][] = [];
    for (const i of checked) {
      await p.seek(i);
      const d = await p.couplings();
      turned.push([]);
      d.couplings.forEach((c, k) => {
        const info = d.info[k]!;
        const sides = [
          { body: info.body_a_index, pitch: info.pitch_a, r: c.radii.a!.radius, ring: c.lines![0]!, spoke: c.lines![1]! },
          { body: info.body_b_index, pitch: info.pitch_b, r: c.radii.b!.radius, ring: c.lines![2]!, spoke: c.lines![3]! },
        ];
        const centres = sides.map((s, j) => {
          const want = poseOf(i, s.body, s.pitch.point);
          worst = Math.max(worst, dist(s.spoke[0]!, want));
          expect(dist(s.spoke[0]!, want), `${c.name} side ${j} at frame ${i}: its centre`).toBeLessThanOrEqual(ON_POSE);
          // every ring point its radius from the centre, across the axis
          const axis = quatRotate([Q[(i * B + s.body) * 4]!, Q[(i * B + s.body) * 4 + 1]!, Q[(i * B + s.body) * 4 + 2]!, Q[(i * B + s.body) * 4 + 3]!], s.pitch.axis) as V3;
          for (const q of s.ring) {
            expect(Math.abs(dist(q, want) - s.r)).toBeLessThanOrEqual(ON_POSE);
            expect(Math.abs(dot(sub(q, want), axis))).toBeLessThanOrEqual(ON_POSE);
          }
          // its spoke turned by the body's own rotation since frame 0
          const q0 = [Q[s.body * 4]!, Q[s.body * 4 + 1]!, Q[s.body * 4 + 2]!, -Q[s.body * 4 + 3]!];
          const qi = [Q[(i * B + s.body) * 4]!, Q[(i * B + s.body) * 4 + 1]!, Q[(i * B + s.body) * 4 + 2]!, Q[(i * B + s.body) * 4 + 3]!];
          const want0 = quatRotate(qi, quatRotate(q0, spokes0[k]![j]!)) as V3;
          const got = sub(s.spoke[1]!, s.spoke[0]!);
          worst = Math.max(worst, dist(got, want0));
          expect(dist(got, want0), `${c.name} side ${j} at frame ${i}: its spoke`).toBeLessThanOrEqual(ON_POSE);
          turned[turned.length - 1]![2 * k + j] = angleAbout(spokes0[k]![j]!, got, axis);
          return want;
        });
        // the pair touching: centres the sum of their radii apart
        expect(Math.abs(dist(centres[0]!, centres[1]!) - (sides[0]!.r + sides[1]!.r)), `${c.name} at frame ${i}: touching`).toBeLessThanOrEqual(ON_POSE);
      });
      log.push(`frame ${i}: A ${turned[turned.length - 1]![0]!.toFixed(5)} rad, B ${turned[turned.length - 1]![1]!.toFixed(5)}, C ${turned[turned.length - 1]![3]!.toFixed(5)}`);
      await p.shot(`train-frame-${i}`);
    }
    console.log(`${log.join("; ")}; the largest drawn point off the run's pose ${worst.toExponential(2)} m`);
    // the ratios, from the spokes drawn: B turns first's ratio of A, C the
    // second's of B (a spoke's angle is known within a half turn, so the
    // first checked frame past 0 is read; A turns under a turn by then)
    const t = turned[1]!;
    const ratios = first.info.map((c) => c.ratio);
    console.log(`at frame ${checked[1]}: B/A ${(t[1]! / t[0]!).toFixed(6)} (ratio ${ratios[0]}), C/B ${(t[3]! / t[2]!).toFixed(6)} (ratio ${ratios[1]})`);
    expect(Math.abs(t[0]!), "A has turned").toBeGreaterThan(0.1);
    expect(Math.abs(t[0]!), "within a half turn").toBeLessThan(Math.PI);
    expect(t[1]! / t[0]!).toBeCloseTo(ratios[0]!, 4);
    expect(t[3]! / t[2]!).toBeCloseTo(ratios[1]!, 4);
    // B is one body on two couplings: its two spokes turned alike
    expect(t[2]!).toBeCloseTo(t[1]!, 6);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`a coupling hovered names its bodies, ratio, efficiency, the torque it carries at the frame and its band state, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      const i = frames - 1;
      await p.open(ids.run, i);
      await p.look(GEARS, w < 600 ? 0.4 : 0.25);
      const d = await p.couplings();
      const k = 1; // the second: C's circle, the train's largest
      const c = d.couplings[k]!;
      // C's rim point opposite the mesh (its ring's middle point)
      const ring = c.lines![2]!;
      const at = await p.toClient(ring[Math.floor(ring.length / 2)]!);
      if (tap) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(250);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.coupling, JSON.stringify(pick)).toBe(k);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      console.log(`${w} px: ${tip.text}`);
      const sc = scene.couplings[k];
      expect(tip.text.startsWith(sc.name)).toBe(true);
      expect(tip.text).toContain(`coupling, ${sc.body_a} to ${sc.body_b}, ratio ${Number(d.info[k]!.ratio.toPrecision(4))}, efficiency ${sc.efficiency * 100} %`);
      expect(tip.text).toContain("meshed, no backlash");
      expect(tip.text).toContain(`pitch radii ${sc.pitch_radius_a * 1000}.00 mm and ${sc.pitch_radius_b * 1000}.00 mm, the scene's`);
      // the torque: the run's own number at the frame (tendon.npz)
      const { tendon } = files("run");
      const F = tendon.num("coupling_force")[i * d.couplings.length + k]!;
      const m = /torque (-?[\d.]+) (mN m|N m) on /.exec(tip.text);
      expect(m, tip.text).not.toBeNull();
      const shown = Number(m![1]) / (m![2] === "mN m" ? 1000 : 1);
      expect(Math.abs(shown - F) / Math.abs(F), `the torque ${shown} against the run's ${F}`).toBeLessThanOrEqual(5e-3);
      expect((await p.couplings()).marked, "its lines marked as hovered").toBe(k);
      await p.shot(`hover_${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("the backlash pair: in its band while it carries nothing, at an edge while it does; the coupling_band event's dot where its teeth mesh", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.backlash);
    // between the pair (the driver at -y of the driven)
    const pa = lash.bodies.find((b: { name: string }) => b.name === lash.couplings[0].body_a).position as V3;
    const pb = lash.bodies.find((b: { name: string }) => b.name === lash.couplings[0].body_b).position as V3;
    await p.look([(pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2, (pa[2] + pb[2]) / 2], 0.2);
    const { tendon } = files("backlash");
    const force = tendon.num("coupling_force");
    const dcol = tendon.num("coupling_d");
    const n = force.length;
    const c0 = lash.couplings[0];
    // a frame in the band (the multiplier 0 past frame 0) and one at an edge
    const inBand = [...force].findIndex((v, f) => f > 0 && v === 0);
    const atEdge = [...force].findIndex((v) => v !== 0);
    expect(inBand, "a frame in the band").toBeGreaterThan(0);
    expect(atEdge, "a frame at an edge").toBeGreaterThan(0);
    for (const [f, words] of [
      [inBand, "in its backlash of"],
      [atEdge, dcol[atEdge]! >= 0 ? "at the upper edge of its backlash" : "at the lower edge of its backlash"],
    ] as const) {
      await p.seek(f);
      const d = await p.couplings();
      expect(d.frame!.force[0]).toBe(force[f]);
      const ring = d.couplings[0]!.lines![2]!;
      const at = await p.toClient(ring[Math.floor(ring.length / 2)]!);
      await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(250);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      console.log(`frame ${f} (force ${force[f]}, d ${dcol[f]}): ${tip.text}`);
      expect(tip.text).toContain(words);
      await p.shot(`backlash-frame-${f}`);
    }
    await p.page.mouse.move(2, 2);
    // the event: its row, then its dot at the mesh at the frame shown
    const events = ((await (await fetch(`${server.url}api/events?run=${encodeURIComponent(ids.backlash)}`)).json()) as { events: { kind: string; t: number; values: Record<string, unknown> }[] }).events;
    const band = events.filter((e) => e.kind === "coupling_band");
    expect(band.length, "the backlash run's reversal").toBeGreaterThan(0);
    expect(band[0]!.values.coupling).toBe(c0.name);
    await p.ev(`window.__involve.togglePanel("controls")`);
    const rows = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    const k = rows.findIndex((t) => t.includes("coupling_band"));
    expect(k, JSON.stringify(rows)).toBeGreaterThanOrEqual(0);
    expect(rows[k]).toContain(`coupling ${c0.name}'s teeth met the ${String(band[0]!.values.edge)} edge of its backlash`);
    await p.page.locator("#eventList .event-item").nth(k).click();
    await p.page.waitForTimeout(400);
    const marks = await p.ev<{ mark: { coupling?: number; body: number | null }; drawn: { eventDot: number[] | null; eventBox: unknown } }>("window.__involve.eventMark()");
    expect(marks.mark.coupling, "the mark is the coupling's").toBe(0);
    expect(marks.drawn.eventBox, "no body boxed").toBeNull();
    const mesh = (await p.couplings()).couplings[0]!.mesh!;
    const off = Math.hypot(marks.drawn.eventDot![0]! - mesh[0], marks.drawn.eventDot![1]! - mesh[1], marks.drawn.eventDot![2]! - mesh[2]);
    const frame = (await p.ev<{ frame: number }>("window.__involve.state()")).frame;
    console.log(`coupling_band at t ${band[0]!.t}, frame ${frame} of ${n}: the dot ${off.toExponential(2)} m off the mesh at ${mesh.map((v) => v.toFixed(5)).join(", ")}`);
    expect(off).toBeLessThanOrEqual(1e-9);
    await p.shot("backlash-event");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a rack's pitch line slides with its body, tangent to its pinion's circle, rolling on it without slipping", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.hoist);
    const hoist = JSON.parse(fs.readFileSync(HOIST, "utf8"));
    const k = hoist.couplings.findIndex((c: { name: string }) => c.name === "rack");
    const gear = hoist.bodies.find((b: { name: string }) => b.name === hoist.couplings[k].body_a).position as V3;
    await p.look(gear, 0.2);
    const { traj } = files("hoist");
    const X = traj.num("X");
    const B = traj.get("X").shape[1]!;
    const first = await p.couplings();
    const info = first.info[k]!;
    const r = first.couplings[k]!.radii.a!.radius;
    expect(first.couplings[k]!.radii.a!.from).toBe("scene");
    expect(first.couplings[k]!.radii.b, "the rack's side has no circle").toBeNull();
    // [the gear's ring, its spoke, the rack's line, its ticks...]
    const at0 = first.couplings[k]!.lines!;
    const n = traj.num("t").length;
    let worst = 0;
    for (const i of [0, Math.round(n / 2), n - 1]) {
      await p.seek(i);
      const ls = (await p.couplings()).couplings[k]!.lines!;
      const travel = sub([X[(i * B + info.body_b_index) * 3]!, X[(i * B + info.body_b_index) * 3 + 1]!, X[(i * B + info.body_b_index) * 3 + 2]!], [X[info.body_b_index * 3]!, X[info.body_b_index * 3 + 1]!, X[info.body_b_index * 3 + 2]!]);
      // the line and every tick moved by the rack's travel
      for (let j = 2; j < ls.length; j++)
        for (let q = 0; q < ls[j]!.length; q++) {
          const off = dist(ls[j]![q]!, add(at0[j]![q]!, travel));
          worst = Math.max(worst, off);
          expect(off, `frame ${i}: the rack's line ${j} point ${q}`).toBeLessThanOrEqual(ON_POSE);
        }
      // tangent: the gear's centre r from the line
      const c = ls[1]![0]!;
      const [a, b] = ls[2]!;
      const u = sub(b!, a!);
      const t = dot(sub(c, a!), u) / dot(u, u);
      const foot = add(a!, [u[0] * t, u[1] * t, u[2] * t]);
      expect(Math.abs(dist(c, foot) - r), `frame ${i}: tangent`).toBeLessThanOrEqual(ON_POSE);
      // rolling: the travel along the line is r times the spoke's turn
      const turn = angleAbout(sub(at0[1]![1]!, at0[1]![0]!), sub(ls[1]![1]!, ls[1]![0]!), info.pitch_a.axis);
      const along = dot(travel, info.pitch_b.axis);
      // (a spoke's angle is known modulo a turn: the travel's is not, so the
      // two agree to whole turns of the circle, 2 pi r each; the ratio's
      // sign, the run's, relates the two signs)
      const e0 = along / (r * Math.sign(info.ratio)) - turn;
      const e = e0 - 2 * Math.PI * Math.round(e0 / (2 * Math.PI));
      console.log(`frame ${i}: the rack slid ${(along * 1000).toFixed(4)} mm, the gear's spoke turned ${turn.toFixed(5)} rad (modulo a turn), ${Math.round(e0 / (2 * Math.PI))} whole turns more, r times the remainder off by ${(r * Math.abs(e)).toExponential(2)} m`);
      expect(r * Math.abs(e), `frame ${i}: rolling`).toBeLessThanOrEqual(1e-6);
      await p.shot(`rack-frame-${i}`);
    }
    console.log(`the largest rack point off the run's travel ${worst.toExponential(2)} m`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`a scene alone: the circles where the scene lays them, touching, named without a frame's numbers, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(ids.alone);
      await p.look(GEARS, w < 600 ? 0.4 : 0.25);
      const d = await p.couplings();
      expect(d.couplings.map((c) => c.name)).toEqual(scene.couplings.map((c: { name: string }) => c.name));
      const pos = (i: number): V3 => (scene.bodies[i].position ?? [0, 0, 0]) as V3;
      for (const [k, c] of d.couplings.entries()) {
        const info = d.info[k]!;
        const ca = c.lines![1]![0]!;
        const cb = c.lines![3]![0]!;
        expect(dist(ca, add(pos(info.body_a_index), info.pitch_a.point))).toBeLessThanOrEqual(ON_POSE);
        expect(dist(cb, add(pos(info.body_b_index), info.pitch_b.point))).toBeLessThanOrEqual(ON_POSE);
        expect(Math.abs(dist(ca, cb) - (c.radii.a!.radius + c.radii.b!.radius))).toBeLessThanOrEqual(ON_POSE);
        // and the radii say whose: the first's typed ratio has none
        expect([c.radii.a!.from, c.radii.b!.from]).toEqual(k === 0 ? ["centres", "centres"] : ["scene", "scene"]);
      }
      expect(d.frame).toBeNull();
      await p.shot(`alone_${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

// ---- rung AH.5: the turning parts (fixtures/turning.json) ------------------------------

const turning = JSON.parse(fs.readFileSync(TURNING, "utf8"));

async function openOn(p: Page, url: string, id: string, frame = 0): Promise<void> {
  await openRun(p.page, url, id, frame);
}

test("the turning parts: the gears at the scene's radii, teeth and face width, laid by the run's pose and in its colour; the sheave at its width, the drum's barrel at its length", async ({ browser }) => {
  const served = await turningServed();
  const p = await Page.make(browser);
  try {
    await openOn(p, served.url, served.run);
    const sc = turning.couplings[0];
    const W: number = sc.face_width;
    const RA: number = sc.pitch_radius_a;
    const RB: number = sc.pitch_radius_b;
    const X = served.traj.num("X");
    const Q = served.traj.num("Q");
    const B = served.traj.get("X").shape[1]!;
    const nf = served.traj.get("X").shape[0]!;
    const run = (await (await fetch(`${served.url}api/run?run=${encodeURIComponent(served.run)}&chain=1`)).json()) as { bodies: { name: string; com: V3 | null }[] };
    const qOf = (f: number, b: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
    const poseOf = (f: number, b: number, pt: V3): V3 => add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(qOf(f, b), sub(pt, run.bodies[b]!.com ?? [0, 0, 0])) as V3);
    let worst = 0;
    for (const i of [0, nf - 1]) {
      await p.seek(i);
      const d = await p.couplings();
      expect(d.error).toBeNull();
      const c = d.couplings[0]!;
      const info = d.info[0]!;
      expect(c.radii).toEqual({ a: { radius: RA, from: "scene" }, b: { radius: RB, from: "scene" } });
      expect(c.colour).toBe(sc.color);
      // a side a gear: per face its ring, spoke and teeth, then the
      // generators joining the faces (coupling.ts couplingShape)
      const per = c.lines!.length / 2;
      expect(per).toBe(2 * 3 + 8);
      for (const [j, side] of [
        { body: info.body_a_index, pitch: info.pitch_a, r: RA, z: sc.teeth_a as number },
        { body: info.body_b_index, pitch: info.pitch_b, r: RB, z: sc.teeth_b as number },
      ].entries()) {
        const lines = c.lines!.slice(j * per, (j + 1) * per);
        const axis = quatRotate(qOf(i, side.body), side.pitch.axis) as V3;
        const mid = poseOf(i, side.body, side.pitch.point);
        const m = (2 * side.r) / side.z;
        for (const [f, h] of [-W / 2, W / 2].entries()) {
          const [ring, spoke, teeth] = lines.slice(3 * f, 3 * f + 3) as [V3[], V3[], V3[]];
          const centre = add(mid, [axis[0] * h, axis[1] * h, axis[2] * h]);
          worst = Math.max(worst, dist(spoke[0]!, centre));
          expect(dist(spoke[0]!, centre), `side ${j} face ${f} at frame ${i}: its centre by the run's pose`).toBeLessThanOrEqual(ON_POSE);
          for (const q of ring) expect(Math.abs(dist(q, centre) - side.r)).toBeLessThanOrEqual(ON_POSE);
          expect(teeth.length, "four points a tooth, closed").toBe(4 * side.z + 1);
          teeth.forEach((q, n) => {
            expect(Math.abs(dot(sub(q, centre), axis)), "in its face").toBeLessThanOrEqual(ON_POSE);
            const want = n % 4 === 1 || n % 4 === 2 ? side.r + m : side.r - 1.25 * m;
            expect(Math.abs(dist(q, centre) - want), `tooth point ${n}: tip r + m, root r - 1.25 m`).toBeLessThanOrEqual(ON_POSE);
          });
        }
      }
      await p.look(poseOf(i, info.body_a_index, info.pitch_a.point), 0.12);
      await p.shot(`turning-gears-frame-${i}`);
    }
    console.log(`the gears: the largest drawn point off the run's pose ${worst.toExponential(2)} m`);
    // in the scene's colour in the light theme too (not the palette's brass)
    await p.ev(`window.__involve.showTheme("light")`);
    await p.page.waitForTimeout(150);
    expect((await p.couplings()).couplings[0]!.colour).toBe(sc.color);
    await p.shot("turning-gears-light");
    await p.ev(`window.__involve.showTheme(null)`);
    // the sheave and the drum: at the scene's width and length, in its colours
    const hoist = turning.cords[0].nodes as { type: string; width?: number; length?: number; color?: string; radius: number }[];
    const g = (await p.ev<{ role: string; length: number; radius: number; colour: string | null }[]>("window.__involve.glyphs()")).filter((x) => x.role === "wrap" || x.role === "drum");
    const sheave = hoist.find((n) => n.type === "wrap")!;
    const drum = hoist.find((n) => n.type === "drum")!;
    const diameter = turning.cords[0].diameter as number;
    expect(g).toEqual([
      expect.objectContaining({ role: "drum", length: drum.length, radius: drum.radius - diameter / 2, colour: drum.color }),
      expect.objectContaining({ role: "wrap", length: sheave.width, radius: sheave.radius - diameter / 2, colour: sheave.color }),
    ]);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
    await served.stop();
  }
});

for (const [w, h, tap, theme] of [
  [1400, 900, false, "dark"],
  [360, 740, true, "light"],
] as const) {
  test(`the turning parts named: the gears' fields under the pointer and in the read-out, the sheave's and the drum's in their bodies', ${w} x ${h}, ${theme}`, async ({ browser }) => {
    const served = await turningServed();
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap, colorScheme: theme });
    try {
      await openOn(p, served.url, served.alone);
      const sc = turning.couplings[0];
      const d = await p.couplings();
      const c = d.couplings[0]!;
      await p.look(c.lines![2 * 3 + 8]![0]!, w < 600 ? 0.25 : 0.12);
      // a tooth's tip of the wheel's near face, where the pointer finds it
      const teeth = c.lines![2 * 3 + 8 + 2]!;
      let at: { x: number; y: number } | null = null;
      for (let n = 1; n < teeth.length && !at; n += 4) {
        const q = await p.toClient(teeth[n]!);
        if ((await p.ev<any>(`window.__involve.pickAt(${q.x}, ${q.y})`)).coupling === 0) at = q;
      }
      expect(at, "a tooth the pointer finds").not.toBeNull();
      if (tap) await p.page.touchscreen.tap(at!.x, at!.y);
      else await p.page.mouse.move(at!.x, at!.y);
      await p.page.waitForTimeout(250);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      console.log(`${w} px: ${tip.text}`);
      const gearWords = `drawn as gears, the scene's: teeth ${sc.teeth_a} on ${sc.body_a} and ${sc.teeth_b} on ${sc.body_b}, face width ${sc.face_width * 1000}(\\.0+)? mm`;
      const words = new RegExp(`${gearWords}, colour ${sc.color}`);
      // the tooltip's gear words, its last line the colour and whose
      expect(tip.text).toMatch(new RegExp(`${gearWords}colour ${sc.color} from the scene`));
      expect(tip.text).toMatch(new RegExp(`pitch radii ${sc.pitch_radius_a * 1000}(\\.0+)? mm and ${sc.pitch_radius_b * 1000}(\\.0+)? mm, the scene's`));
      await p.shot(`turning-hover-${w}-${theme}`);
      // chosen (a tap has chosen it already): its read-out names them
      if ((await p.ev<{ key: string }>("window.__involve.selection()")).key !== "coupling:0") await p.ev(`window.__involve.choose("coupling", 0)`);
      await p.page.waitForTimeout(150);
      // the card's text (an element's read-out is shown, not a body's value)
      const ro = await p.ev<{ shown: string | null }>("window.__involve.readout()");
      expect(ro.shown ?? "").toMatch(words);
      await p.shot(`turning-readout-${w}-${theme}`);
      await p.ev(`window.__involve.choose(null)`);
      // the sheave's and the drum's bodies' read-outs name theirs
      const bodies = turning.bodies.map((b: { name: string }) => b.name) as string[];
      const hoist = turning.cords[0];
      for (const [node, word] of [
        [hoist.nodes[1], `sheave of ${hoist.name}: width ${hoist.nodes[1].width * 1000}`],
        [hoist.nodes[0], `drum's barrel of ${hoist.name}: length ${hoist.nodes[0].length * 1000}`],
      ] as const) {
        await p.ev(`window.__involve.choose("body", ${bodies.indexOf(node.body)})`);
        await p.page.waitForTimeout(150);
        const r = await p.ev<{ value: { lines: string[] } | null }>("window.__involve.readout()");
        const line = r.value!.lines.find((l) => l.startsWith(word));
        expect(line, JSON.stringify(r.value)).toBeDefined();
        expect(line).toContain(`colour ${node.color}, the scene's`);
        await p.ev(`window.__involve.choose(null)`);
      }
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
      await served.stop();
    }
  });
}

// ---- rung AN.10: sizes from the scene -----------------------------------------------------

test("each coupling drawn as its kind where the scene places it, each size the scene's, at 1400 and 360 px in both themes, named on the card and under the pointer", async ({ browser }) => {
  const at = (n: string): V3 => sized.bodies.find((b: { name: string }) => b.name === n).position as V3;
  const sc = (n: string): any => sized.couplings.find((c: { name: string }) => c.name === n);
  const log: string[] = [];
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    for (const theme of ["dark", "light"] as const) {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: theme });
      try {
        await p.open(ids.sizes);
        const d = (await p.couplings()) as Drawn & { couplings: { kind: { kind: string; from: string } | null }[] };
        const by = (n: string) => d.couplings.find((c) => c.name === n)!;
        expect(d.couplings.map((c) => `${c.name} ${c.kind?.kind} ${c.kind?.from}`)).toEqual(["first gear scene", "second gear scene", "belt belt scene", "worm worm scene", "bevel bevel scene", "rack rack scene", "motion gear rule"]);
        for (const c of d.couplings) expect(c.lines, `${c.name}: drawn (its bodies have no mesh or shape)`).not.toBeNull();
        // the compound arbor: the second pair on the faces of its z (20 mm), the first on z 0
        const zs = (n: string): number[] => [...new Set(by(n).lines!.flat().map((q) => Number(q[2].toFixed(9))))].sort((a, b) => a - b);
        const half = sc("second").face_width / 2;
        expect(zs("second")).toEqual([sc("second").z - half, sc("second").z + half]);
        expect(zs("first")).toEqual([-half, half]);
        // the belt's spans: the hand-worked tangent points (cos phi = (r_a - r_b) / d = 0.2)
        const [ra, rb] = [sc("belt").pitch_radius_a, sc("belt").pitch_radius_b];
        const dd = at("Driven")[0] - at("Driver")[0];
        const cp = (ra - rb) / dd;
        const sp = Math.sqrt(1 - cp * cp);
        const spans = by("belt").lines!.filter((l) => l.length === 2 && Math.abs(l[0]![0] - at("Driver")[0] - ra * cp) < 1e-9);
        expect(spans.length, "two spans").toBe(2);
        for (const sg of [1, -1]) {
          const span = spans.find((l) => Math.sign(l[0]![1]) === sg)!;
          expect(Math.hypot(span[0]![0] - (at("Driver")[0] + ra * cp), span[0]![1] - sg * ra * sp, span[0]![2])).toBeLessThan(1e-9);
          expect(Math.hypot(span[1]![0] - (at("Driven")[0] + rb * cp), span[1]![1] - sg * rb * sp, span[1]![2])).toBeLessThan(1e-9);
        }
        // the worm: its axis across its wheel, in the wheel's mid-plane (z 0), r_worm + r_wheel off its centre
        const wy = at("Worm")[1];
        const axis = by("worm").lines!.find((l) => l.length === 2 && l.every((q) => Math.abs(q[1] - wy) < 1e-9 && Math.abs(q[2]) < 1e-9))!;
        expect(axis, "the worm's axis drawn").toBeDefined();
        expect(Math.abs(axis[1]![0] - axis[0]![0])).toBeCloseTo(sc("worm").length, 9);
        expect(Math.abs(wy - at("Wheel")[1])).toBeCloseTo(sc("worm").pitch_radius_a + sc("worm").pitch_radius_b, 12);
        // the bevel pair: its cone lines from the apex where the axes meet
        const apex = at("Crown");
        expect(by("bevel").lines!.filter((l) => l.length === 2 && Math.hypot(l[0]![0] - apex[0], l[0]![1] - apex[1], l[0]![2] - apex[2]) < 1e-9).length).toBe(16);
        // the rack: its line the scene's length, at its z
        const rl = by("rack").lines!.find((l) => l.length === 2 && Math.abs(l[0]![1] - at("Rack")[1]) < 1e-9 && Math.abs(l[0]![2] - sc("rack").z) < 1e-9 && Math.abs(l[1]![1] - at("Rack")[1]) < 1e-9)!;
        expect(Math.hypot(rl[1]![0] - rl[0]![0], rl[1]![1] - rl[0]![1])).toBeCloseTo(sc("rack").length, 9);
        // the motion work: two concentric circles at the scene's radii, at its z
        const mc = add(at("Minute"), [0, 0, sc("motion").z]);
        const radii = by("motion").lines!.filter((l) => l.length > 2).map((l) => Number(dist(l[0]!, mc).toFixed(9)));
        expect([...new Set(radii)].sort()).toEqual([sc("motion").pitch_radius_a, sc("motion").pitch_radius_b]);
        // a slot's line its length; a law's mark its size across; a damper's barrel its length
        const pins = await p.ev<{ pins: { name: string; line: [V3, V3] | null }[] }>("window.__involve.pins()");
        const yoke = pins.pins.find((x) => x.name === "yoke")!;
        expect(dist(yoke.line![0], yoke.line![1])).toBeCloseTo(sized.slots[0].length, 9);
        const laws = await p.ev<{ laws: { name: string; radius: number | null }[] }>("window.__involve.laws()");
        expect(laws.laws[0]!.radius).toBeCloseTo(sized.laws[0].size / 2, 12);
        const forces = await p.ev<{ forces: { name: string; lines: V3[][] | null; ends: [V3, V3] | null }[] }>("window.__involve.forces()");
        const dash = forces.forces[0]!;
        const mouth = dash.lines![1]!;
        for (const q of mouth) expect(Math.abs(q[1] - dash.ends![0][1])).toBeCloseTo(sized.forces[0].length, 9);
        // the card: each size and whose
        for (const [k, words] of [
          [1, "plane 20.00 mm along Arbor's axis, the scene's"],
          [3, "as a worm and its wheel, the scene's"],
          [6, "as a gear pair, the rule's"],
        ] as const) {
          await p.ev(`window.__involve.choose("coupling", ${k})`);
          await p.page.waitForTimeout(150);
          const ro = await p.ev<{ shown: string | null }>("window.__involve.readout()");
          expect(ro.shown, `coupling ${k}'s card`).toContain(words);
          await p.ev(`window.__involve.choose(null)`);
        }
        // under the pointer: the worm's end ring, looked at closely
        await p.look(at("Worm"), w < 600 ? 0.25 : 0.15);
        const wd = (await p.couplings()).couplings[3]!;
        const ring = wd.lines![0]!;
        const pt = await p.toClient(ring[Math.floor(ring.length / 4)]!);
        await p.page.mouse.move(pt.x, pt.y);
        await p.page.waitForTimeout(250);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, "the worm's tooltip").toBe(false);
        expect(tip.text).toContain("drawn at: as a worm and its wheel, the scene's; plane where its axes pass closest, the rule's; worm 40.00 mm long, the scene's");
        await p.page.mouse.move(5, h / 2);
        await p.page.waitForTimeout(150);
        if (theme === "dark") {
          await p.open(ids.sizes);
          await p.shot(`sizes-${w}`);
          // the belt, the worm and the bevel pair, closer
          await p.ev(`window.__involve.lookFrom([0.3, -0.36, 0.17], [0.3, -0.09, 0])`);
          await p.page.waitForTimeout(300);
          await p.shot(`kinds-${w}`);
        }
        // the compound arbor made of its parts: each pitch circle on its gear's disc, the
        // second pair on the arbor's second gear, 20 mm up its shaft
        await p.open(ids.arbor);
        const ad = await p.couplings();
        expect(ad.couplings.map((c) => c.lines !== null), "drawn on the meshed gears by their draw").toEqual([true, true]);
        const az = [...new Set(ad.couplings[1]!.lines!.flat().map((q) => Number(q[2].toFixed(9))))].sort((a, b) => a - b);
        expect(az).toEqual([sc("second").z - half, sc("second").z + half]);
        const ac = at("Arbor");
        await p.ev(`window.__involve.lookFrom([${ac[0] + 0.07}, ${ac[1] - 0.11}, ${ac[2] + 0.09}], [${ac[0]}, ${ac[1] + 0.012}, ${ac[2] + 0.008}])`);
        await p.page.waitForTimeout(300);
        if (theme === "dark") await p.shot(`arbor-${w}`);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
        log.push(`${w} px ${theme}: ${d.couplings.length} couplings as their kinds, the arbor's second pair at z ${sc("second").z}, the belt's spans tangent, the worm across its wheel, the bevel's cones from their apex`);
      } finally {
        await p.close();
      }
    }
  }
  console.log(log.join("\n"));
});
