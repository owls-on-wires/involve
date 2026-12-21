// The audit's features (rung N.6, 1.1.0, part 2; the N.5 record's
// rulings F-1 to F-5), each held to what it promises, in the app as it
// runs, on runs the suite makes and on the reference set:
//
// - F-1, a chosen body's read-out: its travel (a slide, mm from frame 0)
//   or angle (a hinge, deg) and its speed from the frames; its drive and
//   its stops' forces from the run's tendon.npz (/api/turns?joints=1).
//   Each number equals the run's own files read here (support.ts's Npz),
//   not through the server: the coordinate and the speed against
//   trajectory.npz (and the coordinate against tendon.npz's q), the
//   forces against tendon.npz's drive and stop_force.
// - F-2, one quantity plotted under the timeline: its values over the
//   run equal the files' (a cord's tension, the most along it, against
//   trajectory.npz; a stop's force and a drive against tendon.npz), the
//   playhead is the timeline's frame, the pointer reads a value, a press
//   goes to its frame.
// - F-3, a body picked in the picture: hovered, its name and kind in the
//   tooltip and its row marked; a row hovered marks its body; a click, a
//   tap or the keyboard on its name selects it for F-1.  A mesh-less
//   body's glyph is picked as its mesh would be.
// - F-4, three standard views: the camera looks along -X, -Y, -Z of the
//   world at the home distance, the model's box inside the part of the
//   window no panel covers.
// - F-5, the corner axes follow the camera (each arrow along the screen
//   direction the camera projects that world axis to), gravity's arrow
//   from the scene, the grid's square in the legend.
//
// And every feature in the narrow layout and by touch (360 px, a phone),
// and from the keyboard.  The runs: the relay fixture (two slides, a
// hinge, a driven drum), the counterweight fixture (three stops), the
// shipped capstan example (a post with no mesh: a glyph), each run by the
// suite; the reference set's mk2 cycle (tendon mode: drives and seven
// stops) and r4 (particle mode: no tendon.npz) when present.
// Screenshots go to out/e2e/features/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, RUNNER_MARGIN, SAMPLE_ROOT, hostBound, startServer, unzip, type Server, shoot, showView, shippedScene } from "./support";
import { bodyColour, colourWords } from "../src/theme";

const SHOTS = path.join(OUT, "features");
const RELAY = "0/relay.isim";
const CW = "0/counterweight.isim";
const CAPSTAN = "0/capstan.isim";
/** The counterweight run unpacked into a folder with one stop taken out of
 *  its scene (a scene edited after its run): the server refuses its joints
 *  (422), never its turns. */
const CW_EDITED = "0/cw_edited/trajectory.npz";
const MK2 = "1/mk2_cycle/trajectory.npz";
const R4 = "1/r4/trajectory.npz";
const hasMk2 = fs.existsSync(path.join(SAMPLE_ROOT, "mk2_cycle", "tendon.npz"));
const hasR4 = fs.existsSync(path.join(SAMPLE_ROOT, "r4", "trajectory.npz"));
/** F-3's pick on r4, its median (ms), per host and per measurement
 *  (rungs AE.4 and AG.6a, issues 0005 and 0013).  The test makes two
 *  measurements: `pickBody` at points spread over the view, and the whole
 *  pick, `pickAt`, at r4's cord points (rung L.1).  The pick runs at most
 *  once a drawn frame, so on the development machine either median stays
 *  under a frame at 60 Hz: 16 ms, measured under it with room at AD.9's
 *  gate (9.10 ms), AC.11's (10.20 ms) and AE.0's (4.00 ms pickBody,
 *  9.30 ms pickAt at the cord points), all on nixpkgs' chromium 143 with
 *  SwiftShader, so a regression there still fails.
 *
 *  History: AE.4 gave CI's runner one constant, 16.4 ms, for both
 *  measurements.  That 16.4 ms was the `pickAt` median at r4's cord points
 *  measured on the Ubuntu snap's chromium in run 48186832515 (2026-12-08,
 *  issue 0005), and the same rung moved the e2e step onto Playwright's
 *  chromium, where the pick is 1.5 times slower (24.6 / 16.4, the
 *  two `pickAt` medians); and the one constant
 *  bound two measurements whose costs differ by two (24.6 / 12.6 on
 *  Playwright's chromium).  The first full-tier
 *  run after 1.21.0 (run 48467728094) measured `pickAt` at 24.60 ms against
 *  that 24.60 ms bound and failed (issue 0013).  So from AG.6a each
 *  measurement has its own runner constant, measured in run 48467728094
 *  on Playwright's chromium, and its own bound, that measurement times
 *  RUNNER_MARGIN (support.ts, the owner's ruling of 2026-12-08, Q3),
 *  through one `hostBound` call each.  Which bound holds is
 *  `process.env.CI`'s, printed in the test's log lines; there is no
 *  retry. */
const PICK_BODY_MS_DEV = 16;
/** The runner's F-3 `pickBody` median on r4 (ms): CI run 48467728094
 *  (2026-12-10, issue 0013), on Playwright's chromium (the build
 *  @playwright/test 1.63.0 installs: revision 1243, Chromium
 *  153.0.8010.12), the median over the test's 40 points of the view. */
const PICK_BODY_MS_RUNNER_MEASURED = 12.6;
const PICK_BODY_MS_RUNNER = PICK_BODY_MS_RUNNER_MEASURED * RUNNER_MARGIN;
const PICK_AT_MS_DEV = 16;
/** The runner's F-3 `pickAt` median at r4's cord points (ms): CI run
 *  48467728094 (2026-12-10, issue 0013), on Playwright's chromium (the
 *  build @playwright/test 1.63.0 installs: revision 1243, Chromium
 *  153.0.8010.12), the median over the cord points the test takes (rung
 *  L.1's whole pick). */
const PICK_AT_MS_RUNNER_MEASURED = 24.6;
const PICK_AT_MS_RUNNER = PICK_AT_MS_RUNNER_MEASURED * RUNNER_MARGIN;
/** float32's relative rounding: the frames' X and angle are float32. */
const F32 = 2 ** -24;


let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-features-"));
  for (const [src, n] of [
    [path.join(REPO, "ui", "e2e", "fixtures", "relay.iscene"), "relay"],
    [path.join(REPO, "ui", "e2e", "fixtures", "counterweight.iscene"), "counterweight"],
    [shippedScene("capstan"), "capstan"],
  ] as const) {
    fs.copyFileSync(src, path.join(tmp, `${n}.iscene`));
    execFileSync(BINARY, ["run", path.join(tmp, `${n}.iscene`)], { stdio: "ignore" });
  }
  const edited = path.join(tmp, "cw_edited");
  for (const [name, b] of unzip(fs.readFileSync(path.join(tmp, "counterweight.isim")))) {
    fs.mkdirSync(path.dirname(path.join(edited, name)), { recursive: true });
    fs.writeFileSync(path.join(edited, name), b);
  }
  const doc = JSON.parse(fs.readFileSync(path.join(edited, "scene.json"), "utf8"));
  doc.stops.pop();
  fs.writeFileSync(path.join(edited, "scene.json"), JSON.stringify(doc, null, 2));
  server = await startServer(fs.existsSync(SAMPLE_ROOT) ? [tmp, SAMPLE_ROOT] : [tmp]);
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
  /** Opens a run at a frame and waits for it: every frame in, and (with
   *  `meshes`) every mesh drawn.  r4's meshes take the server most of a
   *  minute on a cold cache; its read-out needs none. */
  async open(id: string, frame = 0, meshes = true): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.page.waitForFunction(
      meshes
        ? "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()"
        : "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || s.complete); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(350);
    const s = await this.state();
    expect(s.error).toBeNull();
    return s;
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`window.__involve.state().frame === ${i}`);
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

