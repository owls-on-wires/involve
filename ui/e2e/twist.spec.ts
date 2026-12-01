// The twisted segment in the viewer (rung J.6, 1.9.0; ui/src/twist.ts): the
// ladder's stroke (tests/ladders/twist_stroke/scene.json, read from there:
// one scene, the ladder's and this suite's) as a scene alone and as its run,
// which this binary writes.  The ring turns 30 rad back against five laid
// turns while the tip slides 0.35 m out, so the sleeve is stowed at the
// first frame (five turns over a 50 mm reach), slack in the middle (its
// helix shorter than its rest length) and stretched at the last.
//
// - The tube at home, mid stroke and extended: its axis between the tie
//   points' places, its twist and length the run's own series
//   (/api/turns?twists=1) number for number, its fibre's turn read back off
//   the drawn points against that twist (the pitch 2 pi S / theta), its
//   wall at the twist's radius (its folds' crests over it where slack), its
//   pixels lit.
// - Folds only on the slack window: at every frame of the run, folds drawn
//   exactly where the series' helix length is under the rest length, sized
//   by that slack; the run's twist_slack event (one a spell) opens it.
// - The colour rules: a run by its stretch (the slack colour in the window,
//   the theme's ramp at (s - 1) / (top - 1) outside it), in both themes; a
//   scene alone and "colour cables by: scene" in its cord's colour (the
//   route's grey without one, its own with one).
// - The hover: the tube named by its cord, its stretch or its slack and its
//   twist, at home, mid and extended, and at 360 px by a tap.
//
// Screenshots, in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/twist/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot } from "./support";
import { MIN_DELTA_E, PALETTES, deltaE, rgbToHex } from "../src/theme";
import { STRETCH_TOP, fibreTurn, rampAt, type V3 } from "../src/twist";

const SHOTS = path.join(OUT, "twist");
const LADDER = path.join(REPO, "tests", "ladders", "twist_stroke", "scene.json");
/** A pixel brighter than this (0..255, its brightest channel) is not the
 *  background (spring.spec.ts's measure). */
const LIT = 24;
/** The fewest pixels the fibres must change in a close up for their
 *  contrast to be measured (eight fibres across a tube filling most of the
 *  view: thousands are met; see the test's print). */
const MIN_FIBRE_PIXELS = 500;
/** The colour the suite's coloured copy gives the cord. */
const OWN = "#3366ff";
const TAU = 2 * Math.PI;
/** The most the drawn fibre's turn may differ from -theta (rad): the tie
 *  points' offset is the poses' float32 rounding (holdsFrame). */
