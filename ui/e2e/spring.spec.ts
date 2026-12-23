// The linear springs in the viewer (1.6.0): a spring scene alone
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
// The view does not move when the springs load (since 1.2.0 nothing but
// the user's own view controls moves the view): the run opened with
// `/api/nodes` answered without its springs and with them puts the camera and the model's framing in the same place
// to the float.  A server before 1.6.0 refuses `springs` (422): the app
// asks again without it and draws the cords, no springs, nothing else
// failing.
//
// 1.7.0: a spring is a quantity of the plot as a cord is.  The
// run's menu offers each spring's force and length once the first chunk
// has named them (/api/turns?springs=1); the strip draws the force; the
// CSV export's "the plotted quantity" is tendon.npz's `spring_force` to
// float32 at every frame (its header in the settings' units, N or lbf) and
// `spring_length` in the settings' length.  A server that refuses the
// springs' series (422) costs those quantities alone: the joints' forces
// are still read and the cords drawn.
//
// 1.8.0 (a spring has every popup surface a body has, but the opacity
// slider): a spring clicked brings up the
// selection popup with its row's controls, its name, the show box and
// Hide, no opacity slider; Hide hides it and lets the selection go
// (selection.spec.ts holds the rest: the box and the row's as one state
// across a reload, the row's and Frame's anchor).  Screenshots, in both themes, at 1400 x 900 and at 360 x 740,
// go to out/e2e/spring/.
//
// 2.0.0: springs as the real spring.  The scene of
// every form (fixtures/forms.json), alone, at 1400 x 900 and 360 x 740 in
// both themes: each spring and joint spring is drawn as its `form` (a
// helical coil, a spiral, a leaf, a strut) and the pure damper as its
// damper, each at the scene's sizes (a spiral's outer radius, a leaf's tip
// and width, a strut's barrel and rod), its tooltip naming its form; the
// screenshots forms-1400 and forms-360 in both themes.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, startServer, type Server, shoot, showView } from "./support";
import { parseCsv } from "../src/export";
import { DEFAULT_COIL_SCENE_FRACTION, END_TAPER_TURNS, POINTS_PER_TURN } from "../src/spring";
import { HAIRLINE_BELOW_PX } from "../src/camera";
import { RADIAL } from "../src/tube";

const SHOTS = path.join(OUT, "spring");
const FIXTURE = path.join(REPO, "ui", "e2e", "fixtures", "spring.json");
/** A pixel brighter than this (0..255, its brightest channel) is not the
 *  black background (examples.spec.ts's measure). */
const LIT = 24;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { scene: "", run: "", issue: "", sized: "", forms: "" };
/** 2.0.0: a spring of each drawn form (fixtures/forms.json), a scene
 *  alone. */
const FORMS = path.join(REPO, "ui", "e2e", "fixtures", "forms.json");
const forms = JSON.parse(fs.readFileSync(FORMS, "utf8"));
/** Issue 0002's minimal scene (fixtures/README.md), and the sizes the
 *  suite's sized copy gives its spring (1.7.0): a 6 mm coil of 0.6 mm
 *  wire, 12 active turns, a soft extension spring's proportions. */
