// law.ts (rung Z.7, 1.16.0): the laws read from the server's answers, each
// one's profile as the view lays it (a polar curve about body_a's axis,
// its periodic copies turned back by the period, along the axis for a
// slide), its follower's point, its state and colour's share from the
// run's series, its words, and the surfaces it shares with its peer, the
// contact: the event's mark and selection (eventmark.ts, selection.ts),
// the card's line (info.ts), the view's memory, the read-out's comparison.
// The laws are the ladder's (tests/cases/cam_lift and ratchet_clicks,
// read from there); their profiles are built here from the closed form the
// server's answer is held to (crates/viewer/tests/laws.rs,
// `the_cams_profile_is_its_polar_plot_in_the_cams_frame`: the follower's
// point at angle -q_a about the cam's axis, at R + f(q_a) from it).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import {
  LAW_GAP_HOLD,
  LAW_POINT_MIN_PX,
  LAW_POINT_SCENE_FRACTION,
  LAW_POINTS_MAX,
  LAW_SLIDE_REPEAT,
  bodyLaws,
  coordWords,
  decodeLaws,
  followerPoint,
  forcePeaks,
  forceShare,
  isOpen,
  lawAt,
  lawOfEvent,
  lawReadout,
  lawTip,
  lawWords,
  lawsOf,
  profileCopies,
  profileLines,
  stateWords,
  turnAbout,
  type LawInfo,
} from "./law";
import { eventMark, markWords } from "./eventmark";
import { eventSelection, plotDefault, selectionQuantities } from "./selection";
import { lawsLine } from "./info";
import { readMemory, writeMemory } from "./viewmemory";
import { compareLines, elementCompareLines } from "./compare";
import { fmtDrive, readout, type JointBody } from "./readout";
import { eventLine, eventValues } from "./events";
import { POPUP_KINDS } from "./popup";
import { setUnits, STANDARD_UNITS } from "./units";
import type { V3 } from "./spring";

const ladder = (c: string) => JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", c, "scene.json"), "utf8"));
const cam = ladder("cam_lift");
const ratchet = ladder("ratchet_clicks");
const camLaw = cam.laws[0];
const pawlLaw = ratchet.laws[0];
const idx = (scene: { bodies: { name: string }[] }, n: string): number => scene.bodies.findIndex((b) => b.name === n);

/** The table read linearly between its rows (the cam's is a spline; the
 *  profile's points here are at its rows, where the two agree). */
const rows = (law: { profile: [number, number][] }): [number, number][] => law.profile;

/** A radial follower's pitch point at q, in the cam's frame (the axis y,
 *  the follower along z at R + f): the follower's world point (0, 0, r)
 *  seen from a frame turned by q about y, cos and sin written out (not
 *  through turnAbout, the function under test). */
const camPoint = (q: number, r: number): V3 => [-r * Math.sin(q), 0, r * Math.cos(q)];
const R_CAM: number = cam.bodies[idx(cam, "Follower")].position[2];

/** The cam's answer as `/api/nodes?laws=1` gives it (PROTOCOL.md `laws`),
 *  its profile the closed form at the table's rows. */
const camAnswer = {
  cables: [],
  exact: true,
  laws: [
    {
      name: camLaw.name,
      body_a: camLaw.body_a,
      body_a_index: idx(cam, camLaw.body_a),
      body_b: camLaw.body_b,
      body_b_index: idx(cam, camLaw.body_b),
      axis: [0, 1, 0],
      axis_point: [0, 0, 0],
      sense: camLaw.sense,
      interp: camLaw.interp,
      period: null,
      point: camLaw.point,
      mu: 0,
      profile: rows(camLaw).map(([q, f]) => camPoint(q, R_CAM + f)),
    },
  ],
};

/** The ratchet's tooth: the pawl's tip (R_TIP from its pivot) at the
 *  pawl's angle f(q) about its own pivot, seen in the wheel's frame
 *  turned by q about the wheel's axis (-y in this sketch): a curve that
 *  closes over the period (its last point the first turned by -P about the
 *  axis), Z.6's property, by construction here. */
