// A contact drawn (rung Y.8, 1.15.0; ui/src/contact.ts): the ladder's
// latch (tests/ladders/contact_latch/scene.json, read from there: one
// scene, the ladder's and this suite's), its bar's nose held on the hook's
// tooth under a 20 N load, as its run, which this binary writes; the same
// scene run on past its release (the motor lifts the hook and the contact
// opens, its `contact_open`); and the scene alone.
//
// - The mark at the run's own contact point (tendon.npz's
//   `contact_point`, read here, not the app's) at every checked frame the
//   contact is closed (its `contact_normal` above zero), none where it is
//   open; its radius the share of its largest force the file gives
//   (contact.ts markRadius: its area in proportion to the force, never
//   under CONTACT_MARK_LEAST), its scale's top the file's largest force.
// - Hovered (1400 x 900) and tapped (360 x 740): named with its pair, its
//   state, normal force, friction and gap, the run's own numbers at the
//   frame; its two patches outlined, the tooth's corners where the run's
//   pose (trajectory.npz's X and Q) puts the hook's.
// - Listed (show and hide), selected from its row, read out with its three
//   values, compared as a stop is (its body's read-out and the pinned
//   frame), its normal force plotted by default.
// - contact_close and contact_open: each one's Frame selects the contact
//   and draws the event's dot at the run's contact point at that frame.
// - A scene alone: listed, no mark (no force), read out as none.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/contact/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, openRun, quatRotate, showingServed, startServer, type Server, shoot } from "./support";
import { fmtLength } from "../src/units";
import { STOP_DEPTH_SHARE, stopDisplayWords } from "../src/stop";
import { colourWords } from "../src/theme";
import { CONTACT_MARK_LEAST } from "../src/contact";

const SHOTS = path.join(OUT, "contact");
const LATCH = path.join(REPO, "tests", "ladders", "contact_latch", "scene.json");
/** The most a drawn point may lie off where the run puts it (m): the
 *  mark's centre is the file's float64 point, sent as JSON (exact); a
 *  patch's corner is placed by the frames' float32 pose (pin.spec's
 *  ON_POSE, the same reasoning). */
const ON_POINT = 1e-12;
const ON_POSE = 1e-6;
/** The most a tooltip's number may differ from the file's: the words
 *  round to 3 or 4 significant figures. */
const WORDS = 5e-3;
/** The release run's end (s): long enough past the latch's release
 *  (about 0.52 s, its motor's duty ramp) for the bar to clear the tooth
 *  by millimetres, not so long that it flies off (20 N on 0.1 kg). */
const RELEASE_END = 0.53;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { latch: "", release: "", alone: "" };
const latch = JSON.parse(fs.readFileSync(LATCH, "utf8"));
const NAME: string = latch.scenario.contacts[0].name;
const BODY_A = latch.bodies.findIndex((b: { name: string }) => b.name === latch.scenario.contacts[0].body_a);
const BODY_B = latch.bodies.findIndex((b: { name: string }) => b.name === latch.scenario.contacts[0].body_b);
const framesOf: Record<string, number> = {};