const ISSUE = path.join(REPO, "ui", "e2e", "fixtures", "issue-0002-minimal.iscene");
const SIZED = { diameter: 0.006, wire_diameter: 0.0006, turns: 12 };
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
  // 1.7.0: issue 0002's scene run as it is, and its sized copy (the
  // scene unpacked, the spring given its sizes, the version a scene that
  // gives one is written at) run beside it
  fs.mkdirSync(path.join(tmp, "issue"));
  fs.copyFileSync(ISSUE, path.join(tmp, "issue", "issue.iscene"));
  execFileSync(BINARY, ["run", path.join(tmp, "issue", "issue.iscene")], { stdio: "ignore" });
  const unpacked = path.join(os.tmpdir(), `involve-e2e-issue-${process.pid}`);
  fs.rmSync(unpacked, { recursive: true, force: true });
  execFileSync(BINARY, ["unpack", ISSUE, "-o", unpacked], { stdio: "ignore" });
  const sized = JSON.parse(fs.readFileSync(path.join(unpacked, "scene.json"), "utf8"));
  fs.rmSync(unpacked, { recursive: true, force: true });
  expect(sized.springs[0].diameter, "the issue's scene gives no size").toBeUndefined();
  Object.assign(sized.springs[0], SIZED);
  sized.involve_scene = 19; // 5 before 2.0.0: `involve run` now refuses versions 1 to 18
  fs.mkdirSync(path.join(tmp, "sized"));
  fs.writeFileSync(path.join(tmp, "sized", "scene.json"), JSON.stringify(sized, null, 1));
  execFileSync(BINARY, ["run", path.join(tmp, "sized", "scene.json")], { stdio: "ignore" });
  // 2.0.0: the scene of every form, alone (nothing to run: the forms are its drawing)
  fs.mkdirSync(path.join(tmp, "forms"));
  fs.copyFileSync(FORMS, path.join(tmp, "forms", "scene.json"));
  expect(fs.existsSync(path.join(tmp, "run", "run.isim")), "run.isim").toBe(true);
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  ids.scene = list.runs.find((r) => r.path.startsWith("alone/"))?.id ?? "";
  ids.run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  ids.issue = list.runs.find((r) => r.path.startsWith("issue/") && r.kind !== "scene")?.id ?? "";
  ids.sized = list.runs.find((r) => r.path.startsWith("sized/") && r.kind !== "scene")?.id ?? "";
  ids.forms = list.runs.find((r) => r.path.startsWith("forms/"))?.id ?? "";
  expect(ids.forms, JSON.stringify(list)).not.toBe("");
  expect(ids.issue, JSON.stringify(list)).not.toBe("");
  expect(ids.sized, JSON.stringify(list)).not.toBe("");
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
  springs(): Promise<{ drawn: { name: string; ends: number[][] | null; radius: number; meshRadius: number; middle: number[] | null; vertices: number; size: any; wireRadius: number; line: number[]; hairline: number }[]; info: any[] }> {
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
const springsOf = (): any[] => scene.springs;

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

test("1.8.0: a spring clicked brings up its popup, its row's controls (its name, the show box and Hide, no slider); Hide hides it and lets go", async ({ browser }) => {
  const p = await Page.make(browser);
  await p.open(ids.run);
  const sp = await p.springs();
  const e = sp.drawn[0]!.ends!;
  const at = await p.toClient([0, 1, 2].map((i) => (e[0]![i]! + e[1]![i]!) / 2));
  await p.page.mouse.click(at.x, at.y);
  await p.page.waitForTimeout(200);
  const sel = await p.ev<{ key: string }>("window.__involve.selection()");
  expect(sel.key, "the hang chosen").toBe("spring:0");
  const pop = await p.ev<{ open: boolean; seen: boolean; title: string; opacity: number | null; shown: boolean; labels: string[]; anchor: string }>("window.__involve.popup()");
  expect(pop.open && pop.seen, "its popup up").toBe(true);
  expect(pop.title).toBe(sp.drawn[0]!.name);
  expect(pop.opacity, "no slider: a spring has a wire, not an opacity").toBeNull();
  expect(pop.shown).toBe(true);
  expect(pop.labels).toEqual([`show ${sp.drawn[0]!.name}`, `Hide ${sp.drawn[0]!.name}`]);
  expect(pop.anchor, "beside the point of the coil clicked").toBe("along");
  await p.shot("run-popup");
  await p.page.locator("#popupHide").click();
  await p.page.waitForTimeout(100);
  expect((await p.springs()).drawn[0]!.ends, "Hide hides the spring").toBeNull();
  expect(await p.ev<boolean[]>("window.__involve.springMarks().visible")).toEqual([false, ...sp.drawn.slice(1).map(() => true)]);
  expect((await p.ev<{ key: string }>("window.__involve.selection()")).key, "and lets go").toBe("");
  expect((await p.ev<{ open: boolean }>("window.__involve.popup()")).open, "the popup gone").toBe(false);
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

/** The query's `springs` parameter and not `joint_springs` (1.14.0),
 *  which a substring match on "springs=" also hits. */
const SPRINGS_PARAM = /[?&]springs=/;

test("a server that refuses springs: the cords drawn, no springs, the app goes on", async ({ browser }) => {
  const p = await Page.make(browser);
  let refused = 0;
  await p.page.route("**/api/nodes?*", (r) => {
    // the `springs` parameter itself: 1.14.0's app also asks
    // `joint_springs=1`, a parameter of its own that a substring match
    // would refuse too (and every fallback request after it)
    if (!SPRINGS_PARAM.test(r.request().url())) return r.continue();
    refused++;
    return r.fulfill({ status: 422, contentType: "application/json", body: JSON.stringify({ detail: [{ type: "extra", loc: ["query", "springs"] }] }) });
  });
  await p.open(ids.run);
  expect(refused).toBe(1);
  const sp = await p.springs();
  expect(sp.info).toEqual([]);
  expect(sp.drawn).toEqual([]);
  const ropes = await p.ev<any[]>("window.__involve.ropes()");
  expect(ropes.filter((r) => r !== null).length).toBe(scene.cords.length);
  // the one refused request, as the browser reports a failed resource; nothing else
  expect(p.errors.filter((e) => !/422/.test(e)), p.errors.join("\n")).toEqual([]);
  await p.close();
});

/** float32's relative rounding (the bound for a value read through the
 *  plot and the CSV against tendon.npz's float64). */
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
    expect(names).toEqual(scene.springs.map((x: { name: string }) => x.name));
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
  // the travel spring_travel judges against, drawn as a cord's tension
  // plot draws its overload limit (1.7.0)
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    await plotOptions(p);
    const k = scene.springs.findIndex((x: { min_length?: number; max_length?: number }) => x.min_length !== undefined && x.max_length !== undefined);
    expect(k, "the fixture has a spring with both bounds").toBeGreaterThanOrEqual(0);
    const sp = scene.springs[k];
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
      if (!SPRINGS_PARAM.test(r.request().url())) return r.continue();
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
    expect(ropes.filter((r) => r !== null).length).toBe(scene.cords.length);
    expect(p.errors.filter((e) => !/422/.test(e)), p.errors.join("\n")).toEqual([]);
  } finally {
    await p.page.close();
    await p.ctx.close();
  }
});

