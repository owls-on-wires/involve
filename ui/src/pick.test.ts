// Rung L.1 (1.8.0): what the pointer picks is what is drawn nearest under
// it.  The owner's words: "When I select a body, it should only be a body
// that is on top of the stack; if I want to select items underneath it, I
// need to hide it."  pick.ts's pickWinner meets the cord (or spring)
// within the pick's reach with the body the ray under the pointer meets
// first (viewer.ts: a body hidden or at opacity 0 is not met, so it is
// passed as null); clickChooses turns the winner into the selection.
//
// The nine cases.  2, 3, 7 and 8 are the rules L.1 changes (red on
// 1.7.1's pick.ts, where a cord within reach won over any body in front of
// it unless the cord's segment ended on that body); 1, 4, 5, 6 and 9 are
// the rules it keeps.  The depths are display units along the view, as
// viewer.ts measures them.
import { describe, expect, it } from "vitest";
import { clickChooses, cordOrSpring, pickWinner, type CordDepth, type LineChoice } from "./pick";
import { COUPLING_PICK_DEPTH } from "./viewer";

/** A cord's nearest point at `depth`, drawn `radius` thick, its segment
 *  ending on the bodies `ends`. */
const cord = (depth: number, radius = 0.1, ends: number[] = []): CordDepth => ({ depth, radius, ends, drum: null });
/** The body the ray under the pointer meets first, at `depth`. */
const hit = (body: number, depth: number) => ({ body, depth });
const CABLE: LineChoice = { kind: "cable", index: 2 };
const SPRING: LineChoice = { kind: "spring", index: 0 };
/** What a click at that pixel chooses, as main.ts's pickAt asks. */
const click = (c: CordDepth | null, b: { body: number; depth: number } | null, line: LineChoice | null = CABLE) => clickChooses(pickWinner(c, b), c, b, c ? line : null);

describe("the pick: what is drawn nearest under the pointer (rung L.1)", () => {
  it("1. a body alone, a cord alone, nothing (kept)", () => {
    expect(pickWinner(null, hit(1, 50))).toBe("body");
    expect(pickWinner(cord(50), null)).toBe("cord");
    expect(pickWinner(null, null)).toBeNull();
    expect(click(null, hit(1, 50))).toEqual({ kind: "body", index: 1 });
    expect(click(cord(50), null)).toEqual(CABLE);
    expect(click(null, null)).toBeNull();
  });

  it("2. a cord behind a part at partial opacity is the part's (r4's cords at 0.35): changed", () => {
    // 1.7.1: the cord won (it does not end on the part); the part is drawn
    // in front of it, so the part is what is seen, at any opacity above 0
    expect(pickWinner(cord(120, 0.4, [5]), hit(1, 100))).toBe("body");
    expect(pickWinner(cord(120, 0.4), hit(1, 100))).toBe("body");
    expect(click(cord(120, 0.4, [5]), hit(1, 100))).toEqual({ kind: "body", index: 1 });
  });

  it("3. a wrap or a via behind a flange or a plate by more than its drawn radius is the part's: changed", () => {
    // the tackle's fall in its sheave's groove, seen behind the flange:
    // the segment is a wrap (no end), the flange 0.5 in front of its
    // centre line, its radius 0.2
    expect(pickWinner(cord(80, 0.2), hit(3, 79.5))).toBe("body");
    expect(click(cord(80, 0.2), hit(3, 79.5))).toEqual({ kind: "body", index: 3 });
  });

  it("4. a cord in front of a part or on its surface is the cord's, within the pick's reach (kept)", () => {
    // in front: the part's surface is behind the cord
    expect(pickWinner(cord(80, 0.2), hit(3, 90))).toBe("cord");
    // on the surface: the cord's centre line within its drawn radius of it
    // (a wrap lying on the frame's face, the N.3 close-up)
    expect(pickWinner(cord(80, 0.2), hit(3, 79.8))).toBe("cord");
    expect(pickWinner(cord(80, 0.2), hit(3, 80.1))).toBe("cord");
    expect(click(cord(80, 0.2), hit(3, 90))).toEqual(CABLE);
  });

  it("5. a cord's end buried in its own body is the body's (round 4's marker, kept)", () => {
    expect(pickWinner(cord(100, 0.1, [1]), hit(1, 98.9))).toBe("body");
    // its own end within its drawn radius of the surface: the cord
    expect(pickWinner(cord(100, 0.1, [1]), hit(1, 99.95))).toBe("cord");
  });

  it("6. a drum: its surface off the turn is the drum's; on the turn the turn's, a click the drum's (M.2, kept)", () => {
    const turn = (offPx: number): CordDepth => ({ depth: 49.6, radius: 0.2, ends: [], drum: 3, offPx, radiusPx: 1.5 });
    expect(pickWinner(turn(4), hit(3, 50))).toBe("body");
    expect(pickWinner(turn(1.4), hit(3, 50))).toBe("cord");
    expect(click(turn(1.4), hit(3, 50))).toEqual({ kind: "body", index: 3 });
    expect(click(turn(4), hit(3, 50))).toEqual({ kind: "body", index: 3 });
  });

  it("7. a spring behind a part is the part's: changed", () => {
    // a spring's line through pickWinner as a cord's (main.ts pickAt): its
    // coil drawn 0.3 about it, a part 2 in front, the spring hung from
    // another body
    const s: CordDepth = { depth: 60, radius: 0.3, ends: [4] };
    expect(pickWinner(s, hit(2, 58))).toBe("body");
    expect(click(s, hit(2, 58), SPRING)).toEqual({ kind: "body", index: 2 });
    // in front of the part, the spring
    expect(click(s, hit(2, 70), SPRING)).toEqual(SPRING);
  });

  it("8. a turn wound on a drum hidden behind a part, or behind the drum's own near side, is what is in front: changed", () => {
    // another part in front of the turn: that part, not the drum
    const turn: CordDepth = { depth: 49.6, radius: 0.2, ends: [], drum: 3, offPx: 0, radiusPx: 1.5 };
    expect(pickWinner(turn, hit(1, 10))).toBe("body");
    expect(click(turn, hit(1, 10))).toEqual({ kind: "body", index: 1 });
    // a turn on the drum's far side, the pointer on it on screen: the
    // drum's near surface hides it, and the hover names the drum
    const far: CordDepth = { depth: 54, radius: 0.2, ends: [], drum: 3, offPx: 0, radiusPx: 1.5 };
    expect(pickWinner(far, hit(3, 46))).toBe("body");
  });

  it("9. a part hidden or at opacity 0 is not met by the ray, and does not stop a cord behind it (kept)", () => {
    // viewer.ts passes no body for it: the cord behind is reached
    expect(pickWinner(cord(120, 0.4), null)).toBe("cord");
    expect(click(cord(120, 0.4), null)).toEqual(CABLE);
    // the ray met the next part drawn behind it instead: the depths decide
    expect(pickWinner(cord(120, 0.4), hit(6, 130))).toBe("cord");
  });
});

