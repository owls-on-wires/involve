// A pin and a slot drawn (rung W.7, 1.13.0; ui/src/pin.ts): the ladder's
// four-bar (tests/ladders/fourbar/scene.json, read from there: one scene,
// the ladder's and this suite's) as its run, which this binary writes, and
// as a scene alone; the ladder's crank and slider with its pin made a slot
// (W.4's variant, crates/viewer/tests/pins.rs' `slotted`); and the
// parallelogram driven through its flat pose (outputs.rs'
// `a_change_point_is_one_loop_singular_row`) for its loop_singular event.
//
// - Each pin laid at every checked frame: its centre where the run's own
//   pose (trajectory.npz's X and Q, read here, not the app's) puts
//   `point_a` of `body_a`, its axis `axis` turned by body_a, and `point_b`
//   of `body_b` placed by its own pose inside the drawn pin (the loop
//   closed to the solve's tolerance, far inside the drawing).
// - Hovered (1400 x 900) and tapped (360 x 740): named with what it joins,
//   the reaction's magnitude on body_a and its two components along their
//   normals, the run's own `pin_reaction` (tendon.npz's) at the frame.
// - The slot: its line laid on body_b by the run's pose, the riding point
//   on it at every checked frame, and its reaction named.
// - loop_singular: its row's sentence, and its dot at the pin's joined
//   point at the frame shown; the sentence wrapped inside its row at 1400
//   x 860 and 360 x 740, with a pin named 40 characters long too.
// - A scene alone: the pin where the scene lays it.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/pin/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, TURNING, eventRowOverflow, openRun, parallelogramThrough, quatRotate, slottedCrank, startServer, type Server, shoot, turningServed } from "./support";

const SHOTS = path.join(OUT, "pin");
const FOURBAR = path.join(REPO, "tests", "ladders", "fourbar", "scene.json");
/** The most a drawn point may lie off where the run's pose puts it (m):
 *  the frames are float32 (a pose at 0.06 m rounds at about 4e-9 m, a
 *  quaternion's component at 6e-8, which moves a 50 mm arm by 3e-9 m); a
 *  micrometre is far below what a wrong transform makes (a point taken
 *  about the body's origin instead of its centre of mass is millimetres
 *  off, coupling.spec's ON_POSE).  The test prints the largest met. */
const ON_POSE = 1e-6;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { alone: "", run: "", slot: "", singular: "", long: "" };
/** A pin's name of 40 characters (attempt 3's verifier: the event row's
 *  sentence grows with the scene's names, so no fixed shortening fits). */
const LONG_PIN = "coupler_to_rocker_pin_at_the_far_end_xyz";
const scene = JSON.parse(fs.readFileSync(FOURBAR, "utf8"));
let frames = 0;
/** Each run's frames, by its id (`/api/runs`). */
const framesOf: Record<string, number> = {};
/** The four-bar's middle (its links span x 0 to 60 mm, z 0 to 50 mm; the
 *  ladder's frame holds a far anchor at y 0.5 m). */
const MECH: V3 = [0.035, 0, 0.025];

/** The slotted crank and the parallelogram through its flat pose, the
 *  suite's own (support.ts). */