// ---- 1.7.0: every cable and spring at its true size; issue 0002's coil ----

type V = [number, number, number];
const sub3 = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const len3 = (a: V): number => Math.hypot(a[0], a[1], a[2]);
const pt = (a: number[], k: number): V => [a[3 * k]!, a[3 * k + 1]!, a[3 * k + 2]!];

/** A drawn spring's coil held to issue 0002's two faults, at the frame
 *  shown: its first and last points are its attachment points (float32),
 *  no segment of its centre line is longer than a chord of a full-radius
 *  turn at its pitch (1.6.0's leg was 8 % of the length, ten to twenty
 *  chords), and its radius rises from the axis over the end turn's taper
 *  at each end.  Returns the numbers for the log. */
function noLeg(d: Awaited<ReturnType<Page["springs"]>>["drawn"][number], label: string): { longest: number; bound: number; L: number } {
  const e = d.ends!.map((x) => x as V);
  const line = d.line;
  const n = line.length / 3;
  const L = len3(sub3(e[1]!, e[0]!));
  const u: V = sub3(e[1]!, e[0]!).map((x) => x / L) as V;
  const radial = (p: V): number => {
    const q = sub3(p, e[0]!);
    const a = q[0] * u[0] + q[1] * u[1] + q[2] * u[2];
    return Math.sqrt(Math.max(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] - a * a, 0));
  };
  const f32 = (x: number): number => Math.fround(x);
  for (let i = 0; i < 3; i++) {
    expect(pt(line, 0)[i], `${label}: the coil starts at its first end`).toBe(f32(e[0]![i]!));
    expect(pt(line, n - 1)[i], `${label}: the coil ends at its second end`).toBe(f32(e[1]![i]!));
  }
  const R = d.radius - d.wireRadius;
  const turns = d.size.turns as number;
  // a float32 unit of the largest coordinate, a few times, for the sums
  const ulp = 8 * 2 ** -23 * Math.max(...e.flat().map(Math.abs), R);
  const bound = Math.hypot(2 * R * Math.sin(Math.PI / POINTS_PER_TURN), L / turns / POINTS_PER_TURN) + ulp;
  let longest = 0;
  for (let k = 1; k < n; k++) longest = Math.max(longest, len3(sub3(pt(line, k), pt(line, k - 1))));
  expect(longest, `${label}: no segment longer than a turn's chord (no leg)`).toBeLessThanOrEqual(bound);
  const taper = END_TAPER_TURNS * POINTS_PER_TURN;
  for (let k = 1; k <= taper; k++) {
    expect(radial(pt(line, k)), `${label}: the radius rises from the first end, point ${k}`).toBeGreaterThan(radial(pt(line, k - 1)));
    expect(radial(pt(line, n - 1 - k)), `${label}: the radius rises from the second end, point ${k}`).toBeGreaterThan(radial(pt(line, n - k)));
  }
  expect(radial(pt(line, Math.floor(n / 2))), `${label}: the coil's radius between the tapers`).toBeCloseTo(R, 6);
  return { longest, bound, L };
}