const P: number = pawlLaw.period;
const AXIS: V3 = [0, -1, 0];
const PIVOT: V3 = [0.05, 0, 0];
const R_TIP = 0.03;
const tip = (q: number, f: number): V3 => {
  // the pawl's tip about its pivot (in the world), then the wheel's frame
  const w: V3 = [PIVOT[0] - R_TIP * Math.cos(f), 0, PIVOT[2] + R_TIP * Math.sin(f)];
  // turned by -q about -y: x' = x cos q - z sin q... written out
  return [w[0] * Math.cos(q) + w[2] * Math.sin(q), 0, -w[0] * Math.sin(q) + w[2] * Math.cos(q)];
};
const pawlAnswer = {
  cables: [],
  laws: [
    {
      name: pawlLaw.name,
      body_a: pawlLaw.body_a,
      body_a_index: idx(ratchet, pawlLaw.body_a),
      body_b: pawlLaw.body_b,
      body_b_index: idx(ratchet, pawlLaw.body_b),
      axis: AXIS,
      axis_point: [0, 0, 0],
      sense: pawlLaw.sense,
      interp: "linear",
      period: P,
      point: pawlLaw.point,
      mu: 0.2,
      profile: rows(pawlLaw).map(([q, f]) => tip(q, f)),
    },
  ],
};

const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

describe("lawsOf reads /api/nodes?laws=1", () => {
  it("keeps each law with its bodies, axis, sense, period, point, mu and profile", () => {
    const [l] = lawsOf(camAnswer);
    expect(l).toBeDefined();
    expect(l!.name).toBe(camLaw.name);
    expect([l!.body_a, l!.body_b]).toEqual([camLaw.body_a, camLaw.body_b]);
    expect([l!.body_a_index, l!.body_b_index]).toEqual([idx(cam, "Cam"), idx(cam, "Follower")]);
    expect(l!.axis).toEqual([0, 1, 0]);
    expect(l!.period).toBeNull();
    expect(l!.profile).toHaveLength(camLaw.profile.length);
    const [p] = lawsOf(pawlAnswer);
    expect(p!.period).toBe(P);
    expect(p!.point).toEqual(pawlLaw.point);
    expect(p!.mu).toBe(0.2);
  });
  it("drops a malformed entry, nulls a profile not of its kind, reads none from a server before Z.6", () => {
    expect(lawsOf({ cables: [] })).toEqual([]);
    expect(lawsOf(null)).toEqual([]);
    expect(lawsOf({ laws: [{ name: 1 }, null, { name: "x", body_a: "A" }] })).toEqual([]);
    const bad = lawsOf({ laws: [{ ...camAnswer.laws[0], profile: [[0, 0, "x"]], axis: [0, 0, 0], period: 0 }] })[0]!;
    expect(bad.profile).toBeNull();
    // an axis of no length is none (the drawn period alone, unturned)
    expect(bad.axis).toBeNull();
    expect(bad.period).toBeNull();
    expect(lawsOf({ laws: [{ ...camAnswer.laws[0], profile: null }] })[0]!.profile).toBeNull();
    expect(profileLines(bad, false)).toEqual([]);
  });
});

