// The linear springs in the viewer (rung E.3, 1.6.0): a spring scene alone
// and its run, each spring drawn as a coil between its two ends and named
// under the pointer.
//
// The fixture (fixtures/spring.json) is a weight on a vertical slide hung
// from the world by a preloaded, damped spring with a travel ("hang"),
// held sideways to a fixed frame by a second spring given its rest length
// ("side"), and a cord between the two fixed bodies (a tendon section
// needs one).  The suite writes it as a scene alone in one folder and runs
// it with the binary in another (the run is always this binary's).  For
// each:
//
// - it opens with no error and a clean console, and lists the scene's two
//   springs as `/api/nodes?springs=1` gives them;
// - each spring is drawn: its ends where its bodies' poses put them (a
//   world end where the scene writes it, a body's end at the frame's pose
//   of the body), and the pixels at its coil's middle are not the
//   background;
// - hovering a spring's line names it in the tooltip, with its stiffness
//   and length, and its force k (L - L0) from its rest length at the lay;
// - the run's springs move with the weight: at its last frame the hang's
//   end is the weight's position there.
//
// The view does not move when the springs load (ground rule 11, M.1's
// rule): the run opened with `/api/nodes` answered without its springs
// and with them puts the camera and the model's framing in the same place
// to the float.  A server before rung E.3 refuses `springs` (422): the app
// asks again without it and draws the cords, no springs, nothing else
// failing.
//
// Rung F.6 (1.7.0): a spring is a quantity of the plot as a cord is.  The
// run's menu offers each spring's force and length once the first chunk
// has named them (/api/turns?springs=1); the strip draws the force; the
// CSV export's "the plotted quantity" is tendon.npz's `spring_force` to
// float32 at every frame (its header in the settings' units, N or lbf) and
// `spring_length` in the settings' length.  A server that refuses the
// springs' series (422) costs those quantities alone: the joints' forces
// are still read and the cords drawn.  Screenshots, in both themes, at 1400 x 900 and at 360 x 740,
// go to out/e2e/spring/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, startServer, type Server, shoot, showView } from "./support";
import { parseCsv } from "../src/export";

const SHOTS = path.join(OUT, "spring");
const FIXTURE = path.join(REPO, "ui", "e2e", "fixtures", "spring.json");
/** A pixel brighter than this (0..255, its brightest channel) is not the
 *  black background (examples.spec.ts's measure). */
