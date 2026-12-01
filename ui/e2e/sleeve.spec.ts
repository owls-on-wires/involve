// A sleeve drawn from the solve (rung K.8, 1.10.0; ui/src/runner.ts and
// twist.ts): the ladder's bunch (tests/ladders/sleeve_bunch/scene.json,
// read from there: one scene, the ladder's and this suite's) as its run,
// which this binary writes, and as a scene alone.  Three sleeves of four
// twisted segments over three runners on their cores: a rough one and a
// smooth one whose tips retreat, and a rough one fed by its ring's twist.
//
// - Each runner laid at its place: at every frame checked, its drawn place
//   along its guide is the run's runner_z (/api/turns?runners=1) and the
//   drawn place is a vertex of the cord's own polyline (the solver writes
//   its sleeve's line through its runners: runner.rs SleeveEval::apply),
//   which holds the angle the drawing chains from the twists.
// - The tube in sections at the runners, each segment from its node's
//   place to the next's, its fibre at its own twist (the series' angle),
//   its folds where and only where its helix is under its rest length,
//   filling its own span: the bunch drawn where the runners put it.
// - A runner hovered names its cord, node, place, normal force and
//   friction, the frame's own numbers; at 360 px by a tap.
// - The runner_end event's dot at the runner (its place at the frame).
// - A scene alone: every runner where the scene lays it.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/sleeve/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot } from "./support";
import { COLLAR_RADII } from "../src/runner";

const SHOTS = path.join(OUT, "sleeve");
const LADDER = path.join(REPO, "tests", "ladders", "sleeve_bunch", "scene.json");
/** The most a drawn runner may lie off the nearest vertex of its cord's
 *  polyline (m): the polyline is float32 (a 0.5 m scene rounds at about
 *  3e-8 m) and the chain's angles float64; a micrometre is far below any
 *  error a wrong angle or place makes (a runner a degree off its angle on
 *  a 10 mm radius is 1.7e-4 m away).  The test prints the largest met. */
const ON_LINE = 1e-6;
/** The most a drawn place along the axis may differ from runner_z (m):
 *  the core's pose is float32 (its X at 0.2 m rounds at about 1.5e-8 m). */
