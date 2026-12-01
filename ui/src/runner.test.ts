// A sleeve's runners as drawn (rung K.8, 1.10.0; runner.ts): laid at their
// places along the guide, their angles chained from the solver's twists,
// the tube's sections at them, the collar, the words of the hover, and the
// polyline split at them.  The sleeve is tests/ladders/sleeve_bunch's
// rough one, read from the scene here (not copied): an end on the core,
// three runners on its guide, an end on the tip.
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import type { CableNodes, GuideInfo, NodeInfo } from "./api";
import type { BodyPose } from "./rope";
import { AT_END, COLLAR_RADIAL, collarMesh, nearestVertices, readingAt, runnerName, runnerPoint, runnerTip, runnersOf, segmentChords, seriesIndex, sleeveFrames, type SegmentAt } from "./runner";
import { NO_FOLDS, fibre, foldPlan, sleeveMesh, type TwistInfo, type V3 } from "./twist";
import { quantityOptions } from "./plot";
import { eventSentence } from "./events";
import { twistWords } from "./components";

const TAU = 2 * Math.PI;
const REPO = path.resolve(__dirname, "..", "..");
const scene = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "ladders", "sleeve_bunch", "scene.json"), "utf8"));
const cord = scene.tendons.cables[0];
const coreBody = scene.bodies.findIndex((b: { name: string }) => b.name === cord.nodes[0].body);
const tipBody = scene.bodies.findIndex((b: { name: string }) => b.name === cord.nodes[cord.nodes.length - 1].body);
const g = scene.bodies[coreBody].guides[0];
const guide: GuideInfo = { name: g.name, axis: g.axis, point: g.point, radius: g.radius, z0: g.z0, z1: g.z1 };
const r = cord.nodes[0].twist.radius as number;
const tipAt = scene.bodies[tipBody].position as V3;

// the cord as /api/nodes gives it: the runners with their guide and laid z
// (the points' projection on the axis: the guide's point is the origin)
const nodes: NodeInfo[] = cord.nodes.map((n: { type: "end" | "runner"; body: string; point: V3 }) => {
  const bi = scene.bodies.findIndex((b: { name: string }) => b.name === n.body);
  return n.type === "runner" ? { type: "runner", body: n.body, body_index: bi, point: n.point, guide, z: n.point[2] - guide.point[2] } : { type: "end", body: n.body, body_index: bi, point: n.point };
});
const cables: CableNodes[] = [{ name: cord.name, diameter: cord.diameter, nodes }];
/** Each segment's laid turns n_j: its first node's twist's. */
const turns: number[] = cord.nodes.slice(0, -1).map((n: { twist: { turns: number } }) => n.twist.turns);
const twists: TwistInfo[] = turns.map((n, k) => ({
  name: `${cord.name}:${k}`, cable: cord.name, cable_index: 0, segment: k,
  body: nodes[k]!.body, body_index: nodes[k]!.body_index, body_b: nodes[k + 1]!.body, body_b_index: nodes[k + 1]!.body_index,
  point: guide.point, axis: guide.axis, radius: r, turns: n, max_stretch: null, rest_length: null, color: null,
}));

const still: BodyPose = { X: [0, 0, 0], Q: [0, 0, 0, 1], com: [0, 0, 0] };
/** The bodies' poses: the core still, the tip slid `slide` m along z. */
const poses = (slide: number) => (i: number): BodyPose => (i === tipBody ? { X: [tipAt[0], tipAt[1], tipAt[2] + slide], Q: [0, 0, 0, 1], com: [0, 0, 0] } : still);
const lay = poses(0);

const close = (a: number, b: number, tol: number, what: string): void => {
  expect(Math.abs(a - b), `${what}: ${a} against ${b}`).toBeLessThanOrEqual(tol);
};
const closeV = (a: readonly number[], b: readonly number[], tol: number, what: string): void => a.forEach((x, k) => close(x, b[k]!, tol, `${what}[${k}]`));

/** A frame as the solver has it: each runner's place z_k and turn psi_k
 *  since the lay, each segment's twist phi_j = 2 pi n_j + psi_j - psi_{j+1}
 *  (crates/tendon/src/runner.rs, its module doc), the ends not turning
 *  (the core is fixed and the tip slides). */
