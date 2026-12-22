// The shipped examples (1.27.0's examples/*.iscene; since rung AN.2
// packed from their sources, support.ts `shippedScene`) in the viewer, each as a
// scene alone and as its run (rung N.4, 1.1.0: the five smoke scenes, ten
// openings; rung J.8, 1.9.0: and the twisted segment's two docs examples,
// a twisted-string actuator and a sheath's stroke, fourteen; rung AH.9,
// 1.23.0: and the mechanism from shapes alone, sixteen), each held to what
// it should show.
//
// The examples are the smoke tests' scenes, packed: tendon scenes with no
// meshes, or few.  Before N.4 a scene alone listed no cords (its cords are
// under `tendons.cables`), a body with no mesh was a dot 1 % of the scene
// (the drum example showed no drum, the capstan no post), and a run with
// no loaded cord printed the scale's floor as its legend.  So, for each of
// the sixteen:
//
// - it opens with no error and a clean console;
// - the cords the page lists, and the count in its info panel, are the
//   scene's own (`cords`, `tendons.cables` before rung AN.6; read from the
//   scene `involve unpack` writes, not from the server);
// - a scene alone draws segments for every cord it has;
// - every wrap and drum node has something drawn at it: its body's mesh,
//   or the shape the viewer draws from the node's geometry (glyphs.ts),
//   at the node's radius less half the cord, and the pixels at the node
//   on screen are not the background;
// - every body with no mesh that gives a `shape` (rung AH.9: the shapes
//   example's four) is drawn as that shape, a mesh of its triangles, and
//   no marker; a wrap on such a body is the part itself, as on a mesh;
// - the stop example's legend says no cord carries load, with no scale;
//   a scene alone's says its routes are as laid.
//
// Screenshots at the first, middle and last frame of each (and the scene
// alone's one) go to out/e2e/examples/, with close-ups of the drum at the
// start and end of its run (it pays out along its pitch: the take-off is
// seen to move along the drawn drum) and of each of the faults example's
// five set-ups.  The runs are made by the suite: each .iscene is copied to
// a temporary root and run there with the binary (a second each).
import { test, expect, type Browser, type BrowserContext, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, showView, startServer, type Server, shoot, shippedScene } from "./support";

const NAMES = ["capstan", "hang", "drum", "stop", "faults", "twisted-string", "sheath", "shapes"] as const;
const SHOTS = path.join(OUT, "examples");
/** A pixel brighter than this (0..255, its brightest channel) is not the
 *  black background. */
const LIT = 24;
/** The text the legend shows for a run with no loaded cord (tension.ts). */
const NO_LOAD = "No cable carries load in this run";

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const scenes = new Map<string, any>();
/** Rung AN.15: the exemplar's folder, a scene built as its parts, and its run's events (time,
 *  kind, where, value). */
const TRIGGER = "docs/examples/24-trigger";
let triggerEvents: string[][] = [];

