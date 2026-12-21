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
import { ON_TUBE_SLACK_PX, clickChooses, convexHull, cordOrLoad, cordOrSpring, insideHull, pickWinner, wireHit, type CordDepth, type LineChoice } from "./pick";
import { COUPLING_PICK_DEPTH, COUPLING_PX, HOVER_PIXELS } from "./viewer";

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

// Rung AH.6 (the owner's ruling 3 on AH.1): a part drawn as lines is picked
// by its lines and never by the area inside them.  A wireframe block on
// screen: its front a 40 x 30 px rectangle, its back the same moved (6, -5)
// px, joined at the corners, as stop.ts blockLines draws one.
describe("a wireframe block is picked on its edges, not inside them (rung AH.6)", () => {
  type P = [number, number];
  const rect = (x: number, y: number): P[] => [
    [x, y],
    [x + 40, y],
    [x + 40, y + 30],
    [x, y + 30],
    [x, y],
  ];
  const front = rect(100, 100);
  const back = rect(106, 95);
  const edges: [P, P][] = [];
  for (const l of [front, back]) for (let j = 1; j < l.length; j++) edges.push([l[j - 1]!, l[j]!]);
  for (let j = 0; j < 4; j++) edges.push([front[j]!, back[j]!]);
  // viewer.ts's numbers: the reach HOVER_PIXELS + COUPLING_PX / 2, the
  // drawn half-width COUPLING_PX / 2
  const DRAWN = COUPLING_PX / 2;
  const REACH = HOVER_PIXELS + DRAWN;

  it("an interior point of the block is not a hit, however near an edge within the reach", () => {
    // 3 px inside the front's left edge, and the block's middle
    for (const q of [
      [103, 115],
      [123, 112],
    ] as P[]) {
      expect(insideHull(convexHull(edges.flat()), q)).toBe(true);
      expect(wireHit(edges, q, REACH, DRAWN), JSON.stringify(q)).toBeNull();
    }
  });

  it("a point on an edge is a hit, inside the area or on its border", () => {
    // on the front's top edge (inside the hull: the back is above it), on
    // the back's left edge (the hull's border), on a join
    expect(wireHit(edges, [120, 100], REACH, DRAWN)).toBe(0);
    expect(wireHit(edges, [106, 110], REACH, DRAWN)).toBe(0);
    expect(wireHit(edges, [143, 97.5], REACH, DRAWN)).toBeCloseTo(0, 12);
    // within the drawn half-width and the edge pixel's half inside: a hit
    expect(wireHit(edges, [120, 100 + DRAWN + ON_TUBE_SLACK_PX], REACH, DRAWN)).toBe(DRAWN + ON_TUBE_SLACK_PX);
  });

  it("from outside the block an edge is found within the pick's reach, as before", () => {
    expect(wireHit(edges, [100 - REACH, 115], REACH, DRAWN)).toBe(REACH);
    expect(wireHit(edges, [100 - REACH - 0.01, 115], REACH, DRAWN)).toBeNull();
  });

  it("over a body drawn filled, outside the block, an edge is the pointer's only where drawn", () => {
    // 3 px left of the front's left edge: the background's within the
    // reach, a body's (the car between its stops' blocks) only on the line
    expect(wireHit(edges, [97, 115], REACH, DRAWN)).toBe(3);
    expect(wireHit(edges, [97, 115], REACH, DRAWN, true)).toBeNull();
    expect(wireHit(edges, [100 - DRAWN, 115], REACH, DRAWN, true)).toBe(DRAWN);
  });

  it("a hull of fewer than three points has no inside, so a lone segment keeps its reach", () => {
    const seg: [P, P][] = [[[0, 0], [10, 0]]];
    expect(convexHull(seg.flat())).toHaveLength(2);
    expect(wireHit(seg, [5, 4], REACH, DRAWN)).toBe(4);
  });
});

// Rung AN.11: viewer.ts pickWires asks whether a body is under the pointer
// (a ray through every mesh, the move's largest cost on a large run) only
// of a wire with an edge within the reach outside its area; that skips no
// hit only while the reach inside the area is within the reach outside.
describe("a wire farther than the reach is no hit, a body under the pointer or not (rung AN.11)", () => {
  it("has the reach inside the area within the reach outside it", () => {
    const reach = COUPLING_PX / 2 + HOVER_PIXELS;
    expect(COUPLING_PX / 2 + ON_TUBE_SLACK_PX).toBeLessThanOrEqual(reach);
    // a square's edges, the pointer inside it and farther than the reach from each
    const edges: [[number, number], [number, number]][] = [
      [[0, 0], [100, 0]],
      [[100, 0], [100, 100]],
      [[100, 100], [0, 100]],
      [[0, 100], [0, 0]],
    ];
    for (const onBody of [false, true]) expect(wireHit(edges, [50, 50], reach, COUPLING_PX / 2, onBody)).toBeNull();
  });
});

// Rung AN.11, attempt 2: a load's arrow yields to a cord drawn under the
// pointer, in front or behind; off the cord's tube the coil's rule stands
describe("a cord drawn under the pointer wins over a load's arrow (rung AN.11)", () => {
  const cord = (offPx: number, depth: number) => ({ offPx, radiusPx: 2, depth });
  it("gives the cord on its tube, the arrow in front of it or not", () => {
    for (const depth of [0.5, 1, 2]) expect(cordOrLoad(cord(2 + ON_TUBE_SLACK_PX, 1), { offPx: 0, radiusPx: 1, depth })).toBe("cord");
  });
  it("gives the arrow off the cord's tube where it is the nearer, and either alone", () => {
    expect(cordOrLoad(cord(4, 1), { offPx: 0, radiusPx: 1, depth: 2 })).toBe("load");
    expect(cordOrLoad(cord(3, 1), { offPx: 4, radiusPx: 1, depth: 0.5 })).toBe("cord");
    expect(cordOrLoad(null, { offPx: 3, radiusPx: 1, depth: 1 })).toBe("load");
    expect(cordOrLoad(cord(0, 1), null)).toBe("cord");
    expect(cordOrLoad(null, null)).toBeNull();
  });
});