const slotted = slottedCrank;
const through = parallelogramThrough;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-pin-"));
  for (const d of ["alone", "run", "slot", "singular", "long"]) fs.mkdirSync(path.join(tmp, d));
  fs.copyFileSync(FOURBAR, path.join(tmp, "alone", "scene.json"));
  fs.copyFileSync(FOURBAR, path.join(tmp, "run", "scene.json"));
  fs.writeFileSync(path.join(tmp, "slot", "scene.json"), slotted());
  fs.writeFileSync(path.join(tmp, "singular", "scene.json"), through());
  fs.writeFileSync(path.join(tmp, "long", "scene.json"), through(LONG_PIN));
  for (const d of ["run", "slot", "singular", "long"]) {
    try {
      // --no-check: the ladder's links carry no mesh, which the start
      // checks refuse for a moving body (examples/README.md)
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
  ids.slot = find("slot", false);
  ids.singular = find("singular", false);
  ids.long = find("long", false);
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  for (const r of list.runs) framesOf[r.id] = r.frames;
  frames = framesOf[ids.run]!;
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface Drawn {
  pins: { name: string; kind: string; centre: V3 | null; axis: V3 | null; radius: number; length: number; line: [V3, V3] | null; walls: [V3, V3][] | null; pointB: V3 | null; colour: string | null }[];
  mark: { index: number; colour: string; opacity: number; radius: number; chosen: string; centre: V3 } | null;
  info: { kind: string; name: string; body_a: string; body_a_index: number; point_a: V3; body_b: string; body_b_index: number; point_b: V3 | null; line_point: V3 | null; line_dir: V3 | null; axis: V3 }[];
  series: { kind: string; name: string; normals: V3[] }[] | null;
  error: string | null;
  frame: number[][] | null;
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
  /** The camera on the mechanism: looking at `at` from `d` metres. */
  async look(at: V3, d: number): Promise<void> {
    await this.ev(`window.__involve.focus(${at[0]}, ${at[1]}, ${at[2]}, ${d})`);
    await this.page.waitForTimeout(150);
  }
  pins(): Promise<Drawn> {
    return this.ev("window.__involve.pins()");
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
const unit = (a: V3): V3 => {
  const l = Math.hypot(...a);
  return [a[0] / l, a[1] / l, a[2] / l];
};

/** The run's files, from its .isim. */
function files(dir: string): { traj: Npz; tendon: Npz } {
  const f = path.join(tmp, dir, fs.readdirSync(path.join(tmp, dir)).find((x) => x.endsWith(".isim"))!);
  return { traj: new Npz(f, "trajectory.npz"), tendon: new Npz(f, "tendon.npz") };
}

/** A body's pose at a frame, from trajectory.npz (read here, not the
 *  app's): a body-frame point placed (X + R(Q) (p - com)) and a direction
 *  turned. */
async function poses(dir: string, id: string): Promise<{ point: (f: number, b: number, p: V3) => V3; dir: (f: number, b: number, v: V3) => V3 }> {
  const { traj } = files(dir);
  const X = traj.num("X");
  const Q = traj.num("Q");
  const B = traj.get("X").shape[1]!;
  const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(id)}&chain=1`)).json()) as { bodies: { com: V3 | null }[] };
  const q = (f: number, b: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
  return {
    point: (f, b, p) => add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(q(f, b), sub(p, run.bodies[b]!.com ?? [0, 0, 0])) as V3),
    dir: (f, b, v) => quatRotate(q(f, b), v) as V3,
  };
}

test("each pin laid at its body_a's point by the run's pose, along its axis, point_b of body_b inside it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    await p.look(MECH, 0.15);
    const pose = await poses("run", ids.run);
    const first = await p.pins();
    expect(first.error, "the pins' series is not refused").toBeNull();
    expect(first.series?.map((s) => s.name)).toEqual(scene.tendons.pins.map((x: { name: string }) => x.name));
    expect(first.pins.map((x) => [x.kind, x.name])).toEqual(scene.tendons.pins.map((x: { name: string }) => ["pin", x.name]));
    let worst = 0;
    let gap = 0;
    for (const i of [0, Math.round(frames / 4), Math.round(frames / 2), Math.round((3 * frames) / 4), frames - 1]) {
      await p.seek(i);
      const d = await p.pins();
      d.pins.forEach((x, k) => {
        const info = d.info[k]!;
        const want = pose.point(i, info.body_a_index, info.point_a);
        const off = dist(x.centre!, want);
        worst = Math.max(worst, off);
        expect(off, `${x.name} at frame ${i}: its centre on body_a's point`).toBeLessThanOrEqual(ON_POSE);
        const axis = unit(pose.dir(i, info.body_a_index, info.axis));
        expect(dist(x.axis!, axis), `${x.name} at frame ${i}: its axis body_a's`).toBeLessThanOrEqual(ON_POSE);
        // point_b, by body_b's own pose, inside the drawn pin
        const b = pose.point(i, info.body_b_index, info.point_b!);
        expect(dist(x.pointB!, b), `${x.name} at frame ${i}: point_b as the app places it`).toBeLessThanOrEqual(ON_POSE);
        gap = Math.max(gap, dist(b, want));
        expect(dist(b, want), `${x.name} at frame ${i}: the loop closed inside the drawn pin`).toBeLessThan(x.radius);
      });
      await p.shot(`fourbar-frame-${i}`);
    }
    console.log(`the largest drawn point off the run's pose ${worst.toExponential(2)} m; the largest gap from point_b ${gap.toExponential(2)} m, inside a pin drawn ${(first.pins[0]!.radius * 1000).toFixed(3)} mm in radius`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`a pin hovered names what it joins, its reaction's magnitude and its components at the frame, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      const i = Math.round(frames / 2);
      await p.open(ids.run, i);
      await p.look(MECH, w < 600 ? 0.3 : 0.15);
      const d = await p.pins();
      const at = await p.toClient(d.pins[0]!.centre!);
      if (tap) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(250);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.pin, JSON.stringify(pick)).toBe(0);
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      console.log(`${w} px: ${tip.text}`);
      const sp = scene.tendons.pins[0];
      expect(tip.text.startsWith(sp.name)).toBe(true);
      expect(tip.text).toContain(`pin, ${sp.body_a} to ${sp.body_b}, about (0 -1 0) in ${sp.body_a}'s frame`);
      // the reaction: the run's own numbers at the frame (tendon.npz)
      const { tendon } = files("run");
      const R = tendon.num("pin_reaction");
      const c: [number, number] = [R[i * 2]!, R[i * 2 + 1]!];
      const now = (await p.pins()).frame![0]!;
      expect(now, "the frame's components the file's, number for number").toEqual(c);
      const num = (s: string): number => {
        const m = /^(-?[\d.]+) (mN|N)$/.exec(s.trim());
        expect(m, s).not.toBeNull();
        return Number(m![1]) / (m![2] === "mN" ? 1000 : 1);
      };
      const mag = /reaction (-?[\d.]+ m?N) on /.exec(tip.text);
      expect(mag, tip.text).not.toBeNull();
      const m = Math.hypot(c[0], c[1]);
      expect(Math.abs(num(mag![1]!) - m) / m, `the magnitude ${mag![1]} against the run's ${m}`).toBeLessThanOrEqual(5e-3);
      const comps = [...tip.text.matchAll(/(-?[\d.]+ m?N) along \(([^)]*)\)/g)];
      expect(comps.length, tip.text).toBe(2);
      const normals = (await p.pins()).series![0]!.normals;
      comps.forEach((x, k) => {
        expect(Math.abs(num(x[1]!) - c[k]!), `component ${k} ${x[1]} against the run's ${c[k]}`).toBeLessThanOrEqual(Math.max(5e-3 * Math.abs(c[k]!), 5e-7));
        expect(x[2]!.split(" ").map(Number)).toEqual(normals[k]!.map((v) => Number(v.toFixed(3)) + 0));
      });
      expect((await p.pins()).marked, "its pin marked as hovered").toBe(0);
      expect((await p.pins()).pins[0]!.colour, "drawn in the mark's colour").not.toBe(d.pins[0]!.colour);
      await p.shot(`hover_${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("a slot: its line laid on body_b by the run's pose, its point riding it, its reaction named", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.slot);
    const slot = JSON.parse(slotted()).tendons.slots[0];
    await p.look([0.04, 0, 0], 0.15);
    const pose = await poses("slot", ids.slot);
    const first = await p.pins();
    expect(first.error).toBeNull();
    expect(first.pins.map((x) => [x.kind, x.name])).toEqual([["slot", slot.name]]);
    const info = first.info[0]!;
    const last = framesOf[ids.slot]! - 1;
    let worst = 0;
    for (const i of [0, Math.round(last / 2), last]) {
      await p.seek(i);
      const d = await p.pins();
      const x = d.pins[0]!;
      // the riding point: body_a's point placed by its pose
      const at = pose.point(i, info.body_a_index, info.point_a);
      worst = Math.max(worst, dist(x.centre!, at));
      expect(dist(x.centre!, at), `frame ${i}: the riding point`).toBeLessThanOrEqual(ON_POSE);
      // its line along body_b's line_dir through body_b's line_point
      const u = unit(pose.dir(i, info.body_b_index, info.line_dir!));
      const lp = pose.point(i, info.body_b_index, info.line_point!);
      const [a, b] = x.line!;
      expect(Math.abs(Math.abs(dot(unit(sub(b, a)), u)) - 1), `frame ${i}: the line along body_b's`).toBeLessThanOrEqual(ON_POSE);
      const off = (q: V3): number => {
        const v = sub(q, lp);
        return Math.hypot(...sub(v, [u[0] * dot(v, u), u[1] * dot(v, u), u[2] * dot(v, u)]));
      };
      expect(off(a), `frame ${i}: the line through body_b's point`).toBeLessThanOrEqual(ON_POSE);
      // the point on the line, to the solve's closure (inside the drawn pin)
      expect(off(at), `frame ${i}: the point rides the line`).toBeLessThan(x.radius);
      await p.shot(`slot-frame-${i}`);
    }
    // hovered: named a slot, its one component
    await p.seek(Math.round(last / 2));
    const d = await p.pins();
    const c = await p.toClient(d.pins[0]!.centre!);
    await p.page.mouse.move(c.x, c.y);
    await p.page.waitForTimeout(250);
    const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
    console.log(`the slot: ${tip.text}; the largest drawn point off the run's pose ${worst.toExponential(2)} m`);
    expect(tip.text).toContain(`slot, ${slot.body_a}'s point on ${slot.body_b}'s line`);
    expect(tip.text).toMatch(/reaction -?[\d.]+ m?N on Slider/);
    expect(tip.text).toMatch(/-?[\d.]+ m?N along its normal/);
    await p.shot("slot-hover");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("loop_singular: its row says the loop and its pin, and its dot is at the pin's joined point at the frame shown", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.singular);
    const par = JSON.parse(through());
    const p0 = par.tendons.pins[0];
    await p.look([0.03, 0, 0.02], 0.2);
    const events = ((await (await fetch(`${server.url}api/events?run=${encodeURIComponent(ids.singular)}`)).json()) as { events: { kind: string; t: number; values: Record<string, unknown> }[] }).events;
    const loop = events.filter((e) => e.kind === "loop_singular");
    expect(loop.length, `the change point's event among ${JSON.stringify(events)}`).toBe(1);
    expect(loop[0]!.values.pins).toBe(p0.name);
    await p.ev(`window.__involve.togglePanel("controls")`);
    const rows = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
    const k = rows.findIndex((t) => t.includes("loop_singular"));
    expect(k, JSON.stringify(rows)).toBeGreaterThanOrEqual(0);
    expect(rows[k]).toContain(`${p0.name}'s loop at a singular pose, on ${p0.body_a}`);
    await p.page.locator("#eventList .event-item").nth(k).click();
    await p.page.waitForTimeout(400);
    const marks = await p.ev<{ mark: { pin?: number; body: number | null }; drawn: { eventDot: number[] | null; eventBox: unknown } }>("window.__involve.eventMark()");
    expect(marks.mark.pin, "the mark is the pin's").toBe(0);
    expect(marks.drawn.eventBox, "no body boxed").toBeNull();
    const centre = (await p.pins()).pins[0]!.centre!;
    const off = dist(marks.drawn.eventDot! as V3, centre);
    const frame = (await p.ev<{ frame: number }>("window.__involve.state()")).frame;
    console.log(`loop_singular at t ${loop[0]!.t}, frame ${frame}: ${rows[k]}; the dot ${off.toExponential(2)} m off the pin at ${centre.map((v) => v.toFixed(5)).join(", ")}`);
    expect(off).toBeLessThanOrEqual(1e-9);
    await p.shot("singular-event");
    // its Frame selects the pin
    await p.page.click("#eventFrame");
    await p.page.waitForTimeout(300);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe("pin:0");
    expect((await p.pins()).mark?.index, "the pin marked as selected").toBe(0);
    await p.shot("singular-event-selected");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// Attempt 3's verifier: the row's sentence wraps, never cut, at the
// default desktop size and at 360 px, with the ladder's name and with a
// pin named 40 characters long (the column at 1400 px is narrower than
// the 360 px one, and the sentence grows with the names)
test("loop_singular's row: its sentence wraps inside the row at 1400 and 360 px, a long name too", async ({ browser }) => {
  expect(LONG_PIN.length).toBe(40);
  for (const [w, h] of [
    [1400, 860],
    [360, 740],
  ] as const) {
    for (const [run, name] of [
      [ids.singular, JSON.parse(through()).tendons.pins[0].name as string],
      [ids.long, LONG_PIN],
    ] as const) {
      const p = await Page.make(browser, { viewport: { width: w, height: h } });
      try {
        await p.open(run);
        await p.ev(`window.__involve.togglePanel("controls")`);
        const rows = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = rows.findIndex((t) => t.includes("loop_singular"));
        expect(k, JSON.stringify(rows)).toBeGreaterThanOrEqual(0);
        expect(rows[k]).toContain(`${name}'s loop at a singular pose, on `);
        const lines = await p.ev<number>(`(() => { const v = document.querySelectorAll('#eventList .event-item')[${k}].querySelector('.event-sentence'); return v ? v.getClientRects().length : 0; })()`);
        const over = await eventRowOverflow(p.page, k);
        console.log(`${w} x ${h}, pin ${name} (${name.length} chars): the sentence on ${lines} line(s), ${over.toFixed(1)} px past the row's edge`);
        expect(lines, "the sentence is the row's .event-sentence").toBeGreaterThanOrEqual(1);
        expect(over, "every value ends inside its row").toBeLessThanOrEqual(0.5);
        await p.page.locator("#eventList .event-item").nth(k).scrollIntoViewIfNeeded();
        await p.shot(`singular-row-${w}${name === LONG_PIN ? "-long" : ""}`);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
      } finally {
        await p.close();
      }
    }
  }
});

test("a scene alone: the pin where the scene lays it, no reaction to name", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.alone);
    await p.look(MECH, 0.15);
    const d = await p.pins();
    const sp = scene.tendons.pins[0];
    // the scene's pose: the coupler hangs on the crank at its position,
    // the crank at the frame's origin, unturned
    const coupler = scene.bodies.find((b: { name: string }) => b.name === sp.body_a);
    const want: V3 = add(coupler.position as V3, sp.point_a as V3);
    expect(dist(d.pins[0]!.centre!, want), "point_a at the lay").toBeLessThanOrEqual(1e-9);
    const at = await p.toClient(d.pins[0]!.centre!);
    await p.page.mouse.move(at.x, at.y);
    await p.page.waitForTimeout(250);
    const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
    expect(tip.text).toContain("holds its two points together across its axis");
    await p.shot("alone");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a pin hidden from its row is kept hidden by a reload, the card counting it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    await p.ev(`window.__involve.togglePanel("bodies")`);
    await p.page.click("#pinList .component-item:nth-child(1) input[type=checkbox]");
    expect((await p.pins()).visible[0]).toBe(false);
    // the memory is written a moment after a change (main.ts saveMemory)
    await p.page.waitForTimeout(800);
    await p.page.reload();
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.ready && s.complete; })()", undefined, { timeout: 120_000 });
    await p.page.waitForTimeout(300);
    const d = await p.pins();
    expect(d.visible[0], "hidden after the reload").toBe(false);
    expect(d.pins[0]!.centre, "not drawn").toBeNull();
    expect(await p.page.isChecked("#pinList .component-item:nth-child(1) input[type=checkbox]")).toBe(false);
    expect(await p.ev<string>("document.getElementById('info').textContent")).toContain("Pins: 1 (0 of 1 shown)");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- rung AH.5: the pin and the slot at their diameters (fixtures/turning.json) ---------

