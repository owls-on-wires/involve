// The view and the camera (rung M.2, 1.2.0): the walks' view items, each
// read on a named example as a number.
//
// 1. An event placed in 3-D: every event of the shipped faults run chosen
//    in turn, its mark names what its events.csv row names - the cord by
//    the `where`'s part, the segment or node by its value, the body - and
//    the view draws it (a sleeve over the segment's span, a box round the
//    body, a dot at a node's point), gone with the event.
// 2. The orthographic toggle in the View's Camera section: Reset view and
//    the standard views keep it; a cord is picked under it as before; the
//    view's bottom, under the dock's empty width, still the canvas's.
// 3. The ruler on the relay as a scene alone: the distance between two
//    bodies' frames reads the scene's own positions to 1e-6 m, in mm and
//    in inches; an angle among three frames to 1e-6 deg; a point off any
//    frame or cord snaps to the surface under it.
// 4. The body chosen boxed in 3-D, and Escape lets it go (then closes the
//    column); a turn wound on the relay's drum names its place and a click
//    on it chooses the drum.
// 5. "+" a fixed fraction a press; Settings' Up warns when the axis is not
//    gravity's (the relay's); the faults run's markers never under 4 px however far the
//    camera is; the grid's squares round in mm and in inches.
// 6. A reload keeps the bodies hidden, the projection and the camera; a
//    new visit to the same address does not.
// 7. One click of the wheel is one step (0.95 of the distance) at device
//    pixel ratios 0.9, 1 and 2 alike: three r160's OrbitControls divided
//    the delta by the ratio as an integer, so under 1 the step was
//    infinite (the camera at its bound at one click) and at 2 a half.
// 11. (rung B.3) The pivot by mouse: a double-click on the relay fixes
//    the point the view turns about at the surface under the pointer,
//    the ring shown there; a drag turns the view about it and it stays on
//    its pixel (to one) throughout, damping included; a double-click on
//    empty space, or Reset view, returns it to the model's centre.
// 12. (rung B.3) Each mouse scheme, button by button, as keys.ts's table
//    says: Involve's (1.4.1's) and Fusion 360's; the scheme changed in
//    Settings moves nothing.
// 13. (rung B.3) By touch at 360 px, in each scheme and both themes: a
//    double tap fixes the pivot, one finger turns the view about it.
// 14. (rung B.3) A loaded run's pivot is the model's centre: after a pan
//    the view turns about the centre, not the panned target, and a new
//    run puts it back there.
// 15. (rung AH.6) The read-out's hint names the contact, runner, screw
//    and joint spring too, nine kinds a click reads (selection.ts
//    READOUT_HINT) and wraps within the width 1.22.0's hint took
//    (HINT_WIDTH_OF), so the run's card keeps its width and one more line:
//    at this file's 1400 x 860 the relay's and the faults run's home view
//    is fitted to the free part beside the card (camera.ts largestFree: the
//    larger least side), the card's width's, and does not move; at 1000 x
//    700 the part above the card is the larger, and the card's one more
//    line moves the home view: the free part with 1.22.0's hint put back
//    in the card, against the one as built, quoted.
//
// The root holds the shipped faults run and the relay (its run and the
// scene alone).  Screenshots go to out/e2e/view/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView, unzip, shippedScene } from "./support";
import { DOUBLE_MS } from "../src/keys";
import { HINT_WIDTH_OF, READOUT_HINT } from "../src/selection";

const SHOTS = path.join(OUT, "view");
/** In a `[name, from]` list, `from` is a fixtures folder, or null for a
 *  shipped scene packed from its source (support.ts `shippedScene`). */
const SHIPPED = null;
const FIX = path.join(REPO, "ui", "e2e", "fixtures");
const FAULTS = "0/faults/faults.isim";
const RELAY = "0/relay/relay.isim";
const RELAY_SCENE = "0/relay/relay.iscene";
const FINE = "0/fine/fine.isim";

let server: Server;
let tmp: string;