const OFF_BOUND = 1e-5;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { alone: "", coloured: "", run: "" };
const scene = JSON.parse(fs.readFileSync(LADDER, "utf8"));
const cord = scene.tendons.cables[0];
const twist = cord.nodes[0].twist as { radius: number; turns: number };
const S0 = scene.bodies[1].position[2] + cord.nodes[1].point[2] - cord.nodes[0].point[2];
const tipTable = scene.drives[1].angle as [number, number][];
/** The run's series, as the server answers it, and the rest length. */
let series: { angle: number[]; length: number[] } = { angle: [], length: [] };
let rest = 0;
let frames = 0;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-twist-"));
  for (const d of ["alone", "coloured", "run"]) fs.mkdirSync(path.join(tmp, d));
  fs.copyFileSync(LADDER, path.join(tmp, "alone", "scene.json"));
  fs.copyFileSync(LADDER, path.join(tmp, "run", "scene.json"));
  const coloured = JSON.parse(JSON.stringify(scene));
  coloured.tendons.cables[0].color = OWN;
  fs.writeFileSync(path.join(tmp, "coloured", "scene.json"), JSON.stringify(coloured, null, 1));
  execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json")], { stdio: "ignore" });
  expect(fs.existsSync(path.join(tmp, "run", "run.isim")), "run.isim").toBe(true);
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string; frames: number }[] };
  const find = (dir: string, scene: boolean): string => list.runs.find((r) => r.path.startsWith(`${dir}/`) && (r.kind === "scene") === scene)?.id ?? "";
  ids.alone = find("alone", true);
  ids.coloured = find("coloured", true);
  ids.run = find("run", false);
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  const nodes = (await (await fetch(`${server.url}api/nodes?run=${encodeURIComponent(ids.run)}&twists=1`)).json()) as { twists: { rest_length: number }[] };
  rest = nodes.twists[0]!.rest_length;
  frames = list.runs.find((r) => r.id === ids.run)!.frames;
  const turns = (await (await fetch(`${server.url}api/turns?run=${encodeURIComponent(ids.run)}&start=0&count=${frames}&twists=1`)).json()) as { twists: { angle: number[]; length: number[] }[] };
  series = { angle: turns.twists[0]!.angle, length: turns.twists[0]!.length };
  expect(series.angle.length).toBe(frames);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface Drawn {
  name: string;
  cable: string;
  axis: [V3, V3] | null;
  centre: V3 | null;
  u: V3 | null;
  radius: number;
  theta: number | null;
  turn: number | null;
  reach: number | null;
  length: number | null;
  rest: number | null;
  stretch: number | null;
  slack: number | null;
  pitch: number | null;
  folds: { count: number; wavelength: number; amplitude: number; zone: number };
  colour: string | null;
  source: string | null;
  fibres: string | null;
  fibre: number[];
  vertices: number;
  meshRadius: number;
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
  async open(id: string): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}`);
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
  async seek(i: number, settle = 300): Promise<void> {
    await this.ev(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(settle);
  }
  async drawn(): Promise<Drawn> {
    const t = await this.ev<{ drawn: Drawn[]; info: unknown[]; error: string | null }>("window.__involve.twists()");
    expect(t.error, "the twists' series is not refused").toBeNull();
    expect(t.info.length).toBe(1);
    return t.drawn[0]!;
  }
  toClient(p: V3): Promise<{ x: number; y: number }> {
    return this.ev(`window.__involve.toClient(${p[0]}, ${p[1]}, ${p[2]})`);
  }
  /** The brightest channel over a 5 x 5 patch of the canvas round a client point. */
  async lit(x: number, y: number): Promise<number> {
    return this.page.evaluate(
      ([x, y]) => {
        const c = document.querySelector("#view canvas") as HTMLCanvasElement;
        const r = c.getBoundingClientRect();
        const k = c.width / r.width;
        const o = document.createElement("canvas");
        o.width = c.width;
        o.height = c.height;
        const g = o.getContext("2d")!;
        g.drawImage(c, 0, 0);
        const d = g.getImageData(Math.round((x - r.left) * k) - 2, Math.round((y - r.top) * k) - 2, 5, 5).data;
        let m = 0;
        for (let i = 0; i < d.length; i += 4) m = Math.max(m, d[i]!, d[i + 1]!, d[i + 2]!);
        return m;
      },
      [x, y] as const,
    );
  }
  /** The tube's axis a fraction `t` along it from the first node, on screen. */
  async onAxis(t: number): Promise<{ x: number; y: number }> {
    const a = (await this.drawn()).axis!;
    return this.toClient([0, 1, 2].map((i) => a[0][i]! + t * (a[1][i]! - a[0][i]!)) as V3);
  }
  /** The pointer on the tube's axis a fraction `t` along it; the tooltip. */
  async hover(t = 0.5, tap = false): Promise<{ hidden: boolean; text: string }> {
    const at = await this.onAxis(t);
    if (tap) await this.page.touchscreen.tap(at.x, at.y);
    else await this.page.mouse.move(at.x, at.y);
    await this.page.waitForTimeout(150);
    return this.ev("window.__involve.tooltip()");
  }
  /** The pixels the fibres change: the canvas read with the fibres drawn
   *  and again with them hidden (window.__involve.twistFibres), each pixel
   *  that differs as its two colours (0..255): the fibre as drawn and the
   *  wall drawn beneath it. */
  async fibrePixels(): Promise<{ on: [number, number, number]; off: [number, number, number] }[]> {
    const grab = (): Promise<void> =>
      this.page.evaluate(() => {
        const c = document.querySelector("#view canvas") as HTMLCanvasElement;
        const o = document.createElement("canvas");
        o.width = c.width;
        o.height = c.height;
        const g = o.getContext("2d")!;
        g.drawImage(c, 0, 0);
        const w = window as unknown as { __grabs?: Uint8ClampedArray[] };
        (w.__grabs ??= []).push(g.getImageData(0, 0, o.width, o.height).data);
      });
    await this.ev("window.__grabs = []");
    await this.ev("window.__involve.twistFibres(true)");
    await this.page.waitForTimeout(200);
    await grab();
    await this.ev("window.__involve.twistFibres(false)");
    await this.page.waitForTimeout(200);
    await grab();
    await this.ev("window.__involve.twistFibres(true)");
    await this.page.waitForTimeout(200);
    return this.page.evaluate(() => {
      const [a, b] = (window as unknown as { __grabs: Uint8ClampedArray[] }).__grabs;
      const out: { on: [number, number, number]; off: [number, number, number] }[] = [];
      for (let i = 0; i < a!.length; i += 4) {
        if (a![i] !== b![i] || a![i + 1] !== b![i + 1] || a![i + 2] !== b![i + 2]) out.push({ on: [a![i]!, a![i + 1]!, a![i + 2]!], off: [b![i]!, b![i + 1]!, b![i + 2]!] });
      }
      return out;
    });
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** The tip's travel at a time, from its table (linear between rows). */
const travel = (t: number): number => {
  for (let k = 1; k < tipTable.length; k++) {
    const [t0, v0] = tipTable[k - 1]!;
    const [t1, v1] = tipTable[k]!;
    if (t <= t1) return v0 + ((v1 - v0) * (t - t0)) / (t1 - t0);
  }
  return tipTable[tipTable.length - 1]![1];
};

/** The frame shown's tube against the run's series at frame i: its twist
 *  and length the file's, its fibre's turn read back off its drawn points
 *  (the pitch), its reach the tables', its wall at the radius. */
async function holdsFrame(p: Page, i: number, t: number, what: string): Promise<Drawn> {
  const d = await p.drawn();
  expect(d.axis, `${what}: drawn`).not.toBeNull();
  expect(d.theta, `${what}: the twist is the series'`).toBe(series.angle[i]);
  expect(d.length, `${what}: the length is the series'`).toBe(series.length[i]);
  expect(Math.abs(d.reach! - (S0 + travel(t))), `${what}: the reach ${d.reach} from the tables`).toBeLessThan(1e-6);
  // the fibre turns back by the twist (twist.rs's helix: -theta + off).
  // off is the tie points' angular offset, which the run's geometry makes
  // a whole number of turns: what is left is the poses' rounding (IVF1's
  // float32 quaternions and positions, 2^-24 relative; met as 7.2e-8 rad
  // at the stroke's end, the ring 30 rad round); OFF_BOUND holds it with
  // room
  expect(Math.abs(d.turn! + d.theta!), `${what}: turn ${d.turn} against -theta ${-d.theta!}`).toBeLessThan(OFF_BOUND);
  const read = fibreTurn(d.fibre, d.centre!, d.u!);
  expect(Math.abs(read - d.turn!), `${what}: the drawn fibre turns ${read} rad, the twist ${-d.theta!}`).toBeLessThan(1e-4);
  const pitch = (TAU * Math.abs(d.reach!)) / Math.abs(read);
  const want = (TAU * Math.abs(d.reach!)) / Math.abs(series.angle[i]!);
  expect(Math.abs(pitch - want) / want, `${what}: pitch ${pitch} m read back, ${want} m from the series`).toBeLessThan(1e-4);
  expect(Math.abs(d.pitch! - (TAU * Math.abs(d.reach!)) / Math.abs(d.turn!)) / d.pitch!, `${what}: the pitch is the reach over the drawn turns`).toBeLessThan(1e-12);
  // the wall: at the radius, or over the folds' crests where slack (the
  // rings are sampled, so a crest is reached within a sixteenth of a fold)
  const top = twist.radius + d.folds.amplitude;
  expect(d.meshRadius, `${what}: the wall's largest radius`).toBeLessThanOrEqual(top * (1 + 1e-6));
  expect(d.meshRadius).toBeGreaterThan(d.folds.count ? twist.radius + 0.9 * d.folds.amplitude : twist.radius * (1 - 1e-6));
  // its middle lit
  const m = await p.onAxis(0.5);
  expect(await p.lit(m.x, m.y), `${what}: the tube's middle is drawn`).toBeGreaterThan(LIT);
  return d;
}

