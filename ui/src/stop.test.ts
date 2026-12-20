// stop.ts (rung AH.1, 1.23.0): the stops read from the server's answer,
// each face's block behind it at the face's extent (a rectangle's, a
// bounded annulus's radius_out, an unbounded one's named share of the
// scene, a sector), placed by its body's pose, its colour's share from its
// force, and its words.  The scenes are the ladder's drawer (two
// rectangles, tests/cases/drawer_slide/scene.json, read from there) and
// annuli made in the test; the answer's shape PROTOCOL.md's `stops`.
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import type { ContactGuide } from "./contact";
import { endAt, type V3 } from "./spring";
import { stopsLine } from "./info";
import {
  STOP_DEPTH_SHARE,
  STOP_SIDE_LINES,
  STOP_UNBOUNDED,
  STOP_UNBOUNDED_HOLE_RADII,
  STOP_UNBOUNDED_SCENE_FRACTION,
  blockDepth,
  blockLines,
  faceExtent,
  placeLines,
  stopBlock,
  stopDot,
  sceneDepth,
  stopDisplayWords,
  stopDrawn,
  stopOfEvent,
  stopPeaks,
  stopReadout,
  stopShare,
  stopTip,
  stopWords,
  stopsOf,
  type StopInfo,
} from "./stop";

const repo = path.resolve(__dirname, "../..");
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = (a: V3): number => Math.hypot(a[0], a[1], a[2]);
const close3 = (a: V3, b: V3, tol = 1e-12): void => {
  for (let k = 0; k < 3; k++) expect(Math.abs(a[k]! - b[k]!), `${a} vs ${b}`).toBeLessThan(tol);
};
const fmt = { force: (n: number) => `${n} N`, length: (m: number) => `${Math.round(m * 1e4) / 10} mm` };

/** The drawer's stop as the server answers it (lay::stops_json): each face
 *  the scene's, its normal unit, `u` its part off the normal made unit. */
function drawerAnswer(): unknown {
  const sc = JSON.parse(fs.readFileSync(path.join(repo, "tests/cases/drawer_slide/scene.json"), "utf8"));
  const st = sc.stops[0];
  const face = (body: string, name: string): unknown => {
    const g = sc.bodies.find((b: { name: string }) => b.name === body).guides.find((x: { name: string }) => x.name === name);
    return { name: g.name, kind: "face", shape: "rectangle", point: g.point, normal: g.normal, u: g.u, u0: g.u0, u1: g.u1, v0: g.v0, v1: g.v1 };
  };
  const index = (n: string): number => sc.bodies.findIndex((b: { name: string }) => b.name === n);
  return {
    stops: [
      {
        name: `${st.body_a}.${st.face_a}|${st.body_b}.${st.face_b}`,
        body_a: st.body_a,
        body_a_index: index(st.body_a),
        face_a: face(st.body_a, st.face_a),
        body_b: st.body_b,
        body_b_index: index(st.body_b),
        face_b: face(st.body_b, st.face_b),
      },
    ],
  };
}

describe("the stops read from the answer", () => {
  it("reads each stop, its faces, and drops what is not one", () => {
    const s = stopsOf(drawerAnswer());
    expect(s.length).toBe(1);
    expect(s[0]!.name).toBe("Cabinet.end|Drawer.front");
    // rung AN.6: the migration to version 19 dropped the drawer's stay
    // (its cord "frame") and the Post only it named, so the drawer is body
    // 1, not 2
    expect([s[0]!.body_a_index, s[0]!.body_b_index]).toEqual([0, 1]);
    expect(s[0]!.face_a?.shape).toBe("rectangle");
    // a malformed entry dropped; a face of another kind, or null, not drawn
    const odd = stopsOf({
      stops: [
        { name: 3, body_a: "A", body_b: "B" },
        { name: "A.x|B.y", body_a: "A", body_a_index: -1, face_a: { name: "x", kind: "cylinder", shape: "cylinder", point: [0, 0, 0] }, body_b: "B", body_b_index: 0, face_b: null },
      ],
    });
    expect(odd.length).toBe(1);
    expect([odd[0]!.body_a_index, odd[0]!.face_a, odd[0]!.face_b]).toEqual([null, null, null]);
    expect(stopsOf({ stops: [] })).toEqual([]);
    expect(stopsOf(null)).toEqual([]);
  });
});