test.beforeAll(async () => {
  // the reference set is not needed here: the examples are packed from their sources
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-examples-"));
  for (const name of NAMES) {
    const src = shippedScene(name);
    const dst = path.join(tmp, `${name}.iscene`);
    fs.copyFileSync(src, dst);
    // the run beside it (NAME.isim); faults' monitors fire, its exit is still 0
    execFileSync(BINARY, ["run", dst], { stdio: "ignore" });
    expect(fs.existsSync(path.join(tmp, `${name}.isim`)), `${name}.isim`).toBe(true);
    // the scene as written, read here rather than through the server
    const un = path.join(os.tmpdir(), `involve-e2e-unpack-${process.pid}-${name}`);
    fs.rmSync(un, { recursive: true, force: true });
    execFileSync(BINARY, ["unpack", src, "-o", un], { stdio: "ignore" });
    scenes.set(name, JSON.parse(fs.readFileSync(path.join(un, "scene.json"), "utf8")));
    fs.rmSync(un, { recursive: true, force: true });
  }
  // rung AN.15: the exemplar (docs/examples/24-trigger), packed from its folder and run, its
  // scene and its events read from the run as written
  const trig = path.join(tmp, "trigger.iscene");
  execFileSync(BINARY, ["pack", path.join(REPO, TRIGGER, "scene.json"), "-o", trig, "--name", "trigger"], { stdio: "ignore" });
  execFileSync(BINARY, ["run", trig], { stdio: "ignore" });
  const un = path.join(os.tmpdir(), `involve-e2e-unpack-${process.pid}-trigger`);
  fs.rmSync(un, { recursive: true, force: true });
  execFileSync(BINARY, ["unpack", path.join(tmp, "trigger.isim"), "-o", un], { stdio: "ignore" });
  scenes.set("trigger", JSON.parse(fs.readFileSync(path.join(un, "scene.json"), "utf8")));
  triggerEvents = fs.readFileSync(path.join(un, "events.csv"), "utf8").trim().split("\n").slice(1).map((l) => l.split(","));
  fs.rmSync(un, { recursive: true, force: true });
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
  static async make(browser: Browser): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 900 } });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(id: string): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}`);
    // ready (meshes and glyphs in) and complete (every frame, or a scene
    // alone, which has none to load: N.0's gallery hung waiting on one)
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    return this.page.evaluate("window.__involve.state()");
  }
  async seek(i: number): Promise<void> {
    await this.page.evaluate(`window.__involve.seek(${i})`);
    await this.page.waitForFunction(`(() => window.__involve.state().frame === ${i})()`);
    await this.page.waitForTimeout(300);
  }
  /** The brightest channel over a 7 x 7 patch of the canvas round a client point. */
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
        const px = Math.round((x - r.left) * k);
        const py = Math.round((y - r.top) * k);
        const d = g.getImageData(px - 3, py - 3, 7, 7).data;
        let m = 0;
        for (let i = 0; i < d.length; i += 4) m = Math.max(m, d[i]!, d[i + 1]!, d[i + 2]!);
        return m;
      },
      [x, y] as const,
    );
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** The scene's tendon cords. */
const cordsOf = (sc: any): any[] => sc.cords ?? [];

/** What every opening of an example is held to (the file header). */
async function holdTo(p: Page, name: string, kind: "scene" | "run"): Promise<void> {
  const sc = scenes.get(name);
  const cords = cordsOf(sc);
  const st = await p.page.evaluate("window.__involve.state()");
  expect(st.error, `${name} ${kind}: error`).toBeNull();
  // the cords listed are the scene's, by name and number (the Bodies view
  // shown, rung M.1)
  await showView(p.page, "bodies");
  const listed = await p.page.locator("#cableList .component-item .component-name").allInnerTexts();
  expect(listed.length, `${name} ${kind}: cords listed`).toBe(cords.length);
  cords.forEach((c: any, j: number) => expect(listed[j]!.startsWith(c.name), `${name}: ${listed[j]}`).toBe(true));
  await expect(p.page.locator("#info")).toContainText(`Cables: ${cords.length}`);
  // the file tree's open item (rung N.2; the run drop-down before it)
  // gives the listing's count on hover
  const picked = await p.page.locator("#tree [role=treeitem][aria-selected=true]").getAttribute("title");
  expect(picked, `${name} ${kind}: the file tree's open item`).toMatch(new RegExp(`\\b${cords.length} cables?\\b`));
  // every cord drawn
  const dg: any = await p.page.evaluate("window.__involve.digest()");
  expect(dg.cableSegments.length).toBe(cords.length);
  dg.cableSegments.forEach((n: number, j: number) => expect(n, `${name} ${kind}: ${cords[j].name} drawn`).toBeGreaterThan(0));
  // every wrap and drum: its body's mesh, or the glyph drawn from the node
  const glyphs: any[] = await p.page.evaluate("window.__involve.glyphs()");
  const bodies: any[] = sc.bodies;
  // rung AH.9: a body with no mesh that gives a shape is drawn as it, a
  // mesh of its triangles, and no marker (shape.ts, through viewer.setMesh)
  const meshes: any[] = await p.page.evaluate("window.__involve.meshes()");
  const markers: any[] = await p.page.evaluate("window.__involve.markers()");
  bodies.forEach((b: any, i: number) => {
    if (b.mesh || !b.shape) return;
    const m = meshes.find((x) => x.body === i);
    expect(m?.faces ?? 0, `${name} ${kind}: ${b.name} drawn as its shape`).toBeGreaterThan(0);
    expect(markers.some((x) => x.body === i), `${name} ${kind}: ${b.name} has no marker`).toBe(false);
  });
  for (const [j, c] of cords.entries()) {
    for (const [k, n] of c.nodes.entries()) {
      if (n.type !== "wrap" && n.type !== "drum") continue;
      const at = `${name} ${kind}: ${c.name} node ${k} (${n.type} on ${n.body})`;
      const b = bodies.find((x) => x.name === n.body);
      // the part itself: its mesh (loaded: ready), or its shape (above)
      if (b.mesh || b.shape) continue;
      const g = glyphs.find((x) => x.cable === j && x.node === k);
      expect(g, `${at}: nothing drawn`).toBeTruthy();
      expect(g.role).toBe(n.type);
      expect(g.radius).toBeCloseTo(n.radius - c.diameter / 2, 12);
      const pt: any = await p.page.evaluate(`window.__involve.toClient(${g.world.join(",")})`);
      expect(await p.lit(pt.x, pt.y), `${at}: the screen is background there`).toBeGreaterThan(LIT);
    }
  }
  // the legend
  const legend = await p.page.locator("#legend").innerText();
  if (kind === "scene") expect(legend).toContain("routes as laid");
  else if (name === "stop") {
    expect(legend).toContain(NO_LOAD);
    expect(await p.page.locator("#legend .bar").count(), "no scale for a run with no load").toBe(0);
    expect(legend).not.toMatch(/e-\d/); // the floor (1.00e-9) is never printed
  } else {
    // the cables' tension scale, and (rung J.7) a run with a twisted
    // segment adds its stretch scale after it, a bar of its own (J.8: the
    // twisted-string and sheath examples)
    const twisted = cords.some((c: any) => c.nodes.some((n: any) => n.twist));
    expect(await p.page.locator("#legend .bar:not(.stretch-bar)").count(), `${name}: the tension scale`).toBe(1);
    expect(await p.page.locator("#legend .stretch-bar").count(), `${name}: the stretch scale`).toBe(twisted ? 1 : 0);
  }
  expect(p.errors, `${name} ${kind}: console`).toEqual([]);
}

