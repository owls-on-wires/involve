// Rung M.4b, serial joints in the viewer: a chained body's coordinate is
// its own on its parent, and the read-out and the Bodies view name the
// parent.  The frames are world poses (PROTOCOL.md), so the parent's
// motion has to be taken off a chained slide's travel.
import { describe, expect, it } from "vitest";
import { bodyCoordinate, coordinate, coordinateMagnitude, kindWords, parentIndex, readout, type JointBody, type Q4, type V3 } from "./readout";

function rotate(q: Q4, v: V3): V3 {
  const [x, y, z, w] = q;
  const cx = y * v[2] - z * v[1];
  const cy = z * v[0] - x * v[2];
  const cz = x * v[1] - y * v[0];
  return [v[0] + 2 * (w * cx + (y * cz - z * cy)), v[1] + 2 * (w * cy + (z * cx - x * cz)), v[2] + 2 * (w * cz + (x * cy - y * cx))];
}
function mul(a: Q4, b: Q4): Q4 {
  const [ax, ay, az, aw] = a;
  const [bx, by, bz, bw] = b;
  return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz];
}
const turn = (axis: V3, th: number): Q4 => [axis[0] * Math.sin(th / 2), axis[1] * Math.sin(th / 2), axis[2] * Math.sin(th / 2), Math.cos(th / 2)];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const scale = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];

// An arm on the world, a hinge about z through its position, its scene
// pose turned and its com off its origin; a carriage sliding on it along
// a tilted axis, its own com off its origin; a tip turning on the carriage.
const arm: JointBody = { name: "Arm", kind: "hinge", axis: [0, 0, 1], position: [0.1, 0.2, 0], quaternion: turn([0, 0, 1], 0.4), com: [0.15, 0.01, 0.02], parent: null };
const carriage: JointBody = { name: "Carriage", kind: "slide", axis: [0.8, 0.6, 0], position: [0.3, 0.25, 0.05], quaternion: turn([1, 0, 0], 0.3), com: [0.01, -0.02, 0.03], parent: "Arm" };
const tip: JointBody = { name: "Tip", kind: "hinge", axis: [0, 1, 0], position: [0.4, 0.3, 0.05], quaternion: [0, 0, 0, 1], com: [0.05, 0, 0], parent: "Carriage" };
const bodies = [arm, carriage, tip];

/** The frame's poses with the arm turned `th` from its scene pose and the
 *  carriage `s` along its axis on it (the tip at its scene pose on the
 *  carriage; its own `angle` is `phi`, which only the angle reads), each
 *  centre of mass in the world. */
function frame(th: number, s: number, phi: number): { X: number[]; Q: number[]; angle: number[] } {
  const r = turn([0, 0, 1], th);
  const carry = (y: V3): V3 => add(arm.position, rotate(r, sub(y, arm.position)));
  const Xa = add(arm.position, rotate(mul(r, arm.quaternion), arm.com!));
  const Xc = carry(add(add(carriage.position, rotate(carriage.quaternion, carriage.com!)), scale([0.8, 0.6, 0], s)));
  const Xt = carry(add(add(tip.position, rotate(tip.quaternion, tip.com!)), scale([0.8, 0.6, 0], s)));
  const Qs = [mul(r, arm.quaternion), mul(r, carriage.quaternion), mul(r, tip.quaternion)];
  return { X: [...Xa, ...Xc, ...Xt], Q: Qs.flat(), angle: [th, 0, phi] };
}

describe("a chained body's coordinate (rung M.4b)", () => {
  it("is a chained slide's travel on its parent, whatever the parent's turn", () => {
    for (const [th, s] of [[0, 0], [0.6, 0.03], [-1.2, 0.08], [2.5, -0.05]] as const) {
      expect(bodyCoordinate(bodies, 1, frame(th, s, 0))).toBeCloseTo(s, 12);
    }
  });
  it("is not the world axis' measure, which counts the parent's turn as travel", () => {
    const f = frame(0.6, 0.03, 0);
    const world = coordinate(carriage, [f.X[3]!, f.X[4]!, f.X[5]!], 0)!;
    expect(Math.abs(world - 0.03)).toBeGreaterThan(0.01);
  });
  it("is a chained hinge's own angle, and a body on the world's as before", () => {
    const f = frame(0.6, 0.03, -0.2);
    expect(bodyCoordinate(bodies, 2, f)).toBe(-0.2);
    expect(bodyCoordinate(bodies, 0, f)).toBe(0.6);
    const lone: JointBody = { ...carriage, name: "Lone", parent: null };
    const X: V3 = [f.X[3]!, f.X[4]!, f.X[5]!];
    expect(bodyCoordinate([lone], 0, { X, angle: [0] })).toBe(coordinate(lone, X, 0));
  });
  it("is null for a chained slide without the frame's rotations", () => {
    const f = frame(0.6, 0.03, 0);
    expect(bodyCoordinate(bodies, 1, { X: f.X, angle: f.angle })).toBeNull();
  });
  it("finds the parent by name, -1 for the world or a name not in the list", () => {
    expect([0, 1, 2].map((i) => parentIndex(bodies, i))).toEqual([-1, 0, 1]);
    expect(parentIndex([{ ...carriage, parent: "Nobody" }], 0)).toBe(-1);
  });
  it("tells rest from motion against the parent's magnitudes too", () => {
    const f = { X: [10, 0, 0, 0.5, 0, 0], angle: [0, 0] };
    expect(coordinateMagnitude([arm, { ...carriage, parent: "Arm" }], 1, f)).toBe(10);
    expect(coordinateMagnitude([arm, { ...carriage, parent: null }], 1, f)).toBe(0.5);
  });
});

describe("the read-out names the parent (rung M.4b)", () => {
  it("says what a chained body is on, in its kind's words and its coordinate's", () => {
    expect(kindWords(tip)).toBe("hinge on Carriage");
    expect(kindWords(arm)).toBe("hinge");
    const r = readout(carriage, 0.03, 0, null, "not loaded yet");
    expect(r.title).toBe("Carriage (slide on Arm)");
    expect(r.lines[0]).toBe("travel on Arm: 30.000 mm");
    expect(readout(tip, -0.2, 0, null, "").lines[0]).toMatch(/^angle on Carriage: -11\.459/);
    expect(readout(arm, 0.6, 0, null, "").lines[0]).toMatch(/^angle: /);
    expect(readout({ ...carriage, parent: null }, 0.03, 0, null, "").lines[0]).toMatch(/^travel from frame 0: /);
  });
});