test("issue 0002: the coil closes onto its ends with no leg at the first and last frame, drawn at the scene's diameter", async ({ browser }) => {
  const p = await Page.make(browser);
  const log: string[] = [];
  try {
    // the sized copy: the scene's diameter, wire and turns
    const st = await p.open(ids.sized);
    const last = st.frames - 1;
    expect(last).toBeGreaterThan(0);
    let lays: number[] = [];
    for (const f of [0, last]) {
      await p.seek(f);
      const d = (await p.springs()).drawn[0]!;
      const label = `sized, frame ${f}`;
      expect(d.size.from, label).toEqual({ diameter: "scene", wire: "scene", turns: "scene" });
      expect([d.size.diameter, d.size.wire, d.size.turns]).toEqual([SIZED.diameter, SIZED.wire_diameter, SIZED.turns]);
      // the drawn radius: the helix's plus half the wire, the scene's
      // diameter / 2; and read back from the tube's uploaded vertices, the
      // farthest from the axis: within a ring's polygon under it, and over
      // it by no more than the tube's mitre at a corner of the centre line
      // (tube.ts widens a joint's ring by 1 / cos of half the turn, here
      // at most 2 pi / POINTS_PER_TURN, so the wall keeps its thickness;
      // the chords between the corners lie inside the helix by far more)
      expect(d.radius, `${label}: the coil's outer radius`).toBeCloseTo(SIZED.diameter / 2, 12);
      const w2 = SIZED.wire_diameter / 2;
      const ringSag = w2 * (1 - Math.cos(Math.PI / RADIAL));
      const mitre = w2 * (1 / Math.cos(Math.PI / POINTS_PER_TURN) - 1);
      const f32 = 4 * 2 ** -23 * 0.5;
      expect(d.meshRadius, `${label}: the tube's vertices no farther than diameter / 2 and a corner's mitre`).toBeLessThanOrEqual(SIZED.diameter / 2 + mitre + f32);
      expect(d.meshRadius, `${label}: the tube's vertices reach diameter / 2 within a ring's sag`).toBeGreaterThanOrEqual(SIZED.diameter / 2 - ringSag - f32);
      const r = noLeg(d, label);
      lays.push(r.L);
      log.push(`${label}: length ${(r.L * 1000).toFixed(2)} mm, pitch ${((r.L / SIZED.turns) * 1000).toFixed(3)} mm (length / ${SIZED.turns} turns), outer radius ${(d.radius * 1000).toFixed(4)} mm (scene ${(SIZED.diameter * 500).toFixed(4)}), tube's farthest vertex ${(d.meshRadius * 1000).toFixed(4)} mm (a mitre ${(mitre * 1000).toFixed(4)} mm allowed), longest step ${(r.longest * 1000).toFixed(4)} mm of ${(r.bound * 1000).toFixed(4)} allowed`);
      const tip = await p.hover(0, 0.5);
      expect(tip.text, label).toContain("the scene's sizes");
      expect(tip.text, label).toMatch(/drawn 6(\.0+)? mm across, wire 0\.60* mm, 12 turns/);
    }
    // stretched about six times: the pitch opened with it, the radius kept
    expect(lays[1]! / lays[0]!).toBeGreaterThan(4);
    await p.shot("issue-sized-last");

    // the issue's scene as it is: no size given, the viewer's rule, the
    // same at both frames whatever the length
    await p.open(ids.issue);
    const size = await p.ev<number>("window.__involve.viewer.size");
    const diam: number[] = [];
    for (const f of [0, last]) {
      await p.seek(f);
      const d = (await p.springs()).drawn[0]!;
      const label = `as filed, frame ${f}`;
      expect(d.size.from, label).toEqual({ diameter: "viewer", wire: "viewer", turns: "viewer" });
      expect(d.size.diameter, label).toBeCloseTo(DEFAULT_COIL_SCENE_FRACTION * size, 12);
      diam.push(d.size.diameter);
      const r = noLeg(d, label);
      log.push(`${label}: length ${(r.L * 1000).toFixed(2)} mm, the viewer's diameter ${(d.size.diameter * 1000).toFixed(3)} mm (${DEFAULT_COIL_SCENE_FRACTION} of the scene's ${(size * 1000).toFixed(1)} mm), longest step ${(r.longest * 1000).toFixed(4)} mm of ${(r.bound * 1000).toFixed(4)}`);
      const tip = await p.hover(0, 0.5);
      expect(tip.text, label).toContain("the viewer's size: the scene gives none");
    }
    expect(diam[1]).toBe(diam[0]);
    await p.shot("issue-as-filed-last");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    console.log(`issue 0002's coil, as filed and sized:\n  ${log.join("\n  ")}`);
    await p.close();
  }
});