describe("the profile, a polar curve about body_a's axis (profileLines)", () => {
  it("draws the cam's table as its polar plot: each point R + f from the axis at angle -q", () => {
    const [l] = lawsOf(camAnswer);
    const lines = profileLines(l!, false);
    // no period: the server's polyline alone
    expect(lines).toHaveLength(1);
    rows(camLaw).forEach(([q, f], j) => {
      const p = lines[0]![j]!;
      // its distance from the axis (y) and its angle in the plane normal
      // to it, measured from z toward -x (the cam turned by q under the
      // follower)
      expect(Math.hypot(p[0], p[2])).toBeCloseTo(R_CAM + f, 14);
      expect(p[1]).toBe(0);
      const angle = Math.atan2(-p[0], p[2]);
      expect(angle).toBeCloseTo(q, 12);
    });
  });

  it("repeats a ratchet's tooth by -period about its axis, closing the wheel with whole teeth", () => {
    const [l] = lawsOf(pawlAnswer);
    const n = Math.round((2 * Math.PI) / P);
    expect(profileCopies(P, false, l!.profile!.length)).toHaveLength(n);
    const lines = profileLines(l!, false);
    expect(lines).toHaveLength(n);
    // each copy is the drawn tooth turned back by k periods: its distance
    // from the axis the drawn tooth's point's, point for point
    lines.forEach((line, k) => {
      line.forEach((p, j) => {
        const d = l!.profile![j]!;
        expect(Math.hypot(p[0], p[2])).toBeCloseTo(Math.hypot(d[0], d[2]), 14);
        expect(dist(p, turnAbout(d, [0, 0, 0], AXIS, -k * P))).toBeLessThan(1e-15);
      });
    });
    // the teeth join: each copy starts where the one before ends, and the
    // last ends where the first starts (the wheel closed), to 1e-12 m
    for (let k = 1; k <= n; k++) {
      const prev = lines[k - 1]!;
      const next = lines[k % n]!;
      expect(dist(prev[prev.length - 1]!, next[0]!)).toBeLessThan(1e-12);
    }
    // turned the other way (+period), the teeth do not join: the sign is
    // the polar plot's (Z.6's verifier, note 1)
    const wrong = turnAbout(l!.profile![0]!, [0, 0, 0], AXIS, P);
    expect(dist(lines[0]![lines[0]!.length - 1]!, wrong)).toBeGreaterThan(1e-3);
  });

  it("counts the copies: whole teeth, a partial turn, a slide, the cap", () => {
    expect(profileCopies(null, false, 10)).toEqual([0]);
    expect(profileCopies((2 * Math.PI) / 12, false, 10)).toHaveLength(12);
    // 2 pi / P a little over 4: five copies, the last overlapping the first
    expect(profileCopies(1.5, false, 10)).toHaveLength(5);
    // a slide: LAW_SLIDE_REPEAT periods either side of the drawn one
    const s = profileCopies(0.01, true, 10);
    expect(s).toHaveLength(1 + 2 * LAW_SLIDE_REPEAT);
    expect(s[0]).toBe(0);
    expect(Math.min(...s)).toBeCloseTo(-LAW_SLIDE_REPEAT * 0.01, 15);
    // the cap: no more copies than LAW_POINTS_MAX points
    const fine = profileCopies((2 * Math.PI) / 1e6, false, 100);
    expect(fine.length * 100).toBeLessThanOrEqual(LAW_POINTS_MAX);
    expect(fine.length).toBe(Math.floor(LAW_POINTS_MAX / 100));
  });

  it("moves a rack's copies along its axis by -period", () => {
    const rack: Pick<LawInfo, "profile" | "period" | "axis" | "axis_point"> = { profile: [[0, 0, 0], [0.004, 0.001, 0], [0.005, 0, 0]], period: 0.005, axis: [1, 0, 0], axis_point: [0, 0, 0] };
    const lines = profileLines(rack, true);
    expect(lines).toHaveLength(1 + 2 * LAW_SLIDE_REPEAT);
    expect(lines[1]![0]).toEqual([-0.005, 0, 0]);
    expect(lines[2]![0]).toEqual([0.005, 0, 0]);
    // the tooth one period back ends where the drawn one starts
    expect(dist(lines[1]![2]!, lines[0]![0]!)).toBeLessThan(1e-15);
  });

  it("turns with body_a: placed by a hinge's pose each frame, a polar curve about its axis at every angle; travels with a slide's", () => {
    const [l] = lawsOf(camAnswer);
    const lines = profileLines(l!, false);
    // the cam turned by q about y (its joint), the follower slid up by s:
    // a body's pose as the frames give it (X, a unit quaternion, its com)
    const turned = (q: number) => ({ X: [0, 0, 0] as V3, Q: [0, Math.sin(q / 2), 0, Math.cos(q / 2)] as [number, number, number, number], com: [0, 0, 0] as V3 });
    const slid = (s: number) => ({ X: [0, 0, R_CAM + s] as V3, Q: [0, 0, 0, 1] as [number, number, number, number], com: [0, 0, 0] as V3 });
    for (const q of [0, 0.3, 1.2, -2.5]) {
      const at = lawAt(lines, l!, turned(q), slid(0.004))!;
      rows(camLaw).forEach(([qa, f], j) => {
        const p = at.lines[0]![j]!;
        // the same distance from the axis at every angle, turned by q
        expect(Math.hypot(p[0], p[2])).toBeCloseTo(R_CAM + f, 14);
        // turned by q: its angle qa - q (wrapped), the polar plot's sign
        const d = Math.atan2(-p[0], p[2]) - (qa - q);
        expect(Math.atan2(Math.sin(d), Math.cos(d))).toBeCloseTo(0, 12);
      });
      // the follower's point where its own pose puts it
      expect(dist(at.point, [0, 0, R_CAM + 0.004])).toBeLessThan(1e-15);
    }
    // where the follower's point is on the drawn curve: the cam turned by
    // q puts the table's row at q_a = q under the follower, at its radius
    const q = rows(camLaw)[4]![0];
    const at = lawAt(lines, l!, turned(q), slid(rows(camLaw)[4]![1]))!;
    expect(dist(at.point, at.lines[0]![4]!)).toBeLessThan(1e-15);
    // a slide's profile travels with it, unturned
    const rack = lawAt([[[0, 0, 0], [0.01, 0, 0]]], { point: null }, { X: [0.25, 0, 0], Q: [0, 0, 0, 1], com: [0, 0, 0] }, slid(0))!;
    expect(rack.lines[0]).toEqual([[0.25, 0, 0], [0.26, 0, 0]]);
    // no pose for either body: not placed
    expect(lawAt(lines, l!, null, slid(0))).toBeNull();
    expect(lawAt(lines, l!, turned(0), null)).toBeNull();
  });

  it("puts the follower's point at its point on body_b, its origin where it gives none", () => {
    expect(followerPoint({ point: [0.03, 0, 0] })).toEqual([0.03, 0, 0]);
    expect(followerPoint({ point: null })).toEqual([0, 0, 0]);
  });
});

