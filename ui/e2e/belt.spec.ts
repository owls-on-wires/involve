// A belt drawn (rung AB.7, 1.18.0; ui/src/rope.ts, a closed cord): the
// ladder's belt_slip (tests/ladders/belt_slip/scene.json: two belts of two
// pulleys each, `hold` within its grip and `slip` loaded past it, which
// slips over its small pulley at 0.296 s), run by this binary; and the
// design check's toothed belt (tests/design/belt/toothed/scene.json) as a
// scene alone.  Its peer is the cable (CONTRIBUTING.md, the peer table).
//
// - Drawn closed: each belt laid round both pulleys (an arc a wrap), its
//   first and last points the same, no end knot; the closing span from
//   the last node back to the first, laid from the frame's own points (the
//   run's trajectory, as the server sends them: read here from the file).
// - Hovered span by span: the tight span, the closing span (named by its
//   two nodes) and a pulley's arc, each with the tension the frame gives
//   that piece of the polyline.
// - Listed as a cable (Components, "belt" beside its peak, shown and
//   hidden by its row: components.spec.ts holds the row; here the drawing).
// - route_slip: its Frame draws its dot at the pulley, the small pulley's
//   wrap's marker point at that frame, at the pulley's radius from its
//   centre.
// - A toothed wrap's glyph: every generator solid (glyphs.ts
//   TOOTH_GENERATORS), a smooth one's dashed.
//
// Screenshots in both themes (support.ts's shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/belt/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, openRun, shoot, showView, showingServed, startServer, type Server } from "./support";
import { fmtLength } from "../src/units";
import { bandWords } from "../src/rope";
import { GLYPH_GENERATORS, TOOTH_GENERATORS } from "../src/glyphs";

const SHOTS = path.join(OUT, "belt");
const SLIP = path.join(REPO, "tests", "ladders", "belt_slip", "scene.json");
const TOOTHED = path.join(REPO, "tests", "design", "belt", "toothed", "scene.json");
/** The frame looked at: past the slip (0.296 s in the run's events), the
 *  slipping belt's sides parted. */
const FRAME = 400;
/** The most a drawn point may lie off the frame's own (m): the rope's
 *  tangent points are the frame's float32 points themselves. */