test.describe.configure({ mode: "serial" });

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-view-"));
  for (const [n, from] of [["faults", SHIPPED], ["relay", FIX]] as const) {
    const dir = path.join(tmp, n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(from === SHIPPED ? shippedScene(n) : path.join(from, `${n}.iscene`), path.join(dir, `${n}.iscene`));
    try {
      execFileSync(BINARY, ["run", path.join(dir, `${n}.iscene`)], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.existsSync(path.join(dir, `${n}.isim`)), `${n}.isim written`).toBe(true);
  }
  // the shipped faults scene at 50,000 frames a second (rung M.5, the
  // audit's A-1): 10,001 frames, so its last events lie past the first
  // frame chunk and a choice can come before its frame is in
  const fine = path.join(tmp, "fine");
  execFileSync(BINARY, ["unpack", shippedScene("faults"), "-o", fine], { stdio: "ignore" });
  const sc = JSON.parse(fs.readFileSync(path.join(fine, "scene.json"), "utf8"));
  sc.scenario.output_rate = 50_000;
  fs.writeFileSync(path.join(fine, "scene.json"), JSON.stringify(sc));
  try {
    execFileSync(BINARY, ["run", path.join(fine, "scene.json"), "--out", path.join(fine, "fine.isim"), "-q"], { stdio: "ignore" });
  } catch {
    // its monitors fire, as the shipped run's do
  }
  fs.rmSync(path.join(fine, "scene.json"));
  fs.rmSync(path.join(fine, "involve.json"), { force: true });
  fs.rmSync(path.join(fine, "meshes"), { recursive: true, force: true });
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
  static async make(browser: Browser, opts: BrowserContextOptions = {}): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 860 }, ...opts });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async ready(): Promise<any> {
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(300);
    const s = await this.state();
    expect(s.error).toBeNull();
    return s;
  }
  async open(id: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    return this.ready();
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** A run's or scene's scene.json, from the file the suite wrote. */
function sceneOf(file: string): any {
  const z = unzip(fs.readFileSync(file));
  return JSON.parse(z.get("scene.json")!.toString("utf8"));
}

/** The body names as the page has them (the summary's order). */
function bodyNames(p: Page): Promise<string[]> {
  return p.ev<string[]>("window.__involve.viewer.bodies.map((b) => b.info.name)");
}

test("1: every event of the shipped faults run is marked in 3-D where its row says", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(FAULTS, 0);
    await showView(p.page, "controls");
    await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length > 0", undefined, { timeout: 60_000 });
    const names = await bodyNames(p);
    const cableNames = await p.ev<string[]>("[...document.querySelectorAll('#cableList .component-name')].map((e) => e.firstChild.textContent)");
    const events = await p.ev<any[]>(`fetch("/api/events?run=" + encodeURIComponent(${JSON.stringify(FAULTS)})).then((r) => r.json()).then((j) => j.events ?? j)`);
    expect(events.length, "the faults run's events").toBe(6);
    // the run's stops (rung AH.1): a joint_past_stop naming one is marked
    // as the stop, its dot at its face and its body not boxed
    const stops = await p.ev<string[]>(`fetch("/api/nodes?run=" + encodeURIComponent(${JSON.stringify(FAULTS)}) + "&stops=1").then((r) => r.json()).then((j) => j.stops.map((s) => s.name))`);
    expect(stops.length, "the faults run's stops").toBeGreaterThan(0);
    const kinds = new Set<string>();
    for (let k = 0; k < events.length; k++) {
      const e = events[k];
      kinds.add(e.kind);
      await p.page.locator("#eventList .event-item").nth(k).click();
      await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
      await p.frames();
      const m = await p.ev<any>("window.__involve.eventMark()");
      const parts = String(e.where).split("/");
      const label = `${e.kind} at ${e.where}`;
      expect(m.mark, `${label}: marked`).not.toBeNull();
      // the cord: the row's cord part, by name
      const cablePart = parts.find((x) => cableNames.includes(x)) ?? null;
      expect(m.mark.cable === null ? null : cableNames[m.mark.cable], `${label}: its cord`).toBe(cablePart);
      // its segment or node, the row's own value
      expect(m.mark.segment, `${label}: its segment`).toBe(e.values.segment !== undefined ? Number(e.values.segment) : null);
      expect(m.mark.node, `${label}: its node`).toBe(e.values.node !== undefined ? Number(e.values.node) : null);
      // its body: the row's body part, but not a node's own (the arc says where)
      const bodyPart = parts.find((x) => names.includes(x)) ?? null;
      const stop = e.kind === "joint_past_stop" ? stops.indexOf(String(e.values.stop)) : -1;
      expect(m.mark.stop ?? -1, `${label}: its stop`).toBe(stop);
      if (e.kind === "joint_past_stop") expect(stop, `${label}: a stop the run lists`).toBeGreaterThanOrEqual(0);
      if (stop >= 0) {
        // the dot at face a's centre as the stop's block is drawn (stop.ts stopDot)
        expect(m.drawn.eventDot, `${label}: the stop's dot`).not.toBeNull();
        // rung AN.8: the faults run's stop is between meshed bodies, its blocks not drawn by
        // default; the dot is placed all the same, and the blocks drawn for a moment (the stops'
        // switch, then back) give the centre it is held to
        expect((await p.ev<any>("window.__involve.stops()")).stops[stop].lines, `${label}: no block by default`).toBeNull();
        await p.ev(`window.__involve.setSymbol("stops", "on")`);
        const drawn = (await p.ev<any>("window.__involve.stops()")).stops[stop];
        await p.ev(`window.__involve.setSymbol("stops", "scene")`);
        for (let a = 0; a < 3; a++) expect(Math.abs(m.drawn.eventDot[a] - drawn.centres[0][a]), `${label}: the dot on face a's centre`).toBeLessThan(1e-9);
      }
      const wantBody = e.values.node !== undefined || stop >= 0 ? null : bodyPart;
      expect(m.mark.body === null ? null : names[m.mark.body], `${label}: its body`).toBe(wantBody);
      // drawn: a box round the body, a sleeve over the segment (the drawn
      // segments' places are the span from that node), a node's arc or dot
      if (wantBody !== null) {
        expect(m.drawn.eventBox?.body, `${label}: the body boxed`).toBe(names.indexOf(wantBody));
        for (let a = 0; a < 3; a++) expect(m.drawn.eventBox.max[a]).toBeGreaterThan(m.drawn.eventBox.min[a]);
      } else expect(m.drawn.eventBox, `${label}: no box`).toBeNull();
      const ropes = await p.ev<any[]>("window.__involve.ropes()");
      if (m.mark.segment !== null) {
        const r = ropes[m.mark.cable];
        expect(m.drawn.eventSegments?.length, `${label}: the segment sleeved`).toBeGreaterThan(0);
        for (const s of m.drawn.eventSegments) {
          const pl = r.placeList[r.place[s]];
          // the straight line past a wrap come off holds both its segments
          const seg = pl.kind === "off" && m.mark.segment >= pl.from && m.mark.segment < pl.to ? m.mark.segment : pl.kind;
          expect(pl.kind === "span" ? pl.from : pl.kind === "points" ? "points" : seg, `${label}: sleeved segment ${s}`).toBe(pl.kind === "points" ? "points" : m.mark.segment);
        }
      } else if (m.mark.node !== null) {
        const r = ropes[m.mark.cable];
        const arc = m.drawn.eventSegments ?? [];
        // a wrap come off is the straight line drawn past it (rope.ts, rung M.4a)
        for (const s of arc) {
          const pl = r.placeList[r.place[s]];
          expect(pl.kind === "off" ? (pl.nodes.includes(m.mark.node) ? m.mark.node : pl.nodes) : pl.node, `${label}: the node's arc`).toBe(m.mark.node);
        }
        expect(arc.length > 0 || m.drawn.eventDot !== null, `${label}: the node's arc or its point`).toBe(true);
      } else expect(m.drawn.eventSegments, `${label}: no sleeve`).toBeNull();
      // its title says so
      expect(m.title, `${label}: the line's title`).toContain("marked in the view:");
      await p.shot(`event_${k}_${e.kind}`);
    }
    expect([...kinds].sort()).toEqual(["cable_overload", "joint_past_stop", "route_fold", "route_through_body", "route_unwrap"]);
    // a step away: the event is no longer chosen, its mark gone
    await p.ev("window.__involve.seek(window.__involve.state().frame + 1)");
    await p.frames();
    const gone = await p.ev<any>("window.__involve.eventMark()");
    expect(gone.mark).toBeNull();
    expect(gone.drawn.eventBox).toBeNull();
    expect(gone.drawn.eventSegments).toBeNull();
    expect(gone.drawn.eventDot).toBeNull();
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("2: the orthographic picture, kept by Reset view and the standard views; a cord picked under it", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    await showView(p.page, "controls");
    const before = await p.ev<any>("window.__involve.camera()");
    await p.page.click("#ortho");
    expect(await p.ev("window.__involve.orthographic()")).toBe(true);
    // the toggle moves no camera: its pose and target as they were
    const after = await p.ev<any>("window.__involve.camera()");
    expect(after.position).toEqual(before.position);
    expect(after.target).toEqual(before.target);
    expect(await p.ev("window.__involve.viewer.drawCamera.isOrthographicCamera === true")).toBe(true);
    await p.shot("ortho_relay");
    for (const id of ["#home", "#viewX", "#viewY", "#viewZ", "#home"]) {
      await p.page.click(id);
      await p.frames();
      expect(await p.ev("window.__involve.orthographic()"), `${id} keeps it`).toBe(true);
      expect(await p.page.locator("#ortho").isChecked(), `${id}: the box still ticked`).toBe(true);
    }
    // a cord's point picked as the picture shows it
    const pt = await p.ev<{ x: number; y: number }>("window.__involve.cablePoint(0, 1)");
    const hit = await p.ev<any>(`window.__involve.hover(${pt.x}, ${pt.y})`);
    expect(hit?.cable, "the cord under its own point").toBe(0);
    // a length on screen the same at any depth: two equal world steps, one
    // near and one far, project to equal pixels
    const near = await p.ev<any>("(() => { const v = window.__involve.viewer; const c = v.cameraWorld(); const d = c.target.map((t, k) => t - c.position[k]); const n = Math.hypot(...d); const u = d.map((x) => x / n); return { c, u }; })()");
    const across = await p.ev<number[]>(`(() => {
      const { c, u } = ${JSON.stringify(near)};
      // a direction across the view: up projected off the view direction
      const up = [0, 0, 1];
      const dot = up[0] * u[0] + up[1] * u[1] + up[2] * u[2];
      const a = up.map((x, k) => x - dot * u[k]);
      const an = Math.hypot(...a);
      const step = 0.01;
      return [-0.05, 0.05].map((s) => {
        const p0 = c.target.map((t, k) => t + s * u[k]);
        const p1 = p0.map((x, k) => x + (step * a[k]) / an);
        const q0 = window.__involve.toClient(...p0), q1 = window.__involve.toClient(...p1);
        return Math.hypot(q1.x - q0.x, q1.y - q0.y);
      });
    })()`);
    expect(Math.abs(across[0]! - across[1]!), `near ${across[0]} px, far ${across[1]} px`).toBeLessThan(1e-3);
    await p.page.click("#ortho");
    expect(await p.ev("window.__involve.orthographic()")).toBe(false);
    // the dock's empty width over the view's bottom lets the pointer
    // through to the canvas (the ruler's label is out of the pointer's
    // way by a rule that, written first as a selector, outweighed the
    // dock's own and took the view's bottom from hover and orbit)
    const through = await p.ev<boolean>(`(() => {
      const v = document.querySelector("#view").getBoundingClientRect();
      const t = document.querySelector("#timeline").getBoundingClientRect();
      const c = document.querySelector("#column").getBoundingClientRect();
      return document.elementFromPoint(Math.max(v.left, c.right) + 40, t.top - 20) === document.querySelector("#view canvas");
    })()`);
    expect(through, "the view's bottom left reaches the canvas").toBe(true);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("3: the ruler reads the distance between two bodies' frames to 1e-6 m, an angle, a surface", async ({ browser }) => {
  const scene = sceneOf(path.join(tmp, "relay", "relay.iscene"));
  const pos = new Map<string, number[]>(scene.bodies.map((b: any) => [b.name, b.position]));
  const p = await Page.make(browser);
  try {
    await p.open(RELAY_SCENE, 0);
    await showView(p.page, "controls");
    const names = await bodyNames(p);
    // each body's frame where the page draws it (the ruler's own snap
    // points), on screen
    const at = async (name: string): Promise<{ x: number; y: number }> =>
      p.ev(`(() => { const c = window.__involve.viewer.rulerCandidates().find((c) => c.kind === "frame" && c.body === ${names.indexOf(name)}); return window.__involve.toClient(...c.world); })()`);
    const pick = async (name: string): Promise<void> => {
      const q = await at(name);
      await p.ev(`window.__involve.rulerClick(${q.x}, ${q.y})`);
    };
    await p.page.click("#rulerDistance");
    expect((await p.ev<any>("window.__involve.ruler()")).prompt).toContain("the first point");
    const dist = (a: number[], b: number[]): number => Math.hypot(a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!);
    for (const [a, b] of [["Frame", "Drum"], ["Lift", "Crank"], ["Shuttle", "Drum"]] as const) {
      await pick(a);
      await pick(b);
      const r = await p.ev<any>("window.__involve.ruler()");
      const want = dist(pos.get(a)!, pos.get(b)!);
      expect(r.points.map((x: any) => x.label), `${a} to ${b}: snapped to the frames`).toEqual([`the frame of ${a}`, `the frame of ${b}`]);
      expect(Math.abs(r.value - want), `${a} to ${b}: ${r.value} m, the scene's ${want} m`).toBeLessThan(1e-6);
      // the reading in the settings' unit (mm), beside the last point too
      expect(r.reading).toMatch(/^distance [0-9.,]+ mm$/);
      const mm = Number(/distance ([0-9.,]+) mm/.exec(r.reading)![1]!.replace(/,/g, ""));
      const decimals = /\.(\d+)/.exec(r.reading)?.[1]?.length ?? 0;
      expect(Math.abs(mm - want * 1000), `${a} to ${b} as read: ${r.reading}`).toBeLessThanOrEqual(0.5 * 10 ** -decimals + 1e-9);
      expect(r.label).toBe(r.reading);
      await p.shot(`ruler_${a}_${b}`);
    }
    // in inches: the same distance, read in the unit
    await p.ev(`window.__involve.setSetting("lengthUnit", "in")`);
    await p.frames();
    const rin = await p.ev<any>("window.__involve.ruler()");
    expect(rin.reading).toMatch(/^distance [0-9.]+ in$/);
    const inches = Number(/distance ([0-9.]+) in/.exec(rin.reading)![1]);
    const want = dist(pos.get("Shuttle")!, pos.get("Drum")!) / 0.0254;
    expect(Math.abs(inches - want), `${inches} in, the scene's ${want} in`).toBeLessThan(0.5 * 10 ** -(String(inches).split(".")[1]?.length ?? 0) + 1e-9);
    await p.ev(`window.__involve.setSetting("lengthUnit", "mm")`);
    // an angle at the second point among three frames
    await p.page.click("#rulerAngle");
    for (const n of ["Lift", "Frame", "Crank"]) await pick(n);
    const ra = await p.ev<any>("window.__involve.ruler()");
    const [A, O, C] = ["Lift", "Frame", "Crank"].map((n) => pos.get(n)!);
    const u = A!.map((x, k) => x - O![k]!);
    const v = C!.map((x, k) => x - O![k]!);
    const cross = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    const wantDeg = (Math.atan2(Math.hypot(...cross), u[0]! * v[0]! + u[1]! * v[1]! + u[2]! * v[2]!) * 180) / Math.PI;
    expect(Math.abs(ra.value - wantDeg), `${ra.value} deg, the scene's ${wantDeg} deg`).toBeLessThan(1e-6);
    expect(ra.reading).toMatch(/^angle [0-9.]+ deg$/);
    await p.shot("ruler_angle");
    // Escape: the points first, then the ruler
    await p.page.locator("body").click({ position: { x: 1, y: 1 } }).catch(() => {});
    await p.ev("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("Escape");
    expect((await p.ev<any>("window.__involve.ruler()")).points).toEqual([]);
    expect((await p.ev<any>("window.__involve.ruler()")).mode).toBe("angle");
    await p.page.keyboard.press("Escape");
    expect((await p.ev<any>("window.__involve.ruler()")).mode).toBe("off");
    // a point on a body's surface, away from every frame and cord point:
    // the surface under the pointer
    await p.page.click("#rulerDistance");
    const surf = await p.ev<any>(`(() => {
      const r = document.querySelector("#view canvas").getBoundingClientRect();
      const v = window.__involve;
      const snaps = v.viewer.rulerCandidates().map((c) => v.toClient(...c.world));
      for (let y = r.top + 20; y < r.bottom - 20; y += 7)
        for (let x = r.left + 20; x < r.right - 20; x += 7) {
          if (snaps.some((s) => Math.hypot(s.x - x, s.y - y) < ${await p.ev("window.__involve.snapPx")} + 2)) continue;
          const s = v.rulerSnap(x, y);
          if (s && s.kind === "surface") return { x, y, s };
        }
      return null;
    })()`);
    expect(surf, "a point on a surface off every frame and cord").not.toBeNull();
    expect(surf.s.label).toMatch(/^the surface of /);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("4: the body chosen boxed, Escape lets it go; a turn on the relay's drum chooses the drum", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    const names = await bodyNames(p);
    const lift = names.indexOf("Lift");
    // a click on the lift (its com on screen, a body there)
    const c = await p.ev<{ x: number; y: number }>(`(() => { const b = window.__involve.viewer.bodies[${lift}].object; const v = b.position; return window.__involve.toClient(v.x, v.y, v.z); })()`);
    const under = await p.ev<number | null>(`window.__involve.pickBody(${c.x}, ${c.y})`);
    expect(under, "the lift under its own centre").toBe(lift);
    await p.page.mouse.click(c.x, c.y);
    await p.frames();
    let m = await p.ev<any>("window.__involve.eventMark()");
    expect(m.drawn.selection?.body, "the lift boxed").toBe(lift);
    for (let a = 0; a < 3; a++) expect(m.drawn.selection.max[a]).toBeGreaterThan(m.drawn.selection.min[a]);
    await p.shot("selection_box");
    // the column open, the focus on the page: Escape lets the body go
    // first and leaves the column, then closes it
    await showView(p.page, "bodies");
    await p.ev("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("Escape");
    expect((await p.ev<any>("window.__involve.marks()")).selected).toBeNull();
    m = await p.ev<any>("window.__involve.eventMark()");
    expect(m.drawn.selection, "no box").toBeNull();
    expect(await p.page.locator("#readout").isHidden()).toBe(true);
    expect((await p.ev<any>("window.__involve.layout()")).panels.bodies).toBe(true);
    await p.page.keyboard.press("Escape");
    expect((await p.ev<any>("window.__involve.layout()")).panels.bodies).toBe(false);
    // a turn wound on the drum: its middle on screen, hovered and clicked
    const drum = names.indexOf("Drum");
    const turn = await p.ev<any>(`(() => {
      const ropes = window.__involve.ropes();
      for (let j = 0; j < ropes.length; j++) {
        const r = ropes[j];
        if (!r) continue;
        for (let s = 0; s < r.place.length; s++) {
          if (r.placeList[r.place[s]].kind !== "drum") continue;
          const p = r.points;
          const mid = [0, 1, 2].map((k) => (p[3 * s + k] + p[3 * s + 3 + k]) / 2);
          const at = window.__involve.toClient(...mid);
          const h = window.__involve.hover(at.x, at.y);
          if (h && h.drum === ${drum} && h.offPx < h.radiusPx) return { at, j, s };
        }
      }
      return null;
    })()`);
    expect(turn, "a turn on the drum under the pointer").not.toBeNull();
    await p.page.mouse.move(turn.at.x, turn.at.y);
    await p.page.waitForFunction("!document.getElementById('tooltip').hidden");
    const tip = await p.ev<any>("window.__involve.tooltip()");
    expect(tip.text, "its place named").toMatch(/drum|Drum/);
    expect(tip.text).toContain("click: chooses Drum");
    await p.page.mouse.click(turn.at.x, turn.at.y);
    expect((await p.ev<any>("window.__involve.marks()")).selected, "the drum chosen").toBe(drum);
    await p.shot("drum_chosen");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("5: + zooms a tenth a press, Up warns, markers keep 4 px, the grid is round", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(FAULTS, 0);
    // + on the focused view: the distance to the target times 0.9
    const dist = (): Promise<number> => p.ev("(() => { const c = window.__involve.camera(); return Math.hypot(...c.position.map((x, k) => x - c.target[k])); })()");
    await p.ev("document.querySelector('#view canvas').focus()");
    const d0 = await dist();
    await p.page.keyboard.press("+");
    await p.frames();
    const d1 = await dist();
    expect(Math.abs(d1 / d0 - 0.9), `one press: ${d1 / d0}`).toBeLessThan(1e-9);
    await p.page.keyboard.press("-");
    await p.frames();
    expect(Math.abs((await dist()) / d0 - 1)).toBeLessThan(1e-9);
    // Settings' Up: a warning beside it when the axis is not gravity's
    // (the relay's -Z; the faults run has no gravity, nothing to warn of)
    await showView(p.page, "settings");
    await p.ev(`window.__involve.setSetting("up", "y")`);
    expect(await p.page.locator("#upWarning").isHidden(), "no gravity: no warning").toBe(true);
    await p.ev(`window.__involve.setSetting("up", "gravity")`);
    await p.ev(`window.__involve.openRun(${JSON.stringify(RELAY)}, 0, "user")`);
    await p.ready();
    expect(await p.page.locator("#upWarning").isHidden(), "Up follows gravity: no warning").toBe(true);
    await p.ev(`window.__involve.setSetting("up", "y")`);
    await expect(p.page.locator("#upWarning")).toBeVisible();
    expect(await p.page.locator("#upWarning").textContent()).toContain("along -Z, not along Y");
    await p.page.locator("#upWarning").scrollIntoViewIfNeeded();
    await p.shot("up_warning");
    await p.ev(`window.__involve.setSetting("up", "z")`);
    expect(await p.page.locator("#upWarning").isHidden(), "+Z up on a -Z gravity: no warning").toBe(true);
    await p.ev(`window.__involve.setSetting("up", "gravity")`);
    await p.ev(`window.__involve.openRun(${JSON.stringify(FAULTS)}, 0, "user")`);
    await p.ready();
    // the markers (the faults run's Post and Plate have no mesh): never
    // under 4 px in radius, out to the zoom's far bound
    const markers = await p.ev<any[]>("window.__involve.markers()");
    expect(markers.length, "the faults run's markers").toBeGreaterThan(0);
    await p.ev("document.querySelector('#view canvas').focus()");
    for (let k = 0; k < 40; k++) await p.page.keyboard.press("-");
    await p.frames();
    const far = await p.ev<any[]>("window.__involve.markers()");
    for (const m of far) expect(m.px, `body ${m.body}'s marker far out`).toBeGreaterThanOrEqual(4 - 1e-9);
    expect(far.some((m) => m.scale > 1), "one held at 4 px").toBe(true);
    await p.shot("markers_far");
    for (let k = 0; k < 40; k++) await p.page.keyboard.press("+");
    // the grid's square: round in mm, round in inches
    const round = (x: number): boolean => {
      const e = Math.floor(Math.log10(x) + 1e-12);
      const m = x / 10 ** e;
      return [1, 2, 5].some((s) => Math.abs(m / s - 1) < 1e-9);
    };
    for (const [unit, per] of [["mm", 0.001], ["in", 0.0254], ["m", 1]] as const) {
      await p.ev(`window.__involve.setSetting("lengthUnit", "${unit}")`);
      await p.frames();
      const t = await p.ev<any>("window.__involve.triad()");
      expect(round(t.grid / per), `${unit}: one square ${t.grid / per} ${unit}`).toBe(true);
      expect(t.gridText).toContain(` ${unit} across.`);
    }
    await p.ev(`window.__involve.setSetting("lengthUnit", "mm")`);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("6: a reload keeps the bodies hidden, the projection and the camera; a new visit does not", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 3);
    const names = await bodyNames(p);
    await showView(p.page, "bodies");
    const lift = names.indexOf("Lift");
    await p.page.locator("#bodyList .component-item input[type=checkbox]").nth(lift).click();
    await showView(p.page, "controls");
    await p.page.click("#ortho");
    // the camera moved by the user: a drag on the view
    const box = (await p.page.locator("#view canvas").boundingBox())!;
    const cx = box.x + box.width * 0.6;
    const cy = box.y + box.height * 0.5;
    await p.page.mouse.move(cx, cy);
    await p.page.mouse.down();
    await p.page.mouse.move(cx + 80, cy + 30, { steps: 6 });
    await p.page.mouse.up();
    await p.page.waitForTimeout(800); // the damping at rest
    await p.frames();
    const cam = await p.ev<any>("window.__involve.cameraWorld()");
    expect(await p.ev("window.__involve.memory()")).not.toBeNull();
    await p.page.reload();
    await p.ready();
    await p.frames();
    expect(await p.ev(`window.__involve.viewer.bodies[${lift}].visible`), "the lift still hidden").toBe(false);
    await showView(p.page, "bodies");
    expect(await p.page.locator("#bodyList .component-item input[type=checkbox]").nth(lift).isChecked()).toBe(false);
    expect(await p.ev("window.__involve.orthographic()"), "still orthographic").toBe(true);
    const back = await p.ev<any>("window.__involve.cameraWorld()");
    for (let k = 0; k < 3; k++) {
      expect(Math.abs(back.position[k] - cam.position[k]), `position ${k}`).toBeLessThan(1e-9);
      expect(Math.abs(back.target[k] - cam.target[k]), `target ${k}`).toBeLessThan(1e-9);
    }
    expect((await p.state()).frame, "the frame, from the address").toBe(3);
    await p.shot("reload_kept");
    // a new visit to the same address (a link, a new tab): the run as it opens
    await p.page.goto(`${server.url}?run=${encodeURIComponent(RELAY)}&frame=3`);
    await p.ready();
    expect(await p.ev(`window.__involve.viewer.bodies[${lift}].visible`)).toBe(true);
    expect(await p.ev("window.__involve.orthographic()")).toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("7: one wheel click is one step at device pixel ratios 0.9, 1 and 2", async ({ browser }) => {
  // 1.2.0's record of 2026-11-13 ("the wheel zoomed to the bound at a
  // fractional pixel ratio"): the owner's editor webview at a ratio of 0.91
  // jumped to the far bound at one click.  The wheel's step is read as
  // notches (ui/src/wheel.ts), and the ratio plays no part.
  const steps: Record<string, number> = {};
  for (const dpr of [1, 0.9, 2]) {
    const p = await Page.make(browser, { deviceScaleFactor: dpr });
    try {
      await p.open(FAULTS, 0);
      expect(await p.ev<number>("window.devicePixelRatio")).toBeCloseTo(dpr, 2);
      const dist = (): Promise<number> =>
        p.ev("(() => { const c = window.__involve.camera(); return Math.hypot(...c.position.map((x, k) => x - c.target[k])); })()");
      const d0 = await dist();
      const vb = (await p.page.locator("#view").boundingBox())!;
      await p.page.mouse.move(vb.x + vb.width / 2, vb.y + vb.height / 2);
      // Chromium divides a dispatched wheel delta by the device scale factor
      // before the page sees it (111 px at 0.9, 50 px at 2 from a 100), so
      // the click is sent as 100 x the ratio and the page's own reading of
      // it is checked: one notch, 100 px, whatever the ratio
      await p.ev("window.__wheelSeen = []; document.addEventListener('wheel', (e) => window.__wheelSeen.push([e.deltaY, e.deltaMode]), { capture: true, passive: true })");
      await p.page.mouse.wheel(0, 100 * dpr);
      await p.page.waitForTimeout(100);
      const seen = await p.ev<[number, number][]>("window.__wheelSeen");
      expect(seen.length, `one wheel event at ${dpr}`).toBe(1);
      expect(seen[0]![1], "deltaMode 0, pixels").toBe(0);
      expect(Math.abs(seen[0]![0] - 100), `the page saw ${seen[0]![0]} px at ${dpr}`).toBeLessThan(1);
      // the damping eases the camera to its new distance: read it when it
      // has settled (its change over 200 ms under a millionth)
      let d1 = await dist();
      for (let k = 0; k < 40; k++) {
        await p.page.waitForTimeout(200);
        const d = await dist();
        if (Math.abs(d / d1 - 1) < 1e-6) break;
        d1 = d;
      }
      steps[String(dpr)] = d1 / d0;
      console.log(`item 7: at a device pixel ratio of ${dpr}, one wheel click took the distance x${(d1 / d0).toFixed(4)}`);
      // one notch out: 1 / 0.95 = 1.0526, within the damping's last part
      expect(d1 / d0, `at ${dpr}: one step out`).toBeGreaterThan(1.03);
      expect(d1 / d0, `at ${dpr}: not more than one step out`).toBeLessThan(1.08);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
  // and the same step at every ratio
  expect(Math.abs(steps["0.9"]! - steps["1"]!), "0.9 against 1").toBeLessThan(0.01);
  expect(Math.abs(steps["2"]! - steps["1"]!), "2 against 1").toBeLessThan(0.01);
});


test("8: a chosen event framed in the view fills it, from where the user looks; choosing alone moves nothing", async ({ browser }) => {
  // rung M.5, 1.2.0 (work-list item 5: the shipped faults run is specks at
  // its home view).  Each event of the shipped faults run chosen from the
  // View's list at the home view (the camera held: ground rule 6), then
  // framed by the "Frame" control on the events' line (one by F): the
  // sphere eventframe.ts fits round its mark centred in the part of the
  // view no panel covers and filling it as the home view fills it with
  // the model (HOME_FILL 0.8 of the free part's half-angle), the mark's
  // points all inside it, the direction the user looked from kept.
  const p = await Page.make(browser);
  const cam = (): Promise<any> => p.ev("window.__involve.camera()");
  const settle = async (): Promise<void> => {
    await p.page.waitForFunction("!window.__involve.camera().easing");
    await p.frames();
  };
  const unit = (v: number[]): number[] => {
    const n = Math.hypot(...v);
    return v.map((x) => x / n);
  };
  try {
    await p.open(FAULTS, 0);
    await showView(p.page, "controls");
    await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length > 0", undefined, { timeout: 60_000 });
    const n = await p.page.locator("#eventList .event-item").count();
    expect(n, "the faults run's events").toBe(6);
    expect(await p.page.locator("#eventFrame").isHidden(), "no Frame without a chosen event").toBe(true);
    for (let k = 0; k < n; k++) {
      await p.page.click("#home");
      await settle();
      const home = await cam();
      const item = p.page.locator("#eventList .event-item").nth(k);
      await item.scrollIntoViewIfNeeded();
      await item.click();
      await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
      await p.frames();
      const chosen = await cam();
      expect(chosen.position, `event ${k}: choosing it moved no camera`).toEqual(home.position);
      expect(chosen.target, `event ${k}: choosing it moved no target`).toEqual(home.target);
      const before = await p.ev<any>("window.__involve.eventFrame()");
      expect(before.frame, `event ${k}: something to frame`).not.toBeNull();
      // its sphere's size on screen at home, for the record
      const screen = async (): Promise<{ centre: { x: number; y: number }; radius: number; pts: { x: number; y: number }[] }> =>
        p.ev(`(() => {
          const f = window.__involve.eventFrame();
          const v = window.__involve.viewer;
          const d = v.viewDirection();
          const a = Math.abs(d[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0];
          const x = [d[1] * a[2] - d[2] * a[1], d[2] * a[0] - d[0] * a[2], d[0] * a[1] - d[1] * a[0]];
          const xn = Math.hypot(...x);
          const c = f.frame.centre, r = f.frame.radius;
          const c2 = window.__involve.toClient(...c);
          const e2 = window.__involve.toClient(...c.map((q, i) => q + (r * x[i]) / xn));
          return { centre: c2, radius: Math.hypot(e2.x - c2.x, e2.y - c2.y), pts: f.points.map((q) => window.__involve.toClient(...q)) };
        })()`);
      const atHome = await screen();
      const dirHome = unit(home.position.map((x: number, i: number) => x - home.target[i]));
      if (k === n - 1) {
        // the last by the key, the row still focused
        await item.focus();
        await p.page.keyboard.press("f");
      } else await p.page.click("#eventFrame");
      await settle();
      const framed = await cam();
      const dir = unit(framed.position.map((x: number, i: number) => x - framed.target[i]));
      for (let i = 0; i < 3; i++) expect(Math.abs(dir[i]! - dirHome[i]!), `event ${k}: looked at from where the user looked`).toBeLessThan(1e-9);
      const view = await p.ev<any>("window.__involve.view()");
      const free = view.free;
      const vb = (await p.page.locator("#view").boundingBox())!;
      const fc = { x: vb.x + free.x + free.w / 2, y: vb.y + free.y + free.h / 2 };
      const s = await screen();
      const fill = (2 * s.radius) / Math.min(free.w, free.h);
      // as the home view fills the free part with the model (camera.ts,
      // homeDistance): the sphere seen under HOME_FILL (0.8) of the free
      // part's half-angle, so at the target its radius on screen is
      // (H / 2) sin(half) 0.8 / tan(fov / 2)
      const fov = await p.ev<number>("window.__involve.viewer.camera.fov");
      const t = Math.tan((fov * Math.PI) / 360);
      const half = Math.min(Math.atan((t * free.h) / vb.height), Math.atan((t * free.w) / vb.height));
      const want = ((vb.height / 2) * Math.sin(half) * 0.8) / t;
      console.log(`item 5: event ${k}'s sphere ${(2 * atHome.radius).toFixed(1)} px across at home, ${(2 * s.radius).toFixed(1)} px framed (${(fill * 100).toFixed(1)} % of the free part, ${free.w} x ${free.h}; ${(2 * want).toFixed(1)} px the home view's fill), its centre ${Math.hypot(s.centre.x - fc.x, s.centre.y - fc.y).toFixed(2)} px off the free part's`);
      expect(Math.hypot(s.centre.x - fc.x, s.centre.y - fc.y), `event ${k}: centred in the free part`).toBeLessThan(2);
      expect(Math.abs(s.radius / want - 1), `event ${k}: fills the view as the home view fills it with the model`).toBeLessThan(0.01);
      expect(2 * s.radius, `event ${k}: and stays inside it`).toBeLessThan(Math.min(free.w, free.h));
      expect(s.radius / atHome.radius, `event ${k}: larger than at home`).toBeGreaterThan(3);
      for (const q of s.pts) {
        expect(q.x, `event ${k}: its mark inside the free part`).toBeGreaterThanOrEqual(vb.x + free.x - 0.5);
        expect(q.x).toBeLessThanOrEqual(vb.x + free.x + free.w + 0.5);
        expect(q.y).toBeGreaterThanOrEqual(vb.y + free.y - 0.5);
        expect(q.y).toBeLessThanOrEqual(vb.y + free.y + free.h + 0.5);
      }
      // a framing the user asked for: the app's own framings leave it
      expect(await p.ev("window.__involve.viewer.cameraTouched")).toBe(true);
      await p.shot(`framed_${k}`);
    }
    // the chosen event's cord hidden by its checkbox: its mark draws
    // nothing, so Frame is not offered (M.5's verifier, L-2); shown again,
    // it is
    await p.page.click("#home");
    await settle();
    await p.page.locator("#eventList .event-item").nth(2).click();
    await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
    expect(await p.page.locator("#eventFrame").isHidden(), "Frame offered for the cord event").toBe(false);
    await showView(p.page, "bodies");
    const strong = p.page.locator('#cableList input[aria-label="show strong"]');
    await strong.uncheck();
    await p.frames();
    expect(await p.page.locator("#eventFrame").isHidden(), "no Frame with the event's cord hidden").toBe(true);
    const held = await cam();
    await p.page.keyboard.press("F");
    await p.frames();
    expect((await cam()).position, "F moves nothing then").toEqual(held.position);
    await strong.check();
    await p.frames();
    expect(await p.page.locator("#eventFrame").isHidden(), "Frame back with the cord shown").toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
  // a phone: an event chosen from its mark on the track, framed, the column put away
  const m = await Page.make(browser, { viewport: { width: 360, height: 740 }, isMobile: true, hasTouch: true });
  try {
    await m.open(FAULTS, 0);
    // the line with its hint, before an event is chosen
    const hint = (await m.page.locator("#eventLine").boundingBox())!;
    const mark = m.page.locator("#eventMarks button").nth(2);
    await mark.click();
    await m.page.waitForFunction("!document.getElementById('eventNote').hidden");
    await m.page.click("#eventFrame");
    await m.page.waitForFunction("!window.__involve.camera().easing");
    await m.frames();
    // the note may wrap at 360 px (it is the only place an event reads
    // whole there); the control adds no height of its own
    const chosen = (await m.page.locator("#eventLine").boundingBox())!;
    const note = (await m.page.locator("#eventNote").boundingBox())!;
    expect(chosen.height, "the line no taller than its note or its hint needs").toBeLessThanOrEqual(Math.max(hint.height, note.height + 7) + 0.5);
    expect(await m.ev<number>("document.documentElement.scrollWidth"), "no sideways scroll").toBeLessThanOrEqual(360);
    await m.shot("framed_360");
    expect(m.errors).toEqual([]);
  } finally {
    await m.close();
  }
});

test("9: an event chosen before its frame is in is marked, and framed, only once that frame is shown", async ({ browser }) => {
  // The audit's A-1 (M.5's audit, its report not kept): chosen while its frame's
  // chunk was on its way, the event's line, its mark and Frame came at once,
  // the mark laid on the frame still shown, so Frame framed a place 42.7 mm
  // from where the event happened.  Here the chunks after the first are held
  // until released.
  const p = await Page.make(browser);
  let release!: () => void;
  const held = new Promise<void>((r) => (release = r));
  try {
    await p.ctx.route(/\/api\/frames/, async (r) => {
      if (!/[?&]start=0(&|$)/.test(r.request().url())) await held;
      await r.continue().catch(() => {});
    });
    await p.page.goto(`${server.url}?run=${encodeURIComponent(FINE)}&frame=0`);
    await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.run && s.frame === 0; })()", undefined, { timeout: 120_000 });
    await showView(p.page, "controls");
    await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length > 0", undefined, { timeout: 60_000 });
    const events = await p.ev<any[]>(`fetch("/api/events?run=" + encodeURIComponent(${JSON.stringify(FINE)})).then((r) => r.json()).then((j) => j.events ?? j)`);
    const k = events.length - 1;
    const before = await p.ev<any>("window.__involve.camera()");
    const item = p.page.locator("#eventList .event-item").nth(k);
    await item.scrollIntoViewIfNeeded();
    await item.click();
    await p.frames();
    const s0 = await p.state();
    expect(s0.want, "the event's frame asked for").toBeGreaterThan(0);
    expect(s0.frame, "and not yet shown (its chunk held)").toBe(0);
    expect(await p.page.locator("#eventNote").isHidden(), "no event line over another frame's picture").toBe(true);
    expect(await p.page.locator("#eventFrame").isHidden(), "no Frame before the frame").toBe(true);
    expect((await p.ev<any>("window.__involve.eventMark()")).mark, "no mark on another frame").toBeNull();
    await p.page.keyboard.press("f");
    await p.frames();
    const still = await p.ev<any>("window.__involve.camera()");
    expect(still.position, "F before the frame moves nothing").toEqual(before.position);
    release();
    await p.page.waitForFunction(`window.__involve.state().frame === ${s0.want}`, undefined, { timeout: 120_000 });
    await p.frames();
    expect(await p.page.locator("#eventNote").isVisible(), "the line once the frame is shown").toBe(true);
    const m = await p.ev<any>("window.__involve.eventMark()");
    expect(m.mark, "marked once the frame is shown").not.toBeNull();
    // the mark is on the event's frame's cord: Frame centres it, and it stays
    await p.page.click("#eventFrame");
    await p.page.waitForFunction("!window.__involve.camera().easing");
    await p.frames();
    const centre = async (): Promise<number> =>
      p.ev(`(() => {
        const f = window.__involve.eventFrame().frame;
        const c = window.__involve.toClient(...f.centre);
        const v = document.querySelector("#view").getBoundingClientRect();
        const fr = window.__involve.view().free;
        return Math.hypot(c.x - (v.x + fr.x + fr.w / 2), c.y - (v.y + fr.y + fr.h / 2));
      })()`);
    const off = await centre();
    console.log(`A-1: event ${k} at frame ${s0.want}, framed after its frame came: its mark ${off.toFixed(2)} px off the free part's centre`);
    expect(off).toBeLessThan(2);
    await p.page.waitForTimeout(300);
    await p.frames();
    expect(await centre(), "the mark does not move after the framing").toBeLessThan(2);
    expect(p.errors).toEqual([]);
  } finally {
    release();
    await p.close();
  }
});

test("10: a body at opacity 0 is not picked; the body behind it is", async ({ browser }) => {
  // The audit's A-2: the relay seen along -Y, the Frame plate in front of the
  // lift; at opacity 0 the plate was not drawn and still took the pointer.
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    await showView(p.page, "controls");
    await p.page.click("#viewY");
    await p.frames();
    const names = await bodyNames(p);
    const plate = names.indexOf("Frame");
    expect(plate, "the relay's Frame").toBeGreaterThanOrEqual(0);
    // the view's pixels, every 12 px: which body each picks
    const grid = (): Promise<(number | null)[]> =>
      p.ev(`(() => {
        const r = document.querySelector("#view canvas").getBoundingClientRect();
        const out = [];
        for (let y = r.top + 6; y < r.bottom; y += 12) for (let x = r.left + 6; x < r.right; x += 12) out.push(window.__involve.viewer.pickBody(x, y));
        return out;
      })()`);
    const at1 = await grid();
    const on = at1.filter((b) => b === plate).length;
    expect(on, "the plate picked where it is drawn").toBeGreaterThan(50);
    await showView(p.page, "bodies");
    const slider = p.page.locator("#bodyList .component-item").nth(plate).locator("input[type=range]");
    await slider.fill("0");
    await p.frames();
    const at0 = await grid();
    expect(at0.filter((b) => b === plate).length, "at opacity 0 the plate is picked nowhere").toBe(0);
    // where the plate was in front of another body, that body is picked now
    const behind = at0.filter((b, k) => at1[k] === plate && b !== null).length;
    console.log(`A-2: the plate picked at ${on} of ${at1.length} points at opacity 1, 0 at opacity 0; ${behind} of them pick the body behind it`);
    expect(behind, "the bodies behind the plate picked through it").toBeGreaterThan(0);
    // a pointer over one of them: the hover names it, a click chooses it
    const k = at0.findIndex((b, j) => at1[j] === plate && b !== null);
    const xy = await p.ev<{ x: number; y: number }>(`(() => {
      const r = document.querySelector("#view canvas").getBoundingClientRect();
      const cols = Math.ceil((r.right - r.left - 6) / 12);
      return { x: r.left + 6 + 12 * (${k} % cols), y: r.top + 6 + 12 * Math.floor(${k} / cols) };
    })()`);
    await p.page.mouse.click(xy.x, xy.y);
    await p.frames();
    const chosen = await p.ev<number | null>("window.__involve.marks().selected");
    expect(chosen, "a click there chooses the body behind").toBe(at0[k]);
    expect(chosen).not.toBe(plate);
    // the ruler snaps to what is drawn too (the audit's check, C-1: with the
    // plate at 0 it measured the plate's unseen surface, "37.08 mm" between
    // two points in empty space): every point where the plate was in front
    // of nothing gives the ruler no surface of the plate
    await showView(p.page, "controls");
    await p.page.click("#rulerDistance");
    const empty = at0.map((b, j) => (at1[j] === plate && b === null ? j : -1)).filter((j) => j >= 0);
    expect(empty.length, "points where only the plate was").toBeGreaterThan(10);
    let onPlate = 0;
    for (const j of empty.filter((_, n) => n % Math.ceil(empty.length / 40) === 0)) {
      const q = await p.ev<{ x: number; y: number }>(`(() => {
        const r = document.querySelector("#view canvas").getBoundingClientRect();
        const cols = Math.ceil((r.right - r.left - 6) / 12);
        return { x: r.left + 6 + 12 * (${j} % cols), y: r.top + 6 + 12 * Math.floor(${j} / cols) };
      })()`);
      await p.page.mouse.click(q.x, q.y);
      const pts = (await p.ev<any>("window.__involve.ruler()")).points;
      // its surface or its frame point: nothing of an unseen body snaps
      if (pts.some((x: any) => x.body === plate)) onPlate++;
      if (pts.length) await p.page.click("#rulerClear");
    }
    expect(onPlate, "the ruler on the unseen plate's surface or frame").toBe(0);
    await p.page.click("#rulerDistance");
    await showView(p.page, "bodies");
    // at any opacity above 0 it is drawn, and picked
    await slider.fill("0.05");
    await p.frames();
    expect((await grid()).filter((b) => b === plate).length, "seen through at 0.05, picked").toBe(on);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

// ---- rung B.3: the pivot and the mouse's schemes ----------------------------------

type Pose = { position: number[]; target: number[] };
type Pt = { x: number; y: number };

/** settled()'s window and budget, in frames drawn rather than in wall time
 *  (rung E.3): OrbitControls' damping is applied a frame at a time (each
 *  frame keeps 1 - dampingFactor = 0.95 of the turn left), so the tail
 *  lasts a number of frames, not of seconds.  Until E.3 settled() polled
 *  every 150 ms, 80 times: on a host with a load average of 22 to 30 the
 *  page drew 13 frames a second, not 60 (attempt 2's trace: 1 to 4 frames a
 *  poll), and the turn after test 11's drag was still decaying (by 0.9 a
 *  poll, 3.6e-4 units at the 80th) when the 12 s ran out.  The window and
 *  the budget are the old ones counted at 60 frames a second:
 *  SETTLE_WINDOW = round(150 ms x 60 / s) = 9 frames, SETTLE_FRAMES = 80 x
 *  SETTLE_WINDOW = 720 frames.  A tail from a turn of 3 units over two
 *  frames needs about ln(1.5 / 1.35e-8) / -ln(0.95) = 361 of them, so the
 *  budget holds at any frame rate and still fails a view that never stops. */
const SETTLE_WINDOW = Math.round((150 * 60) / 1000);
const SETTLE_FRAMES = 80 * SETTLE_WINDOW;
/** A page that draws no frame for this long has stalled, which is not a
 *  camera that never settled: refused by its own words. */
const SETTLE_STALL_MS = 30_000;

/** The camera's pose once its damping has died down: settled when nothing
 *  moved by 1e-7 units over SETTLE_WINDOW frames drawn, within
 *  SETTLE_FRAMES frames (OrbitControls' tail decays geometrically a frame
 *  at a time; see SETTLE_WINDOW).  Read in the page, a frame at a time. */
async function settled(p: Page): Promise<Pose> {
  const r = await p.page.evaluate(
    ([window_, budget, stallMs]) =>
      new Promise<{ pose: Pose | null; frames: number; moved: number; stalled: boolean }>((resolve) => {
        const pose = (): Pose => (window as any).__involve.viewer.viewPose;
        const flat = (q: Pose): number[] => [...q.position, ...q.target];
        const seen: number[][] = [flat(pose())];
        let frames = 0;
        let moved = Infinity;
        let last = performance.now();
        const stall = setInterval(() => {
          if (performance.now() - last > stallMs) {
            clearInterval(stall);
            resolve({ pose: null, frames, moved, stalled: true });
          }
        }, 1000);
        const step = (): void => {
          last = performance.now();
          frames++;
          const q = pose();
          const now = flat(q);
          seen.push(now);
          if (seen.length > window_ + 1) seen.shift();
          if (seen.length === window_ + 1) {
            moved = Math.max(...now.map((v, k) => Math.abs(v - seen[0]![k]!)));
            if (moved < 1e-7) {
              clearInterval(stall);
              return resolve({ pose: q, frames, moved, stalled: false });
            }
          }
          if (frames >= budget) {
            clearInterval(stall);
            return resolve({ pose: null, frames, moved, stalled: false });
          }
          requestAnimationFrame(step);
        };
        requestAnimationFrame(step);
      }),
    [SETTLE_WINDOW, SETTLE_FRAMES, SETTLE_STALL_MS] as const,
  );
  if (r.stalled) throw new Error(`the page drew no frame for ${SETTLE_STALL_MS} ms (after ${r.frames} frames)`);
  if (!r.pose) throw new Error(`the camera never settled: still moving ${r.moved.toExponential(2)} units over ${SETTLE_WINDOW} frames after ${r.frames}`);
  // the frames it took, in the run's log: how close the budget came
  console.log(`settled: ${r.frames} frames of ${SETTLE_FRAMES}`);
  return r.pose;
}

/** What a move did to the camera: its view direction turned (deg), the
 *  distance to its target as a ratio, the target moved (display units). */
function change(a: Pose, b: Pose): { turned: number; distance: number; target: number } {
  const d = (q: Pose): number[] => q.position.map((v, k) => v - q.target[k]!);
  const n = (v: number[]): number => Math.hypot(...v);
  const da = d(a);
  const db = d(b);
  const cos = da.reduce((s, v, k) => s + v * db[k]!, 0) / (n(da) * n(db));
  return {
    turned: (Math.acos(Math.min(1, Math.max(-1, cos))) * 180) / Math.PI,
    distance: n(db) / n(da),
    target: n(a.target.map((v, k) => v - b.target[k]!)),
  };
}

/** Points of the view on a 12 px grid where the canvas itself is under the
 *  pointer (no panel over it), each with the body it picks (null: empty
 *  space), within the canvas's top `fraction`. */
async function viewPoints(p: Page, fraction = 1): Promise<{ x: number; y: number; body: number | null }[]> {
  return p.ev(`(() => {
    const c = document.querySelector("#view canvas");
    const r = c.getBoundingClientRect();
    const out = [];
    for (let y = r.top + 6; y < r.top + r.height * ${fraction}; y += 12)
      for (let x = r.left + 6; x < r.right; x += 12)
        if (document.elementFromPoint(x, y) === c) out.push({ x, y, body: window.__involve.viewer.pickBody(x, y) });
    return out;
  })()`);
}

/** A point on a body, the one furthest from the pivot's place now (so a
 *  pivot fixed there is not the target), with a body under every point
 *  within 8 px of it (a surface, not an edge), and no cord within the
 *  pick's reach of it (rung W.7, attempt 2: the info card's hint naming
 *  the pins made the card wider, the free part narrower and the relay's
 *  home view a little further off, and the point this chose fell where a
 *  cord is drawn over the body; the app's pick (pick.ts, pickWinner)
 *  rightly took the cord, and test 11 compared its pivot with the body's
 *  hit behind it.  A point on a body's surface is one with nothing drawn
 *  over it, as emptyPoint's has no cord near it). */
async function bodyPoint(p: Page, fraction = 1): Promise<Pt> {
  const pts = await viewPoints(p, fraction);
  const on = new Set(pts.filter((q) => q.body !== null).map((q) => `${q.x},${q.y}`));
  const candidates = pts.filter((q) => q.body !== null && [[12, 0], [-12, 0], [0, 12], [0, -12]].every(([dx, dy]) => on.has(`${q.x + dx!},${q.y + dy!}`)));
  const corded = await p.ev<boolean[]>(`${JSON.stringify(candidates.map((q) => [q.x, q.y]))}.map(([x, y]) => window.__involve.viewer.pick(x, y) !== null)`);
  const inner = candidates.filter((_, k) => !corded[k]);
  expect(inner.length, "points on a body's surface").toBeGreaterThan(0);
  const c = (await p.ev<any>("window.__involve.pivot()")).client as Pt;
  inner.sort((a, b) => Math.hypot(b.x - c.x, b.y - c.y) - Math.hypot(a.x - c.x, a.y - c.y));
  return inner[Math.floor(inner.length / 4)]!;
}

/** A point of the view with nothing under it, nor within 24 px. */
async function emptyPoint(p: Page): Promise<Pt> {
  const pts = await viewPoints(p);
  const bodies = pts.filter((q) => q.body !== null);
  const cords = async (q: Pt): Promise<boolean> => (await p.ev<any>(`window.__involve.viewer.pick(${q.x}, ${q.y})`)) !== null;
  for (const q of pts.filter((q) => q.body === null && bodies.every((b) => Math.hypot(b.x - q.x, b.y - q.y) > 24))) if (!(await cords(q))) return q;
  throw new Error("no empty point in the view");
}

/** A point of the view where a cord is drawn in front of a body, and the
 *  pick (pick.ts, pickWinner, what the hover and a click read) takes the
 *  cord: its pick and the body's hit behind it (attempt 2's defect 1). */
async function cordOverBody(p: Page): Promise<{ at: Pt; cord: any; body: any } | null> {
  return p.ev(`(async () => {
    const v = window.__involve.viewer;
    const c = document.querySelector("#view canvas");
    const r = c.getBoundingClientRect();
    for (let y = r.top + 3; y < r.bottom; y += 3)
      for (let x = r.left + 3; x < r.right; x += 3) {
        if (document.elementFromPoint(x, y) !== c) continue;
        const cord = v.pick(x, y);
        if (!cord || cord.drum !== null || cord.offPx > 0.5) continue;
        const body = v.pickBodyHit(x, y);
        if (!body || cord.ends.includes(body.body)) continue;
        if (!(body.depth > cord.depth + cord.radius)) continue;
        return { at: { x, y }, cord: { depth: cord.depth, radius: cord.radius, cable: cord.cable }, body };
      }
    return null;
  })()`);
}

/** A drag by the mouse from `a` by (dx, dy), `button` held (and a
 *  modifier: `true` is Shift, or "Control" or "Meta", the keys
 *  OrbitControls swaps an orbit and a pan by); `during` runs halfway, the
 *  button still down. */
async function drag(p: Page, a: Pt, dx: number, dy: number, button: "left" | "middle" | "right", mod: boolean | "Shift" | "Control" | "Meta" = false, during?: () => Promise<void>): Promise<void> {
  const key = mod === true ? "Shift" : mod || null;
  await p.page.mouse.move(a.x, a.y);
  if (key) await p.page.keyboard.down(key);
  await p.page.mouse.down({ button });
  await p.page.mouse.move(a.x + dx / 2, a.y + dy / 2, { steps: 6 });
  if (during) await during();
  await p.page.mouse.move(a.x + dx, a.y + dy, { steps: 6 });
  await p.page.mouse.up({ button });
  if (key) await p.page.keyboard.up(key);
}

/** Every panel closed (the view the canvas's alone). */
async function closePanels(p: Page): Promise<void> {
  for (const id of ["files", "bodies", "controls", "settings"]) {
    const lay = await p.ev<any>("window.__involve.layout()");
    if (lay.panels[id]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
  }
  await p.frames();
}

const near = (a: Pt, b: Pt): number => Math.hypot(a.x - b.x, a.y - b.y);

test("11: a double-click fixes the pivot on the surface; the view turns about it, held to a pixel; empty space and Reset view return it to the centre; a drag between two clicks makes no double", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    await closePanels(p);
    // at load: the model's centre, where the target is at home (test 14
    // holds a pan and an orbit from there)
    let pv = await p.ev<any>("window.__involve.pivot()");
    expect(pv.fixed).toBe("centre");
    expect(pv.display).toEqual((await p.ev<Pose>("window.__involve.viewer.viewPose")).target);
    const before = await settled(p);
    const at = await bodyPoint(p);
    const hit = await p.ev<any>(`window.__involve.viewer.pickBodyHit(${at.x}, ${at.y})`);
    await p.page.mouse.dblclick(at.x, at.y);
    await p.frames();
    pv = await p.ev<any>("window.__involve.pivot()");
    expect(pv.fixed, "fixed on the model").toBe("model");
    // the surface point under the pointer, in the world, and on its pixel
    for (let k = 0; k < 3; k++) expect(pv.world[k]).toBeCloseTo(hit.world[k], 9);
    expect(near(pv.client, at), "the pivot where the double-click was").toBeLessThan(1);
    expect(pv.shown, "its ring shown").toBe(true);
    expect(near(pv.mark, at), "the ring on it").toBeLessThan(1);
    // fixing it moves nothing
    expect(await p.ev<Pose>("window.__involve.viewer.viewPose")).toEqual(before);
    await p.ev("window.__involve.showPivot(60000)");
    await p.frames();
    await p.shot("pivot_fixed_1400");
    // a drag from elsewhere turns the view about it: the ring shown while it
    // turns, the pivot on its pixel at each step and once the damping is done
    const from = await emptyPoint(p);
    await p.ev("window.__involve.showPivot(0)");
    const mid: any[] = [];
    await drag(p, from, 160, 70, "left", false, async () => {
      await p.frames();
      mid.push(await p.ev<any>("window.__involve.pivot()"));
    });
    for (let i = 0; i < 8; i++) {
      await p.frames();
      mid.push(await p.ev<any>("window.__involve.pivot()"));
    }
    const after = await settled(p);
    const c = change(before, after);
    expect(c.turned, "the view turned").toBeGreaterThan(10);
    expect(c.target, "the target carried round the pivot").toBeGreaterThan(1);
    for (const m of mid) {
      expect(m.shown, "the ring shown while the view turns").toBe(true);
      expect(near(m.client, at), "the pivot held while the view turns").toBeLessThan(1);
      expect(near(m.mark, m.client), "the ring on the pivot").toBeLessThan(1);
    }
    const end = await p.ev<any>("window.__involve.pivot()");
    console.log(`B.3 pivot: turned ${c.turned.toFixed(1)} deg, the pivot ${near(end.client, at).toExponential(2)} px from where it was fixed`);
    expect(near(end.client, at), "the pivot where it was, the turn done").toBeLessThan(1);
    // the ring goes once the view is still
    await p.page.waitForFunction("!window.__involve.pivot().shown", undefined, { timeout: 15_000 });
    // the keys turn about it too
    await p.page.keyboard.press("Tab");
    await p.ev("document.querySelector('#view canvas').focus()");
    await p.page.keyboard.press("ArrowLeft");
    await p.page.keyboard.press("ArrowUp");
    await p.frames();
    expect(near((await p.ev<any>("window.__involve.pivot()")).client, at), "the keys' orbit about the pivot").toBeLessThan(1);
    // a double-click on a cord drawn in front of a body: the pivot on the
    // cord, at the depth its pick reads, not on the body behind it
    // (attempt 2's defect 1: the tooltip read the cord, the pivot the plate)
    const over = await cordOverBody(p);
    expect(over, "a cord drawn over a body in the relay's view").not.toBeNull();
    await p.page.mouse.dblclick(over!.at.x, over!.at.y);
    await p.frames();
    pv = await p.ev<any>("window.__involve.pivot()");
    console.log(`B.3 cord pivot: at depth ${pv.depth.toFixed(6)}, the cord's ${over!.cord.depth.toFixed(6)} (radius ${over!.cord.radius.toFixed(4)}), the body behind at ${over!.body.depth.toFixed(6)}`);
    expect(pv.fixed, "on a cord: fixed on the model").toBe("model");
    expect(near(pv.client, over!.at), "the pivot where the double-click was").toBeLessThan(1);
    expect(Math.abs(pv.depth - over!.cord.depth) / over!.cord.depth, "at the cord's depth").toBeLessThan(1e-6);
    await p.ev("window.__involve.showPivot(60000)");
    await p.frames();
    await p.shot("pivot_cord_1400");
    await p.ev("window.__involve.showPivot(0)");
    // a double-click on empty space: the model's centre (the display origin)
    const empty = await emptyPoint(p);
    await p.page.mouse.dblclick(empty.x, empty.y);
    await p.frames();
    pv = await p.ev<any>("window.__involve.pivot()");
    expect(pv.fixed, "on empty space: the model's centre").toBe("centre");
    for (const v of pv.display) expect(Math.abs(v)).toBeLessThan(1e-12);
    const centre = pv.client as Pt;
    await drag(p, empty, -120, 30, "left");
    await settled(p);
    expect(near((await p.ev<any>("window.__involve.pivot()")).client, centre), "the centre held while the view turns").toBeLessThan(1);
    // a double-click on the model again, then Reset view: back at the
    // model's centre, as a double-click on empty space puts it (the ruling
    // on attempt 1: not let go)
    const at2 = await bodyPoint(p);
    await p.page.mouse.dblclick(at2.x, at2.y);
    await p.frames();
    expect((await p.ev<any>("window.__involve.pivot()")).fixed).toBe("model");
    await showView(p.page, "controls");
    await p.page.click("#home");
    await settled(p);
    pv = await p.ev<any>("window.__involve.pivot()");
    expect(pv.fixed, "Reset view: the model's centre").toBe("centre");
    for (const v of pv.display) expect(Math.abs(v)).toBeLessThan(1e-12);
    // after a pan the view still turns about the model's centre, not the
    // target the pan moved
    await closePanels(p);
    const e2 = await emptyPoint(p);
    await drag(p, e2, 90, 40, "right");
    const panned = await settled(p);
    for (const v of panned.target) expect(Number.isFinite(v)).toBe(true);
    expect(Math.hypot(...panned.target), "the pan moved the target off the centre").toBeGreaterThan(0.5);
    const c2 = (await p.ev<any>("window.__involve.pivot()")).client as Pt;
    await drag(p, await emptyPoint(p), -100, 50, "left");
    const turned = await settled(p);
    expect(change(panned, turned).turned, "the view turned").toBeGreaterThan(10);
    expect(near((await p.ev<any>("window.__involve.pivot()")).client, c2), "the model's centre held through the turn after a pan").toBeLessThan(1);
    // a click, a drag, and a click back at the first place, within the
    // double-click's time: two clicks, not a double one (attempt 1's note 7)
    const b3 = await bodyPoint(p);
    const t0 = Date.now();
    await p.page.mouse.click(b3.x, b3.y);
    await p.page.mouse.down();
    await p.page.mouse.move(b3.x + 40, b3.y + 20, { steps: 2 });
    await p.page.mouse.up();
    await p.page.mouse.click(b3.x, b3.y);
    const dt = Date.now() - t0;
    console.log(`B.3 note 7: click, drag, click in ${dt} ms`);
    expect(dt, "the second click within the double-click's time").toBeLessThan(DOUBLE_MS);
    await p.frames();
    expect((await p.ev<any>("window.__involve.pivot()")).fixed, "a drag between makes two clicks").toBe("centre");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("11b: settled() fails a view that never stops, counted in frames (rung E.3's guard on the frame budget)", async ({ browser }) => {
  // settled() decides on frames drawn, not on wall time (SETTLE_WINDOW): a
  // camera that creeps 1e-6 units a frame, a move of 9e-6 over the window,
  // ninety times the 1e-7 it settles under, must use up the budget and be
  // refused, at any frame rate
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    await closePanels(p);
    await settled(p);
    await p.ev(`(() => {
      const creep = () => { if (!window.__creepOff) { window.__involve.viewer.camera.position.x += 1e-6; requestAnimationFrame(creep); } };
      requestAnimationFrame(creep);
    })()`);
    await expect(settled(p)).rejects.toThrow(`the camera never settled`);
    await p.ev("window.__creepOff = true");
    await settled(p);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("12: each mouse scheme does what keys.ts's table says: Involve's (1.4.1's) and Fusion 360's", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    await closePanels(p);
    expect((await p.ev<any>("window.__involve.settings()")).settings.mouse, "1.4.1's, the default").toBe("involve");
    const from = await emptyPoint(p);
    // one move and what it did, from the camera at rest
    const did = async (fn: () => Promise<void>): Promise<ReturnType<typeof change>> => {
      const a = await settled(p);
      await fn();
      return change(a, await settled(p));
    };
    const orbits = (c: ReturnType<typeof change>): void => {
      expect(c.turned, "an orbit turns the view").toBeGreaterThan(5);
      expect(c.distance).toBeCloseTo(1, 6);
    };
    const pans = (c: ReturnType<typeof change>): void => {
      expect(c.turned, "a pan turns nothing").toBeLessThan(1e-4);
      expect(c.distance).toBeCloseTo(1, 6);
      expect(c.target, "a pan moves the target").toBeGreaterThan(1);
    };
    const zooms = (c: ReturnType<typeof change>): void => {
      expect(c.turned, "a zoom turns nothing").toBeLessThan(1e-4);
      expect(Math.abs(c.distance - 1), "a zoom changes the distance").toBeGreaterThan(0.02);
    };
    // nothing: to what the last move's damping still adds (about 1e-9
    // display units a frame), where a drag of 120 px turns or moves the
    // view by degrees and units
    const nothing = (c: ReturnType<typeof change>): void => {
      expect(c.turned, "no turn").toBeLessThan(1e-4);
      expect(Math.abs(c.distance - 1), "no zoom").toBeLessThan(1e-9);
      expect(c.target, "no pan").toBeLessThan(1e-6);
    };
    // Involve's: a drag orbits, a right-drag and a drag with Shift, Ctrl
    // or Cmd held pan, a right-drag with one held orbits, a middle-drag
    // zooms whatever is held, the wheel zooms toward the pointer: every
    // drag row of keys.ts's table, each modifier at least once
    orbits(await did(() => drag(p, from, 120, 40, "left")));
    pans(await did(() => drag(p, from, 80, -30, "right")));
    pans(await did(() => drag(p, from, -60, 40, "left", true)));
    pans(await did(() => drag(p, from, 60, -40, "left", "Control")));
    pans(await did(() => drag(p, from, -50, 30, "left", "Meta")));
    orbits(await did(() => drag(p, from, -120, 30, "right", true)));
    orbits(await did(() => drag(p, from, 110, -30, "right", "Control")));
    zooms(await did(() => drag(p, from, 0, 60, "middle")));
    zooms(await did(() => drag(p, from, 0, -50, "middle", true)));
    // with a pivot fixed off the line of sight, the middle-drag zooms
    // straight ahead: the target stays, the direction stays, and the
    // pivot moves on the screen (attempt 1's defect 3: the words said it
    // zoomed toward the orbit's centre)
    {
      const pa = await bodyPoint(p);
      await p.page.mouse.dblclick(pa.x, pa.y);
      await p.frames();
      expect((await p.ev<any>("window.__involve.pivot()")).fixed).toBe("model");
      const c0 = (await p.ev<any>("window.__involve.pivot()")).client as Pt;
      const c = await did(() => drag(p, from, 0, 70, "middle"));
      zooms(c);
      expect(c.target, "the middle-drag leaves the target where it is").toBeLessThan(1e-6);
      const moved = near((await p.ev<any>("window.__involve.pivot()")).client, c0);
      console.log(`B.3 middle-drag with a pivot: distance x${c.distance.toFixed(3)}, the pivot ${moved.toFixed(1)} px off its place`);
      expect(moved, "not toward the pivot: it moves on the screen").toBeGreaterThan(2);
      await showView(p.page, "controls");
      await p.page.click("#home");
      await closePanels(p);
    }
    const wheelAt = await bodyPoint(p);
    const zoomCursor = async (): Promise<void> => {
      const c = await did(async () => {
        await p.page.mouse.move(wheelAt.x, wheelAt.y);
        await p.page.mouse.wheel(0, -300);
      });
      zooms(c);
      expect(c.distance, "the wheel closes in").toBeLessThan(1);
      expect(c.target, "toward the pointer, not the target").toBeGreaterThan(0.01);
    };
    await zoomCursor();
    await p.shot("scheme_involve");
    // Fusion 360's, chosen in Settings: the camera does not move for it
    const still = await settled(p);
    await showView(p.page, "settings");
    await p.page.selectOption("#set-mouse", "fusion");
    await p.page.locator("#set-mouse").scrollIntoViewIfNeeded();
    await p.shot("settings_mouse_1400");
    await closePanels(p);
    // (to 1e-6 display units, a hundred-millionth of the fitted model: the
    // wheel's damping is still decaying by about 1e-9 a frame; the
    // shell's no-shift test holds the switch from a camera at rest to the
    // float)
    const now = await settled(p);
    const drift = Math.max(...[...now.position, ...now.target].map((v, k) => Math.abs(v - [...still.position, ...still.target][k]!)));
    expect(drift, "the scheme changed, the camera where it was").toBeLessThan(1e-6);
    expect((await p.ev<any>("window.__involve.settings()")).settings.mouse).toBe("fusion");
    pans(await did(() => drag(p, from, 90, 30, "middle")));
    orbits(await did(() => drag(p, from, 120, -40, "middle", true)));
    orbits(await did(() => drag(p, from, -100, 30, "middle", "Control")));
    orbits(await did(() => drag(p, from, 90, 20, "middle", "Meta")));
    nothing(await did(() => drag(p, from, 120, 40, "left")));
    nothing(await did(() => drag(p, from, 120, 40, "right")));
    nothing(await did(() => drag(p, from, 120, 40, "left", true)));
    nothing(await did(() => drag(p, from, 120, 40, "left", "Control")));
    nothing(await did(() => drag(p, from, -120, 40, "right", true)));
    await zoomCursor();
    // Shift and a middle-drag turns about the pivot fixed, held to a pixel
    const at = await bodyPoint(p);
    await p.page.mouse.dblclick(at.x, at.y);
    expect((await p.ev<any>("window.__involve.pivot()")).fixed).toBe("model");
    orbits(await did(() => drag(p, from, -140, 50, "middle", true)));
    expect(near((await p.ev<any>("window.__involve.pivot()")).client, at), "the pivot held by Fusion's orbit").toBeLessThan(1);
    // a click still chooses a body under Fusion's
    await p.ev("window.__involve.select(null)");
    const body = await p.ev<number>(`window.__involve.viewer.pickBody(${at.x}, ${at.y})`);
    await p.page.waitForTimeout(600); // past a double-click's time
    await p.page.mouse.click(at.x, at.y);
    await p.frames();
    expect(await p.ev<number | null>("window.__involve.marks().selected"), "a click chooses the body").toBe(body);
    await p.shot("scheme_fusion");
    // kept across a reload, and the Settings' reset gives 1.4.1's back
    await p.page.reload();
    await p.ready();
    expect((await p.ev<any>("window.__involve.settings()")).settings.mouse).toBe("fusion");
    await showView(p.page, "settings");
    await p.page.click('[data-reset="mouse"]');
    expect((await p.ev<any>("window.__involve.settings()")).settings.mouse).toBe("involve");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

for (const theme of ["dark", "light"] as const) {
  test(`13: by touch at 360 px, ${theme}: a double tap fixes the pivot, one finger turns the view about it, in each scheme`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2, colorScheme: theme });
    try {
      await p.open(RELAY, 0);
      const cdp = await p.ctx.newCDPSession(p.page);
      const swipe = async (a: Pt, dx: number, dy: number, during?: () => Promise<void>): Promise<void> => {
        await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: a.x, y: a.y }] });
        for (let i = 1; i <= 12; i++) {
          await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: a.x + (dx * i) / 12, y: a.y + (dy * i) / 12 }] });
          if (i === 6 && during) await during();
        }
        await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      };
      // the setting and its words at 360 px
      await showView(p.page, "settings", true);
      await p.page.locator("#set-mouse").scrollIntoViewIfNeeded();
      await p.shot(`settings_mouse_360_${theme}`);
      for (const scheme of ["involve", "fusion"] as const) {
        await p.ev(`window.__involve.setSetting("mouse", ${JSON.stringify(scheme)})`);
        await closePanels(p);
        await p.ev("window.__involve.select(null)");
        // a point on the relay in the view's upper half (a tap opens the
        // read-out at the bottom; the second tap must land on the canvas)
        const at = await bodyPoint(p, 0.5);
        const a = await settled(p);
        await p.page.touchscreen.tap(at.x, at.y);
        await p.page.waitForTimeout(120);
        await p.page.touchscreen.tap(at.x, at.y);
        await p.frames();
        const pv = await p.ev<any>("window.__involve.pivot()");
        expect(pv.fixed, `${scheme}: a double tap fixes it on the model`).toBe("model");
        expect(near(pv.client, at), `${scheme}: where the taps were`).toBeLessThan(1);
        expect(pv.shown).toBe(true);
        await p.ev("window.__involve.showPivot(60000)");
        await p.frames();
        await p.shot(`pivot_touch_360_${scheme}_${theme}`);
        await p.ev("window.__involve.showPivot(0)");
        // one finger, from empty space above the model: an orbit about it
        const pts = await viewPoints(p, 0.5);
        const from = pts.filter((q) => q.body === null).sort((x, y) => near(y, at) - near(x, at))[0]!;
        let mid: any = null;
        await swipe(from, 90, 50, async () => {
          await p.frames();
          mid = await p.ev<any>("window.__involve.pivot()");
        });
        const b = await settled(p);
        const c = change(a, b);
        expect(c.turned, `${scheme}: one finger turned the view`).toBeGreaterThan(5);
        expect(mid?.shown, `${scheme}: the ring shown while it turns`).toBe(true);
        expect(near(mid.client, at), `${scheme}: the pivot held while it turns`).toBeLessThan(1);
        expect(near((await p.ev<any>("window.__involve.pivot()")).client, at), `${scheme}: the pivot held`).toBeLessThan(1);
        // a double tap on empty space: the model's centre
        const empty = await emptyPoint(p);
        await p.page.touchscreen.tap(empty.x, empty.y);
        await p.page.waitForTimeout(120);
        await p.page.touchscreen.tap(empty.x, empty.y);
        await p.frames();
        expect((await p.ev<any>("window.__involve.pivot()")).fixed, `${scheme}: a double tap on empty space`).toBe("centre");
        // fixed on the model again, then Reset view by a tap: the model's
        // centre (the ruling on attempt 1)
        await p.page.touchscreen.tap(at.x, at.y);
        await p.page.waitForTimeout(120);
        await p.page.touchscreen.tap(at.x, at.y);
        await p.frames();
        expect((await p.ev<any>("window.__involve.pivot()")).fixed, `${scheme}: fixed on the model again`).toBe("model");
        await showView(p.page, "controls", true);
        await p.page.locator("#home").scrollIntoViewIfNeeded();
        await p.page.tap("#home");
        await settled(p);
        expect((await p.ev<any>("window.__involve.pivot()")).fixed, `${scheme}: Reset view, the model's centre`).toBe("centre");
        for (const v of (await p.ev<any>("window.__involve.pivot()")).display) expect(Math.abs(v)).toBeLessThan(1e-12);
      }
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  });
}

test("14: a loaded run's pivot is the model's centre: after a pan the view turns about the centre, not the panned target; a new run puts it back there", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open(RELAY, 0);
    await closePanels(p);
    // the ruling on attempt 2 (restated on attempt 3): a loaded run's
    // pivot is the model's centre, the state Reset view gives
    let pv = await p.ev<any>("window.__involve.pivot()");
    expect(pv.fixed, "at load: the model's centre").toBe("centre");
    for (const v of pv.display) expect(Math.abs(v)).toBeLessThan(1e-12);
    // a pan moves the target off the centre, and the centre on screen
    const before = await settled(p);
    const c0 = pv.client as Pt;
    await drag(p, await emptyPoint(p), 90, 40, "right");
    const panned = await settled(p);
    expect(change(before, panned).target, "the pan moved the target").toBeGreaterThan(0.5);
    const c1 = (await p.ev<any>("window.__involve.pivot()")).client as Pt;
    expect(near(c1, c0), "the centre moved on screen with the pan").toBeGreaterThan(20);
    // an orbit then turns about the centre: it stays on its pixel, and the
    // target is carried round it (an orbit about the target would leave
    // the target where the pan put it)
    await drag(p, await emptyPoint(p), -100, 50, "left");
    const turned = await settled(p);
    const c = change(panned, turned);
    expect(c.turned, "the view turned").toBeGreaterThan(10);
    expect(c.distance).toBeCloseTo(1, 6);
    expect(c.target, "the target carried round the centre").toBeGreaterThan(0.5);
    const c2 = (await p.ev<any>("window.__involve.pivot()")).client as Pt;
    console.log(`B.3 load, pan, orbit: turned ${c.turned.toFixed(1)} deg, the target carried ${c.target.toFixed(3)}, the centre ${near(c2, c1).toExponential(2)} px from where the pan left it`);
    expect(near(c2, c1), "the model's centre held through the orbit after a pan").toBeLessThan(1);
    // a pivot fixed on the model, then a new run: the model's centre again
    const at = await bodyPoint(p);
    await p.page.mouse.dblclick(at.x, at.y);
    await p.frames();
    expect((await p.ev<any>("window.__involve.pivot()")).fixed).toBe("model");
    await p.ev(`window.__involve.openRun(${JSON.stringify(FAULTS)}, 0, "user")`);
    await p.ready();
    pv = await p.ev<any>("window.__involve.pivot()");
    expect(pv.fixed, "a new run: the model's centre").toBe("centre");
    for (const v of pv.display) expect(Math.abs(v)).toBeLessThan(1e-12);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("15: the hint names the contact, runner, screw and joint spring too; the card keeps 1.22.0's width, the home view moved only where the part above the card is the larger", async ({ browser }) => {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      for (const id of [RELAY, FAULTS]) {
        await p.open(id);
        const r = await p.ev<any>(`(() => {
          const I = window.__involve;
          const el = document.getElementById("readoutHint");
          const box = () => { const b = document.getElementById("info").getBoundingClientRect(); return { w: b.width, h: b.height }; };
          const lines = () => Math.round(el.getBoundingClientRect().height / parseFloat(getComputedStyle(el).lineHeight));
          const now = { text: el.textContent, card: box(), lines: lines(), free: I.view().freeNow };
          const keep = [el.textContent, el.style.maxWidth];
          el.textContent = ${JSON.stringify(HINT_WIDTH_OF)};
          el.style.maxWidth = "";
          const before = { card: box(), lines: lines(), free: I.view().freeNow };
          el.textContent = keep[0];
          el.style.maxWidth = keep[1];
          return { now, before };
        })()`);
        const q = (f: { x: number; y: number; w: number; h: number }): string => `${f.w.toFixed(1)} x ${f.h.toFixed(1)} at (${f.x.toFixed(0)}, ${f.y.toFixed(0)})`;
        console.log(`15: ${id} at ${w} x ${h}: the card ${r.before.card.w.toFixed(1)} x ${r.before.card.h.toFixed(1)} with 1.22.0's hint (${r.before.lines} line), ${r.now.card.w.toFixed(1)} x ${r.now.card.h.toFixed(1)} as built (${r.now.lines} lines); the free part ${q(r.before.free)} before, ${q(r.now.free)} after`);
        expect(r.now.text).toBe(READOUT_HINT);
        // the card's width 1.22.0's, the hint wrapped to one more line
        expect(Math.abs(r.now.card.w - r.before.card.w), "the card's width").toBeLessThan(0.5);
        expect(r.before.lines).toBe(1);
        expect(r.now.lines).toBe(2);
        if (w === 1400) {
          // the free part beside the card: its width the card's, unmoved
          expect(r.now.free, "the free part at 1400 x 860").toEqual(r.before.free);
        } else {
          // the free part above the card: its width as before, shorter by
          // the card's one more line
          expect(r.now.free.w).toBe(r.before.free.w);
          expect(Math.abs(r.before.free.h - r.now.free.h - (r.now.card.h - r.before.card.h)), "shorter by the card's line").toBeLessThan(0.01);
          expect(r.now.free.h).toBeLessThan(r.before.free.h);
        }
      }
      await p.shot(`hint_${w}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});
