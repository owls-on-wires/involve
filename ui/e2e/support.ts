// What the end-to-end tests share: where the reference set and the binary
// are, starting `involve serve` on a free loopback port, and a reader of
// the runs' trajectory.npz (NumPy's zip of .npy arrays) so a test compares
// what the server sends with the file itself, not with the server's own
// reading of it.
import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import * as fs from "node:fs";
import * as net from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
import * as zlib from "node:zlib";

/** The repository: this file is ui/e2e/support.ts. */
export const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");

/** reference/ (INVOLVE_REFERENCE overrides, as the Rust tests' helper). */
export const REFERENCE = process.env.INVOLVE_REFERENCE ?? path.join(REPO, "reference");

/** The viewer runs the tests serve: the sample runs of the reference set. */
export const SAMPLE_ROOT = path.join(REFERENCE, "V", "runs");

/** The three sample runs, smallest first. */
export const SAMPLE_NAMES = ["capstan", "cascade", "r4"] as const;

/** Screenshots and the frame-rate record (git-ignored). */
export const OUT = path.join(REPO, "out", "e2e");

/** The binary: INVOLVE_BIN, else the release build (it carries the app). */
export const BINARY = process.env.INVOLVE_BIN ?? path.join(REPO, "target", "release", "involve");

/** Rung AN.2 (2.0.0, item 1): the eight scenes 1.27.0 shipped packed as
 *  `examples/<name>.iscene`, each by its one hand-edited source.  The
 *  committed folder left the repository; `involve pack SOURCE/scene.json
 *  --name NAME` gives the very file it held (measured on all eight at the
 *  rung), so a spec that read the shipped scene reads it packed from its
 *  source by the binary under test (`shippedScene`). */
export const SHIPPED_SOURCES: Readonly<Record<string, string>> = {
  capstan: "tests/golden/T1/capstan_180_mu0.3_x1.01",
  drum: "tests/golden/T1/drum_p1.2mm",
  faults: "tests/golden/T1/faults",
  hang: "tests/golden/T1/hang_down",
  shapes: "docs/examples/23-shapes",
  sheath: "docs/examples/12-sheath",
  stop: "tests/golden/T1/stop",
  "twisted-string": "docs/examples/11-twisted-string",
};

/** The shipped scenes' names, sorted (what `examples/*.iscene` listed). */
export const SHIPPED_NAMES: readonly string[] = Object.keys(SHIPPED_SOURCES).sort();

const shippedPacked = new Set<string>();

/** The shipped scene NAME as `involve pack` writes it from its source, at
 *  `out/e2e/shipped/NAME.iscene` (git-ignored, so nothing is left in the
 *  temp folder): packed afresh at its first use in a worker, so the bytes
 *  are this binary's, and reused after (the suite runs one worker, so no
 *  two processes write it at once).  An unknown name or a refused pack
 *  throws, naming it: a spec never reads a stale or missing copy. */
export function shippedScene(name: string): string {
  const src = SHIPPED_SOURCES[name];
  if (!src) throw new Error(`${name}: not a shipped scene (${SHIPPED_NAMES.join(", ")})`);
  const dir = path.join(OUT, "shipped");
  const file = path.join(dir, `${name}.iscene`);
  if (!shippedPacked.has(name)) {
    fs.mkdirSync(dir, { recursive: true });
    fs.rmSync(file, { force: true });
    execFileSync(BINARY, ["pack", path.join(REPO, src, "scene.json"), "-o", file, "--name", name], { stdio: ["ignore", "ignore", "pipe"] });
    if (!fs.existsSync(file)) throw new Error(`${name}: involve pack wrote no ${file}`);
    shippedPacked.add(name);
  }
  return file;
}

export function samplesPresent(): string[] {
  return SAMPLE_NAMES.filter((n) => fs.existsSync(path.join(SAMPLE_ROOT, n, "trajectory.npz")));
}

/** Rung AE.4 (issue 0005): the margin a bound measured on CI's runner is
 *  given over that measurement.  The owner's ruling on 2026-12-08 (Q3):
 *  the runner's bounds are its measurement times this one margin, derived
 *  in the code; the development machine's bounds stay as they were, so a
 *  regression there still fails. */
export const RUNNER_MARGIN = 1.5;

/** Whether this run is on CI's runner: GitHub Actions sets `CI=true` on
 *  every job (Playwright's own config idiom reads the same variable).
 *  Rung AE.4. */