describe("the series (decodeLaws), the state and the colour's share", () => {
  it("decodes /api/turns?laws=1 a frame each, nulls as NaN, none from an answer without it", () => {
    const d = decodeLaws({ count: 2, laws: [{ name: "pawl", force: [1.5, null], gap: [0, 0.01], friction: [0.3, 0], q_a: [0.1, 0.2] }] });
    expect(d!.names).toEqual(["pawl"]);
    expect(d!.frames).toHaveLength(2);
    expect(d!.frames[0]).toEqual({ force: [1.5], gap: [0], friction: [0.3], qa: [0.1] });
    expect(Number.isNaN(d!.frames[1]!.force[0])).toBe(true);
    expect(decodeLaws({ count: 2 })).toBeNull();
    expect(decodeLaws({ count: 0, laws: [] })).toEqual({ names: [], frames: [] });
  });
  it("is open past GAP_HOLD alone: riding at 0 or within it is closed", () => {
    expect(isOpen(0)).toBe(false);
    expect(isOpen(LAW_GAP_HOLD)).toBe(false);
    expect(isOpen(2 * LAW_GAP_HOLD)).toBe(true);
    expect(isOpen(NaN)).toBe(false);
    expect(stateWords(0.002)).toBe("open");
    expect(stateWords(0)).toBe("closed");
    expect(stateWords(null)).toBe("-");
  });
  it("scales its colour by |force| over the largest loaded", () => {
    expect(forcePeaks(2, [{ force: [1, -3] }, undefined, { force: [-2, NaN] }])).toEqual([2, 3]);
    expect(forceShare(-1.5, 3)).toBe(0.5);
    expect(forceShare(5, 3)).toBe(1);
    expect(forceShare(1, 0)).toBe(0);
    expect(forceShare(null, 3)).toBeNull();
  });
});