describe("a rectangle's block", () => {
  const S = 0.3;
  it("has its front on the face at its extent and its back a depth behind", () => {
    const s = stopsOf(drawerAnswer())[0]!;
    for (const g of [s.face_a!, s.face_b!]) {
      const b = stopBlock(g, S)!;
      const n = g.normal!;
      // depth: STOP_DEPTH_SHARE of the shorter side (the ladder's 20 mm square: 5 mm)
      const short = Math.min(g.u1! - g.u0!, g.v1! - g.v0!);
      expect(b.depth).toBeCloseTo(STOP_DEPTH_SHARE * short, 15);
      expect(b.front.length).toBe(5);
      close3(b.front[0]!, b.front[4]!);
      for (const p of b.front) expect(Math.abs(dot(sub(p, g.point), n))).toBeLessThan(1e-15);
      b.back.forEach((q, j) => close3(sub(b.front[j]!, q), [n[0] * b.depth, n[1] * b.depth, n[2] * b.depth]));
      // its extent: the corners' spans along u and v are the face's
      const e = b.extent;
      if (e.shape !== "rectangle") throw new Error(e.shape);
      const along = (k: V3): number[] => b.front.map((p) => dot(sub(p, g.point), k));
      expect(Math.min(...along(e.u))).toBeCloseTo(g.u0!, 15);
      expect(Math.max(...along(e.u))).toBeCloseTo(g.u1!, 15);
      expect(Math.min(...along(e.v))).toBeCloseTo(g.v0!, 15);
      expect(Math.max(...along(e.v))).toBeCloseTo(g.v1!, 15);
      expect(b.joins.length).toBe(4);
      expect(blockLines(b).length).toBe(2 + 4);
      close3(b.centre, g.point);
    }
  });

  it("lies flat on a tilted face whose u leans off it, behind the face", () => {
    const g: ContactGuide = { name: "f", kind: "face", shape: "rectangle", point: [0.1, -0.2, 0.3], normal: [1, 1, 1], u: [1, 0, 0.3], u0: -0.01, u1: 0.03, v0: 0, v1: 0.005 };
    const b = stopBlock(g, S)!;
    const n: V3 = [1 / Math.sqrt(3), 1 / Math.sqrt(3), 1 / Math.sqrt(3)];
    for (const p of b.front) expect(Math.abs(dot(sub(p, g.point), n))).toBeLessThan(1e-15);
    // behind: every back point on the face's inner side
    for (const p of b.back) expect(dot(sub(p, g.point), n)).toBeCloseTo(-b.depth, 15);
    expect(b.depth).toBeCloseTo(STOP_DEPTH_SHARE * 0.005, 15);
    // a given depth (goal-v1.23.0's item 2's field) is used as given
    expect(stopBlock(g, S, 0.002)!.depth).toBe(0.002);
  });
});

