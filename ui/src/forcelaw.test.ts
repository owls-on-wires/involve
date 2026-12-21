// forcelaw.ts (rung AD.7, 1.20.0): each force law's glyph between its
// points, and its words, held to the ladder's three scenes
// (tests/cases/magnet_latch, damper_terminal, bumper_settle), read here.
//
// The glyphs' geometry: a magnet's two faces square to the line and
// exactly L apart (its gap), each with its back plate behind it, away from
// the other; a damper's cylinder of a fixed length on body_a's point under
// any L, its piston mid-cylinder at the lay and moving with L until it is
// clamped, its rod ending on body_b's point; a bumper's pad face at L0
// while open and at L (body_b's point) while compressed, its radius then
// keeping the pad's volume until its cap.
import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import {
  BUMPER_BULGE_MAX,
  BUMPER_STRIKER_SHARE,
  CIRCLE_POINTS,
  DAMPER_CYLINDER_SHARE,
  DAMPER_PISTON_SHARE,
  FORCE_GLYPH_SCENE_FRACTION,
  FORCE_KINDS,
  MAGNET_THICKNESS_SHARE,
  SIDE_LINES,
  bumperGlyph,
  damperGlyph,
  decodeForces,
  forceEnds,
  forceGlyph,
  forceOfEvent,
  forceReadout,
  forceTip,
  forceDisplayWords,
  forceWords,
  forcesOf,
  givenSize,
  glyphRadius,
  lineFrame,
  magnetGlyph,
  padAt,
  pistonAt,
  stateWords,
  type ForceInfo,
} from "./forcelaw";
import { DEFAULT_COIL_SCENE_FRACTION, type V3 } from "./spring";
import { eventMark, markWords, type MarkNames } from "./eventmark";
import { eventValueWords } from "./events";
import { fmtLength } from "./units";
import { formatNewtons } from "./tension";
import type { RunEvent } from "./api";
import { PALETTES, forceLawColour } from "./theme";

const REPO = path.resolve(__dirname, "..", "..");
type Scene = { bodies: { name: string }[]; forces: Record<string, unknown>[] };
const sceneOf = (c: string): Scene => JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", c, "scene.json"), "utf8")) as Scene;

/** The ladder's scene's force laws as `/api/nodes?forces=1` answers them
 *  (PROTOCOL.md's shape, built here from the scene: bodies by name and
 *  index, each kind's own fields). */