// The verifier's pattern of Y.8 (note 3): the open threshold is
// crates/geom's GAP_HOLD, read from the Rust source.
describe("the open threshold is crates/geom's GAP_HOLD", () => {
  it("equals the constant in crates/geom/src/consts.rs", () => {
    const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "geom", "src", "consts.rs"), "utf8");
    const m = /pub const GAP_HOLD: f64 = ([0-9.eE+-]+);/.exec(src);
    expect(m).not.toBeNull();
    expect(LAW_GAP_HOLD).toBe(Number(m![1]));
  });
});

describe("the words: hovered with its force and state, its row, its read-out", () => {
  setUnits(STANDARD_UNITS);
  const fmt = { force: (n: number) => `${n} N`, torque: (n: number) => `${n} N m` };
  const [camL] = lawsOf(camAnswer);
  const [pawl] = lawsOf(pawlAnswer);
  it("names it under the pointer with its force and its state, open or closed", () => {
    const closed = lawTip(camL!, { force: 2.5, gap: 0, friction: 0, qa: 0.5 }, { slideA: false, slideB: true }, fmt);
    expect(closed.name).toBe(camLaw.name);
    expect(closed.lines[0]).toBe("Follower >= f(Cam), spline");
    expect(closed.lines[2]).toMatch(/^closed: force 2\.5 N, gap 0(\.0+)? mm$/);
    const open = lawTip(camL!, { force: 0, gap: 0.0015, friction: 0, qa: 0.5 }, { slideA: false, slideB: true }, fmt);
    expect(open.lines[2]).toMatch(/^open: force 0 N, gap 1\.50* mm$/);
    // a hinge body_b: its force a moment, its gap an angle
    const p = lawTip(pawl!, { force: 0.04, gap: 0, friction: 0.3, qa: 0.1 }, { slideA: false, slideB: false }, fmt);
    expect(p.lines[0]).toMatch(/^Pawl >= f\(Wheel\), linear, period 30(\.0+)? deg$/);
    expect(p.lines[1]).toBe("mu 0.2");
    expect(p.lines[2]).toMatch(/^closed: force 0\.04 N m, gap 0(\.0+)? deg$/);
    expect(p.lines[3]).toMatch(/^friction 0.3 N, Wheel at 5.7\d* deg in its table$/);
    // a scene alone: what it holds
    expect(lawTip(pawl!, { force: null, gap: null, friction: null, qa: null }, { slideA: false, slideB: false }, fmt).lines).toHaveLength(3);
  });
  it("its row says its sense and how it is drawn", () => {
    const w = lawWords(pawl!, { slideA: false, slideB: false });
    expect(w.detail).toBe(">= f(Wheel)");
    expect(w.title).toContain("drawn as its profile on Wheel, turning with it");
  });
  it("is read out and compared as an element with its force, gap and friction", () => {
    const now = lawReadout(pawl!, { scene: false, force: 0.04, gap: 0, friction: 0.3, qa: 0.1 }, { slideA: false, slideB: false }, fmt);
    expect(now.title).toBe("pawl (law)");
    expect(now.lines[0]).toBe("force: 0.04 N m, closed");
    expect(now.values.map((v) => v.label)).toEqual(["force", "gap", "friction"]);
    const pinned = lawReadout(pawl!, { scene: false, force: 0.01, gap: 0, friction: 0.1, qa: 0.1 }, { slideA: false, slideB: false }, fmt);
    const lines = elementCompareLines(now, pinned, "frame 3");
    expect(lines.join("\n")).toContain("force");
    expect(lawReadout(pawl!, { scene: true, force: null, gap: null, friction: null, qa: null }, { slideA: false, slideB: false }, fmt).lines[0]).toBe("force: none in a scene alone (open its run to see it)");
    expect(POPUP_KINDS).toContain("law");
  });
});

