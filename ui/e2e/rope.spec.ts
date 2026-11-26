// Cords drawn as rope (rung N.3, 1.1.0), held to the files.
//
// The app lays each tendon cord as the solver models it (src/rope.ts): an
// arc round each wrap, the turns wound on each drum, straight spans
// between, from the nodes' geometry (/api/nodes?bends=1), the bodies'
// poses and the run's turns (/api/turns).  Here the drawn line is read
// back from the page (window.__involve.ropesAt, every loaded frame laid as
// it would be drawn) and checked against the run's own files, read here
// (support.ts's Npz), not through the server:
//
// - length: a cord's drawn line, spans, arcs and stored turns together, is
//   the solver's length (tendon.npz `length` summed over the cord's
//   segments, plus its drums' `wound`) within LENGTH_TOLERANCE, every
//   frame of every run below.  Where the line cannot be the model's (a
//   fillet cuts the corner the solver keeps; a wrap come off has a
//   negative arc, longer than the straight line drawn past it) the app
//   states the difference (rope.ts `undrawn`, the hover's words; rung
//   M.4a), and drawn plus stated is held to the solver's instead, on
//   every cord-frame, none passed over;
// - ends: the drawn line ends on the trajectory's end points; where a
//   route starts or ends on a drum the cord's end is the drum's anchor
//   (the turns are drawn) and the trajectory's point there, the take-off,
//   is the vertex where the stored turns meet the free cord;
// - circles: every drawn vertex of a wrap or of a drum's turns lies on its
//   circle (the node's radius from its axis, in its body's frame, the
//   pose from trajectory.npz) within the chord tolerance, and no chord
//   sags inside it by more;
// - the drum turns with its cord: the anchor and the point a turn on keep
//   their place in the drum's frame from frame to frame, and the turns
//   drawn are wound / (2 pi xs), xs the helix's length a radian;
// - no corners: on the fixtures the drawn line turns by at most
//   CORNER_BOUND between consecutive segments, but at a via the scene
//   gives no bend radius, where it turns by the via's own angle (the
//   trajectory's turn at that point) - a via is a corner in the model;
// - joints: close-ups of a wrap and of a via, the tube thickened, compared
//   with committed reference images (rope.spec.ts-snapshots/);
// - hover: the tooltip names the place: a span between two named nodes,
//   a wrap, a drum's turn.
//
// The runs: the relay fixture (e2e/fixtures/relay.iscene: a wrap of
// 193.9 deg onto a drum of 3 to 4.33 turns), three involve-examples
// scenes copied in as fixtures (winch: a drum at a route's first node;
// tackle: drums at routes' last nodes, wraps on moving blocks; capstan:
// whole turns on a wrap), the shipped examples drum and capstan, each run
// by the suite into a temporary root, and from the reference set the mk2
// cycle (tendon mode, 4,531 frames, six drums of up to 12.9 turns) and r4
// (particle mode: drawn through its points as given).
import { test, expect, type Browser, type BrowserContext, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { CABLE_COLOUR_HINT, CABLE_COLOUR_TEXT } from "../src/tension";
import { BINARY, Npz, OUT, REPO, SAMPLE_ROOT, VIEW_ICON, quatRotate, startServer, type Server, shoot, showView } from "./support";

/** The drawn length's largest error as a fraction of the solver's (N.3 of 1.1.0: 0.1 %). */
const LENGTH_TOLERANCE = 1e-3;
/** rope.ts's CHORD_FRACTION and LENGTH_ERROR, restated: the chord
 *  tolerance is a tenth of the cord's radius, and no step round a curve
 *  is wider than sqrt(24 x LENGTH_ERROR) rad.  Restated, not imported:
 *  the test holds the app to the numbers it promises. */
const CHORD_FRACTION = 0.1;
const LENGTH_ERROR = 2e-4;
/** The most the drawn line may turn between two consecutive segments away
 *  from a via: a chord round a curve turns by its step from the last one,
 *  a span meets its arc's first chord at half a step.  sqrt(24 x 2e-4) =
 *  0.0693 rad (3.97 deg), plus a little for a helix's pitch. */
const CORNER_BOUND = Math.sqrt(24 * LENGTH_ERROR) + 1e-3;
/** A material point of a drum's turns keeps its place in the drum's frame
 *  this closely (m): float32 poses round to ~1e-7 m at these sizes. */
const MATERIAL_POINT = 2e-6;
/** An end point is the trajectory's this closely (m): float32 frames. */
const END_POINT = 1e-6;
/** A via's drawn turn is its trajectory turn this closely (rad): float32
 *  points over the shortest spans (0.1 mm) at half a metre from the origin. */
const VIA_ANGLE = 2e-3;
/** The reference images' allowance: 0.3 % of the pixels (173 of the
 *  240 x 240 close-up) may differ by more than a tenth of the colour
 *  range.  SwiftShader drew the same pixels run after run here; a
 *  different CPU may shade an edge pixel differently.  The tube 12 %
 *  thinner (3.5x for 4x) differs in 4 % of them and fails. */
const SNAPSHOT = { maxDiffPixelRatio: 0.003, threshold: 0.1 };
/** The segment kinds (rope.ts SEG_*). */
const SPAN = 0;
const WRAP = 1;
const STORED = 2;
const FILLET = 3;

/** The bend variant's edge rounding (m): its via's bend radius is this
 *  plus half the cord. */
const EDGE = 0.004;

const SHOTS = path.join(OUT, "rope");
const FIXTURES = ["relay", "winch", "capstan", "tackle"] as const;
const EXAMPLES = ["drum", "capstan"] as const;
/** Every shipped example: examples/*.iscene and the docs pages' scenes
 *  (docs/examples/), each run here for the one-look check (rung B.2). */
const SHIPPED = fs.readdirSync(path.join(REPO, "examples")).filter((n) => n.endsWith(".iscene")).map((n) => n.slice(0, -".iscene".length)).sort();
const DOCS = fs.readdirSync(path.join(REPO, "docs", "examples")).filter((n) => fs.existsSync(path.join(REPO, "docs", "examples", n, "scene.json"))).sort();
/** The owner's exhibit (1.5.0's item 2, `cycle_no_sheath.isim`), read only
 *  when this names it: nothing in the gate reads `.external/` (ground
 *  rule 5), so the suite runs it by hand,
 *  `INVOLVE_EXHIBIT=../.external/exhibits/cycle_no_sheath.isim`. */
const EXHIBIT = process.env.INVOLVE_EXHIBIT ?? "";

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const hasMk2 = fs.existsSync(path.join(SAMPLE_ROOT, "mk2_cycle", "tendon.npz"));
const hasR4 = fs.existsSync(path.join(SAMPLE_ROOT, "r4", "trajectory.npz"));

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-rope-"));
  const copy = (src: string, name: string) => {
    const dst = path.join(tmp, `${name}.iscene`);
    fs.copyFileSync(src, dst);
    execFileSync(BINARY, ["run", dst], { stdio: "ignore" });
    expect(fs.existsSync(path.join(tmp, `${name}.isim`)), `${name}.isim`).toBe(true);
  };
  for (const n of FIXTURES) copy(path.join(REPO, "ui", "e2e", "fixtures", `${n}.iscene`), n);
  for (const n of EXAMPLES) copy(path.join(REPO, "examples", `${n}.iscene`), `example-${n}`);
  for (const n of SHIPPED) if (!(EXAMPLES as readonly string[]).includes(n)) copy(path.join(REPO, "examples", `${n}.iscene`), `example-${n}`);
  for (const n of DOCS) {
    const dir = path.join(tmp, `doc-${n}-scene`);
    fs.cpSync(path.join(REPO, "docs", "examples", n), dir, { recursive: true });
    execFileSync(BINARY, ["run", dir, "--out", path.join(tmp, `doc-${n}.isim`)], { stdio: "ignore" });
    fs.rmSync(dir, { recursive: true, force: true });
  }
  if (EXHIBIT) fs.copyFileSync(EXHIBIT, path.join(tmp, "exhibit.isim"));
  // a via that bends, with no radius and with one: the faults example's
  // fold cord with its far end moved so that it turns 63 to 146 deg at
  // its via (it folds straight back as shipped), and the same with a
  // rounded edge (an edge guide of 4 mm along x) on the plate at the via.
  // The plate has no mesh, so the start check that a guide sits on its
  // part's mesh cannot run: these two run with --no-check.
  const un = path.join(tmp, "faults-unpacked");
  execFileSync(BINARY, ["unpack", path.join(REPO, "examples", "faults.iscene"), "-o", un], { stdio: "ignore" });
  for (const [name, edge] of [["bend-corner", false], ["bend-fillet", true]] as const) {
    const dir = path.join(tmp, `${name}-scene`);
    fs.cpSync(un, dir, { recursive: true });
    const sc = JSON.parse(fs.readFileSync(path.join(dir, "scene.json"), "utf8"));
    for (const c of sc.tendons.cables) if (c.name === "fold") c.nodes[2].point = [0, 0, 0];
    if (edge) {
      const plate = sc.bodies.find((b: any) => b.name === "Plate");
      plate.guides = [{ kind: "edge", name: "lip", point: [0, 0.2, 0], axis: [1, 0, 0], radius_major: 0, radius_minor: EDGE, z0: -0.01, z1: 0.01 }];
    }
    fs.writeFileSync(path.join(dir, "scene.json"), JSON.stringify(sc, null, 1));
    execFileSync(BINARY, ["run", dir, "--out", path.join(tmp, `${name}.isim`), "--no-check"], { stdio: "ignore" });
    fs.rmSync(dir, { recursive: true, force: true });
  }
  fs.rmSync(un, { recursive: true, force: true });
  // root 0 the runs made here, root 1 the reference set's (when present)
  server = await startServer(fs.existsSync(SAMPLE_ROOT) ? [tmp, SAMPLE_ROOT] : [tmp]);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

// ---- the files ---------------------------------------------------------------

type V3 = [number, number, number];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const norm = (a: V3): number => Math.sqrt(dot(a, a));
const dist = (a: V3, b: V3): number => norm(sub(a, b));
const at = (p: ArrayLike<number>, i: number): V3 => [p[3 * i]!, p[3 * i + 1]!, p[3 * i + 2]!];
const angle = (u: V3, v: V3): number => {
  const c = dot(u, v) / (norm(u) * norm(v));
  return Math.acos(Math.max(-1, Math.min(1, c)));
};

/** A run's files and the server's description of its nodes and bodies. */
interface Run {
  id: string;
  frames: number;
  traj: Npz;
  tendon: Npz;
  /** The two files' metadata, parsed once (thousands of frames ask). */
  trajMeta: any;
  tendonMeta: any;
  /** /api/nodes?bends=1: each cord's nodes, in the scene's order. */
  nodes: any;
  /** /api/run: the bodies' com, the cords' order. */
  summary: any;
}

async function readRun(id: string, file: string, member: boolean): Promise<Run> {
  const traj = member ? new Npz(file, "trajectory.npz") : new Npz(path.join(file, "trajectory.npz"));
  const tendon = member ? new Npz(file, "tendon.npz") : new Npz(path.join(file, "tendon.npz"));
  const q = encodeURIComponent(id);
  const nodes = await (await fetch(`${server.url}api/nodes?run=${q}&bends=1`)).json();
  const summary = await (await fetch(`${server.url}api/run?run=${q}`)).json();
  return { id, frames: traj.num("t").length, traj, tendon, trajMeta: traj.meta(), tendonMeta: tendon.meta(), nodes, summary };
}

/** The solver's length of each cord at frame f: its segments' `length`
 *  summed, plus its drums' `wound` (tendon.npz). */
function solverLengths(run: Run, f: number): Map<string, number> {
  const meta = run.tendonMeta;
  const len = run.tendon.num("length");
  const wound = run.tendon.num("wound");
  const segs: string[] = meta.segments;
  const drums: string[] = meta.drums;
  const out = new Map<string, number>();
  const cordOf = (s: string) => s.slice(0, s.lastIndexOf(":"));
  segs.forEach((s, k) => out.set(cordOf(s), (out.get(cordOf(s)) ?? 0) + len[f * segs.length + k]!));
  drums.forEach((s, k) => out.set(cordOf(s), (out.get(cordOf(s)) ?? 0) + wound[f * drums.length + k]!));
  return out;
}

/** A body's pose at frame f from trajectory.npz, as a world-to-body map
 *  (a body-frame point p is at X + R(Q) (p - com)). */
function toBodyAt(run: Run, f: number, body: number | null): (p: V3) => V3 {
  if (body === null) return (p) => p;
  const B = run.summary.bodies.length;
  const X = run.traj.num("X");
  const Q = run.traj.num("Q");
  const x: V3 = [X[3 * (f * B + body)]!, X[3 * (f * B + body) + 1]!, X[3 * (f * B + body) + 2]!];
  const q = [Q[4 * (f * B + body)]!, Q[4 * (f * B + body) + 1]!, Q[4 * (f * B + body) + 2]!, Q[4 * (f * B + body) + 3]!];
  const inv = [-q[0]!, -q[1]!, -q[2]!, q[3]!];
  const com: V3 = run.summary.bodies[body].com ?? [0, 0, 0];
  return (p) => {
    const r = quatRotate(inv, sub(p, x)) as V3;
    return [r[0] + com[0], r[1] + com[1], r[2] + com[2]];
  };
}

/** The trajectory's points of a cord at frame f. */
function trajPoints(run: Run, f: number, cord: string): V3[] {
  const meta = run.trajMeta;
  const c = meta.cables.find((x: any) => x.name === cord);
  const x = run.traj.num("x");
  const P = run.traj.get("x").shape[1]!;
  const out: V3[] = [];
  for (let i = c.start; i < c.end; i++) out.push([x[3 * (f * P + i)]!, x[3 * (f * P + i) + 1]!, x[3 * (f * P + i) + 2]!]);
  return out;
}

// ---- the page ------------------------------------------------------------------

class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser, viewport = { width: 1400, height: 900 }): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error" || m.type() === "warning") p.errors.push(m.text());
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
    await this.page.waitForTimeout(300);
    const st: any = await this.page.evaluate("window.__involve.state()");
    expect(st.error).toBeNull();
    return st;
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(300);
  }
  /** Frame f's cords as drawn (full, for the geometry checks). */
  ropesAt(f: number): Promise<any[]> {
    return this.page.evaluate(`window.__involve.ropesAt(${f})`);
  }
  /** The cords' names in the page's order. */
  names(): Promise<string[]> {
    return this.page.evaluate("window.__involve.viewer.cableInfo.map((c) => c.name)");
  }
  /** Frames from .. to - 1, each cord's drawn length, stored length, end
   *  points and the vertex where its stored turns meet the free cord
   *  (measured in the page: the full lines of thousands of frames are
   *  too much to carry out). */
  measure(from: number, to: number): Promise<{ len: number; stored: number; undrawn: number; off: number[]; arcs: number[]; fillets: number; first: V3; last: V3; meet: V3 | null; exact: boolean }[][]> {
    return this.page.evaluate(
      ([from, to, STORED]) => {
        const I = (window as any).__involve;
        const out = [];
        for (let f = from; f < to; f++) {
          const rs = I.ropesAt(f, false);
          out.push(
            rs.map((r: any) => {
              if (!r) return null;
              let len = 0;
              let stored = 0;
              let meet: number[] | null = null;
              const P = r.points;
              const S = r.kind.length;
              for (let s = 0; s < S; s++) {
                const d = Math.hypot(P[3 * s + 3] - P[3 * s], P[3 * s + 4] - P[3 * s + 1], P[3 * s + 5] - P[3 * s + 2]);
                len += d;
                if (r.kind[s] === STORED) stored += d;
                // the vertex between a stored segment and a free one
                if (s > 0 && (r.kind[s] === STORED) !== (r.kind[s - 1] === STORED)) meet = [P[3 * s], P[3 * s + 1], P[3 * s + 2]];
              }
              const n = P.length / 3;
              // the wraps drawn straight past (come off) and those drawn
              // as arcs, and the fillets: what a stated length is for
              const off = new Set<number>();
              const arcs = new Set<number>();
              let fillets = 0;
              for (const pl of r.placeList) {
                if (pl.kind === "off") pl.nodes.forEach((k: number) => off.add(k));
                if (pl.kind === "wrap") arcs.add(pl.node);
                if (pl.kind === "via" && pl.undrawn !== undefined) fillets++;
              }
              return { len, stored, undrawn: r.undrawn, off: [...off], arcs: [...arcs], fillets, first: [P[0], P[1], P[2]], last: [P[3 * n - 3], P[3 * n - 2], P[3 * n - 1]], meet, exact: r.exact };
            }),
          );
        }
        return out;
      },
      [from, to, STORED] as const,
    );
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

// ---- the checks ------------------------------------------------------------------

/** The failures of the checks run over thousands of frames, kept here and
 *  asserted once per test: a Playwright `expect` a value (hundreds of
 *  thousands on the mk2 cycle) took most of an hour. */
const bad: string[] = [];
let checked = 0;
function check(ok: boolean, msg: () => string): void {
  checked++;
  if (!ok && bad.length < 20) bad.push(msg());
}
test.beforeEach(() => {
  bad.length = 0;
  checked = 0;
});
test.afterEach(() => {
  expect(bad, `${bad.length} failed of ${checked} checks`).toEqual([]);
});

/** The wraps a cord has come off at frame f: their theta in tendon.npz
 *  below zero (the run's route_unwrap event).  The model then carries a
 *  negative arc in the cord's length, and is longer than the straight
 *  line past the wrap, the shortest there is: the app draws that line and
 *  states the rest (rope.ts `undrawn`, rung M.4a), and the length check
 *  holds the drawn length plus the stated to the solver's.  The corner
 *  check still passes over such a cord-frame: where the straight line
 *  meets a neighbouring wrap's tangent point (laid toward the wrap come
 *  off, not along the line) the model itself has a corner. */
function offWraps(run: Run, f: number, cord: string, nodes: any[]): number[] {
  const names: string[] = run.tendonMeta.nodes;
  const theta = run.tendon.num("theta");
  const out: number[] = [];
  nodes.forEach((n: any, k: number) => {
    if (n.type !== "wrap") return;
    const i = names.indexOf(`${cord}:${k}:wrap:${n.body}`);
    if (i >= 0 && theta[f * names.length + i]! < 0) out.push(k);
  });
  return out;
}
function unwrapped(run: Run, f: number, cord: string, nodes: any[]): boolean {
  return offWraps(run, f, cord, nodes).length > 0;
}

/** Length and ends, every frame: the drawn length plus the length the app
 *  states it does not draw (a fillet's corner, a wrap come off) is the
 *  solver's on every cord-frame; nothing is stated anywhere else; the
 *  wraps drawn straight past are exactly those tendon.npz has come off. */
async function lengthsAndEnds(p: Page, run: Run): Promise<{ worst: number; frames: number; off: number; fillet: number; stated: number }> {
  const names = await p.names();
  // the cord-frames held with a wrap come off, and with a fillet; the
  // largest length stated, as a fraction of the solver's
  let offHeld = 0;
  let filletHeld = 0;
  let stated = 0;
  const cables = new Map<string, any>(run.nodes.cables.map((c: any) => [c.name, c]));
  let worst = 0;
  const CHUNK = 250;
  for (let from = 0; from < run.frames; from += CHUNK) {
    const to = Math.min(run.frames, from + CHUNK);
    const m = await p.measure(from, to);
    for (let f = from; f < to; f++) {
      const solver = solverLengths(run, f);
      m[f - from]!.forEach((r, j) => {
        const name = names[j]!;
        const c = cables.get(name);
        if (!r || !c) return;
        check(r.exact === true, () => `${run.id} ${name} f${f} not laid from the model`);
        const want = solver.get(name)!;
        const err = Math.abs(r.len + r.undrawn - want) / want;
        worst = Math.max(worst, err);
        check(err < LENGTH_TOLERANCE, () => `${run.id} ${name} f${f}: drawn ${r.len} m and stated ${r.undrawn} m, solver ${want} m: ${err} not < ${LENGTH_TOLERANCE}`);
        const off = offWraps(run, f, name, c.nodes);
        check(JSON.stringify([...r.off].sort()) === JSON.stringify(off), () => `${run.id} ${name} f${f}: drawn straight past wraps ${r.off}, come off in tendon.npz ${off}`);
        check(!off.some((k) => r.arcs.includes(k)), () => `${run.id} ${name} f${f}: a wrap come off also drawn as an arc (${off})`);
        if (off.length) offHeld++;
        if (r.fillets) filletHeld++;
        if (!off.length && !r.fillets) check(r.undrawn === 0, () => `${run.id} ${name} f${f}: ${r.undrawn} m stated with no fillet and no wrap come off`);
        else {
          check(r.undrawn > 0, () => `${run.id} ${name} f${f}: stated ${r.undrawn} m, not above zero`);
          stated = Math.max(stated, r.undrawn / want);
        }
        const tp = trajPoints(run, f, name);
        const nodes = c.nodes;
        const firstDrum = nodes[0].type === "drum";
        const lastDrum = nodes[nodes.length - 1].type === "drum";
        // the trajectory's end points; at a drum, the take-off
        const free0 = firstDrum && r.meet ? r.meet : r.first;
        const free1 = lastDrum && r.meet ? r.meet : r.last;
        check(dist(free0, tp[0]!) < END_POINT, () => `${run.id} ${name} f${f} start: ${dist(free0, tp[0]!)} not < ${END_POINT}`);
        check(dist(free1, tp[tp.length - 1]!) < END_POINT, () => `${run.id} ${name} f${f} end: ${dist(free1, tp[tp.length - 1]!)} not < ${END_POINT}`);
      });
    }
  }
  return { worst, frames: run.frames, off: offHeld, fillet: filletHeld, stated };
}

/** Wraps and drums on their circles; a drum's turns counted; corners. */
function geometry(
  run: Run,
  f: number,
  ropes: any[],
  names: string[],
  corners: boolean,
  strict = false,
): { maxCorner: number; fleet: number; turns: Map<string, number> } {
  const cables = new Map<string, any>(run.nodes.cables.map((c: any) => [c.name, c]));
  const turns = new Map<string, number>();
  let maxCorner = 0;
  let fleet = 0;
  ropes.forEach((r, j) => {
    const c = cables.get(names[j]!);
    if (!r || !c) return;
    const nodes = c.nodes;
    const chord = CHORD_FRACTION * (c.diameter / 2);
    const S = r.kind.length;
    // which node a curved segment is on: a wrap's place names it; the
    // stored turns are the first node's drum before the free cord, the
    // last node's after it
    const nodeOf = (s: number): number | null => {
      const pl = r.placeList[r.place[s]];
      if (pl.kind === "wrap" || pl.kind === "drum") return pl.node;
      return null;
    };
    for (let s = 0; s < S; s++) {
      const k = nodeOf(s);
      if (k === null || (r.kind[s] !== WRAP && r.kind[s] !== STORED)) continue;
      const n = nodes[k];
      const toBody = toBodyAt(run, f, n.body_index);
      const radial = (w: V3): number => {
        const v = sub(toBody(w), n.point);
        const a = dot(v, n.axis);
        return Math.hypot(v[0] - a * n.axis[0], v[1] - a * n.axis[1], v[2] - a * n.axis[2]);
      };
      const a = at(r.points, s);
      const b = at(r.points, s + 1);
      const mid: V3 = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
      for (const w of [a, b]) check(Math.abs(radial(w) - n.radius) < chord, () => `${run.id} ${names[j]} f${f} seg ${s} on its circle: ${Math.abs(radial(w) - n.radius)} not < ${chord}`);
      check(n.radius - radial(mid) < chord, () => `${run.id} ${names[j]} f${f} seg ${s} chord sag: ${n.radius - radial(mid)} not < ${chord}`);
    }
    for (const d of r.drums) {
      const n = nodes[d.node];
      const xs = Math.hypot(n.radius, n.pitch / (2 * Math.PI));
      // tendon.npz's wound for this drum, this frame
      const meta = run.tendonMeta;
      const k = (meta.drums as string[]).indexOf(`${names[j]}:${d.node}`);
      const wound = run.tendon.num("wound")[f * meta.drums.length + k]!;
      const want = wound / (2 * Math.PI * xs);
      check(Math.abs(d.turns - want) < 1e-3, () => `${run.id} ${names[j]} f${f} turns drawn ${d.turns}, wound / (2 pi xs) ${want}: ${Math.abs(d.turns - want)} not < 0.001`);
      // and counted from the line itself: the stored chords over the chords a turn
      const stored = r.kind.filter((x: number) => x === STORED).length;
      check(Math.abs(stored - want * d.perTurn) <= 1.000001, () => `${run.id} ${names[j]} f${f} stored chords: ${Math.abs(stored - want * d.perTurn)} not <= 1`);
      turns.set(`${names[j]}:${d.node}`, d.turns);
    }
    if (!corners || unwrapped(run, f, names[j]!, nodes)) return;
    for (let s = 1; s < S; s++) {
      const u = sub(at(r.points, s), at(r.points, s - 1));
      const v = sub(at(r.points, s + 1), at(r.points, s));
      if (norm(u) < 1e-9 || norm(v) < 1e-9) continue;
      let turn = angle(u, v);
      const before = r.placeList[r.place[s - 1]];
      const after = r.placeList[r.place[s]];
      // a via with no bend radius: a corner in the model, its own angle
      // (viaAngles holds it to the trajectory's)
      const via = before.kind === "span" && after.kind === "span" && nodes[before.to]?.type === "via" && nodes[before.to].bend_radius == null;
      if (via) continue;
      // where a span meets a wrap or a drum (a tangent point) the model
      // is tangent in the node's plane only: a span may leave the plane
      // (a fleet angle: a drum's cord running off along its axis, as on
      // the mk2 cycle's string drums, is a 45 deg turn in the model
      // itself).  There the turn held to the bound is the in-plane one,
      // the body-frame directions with their axial parts taken off; the
      // whole turn is the model's and is counted as fleet.  On a strict
      // run (the fixture) the whole turn is held.
      const curve = [before, after].find((pl: any) => pl.kind === "wrap" || pl.kind === "drum");
      const span = [before, after].some((pl: any) => pl.kind === "span");
      if (curve && span && !strict) {
        const n = nodes[curve.node];
        const toBody = toBodyAt(run, f, n.body_index);
        const flat = (a: V3, b: V3): V3 => {
          const d = sub(toBody(b), toBody(a));
          const k = dot(d, n.axis);
          return [d[0] - k * n.axis[0], d[1] - k * n.axis[1], d[2] - k * n.axis[2]];
        };
        fleet = Math.max(fleet, turn);
        turn = angle(flat(at(r.points, s - 1), at(r.points, s)), flat(at(r.points, s), at(r.points, s + 1)));
      }
      maxCorner = Math.max(maxCorner, turn);
      check(turn < CORNER_BOUND, () => `${run.id} ${names[j]} f${f} vertex ${s}: ${before.kind} to ${after.kind}: ${turn} not < ${CORNER_BOUND}`);
    }
  });
  return { maxCorner, fleet, turns };
}

/** At every via with no bend radius the drawn line turns by the
 *  trajectory's own angle there. */
function viaAngles(run: Run, f: number, ropes: any[], names: string[]): number {
  const cables = new Map<string, any>(run.nodes.cables.map((c: any) => [c.name, c]));
  let count = 0;
  ropes.forEach((r, j) => {
    const c = cables.get(names[j]!);
    if (!r || !c) return;
    const tp = trajPoints(run, f, names[j]!);
    for (let s = 1; s < r.kind.length; s++) {
      const before = r.placeList[r.place[s - 1]];
      const after = r.placeList[r.place[s]];
      if (!(before.kind === "span" && after.kind === "span" && c.nodes[before.to]?.type === "via")) continue;
      const v = at(r.points, s);
      const u0 = sub(v, at(r.points, s - 1));
      const u1 = sub(at(r.points, s + 1), v);
      if (norm(u0) < 1e-9 || norm(u1) < 1e-9) continue;
      // the trajectory's point there, its distinct neighbours either side
      let i = tp.findIndex((p) => dist(p, v) < END_POINT);
      check(i >= 0, () => `${run.id} ${names[j]} f${f} via ${before.to} is a trajectory point: ${i} not found`);
      let a = i - 1;
      while (a >= 0 && dist(tp[a]!, v) < 1e-9) a--;
      let b = i + 1;
      while (b < tp.length && dist(tp[b]!, v) < 1e-9) b++;
      if (a < 0 || b >= tp.length) continue;
      const want = angle(sub(v, tp[a]!), sub(tp[b]!, v));
      check(Math.abs(angle(u0, u1) - want) < VIA_ANGLE, () => `${run.id} ${names[j]} f${f} via ${before.to}: ${Math.abs(angle(u0, u1) - want)} not < ${VIA_ANGLE}`);
      count++;
      i = b;
    }
  });
  return count;
}

/** A drum's material points (its anchor, the point a turn on) in its body's
 *  frame at frame f, keyed by cord and node. */
function materialPoints(run: Run, f: number, ropes: any[], names: string[]): Map<string, V3[]> {
  const cables = new Map<string, any>(run.nodes.cables.map((c: any) => [c.name, c]));
  const out = new Map<string, V3[]>();
  ropes.forEach((r, j) => {
    const c = cables.get(names[j]!);
    if (!r || !c) return;
    for (const d of r.drums) {
      if (d.turns < 1.05) continue; // a whole turn wound, and a little
      const toBody = toBodyAt(run, f, c.nodes[d.node].body_index);
      // at a route's first node the anchor is the first vertex and the
      // turn on is further along; at its last, the other way
      const dir = d.anchorVertex === 0 ? 1 : -1;
      out.set(`${names[j]}:${d.node}`, [toBody(at(r.points, d.anchorVertex)), toBody(at(r.points, d.anchorVertex + dir * d.perTurn))]);
    }
  });
  return out;
}

// ---- the tests -------------------------------------------------------------------------

// strict: every vertex's whole turn held to the bound (1.1.0's N.3: "on the
// fixture's wrap"); the others hold a tangent point's in-plane turn
const RUNS: { label: string; id: string; file: () => string; member: boolean; strict?: boolean; need?: () => boolean }[] = [
  ...FIXTURES.map((n) => ({ label: `fixture ${n}`, id: `0/${n}.isim`, file: () => path.join(tmp, `${n}.isim`), member: true, strict: n === "relay" })),
  ...EXAMPLES.map((n) => ({ label: `example ${n}`, id: `0/example-${n}.isim`, file: () => path.join(tmp, `example-${n}.isim`), member: true })),
  { label: "via corner", id: "0/bend-corner.isim", file: () => path.join(tmp, "bend-corner.isim"), member: true },
  { label: "via fillet", id: "0/bend-fillet.isim", file: () => path.join(tmp, "bend-fillet.isim"), member: true },
  { label: "mk2 cycle", id: "1/mk2_cycle/trajectory.npz", file: () => path.join(SAMPLE_ROOT, "mk2_cycle"), member: false, need: () => hasMk2 },
];

for (const R of RUNS) {
  test(`the drawn rope is the solver's: ${R.label}`, async ({ browser }) => {
    test.skip(R.need !== undefined && !R.need(), "not in the reference set");
    // the mk2 cycle's 4,531 frames load, are laid and are checked in a
    // few minutes on a loaded machine
    test.setTimeout(1_800_000);
    const run = await readRun(R.id, R.file(), R.member);
    const p = await Page.make(browser);
    try {
      const st = await p.open(R.id);
      expect(st.frames).toBe(run.frames);
      const { worst, off, fillet, stated } = await lengthsAndEnds(p, run);
      const names = await p.names();
      const sample = [0, Math.floor((run.frames - 1) / 2), run.frames - 1];
      let maxCorner = 0;
      let fleet = 0;
      let vias = 0;
      const material: Map<string, V3[]>[] = [];
      for (const f of sample) {
        const ropes = await p.ropesAt(f);
        const g = geometry(run, f, ropes, names, true, R.strict === true);
        maxCorner = Math.max(maxCorner, g.maxCorner);
        fleet = Math.max(fleet, g.fleet);
        vias += viaAngles(run, f, ropes, names);
        material.push(materialPoints(run, f, ropes, names));
      }
      // the drum's material points: the same in its frame at every frame
      // they are wound at
      for (const [key, pts] of material[0]!) {
        for (const m of material.slice(1)) {
          const q = m.get(key);
          if (!q) continue;
          expect(dist(q[0]!, pts[0]!), `${R.label} ${key} anchor in the drum's frame`).toBeLessThan(MATERIAL_POINT);
          expect(dist(q[1]!, pts[1]!), `${R.label} ${key} a turn on, in the drum's frame`).toBeLessThan(MATERIAL_POINT);
        }
      }
      console.log(`${R.label}: ${run.frames} frames, worst length error ${(worst * 100).toFixed(4)} %, largest turn ${((maxCorner * 180) / Math.PI).toFixed(2)} deg${fleet > 0 ? ` (the largest whole turn at a tangent point, the model's fleet angle, ${((fleet * 180) / Math.PI).toFixed(2)} deg)` : ""}, ${vias} via corners checked${off ? `, ${off} cord-frames come off a wrap` : ""}${fillet ? `, ${fillet} cord-frames with a fillet` : ""}${stated > 0 ? ` (the most stated ${(stated * 100).toFixed(4)} % of the solver's length)` : ""}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("the mk2 cycle's drums turn with their cords, turns counted at no, half and full stroke", async ({ browser }) => {
  test.skip(!hasMk2, "mk2 cycle not in the reference set");
  const id = "1/mk2_cycle/trajectory.npz";
  const run = await readRun(id, path.join(SAMPLE_ROOT, "mk2_cycle"), false);
  const p = await Page.make(browser);
  try {
    await p.open(id);
    const names = await p.names();
    const meta = run.tendonMeta;
    const wound = run.tendon.num("wound");
    const D = meta.drums.length;
    // the stroke from the run itself: no stroke where the most wound of
    // the drums that pay out is least; half and full by its time
    const frames = [0, Math.floor((run.frames - 1) / 2), run.frames - 1];
    const seen: Map<string, V3[]>[] = [];
    for (const f of frames) {
      await p.seek(f);
      const ropes = await p.ropesAt(f);
      const { turns } = geometry(run, f, ropes, names, false);
      seen.push(materialPoints(run, f, ropes, names));
      // every drum's turns drawn is its wound / (2 pi xs) (geometry() asserted
      // it); here they are listed, and pictured close up
      const list = [...turns].map(([k, t]) => `${k} ${t.toFixed(3)}`).join(", ");
      console.log(`mk2 cycle frame ${f}: ${list}`);
      for (let k = 0; k < D; k++) {
        const n = nodeOf(run, meta.drums[k]);
        const w = wound[f * D + k]!;
        const t = turns.get(meta.drums[k]);
        // a drum wound less than the chord tolerance draws no turns (rope.ts)
        if (t === undefined) {
          expect(w, `${meta.drums[k]} f${f}: nothing drawn, so nothing wound`).toBeLessThan(CHORD_FRACTION * (cordOf(run, meta.drums[k]).diameter / 2));
          continue;
        }
        expect(Math.abs(t - w / (2 * Math.PI * Math.hypot(n.radius, n.pitch / (2 * Math.PI))))).toBeLessThan(1e-3);
      }
      // the drum close up: its node's place in the world
      const drum = nodeOf(run, meta.drums[0]);
      const c = toWorldAt(run, f, drum.body_index)(drum.point);
      await p.page.evaluate(`window.__involve.focus(${c.join(",")}, 0.03)`);
      await p.page.waitForTimeout(500);
      await shoot(p.page, path.join(SHOTS, `mk2_cycle_drum_f${f}.png`));
    }
    // material points: across the three frames, wherever wound a turn
    for (const [key, pts] of seen[0]!) {
      for (const m of seen.slice(1)) {
        const q = m.get(key);
        if (!q) continue;
        expect(dist(q[0]!, pts[0]!), `${key} anchor`).toBeLessThan(MATERIAL_POINT);
        expect(dist(q[1]!, pts[1]!), `${key} a turn on`).toBeLessThan(MATERIAL_POINT);
      }
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

/** A drum's cord by its tendon.npz name (`cord:k`). */
function cordOf(run: Run, key: string): any {
  return run.nodes.cables.find((x: any) => x.name === key.slice(0, key.lastIndexOf(":")));
}

/** A drum's node by its tendon.npz name. */
function nodeOf(run: Run, key: string): any {
  return cordOf(run, key).nodes[Number(key.slice(key.lastIndexOf(":") + 1))];
}

/** A body's pose at frame f as a body-to-world map. */
function toWorldAt(run: Run, f: number, body: number | null): (p: V3) => V3 {
  if (body === null) return (p) => p;
  const B = run.summary.bodies.length;
  const X = run.traj.num("X");
  const Q = run.traj.num("Q");
  const x: V3 = [X[3 * (f * B + body)]!, X[3 * (f * B + body) + 1]!, X[3 * (f * B + body) + 2]!];
  const q = [Q[4 * (f * B + body)]!, Q[4 * (f * B + body) + 1]!, Q[4 * (f * B + body) + 2]!, Q[4 * (f * B + body) + 3]!];
  const com: V3 = run.summary.bodies[body].com ?? [0, 0, 0];
  return (p) => {
    const r = quatRotate(q, sub(p, com)) as V3;
    return [r[0] + x[0], r[1] + x[1], r[2] + x[2]];
  };
}

test("a particle run is drawn through its points as given", async ({ browser }) => {
  test.skip(!hasR4, "r4 not in the reference set");
  const p = await Page.make(browser);
  try {
    const st = await p.open("1/r4/trajectory.npz");
    const f = Math.floor((st.frames - 1) / 2);
    await p.seek(f);
    const same: (boolean | null)[] = await p.page.evaluate(`(() => {
      const I = window.__involve;
      const fr = I.viewer.current;
      return I.ropes().map((r, j) => r && !r.exact && r.points.length === fr.cables[j].points.length && r.points.every((x, i) => x === fr.cables[j].points[i]));
    })()`);
    expect(same.every((x: boolean | null) => x !== false)).toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

/** Look closely at a world point with the cords drawn thick and the bodies
 *  see-through, and compare the middle of the view with its reference image. */
async function closeUp(p: Page, c: V3, d: number, name: string): Promise<void> {
  await p.page.evaluate("window.__involve.viewer.setThickness(4)");
  const nb: number = await p.page.evaluate("window.__involve.viewer.bodies.length");
  for (let i = 0; i < nb; i++) await p.page.evaluate(`window.__involve.setOpacity(${i}, 0.25)`);
  // the reference images were drawn on a 1400 x 900 canvas, the whole
  // window then; M.1's shell keeps the activity bar, title and player off
  // the canvas, so the window grows by them to draw the same canvas again
  const win = p.page.viewportSize()!;
  const was = (await p.page.locator("#view").boundingBox())!;
  await p.page.setViewportSize({ width: Math.round(win.width + 1400 - was.width), height: Math.round(win.height + 900 - was.height) });
  await p.page.waitForTimeout(300);
  const cv = (await p.page.locator("#view").boundingBox())!;
  expect([cv.width, cv.height], "the canvas the reference images were drawn on").toEqual([1400, 900]);
  await p.page.evaluate(`window.__involve.focus(${c.join(",")}, ${d})`);
  await p.page.waitForTimeout(800);
  await shoot(p.page, path.join(SHOTS, `${name}_full.png`));
  // the focus is the canvas's centre, (700, 450) on the 1400 x 900 canvas;
  // a 240 px square round it is clear of the panels
  const shot = await p.page.screenshot({ clip: { x: cv.x + 580, y: cv.y + 330, width: 240, height: 240 } });
  expect(shot).toMatchSnapshot(`${name}.png`, SNAPSHOT);
}

/** The middle of a cord's segments of one kind (world). */
async function middleOf(p: Page, cord: string, kind: number, f: number): Promise<V3> {
  const names = await p.names();
  const r = (await p.ropesAt(f))[names.indexOf(cord)];
  const pts: V3[] = [];
  r.kind.forEach((k: number, s: number) => {
    if (k === kind) pts.push(at(r.points, s), at(r.points, s + 1));
  });
  expect(pts.length, `${cord} has ${kind} segments`).toBeGreaterThan(0);
  const m: V3 = [0, 0, 0];
  for (const q of pts) for (let i = 0; i < 3; i++) m[i]! += q[i]! / pts.length;
  return m;
}

test("a wrap close up, smooth, against its reference image", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // the relay's hoist round the head sheave, a little over half a turn
    await p.open("0/relay.isim", 130);
    // on the arc, at its middle vertex (the middle of its points would be
    // inside the circle)
    const names = await p.names();
    const r = (await p.ropesAt(130))[names.indexOf("hoist")];
    const w: number[] = [];
    r.kind.forEach((k: number, s: number) => k === WRAP && w.push(s));
    await closeUp(p, at(r.points, w[Math.floor(w.length / 2)]!), 0.03, "relay_wrap");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- one colour and one diameter a cable (rung B.2 of 1.5.0) ----------------

/** A ring's radius read off the float32 arrays is the cable's within this
 *  many float32 units in the last place of the largest coordinate drawn
 *  (the ring's centre and each vertex rounded, three products summed and
 *  combined in tube.ts's `ringRadius`: 3 sqrt 3, rounded up to 8).  A
 *  segment drawn thinner, as slack was until B.2 (0.6 of the radius), is
 *  off by 40 %. */
const RADIUS_ULPS = 8;
/** A colour as uploaded (float32) is the scale's within this. */
const COLOUR_EPS = 1e-6;

/** Every frame of a run seeked in the page, each cable's tube and line
 *  read back from the uploaded arrays (viewer.ts `cablesDrawn`) and held
 *  to one colour and one radius, the colour the scale's for the cable's
 *  peak free-segment tension that frame (restated here: the largest
 *  finite `tA`, `tB` of its segments that are not stored turns), slack
 *  only when that peak is, the stored colour only when every segment is
 *  a stored turn.  Frames `from` to `from + frames - 1`.  Returns the
 *  worst numbers seen and each frame's peaks (for the files' check). */
async function oneLook(p: Page, frames: number, from = 0): Promise<{ checked: number; cables: number; worstColourSpread: number; worstColourOff: number; worstRadius: number; slack: number; stored: number; loaded: number; partStored: number; peaks: number[][]; bad: string[] }> {
  return p.page.evaluate(
    async ([from, frames, STORED, RADIUS_ULPS, COLOUR_EPS]) => {
      const I = (window as any).__involve;
      const out = { checked: 0, cables: 0, worstColourSpread: 0, worstColourOff: 0, worstRadius: 0, slack: 0, stored: 0, loaded: 0, partStored: 0, peaks: [] as number[][], bad: [] as string[] };
      const bad = (m: string) => out.bad.length < 20 && out.bad.push(m);
      const ulp = 2 ** -23;
      for (let f = from; f < from + frames; f++) {
        I.seek(f);
        if (I.state().frame !== f) {
          bad(`frame ${f} not shown`);
          continue;
        }
        const drawn = I.cablesDrawn();
        const ropes = I.ropes();
        const scale = I.viewer.tensionScale;
        const peaks: number[] = [];
        drawn.forEach((d: any, j: number) => {
          const r = ropes[j];
          if (!d || !r) return;
          out.cables++;
          let peak = 0;
          let free = 0;
          let wound = 0;
          for (let s = 0; s < r.kind.length; s++) {
            if (r.kind[s] === STORED) {
              wound++;
              continue;
            }
            free++;
            for (const t of [r.tA[s], r.tB[s]]) if (Number.isFinite(t) && t > peak) peak = t;
          }
          peaks.push(peak);
          const want = free === 0 ? "stored" : scale.isSlack(peak) ? "slack" : "loaded";
          if (d.kind !== want) bad(`frame ${f} cable ${j}: drawn ${d.kind}, its segments say ${want}`);
          (out as any)[want]++;
          if (wound > 0 && free > 0) out.partStored++;
          if (Math.abs(d.peak - peak) > 0) bad(`frame ${f} cable ${j}: peak ${d.peak}, segments ${peak}`);
          // one colour over the tube's vertices and the line's
          for (let q = 0; q < 3; q++) {
            const spread = Math.max(d.colourMax[q] - d.colourMin[q], d.lineMax[q] - d.lineMin[q], Math.abs(d.colourMax[q] - d.lineMax[q]));
            out.worstColourSpread = Math.max(out.worstColourSpread, spread);
          }
          if (want !== "stored") {
            const c = scale.colour(peak);
            for (let q = 0; q < 3; q++) {
              const off = Math.abs(d.lineMax[q] - c[q]);
              out.worstColourOff = Math.max(out.worstColourOff, off);
              if (off > COLOUR_EPS) bad(`frame ${f} cable ${j}: colour ${d.lineMax} not the scale's ${c} for ${peak} N`);
            }
          }
          // one radius: every ring the cable's r0, never under its true radius
          if (d.rings > 0) {
            const half = (I.viewer.cableInfo[j].diameter ?? 0) / 2;
            if (d.r0 < half * (1 - 1e-12)) bad(`frame ${f} cable ${j}: r0 ${d.r0} under the true radius ${half}`);
            let M = 0;
            for (const v of r.points) M = Math.max(M, Math.abs(v));
            const tol = RADIUS_ULPS * ulp * Math.max(M, d.r0);
            const off = Math.max(Math.abs(d.radiusMax - d.r0), Math.abs(d.radiusMin - d.r0));
            out.worstRadius = Math.max(out.worstRadius, off / d.r0);
            if (off > tol) bad(`frame ${f} cable ${j}: rings ${d.radiusMin} to ${d.radiusMax}, r0 ${d.r0} (tolerance ${tol})`);
          }
        });
        if (out.worstColourSpread > 0) bad(`frame ${f}: a cable's colour spreads by ${out.worstColourSpread}`);
        out.peaks.push(peaks);
        out.checked++;
      }
      return out;
    },
    [from, frames, STORED, RADIUS_ULPS, COLOUR_EPS] as const,
  );
}

