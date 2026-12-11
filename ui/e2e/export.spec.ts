// Rung M.3 (1.2.0): playback, comparison and export, and walk 6's item-4
// faults, each held to what it promises in the app as it runs, on runs the
// suite makes from its fixtures:
//
// - the loop: playback goes from the last frame to the first and plays on;
//   off, it stops at the last;
// - two times side by side: a frame pinned draws its bodies as a ghost at
//   the pinned frame's poses (the run's files', to float32), the picture
//   showing it; the read-out and the plot give both values and the
//   difference, each against the files;
// - image out: the PNG saved is the view's size (or the multiple chosen),
//   its pixels the view's own (without panels: the canvas to the pixel; with
//   them: the info card's background where the card lies);
// - table out: the CSV saved, read back, equals the run's files to their
//   precision (trajectory.npz's float32 tensions number for number,
//   tendon.npz's stop forces number for number, a slide's travel to the
//   float32 frames' bound), its header naming the settings' units;
// - rung J.7 (1.9.0): a twisted segment's twist and helix length plotted,
//   with its rest length drawn across the length's strip, and in the CSV,
//   read back equal to tendon.npz's `twist_angle` (in turns) and
//   `twist_length` (in mm) number for number, in the plotted quantity's
//   table and in the read-out table with its cord selected (the ladder's
//   stroke, tests/ladders/twist_stroke/scene.json);
// - rung Y.8 (1.15.0): a contact's normal force, friction (the size of the
//   file's world vector) and gap (in mm) plotted and in the CSV, read back
//   equal to tendon.npz's `contact_normal`, the hypot of `contact_friction`'s
//   three components and `contact_gap` x 1000 number for number, in the
//   plotted quantity's table and in the read-out table with the contact
//   selected (not with a body selected); on the ladder's latch,
//   tests/ladders/contact_latch/scene.json;
// - rung Z.7 (1.16.0): a law's force (a moment on the pawl's hinge, N m),
//   gap (deg) and friction (N) plotted and in the CSV, read back equal to
//   tendon.npz's `law_force`, `law_gap` x 180 / pi and `law_friction`
//   number for number, in the plotted quantity's table and in the
//   read-out table with the law selected (not with a body selected); on
//   the ladder's ratchet with friction,
//   tests/ladders/ratchet_clicks_mu/scene.json;
// - rung AD.7 (1.20.0): a force law's force (N) and length (mm) plotted
//   and in the CSV, read back equal to tendon.npz's `force_law_force` and
//   `force_law_length` x 1000 number for number, in the plotted quantity's
//   table and in the read-out table with the force law selected (not with a
//   body selected); on the ladder's bumper, tests/ladders/bumper_settle;
// - rung AA.7 (1.17.0): each body's joint reaction, force and moment,
//   plotted at its size and in the CSV, read back equal to the hypot of
//   tendon.npz's `reaction_force` and `reaction_moment` vectors number for
//   number, in the plotted quantity's table and in the read-out table with
//   every body's; the body hovered names its joint's reaction at the frame
//   shown, in the settings' force (N and N m, and the automatic mN), at
//   1400 x 900 and 360 x 740, screenshots in both themes; on the ladder's
//   two-link chain, tests/ladders/chain_reactions/scene.json;
// - rung AG.4 (1.22.0): `involve export`'s CSV, the binary's, read back
//   through the viewer's own `parseCsv`: every number cell is the text
//   JavaScript writes for its number (`String(Number(cell))`, the viewer's
//   `csvNumber`), its rows the npz's frames, each cell the file's own
//   double, from the capstan's .isim (tendon.npz's `tension`, and
//   trajectory.npz's `X` by named columns over a range of frames);
// - the item-4 faults: the clock's zeros, the tooltip's and the legend's
//   words, the info card's points, the 404 page and its way back, the
//   tree's grouped example, the route_through_body row, the ruler's label
//   kept in the view, the capstan's coils picked front first.
//
// Screenshots go to out/e2e/export/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, slottedCrank, startServer, unzip, type Server, shoot, showView } from "./support";
import { parseCsv } from "../src/export";
import { STANDARD_UNITS, fmtForce, fmtTorque, quiet } from "../src/units";

const SHOTS = path.join(OUT, "export");
const CW = "0/counterweight.isim";
const CAPSTAN = "0/capstan.isim";
const FAULTS = "0/faults.isim";
/** The ladder's stroke run (rung J.7): its twisted sleeve, slack mid stroke. */
const TWIST = "0/twist/twist.isim";
const TWIST_SCENE = path.join(REPO, "tests", "ladders", "twist_stroke", "scene.json");
/** The ladder's bunch run (rung K.8): three sleeves over runners. */
const SLEEVE = "0/sleeve/sleeve.isim";
const SLEEVE_SCENE = path.join(REPO, "tests", "ladders", "sleeve_bunch", "scene.json");
/** Rung U.7: the ladder's hoist, a spur pair (a torque) and a rack (a
 *  force), as a run. */
const HOIST = "0/hoist/hoist.isim";
const HOIST_SCENE = path.join(REPO, "tests", "ladders", "coupling_hoist", "scene.json");
/** Rung W.7: the ladder's four-bar (a pin) and the slotted crank (a slot,
 *  support.ts slottedCrank), as runs. */
const FOURBAR = "0/fourbar/fourbar.isim";
const FOURBAR_SCENE = path.join(REPO, "tests", "ladders", "fourbar", "scene.json");
const SLOT = "0/slot/slot.isim";
/** Rung X.7: the ladder's lead screw (a screw) and its torsion lid (a
 *  joint spring), as runs. */
const LIFT = "0/lift/lift.isim";
const LID = "0/lid/lid.isim";
/** Rung Y.8: the ladder's latch (a contact, closed from its first step),
 *  run on past its release (its motor's duty ramp lifts the hook at about
 *  0.52 s), so its gap opens by millimetres and the gap's metres-to-the-
 *  settings'-length path is read at values far from zero (on the ladder's
 *  own 0.5 s run the gap is zero to rounding throughout). */
const LATCH = "0/latch/latch.isim";
const LATCH_SCENE = path.join(REPO, "tests", "ladders", "contact_latch", "scene.json");
const LATCH_END = 0.53;
/** Rung Z.7: the ladder's ratchet with friction at its pawl (its law's
 *  `mu`), so the run writes `law_friction` too, as a run. */
const PAWL = "0/pawl/pawl.isim";
const PAWL_SCENE = path.join(REPO, "tests", "ladders", "ratchet_clicks_mu", "scene.json");
/** Rung AD.7: the ladder's bumper, a part dropped onto it and settling
 *  (its force a push, negative, while closed; 0 while open). */
const BUMPER = "0/bumper/bumper.isim";
const BUMPER_SCENE = path.join(REPO, "tests", "ladders", "bumper_settle", "scene.json");
/** Rung AA.7: the ladder's two-link chain held by two cords, a run that
 *  writes the joints' reactions (a chained body: the owner's ruling 5 (a)). */
const CHAIN = "0/chain/chain.isim";
const CHAIN_SCENE = path.join(REPO, "tests", "ladders", "chain_reactions", "scene.json");
/** Rung AB.7: the ladder's belt_slip, two belts (closed cords) of two
 *  pulleys each, one slipping. */
const BELT = "0/belt/belt.isim";
const BELT_SCENE = path.join(REPO, "tests", "ladders", "belt_slip", "scene.json");
/** Rung AC.9: the ladder's gimbal (a universal driven on its two angles)
 *  and dropped part (a free body caught by a cord), as runs. */
