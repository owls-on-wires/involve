import { fmtLength } from "./units";
import { describe, expect, it } from "vitest";
import { formatNewtons } from "./tension";
import { elementCompareLines } from "./compare";
import { setUnits, units } from "./units";
import { bodyCoordinate, bodyForces, cableReadout, coordinateUnit, hasJoint, isLinear, springReadout, coordinate, fmtDrive, forcesWhy, fmtNumber, parseJoints, rate, readout, shownCoordinate, type JointBody, type JointsMeta } from "./readout";

// A slide along a tilted axis whose scene pose is turned 90 deg about z,
// its com off the frame's origin: the travel must be measured along the
// axis from where the run starts, whatever the com and the turn.
const s = Math.SQRT1_2;
const slide: JointBody = {
  name: "Lift", kind: "slide", axis: [0, 0.6, 0.8], position: [1, 2, 3], quaternion: [0, 0, s, s], com: [0.1, 0, 0],
};
// where the com is at the scene's pose: position + R(q) com = (1, 2.1, 3)
const X0: [number, number, number] = [1, 2.1, 3];

describe("coordinate (F-1)", () => {
  it("is 0 at the scene's pose and the travel along the axis after", () => {
    expect(coordinate(slide, X0, 0)).toBeCloseTo(0, 12);
    // 0.25 m along the axis, and 1 m across it (which is not travel)
    const X: [number, number, number] = [X0[0] + 1, X0[1] + 0.25 * 0.6, X0[2] + 0.25 * 0.8];
    expect(coordinate(slide, X, 0)).toBeCloseTo(0.25, 12);
    // an axis not of unit length measures the same
    expect(coordinate({ ...slide, axis: [0, 3, 4] }, X, 0)).toBeCloseTo(0.25, 12);
  });
  it("is a hinge's or driven body's angle as the frame gives it", () => {
    expect(coordinate({ ...slide, kind: "hinge" }, X0, 0.3)).toBe(0.3);
    expect(coordinate({ ...slide, kind: "driven" }, X0, -2)).toBe(-2);
  });
  it("is null for a body with no joint, or a slide with no axis", () => {
    expect(coordinate({ ...slide, kind: "fixed" }, X0, 0)).toBeNull();
    expect(coordinate({ ...slide, axis: null }, X0, 0)).toBeNull();
    expect(coordinate({ ...slide, axis: [0, 0, 0] }, X0, 0)).toBeNull();
  });
});

describe("rate (F-1)", () => {
  const time = (k: number): number => k * 0.01;
  const x = (k: number): number => 2 * time(k) * time(k); // v = 4 t
  it("is the central difference where both neighbours are loaded", () => {
    // exact for a quadratic: 4 t at t = 0.05
    expect(rate(5, 10, x, time)).toBeCloseTo(0.2, 12);
  });
  it("is one-sided at the ends and beside a gap, null with no neighbour", () => {
    expect(rate(0, 10, x, time)).toBeCloseTo((x(1) - x(0)) / 0.01, 12);
    expect(rate(9, 10, x, time)).toBeCloseTo((x(9) - x(8)) / 0.01, 12);
    const gap = (k: number): number | null => (k === 4 ? null : x(k));
    expect(rate(5, 10, gap, time)).toBeCloseTo((x(6) - x(5)) / 0.01, 12);
    const alone = (k: number): number | null => (k === 5 ? x(k) : null);
    expect(rate(5, 10, alone, time)).toBeNull();
    expect(rate(0, 1, x, time)).toBeNull();
  });
  it("is null where the times do not advance", () => {
    expect(rate(5, 10, x, () => 0)).toBeNull();
  });
});

const answer = {
  first: 3, count: 2, frames: 10, cables: [],
  joints: {
    dofs: [{ body: "Car", driven: false, drive: [0, 0] }, { body: "Drum", driven: true, drive: [1.5, null] }],
    stops: [
      { name: "Frame.buffer|Car.floor", body_a: "Frame", body_b: "Car", force: [0, 12.5] },
      { name: "Frame.top|Drum.x", body_a: "Frame", body_b: "Drum", force: [3, 4] },
    ],
  },
};