function solverFrame(z: number[], psi: number[], slide: number): { segs: SegmentAt[]; z: number[]; psi: number[]; slide: number } {
  const all = [0, ...psi, 0];
  const segs = turns.map((n, j) => ({ twist: twists[j]!, angle: TAU * n + all[j]! - all[j + 1]!, length: null }));
  return { segs, z, psi, slide };
}

describe("the runners named (runnersOf)", () => {
  it("lists the cords' runners in meta.runners' order, each cable:k:body:guide", () => {
    const rs = runnersOf(cables);
    expect(rs.map((x) => x.name)).toEqual([1, 2, 3].map((k) => runnerName(cord.name, k, cord.nodes[k].body, g.name)));
    expect(rs.map((x) => x.name)[0]).toBe(`${cord.name}:1:${cord.nodes[1].body}:${g.name}`);
    expect(rs.map((x) => x.z)).toEqual(cord.nodes.slice(1, -1).map((n: { point: V3 }) => n.point[2]));
    expect(seriesIndex(rs, [rs[2]!.name, rs[0]!.name])).toEqual([1, -1, 0]);
    expect(seriesIndex(rs, null)).toEqual([-1, -1, -1]);
  });
  it("takes the laid point's projection where the server gave no laid z", () => {
    const tilted: GuideInfo = { ...guide, axis: [0, 3, 4], point: [0.5, 0, 0] };
    const rs = runnersOf([{ name: "c", nodes: [nodes[0]!, { type: "runner", body: "B", body_index: 0, point: [0.5, 0.3, 0.4], guide: tilted, z: null }, nodes[4]!] }]);
    close(rs[0]!.z, 0.5, 1e-15, "the projection on the unit axis (0.3 x 3 + 0.4 x 4) / 5");
  });
});

describe("a runner's place (runnerPoint)", () => {
  it("moves the laid point along the unit axis by z less its laid z, its distance from the axis kept", () => {
    // a tilted, unnormalised axis through an offset point
    const tilted: GuideInfo = { ...guide, axis: [0, 3, 4], point: [0.5, -0.1, 0.2] };
    const u: V3 = [0, 0.6, 0.8];
    const laid: V3 = [0.51, -0.1 + 0.6 * 0.05, 0.2 + 0.8 * 0.05];
    const n = { point: laid, guide: tilted, z: 0.05 };
    const p = runnerPoint(n, 0.125);
    const d: V3 = [p[0] - 0.5, p[1] + 0.1, p[2] - 0.2];
    close(d[0] * u[0] + d[1] * u[1] + d[2] * u[2], 0.125, 1e-15, "its place along the axis");
    close(d[0], laid[0] - 0.5, 1e-15, "its offset from the axis");
    // a scene alone: where the scene laid it
    expect(runnerPoint(n, null)).toEqual(laid);
  });
});