/** A tube's diameter `w` (m) at world point `at` across the screen, in CSS
 *  pixels, measured apart from the viewer's rule: the point and the point
 *  moved by `w` square to both the tube's `axis` and the line of sight
 *  (from the camera, put in the world's metres), each projected by the
 *  page (toClient), their distance apart. */
async function onScreen(p: Page, at: V, axis: V, w: number): Promise<number> {
  const eye = await p.ev<V>("(() => { const v = window.__involve.viewer; v.world.updateMatrixWorld(true); return v.world.worldToLocal(v.camera.position.clone()).toArray(); })()");
  const sight = sub3(at, eye);
  const n: V = [axis[1] * sight[2] - axis[2] * sight[1], axis[2] * sight[0] - axis[0] * sight[2], axis[0] * sight[1] - axis[1] * sight[0]];
  const k = w / len3(n);
  const c = await p.toClient(at);
  const q = await p.toClient([at[0] + k * n[0], at[1] + k * n[1], at[2] + k * n[2]]);
  return Math.hypot(q.x - c.x, q.y - c.y);
}

/** The hairline as the rule draws it for a tube `px` across (measured by
 *  onScreen at its middle): on every segment well under the threshold,
 *  on none well over it; within a tenth of it the segments' own depths
 *  decide, so only the count's range is held (the log says which). */
function agrees(px: number, on: number, segs: number, what: string): string {
  if (px < 0.9 * HAIRLINE_BELOW_PX) expect(on, `${what}: ${px.toFixed(2)} px, the hairline on every segment`).toBe(segs);
  else if (px > HAIRLINE_BELOW_PX / 0.9) expect(on, `${what}: ${px.toFixed(2)} px, no hairline`).toBe(0);
  else expect(on).toBeLessThanOrEqual(segs);
  return `${what} ${px.toFixed(2)} px, hairline on ${on} of ${segs}`;
}

/** The hairline's segments and the tubes' sizes as drawn now, with the
 *  spring's wire and the cord on screen at their middles (px). */
async function sizes(p: Page): Promise<{ hair: any; spring: any; cordR0: number; wirePx: number; cordPx: number; cordMid: V; cordAxis: V; segs: number; cordSegs: number }> {
  const hair = await p.ev<any>("window.__involve.hairlines()");
  const spring = (await p.springs()).drawn[0]!;
  const cables = await p.ev<any[]>("window.__involve.viewer.cablesDrawn()");
  const rope = (await p.ev<any[]>("window.__involve.ropes()"))[0];
  const pts: number[] = Array.from(rope.points as number[]);
  const nPts = pts.length / 3;
  const a = pt(pts, 0);
  const b = pt(pts, nPts - 1);
  const cordMid: V = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
  const cordAxis = sub3(b, a);
  const e = spring.ends!.map((x) => x as V);
  const wirePx = await onScreen(p, spring.middle as V, sub3(e[1]!, e[0]!), 2 * spring.wireRadius);
  const cordPx = await onScreen(p, cordMid, cordAxis, 2 * cables[0].r0);
  return { hair, spring, cordR0: cables[0].r0, wirePx, cordPx, cordMid, cordAxis, segs: spring.line.length / 3 - 1, cordSegs: nPts - 1 };
}