const SAME = 0;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { slip: "", toothed: "" };
const scene = JSON.parse(fs.readFileSync(SLIP, "utf8"));

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-belt-"));
  fs.mkdirSync(path.join(tmp, "slip"));
  fs.copyFileSync(SLIP, path.join(tmp, "slip", "scene.json"));
  try {
    // --no-check: the ladder's bodies carry no mesh (examples/README.md)
    execFileSync(BINARY, ["run", path.join(tmp, "slip", "scene.json"), "--no-check", "--out", path.join(tmp, "slip", "slip.isim")], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  expect(fs.existsSync(path.join(tmp, "slip", "slip.isim")), "the run written").toBe(true);
  fs.mkdirSync(path.join(tmp, "toothed"));
  fs.copyFileSync(TOOTHED, path.join(tmp, "toothed", "scene.json"));
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  ids.slip = list.runs.find((r) => r.path.startsWith("slip/") && r.kind !== "scene")?.id ?? "";
  ids.toothed = list.runs.find((r) => r.path.startsWith("toothed/") && r.kind === "scene")?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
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
  async open(id: string, frame = 0): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    expect((await this.ev<any>("window.__involve.state()")).error).toBeNull();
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

const at = (pts: number[], k: number): V3 => [pts[3 * k]!, pts[3 * k + 1]!, pts[3 * k + 2]!];
const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/** The run's trajectory.npz, read here (not through the server). */
function traj(): Npz {
  return new Npz(path.join(tmp, "slip", "slip.isim"), "trajectory.npz");
}

/** A cord's points at a frame from trajectory.npz (the polyline the frames
 *  carry: its particle range in `meta.cables`), as float32. */
function framePoints(t: Npz, cable: number, f: number): number[] {
  const P = t.num("x");
  const n = t.get("x").shape[1]!;
  const c = t.meta().cables[cable];
  const out: number[] = [];
  for (let k = c.start; k < c.end; k++) for (let d = 0; d < 3; d++) out.push(Math.fround(P[(f * n + k) * 3 + d]!));
  return out;
}

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`each belt is drawn closed round its pulleys, no end knot, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(ids.slip, FRAME);
      const t = traj();
      const meta = t.meta();
      const names: string[] = scene.tendons.cables.map((c: { name: string }) => c.name);
      expect(meta.cables.map((c: { name: string; closed: boolean }) => [c.name, c.closed]), "the meta's belts").toEqual(names.map((n) => [n, true]));
      const ropes = await p.ev<any[]>("window.__involve.ropes()");
      const glyphs = await p.ev<any[]>("window.__involve.glyphs()");
      const bodies: string[] = scene.bodies.map((b: { name: string }) => b.name);
      names.forEach((name, j) => {
        const r = ropes[j];
        expect(r, name).not.toBeNull();
        expect(r.exact, `${name}: laid as the model has it`).toBe(true);
        const n = r.points.length / 3;
        // joined: its first and last points one
        expect(at(r.points, n - 1), `${name}: closed`).toEqual(at(r.points, 0));
        // laid from the frame's own points: node 0's out-tangent (the
        // polyline's third) where it starts, node 1's in-tangent on it
        const fp = framePoints(t, j, FRAME);
        expect(fp.length / 3, `${name}: three points a wrap and the first again`).toBe(7);
        expect(at(fp, 6), `${name}: the frame's polyline closes`).toEqual(at(fp, 0));
        expect(dist(at(r.points, 0), at(fp, 2))).toBeLessThanOrEqual(SAME);
        expect(r.points.some((_: number, k: number) => k % 3 === 0 && dist(at(r.points, k / 3), at(fp, 3)) <= SAME), `${name}: through node 1's in-tangent`).toBe(true);
        // an arc a wrap, the two spans, the closing one named by its nodes
        const nodes = scene.tendons.cables[j].nodes;
        expect(new Set(r.places)).toEqual(new Set([
          `span between wrap 0 (${nodes[0].body}) and wrap 1 (${nodes[1].body})`,
          `on wrap 1 (${nodes[1].body})`,
          `span between wrap 1 (${nodes[1].body}) and wrap 0 (${nodes[0].body})`,
          `on wrap 0 (${nodes[0].body})`,
        ]));
        expect(r.kind.filter((k: number) => k === 1).length, `${name}: arcs drawn`).toBeGreaterThan(20);
        // no knot: a closed cord has no end; a wrap glyph on each pulley
        const mine = glyphs.filter((g) => g.cable === j);
        expect(mine.filter((g) => g.role === "end"), `${name}: no end knot`).toEqual([]);
        expect(mine.filter((g) => g.role === "wrap").map((g) => bodies[g.body])).toEqual(nodes.map((x: { body: string }) => x.body));
        // a smooth pulley's generators dashed
        for (const g of mine) expect(g.solid, `${name}: smooth`).toBe(0);
      });
      expect(glyphs.filter((g) => g.role === "end")).toEqual([]);
      await p.shot(`belt_${w}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

/** Hover the middle of a drawn segment (the cords thickened, the view
 *  focused on it): the pick's answer and the tooltip's text. */
async function hoverSegment(p: Page, cable: number, s: number, distance: number): Promise<{ hit: any; text: string }> {
  const r = (await p.ev<any[]>("window.__involve.ropes()"))[cable];
  const a = at(r.points, s);
  const b = at(r.points, s + 1);
  const c: V3 = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
  await p.ev("window.__involve.viewer.setThickness(4)");
  await p.ev(`window.__involve.focus(${c.join(",")}, ${distance})`);
  await p.page.waitForTimeout(400);
  const xy = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${c.join(",")})`);
  const hit = await p.ev<any>(`window.__involve.hover(${xy.x}, ${xy.y})`);
  expect(hit, `a cord under the middle of segment ${s}`).not.toBeNull();
  expect(hit.cable).toBe(cable);
  await p.page.mouse.move(xy.x, xy.y);
  const tip = p.page.locator("#tooltip");
  await tip.waitFor({ state: "visible", timeout: 5000 });
  return { hit, text: await tip.innerText() };
}