export const ON_RUNNER = !!process.env.CI && process.env.CI !== "false" && process.env.CI !== "0";

/** A bound per host (rung AE.4): `dev` on the development machine,
 *  `runner` on CI's runner, where the spec derives `runner` as the runner's
 *  own measurement of the one quantity the bound holds times
 *  {@link RUNNER_MARGIN}: one call, and one measured constant, per
 *  measurement (rung AG.6a, issue 0013: one constant binding two
 *  measurements of different cost failed on the runner).  The run each
 *  measurement came from is named beside its constant in the spec.  The bound in force and the host it was chosen
 *  for are returned for the test's log line; there is no retry.  Refuses
 *  by name a pair that would erode silently: a runner bound at or under
 *  the runner's own measurement (it would fail there every time), or a
 *  development bound over the runner's (the fast host held more loosely
 *  than the slow one). */
export function hostBound(name: string, dev: number, runner: number, measured: number): { bound: number; host: string } {
  if (!(runner > measured)) throw new Error(`${name}: the runner's bound ${runner} is not over its measurement ${measured}`);
  if (!(dev <= runner)) throw new Error(`${name}: the development bound ${dev} is over the runner's ${runner}`);
  return ON_RUNNER
    ? { bound: runner, host: `runner, CI=${process.env.CI}: ${measured} x ${RUNNER_MARGIN}` }
    : { bound: dev, host: `development machine, CI=${process.env.CI ?? "unset"}` };
}

/** Why the tests cannot run here, or null. */
export function missing(): string | null {
  if (samplesPresent().length === 0) return `no sample runs under ${SAMPLE_ROOT} (reference/ not fetched)`;
  if (!process.env.CHROMIUM_PATH) return "CHROMIUM_PATH unset: run inside the workspace's nix-shell";
  if (!fs.existsSync(BINARY)) return `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`;
  return null;
}

export function sampleId(name: string): string {
  return `0/${name}/trajectory.npz`;
}

export async function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.listen(0, "127.0.0.1", () => {
      const a = s.address();
      s.close(() => (typeof a === "object" && a ? resolve(a.port) : reject(new Error("no port"))));
    });
  });
}

export interface Server {
  url: string;
  proc: ChildProcess;
  log: string;
  stop(): Promise<void>;
}

/** `involve serve --port P --root ROOT... [extra]`, waited for until
 *  /api/runs answers.  `seconds` is the wait from the spawn. */
export async function startServer(roots: string[], extra: string[] = []): Promise<Server & { seconds: number }> {
  const port = await freePort();
  const args = ["serve", "--port", String(port), ...roots.flatMap((r) => ["--root", r]), ...extra];
  const t0 = performance.now();
  const proc = spawn(BINARY, args, { stdio: ["ignore", "pipe", "pipe"] });
  let log = "";
  proc.stdout?.on("data", (b: Buffer) => (log += b.toString()));
  proc.stderr?.on("data", (b: Buffer) => (log += b.toString()));
  const url = `http://127.0.0.1:${port}/`;
  for (let i = 0; i < 1500; i++) {
    if (proc.exitCode !== null) throw new Error(`involve serve exited ${proc.exitCode}: ${log}`);
    try {
      const r = await fetch(url + "api/runs");
      if (r.ok) {
        await r.arrayBuffer();
        break;
      }
    } catch {
      // not listening yet
    }
    await new Promise((r) => setTimeout(r, 20));
  }
  const seconds = (performance.now() - t0) / 1000;
  const stop = async () => {
    if (proc.exitCode === null) {
      proc.kill("SIGTERM");
      await new Promise((r) => proc.once("exit", r));
    }
  };
  return { url, proc, log, seconds, stop };
}

// -- trajectory.npz --------------------------------------------------------------------------------

/** One .npy array: its shape and its data as numbers (or a string). */
export interface NpyArray {
  shape: number[];
  dtype: string;
  data: Float64Array | Int32Array | BigInt64Array | string;
}

/** The zip's members, inflated (stored and deflated members: what
 *  numpy.savez and savez_compressed write). */
