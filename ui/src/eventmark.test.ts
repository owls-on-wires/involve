import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import type { NodeInfo, RunEvent } from "./api";
import { eventLine, eventSentence, eventValueWords, rowParts, rowValues } from "./events";
import { fmtLength, fmtNumber } from "./units";
import { formatNewtons } from "./tension";
import { boxEdges, eventMark, markWords, markedPoint, markedSegments, nodePoints, type EventMark, type MarkNames } from "./eventmark";
import { eventSelection } from "./selection";
import type { Place } from "./rope";

// The shipped faults example's scene, as its events name it (1.27.0's
// examples/faults.iscene, tests/golden/T1/faults packed: its five monitors' events, events.csv's own rows).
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
  it("a body alone (a stop the run does not list, a guide off its mesh)", () => {
    expect(eventMark(ev("joint_past_stop", "B", { stop: "A.land|B.collar", gap: -0.001 }, null, "B"), NAMES)).toEqual({ body: 4, cable: null, segment: null, node: null, point: null });
    expect(eventMark(ev("joint_past_stop", "B", { stop: "A.land|B.collar", gap: -0.001 }, null, "B"), { ...NAMES, stops: ["A.other|B.collar"] })).toEqual({ body: 4, cable: null, segment: null, node: null, point: null });
  });
  it("a stop the run lists (rung AH.1): the stop, by its `stop` value, its dot and no box", () => {
    const names: MarkNames = { ...NAMES, stops: ["A.other|B.x", "A.land|B.collar"] };
    const m = eventMark(ev("joint_past_stop", "B", { stop: "A.land|B.collar", gap: -0.001 }, null, "B"), names);
    expect(m).toEqual({ body: null, cable: null, segment: null, node: null, point: null, stop: 1 });
    expect(markWords(m!, names.bodies, names.cables, [], [], [], [], [], [], names.stops)).toBe("marked in the view: A.land|B.collar, at its face");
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

// Rung J.7 (1.9.0): a twisted segment's event, on the ladder's stroke
// (tests/cases/twist_stroke/scene.json, read from there: the scene
// e2e/twist.spec.ts and e2e/selection.spec.ts run).  Its run writes one
// twist_slack, which the server sends as `where` "sleeve/Ring", `cord`
// "sleeve", `body` "Ring" and the values below (route.rs: the segment, the
// helix's length, the rest length and the slack, m).
describe("a twisted segment's event (twist_slack, rung J.7)", () => {
  const REPO = path.resolve(__dirname, "..", "..");
  const scene = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "twist_stroke", "scene.json"), "utf8"));
  const cord = scene.tendons.cables[0];
  const bodies: string[] = scene.bodies.map((b: { name: string }) => b.name);
  const nodes: NodeInfo[] = cord.nodes.map((n: { type: NodeInfo["type"]; body: string; point: [number, number, number] }) => ({ type: n.type, body: n.body, body_index: bodies.indexOf(n.body), point: n.point }));
  const names: MarkNames = { bodies, cables: [cord.name], starts: [null], nodes: [nodes], twists: [{ cable_index: 0, segment: 0 }] };
  const slack = { t: 0.17, kind: "twist_slack", cable: null, body: nodes[0]!.body, where: `${cord.name}/${nodes[0]!.body}`, values: { segment: 0, length: 0.298985, rest: 0.300107, slack: 0.00112167 }, cord: cord.name };
  it("names its cord, the segment, the turning body and the twisted segment", () => {
    expect(eventMark(slack, names)).toEqual({ body: bodies.indexOf(nodes[0]!.body), cable: 0, segment: 0, node: null, point: null, twist: 0 });
    // a run whose twists are not known (refused, or none): the segment, as before
    expect(eventMark(slack, { ...names, twists: undefined })).toEqual({ body: 0, cable: 0, segment: 0, node: null, point: null });
  });
  it("marks the whole helix, every chord of its cord's polyline, not the first chord the nodes' count gives", () => {
    // the frames' polyline of the twisted cord: the helix point by point
    // (121 points on the ladder's stroke, the solver's 24 a turn)
    const chords = 120;
    const straight: Place[] = Array.from({ length: chords }, (_, s) => ({ kind: "points", segment: s }));
    const place = straight.map((_, s) => s);
    const m = eventMark(slack, names)!;
    expect(markedSegments(m, place, straight, nodes)).toEqual(place);
    // the same event on a cord whose segment is not twisted: its one chord
    const plain = eventMark(slack, { ...names, twists: [] })!;
    expect(markedSegments(plain, place, straight, nodes)).toEqual([0]);
    expect(markWords(m, bodies, [cord.name])).toBe(`marked in the view: ${cord.name}, twisted segment 0; ${nodes[0]!.body}`);
  });
  it("reads on the event strip as a sentence, its lengths in the settings' unit", () => {
    // the track's mark's title and the line under the track (eventLine),
    // the Events list's row (rowValues): mm, the settings' default
    expect(eventLine("170.000 ms", slack)).toBe(
      `170.000 ms  twist_slack  sleeve/Ring: cord sleeve's twisted segment 0 went slack: its helix shorter than its rest length, length ${fmtLength(slack.values.length)}, rest ${fmtLength(slack.values.rest)}, slack ${fmtLength(slack.values.slack)}`,
    );
    expect(rowValues(slack.values, slack)[0]).toBe("cord sleeve's twisted segment 0 went slack: its helix shorter than its rest length");
  });
});

