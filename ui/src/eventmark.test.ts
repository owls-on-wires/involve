import { describe, expect, it } from "vitest";
import type { NodeInfo, RunEvent } from "./api";
import { boxEdges, eventMark, markWords, markedPoint, markedSegments, nodePoints, type MarkNames } from "./eventmark";
import type { Place } from "./rope";

// The shipped faults example's scene, as its events name it (examples/
// faults.iscene: its five monitors' events, events.csv's own rows).
const node = (type: NodeInfo["type"], body: string, body_index: number): NodeInfo => ({ type, body, body_index, point: [0, 0, 0] });
const NAMES: MarkNames = {
  bodies: ["Frame", "Wall", "Post", "Plate", "B"],
  cables: ["strong", "through", "unwrap", "fold"],
  starts: [null, null, null, null],
  nodes: [
    [node("end", "Frame", 0), node("end", "B", 4)],
    [node("end", "Frame", 0), node("end", "Frame", 0)],
    [node("end", "Frame", 0), node("wrap", "Post", 2), node("end", "Frame", 0)],
    [node("end", "Frame", 0), node("via", "Plate", 3), node("end", "Frame", 0)],
  ],
};
const ev = (kind: string, where: string, values: RunEvent["values"], cable: string | null = null, body: string | null = null): RunEvent => ({ t: 0, kind, cable, body, where, values });

describe("eventMark: what an event names (M.2)", () => {
  it("a cord's segment, found by the run's own cord names (a tendon run's `cable` is null)", () => {
    expect(eventMark(ev("cable_overload", "strong", { segment: 0, tension: 8.5, limit: 5 }), NAMES)).toEqual({ body: null, cable: 0, segment: 0, node: null, point: null });
  });
  it("a segment through a body: both the span and the body", () => {
    expect(eventMark(ev("route_through_body", "through/Wall", { segment: 0, depth: "inf" }, null, "Wall"), NAMES)).toEqual({ body: 1, cable: 1, segment: 0, node: null, point: null });
  });
  it("a segment run out at its node (rung S.1): the segment alone, the node's body being where it ends", () => {
    expect(eventMark(ev("route_run_out", "fold/Plate", { segment: 1, node: 1, span: 2e-5, length: 0.026, rest: 0.026, step_failed: "False" }, null, "Plate"), NAMES)).toEqual({ body: null, cable: 3, segment: 1, node: null, point: null });
  });
  it("a node, without its own body (the arc says where)", () => {
    expect(eventMark(ev("route_unwrap", "unwrap/Post", { node: 1, wrap_deg: -0.19, inside: "False" }, null, "Post"), NAMES)).toEqual({ body: null, cable: 2, segment: null, node: 1, point: null });
    expect(eventMark(ev("route_fold", "fold/Plate", { node: 1, in_deg: 0, out_deg: 90 }, null, "Plate"), NAMES)).toEqual({ body: null, cable: 3, segment: null, node: 1, point: null });
  });
  it("the server's cord (cords=1, M.4a) names the cord even where `where` reads otherwise", () => {
    // a cord named in `cord` is taken before `where`'s parts: here `where` names another cord
    // first, and only `cord` says which the event is on
    const e: RunEvent = { ...ev("route_fold", "through/fold/Plate", { node: 1 }, null, "Plate"), cord: "fold" };
    expect(eventMark(e, NAMES)).toEqual({ body: null, cable: 3, segment: null, node: 1, point: null });
    // null (no cord named) falls back to `where`'s parts, as before
    expect(eventMark({ ...ev("cable_overload", "strong", { segment: 0 }), cord: null }, NAMES)!.cable).toBe(0);
  });
  it("a body alone (a stop, a guide off its mesh)", () => {
    expect(eventMark(ev("joint_past_stop", "B", { stop: "A.land|B.collar", gap: -0.001 }, null, "B"), NAMES)).toEqual({ body: 4, cable: null, segment: null, node: null, point: null });
  });
  it("a particle cord's point, by its first particle", () => {
    const n: MarkNames = { bodies: ["A"], cables: ["ACE_0"], starts: [500], nodes: [null] };
    expect(eventMark(ev("pin_ratio", "ACE_0/A", { particle: 547, s: 0.16 }, "ACE_0", "A"), n)).toEqual({ body: 0, cable: 0, segment: null, node: null, point: 47 });
    // a particle before the cord's first is not its point
    expect(eventMark(ev("pin_ratio", "ACE_0/A", { particle: 5 }, "ACE_0", "A"), n)!.point).toBeNull();
  });
  it("names nothing the run does not have: no mark", () => {
    expect(eventMark(ev("x", "nope/none", {}), NAMES)).toBeNull();
    expect(eventMark(ev("x", "", { segment: 1 }), NAMES)).toBeNull();
    // a segment or node past the route is not marked as one
    expect(eventMark(ev("cable_overload", "strong", { segment: 7 }), NAMES)).toEqual({ body: null, cable: 0, segment: null, node: null, point: null });
    expect(eventMark(ev("route_fold", "fold", { node: -1 }), NAMES)!.node).toBeNull();
    expect(eventMark(ev("route_fold", "fold", { node: "1.5" }), NAMES)!.node).toBeNull();
  });
});