const LIT = 24;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { scene: "", run: "" };
/** The run's .isim under the suite's folder (its tendon.npz the check's). */
let runFile = "";
const scene = JSON.parse(fs.readFileSync(FIXTURE, "utf8"));

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-spring-"));
  for (const d of ["alone", "run"]) {
    fs.mkdirSync(path.join(tmp, d));
    fs.copyFileSync(FIXTURE, path.join(tmp, d, "scene.json"));
  }
  // the run into run/run.isim, beside its scene (involve run's default)
  execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json")], { stdio: "ignore" });
  expect(fs.existsSync(path.join(tmp, "run", "run.isim")), "run.isim").toBe(true);
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  ids.scene = list.runs.find((r) => r.path.startsWith("alone/"))?.id ?? "";
  ids.run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  runFile = path.join(tmp, "run", "run.isim");
  expect(ids.scene, JSON.stringify(list)).not.toBe("");
  expect(ids.run, JSON.stringify(list)).not.toBe("");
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
  async open(id: string): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}`);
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
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  async seek(i: number): Promise<void> {
    await this.ev(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(300);
  }
  springs(): Promise<{ drawn: { name: string; ends: number[][] | null; radius: number; middle: number[] | null; vertices: number }[]; info: any[] }> {
    return this.ev("window.__involve.springs()");
  }
  toClient(p: number[]): Promise<{ x: number; y: number }> {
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
  /** The pointer on spring k's line, a fraction `t` along it from its
   *  first end; the tooltip as shown. */
  async hover(k: number, t = 0.5): Promise<{ hidden: boolean; text: string; pick: any }> {
    const s = (await this.springs()).drawn[k]!;
    const e = s.ends!;
    const at = await this.toClient([0, 1, 2].map((i) => e[0]![i]! + t * (e[1]![i]! - e[0]![i]!)));
    await this.page.mouse.move(at.x, at.y);
    await this.page.waitForTimeout(150);
    const pick = await this.ev(`window.__involve.pickAt(${at.x}, ${at.y})`);
    return { ...(await this.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()")), pick };
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** The fixture's springs, in its order. */
const springsOf = (): any[] => scene.tendons.springs;

/** What every opening is held to (the file header). */
async function holds(p: Page, label: string): Promise<void> {
  const sp = await p.springs();
  expect(sp.info.map((s: any) => s.name), `${label}: the springs listed`).toEqual(springsOf().map((s) => s.name));
  expect(sp.drawn.map((s) => s.name)).toEqual(springsOf().map((s) => s.name));
  for (const [k, s] of sp.drawn.entries()) {
    expect(s.ends, `${label}: ${s.name} drawn`).not.toBeNull();
    expect(s.vertices, `${label}: ${s.name}'s coil has a tube`).toBeGreaterThan(0);
    // a world end where the scene writes it
    const sc = springsOf()[k];
    if (!sc.body_b) for (let i = 0; i < 3; i++) expect(s.ends![1]![i]!).toBeCloseTo(sc.point_b[i], 9);
    const m = await p.toClient(s.middle!);
    expect(await p.lit(m.x, m.y), `${label}: ${s.name}'s coil on screen at its middle`).toBeGreaterThan(LIT);
  }
  // hovering each names it
  for (const [k, s] of sp.drawn.entries()) {
    const tip = await p.hover(k);
    expect(tip.pick.spring, `${label}: the pointer on ${s.name}`).toBe(k);
    expect(tip.hidden).toBe(false);
    expect(tip.text).toContain(s.name);
    expect(tip.text).toContain(`k ${springsOf()[k].stiffness} N/m`);
    expect(tip.text).toContain("k (L - L0)");
  }
}