export function unzip(buf: Buffer): Map<string, Buffer> {
  // the end of central directory record: the last PK\x05\x06
  let eocd = buf.length - 22;
  while (eocd >= 0 && buf.readUInt32LE(eocd) !== 0x06054b50) eocd--;
  if (eocd < 0) throw new Error("not a zip");
  const n = buf.readUInt16LE(eocd + 10);
  let off = buf.readUInt32LE(eocd + 16);
  const out = new Map<string, Buffer>();
  for (let i = 0; i < n; i++) {
    if (buf.readUInt32LE(off) !== 0x02014b50) throw new Error("bad central directory");
    const method = buf.readUInt16LE(off + 10);
    let csize = buf.readUInt32LE(off + 20);
    const nlen = buf.readUInt16LE(off + 28);
    const xlen = buf.readUInt16LE(off + 30);
    const clen = buf.readUInt16LE(off + 32);
    let local = buf.readUInt32LE(off + 42);
    const name = buf.toString("utf8", off + 46, off + 46 + nlen);
    // zip64: the sizes and offset in the extra field when the 32-bit ones are full
    let x = off + 46 + nlen;
    const xend = x + xlen;
    while (x + 4 <= xend) {
      const id = buf.readUInt16LE(x);
      const sz = buf.readUInt16LE(x + 2);
      if (id === 0x0001) {
        let p = x + 4;
        if (buf.readUInt32LE(off + 24) === 0xffffffff) p += 8;
        if (csize === 0xffffffff) {
          csize = Number(buf.readBigUInt64LE(p));
          p += 8;
        }
        if (local === 0xffffffff) local = Number(buf.readBigUInt64LE(p));
      }
      x += 4 + sz;
    }
    const lnlen = buf.readUInt16LE(local + 26);
    const lxlen = buf.readUInt16LE(local + 28);
    const start = local + 30 + lnlen + lxlen;
    const raw = buf.subarray(start, start + csize);
    out.set(name, method === 0 ? raw : zlib.inflateRawSync(raw));
    off += 46 + nlen + xlen + clen;
  }
  return out;
}

function parseNpy(b: Buffer): NpyArray {
  if (b.toString("latin1", 1, 6) !== "NUMPY") throw new Error("not a .npy");
  const major = b[6] ?? 1;
  const hlen = major === 1 ? b.readUInt16LE(8) : b.readUInt32LE(8);
  const hstart = major === 1 ? 10 : 12;
  const header = b.toString("latin1", hstart, hstart + hlen);
  const descr = /'descr':\s*'([^']+)'/.exec(header)?.[1] ?? "";
  if (/'fortran_order':\s*True/.test(header)) throw new Error("Fortran order");
  const shape = (/'shape':\s*\(([^)]*)\)/.exec(header)?.[1] ?? "")
    .split(",")
    .map((s) => s.trim())
    .filter((s) => s !== "")
    .map(Number);
  const body = b.subarray(hstart + hlen);
  const copy = (bytes: number) => body.buffer.slice(body.byteOffset, body.byteOffset + bytes);
  const count = shape.reduce((a, c) => a * c, 1);
  let data: NpyArray["data"];
  if (descr === "<f8") data = new Float64Array(copy(count * 8));
  else if (descr === "<i4") data = new Int32Array(copy(count * 4));
  else if (descr === "<i8") data = new BigInt64Array(copy(count * 8));
  else if (descr.startsWith("<U")) {
    const chars = Number(descr.slice(2));
    let s = "";
    for (let i = 0; i < chars; i++) {
      const c = body.readUInt32LE(i * 4);
      if (c === 0) break;
      s += String.fromCodePoint(c);
    }
    data = s;
  } else throw new Error(`dtype ${descr}`);
  return { shape, dtype: descr, data };
}

/** A trajectory.npz, every member read. */
export class Npz {
  readonly arrays = new Map<string, NpyArray>();
  /** A .npz file, or with `member` the .npz of that name inside a zip
   *  container (an .isim: rung N.3 reads a run's tendon.npz from one). */
  constructor(file: string, member?: string) {
    let buf = fs.readFileSync(file);
    if (member !== undefined) {
      const inner = unzip(buf).get(member);
      if (!inner) throw new Error(`no ${member} in ${file}`);
      buf = inner;
    }
    for (const [name, b] of unzip(buf)) this.arrays.set(name.replace(/\.npy$/, ""), parseNpy(b));
  }
  get(name: string): NpyArray {
    const a = this.arrays.get(name);
    if (!a) throw new Error(`no array ${name}`);
    return a;
  }
  /** A numeric array's values as float64 (an int32 array widened). */
  num(name: string): Float64Array {
    const a = this.get(name);
    if (typeof a.data === "string" || a.data instanceof BigInt64Array) throw new Error(`${name} is not float`);
    return a.data instanceof Float64Array ? a.data : Float64Array.from(a.data);
  }
  /** The metadata (the `meta` member, JSON). */
  meta(): Record<string, any> {
    const m = this.get("meta").data;
    if (typeof m !== "string") throw new Error("meta is not a string");
    return JSON.parse(m);
  }
}