test("a belt hovered span by span: the tight span, the closing span by its two nodes, a pulley's arc, each with its tension", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(ids.slip, FRAME);
    const j = 1; // slip
    const nodes = scene.tendons.cables[j].nodes;
    // the other belt's pulleys hidden: the two belts lie in parallel
    // planes, and from where the view is focused the hold belt's large
    // pulley lies in front of the slip belt's spans
    const bodies: string[] = scene.bodies.map((b: { name: string }) => b.name);
    for (const n of scene.tendons.cables[0].nodes) await p.ev(`window.__involve.viewer.setBodyVisible(${bodies.indexOf(n.body)}, false)`);
    const r = (await p.ev<any[]>("window.__involve.ropes()"))[j];
    // the frame's tensions, a segment of the polyline (the server's IVF1)
    const T = (await p.ev<number[]>(`Array.from(window.__involve.viewer.current.cables[${j}].tension)`));
    expect(T.length, "six pieces: 7 points").toBe(6);
    const want: [string, number][] = [
      [`span between wrap 0 (${nodes[0].body}) and wrap 1 (${nodes[1].body})`, T[2]!],
      [`span between wrap 1 (${nodes[1].body}) and wrap 0 (${nodes[0].body})`, T[5]!],
    ];
    // the sides part: the slipping belt's tight side is not its slack side
    expect(Math.abs(want[0]![1] - want[1]![1]), "the sides' tensions differ").toBeGreaterThan(1);
    const seen: string[] = [];
    for (const [i, [words, tension]] of want.entries()) {
      // the span's one drawn segment (`places`: each drawn segment's words)
      const seg = r.places.indexOf(words);
      expect(seg, words).toBeGreaterThanOrEqual(0);
      const len = dist(at(r.points, seg), at(r.points, seg + 1));
      const { hit, text } = await hoverSegment(p, j, seg, len);
      expect(hit.where).toBe(words);
      expect(hit.tension).toBeCloseTo(tension, 6);
      expect(text).toContain(words);
      seen.push(text.replace(/\n/g, " / "));
      await p.shot(`hover_${i === 0 ? "tight" : "closing"}_span`);
    }
    // a pulley's arc: node 0's, laid last, from the slack side's tension
    // into the tight side's
    const segs = r.places.map((x: string, k: number) => (x === `on wrap 0 (${nodes[0].body})` ? k : -1)).filter((k: number) => k >= 0);
    // laid last: the arc's segments end the rope
    expect(segs[segs.length - 1], "node 0's arc laid last").toBe(r.kind.length - 1);
    const mid = segs[Math.floor(segs.length / 2)]!;
    const { hit, text } = await hoverSegment(p, j, mid, 0.02);
    expect(hit.where).toBe(`on wrap 0 (${nodes[0].body})`);
    expect(hit.tension).toBeGreaterThanOrEqual(Math.min(T[5]!, T[2]!) - 1e-6);
    expect(hit.tension).toBeLessThanOrEqual(Math.max(T[5]!, T[2]!) + 1e-6);
    seen.push(text.replace(/\n/g, " / "));
    await p.shot("hover_arc");
    console.log(`slip at frame ${FRAME}: ${seen.join(" | ")}`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const [w, h] of [
  [1400, 900],
  [360, 740],
] as const) {
  test(`route_slip's Frame draws its dot at the pulley, ${w} x ${h}`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(ids.slip, 0);
      if (!(await p.ev<any>("window.__involve.layout()")).panels.controls) await p.ev(`window.__involve.togglePanel("controls")`);
      const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
      const k = evs.findIndex((x) => x.includes("route_slip"));
      expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
      await p.page.locator("#eventList .event-item").nth(k).click();
      await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
      // at 360 px the open column lies over the event's line, its Frame
      // button with it: closed first, as a person on a phone closes it
      if (w < 400) await p.ev(`window.__involve.togglePanel("controls")`);
      await p.page.click("#eventFrame");
      await p.page.waitForTimeout(400);
      const m = await p.ev<any>("window.__involve.eventMark()");
      expect(m.mark, "the event's mark").not.toBeNull();
      // the slipping belt's node 0, its small pulley; the body not boxed
      expect([m.mark.cable, m.mark.node, m.mark.body]).toEqual([1, 0, null]);
      expect(m.title).toContain("slip, node 0");
      const dot: V3 = m.drawn.eventDot;
      expect(dot, "its dot").not.toBeNull();
      // at the wrap's marker point (the polyline's second) at that frame,
      // at the pulley's radius from its centre
      const f = (await p.ev<any>("window.__involve.state()")).frame as number;
      const fp = framePoints(traj(), 1, f);
      expect(dist(dot, at(fp, 1)), "at the wrap's marker point").toBeLessThan(1e-9);
      const bodies: string[] = scene.bodies.map((b: { name: string }) => b.name);
      const b = bodies.indexOf(scene.tendons.cables[1].nodes[0].body);
      const X = await p.ev<number[]>(`Array.from(window.__involve.viewer.current.X).slice(${3 * b}, ${3 * b + 3})`);
      const r = scene.tendons.cables[1].nodes[0].radius as number;
      expect(Math.abs(dist(dot, X as V3) - r), "on the pulley").toBeLessThan(1e-6);
      // its arc sleeved: node 0's
      expect(m.drawn.eventSegments?.length ?? 0, "node 0's arc").toBeGreaterThan(0);
      await p.shot(`route_slip_${w}`);
      console.log(`route_slip at frame ${f}: dot ${dot.map((x) => x.toFixed(6)).join(", ")}, ${dist(dot, X as V3)} m from ${bodies[b]}'s centre (radius ${r}); ${m.title}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("a toothed wrap's glyph: every generator solid, the belt closed with no end, as a scene alone", async ({ browser }) => {
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(ids.toothed);
      const glyphs = await p.ev<any[]>("window.__involve.glyphs()");
      const wraps = glyphs.filter((g) => g.role === "wrap");
      expect(wraps.length, "two toothed pulleys").toBe(2);
      for (const g of wraps) expect(g.solid, "its teeth").toBe(TOOTH_GENERATORS);
      expect(TOOTH_GENERATORS).toBeGreaterThan(GLYPH_GENERATORS);
      expect(glyphs.filter((g) => g.role === "end")).toEqual([]);
      const r = (await p.ev<any[]>("window.__involve.ropes()"))[0];
      const n = r.points.length / 3;
      expect(at(r.points, n - 1), "closed").toEqual(at(r.points, 0));
      // the Components row says it is a belt, toothed on both pulleys
      await showView(p.page, "bodies");
      const row = p.page.locator("#cableList .component-name").first();
      await expect(row).toContainText("belt");
      expect(await row.getAttribute("title")).toContain("a belt: a closed cord over 2 pulleys, Small and Large, toothed on Small and Large (no slip there), with no end");
      // at 360 px the open column lies over the whole view: closed before
      // the shot, so the ridges are seen (AB.7 attempt 1's verifier's note)
      if (w < 400) {
        await p.ev(`window.__involve.togglePanel("bodies")`);
        expect((await p.ev<any>("window.__involve.layout()")).column, "the column closed").toBeNull();
        await p.page.waitForTimeout(300);
      }
      await p.shot(`toothed_${w}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

// Rung AH.6 (goal-v1.23.0's item 3, the owner's ruling Q6 (a)): a belt the
// scene gives a `width` is drawn as a band that wide across its pulleys'
// axes, its diameter thick (rope.ts cordSection, bandAcross; tube.ts):
// docs/examples/20-belt with the showing fixture's width
// (fixtures/showing.json), its ring vertices read back from the arrays the
// GPU was given (viewer.ts cablesDrawn), and named under the pointer, in
// its row and on its card.  Without the width the example is drawn round,
// as before (AH.0's before-set, the report's comparison).
for (const [w, h, theme] of [
  [1400, 900, "dark"],
  [360, 740, "light"],
] as const) {
  test(`a belt the scene gives a width is drawn as a band that wide, ${w} x ${h} (rung AH.6)`, async ({ browser }) => {
    const served = await showingServed("20-belt");
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, colorScheme: theme });
    const page = await ctx.newPage();
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    try {
      const cable = ((served.scene.tendons as any).cables as any[])[0];
      const width: number = cable.width;
      expect(width).toBeGreaterThan(cable.diameter);
      for (const [id, tag] of [
        [served.run, "run"],
        [served.alone, "scene"],
      ] as const) {
        await openRun(page, served.url, id, 400);
        const d = (await page.evaluate("window.__involve.cablesDrawn()")) as any[];
        const c = d[0];
        // the band: half its width, across the pulleys' axes (z), its
        // thickness the diameter (the rings' radius, ringRadius, is the
        // tube's along the ring's second axis: its half thickness)
        expect(c.band.half, tag).toBe(width / 2);
        expect(Math.abs(c.band.across[2]), tag).toBeGreaterThan(1 - 1e-9);
        // every ring the width across (float32 arrays: a micrometre)
        expect(Math.abs(c.acrossMax - width), `${tag}: widest ring ${c.acrossMax}`).toBeLessThan(1e-6);
        expect(Math.abs(c.acrossMin - width), `${tag}: narrowest ring ${c.acrossMin}`).toBeLessThan(1e-6);
        expect(c.r0, tag).toBe(cable.diameter / 2);
        console.log(`${w} x ${h} ${tag}: the belt drawn ${(c.acrossMin * 1000).toFixed(4)} to ${(c.acrossMax * 1000).toFixed(4)} mm across its pulleys' axes over ${c.rings} rings, ${(2 * c.r0 * 1000).toFixed(3)} mm thick`);
      }
      // named: its row, its card, under the pointer
      const words = bandWords(width, (m) => fmtLength(m))!;
      await openRun(page, served.url, served.run, 400);
      const title = await page.evaluate(() => (document.querySelector("#cableList .component-name") as HTMLElement | null)?.title ?? "");
      expect(title, "its row's title").toContain(words);
      await page.evaluate("window.__involve.choose('cable', 0)");
      await page.waitForTimeout(200);
      const ro = (await page.evaluate("window.__involve.readout()")) as { shown: string | null };
      expect(ro.shown ?? "", "its card").toContain(words);
      await page.evaluate("window.__involve.choose(null)");
      if (w > 600) {
        // the pointer on the middle of its longest straight span
        const r = ((await page.evaluate("window.__involve.ropes()")) as any[])[0];
        let best = 0;
        let at: V3 = [0, 0, 0];
        for (let k = 0; k + 1 < r.points.length / 3; k++) {
          const a = [r.points[3 * k], r.points[3 * k + 1], r.points[3 * k + 2]];
          const b = [r.points[3 * k + 3], r.points[3 * k + 4], r.points[3 * k + 5]];
          const l = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
          if (l > best) {
            best = l;
            at = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
          }
        }
        const xy = (await page.evaluate(`window.__involve.toClient(${at.join(",")})`)) as { x: number; y: number };
        await page.mouse.move(xy.x, xy.y);
        await page.waitForTimeout(250);
        const tip = (await page.evaluate("window.__involve.tooltip()")) as { hidden: boolean; text: string };
        expect(tip.text, "its tooltip").toContain(words);
      }
      await shoot(page, path.join(SHOTS, `showing-band-${w}-${theme}.png`));
      expect(errors).toEqual([]);
    } finally {
      await ctx.close();
      await served.stop();
    }
  });
}