const ALONG = 1e-7;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { alone: "", run: "", ends: "" };
const scene = JSON.parse(fs.readFileSync(LADDER, "utf8"));
const cords = scene.tendons.cables as { name: string; nodes: { type: string; body: string; point: V3 }[] }[];
/** The run's series as the server answers it. */
let series: { runners: { name: string; z: number[]; normal: number[]; friction: number[] }[]; twists: { name: string; angle: number[]; length: number[] }[] } = { runners: [], twists: [] };
let nodesAnswer: { cables: { name: string; nodes: { type: string; body: string; body_index: number; point: V3; guide?: { axis: V3; point: V3; radius: number; z0: number; z1: number }; z?: number }[] }[]; twists: { name: string; cable_index: number; segment: number; rest_length: number }[] };
let frames = 0;
let events: { t: number; kind: string; where: string; values: Record<string, number | string> }[] = [];

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-sleeve-"));
  for (const d of ["alone", "run"]) fs.mkdirSync(path.join(tmp, d));
  fs.copyFileSync(LADDER, path.join(tmp, "alone", "scene.json"));
  fs.copyFileSync(LADDER, path.join(tmp, "run", "scene.json"));
  try {
    // --no-check: the ladder's cores carry guides and no mesh, which the
    // start checks refuse (rung K.4, examples/README.md)
    execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  expect(fs.readdirSync(path.join(tmp, "run")).some((f) => f.endsWith(".isim")), "the run written").toBe(true);
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string; frames: number }[] };
  const find = (dir: string, alone: boolean): string => list.runs.find((r) => r.path.startsWith(`${dir}/`) && (r.kind === "scene") === alone)?.id ?? "";
  ids.alone = find("alone", true);
  ids.run = find("run", false);
  for (const k of ["alone", "run"] as const) expect(ids[k], `${k}: ${JSON.stringify(list)}`).not.toBe("");
  frames = list.runs.find((r) => r.id === ids.run)!.frames;
  const q = encodeURIComponent(ids.run);
  series = await (await fetch(`${server.url}api/turns?run=${q}&start=0&count=${frames}&twists=1&runners=1`)).json();
  nodesAnswer = await (await fetch(`${server.url}api/nodes?run=${q}&twists=1`)).json();
  // the runner_end case: the bunch's run reaches no track's end, so a copy
  // of its scene whose smooth core's track starts between where its first
  // runner is laid and the least place the run gives it (its series'),
  // the runner stopped there by the end (rung K.3) and the event fired
  const smooth = series.runners.findIndex((x) => x.name.startsWith(`${cords[1]!.name}:1:`));
  const laidZ = cords[1]!.nodes[1]!.point[2];
  const least = Math.min(...series.runners[smooth]!.z);
  expect(least, "the smooth sleeve's first runner slides back").toBeLessThan(laidZ);
  const variant = JSON.parse(JSON.stringify(scene));
  variant.bodies.find((b: { name: string }) => b.name === cords[1]!.nodes[1]!.body).guides[0].z0 = (laidZ + least) / 2;
  fs.mkdirSync(path.join(tmp, "ends"));
  fs.writeFileSync(path.join(tmp, "ends", "scene.json"), JSON.stringify(variant, null, 1));
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "ends", "scene.json"), "--no-check"], { stdio: "ignore" });
  } catch {
    // its monitors fired: non-zero, the .isim written
  }
  const again = (await (await fetch(server.url + "api/runs")).json()) as typeof list;
  ids.ends = again.runs.find((r) => r.path.startsWith("ends/") && r.kind !== "scene")?.id ?? "";
  expect(ids.ends, JSON.stringify(again)).not.toBe("");
  events = ((await (await fetch(`${server.url}api/events?run=${encodeURIComponent(ids.ends)}`)).json()) as { events: typeof events }).events;
  expect(series.runners.length, "the bunch's nine runners").toBe(cords.reduce((a, c) => a + c.nodes.filter((n) => n.type === "runner").length, 0));
  expect(series.runners[0]!.z.length).toBe(frames);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface Runners {
  drawn: { runners: { name: string; cable: number; node: number; place: V3 | null; centre: V3 | null; radius: number | null; colour: string | null }[]; vertices: number };
  info: { name: string; cable_index: number; node: number; z: number; guide: { point: V3; axis: V3; radius: number } }[];
  names: string[] | null;
  error: string | null;
}
interface Tube {
  name: string;
  cable: string;
  axis: [V3, V3] | null;
  u: V3 | null;
  theta: number | null;
  reach: number | null;
  length: number | null;
  rest: number | null;
  slack: number | null;
  folds: { count: number; wavelength: number; amplitude: number; zone: number };
  vertices: number;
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
  runners(): Promise<Runners> {
    return this.ev("window.__involve.runners()");
  }
  async tubes(): Promise<Tube[]> {
    const t = await this.ev<{ drawn: Tube[]; error: string | null }>("window.__involve.twists()");
    expect(t.error, "the twists' series is not refused").toBeNull();
    return t.drawn;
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
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** A body's place in the scene (its `position`, the origin where none). */
const bodyAt = (name: string): V3 => (scene.bodies.find((b: { name: string }) => b.name === name)?.position ?? [0, 0, 0]) as V3;

test("each runner laid at its place, on its cord's own line, and the tube in sections at them, its folds in each segment's own span", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const log: string[] = [];
    let worstLine = 0;
    let worstAlong = 0;
    let foldsSeen = 0;
    const checked = [0, Math.round(frames / 4), Math.round(frames / 2), Math.round((3 * frames) / 4), frames - 1];
    for (const i of checked) {
      await p.seek(i);
      const r = await p.runners();
      expect(r.error, "the runners' series is not refused").toBeNull();
      expect(r.names, "the series names the scene's runners in order").toEqual(r.info.map((x) => x.name));
      const tubes = await p.tubes();
      for (let j = 0; j < cords.length; j++) {
        const pts = await p.ev<number[]>(`window.__involve.cordPoints(${j})`);
        const own = r.drawn.runners.map((d, k) => ({ d, k })).filter((x) => x.d.cable === j);
        for (const { d, k } of own) {
          expect(d.place, `frame ${i}: ${d.name} drawn`).not.toBeNull();
          const g = r.info[k]!.guide;
          // its place along the guide (the core's position plus the
          // guide's point, the axis as the server gives it, unit) is the
          // run's runner_z
          const origin = bodyAt(nodesAnswer.cables[j]!.nodes[d.node]!.body);
          const along = dot(sub(d.place!, [origin[0] + g.point[0], origin[1] + g.point[1], origin[2] + g.point[2]]), g.axis);
          const want = series.runners[k]!.z[i]!;
          worstAlong = Math.max(worstAlong, Math.abs(along - want));
          expect(Math.abs(along - want), `frame ${i}: ${d.name} along its guide ${along} against runner_z ${want}`).toBeLessThanOrEqual(ALONG);
          // and a vertex of its cord's polyline, the solver's own line
          let best = Infinity;
          for (let v = 0; 3 * v + 2 < pts.length; v++) best = Math.min(best, Math.hypot(pts[3 * v]! - d.place![0], pts[3 * v + 1]! - d.place![1], pts[3 * v + 2]! - d.place![2]));
          worstLine = Math.max(worstLine, best);
          expect(best, `frame ${i}: ${d.name} on its cord's line`).toBeLessThanOrEqual(ON_LINE);
        }
        // the cord's tubes, segment by segment, between its nodes' places
        const segs = nodesAnswer.twists.map((t, k) => ({ t, k })).filter((x) => x.t.cable_index === j).sort((a, b) => a.t.segment - b.t.segment);
        const places = [nodesAnswer.cables[j]!.nodes[0]!, ...own.map((x) => x.d.place!), null];
        for (const { t, k } of segs) {
          const d = tubes[k]!;
          expect(d.axis, `frame ${i}: ${d.name} drawn`).not.toBeNull();
          const u = d.u!;
          const ends = [dot(d.axis![0], u), dot(d.axis![1], u)];
          // its first node's place: a runner's, drawn; the core's end at the core
          if (t.segment > 0) expect(Math.abs(ends[0]! - dot(places[t.segment] as V3, u)), `frame ${i}: ${d.name} starts at its runner`).toBeLessThanOrEqual(ALONG);
          if (t.segment + 1 < places.length - 1) expect(Math.abs(ends[1]! - dot(places[t.segment + 1] as V3, u)), `frame ${i}: ${d.name} ends at its runner`).toBeLessThanOrEqual(ALONG);
          // its twist and length the series', its folds exactly where its
          // helix is under its rest length, filling its own span
          const si = series.twists.findIndex((x) => x.name === d.name);
          expect(d.theta).toBe(series.twists[si]!.angle[i]);
          expect(d.length).toBe(series.twists[si]!.length[i]);
          const slack = t.rest_length - series.twists[si]!.length[i]!;
          if (slack > 0) {
            foldsSeen++;
            expect(d.folds.count, `frame ${i}: ${d.name} slack by ${slack} m: folds`).toBeGreaterThan(0);
            expect(Math.abs(d.folds.zone - Math.abs(d.reach!)), `frame ${i}: ${d.name}'s folds fill its span`).toBeLessThanOrEqual(1e-12);
          } else expect(d.folds.count, `frame ${i}: ${d.name} not slack: no folds`).toBe(0);
          if (i === frames - 1) log.push(`${d.name}: span ${(Math.abs(d.reach!) * 1000).toFixed(2)} mm, slack ${(Math.max(slack, 0) * 1000).toFixed(3)} mm, folds ${d.folds.count} of ${(d.folds.amplitude * 1000).toFixed(3)} mm`);
        }
      }
      // the collars: one a runner drawn, each COLLAR_RADII of the tube's radius
      expect(r.drawn.vertices).toBeGreaterThan(0);
      for (const d of r.drawn.runners) expect(d.radius!).toBeCloseTo(COLLAR_RADII * r.info.find((x) => x.name === d.name)!.guide.radius, 12);
    }
    console.log(`runners: the largest off their cord's line ${worstLine.toExponential(2)} m, off runner_z ${worstAlong.toExponential(2)} m over ${checked.length} frames\n${log.join("\n")}`);
    expect(foldsSeen, "the bunch has slack segments to draw").toBeGreaterThan(0);
    await p.shot("sleeve_end");
    await p.seek(Math.round(frames / 2));
    await p.shot("sleeve_mid");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`a runner hovered names its cord, node, place, normal force and friction, the frame's own, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      const i = frames - 1;
      await p.open(ids.run, i);
      const r = await p.runners();
      // the rough sleeve's last runner, nearest its tip
      const k = r.info.findIndex((x) => x.cable_index === 0 && x.node === 3);
      const at = await p.toClient(r.drawn.runners[k]!.centre!);
      if (tap) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(200);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.runner, JSON.stringify(pick)).toBe(k);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      console.log(`${w} px: ${tip.text}`);
      expect(tip.text.startsWith(cords[0]!.name)).toBe(true);
      expect(tip.text).toContain(`runner, node 3, on ${cords[0]!.nodes[3]!.body}'s guide`);
      const num = (re: RegExp): number => Number(re.exec(tip.text)?.[1]);
      const z = series.runners[k]!.z[i]!;
      expect(Math.abs(num(/place z (-?[\d.]+) mm/) - z * 1000), "its place, mm").toBeLessThanOrEqual(0.0006);
      const N = series.runners[k]!.normal[i]!;
      const F = series.runners[k]!.friction[i]!;
      expect(Math.abs(num(/normal force (-?[\d.]+) (?:m?N)/) - (Math.abs(N) < 1 ? N * 1000 : N)) / Math.max(Math.abs(N < 1 ? N * 1000 : N), 1e-9), "its normal force").toBeLessThanOrEqual(5e-3);
      expect(Math.abs(num(/friction (-?[\d.]+) (?:m?N)/) - (Math.abs(F) < 1 ? F * 1000 : F)) / Math.max(Math.abs(F < 1 ? F * 1000 : F), 1e-9), "its friction").toBeLessThanOrEqual(5e-3);
      await p.shot(`hover_${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("the runner_end event's dot sits at the runner, where the solve has put it at the frame shown", async ({ browser }) => {
  const ends = events.filter((e) => e.kind === "runner_end");
  console.log(`the variant's events: ${events.map((e) => `${e.kind} ${e.where} ${JSON.stringify(e.values)}`).join("; ")}`);
  expect(ends.length, "the variant's runner reaches its track's end").toBeGreaterThan(0);
  const endSeries = (await (await fetch(`${server.url}api/turns?run=${encodeURIComponent(ids.ends)}&start=0&count=${frames}&runners=1`)).json()) as typeof series;
  const p = await Page.make(browser);
  try {
    await p.open(ids.ends);
    await p.ev(`window.__involve.togglePanel("controls")`);
    const rows = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    const k = rows.findIndex((t) => t.includes("runner_end"));
    expect(k, JSON.stringify(rows)).toBeGreaterThanOrEqual(0);
    await p.page.locator("#eventList .event-item").nth(k).click();
    await p.page.waitForTimeout(400);
    const marks = (await p.ev<{ drawn: { eventDot: number[] | null } }>("window.__involve.eventMark()")).drawn;
    const r = await p.runners();
    const frame = (await p.ev<{ frame: number }>("window.__involve.state()")).frame;
    const e = ends.find((x) => rows[k]!.includes(String(x.values.runner))) ?? ends[0]!;
    const ri = r.info.findIndex((x) => x.name === e.values.runner);
    expect(ri, `the event's runner ${e.values.runner}`).toBeGreaterThanOrEqual(0);
    const place = r.drawn.runners[ri]!.place!;
    expect(marks.eventDot, "the event's dot").not.toBeNull();
    const off = Math.hypot(marks.eventDot![0]! - place[0], marks.eventDot![1]! - place[1], marks.eventDot![2]! - place[2]);
    console.log(`runner_end at frame ${frame}: ${e.values.runner} at ${place.map((v) => v.toFixed(5)).join(", ")}, the dot ${off.toExponential(2)} m off it`);
    expect(off).toBeLessThanOrEqual(1e-6);
    // and it is where the run puts it: on its track's end
    const g = r.info[ri]!.guide as { z0: number; z1: number; point: V3; axis: V3 };
    const z = endSeries.runners[ri]!.z[frame]!;
    expect(Math.min(Math.abs(z - g.z0), Math.abs(z - g.z1)), `runner_z ${z} at the frame shown`).toBeLessThanOrEqual(1e-6);
    await p.shot("runner_end");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a scene alone: every runner where the scene lays it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.alone);
    const r = await p.runners();
    for (const [k, d] of r.drawn.runners.entries()) {
      const n = cords[r.info[k]!.cable_index]!.nodes[d.node]!;
      const b = bodyAt(n.body);
      const laid: V3 = [b[0] + n.point[0], b[1] + n.point[1], b[2] + n.point[2]];
      expect(Math.hypot(...sub(d.place!, laid)), `${d.name} laid`).toBeLessThanOrEqual(1e-9);
    }
    const tubes = await p.tubes();
    expect(tubes.every((t) => t.axis !== null)).toBe(true);
    await p.shot("alone");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});