/** The runs the one-look check reads: the fixtures, every shipped example,
 *  the via variants, the mk2 cycle (the reference set's), and the
 *  owner's exhibit when INVOLVE_EXHIBIT names it. */
const LOOK_RUNS: { label: string; id: string; file: () => string; member: boolean; need?: () => boolean; skip?: string }[] = [
  ...FIXTURES.map((n) => ({ label: `fixture ${n}`, id: `0/${n}.isim`, file: () => path.join(tmp, `${n}.isim`), member: true })),
  ...SHIPPED.map((n) => ({ label: `example ${n}`, id: `0/example-${n}.isim`, file: () => path.join(tmp, `example-${n}.isim`), member: true })),
  ...DOCS.map((n) => ({ label: `docs ${n}`, id: `0/doc-${n}.isim`, file: () => path.join(tmp, `doc-${n}.isim`), member: true })),
  { label: "via corner", id: "0/bend-corner.isim", file: () => path.join(tmp, "bend-corner.isim"), member: true },
  { label: "via fillet", id: "0/bend-fillet.isim", file: () => path.join(tmp, "bend-fillet.isim"), member: true },
  { label: "mk2 cycle", id: "1/mk2_cycle/trajectory.npz", file: () => path.join(SAMPLE_ROOT, "mk2_cycle"), member: false, need: () => hasMk2, skip: "not in the reference set" },
  { label: "exhibit cycle_no_sheath", id: "0/exhibit.isim", file: () => path.join(tmp, "exhibit.isim"), member: true, need: () => EXHIBIT !== "", skip: "INVOLVE_EXHIBIT unset (the owner's exhibit, run by hand)" },
];

