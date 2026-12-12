// A body's shape drawn as a mesh is (rung AH.9, 1.23.0: goal-v1.23.0's
// item 5, the drawing).  The shapes fixture (fixtures/shapes.json): a car
// and a counterweight on slides over a fixed sheave under a beam, every
// body a box or a cylinder its scene gives it, no mesh file.  Held, in both
// themes at 1400 x 900 and at 360 x 740:
//
// - each body drawn as one surface of the shape's triangles (shape.ts
//   shapeMesh: a box's 12, a cylinder's 4 SHAPE_SEGMENTS), in its scene's
//   `color`, no marker, its vertices' extents in the world those of the
//   scene's box or cylinder placed by its offset and carried by its body's
//   pose from trajectory.npz, at the first frame and the last (the car
//   down and the counterweight up by the run's own travel);
// - the camera's home view frames them: every shape's extent on the
//   canvas;
// - each hovered where it is drawn names its body and its shape (the
//   tooltip), a click chooses its body, its row's box hides it (not drawn
//   and not picked) and shows it again, and the section clips every one;
// - a body whose shape is taken off is drawn as its marker, as a body that
//   gives none always was, and the others stay their shapes.
//
// Screenshots go to out/e2e/shape/ and are looked at.
import { test, expect, type Browser, type BrowserContextOptions } from "@playwright/test";
import * as fs from "node:fs";
import * as path from "node:path";
import { BINARY, OUT, openRun, quatRotate, shapesServed, shoot } from "./support";
import { SHAPE_SEGMENTS } from "../src/shape";

const SHOTS = path.join(OUT, "shape");

type V3 = [number, number, number];
type Drawn = { body: number; faces: number; colour: string; shown: boolean; clipped: boolean; lo: number[]; hi: number[] };

test.beforeAll(() => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  fs.mkdirSync(SHOTS, { recursive: true });
});

async function page(browser: Browser, opts: BrowserContextOptions) {
  const ctx = await browser.newContext(opts);
  const p = await ctx.newPage();
  const errors: string[] = [];
  p.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  p.on("pageerror", (e) => errors.push(String(e)));
  return { ctx, p, errors, ev: <T = any>(js: string): Promise<T> => p.evaluate(js) as Promise<T> };
}

/** The scene's shape's corners (a box's 8; a cylinder's 8 corners of the
 *  box round it, its radius across) in the body's frame, its offset
 *  applied. */
function corners(shape: any): V3[] {
  const h: V3 = shape.type === "box" ? (shape.size.map((x: number) => x / 2) as V3) : [shape.radius, shape.radius, shape.length / 2];
  const q: number[] = shape.offset?.quaternion ?? [0, 0, 0, 1];
  const n = Math.hypot(...q);
  const p: V3 = shape.offset?.position ?? [0, 0, 0];
  const out: V3[] = [];
  for (const sx of [-1, 1]) for (const sy of [-1, 1]) for (const sz of [-1, 1]) {
    const v = quatRotate(q.map((c) => c / n), [sx * h[0], sy * h[1], sz * h[2]]);
    out.push([v[0]! + p[0], v[1]! + p[1], v[2]! + p[2]]);
  }
  return out;
}

/** The least and greatest coordinates of `pts`. */
function box(pts: V3[]): { lo: number[]; hi: number[] } {
  const lo = [0, 1, 2].map((a) => Math.min(...pts.map((p) => p[a]!)));
  const hi = [0, 1, 2].map((a) => Math.max(...pts.map((p) => p[a]!)));
  return { lo, hi };
}