describe("the sleeve laid from the solve (sleeveFrames)", () => {
  // the runners moved off their laid places, each turned, the tip pulled back
  const f = solverFrame([0.12, 0.2, 0.31], [0.4, -1.1, 2.5], -0.02);
  const laid = sleeveFrames(f.segs, nodes, poses(f.slide), lay, (k) => f.z[k - 1]!);

  it("lays each runner at its place along the guide and at the solver's angle (laid angle plus psi)", () => {
    for (let k = 1; k <= 3; k++) {
      const p = laid.places.get(k)!;
      expect(p, `runner ${k}`).toBeDefined();
      // laid at angle 0 about z (the scene's points are on +x)
      closeV(p, [r * Math.cos(f.psi[k - 1]!), r * Math.sin(f.psi[k - 1]!), f.z[k - 1]!], 1e-15, `runner ${k}`);
    }
  });

  it("draws each segment between its two nodes' places, its fibre 0 the solver's helix through them", () => {
    const ends: V3[] = [nodes[0]!.point, ...[1, 2, 3].map((k) => laid.places.get(k)!), [tipAt[0] + 0.01, 0, tipAt[2] + f.slide]];
    laid.frames.forEach((a, j) => {
      expect(a, `segment ${j}`).not.toBeNull();
      close(a!.reach, ends[j + 1]![2] - ends[j]![2], 1e-15, `segment ${j}'s reach`);
      close(a!.theta, f.segs[j]!.angle!, 0, `segment ${j}'s twist`);
      // the fibre turns by -phi plus the lay's offset between its tie
      // points, wrapped: the points are all laid on +x, so the offset is
      // the laid twist 2 pi n_j wrapped into (-pi, pi] (n_j is no whole
      // number of turns here), as the solver's helix keeps it
      const n = TAU * turns[j]!;
      close(a!.turn, -f.segs[j]!.angle! + (n - TAU * Math.round(n / TAU)), 1e-12, `segment ${j}'s turn`);
      const fb = fibre(a!, NO_FOLDS, 0);
      closeV([fb[0]!, fb[1]!, fb[2]!], ends[j]!, 2e-8, `segment ${j}'s fibre starts at its first node (float32)`);
      const e = fb.length - 3;
      closeV([fb[e]!, fb[e + 1]!, fb[e + 2]!], ends[j + 1]!, 2e-8, `segment ${j}'s fibre ends at its second node (float32)`);
    });
  });

  it("sections the tube at the runners: open there, closed by its disc at the tip alone", () => {
    expect(laid.frames.map((a) => a!.closed)).toEqual([false, false, false, true]);
    laid.frames.forEach((a, j) => {
      const m = sleeveMesh(a!, NO_FOLDS);
      expect(m.capCentre >= 0, `segment ${j}'s disc`).toBe(j === 3);
    });
  });

  it("draws each segment's slack as folds in its own span, between its runners", () => {
    // a segment slack by 4 mm: its folds fill its span and no other
    const a = laid.frames[1]!;
    const plan = foldPlan(0.004, a.radius, a.reach);
    expect(plan.count).toBeGreaterThan(0);
    close(plan.zone, Math.abs(a.reach), 1e-15, "the folds' zone is the segment's span");
    const m = sleeveMesh(a, plan);
    const along = m.rings.map((q) => a.za + q.z);
    close(Math.min(...along), f.z[0]!, 1e-15, "from its first runner");
    close(Math.max(...along), f.z[1]!, 1e-15, "to its second");
  });

  it("at the lay (a scene alone) puts every runner where the scene laid it", () => {
    const alone = sleeveFrames(twists.map((t) => ({ twist: t, angle: null, length: null })), nodes, lay, lay, () => null);
    for (let k = 1; k <= 3; k++) closeV(alone.places.get(k)!, nodes[k]!.point, 1e-15, `runner ${k} laid`);
    expect(alone.frames.every((a) => a !== null)).toBe(true);
  });

  it("lays nothing past a runner the frame does not place (no silent lay in the solve's place)", () => {
    const part = sleeveFrames(f.segs, nodes, poses(f.slide), lay, (k) => (k === 2 ? NaN : f.z[k - 1]!));
    expect(part.frames.map((a) => a !== null)).toEqual([true, false, false, false]);
    expect([...part.places.keys()]).toEqual([1]);
  });
});

describe("the polyline split at the runners", () => {
  it("finds each runner's vertex and the chords of a segment between them", () => {
    // a polyline of 10 points along z, the runners at its 3rd and 7th
    const pts: number[] = [];
    for (let i = 0; i < 10; i++) pts.push(0, 0, i / 10);
    const v = nearestVertices(pts, [
      [0, 0, 0.3],
      [0, 1e-7, 0.7],
    ]);
    expect(v.map((x) => x.index)).toEqual([3, 7]);
    close(v[1]!.distance, 1e-7, 1e-18, "the distance");
    const splits = v.map((x) => x.index);
    expect(segmentChords(0, splits, 10)).toEqual([0, 3]);
    expect(segmentChords(1, splits, 10)).toEqual([3, 7]);
    expect(segmentChords(2, splits, 10)).toEqual([7, 9]);
  });
});