describe("the drawn places a mark names", () => {
  // a rope as rope.ts lays one: a span, a wrap's arc, a span
  const places: Place[] = [{ kind: "span", from: 0, to: 1 }, { kind: "wrap", node: 1 }, { kind: "span", from: 1, to: 2 }];
  const place = [0, 0, 1, 1, 1, 2];
  const nodes = NAMES.nodes[2]!;
  it("a segment is its span's drawn segments", () => {
    expect(markedSegments({ body: null, cable: 2, segment: 1, node: null, point: null }, place, places, nodes)).toEqual([5]);
    expect(markedSegments({ body: null, cable: 2, segment: 0, node: null, point: null }, place, places, nodes)).toEqual([0, 1]);
  });
  it("a node is its arc's", () => {
    expect(markedSegments({ body: null, cable: 2, segment: null, node: 1, point: null }, place, places, nodes)).toEqual([2, 3, 4]);
  });
  it("a wrap come off: the one straight line past it holds its node and both its segments", () => {
    // rope.ts (rung M.4a): the unwrap cord's wrap 1 come off, one line
    // from end 0 to end 2
    const off: Place[] = [{ kind: "off", from: 0, to: 2, nodes: [1], undrawn: 1e-4 }];
    for (const segment of [0, 1]) expect(markedSegments({ body: null, cable: 2, segment, node: null, point: null }, [0], off, nodes)).toEqual([0]);
    expect(markedSegments({ body: null, cable: 2, segment: 2, node: null, point: null }, [0], off, nodes)).toEqual([]);
    expect(markedSegments({ body: null, cable: 2, segment: null, node: 1, point: null }, [0], off, nodes)).toEqual([0]);
    expect(markedSegments({ body: null, cable: 2, segment: null, node: 0, point: null }, [0], off, nodes)).toEqual([]);
  });
  it("a cord drawn through its points: the polyline's segment from the node's last point", () => {
    // end (point 0), wrap (points 1, 2, 3), end (point 4): segment 1 runs 3-4
    expect(nodePoints(nodes)).toEqual([0, 1, 4, 5]);
    const straight: Place[] = [0, 1, 2, 3].map((s) => ({ kind: "points", segment: s }));
    expect(markedSegments({ body: null, cable: 2, segment: 1, node: null, point: null }, [0, 1, 2, 3], straight, nodes)).toEqual([3]);
    expect(markedSegments({ body: null, cable: 2, segment: 0, node: null, point: null }, [0, 1, 2, 3], straight, nodes)).toEqual([0]);
    // a particle cord's segment is its own
    expect(markedSegments({ body: null, cable: 0, segment: 2, node: null, point: null }, [0, 1, 2, 3], straight, null)).toEqual([2]);
  });
  it("a node's point: a wrap's marker, another node's own; none past the polyline", () => {
    expect(markedPoint({ body: null, cable: 2, segment: null, node: 1, point: null }, nodes, 5)).toBe(2);
    expect(markedPoint({ body: null, cable: 3, segment: null, node: 1, point: null }, NAMES.nodes[3]!, 3)).toBe(1);
    expect(markedPoint({ body: null, cable: 0, segment: null, node: null, point: 47 }, null, 48)).toBe(47);
    expect(markedPoint({ body: null, cable: 0, segment: null, node: null, point: 48 }, null, 48)).toBeNull();
    expect(markedPoint({ body: 1, cable: null, segment: null, node: null, point: null }, null, 5)).toBeNull();
  });
  it("says what it marks", () => {
    expect(markWords({ body: 1, cable: 1, segment: 0, node: null, point: null }, NAMES.bodies, NAMES.cables)).toBe("marked in the view: through, segment 0; Wall");
    expect(markWords({ body: 4, cable: null, segment: null, node: null, point: null }, NAMES.bodies, NAMES.cables)).toBe("marked in the view: B");
  });
});

describe("boxEdges", () => {
  it("draws a box's twelve edges, each along one axis, every corner on three", () => {
    const e = boxEdges([0, 0, 0], [1, 2, 3]);
    expect(e.length).toBe(12 * 6);
    const corners = new Map<string, number>();
    for (let k = 0; k < 12; k++) {
      const a = e.slice(6 * k, 6 * k + 3);
      const b = e.slice(6 * k + 3, 6 * k + 6);
      expect(a.filter((v, i) => v !== b[i]).length).toBe(1);
      for (const p of [a, b]) corners.set(p.join(","), (corners.get(p.join(",")) ?? 0) + 1);
    }
    expect(corners.size).toBe(8);
    expect([...corners.values()].every((n) => n === 3)).toBe(true);
  });
});