describe("an annulus's block", () => {
  const S = 0.5;
  const ring: ContactGuide = { name: "r", kind: "face", shape: "annulus", point: [0, 0, -0.01], normal: [0, 0, -1], ref: [1, 0, 0], radius_in: 0.002, radius_out: 0.012, a0: 0, a1: 2 * Math.PI };
  it("is drawn at radius_out where the scene gives it, its hole at radius_in", () => {
    const b = stopBlock(ring, S)!;
    for (const p of b.front) {
      expect(len(sub(p, ring.point))).toBeCloseTo(0.012, 15);
      expect(Math.abs(p[2] - ring.point[2])).toBeLessThan(1e-15);
    }
    for (const p of b.holeFront!) expect(len(sub(p, ring.point))).toBeCloseTo(0.002, 15);
    // behind the face: its normal is -z, so the block is above it
    for (const p of b.back) expect(p[2]).toBeCloseTo(-0.01 + b.depth, 15);
    expect(b.depth).toBeCloseTo(STOP_DEPTH_SHARE * (0.012 - 0.002), 15);
    expect(b.joins.length).toBe(STOP_SIDE_LINES);
    expect(blockLines(b).length).toBe(4 + STOP_SIDE_LINES);
    close3(b.centre, ring.point);
  });

  it("is drawn at the named share of the scene where it is unbounded", () => {
    for (const out of [1e30, undefined, 0]) {
      const g: ContactGuide = { name: "u", kind: "face", shape: "annulus", point: [0, 0, 0], normal: [0, 0, 1], radius_in: 0, ...(out === undefined ? {} : { radius_out: out }) };
      const e = faceExtent(g, S)!;
      if (e.shape !== "annulus") throw new Error(e.shape);
      expect(e.bounded).toBe(false);
      expect(e.rOut).toBe(STOP_UNBOUNDED_SCENE_FRACTION * S);
      const b = stopBlock(g, S)!;
      for (const p of b.front) expect(len(p)).toBeCloseTo(STOP_UNBOUNDED_SCENE_FRACTION * S, 15);
      expect(b.depth).toBeCloseTo(STOP_DEPTH_SHARE * STOP_UNBOUNDED_SCENE_FRACTION * S, 15);
    }
    // the server's HUGE (1e30) is past the bound the app reads as unbounded
    expect(1e30).toBeGreaterThanOrEqual(STOP_UNBOUNDED);
    // and the protocol says the server's number
    const page = fs.readFileSync(path.join(repo, "ui/PROTOCOL.md"), "utf8");
    expect(page).toContain("`radius_out`\nthe reader's `HUGE`, 1e30");
  });

  it("is a closed sector over a span less than a turn, joined at its corners", () => {
    const g: ContactGuide = { ...ring, a0: 0.5, a1: 0.5 + Math.PI / 2 };
    const b = stopBlock(g, S)!;
    close3(b.front[0]!, b.front[b.front.length - 1]!);
    expect(b.holeFront).toBeNull();
    expect(b.joins.length).toBe(4);
    // the outer arc's ends at the span's ends from ref
    // (e2 = normal x ref = -y: an angle about -z from x)
    close3(sub(b.front[0]!, g.point), [0.012 * Math.cos(0.5), -0.012 * Math.sin(0.5), 0], 1e-15);
    // its centre mid-span, mid-ring
    const mid = 0.5 + Math.PI / 4;
    expect(len(sub(b.centre, g.point))).toBeCloseTo(0.007, 15);
    expect(Math.atan2(-(b.centre[1] - g.point[1]), b.centre[0] - g.point[0])).toBeCloseTo(mid, 12);
    // a sector without a hole runs through the face's point
    const pie = stopBlock({ ...g, radius_in: 0 }, S)!;
    expect(pie.front.some((p) => len(sub(p, g.point)) < 1e-15)).toBe(true);
    expect(pie.joins.length).toBe(3);
  });

  it("is not drawn without a normal", () => {
    expect(stopBlock({ name: "x", kind: "face", shape: "annulus", point: [0, 0, 0] }, S)).toBeNull();
    expect(stopBlock({ name: "x", kind: "face", shape: "rectangle", point: [0, 0, 0], normal: [0, 0, 1], u: [0, 0, 1], u0: 0, u1: 1, v0: 0, v1: 1 }, S)).toBeNull();
  });
});