const GIMBAL = "0/gimbal/gimbal.isim";
const DROPPED = "0/dropped/dropped.isim";
/** float32's relative rounding: the frames' X are float32. */
const F32 = 2 ** -24;

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-export-"));
  for (const n of ["counterweight", "capstan", "faults"]) {
    // the shipped capstan and faults (walk 6 saw the faults' route_through_body
    // row on the shipped one: a depth past 4 cord radii), the fixtures' counterweight
    const src = n === "counterweight" ? path.join(REPO, "ui", "e2e", "fixtures", `${n}.iscene`) : path.join(REPO, "examples", `${n}.iscene`);
    fs.copyFileSync(src, path.join(tmp, `${n}.iscene`));
    execFileSync(BINARY, ["run", path.join(tmp, `${n}.iscene`)], { stdio: "ignore" });
  }
  // an example as involve-examples lays one out: a folder holding the
  // scene packed, its run, and the scene unpacked
  const ex = path.join(tmp, "example", "relay");
  fs.mkdirSync(ex, { recursive: true });
  fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", "relay.iscene"), path.join(ex, "relay.iscene"));
  execFileSync(BINARY, ["run", path.join(ex, "relay.iscene")], { stdio: "ignore" });
  for (const [name, b] of unzip(fs.readFileSync(path.join(ex, "relay.iscene")))) {
    fs.mkdirSync(path.dirname(path.join(ex, "scene", name)), { recursive: true });
    fs.writeFileSync(path.join(ex, "scene", name), b);
  }
  // a run of one frame (M.3's verifier: Loop and Pin had nothing to do
  // there but were enabled): the relay's scene with a duration under one
  // output step, as the verifier made its own
  const one = path.join(tmp, "one");
  fs.mkdirSync(one, { recursive: true });
  for (const [name, b] of unzip(fs.readFileSync(path.join(ex, "relay.iscene")))) {
    fs.mkdirSync(path.dirname(path.join(one, name)), { recursive: true });
    fs.writeFileSync(path.join(one, name), b);
  }
  const sc = JSON.parse(fs.readFileSync(path.join(one, "scene.json"), "utf8"));
  sc.scenario.duration = 0.001;
  fs.writeFileSync(path.join(one, "scene.json"), JSON.stringify(sc));
  // --no-pack (rung AG.2): the folder run alone; a run folder holding its
  // NAME.isim is listed twice by the viewer until the next goal's index
  execFileSync(BINARY, ["run", path.join(one, "scene.json"), "--out", path.join(one, "run"), "--no-pack"], { stdio: "ignore" });
  // rung J.7: the ladder's stroke, a twisted segment's run
  fs.mkdirSync(path.join(tmp, "twist"));
  fs.copyFileSync(TWIST_SCENE, path.join(tmp, "twist", "scene.json"));
  execFileSync(BINARY, ["run", path.join(tmp, "twist", "scene.json")], { stdio: "ignore" });
  // rung K.8: the ladder's bunch, its sleeves' runners (--no-check: its
  // cores carry guides and no mesh, which the start checks refuse; its
  // monitors fire, so it exits non-zero and still writes its .isim)
  fs.mkdirSync(path.join(tmp, "sleeve"));
  fs.copyFileSync(SLEEVE_SCENE, path.join(tmp, "sleeve", "scene.json"));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "sleeve", "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // its events fired
  }
  // rung U.7: the ladder's hoist, its couplings (--no-check: its bodies
  // carry no mesh)
  fs.mkdirSync(path.join(tmp, "hoist"));
  fs.copyFileSync(HOIST_SCENE, path.join(tmp, "hoist", "scene.json"));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "hoist", "scene.json"), "--no-check", "--out", path.join(tmp, "hoist", "hoist.isim")], { stdio: "ignore" });
  } catch {
    // its events fired
  }
  // rung W.7: the four-bar's pin and the slotted crank's slot
  // (--no-check: their links carry no mesh)
  for (const [d, text] of [
    ["fourbar", fs.readFileSync(FOURBAR_SCENE, "utf8")],
    ["slot", slottedCrank()],
  ] as const) {
    fs.mkdirSync(path.join(tmp, d));
    fs.writeFileSync(path.join(tmp, d, "scene.json"), text);
    try {
      execFileSync(BINARY, ["run", path.join(tmp, d, "scene.json"), "--no-check", "--out", path.join(tmp, d, `${d}.isim`)], { stdio: "ignore" });
    } catch {
      // its events fired
    }
  }
  // rung X.7: the lead screw's and the lid's runs (--no-check: no mesh)
  for (const d of ["lift", "lid"] as const) {
    fs.mkdirSync(path.join(tmp, d));
    fs.copyFileSync(path.join(REPO, "tests", "ladders", d === "lift" ? "screw_lift" : "torsion_lid", "scene.json"), path.join(tmp, d, "scene.json"));
    try {
      execFileSync(BINARY, ["run", path.join(tmp, d, "scene.json"), "--no-check", "--out", path.join(tmp, d, `${d}.isim`)], { stdio: "ignore" });
    } catch {
      // its events fired
    }
  }
  // rung Y.8: the latch's run, its contact (--no-check: no mesh; its
  // monitors fire, so it exits non-zero and still writes its .isim)
  fs.mkdirSync(path.join(tmp, "latch"));
  const latch = JSON.parse(fs.readFileSync(LATCH_SCENE, "utf8"));
  latch.scenario.duration = LATCH_END;
  const load = latch.scenario.loads[0].force;
  load[load.length - 1][0] = LATCH_END;
  fs.writeFileSync(path.join(tmp, "latch", "scene.json"), JSON.stringify(latch, null, 1));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "latch", "scene.json"), "--no-check", "--out", path.join(tmp, "latch", "latch.isim")], { stdio: "ignore" });
  } catch {
    // its events fired
  }
  // rung Z.7: the ratchet's run, its law with friction (--no-check: no mesh)
  fs.mkdirSync(path.join(tmp, "pawl"));
  fs.copyFileSync(PAWL_SCENE, path.join(tmp, "pawl", "scene.json"));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "pawl", "scene.json"), "--no-check", "--out", path.join(tmp, "pawl", "pawl.isim")], { stdio: "ignore" });
  } catch {
    // its events fired
  }
  // rung AD.7: the bumper's run, its force law (--no-check: no mesh)
  fs.mkdirSync(path.join(tmp, "bumper"));
  fs.copyFileSync(BUMPER_SCENE, path.join(tmp, "bumper", "scene.json"));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "bumper", "scene.json"), "--no-check", "--out", path.join(tmp, "bumper", "bumper.isim")], { stdio: "ignore" });
  } catch {
    // its events fired
  }
  // rung AA.7: the chain's run, its joints' reactions (--no-check: no mesh)
  fs.mkdirSync(path.join(tmp, "chain"));
  fs.copyFileSync(CHAIN_SCENE, path.join(tmp, "chain", "scene.json"));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "chain", "scene.json"), "--no-check", "--out", path.join(tmp, "chain", "chain.isim")], { stdio: "ignore" });
  } catch {
    // its events fired
  }
  // rung AB.7: the belts' run (--no-check: no mesh)
  fs.mkdirSync(path.join(tmp, "belt"));
  fs.copyFileSync(BELT_SCENE, path.join(tmp, "belt", "scene.json"));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "belt", "scene.json"), "--no-check", "--out", path.join(tmp, "belt", "belt.isim")], { stdio: "ignore" });
  } catch {
    // its events fired
  }
  // rung AC.9: the gimbal's and the dropped part's runs (--no-check: no mesh)
  for (const [d, from] of [
    ["gimbal", "gimbal"],
    ["dropped", "dropped_part"],
  ] as const) {
    fs.mkdirSync(path.join(tmp, d));
    fs.copyFileSync(path.join(REPO, "tests", "ladders", from, "scene.json"), path.join(tmp, d, "scene.json"));
    try {
      execFileSync(BINARY, ["run", path.join(tmp, d, "scene.json"), "--no-check", "--out", path.join(tmp, d, `${d}.isim`)], { stdio: "ignore" });
    } catch {
      // its events fired
    }
  }
  server = await startServer([tmp]);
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
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 900 }, acceptDownloads: true, ...opts });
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
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    const s = await this.ev("window.__involve.state()");
    expect(s.error).toBeNull();
    return s;
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`window.__involve.state().frame === ${i}`);
  }
  async frames(): Promise<void> {
    await this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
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

/** The run's files, from its .isim. */
function files(id: string): { traj: Npz; tendon: Npz } {
  const f = path.join(tmp, id.split("/").slice(1).join("/"));
  return { traj: new Npz(f, "trajectory.npz"), tendon: new Npz(f, "tendon.npz") };
}

/** A cord's tension, the most along it, at each frame (trajectory.npz). */
function tensions(traj: Npz, cable: number): number[] {
  const T = traj.num("tension");
  const P = traj.get("tension").shape[1]!;
  const c = traj.meta().cables[cable];
  const n = traj.num("t").length;
  return Array.from({ length: n }, (_, f) => {
    let m = 0;
    for (let k = c.start; k < c.end; k++) m = Math.max(m, T[f * P + k]!);
    return Math.fround(m);
  });
}

/** A slide's travel from frame 0 along its axis (mm) at each frame, from
 *  trajectory.npz in float64, and the bound float32 frames allow it. */
function travel(traj: Npz, b: number, axis: number[]): { mm: number[]; tol: number[] } {
  const X = traj.num("X");
  const n = traj.num("t").length;
  const B = X.length / (3 * n);
  const an = Math.hypot(axis[0]!, axis[1]!, axis[2]!);
  const at = (k: number): number[] => [X[3 * (k * B + b)]!, X[3 * (k * B + b) + 1]!, X[3 * (k * B + b) + 2]!];
  const along = (k: number): number => (at(k)[0]! * axis[0]! + at(k)[1]! * axis[1]! + at(k)[2]! * axis[2]!) / an;
  const mm = Array.from({ length: n }, (_, k) => (along(k) - along(0)) * 1000);
  const tol = Array.from({ length: n }, (_, k) => 4 * Math.max(Math.hypot(...at(k)), Math.hypot(...at(0)), 1e-3) * F32 * 1000);
  return { mm, tol };
}

/** A download's file, saved by the button `sel`. */
async function saved(p: Page, sel: string): Promise<{ name: string; bytes: Buffer }> {
  const [dl] = await Promise.all([p.page.waitForEvent("download"), p.page.click(sel)]);
  const f = path.join(SHOTS, `dl_${dl.suggestedFilename()}`);
  await dl.saveAs(f);
  return { name: dl.suggestedFilename(), bytes: fs.readFileSync(f) };
}

test("the loop: from the last frame round to the first and on; off, playback stops at the last", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(CW);
    const last = s.frames - 1;
    // every frame, one a refresh: the end is reached in a few frames
    await p.ev("window.__involve.setSpeed(5)");
    await p.page.click("#loop");
    expect(await p.ev("window.__involve.loop()")).toBe(true);
    expect(await p.page.getAttribute("#loop", "aria-pressed")).toBe("true");
    await p.seek(last - 3);
    await p.ev("window.__involve.play()");
    await p.page.waitForFunction("(() => { const s = window.__involve.state(); return s.playing && s.frame > 0 && s.frame < 20; })()", undefined, { timeout: 20_000 });
    expect((await p.ev<any>("window.__involve.state()")).playing).toBe(true);
    await p.ev("window.__involve.pause()");
    // the key L turns it off, as its title says
    await p.page.keyboard.press("l");
    expect(await p.ev("window.__involve.loop()")).toBe(false);
    await p.seek(last - 3);
    await p.ev("window.__involve.play()");
    await p.page.waitForFunction("!window.__involve.state().playing", undefined, { timeout: 20_000 });
    expect((await p.ev<any>("window.__involve.state()")).frame).toBe(last);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("two times side by side: the pinned frame's ghost at its poses, both values and the difference against the files", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(CW);
    const n = s.frames;
    const { traj } = files(CW);
    const X = traj.num("X");
    const B = X.length / (3 * n);
    const names: string[] = await p.ev("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const infos = await p.ev<any[]>("window.__involve.viewer.bodies.map((b) => b.info)");
    // the view at the last frame, nothing pinned: its picture
    await p.seek(n - 1);
    await p.frames();
    const plain = await p.ev<string>("window.__involve.viewer.renderer.domElement.toDataURL()");
    // frame 0 pinned (the button, as a person pins), then back to the end
    await p.seek(0);
    await p.page.click("#pin");
    expect(await p.page.getAttribute("#pin", "aria-pressed")).toBe("true");
    await p.seek(n - 1);
    await p.frames();
    const pin = await p.ev<any>("window.__involve.pin()");
    expect(pin.frame).toBe(0);
    expect(pin.track).toBe("0%");
    // every drawn body's ghost at frame 0's pose: trajectory.npz's, float32
    expect(pin.ghost.length).toBeGreaterThan(0);
    for (const g of pin.ghost) {
      const i = names.indexOf(g.body);
      expect(i, g.body).toBeGreaterThanOrEqual(0);
      for (let c = 0; c < 3; c++) expect(g.position[c], `${g.body} ${c}`).toBe(Math.fround(X[3 * i + c]!));
    }
    // the picture shows it: the pixels differ from the unpinned picture
    // where the moving body was at frame 0
    const slide = infos.findIndex((b) => b.kind === "slide");
    expect(slide).toBeGreaterThanOrEqual(0);
    const at0 = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${X[3 * slide]}, ${X[3 * slide + 1]}, ${X[3 * slide + 2]})`);
    const atEnd = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${X[3 * ((n - 1) * B + slide)]}, ${X[3 * ((n - 1) * B + slide) + 1]}, ${X[3 * ((n - 1) * B + slide) + 2]})`);
    expect(Math.hypot(at0.x - atEnd.x, at0.y - atEnd.y), "the body moved on screen").toBeGreaterThan(10);
    const ghosted = await p.ev<string>("window.__involve.viewer.renderer.domElement.toDataURL()");
    const diff = await p.ev<{ at: number; total: number }>(`(async () => {
      const load = async (u) => { const i = new Image(); i.src = u; await i.decode(); const c = document.createElement("canvas"); c.width = i.width; c.height = i.height; const g = c.getContext("2d"); g.drawImage(i, 0, 0); return g.getImageData(0, 0, c.width, c.height).data; };
      const a = await load(${JSON.stringify(plain)});
      const b = await load(${JSON.stringify(ghosted)});
      const c = document.querySelector("#view canvas");
      const r = c.getBoundingClientRect();
      const k = c.width / r.width;
      const x0 = Math.round((${at0.x} - r.left) * k), y0 = Math.round((${at0.y} - r.top) * k);
      let at = 0, total = 0;
      for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) {
        const o = 4 * (y * c.width + x);
        const d = Math.abs(a[o] - b[o]) + Math.abs(a[o + 1] - b[o + 1]) + Math.abs(a[o + 2] - b[o + 2]);
        if (d > 24) { total++; if (Math.abs(x - x0) <= 6 * k && Math.abs(y - y0) <= 6 * k) at++; }
      }
      return { at, total };
    })()`);
    console.log(`ghost: ${diff.total} pixels changed, ${diff.at} of them by the slide's frame-0 place`);
    expect(diff.at, "the ghost drawn where the body was").toBeGreaterThan(0);
    await p.shot("pinned_ghost");
    // the read-out: the slide's travel now and pinned, and the difference
    await p.ev(`window.__involve.select(${slide})`);
    const lines: string[] = (await p.ev<any>("window.__involve.readout()")).shown.split(/(?=travel: |speed: |drive: |stop )/);
    const tr = travel(traj, slide, infos[slide].axis);
    const line = lines.find((l) => l.startsWith("travel: "));
    expect(line, lines.join(" | ")).toBeTruthy();
    const m = /^travel: (-?[\d.]+) mm now, (-?[\d.]+) mm pinned, difference ([+-]?[\d.]+) mm/.exec(line!);
    expect(m, line).not.toBeNull();
    const [now, then, d] = [Number(m![1]), Number(m![2]), Number(m![3])];
    // the words are the read-out's (about five figures): within their last place
    const place = (w: string): number => 10 ** -(w.split(".")[1]?.length ?? 0);
    expect(Math.abs(now - tr.mm[n - 1]!)).toBeLessThanOrEqual(place(m![1]!) / 2 + tr.tol[n - 1]!);
    expect(Math.abs(then - tr.mm[0]!)).toBeLessThanOrEqual(place(m![2]!) / 2 + tr.tol[0]!);
    expect(Math.abs(d - (tr.mm[n - 1]! - tr.mm[0]!))).toBeLessThanOrEqual(place(m![3]!) / 2 + tr.tol[n - 1]! + tr.tol[0]!);
    expect(lines.join(" ")).toContain("pinned frame 0, t = 0");
    // the plot: the pinned frame's tension and the difference
    await p.page.selectOption("#plotQuantity", "tension:0");
    await p.frames();
    const T = tensions(traj, 0);
    const pl = await p.ev<any>("window.__involve.pin()");
    expect(pl.plot).toBe(0);
    const pm = /^pinned frame 0: (-?[\d.]+) (m?N), difference ([+-]?[\d.]+) (m?N)$/.exec(pl.plotText);
    expect(pm, pl.plotText).not.toBeNull();
    const unit = (u: string): number => (u === "mN" ? 1e-3 : 1);
    const val = Number(pm![1]) * unit(pm![2]!);
    expect(Math.abs(val - T[0]!)).toBeLessThanOrEqual(Math.abs(T[0]!) * 5e-3 + 1e-9);
    const dv = Number(pm![3]) * unit(pm![4]!);
    expect(Math.abs(dv - (T[n - 1]! - T[0]!))).toBeLessThanOrEqual(Math.abs(T[n - 1]! - T[0]!) * 5e-3 + 1e-9);
    await p.shot("pinned_readout_plot");
    // P lets it go on its own frame (the key, as the title says)
    await p.seek(0);
    await p.page.keyboard.press("p");
    expect((await p.ev<any>("window.__involve.pin()")).frame).toBeNull();
    expect((await p.ev<any>("window.__involve.pin()")).ghost).toBeNull();
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("image out: the PNG is the view's size or the multiple chosen, its pixels the view's, the panels drawn when asked", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(CW, 100);
    await p.ev("window.__involve.select(1)");
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    await p.page.waitForFunction("!document.getElementById('exportBox').hidden");
    const view = await p.ev<{ w: number; h: number }>("window.__involve.viewer.viewSize");
    const scales = await p.ev<number[]>("window.__involve.imageScales()");
    console.log(`view ${view.w} x ${view.h}, multiples offered ${scales.join(", ")}`);
    expect(scales[0]).toBe(1);
    const labels = await p.ev<string[]>("[...document.querySelectorAll('#imageScale option')].map((o) => o.textContent)");
    expect(labels[0]).toBe(`${view.w} x ${view.h} px (window size)`);
    await p.shot("export_section");
    // saved by the button: a PNG of the view's size, its header says so
    const one = await saved(p, "#saveImage");
    expect(one.name).toBe("counterweight_frame100.png");
    expect(one.bytes.subarray(0, 8)).toEqual(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]));
    expect(one.bytes.readUInt32BE(16)).toBe(view.w);
    expect(one.bytes.readUInt32BE(20)).toBe(view.h);
    // its pixels the canvas's own (the page's pixel ratio is 1 here)
    const cmp = (png: string, panels: boolean): Promise<{ differ: number; total: number; info: number; infoDiffer: number }> =>
      p.ev(`(async () => {
        const i = new Image(); i.src = ${JSON.stringify(png)}; await i.decode();
        const o = document.createElement("canvas"); o.width = i.width; o.height = i.height;
        const g = o.getContext("2d"); g.drawImage(i, 0, 0);
        const a = g.getImageData(0, 0, o.width, o.height).data;
        const c = document.querySelector("#view canvas");
        const q = document.createElement("canvas"); q.width = c.width; q.height = c.height;
        const h = q.getContext("2d"); h.drawImage(c, 0, 0);
        const b = h.getImageData(0, 0, q.width, q.height).data;
        const v = document.getElementById("view").getBoundingClientRect();
        const r = document.getElementById("info").getBoundingClientRect();
        let differ = 0, info = 0, infoDiffer = 0;
        for (let y = 0; y < o.height; y++) for (let x = 0; x < o.width; x++) {
          const k = 4 * (y * o.width + x);
          const d = Math.abs(a[k] - b[k]) + Math.abs(a[k + 1] - b[k + 1]) + Math.abs(a[k + 2] - b[k + 2]);
          const inInfo = x + v.left >= r.left + 2 && x + v.left < r.right - 2 && y + v.top >= r.top + 2 && y + v.top < r.bottom - 2;
          if (d > 6) differ++;
          if (inInfo) { info++; if (d > 6) infoDiffer++; }
        }
        return { differ, total: o.width * o.height, info, infoDiffer };
      })()`);
    const bare = await p.ev<any>("window.__involve.image(1, false)");
    expect([bare.width, bare.height]).toEqual([view.w, view.h]);
    const c1 = await cmp(bare.png, false);
    console.log(`without panels: ${c1.differ} of ${c1.total} pixels differ from the canvas`);
    expect(c1.differ).toBe(0);
    // with the panels: the card over the view is in the picture
    const withPanels = await p.ev<any>("window.__involve.image(1, true)");
    const c2 = await cmp(withPanels.png, true);
    console.log(`with panels: ${c2.infoDiffer} of the card's ${c2.info} pixels differ from the canvas, ${c2.differ - c2.infoDiffer} elsewhere`);
    expect(c2.info).toBeGreaterThan(1000);
    expect(c2.infoDiffer / c2.info, "the card drawn in").toBeGreaterThan(0.5);
    fs.writeFileSync(path.join(SHOTS, "picture_with_panels.png"), Buffer.from(withPanels.png.split(",")[1], "base64"));
    // and drawn as the page draws it: the picture against the page's own
    // screenshot of the view's box, in each piece over the view (the card,
    // the plot strip, the triad, the events' line): most of a piece's
    // pixels within 24 levels (the composition's fonts and edges round
    // differently from the browser's; M.3's verifier measured 86 % of the
    // card, 98 % of the plot, 95 % of the triad in both themes)
    const vbox = await p.ev<{ x: number; y: number; width: number; height: number }>("document.getElementById('view').getBoundingClientRect().toJSON()");
    const shot = (await p.page.screenshot({ clip: vbox })).toString("base64");
    const pieces = await p.ev<Record<string, { n: number; close: number }>>(`(async () => {
      const load = async (u) => { const i = new Image(); i.src = u; await i.decode(); const c = document.createElement("canvas"); c.width = i.width; c.height = i.height; const g = c.getContext("2d"); g.drawImage(i, 0, 0); return { w: i.width, h: i.height, d: g.getImageData(0, 0, i.width, i.height).data }; };
      const A = await load(${JSON.stringify(withPanels.png)}), B = await load("data:image/png;base64,${shot}");
      const v = document.getElementById("view").getBoundingClientRect();
      const res = {};
      for (const id of ["info", "plot", "triad", "eventLine"]) {
        const e = document.getElementById(id);
        if (!e || e.hidden) continue;
        const r = e.getBoundingClientRect();
        if (r.width < 4 || r.height < 4) continue;
        let n = 0, close = 0;
        for (let y = Math.max(0, Math.floor(r.top - v.top)); y < Math.min(A.h, B.h, Math.ceil(r.bottom - v.top)); y++)
          for (let x = Math.max(0, Math.floor(r.left - v.left)); x < Math.min(A.w, B.w, Math.ceil(r.right - v.left)); x++) {
            const o = 4 * (y * A.w + x), q = 4 * (y * B.w + x);
            const d = Math.abs(A.d[o] - B.d[q]) + Math.abs(A.d[o + 1] - B.d[q + 1]) + Math.abs(A.d[o + 2] - B.d[q + 2]);
            n++; if (d <= 24) close++;
          }
        res[id] = { n, close };
      }
      return res;
    })()`);
    expect(Object.keys(pieces), "the card and the triad are over the view").toEqual(expect.arrayContaining(["info", "triad"]));
    for (const [id, c] of Object.entries(pieces)) {
      console.log(`with panels: ${id}: ${c.close} of ${c.n} pixels within 24 levels of the page's own`);
      expect(c.n).toBeGreaterThan(100);
      expect(c.close / c.n, `${id} drawn as the page draws it`).toBeGreaterThan(0.75);
    }
    // twice the size: its header, and the body drawn where the view draws it
    await p.page.selectOption("#imageScale", "2");
    const two = await saved(p, "#saveImage");
    expect(two.name).toBe("counterweight_frame100_2x.png");
    expect(two.bytes.readUInt32BE(16)).toBe(2 * view.w);
    expect(two.bytes.readUInt32BE(20)).toBe(2 * view.h);
    const big = await p.ev<any>("window.__involve.image(2, false)");
    const at = await p.ev<{ match: number; tried: number }>(`(async () => {
      const i = new Image(); i.src = ${JSON.stringify(big.png)}; await i.decode();
      const o = document.createElement("canvas"); o.width = i.width; o.height = i.height;
      const g = o.getContext("2d"); g.drawImage(i, 0, 0);
      const a = g.getImageData(0, 0, o.width, o.height).data;
      const c = document.querySelector("#view canvas");
      const q = document.createElement("canvas"); q.width = c.width; q.height = c.height;
      const h = q.getContext("2d"); h.drawImage(c, 0, 0);
      const b = h.getImageData(0, 0, q.width, q.height).data;
      // every 16th pixel of the view, against the mean of its 2 x 2 in the picture
      let match = 0, tried = 0;
      for (let y = 8; y < q.height - 8; y += 16) for (let x = 8; x < q.width - 8; x += 16) {
        const k = 4 * (y * q.width + x);
        let d = 0;
        for (let ch = 0; ch < 3; ch++) {
          let s = 0;
          for (const [dx, dy] of [[0, 0], [1, 0], [0, 1], [1, 1]]) s += a[4 * ((2 * y + dy) * o.width + 2 * x + dx) + ch];
          d += Math.abs(s / 4 - b[k + ch]);
        }
        tried++;
        if (d < 40) match++;
      }
      return { match, tried };
    })()`);
    console.log(`2x: ${at.match} of ${at.tried} sampled pixels match the view's`);
    expect(at.match / at.tried).toBeGreaterThan(0.97);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("table out: the CSV read back equals the run's files to their precision, its header in the settings' units", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(CW);
    const n = s.frames;
    const { traj, tendon } = files(CW);
    const t = traj.num("t");
    await p.page.selectOption("#plotQuantity", "tension:0");
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    await p.page.selectOption("#tableWhat", "plot");
    const plot = await saved(p, "#saveTable");
    const rows = parseCsv(plot.bytes.toString("utf8"));
    expect(plot.name).toMatch(/^counterweight_.*_tension\.csv$/);
    const cable = traj.meta().cables[0].name;
    // the run is over a second, so its times are in s
    expect(rows[0]).toEqual(["t (s)", "frame", `${cable}: tension, the largest along it (N)`]);
    expect(rows.length).toBe(n + 1);
    const T = tensions(traj, 0);
    for (let f = 0; f < n; f++) {
      const r = rows[f + 1]!;
      expect(Number(r[1])).toBe(f);
      expect(Number(r[0]), `t f${f}`).toBe(t[f]);
      // the float32 tension, every digit of it
      expect(Number(r[2]), `tension f${f}`).toBe(T[f]);
    }
    // every body's read-out: each slide's travel to the frames' bound, each
    // stop's force tendon.npz's number for number
    await p.page.selectOption("#tableWhat", "readout");
    const ro = await saved(p, "#saveTable");
    expect(ro.name).toBe("counterweight_readout.csv");
    const rr = parseCsv(ro.bytes.toString("utf8"));
    const head = rr[0]!;
    console.log(`read-out table: ${head.join(" | ")}`);
    const infos = await p.ev<any[]>("window.__involve.viewer.bodies.map((b) => b.info)");
    let slides = 0;
    infos.forEach((b, i) => {
      if (b.kind !== "slide") return;
      const k = head.indexOf(`${b.name}: travel (mm)`);
      expect(k, b.name).toBeGreaterThan(1);
      expect(head).toContain(`${b.name}: speed (mm/s)`);
      const tr = travel(traj, i, b.axis);
      for (let f = 0; f < n; f++) expect(Math.abs(Number(rr[f + 1]![k]) - tr.mm[f]!), `${b.name} f${f}`).toBeLessThanOrEqual(tr.tol[f]!);
      slides++;
    });
    expect(slides).toBeGreaterThan(0);
    const stops: string[] = tendon.meta().stops;
    const SF = tendon.num("stop_force");
    stops.forEach((name, j) => {
      const k = head.indexOf(`stop ${name}: force (N)`);
      expect(k, name).toBeGreaterThan(1);
      for (let f = 0; f < n; f++) expect(Number(rr[f + 1]![k]), `${name} f${f}`).toBe(SF[f * stops.length + j]);
    });
    // pounds: the header says so and the numbers are the files' over N per lbf
    await p.ev("window.__involve.setSetting('forceUnit', 'lbf')");
    await p.ev("window.__involve.setSetting('lengthUnit', 'in')");
    const lb = await p.ev<any>("window.__involve.table('readout')");
    const lr = parseCsv(lb.text);
    const k0 = lr[0]!.indexOf(`stop ${stops[0]}: force (lbf)`);
    expect(k0).toBeGreaterThan(1);
    for (let f = 0; f < n; f += 37) expect(Math.abs(Number(lr[f + 1]![k0]) - SF[f * stops.length]! / 4.4482216152605)).toBeLessThanOrEqual(Math.abs(SF[f * stops.length]!) * 1e-15);
    expect(lr[0]!.some((h) => h.endsWith(": travel (in)"))).toBe(true);
    await p.shot("export_table");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("involve export: the binary's CSV read back through parseCsv, each number JavaScript's text for it, its rows the npz's frames", () => {
  const isim = path.join(tmp, "capstan.isim");
  const tendon = new Npz(isim, "tendon.npz");
  const traj = new Npz(isim, "trajectory.npz");
  const t = tendon.num("t");
  // every number cell is the text JavaScript writes for its number, the
  // empty cell (a value not finite) aside
  const asJs = (rows: string[][]): void => {
    for (const row of rows.slice(1))
      for (const cell of row) if (cell !== "") expect(cell).toBe(String(Number(cell)));
  };
  // tendon.npz's tension, every frame and segment
  const csv = path.join(tmp, "tension.csv");
  execFileSync(BINARY, ["export", isim, "--table", "tension", "-o", csv], { stdio: "ignore" });
  const text = fs.readFileSync(csv, "utf8");
  expect(text.endsWith("\r\n")).toBe(true);
  expect(text.replace(/\r\n/g, "").includes("\n")).toBe(false);
  const rows = parseCsv(text);
  const segments: string[] = tendon.meta().segments;
  expect(rows[0]).toEqual(["t (s)", "frame", ...segments]);
  expect(rows.length - 1).toBe(t.length);
  asJs(rows);
  const tension = tendon.num("tension");
  for (let k = 0; k < t.length; k++) {
    expect(Number(rows[k + 1]![0])).toBe(t[k]);
    expect(rows[k + 1]![1]).toBe(String(k));
    segments.forEach((_, j) => expect(Number(rows[k + 1]![2 + j])).toBe(tension[k * segments.length + j]));
  }
  // trajectory.npz's X, two named components in the order asked, frames 3 to 9,
  // to standard output
  const bodies: string[] = traj.meta().bodies;
  const last = bodies.length - 1;
  const cols = [`${bodies[last]}.z`, `${bodies[0]}.x`];
  const out = execFileSync(BINARY, ["export", isim, "--table", "X", "--columns", cols.join(","), "--frames", "3..9", "-o", "-"], { stdio: ["ignore", "pipe", "ignore"] }).toString("utf8");
  const xs = parseCsv(out);
  expect(xs[0]).toEqual(["t (s)", "frame", ...cols]);
  expect(xs.length - 1).toBe(7);
  asJs(xs);
  const X = traj.num("X");
  const nb = bodies.length;
  for (let i = 0; i < 7; i++) {
    const k = 3 + i;
    expect(xs[i + 1]![1]).toBe(String(k));
    expect(Number(xs[i + 1]![0])).toBe(t[k]);
    expect(Number(xs[i + 1]![2])).toBe(X[(k * nb + last) * 3 + 2]);
    expect(Number(xs[i + 1]![3])).toBe(X[k * nb * 3]);
  }
});

test("a twisted segment: its twist and its length plotted, and in the CSV equal to tendon.npz's twist_angle and twist_length", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(TWIST, 51);
    const n = s.frames;
    const { tendon } = files(TWIST);
    const meta = tendon.meta();
    expect(meta.twists, "the run's twisted segments, named by the meta").toEqual(["sleeve:0"]);
    const angle = tendon.num("twist_angle");
    const length = tendon.num("twist_length");
    expect(angle.length).toBe(n);
    const nodes = (await (await fetch(`${server.url}api/nodes?run=${encodeURIComponent(TWIST)}&twists=1`)).json()) as { twists: { cable: string; rest_length: number }[] };
    const cord = nodes.twists[0]!.cable;
    const rest = nodes.twists[0]!.rest_length;
    // the menu offers both, by the cord that carries them
    const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
    expect(opts.find((o) => o.key === "twist_angle:0")?.label).toBe(`plot ${cord}: twist, turns`);
    expect(opts.find((o) => o.key === "twist_length:0")?.label).toBe(`plot ${cord}: twisted length, mm`);
    // plotted: the strip's values the file's, the twist in turns and the
    // length in mm (the settings' default)
    const TAU = 2 * Math.PI;
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.abs(b) * 1e-12;
    await p.page.selectOption("#plotQuantity", "twist_length:0");
    await p.frames();
    let plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key).toBe("twist_length:0");
    for (let f = 0; f < n; f++) expect(near(plot.values[f], length[f]! * 1000), `length f${f}: ${plot.values[f]} against ${length[f]! * 1000}`).toBe(true);
    // its rest length drawn across the strip (plot.ts plotLimits: slack
    // under it, what twist_slack judges), inside the strip's range
    const limits = await p.ev<string[]>("[...document.querySelectorAll('[id^=plotLimitLabel]')].filter((e) => !e.hidden).map((e) => e.textContent)");
    console.log(`twisted length's strip: range ${plot.range.map((v: number) => v.toFixed(3)).join(" to ")} mm, labels ${JSON.stringify(limits)}`);
    expect(limits.some((t) => t.startsWith("rest ") && t.includes("slack under it")), `the rest length's line: ${JSON.stringify(limits)}`).toBe(true);
    expect(plot.range[0]).toBeLessThan(rest * 1000);
    expect(plot.range[1]).toBeGreaterThan(rest * 1000);
    await p.shot("twist-length-plot");
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    await p.page.selectOption("#tableWhat", "plot");
    let t = await saved(p, "#saveTable");
    let rows = parseCsv(t.bytes.toString("utf8"));
    expect(rows[0]).toEqual(["t (s)", "frame", `${cord}: twisted length (mm)`]);
    expect(rows.length).toBe(n + 1);
    for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![2]), length[f]! * 1000), `csv length f${f}`).toBe(true);
    await p.page.selectOption("#plotQuantity", "twist_angle:0");
    await p.frames();
    plot = await p.ev<any>("window.__involve.plot()");
    for (let f = 0; f < n; f++) expect(near(plot.values[f], angle[f]! / TAU), `turns f${f}`).toBe(true);
    t = await saved(p, "#saveTable");
    rows = parseCsv(t.bytes.toString("utf8"));
    expect(rows[0]).toEqual(["t (s)", "frame", `${cord}: twist (turns)`]);
    for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![2]), angle[f]! / TAU), `csv turns f${f}`).toBe(true);
    console.log(`the twist from ${(angle[0]! / TAU).toFixed(4)} to ${(angle[n - 1]! / TAU).toFixed(4)} turns, the length from ${(length[0]! * 1000).toFixed(3)} to ${(length[n - 1]! * 1000).toFixed(3)} mm over ${n} frames; ${t.name}`);
    await p.shot("twist-angle-plot");
    // the cord selected: the read-out table carries its tension, twist and
    // twisted length after the bodies'
    await p.ev("window.__involve.choose('cable', 0)");
    await p.page.selectOption("#tableWhat", "readout");
    const ro = await saved(p, "#saveTable");
    const head = parseCsv(ro.bytes.toString("utf8"))[0]!;
    console.log(`read-out table, the sleeve chosen: ${head.join(" | ")}`);
    expect(head.slice(-3)).toEqual([`${cord}: tension, the largest along it (N)`, `${cord}: twist (turns)`, `${cord}: twisted length (mm)`]);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung K.8 (1.10.0; the owner's ruling (a) on its question 4): a runner's
// place, friction and normal force are plotted per runner and exported,
// equal to tendon.npz's runner_z, runner_friction and runner_normal number
// for number (the place in mm, the forces in N), and the cord's selection
// carries them in the read-out table after its tension and twists.
test("a sleeve's runners: each one's place, friction and normal force plotted, and in the CSV equal to tendon.npz's runner arrays", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(SLEEVE, 200);
    const n = s.frames;
    const { tendon } = files(SLEEVE);
    const names = tendon.meta().runners as string[];
    const R = names.length;
    expect(R, "the bunch's runners, named by the meta").toBeGreaterThan(0);
    const arrays = { runner_z: tendon.num("runner_z"), runner_friction: tendon.num("runner_friction"), runner_normal: tendon.num("runner_normal") };
    expect(arrays.runner_z.length).toBe(n * R);
    const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
    // the last runner of the first cord: its menu words name its cord and node
    const k = names.findIndex((x, i) => names[i + 1]?.split(":")[0] !== x.split(":")[0]);
    const [cord, node] = names[k]!.split(":");
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.abs(b) * 1e-12;
    const words = { runner_z: ["place along its guide", "mm", 1000], runner_friction: ["friction", "N", 1], runner_normal: ["normal force", "N", 1] } as const;
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    for (const [kind, [what, unit, scale]] of Object.entries(words)) {
      const key = `${kind}:${k}`;
      expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${cord}, runner ${node}: ${what}, ${unit}`);
      await p.page.selectOption("#plotQuantity", key);
      await p.frames();
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(key);
      const col = arrays[kind as keyof typeof arrays];
      for (let f = 0; f < n; f++) expect(near(plot.values[f], col[f * R + k]! * scale), `${key} f${f}: ${plot.values[f]} against ${col[f * R + k]! * scale}`).toBe(true);
      // the plotted quantity's table (offered once something is plotted)
      await p.page.selectOption("#tableWhat", "plot");
      const t = await saved(p, "#saveTable");
      const rows = parseCsv(t.bytes.toString("utf8"));
      // (the time's unit is the run's: ms for this half-second run)
      expect(rows[0]!.slice(1)).toEqual(["frame", `${cord}, runner ${node}: ${what} (${unit})`]);
      expect(rows.length).toBe(n + 1);
      for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![2]), col[f * R + k]! * scale), `csv ${key} f${f}`).toBe(true);
      console.log(`${key}: ${(col[k]! * scale).toPrecision(6)} to ${(col[(n - 1) * R + k]! * scale).toPrecision(6)} ${unit} over ${n} frames; ${t.name}`);
      await p.shot(`runner-${kind}-plot`);
    }
    // the cord selected: the read-out table carries its runners' after its
    // tension and its twisted segments'
    await p.ev("window.__involve.choose('cable', 0)");
    await p.page.selectOption("#tableWhat", "readout");
    const ro = await saved(p, "#saveTable");
    const head = parseCsv(ro.bytes.toString("utf8"))[0]!;
    console.log(`read-out table, the rough sleeve chosen: ${head.join(" | ")}`);
    const own = names.filter((x) => x.startsWith(`${cord}:`)).map((x) => x.split(":")[1]);
    expect(head.slice(-3 * own.length)).toEqual(own.flatMap((nd) => [`${cord}, runner ${nd}: place along its guide (mm)`, `${cord}, runner ${nd}: friction (N)`, `${cord}, runner ${nd}: normal force (N)`]));
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the item-4 faults: the clock, the words, the points drawn, the faults run's row, the ruler's label", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(CW, 7);
    // the clock: no trailing zeros in its times
    const clock = await p.ev<string>("document.getElementById('clock').textContent");
    console.log(`clock: ${JSON.stringify(clock)}`);
    const m = /^t = (\S+) (s|ms) \/ (\S+) (s|ms)[\u2007\u2008]* /.exec(clock);
    expect(m, clock).not.toBeNull();
    for (const x of [m![1]!, m![3]!]) expect(x, clock).not.toMatch(/\.\d*0$|\.$/);
    // the legend: its title on one line, its scale from 0 to the peak
    await showView(p.page, "controls");
    const legend = await p.ev<any>("(() => { const t = document.querySelector('#legend .title'); const lh = parseFloat(getComputedStyle(t).lineHeight) || 18; return { title: t.textContent, lines: Math.round(t.getBoundingClientRect().height / lh), ticks: [...document.querySelectorAll('#legend .ticks span')].map((s) => s.textContent) }; })()");
    expect(legend.title).toBe("Cable tension");
    expect(legend.lines).toBe(1);
    expect(legend.ticks[0]).toBe("0 N");
    expect(legend.ticks[legend.ticks.length - 1]).toMatch(/^peak /);
    // the info card: the points the cords are drawn through
    const counts = await p.ev<any>("({ line: [...document.querySelectorAll('#infoText .count')].map((e) => e.textContent).join(' | '), drawn: window.__involve.viewer.pointsDrawn, ropes: window.__involve.ropes().reduce((a, r) => a + (r ? r.points.length / 3 : 0), 0) })");
    expect(counts.drawn).toBe(counts.ropes);
    expect(counts.line).toContain(`${counts.drawn} points drawn`);
    // the tooltip's words over a cord. Rung L.1: the point hovered is the
    // middle of the span from the cable's point 0 to its point 1, where the
    // cord is seen. 1.7.1 hovered point 1 itself, where the span enters the
    // head pulley's groove behind its flange (the cord 109.85 deep, radius
    // 0.156, the Frame's pulley surface at 108.93); 1.7.1's pick gave the
    // cord there through the flange, L.1's gives the Frame that is seen
    // (ruling 2), so the test now asks the pick that its point is the cord's.
    const a0 = await p.ev<{ x: number; y: number }>("window.__involve.cablePoint(0, 0)");
    const a1 = await p.ev<{ x: number; y: number }>("window.__involve.cablePoint(0, 1)");
    const pt = { x: (a0.x + a1.x) / 2, y: (a0.y + a1.y) / 2 };
    const seen = await p.ev<any>(`window.__involve.pickAt(${pt.x}, ${pt.y})`);
    console.log(`item-4 faults: the span's middle at (${pt.x.toFixed(1)}, ${pt.y.toFixed(1)}): ${JSON.stringify(seen)}`);
    expect(seen.cable, "the span's middle is the cord's under L.1's pick").toBe(0);
    await p.page.mouse.move(pt.x, pt.y);
    await p.page.waitForTimeout(200);
    const tip = await p.ev<any>("window.__involve.tooltip()");
    expect(tip.hidden, "a tooltip over the cord's point").toBe(false);
    expect(tip.text).toContain("the largest along this cable now:");
    expect(tip.text).not.toContain("this cable's most now");
    // the ruler's label kept in the view: a distance to a point taken to
    // the view's right edge
    await p.page.mouse.move(2, 2);
    await p.page.click("#rulerDistance");
    for (const k of [0, 1]) {
      const c = await p.ev<{ x: number; y: number }>(`window.__involve.cablePoint(0, ${k})`);
      await p.ev(`window.__involve.rulerClick(${c.x}, ${c.y})`);
    }
    const hud = await p.ev<any>("document.getElementById('hud').getBoundingClientRect().toJSON()");
    for (let i = 0; i < 60; i++) {
      const last = await p.ev<number[]>("window.__involve.ruler().world.at(-1)");
      const c = await p.ev<{ x: number }>(`window.__involve.toClient(${last.join(",")})`);
      if (c.x > hud.right - 12) break;
      await p.ev("window.__involve.viewer.moveCamera({ kind: 'pan', right: -0.03, up: 0 })");
      await p.frames();
    }
    await p.page.waitForTimeout(200);
    const label = await p.ev<any>("(() => { const l = document.getElementById('rulerLabel'); return l.hidden ? null : l.getBoundingClientRect().toJSON(); })()");
    expect(label).not.toBeNull();
    expect(label.left).toBeGreaterThanOrEqual(hud.left - 0.5);
    expect(label.right).toBeLessThanOrEqual(hud.right + 0.5);
    expect(label.bottom).toBeLessThanOrEqual(hud.bottom + 0.5);
    await p.shot("ruler_label_at_edge");
    // the faults run's route_through_body row: its first line whole, its
    // short values on one line before the long one
    await p.page.click("#rulerDistance");
    await p.open(FAULTS);
    await showView(p.page, "controls");
    for (const size of ["100", "130"]) {
      await p.ev(`window.__involve.setSetting('textSize', '${size}')`);
      await p.frames();
      const row = await p.ev<any>(`(() => {
        const r = [...document.querySelectorAll('#eventList .event-item')].find((e) => e.textContent.includes('route_through_body'));
        const vals = [...r.querySelectorAll('.event-value')].map((v) => ({ text: v.textContent, top: Math.round(v.getClientRects()[0].top) }));
        const kind = [...r.childNodes].find((n) => n.nodeType === 3 && n.textContent.includes('route_through_body'));
        const range = document.createRange(); range.selectNodeContents(kind);
        const rr = range.getBoundingClientRect(); const box = r.getBoundingClientRect();
        return { vals, kindRight: rr.right, boxRight: box.right, cut: r.scrollWidth > r.clientWidth + 1 };
      })()`);
      expect(row.cut, `${size}%: the row's first line cut`).toBe(false);
      expect(row.kindRight, `${size}%: the kind inside the row`).toBeLessThanOrEqual(row.boxRight);
      expect(row.vals.map((v: any) => v.text)).toEqual(["segment 0", "clearance 0.250 mm", "depth over 4 cord radii (deep inside the part)"]);
      expect(row.vals[0].top, `${size}%: "segment 0" not alone on its line`).toBe(row.vals[1].top);
      await p.shot(`faults_row_${size}`);
    }
    await p.ev("window.__involve.setSetting('textSize', '100')");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the plot's limit label off a trace that spikes through it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(FAULTS);
    const opts = await p.ev<string[]>("[...document.querySelectorAll('#plotQuantity option')].map((o) => o.value).filter((v) => v.startsWith('tension:'))");
    let seen = 0;
    for (const q of opts) {
      await p.page.selectOption("#plotQuantity", q);
      await p.frames();
      const l = await p.ev<any>("(() => { const e = document.getElementById('plotLimitLabel'); return e.hidden ? null : { crossings: Number(e.dataset.crossings), cls: e.className, box: e.getBoundingClientRect().toJSON() }; })()");
      if (!l) continue;
      seen++;
      // the label's box against the drawn trace: no segment through it
      const hits = await p.ev<number>(`(() => {
        const path = document.getElementById('plotLine');
        const svg = document.getElementById('plotSvg');
        const m = svg.getScreenCTM();
        const b = ${JSON.stringify(l.box)};
        const d = path.getAttribute('d').match(/[ML][^ML]+/g) || [];
        const pts = d.map((s) => { const [x, y] = s.slice(1).trim().split(' ').map(Number); const p = new DOMPoint(x, y).matrixTransform(m); return { pen: s[0], x: p.x, y: p.y }; });
        let n = 0;
        for (let i = 1; i < pts.length; i++) {
          if (pts[i].pen === 'M') continue;
          const a = pts[i - 1], c = pts[i];
          if (Math.max(a.x, c.x) < b.left || Math.min(a.x, c.x) > b.right) continue;
          if (Math.max(a.y, c.y) < b.top || Math.min(a.y, c.y) > b.bottom) continue;
          n++;
        }
        return n;
      })()`);
      console.log(`${q}: limit label ${l.cls || "right above"}, ${l.crossings} crossings by the model, ${hits} on screen`);
      expect(hits, `${q}: the trace through the limit's label`).toBe(l.crossings);
      expect(l.crossings).toBe(0);
      await p.shot(`limit_label_${q.replace(":", "")}`);
    }
    expect(seen, "a cord with a limit in the faults run").toBeGreaterThan(0);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the capstan's coils: the pointer reads the coil in front, and says so", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(CAPSTAN, 25);
    // the cords drawn wider (the View's cable width), so a coil is pixels
    // across and a pointer can be well inside the front one
    await p.ev("window.__involve.viewer.setThickness(6)");
    await p.frames();
    const ropes = await p.ev<any[]>("window.__involve.ropes()");
    // the midpoints of the wound coils, on screen
    let found: any = null;
    for (let j = 0; j < ropes.length && !found; j++) {
      const r = ropes[j];
      if (!r) continue;
      for (let s = 0; s < r.kind.length && !found; s++) {
        const a = r.points.slice(3 * s, 3 * s + 3);
        const b = r.points.slice(3 * s + 3, 3 * s + 6);
        const c = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(a[0] + b[0]) / 2}, ${(a[1] + b[1]) / 2}, ${(a[2] + b[2]) / 2})`);
        const h = await p.ev<any>(`window.__involve.hover(${c.x}, ${c.y})`);
        // well inside the front coil as drawn (a pixel more either way is on it still)
        if (h && h.under > 1 && h.offPx + 1.5 <= h.radiusPx) found = { ...h, x: c.x, y: c.y };
      }
    }
    expect(found, "a place where coils lie over each other").not.toBeNull();
    console.log(`coils: ${found.under} under the pointer at (${found.x.toFixed(0)}, ${found.y.toFixed(0)}), the one at depth ${found.depth.toFixed(5)} read`);
    // a pixel either way, still on the front coil: the same coil is read
    // (it jumped between the coils, the nearest centre line winning)
    const near = [];
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const h = await p.ev<any>(`window.__involve.hover(${found.x + dx}, ${found.y + dy})`);
      // the next segment of the same coil, or the coil itself: as near the
      // eye as the one found, within the cord's own width (a coil behind
      // is a post's width further)
      console.log(`  (${dx}, ${dy}): segment ${h?.segment} of ${h?.under}, depth ${h?.depth.toFixed(5)}, radius ${h?.radius.toFixed(5)}`);
      near.push(!!h && h.cable === found.cable && Math.abs(h.depth - found.depth) <= 2 * found.radius);
    }
    expect(near.every((x) => x)).toBe(true);
    await p.page.mouse.move(found.x, found.y);
    await p.page.waitForTimeout(200);
    const tip = await p.ev<any>("window.__involve.tooltip()");
    expect(tip.text).toContain(`the front one of ${found.under} under the pointer`);
    await p.shot("capstan_coils");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a page the server does not have: a page saying so, with the way back; the API's answer as before", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const r = await p.page.goto(`${server.url}nosuchpage`);
    expect(r!.status()).toBe(404);
    expect(r!.headers()["content-type"]).toBe("text/html; charset=utf-8");
    expect(await p.page.textContent("h1")).toBe("Nothing here");
    expect(await p.page.textContent("code")).toBe("/nosuchpage");
    await p.shot("not_found");
    await p.page.click("#home");
    await p.page.waitForFunction("!!window.__involve && Array.isArray(window.__involve.tree().rows)", undefined, { timeout: 30_000 });
    expect(new URL(p.page.url()).pathname).toBe("/");
    const api = await p.page.request.get(`${server.url}api/nosuch`);
    expect(api.status()).toBe(404);
    expect(await api.json()).toEqual({ detail: "Not Found" });
    expect(p.errors.filter((e) => !e.includes("404"))).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the tree: an example's run, packed scene and unpacked scene are one item with its parts", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(CW);
    await showView(p.page, "files");
    await p.page.waitForFunction("window.__involve.layout().panels.files && window.__involve.tree().rows.length > 0");
    const rows = async (): Promise<any[]> => (await p.ev<any>("window.__involve.tree()")).rows;
    // a row's key holds NULs (tree.ts rootKey): found by its dataset, not a selector
    const clickRow = async (key: string, part = ""): Promise<void> => {
      const h = await p.page.evaluateHandle(({ key, part }) => {
        const r = [...document.querySelectorAll<HTMLElement>(".tree-row")].find((e) => e.dataset.key === key);
        return part && r ? r.querySelector(part) : r;
      }, { key, part });
      const el = h.asElement();
      expect(el, key).not.toBeNull();
      await el!.click();
    };
    // the example's folder opened (a plain folder opens on its name)
    const ex = (await rows()).find((r) => r.label === "example");
    expect(ex, JSON.stringify(await rows())).toBeTruthy();
    if (!ex.open) await clickRow(ex.key);
    await p.page.waitForFunction("window.__involve.tree().rows.some((r) => r.label === 'relay')", undefined, { timeout: 10_000 });
    let all = await rows();
    // one item for the example: the run (its frames beside it), a folder
    // of its parts; no row of its own for the .isim
    const relay = all.filter((r) => r.mark === "isim" && r.key.includes("/example/"));
    expect(relay.length, JSON.stringify(all)).toBe(1);
    expect(relay[0].label).toBe("relay");
    expect(relay[0].folder).toBe(true);
    expect(relay[0].meta).toMatch(/frames/);
    // its parts shown on its chevron: the packed scene and the unpacked one
    await clickRow(relay[0].key, ".tree-chev");
    await p.page.waitForFunction("window.__involve.tree().rows.some((r) => r.mark === 'iscene')");
    all = await rows();
    const at = all.findIndex((r) => r.key === relay[0].key);
    const parts = all.slice(at + 1).filter((r) => r.depth === relay[0].depth + 1).map((r) => `${r.label} [${r.mark}]`);
    console.log(`tree: ${all.map((r) => `${"  ".repeat(r.depth - 1)}${r.label}${r.mark ? ` [${r.mark}]` : ""}`).join(" / ")}`);
    expect(parts).toEqual(["relay [iscene]", "scene [scene]"]);
    await p.shot("tree_grouped");
    // a click on its name opens the run
    await clickRow(relay[0].key, ".tree-name");
    await p.page.waitForFunction("(() => { const s = window.__involve.state(); return s.run && s.frames > 0; })()", undefined, { timeout: 60_000 });
    expect((await p.ev<any>("window.__involve.state()")).run).toBe(relay[0].id);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});


test("a run of one frame: Loop and Pin disabled, the words singular", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const listed: any = await (await fetch(server.url + "api/runs")).json();
    const ids: string[] = (listed.runs ?? listed).map((r: any) => r.id);
    const one = ids.find((id) => /\/one\/run\//.test(id));
    expect(one, ids.join(", ")).toBeTruthy();
    const s = await p.open(one!);
    expect(s.frames, "one frame").toBe(1);
    expect(await p.page.locator("#loop").isDisabled(), "Loop disabled").toBe(true);
    expect(await p.page.locator("#pin").isDisabled(), "Pin disabled").toBe(true);
    expect(await p.page.locator("#play").isDisabled(), "Play still a button").toBe(false);
    // the Export note: "1 row"
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    await p.page.waitForFunction("!document.getElementById('exportBox').hidden");
    expect(await p.page.locator("#tableNote").textContent()).toMatch(/^1 row, /);
    // the tree's line beside it: "1 frame"
    await showView(p.page, "files");
    await p.page.waitForFunction("window.__involve.layout().panels.files && window.__involve.tree().rows.length > 0");
    const rows: any[] = (await p.ev<any>("window.__involve.tree()")).rows;
    const folder = rows.find((r) => r.label === "one");
    expect(folder, JSON.stringify(rows)).toBeTruthy();
    const texts: string[] = await p.ev("[...document.querySelectorAll('.tree-row')].map((e) => e.textContent)");
    const line = texts.find((t) => /1 frame,/.test(t));
    console.log(`one frame: the tree's line ${JSON.stringify(line)}`);
    expect(line, texts.join(" | ")).toBeTruthy();
    expect(texts.some((t) => /(^|\D)1 frames/.test(t)), "no '1 frames'").toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});


// Rung U.7 (1.12.0): a coupling's force or torque, its d and its loss are
// plotted per coupling and exported, equal to tendon.npz's coupling_force,
// coupling_d and coupling_loss number for number (a torque in N m and an
// angle in deg on a hinge body_b, a force in N and a length in mm on a
// slide, the loss in J), and the coupling's selection carries its three in
// the read-out table.  On the ladder's hoist: a spur pair and a rack.
test("a coupling's force or torque, d and loss plotted, and in the CSV equal to tendon.npz's coupling arrays", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(HOIST, 20);
    const n = s.frames;
    const { tendon } = files(HOIST);
    const names = tendon.meta().couplings as string[];
    const scene = JSON.parse(fs.readFileSync(HOIST_SCENE, "utf8"));
    expect(names).toEqual(scene.tendons.couplings.map((c: { name: string }) => c.name));
    const C = names.length;
    const arrays = { coupling_force: tendon.num("coupling_force"), coupling_d: tendon.num("coupling_d"), coupling_loss: tendon.num("coupling_loss") };
    expect(arrays.coupling_force.length).toBe(n * C);
    const slide = (k: number): boolean => scene.bodies.find((b: { name: string }) => b.name === scene.tendons.couplings[k].body_b).kind === "slide";
    const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    for (let k = 0; k < C; k++) {
      const lin = slide(k);
      const words: Record<keyof typeof arrays, [string, string, number]> = {
        coupling_force: [lin ? "coupling force" : "coupling torque", lin ? "N" : "N m", 1],
        coupling_d: ["coupling d", lin ? "mm" : "deg", lin ? 1000 : 180 / Math.PI],
        coupling_loss: ["coupling loss", "J", 1],
      };
      for (const [kind, [what, unit, scale]] of Object.entries(words)) {
        const key = `${kind}:${k}`;
        expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${names[k]}: ${what}, ${unit}`);
        await p.page.selectOption("#plotQuantity", key);
        await p.frames();
        const plot = await p.ev<any>("window.__involve.plot()");
        expect(plot.key).toBe(key);
        const col = arrays[kind as keyof typeof arrays];
        for (let f = 0; f < n; f++) expect(near(plot.values[f], col[f * C + k]! * scale), `${key} f${f}: ${plot.values[f]} against ${col[f * C + k]! * scale}`).toBe(true);
        await p.page.selectOption("#tableWhat", "plot");
        const t = await saved(p, "#saveTable");
        const rows = parseCsv(t.bytes.toString("utf8"));
        expect(rows[0]!.slice(1)).toEqual(["frame", `${names[k]}: ${what} (${unit})`]);
        expect(rows.length).toBe(n + 1);
        for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![2]), col[f * C + k]! * scale), `csv ${key} f${f}: ${rows[f + 1]![2]} against ${col[f * C + k]! * scale}`).toBe(true);
        console.log(`${key}: ${(col[k]! * scale).toPrecision(6)} to ${(col[(n - 1) * C + k]! * scale).toPrecision(6)} ${unit} over ${n} frames; ${t.name}`);
        await p.shot(`coupling-${kind}-${k}-plot`);
      }
    }
    // the coupling selected: the read-out table carries its three
    await p.ev("window.__involve.choose('coupling', 1)");
    await p.page.selectOption("#tableWhat", "readout");
    const ro = await saved(p, "#saveTable");
    const head = parseCsv(ro.bytes.toString("utf8"))[0]!;
    console.log(`read-out table, ${names[1]} chosen: ${head.join(" | ")}`);
    expect(head.slice(-3)).toEqual([`${names[1]}: coupling ${slide(1) ? "force (N)" : "torque (N m)"}`, `${names[1]}: coupling d (${slide(1) ? "mm" : "deg"})`, `${names[1]}: coupling loss (J)`]);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung W.7 (1.13.0): a pin's reaction along each of its two normals and a
// slot's along its one are plotted and exported, equal to tendon.npz's
// pin_reaction and slot_reaction number for number (the float64 the file
// holds, in N), and the pin's selection carries its components in the
// read-out table.  On the ladder's four-bar and the slotted crank.
test("a pin's and a slot's reaction plotted, and in the CSV equal to tendon.npz's pin_reaction and slot_reaction", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
    for (const [run, array, cols] of [
      [FOURBAR, "pin_reaction", 2],
      [SLOT, "slot_reaction", 1],
    ] as const) {
      const s = await p.open(run, 20);
      const n = s.frames;
      const { tendon } = files(run);
      const meta = tendon.meta() as { pins?: { name: string; normals: number[][] }[]; slots?: { name: string; normals: number[][] }[] };
      const entry = (array === "pin_reaction" ? meta.pins : meta.slots)![0]!;
      const col = tendon.num(array);
      expect(col.length).toBe(n * cols);
      const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
      await showView(p.page, "controls");
      // the export's controls open (a reload of the page keeps them as left)
      if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
      for (let c = 0; c < cols; c++) {
        const key = array === "pin_reaction" ? `pin_reaction:0:${c}` : "slot_reaction:0";
        const along = array === "pin_reaction" ? `pin reaction along (${entry.normals[c]!.map((v) => Number(v.toFixed(3)) + 0).join(" ")})` : "slot reaction along its normal";
        expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${entry.name}: ${along}, N`);
        await p.page.selectOption("#plotQuantity", key);
        await p.frames();
        const plot = await p.ev<any>("window.__involve.plot()");
        expect(plot.key).toBe(key);
        for (let f = 0; f < n; f++) expect(near(plot.values[f], col[f * cols + c]!), `${key} f${f}: ${plot.values[f]} against ${col[f * cols + c]}`).toBe(true);
        await p.page.selectOption("#tableWhat", "plot");
        const t = await saved(p, "#saveTable");
        const rows = parseCsv(t.bytes.toString("utf8"));
        expect(rows[0]!.slice(1)).toEqual(["frame", `${entry.name}: ${along} (N)`]);
        expect(rows.length).toBe(n + 1);
        for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![2]), col[f * cols + c]!), `csv ${key} f${f}: ${rows[f + 1]![2]} against ${col[f * cols + c]}`).toBe(true);
        console.log(`${key}: ${col[c]!.toPrecision(6)} to ${col[(n - 1) * cols + c]!.toPrecision(6)} N over ${n} frames, ${n} values number for number; ${t.name}`);
        await p.shot(`${array}-${c}-plot`);
      }
      // the pin selected: the read-out table carries its components
      await p.ev("window.__involve.choose('pin', 0)");
      await p.page.selectOption("#tableWhat", "readout");
      const ro = await saved(p, "#saveTable");
      const head = parseCsv(ro.bytes.toString("utf8"))[0]!;
      console.log(`read-out table, ${entry.name} chosen: ${head.join(" | ")}`);
      expect(head.slice(-cols)).toEqual(
        array === "pin_reaction" ? entry.normals.map((nv) => `${entry.name}: pin reaction along (${nv.map((v) => Number(v.toFixed(3)) + 0).join(" ")}) (N)`) : [`${entry.name}: slot reaction along its normal (N)`],
      );
      await p.ev("window.__involve.choose(null)");
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung X.7 (1.14.0): a screw's turn and friction torque and a joint
// spring's moment and its joint's coordinate are plotted and exported,
// equal to tendon.npz's screw_turn, screw_torque, joint_spring_moment and
// joint_spring_q number for number (the float64 the file holds, in the
// plot's units: the turn in turns, the q in degrees on the lid's hinge),
// the joint spring's selection carrying its two in the read-out table and
// every body's table carrying the screw's.  On the ladder's lead screw and
// torsion lid.
test("a screw's turn and torque and a joint spring's moment and q plotted, and in the CSV equal to tendon.npz's arrays", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
    for (const [run, array, key, label, unit, scale] of [
      [LIFT, "screw_turn", "screw_turn:0", "Nut: screw turn", "turns", 1 / (2 * Math.PI)],
      [LIFT, "screw_torque", "screw_torque:0", "Nut: screw friction torque", "N m", 1],
      [LID, "joint_spring_moment", "joint_spring_moment:0", "torsion: joint spring moment", "N m", 1],
      [LID, "joint_spring_q", "joint_spring_q:0", "torsion: joint spring q", "deg", 180 / Math.PI],
    ] as const) {
      const s = await p.open(run, 20);
      const n = s.frames;
      const col = files(run).tendon.num(array);
      expect(col.length, array).toBe(n);
      const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
      expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${label}, ${unit}`);
      await showView(p.page, "controls");
      if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
      await p.page.selectOption("#plotQuantity", key);
      await p.frames();
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(key);
      const want = (f: number): number => col[f]! * scale;
      for (let f = 0; f < n; f++) expect(near(plot.values[f], want(f)), `${key} f${f}: ${plot.values[f]} against ${want(f)}`).toBe(true);
      await p.page.selectOption("#tableWhat", "plot");
      const t = await saved(p, "#saveTable");
      const rows = parseCsv(t.bytes.toString("utf8"));
      expect(rows[0]!.slice(1)).toEqual(["frame", `${label} (${unit})`]);
      expect(rows.length).toBe(n + 1);
      for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![2]), want(f)), `csv ${key} f${f}: ${rows[f + 1]![2]} against ${want(f)}`).toBe(true);
      console.log(`${key}: ${col[0]!.toPrecision(6)} to ${col[n - 1]!.toPrecision(6)} over ${n} frames, ${n} values number for number; ${t.name}`);
      await p.shot(`${array}-plot`);
      await p.page.selectOption("#plotQuantity", "");
    }
    // the read-out table: every body's, the screw's turn and torque with
    // them; the joint spring's two carried by its selection
    await p.open(LIFT, 20);
    await showView(p.page, "controls");
    if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
    await p.page.selectOption("#tableWhat", "readout");
    const lh = parseCsv((await saved(p, "#saveTable")).bytes.toString("utf8"))[0]!;
    console.log(`read-out table, the lead screw: ${lh.join(" | ")}`);
    expect(lh).toContain("Nut: screw turn (turns)");
    expect(lh).toContain("Nut: screw friction torque (N m)");
    expect(lh).toContain("Nut: travel (mm)");
    await p.open(LID, 20);
    await p.ev("window.__involve.choose('joint_spring', 0)");
    await showView(p.page, "controls");
    if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
    await p.page.selectOption("#tableWhat", "readout");
    const jh = parseCsv((await saved(p, "#saveTable")).bytes.toString("utf8"))[0]!;
    console.log(`read-out table, torsion chosen: ${jh.join(" | ")}`);
    expect(jh.slice(-2)).toEqual(["torsion: joint spring moment (N m)", "torsion: joint spring q (deg)"]);
    await p.ev("window.__involve.choose(null)");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung Y.8 (1.15.0): a contact's normal force, its friction's size and its
// gap are plotted per contact and exported, equal to tendon.npz's
// contact_normal number for number, Math.hypot of contact_friction's three
// world components (plot.ts takes the vector's size: a friction's direction
// turns with the pair, its size is the reading) and contact_gap in the
// settings' length unit (mm by default, the file's m x 1000), all the
// float64 the file holds; the contact's selection carries its three in the
// read-out table as a joint spring's does (export.ts LINE_KINDS), and a
// body's selection does not.  contact_point is not plotted (plotted.ts
// CONTACT_NOT_PLOTTED: a place, not a reading).  On the ladder's latch.
test("a contact's normal force, friction and gap plotted, and in the CSV equal to tendon.npz's contact arrays", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
    const s = await p.open(LATCH, 20);
    const n = s.frames;
    const { tendon } = files(LATCH);
    const names = tendon.meta().contacts as string[];
    const scene = JSON.parse(fs.readFileSync(LATCH_SCENE, "utf8"));
    expect(names, "the run's contacts, named by the meta in the scene's order").toEqual(scene.scenario.contacts.map((c: { name: string }) => c.name));
    const C = names.length;
    const normal = tendon.num("contact_normal");
    const friction = tendon.num("contact_friction");
    const gap = tendon.num("contact_gap");
    expect(normal.length).toBe(n * C);
    expect(friction.length).toBe(n * C * 3);
    expect(gap.length).toBe(n * C);
    // the contact plotted (the first: the latch has one), closed somewhere
    // in the run so its forces are not all zero
    const k = 0;
    const name = names[k]!;
    const want: Record<string, [string, string, (f: number) => number]> = {
      contact_normal: ["contact normal force", "N", (f) => normal[f * C + k]!],
      contact_friction: ["contact friction", "N", (f) => Math.hypot(friction[3 * (f * C + k)]!, friction[3 * (f * C + k) + 1]!, friction[3 * (f * C + k) + 2]!)],
      contact_gap: ["contact gap", "mm", (f) => gap[f * C + k]! * 1000],
    };
    expect(Array.from({ length: n }, (_, f) => want.contact_normal![2](f)).some((v) => v > 0), "the latch closed in its run").toBe(true);
    // and open by more than a tenth of a millimetre by its end, so the gap's
    // unit is read on numbers far from zero
    expect(want.contact_gap![2](n - 1), "the latch released and open by its end").toBeGreaterThan(0.1);
    const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
    expect(opts.some((o) => o.key.startsWith("contact_point")), "contact_point not offered").toBe(false);
    await showView(p.page, "controls");
    if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
    for (const [kind, [what, unit, at]] of Object.entries(want)) {
      const key = `${kind}:${k}`;
      expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${name}: ${what}, ${unit}`);
      await p.page.selectOption("#plotQuantity", key);
      await p.frames();
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(key);
      let worst = 0;
      for (let f = 0; f < n; f++) {
        worst = Math.max(worst, Math.abs(plot.values[f] - at(f)));
        expect(near(plot.values[f], at(f)), `${key} f${f}: ${plot.values[f]} against ${at(f)}`).toBe(true);
      }
      await p.page.selectOption("#tableWhat", "plot");
      const t = await saved(p, "#saveTable");
      const rows = parseCsv(t.bytes.toString("utf8"));
      expect(rows[0]!.slice(1)).toEqual(["frame", `${name}: ${what} (${unit})`]);
      expect(rows.length).toBe(n + 1);
      let worstCsv = 0;
      for (let f = 0; f < n; f++) {
        worstCsv = Math.max(worstCsv, Math.abs(Number(rows[f + 1]![2]) - at(f)));
        expect(near(Number(rows[f + 1]![2]), at(f)), `csv ${key} f${f}: ${rows[f + 1]![2]} against ${at(f)}`).toBe(true);
      }
      const vals = Array.from({ length: n }, (_, f) => at(f));
      console.log(`${key}: ${vals[0]!.toPrecision(6)} to ${vals[n - 1]!.toPrecision(6)} ${unit}, from ${Math.min(...vals).toPrecision(6)} to ${Math.max(...vals).toPrecision(6)}, over ${n} frames; largest difference plotted ${worst}, in the CSV ${worstCsv}; ${t.name}`);
      await p.shot(`${kind}-plot`);
    }
    await p.page.selectOption("#plotQuantity", "");
    // the contact selected: the read-out table carries its three after the
    // bodies'
    const cols = Object.values(want).map(([what, unit]) => `${name}: ${what} (${unit})`);
    await p.ev(`window.__involve.choose('contact', ${k})`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`contact:${k}`);
    await p.page.selectOption("#tableWhat", "readout");
    const ro = await saved(p, "#saveTable");
    const rr = parseCsv(ro.bytes.toString("utf8"));
    const head = rr[0]!;
    console.log(`read-out table, ${name} chosen: ${head.join(" | ")}`);
    expect(head.slice(-3)).toEqual(cols);
    // and its numbers the file's, as the plot's table's
    Object.values(want).forEach(([, , at], c) => {
      const j = head.length - 3 + c;
      for (let f = 0; f < n; f++) expect(near(Number(rr[f + 1]![j]), at(f)), `read-out ${head[j]} f${f}: ${rr[f + 1]![j]} against ${at(f)}`).toBe(true);
    });
    // a body selected instead (the contact's body_a): its table without them
    const bodies = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const a = bodies.indexOf(scene.scenario.contacts[k].body_a);
    expect(a, "the contact's body_a among the view's bodies").toBeGreaterThanOrEqual(0);
    await p.ev(`window.__involve.choose('body', ${a})`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`body:${a}`);
    const bh = parseCsv((await saved(p, "#saveTable")).bytes.toString("utf8"))[0]!;
    console.log(`read-out table, ${bodies[a]} chosen: ${bh.join(" | ")}`);
    for (const c of cols) expect(bh, c).not.toContain(c);
    await p.ev("window.__involve.choose(null)");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung Z.7 (1.16.0): a law's force, gap and friction are plotted per law