// ---- the files -----------------------------------------------------------------

const dot = (a: number[], b: number[]): number => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;

/** A run's two files, from its .isim (root 0) or its folder (root 1). */
function files(id: string): { traj: Npz; tendon: Npz | null } {
  const [root, ...rest] = id.split("/");
  if (root === "0") {
    const f = path.join(tmp, rest.join("/"));
    return { traj: new Npz(f, "trajectory.npz"), tendon: new Npz(f, "tendon.npz") };
  }
  const dir = path.join(SAMPLE_ROOT, rest.slice(0, -1).join("/"));
  const t = path.join(dir, "tendon.npz");
  return { traj: new Npz(path.join(dir, "trajectory.npz")), tendon: fs.existsSync(t) ? new Npz(t) : null };
}

/** What the read-out should say of body `b` at frame `f`, from the files
 *  alone: the travel along its axis from frame 0 (mm) or its angle (deg),
 *  the speed by the neighbouring frames' difference, as the app reckons
 *  it but in float64 from trajectory.npz, and the bound float32 frames
 *  allow each. */
function expected(traj: Npz, body: { kind: string; axis: number[] | null }, b: number, f: number) {
  const X = traj.num("X");
  const ang = traj.num("angle");
  const t = traj.num("t");
  const n = t.length;
  const B = X.length / (3 * n);
  const lin = body.kind === "slide";
  const ax = body.axis ?? [0, 0, 0];
  const an = Math.hypot(ax[0]!, ax[1]!, ax[2]!);
  const xAt = (k: number): number[] => [X[3 * (k * B + b)]!, X[3 * (k * B + b) + 1]!, X[3 * (k * B + b) + 2]!];
  const c = (k: number): number => (lin ? (dot(xAt(k), ax) - dot(xAt(0), ax)) / an : ang[k * B + b]!);
  const scale = lin ? 1000 : 180 / Math.PI;
  // one float32 rounding of each coordinate the app subtracts or reads
  const mag = lin ? Math.max(...[0, f, n - 1].map((k) => Math.hypot(...xAt(k)))) : Math.max(Math.abs(ang[f * B + b]!), 1);
  const ulp = 2 * mag * F32;
  const lo = f > 0 ? f - 1 : f;
  const hi = f < n - 1 ? f + 1 : f;
  const dt = t[hi]! - t[lo]!;
  return {
    coord: c(f) * scale,
    coordTol: 2 * ulp * scale,
    speed: ((c(hi) - c(lo)) / dt) * scale,
    speedTol: ((4 * ulp) / dt) * scale,
  };
}

/** tendon.npz's column of `name` in its meta list `list` of array `arr`. */
function column(tendon: Npz, arr: string, list: string, name: string): Float64Array {
  const names: string[] = tendon.meta()[list];
  const k = names.indexOf(name);
  expect(k, `${name} in ${list}`).toBeGreaterThanOrEqual(0);
  const a = tendon.num(arr);
  const n = tendon.num("t").length;
  return Float64Array.from({ length: n }, (_, f) => a[f * names.length + k]!);
}

/** A pixel on body `i` (pickBody says so) near where its centre of mass
 *  is drawn, searched outward: a part can be behind another at its com.
 *  Since rung AH.1 the pixel is also one a click there chooses the body
 *  (pickAt's chooses): a stop's block is drawn over the bodies and picked
 *  in front of them where its edges are drawn (rung AH.6: over a body only
 *  on the line), and the counterweight's buffer stop's edges cross the
 *  car's drawn centre at 360 px (the gate's run at c11e3c0e: the tap chose
 *  stop 0, not the car). */
async function pixelOn(p: Page, i: number): Promise<{ x: number; y: number }> {
  const at = await p.ev<{ x: number; y: number } | null>(`(() => {
    const I = window.__involve;
    const o = I.viewer.bodies[${i}].object;
    o.updateWorldMatrix(true, false);
    const v = o.getWorldPosition(o.position.clone()).project(I.viewer.camera);
    const r = I.viewer.renderer.domElement.getBoundingClientRect();
    const c = { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height };
    for (let d = 0; d <= 150; d += 3)
      for (let a = 0; a < 32; a++) {
        const x = c.x + d * Math.cos((a * Math.PI) / 16), y = c.y + d * Math.sin((a * Math.PI) / 16);
        if (I.pickBody(x, y) === ${i} && !I.hover(x, y)) {
          const c = I.pickAt(x, y).chooses;
          if (c && c.kind === "body" && c.index === ${i}) return { x, y };
        }
      }
    return null;
  })()`);
  expect(at, `a pixel on body ${i} with no cord or other part over it`).not.toBeNull();
  return at!;
}

// ---- F-1 ------------------------------------------------------------------------