// Rung K.8 (1.10.0): a runner at its track's end (`runner_end`, crates/
// monitors route.rs: on its cord and its guide's body, with `node`,
// `runner`, `end`, `z`, `friction` and `normal`).  Its node is a runner, so
// its mark names the runner and its dot is the runner's place at the frame
// shown (viewer.ts), not a point of the polyline: a sleeve's polyline is
// its segments' helices, no point a node.  On tests/cases/sleeve_bunch's
// rough sleeve, read from there.
describe("a runner's event (runner_end, rung K.8)", () => {
  const REPO = path.resolve(__dirname, "..", "..");
  const scene = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "sleeve_bunch", "scene.json"), "utf8"));
  const cord = scene.tendons.cables[0];
  const bodies: string[] = scene.bodies.map((b: { name: string }) => b.name);
  const nodes: NodeInfo[] = cord.nodes.map((n: { type: NodeInfo["type"]; body: string; point: [number, number, number] }) => ({ type: n.type, body: n.body, body_index: bodies.indexOf(n.body), point: n.point }));
  const runners = nodes.flatMap((n, k) => (n.type === "runner" ? [{ cable_index: 0, node: k }] : []));
  const twists = nodes.slice(0, -1).map((_, k) => ({ cable_index: 0, segment: k }));
  const names: MarkNames = { bodies, cables: [cord.name], starts: [null], nodes: [nodes], twists, runners };
  const last = runners[runners.length - 1]!.node;
  const guide = scene.bodies[bodies.indexOf(nodes[last]!.body)].guides[0];
  const end = { t: 0.3, kind: "runner_end", cable: null, body: nodes[last]!.body, where: `${cord.name}/${nodes[last]!.body}`, values: { node: last, runner: `${cord.name}:${last}:${nodes[last]!.body}:${guide.name}`, end: "z1", z: guide.z1, friction: -0.25, normal: 1.5 }, cord: cord.name };

  it("names the runner, not a point of the polyline, its body being the node's own", () => {
    const m = eventMark(end, names)!;
    expect(m).toEqual({ body: null, cable: 0, segment: null, node: last, point: null, runner: runners.length - 1 });
    // its dot is the viewer's, at the runner's place: no polyline point
    expect(markedPoint(m, nodes, 500)).toBeNull();
    expect(markWords(m, bodies, [cord.name])).toBe(`marked in the view: ${cord.name}, its runner at node ${last}`);
    // a run whose runners are not known: the node, as any node's event
    expect(eventMark(end, { ...names, runners: undefined })!.runner).toBeUndefined();
  });

  it("reads as a sentence, its place a length and its forces forces in the settings' units", () => {
    expect(eventLine("300.000 ms", end)).toBe(
      `300.000 ms  runner_end  ${end.where}: cord ${cord.name}'s runner at node ${last} reached its track's end z1, runner ${end.values.runner}, z ${fmtLength(guide.z1)}, friction ${formatNewtons(-0.25)}, normal ${formatNewtons(1.5)}`,
    );
  });

  it("a twisted segment's event on a sleeve names that segment's twist", () => {
    const slack = { t: 0.2, kind: "twist_slack", cable: null, body: nodes[2]!.body, where: `${cord.name}/${nodes[2]!.body}`, values: { segment: 2, length: 0.09, rest: 0.1, slack: 0.01 }, cord: cord.name };
    expect(eventMark(slack, names)!.twist).toBe(2);
  });
});