/** A float as float32 rounds it (the server's frames are float32). */
export const f32 = Math.fround;

/** Python's f"{x:.6g}" for the magnitudes the tests write (1e-4 <= |x| < 1e6). */
export function g6(x: number): string {
  return String(Number(x.toPrecision(6)));
}

/** np.searchsorted(t, x) (side left). */
export function searchsorted(t: ArrayLike<number>, x: number): number {
  let lo = 0;
  let hi = t.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if ((t[mid] as number) < x) lo = mid + 1;
    else hi = mid;
  }
  return lo;
}

/** The face count of an STL file (binary: its header's count; ASCII: its facets). */
export function stlFaceCount(file: string): number {
  const b = fs.readFileSync(file);
  if (b.length >= 84 && 84 + 50 * b.readUInt32LE(80) === b.length) return b.readUInt32LE(80);
  return (b.toString("latin1").match(/\bfacet\s+normal\b/g) ?? []).length;
}

/** q (x y z w) applied to v. */
export function quatRotate(q: number[], v: number[]): number[] {
  const [x, y, z, w] = q as [number, number, number, number];
  const [vx, vy, vz] = v as [number, number, number];
  // v + 2 w (u x v) + 2 u x (u x v), u the vector part
  const cx = y * vz - z * vy;
  const cy = z * vx - x * vz;
  const cz = x * vy - y * vx;
  const ccx = y * cz - z * cy;
  const ccy = z * cx - x * cz;
  const ccz = x * cy - y * cx;
  return [vx + 2 * (w * cx + ccx), vy + 2 * (w * cy + ccy), vz + 2 * (w * cz + ccz)];
}

/** A screenshot of the app as it is (the dark theme: the suite runs in
 *  it, playwright.config.ts) to `file`, and the same screen in the light
 *  theme beside it, `<name>.light.png` (rung N.7: every screen of the suite
 *  captured in both themes).  The light one is drawn through the app's
 *  test hook `showTheme`, which recolours the page and the 3-D view and
 *  keeps nothing; the theme is put back before this returns, so the test
 *  goes on as if only one picture had been taken.  A page without the app
 *  (or before it started) gets the one picture.  Returns the first. */
export async function shoot(page: import("@playwright/test").Page, file: string): Promise<Buffer> {
  const first = await page.screenshot({ path: file });
  const frames = (): Promise<void> =>
    page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  const has = await page.evaluate(() => typeof (window as any).__involve?.showTheme === "function").catch(() => false);
  if (!has) return first;
  const now = await page.evaluate(() => document.documentElement.dataset.theme ?? "dark");
  const other = now === "light" ? "dark" : "light";
  await page.evaluate((t) => (window as any).__involve.showTheme(t), other);
  await frames();
  await page.screenshot({ path: file.replace(/\.png$/, `.${other}.png`) });
  await page.evaluate(() => (window as any).__involve.showTheme(null));
  await frames();
  return first;
}

/** The workbench shell's views (rung M.1), by the test hook's names, and
 *  each one's icon on the activity bar. */
export const VIEW_ICON = { files: "#filesToggle", bodies: "#componentsToggle", controls: "#controlsToggle", settings: "#settingsOpen" } as const;

/** A view shown in the side column, as a person shows it: its icon on the
 *  activity bar clicked (tapped, with `tap`), unless it is shown already
 *  (a page opens on the view its browser left: pressing its icon then
 *  would close it). */
export async function showView(page: import("@playwright/test").Page, id: keyof typeof VIEW_ICON, tap = false): Promise<void> {
  const shown = await page.evaluate((v) => (window as any).__involve.layout().panels[v] === true, id);
  if (shown) return;
  if (tap) await page.tap(VIEW_ICON[id]);
  else await page.click(VIEW_ICON[id]);
}