function answerOf(c: string): { forces: Record<string, unknown>[] } {
  const sc = sceneOf(c);
  const idx = (n: unknown): number | null => (typeof n === "string" ? sc.bodies.findIndex((b) => b.name === n) : null);
  return {
    forces: sc.forces.map((f) => ({
      name: f.name,
      kind: f.kind,
      body_a: f.body_a,
      body_a_index: idx(f.body_a),
      point_a: f.point_a,
      body_b: f.body_b ?? null,
      body_b_index: idx(f.body_b),
      point_b: f.point_b,
      ...(f.kind === "magnet" ? { F0: f.F0 ?? null, g0: f.g0 ?? null, table: f.table ?? null } : {}),
      ...(f.kind === "damper" ? { damping: f.damping } : {}),
      ...(f.kind === "bumper" ? { stiffness: f.stiffness, damping: f.damping ?? 0, rest_length: f.rest_length } : {}),
    })),
  };
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const norm = (a: V3): number => Math.sqrt(dot(a, a));
const TOL = 1e-12;

/** A closed circle's centre (its points' mean, the closing point left
 *  out), its radius (every point's distance from the centre, which must
 *  agree) and its plane's distance along `u` from `a`, each point's (which
 *  must agree: the circle square to the line). */
function circleOf(pts: V3[], a: V3, u: V3): { centre: V3; radius: number; along: number } {
  expect(pts.length).toBe(CIRCLE_POINTS + 1);
  expect(norm(sub(pts[0]!, pts[pts.length - 1]!))).toBeLessThan(TOL);
  const ring = pts.slice(0, -1);
  const c: V3 = [0, 1, 2].map((i) => ring.reduce((s, p) => s + p[i]!, 0) / ring.length) as V3;
  const radius = norm(sub(ring[0]!, c));
  const along = dot(sub(c, a), u);
  for (const p of ring) {
    expect(Math.abs(norm(sub(p, c)) - radius)).toBeLessThan(TOL);
    expect(Math.abs(dot(sub(p, a), u) - along)).toBeLessThan(TOL);
  }
  return { centre: c, radius, along };
}

// a tilted line, so no axis lines up with the glyph's basis by accident
const A: V3 = [0.1, -0.2, 0.3];
const dir = (): V3 => {
  const d: V3 = [1, 2, -2];
  const n = norm(d);
  return [d[0] / n, d[1] / n, d[2] / n];
};
const at = (L: number): V3 => {
  const u = dir();
  return [A[0] + u[0] * L, A[1] + u[1] * L, A[2] + u[2] * L];
};
const R = 0.005;

describe("a magnet's glyph: its two faces at its gap", () => {
  for (const L of [0.001, 0.004, 0.25]) {
    it(`draws both faces square to the line, exactly L = ${L} m apart, each plate behind its face`, () => {
      const g = magnetGlyph(A, at(L), R);
      const u = dir();
      // two plates of (face, back, SIDE_LINES side lines)
      expect(g.lines.length).toBe(2 * (2 + SIDE_LINES));
      const faceA = circleOf(g.lines[0]!, A, u);
      const backA = circleOf(g.lines[1]!, A, u);
      const faceB = circleOf(g.lines[2 + SIDE_LINES]!, A, u);
      const backB = circleOf(g.lines[3 + SIDE_LINES]!, A, u);
      for (const c of [faceA, backA, faceB, backB]) expect(Math.abs(c.radius - R)).toBeLessThan(TOL);
      // the gap drawn between the faces is the law's g = L
      expect(Math.abs(faceA.along - 0)).toBeLessThan(TOL);
      expect(Math.abs(faceB.along - L)).toBeLessThan(TOL);
      expect(Math.abs(faceB.along - faceA.along - L)).toBeLessThan(TOL);
      // each back plate MAGNET_THICKNESS_SHARE r behind its face, away
      // from the other: nothing drawn in the gap
      expect(Math.abs(backA.along - -MAGNET_THICKNESS_SHARE * R)).toBeLessThan(TOL);
      expect(Math.abs(backB.along - (L + MAGNET_THICKNESS_SHARE * R))).toBeLessThan(TOL);
      // the side lines join face and back at the face's radius
      for (const s of [...g.lines.slice(2, 2 + SIDE_LINES), ...g.lines.slice(4 + SIDE_LINES)]) {
        expect(s.length).toBe(2);
        const along = s.map((p) => dot(sub(p, A), u)).sort((x, y) => x - y);
        expect(along[1]! - along[0]!).toBeCloseTo(MAGNET_THICKNESS_SHARE * R, 12);
      }
      // its dot is the gap's middle
      expect(norm(sub(g.dot, at(L / 2)))).toBeLessThan(TOL);
    });
  }
  it("draws nothing where its points are one", () => {
    expect(magnetGlyph(A, A, R).lines).toEqual([]);
  });
});

describe("a damper's glyph: a dashpot stretching with L", () => {
  const lay = 1;
  for (const L of [0.2, 0.75, 1, 1.2, 3.4]) {
    it(`keeps its cylinder ${DAMPER_CYLINDER_SHARE} of its lay's length at L = ${L} m, the piston at its rule, the rod on b's point`, () => {
      const B = at(L);
      const g = damperGlyph(A, B, R, lay);
      const u = dir();
      expect(g.lines.length).toBe(2 + SIDE_LINES + 2);
      const bottom = circleOf(g.lines[0]!, A, u);
      const mouth = circleOf(g.lines[1]!, A, u);
      const piston = circleOf(g.lines[2 + SIDE_LINES]!, A, u);
      const cylinder = DAMPER_CYLINDER_SHARE * lay;
      expect(Math.abs(bottom.along)).toBeLessThan(TOL);
      expect(Math.abs(mouth.along - cylinder)).toBeLessThan(TOL);
      expect(Math.abs(bottom.radius - R)).toBeLessThan(TOL);
      expect(Math.abs(mouth.radius - R)).toBeLessThan(TOL);
      expect(Math.abs(piston.radius - DAMPER_PISTON_SHARE * R)).toBeLessThan(TOL);
      // the piston: mid-cylinder at the lay, moving one for one with L,
      // clamped to the cylinder's bottom and mouth
      const want = Math.min(cylinder, Math.max(0, L - (lay - cylinder / 2)));
      expect(Math.abs(piston.along - want)).toBeLessThan(TOL);
      expect(pistonAt(L, lay)).toEqual({ cylinder, piston: want });
      // the rod from the piston's centre to b's point
      const rod = g.lines[3 + SIDE_LINES]!;
      expect(norm(sub(rod[0]!, piston.centre))).toBeLessThan(TOL);
      expect(norm(sub(rod[1]!, B))).toBeLessThan(TOL);
      expect(norm(sub(g.dot, piston.centre))).toBeLessThan(TOL);
    });
  }
  it("sits mid-cylinder at its lay, and a lay not known is its length now", () => {
    expect(pistonAt(1, 1).piston).toBeCloseTo(DAMPER_CYLINDER_SHARE / 2, 15);
    expect(pistonAt(2, 0)).toEqual(pistonAt(2, 2));
  });
});

describe("a bumper's glyph: a pad at L0, compressed when L < L0", () => {
  const L0 = 0.01;
  for (const L of [0.011, 0.01, 0.009019, 0.004, 0.001]) {
    it(`puts its face at ${L >= L0 ? "L0" : "L"} at L = ${L} m, its radius keeping the pad's volume up to its cap`, () => {
      const B = at(L);
      const g = bumperGlyph(A, B, R, L0);
      const u = dir();
      expect(g.lines.length).toBe(2 + SIDE_LINES + 1);
      const base = circleOf(g.lines[0]!, A, u);
      const face = circleOf(g.lines[1]!, A, u);
      const striker = circleOf(g.lines[2 + SIDE_LINES]!, A, u);
      expect(Math.abs(base.along)).toBeLessThan(TOL);
      const closed = L < L0;
      expect(Math.abs(face.along - (closed ? L : L0))).toBeLessThan(TOL);
      // open, the free radius; pressed, pi r^2 L = pi R^2 L0 until the cap
      const want = closed ? Math.min(BUMPER_BULGE_MAX * R, R * Math.sqrt(L0 / L)) : R;
      expect(Math.abs(face.radius - want)).toBeLessThan(TOL);
      expect(Math.abs(base.radius - want)).toBeLessThan(TOL);
      if (closed && want < BUMPER_BULGE_MAX * R) expect(Math.abs(face.radius ** 2 * L - R ** 2 * L0)).toBeLessThan(1e-18);
      // the striker on b's point
      expect(Math.abs(striker.along - L)).toBeLessThan(TOL);
      expect(Math.abs(striker.radius - BUMPER_STRIKER_SHARE * R)).toBeLessThan(TOL);
      expect(norm(sub(g.dot, face.centre))).toBeLessThan(TOL);
      expect(padAt(L, L0, R).closed).toBe(closed);
    });
  }
  it("draws its pad at its length now where its free length is not known", () => {
    expect(padAt(0.02, null, R)).toEqual({ face: 0.02, radius: R, closed: false });
  });
});

describe("the ladder's force laws read, placed and named", () => {
  const read = (c: string): ForceInfo => forcesOf(answerOf(c))[0]!;
  it("reads each kind's fields from the protocol's answer, a malformed entry dropped", () => {
    const m = read("magnet_latch");
    const sc = sceneOf("magnet_latch").forces[0]!;
    expect(m.kind).toBe("magnet");
    expect(m.F0).toBe(sc.F0);
    expect(m.g0).toBe(sc.g0);
    expect(m.table).toBeNull();
    expect(read("damper_terminal").damping).toBe(sceneOf("damper_terminal").forces[0]!.damping);
    const b = read("bumper_settle");
    const bs = sceneOf("bumper_settle").forces[0]!;
    expect([b.stiffness, b.damping, b.rest_length]).toEqual([bs.stiffness, bs.damping, bs.rest_length]);
    expect(FORCE_KINDS).toEqual(["magnet", "damper", "bumper"]);
    expect(forcesOf({ forces: [{ name: "x", kind: "spring", body_a: "A", point_a: [0, 0, 0], point_b: [0, 0, 0] }, { name: 1 }] })).toEqual([]);
    expect(forcesOf({})).toEqual([]);
  });
  it("places its ends by its bodies' poses, a world end as written, and sizes its glyph from the scene", () => {
    const b = read("bumper_settle");
    const pose = { X: [0, 0, -0.5] as V3, Q: [0, 0, 0, 1] as [number, number, number, number], com: [0, 0, 0] as V3 };
    const still = { X: [0, 0, 0] as V3, Q: [0, 0, 0, 1] as [number, number, number, number], com: [0, 0, 0] as V3 };
    // body_b (the Frame) with no pose: not drawn, as a spring is not
    expect(forceEnds(b, (i) => (i === b.body_a_index ? pose : null))).toBeNull();
    const ends = forceEnds(b, (i) => (i === b.body_a_index ? pose : still))!;
    expect(ends[0]).toEqual([0, 0, -0.5]);
    expect(ends[1]).toEqual(sceneOf("bumper_settle").forces[0]!.point_b);
    // a world end as written
    expect(forceEnds({ ...b, body_b_index: null }, () => pose)![1]).toEqual(b.point_b);
    const size = 0.5;
    const g = forceGlyph(b, ends[0], ends[1], size, 0);
    const r = FORCE_GLYPH_SCENE_FRACTION * size;
    expect(FORCE_GLYPH_SCENE_FRACTION).toBe(DEFAULT_COIL_SCENE_FRACTION / 2);
    expect(g.lines.length).toBe(bumperGlyph(ends[0], ends[1], r, b.rest_length).lines.length);
    expect(lineFrame(ends[0], ends[1])).not.toBeNull();
  });
  it("says its law, state, force and length in the settings' units", () => {
    const fmt = { force: (n: number) => `${n} N`, length: (m: number) => `${m} m` };
    const m = read("magnet_latch");
    const sc = sceneOf("magnet_latch").forces[0]!;
    const tip = forceTip(m, { force: 6.5, length: 0.002 }, fmt);
    expect(tip.name).toBe(sc.name);
    expect(tip.lines[0]).toBe(`magnet, F0 ${String(sc.F0)} N at g0 ${String(sc.g0)} m`);
    expect(tip.lines[2]).toBe("pulling: force 6.5 N, gap 0.002 m");
    const b = read("bumper_settle");
    expect(stateWords(b, { force: -0.981, length: 0.009019 })).toBe("closed");
    expect(stateWords(b, { force: 0, length: 0.011 })).toBe("open");
    const d = read("damper_terminal");
    expect(stateWords(d, { force: 0.49, length: 2 })).toBe("lengthening");
    expect(forceWords(d, fmt).detail).toBe("damper");
    const ro = forceReadout(b, { scene: false, force: -0.981, length: 0.009019 }, fmt);
    expect(ro.title).toBe(`${b.name} (bumper)`);
    expect(ro.values.map((v) => [v.label, v.value])).toEqual([
      ["force", -0.981],
      ["length", 0.009019],
    ]);
    expect(forceReadout(b, { scene: true, force: null, length: null }, fmt).lines[0]).toBe("force: none in a scene alone (open its run to see it)");
  });
  it("reads the turns' series and finds an event's force law by its force_law value", () => {
    const d = decodeForces({ count: 2, forces: [{ name: "pad", force: [0, -0.5], length: [0.011, null] }] })!;
    expect(d.names).toEqual(["pad"]);
    expect(d.frames[1]!.force).toEqual([-0.5]);
    expect(Number.isNaN(d.frames[1]!.length[0])).toBe(true);
    expect(decodeForces({ count: 1 })).toBeNull();
    expect(forceOfEvent({ force_law: "pad", speed: 0.1 }, ["catch", "pad"])).toBe(1);
    expect(forceOfEvent({ law: "pad" }, ["pad"])).toBe(-1);
  });
});

// The glyphs' sizes as ui/README.md says them (docs/viewer.md is generated
// from it), held to the constants they come from: a guard against the
// words going stale when a share moves.
describe("ui/README.md's words on the glyphs", () => {
  const readme = fs.readFileSync(path.join(REPO, "ui", "README.md"), "utf8").replace(/\s+/g, " ");
  const share = (f: number): string => ({ 0.5: "half", 2: "twice" })[f] ?? String(f);
  it("says each share the code draws", () => {
    expect(readme).toContain(`The glyphs are ${FORCE_GLYPH_SCENE_FRACTION * 100} % of the scene's size in radius`);
    expect(readme).toContain(`a cylinder on the first part's point, ${share(DAMPER_CYLINDER_SHARE)} as long as the damper is where the scene lays it`);
    expect(readme).toContain(`up to ${share(BUMPER_BULGE_MAX)} its width`);
  });
});

// A force law's events (rung AD.5's magnet_release and bumper_strike, their
// rows as docs/outputs.md's example events.csv writes them, read from there):
// marked on the force law their `force_law` names, no body boxed (the dot at
// the glyph says where), and their forces and lengths in the settings' units.
describe("a force law's events marked and said (rung AD.7)", () => {
  const docs = fs.readFileSync(path.join(REPO, "docs", "outputs.md"), "utf8");
  const row = (kind: string): { t: number; where: string; values: Record<string, number | string> } => {
    const line = docs.split("\n").find((l) => new RegExp(`^[\\d.]+,${kind},`).test(l))!;
    const [t, , where, ...more] = line.split(",");
    const rest = more.join(",");
    const values = Object.fromEntries(rest!.split(" ").map((kv) => kv.split("=")).map(([k, v]) => [k, Number.isFinite(Number(v)) ? Number(v) : v!]));
    return { t: Number(t), where: where!, values };
  };
  const forces = ["catch", "pad"];
  const names: MarkNames = { bodies: ["Frame", "Door", "Part"], cables: [], starts: [], nodes: [], forces };
  for (const [kind, k] of [
    ["magnet_release", 0],
    ["bumper_strike", 1],
  ] as const) {
    it(`${kind}: on its force law, its dot at the glyph, its values in units`, () => {
      const r = row(kind);
      const e: RunEvent = { t: r.t, kind, cable: null, body: r.where, where: r.where, values: r.values };
      const m = eventMark(e, names)!;
      expect(m.force).toBe(k);
      expect(m.body).toBeNull();
      expect(markWords(m, names.bodies, [], [], [], [], [], [], forces)).toBe(`marked in the view: ${forces[k]}, at its glyph`);
      for (const [key, v] of Object.entries(r.values)) {
        if (typeof v !== "number") continue;
        const w = eventValueWords(key, v, kind);
        if (["pull", "threshold"].includes(key)) expect(w).toBe(`${key} ${formatNewtons(v)}`);
        if (["gap", "length", "rest_length"].includes(key)) expect(w).toBe(`${key} ${fmtLength(v)}`);
      }
    });
  }
});

// Rung AH.6 (goal-v1.23.0's item 3): the scene's `size` (across its line)
// and `color` (`display=1`'s `scene_color`); without them each glyph drawn
// as before, point for point, for each of the ladder's three kinds.
describe("a force law's display fields (rung AH.6)", () => {
  const CASES = ["magnet_latch", "damper_terminal", "bumper_settle"] as const;
  const withFields = (c: string, display: Record<string, unknown> | null): ForceInfo => {
    const a = answerOf(c);
    if (display) a.forces[0] = { ...a.forces[0], ...display };
    return forcesOf(a)[0]!;
  };
  const B = at(0.004);
  const size = 0.5;
  const lay = 0.006;

  it("draws each kind without them as before, point for point, absent or null", () => {
    for (const c of CASES) {
      const plain = withFields(c, null);
      const nulls = withFields(c, { size: null, scene_color: null });
      expect(nulls.display).toEqual({ size: null, color: null });
      // AD.7's call: the radius FORCE_GLYPH_SCENE_FRACTION of the scene's size
      const r = FORCE_GLYPH_SCENE_FRACTION * size;
      const rule = plain.kind === "magnet" ? magnetGlyph(A, B, r) : plain.kind === "damper" ? damperGlyph(A, B, r, lay) : bumperGlyph(A, B, r, plain.rest_length);
      const { display: _d, ...bare } = plain;
      for (const f of [plain, nulls, bare as ForceInfo]) {
        expect(JSON.stringify(forceGlyph(f, A, B, size, lay)), c).toBe(JSON.stringify(rule));
        expect(forceLawColour(f.color, PALETTES.dark, f.display?.color)).toEqual(forceLawColour(f.color, PALETTES.dark));
      }
      expect(forceDisplayWords(nulls, String)).toBeNull();
      const fmt = { force: (n: number) => `${n} N`, length: (m: number) => `${m} m` };
      expect(forceTip(nulls, { force: 1, length: 0.004 }, fmt)).toEqual(forceTip(bare as ForceInfo, { force: 1, length: 0.004 }, fmt));
      expect(forceWords(nulls, fmt)).toEqual(forceWords(bare as ForceInfo, fmt));
      expect(forceReadout(nulls, { scene: false, force: 1, length: 0.004 }, fmt).lines).toEqual(forceReadout(bare as ForceInfo, { scene: false, force: 1, length: 0.004 }, fmt).lines);
    }
  });

  it("draws each kind's glyph at the scene's size across its line", () => {
    const D = 0.012;
    for (const c of CASES) {
      const f = withFields(c, { size: D, scene_color: "#2e86c1" });
      expect(givenSize(f)).toBe(D);
      expect(glyphRadius(f, size)).toBe(D / 2);
      const g = forceGlyph(f, A, B, size, lay);
      const rule = f.kind === "magnet" ? magnetGlyph(A, B, D / 2) : f.kind === "damper" ? damperGlyph(A, B, D / 2, lay) : bumperGlyph(A, B, D / 2, f.rest_length);
      expect(g).toEqual(rule);
      // its first circle (a magnet's face, a damper's bottom, a bumper's
      // pad while open: L = 4 mm under the ladder's 10 mm free length it is
      // pressed, so its radius grows by the bulge) square to the line
      const first = circleOf(g.lines[0]!, A, dir());
      if (f.kind !== "bumper") expect(first.radius).toBeCloseTo(D / 2, 12);
      else expect(first.radius).toBeCloseTo(padAt(0.004, f.rest_length, D / 2).radius, 12);
    }
    // a size the app cannot read is the rule's
    expect(givenSize(withFields("magnet_latch", { size: 0 }))).toBeUndefined();
  });

  it("is drawn in the scene's colour before its kind's, and names its size", () => {
    const f = withFields("damper_terminal", { size: 0.012, scene_color: "#2e86c1", color: "#8e44ad" });
    expect(forceLawColour(f.color, PALETTES.dark, f.display?.color)).toEqual({ colour: "#2e86c1", source: "scene" });
    expect(forceLawColour(f.color, PALETTES.dark)).toEqual({ colour: "#8e44ad", source: "kind" });
    const fmt = { force: (n: number) => `${n} N`, length: (m: number) => `${m * 1000} mm` };
    const words = "drawn 12 mm across its line, the scene's";
    expect(forceDisplayWords(f, fmt.length)).toBe(words);
    expect(forceTip(f, { force: 1, length: 0.004 }, fmt).lines).toContain(words);
    expect(forceWords(f, fmt).title).toContain(`(${words})`);
    expect(forceReadout(f, { scene: false, force: 1, length: 0.004 }, fmt).lines).toContain(words);
  });
});

// rung AN.10: a damper's barrel is its `length` along its line (the scene of
// every size as this server answers it: src/fixtures/sizes.json)
describe("a damper's barrel from the scene (rung AN.10)", () => {
  const answer = JSON.parse(fs.readFileSync(path.resolve(__dirname, "fixtures", "sizes.json"), "utf8"));
  const dashpot = forcesOf(answer).find((f) => f.name === "dashpot")!;
  const mm = (m: number): string => `${Number((m * 1000).toFixed(3))} mm`;

  it("draws its barrel the scene's length from point_a, the piston mid-barrel at the lay; the rule's half the laid length without it", async () => {
    const { barrelLength, forceSizeWords } = await import("./forcelaw");
    expect(dashpot.sizes).toEqual({ length: 0.03 });
    // the follower at (0.6, 0.04, 0), point_b at (0.6, 0.12, 0): laid 80 mm along +y
    const a: [number, number, number] = [0.6, 0.04, 0];
    const b: [number, number, number] = [0.6, 0.12, 0];
    const lay = 0.08;
    const g = forceGlyph(dashpot, a, b, 0.5, lay);
    // its mouth circle 30 mm from a, the piston mid-barrel (15 mm) at the lay
    const mouth = g.lines[1]!;
    for (const q of mouth) expect(q[1]).toBeCloseTo(0.04 + 0.03, 15);
    expect(g.dot[1]).toBeCloseTo(0.04 + 0.015, 15);
    // its radius the scene's size: 12 mm across
    expect(Math.hypot(mouth[0]![0] - 0.6, mouth[0]![2])).toBeCloseTo(0.006, 15);
    const bare = forceGlyph({ ...dashpot, sizes: undefined }, a, b, 0.5, lay);
    for (const q of bare.lines[1]!) expect(q[1]).toBeCloseTo(0.04 + DAMPER_CYLINDER_SHARE * lay, 15);
    expect(barrelLength(null, lay)).toEqual({ value: DAMPER_CYLINDER_SHARE * lay, from: "rule" });
    expect(forceSizeWords(dashpot, 0.5, lay, mm)).toBe("drawn at: glyph 12 mm across its line, the scene's; barrel 30 mm long, the scene's");
    const words = forceSizeWords({ ...dashpot, display: undefined, sizes: undefined }, 0.5, lay, mm)!;
    expect(words).toBe(`drawn at: glyph ${mm(2 * FORCE_GLYPH_SCENE_FRACTION * 0.5)} across its line, the rule's; barrel ${mm(DAMPER_CYLINDER_SHARE * lay)} long, the rule's`);
    const fmt = { force: (n: number) => `${n} N`, length: mm };
    expect(forceTip(dashpot, { force: null, length: null }, fmt, words).lines).toContain(words);
    expect(forceReadout(dashpot, { scene: true, force: null, length: null }, fmt, words).lines).toContain(words);
  });
});