test("a spring scene alone draws its springs and names them under the pointer", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.scene);
  await holds(p, "the scene alone");
  // the preloaded spring at the lay: its force is the preload, stretched
  const tip = await p.hover(0);
  expect(tip.text).toMatch(/k \(L - L0\): (0\.50* N|500 mN), stretched/);
  await p.shot("scene-hover");
  await p.page.mouse.move(5, 450);
  await p.page.waitForTimeout(150);
  await p.shot("scene");
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("a spring run's springs move with their bodies, and are named at every frame", async ({ browser }) => {
  const p = await Page.make(browser);
  const s = await p.open(ids.run);
  await holds(p, "the run, frame 0");
  await p.shot("run-first");
  const last = s.frames - 1;
  expect(last).toBeGreaterThan(0);
  await p.seek(last);
  await holds(p, "the run, last frame");
  // the weight (body 2, its com its origin) at its frame's X: the hang's
  // first end there, to the frames' float32 (the summary's com is worked
  // out from frame 0, so it may differ from the origin by its rounding)
  const X = await p.ev<number[]>("Array.from(window.__involve.viewer.current.X.slice(6, 9))");
  const hang = (await p.springs()).drawn[0]!;
  for (let i = 0; i < 3; i++) expect(Math.abs(hang.ends![0]![i]! - X[i]!)).toBeLessThan(1e-6);
  // it has fallen from the lay (0.1 m under the world point) towards m g / k
  expect(-X[2]!).toBeGreaterThan(0.1);
  await p.hover(0);
  await p.shot("run-last-hover");
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("at 360 px wide the springs are drawn and a tap names one", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  await p.open(ids.run);
  const sp = await p.springs();
  for (const s of sp.drawn) {
    const m = await p.toClient(s.middle!);
    expect(await p.lit(m.x, m.y), `${s.name} at 360 px`).toBeGreaterThan(LIT);
  }
  const e = sp.drawn[0]!.ends!;
  const at = await p.toClient([0, 1, 2].map((i) => (e[0]![i]! + e[1]![i]!) / 2));
  await p.page.touchscreen.tap(at.x, at.y);
  await p.page.waitForTimeout(200);
  const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
  expect(tip.hidden).toBe(false);
  expect(tip.text).toContain("hang");
  await p.shot("run-360");
  expect(p.errors, p.errors.join("\n")).toEqual([]);
  await p.close();
});

test("the view does not move when the springs load", async ({ browser }) => {
  const place = async (springs: boolean): Promise<any> => {
    const p = await Page.make(browser);
    if (!springs) {
      // the same server, its answer without the springs: the app as it
      // would be before they loaded
      await p.page.route("**/api/nodes?*", (r) => r.continue({ url: r.request().url().replace("&springs=1", "") }));
    }
    await p.open(ids.run);
    const cam = await p.ev("window.__involve.camera()");
    const drawn = (await p.springs()).drawn.filter((s) => s.ends !== null).length;
    const canvas = await p.ev("(() => { const c = document.querySelector('#view canvas'); return [c.width, c.height]; })()");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
    return { cam, drawn, canvas };
  };
  const without = await place(false);
  const withSprings = await place(true);
  expect(without.drawn).toBe(0);
  expect(withSprings.drawn).toBe(2);
  expect(withSprings.canvas).toEqual(without.canvas);
  expect(withSprings.cam.position).toEqual(without.cam.position);
  expect(withSprings.cam.target).toEqual(without.cam.target);
});

test("a server that refuses springs: the cords drawn, no springs, the app goes on", async ({ browser }) => {
  const p = await Page.make(browser);
  let refused = 0;
  await p.page.route("**/api/nodes?*", (r) => {
    if (!r.request().url().includes("springs=")) return r.continue();
    refused++;
    return r.fulfill({ status: 422, contentType: "application/json", body: JSON.stringify({ detail: [{ type: "extra", loc: ["query", "springs"] }] }) });
  });
  await p.open(ids.run);
  expect(refused).toBe(1);
  const sp = await p.springs();
  expect(sp.info).toEqual([]);
  expect(sp.drawn).toEqual([]);
  const ropes = await p.ev<any[]>("window.__involve.ropes()");
  expect(ropes.filter((r) => r !== null).length).toBe(scene.tendons.cables.length);
  // the one refused request, as the browser reports a failed resource; nothing else
  expect(p.errors.filter((e) => !/422/.test(e)), p.errors.join("\n")).toEqual([]);
  await p.close();
});

/** float32's relative rounding (the pass line's bound for a value read
 *  through the plot and the CSV against tendon.npz's float64). */
const F32 = 2 ** -24;

/** The plot menu's option values, once the first chunk has named the springs. */
async function plotOptions(p: Page): Promise<string[]> {
  await p.page.waitForFunction("document.querySelectorAll('#plotQuantity option[value^=\"spring_force:\"]').length > 0", undefined, { timeout: 60_000 });
  return p.ev<string[]>("[...document.querySelectorAll('#plotQuantity option')].map((o) => o.value)");
}

test("a spring's force and length are plotted and exported, tendon.npz's numbers to float32", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const s = await p.open(ids.run);
    const n: number = s.frames;
    const npz = new Npz(runFile, "tendon.npz");
    const names: string[] = npz.meta().springs;
    expect(names).toEqual(scene.tendons.springs.map((x: { name: string }) => x.name));
    const S = names.length;
    const F = npz.num("spring_force");
    const L = npz.num("spring_length");
    expect(F.length).toBe(n * S);
    // the menu: each spring's force and length, with its unit
    const opts = await plotOptions(p);
    names.forEach((_, k) => {
      expect(opts).toContain(`spring_force:${k}`);
      expect(opts).toContain(`spring_length:${k}`);
    });
    const label = await p.ev<string>("document.querySelector('#plotQuantity option[value=\"spring_force:0\"]').textContent");
    expect(label).toBe(`plot ${names[0]}: spring force, N`);
    // plotted: the strip shown, its line drawn, the value read in N
    await p.page.selectOption("#plotQuantity", "spring_force:0");
    await p.page.waitForFunction("!document.getElementById('plot').hidden && (document.getElementById('plotLine').getAttribute('d') || '').length > 0");
    expect(await p.ev<string>("document.getElementById('plotValue').textContent")).toMatch(/ m?N$/);
    await shoot(p.page, path.join(SHOTS, "spring_force_plotted.png"));
    // exported: the plotted quantity's table, saved by the button
    await showView(p.page, "controls");
    await p.page.click("#exportToggle");
    await p.page.selectOption("#tableWhat", "plot");
    const [dl] = await Promise.all([p.page.waitForEvent("download"), p.page.click("#saveTable")]);
    const file = path.join(SHOTS, `dl_${dl.suggestedFilename()}`);
    await dl.saveAs(file);
    const rows = parseCsv(fs.readFileSync(file, "utf8"));
    expect(rows[0]).toEqual(["t (s)", "frame", `${names[0]}: spring force (N)`]);
    expect(rows.length).toBe(n + 1);
    let exact = 0;
    for (let f = 0; f < n; f++) {
      const want = F[f * S]!;
      const got = Number(rows[f + 1]![2]);
      expect(rows[f + 1]![2], `f${f}`).not.toBe("");
      expect(Math.abs(got - want), `force f${f}: ${got} against ${want}`).toBeLessThanOrEqual(Math.abs(want) * F32);
      if (got === want) exact++;
    }
    console.log(`spring force: ${n} frames within float32 of tendon.npz, ${exact} equal bit for bit`);
    // the other spring's length, in mm and then in inches
    await p.page.selectOption("#plotQuantity", `spring_length:${S - 1}`);
    const mm = parseCsv((await p.ev<{ text: string }>("window.__involve.table('plot')")).text);
    expect(mm[0]).toEqual(["t (s)", "frame", `${names[S - 1]}: spring length (mm)`]);
    for (let f = 0; f < n; f++) {
      const want = L[f * S + S - 1]! * 1000;
      expect(Math.abs(Number(mm[f + 1]![2]) - want), `length f${f}`).toBeLessThanOrEqual(Math.abs(want) * F32);
    }
    await p.ev("window.__involve.setSetting('lengthUnit', 'in')");
    await p.ev("window.__involve.setSetting('forceUnit', 'lbf')");
    const inch = parseCsv((await p.ev<{ text: string }>("window.__involve.table('plot')")).text);
    expect(inch[0]).toEqual(["t (s)", "frame", `${names[S - 1]}: spring length (in)`]);
    expect(Math.abs(Number(inch[n]![2]) - L[(n - 1) * S + S - 1]! / 0.0254)).toBeLessThanOrEqual((L[(n - 1) * S + S - 1]! / 0.0254) * F32);
    await p.page.selectOption("#plotQuantity", "spring_force:0");
    const lbf = parseCsv((await p.ev<{ text: string }>("window.__involve.table('plot')")).text);
    expect(lbf[0]).toEqual(["t (s)", "frame", `${names[0]}: spring force (lbf)`]);
    const last = F[(n - 1) * S]!;
    expect(Math.abs(Number(lbf[n]![2]) - last / 4.4482216152605)).toBeLessThanOrEqual(Math.abs(last / 4.4482216152605) * F32);
    // the read-out's table is the bodies', as before: no spring column
    const ro = parseCsv((await p.ev<{ text: string }>("window.__involve.table('readout')")).text);
    expect(ro[0]!.some((h) => /spring/.test(h)), ro[0]!.join(" | ")).toBe(false);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.page.close();
    await p.ctx.close();
  }
});