// Rung U.7 (1.12.0): a coupling's pitch circles and lines, the spring's
// peer.  They are drawn over everything (viewer.ts: a pitch circle lies in
// its gear's own plane, inside its mesh), so main.ts's pickAt asks them
// first and at COUPLING_PICK_DEPTH, in front of anything: against a cord
// within reach by cordOrSpring (on its line as drawn wins; on neither, the
// nearer on screen), against the body under the pointer by pickWinner,
// which it always wins; a click chooses the coupling.
describe("a coupling under the pointer (rung U.7)", () => {
  const COUPLING: LineChoice = { kind: "coupling", index: 1 };
  /** A coupling's line as pickAt passes it: in front of all. */
  const line = (offPx: number, radiusPx = 1) => ({ depth: COUPLING_PICK_DEPTH, radius: 0.01, ends: [2, 3], offPx, radiusPx });
  const reach = (offPx: number, radiusPx: number, depth: number) => ({ offPx, radiusPx, depth });

  it("is chosen by a click on it, nothing in front", () => {
    expect(clickChooses(pickWinner(line(0.5), null), null, null, COUPLING)).toEqual({ kind: "coupling", index: 1 });
  });
  it("against a cord: on its line as drawn, it wins even where the cord is nearer the eye; on neither, the nearer on screen", () => {
    expect(cordOrSpring(reach(0.5, 1, 1), line(0.5))).toBe("spring");
    expect(cordOrSpring(reach(4, 1, 1), line(0.5))).toBe("spring");
    expect(cordOrSpring(reach(0.5, 1, 1), line(5))).toBe("cord");
    expect(cordOrSpring(reach(7, 1, 1), line(5))).toBe("spring");
  });
  it("against a body: drawn over it, the coupling, wherever the body's surface is", () => {
    for (const d of [-1e9, 0, 5, 1e9]) expect(clickChooses(pickWinner(line(0.5), hit(3, d)), null, hit(3, d), COUPLING)).toEqual({ kind: "coupling", index: 1 });
  });
});