describe("the collar (collarMesh)", () => {
  it("is a band at its radius round the axis, its rims down to the wall", () => {
    const m = collarMesh([0, 0, 0.2], [0, 0, 1], [1, 0, 0], [0, 1, 0], 1.2 * r, r, 0.5 * r);
    expect(m.position.length / 3).toBe(6 * COLLAR_RADIAL);
    expect(m.index.length).toBe(3 * 6 * COLLAR_RADIAL);
    let lo = Infinity;
    let hi = 0;
    for (let v = 0; v < m.position.length / 3; v++) {
      const rad = Math.hypot(m.position[3 * v]!, m.position[3 * v + 1]!);
      lo = Math.min(lo, rad);
      hi = Math.max(hi, rad);
      // (float32 positions: a 0.2 m place to about 1e-8 m)
      close(Math.abs(m.position[3 * v + 2]! - 0.2), 0.25 * r, 2e-8, "on one of its two faces");
    }
    close(lo, r, 2e-8, "its rims reach the wall");
    close(hi, 1.2 * r, 2e-8, "its band's radius");
  });
});

describe("the hover's words (runnerTip)", () => {
  const rs = runnersOf(cables);
  const fmt = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;
  const N = (n: number): string => `${Number(n.toPrecision(4))} N`;
  it("names it with its cord, node, guide, place, normal and friction", () => {
    const at = readingAt({ runners: { z: [0.125, 0.2, 0.3], normal: [2, 4, 8], friction: [-0.6, 0.5, -2.4] } }, 0)!;
    const t = runnerTip(rs[0]!, at, fmt, N);
    expect(t.name).toBe(cord.name);
    expect(t.lines).toEqual([
      `runner, node 1, on ${cord.nodes[1].body}'s guide ${g.name} (radius ${fmt(g.radius)}, track ${fmt(g.z0)} to ${fmt(g.z1)})`,
      `place z ${fmt(0.125)} along the guide, +${fmt(0.125 - rs[0]!.z)} from its lay`,
      `normal force ${N(2)} on the core`,
      `friction ${N(-0.6)} along the axis, 0.3 of the normal force`,
    ]);
  });
  it("says a track's end, and where it is laid in a scene alone", () => {
    const at = { z: g.z1, normal: 1, friction: 0.3 };
    expect(runnerTip(rs[2]!, at, fmt, N).lines[1]).toBe(`place z ${fmt(g.z1)} along the guide, +${fmt(g.z1 - rs[2]!.z)} from its lay, at its track's end z1`);
    expect(runnerTip(rs[2]!, { ...at, z: g.z1 - 10 * AT_END }, fmt, N).lines[1]).not.toContain("track's end");
    expect(runnerTip(rs[1]!, null, fmt, N).lines).toEqual([runnerTip(rs[1]!, null, fmt, N).lines[0], `laid at z ${fmt(rs[1]!.z)} along the guide`]);
  });
  it("reads a frame's series by its index, none where the frame has none", () => {
    expect(readingAt({}, 0)).toBeNull();
    expect(readingAt({ runners: { z: [1], normal: [2], friction: [3] } }, 1)).toBeNull();
    expect(readingAt({ runners: { z: [1], normal: [2], friction: [3] } }, 0)).toEqual({ z: 1, normal: 2, friction: 3 });
  });
});

// ui/README.md's words for the runner held to the code that makes them
// (as twist.test.ts holds the tube's): the plot's names, the event's
// sentence, the row's detail.
describe("ui/README.md's words for the runner", () => {
  const text = fs.readFileSync(path.join(REPO, "ui", "README.md"), "utf8").replace(/\s+/g, " ");
  it("names the plot's quantities, the event and the row as the code has them", () => {
    const opts = quantityOptions([], [{ name: "rough" }], null, null, [{ name: "rough:2", cable: "rough" }, { name: "rough:3", cable: "rough" }], [{ name: "rough:3:CoreRough:sleeve", cable: "rough", node: 3 }]);
    for (const k of ["runner_z:0", "runner_friction:0", "runner_normal:0", "twist_angle:0"]) {
      expect(text, k).toContain(`"${opts.find((o) => o.key === k)!.label}"`);
    }
    const e = { kind: "runner_end", where: "rough/CoreRough", values: { node: 3, end: "z1" } };
    expect(text).toContain(`("${eventSentence(e)}", then its place, friction and normal force)`);
    expect(twistWords([{ ...twists[0]! }], String, runnersOf(cables)).detail).toBe("sleeve");
    expect(text).toContain(`its detail says "sleeve"`);
    expect(text).toContain("at its track's end");
  });
});