test("a scene alone: the sleeve laid at its turns, in its cord's colour, named under the pointer", async ({ browser }) => {
  for (const theme of ["dark", "light"] as const) {
    const pal = PALETTES[theme];
    const p = await Page.make(browser, { colorScheme: theme });
    await p.open(ids.alone);
    const d = await p.drawn();
    expect(d.axis).not.toBeNull();
    expect(Math.abs(d.theta! - TAU * twist.turns)).toBeLessThan(1e-12);
    expect(Math.abs(d.reach! - S0)).toBeLessThan(1e-9);
    expect(Math.abs(d.length! - Math.hypot(S0, twist.radius * TAU * twist.turns))).toBeLessThan(1e-12);
    expect(Math.abs(d.stretch! - (1 + cord.pretension / cord.EA)), "laid at its pretension's stretch").toBeLessThan(1e-9);
    expect(d.folds.count).toBe(0);
    expect(d.colour, `${theme}: a scene alone in the route's grey`).toBe(pal.route);
    expect(d.source).toBe("route");
    const read = fibreTurn(d.fibre, d.centre!, d.u!);
    expect(Math.abs(read + TAU * twist.turns), `the stowed fibre turns ${read}`).toBeLessThan(1e-4);
    const tip = await p.hover(0.5);
    expect(tip.hidden).toBe(false);
    expect(tip.text).toContain(cord.name);
    expect(tip.text).toContain("twisted segment 0, Ring to Tip");
    expect(tip.text).toMatch(/stretch 1\.06: length/);
    expect(tip.text).toMatch(/twist 5 turns \(31\.4 rad\), pitch/);
    expect(tip.text).toContain("the route's grey");
    if (theme === "dark") await p.shot("alone-hover");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
    // with a colour of its own: drawn in it
    const c = await Page.make(browser, { colorScheme: theme });
    await c.open(ids.coloured);
    const dc = await c.drawn();
    expect(dc.colour, `${theme}: its own colour`).toBe(OWN);
    expect(dc.source).toBe("scene");
    expect((await c.hover(0.5)).text).toContain(`colour ${OWN} from the scene`);
    expect(c.errors, c.errors.join("\n")).toEqual([]);
    await c.close();
  }
});

