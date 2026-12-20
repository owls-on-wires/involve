// screw.ts (rung X.7, 1.14.0): the screws read from the server's answer,
// each one's pitch line (a helix of its pitch along its axis, in its body's
// frame) and spoke, its series decoded, and named under the pointer with
// its turn and friction torque.  The screw is the ladder's lead screw
// (tests/cases/screw_lift/scene.json, read from there: `/api/nodes?
// screws=1` gives its axis, pitch, hand and its tendons.joints[] radius,
// crates/viewer/tests/screws.rs).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import { SCREW_LENGTH_SCENE_FRACTION, SCREW_MAX_TURNS, SCREW_MIN_TURNS, angleAbout, decodeScrewParts, handSign, perpOf, screwHelix, screwKindWords, screwRadius, screwReadoutLines, screwSpoke, screwTip, screwTurns, screwWords, screwsOf, turnWords, type ScrewInfo } from "./screw";
import { DEFAULT_COIL_SCENE_FRACTION, POINTS_PER_TURN, endAt, type V3 } from "./spring";
import type { BodyPose } from "./rope";

const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "screw_lift", "scene.json"), "utf8"));
const names: string[] = scene.bodies.map((b: { name: string }) => b.name);
const nut = scene.bodies.find((b: { kind: string }) => b.kind === "screw");
const thread = scene.joints.find((j: { body: string }) => j.body === nut.name);
/** The lead screw as `/api/nodes?screws=1` answers it (PROTOCOL.md). */
const answer = { cables: [], exact: true, screws: [{ name: nut.name, index: names.indexOf(nut.name), axis: nut.axis, point: [0, 0, 0], pitch: nut.pitch, hand: nut.hand, radius: thread.radius }] };
const mm = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;
const nm = (n: number): string => `${Number(n.toPrecision(4))} N m`;
const quat = (axis: V3, a: number): [number, number, number, number] => [axis[0] * Math.sin(a / 2), axis[1] * Math.sin(a / 2), axis[2] * Math.sin(a / 2), Math.cos(a / 2)];

describe("the answer's screws (screwsOf)", () => {
  it("reads each screw's body, axis, point, pitch, hand and thread radius as given", () => {
    const [s] = screwsOf(answer);
    // rung AH.5: its display field read beside (none given: null, drawn
    // by the rule)
    // rung AN.6: the migration to version 19 dropped the lift's stay (its
    // cord "tie" from Frame to Anchor) and those two fixed bodies, so the
    // nut is body 0, not 2
    expect(s).toEqual({ name: "Nut", index: 0, axis: [0, 0, 1], point: [0, 0, 0], pitch: 0.002, hand: "right", radius: 0.004, display: { diameter: null } });
  });
  it("keeps a null radius as null, and drops a malformed entry, never draws one half", () => {
    expect(screwsOf({ screws: [{ ...answer.screws[0], radius: null }] })[0]!.radius).toBeNull();
    const bad = [{ ...answer.screws[0], pitch: 0 }, { ...answer.screws[0], hand: "up" }, { ...answer.screws[0], axis: [0, 1] }, { ...answer.screws[0], index: -1 }, "screw"];
    expect(screwsOf({ screws: bad })).toEqual([]);
    expect(screwsOf({ cables: [] })).toEqual([]);
    expect(screwsOf(null)).toEqual([]);
  });
});

