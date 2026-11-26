// The closing walk-through's round 4 (rung N.7, 1.1.0): the pure parts
// of its three fixes - what the pointer takes when a cord and a body are
// both under it (item 1), the events list's height (item 2), an infinite
// depth in words (item 3).  The numbers are the ones the walk-through saw.
import { afterEach, describe, expect, it } from "vitest";
import { pickWinner, type CordDepth } from "./pick";
import { EVENT_LIST_MIN_PX, eventListCap } from "./layout";
import { DEEP_WORDS, eventLine, eventValueWords, eventValues } from "./events";
import { STANDARD_UNITS, setUnits } from "./units";
import { gridText } from "./info";

afterEach(() => setUnits(STANDARD_UNITS));

// the rope's drawn radius at M1's middle on the verifier's phone, in
// display units (walk4.spec 1c logs it: 0.5649)
const RADIUS_360 = 0.565;

describe("a cord and a body under the pointer (item 1)", () => {
  // body 1 is the capstan's M1, the rope's end 0 fixed at its centre
  const end = (depth: number, radius = 0.1): CordDepth => ({ depth, radius, ends: [1] });
  it("the body where the cord's end is buried in it: the middle of a marker", () => {
    // a marker of radius ~1.1 display units, the cord's end at its
    // centre, its drawn radius 0.1; the ray meets the ball's front 1.1 in
    // front of the centre
    expect(pickWinner(end(100), { body: 1, depth: 98.9 })).toBe("body");
  });
  it("at any size the marker is drawn: the verifier's phone at 360 x 740, its 8 px marker", () => {
    // M1's middle on a phone: the cord's end at depth 226.80, the ball's
    // front at 223.24 (3.56 nearer, 8 px).  Round 4's first form took the
    // cord's radius plus HOVER_PIXELS at that depth (4.33 in all) and gave
    // the tap to the rope; the drawn radius alone gives it to M1
    expect(pickWinner(end(226.8, 4.33), { body: 1, depth: 223.24 })).toBe("cord");
    expect(pickWinner(end(226.8, RADIUS_360), { body: 1, depth: 223.24 })).toBe("body");
  });
  it("the cord where its end lies within its drawn radius of the body's surface, or in front of it", () => {
    expect(pickWinner(end(100), { body: 1, depth: 99.95 })).toBe("cord");
    expect(pickWinner(end(100.1), { body: 1, depth: 100 })).toBe("cord");
    expect(pickWinner(end(100.11), { body: 1, depth: 100 })).toBe("body");
    expect(pickWinner(end(90), { body: 1, depth: 100 })).toBe("cord");
  });
  it("rung L.1: any other body in front of the cord by more than its radius is the body's; behind it, the cord's", () => {
    // 1.7.1 gave the cord the pointer over any other body however deep (a
    // wrap, a via, a part seen through, another cord's end): these two
    // said "cord".  The owner's rulings 1 and 2 on L.1 give them to the
    // part drawn in front (pick.ts)
    expect(pickWinner({ depth: 100, radius: 0.1, ends: [] }, { body: 0, depth: 90 })).toBe("body");
    expect(pickWinner(end(100), { body: 2, depth: 90 })).toBe("body");
    // the same cords in front of those bodies: the cord's, as before
    expect(pickWinner({ depth: 100, radius: 0.1, ends: [] }, { body: 0, depth: 110 })).toBe("cord");
    expect(pickWinner(end(100), { body: 2, depth: 110 })).toBe("cord");
  });
  it("whichever is there alone, and nothing when neither is", () => {
    expect(pickWinner(end(100), null)).toBe("cord");
    expect(pickWinner(null, { body: 1, depth: 100 })).toBe("body");
    expect(pickWinner(null, null)).toBeNull();
  });
});

describe("the events list takes the panel's free height (item 2)", () => {
  it("the faults run at 1400 x 860: six events in a 160 px box, about 180 px free", () => {
    // the panel's limit 724 px, its content 544 px with the list at 160
    expect(eventListCap(160, 724, 544)).toBe(340);
  });
  it("a list shorter than its cap keeps its height plus what is free; applied again it is the same", () => {
    const first = eventListCap(120, 724, 400);
    expect(first).toBe(444);
    // a list that grew by 40 px adds 40 px to the content: the same cap
    expect(eventListCap(160, 724, 440)).toBe(first);
  });
  it("a full panel (the section open, a short window): the old floor, and the panel scrolls", () => {
    expect(eventListCap(160, 500, 760)).toBe(EVENT_LIST_MIN_PX);
    expect(EVENT_LIST_MIN_PX).toBe(160);
  });
  it("a measurement that is not a number: the floor", () => {
    expect(eventListCap(160, Number.NaN, 400)).toBe(EVENT_LIST_MIN_PX);
  });
  it("whole pixels, never more than the room (the panel shows no scroll bar of its own)", () => {
    expect(eventListCap(160.4, 724.6, 544.3)).toBe(340);
  });
});

describe("an infinite depth in words (item 3)", () => {
  it("the faults run's route_through_body, as the server sends it", () => {
    expect(eventValues({ segment: 0, depth: "inf", clearance: 0.00025 })).toBe(`segment 0, depth ${DEEP_WORDS}, clearance 0.250 mm`);
    expect(DEEP_WORDS).toBe("over 4 cord radii (deep inside the part)");
    expect(eventLine("0.000 ms", { kind: "route_through_body", where: "through/Wall", values: { segment: 0, depth: "inf", clearance: 0.00025 } })).toBe(
      "0.000 ms  route_through_body  through/Wall: segment 0, depth over 4 cord radii (deep inside the part), clearance 0.250 mm",
    );
  });
  it("as a number, and the other depth keys; never 'inf' left", () => {
    for (const k of ["depth", "deepest", "worst"]) {
      expect(eventValueWords(k, Number.POSITIVE_INFINITY)).toBe(`${k} ${DEEP_WORDS}`);
      expect(eventValueWords(k, "inf")).not.toMatch(/inf\b/);
      expect(eventValueWords(k, "+Infinity")).toBe(`${k} ${DEEP_WORDS}`);
    }
  });
  it("a finite depth, a negative infinity and other keys unchanged", () => {
    expect(eventValueWords("depth", 0.000505252)).toBe("depth 0.505 mm");
    expect(eventValueWords("depth", "-inf")).toBe("depth -inf");
    expect(eventValueWords("gap", "inf")).toBe("gap inf");
  });
  it("in the settings' units the words do not change", () => {
    setUnits({ ...STANDARD_UNITS, length: "in" });
    expect(eventValues({ depth: "inf", clearance: 0.00025 })).toBe(`depth ${DEEP_WORDS}, clearance 0.0098 in`);
  });
});

describe("the grid's note follows the grid (a may-stand item done)", () => {
  it("says the square while the grid is drawn, nothing while it is hidden", () => {
    expect(gridText(0.252)).toBe("Grid: one square is 252 mm across.");
    expect(gridText(0.252, true)).toBe("Grid: one square is 252 mm across.");
    expect(gridText(0.252, false)).toBe("");
  });
});