const turning = JSON.parse(fs.readFileSync(TURNING, "utf8"));

test("the turning parts: the pin at its diameter, the slot as its walls the diameter apart on body_b by the run's pose, its riding pin between them", async ({ browser }) => {
  const served = await turningServed();
  const p = await Page.make(browser);
  try {
    await openRun(p.page, served.url, served.run);
    const X = served.traj.num("X");
    const Q = served.traj.num("Q");
    const B = served.traj.get("X").shape[1]!;
    const nf = served.traj.get("X").shape[0]!;
    const run = (await (await fetch(`${served.url}api/run?run=${encodeURIComponent(served.run)}&chain=1`)).json()) as { bodies: { com: V3 | null }[] };
    const q = (f: number, b: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
    const point = (f: number, b: number, pt: V3): V3 => add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(q(f, b), sub(pt, run.bodies[b]!.com ?? [0, 0, 0])) as V3);
    const pinD: number = turning.tendons.pins[0].diameter;
    const slotD: number = turning.tendons.slots[0].diameter;
    let worst = 0;
    for (const i of [0, nf - 1]) {
      await p.seek(i);
      const d0 = await p.pins();
      const k = d0.info.findIndex((x) => x.kind === "pin");
      const s = d0.info.findIndex((x) => x.kind === "slot");
      // close on each, so the pin is drawn at its size, not held at its
      // least on screen
      for (const [j, dia] of [
        [k, pinD],
        [s, slotD],
      ] as const) {
        await p.look(d0.pins[j]!.centre!, 0.04);
        const d = await p.pins();
        const at = d.pins[j]!;
        expect(at.radius, `${at.name} at frame ${i}: its drawn radius`).toBeCloseTo(dia / 2, 12);
        expect(at.length).toBeCloseTo(3 * dia, 12);
        const info = d.info[j]!;
        const want = point(i, info.body_a_index, info.point_a);
        worst = Math.max(worst, dist(at.centre!, want));
        expect(dist(at.centre!, want)).toBeLessThanOrEqual(ON_POSE);
        await p.shot(`turning-${at.kind}-frame-${i}`);
      }
      const slot = (await p.pins()).pins[s]!;
      const info = d0.info[s]!;
      expect(slot.walls, "its two walls").not.toBeNull();
      const along = unit(sub(slot.line![1], slot.line![0]));
      const axis = unit(quatRotate(q(i, info.body_b_index), info.axis) as V3);
      for (let e = 0; e < 2; e++) {
        const off = sub(slot.walls![0]![e]!, slot.walls![1]![e]!);
        expect(Math.abs(Math.hypot(...off) - slotD), "the diameter apart").toBeLessThanOrEqual(ON_POSE);
        expect(Math.abs(dot(off, along)), "across its line").toBeLessThanOrEqual(ON_POSE);
        expect(Math.abs(dot(off, axis)), "square to its axis").toBeLessThanOrEqual(ON_POSE);
        const mid: V3 = [0, 1, 2].map((c) => (slot.walls![0]![e]![c]! + slot.walls![1]![e]![c]!) / 2) as V3;
        expect(dist(mid, slot.line![e]!), "about its line").toBeLessThanOrEqual(ON_POSE);
      }
      // the riding pin between the walls: its centre on the line
      const u = along;
      const foot = add(slot.line![0], [u[0] * dot(sub(slot.centre!, slot.line![0]), u), u[1] * dot(sub(slot.centre!, slot.line![0]), u), u[2] * dot(sub(slot.centre!, slot.line![0]), u)]);
      expect(dist(foot, slot.centre!), "the riding pin on its line").toBeLessThanOrEqual(1e-5);
    }
    console.log(`the pin and the slot: the largest centre off the run's pose ${worst.toExponential(2)} m`);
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
  test(`the turning parts named: a pin's and a slot's diameter under the pointer and in the read-out, ${w} x ${h}, ${theme}`, async ({ browser }) => {
    const served = await turningServed();
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap, colorScheme: theme });
    try {
      await openRun(p.page, served.url, served.alone);
      const d = await p.pins();
      for (const [kind, entry] of [
        ["pin", turning.tendons.pins[0]],
        ["slot", turning.tendons.slots[0]],
      ] as const) {
        const k = d.info.findIndex((x) => x.kind === kind);
        await p.look(d.pins[k]!.centre!, w < 600 ? 0.08 : 0.04);
        const at = await p.toClient((await p.pins()).pins[k]!.centre!);
        expect((await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`)).pin, `${kind} under the pointer`).toBe(k);
        if (tap) await p.page.touchscreen.tap(at.x, at.y);
        else await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(250);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden).toBe(false);
        console.log(`${w} px, ${kind}: ${tip.text}`);
        const words = new RegExp(`diameter ${entry.diameter * 1000}(\\.0+)? mm, the scene's`);
        expect(tip.text).toMatch(words);
        await p.shot(`turning-hover-${kind}-${w}-${theme}`);
        if ((await p.ev<{ key: string }>("window.__involve.selection()")).key !== `pin:${k}`) await p.ev(`window.__involve.choose("pin", ${k})`);
        await p.page.waitForTimeout(150);
        expect((await p.ev<{ shown: string | null }>("window.__involve.readout()")).shown ?? "").toMatch(words);
        await p.ev(`window.__involve.choose(null)`);
        if (!tap) await p.page.mouse.move(1, h - 1);
      }
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
      await served.stop();
    }
  });
}