for (const name of NAMES) {
  test(`example as a scene alone: ${name}`, async ({ browser }) => {
    const p = await Page.make(browser);
    try {
      const st = await p.open(`0/${name}.iscene`);
      expect(st.frames).toBe(0);
      expect(st.complete).toBe(true);
      await shoot(p.page, path.join(SHOTS, `${name}.iscene_f0.png`));
      await holdTo(p, name, "scene");
    } finally {
      await p.close();
    }
  });

  test(`example as a run: ${name}`, async ({ browser }) => {
    const p = await Page.make(browser);
    try {
      const st = await p.open(`0/${name}.isim`);
      expect(st.frames).toBeGreaterThan(2);
      for (const f of [0, Math.floor((st.frames - 1) / 2), st.frames - 1]) {
        await p.seek(f);
        await holdTo(p, name, "run");
        await shoot(p.page, path.join(SHOTS, `${name}.isim_f${f}.png`));
      }
    } finally {
      await p.close();
    }
  });
}

test("the drum pays out along its pitch, on the drawn drum", async ({ browser }) => {
  // drum.iscene: a 6 mm drum, pitch 1.2 mm, paying the cord out as it
  // turns (1.27.0's docs/examples.md: "the cord leaving the drum along
  // its pitch").  The take-off (the cord's first point) moves along the drum's
  // axis (world -y) through the run, and stays on the drum drawn for it.
  const p = await Page.make(browser);
  try {
    const st = await p.open("0/drum.isim");
    const takeoff = async (): Promise<number[]> => p.page.evaluate("Array.from(window.__involve.viewer.current.cables[0].points.slice(0, 3))");
    const shots: number[][] = [];
    // start, middle and end: the drum turns 2 whole turns over the run, so
    // its solid anchor line is in the same place at the start and the end
    // and elsewhere in the middle
    for (const f of [0, Math.floor((st.frames - 1) / 2), st.frames - 1]) {
      await p.seek(f);
      await p.page.evaluate("window.__involve.focus(0, 0, 0, 0.04)");
      await p.page.waitForTimeout(400);
      await shoot(p.page, path.join(SHOTS, `drum.isim_closeup_f${f}.png`));
      shots.push(await takeoff());
    }
    const dy = shots[2]![1]! - shots[0]![1]!;
    expect(Math.abs(dy), "the take-off moved along the axis").toBeGreaterThan(0.0005);
    const g: any = (await p.page.evaluate("window.__involve.glyphs()")).find((x: any) => x.role === "drum");
    // the drum's axis is world -y from its point (0, 0, 0): a take-off at
    // world y is at -y along it, inside the drawn span
    for (const t of shots) {
      expect(-t[1]!).toBeGreaterThanOrEqual(g.span[0] - 1e-9);
      expect(-t[1]!).toBeLessThanOrEqual(g.span[1] + 1e-9);
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the faults example's five set-ups, close up", async ({ browser }) => {
  // faults.iscene is five small set-ups spread over 2.5 m (one cord
  // through a wall, one that unwraps from a post, one that folds through
  // a hole, one overloaded, a slide past its stop); at the home view each
  // is a few pixels across, so each is pictured close up for the record
  const p = await Page.make(browser);
  try {
    const st = await p.open("0/faults.isim");
    await p.seek(Math.floor((st.frames - 1) / 2));
    const sc = scenes.get("faults");
    const where: [string, number[]][] = [
      ["through", [-0.5, 0, 0.1]],
      ["unwrap", [0, 0, -0.05]],
      ["fold", [0, 0.2, 0]],
      ["stop", [1, 0, 0]],
      ["strong", [2, 0, -0.1]],
    ];
    expect(cordsOf(sc).map((c: any) => c.name).sort()).toEqual(["fold", "strong", "through", "unwrap"]);
    for (const [label, at] of where) {
      await p.page.evaluate(`window.__involve.focus(${at.join(",")}, 0.35)`);
      await p.page.waitForTimeout(400);
      await shoot(p.page, path.join(SHOTS, `faults.isim_closeup_${label}.png`));
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// Rung AN.15 (2.0.0, item 6): docs/examples/24-trigger, the exemplar of
// building-scenes.md's "The scene as the parts", in the viewer as its
// pre-pack checklist asks: every body drawn by its mesh (the receiver, the
// hammer, the sear, the trigger, the firing pin), no stop's blocks over the
// receiver's lugs (off by default on a body with a mesh), and the parts the
// meshes do not show drawn: the four coils between their seats, the three
// contacts' marks (each where its contact carries force), the primer's
// bumper and the finger's load arrow.  Held (the last frame before the run's
// `contact_open` of `sear_nose`), at the strike (the frame of its
// `contact_close` of `strike`) and at the rest, at 1400 x 900 and at 360 x
// 740 (no sideways scroll), and again cut at the parts' mid-plane (the
// receiver's near wall off), each screenshot in both themes (support.ts's
// shoot) to out/e2e/examples/.
test("the trigger group reads as its parts, at 1400 and 360 px", async ({ browser }) => {
  const sc = scenes.get("trigger");
  const meshed = sc.bodies.filter((b: any) => b.mesh).length;
  expect(meshed, "every body carries its mesh").toBe(sc.bodies.length);
  const strike = triggerEvents.find((e) => e[1] === "contact_close" && e[3]!.startsWith("contact=strike"));
  expect(strike, "the run's strike").toBeTruthy();
  const strikeFrame = Math.round(Number(strike![0]) * sc.scenario.output_rate);
  const release = triggerEvents.find((e) => e[1] === "contact_open" && e[3]!.startsWith("contact=sear_nose"));
  expect(release, "the run's release").toBeTruthy();
  // the last frame the sear holds the hook, the pull at its most before the break
  const heldFrame = Math.round(Number(release![0]) * sc.scenario.output_rate) - 1;
  for (const [w, h] of [[1400, 900], [360, 740]] as const) {
    const narrow = w < 400;
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, ...(narrow ? { isMobile: true, hasTouch: true } : {}) });
    const page = await ctx.newPage();
    const errors: string[] = [];
    page.on("console", (m) => {
      if (m.type() === "error") errors.push(m.text());
    });
    page.on("pageerror", (e) => errors.push(String(e)));
    try {
      await page.goto(`${server.url}?run=${encodeURIComponent("0/trigger.isim")}`);
      await page.waitForFunction(
        "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
        undefined,
        { timeout: 120_000 },
      );
      const st: any = await page.evaluate("window.__involve.state()");
      expect(st.error, "trigger: error").toBeNull();
      for (const [label, f] of [["held", heldFrame], ["strike", strikeFrame], ["rest", st.frames - 1]] as const) {
        await page.evaluate(`window.__involve.seek(${f})`);
        await page.waitForFunction(`(() => window.__involve.state().frame === ${f})()`);
        await page.waitForTimeout(300);
        const meshes: any[] = await page.evaluate("window.__involve.meshes()");
        expect(meshes.length, `${label}: a mesh a body`).toBe(sc.bodies.length);
        expect(meshes.every((m) => m.shown && m.faces > 0), `${label}: every mesh shown`).toBe(true);
        const stops: any = await page.evaluate("window.__involve.stops()");
        expect(stops.stops.length).toBe(sc.stops.length);
        expect(stops.stops.every((x: any) => x.lines === null), `${label}: no stop's blocks over the lugs`).toBe(true);
        const springs: any = await page.evaluate("window.__involve.springs()");
        expect(springs.drawn.length).toBe(sc.springs.length);
        expect(springs.drawn.every((x: any) => x.ends !== null && x.vertices > 0), `${label}: every coil drawn`).toBe(true);
        const contacts: any = await page.evaluate("window.__involve.contacts()");
        expect(contacts.contacts.length).toBe(sc.contacts.length);
        // a contact's mark carries its force: drawn where the frame's normal is above zero, as
        // at every frame but the first (a contact closed from the start has none there)
        expect(
          contacts.contacts.map((x: any) => x.centre !== null),
          `${label}: each contact's mark where it carries force`,
        ).toEqual(contacts.frame.normal.map((n: number) => n > 0));
        expect(contacts.contacts.some((x: any) => x.centre !== null), `${label}: a contact loaded`).toBe(true);
        const forces: any = await page.evaluate("window.__involve.forces()");
        expect(forces.forces.map((x: any) => x.lines !== null), `${label}: the primer drawn`).toEqual([true]);
        const loads: any = await page.evaluate("window.__involve.loads()");
        expect(loads.loads.length).toBe(sc.loads.length);
        expect(loads.loads[0].tip, `${label}: the finger's arrow`).not.toBeNull();
        if (narrow) {
          const sw = await page.evaluate("document.documentElement.scrollWidth");
          expect(sw, "no sideways scroll at 360 px").toBeLessThanOrEqual(w);
        }
        await shoot(page, path.join(SHOTS, `trigger.isim_${label}_${w}.png`));
      }
      // and inside the receiver: the section at the parts' mid-plane (world y = 0), the near
      // half kept off, seen from -y, so the walls stand behind the parts they hold
      await page.evaluate(() => (window as any).__involve.setSection({ mode: "normal", ref: "world:1", offset: 0, flip: true }));
      const sec: any = await page.evaluate("window.__involve.section()");
      expect(sec.plane, "the section's plane").not.toBeNull();
      await page.evaluate(() => (window as any).__involve.lookFrom([0.002, -0.16, -0.004], [0.002, 0, -0.004]));
      for (const [label, f] of [["held", heldFrame], ["strike", strikeFrame], ["rest", st.frames - 1]] as const) {
        await page.evaluate(`window.__involve.seek(${f})`);
        await page.waitForFunction(`(() => window.__involve.state().frame === ${f})()`);
        await page.waitForTimeout(300);
        await shoot(page, path.join(SHOTS, `trigger.isim_${label}_${w}_section.png`));
      }
      expect(errors, "trigger: console").toEqual([]);
    } finally {
      await ctx.close();
    }
  }
});