describe("parseJoints and bodyForces (F-1)", () => {
  it("reads the meta and each frame's forces, a null as NaN", () => {
    const j = parseJoints(answer)!;
    expect(j.meta.dofs).toEqual([{ body: "Car", driven: false }, { body: "Drum", driven: true }]);
    expect(j.meta.stops.map((x) => x.name)).toEqual(["Frame.buffer|Car.floor", "Frame.top|Drum.x"]);
    expect(j.frames).toHaveLength(2);
    expect(j.frames[0]).toEqual({ drive: [0, 1.5], force: [0, 3] });
    expect(j.frames[1]!.drive[1]).toBeNaN();
  });
  it("is null for an answer without joints (an older server)", () => {
    expect(parseJoints({ count: 2, cables: [] })).toBeNull();
    expect(parseJoints(null)).toBeNull();
    expect(parseJoints({ joints: { dofs: [], stops: [] } })).toBeNull();
  });
  it("gives a body its drive and every stop it is one of the bodies of", () => {
    const j = parseJoints(answer)!;
    const car = bodyForces("Car", j.meta, j.frames[1]);
    expect(car).toEqual({ drive: 0, driven: false, stops: [{ name: "Frame.buffer|Car.floor", force: 12.5 }] });
    const frame = bodyForces("Frame", j.meta, j.frames[0]);
    expect(frame.drive).toBeNull();
    expect(frame.stops.map((x) => x.force)).toEqual([0, 3]);
    expect(bodyForces("Drum", j.meta, j.frames[0]).driven).toBe(true);
  });
});

describe("readout's words (F-1)", () => {
  const meta: JointsMeta = parseJoints(answer)!.meta;
  it("shows a slide in mm and mm/s, a free joint's drive as none", () => {
    const f = bodyForces("Car", meta, { drive: [0, 2], force: [12.5, 0] });
    const r = readout({ ...slide, name: "Car" }, 0.0123456, -0.5, f, "");
    expect(r.title).toBe("Car (slide)");
    expect(r.coordinate).toBeCloseTo(12.3456, 9);
    expect(r.speed).toBeCloseTo(-500, 9);
    expect(r.lines).toEqual([
      "travel from frame 0: 12.346 mm",
      "speed: -500.00 mm/s",
      "drive: none (nothing drives it)",
      "stop Frame.buffer|Car.floor: 12.5 N",
    ]);
  });
  it("shows a hinge in degrees and its drive in N m", () => {
    const f = bodyForces("Drum", meta, { drive: [0, 2.5], force: [0, 4] });
    const r = readout({ ...slide, name: "Drum", kind: "driven" }, Math.PI / 2, Math.PI, f, "");
    expect(r.lines.slice(0, 3)).toEqual(["angle: 90.000 deg", "speed: 180.00 deg/s", "drive: 2.50 N m"]);
    expect(r.drive).toBe(2.5);
  });
  it("says why a run has no forces, and that a fixed body has no joint", () => {
    const r = readout(slide, 0, null, null, "in none of this run's files");
    expect(r.lines).toEqual(["travel from frame 0: 0 mm", "speed: - (no neighbouring frame loaded)", "drive and stop forces: in none of this run's files"]);
    expect(readout({ ...slide, kind: "fixed" }, null, null, null, "x").lines).toEqual(["fixed: no joint to measure"]);
  });
  it("formats numbers to about five figures and drives by their kind", () => {
    expect(fmtNumber(1300.27)).toBe("1300.3");
    expect(fmtNumber(0)).toBe("0");
    expect(fmtNumber(NaN)).toBe("-");
    // a plain decimal under a thousandth since M.3 (round 5: "-3.785e-4
    // m/s"), four figures; exponent form only under a millionth
    expect(fmtNumber(2e-5)).toBe("0.00002000");
    expect(fmtNumber(-3.785e-4)).toBe("-0.0003785");
    expect(fmtNumber(2e-7)).toBe("2.000e-7");
    expect(fmtDrive("slide", 2)).toBe("2.00 N");
    expect(fmtDrive("hinge", 0.0123)).toBe("12.3 mN m");
    expect(shownCoordinate("hinge", Math.PI)).toBeCloseTo(180, 12);
    expect(shownCoordinate("slide", 0.5)).toBe(500);
  });
});