describe("its events, selection, plot, card line and memory (the contact's peer surfaces)", () => {
  const ev = { t: 0.5, kind: "law_close", where: "Pawl", values: { law: "pawl", q_a: 0.6, tooth: 1 } };
  it("an event naming the law marks its follower's point and selects it", () => {
    expect(lawOfEvent(ev.values, ["pawl"])).toBe(0);
    expect(lawOfEvent({ spring: "pawl" }, ["pawl"])).toBe(-1);
    const m = eventMark(ev as never, { bodies: ["Frame", "Anchor", "Wheel", "Pawl"], cables: [], starts: [], nodes: [], laws: ["pawl"] });
    expect(m).toEqual({ body: null, cable: null, segment: null, node: null, point: null, law: 0 });
    expect(markWords(m!, [], [], [], [], [], [], ["pawl"])).toBe("marked in the view: pawl, at its follower's point");
    expect(eventSelection(ev as never, m, [], [], [], [], [], ["pawl"])).toEqual({ kind: "law", index: 0 });
    // another kind's event is not the law's
    expect(eventMark({ ...ev, kind: "spring_travel" } as never, { bodies: [], cables: [], starts: [], nodes: [], laws: ["pawl"] })?.law).toBeUndefined();
  });
  it("selected, its force plotted by default and its three in the read-out table", () => {
    const at = () => ({ index: 0, linear: false });
    const none = () => null;
    expect(plotDefault({ kind: "law", index: 0 }, none, none, none, none, none, at)).toEqual({ kind: "law_force", law: 0, linear: false });
    expect(selectionQuantities({ kind: "law", index: 0 }, none, () => [], () => [], none, none, none, none, at)).toEqual(["law_force:0", "law_gap:0", "law_friction:0"]);
    expect(plotDefault({ kind: "law", index: 0 }, none, none, none, none, none, none)).toBeNull();
  });
  it("counts on the card, with how many are shown", () => {
    expect(lawsLine(0, 0)).toBe("");
    expect(lawsLine(1, 1)).toBe("Laws: 1");
    expect(lawsLine(2, 1)).toBe("Laws: 2 (1 of 2 shown)");
  });
  it("is kept hidden by name in the view's memory", () => {
    const m = { run: "r", hiddenBodies: [], hiddenCables: [], hiddenSprings: [], camera: null, orthographic: false, hiddenLaws: ["pawl"] };
    const back = readMemory(writeMemory(m as never), "r");
    expect(back?.hiddenLaws).toEqual(["pawl"]);
    expect(readMemory(writeMemory({ ...m, hiddenLaws: [3] } as never), "r")).toBeNull();
  });
});

