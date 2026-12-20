// jointspring.ts (rung X.7, 1.14.0): the joint springs read from the
// server's answer, each one's coil about its joint's axis, its colour's
// scale, and its words.  The spring is the ladder's torsion lid's
// (tests/cases/torsion_lid/scene.json, read from there; the answer's
// shape PROTOCOL.md's `joint_springs`, its `rest` the scene's, its axis
// the lid's hinge axis in its own frame).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import { JOINT_COIL_PITCH_WIRES, coordinateKind, jointCoil, jointCoilLength, jointCoilSize, jointSpringKindWords, jointSpringOfEvent, jointSpringReadout, jointSpringTip, jointSpringWords, jointSpringsOf, momentPeaks, qWords, stiffnessWords, type JointSpringInfo } from "./jointspring";
import { COIL_TURNS, DEFAULT_COIL_SCENE_FRACTION, DEFAULT_SPRING_INDEX, POINTS_PER_TURN, helixRadius, type V3 } from "./spring";
import { setUnits, units } from "./units";

const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "torsion_lid", "scene.json"), "utf8"));
const names: string[] = scene.bodies.map((b: { name: string }) => b.name);
const sp = scene.springs[0];
const lid = scene.bodies[names.indexOf(sp.joint)];
/** The lid's torsion spring as `/api/nodes?joint_springs=1` answers it. */
const answer = {
  cables: [],
  exact: true,
  joint_springs: [{ name: sp.name, body: sp.joint, body_index: names.indexOf(sp.joint), joint: "hinge", axis: lid.axis, point: [0, 0, 0], stiffness: sp.stiffness, damping: sp.damping, rest: sp.rest, travel: null, diameter: null, wire_diameter: null, turns: null, color: null }],
};
const fmt = { force: (n: number): string => `${Number(n.toPrecision(4))} N`, torque: (n: number): string => `${Number(n.toPrecision(4))} N m` };

describe("the answer's joint springs (jointSpringsOf)", () => {
  it("reads each one's body, joint, axis, numbers and looks as given", () => {
    const [js] = jointSpringsOf(answer);
    // rung AN.6: the migration to version 19 dropped the lid's stay (its
    // cord "tie" from Frame to Anchor) and those two fixed bodies, so the
    // lid is body 0, not 2
    expect(js).toEqual({ name: "torsion", body: "Lid", body_index: 0, joint: "hinge", axis: [0, -1, 0], point: [0, 0, 0], stiffness: 0.2, damping: 0.02, rest: 1.2, travel: null, diameter: null, wire_diameter: null, turns: null, color: null });
  });
  it("drops a malformed entry, never draws one half", () => {
    const e = answer.joint_springs[0]!;
    const bad = [{ ...e, joint: "ball" }, { ...e, stiffness: "k" }, { ...e, axis: [0, 1] }, { ...e, rest: null }, null];
    expect(jointSpringsOf({ joint_springs: bad })).toEqual([]);
    expect(jointSpringsOf({})).toEqual([]);
    expect(jointSpringsOf({ joint_springs: [{ ...e, travel: 0.3, turns: 6, color: "#aabbcc" }] })[0]).toMatchObject({ travel: 0.3, turns: 6, color: "#aabbcc" });
  });
});

describe("the coil about the joint's axis (jointCoil)", () => {
  const [js] = jointSpringsOf(answer) as [JointSpringInfo];
  it("is the point spring's coil size (the viewer's rule here), its turns JOINT_COIL_PITCH_WIRES wires apart along the axis, centred on the point", () => {
    const size = jointCoilSize(js, 0.5);
    expect(size.diameter).toBeCloseTo(DEFAULT_COIL_SCENE_FRACTION * 0.5, 15);
    expect(size.wire).toBeCloseTo(size.diameter / DEFAULT_SPRING_INDEX, 15);
    expect(size.turns).toBe(COIL_TURNS);
    const c = jointCoil(js, size);
    const n = c.length / 3;
    expect(n).toBe(COIL_TURNS * POINTS_PER_TURN + 1);
    const r = helixRadius(size);
    const L = jointCoilLength(size);
    expect(L).toBeCloseTo(COIL_TURNS * JOINT_COIL_PITCH_WIRES * size.wire, 15);
    for (let k = 0; k < n; k++) {
      // about the axis (0 -1 0) through the origin: its distance off it the
      // helix's radius, its place along it from -L/2 to L/2
      expect(Math.hypot(c[3 * k]!, c[3 * k + 2]!)).toBeCloseTo(r, 7);
      expect(-c[3 * k + 1]!).toBeCloseTo(-L / 2 + (k / (n - 1)) * L, 7);
    }
  });
  it("takes the scene's sizes where it gives them", () => {
    const size = jointCoilSize({ diameter: 0.012, wire_diameter: 0.001, turns: 5 }, 0.5);
    expect(size).toMatchObject({ diameter: 0.012, wire: 0.001, turns: 5, from: { diameter: "scene", wire: "scene", turns: "scene" } });
    const c = jointCoil({ axis: [0, 0, 2], point: [0.1, 0, 0] }, size);
    expect(c[0]! - 0.1).toBeCloseTo(helixRadius(size), 7);
    expect(c[2]!).toBeCloseTo(-jointCoilLength(size) / 2, 7);
  });
});