/** Rung W.7 (1.13.0): the ladder's crank and slider with its pin made a
 *  slot (the slider's origin held on the rod's line through the rod's end,
 *  along the rod), as crates/viewer/tests/pins.rs' `slotted` builds it
 *  (W.4's variant), an eighth of its stroke: the one slot the e2e suite
 *  runs (no slot scene is a file of the repository). */
export function slottedCrank(): string {
  const s = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "crank_slider", "scene.json"), "utf8"));
  const pin = s.pins[0];
  delete s.pins;
  s.slots = [{ name: "rod_slot", body_a: "Slider", point_a: [0, 0, 0], body_b: pin.body_a, line_point: [pin.point_a[0], 0, 0], line_dir: [2, 0, 0], axis: [0, -3, 0] }];
  s.scenario.duration = s.scenario.duration / 8;
  s.drives[0].angle = s.drives[0].angle.map(([t, a]: [number, number]) => [t / 8, a / 8]);
  return JSON.stringify(s, null, 1);
}

/** Rung W.7: the ladder's parallelogram with its crank turned at a steady
 *  2 rad/s for a second, through its flat pose at a quarter turn (a change
 *  point): crates/involve/tests/outputs.rs'
 *  `a_change_point_is_one_loop_singular_row` variant, whose one
 *  loop_singular row docs/outputs.md shows. */
export function parallelogramThrough(pinName?: string): string {
  const s = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "parallelogram", "scene.json"), "utf8"));
  // a name of the test's (pin.spec: a long one, the event row's sentence
  // growing with it)
  if (pinName !== undefined) s.pins[0].name = pinName;
  s.drives[0].angle = [
    [0, 0],
    [1, 2],
  ];
  s.scenario.duration = 1;
  return JSON.stringify(s, null, 1);
}

/** Rung W.7, attempt 3's verifier: how far (CSS px) any value of the
 *  Events list's row `k` reaches past its row's content edge, 0 when every
 *  value ends inside it.  loop_singular's sentence, kept on one line, was
 *  cut at the 1400 px column's edge ("…, on Couple"); a kind's sentence
 *  wraps between its words (events.ts rowParts, style.css .event-sentence).
 *  Each line box of each value is measured (getClientRects), so a value
 *  wrapped onto two lines is measured on both. */
export async function eventRowOverflow(page: import("@playwright/test").Page, k: number): Promise<number> {
  return page.evaluate((k) => {
    const row = document.querySelectorAll("#eventList .event-item")[k] as HTMLElement | undefined;
    if (!row) return Number.POSITIVE_INFINITY;
    const box = row.getBoundingClientRect();
    const edge = box.right - parseFloat(getComputedStyle(row).paddingRight);
    let over = 0;
    for (const v of row.querySelectorAll(".event-value")) for (const r of v.getClientRects()) over = Math.max(over, r.right - edge);
    return over;
  }, k);
}

/** Rung AH.5 (1.23.0): the turning parts' fixture (fixtures/turning.json:
 *  every display field of item 3 given), read by coupling, pin, screw and
 *  shell specs. */
export const TURNING = path.join(REPO, "ui", "e2e", "fixtures", "turning.json");

/** The turning fixture run by this binary into a root of its own (a folder
 *  `run` holding its run, a folder `alone` its scene alone), served: the
 *  run's and the scene's ids, the run's trajectory, and how to stop it all
 *  (the server stopped, the root removed). */