test("every cable and spring at its true size: the hairline at the home view, the tube alone close up; the width control said", async ({ browser }) => {
  const cord = 0; // the issue's one cord, "pull", 1 mm
  const log: string[] = [];
  // the page in each theme (the rule and the words the same in both); the
  // screenshots once, shoot() taking each in both themes
  for (const theme of ["dark", "light"] as const) {
    const p = await Page.make(browser, { colorScheme: theme });
    try {
      const st = await p.open(ids.sized);
      await p.seek(st.frames - 1);
      // the home view: the 0.6 mm wire under two pixels on screen, so it
      // carries the hairline over its length; the 1 mm cord about two
      // (measured: 1.99 px at 1400 x 900), held to the rule, and outright
      // at 360 px below
      const home = await sizes(p);
      expect(home.spring.wireRadius, "the wire at its true radius").toBeCloseTo(SIZED.wire_diameter / 2, 15);
      expect(home.cordR0, "the cord at its true radius").toBeCloseTo(0.001 / 2, 15);
      expect(home.wirePx).toBeLessThan(0.9 * HAIRLINE_BELOW_PX);
      expect(home.hair.width).toBe(1.5);
      expect(home.hair.bySpring[0], "the spring's hairline at the home view, every segment").toBe(home.segs);
      const cordAt = agrees(home.cordPx, home.hair.byCable[cord], home.cordSegs, "the cord");
      // the colour reads: the cord's and the coil's middles lit
      const cm = await p.toClient(home.cordMid);
      const sm = await p.toClient(home.spring.middle as V);
      if (theme === "dark") {
        expect(await p.lit(cm.x, cm.y), "the cord's hairline lit at the home view").toBeGreaterThan(LIT);
        expect(await p.lit(sm.x, sm.y), "the coil's hairline lit at the home view").toBeGreaterThan(LIT);
      }
      await p.page.mouse.move(5, 450);
      if (theme === "dark") await p.shot(`sizes-home`);
      log.push(`${theme} home: wire ${home.wirePx.toFixed(2)} px on screen, hairline on ${home.hair.bySpring[0]} of ${home.segs} spring segments; ${cordAt}`);

      // close up on the coil: the wire about 12 px across, the tube alone,
      // its radius what it was at the home view
      const fov = await p.ev<number>("window.__involve.viewer.camera.fov");
      const H = (await p.page.locator("#view").boundingBox())!.height;
      const closeFor = (w: number, px: number): number => (w * H) / (px * 2 * Math.tan((fov * Math.PI) / 360));
      const sm3 = home.spring.middle as V;
      await p.ev(`window.__involve.focus(${sm3.join(",")}, ${closeFor(SIZED.wire_diameter, 12)})`);
      await p.page.waitForTimeout(500);
      const near = await sizes(p);
      expect(near.wirePx).toBeGreaterThan(HAIRLINE_BELOW_PX / 0.9);
      expect(near.hair.bySpring[0], "no hairline on the spring close up").toBe(0);
      expect(near.spring.wireRadius, "the wire's radius the same close up").toBe(home.spring.wireRadius);
      expect(near.spring.radius, "the coil's radius the same close up").toBe(home.spring.radius);
      if (theme === "dark") await p.shot(`sizes-coil-close`);
      // close up on the cord
      await p.ev(`window.__involve.focus(${home.cordMid.join(",")}, ${closeFor(0.001, 12)})`);
      await p.page.waitForTimeout(500);
      const nearCord = await sizes(p);
      expect(nearCord.cordPx).toBeGreaterThan(HAIRLINE_BELOW_PX / 0.9);
      expect(nearCord.hair.byCable[cord], "no hairline on the cord close up").toBe(0);
      expect(nearCord.cordR0, "the cord's radius the same close up").toBe(home.cordR0);
      if (theme === "dark") await p.shot(`sizes-cord-close`);
      log.push(`${theme} close: wire ${near.wirePx.toFixed(1)} px (hairline ${near.hair.bySpring[0]}), cord ${nearCord.cordPx.toFixed(1)} px (hairline ${nearCord.hair.byCable[cord]})`);

      // the width control: "drawn N× its diameter", 1x by default; at 3x
      // the card and both tooltips say so, and the tubes are three times
      await showView(p.page, "controls");
      expect(await p.ev<string>("document.querySelector('#thicknessVal').textContent")).toBe("drawn 1× its diameter");
      const card1 = await p.ev<string>("document.querySelector('#infoText').textContent");
      expect(card1).not.toContain("×");
      await p.ev("(() => { const t = document.querySelector('#thickness'); t.value = '3'; t.dispatchEvent(new Event('input')); })()");
      await p.page.waitForTimeout(200);
      expect(await p.ev<string>("document.querySelector('#thicknessVal').textContent")).toBe("drawn 3× its diameter");
      const card3 = await p.ev<string>("document.querySelector('#infoText').textContent");
      expect(card3).toContain("Cables: 1");
      expect(card3).toContain("drawn 3× its diameter");
      expect(card3).toContain("wire drawn 3× its diameter");
      const wide = await sizes(p);
      expect(wide.spring.wireRadius).toBeCloseTo((3 * SIZED.wire_diameter) / 2, 15);
      expect(wide.cordR0).toBeCloseTo((3 * 0.001) / 2, 15);
      // the tooltips, at the home view again
      await p.page.click("#home");
      await p.page.waitForTimeout(500);
      const tip = await p.hover(0);
      expect(tip.text).toContain("wire drawn 3× its diameter");
      const w = await sizes(p);
      const at = await p.toClient(w.cordMid);
      await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(200);
      const cordTip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      expect(cordTip.text).toContain("pull");
      expect(cordTip.text).toContain("drawn 3× its diameter");
      if (theme === "dark") await p.shot(`sizes-width3`);
      await p.ev("(() => { const t = document.querySelector('#thickness'); t.value = '1'; t.dispatchEvent(new Event('input')); })()");
      await p.page.waitForTimeout(200);
      await p.page.mouse.move(5, 450);
      await p.page.mouse.move(at.x, at.y);
      await p.page.waitForTimeout(200);
      expect((await p.ev<{ text: string }>("window.__involve.tooltip()")).text).not.toContain("×");
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  }
  // 360 px: the hairline still carries the colour on a phone's width
  const m = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true });
  try {
    await m.open(ids.sized);
    const s = await sizes(m);
    expect(s.wirePx).toBeLessThan(0.9 * HAIRLINE_BELOW_PX);
    expect(s.cordPx).toBeLessThan(0.9 * HAIRLINE_BELOW_PX);
    expect(s.hair.bySpring[0]).toBe(s.segs);
    expect(s.hair.byCable[0], "the cord's hairline at the home view at 360 px").toBe(s.cordSegs);
    const cm = await m.toClient(s.cordMid);
    expect(await m.lit(cm.x, cm.y), "the cord's hairline lit at 360 px").toBeGreaterThan(LIT);
    const sm = await m.toClient(s.spring.middle as V);
    expect(await m.lit(sm.x, sm.y), "the coil's hairline lit at 360 px").toBeGreaterThan(LIT);
    await m.shot("sizes-home-360");
    log.push(`360 px home: wire ${s.wirePx.toFixed(2)} px, hairline on ${s.hair.bySpring[0]} of ${s.segs}; cord ${s.cordPx.toFixed(2)} px, hairline on ${s.hair.byCable[0]} of ${s.cordSegs}`);
    expect(m.errors, m.errors.join("\n")).toEqual([]);
  } finally {
    await m.close();
    console.log(`every cable and spring at its true size:\n  ${log.join("\n  ")}`);
  }
});