describe("forcesWhy (F-1: why no forces are shown)", () => {
  const base = { scene: false, tendon: true, turnsError: null, jointsError: null };
  it("names each case in its own words", () => {
    expect(forcesWhy({ ...base, scene: true })).toBe("a scene alone has no run");
    expect(forcesWhy({ ...base, tendon: false })).toBe("in no file the viewer reads (a particle run)");
    expect(forcesWhy({ ...base, jointsError: "422: meta.dofs and meta.stops are not the scene's joints" })).toBe(
      "not read (422: meta.dofs and meta.stops are not the scene's joints)",
    );
    expect(forcesWhy(base)).toBe("not loaded yet");
  });
  it("puts a turns failure before a joints refusal (the turns are the whole answer)", () => {
    expect(forcesWhy({ ...base, turnsError: "turns 0..9: down", jointsError: "j" })).toBe("not read (turns 0..9: down)");
  });
});

// ---- a cord's and a spring's read-out (rung F.8) -------------------------------

describe("a cable's read-out (rung F.8)", () => {
  it("gives the tension, the most along it, the limit's share and the length with what is wound on drums", () => {
    const r = cableReadout({ name: "hoist", scene: false, tension: 12.5, slack: false, length: { total: 0.75, stored: 0.25 }, limit: 50 });
    expect(r.title).toBe("hoist (cable)");
    expect(r.lines).toEqual(["tension, the most along it: 12.5 N", "overload limit: 50.0 N, 25 % of it now", "length: 750.0 mm, 250.0 mm of it wound on drums"]);
    expect(r.values.map((v) => [v.label, v.value])).toEqual([["tension", 12.5], ["length", 0.75]]);
  });
  it("says slack where the tension scale reads it so, and nothing it does not know", () => {
    const r = cableReadout({ name: "c", scene: false, tension: 1e-6, slack: true, length: null, limit: null });
    expect(r.lines[0]).toMatch(/^tension, the most along it: slack \(/);
    expect(r.lines[1]).toBe("length: -");
    const n = cableReadout({ name: "c", scene: false, tension: null, slack: false, length: { total: 1, stored: 0 }, limit: 10 });
    expect(n.lines[0]).toBe("tension, the most along it: - (not loaded yet)");
    expect(n.lines[1]).toBe("overload limit: 10.0 N");
  });
  // rung J.7 (1.9.0): a twisted segment is read out with its cord
  it("a cord carrying a twisted segment: its twist in turns, its helix length and its slack or stretch", () => {
    const TAU = 2 * Math.PI;
    const slack = cableReadout({ name: "sleeve", scene: false, tension: 0, slack: true, length: { total: 0.28, stored: 0 }, limit: null, twists: [{ segment: 0, angle: 2.5 * TAU, length: 0.28, rest: 0.3 }] });
    expect(slack.lines[2]).toBe(`twisted segment 0: 2.5 turns, length ${fmtLength(0.28)}, slack by ${fmtLength(0.3 - 0.28)}`);
    expect(slack.values.map((v) => v.label)).toEqual(["tension", "length", "twist 0", "twisted length 0"]);
    expect(slack.values[2]!.value).toBeCloseTo(2.5, 12);
    const taut = cableReadout({ name: "sleeve", scene: false, tension: 30, slack: false, length: { total: 0.4, stored: 0 }, limit: null, twists: [{ segment: 0, angle: TAU / 4, length: 0.4, rest: 0.3 }] });
    expect(taut.lines[2]).toBe(`twisted segment 0: 0.25 turns, length ${fmtLength(0.4)}, stretch 1.333`);
    const unread = cableReadout({ name: "sleeve", scene: false, tension: null, slack: false, length: null, limit: null, twists: [{ segment: 0, angle: null, length: null, rest: null }] });
    expect(unread.lines[2]).toBe("twisted segment 0: -, length -");
  });
  // rung K.8 (1.10.0): a sleeve's runners are read out with their cord
  it("a sleeve: each runner's place, normal force and friction after its twisted segments", () => {
    const r = cableReadout({ name: "rough", scene: false, tension: 25, slack: false, length: { total: 0.44, stored: 0 }, limit: null, runners: [{ node: 1, z: 0.1, normal: 2.5, friction: -0.75 }, { node: 2, z: null, normal: null, friction: null }] });
    expect(r.lines.slice(2)).toEqual([`runner 1: z ${fmtLength(0.1)}, normal force ${formatNewtons(2.5)}, friction ${formatNewtons(-0.75)}`, "runner 2: z -, normal force -, friction -"]);
    expect(r.values.map((v) => v.label).slice(2)).toEqual(["runner 1 place", "runner 1 normal force", "runner 1 friction", "runner 2 place", "runner 2 normal force", "runner 2 friction"]);
    expect(r.values[2]!.value).toBe(0.1);
  });
  it("a scene alone: no tension, the length as laid", () => {
    const r = cableReadout({ name: "c", scene: true, tension: null, slack: false, length: { total: 0.1, stored: 0 }, limit: 10 });
    expect(r.lines).toEqual(["tension: none in a scene alone (open its run to see it)", "length as laid: 100.0 mm"]);
    expect(r.values.map((v) => v.label)).toEqual(["length"]);
  });
  it("in the settings' units", () => {
    const was = units();
    try {
      setUnits({ ...was, length: "in", force: "lbf" });
      const r = cableReadout({ name: "c", scene: false, tension: 4.4482216152605, slack: false, length: { total: 0.0254, stored: 0 }, limit: null });
      expect(r.lines[0]).toMatch(/1\.0+ lbf$/);
      expect(r.lines[1]).toMatch(/^length: 1\.0+ in$/);
    } finally {
      setUnits(was);
    }
  });
});

describe("a spring's read-out (rung F.8)", () => {
  const hang = { name: "hang", stiffness: 50, rest_length: 0.08 };
  it("gives the run's force, the length and k", () => {
    const r = springReadout({ ...hang, scene: false, force: 1.5, length: 0.11 });
    expect(r.title).toBe("hang (spring)");
    expect(r.lines).toEqual(["force: 1.50 N, stretched", "length: 110.0 mm", "k: 50 N/m, rest length 80.00 mm"]);
    expect(r.values.map((v) => [v.label, v.value])).toEqual([["force", 1.5], ["length", 0.11]]);
  });
  it("without the run's series, the elastic part from the length drawn, said so", () => {
    const r = springReadout({ ...hang, scene: false, force: null, length: 0.06 });
    expect(r.lines[0]).toBe("force: k (L - L0) -1.00 N, compressed (the run's force not read)");
    expect(r.values[0]!.value).toBeCloseTo(-1, 12);
  });
  it("a scene alone with a rest length: k (L - L0) at the lay, said so", () => {
    const r = springReadout({ name: "side", stiffness: 20, rest_length: 0.05, scene: true, force: null, length: 0.04 });
    expect(r.lines).toEqual(["force: k (L - L0) -200 mN, compressed at the lay", "length as laid: 40.00 mm", "k: 20 N/m, rest length 50.00 mm"]);
    expect(r.values[0]!.value).toBeCloseTo(20 * (0.04 - 0.05), 12);
  });
  it("a scene alone with no rest length: no force, the length as laid", () => {
    const r = springReadout({ name: "s", stiffness: 2000, rest_length: null, scene: true, force: null, length: 0.05 });
    expect(r.lines).toEqual(["force: none in a scene alone (open its run to see it)", "length as laid: 50.00 mm", "k: 2 kN/m"]);
  });
});

describe("the pinned frame's comparison of a cable or a spring (rung F.8)", () => {
  it("each value now, pinned and the difference", () => {
    const now = springReadout({ name: "hang", stiffness: 50, rest_length: null, scene: false, force: 2, length: 0.12 });
    const then = springReadout({ name: "hang", stiffness: 50, rest_length: null, scene: false, force: 0.5, length: 0.09 });
    expect(elementCompareLines(now, then, "frame 0, t = 0 ms")).toEqual([
      "pinned frame 0, t = 0 ms:",
      "force: 2.00 N now, 500 mN pinned, difference +1.50 N",
      "length: 120.0 mm now, 90.00 mm pinned, difference +30.00 mm",
    ]);
  });
  it("a value not known at either frame is left out; none known, no lines", () => {
    const a = cableReadout({ name: "c", scene: false, tension: null, slack: false, length: null, limit: null });
    expect(elementCompareLines(a, a, "frame 3")).toEqual([]);
    const b = cableReadout({ name: "c", scene: false, tension: 3, slack: false, length: null, limit: null });
    expect(elementCompareLines(b, a, "frame 3")).toEqual(["pinned frame 3:", "tension: 3.00 N now, - pinned, difference -"]);
  });
});

// Rung X.7 (1.14.0): a screw is a linear joint with a turn.  Its frame's
// `angle` is its turn (crates/tendon traj.rs), not its coordinate: its
// coordinate is its travel along its axis, measured as a slide's (a turn
// about the axis leaves the axial component of X - X0 as it was).
describe("a screw read out as a slide (rung X.7)", () => {
  const nut: JointBody = { name: "Nut", kind: "screw", axis: [0, 0, 1], position: [0, 0, 0.1], quaternion: [0, 0, 0, 1], com: [0.01, 0, 0] };
  it("is a joint, linear, measured along its axis whatever its turn", () => {
    expect(hasJoint("screw")).toBe(true);
    expect(isLinear("screw")).toBe(true);
    // turned by 3.96 rad about z and risen 1.26 mm: its com (off the axis)
    // swung round, its axial component the travel
    const th = 3.96;
    const q = (0.002 * th) / (2 * Math.PI);
    const X: [number, number, number] = [0.01 * Math.cos(th), 0.01 * Math.sin(th), 0.1 + q];
    expect(coordinate(nut, X, th)).toBeCloseTo(q, 15);
    expect(bodyCoordinate([nut], 0, { X, angle: [th] })).toBeCloseTo(q, 15);
    expect(coordinateUnit("screw")).toBe(coordinateUnit("slide"));
  });
});

// rung AN.10: every size a symbol is drawn at, named the scene's or the rule's
describe("sizeWords: the read-out's sizes and whose (rung AN.10)", () => {
  it("a size the scene gives is the scene's, one it leaves out the rule's", async () => {
    const { sizeOr, sizeWords, fromWords } = await import("./readout");
    expect(sizeOr(0.08, 0.5)).toEqual({ value: 0.08, from: "scene" });
    // left out, null, or not a size the viewer can draw: the rule's
    for (const left of [null, undefined, 0, -0.01, Number.NaN, Number.POSITIVE_INFINITY]) expect(sizeOr(left, 0.5)).toEqual({ value: 0.5, from: "rule" });
    expect(fromWords("scene")).toBe("the scene's");
    expect(fromWords("rule")).toBe("the rule's");
    expect(
      sizeWords([
        { what: "line", value: "80 mm", from: "scene" },
        { what: "pin", value: "5 mm across", from: "rule" },
      ]),
    ).toBe("drawn at: line 80 mm, the scene's; pin 5 mm across, the rule's");
    expect(sizeWords([])).toBeNull();
  });
});