/** The latch run on to RELEASE_END, its load held to the end. */
function release(): string {
  const sc = JSON.parse(JSON.stringify(latch));
  sc.scenario.duration = RELEASE_END;
  const f = sc.scenario.loads[0].force;
  f[f.length - 1][0] = RELEASE_END;
  return JSON.stringify(sc, null, 1);
}

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-contact-"));
  const write: [string, string, boolean][] = [
    ["latch", fs.readFileSync(LATCH, "utf8"), true],
    ["release", release(), true],
    ["alone", fs.readFileSync(LATCH, "utf8"), false],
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

interface Contacts {
  contacts: { name: string; centre: V3 | null; radius: number | null; drawnRadius: number; colour: string | null; normal: number | null }[];
  outline: { segments: number; points: V3[] };
  mark: { index: number; colour: string; opacity: number; radius: number; chosen: string; centre: V3 } | null;
  info: { name: string; body_a: string; body_a_index: number; body_b: string; body_b_index: number; guide_a: Record<string, unknown>; guide_b: Record<string, unknown>; mu: number; mu_given: boolean }[];
  names: string[] | null;
  peaks: number[] | null;
  error: string | null;
  frame: { normal: number[]; friction: V3[]; gap: number[]; point: V3[] } | null;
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
  contacts(): Promise<Contacts> {
    return this.ev("window.__involve.contacts()");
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
const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dist = (a: V3, b: V3): number => Math.hypot(...sub(a, b));

/** The run's tendon.npz, from its .isim, and its contact arrays as a frame
 *  each. */
function series(dir: string): { traj: Npz; normal: (i: number) => number; gap: (i: number) => number; friction: (i: number) => V3; point: (i: number) => V3; frames: number } {
  const f = path.join(tmp, dir, fs.readdirSync(path.join(tmp, dir)).find((x) => x.endsWith(".isim"))!);
  const t = new Npz(f, "tendon.npz");
  const n = t.num("contact_normal");
  const g = t.num("contact_gap");
  const fr = t.num("contact_friction");
  const pt = t.num("contact_point");
  // one contact: F x 1 and F x 1 x 3
  return {
    traj: new Npz(f, "trajectory.npz"),
    normal: (i) => n[i]!,
    gap: (i) => g[i]!,
    friction: (i) => [fr[3 * i]!, fr[3 * i + 1]!, fr[3 * i + 2]!],
    point: (i) => [pt[3 * i]!, pt[3 * i + 1]!, pt[3 * i + 2]!],
    frames: n.length,
  };
}

/** A body's pose at a frame, from trajectory.npz (read here, not the
 *  app's): a body-frame point placed (X + R(Q) (p - com)). */
async function poses(dir: string, id: string): Promise<{ point: (f: number, b: number, p: V3) => V3 }> {
  const traj = series(dir).traj;
  const X = traj.num("X");
  const Q = traj.num("Q");
  const B = traj.get("X").shape[1]!;
  const run = (await (await fetch(`${server.url}api/run?run=${encodeURIComponent(id)}&chain=1`)).json()) as { bodies: { com: V3 | null }[] };
  const q = (f: number, b: number): number[] => [Q[(f * B + b) * 4]!, Q[(f * B + b) * 4 + 1]!, Q[(f * B + b) * 4 + 2]!, Q[(f * B + b) * 4 + 3]!];
  return { point: (f, b, p) => add([X[(f * B + b) * 3]!, X[(f * B + b) * 3 + 1]!, X[(f * B + b) * 3 + 2]!], quatRotate(q(f, b), sub(p, run.bodies[b]!.com ?? [0, 0, 0])) as V3) };
}

/** A face's four corners in its body's frame (the scene's rectangle). */
function corners(g: { point: V3; normal: V3; u: V3; u0: number; u1: number; v0: number; v1: number }): V3[] {
  const v = cross(g.normal, g.u);
  return [
    [g.u0, g.v0],
    [g.u1, g.v0],
    [g.u1, g.v1],
    [g.u0, g.v1],
  ].map(([x, y]) => add(g.point, add(mul(g.u, x!), mul(v, y!))));
}

/** A force from the tooltip's words: N or mN. */
const newtons = (s: string): number => {
  const m = /^(-?[\d.e+-]+) (mN|N)$/.exec(s.trim());
  expect(m, s).not.toBeNull();
  return Number(m![1]) / (m![2] === "mN" ? 1000 : 1);
};

test("the mark at the run's contact point each frame it is closed, none while open, its size its normal force", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.latch);
    const s = series("latch");
    const n = framesOf[ids.latch]!;
    expect(s.frames).toBe(n);
    const first = await p.contacts();
    expect(first.error, "the contacts' series is not refused").toBeNull();
    expect(first.names).toEqual([NAME]);
    expect(first.info.map((c) => [c.name, c.body_a, c.body_a_index, c.body_b, c.body_b_index, c.mu, c.mu_given])).toEqual([[NAME, latch.bodies[BODY_A].name, BODY_A, latch.bodies[BODY_B].name, BODY_B, latch.scenario.contacts[0].mu, true]]);
    // the scale's top the file's largest normal force (the run complete)
    let peak = 0;
    for (let i = 0; i < n; i++) peak = Math.max(peak, s.normal(i));
    expect(first.peaks).toEqual([peak]);
    await p.look(s.point(1), 0.05);
    let closed = 0;
    let worst = 0;
    let full: number | null = null;
    for (const i of [0, 1, Math.round(n / 4), Math.round(n / 2), n - 1]) {
      await p.seek(i);
      const c = (await p.contacts()).contacts[0]!;
      const N = s.normal(i);
      if (!(N > 0)) {
        // frame 0's force is 0 (docs/outputs.md): open, not drawn
        expect(c.centre, `frame ${i}: open, no mark`).toBeNull();
        await p.shot(`latch-frame-${i}-open`);
        continue;
      }
      closed++;
      expect(c.centre, `frame ${i}: closed, drawn`).not.toBeNull();
      worst = Math.max(worst, dist(c.centre!, s.point(i)));
      expect(dist(c.centre!, s.point(i)), `frame ${i}: the mark at the run's contact point`).toBeLessThanOrEqual(ON_POINT);
      expect(c.normal, `frame ${i}: drawn for the file's force`).toBe(N);
      // its radius the share of its largest force, area for force, held to
      // the least share (contact.ts markRadius): the same scene size each
      // frame, so the ratio to the full radius is the share's root
      const share = Math.sqrt(Math.max(N / peak, CONTACT_MARK_LEAST));
      if (full === null) full = c.radius! / share;
      expect(c.radius! / share / full, `frame ${i}: its radius from its force ${N} against ${peak}`).toBeCloseTo(1, 12);
      expect(c.drawnRadius).toBeGreaterThanOrEqual(c.radius! * (1 - 1e-12));
      await p.shot(`latch-frame-${i}`);
    }
    expect(closed, "the latch holds from frame 1").toBe(4);
    console.log(`contact: the mark at most ${worst.toExponential(2)} m off the run's point over ${closed} closed frames; peak normal ${peak} N`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h, tap] of [
  [1400, 900, false],
  [360, 740, true],
] as const) {
  test(`the contact hovered names its pair, normal force, friction and gap, the run's numbers, its patches outlined, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h }, hasTouch: tap, isMobile: tap });
    try {
      const n = framesOf[ids.latch]!;
      const i = Math.round(n / 2);
      await p.open(ids.latch, i);
      const s = series("latch");
      await p.look(s.point(i), w < 600 ? 0.06 : 0.03);
      const c = (await p.contacts()).contacts[0]!;
      const at = await p.toClient(c.centre!);
      if (tap) await p.page.touchscreen.tap(at.x, at.y);
      else await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(250);
      const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
      expect(pick.contact, JSON.stringify(pick)).toBe(0);
      expect(pick.chooses, "a click chooses the contact").toEqual({ kind: "contact", index: 0 });
      const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(tip.hidden).toBe(false);
      console.log(`${w} px, the contact: ${tip.text}`);
      expect(tip.text.startsWith(NAME)).toBe(true);
      expect(tip.text).toContain("Bar's nose (a face) on Hook's tooth (a face)");
      expect(tip.text).toContain("mu 0.2, its own");
      const m = /closed: normal (-?[\d.e+-]+ m?N), friction (-?[\d.e+-]+ m?N)/.exec(tip.text);
      expect(m, tip.text).not.toBeNull();
      const N = s.normal(i);
      const F = Math.hypot(...s.friction(i));
      expect(Math.abs(newtons(m![1]!) - N), `normal ${m![1]} against the run's ${N}`).toBeLessThanOrEqual(WORDS * N);
      expect(Math.abs(newtons(m![2]!) - F), `friction ${m![2]} against the run's ${F}`).toBeLessThanOrEqual(Math.max(WORDS * F, 1e-9));
      expect(tip.text).toMatch(/gap -?[\d.e+-]+ mm/);
      expect(tip.text).toContain("coloured by its normal force");
      const cs = await p.contacts();
      expect(cs.marked, "its mark marked as hovered").toBe(0);
      expect(cs.rows[0], "and its row").toContain("hovered");
      // its two patches outlined: two rectangles, four edges each, the
      // tooth's corners where the run's pose puts the hook's, the nose's
      // where it puts the bar's
      expect(cs.outline.segments).toBe(8);
      const pose = await poses("latch", ids.latch);
      const ga = cs.info[0]!.guide_a as unknown as Parameters<typeof corners>[0];
      const gb = cs.info[0]!.guide_b as unknown as Parameters<typeof corners>[0];
      for (const [g, b] of [
        [ga, BODY_A],
        [gb, BODY_B],
      ] as const)
        for (const k of corners(g)) {
          const want = pose.point(i, b, k);
          const near = Math.min(...cs.outline.points.map((q) => dist(q, want)));
          expect(near, `a corner of ${String(g.point)} on body ${b}`).toBeLessThanOrEqual(ON_POSE);
        }
      await p.shot(`hover_contact_${w}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("listed with show and hide, selected from its row, read out, compared as a stop is, its normal force plotted", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const n = framesOf[ids.latch]!;
    const i = Math.round(n / 2);
    await p.open(ids.latch, i);
    const s = series("latch");
    await p.ev(`window.__involve.togglePanel("bodies")`);
    const row = p.page.locator("#contactList .component-item").first();
    await expect(row).toBeVisible();
    expect(await p.page.locator("#contactCount").textContent()).toBe("1");
    // hidden and shown by its box
    await row.locator("input[type=checkbox]").uncheck();
    await p.page.waitForTimeout(100);
    expect((await p.contacts()).contacts[0]!.centre, "hidden: no mark").toBeNull();
    expect((await p.contacts()).visible).toEqual([false]);
    await row.locator("input[type=checkbox]").check();
    await p.page.waitForTimeout(100);
    expect((await p.contacts()).contacts[0]!.centre, "shown again").not.toBeNull();
    // the pointer on its row marks it in the view and outlines its patches
    await row.hover();
    await p.page.waitForTimeout(100);
    expect((await p.contacts()).marked).toBe(0);
    expect((await p.contacts()).outline.segments).toBe(8);
    // chosen from its row: read out with its three values, its normal
    // force plotted (the spring's force's rule)
    await row.locator(".component-name").click();
    await p.page.waitForTimeout(250);
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe("contact:0");
    const mk = (await p.contacts()).mark;
    expect(mk, "the selected contact's mark").not.toBeNull();
    expect(dist(mk!.centre, s.point(i))).toBeLessThanOrEqual(ON_POINT);
    const ro = await p.ev<{ shown: string }>("window.__involve.readout()");
    expect(ro.shown).toContain(`${NAME} (contact)`);
    expect(ro.shown).toMatch(/normal: [\d.]+ m?N, closed/);
    expect(ro.shown).toMatch(/friction: [\d.]+ m?N/);
    expect(ro.shown).toMatch(/gap: -?[\d.e+-]+ mm/);
    const plot = await p.ev<any>("window.__involve.plot()");
    expect(plot.key).toBe("contact_normal:0");
    expect(plot.values[i]).toBe(s.normal(i));
    // pinned at frame 0 (open) and compared: the contact's three values
    await p.ev("window.__involve.setPin(0)");
    await p.page.waitForTimeout(250);
    const cmp = await p.ev<string>("document.getElementById('readoutLines').textContent");
    expect(cmp).toContain("pinned frame 0");
    expect(cmp).toMatch(/normal: .* now, 0 N pinned, difference \+/);
    await p.shot("chosen_compared");
    // its bar's read-out lists it as a stop is, and compares it as a stop's
    await p.ev(`window.__involve.choose('body', ${BODY_A})`);
    await p.page.waitForTimeout(250);
    const bro = await p.ev<string>("document.getElementById('readoutLines').textContent");
    expect(bro).toMatch(new RegExp(`contact ${NAME}: [\\d.]+ m?N`));
    expect(bro).toMatch(new RegExp(`contact ${NAME}: [\\d.]+ m?N now, 0 N pinned, difference \\+`));
    await p.shot("body_compared");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("contact_close and contact_open: each one's Frame selects the contact, the event's dot at the run's contact point", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.release);
    const s = series("release");
    const ev = (await (await fetch(`${server.url}api/events?run=${encodeURIComponent(ids.release)}`)).json()) as { events: { t: number; kind: string; values: Record<string, unknown> }[] };
    expect(ev.events.map((e) => e.kind)).toEqual(["contact_close", "contact_open"]);
    await p.ev(`window.__involve.togglePanel("controls")`);
    for (const kind of ["contact_close", "contact_open"]) {
      const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
      const k = evs.findIndex((t) => t.includes(kind));
      expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
      // its values in the settings' units, as the runner's (Y.8 attempt 2,
      // the verifier's defect 1: "normal 20, friction 3.1841" had none)
      expect(evs[k], "its gap a length").toMatch(/gap -?[\d.]+ mm/);
      if (kind === "contact_close") expect(evs[k], "its forces forces").toMatch(/normal [\d.]+ m?N, friction [\d.]+ m?N/);
      console.log(`contact: ${kind}'s row: ${evs[k]}`);
      await p.page.locator("#eventList .event-item").nth(k).click();
      await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
      await p.page.click("#eventFrame");
      await p.page.waitForTimeout(400);
      expect((await p.ev<any>("window.__involve.selection()")).key, `${kind}: the contact selected`).toBe("contact:0");
      const em = await p.ev<any>("window.__involve.eventMark()");
      expect(em.mark.contact, JSON.stringify(em.mark)).toBe(0);
      expect(em.mark.body, "no body boxed: the dot says where").toBeNull();
      const f = (await p.ev<any>("window.__involve.state()")).frame as number;
      const dot = em.drawn.eventDot as V3 | null;
      expect(dot, `${kind}: its dot`).not.toBeNull();
      expect(dist(dot!, s.point(f)), `${kind}: the dot at the run's point at frame ${f}`).toBeLessThanOrEqual(ON_POINT);
      expect(em.title).toContain(`${NAME}, at its point`);
      const c = (await p.contacts()).contacts[0]!;
      // closed at contact_close's frame, open at contact_open's
      if (kind === "contact_close") expect(c.centre, "closed: its mark").not.toBeNull();
      else {
        expect(s.normal(f), "the file's force at the opening").toBe(0);
        expect(c.centre, "open: no mark, the dot alone").toBeNull();
        // the selected pair still outlined, open
        expect((await p.contacts()).outline.segments).toBe(8);
      }
      await p.look(s.point(f), 0.05);
      await p.shot(`event_${kind}`);
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a scene alone: listed, no mark without a force, read out as none", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.alone);
    const c = await p.contacts();
    expect(c.info.map((x) => x.name)).toEqual([NAME]);
    expect(c.contacts[0]!.centre, "no run, no force, no mark").toBeNull();
    expect(c.peaks, "no run").toBeNull();
    await p.ev("window.__involve.choose('contact', 0)");
    await p.page.waitForTimeout(150);
    const ro = await p.ev<string>("document.getElementById('readout').textContent");
    expect(ro).toContain("none in a scene alone");
    // its pair outlined where the scene lays it
    expect((await p.contacts()).outline.segments).toBe(8);
    await p.look(latch.bodies[BODY_A].position, 0.05);
    await p.shot("latch_alone");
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
    test(`screenshots of the latch's contact, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const n = framesOf[ids.latch]!;
        const i = Math.round(n / 2);
        await p.open(ids.latch, i);
        const s = series("latch");
        await p.look(s.point(i), w < 600 ? 0.06 : 0.04);
        expect((await p.contacts()).contacts[0]!.centre).not.toBeNull();
        await p.shot(`shot_latch_${w}_${scheme}`);
        await p.ev("window.__involve.choose('contact', 0)");
        await p.page.waitForTimeout(150);
        expect((await p.contacts()).mark).not.toBeNull();
        await p.shot(`shot_latch_chosen_${w}_${scheme}`);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
      } finally {
        await p.close();
      }
    });
  }
}

// Rung AH.6 (goal-v1.23.0's item 3): a contact's mark in the scene's
// `color` (its size still its force's), and its peer the stop's block at
// the scene's `depth` (face a's, the format's words) in its `color`:
// docs/examples/17-latch with the showing fixture's fields
// (fixtures/showing.json), at its run's frame of the contact's largest
// normal force; named under the pointer, in the rows and on the card.
for (const [w, h, theme] of [
  [1400, 900, "dark"],
  [360, 740, "light"],
] as const) {
  test(`a contact's mark in the scene's colour and a stop's block at its depth and colour, ${w} x ${h} (rung AH.6)`, async ({ browser }) => {
    const served = await showingServed("17-latch");
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, colorScheme: theme });
    const page = await ctx.newPage();
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    try {
      const sc = served.scene as any;
      const contact = sc.scenario.contacts[0];
      const stop = sc.scenario.stops[0];
      const normal = served.tendon.num("contact_normal");
      let i = 0;
      for (let k = 0; k < normal.length; k++) if (normal[k]! > normal[i]!) i = k;
      expect(normal[i]!, "the contact closes in the run").toBeGreaterThan(0);
      await openRun(page, served.url, served.run, i);
      // the contact's mark: the scene's colour, its size its force's (the
      // full radius at its largest force, the rule's)
      const ct = (await page.evaluate("window.__involve.contacts()")) as any;
      expect(ct.contacts[0].colour, "the mark's colour").toBe(contact.color);
      expect(ct.contacts[0].radius, "the mark at its largest force").toBeGreaterThan(0);
      // the stop's blocks: face a's at the scene's depth, face b's by the
      // rule (a quarter of its least span), both in the scene's colour
      const st = (await page.evaluate("window.__involve.stops()")) as any;
      const lines = st.stops[0].lines as V3[][];
      const gap = (a: V3[], b: V3[]): number => Math.max(...a.map((p, j) => Math.hypot(p[0] - b[j]![0], p[1] - b[j]![1], p[2] - b[j]![2])));
      const faceB = sc.bodies.find((b: any) => b.name === stop.body_b).guides.find((g: any) => g.name === stop.face_b);
      const least = Math.min(faceB.u1 - faceB.u0, faceB.v1 - faceB.v0);
      // blockLines: front, back, then four joins, a block at a time
      expect(Math.abs(gap(lines[0]!, lines[1]!) - stop.depth), `face a's depth ${gap(lines[0]!, lines[1]!)}`).toBeLessThan(1e-12);
      expect(Math.abs(gap(lines[6]!, lines[7]!) - STOP_DEPTH_SHARE * least), `face b's depth ${gap(lines[6]!, lines[7]!)}`).toBeLessThan(1e-12);
      expect(st.stops[0].colour, "the blocks' colour").toBe(stop.color);
      console.log(`${w} x ${h} frame ${i}: the mark ${ct.contacts[0].colour} r ${(ct.contacts[0].radius * 1000).toFixed(3)} mm; the stop ${st.stops[0].colour}, face a ${(gap(lines[0]!, lines[1]!) * 1000).toFixed(3)} mm deep, face b ${(gap(lines[6]!, lines[7]!) * 1000).toFixed(3)} mm`);
      // named: each row's colour, the stop's depth in its row, its card and
      // under the pointer on face a's front edge
      const words = stopDisplayWords({ display: { depth: stop.depth, color: null } }, (m) => fmtLength(m))!;
      const ctRow = (await page.evaluate(`document.querySelector("#contactList .component-name")?.title ?? ""`)) as string;
      expect(ctRow).toContain(colourWords({ colour: contact.color, source: "scene" }));
      const stRow = (await page.evaluate(`document.querySelector("#stopList .component-name")?.title ?? ""`)) as string;
      expect(stRow).toContain(words);
      expect(stRow).toContain(colourWords({ colour: stop.color, source: "scene" }));
      const e0 = lines[0]![0]!;
      const e1 = lines[0]![1]!;
      const mid = [0, 1, 2].map((q) => (e0[q]! + e1[q]!) / 2);
      const xy = (await page.evaluate(`window.__involve.toClient(${mid.join(",")})`)) as { x: number; y: number };
      const pk = (await page.evaluate(`window.__involve.pickAt(${xy.x}, ${xy.y})`)) as any;
      if (pk.stop === 0) {
        await page.mouse.move(xy.x, xy.y);
        await page.waitForTimeout(250);
        const tip = (await page.evaluate("window.__involve.tooltip()")) as { text: string };
        expect(tip.text, "its tooltip").toContain(words);
      } else console.log(`${w} x ${h}: face a's edge's middle is under another part (${JSON.stringify(pk.chooses)}): the tooltip read from its row's title`);
      await page.evaluate("window.__involve.choose('stop', 0)");
      await page.waitForTimeout(200);
      const ro = (await page.evaluate("window.__involve.readout()")) as { shown: string | null };
      expect(ro.shown ?? "", "its card").toContain(words);
      await page.evaluate("window.__involve.choose(null)");
      await shoot(page, path.join(SHOTS, `showing-latch-${w}-${theme}.png`));
      expect(errors).toEqual([]);
    } finally {
      await ctx.close();
      await served.stop();
    }
  });
}