// and exported, equal to tendon.npz's law_force number for number (a
// moment on the pawl's hinge, N m: body_b's coordinate), law_gap in the
// settings' angle (deg, the file's rad x 180 / pi) and law_friction (N, the
// force at its point), all the float64 the file holds; the law's selection
// carries its three in the read-out table as a contact's does (export.ts
// LINE_KINDS), and a body's selection does not.  law_reaction, law_opens
// and law_closes are not plotted (plotted.ts LAW_NOT_PLOTTED, each with
// its reason).  On the ladder's ratchet with friction.
test("a law's force, gap and friction plotted, and in the CSV equal to tendon.npz's law arrays", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
    const s = await p.open(PAWL, 20);
    const n = s.frames;
    const { tendon } = files(PAWL);
    const names = tendon.meta().laws as string[];
    const scene = JSON.parse(fs.readFileSync(PAWL_SCENE, "utf8"));
    expect(names, "the run's laws, named by the meta in the scene's order").toEqual(scene.tendons.laws.map((l: { name: string }) => l.name));
    const L = names.length;
    const force = tendon.num("law_force");
    const gap = tendon.num("law_gap");
    const friction = tendon.num("law_friction");
    expect([force.length, gap.length, friction.length]).toEqual([n * L, n * L, n * L]);
    const k = 0;
    const name = names[k]!;
    const want: Record<string, [string, string, (f: number) => number]> = {
      law_force: ["law moment", "N m", (f) => force[f * L + k]!],
      law_gap: ["law gap", "deg", (f) => (gap[f * L + k]! * 180) / Math.PI],
      law_friction: ["law friction", "N", (f) => friction[f * L + k]!],
    };
    // each read on numbers far from zero somewhere in the run: the pawl
    // pressed, lifted off a crest, and dragging with friction
    for (const [kind, [, , at]] of Object.entries(want)) expect(Array.from({ length: n }, (_, f) => Math.abs(at(f))).some((v) => v > 1e-3), `${kind}: not zero throughout`).toBe(true);
    const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
    for (const not of ["law_reaction", "law_opens", "law_closes"]) expect(opts.some((o) => o.key.startsWith(not)), `${not} not offered`).toBe(false);
    await showView(p.page, "controls");
    if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
    for (const [kind, [what, unit, at]] of Object.entries(want)) {
      const key = `${kind}:${k}`;
      expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${name}: ${what}, ${unit}`);
      await p.page.selectOption("#plotQuantity", key);
      await p.frames();
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(key);
      let worst = 0;
      for (let f = 0; f < n; f++) {
        worst = Math.max(worst, Math.abs(plot.values[f] - at(f)));
        expect(near(plot.values[f], at(f)), `${key} f${f}: ${plot.values[f]} against ${at(f)}`).toBe(true);
      }
      await p.page.selectOption("#tableWhat", "plot");
      const t = await saved(p, "#saveTable");
      const rows = parseCsv(t.bytes.toString("utf8"));
      expect(rows[0]!.slice(1)).toEqual(["frame", `${name}: ${what} (${unit})`]);
      expect(rows.length).toBe(n + 1);
      let worstCsv = 0;
      for (let f = 0; f < n; f++) {
        worstCsv = Math.max(worstCsv, Math.abs(Number(rows[f + 1]![2]) - at(f)));
        expect(near(Number(rows[f + 1]![2]), at(f)), `csv ${key} f${f}: ${rows[f + 1]![2]} against ${at(f)}`).toBe(true);
      }
      const vals = Array.from({ length: n }, (_, f) => at(f));
      console.log(`${key}: from ${Math.min(...vals).toPrecision(6)} to ${Math.max(...vals).toPrecision(6)} ${unit} over ${n} frames; largest difference plotted ${worst}, in the CSV ${worstCsv}; ${t.name}`);
      await p.shot(`${kind}-plot`);
    }
    await p.page.selectOption("#plotQuantity", "");
    // the law selected: the read-out table carries its three after the
    // bodies'
    const cols = Object.values(want).map(([what, unit]) => `${name}: ${what} (${unit})`);
    await p.ev(`window.__involve.choose('law', ${k})`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`law:${k}`);
    await p.page.selectOption("#tableWhat", "readout");
    const ro = await saved(p, "#saveTable");
    const rr = parseCsv(ro.bytes.toString("utf8"));
    const head = rr[0]!;
    console.log(`read-out table, ${name} chosen: ${head.join(" | ")}`);
    expect(head.slice(-3)).toEqual(cols);
    Object.values(want).forEach(([, , at], c) => {
      const j = head.length - 3 + c;
      for (let f = 0; f < n; f++) expect(near(Number(rr[f + 1]![j]), at(f)), `read-out ${head[j]} f${f}: ${rr[f + 1]![j]} against ${at(f)}`).toBe(true);
    });
    // a body selected instead (the law's body_b): its table without them
    const bodies = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const b = bodies.indexOf(scene.tendons.laws[k].body_b);
    expect(b, "the law's body_b among the view's bodies").toBeGreaterThanOrEqual(0);
    await p.ev(`window.__involve.choose('body', ${b})`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`body:${b}`);
    const bh = parseCsv((await saved(p, "#saveTable")).bytes.toString("utf8"))[0]!;
    for (const c of cols) expect(bh, c).not.toContain(c);
    await p.ev("window.__involve.choose(null)");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung AD.7 (1.20.0): a force law's force and length are plotted per force
// law and exported, equal to tendon.npz's force_law_force number for number
// (N, a pull positive: the bumper's push negative while closed) and
// force_law_length in the settings' length (mm, the file's m x 1000), the
// float64 the file holds; the force law's selection carries both in the
// read-out table as a spring's does (export.ts LINE_KINDS), and a body's
// selection does not.  On the ladder's bumper.
test("a force law's force and length plotted, and in the CSV equal to tendon.npz's force law arrays", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
    const s = await p.open(BUMPER, 20);
    const n = s.frames;
    const { tendon } = files(BUMPER);
    const meta = tendon.meta().forces as { name: string; kind: string }[];
    const scene = JSON.parse(fs.readFileSync(BUMPER_SCENE, "utf8"));
    expect(meta, "the run's force laws, named by the meta in the scene's order").toEqual(scene.tendons.forces.map((f: { name: string; kind: string }) => ({ name: f.name, kind: f.kind })));
    const F = meta.length;
    const force = tendon.num("force_law_force");
    const length = tendon.num("force_law_length");
    expect([force.length, length.length]).toEqual([n * F, n * F]);
    const k = 0;
    const name = meta[k]!.name;
    const want: Record<string, [string, string, (f: number) => number]> = {
      force_law_force: ["force law force", "N", (f) => force[f * F + k]!],
      force_law_length: ["force law length", "mm", (f) => length[f * F + k]! * 1000],
    };
    // each read on numbers far from zero somewhere in the run: the part
    // dropped onto the pad and resting on it
    for (const [kind, [, , at]] of Object.entries(want)) expect(Array.from({ length: n }, (_, f) => Math.abs(at(f))).some((v) => v > 1e-3), `${kind}: not zero throughout`).toBe(true);
    const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
    await showView(p.page, "controls");
    if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
    for (const [kind, [what, unit, at]] of Object.entries(want)) {
      const key = `${kind}:${k}`;
      expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${name}: ${what}, ${unit}`);
      await p.page.selectOption("#plotQuantity", key);
      await p.frames();
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(key);
      let worst = 0;
      for (let f = 0; f < n; f++) {
        worst = Math.max(worst, Math.abs(plot.values[f] - at(f)));
        expect(near(plot.values[f], at(f)), `${key} f${f}: ${plot.values[f]} against ${at(f)}`).toBe(true);
      }
      await p.page.selectOption("#tableWhat", "plot");
      const t = await saved(p, "#saveTable");
      const rows = parseCsv(t.bytes.toString("utf8"));
      expect(rows[0]!.slice(1)).toEqual(["frame", `${name}: ${what} (${unit})`]);
      expect(rows.length).toBe(n + 1);
      let worstCsv = 0;
      for (let f = 0; f < n; f++) {
        worstCsv = Math.max(worstCsv, Math.abs(Number(rows[f + 1]![2]) - at(f)));
        expect(near(Number(rows[f + 1]![2]), at(f)), `csv ${key} f${f}: ${rows[f + 1]![2]} against ${at(f)}`).toBe(true);
      }
      const vals = Array.from({ length: n }, (_, f) => at(f));
      console.log(`${key}: from ${Math.min(...vals).toPrecision(6)} to ${Math.max(...vals).toPrecision(6)} ${unit} over ${n} frames; largest difference plotted ${worst}, in the CSV ${worstCsv}; ${t.name}`);
      await p.shot(`${kind}-plot`);
    }
    await p.page.selectOption("#plotQuantity", "");
    // the force law selected: the read-out table carries its two after the
    // bodies'
    const cols = Object.values(want).map(([what, unit]) => `${name}: ${what} (${unit})`);
    await p.ev(`window.__involve.choose('force_law', ${k})`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`force_law:${k}`);
    await p.page.selectOption("#tableWhat", "readout");
    const ro = await saved(p, "#saveTable");
    const rr = parseCsv(ro.bytes.toString("utf8"));
    const head = rr[0]!;
    console.log(`read-out table, ${name} chosen: ${head.join(" | ")}`);
    expect(head.slice(-2)).toEqual(cols);
    Object.values(want).forEach(([, , at], c) => {
      const j = head.length - 2 + c;
      for (let f = 0; f < n; f++) expect(near(Number(rr[f + 1]![j]), at(f)), `read-out ${head[j]} f${f}: ${rr[f + 1]![j]} against ${at(f)}`).toBe(true);
    });
    // a body selected instead (the force law's body_a): its table without them
    const bodies = await p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
    const b = bodies.indexOf(scene.tendons.forces[k].body_a);
    expect(b, "the force law's body_a among the view's bodies").toBeGreaterThanOrEqual(0);
    await p.ev(`window.__involve.choose('body', ${b})`);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`body:${b}`);
    const bh = parseCsv((await saved(p, "#saveTable")).bytes.toString("utf8"))[0]!;
    for (const c of cols) expect(bh, c).not.toContain(c);
    await p.ev("window.__involve.choose(null)");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung AA.7 (1.17.0): each body's joint reaction is plotted per body at