// ---- 2.0.0: springs as the real spring ------------------------------------------------

/** A joint spring as drawn (viewer.ts jointSpringsDrawn). */
type JsDrawn = { name: string; centre: number[] | null; colour: string | null; form: string | null; segments: number[][] };

test("each spring drawn as its form, at 1400 and 360 px in both themes, at the scene's sizes, named under the pointer", async ({ browser }) => {
  const byName = new Map<string, any>(forms.springs.map((x: any) => [x.name, x]));
  const log: string[] = [];
  for (const [w, h] of [
    [1400, 900],
    [360, 740],
  ] as const) {
    for (const theme of ["dark", "light"] as const) {
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: theme });
      try {
        await p.open(ids.forms);
        // the springs between two points: a coil, a leaf's band, a strut's barrel and rod
        const sp = await p.springs();
        const point = Object.fromEntries(sp.drawn.map((d: any) => [d.name, d]));
        expect(Object.keys(point).sort()).toEqual(["lift", "pull", "reed"]);
        expect([point.pull.form, point.reed.form, point.lift.form]).toEqual(["helical", "leaf", "strut"]);
        for (const d of sp.drawn as any[]) {
          expect(d.vertices, `${d.name}: a tube`).toBeGreaterThan(0);
          if (theme === "dark") {
            const m = await p.toClient(d.middle);
            expect(await p.lit(m.x, m.y), `${w} px: ${d.name} on screen at its middle`).toBeGreaterThan(LIT);
          }
        }
        // the leaf: one band 12 mm across, 1 mm thick (the width control's factor 1 at the start)
        expect(point.reed.band).toBeCloseTo(byName.get("reed").width / 2, 9);
        expect(point.reed.radii).toEqual([byName.get("reed").wire_diameter / 2]);
        // the strut: its barrel 20 mm across for its 90 mm, then its 8 mm rod
        const lift = byName.get("lift");
        expect(point.lift.radii[0]).toBeCloseTo(lift.diameter / 2, 9);
        expect(point.lift.radii[1]).toBeCloseTo(lift.rod / 2, 9);
        const e = point.lift.ends as number[][];
        const barrelEnd = point.lift.line.slice(3, 6) as number[];
        expect(Math.hypot(barrelEnd[0]! - e[0]![0]!, barrelEnd[1]! - e[0]![1]!, barrelEnd[2]! - e[0]![2]!)).toBeCloseTo(lift.length, 6);
        // the joint springs: a coil at its length, a spiral, a leaf, a strut, the damper
        const js = ((await p.ev<{ springs: JsDrawn[] }>("window.__involve.jointSprings()")).springs);
        const joint = Object.fromEntries(js.map((d) => [d.name, d]));
        expect(js.map((d) => `${d.name} ${d.form}`).sort()).toEqual(["blade leaf", "clock spiral", "coil helical", "dashpot damper", "gas strut"]);
        const far = (d: JsDrawn): number => Math.max(...d.segments.map((q) => Math.hypot(q[0]! - d.centre![0]!, q[1]! - d.centre![1]!, q[2]! - d.centre![2]!)));
        for (const d of js) expect(d.segments.length, `${d.name}: drawn`).toBeGreaterThan(0);
        // the spiral's outer radius: (diameter - wire) / 2, flat in the plane normal to z
        const clock = byName.get("clock");
        expect(far(joint.clock!)).toBeCloseTo((clock.diameter - clock.wire_diameter) / 2, 6);
        expect(Math.max(...joint.clock!.segments.map((q) => Math.abs(q[2]! - joint.clock!.centre![2]!)))).toBeLessThan(1e-9);
        // the leaf's tip: its length along the blade, its corners its width and thickness off it
        const blade = byName.get("blade");
        expect(far(joint.blade!)).toBeCloseTo(Math.hypot(blade.length, blade.width / 2, blade.wire_diameter / 2), 6);
        // the coil: its extent along the axis (z) the scene's length, whatever its turns
        const coilZ = joint.coil!.segments.map((q) => q[2]!);
        expect(Math.max(...coilZ) - Math.min(...coilZ)).toBeCloseTo(byName.get("coil").length, 6);
        // the strut's and the damper's barrels on their slides' axes (x), at the scene's diameter
        for (const n of ["gas", "dashpot"]) {
          const d = joint[n]!;
          const off = Math.max(...d.segments.map((q) => Math.hypot(q[1]! - d.centre![1]!, q[2]! - d.centre![2]!)));
          expect(off, `${n}: its barrel's radius`).toBeCloseTo(byName.get(n).diameter / 2, 6);
          const xs = d.segments.map((q) => q[0]! - d.centre![0]!);
          expect(Math.min(...xs), `${n}: its barrel from -length/2`).toBeCloseTo(-byName.get(n).length / 2, 6);
          expect(Math.max(...xs), `${n}: its rod out to its length`).toBeCloseTo(byName.get(n).length, 6);
        }
        // the tooltip names a form other than the coil
        const tip = await p.hover(2);
        expect(tip.pick.spring).toBe(2);
        expect(tip.text).toContain("a strut: barrel");
        expect(tip.text).toContain("(the scene's)");
        const leafTip = await p.hover(1);
        expect(leafTip.text).toContain("a leaf between its ends");
        await p.page.mouse.move(5, h / 2);
        await p.page.waitForTimeout(150);
        if (theme === "dark") await p.shot(`forms-${w}`);
        expect(p.errors, p.errors.join("\n")).toEqual([]);
        log.push(`${w} px ${theme}: ${sp.drawn.length} springs and ${js.length} joint springs drawn as their forms`);
      } finally {
        await p.close();
      }
    }
  }
  console.log(log.join("\n"));
});
