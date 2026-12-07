// reaction.ts (rung AA.7, 1.17.0): the joints' reactions as the app reads
// them from /api/turns?reactions=1 (rung AA.6's answer, ui/PROTOCOL.md "The
// joints' reactions"), their size, and the body's hover line (the owner's
// ruling 7 (a): a body hovered names its joint's reaction, force in N and
// moment in N m, at the frame shown).
import { describe, expect, it } from "vitest";
import { decodeReactions, reactionAt, reactionLine, reactionSize, reactionsAsked } from "./reaction";
import { fmtForce, fmtTorque, setUnits, units } from "./units";

/** chain_reactions' bodies and two frames as the server answers them:
 *  Link2's force at frame 0 its weight (mass times gravity), a null where
 *  the file's value was not finite. */
const M2 = 0.05;
const G = 9.81;
const answer = {
  start: 0,
  count: 2,
  reactions: [
    { name: "Frame", force: [[0, 0, -0.2], [0, 0, -0.21]], moment: [[0, 0.06, 0], [0, 0.061, 0]] },
    { name: "Link1", force: [[3, -4, 0], [null, 0, 0]], moment: [[0, -0.012, 0.005], [0, 0, 0]] },
    { name: "Link2", force: [[0, 0, M2 * G], [0, 0, 0.5]], moment: [[0, -0.024525, 0], [0, -0.025, 0]] },
  ],
};

describe("decodeReactions (AA.6's answer)", () => {
  it("reads the names in the series' order and a frame each, a null as NaN", () => {
    const d = decodeReactions(answer)!;
    expect(d.names).toEqual(["Frame", "Link1", "Link2"]);
    expect(d.frames.length).toBe(answer.count);
    expect(d.frames[0]!.force[2]).toEqual([0, 0, M2 * G]);
    expect(d.frames[1]!.moment[0]).toEqual([0, 0.061, 0]);
    expect(Number.isNaN(d.frames[1]!.force[1]![0])).toBe(true);
  });
  it("a run that wrote none ([]): no names, and the frames empty", () => {
    const d = decodeReactions({ start: 0, count: 3, reactions: [] })!;
    expect(d.names).toEqual([]);
    expect(d.frames.every((f) => f.force.length === 0 && f.moment.length === 0)).toBe(true);
  });
  it("an answer without the list (a server before AA.6, or not asked): null", () => {
    expect(decodeReactions({ start: 0, count: 1 })).toBeNull();
    expect(decodeReactions(null)).toBeNull();
    expect(decodeReactions({ reactions: "no" })).toBeNull();
  });
  it("a vector of the wrong length is not known, never a zero", () => {
    const d = decodeReactions({ count: 1, reactions: [{ name: "A", force: [[1, 2]], moment: [[0, 0, 0]] }] })!;
    expect(d.frames[0]!.force[0]!.every(Number.isNaN)).toBe(true);
  });
});

describe("reactionSize and reactionAt", () => {
  it("the size is the world vector's length", () => {
    expect(reactionSize([3, -4, 0])).toBe(5);
    expect(reactionSize([0, 0, M2 * G])).toBe(M2 * G);
    expect(Number.isNaN(reactionSize(undefined))).toBe(true);
    expect(Number.isNaN(reactionSize([1, 2]))).toBe(true);
  });
  it("a body's reaction at a frame by its name in the series; null where the series does not name it", () => {
    const d = decodeReactions(answer)!;
    expect(reactionAt(d.names, "Link1", d.frames[0])).toEqual({ force: 5, moment: Math.hypot(0, -0.012, 0.005) });
    expect(reactionAt(d.names, "Link2", d.frames[0])!.force).toBe(M2 * G);
    expect(reactionAt(d.names, "Gone", d.frames[0])).toBeNull();
    expect(reactionAt(null, "Link1", d.frames[0])).toBeNull();
    expect(reactionAt(d.names, "Link1", undefined)).toBeNull();
    // the force not known at frame 1, the moment known: said with a dash
    const at = reactionAt(d.names, "Link1", d.frames[1])!;
    expect(Number.isNaN(at.force)).toBe(true);
    expect(at.moment).toBe(0);
  });
});

describe("reactionLine: the body's hover (question 7 (a))", () => {
  const fmt = { force: (n: number) => fmtForce(n), torque: (nm: number) => fmtTorque(nm) };
  it("names its joint's reaction, force in N and moment in N m, in the settings' units", () => {
    const was = units();
    try {
      setUnits({ ...was, force: "N", forceDigits: 1 });
      expect(reactionLine({ force: 5, moment: 0.25 }, fmt)).toBe("its joint's reaction: force 5.000 N, moment 0.2500 N m");
      expect(reactionLine({ force: M2 * G, moment: 0.024525 }, fmt)).toBe(`its joint's reaction: force ${(M2 * G).toPrecision(4)} N, moment 0.02453 N m`);
      setUnits({ ...was, force: "lbf" });
      expect(reactionLine({ force: 5, moment: 0.25 }, fmt)).toMatch(/^its joint's reaction: force [0-9.]+ lbf, moment [0-9.]+ lbf in$/);
    } finally {
      setUnits(was);
    }
  });
  it("a size under a millionth of its size in the run reads 0 (the solver's residue), a size over it as it is", () => {
    const was = units();
    try {
      setUnits({ ...was, force: "N" });
      // the ladder's chain at frame 20: its moment across the hinge residue
      const scale = { force: 0.5, moment: 0.5 * 0.3 };
      expect(reactionLine({ force: 0.491, moment: 4.54e-9 }, fmt, scale)).toBe("its joint's reaction: force 0.491 N, moment 0 N m");
      expect(reactionLine({ force: 0.491, moment: 0.0245 }, fmt, scale)).toBe("its joint's reaction: force 0.491 N, moment 0.0245 N m");
      // no scale (a run whose sizes are not known yet): nothing quieted
      expect(reactionLine({ force: 0.491, moment: 4.54e-9 }, fmt)).toBe("its joint's reaction: force 0.491 N, moment 4.54e-9 N m");
    } finally {
      setUnits(was);
    }
  });
  it("a size not known is a dash; a body the series does not name, nothing", () => {
    expect(reactionLine({ force: NaN, moment: 0 }, fmt)).toMatch(/^its joint's reaction: force -, moment 0 /);
    expect(reactionLine(null, fmt)).toBe("");
  });
});

describe("reactionsAsked: which runs' store asks for them", () => {
  it("a run whose tendon.npz is read already, or one with a chain; not a run with neither", () => {
    expect(reactionsAsked(true, [{ parent: null }])).toBe(true);
    expect(reactionsAsked(false, [{ parent: null }, { parent: "Link1" }])).toBe(true);
    expect(reactionsAsked(false, [{ parent: null }, {}])).toBe(false);
    expect(reactionsAsked(false, [])).toBe(false);
  });
});