describe("the colour's scale (momentPeaks)", () => {
  it("is each spring's largest |moment| over the frames known, 0 where none is", () => {
    expect(momentPeaks(2, [{ moment: [0.1, -0.5] }, undefined, { moment: [-0.3, NaN] }])).toEqual([0.3, 0.5]);
    expect(momentPeaks(1, [])).toEqual([0]);
  });
});

describe("the words", () => {
  const [js] = jointSpringsOf(answer) as [JointSpringInfo];
  const slide: JointSpringInfo = { ...js, name: "return", joint: "slide", stiffness: 500, damping: 0, rest: 0.01, travel: 0.005 };
  it("in its joint's units: N m/rad and degrees on a hinge, N/m and the settings' length on a slide or a screw", () => {
    expect(coordinateKind("hinge")).toBe("hinge");
    expect(coordinateKind("screw")).toBe("slide");
    expect(stiffnessWords(js)).toBe("0.2 N m/rad");
    expect(stiffnessWords(slide)).toBe("500 N/m");
    expect(qWords("hinge", 1.2)).toBe(`68.755 deg`);
    expect(qWords("slide", 0.01)).toBe(`10.000 ${units().length}`);
    expect(jointSpringKindWords(js)).toBe("torsion spring on Lid's hinge");
    expect(jointSpringKindWords(slide)).toBe("spring on Lid's slide");
  });
  it("names its moment and its joint's coordinate under the pointer", () => {
    const t = jointSpringTip(js, -0.0567, 0.9, fmt);
    expect(t.name).toBe("torsion");
    expect(t.lines).toEqual(["torsion spring on Lid's hinge, k 0.2 N m/rad, rest 68.755 deg", "moment -0.0567 N m", "q 51.566 deg, -17.189 deg from its rest"]);
    expect(jointSpringTip(slide, 2.5, null, fmt).lines[1]).toBe("force 2.5 N");
    expect(jointSpringTip(js, null, null, fmt).lines[1]).toBe("k (q - rest) + c dq/dt on its joint");
  });
  it("its row and read-out", () => {
    const w = jointSpringWords(js);
    expect(w.detail).toBe("0.2 N m/rad");
    expect(w.title).toBe("torsion: torsion spring on Lid's hinge, k 0.2 N m/rad, c 0.02 N m s/rad, rest 68.755 deg, drawn as a coil about its axis, coloured by its moment");
    expect(jointSpringWords(slide).title).toContain(`travel ${qWords("slide", 0.005)} either side of its rest`);
    const r = jointSpringReadout(js, { scene: false, moment: 0.1, q: 0.5 }, fmt);
    expect(r.title).toBe("torsion (joint spring)");
    expect(r.lines[0]).toBe("moment: 0.1 N m");
    expect(r.values.map((v) => [v.label, v.value])).toEqual([
      ["moment", 0.1],
      ["q", 0.5],
    ]);
    expect(jointSpringReadout(js, { scene: true, moment: null, q: null }, fmt).lines[0]).toBe("moment: none in a scene alone (open its run to see it)");
  });
  it("finds the joint spring a spring_travel names by its `spring` value", () => {
    expect(jointSpringOfEvent({ spring: "torsion", q: -0.31 }, ["other", "torsion"])).toBe(1);
    expect(jointSpringOfEvent({ spring: "gone" }, ["torsion"])).toBe(-1);
    expect(jointSpringOfEvent(undefined, ["torsion"])).toBe(-1);
  });
  it("in the settings' length", () => {
    const before = units();
    setUnits({ ...before, length: "in" });
    try {
      expect(qWords("screw", 0.0254)).toMatch(/^1\.0+ in$/);
    } finally {
      setUnits(before);
    }
  });
});