export async function turningServed(): Promise<{ url: string; run: string; alone: string; traj: Npz; tendon: Npz; stop: () => Promise<void> }> {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-turning-"));
  for (const d of ["run", "alone"]) {
    fs.mkdirSync(path.join(dir, d));
    fs.copyFileSync(TURNING, path.join(dir, d, "scene.json"));
  }
  try {
    // --no-check: its moving bodies carry no mesh
    execFileSync(BINARY, ["run", path.join(dir, "run", "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // its monitors fired: non-zero, the .isim written
  }
  const own = await startServer([dir]);
  const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  const run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  const alone = list.runs.find((r) => r.path.startsWith("alone/") && r.kind === "scene")?.id ?? "";
  if (!run || !alone) throw new Error(`the turning fixture not listed: ${JSON.stringify(list)}`);
  const isim = path.join(dir, "run", fs.readdirSync(path.join(dir, "run")).find((x) => x.endsWith(".isim"))!);
  return {
    url: own.url,
    run,
    alone,
    traj: new Npz(isim, "trajectory.npz"),
    tendon: new Npz(isim, "tendon.npz"),
    stop: async () => {
      await own.stop();
      fs.rmSync(dir, { recursive: true, force: true });
    },
  };
}

/** A run (or scene) opened at `url` at a frame, waited for until ready and
 *  whole, its error none. */
export async function openRun(page: import("@playwright/test").Page, url: string, id: string, frame = 0): Promise<void> {
  await page.goto(`${url}?run=${encodeURIComponent(id)}&frame=${frame}`);
  await page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
  await page.waitForTimeout(300);
  const err = await page.evaluate("window.__involve.state().error");
  if (err) throw new Error(`${id}: ${String(err)}`);
}

/** Rung AH.9 (1.23.0): the shapes fixture (fixtures/shapes.json): a
 *  car and a counterweight over a fixed sheave under a beam, every body
 *  drawn from the box or cylinder its scene gives it, no mesh file. */
export const SHAPES = path.join(REPO, "ui", "e2e", "fixtures", "shapes.json");

/** The shapes fixture, `edit`ed (a variant: a shape taken off), run into a
 *  temporary root and served: its run and the scene alone, as
 *  turningServed serves the turning fixture. */
export async function shapesServed(edit: (scene: any) => void = () => {}): Promise<{ url: string; run: string; alone: string; scene: any; traj: Npz; stop: () => Promise<void> }> {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shapes-"));
  const scene = JSON.parse(fs.readFileSync(SHAPES, "utf8"));
  edit(scene);
  for (const d of ["run", "alone"]) {
    fs.mkdirSync(path.join(dir, d));
    fs.writeFileSync(path.join(dir, d, "scene.json"), JSON.stringify(scene, null, 2));
  }
  execFileSync(BINARY, ["run", path.join(dir, "run", "scene.json")], { stdio: "ignore" });
  const own = await startServer([dir]);
  const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  const run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  const alone = list.runs.find((r) => r.path.startsWith("alone/") && r.kind === "scene")?.id ?? "";
  if (!run || !alone) throw new Error(`the shapes fixture not listed: ${JSON.stringify(list)}`);
  const isim = path.join(dir, "run", fs.readdirSync(path.join(dir, "run")).find((x) => x.endsWith(".isim"))!);
  return {
    url: own.url,
    run,
    alone,
    scene,
    traj: new Npz(isim, "trajectory.npz"),
    stop: async () => {
      await own.stop();
      fs.rmSync(dir, { recursive: true, force: true });
    },
  };
}

/** Rung AH.6 (1.23.0): the showing fixture (fixtures/showing.json): for
 *  each docs example it names, the display fields laid on its scene, each
 *  under the path of the entry it is laid on ("" the scene itself, "a.b.0"
 *  `a.b[0]`).  The examples stay the docs' own files (a fact in one place):
 *  17-latch's stop's `depth` and `color` (and since rung AN.8 its `draw:
 *  true`, so its blocks stay drawn on its meshed bodies for the specs that
 *  read them; the example as it is shows the default, `exampleServed`) and
 *  its contact's `color`, 20-belt's
 *  belt's `width`, 22-lid's force laws' `size` and `color`. */
export const SHOWING = path.join(REPO, "ui", "e2e", "fixtures", "showing.json");

/** A scene's text with `edit` applied to its parsed form, written back as JSON.
 *  Rung AN.6 (attempt 4): a variant made by string replacement silently became
 *  its source when the migration reformatted the file; an edit through here
 *  throws when it changes nothing, and `edit` itself throws when the value it
 *  replaces is not where it expects it. */
export function editedScene(text: string, edit: (scene: Record<string, any>) => void): string {
  const sc = JSON.parse(text) as Record<string, any>;
  const before = JSON.stringify(sc);
  edit(sc);
  const after = JSON.stringify(sc, null, 1);
  if (JSON.stringify(sc) === before) throw new Error("the scene's edit changed nothing");
  return after;
}

/** A docs example's scene with the showing fixture's fields laid on it. */
export function showingScene(name: string): Record<string, unknown> {
  const patch = JSON.parse(fs.readFileSync(SHOWING, "utf8")) as Record<string, Record<string, Record<string, unknown>>>;
  const edits = patch[name];
  if (!edits) throw new Error(`${name}: not in the showing fixture`);
  const sc = JSON.parse(fs.readFileSync(path.join(REPO, "docs", "examples", name, "scene.json"), "utf8")) as Record<string, unknown>;
  for (const [at, fields] of Object.entries(edits)) {
    let o: any = sc;
    for (const k of at.split(".").filter((x) => x)) o = /^\d+$/.test(k) ? o[Number(k)] : o[k];
    if (!o || typeof o !== "object") throw new Error(`${name}: no entry at ${at}`);
    Object.assign(o, fields);
  }
  return sc;
}

/** Rung AN.8 (2.0.0's item 4): a docs example as it is (no field laid on
 *  it: what a maker opens), or a ladder case's scene (`from` "cases"),
 *  served as `showingServed` serves the showing fixture's. */
export async function exampleServed(name: string, from: "examples" | "cases" = "examples"): Promise<{ url: string; run: string; alone: string; scene: Record<string, any>; stop: () => Promise<void> }> {
  const src = from === "examples" ? path.join(REPO, "docs", "examples", name) : path.join(REPO, "tests", "cases", name);
  return servedScene(name, src, JSON.parse(fs.readFileSync(path.join(src, "scene.json"), "utf8")) as Record<string, any>);
}

/** `scene` with its folder `src`'s other files (its meshes), run by this
 *  binary into a root of its own (`run/NAME` its run, `alone/NAME` its
 *  scene alone) and served. */
async function servedScene(name: string, src: string, scene: Record<string, any>): Promise<{ url: string; run: string; alone: string; scene: Record<string, any>; stop: () => Promise<void> }> {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-example-"));
  for (const d of ["run", "alone"]) {
    const to = path.join(dir, d, name);
    fs.cpSync(src, to, { recursive: true });
    fs.writeFileSync(path.join(to, "scene.json"), JSON.stringify(scene, null, 2));
  }
  try {
    // --no-check: a ladder case's bodies may carry no mesh
    execFileSync(BINARY, ["run", path.join(dir, "run", name, "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // its monitors fired: non-zero, the .isim written
  }
  const own = await startServer([dir]);
  const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  const run = list.runs.find((r) => r.path.startsWith(`run/${name}/`) && r.kind !== "scene")?.id ?? "";
  const alone = list.runs.find((r) => r.path.startsWith(`alone/${name}/`) && r.kind === "scene")?.id ?? "";
  if (!run || !alone) throw new Error(`${name} not listed: ${JSON.stringify(list)}`);
  return {
    url: own.url,
    run,
    alone,
    scene,
    stop: async () => {
      await own.stop();
      fs.rmSync(dir, { recursive: true, force: true });
    },
  };
}

/** A docs example with the showing fixture's fields, run by this binary
 *  into a root of its own (`run/NAME` its run, `alone/NAME` its scene
 *  alone, each with the example's other files: its meshes), served, as
 *  `turningServed`. */
export async function showingServed(name: string): Promise<{ url: string; run: string; alone: string; scene: Record<string, unknown>; traj: Npz; tendon: Npz; stop: () => Promise<void> }> {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-showing-"));
  const scene = showingScene(name);
  for (const d of ["run", "alone"]) {
    const to = path.join(dir, d, name);
    fs.cpSync(path.join(REPO, "docs", "examples", name), to, { recursive: true });
    fs.writeFileSync(path.join(to, "scene.json"), JSON.stringify(scene, null, 2));
  }
  try {
    execFileSync(BINARY, ["run", path.join(dir, "run", name, "scene.json")], { stdio: "ignore" });
  } catch {
    // its monitors fired: non-zero, the .isim written
  }
  const own = await startServer([dir]);
  const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  const run = list.runs.find((r) => r.path.startsWith(`run/${name}/`) && r.kind !== "scene")?.id ?? "";
  const alone = list.runs.find((r) => r.path.startsWith(`alone/${name}/`) && r.kind === "scene")?.id ?? "";
  if (!run || !alone) throw new Error(`the showing fixture's ${name} not listed: ${JSON.stringify(list)}`);
  const rd = path.join(dir, "run", name);
  const isim = path.join(rd, fs.readdirSync(rd).find((x) => x.endsWith(".isim"))!);
  return {
    url: own.url,
    run,
    alone,
    scene,
    traj: new Npz(isim, "trajectory.npz"),
    tendon: new Npz(isim, "tendon.npz"),
    stop: async () => {
      await own.stop();
      fs.rmSync(dir, { recursive: true, force: true });
    },
  };
}