// Rung U.7 (1.12.0): a coupling_band event (a reversal crossing the
// backlash, crates/monitors) names its coupling in its values and its
// driven body in `where`: the mark is the coupling's (its dot where its
// teeth mesh, viewer.ts), no body boxed.  The event is the ladder's
// backlash run's own (tests/cases/coupling_backlash: the server's
// /api/events answer printed in this rung's notes).
describe("a coupling's event (coupling_band, rung U.7)", () => {
  const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "coupling_backlash", "scene.json"), "utf8"));
  const bodies: string[] = scene.bodies.map((b: { name: string }) => b.name);
  const couplings: string[] = scene.tendons.couplings.map((c: { name: string }) => c.name);
  const c0 = scene.tendons.couplings[0];
  const band = ev("coupling_band", c0.body_b, { coupling: c0.name, edge: "upper", d: c0.backlash / 2, force: -0.00199997 }, null, c0.body_b);
  const names: MarkNames = { bodies, cables: scene.tendons.cables.map((c: { name: string }) => c.name), starts: [null], nodes: [null], couplings };

  it("names its coupling by its value, the dot its own, no body boxed", () => {
    expect(eventMark(band, names)).toEqual({ body: null, cable: null, segment: null, node: null, point: null, coupling: couplings.indexOf(c0.name) });
    expect(markWords(eventMark(band, names)!, bodies, names.cables, couplings)).toBe(`marked in the view: ${c0.name}, where its teeth mesh`);
    // a run whose couplings are not known (a server before U.6): its body
    expect(eventMark(band, { ...names, couplings: undefined })).toEqual({ body: bodies.indexOf(c0.body_b), cable: null, segment: null, node: null, point: null });
  });

  it("reads as a sentence: its coupling, the edge its teeth met and its body; its d and force after", () => {
    expect(eventLine("1.199 s", band)).toBe(`1.199 s  coupling_band  ${c0.body_b}: coupling ${c0.name}'s teeth met the upper edge of its backlash, on ${c0.body_b}, ${eventValueWords("d", c0.backlash / 2, "coupling_band")}, ${eventValueWords("force", -0.00199997, "coupling_band")}`);
  });
});