test("a spring's length plot draws its min_length and max_length dashed across the strip, its force plot none", async ({ browser }) => {
  // the owner's ruling on F.6's attempt 1: the travel spring_travel judges
  // against, as a cord's tension plot draws its overload limit
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    await plotOptions(p);
    const k = scene.tendons.springs.findIndex((x: { min_length?: number; max_length?: number }) => x.min_length !== undefined && x.max_length !== undefined);
    expect(k, "the fixture has a spring with both bounds").toBeGreaterThanOrEqual(0);
    const sp = scene.tendons.springs[k];
    const lines = (): Promise<{ id: string; vis: string | null; y: number; label: string; hidden: boolean; dash: string; stroke: string }[]> =>
      p.ev(`[...document.querySelectorAll('#plotSvg line[id^="plotLimit"]')].map((l) => {
        const t = document.getElementById(l.id.replace('plotLimit', 'plotLimitLabel'));
        const cs = getComputedStyle(l);
        return { id: l.id, vis: l.getAttribute('visibility'), y: Number(l.getAttribute('y1')), label: t.textContent, hidden: t.hidden, dash: cs.strokeDasharray, stroke: cs.stroke };
      })`);
    await p.page.selectOption("#plotQuantity", `spring_length:${k}`);
    await p.page.waitForFunction("document.querySelectorAll('#plotSvg line[id^=\"plotLimit\"][visibility=\"visible\"]').length === 2", undefined, { timeout: 30_000 });
    // complete, so the range is the run's
    await p.page.waitForFunction("window.__involve.state().complete");
    await p.page.waitForFunction(`window.__involve.plot().values.every((x) => x !== null)`);
    const plot = await p.ev<{ range: [number, number] }>("window.__involve.plot()");
    const [lo, hi] = plot.range;
    const shown = (await lines()).filter((l) => l.vis === "visible");
    expect(shown.map((l) => l.id)).toEqual(["plotLimit", "plotLimit2"]);
    const want = [sp.min_length * 1000, sp.max_length * 1000]; // mm, the settings' default
    expect(lo).toBeLessThanOrEqual(want[0]);
    expect(hi).toBeGreaterThanOrEqual(want[1]);
    shown.forEach((l, j) => {
      const y = 100 - ((want[j]! - lo) / (hi - lo)) * 100;
      expect(Math.abs(l.y - y), `${l.id} at ${l.y}, ${want[j]} mm at ${y}`).toBeLessThanOrEqual(0.01);
      expect(l.hidden).toBe(false);
      expect(l.label).toMatch(new RegExp(`^${j === 0 ? "min" : "max"}_length ${want[j]}(\\.0+)? mm$`));
      // the clone drawn as index.html's line is: dashed, in the error colour
      expect(l.dash).toBe(shown[0]!.dash);
      expect(l.stroke).toBe(shown[0]!.stroke);
    });
    expect(shown[0]!.dash).not.toBe("none");
    console.log(`spring length: ${shown.map((l) => `${l.label} at y ${l.y}`).join(", ")} over [${lo.toFixed(1)}, ${hi.toFixed(1)}] mm`);
    await shoot(p.page, path.join(SHOTS, "spring_length_travel.png"));
    // the force: no rating judges it, so no line
    await p.page.selectOption("#plotQuantity", `spring_force:${k}`);
    await p.page.waitForFunction("document.querySelectorAll('#plotSvg line[id^=\"plotLimit\"][visibility=\"visible\"]').length === 0", undefined, { timeout: 30_000 });
    expect((await lines()).every((l) => l.hidden && l.vis === "hidden")).toBe(true);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.page.close();
    await p.ctx.close();
  }
});