// its size and exported, equal to the hypot of tendon.npz's
// reaction_force (N) and reaction_moment (N m) world vectors number for
// number, the float64 the file holds; the read-out table carries every
// body's with the bodies' (export.ts: not a line's, a screw's rule).  The
// body hovered names its joint's reaction at the frame shown (the owner's
// ruling 7 (a)), the words the app's own formatters make of the file's
// numbers, in N and N m with Settings' force in N, and in the automatic
// unit (mN under 1 N) by default.  At 1400 x 900 and at 360 x 740, each
// screenshot in both themes (support.ts shoot).  On the ladder's two-link
// chain.
test("each body's joint reaction plotted at its size, in the CSV equal to tendon.npz's, and named in the body's hover", async ({ browser }) => {
  const scene = JSON.parse(fs.readFileSync(CHAIN_SCENE, "utf8"));
  const { tendon } = files(CHAIN);
  const names = tendon.meta().reactions as string[];
  expect(names, "every body of the scene, in its order").toEqual(scene.bodies.map((b: { name: string }) => b.name));
  const B = names.length;
  const F = tendon.num("reaction_force");
  const M = tendon.num("reaction_moment");
  const n = tendon.num("t").length;
  expect([F.length, M.length]).toEqual([n * B * 3, n * B * 3]);
  const size = (a: ArrayLike<number>, f: number, k: number): number => Math.hypot(a[3 * (f * B + k)]!, a[3 * (f * B + k) + 1]!, a[3 * (f * B + k) + 2]!);
  // Link2's frame 0 the statics at the scene's pose: its weight held at its
  // joint (its cord at its laid length, no pull yet)
  const l2 = names.indexOf("Link2");
  const m2 = scene.bodies[l2].mass as number;
  const g = Math.hypot(...(scene.scenario.gravity as number[]));
  expect(Math.abs(size(F, 0, l2) - m2 * g), `Link2's frame-0 force ${size(F, 0, l2)} against m g ${m2 * g}`).toBeLessThan(m2 * g * 1e-9);
  const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
  const want: [string, string, string, (f: number, k: number) => number][] = [
    ["reaction_force", "joint reaction force's size", "N", (f, k) => size(F, f, k)],
    ["reaction_moment", "joint reaction moment's size", "N m", (f, k) => size(M, f, k)],
  ];
  const FRAME = 20;
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      const s = await p.open(CHAIN, FRAME);
      expect(s.frames).toBe(n);
      const re = await p.ev<{ names: string[] | null; error: string | null; scale: { force: number; moment: number } }>("window.__involve.reactions()");
      expect(re.error).toBeNull();
      expect(re.names).toEqual(names);
      // the body hovered: its marker (no meshes), searched about its centre
      // where no cord is, as colour.spec's body is
      const tipAt = async (x: number, y: number): Promise<string> => {
        await p.page.mouse.move(x, y);
        await p.page.waitForTimeout(150);
        const t = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        return t.hidden ? "" : t.text;
      };
      const hover = async (k: number): Promise<string> => {
        const pos = await p.ev<number[]>(`Array.from(window.__involve.viewer.current.X).slice(${3 * k}, ${3 * k + 3})`);
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${pos.join(",")})`);
        for (let r = 0; r <= 16; r += 2)
          for (let a = 0; a < 8; a++) {
            const text = await tipAt(at.x + r * Math.cos((a * Math.PI) / 4), at.y + r * Math.sin((a * Math.PI) / 4));
            if (text.startsWith(names[k]!)) return text;
          }
        return "";
      };
      // at frame 0 (the statics: each moment about its pivot a real load)
      // and at FRAME (the planar chain's moments across its hinges the
      // solver's residue, read 0)
      for (const at of [0, FRAME])
      for (const [unit, u] of [
        ["auto", STANDARD_UNITS],
        ["N", { ...STANDARD_UNITS, force: "N" as const }],
      ] as const) {
        await p.seek(at);
        await p.ev(`window.__involve.setSetting('forceUnit', '${unit}')`);
        for (const k of [names.indexOf("Link1"), l2]) {
          const text = await hover(k);
          // each size quieted under a millionth of its size in the run (the
          // app's scale, the plot's), as the read-out's residue is
          const sc = (await p.ev<typeof re>("window.__involve.reactions()")).scale;
          expect(sc.force, "the run's force scale").toBeGreaterThan(0);
          const words = `its joint's reaction: force ${fmtForce(quiet(size(F, at, k), sc.force), u)}, moment ${fmtTorque(quiet(size(M, at, k), sc.moment), u)}`;
          console.log(`${w} x ${h}, force ${unit}: ${names[k]} hovered at frame ${at}: ${text} (scale ${sc.force} N, ${sc.moment} N m)`);
          expect(text, `${names[k]}'s hover`).toContain(words);
          if (unit === "N") expect(words).toMatch(/force [0-9.e-]+ N, moment [0-9.e-]+ N m$/);
          if (at === 0) expect(quiet(size(M, at, k), sc.moment), `${names[k]}'s moment at frame 0 a load, not residue`).toBeGreaterThan(0);
          await p.shot(`reaction-hover-${w}-f${at}-${unit}-${names[k]}`);
        }
      }
      await p.ev(`window.__involve.setSetting('forceUnit', 'auto')`);
      await p.page.mouse.move(1, h - 1);
      if (w !== 1400) {
        // at 360 px the plot of Link2's force, looked at
        await showView(p.page, "controls");
        await p.page.selectOption("#plotQuantity", `reaction_force:${l2}`);
        await p.frames();
        await p.shot(`reaction-plot-${w}`);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
        continue;
      }
      const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
      await showView(p.page, "controls");
      if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
      for (let k = 0; k < B; k++) {
        for (const [kind, what, unit, at] of want) {
          const key = `${kind}:${k}`;
          expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${names[k]}: ${what}, ${unit}`);
          await p.page.selectOption("#plotQuantity", key);
          await p.frames();
          const plot = await p.ev<any>("window.__involve.plot()");
          expect(plot.key).toBe(key);
          let worst = 0;
          for (let f = 0; f < n; f++) {
            worst = Math.max(worst, Math.abs(plot.values[f] - at(f, k)));
            expect(near(plot.values[f], at(f, k)), `${key} f${f}: ${plot.values[f]} against ${at(f, k)}`).toBe(true);
          }
          await p.page.selectOption("#tableWhat", "plot");
          const t = await saved(p, "#saveTable");
          const rows = parseCsv(t.bytes.toString("utf8"));
          expect(rows[0]!.slice(1)).toEqual(["frame", `${names[k]}: ${what} (${unit})`]);
          expect(rows.length).toBe(n + 1);
          let worstCsv = 0;
          for (let f = 0; f < n; f++) {
            worstCsv = Math.max(worstCsv, Math.abs(Number(rows[f + 1]![2]) - at(f, k)));
            expect(near(Number(rows[f + 1]![2]), at(f, k)), `csv ${key} f${f}: ${rows[f + 1]![2]} against ${at(f, k)}`).toBe(true);
          }
          const vals = Array.from({ length: n }, (_, f) => at(f, k));
          console.log(`${key} (${names[k]}): from ${Math.min(...vals).toPrecision(6)} to ${Math.max(...vals).toPrecision(6)} ${unit} over ${n} frames; largest difference plotted ${worst}, in the CSV ${worstCsv}; ${t.name}`);
          await p.shot(`${kind}-${names[k]}-plot`);
        }
      }
      await p.page.selectOption("#plotQuantity", "");
      // the read-out table, nothing chosen: every body's reaction with the
      // bodies' quantities, the file's numbers
      await p.page.selectOption("#tableWhat", "readout");
      const rr = parseCsv((await saved(p, "#saveTable")).bytes.toString("utf8"));
      const head = rr[0]!;
      console.log(`read-out table: ${head.join(" | ")}`);
      for (let k = 0; k < B; k++)
        for (const [, what, unit, at] of want) {
          const j = head.indexOf(`${names[k]}: ${what} (${unit})`);
          expect(j, `${names[k]}: ${what} in the read-out table`).toBeGreaterThan(1);
          for (let f = 0; f < n; f++) expect(near(Number(rr[f + 1]![j]), at(f, k)), `read-out ${head[j]} f${f}`).toBe(true);
        }
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

// Rung AB.7 (1.18.0): a belt's tension, its peer the cable's.  On the
// ladder's belt_slip, each belt's tension is offered, plotted and exported
// as a cable's (the largest along it at each frame, the float32 the frames
// carry), equal to trajectory.npz's over its particle range, the closing
// span (node 1 back to node 0) included; its slip over a pulley (the
// `slide` column, AB's ruling 8 (a)) is not offered, as the cable's slide
// is not (plotted.ts NOT_PLOTTED), its route_slip event saying where.  The
// read-out table, the belt chosen, carries its tension as a cable's.
test("a belt's tension plotted, and in the CSV equal to trajectory.npz's, the closing span's included", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(BELT, 400);
    const n = s.frames;
    const { traj, tendon } = files(BELT);
    const t = traj.num("t");
    const meta = traj.meta();
    const scene = JSON.parse(fs.readFileSync(BELT_SCENE, "utf8"));
    expect(meta.cables.map((c: { name: string; closed: boolean }) => [c.name, c.closed])).toEqual(scene.tendons.cables.map((c: { name: string }) => [c.name, true]));
    // the slide column is the file's (the belt's slip), and not offered
    expect(tendon.get("slide").shape[0], "tendon.npz's slide, a row a frame").toBe(n);
    const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
    expect(opts.some((o) => /slide|slip/.test(o.key)), "no slide offered").toBe(false);
    await showView(p.page, "controls");
    if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
    // the closing segment's tension, at each frame, from the file: the
    // last piece of the polyline (point 5 to 6, node 1's out-tangent back
    // to node 0's in-tangent); somewhere the largest along its belt
    const T = traj.num("tension");
    const P = traj.get("tension").shape[1]!;
    let closingLargest = 0;
    for (const [j, c] of meta.cables.entries() as IterableIterator<[number, { name: string; start: number; end: number }]>) {
      const key = `tension:${j}`;
      expect(opts.find((o) => o.key === key)?.label, key).toBe(`plot ${c.name}: tension, the largest along it, N`);
      await p.page.selectOption("#plotQuantity", key);
      await p.frames();
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(key);
      const want = tensions(traj, j);
      for (let f = 0; f < n; f++) expect(plot.values[f], `${key} f${f}`).toBe(want[f]);
      for (let f = 0; f < n; f++) if (Math.fround(T[f * P + c.start + 5]!) === want[f] && want[f]! > Math.fround(T[f * P + c.start + 2]!)) closingLargest++;
      await p.page.selectOption("#tableWhat", "plot");
      const csv = await saved(p, "#saveTable");
      const rows = parseCsv(csv.bytes.toString("utf8"));
      // the run is under a second, so its times are in ms
      expect(rows[0]).toEqual(["t (ms)", "frame", `${c.name}: tension, the largest along it (N)`]);
      expect(rows.length).toBe(n + 1);
      for (let f = 0; f < n; f++) {
        expect(Number(rows[f + 1]![1]), `frame ${f}`).toBe(f);
        expect(Math.abs(Number(rows[f + 1]![0]) - t[f]! * 1000), `t f${f}`).toBeLessThan(1e-9);
        expect(Number(rows[f + 1]![2]), `${c.name} f${f}`).toBe(want[f]);
      }
      console.log(`${c.name}: tension from ${Math.min(...want).toPrecision(6)} to ${Math.max(...want).toPrecision(6)} N over ${n} frames, plotted and in ${csv.name} number for number`);
      await p.shot(`belt-${c.name}-plot`);
    }
    // the closing span carried the largest at some frames: the test reads it
    expect(closingLargest, "frames where the closing span is the largest").toBeGreaterThan(0);
    await p.page.selectOption("#plotQuantity", "");
    // the belt chosen: the read-out table carries its tension, a cable's
    await p.ev("window.__involve.choose('cable', 1)");
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe("cable:1");
    await p.page.selectOption("#tableWhat", "readout");
    const rr = parseCsv((await saved(p, "#saveTable")).bytes.toString("utf8"));
    const k = rr[0]!.indexOf(`${meta.cables[1].name}: tension, the largest along it (N)`);
    expect(k, rr[0]!.join(" | ")).toBeGreaterThan(1);
    const want = tensions(traj, 1);
    for (let f = 0; f < n; f++) expect(Number(rr[f + 1]![k]), `read-out f${f}`).toBe(want[f]);
    await p.ev("window.__involve.choose(null)");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung AC.9 (1.19.0): a body of more than one coordinate's coordinates and
// their rates are plotted and exported (the hinge's peer surfaces), equal
// to tendon.npz's `q` and `v` columns number for number (the float64 the
// file holds, in the plot's units: a turn in degrees, a travel in mm),
// each column found by the file's own meta.coords and meta.dofs, read
// here, not the app's; the read-out table carries every coordinate with
// the bodies' (a body's quantity, not a line's), and each drive on one of
// the gimbal's coordinates is a column of its own, named by it.  On the
// ladder's gimbal and dropped part.
test("each coordinate of a body of several and its rate plotted, and in the CSV equal to tendon.npz's q and v", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= Math.max(Math.abs(b) * 1e-12, 1e-300);
    for (const [run, body] of [
      [GIMBAL, "Platform"],
      [DROPPED, "Part"],
    ] as const) {
      const { tendon } = files(run);
      const meta = tendon.meta();
      const coords = meta.coords as string[];
      const dofs = meta.dofs as string[];
      const q = tendon.get("q");
      const Q = tendon.num("q");
      const V = tendon.num("v");
      const nq = q.shape[1]!;
      const n = q.shape[0]!;
      expect(coords.length, "a column a coordinate").toBe(nq);
      const cols = coords.map((c, k) => ({ c, k })).filter((x) => x.c.startsWith(`${body}:`));
      expect(cols.every((x) => dofs[x.k] === body), "meta.dofs names the body at each of its columns").toBe(true);
      const s = await p.open(run, 20);
      expect(s.frames).toBe(n);
      const j = await p.ev<any>("window.__involve.joints()");
      expect(j.error).toBeNull();
      expect(j.bodies.map((b: { body: string }) => b.body)).toEqual([body]);
      const opts = (await p.ev<any>("window.__involve.plot()")).options as { key: string; label: string }[];
      await showView(p.page, "controls");
      if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
      await p.page.selectOption("#tableWhat", "readout");
      const t = await saved(p, "#saveTable");
      const rows = parseCsv(t.bytes.toString("utf8"));
      const head = rows[0]!;
      expect(rows.length).toBe(n + 1);
      let numbers = 0;
      for (const [c, { c: full, k }] of cols.entries()) {
        const name = full.slice(body.length + 1);
        const linear = ["travel", "x", "y", "z"].includes(name);
        const scale = linear ? 1000 : 180 / Math.PI;
        const unit = linear ? "mm" : "deg";
        for (const [kind, arr, label, u] of [
          ["coord", Q, `${body}: ${name}`, unit],
          ["coord_rate", V, `${body}: ${name} rate`, `${unit}/s`],
        ] as const) {
          const want = (f: number): number => arr[f * nq + k]! * scale;
          const opt = opts.find((o) => o.key.startsWith(`${kind}:`) && o.key.endsWith(`:${c}`) && o.label === `plot ${label}, ${u}`);
          expect(opt, `${label}: offered in ${JSON.stringify(opts.map((o) => o.label))}`).toBeDefined();
          const at = head.indexOf(`${label} (${u})`);
          expect(at, `${label} (${u}) in ${head.join(" | ")}`).toBeGreaterThan(1);
          for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![at]), want(f)), `csv ${label} f${f}: ${rows[f + 1]![at]} against ${want(f)}`).toBe(true);
          numbers += n;
        }
      }
      // one of them plotted: the strip's values the file's
      const first = opts.find((o) => o.key.startsWith("coord:"))!;
      await p.page.selectOption("#plotQuantity", first.key);
      await p.frames();
      const plot = await p.ev<any>("window.__involve.plot()");
      expect(plot.key).toBe(first.key);
      const k0 = cols[0]!.k;
      const lin0 = ["travel", "x", "y", "z"].includes(cols[0]!.c.slice(body.length + 1));
      for (let f = 0; f < n; f++) expect(near(plot.values[f], Q[f * nq + k0]! * (lin0 ? 1000 : 180 / Math.PI)), `plot f${f}`).toBe(true);
      console.log(`${body}: ${cols.length} coordinates and their rates, ${numbers} values of the read-out table number for number against tendon.npz's q and v; ${t.name}; plotted ${first.label}`);
      await p.shot(`coords-plot-${body}`);
      await p.page.selectOption("#plotQuantity", "");
      // the gimbal's two drives each a column of its own, named by its
      // coordinate, equal to tendon.npz's drive columns
      if (run === GIMBAL) {
        const D = tendon.num("drive");
        for (const { c: full, k } of cols) {
          const name = full.slice(body.length + 1);
          const at = head.indexOf(`${body}: drive on ${name} (N m)`);
          expect(at, `${body}: drive on ${name} in ${head.join(" | ")}`).toBeGreaterThan(1);
          for (let f = 0; f < n; f++) expect(near(Number(rows[f + 1]![at]), D[f * nq + k]!), `drive on ${name} f${f}`).toBe(true);
        }
      }
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});