// Rung W.7 (1.13.0): a loop_singular event (a closed loop at a singular
// pose, crates/monitors route.rs) names its loop's pins and slots in its
// `pins` value and the first's body_a in `where`: the mark is the pin's
// (its dot at its joined point, viewer.ts), no body boxed.  The row is the
// one docs/outputs.md shows (the parallelogram driven through its flat
// pose, held to that run's events.csv by crates/involve/tests/outputs.rs).
describe("a loop's event (loop_singular, rung W.7)", () => {
  const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "parallelogram", "scene.json"), "utf8"));
  const bodies: string[] = scene.bodies.map((b: { name: string }) => b.name);
  const pins: string[] = scene.tendons.pins.map((p: { name: string }) => p.name);
  const p0 = scene.tendons.pins[0];
  const loop = ev("loop_singular", p0.body_a, { pins: p0.name, sigma: 0.00303319, bound: 0.00304709, least_norm: "False" }, null, p0.body_a);
  const names: MarkNames = { bodies, cables: scene.tendons.cables.map((c: { name: string }) => c.name), starts: [null], nodes: [null], pins };

  it("names its pin by its value, the dot its own, no body boxed", () => {
    expect(eventMark(loop, names)).toEqual({ body: null, cable: null, segment: null, node: null, point: null, pin: 0 });
    expect(markWords(eventMark(loop, names)!, bodies, names.cables, [], pins)).toBe(`marked in the view: ${p0.name}, at its joined point`);
    // a run whose pins are not known (a server before W.6): its body
    expect(eventMark(loop, { ...names, pins: undefined })).toEqual({ body: bodies.indexOf(p0.body_a), cable: null, segment: null, node: null, point: null });
  });

  it("reads as a sentence: the loop's pins at a singular pose, on its body; its sigma and bound after", () => {
    expect(eventLine("781 ms", loop)).toBe(`781 ms  loop_singular  ${p0.body_a}: ${p0.name}'s loop at a singular pose, on ${p0.body_a}, ${eventValueWords("sigma", 0.00303319, "loop_singular")}, ${eventValueWords("bound", 0.00304709, "loop_singular")}, ${eventValueWords("least_norm", "False", "loop_singular")}`);
    expect(eventLine("1 s", { ...loop, values: { pins: "a|b|c" } })).toContain("the loop of a, b and c at a singular pose");
  });

  // attempt 3's verifier: the sentence, kept on one line, was cut at the
  // 1400 px column's edge; it grows with the names, so its row wraps it
  // and keeps each other value whole (style.css .event-sentence;
  // pin.spec and shell.spec item 12 hold it in the browser)
  it("its row wraps the sentence and keeps every other value whole", () => {
    const parts = rowParts(loop.values, loop);
    expect(parts.map((v) => v.words)).toEqual(rowValues(loop.values, loop));
    expect(parts.map((v) => v.wraps)).toEqual(parts.map((_, k) => k === 0));
    expect(parts[0]!.words).toBe(`${p0.name}'s loop at a singular pose, on ${p0.body_a}`);
    // a kind with no sentence: nothing wraps (M.3's rows unchanged)
    const plain = { kind: "cable_overload", where: "c", values: { segment: 0, tension: 13.2, limit: 11.1 } };
    expect(rowParts(plain.values, plain).some((v) => v.wraps)).toBe(false);
    expect(rowParts({ segment: 0 }).some((v) => v.wraps)).toBe(false);
  });
});