test("a server that refuses the springs' series: the springs not offered, the joints and the cords kept", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    let refused = 0;
    await p.page.route("**/api/turns?*", (r) => {
      if (!r.request().url().includes("springs=1")) return r.continue();
      refused++;
      return r.fulfill({ status: 422, contentType: "application/json", body: JSON.stringify({ detail: [{ type: "extra", loc: ["query", "springs"] }] }) });
    });
    await p.open(ids.run);
    expect(refused).toBeGreaterThan(0);
    const err = await p.ev<{ turns: string | null; joints: string | null; springs: string | null }>("window.__involve.turnsErrors()");
    expect(err.springs).not.toBeNull();
    expect(err.joints).toBeNull();
    expect(err.turns).toBeNull();
    expect(await p.ev("window.__involve.springsMeta()")).toBeNull();
    // the joints were read (the weight's slide), so the springs alone were lost
    const jm = await p.ev<{ dofs: unknown[] } | null>("window.__involve.jointsMeta()");
    expect(jm?.dofs.length ?? 0).toBeGreaterThan(0);
    const opts = await p.ev<string[]>("[...document.querySelectorAll('#plotQuantity option')].map((o) => o.value)");
    expect(opts.some((o) => o.startsWith("spring_"))).toBe(false);
    expect(opts.some((o) => o.startsWith("tension:"))).toBe(true);
    const ropes = await p.ev<any[]>("window.__involve.ropes()");
    expect(ropes.filter((r) => r !== null).length).toBe(scene.tendons.cables.length);
    expect(p.errors.filter((e) => !/422/.test(e)), p.errors.join("\n")).toEqual([]);
  } finally {
    await p.page.close();
    await p.ctx.close();
  }
});