describe("a stop placed by its bodies' poses", () => {
  it("draws each block where its body's pose puts it", () => {
    const s = stopsOf(drawerAnswer())[0]!;
    const S = 0.3;
    const q = Math.SQRT1_2;
    // the cabinet body 0, the drawer body 1 (rung AN.6: the migration to
    // version 19 dropped the stay "frame" and the Post only it named, body 1)
    const poses = [{ X: [1, 2, 3] as V3, Q: [0, 0, q, q] as [number, number, number, number], com: [0, 0, 0] as V3 }, { X: [0.01, 0, 0] as V3, Q: [0, 0, 0, 1] as [number, number, number, number], com: [0.1, 0, 0] as V3 }];
    const d = stopDrawn(s, S, (i) => poses[i] ?? null);
    const ba = stopBlock(s.face_a!, S)!;
    const placed = placeLines(blockLines(ba), poses[0]!);
    expect(d.a!.lines).toEqual(placed);
    close3(d.a!.centre, endAt(ba.centre, poses[0]!));
    // the cabinet turned a quarter about z: its end face's point (0.115, 0, 0) at X + (0, 0.115, 0)
    close3(d.a!.centre, [1, 2.115, 3], 1e-12);
    // the drawer moved 10 mm along x past its com: its front's centre at 0.01
    close3(d.b!.centre, [0.01, 0, 0], 1e-15);
    // a body with no pose draws no block for its face
    expect(stopDrawn(s, S, () => null)).toEqual({ a: null, b: null });
  });
});

describe("the colour and the words", () => {
  const s: StopInfo = stopsOf(drawerAnswer())[0]!;
  it("shares the ramp by the stop's force over its peak", () => {
    expect(stopShare(null, 3)).toBeNull();
    expect(stopShare(NaN, 3)).toBeNull();
    expect(stopShare(1.5, 3)).toBe(0.5);
    expect(stopShare(6, 3)).toBe(1);
    expect(stopShare(0, 0)).toBe(0);
    expect(stopPeaks(2, [{ force: [1, -4] }, undefined, { force: [3, NaN] }])).toEqual([3, 4]);
  });
  it("names the stop, its faces and its force", () => {
    const tip = stopTip(s, 2.5, fmt);
    expect(tip.name).toBe("Cabinet.end|Drawer.front");
    expect(tip.lines).toEqual(["Cabinet's end (a 20 mm by 20 mm face) against Drawer's front (a 20 mm by 20 mm face)", "closed: stop_force 2.5 N"]);
    expect(stopTip(s, 0, fmt).lines[1]).toBe("open: stop_force 0 N");
    expect(stopTip(s, null, fmt).lines[1]).toBe("a force that only pushes, holding the two faces apart");
    expect(stopWords(s, fmt.length).detail).toBe("Cabinet | Drawer");
    expect(stopWords(s, fmt.length).title).toContain("drawn as a block behind each face");
    const r = stopReadout(s, { scene: false, force: 2.5 }, fmt);
    expect(r.title).toBe("Cabinet.end|Drawer.front (stop)");
    expect(r.lines[0]).toBe("stop_force: 2.5 N, closed");
    expect(r.values.map((v) => [v.label, v.value])).toEqual([["stop_force", 2.5]]);
    expect(stopReadout(s, { scene: true, force: null }, fmt).lines[0]).toBe("stop_force: none in a scene alone (open its run to see it)");
  });
  it("sizes depth by the face's least span, floored for a face of none", () => {
    const line: ContactGuide = { name: "l", kind: "face", shape: "rectangle", point: [0, 0, 0], normal: [0, 0, 1], u: [1, 0, 0], u0: 0, u1: 0.02, v0: 0, v1: 0 };
    expect(blockDepth(faceExtent(line, 2)!, 2)).toBeCloseTo(STOP_DEPTH_SHARE * STOP_UNBOUNDED_SCENE_FRACTION * 2, 15);
  });
});