test("F-1: a chosen body's travel or angle, speed, drive and stop forces are the run's files'", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    let worstV = 0;
    let worst = "";
    let worstEnd = 0;
    for (const id of [RELAY, CW]) {
      await p.open(id);
      const { traj, tendon } = files(id);
      const run = await p.ev<any>("window.__involve.viewer.bodies.map((b) => b.info)");
      const meta = tendon!.meta();
      const n = traj.num("t").length;
      for (let i = 0; i < run.length; i++) {
        const body = run[i];
        await p.ev(`window.__involve.select(${i})`);
        for (const f of [0, 1, Math.floor(n / 2), n - 1]) {
          await p.seek(f);
          const r = (await p.ev<any>("window.__involve.readout()")).value;
          expect(r.title).toBe(`${body.name} (${body.kind})`);
          const shown = (await p.ev<any>("window.__involve.readout()")).shown as string;
          for (const l of r.lines) expect(shown, `${id} ${body.name} f${f}`).toContain(l);
          if (body.kind === "fixed") {
            expect(r.coordinate).toBeNull();
          } else {
            const e = expected(traj, body, i, f);
            expect(Math.abs(r.coordinate - e.coord), `${id} ${body.name} f${f} coordinate ${r.coordinate} vs ${e.coord}`).toBeLessThanOrEqual(e.coordTol);
            // the run's first and last frames read the solver's own rate
            // (tendon.npz v; rung M.6, the stranger's walk 1: frame 0's
            // one-sided difference read -5.3 mm/s for a car at rest), to
            // the float; inside, the frames' central difference as before
            const vEnd = column(tendon!, "v", "dofs", body.name)[f]! * (body.kind === "slide" ? 1000 : 180 / Math.PI);
            if (f === 0 || f === n - 1) expect(Math.abs(r.speed - vEnd), `${id} ${body.name} f${f} speed ${r.speed} vs v ${vEnd}`).toBeLessThanOrEqual(1e-12 * Math.max(Math.abs(vEnd), 1));
            else expect(Math.abs(r.speed - e.speed), `${id} ${body.name} f${f} speed ${r.speed} vs ${e.speed}`).toBeLessThanOrEqual(e.speedTol);
            // and the solver's own coordinate (tendon.npz q, from frame 0 for a slide)
            const q = column(tendon!, "q", "dofs", body.name);
            const want = body.kind === "slide" ? (q[f]! - q[0]!) * 1000 : (q[f]! * 180) / Math.PI;
            expect(Math.abs(r.coordinate - want), `${id} ${body.name} q`).toBeLessThanOrEqual(e.coordTol + 1e-9);
            // the speed by difference against the solver's rate (reported)
            const v = column(tendon!, "v", "dofs", body.name)[f]! * (body.kind === "slide" ? 1000 : 180 / Math.PI);
            // frames 0 and n - 1 took a one-sided difference until rung M.6
            // (half a step's lag, large where the run starts from rest); they
            // read v now, and are still reported apart
            const dv = Math.abs(r.speed - v) / Math.max(Math.abs(v), 1);
            const inner = f > 0 && f < n - 1;
            if (inner && dv > worstV) worst = `${id} ${body.name} frame ${f}: ${r.speed} vs ${v}`;
            if (inner) worstV = Math.max(worstV, dv);
            else worstEnd = Math.max(worstEnd, dv);
            // its drive: tendon.npz's, number for number
            expect(r.drive, `${id} ${body.name} drive`).toBe(column(tendon!, "drive", "dofs", body.name)[f]);
          }
          // every stop it is one of the bodies of, tendon.npz's force
          const mine = (meta.stops as string[]).filter((s) => s.split("|").some((h) => h.split(".")[0] === body.name));
          expect(r.stops.map((s: any) => s.name)).toEqual(mine);
          for (const s of r.stops) expect(s.force, `${id} ${s.name} f${f}`).toBe(column(tendon!, "stop_force", "stops", s.name)[f]);
        }
      }
      // the counterweight's car ends held against its two top stops (the
      // counterweight is the heavier): forces read, not zeros
      if (id === CW) {
        await p.ev("window.__involve.select(1)");
        const f = n - 1;
        await p.seek(f);
        const r = (await p.ev<any>("window.__involve.readout()")).value;
        expect(r.stops.filter((s: any) => s.force > 0.1).map((s: any) => s.name), JSON.stringify(r.stops)).toEqual(["Frame.stop_left|Car.roof_left", "Frame.stop_right|Car.roof_right"]);
        await p.shot("F1_counterweight_car_end");
      } else {
        await p.ev("window.__involve.select(4)");
        await p.seek(150);
        await p.shot("F1_relay_drum");
      }
    }
    console.log(`F-1: the speed by difference against tendon.npz v: worst ${(worstV * 100).toFixed(2)} % of max(|v|, 1) inside the run (${worst}), ${(worstEnd * 100).toFixed(1)} % at its two ends`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("F-1 on the reference runs: mk2's drive and stops; r4's travel, and no forces in its files", async ({ browser }) => {
  test.skip(!hasMk2 || !hasR4, "the reference set's mk2 cycle and r4 are not here");
  const p = await Page.make(browser);
  try {
    await p.open(MK2, 0, false);
    const { traj, tendon } = files(MK2);
    const bodies = await p.ev<any>("window.__involve.viewer.bodies.map((b) => b.info)");
    const B = bodies.findIndex((b: any) => b.name === "B");
    const drum = bodies.findIndex((b: any) => b.name === "Drum");
    const stop = column(tendon!, "stop_force", "stops", "A.land_bottom|B.collar_top");
    const peak = stop.indexOf(Math.max(...stop));
    for (const f of [0, peak, 2265, 4530]) {
      await p.ev(`window.__involve.select(${B})`);
      await p.seek(f);
      const r = (await p.ev<any>("window.__involve.readout()")).value;
      const e = expected(traj, bodies[B], B, f);
      expect(Math.abs(r.coordinate - e.coord)).toBeLessThanOrEqual(e.coordTol);
      expect(r.stops.find((s: any) => s.name === "A.land_bottom|B.collar_top").force).toBe(stop[f]);
      await p.ev(`window.__involve.select(${drum})`);
      const d = (await p.ev<any>("window.__involve.readout()")).value;
      expect(d.drive).toBe(column(tendon!, "drive", "dofs", "Drum")[f]);
    }
    expect(stop[peak]).toBeGreaterThan(20); // the collar's landing: 22.8 N
    await p.ev(`window.__involve.select(${B})`);
    await p.seek(peak);
    await p.shot("F1_mk2_B_landed");

    // r4 is a particle run: travel from its frames, and the forces in no file the viewer reads
    await p.open(R4, 0, false);
    const r4 = files(R4);
    expect(r4.tendon).toBeNull();
    const rb = await p.ev<any>("window.__involve.viewer.bodies.map((b) => b.info)");
    const moving = rb.findIndex((b: any) => b.kind === "slide");
    expect(moving).toBeGreaterThanOrEqual(0);
    await p.ev(`window.__involve.select(${moving})`);
    const n = r4.traj.num("t").length;
    for (const f of [0, Math.floor(n / 2), n - 1]) {
      await p.seek(f);
      const r = (await p.ev<any>("window.__involve.readout()")).value;
      const e = expected(r4.traj, rb[moving], moving, f);
      expect(Math.abs(r.coordinate - e.coord)).toBeLessThanOrEqual(e.coordTol);
      expect(Math.abs(r.speed - e.speed)).toBeLessThanOrEqual(e.speedTol);
      expect(r.drive).toBeNull();
      expect(r.lines.at(-1)).toBe("drive and stop forces: in no file the viewer reads (a particle run)");
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("F-1 on a scene edited after its run: the joints refused cost the forces alone, the cords still laid from their turns", async ({ browser }) => {
  // The verifier of N.6 part 2: the app asked for the turns and the joints
  // in one request, and the server's refusal of the joints (the file's
  // stops no longer the scene's) lost the turns too, the pulley's wrap
  // drawn as two chords.  Now the turns are asked again without them.
  const p = await Page.make(browser);
  try {
    await p.open(CW);
    const n = (await p.state()).frames as number;
    const fs_ = [0, Math.floor(n / 2), n - 1];
    const want = new Map<number, any>();
    for (const f of fs_) want.set(f, await p.ev(`window.__involve.ropesAt(${f}, false)`));
    await p.open(CW_EDITED);
    // Since F.6 the errors also carry the springs' (null when served):
    // the joints refused, the springs are still served, their own ask
    // untouched by the joints' refusal (F.6's FrameStore, one request).
    const errs = await p.ev<any>("window.__involve.turnsErrors()");
    expect(errs).toEqual({ turns: null, joints: expect.stringContaining("not the scene's joints"), springs: null });
    expect(errs.springs, "the springs served though the joints were refused").toBeNull();
    expect(await p.ev("window.__involve.jointsMeta()")).toBeNull();
    for (const f of fs_) {
      const got = await p.ev<any[]>(`window.__involve.ropesAt(${f}, false)`);
      expect(got.length).toBeGreaterThan(0);
      for (const r of got) {
        expect(r.exact, `f${f}: laid from the turns`).toBe(true);
        expect(r.kind, `f${f}: a wrap round the pulley`).toContain(1); // SEG_WRAP
      }
      // the same line the run drew before its scene was edited
      expect(got.map((r) => r.points)).toEqual(want.get(f).map((r: any) => r.points));
    }
    const run = await p.ev<any>("window.__involve.viewer.bodies.map((b) => b.info)");
    const car = run.findIndex((b: any) => b.name === "Car");
    expect(car).toBeGreaterThanOrEqual(0);
    await p.ev(`window.__involve.select(${car})`);
    await p.seek(n - 1);
    const r = await p.ev<any>("window.__involve.readout()");
    const last = r.value.lines.at(-1) as string;
    expect(last).toMatch(/^drive and stop forces: not read \(422 .*tendon\.npz: .*not the scene's joints .*\)$/);
    expect(r.shown).toContain(last);
    // its travel still read from the frames
    expect(r.value.coordinate).not.toBeNull();
    // the long line wraps inside a bounded panel, not across the window
    const box = await p.page.locator("#info").boundingBox();
    expect(box!.width).toBeLessThanOrEqual(440.5);
    await p.shot("F1_edited_scene_cw");
    // the only errors the page saw are the refused requests' own
    expect(p.errors.filter((e) => !/status of 422/.test(e))).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- F-2 ------------------------------------------------------------------------

/** The plot's values for a quantity, chosen from its menu as a person
 *  would (the select), once the series is whole: the plot's key is the
 *  one chosen and its values have a number at every frame where the
 *  files (`files`, the run's length) have one.  Rung AE.3 (issue 0005, CI
 *  run 48186832515): a fixed 150 ms read the series while one chunk's
 *  tendon data was missing (`Page.open` can return before the store
 *  exists, AE.0's cause 2) and F-2 on mk2 got null for about 500 frames;
 *  the wait is on the state read, never on a time. */
async function plotOf(p: Page, key: string, files: ArrayLike<number>): Promise<any> {
  await p.page.selectOption("#plotQuantity", key);
  const known = Array.from(files, (x) => Number.isFinite(x));
  try {
    // a whole mk2 load takes about a second here (AE.0); the bound is the
    // runner's slack for a series that does come whole, not a sleep
    await p.page.waitForFunction(
      ([k, known]) => {
        const pl = (window as any).__involve.plot();
        return pl.key === k && pl.values !== null && pl.values.length === known.length && known.every((w: boolean, f: number) => !w || pl.values[f] !== null);
      },
      [key, known] as const,
      { timeout: 120_000 },
    );
  } catch (e) {
    // say what the series was when the wait gave up: the frames null where
    // the files have a number
    const pl = await p.ev<any>("window.__involve.plot()");
    const nulls = (pl.values ?? []).flatMap((v: number | null, f: number) => (v === null && known[f] ? [f] : []));
    const s = await p.state();
    throw new Error(
      `plot ${key}: not whole (key ${pl.key}, ${pl.values?.length ?? "no"} values of ${known.length}; null at ${nulls.length} frames ${nulls.length ? `${nulls[0]}..${nulls[nulls.length - 1]}` : ""}; loaded ${s.loaded} of ${s.frames}, complete ${s.complete}): ${String(e)}`,
    );
  }
  const pl = await p.ev<any>("window.__involve.plot()");
  expect(pl.key).toBe(key);
  expect(pl.hidden).toBe(false);
  return pl;
}

test("F-2: the plotted quantity is the run's files', the playhead shared, a value read at the pointer", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(CW);
    const { traj, tendon } = files(CW);
    const n = traj.num("t").length;
    const opts = (await p.ev<any>("window.__involve.plot()")).options.map((o: any) => o.key);
    // rung AN.11 (attempt 4): and its load's force, from the scene's table
    expect(opts).toEqual(["", "tension:0", "coordinate:1", "speed:1", "coordinate:2", "speed:2", "stop:0", "stop:1", "stop:2", "load:0"]);
    // a cord's tension: the most along it each frame, trajectory.npz's
    const T = traj.num("tension");
    const P = traj.get("tension").shape[1]!;
    const rope = traj.meta().cables[0];
    const most = Float64Array.from({ length: n }, (_, f) => {
      let m = 0;
      for (let k = rope.start; k < rope.end; k++) m = Math.max(m, T[f * P + k]!);
      return Math.fround(m);
    });
    let pl = await plotOf(p, "tension:0", most);
    expect(pl.values).toHaveLength(n);
    for (let f = 0; f < n; f++) expect(pl.values[f], `tension f${f}`).toBe(most[f]);
    // a slide's travel, the files' to float32
    const bodies = await p.ev<any>("window.__involve.viewer.bodies.map((b) => b.info)");
    const travel = Array.from({ length: n }, (_, f) => expected(traj, bodies[1], 1, f));
    pl = await plotOf(p, "coordinate:1", travel.map((e) => e.coord));
    for (let f = 0; f < n; f += 7) {
      const e = travel[f]!;
      expect(Math.abs(pl.values[f] - e.coord), `travel f${f}`).toBeLessThanOrEqual(e.coordTol);
    }
    // each stop's force, tendon.npz's number for number
    const stops: string[] = tendon!.meta().stops;
    for (let k = 0; k < stops.length; k++) {
      const want = column(tendon!, "stop_force", "stops", stops[k]!);
      pl = await plotOf(p, `stop:${k}`, want);
      expect(pl.values).toEqual(Array.from(want));
    }
    // its load's force (rung AN.11, attempt 4): |F| from the scene's table
    // as the server gave it, read as the solver reads it (linear between
    // rows, held at its ends) at each frame's time, trajectory.npz's t
    const table: number[][] = (await p.ev<any>("window.__involve.loads()")).info[0].force;
    const tt = traj.num("t");
    const at = (t: number, k: number): number => {
      if (table.length === 1 || t >= table[table.length - 1]![0]!) return table[table.length - 1]![k]!;
      if (t <= table[0]![0]!) return table[0]![k]!;
      let j = 0;
      while (table[j + 1]![0]! <= t) j++;
      return table[j]![k]! + ((table[j + 1]![k]! - table[j]![k]!) * (t - table[j]![0]!)) / (table[j + 1]![0]! - table[j]![0]!);
    };
    const loadF = Array.from({ length: n }, (_, f) => Math.hypot(at(tt[f]!, 1), at(tt[f]!, 2), at(tt[f]!, 3)));
    pl = await plotOf(p, "load:0", loadF);
    for (let f = 0; f < n; f++) expect(Math.abs(pl.values[f] - loadF[f]!), `load f${f}`).toBeLessThanOrEqual(1e-9 * Math.max(1, loadF[f]!));
    console.log(`F-2: load 0's table ${JSON.stringify(table)}; plotted ${pl.values[0]} N at frame 0, ${pl.values[n - 1]} N at frame ${n - 1}`);
    // the playhead is the timeline's frame
    for (const f of [0, 200, n - 1]) {
      await p.seek(f);
      const h = (await p.ev<any>("window.__involve.plot()")).head;
      expect(Math.abs(h - (f / (n - 1)) * 1000)).toBeLessThan(0.01);
    }
    // the pointer reads the value at its frame; a press goes there
    const strip = (await p.page.locator("#plotStrip").boundingBox())!;
    const frac = 0.37;
    const x = strip.x + frac * strip.width;
    const want = Math.round((frac * strip.width * (n - 1)) / strip.width);
    await p.page.mouse.move(x, strip.y + strip.height / 2);
    await p.page.waitForTimeout(100);
    pl = await p.ev<any>("window.__involve.plot()");
    expect(pl.text).toContain("at the pointer");
    expect(pl.text).toContain(`frame ${want}:`);
    const v = column(tendon!, "stop_force", "stops", stops[2]!)[want]!;
    expect(pl.text).toContain(v === 0 ? ": 0 N" : `${v < 1 ? (v * 1000).toPrecision(3) + " mN" : v.toPrecision(3) + " N"}`);
    await p.shot("F2_counterweight_stop_pointer");
    await p.page.mouse.down();
    await p.page.mouse.up();
    await p.page.waitForFunction(`window.__involve.state().frame === ${want}`);
    // off the strip, it reads at the playhead
    await p.page.mouse.move(700, 300);
    await p.page.waitForTimeout(100);
    expect((await p.ev<any>("window.__involve.plot()")).text).toContain(`at the playhead: t = `);

    // a drive: the relay's drum, tendon.npz's
    await p.open(RELAY);
    const rf = files(RELAY);
    const drive = column(rf.tendon!, "drive", "dofs", "Drum");
    pl = await plotOf(p, "drive:4", drive);
    expect(pl.values).toEqual(Array.from(drive));
    await p.shot("F2_relay_drum_drive");
    // nothing plotted: the strip goes
    await p.page.selectOption("#plotQuantity", "");
    expect((await p.ev<any>("window.__involve.plot()")).hidden).toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("F-2 on the reference run: a stop's force over mk2's whole cycle is tendon.npz's", async ({ browser }) => {
  test.skip(!hasMk2, "the reference set's mk2 cycle is not here");
  const p = await Page.make(browser);
  try {
    await p.open(MK2, 0, false);
    const { tendon } = files(MK2);
    const stops: string[] = tendon!.meta().stops;
    const k = stops.indexOf("A.land_bottom|B.collar_top");
    const want = column(tendon!, "stop_force", "stops", stops[k]!);
    const pl = await plotOf(p, `stop:${k}`, want);
    expect(pl.values).toEqual(Array.from(want));
    await p.shot("F2_mk2_collar_stop");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung AE.3 (issue 0005): the server busy on one chunk's tendon data, as
// `involve serve` answers a request past its response time (a 503), on CI's
// slower runner.  AE.0 reproduced F-2's nulls so: the store kept the 503
// as a refusal and counted the chunk loaded without its stops' forces, the
// plot null over its frames for good.  A route answers the second chunk's
// /api/turns (the request carrying the joints) 503 once; the store asks it
// again, and the stop's force is tendon.npz's number for number.
test("F-2 on the reference run, one chunk's turns answered 503 once: asked again, the stop's force is tendon.npz's", async ({ browser }) => {
  test.skip(!hasMk2, "the reference set's mk2 cycle is not here");
  const p = await Page.make(browser);
  try {
    let chunkFrames = 0;
    let busy = "";
    await p.page.route(/\/api\/turns\?/, async (route) => {
      const u = new URL(route.request().url());
      const start = Number(u.searchParams.get("start"));
      if (start === 0) chunkFrames ||= Number(u.searchParams.get("count"));
      if (!busy && chunkFrames > 0 && start === chunkFrames && u.searchParams.get("joints") === "1") {
        busy = u.search;
        return route.fulfill({ status: 503, headers: { "retry-after": "1" }, body: "the answer was not produced within its time (AE.3's route)" });
      }
      return route.continue();
    });
    await p.open(MK2, 0, false);
    const { tendon } = files(MK2);
    const stops: string[] = tendon!.meta().stops;
    const k = stops.indexOf("A.land_bottom|B.collar_top");
    const want = column(tendon!, "stop_force", "stops", stops[k]!);
    const pl = await plotOf(p, `stop:${k}`, want);
    expect(busy, "the route answered one chunk's turns 503").not.toBe("");
    expect(pl.values).toEqual(Array.from(want));
    const s = await p.state();
    expect([s.complete, s.loaded, s.error]).toEqual([true, s.frames, null]);
    expect(await p.ev("window.__involve.turnsErrors().turns")).toBeNull();
    // Chromium's own line for the one response the route made 503 (the
    // network's, logged as a console error), and nothing from the app
    expect(p.errors).toEqual(["Failed to load resource: the server responded with a status of 503 (Service Unavailable)"]);
  } finally {
    await p.close();
  }
});

// ---- F-3 ------------------------------------------------------------------------

test("F-3: a body hovered is named and its row marked; a row hovered marks its body; a click selects it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 130);
    const bodies = await p.ev<any>("window.__involve.viewer.bodies.map((b) => b.info)");
    // the cords hidden: the drum is wound over (a cord under the pointer is
    // named first, rung N.2), and a hidden cord is not picked
    const cords = (await p.state()) && (await p.ev<number>("window.__involve.viewer.current.cables.length"));
    for (let j = 0; j < cords; j++) await p.ev(`window.__involve.setCableVisible(${j}, false)`);
    for (let i = 1; i < bodies.length; i++) {
      const at = await pixelOn(p, i);
      await p.page.mouse.move(at.x, at.y);
      await p.page.waitForFunction(`window.__involve.marks().hovered === ${i}`);
      const tip = await p.ev<any>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      // since rung F.9 its colour after its kind: the kind's, the relay giving none
      expect(tip.text).toBe(`${bodies[i].name}${bodies[i].kind}${colourWords(bodyColour(bodies[i]))}`);
      const m = await p.ev<any>("window.__involve.marks()");
      m.rows.forEach((c: string, k: number) => expect(c.split(" ").includes("hovered"), `row ${k}`).toBe(k === i));
      if (i === 1) await p.shot("F3_relay_hover_lift");
    }
    for (let j = 0; j < cords; j++) await p.ev(`window.__involve.setCableVisible(${j}, true)`);
    // the pointer off every body: no mark, no tooltip
    await p.page.mouse.move(700, 120);
    await p.page.waitForFunction("window.__involve.marks().hovered === null");
    // a row hovered marks its body in the view (the Bodies view shown)
    await showView(p.page, "bodies");
    const row = p.page.locator("#bodyList .component-item").nth(3);
    await row.hover();
    expect((await p.ev<any>("window.__involve.marks()")).hovered).toBe(3);
    await p.page.mouse.move(700, 120);
    // a click on a body selects it; an orbit (a drag) does not
    const lift = await pixelOn(p, 1);
    await p.page.mouse.click(lift.x, lift.y);
    expect((await p.ev<any>("window.__involve.marks()")).selected).toBe(1);
    expect((await p.ev<any>("window.__involve.readout()")).value.title).toBe("Lift (slide)");
    expect(await p.page.locator("#bodyList .component-item").nth(1).getAttribute("class")).toContain("selected");
    const shuttle = await pixelOn(p, 2);
    await p.page.mouse.move(shuttle.x, shuttle.y);
    await p.page.mouse.down();
    await p.page.mouse.move(shuttle.x + 60, shuttle.y + 30, { steps: 5 });
    await p.page.mouse.up();
    expect((await p.ev<any>("window.__involve.marks()")).selected, "a drag orbits, it chooses nothing").toBe(1);
    await showView(p.page, "controls");
    await p.page.click("#home");
    await p.page.waitForTimeout(300);
    await p.shot("F3_relay_selected_lift");
    await showView(p.page, "bodies");
    // the read-out let go by its button
    await p.page.click("#readoutClear");
    expect((await p.ev<any>("window.__involve.readout()")).value).toBeNull();
    expect((await p.ev<any>("window.__involve.marks()")).selected).toBeNull();

    // from the keyboard: Tab to a body's name, Enter chooses it, Space lets go
    const name = p.page.locator("#bodyList .component-name").nth(3);
    await name.focus();
    expect((await p.ev<any>("window.__involve.marks()")).hovered, "a name focused marks its body").toBe(3);
    await p.page.keyboard.press("Enter");
    expect((await p.ev<any>("window.__involve.marks()")).selected).toBe(3);
    expect(await name.getAttribute("aria-pressed")).toBe("true");
    const before = (await p.state()).frame;
    await p.page.keyboard.press(" ");
    expect((await p.ev<any>("window.__involve.marks()")).selected).toBeNull();
    expect((await p.state()).playing, "Space on the name is the button's, not play").toBe(false);
    expect((await p.state()).frame).toBe(before);

    // a body with no mesh: its glyph (the shipped capstan's post) is picked
    await p.open(CAPSTAN);
    const cb = await p.ev<any>("window.__involve.viewer.bodies.map((b) => b.info)");
    const post = cb.findIndex((b: any) => b.name === "Post");
    expect(post).toBeGreaterThanOrEqual(0);
    const gs = await p.ev<any[]>(`window.__involve.glyphs().filter((g) => g.body === ${post} && g.visible)`);
    expect(gs.length, "the post is drawn by glyphs").toBeGreaterThan(0);
    // a pixel on one of its glyphs with no cord over it, searched in the page
    const hit = await p.ev<{ x: number; y: number } | null>(`(() => {
      const I = window.__involve;
      for (const g of I.glyphs().filter((g) => g.body === ${post} && g.visible)) {
        const c = I.toClient(...g.world);
        for (let d = 0; d <= 80; d += 2)
          for (let a = 0; a < 24; a++) {
            const x = c.x + d * Math.cos((a * Math.PI) / 12), y = c.y + d * Math.sin((a * Math.PI) / 12);
            if (I.pickBody(x, y) === ${post} && !I.hover(x, y)) return { x, y };
          }
      }
      return null;
    })()`);
    expect(hit, "a pixel on the post's glyph").not.toBeNull();
    await p.page.mouse.move(hit!.x, hit!.y);
    await p.page.waitForFunction(`window.__involve.marks().hovered === ${post}`);
    // since rung F.9 its colour after its kind: the kind's, this scene giving none
    expect((await p.ev<any>("window.__involve.tooltip()")).text).toBe(`${cb[post].name}${cb[post].kind} (no mesh: drawn from the scene)${colourWords(bodyColour(cb[post]))}`);
    await p.shot("F3_capstan_hover_post");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- F-4 ------------------------------------------------------------------------

/** The camera's view and whether the model's box is inside the free part. */
async function checkView(p: Page, axis: 0 | 1 | 2, label: string): Promise<void> {
  const v = await p.ev<any>("window.__involve.view()");
  const want = [0, 0, 0];
  want[axis] = -1;
  // the view along gravity is tilted 1e-3 rad off its pole (camera.ts)
  for (let k = 0; k < 3; k++) expect(Math.abs(v.direction[k] - want[k]!), `${label}: direction ${v.direction}`).toBeLessThan(2e-3);
  expect(Math.abs(v.distance / v.homeDistance - 1), `${label}: at the home distance`).toBeLessThan(1e-9);
  const { min, max } = v.box;
  const view = await p.page.locator("#view").boundingBox();
  for (let c = 0; c < 8; c++) {
    const q = [c & 1 ? max[0] : min[0], c & 2 ? max[1] : min[1], c & 4 ? max[2] : min[2]];
    const s = await p.ev<any>(`window.__involve.toClient(${q.join(",")})`);
    const x = s.x - view!.x;
    const y = s.y - view!.y;
    expect(x >= v.free.x - 1 && x <= v.free.x + v.free.w + 1 && y >= v.free.y - 1 && y <= v.free.y + v.free.h + 1, `${label}: corner ${c} at ${x.toFixed(0)}, ${y.toFixed(0)} in ${JSON.stringify(v.free)}`).toBe(true);
  }
}

test("F-4: along -X, -Y, -Z: the home distance, the model in the uncovered view, by click and by key", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    for (const id of [RELAY, CW]) {
      await p.open(id);
      await showView(p.page, "controls");
      for (const [axis, btn] of [[0, "#viewX"], [1, "#viewY"], [2, "#viewZ"]] as const) {
        await p.page.click(btn);
        await p.page.waitForTimeout(250);
        await checkView(p, axis, `${id} ${btn}`);
        await p.shot(`F4_${id.split("/")[1]!.split(".")[0]}_${btn.slice(1)}`);
      }
    }
    // from the keyboard: the button focused, Enter
    await p.page.locator("#home").click();
    await p.page.locator("#viewY").focus();
    await p.page.keyboard.press("Enter");
    await p.page.waitForTimeout(250);
    await checkView(p, 1, "Enter on along -Y");
    // a view of the column shown and closed again: until M.1 the view was
    // fitted again into the free part each time (U-2); now nothing but the
    // user's view controls moves it (the owner's item 1) - the camera is
    // where it was to the float, along -Y still, the model in the part it
    // was fitted into
    const cam0 = await p.ev<any>("window.__involve.camera()");
    await p.page.click("#controlsToggle");
    await p.page.waitForTimeout(400);
    await checkView(p, 1, "after the View shown");
    await p.page.click("#controlsToggle");
    await p.page.waitForTimeout(400);
    await checkView(p, 1, "after the View closed");
    const cam1 = await p.ev<any>("window.__involve.camera()");
    expect([cam1.position, cam1.target], "the camera kept through the column's changes").toEqual([cam0.position, cam0.target]);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- F-5 ------------------------------------------------------------------------

/** The triad's drawn arrow for `name`: its end (SVG units, y down). */
function arrowOf(svg: string, colour: string): [number, number] {
  const m = new RegExp(`<line x1="0" y1="0" x2="(-?[\\d.]+)" y2="(-?[\\d.]+)" stroke="${colour}"`).exec(svg);
  expect(m, `an arrow in ${colour}`).not.toBeNull();
  return [Number(m![1]), Number(m![2])];
}

test("F-5: the corner axes follow the camera, gravity's arrow from the scene, the grid's square in the legend", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY);
    const gravity: number[] = ((await (await fetch(`${server.url}api/run?run=${encodeURIComponent(RELAY)}`)).json()) as any).gravity;
    const ang = (a: number[], b: number[]): number => Math.acos(Math.max(-1, Math.min(1, (a[0]! * b[0]! + a[1]! * b[1]!) / (Math.hypot(a[0]!, a[1]!) * Math.hypot(b[0]!, b[1]!)))));
    await showView(p.page, "controls");
    for (const btn of ["#home", "#viewX", "#viewY"]) {
      await p.page.click(btn);
      await p.page.waitForTimeout(400);
      // each world axis's screen direction, by projecting the axis itself
      const c = (await p.ev<any>("window.__involve.view()")).box;
      const o = [(c.min[0] + c.max[0]) / 2, (c.min[1] + c.max[1]) / 2, (c.min[2] + c.max[2]) / 2];
      const s0 = await p.ev<any>(`window.__involve.toClient(${o.join(",")})`);
      const t = await p.ev<any>("window.__involve.triad()");
      const colours = { X: "#ff5a5a", Y: "#5ad25a", Z: "#5a9bff" } as const;
      for (const [k, name] of ["X", "Y", "Z"].entries()) {
        const e = [0, 0, 0];
        e[k] = 0.01;
        const s1 = await p.ev<any>(`window.__involve.toClient(${o[0]! + e[0]!},${o[1]! + e[1]!},${o[2]! + e[2]!})`);
        const screen = [s1.x - s0.x, s1.y - s0.y];
        const drawn = arrowOf(t.svg, colours[name as "X"]);
        if (Math.hypot(...screen) < 1e-3 * 1000 || Math.hypot(...drawn) < 9) continue; // end on: a dot, not an arrow
        // within 4 deg: the triad is the rotation alone, the projection has perspective
        expect(ang(screen, drawn), `${btn} ${name}: drawn ${drawn} vs projected ${screen}`).toBeLessThan((4 * Math.PI) / 180);
      }
      // gravity's arrow along the projection of the scene's gravity
      const gn = Math.hypot(gravity[0]!, gravity[1]!, gravity[2]!);
      const s2 = await p.ev<any>(`window.__involve.toClient(${o.map((x, k) => x + (0.01 * gravity[k]!) / gn).join(",")})`);
      const gs = [s2.x - s0.x, s2.y - s0.y];
      const gd = arrowOf(t.svg, "#f0c040");
      expect(ang(gs, gd), `${btn} g`).toBeLessThan((4 * Math.PI) / 180);
      // the triad lies in the view, not under a panel.  M.1: the view's
      // free rectangle is now the part the camera framed (the model's
      // place), which a corner triad is meant to sit beside, not in; so
      // the triad is held inside the canvas and clear of every panel
      const clear = await p.ev<string[]>(`(() => {
        const t = ${JSON.stringify(t.rect)};
        const c = document.querySelector("#view").getBoundingClientRect();
        const bad = [];
        if (t.left < c.left - 1 || t.right > c.right + 1 || t.top < c.top - 1 || t.bottom > c.bottom + 1) bad.push("outside the canvas");
        for (const sel of ["#activity", "#column", "#info", "#plot", "#eventLine", "#timeline"]) {
          const e = document.querySelector(sel);
          if (!e || e.hidden || e.getClientRects().length === 0) continue;
          const r = e.getBoundingClientRect();
          const w = Math.min(t.right, r.right) - Math.max(t.left, r.left), h = Math.min(t.bottom, r.bottom) - Math.max(t.top, r.top);
          if (w > 0 && h > 0) bad.push(sel);
        }
        return bad;
      })()`);
      expect(clear, `${btn}: the triad clear of every panel, inside the canvas`).toEqual([]);
    }
    await p.shot("F5_relay_viewY_triad");
    // the grid's square: since rung M.2 the round length in millimetres (1,
    // 2 or 5 times a power of ten) nearest a tenth of the model's largest
    // extent on a log scale (F-5's tenth, made readable), in the legend
    const t = await p.ev<any>("window.__involve.triad()");
    const box = (await p.ev<any>("window.__involve.view()")).box;
    const size = Math.max(...[0, 1, 2].map((k) => box.max[k] - box.min[k]));
    const tenthMm = (size / 10) * 1000;
    const rounds = [-2, -1, 0, 1, 2, 3, 4].flatMap((e) => [1, 2, 5].map((m) => Number(`${m}e${e}`)));
    const want = rounds.reduce((a, c) => (Math.abs(Math.log(c / tenthMm)) < Math.abs(Math.log(a / tenthMm)) ? c : a));
    expect(Math.abs(t.grid * 1000 - want), `the square ${t.grid * 1000} mm, the round length nearest ${tenthMm} mm`).toBeLessThan(1e-9);
    expect(Math.abs(Math.log(want / tenthMm))).toBeLessThan(Math.log(2.5));
    const mm = t.grid * 1000;
    expect(t.gridText).toBe(`Grid: one square is ${mm >= 100 ? mm.toFixed(0) : mm >= 10 ? mm.toFixed(1) : mm.toPrecision(3)} mm across.`);
    expect(await p.page.locator("#gridNote").isVisible()).toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- narrow, touch ----------------------------------------------------------------

/** The tooltip's area over the info panel (px^2), 0 when it is hidden. */
function tipOverInfo(p: Page): Promise<number> {
  return p.ev<number>(`(() => {
    const t = document.querySelector("#tooltip"), i = document.querySelector("#info");
    if (t.hidden) return 0;
    const a = t.getBoundingClientRect(), b = i.getBoundingClientRect();
    return Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left)) * Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));
  })()`);
}

test("the features at 360 px by touch: a tap selects, the read-out shows, the plot reads, the views fit", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 });
  try {
    await p.open(CW, 300);
    const lay = await p.ev<any>("window.__involve.layout()");
    expect(lay.narrow).toBe(true);
    // rung AH.6 (the owner's ruling 3 on AH.1: a part is picked where it is
    // drawn): the counterweight's three stops are shown, their blocks drawn
    // as edges over the car, and a tap on the car chooses the car.  AH.1's
    // attempt 2 hid them first: their edges' pick reach covered the 24 x 23
    // px car (of its 496 pixels a tap chose a stop at 470, the car at 11);
    // since AH.6 an edge over a body is the pointer's only where drawn
    // (pick.ts wireHit), and the car keeps 94 of them (AH.6's carpick.mjs)
    // rung AN.8 (2.0.0's item 4, the owner's decision 3): the counterweight's
    // stops are on meshed bodies, so their blocks are not drawn by default
    // (the parts show the buffer and the bracket): each listed and its row
    // shown, none drawn, and the car picked where it is drawn all the more
    const shown = await p.ev<any>("window.__involve.stops()");
    expect(shown.stops.length, "the counterweight's stops").toBeGreaterThan(0);
    expect(shown.visible.every((v: boolean) => v), "every stop's row shown").toBe(true);
    expect(shown.stops.every((s: any) => s.lines === null), "no stop's blocks drawn by default on its meshed bodies").toBe(true);
    // a tap on the car: its name in the tooltip, chosen, the read-out on screen
    const car = await pixelOn(p, 1);
    await p.page.touchscreen.tap(car.x, car.y);
    await p.page.waitForTimeout(300);
    expect((await p.ev<any>("window.__involve.marks()")).selected).toBe(1);
    // its colour after its kind (rung F.9): the kind's as drawn, this scene giving none
    const carColour = (await p.ev<any>("window.__involve.colours()")).drawn.bodies[1];
    expect((await p.ev<any>("window.__involve.tooltip()")).text).toBe(`Carslide${colourWords({ colour: carColour, source: "kind" })}`);
    // narrow, the read-out alone: the run's summary leaves the panel
    expect(await p.page.locator("#infoText").isVisible()).toBe(false);
    const ro = (await p.page.locator("#readout").boundingBox())!;
    expect(ro.x >= 0 && ro.x + ro.width <= 360 && ro.y >= 0 && ro.y + ro.height <= 740, JSON.stringify(ro)).toBe(true);
    // the tap's tooltip clear of the read-out it opened, while it is shown:
    // since the closing walk-through's round 2 (item 5) a tap on the plot
    // below lets the tip go, so the same check further down finds it
    // hidden; here it is held while the tip is up
    expect((await p.ev<any>("window.__involve.tooltip()")).hidden).toBe(false);
    expect(await tipOverInfo(p), "the tooltip's area over the info panel just after the tap, px^2").toBe(0);
    // the plot: chosen from its menu, a tap on the strip goes to its frame and reads it
    await p.page.selectOption("#plotQuantity", "coordinate:1");
    await p.page.waitForTimeout(200);
    const strip = (await p.page.locator("#plotStrip").boundingBox())!;
    expect(strip.x >= 0 && strip.x + strip.width <= 360, JSON.stringify(strip)).toBe(true);
    const n = (await p.state()).frames;
    await p.page.touchscreen.tap(strip.x + strip.width * 0.5, strip.y + strip.height / 2);
    const want = Math.round(((strip.width * 0.5) / strip.width) * (n - 1));
    await p.page.waitForFunction(`Math.abs(window.__involve.state().frame - ${want}) <= 1`);
    expect((await p.ev<any>("window.__involve.plot()")).text).toMatch(/frame \d+: -?[\d.]+ mm/);
    // nothing scrolls sideways
    expect(await p.ev<number>("document.scrollingElement.scrollWidth")).toBeLessThanOrEqual(360);
    // a tap's tooltip clear of the read-out it opened (rung N.7; N.6's
    // second pass found it over the read-out at 390 px)
    expect(await tipOverInfo(p), "the tooltip's area over the info panel, px^2").toBe(0);
    await p.shot("narrow_360_selected_plot");
    // the views: the View shown over the 3-D view, a view taken, the model
    // fitted into what the dock over the view leaves (narrow, the column
    // covers the whole view: the fit is for when it closes, M.1)
    await p.page.locator("#controlsToggle").tap();
    await p.page.waitForTimeout(300);
    await p.page.locator("#viewZ").tap();
    await p.page.waitForTimeout(300);
    await checkView(p, 2, "360 px, View shown, along -Z");
    await p.shot("narrow_360_viewZ_controls_open");
    await p.page.locator("#controlsToggle").tap();
    await p.page.waitForTimeout(400);
    await checkView(p, 2, "360 px, View closed, along -Z");
    await p.shot("narrow_360_viewZ");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- the pick's cost ----------------------------------------------------------------

test("F-3's pick on the largest run: its cost a pointer move, measured", async ({ browser }) => {
  test.skip(!hasR4, "the reference set's r4 is not here");
  test.setTimeout(400_000);
  const p = await Page.make(browser);
  try {
    // every mesh drawn (cold, the server decimates them: most of a minute)
    const s = await p.open(R4, 15, true);
    const faces = await p.ev<number>("window.__involve.viewer.bodies.reduce((a, b) => a + b.faces, 0)");
    const view = (await p.page.locator("#view").boundingBox())!;
    const free = (await p.ev<any>("window.__involve.view()")).free;
    const ms = await p.ev<number[]>(`(() => {
      const I = window.__involve, out = [];
      for (let k = 0; k < 40; k++) {
        const x = ${view.x + free.x} + ${free.w} * (0.3 + 0.4 * ((k * 7) % 40) / 40), y = ${view.y + free.y} + ${free.h} * (0.3 + 0.4 * ((k * 13) % 40) / 40);
        const t0 = performance.now(); I.pickBody(x, y); out.push(performance.now() - t0);
      }
      return out.sort((a, b) => a - b);
    })()`);
    // rung AE.4: the bound is the host's; rung AG.6a: and the
    // measurement's, pickBody's own (issue 0013)
    const pick = hostBound("F-3's pickBody median", PICK_BODY_MS_DEV, PICK_BODY_MS_RUNNER, PICK_BODY_MS_RUNNER_MEASURED);
    console.log(`F-3: pickBody on r4 (${faces} faces drawn, frame ${s.frame}): median ${ms[20]!.toFixed(2)} ms, worst ${ms[39]!.toFixed(2)} ms over 40 points; bound ${pick.bound.toFixed(2)} ms (${pick.host})`);
    // the pick runs at most once a drawn frame (queued to the next
    // animation frame): it must leave a frame's time to draw
    expect(ms[20]!).toBeLessThan(pick.bound);
    // rung L.1: the hover and a click take one pick (main.ts pickAt), and
    // under L.1's rule a cord meets the body the ray finds in front of it
    // wherever it is (pick.ts).  1.7.1's pickAt cast no ray for a cord
    // whose segment ends on no body (a wrap, a via, a span between
    // cords), so a cord's hover cost the cord pick alone; L.1 casts it for
    // every cord.  So the measure is taken at the cords' own points too,
    // with the whole pick: the median under the same frame's budget
    const cordMs = await p.ev<{ ms: number[]; points: number }>(`(() => {
      const I = window.__involve, pts = [], out = [];
      const x0 = ${view.x + free.x}, y0 = ${view.y + free.y}, w = ${free.w}, h = ${free.h};
      I.viewer.current.cables.forEach((c, j) => {
        const n = c.points.length / 3;
        for (let k = 1; k < n - 1; k += Math.max(1, Math.floor(n / 8))) {
          const a = I.cablePoint(j, k);
          if (a && a.x > x0 && a.x < x0 + w && a.y > y0 && a.y < y0 + h && I.hover(a.x, a.y)) pts.push(a);
        }
      });
      const use = pts.filter((_, i) => i % Math.max(1, Math.floor(pts.length / 40)) === 0).slice(0, 40);
      for (const a of use) { const t0 = performance.now(); I.pickAt(a.x, a.y); out.push(performance.now() - t0); }
      return { ms: out.sort((a, b) => a - b), points: use.length };
    })()`);
    const mid = cordMs.ms[Math.floor(cordMs.ms.length / 2)]!;
    // rung AG.6a: pickAt's own bound, its own runner measurement (issue 0013)
    const pickAt = hostBound("F-3's pickAt median at the cord points", PICK_AT_MS_DEV, PICK_AT_MS_RUNNER, PICK_AT_MS_RUNNER_MEASURED);
    console.log(`F-3 (L.1): pickAt at r4's cord points: median ${mid.toFixed(2)} ms, worst ${cordMs.ms[cordMs.ms.length - 1]!.toFixed(2)} ms over ${cordMs.points} points; bound ${pickAt.bound.toFixed(2)} ms (${pickAt.host})`);
    expect(cordMs.points, "cord points of r4 in the view").toBeGreaterThanOrEqual(10);
    expect(mid).toBeLessThan(pickAt.bound);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