describe("the pitch line (screwHelix, screwSpoke)", () => {
  const [s] = screwsOf(answer) as [ScrewInfo];
  it("is a helix of the screw's pitch about its axis through its point at its thread's radius, centred on the point", () => {
    const turns = 5;
    const h = screwHelix(s, 0.004, turns);
    const n = h.length / 3;
    expect(n).toBe(turns * POINTS_PER_TURN + 1);
    for (let k = 0; k < n; k++) {
      const p: V3 = [h[3 * k]!, h[3 * k + 1]!, h[3 * k + 2]!];
      // at the radius off the axis (float32)
      expect(Math.hypot(p[0], p[1])).toBeCloseTo(0.004, 8);
      // its angle from the spoke's direction is 2 pi z / pitch (a right hand)
      const want = (2 * Math.PI * p[2]) / s.pitch;
      const got = Math.atan2(p[1], p[0]);
      expect(Math.abs(Math.atan2(Math.sin(got - want), Math.cos(got - want)))).toBeLessThan(1e-4);
    }
    // its length the turns' pitch, centred on the point
    expect(h[2]!).toBeCloseTo(-(turns * s.pitch) / 2, 9);
    expect(h[3 * (n - 1) + 2]!).toBeCloseTo((turns * s.pitch) / 2, 9);
  });
  it("turns the other way for a left hand", () => {
    expect(handSign("right")).toBe(1);
    expect(handSign("left")).toBe(-1);
    const r = screwHelix(s, 0.004, 1);
    const l = screwHelix({ ...s, hand: "left" }, 0.004, 1);
    // a quarter turn in: y of the same sign z for the right, opposite for the left
    const q = POINTS_PER_TURN / 4 + POINTS_PER_TURN / 2;
    expect(Math.sign(r[3 * q + 1]!)).toBe(-Math.sign(l[3 * q + 1]!));
  });
  it("its spoke runs from the axis's point to the helix at it", () => {
    const sp = screwSpoke(s, 0.004);
    expect(sp[0]).toEqual([0, 0, 0]);
    expect(sp[1]).toEqual([0.004, 0, 0]);
    const h = screwHelix(s, 0.004, 4);
    const mid = (h.length / 3 - 1) / 2;
    expect(h[3 * mid]!).toBeCloseTo(0.004, 7);
    expect(h[3 * mid + 2]!).toBeCloseTo(0, 9);
  });
  it("placed by the body's pose, turns with it: the spoke's angle about the axis is the body's turn", () => {
    const sp = screwSpoke(s, 0.004);
    for (const th of [0.3, 2, -1.2, 3.96]) {
      const q = 0.002 * (th / (2 * Math.PI));
      const pose: BodyPose = { X: [0, 0, 0.1 + q], Q: quat([0, 0, 1], th), com: [0, 0, 0] };
      const a = endAt(sp[0], pose);
      const b = endAt(sp[1], pose);
      const dir: V3 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
      expect(angleAbout([0, 0, 1], [1, 0, 0], dir)).toBeCloseTo(Math.atan2(Math.sin(th), Math.cos(th)), 12);
      expect(a[2]).toBeCloseTo(0.1 + q, 12);
    }
  });
  it("is the viewer's length at the screw's own pitch: SCREW_LENGTH_SCENE_FRACTION of the scene, held between the least and most turns", () => {
    expect(screwTurns(0.002, 0.5)).toBeCloseTo((SCREW_LENGTH_SCENE_FRACTION * 0.5) / 0.002, 12);
    expect(screwTurns(0.002, 0.01)).toBe(SCREW_MIN_TURNS);
    expect(screwTurns(1e-5, 10)).toBe(SCREW_MAX_TURNS);
    expect(screwRadius(s, 0.5)).toEqual({ radius: 0.004, from: "scene" });
    expect(screwRadius({ radius: null }, 0.5)).toEqual({ radius: (DEFAULT_COIL_SCENE_FRACTION * 0.5) / 2, from: "viewer" });
  });
  it("perpOf is square to its axis and unit", () => {
    for (const t of [[0, 0, 1], [1, 0, 0], [0.6, 0.8, 0]] as V3[]) {
      const p = perpOf(t);
      expect(p[0] * t[0] + p[1] * t[1] + p[2] * t[2]).toBeCloseTo(0, 12);
      expect(Math.hypot(...p)).toBeCloseTo(1, 12);
    }
  });
});

describe("the series (decodeScrewParts)", () => {
  it("reads each screw's turn and torque, each joint spring's moment and q, a frame at a time; a missing list null", () => {
    const j = { count: 2, screws: [{ name: "Nut", turn: [0, 0.5], torque: [null, 0.01] }], joint_springs: [{ name: "torsion", moment: [0.2, 0.1], q: [0, 0.3] }] };
    const d = decodeScrewParts(j)!;
    expect(d.screws!.names).toEqual(["Nut"]);
    expect(d.screws!.frames[1]).toEqual({ turn: [0.5], torque: [0.01] });
    expect(Number.isNaN(d.screws!.frames[0]!.torque[0])).toBe(true);
    expect(d.jointSprings!.frames[0]).toEqual({ moment: [0.2], q: [0] });
    expect(decodeScrewParts({ count: 1 })).toEqual({ screws: null, jointSprings: null });
    expect(decodeScrewParts(null)).toBeNull();
  });
});