// The Z.7 verifier's defect 2: a law, `q_b >= f(q_a)`, is a stop on
// body_b's coordinate, so it is read and compared in its bodies' read-out
// as its peer the contact is (contact.test.ts "compared as the stop is"):
// its force after the stops and contacts, in body_b's unit, and on
// body_a's read-out said to be the one on body_b.
describe("read and compared in its bodies' read-out, as a stop is", () => {
  setUnits(STANDARD_UNITS);
  const [pawl] = lawsOf(pawlAnswer);
  const hinge = { slideA: false, slideB: false };
  const pose = { axis: [0, -1, 0] as V3, position: [0, 0, 0] as V3, quaternion: [0, 0, 0, 1] as [number, number, number, number], com: [0, 0, 0] as V3 };
  const wheel: JointBody = { name: "Wheel", kind: "driven", ...pose };
  const pawlBody: JointBody = { name: "Pawl", kind: "hinge", ...pose };
  it("lists each law on either of its bodies with its force at the frame, body_b named on body_a's", () => {
    expect(bodyLaws("Pawl", [pawl!], () => 0, () => hinge, { force: [0.04] })).toEqual([{ name: "pawl", force: 0.04, slideB: false, on: null }]);
    expect(bodyLaws("Wheel", [pawl!], () => 0, () => hinge, { force: [0.04] })).toEqual([{ name: "pawl", force: 0.04, slideB: false, on: "Pawl" }]);
    expect(bodyLaws("Frame", [pawl!], () => 0, () => hinge, { force: [0.04] })).toEqual([]);
    // not in the series yet, or the frame not loaded: not a number
    expect(bodyLaws("Pawl", [pawl!], () => -1, () => hinge, { force: [0.04] })[0]!.force).toBeNaN();
    expect(bodyLaws("Pawl", [pawl!], () => 0, () => hinge, undefined)[0]!.force).toBeNaN();
  });
  it("reads its force after the stops in body_b's unit, and compares it as a stop's", () => {
    const stops = (f: number) => ({ drive: null, driven: false, stops: [{ name: "end", force: f }] });
    const lawAt = (f: number, body: string) => bodyLaws(body, [pawl!], () => 0, () => hinge, { force: [f] });
    const now = readout(pawlBody, 0, 0, stops(1), "", false, {}, [], lawAt(0.04, "Pawl"));
    // a hinge body_b: the force a moment (fmtDrive's N m)
    expect(now.lines.slice(-1)).toEqual([`law pawl: ${fmtDrive("hinge", 0.04)}`]);
    expect(now.lines.at(-1)).toMatch(/ m?N m$/);
    const then = readout(pawlBody, 0, 0, stops(0), "", false, {}, [], lawAt(0.01, "Pawl"));
    const both = (a: number, b: number): string => `${fmtDrive("hinge", a)} now, ${fmtDrive("hinge", b)} pinned, difference +${fmtDrive("hinge", a - b)}`;
    expect(compareLines(pawlBody, now, then, "frame 0").slice(-1)).toEqual([`law pawl: ${both(0.04, 0.01)}`]);
    // on body_a, the force said to be on body_b's coordinate
    const w = readout(wheel, 0, 0, stops(1), "", false, {}, [], lawAt(0.04, "Wheel"));
    expect(w.lines.at(-1)).toBe(`law pawl: ${fmtDrive("hinge", 0.04)} on Pawl`);
    const wt = readout(wheel, 0, 0, stops(0), "", false, {}, [], lawAt(0.01, "Wheel"));
    expect(compareLines(wheel, w, wt, "frame 0").at(-1)).toBe(`law pawl: ${both(0.04, 0.01)} on Pawl`);
    // a slide body_b (the cam's follower): newtons
    const [camL] = lawsOf(camAnswer);
    const f = bodyLaws("Follower", [camL!], () => 0, () => ({ slideA: false, slideB: true }), { force: [2.5] });
    expect(readout({ name: "Follower", kind: "slide", ...pose }, 0, 0, null, "", false, {}, [], f).lines.at(-1)).toBe(`law profile: ${fmtDrive("slide", 2.5)}`);
    // a frame not read: "-"; a scene alone reads none
    expect(readout(pawlBody, 0, 0, stops(1), "", false, {}, [], lawAt(NaN, "Pawl")).lines.at(-1)).toBe("law pawl: -");
    expect(readout(pawlBody, null, null, null, "", true, {}, [], lawAt(0.04, "Pawl")).laws).toEqual([]);
  });
});

// The Z.7 verifier's defect 1: a law's event values in their bodies'
// units, as the contact's are in the settings' (events.ts KIND_UNITS):
// law_open's and law_close's q_a in body_a's, law_past's gap in body_b's.
describe("its events' values in their bodies' units", () => {
  setUnits(STANDARD_UNITS);
  const hinge = { slideA: false, slideB: false };
  it("reads q_a and a gap as the read-out reads its bodies' coordinates", () => {
    const close = { kind: "law_close", where: "Pawl", law: hinge };
    expect(eventValues({ law: "pawl", q_a: 0.59062, tooth: 1 }, close)).toBe(`law pawl, q_a ${coordWords(false, 0.59062)}, tooth 1`);
    expect(coordWords(false, 0.59062)).toMatch(/^33\.8\d* deg$/);
    expect(eventValues({ law: "pawl", q_a: 0.59062 }, { ...close, kind: "law_open" })).toBe(`law pawl, q_a ${coordWords(false, 0.59062)}`);
    // a hinged pawl's gap in degrees, never a length
    const past = eventValues({ law: "pawl", gap: -0.0012 }, { kind: "law_past", where: "Pawl", law: hinge });
    expect(past).toBe(`law pawl, gap ${coordWords(false, -0.0012)}`);
    expect(past).not.toMatch(/mm/);
    // a slide follower's gap a length, a slide body_a's q_a a length
    expect(eventValues({ law: "profile", gap: -0.0012 }, { kind: "law_past", where: "Follower", law: { slideA: false, slideB: true } })).toBe(`law profile, gap ${coordWords(true, -0.0012)}`);
    expect(coordWords(true, -0.0012)).toMatch(/ mm$/);
    expect(eventValues({ law: "rack", q_a: 0.01 }, { kind: "law_close", where: "Pawl", law: { slideA: true, slideB: false } })).toBe(`law rack, q_a ${coordWords(true, 0.01)}`);
    // the law not known: the number as written, no unit, not a length's
    expect(eventValues({ law: "x", gap: -0.0012 }, { kind: "law_past", where: "Pawl", law: null })).toBe("law x, gap -0.0012000");
    // another kind's gap reads as it did (a stop's, a length)
    expect(eventValues({ stop: "s", gap: -0.001 }, { kind: "joint_past_stop", where: "Pawl" })).toMatch(/gap -1\.00 mm$/);
    expect(eventLine("0.5 s", { ...close, values: { law: "pawl", q_a: 0.59062, tooth: 1 } })).toBe(`0.5 s  law_close  Pawl: law pawl, q_a ${coordWords(false, 0.59062)}, tooth 1`);
  });
});