describe("its event (attempt 3: joint_past_stop names its stop)", () => {
  const s: StopInfo = stopsOf(drawerAnswer())[0]!;
  it("finds the stop by the event's `stop` value alone, on joint_past_stop alone", () => {
    expect(stopOfEvent("joint_past_stop", { stop: s.name, gap: -0.001 }, ["other", s.name])).toBe(1);
    // a stop the run does not list, no value, another kind's event: none
    expect(stopOfEvent("joint_past_stop", { stop: "A.x|B.y" }, [s.name])).toBe(-1);
    expect(stopOfEvent("joint_past_stop", { gap: -0.001 }, [s.name])).toBe(-1);
    expect(stopOfEvent("contact_close", { stop: s.name }, [s.name])).toBe(-1);
    expect(stopOfEvent("joint_past_stop", undefined, [s.name])).toBe(-1);
  });
  it("dots face a's centre placed by body_a's pose, face b's where body_a has none", () => {
    const pose = { X: [0.1, -0.2, 0.3] as V3, Q: [Math.SQRT1_2, 0, 0, Math.SQRT1_2] as [number, number, number, number], com: [0, 0, 0] as V3 };
    const d = stopDrawn(s, 1, () => pose);
    close3(stopDot(s, 1, () => pose)!, d.a!.centre);
    // the face's centre is on its face (its point's plane), placed by the pose
    const b = stopBlock(s.face_a!, 1)!;
    close3(d.a!.centre, endAt(b.centre, pose));
    const onlyB = (i: number) => (i === s.body_b_index ? pose : null);
    close3(stopDot(s, 1, onlyB)!, stopDrawn(s, 1, onlyB).b!.centre);
    expect(stopDot(s, 1, () => null)).toBeNull();
  });
});

// The viewer's guide (ui/README.md, copied to docs/viewer.md) on the stop
// (rung AH.2, the owner's ruling 2 on AH.1: the paragraph AH.1's paths
// could not hold), its numbers held to the constants they come from, as
// forcelaw.test.ts holds the force laws' (a share that moves fails here,
// not in a reader's eye).
describe("ui/README.md's words on the stop (rung AH.2)", () => {
  const readme = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  const share = (f: number): string => ({ 0.25: "a quarter", 0.5: "half" })[f] ?? String(f);
  it("says the block's sizes the code draws and the card's count as it reads", () => {
    // rung AH.6 (AH.2's verifier's note 2, the owner's ruling 1 on AH.2):
    // the sentence says the code's rule, a hole's radii beside the share
    const radii = ({ 2: "twice" } as Record<number, string>)[STOP_UNBOUNDED_HOLE_RADII] ?? `${STOP_UNBOUNDED_HOLE_RADII} times`;
    expect(readme).toContain(`at ${STOP_UNBOUNDED_SCENE_FRACTION * 100} % of the scene's size, or ${radii} its inner radius if that is larger, where the scene leaves it unbounded`);
    expect(readme).toContain(`its depth ${share(STOP_DEPTH_SHARE)} of the face's least span`);
    expect(readme).toContain(`the card counts the stops shown ("${stopsLine(3, 2)}")`);
    expect(readme).toContain("A `joint_past_stop` event");
    expect(readme).toContain("(`/api/nodes?stops=1`)");
  });
});