describe("the words", () => {
  const [s] = screwsOf(answer) as [ScrewInfo];
  it("names the screw with its turn and friction torque under the pointer", () => {
    const t = screwTip(s, 3.9577560737885435, 0.0123, { length: mm, torque: nm });
    expect(t.name).toBe("Nut");
    expect(t.lines).toEqual(["screw, pitch 2 mm a turn, right hand, along (0 0 1) in Nut's frame", "turn 3.96 rad (227 deg, 0.63 turns)", "friction torque 0.0123 N m"]);
    // a scene alone: what it does
    expect(screwTip(s, null, null, { length: mm, torque: nm }).lines[1]).toBe("turns +1 turn about its axis for each 2 mm it travels");
  });
  it("its body's row and read-out say it", () => {
    expect(screwKindWords(s, mm)).toBe("screw, pitch 2 mm a turn, right hand");
    expect(screwWords(s, mm)).toContain("thread radius 4 mm; drawn as its pitch line, shown and hidden with the body");
    expect(screwReadoutLines(s, { scene: false, turn: 2 * Math.PI, torque: -0.002 }, { length: mm, torque: nm })).toEqual(["turn: 6.28 rad (360 deg, 1 turn)", "friction torque: -0.002 N m", "screw, pitch 2 mm a turn, right hand"]);
    expect(screwReadoutLines(s, { scene: true, turn: null, torque: null }, { length: mm, torque: nm })[0]).toBe("turn: none in a scene alone (open its run to see it)");
    expect(turnWords(-Math.PI)).toBe("-3.14 rad (-180 deg, -0.5 turns)");
  });
});

// The viewer's guide (ui/README.md, copied to docs/viewer.md) gives the
// drawn sizes in words: held to the constants they come from, so a change
// to one fails here (a number on a docs page comes from the code).
describe("the guide's words for the screw's and the joint spring's sizes", () => {
  const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  it("names the helix's length, its least and most turns and the coil's spacing as the code has them", async () => {
    const { JOINT_COIL_PITCH_WIRES } = await import("./jointspring");
    const pct = (f: number): string => `${Number((f * 100).toPrecision(3))} %`;
    expect(text).toContain(`The helix is drawn ${pct(SCREW_LENGTH_SCENE_FRACTION)} of the scene's size long, never fewer than ${SCREW_MIN_TURNS} turns nor more than ${SCREW_MAX_TURNS}, at the screw's own pitch`);
    expect(text).toContain(`its turns ${JOINT_COIL_PITCH_WIRES} wires apart along the axis`);
  });
});

// ---- rung AH.5: the thread's diameter ------------------------------------------------

import { SCREWS, defaults, part, recorded } from "./turningcases";
import { threadWords } from "./screw";

describe("a screw's thread drawn at its diameter (rung AH.5)", () => {
  it("draws a screw without it as before, point for point (the record, a8a50c37's)", () => {
    expect(part(defaults(), "screw@")).toEqual(part(recorded(), "screw@"));
    expect(part(defaults(true), "screw@")).toEqual(part(recorded(), "screw@"));
  });

  // the ladder's lead screw (screw_lift), its thread given a diameter past
  // twice its mean radius (the design check's WARN is at or under it)
  const D = 2.5 * thread.radius;
  const s = screwsOf({ screws: [{ ...answer.screws[0], diameter: D }] })[0]!;

  it("reads the field and draws the helix at its crest, half the diameter from the axis, the spoke reaching it", () => {
    expect(s.display).toEqual({ diameter: D });
    expect(screwRadius(s, 0.3)).toEqual({ radius: D / 2, from: "diameter" });
    const turns = screwTurns(s.pitch, 0.3);
    const h = screwHelix(s, screwRadius(s, 0.3).radius, turns);
    for (let k = 0; k < h.length; k += 3) expect(Math.hypot(h[k]!, h[k + 1]!)).toBeCloseTo(D / 2, 7); // float32, axis z
    const [a, b] = screwSpoke(s, screwRadius(s, 0.3).radius);
    expect(Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2])).toBeCloseTo(D / 2, 15);
    // the pitch and the length are the rule's either way
    expect(turns).toBe(screwTurns(SCREWS[0]!.pitch, 0.3));
  });

  it("names it under the pointer, in its body's row and read-out; nothing new without it", () => {
    const words = `thread diameter ${mm(D)}, the scene's (drawn at it)`;
    expect(threadWords(s, mm)).toBe(words);
    expect(screwTip(s, null, null, { length: mm, torque: nm }).lines).toContain(words);
    expect(screwWords(s, mm)).toContain(`thread radius ${mm(thread.radius)}, ${words}; drawn as its thread`);
    expect(screwReadoutLines(s, { scene: true, turn: null, torque: null }, { length: mm, torque: nm })).toContain(words);
    const bare = screwsOf(answer)[0]!;
    expect(threadWords(bare, mm)).toBeNull();
    expect(screwTip(bare, null, null, { length: mm, torque: nm })).toEqual(screwTip({ ...bare, display: undefined }, null, null, { length: mm, torque: nm }));
    expect(screwWords(bare, mm)).toBe(screwWords({ ...bare, display: undefined }, mm));
    expect(screwWords(bare, mm)).toContain("drawn as its pitch line");
  });
});