test("the run: the tube at home, mid stroke and extended, its pitch read back against the twist, named under the pointer", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.run);
  const rate = scene.scenario.output_rate as number;
  const mid = Math.round(frames / 2);
  const at = [
    { i: 0, name: "home" },
    { i: mid, name: "mid" },
    { i: frames - 1, name: "extended" },
  ];
  const log: string[] = [];
  for (const { i, name } of at) {
    await p.seek(i);
    const d = await holdsFrame(p, i, i / rate, name);
    const tip = await p.hover(0.5);
    expect(tip.hidden, `${name}: hovered`).toBe(false);
    expect(tip.text).toContain(cord.name);
    expect(tip.text).toContain("Ring to Tip");
    expect(tip.text).toMatch(new RegExp(`twist ${Number((series.angle[i]! / TAU).toPrecision(3))} turns`));
    if (series.length[i]! < rest) expect(tip.text, `${name}: slack`).toMatch(/slack by .*drawn as folds over its span/);
    else expect(tip.text, `${name}: its stretch`).toContain(`stretch ${Number((series.length[i]! / rest).toPrecision(4))}: length`);
    log.push(`${name} (frame ${i}): turn + theta ${(d.turn! + d.theta!).toExponential(2)} rad, theta ${d.theta!.toFixed(4)} rad, reach ${(d.reach! * 1000).toFixed(1)} mm, pitch ${(d.pitch! * 1000).toFixed(2)} mm, stretch ${d.stretch!.toFixed(4)}, folds ${d.folds.count} of ${(d.folds.amplitude * 1000).toFixed(2)} mm (slack ${(d.slack! * 1000).toFixed(2)} mm), colour ${d.colour}`);
    await p.page.mouse.move(5, 5);
    await p.page.waitForTimeout(100);
    await p.shot(`run-${name}`);
  }
  // then each close up, from the side and a little above, the tube filling
  // the view (the camera moved: after the checks above, which read the
  // home view)
  for (const { i, name } of at) {
    await p.seek(i);
    const a = (await p.drawn()).axis!;
    const midAxis = [0, 1, 2].map((k) => (a[0][k]! + a[1][k]!) / 2) as V3;
    const L = Math.max(Math.hypot(a[1][0] - a[0][0], a[1][1] - a[0][1], a[1][2] - a[0][2]), 0.06) * 1.2;
    await p.ev(`window.__involve.lookFrom([${midAxis[0] + 0.5 * L}, ${midAxis[1] - L}, ${midAxis[2] + 0.35 * L}], [${midAxis.join(", ")}])`);
    await p.page.waitForTimeout(150);
    const m = await p.onAxis(0.5);
    expect(await p.lit(m.x, m.y), `${name} close up: the tube's middle is drawn`).toBeGreaterThan(LIT);
    await p.shot(`run-${name}-close`);
  }
  console.log(log.join("\n"));
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("folds only on the slack window, sized by the slack; the run's twist_slack event opens it", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.run);
  const window: number[] = [];
  for (let i = 0; i < frames; i++) {
    await p.seek(i, 20);
    const d = await p.drawn();
    const slack = rest - series.length[i]!;
    if (slack > 0) {
      window.push(i);
      expect(d.folds.count, `frame ${i}: slack ${slack} m drawn as folds`).toBeGreaterThan(0);
      expect(Math.abs(d.slack! - slack), `frame ${i}: the slack`).toBeLessThan(1e-15);
      expect(d.folds.zone, `frame ${i}: the folds within the reach`).toBeLessThanOrEqual(Math.abs(d.reach!) + 1e-12);
    } else {
      expect(d.folds.count, `frame ${i}: no slack, no fold`).toBe(0);
      expect(d.slack).toBe(0);
    }
  }
  expect(window.length, "the stroke is slack mid way").toBeGreaterThan(0);
  // one spell: the window is contiguous
  expect(window[window.length - 1]! - window[0]! + 1).toBe(window.length);
  // the run's own events at its edges: twist_slack opens the spell within
  // a frame of the first slack frame
  const ev = (await (await fetch(`${server.url}api/events?run=${encodeURIComponent(ids.run)}&cords=1`)).json()) as { events: { t: number; kind: string }[] };
  const slackEvents = ev.events.filter((e) => e.kind === "twist_slack");
  expect(slackEvents.length, JSON.stringify(ev.events)).toBe(1);
  const dt = 1 / (scene.scenario.output_rate as number);
  const t0 = window[0]! * dt;
  expect(Math.abs(slackEvents[0]!.t - t0), `twist_slack at ${slackEvents[0]!.t} s, the first slack frame at ${t0} s`).toBeLessThanOrEqual(dt + 1e-9);
  console.log(`slack window: frames ${window[0]} to ${window[window.length - 1]} (${(window[0]! * dt).toFixed(2)} s to ${(window[window.length - 1]! * dt).toFixed(2)} s); twist_slack at ${slackEvents[0]!.t} s`);
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("the colour rules in a run: by its stretch in both themes, by the scene's colours when the View says so", async ({ browser }) => {
  const taut = frames - 1;
  const slack = Math.round(frames / 2);
  expect(series.length[slack]! < rest && series.length[taut]! > rest, "the frames chosen are slack and taut").toBe(true);
  for (const theme of ["dark", "light"] as const) {
    const pal = PALETTES[theme];
    const p = await Page.make(browser, { colorScheme: theme });
    await p.open(ids.run);
    await p.seek(taut);
    const s = series.length[taut]! / rest;
    const d = await p.drawn();
    expect(d.source).toBe("stretch");
    expect(d.colour, `${theme}: stretch ${s} on the ramp`).toBe(rampAt(pal.ramp, (s - 1) / (STRETCH_TOP - 1)));
    expect(d.fibres).not.toBe(d.colour);
    expect((await p.hover(0.5)).text).toContain(`the ramp's top at ${STRETCH_TOP}`);
    await p.seek(slack);
    const ds = await p.drawn();
    expect(ds.colour, `${theme}: slack`).toBe(pal.slack);
    expect((await p.hover(0.5)).text).toContain("coloured by its stretch: slack");
    if (theme === "light") {
      await p.page.mouse.move(5, 5);
      await p.shot("run-mid-light");
    }
    // the View's "colour cables by: scene": its cord's colour, here none
    await p.ev(`window.__involve.setCableColouring("scene")`);
    await p.page.waitForTimeout(150);
    expect((await p.drawn()).colour, `${theme}: by the scene`).toBe(pal.route);
    await p.ev(`window.__involve.setCableColouring("tension")`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  }
});

test("the fibres as drawn stand off the wall as drawn, at home, mid stroke and extended, in both themes", async ({ browser }) => {
  // the verifier of attempt 1 found the dark theme's slack fibres lost on
  // the lit wall: the unit guard compared them with the wall's unlit
  // colour.  Here the drawn pixels themselves: every pixel the fibres
  // change (the canvas with them less the canvas without), the fibre's
  // colour against the wall's beneath it, CIEDE2000.  Edge pixels the
  // line only partly covers (antialiasing) change by less, so the measure
  // is the median of the changed pixels, held to MIN_DELTA_E.
  const mid = Math.round(frames / 2);
  const log: string[] = [];
  for (const theme of ["dark", "light"] as const) {
    const p = await Page.make(browser, { colorScheme: theme });
    await p.open(ids.run);
    for (const { i, name } of [
      { i: 0, name: "home" },
      { i: mid, name: "mid" },
      { i: frames - 1, name: "extended" },
    ]) {
      await p.seek(i);
      const a = (await p.drawn()).axis!;
      const midAxis = [0, 1, 2].map((k) => (a[0][k]! + a[1][k]!) / 2) as V3;
      const L = Math.max(Math.hypot(a[1][0] - a[0][0], a[1][1] - a[0][1], a[1][2] - a[0][2]), 0.06) * 1.2;
      await p.ev(`window.__involve.lookFrom([${midAxis[0] + 0.5 * L}, ${midAxis[1] - L}, ${midAxis[2] + 0.35 * L}], [${midAxis.join(", ")}])`);
      await p.page.mouse.move(5, 5);
      const px = await p.fibrePixels();
      const d = px.map((q) => deltaE(rgbToHex(q.on.map((v) => v / 255) as [number, number, number]), rgbToHex(q.off.map((v) => v / 255) as [number, number, number]))).sort((x, y) => x - y);
      const median = d[Math.floor(d.length / 2)] ?? 0;
      const share = d.filter((x) => x >= MIN_DELTA_E).length / Math.max(d.length, 1);
      log.push(`${theme} ${name} (frame ${i}): fibres ${(await p.drawn()).fibres} on ${(await p.drawn()).colour}, ${d.length} pixels changed, ΔE median ${median.toFixed(1)}, ${(100 * share).toFixed(0)} % at least ${MIN_DELTA_E}`);
      expect(d.length, `${theme} ${name}: the fibres change pixels`).toBeGreaterThan(MIN_FIBRE_PIXELS);
      expect(median, `${theme} ${name}: the fibres' median ΔE off the wall drawn beneath`).toBeGreaterThanOrEqual(MIN_DELTA_E);
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  }
  console.log(log.join("\n"));
});

test("at 360 px wide the tube is drawn and a tap names it", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  await p.open(ids.run);
  const mid = Math.round(frames / 2);
  await p.seek(mid);
  const d = await holdsFrame(p, mid, mid / (scene.scenario.output_rate as number), "360 px mid");
  expect(d.folds.count).toBeGreaterThan(0);
  const tip = await p.hover(0.5, true);
  expect(tip.hidden).toBe(false);
  expect(tip.text).toContain(cord.name);
  expect(tip.text).toMatch(/slack by/);
  await p.shot("run-mid-360");
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("the view does not move when the twisted tubes load", async ({ browser }) => {
  const place = async (twists: boolean): Promise<{ cam: any; drawn: number }> => {
    const p = await Page.make(browser);
    if (!twists) {
      // the same server, its answer without the twists: the app as it would
      // be before they loaded
      await p.page.route("**/api/nodes?*", (r) => r.continue({ url: r.request().url().replace("&twists=1", "") }));
    }
    await p.open(ids.run);
    const cam = await p.ev("window.__involve.camera()");
    const t = await p.ev<{ drawn: Drawn[] }>("window.__involve.twists()");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
    return { cam, drawn: t.drawn.filter((d) => d.axis !== null).length };
  };
  const without = await place(false);
  const withTwists = await place(true);
  expect(without.drawn).toBe(0);
  expect(withTwists.drawn).toBe(1);
  expect(withTwists.cam.position).toEqual(without.cam.position);
  expect(withTwists.cam.target).toEqual(without.cam.target);
});

test("a server that refuses twists: the cord drawn through its points, no tube, the refusal said", async ({ browser }) => {
  for (const where of ["nodes", "turns"] as const) {
    const p = await Page.make(browser);
    const warnings: string[] = [];
    p.page.on("console", (m) => {
      if (m.type() === "warning") warnings.push(m.text());
    });
    let refused = 0;
    await p.page.route(`**/api/${where}?*`, (r) => {
      if (!r.request().url().includes("twists=1")) return r.continue();
      refused++;
      return r.fulfill({ status: 422, contentType: "application/json", body: JSON.stringify({ detail: [{ type: "extra", loc: ["query", "twists"] }] }) });
    });
    await p.open(ids.run);
    expect(refused, `${where}: refused`).toBeGreaterThan(0);
    const t = await p.ev<{ drawn: Drawn[]; error: string | null }>("window.__involve.twists()");
    expect(t.drawn.filter((d) => d.axis !== null).length, `${where}: no tube`).toBe(0);
    if (where === "turns") expect(t.error, "the series' refusal kept").not.toBeNull();
    expect(warnings.some((w) => /twists refused/.test(w)), `${where}: said: ${warnings.join(" | ")}`).toBe(true);
    const ropes = await p.ev<any[]>("window.__involve.ropes()");
    expect(ropes.filter((r) => r !== null).length, `${where}: the cord drawn`).toBe(1);
    expect(p.errors.filter((e) => !/422/.test(e)), p.errors.join("\n")).toEqual([]);
    await p.close();
  }
});