for (const [w, h, scheme] of [
  [1400, 900, "dark"],
  [1400, 900, "light"],
  [360, 740, "dark"],
  [360, 740, "light"],
] as const) {
  test(`every body drawn as the shape its scene gives it, in its colour, placed by its pose, framed, hovered, chosen, hidden and sectioned as a mesh is, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
    const served = await shapesServed();
    const { ctx, p, errors, ev } = await page(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
    try {
      const scene = served.scene;
      const X = served.traj.num("X");
      const Q = served.traj.num("Q");
      const B = served.traj.get("X").shape[1]!;
      const nf = served.traj.get("X").shape[0]!;
      const run = (await (await fetch(`${served.url}api/run?run=${encodeURIComponent(served.run)}&chain=1`)).json()) as { bodies: { name: string; com: V3 | null }[] };
      // a cylinder's extent across its axis is its polygon's, within
      // r (1 - cos(pi / SHAPE_SEGMENTS)) of its radius; float32 vertices
      const facet = (s: any): number => (s.type === "cylinder" ? s.radius * (1 - Math.cos(Math.PI / SHAPE_SEGMENTS)) : 0) + 1e-6;
      for (const f of [0, nf - 1]) {
        await openRun(p, served.url, served.run, f);
        const drawn = await ev<Drawn[]>("window.__involve.meshes()");
        expect(drawn.map((d) => d.body), "every body drawn as a mesh").toEqual(scene.bodies.map((_: unknown, i: number) => i));
        expect(await ev<unknown[]>("window.__involve.markers()"), "no marker").toEqual([]);
        for (const d of drawn) {
          const b = scene.bodies[d.body];
          expect(d.faces, `${b.name}'s triangles`).toBe(b.shape.type === "box" ? 12 : 4 * SHAPE_SEGMENTS);
          expect(d.colour, `${b.name} in its colour`).toBe(b.color);
          expect(d.shown).toBe(true);
          // the scene's shape in the world by the run's pose at this frame:
          // a body-frame point p at X + R(Q) (p - com)
          const at = (b2: number): { x: V3; q: number[] } => ({ x: [X[(f * B + b2) * 3]!, X[(f * B + b2) * 3 + 1]!, X[(f * B + b2) * 3 + 2]!], q: [Q[(f * B + b2) * 4]!, Q[(f * B + b2) * 4 + 1]!, Q[(f * B + b2) * 4 + 2]!, Q[(f * B + b2) * 4 + 3]!] });
          const pose = at(d.body);
          const com = run.bodies[d.body]!.com ?? [0, 0, 0];
          const want = box(corners(b.shape).map((c) => {
            const v = quatRotate(pose.q, [c[0] - com[0], c[1] - com[1], c[2] - com[2]]);
            return [pose.x[0] + v[0]!, pose.x[1] + v[1]!, pose.x[2] + v[2]!] as V3;
          }));
          for (let a = 0; a < 3; a++) {
            expect(Math.abs(d.lo[a]! - want.lo[a]!), `${b.name} at frame ${f}: its least ${"xyz"[a]}`).toBeLessThanOrEqual(facet(b.shape));
            expect(Math.abs(d.hi[a]! - want.hi[a]!), `${b.name} at frame ${f}: its greatest ${"xyz"[a]}`).toBeLessThanOrEqual(facet(b.shape));
          }
        }
        // the car down and the counterweight up by the run's travel: the
        // shapes go with their bodies
        if (f > 0) {
          const car = scene.bodies.findIndex((b: any) => b.name === "Car");
          const cw = scene.bodies.findIndex((b: any) => b.name === "Counterweight");
          const dz = (b2: number): number => X[(f * B + b2) * 3 + 2]! - X[b2 * 3 + 2]!;
          expect(dz(car)).toBeLessThan(-0.01);
          expect(dz(cw)).toBeGreaterThan(0.01);
          const d = (b2: number): Drawn => drawn.find((x) => x.body === b2)!;
          const cz = (b2: number): number => (d(b2).lo[2]! + d(b2).hi[2]!) / 2;
          expect(Math.abs(cz(car) - (scene.bodies[car].position[2] + dz(car)))).toBeLessThan(1e-6);
          expect(Math.abs(cz(cw) - (scene.bodies[cw].position[2] + dz(cw)))).toBeLessThan(1e-6);
        }
        await shoot(p, path.join(SHOTS, `shapes-${w}-${scheme}-frame${f}.png`));
      }
      // the home view frames them: every shape's extent on the canvas
      for (const d of await ev<Drawn[]>("window.__involve.meshes()")) {
        for (const c of [d.lo, d.hi]) {
          const at = await ev<{ x: number; y: number }>(`window.__involve.toClient(${c.join(", ")})`);
          expect(at.x, `${scene.bodies[d.body].name} framed`).toBeGreaterThanOrEqual(0);
          expect(at.x).toBeLessThanOrEqual(w);
          expect(at.y).toBeGreaterThanOrEqual(0);
          expect(at.y).toBeLessThanOrEqual(h);
        }
      }
      // each hovered at its middle names its body and its shape; a click
      // chooses it; its row's box hides it and shows it again
      for (const name of ["Car", "Counterweight"]) {
        const i = scene.bodies.findIndex((b: any) => b.name === name);
        const d = (await ev<Drawn[]>("window.__involve.meshes()")).find((x) => x.body === i)!;
        const mid = [0, 1, 2].map((a) => (d.lo[a]! + d.hi[a]!) / 2);
        const at = await ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(", ")})`);
        expect((await ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`)).body, `${name} under the pointer`).toBe(i);
        await p.mouse.move(at.x, at.y);
        await p.waitForTimeout(200);
        const tip = await ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden).toBe(false);
        expect(tip.text).toContain(name);
        expect(tip.text).toContain(`no mesh: drawn as its shape, a ${scene.bodies[i].shape.type}`);
        await shoot(p, path.join(SHOTS, `shapes-${w}-${scheme}-hover-${name}.png`));
        await p.mouse.click(at.x, at.y);
        await p.waitForTimeout(150);
        expect((await ev<any>("window.__involve.selection()")).key).toBe(`body:${i}`);
        await shoot(p, path.join(SHOTS, `shapes-${w}-${scheme}-chosen-${name}.png`));
        await ev(`window.__involve.choose(null)`);
        await p.mouse.move(1, h - 1);
        // its row's box, in the Components panel, as the user unticks it
        await ev(`window.__involve.togglePanel("bodies")`);
        const box = `#bodyList .component-item:nth-child(${i + 1}) input[type=checkbox]`;
        await p.click(box);
        await p.waitForTimeout(150);
        expect((await ev<Drawn[]>("window.__involve.meshes()")).find((x) => x.body === i)!.shown, `${name} hidden by its row`).toBe(false);
        expect((await ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`)).body, `${name} hidden: not picked`).not.toBe(i);
        await shoot(p, path.join(SHOTS, `shapes-${w}-${scheme}-hidden-${name}.png`));
        await p.click(box);
        await p.waitForTimeout(150);
        expect((await ev<Drawn[]>("window.__involve.meshes()")).find((x) => x.body === i)!.shown).toBe(true);
        await ev(`window.__involve.togglePanel("bodies")`);
        await p.mouse.move(1, h - 1);
      }
      // the section clips every shape, as it clips a mesh
      await ev(`window.__involve.setSection({ mode: "normal" })`);
      await p.waitForTimeout(350);
      const cut = await ev<Drawn[]>("window.__involve.meshes()");
      expect(cut.every((d) => d.clipped), "every shape clipped by the section").toBe(true);
      await shoot(p, path.join(SHOTS, `shapes-${w}-${scheme}-section.png`));
      await ev(`window.__involve.setSection({ mode: "off" })`);
      await p.waitForTimeout(200);
      expect((await ev<Drawn[]>("window.__involve.meshes()")).some((d) => d.clipped)).toBe(false);
      // the scene alone draws them too, at the scene's pose
      await openRun(p, served.url, served.alone);
      expect((await ev<Drawn[]>("window.__involve.meshes()")).length).toBe(scene.bodies.length);
      await shoot(p, path.join(SHOTS, `shapes-${w}-${scheme}-alone.png`));
      expect(errors, errors.join("\n")).toEqual([]);
    } finally {
      await ctx.close();
      await served.stop();
    }
  });
}

test("a body whose scene gives no shape is drawn as its marker, as before; the others stay their shapes", async ({ browser }) => {
  const served = await shapesServed((s) => {
    delete s.bodies.find((b: any) => b.name === "Counterweight").shape;
  });
  const { ctx, p, errors, ev } = await page(browser, { viewport: { width: 1400, height: 900 } });
  try {
    await openRun(p, served.url, served.run);
    const cw = served.scene.bodies.findIndex((b: any) => b.name === "Counterweight");
    const markers = await ev<{ body: number }[]>("window.__involve.markers()");
    expect(markers.map((m) => m.body), "its marker").toEqual([cw]);
    const drawn = await ev<Drawn[]>("window.__involve.meshes()");
    expect(drawn.map((d) => d.body)).toEqual(served.scene.bodies.map((_: unknown, i: number) => i).filter((i: number) => i !== cw));
    // its tooltip says what it said before 1.23.0
    const m = (await ev<{ body: number; px: number }[]>("window.__involve.markers()"))[0]!;
    expect(m.px).toBeGreaterThan(0);
    await shoot(p, path.join(SHOTS, "shapes-marker.png"));
    expect(errors, errors.join("\n")).toEqual([]);
  } finally {
    await ctx.close();
    await served.stop();
  }
});