// A belt (rung AB.7, 1.18.0): the ladder's belt_slip, two closed cords of
// two wraps each, and its one event as its run writes it (`/api/events?
// cords=1`: the slipping belt's small pulley, node 0, at 0.296 s).
describe("a belt's events (AB.7)", () => {
  const wrap = (body: string, body_index: number, r: number): NodeInfo => ({ type: "wrap", body, body_index, point: [0, 0, 0], axis: [0, 1, 0], e1: [1, 0, 0], radius: r, turns: 0 });
  const BELT: MarkNames = {
    bodies: ["Frame", "SmallHold", "LargeHold", "SmallSlip", "LargeSlip"],
    cables: ["hold", "slip"],
    starts: [0, 7],
    nodes: [
      [wrap("SmallHold", 1, 0.01), wrap("LargeHold", 2, 0.025)],
      [wrap("SmallSlip", 3, 0.01), wrap("LargeSlip", 4, 0.025)],
    ],
    closed: [true, true],
  };
  const SLIP: RunEvent = { t: 0.296, kind: "route_slip", cable: null, body: "SmallSlip", where: "slip/SmallSlip", values: { node: 0, ratio: 2.29173, bound: 2.29173, slide: 1.19611e-8 }, cord: "slip" };
  it("route_slip names its pulley: the cord's node, its body not boxed (the arc says where)", () => {
    expect(eventMark(SLIP, BELT)).toEqual({ body: null, cable: 1, segment: null, node: 0, point: null, pulley: true });
    // a wrap come off is marked by its arc alone, as before
    expect(eventMark({ ...SLIP, kind: "route_unwrap" }, BELT)!.pulley).toBeUndefined();
    expect(markWords(eventMark(SLIP, BELT)!, BELT.bodies, BELT.cables)).toBe("marked in the view: slip, node 0");
  });
  it("its dot at the pulley (`pulley`): the wrap's marker point, the polyline's second", () => {
    const m = eventMark(SLIP, BELT)!;
    // 7 points a frame: two wraps' three, then the first again
    expect(markedPoint(m, BELT.nodes[1]!, 7)).toBe(1);
  });
  it("its arc on the belt as rope.ts lays it closed: node 0's arc, laid last", () => {
    const m = eventMark(SLIP, BELT)!;
    // rope.ts's closed lay: the span 0 to 1, node 1's arc, the closing span,
    // node 0's arc
    const places: Place[] = [{ kind: "span", from: 0, to: 1 }, { kind: "wrap", node: 1 }, { kind: "span", from: 1, to: 0 }, { kind: "wrap", node: 0 }];
    const place = [0, 1, 1, 1, 2, 3, 3, 3];
    expect(markedSegments(m, place, places, BELT.nodes[1]!)).toEqual([5, 6, 7]);
  });
  it("a closed cord's closing segment (node n - 1 back to node 0) is a segment, marked by its span", () => {
    const over = eventMark({ t: 0, kind: "cable_overload", cable: null, body: null, where: "slip", values: { segment: 1, tension: 9, limit: 5 }, cord: "slip" }, BELT)!;
    expect(over).toEqual({ body: null, cable: 1, segment: 1, node: null, point: null });
    const places: Place[] = [{ kind: "span", from: 0, to: 1 }, { kind: "wrap", node: 1 }, { kind: "span", from: 1, to: 0 }, { kind: "wrap", node: 0 }];
    expect(markedSegments(over, [0, 1, 1, 1, 2, 3, 3, 3], places, BELT.nodes[1]!)).toEqual([4]);
    // drawn through its points: the polyline's segment from node 1's last
    // point, the closing one (5 to 6)
    expect(markedSegments(over, [0, 1, 2, 3, 4, 5], [0, 1, 2, 3, 4, 5].map((segment): Place => ({ kind: "points", segment })), BELT.nodes[1]!)).toEqual([5]);
    // past the closing segment: none; an open cord's segment n - 1: none
    expect(eventMark({ ...SLIP, kind: "cable_overload", values: { segment: 2 } }, BELT)!.segment).toBeNull();
    expect(eventMark({ ...SLIP, kind: "cable_overload", values: { segment: 1 } }, { ...BELT, closed: [false, false] })!.segment).toBeNull();
  });
  it("a wrap come off on a closed cord: its line over the closing segment marked by either segment beside it (attempt 2)", () => {
    // three nodes, the last (2) come off: rope.ts draws one line from node
    // 1 round to node 0, over segment 1 (into wrap 2) and 2 (the closing one)
    const over = (segment: number): EventMark => ({ body: null, cable: 0, segment, node: null, point: null });
    const ns = [...BELT.nodes[1]!, BELT.nodes[1]![0]!];
    const places: Place[] = [{ kind: "span", from: 0, to: 1 }, { kind: "off", from: 1, to: 0, nodes: [2], undrawn: 0 }];
    expect([0, 1, 2].map((g) => markedSegments(over(g), [0, 1], places, ns))).toEqual([[0], [1], [1]]);
    // one node drawn, the others come off: the line from it round to itself holds every segment
    const all: Place[] = [{ kind: "off", from: 1, to: 1, nodes: [2, 0], undrawn: 0 }, { kind: "wrap", node: 1 }];
    expect([0, 1, 2].map((g) => markedSegments(over(g), [0, 1], all, ns))).toEqual([[0], [0], [0]]);
    // an open cord's off line is as before: from before to after its wraps
    const open: Place[] = [{ kind: "off", from: 0, to: 2, nodes: [1], undrawn: 0 }];
    expect([0, 1, 2].map((g) => markedSegments(over(g), [0], open, ns))).toEqual([[0], [0], []]);
  });
});