// Rung AH.6 (goal-v1.23.0's item 3): the scene's `depth` (face a's block)
// and `color`; without them each stop drawn as before, point for point.
describe("a stop's display fields (rung AH.6)", () => {
  const plain = stopsOf(drawerAnswer())[0]!;
  const withFields = (display: unknown): StopInfo => {
    const a = drawerAnswer() as { stops: Record<string, unknown>[] };
    a.stops[0] = { ...a.stops[0], ...(display as Record<string, unknown>) };
    return stopsOf(a)[0]!;
  };
  const S = 0.3;
  const q = Math.SQRT1_2;
  // the cabinet body 0, the drawer body 1 (rung AN.6: the migration to
  // version 19 dropped the stay "frame" and the Post only it named, body 1)
  const poses = [{ X: [1, 2, 3] as V3, Q: [0, 0, q, q] as [number, number, number, number], com: [0, 0, 0] as V3 }, { X: [0.01, 0, 0] as V3, Q: [0, 0, 0, 1] as [number, number, number, number], com: [0.1, 0, 0] as V3 }];
  const pose = (i: number) => poses[i] ?? null;

  it("draws a stop without them as before, point for point, absent or null", () => {
    // the rule's call, as AH.1 drew it: each face's block at blockDepth
    const rule = {
      a: { lines: placeLines(blockLines(stopBlock(plain.face_a!, S)!), poses[0]!), centre: endAt(stopBlock(plain.face_a!, S)!.centre, poses[0]!) },
      b: { lines: placeLines(blockLines(stopBlock(plain.face_b!, S)!), poses[1]!), centre: endAt(stopBlock(plain.face_b!, S)!.centre, poses[1]!) },
    };
    expect(JSON.stringify(stopDrawn(plain, S, pose))).toBe(JSON.stringify(rule));
    const nulls = withFields({ depth: null, color: null });
    expect(nulls.display).toEqual({ depth: null, color: null });
    expect(JSON.stringify(stopDrawn(nulls, S, pose))).toBe(JSON.stringify(rule));
    // a hand-made info without the field at all
    const { display: _d, ...bare } = plain;
    expect(JSON.stringify(stopDrawn(bare as StopInfo, S, pose))).toBe(JSON.stringify(rule));
    // and the words: nothing new
    expect(stopDisplayWords(nulls, fmt.length)).toBeNull();
    expect(stopTip(nulls, 2.5, fmt)).toEqual(stopTip(bare as StopInfo, 2.5, fmt));
    expect(stopWords(nulls, fmt.length)).toEqual(stopWords(bare as StopInfo, fmt.length));
    expect(stopReadout(nulls, { scene: false, force: 2.5 }, fmt).lines).toEqual(stopReadout(bare as StopInfo, { scene: false, force: 2.5 }, fmt).lines);
  });

  it("draws face a's block at the scene's depth, face b's by the rule", () => {
    const D = 0.008;
    const s = withFields({ depth: D, color: "#c0392b" });
    expect(sceneDepth(s)).toBe(D);
    const d = stopDrawn(s, S, pose);
    const ba = stopBlock(s.face_a!, S, D)!;
    expect(ba.depth).toBe(D);
    expect(d.a!.lines).toEqual(placeLines(blockLines(ba), poses[0]!));
    // its back is the front moved D along -normal, in its body's frame
    for (let j = 0; j < ba.front.length; j++) close3(sub(ba.front[j]!, ba.back[j]!), ba.normal.map((x) => x * D) as V3, 1e-15);
    // face b's as the rule draws it
    expect(d.b!.lines).toEqual(placeLines(blockLines(stopBlock(s.face_b!, S)!), poses[1]!));
    expect(stopBlock(s.face_b!, S)!.depth).toBe(STOP_DEPTH_SHARE * 0.02);
  });

  it("names the depth under the pointer, in its row and on the card", () => {
    const s = withFields({ depth: 0.008, color: "#c0392b" });
    const words = "face a's block 8 mm deep, the scene's";
    expect(stopDisplayWords(s, fmt.length)).toBe(words);
    expect(stopTip(s, 2.5, fmt).lines).toContain(words);
    expect(stopWords(s, fmt.length).title).toContain(`drawn as a block behind each face (${words})`);
    expect(stopReadout(s, { scene: false, force: 2.5 }, fmt).lines).toContain(words);
    // a depth the app cannot read is the rule's
    expect(sceneDepth(withFields({ depth: -1 }))).toBeUndefined();
  });
});

describe("an unbounded annulus with a hole (AH.2's verifier's note 2)", () => {
  it("is drawn out to the scene's share or its hole's radii, the larger", () => {
    const S = 1;
    const g = (rIn: number): ContactGuide => ({ name: "h", kind: "face", shape: "annulus", point: [0, 0, 0], normal: [0, 0, 1], radius_in: rIn, radius_out: 1e30 });
    // a small hole: the share
    expect(faceExtent(g(0.001), S)!).toMatchObject({ rOut: STOP_UNBOUNDED_SCENE_FRACTION * S, bounded: false });
    // a hole past half the share: its radii
    const big = (STOP_UNBOUNDED_SCENE_FRACTION * S) / STOP_UNBOUNDED_HOLE_RADII + 0.005;
    expect((faceExtent(g(big), S) as { rOut: number }).rOut).toBeCloseTo(STOP_UNBOUNDED_HOLE_RADII * big, 15);
  });
});