for (const R of LOOK_RUNS) {
  test(`one colour and one diameter a cable, every frame: ${R.label}`, async ({ browser }) => {
    test.skip(R.need !== undefined && !R.need(), R.skip ?? "");
    test.setTimeout(1_800_000);
    const run = await readRun(R.id, R.file(), R.member);
    const p = await Page.make(browser);
    try {
      await p.open(R.id);
      const t0 = Date.now();
      const o = await oneLook(p, run.frames);
      expect(o.bad, `${R.label}: the first faults`).toEqual([]);
      expect(o.checked).toBe(run.frames);
      // the peak the page coloured by is the files': the largest of the
      // cable's segment tensions in tendon.npz that frame (a segment's
      // tension is its ends' in the rope, a wrap's runs between its
      // spans'), at the first, the middle and the last frame
      const names = await p.names();
      const meta = run.tendonMeta;
      const segs: string[] = meta.segments ?? [];
      const T = segs.length ? run.tendon.num("tension") : null;
      let filesChecked = 0;
      if (T)
        for (const f of [0, Math.floor((run.frames - 1) / 2), run.frames - 1]) {
          const ropes = await p.ropesAt(f);
          names.forEach((name, j) => {
            if (!ropes[j]) return;
            let want = 0;
            segs.forEach((sname, k) => {
              const v = T[f * segs.length + k]!;
              if (sname.slice(0, sname.lastIndexOf(":")) === name && Number.isFinite(v) && v > want) want = v;
            });
            // the frame the page reads is float32, as the file is
            expect(Math.abs(o.peaks[f]![j]! - want), `${R.label} frame ${f} ${name}: page ${o.peaks[f]![j]} N, file ${want} N`).toBeLessThanOrEqual(Math.abs(want) * 1e-6);
            filesChecked++;
          });
        }
      // the last frame as drawn, to be looked at: the view on the cables'
      // box (the exhibit's home view is mostly its frame), the bodies faded
      const box = await p.page.evaluate(() => {
        const lo = [Infinity, Infinity, Infinity];
        const hi = [-Infinity, -Infinity, -Infinity];
        for (const r of (window as any).__involve.ropes()) {
          if (!r) continue;
          for (let i = 0; i < r.points.length; i++) {
            lo[i % 3] = Math.min(lo[i % 3]!, r.points[i]);
            hi[i % 3] = Math.max(hi[i % 3]!, r.points[i]);
          }
        }
        return { c: lo.map((v, k) => (v + hi[k]!) / 2), d: Math.hypot(hi[0]! - lo[0]!, hi[1]! - lo[1]!, hi[2]! - lo[2]!) };
      });
      if (Number.isFinite(box.d) && box.d > 0) {
        const nb: number = await p.page.evaluate("window.__involve.viewer.bodies.length");
        for (let i = 0; i < nb; i++) await p.page.evaluate(`window.__involve.setOpacity(${i}, 0.25)`);
        await p.page.evaluate(`window.__involve.focus(${box.c.join(",")}, ${1.2 * box.d})`);
        await p.page.waitForTimeout(300);
      }
      await shoot(p.page, path.join(SHOTS, `one_look_${R.label.replace(/[^a-z0-9]+/gi, "_")}.png`));
      console.log(`${R.label}: ${o.checked} frames, ${o.cables} cable-frames (${o.loaded} loaded, ${o.slack} slack, ${o.stored} wholly wound; ${o.partStored} with turns on a drum, drawn in their cable's look), colour spread ${o.worstColourSpread}, colour off the scale ${o.worstColourOff.toExponential(2)}, ring radius off r0 ${o.worstRadius.toExponential(2)} relative; ${filesChecked} peaks checked against tendon.npz; ${((Date.now() - t0) / 1000).toFixed(1)} s`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

// the pictures to look at (rung B.2): the relay's hoist at the hover
// test's frame, its span, its wrap and its turns on the drum one colour,
// and the legend's words, wide and at 360 px, in both themes (shoot)
test("one look a cable, looked at: the relay with the legend, wide and at 360 px", async ({ browser }) => {
  for (const [label, viewport] of [["wide", { width: 1400, height: 900 }], ["360", { width: 360, height: 740 }]] as const) {
    const p = await Page.make(browser, viewport);
    try {
      await p.open("0/relay.isim", 130);
      await showView(p.page, "controls");
      await p.page.waitForTimeout(300);
      const legend = await p.page.locator("#legend").innerText();
      expect(legend).toContain(CABLE_COLOUR_TEXT);
      expect(legend).not.toContain("drawn thinner");
      // the meaning on one line, the rest on hover: the legend sits above
      // the events list, which takes the View panel's free height, and a
      // four-line wording cut the faults run's sixth event (walk4's item 2)
      const means = await p.page.locator("#legend .means").evaluate((e) => ({
        lines: Math.round(e.getBoundingClientRect().height / parseFloat(getComputedStyle(e).lineHeight)),
        title: (e as HTMLElement).title,
      }));
      expect(means.lines, "the colour's meaning on one line").toBe(1);
      expect(means.title).toBe(CABLE_COLOUR_HINT);
      const o = await oneLook(p, 1, 130);
      expect(o.bad).toEqual([]);
      await shoot(p.page, path.join(SHOTS, `one_look_relay_${label}.png`));
      if (label === "360") {
        // the column closed (its icon pressed again): the view itself
        await p.page.click(VIEW_ICON.controls);
        await p.page.waitForTimeout(300);
        await shoot(p.page, path.join(SHOTS, `one_look_relay_${label}_view.png`));
      }
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

/** The via's vertex (the corner) of a cord, or the middle of its fillet. */
async function viaPoint(p: Page, id: string, cord: string, f: number): Promise<{ v: V3; rope: any; nodes: any[] }> {
  const names = await p.names();
  const rope = (await p.ropesAt(f))[names.indexOf(cord)];
  const nodes = (await (await fetch(`${server.url}api/nodes?run=${encodeURIComponent(id)}&bends=1`)).json()).cables.find((c: any) => c.name === cord).nodes;
  const fil: number[] = [];
  rope.kind.forEach((k: number, s: number) => k === FILLET && fil.push(s));
  if (fil.length) return { v: at(rope.points, fil[Math.floor(fil.length / 2)]!), rope, nodes };
  for (let s = 1; s < rope.kind.length; s++) {
    const a = rope.placeList[rope.place[s - 1]];
    if (a.kind === "span" && nodes[a.to]?.type === "via") return { v: at(rope.points, s), rope, nodes };
  }
  throw new Error(`${cord}: no via drawn`);
}

test("a via: a corner where the scene gives no radius, a fillet where it gives one", async ({ browser }) => {
  // the bend variants (beforeAll) at frame 20, where the fold cord turns
  // 116.6 deg at its via
  const F = 20;
  const p = await Page.make(browser);
  try {
    await p.open("0/bend-corner.isim", F);
    const corner = await viaPoint(p, "0/bend-corner.isim", "fold", F);
    expect(corner.nodes[1].bend_radius).toBeNull();
    expect(corner.rope.kind.includes(FILLET)).toBe(false);
    await closeUp(p, corner.v, 0.03, "via_corner");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
  const id = "0/bend-fillet.isim";
  const run = await readRun(id, path.join(tmp, "bend-fillet.isim"), true);
  const q = await Page.make(browser);
  try {
    await q.open(id, F);
    const { v, rope, nodes } = await viaPoint(q, id, "fold", F);
    const cable = run.nodes.cables.find((c: any) => c.name === "fold");
    const R0 = nodes[1].bend_radius;
    expect(R0).toBeCloseTo(EDGE + cable.diameter / 2, 12);
    const chord = CHORD_FRACTION * (cable.diameter / 2);
    const fil: number[] = [];
    rope.kind.forEach((k: number, s: number) => k === FILLET && fil.push(s));
    expect(fil.length).toBeGreaterThan(2);
    // its vertices on one circle of the bend radius: the circle through the
    // first, the middle and the last
    const A = at(rope.points, fil[0]!);
    const M = at(rope.points, fil[Math.floor(fil.length / 2)]!);
    const Z = at(rope.points, fil[fil.length - 1]! + 1);
    const a = dist(M, Z);
    const b = dist(A, Z);
    const c = dist(A, M);
    const s2 = (a + b + c) / 2;
    const area = Math.sqrt(Math.max(0, s2 * (s2 - a) * (s2 - b) * (s2 - c)));
    const Rfit = (a * b * c) / (4 * area);
    expect(Math.abs(Rfit - R0), `fillet radius ${Rfit} m, bend radius ${R0} m`).toBeLessThan(chord);
    // no corner on it or where it meets the spans
    const turns: number[] = [];
    for (let s = fil[0]!; s <= fil[fil.length - 1]! + 1; s++) turns.push(angle(sub(at(rope.points, s), at(rope.points, s - 1)), sub(at(rope.points, s + 1), at(rope.points, s))));
    expect(Math.max(...turns)).toBeLessThan(CORNER_BOUND);
    // its length: the model's corner (tendon.npz's length is the corner's,
    // the guide notwithstanding) less what the fillet cuts off,
    // 2 R tan(beta / 2) - R beta, beta the via's turn on the trajectory
    const tp = trajPoints(run, F, "fold");
    const beta = angle(sub(tp[1]!, tp[0]!), sub(tp[2]!, tp[1]!));
    const cut = 2 * R0 * Math.tan(beta / 2) - R0 * beta;
    let len = 0;
    for (let s = 0; s < rope.kind.length; s++) len += dist(at(rope.points, s), at(rope.points, s + 1));
    const want = solverLengths(run, F).get("fold")! - cut;
    expect(Math.abs(len - want) / want, `drawn ${len} m, the corner less the fillet's cut ${want} m`).toBeLessThan(LENGTH_TOLERANCE);
    console.log(`fillet: ${fil.length} chords, radius ${(Rfit * 1000).toFixed(4)} mm (bend radius ${(R0 * 1000).toFixed(4)}), largest turn ${((Math.max(...turns) * 180) / Math.PI).toFixed(2)} deg, ${(cut * 1000).toFixed(3)} mm shorter than the corner`);
    await closeUp(q, v, 0.03, "via_fillet");
    expect(q.errors).toEqual([]);
  } finally {
    await q.close();
  }
});

test("hover names the place: a span, a wrap, a drum's turn", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("0/relay.isim", 130);
    await p.page.evaluate("window.__involve.viewer.setThickness(4)");
    const cases: [number, RegExp, boolean][] = [
      [SPAN, /^span between (end|wrap|drum|via) \d+ \(\w+\) and (end|wrap|drum|via) \d+ \(\w+\)$/, false],
      [WRAP, /^on wrap 1 \(Frame\)$/, false],
      [STORED, /^wound on Drum, turn \d+ of \d+$/, true],
    ];
    for (const [kind, re, stored] of cases) {
      const m = await middleOf(p, "hoist", kind, 130);
      // the segment nearest the middle of that kind, under the pointer
      const names = await p.names();
      const r = (await p.ropesAt(130))[names.indexOf("hoist")];
      let best = -1;
      let bd = Infinity;
      r.kind.forEach((k: number, s: number) => {
        if (k !== kind) return;
        const d = dist(at(r.points, s), m);
        if (d < bd) [best, bd] = [s, d];
      });
      const a = at(r.points, best);
      const b = at(r.points, best + 1);
      const c: V3 = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
      await p.page.evaluate(`window.__involve.focus(${c.join(",")}, 0.05)`);
      await p.page.waitForTimeout(400);
      const xy: any = await p.page.evaluate(`window.__involve.toClient(${c.join(",")})`);
      // rung L.1: what is seen is what is picked; a part in front of the
      // cord by more than its drawn radius takes the pointer, and is hidden
      // to reach the cord.  1.7.1 named the cord through it: the wrap's
      // segment here lies in the head sheave's groove behind the Frame's
      // face (its centre 13.33 deep, its drawn radius 0.53 at 4x, the
      // Frame's surface 12.40: hidden 0.40 beyond its radius), and its
      // shot showed "hoist, on wrap 1 (Frame)" over the plate with no cord
      // to be seen.  The drum's turn there lies behind the Drum's own front
      // flange (its centre 12.86 deep, the flange 10.07), which 1.7.1's
      // hover also named the turn through (pick.ts: the drum's rule asked
      // only how far off the turn the pointer was); a click there chose
      // the Drum then and does now.  Each part the pick takes there is
      // hidden in turn, as a user would, and shown again after
      const hid: number[] = [];
      for (let k = 0; k < 4; k++) {
        const took: any = await p.page.evaluate(`window.__involve.pickAt(${xy.x}, ${xy.y})`);
        if (took.cord || took.body === null) break;
        hid.push(took.body);
        await p.page.evaluate(`window.__involve.setBodyVisible(${took.body}, false)`);
        await p.page.waitForTimeout(100);
      }
      console.log(`hover ${["span", "wrap", "stored"][kind]}: parts hidden to reach it: ${JSON.stringify(hid)}`);
      if (kind !== SPAN) expect(hid.length, "the close-up's wrap and turn lie behind a part (L.1: hidden to reach them)").toBeGreaterThan(0);
      const hit: any = await p.page.evaluate(`window.__involve.hover(${xy.x}, ${xy.y})`);
      expect(hit, `a cord under ${kind}`).not.toBeNull();
      expect(names[hit.cable]).toBe("hoist");
      expect(hit.where).toMatch(re);
      expect(hit.stored).toBe(stored);
      // the pointer reads the segment's own tension, not the cable's
      // colour (its peak: rung B.2): between the segment's two ends
      if (!stored) {
        const lo = Math.min(r.tA[best], r.tB[best]);
        const hi = Math.max(r.tA[best], r.tB[best]);
        expect(hit.tension).toBeGreaterThanOrEqual(lo - 1e-12);
        expect(hit.tension).toBeLessThanOrEqual(hi + 1e-12);
        const look = (await p.page.evaluate("window.__involve.cablesDrawn()"))[hit.cable];
        console.log(`hover ${["span", "wrap"][kind]}: the segment ${hit.tension} N, the cable's peak (its colour) ${look.peak} N`);
      }
      await p.page.mouse.move(xy.x, xy.y);
      const tip = p.page.locator("#tooltip");
      await tip.waitFor({ state: "visible", timeout: 5000 });
      const text = await tip.innerText();
      expect(text).toContain(hit.where);
      if (stored) expect(text).toContain("stored");
      else expect(text.includes(" N") || text.includes("slack"), text).toBe(true);
      await shoot(p.page, path.join(SHOTS, `relay_hover_${["span", "wrap", "stored"][kind]}.png`));
      for (const i of hid) await p.page.evaluate(`window.__involve.setBodyVisible(${i}, true)`);
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// rung B.2: the cable is drawn in its peak's colour, the pointer still
// reads the segment under it.  The capstan fixture's cords lose tension
// round their turns by friction; a span carrying under 0.9 of its
// cable's peak, hovered, reads its own tension
test("the pointer reads a segment's own tension, not the cable's colour (its peak)", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const st = await p.open("0/capstan.isim");
    const F = Math.floor((st.frames - 1) / 2);
    await p.seek(F);
    const names = await p.names();
    const ropes = await p.ropesAt(F);
    // the longest span (one easy to point at) carrying under 0.9 of its
    // cable's peak
    let pick = null as { cord: string; s: number; t: number; peak: number; len: number } | null;
    ropes.forEach((r: any, j: number) => {
      if (!r) return;
      let peak = 0;
      for (let s = 0; s < r.kind.length; s++) if (r.kind[s] !== STORED) peak = Math.max(peak, r.tA[s], r.tB[s]);
      for (let s = 0; s < r.kind.length; s++) {
        if (r.kind[s] !== SPAN) continue;
        const t = Math.max(r.tA[s], r.tB[s]);
        const len = dist(at(r.points, s), at(r.points, s + 1));
        if (t < 0.9 * peak && (!pick || len > pick.len)) pick = { cord: names[j]!, s, t, peak, len };
      }
    });
    expect(pick, "a cord with a free span").not.toBeNull();
    const k = pick!;
    expect(k.t, `${k.cord}: its least loaded span against its peak`).toBeLessThan(0.9 * k.peak);
    // hoverSegment's 0.05 m would put the camera inside this 0.32 m span,
    // one end behind it, and the pick passes over a segment with an end
    // behind the camera: viewed from twice its length
    const { hit, text } = await hoverSegment(p, k.cord, F, k.s, 2 * k.len);
    const r = (await p.ropesAt(F))[names.indexOf(k.cord)];
    expect(hit.tension).toBeGreaterThanOrEqual(Math.min(r.tA[k.s], r.tB[k.s]) - 1e-12);
    expect(hit.tension).toBeLessThanOrEqual(Math.max(r.tA[k.s], r.tB[k.s]) + 1e-12);
    const look = (await p.page.evaluate("window.__involve.cablesDrawn()"))[names.indexOf(k.cord)];
    expect(look.peak).toBeCloseTo(k.peak, 12);
    expect(text).toContain("the largest along this cable now");
    await shoot(p.page, path.join(SHOTS, "capstan_hover_segment.png"));
    console.log(`capstan frame ${F}, ${k.cord} segment ${k.s}: the pointer reads ${hit.tension} N, the cable's colour is its peak ${look.peak} N; "${text.replace(/\n/g, " / ")}"`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

/** Hover a drawn segment's middle (the cords thickened, the view focused
 *  on it): the pick's answer and the tooltip's text. */
async function hoverSegment(p: Page, cord: string, f: number, s: number, distance = 0.05): Promise<{ hit: any; text: string }> {
  const names = await p.names();
  const r = (await p.ropesAt(f))[names.indexOf(cord)];
  const a = at(r.points, s);
  const b = at(r.points, s + 1);
  const c: V3 = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
  await p.page.evaluate("window.__involve.viewer.setThickness(4)");
  await p.page.evaluate(`window.__involve.focus(${c.join(",")}, ${distance})`);
  await p.page.waitForTimeout(400);
  const xy: any = await p.page.evaluate(`window.__involve.toClient(${c.join(",")})`);
  const hit: any = await p.page.evaluate(`window.__involve.hover(${xy.x}, ${xy.y})`);
  expect(hit, `a cord under the middle of ${cord}'s segment ${s}`).not.toBeNull();
  expect(names[hit.cable]).toBe(cord);
  await p.page.mouse.move(xy.x, xy.y);
  const tip = p.page.locator("#tooltip");
  await tip.waitFor({ state: "visible", timeout: 5000 });
  return { hit, text: await tip.innerText() };
}

/** The length a tooltip states in mm (the default unit), and the most its
 *  rounding can be off by (half its last decimal), in metres. */
function statedMm(text: string, re: RegExp): { m: number; half: number } {
  const g = re.exec(text);
  expect(g, `${re} in "${text}"`).not.toBeNull();
  const decimals = g![1]!.split(".")[1]?.length ?? 0;
  return { m: Number(g![1]) / 1000, half: (0.5 * 10 ** -decimals) / 1000 };
}

// M.4a of 1.2.0: a fillet and a wrap come off are drawn as the cord lies,
// and what the solver's length has beyond the line is stated in the
// hover: the number the length test adds back
test("hover states the length the line does not draw: a fillet's corner, a wrap come off", async ({ browser }) => {
  // the fillet: the bend variant at frame 20, as in the via test above
  const F = 20;
  const id = "0/bend-fillet.isim";
  const run = await readRun(id, path.join(tmp, "bend-fillet.isim"), true);
  const p = await Page.make(browser);
  try {
    await p.open(id, F);
    const names = await p.names();
    const rope = (await p.ropesAt(F))[names.indexOf("fold")];
    const fil: number[] = [];
    rope.kind.forEach((k: number, s: number) => k === FILLET && fil.push(s));
    const { hit, text } = await hoverSegment(p, "fold", F, fil[Math.floor(fil.length / 2)]!);
    expect(hit.place.kind).toBe("via");
    // what the fillet cuts off the corner, from the trajectory's points
    const R0 = run.nodes.cables.find((c: any) => c.name === "fold").nodes[1].bend_radius;
    const tp = trajPoints(run, F, "fold");
    const beta = angle(sub(tp[1]!, tp[0]!), sub(tp[2]!, tp[1]!));
    const cut = 2 * R0 * Math.tan(beta / 2) - R0 * beta;
    expect(Math.abs(hit.place.undrawn - cut), `stated ${hit.place.undrawn} m, the corner less the fillet ${cut} m`).toBeLessThan(1e-9);
    const s = statedMm(text, /the model's length here is the sharp corner's, ([\d.]+) mm longer than drawn/);
    expect(Math.abs(s.m - cut)).toBeLessThanOrEqual(s.half + 1e-12);
    await shoot(p.page, path.join(SHOTS, "via_fillet_hover.png"));
    console.log(`fillet hover: "${text.replace(/\n/g, " / ")}"`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
  // a wrap come off: the faults example's unwrap cord, at the middle frame
  // of those where tendon.npz has it off its wrap
  const uid = "0/bend-corner.isim";
  const urun = await readRun(uid, path.join(tmp, "bend-corner.isim"), true);
  const ucab = urun.nodes.cables.find((c: any) => c.name === "unwrap");
  const offFrames: number[] = [];
  for (let f = 0; f < urun.frames; f++) if (unwrapped(urun, f, "unwrap", ucab.nodes)) offFrames.push(f);
  expect(offFrames.length, "frames with the unwrap cord off its wrap").toBeGreaterThan(0);
  const G = offFrames[Math.floor(offFrames.length / 2)]!;
  const q = await Page.make(browser);
  try {
    await q.open(uid, G);
    const names = await q.names();
    const rope = (await q.ropesAt(G))[names.indexOf("unwrap")];
    const s0 = rope.place.findIndex((i: number) => rope.placeList[i].kind === "off");
    expect(s0, "a segment drawn straight past the wrap").toBeGreaterThanOrEqual(0);
    // no fold: nothing drawn round the wrap, and the line never turns back
    expect(rope.placeList.some((pl: any) => pl.kind === "wrap")).toBe(false);
    for (let s = 1; s < rope.kind.length; s++) expect(angle(sub(at(rope.points, s), at(rope.points, s - 1)), sub(at(rope.points, s + 1), at(rope.points, s)))).toBeLessThan(Math.PI / 2);
    const { hit, text } = await hoverSegment(q, "unwrap", G, s0);
    expect(hit.where).toMatch(/^off wrap 1 \(Post\), straight between end 0 \(Post\) and end 2 \(Swing\)$/);
    expect(text).toContain(hit.where);
    // drawn plus stated is the solver's, and the tooltip states it
    let len = 0;
    for (let s = 0; s < rope.kind.length; s++) len += dist(at(rope.points, s), at(rope.points, s + 1));
    const want = solverLengths(urun, G).get("unwrap")!;
    expect(Math.abs(len + hit.place.undrawn - want) / want).toBeLessThan(LENGTH_TOLERANCE);
    const st = statedMm(text, /the model's length here, a negative arc on the wrap, is ([\d.]+) mm longer than drawn/);
    expect(Math.abs(st.m - hit.place.undrawn)).toBeLessThanOrEqual(st.half + 1e-12);
    await shoot(q.page, path.join(SHOTS, "unwrap_hover.png"));
    console.log(`unwrap hover at frame ${G} (${offFrames.length} frames off, ${offFrames[0]}-${offFrames[offFrames.length - 1]}): drawn ${(len * 1000).toFixed(4)} mm, stated ${(hit.place.undrawn * 1000).toFixed(6)} mm, solver ${(want * 1000).toFixed(4)} mm; "${text.replace(/\n/g, " / ")}"`);
    expect(q.errors).toEqual([]);
  } finally {
    await q.close();
  }
});