// The viewer's guide (ui/README.md, copied to docs/viewer.md) gives the
// follower's mark's sizes and the slide's repeat in words: held to the
// constants they come from, so a change to one fails here (a number on a
// docs page comes from the code).
describe("the guide's words for the law's drawing", () => {
  const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  it("names the follower's mark's size, its least size on screen and a rack's repeat as the code has them", () => {
    const pct = (f: number): string => `${Number((f * 100).toPrecision(3))} %`;
    expect(text).toContain(`round mark ${pct(LAW_POINT_SCENE_FRACTION)} of the scene's size in radius, never under ${LAW_POINT_MIN_PX} px on screen`);
    const words = ["", "one period", "two periods", "three periods"];
    expect(text).toContain(`along the axis, ${words[LAW_SLIDE_REPEAT]} either side, for a slide`);
  });
});

// rung AN.10: a law's follower mark is its `size` across (the scene of every
// size as this server answers it: src/fixtures/sizes.json)
describe("a law's mark size from the scene (rung AN.10)", () => {
  const answer = JSON.parse(fs.readFileSync(path.resolve(__dirname, "fixtures", "sizes.json"), "utf8"));
  const lift = lawsOf(answer).find((l) => l.name === "lift")!;
  const mm = (m: number): string => `${Number((m * 1000).toFixed(3))} mm`;

  it("draws the follower's mark the scene's size across, the rule's without it, and says whose", async () => {
    const { lawMarkSize, lawSizeWords } = await import("./law");
    expect(lift.sizes).toEqual({ size: 0.008 });
    expect(lawMarkSize(lift, 0.5)).toEqual({ value: 0.008, from: "scene" });
    // the rule's: LAW_POINT_SCENE_FRACTION of the scene in radius, as before
    expect(lawMarkSize({ sizes: undefined }, 0.5)).toEqual({ value: 2 * LAW_POINT_SCENE_FRACTION * 0.5, from: "rule" });
    expect(lawSizeWords(lift, 0.5, mm)).toBe("drawn at: follower's mark 8 mm across, the scene's");
    const words = lawSizeWords({ sizes: undefined }, 0.5, mm)!;
    expect(words).toBe(`drawn at: follower's mark ${mm(2 * LAW_POINT_SCENE_FRACTION * 0.5)} across, the rule's`);
    const kinds = { slideA: false, slideB: true };
    const fmt = { force: (n: number) => `${n} N`, torque: (n: number) => `${n} N m` };
    const r = { force: null, gap: null, friction: null, qa: null };
    expect(lawTip(lift, r, kinds, fmt, words).lines.at(-1)).toBe(words);
    expect(lawReadout(lift, { scene: true, ...r }, kinds, fmt, words).lines.at(-1)).toBe(words);
  });
});