// Rung AI.4 (1.24.0's item 2): the regularized fallback's event,
// `friction_regularized`, at the run's first step solved with every
// friction row regularized (crates/cli's `soft_event`), naming the row it
// softened.  Its row here is the one docs/outputs.md shows, the ladder's
// soft_cup run's (held to that run's events.csv by crates/involve/tests/
// outputs.rs' a_regularized_run_counts_shows_and_names_its_softened_row):
// marked and selected as its element's own events are, as loop_singular is
// by its pin; said as a sentence; its v_t a rate in the settings' length.
describe("the regularized fallback's event (friction_regularized, rung AI.4)", () => {
  const ladder = (c: string) => JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", c, "scene.json"), "utf8"));
  const cup = ladder("soft_cup");
  const bodies: string[] = cup.bodies.map((b: { name: string }) => b.name);
  const contacts: string[] = cup.scenario.contacts.map((c: { name: string }) => c.name);
  const outputs = fs.readFileSync(path.resolve(__dirname, "..", "..", "docs", "outputs.md"), "utf8");
  const line = outputs.split("\n").find((l) => l.includes(",friction_regularized,"))!;
  // the row as the server reads it (`/api/events`: key=value, numbers parsed)
  const [, kind, where, value] = line.split(",");
  const values: RunEvent["values"] = Object.fromEntries(value!.split(" ").map((kv) => kv.split("=")).map(([k, v]) => [k!, Number.isFinite(Number(v)) ? Number(v) : v!]));
  const soft = ev(kind!, where!, values, null, where!);
  const names: MarkNames = { bodies, cables: [], starts: [], nodes: [], contacts };

  it("is the docs page's row, a contact's friction on the disc", () => {
    expect(line.startsWith("0.057682,friction_regularized,Disc,")).toBe(true);
    expect(values).toEqual({ row: "contact_friction", contact: "cup_wall", v_t: 1e-5, rigid_row: "contact_friction", rigid_element: "contact_cup_floor" });
  });

  it("names its contact by its value, the dot its own, no body boxed", () => {
    const k = contacts.indexOf("cup_wall");
    expect(k).toBeGreaterThanOrEqual(0);
    expect(eventMark(soft, names)).toEqual({ body: null, cable: null, segment: null, node: null, point: null, contact: k });
    expect(markWords(eventMark(soft, names)!, bodies, [], [], [], [], contacts)).toContain("cup_wall");
    // selected as its contact (the Frame button's selection), as a
    // loop_singular is as its pin
    expect(eventSelection(soft, eventMark(soft, names), [], [], [], [], contacts)).toEqual({ kind: "contact", index: k });
    // a run whose contacts are not known: its body
    expect(eventMark(soft, { ...names, contacts: undefined })).toEqual({ body: bodies.indexOf("Disc"), cable: null, segment: null, node: null, point: null });
  });

  it("a law's row by its law, a coupling's loss by its coupling, a joint's friction by its body", () => {
    const jam = ladder("soft_jam");
    const laws: string[] = jam.tendons.laws.map((l: { name: string }) => l.name);
    const lawEv = ev("friction_regularized", "Pawl", { row: "law_friction", law: laws[0]!, v_t: 5e-5 }, null, "Pawl");
    const jb: string[] = jam.bodies.map((b: { name: string }) => b.name);
    expect(eventMark(lawEv, { bodies: jb, cables: [], starts: [], nodes: [], laws })).toEqual({ body: null, cable: null, segment: null, node: null, point: null, law: 0 });
    expect(eventSelection(lawEv, null, [], [], [], [], [], laws)).toEqual({ kind: "law", index: 0 });
    const meshEv = ev("friction_regularized", "Driven", { row: "coupling_loss", coupling: "mesh", v_t: 1e-5 }, null, "Driven");
    expect(eventMark(meshEv, { bodies: ["Driver", "Driven"], cables: [], starts: [], nodes: [], couplings: ["mesh"] })).toEqual({ body: null, cable: null, segment: null, node: null, point: null, coupling: 0 });
    expect(eventSelection(meshEv, null, [], ["mesh"])).toEqual({ kind: "coupling", index: 0 });
    const joint = ev("friction_regularized", "Arm", { row: "friction", v_t: 1e-5 }, null, "Arm");
    expect(eventMark(joint, names)).toEqual({ body: bodies.indexOf("Arm"), cable: null, segment: null, node: null, point: null });
    expect(eventSelection(joint, eventMark(joint, names), [])).toBeNull();
  });

  it("reads as a sentence, the row it softened and why, on its body; its v_t a rate after", () => {
    const vt = `v_t ${fmtLength(1e-5)}/s`;
    expect(eventValueWords("v_t", 1e-5, "friction_regularized")).toBe(vt);
    expect(eventLine("57.7 ms", soft)).toBe(`57.7 ms  friction_regularized  Disc: contact cup_wall's friction regularized: the step had no rigid answer, on Disc; the rigid step's worst row the contact friction row of contact_cup_floor, ${vt}`);
    // the rigid attempt's worst row (rung AM.13, triage 0047) said after the body
    // and left out of the values after the sentence; an event without it
    // (a run before 1.27.0, or an attempt that named no row) reads as before
    expect(eventLine("1 ms", { kind: "friction_regularized", where: "Pawl", values: { row: "law_friction", law: "click", v_t: 1e-5, rigid_row: "law", rigid_element: "law_click" } })).toBe(`1 ms  friction_regularized  Pawl: law click's friction regularized: the step had no rigid answer, on Pawl; the rigid step's worst row the law row of law_click, ${vt}`);
    expect(eventLine("1 ms", { kind: "friction_regularized", where: "Pawl", values: { row: "law_friction", law: "click", v_t: 1e-5 } })).toBe(`1 ms  friction_regularized  Pawl: law click's friction regularized: the step had no rigid answer, on Pawl, ${vt}`);
    expect(eventLine("1 ms", { kind: "friction_regularized", where: "Driven", values: { row: "coupling_loss", coupling: "mesh", v_t: 1e-5 } })).toContain("coupling mesh's loss regularized");
    expect(eventLine("1 ms", { kind: "friction_regularized", where: "Arm", values: { row: "friction", v_t: 1e-5 } })).toContain("Arm's joint friction regularized");
    // a soft step with no row names no element and no body (AI.4's verifier's minor note 2)
    expect(eventSentence({ kind: "friction_regularized", where: "", values: { v_t: 1e-5 } })).toBe("a step regularized: it had no rigid answer");
    // another kind's v_t keeps its plain number
    expect(eventValueWords("v_t", 1e-5, "cable_overload")).toBe(`v_t ${fmtNumber(1e-5)}`);
  });

  it("its row wraps the sentence and keeps its v_t whole", () => {
    const parts = rowParts(soft.values, soft);
    expect(parts.map((v) => v.words)).toEqual(rowValues(soft.values, soft));
    expect(parts.map((v) => v.wraps)).toEqual([true, false]);
  });
});
