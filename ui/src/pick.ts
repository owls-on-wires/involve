// What the pointer is on when both a cord and a body are under it (the
// closing walk-through, round 4, item 1).  Pure: viewer.ts measures the
// two depths, main.ts asks this which one the hover and the click take.
//
// Why.  A cord is picked within a few pixels of its drawn centre line
// (HOVER_PIXELS: cords are thin, and a pointer that had to land on one
// exactly would never find it), and until this round a cord within reach
// always won over the body under the pointer.  A cord's end is fixed at
// its body's anchor, and on a body drawn as a marker (a body with no mesh)
// the anchor is the marker's centre: the cord's last few millimetres run
// inside the ball, hidden by it, and the middle of the ball was the cord's.
// So hovering the middle of the shipped capstan's M1 named the rope, and a
// click there (a click on a cord does nothing) chose nothing, while the
// README's first run says "click M1 to read it".
//
// The rule now, in its smallest form: the body wins over a cord only
// where the cord ends on that body (the span the pointer is near has an
// "end" node fixed to it) and the cord there lies behind the body's
// surface under the pointer by more than the cord's drawn radius: the
// cord's end buried in its own body.  Everywhere else the cord wins as
// before.
//
// Why the drawn radius and not the pick's reach.  Round 4's first form
// let the body win only past the cord's radius plus HOVER_PIXELS at that
// depth, and so only where the marker was drawn more than about 8 px in
// radius: the capstan alone at 1400 x 860 (13 px) worked, while on a
// phone at 360 x 740 (8 px) and in a folder at 1000 x 700 (9 px) a tap on
// M1's middle still named the rope and read nothing (the verifier's
// measurements, 1.1.0's record, N.7).  The HOVER_PIXELS term is a tolerance
// across the screen, for finding a thin cord; it has no meaning in depth.
// A cord's end is fixed inside its own body, so wherever the ray meets
// that body in front of the cord (by more than the cord's own thickness,
// so the cord is hidden there) the pointer is on the body.  Where the
// cord leaves the body it is drawn over or level with the surface, and
// the cord still wins.  This holds at any size of marker, zoomed in or out.
//
// Two wider rules were tried first and dropped, each on a test it broke:
// "the pointer takes what it sees" (any body in front of the cord by more
// than its radius) gave the tackle's falls, sitting in its sheaves'
// grooves behind their flanges, to the sheaves; with HOVER_PIXELS of
// depth added it still gave rung N.3's close-up of the relay's wrap ("on
// wrap 1 (Frame)") to the frame, and r4's cords, seen through its parts
// at 35 % opacity, to the parts.  A wrap, a via and a drum are on their
// body by design, and a cord there is what the pointer is meant for.

import type { Selection } from "./selection";

//
// A drum with cord on it (rung M.2; rounds 1 and 3: "a drum with cord on
// it cannot be clicked, the cord takes the pick").  The turns wound on a
// drum lie on its surface, and with the pick's reach (HOVER_PIXELS) round
// each turn the whole drum and a band beside it were the cord's: no point
// of the drum chose it.  Two rules, each the drum's own:
// - the body wins at its own surface: where the ray meets the drum the
//   turn is wound on and the pointer is off the turn as drawn (further
//   from its centre line than its drawn radius on screen), the pointer is
//   on the drum, as it is on a marker round a cord's buried end;
// - a click on a turn wound on a drum chooses the drum: the turns stored
//   on a drum carry no tension in the model, they are the drum's load, and
//   the hover still names the turn ("wound on Drum, turn 3 of 4"), with
//   what a click does.  Until rung F.8 a click on any other cord chose
//   nothing (there was no read-out of a cord); since F.8 it chooses the
//   cord, and a click on a spring the spring (selection.ts).
// Wraps and vias keep the rule above: a cord there is what the pointer is
// for (the tackle's falls in their sheaves' grooves).

/** The cord nearest the pointer as viewer.ts finds it: the depth of its
 *  nearest point, its drawn radius there (the same units), and the bodies
 *  its segment ends on; for a turn wound on a drum, the drum's body, the
 *  pointer's distance from the turn's centre line and the turn's drawn
 *  radius, both in screen pixels. */
export interface CordDepth {
  depth: number;
  radius: number;
  ends: readonly number[];
  drum?: number | null;
  offPx?: number;
  radiusPx?: number;
}

/** Which of a cord and a body under the pointer the pointer is on, or
 *  null for neither. */
export function pickWinner(cord: CordDepth | null, body: { body: number; depth: number } | null): "cord" | "body" | null {
  if (!cord) return body ? "body" : null;
  if (!body) return "cord";
  if (cord.drum !== undefined && cord.drum !== null && body.body === cord.drum) {
    // the drum's own surface, off the turn as drawn
    return (cord.offPx ?? 0) > (cord.radiusPx ?? Infinity) ? "body" : "cord";
  }
  return cord.ends.includes(body.body) && cord.depth - cord.radius > body.depth ? "body" : "cord";
}

/** The line under the pointer a click can choose (rung F.8): a cord by
 *  its index in the run's cables, a spring by its index in the scene's
 *  springs. */
export interface LineChoice {
  kind: "cable" | "spring";
  index: number;
}

/** What a click chooses (rung F.8: a kind and an index, selection.ts): the
 *  body the pointer is on; for a turn wound on a drum, still the drum; for
 *  any other cord or a spring the pointer is on, that line (`line`, as the
 *  view found it); null for nothing.  Called without `line` it gives the
 *  1.6.0 answer, a body's index or null (a cord chose nothing then), which
 *  view.test.ts holds; the app always passes the line. */
export function clickChooses(winner: "cord" | "body" | null, cord: CordDepth | null, body: { body: number } | null): number | null;
export function clickChooses(winner: "cord" | "body" | null, cord: CordDepth | null, body: { body: number } | null, line: LineChoice | null): Selection | null;
export function clickChooses(winner: "cord" | "body" | null, cord: CordDepth | null, body: { body: number } | null, line?: LineChoice | null): Selection | number | null {
  let chosen: Selection | null = null;
  if (winner === "body" && body) chosen = { kind: "body", index: body.body };
  else if (winner === "cord" && cord?.drum !== undefined && cord.drum !== null) chosen = { kind: "body", index: cord.drum };
  else if (winner === "cord" && line) chosen = { kind: line.kind, index: line.index };
  if (line === undefined) return chosen?.kind === "body" ? chosen.index : null;
  return chosen;
}

// ---- overlapping turns (rung M.3) ---------------------------------------------
//
// The shipped capstan's 1.5-turn wraps (rounds 1 and 6 of the closing
// walk-through, item 3 of the work list): a wrap's coils lie side by side
// on the post, a cord's width apart, and seen from most angles they cover
// each other on screen.  The pick took the segment whose centre line was
// nearest the pointer on screen, so moving the pointer a pixel across the
// coils read one coil's tension, then the coil behind it, then the first
// again: the tooltip jumped between values with nothing drawn changing.
// What the pointer is on is what is drawn there, and where tubes overlap
// that is the one in front.  So among the segments the pointer is on as
// drawn (within a segment's drawn radius on screen of its centre line),
// the pick takes the one nearest the eye; only where the pointer is on
// none of them (a cord thinner than the pick's reach, HOVER_PIXELS, is
// found from beside it) does the nearest on screen win, as before.  The
// tooltip says when it chose among several ("the front one of 2 under the
// pointer").

/** A drawn segment within the pick's reach: the pointer's distance from
 *  its centre line and its drawn radius there, in screen pixels, and the
 *  depth of its nearest point along the view direction. */
export interface SegmentReach {
  offPx: number;
  radiusPx: number;
  depth: number;
}

/** Half a pixel: a pointer on a tube's edge pixel is on the tube. */
export const ON_TUBE_SLACK_PX = 0.5;

/** The segment the pointer takes among those within reach (an index into
 *  `c`, -1 for none) and how many it is on as drawn: the nearest the eye
 *  of those it is on, else the nearest on screen. */
export function chooseSegment(c: readonly SegmentReach[]): { index: number; under: number } {
  let front = -1;
  let under = 0;
  let near = -1;
  c.forEach((s, i) => {
    if (near < 0 || s.offPx < c[near]!.offPx) near = i;
    if (s.offPx <= s.radiusPx + ON_TUBE_SLACK_PX) {
      under++;
      if (front < 0 || s.depth < c[front]!.depth) front = i;
    }
  });
  return { index: front >= 0 ? front : near, under };
}

// ---- a cord or a spring (rung E.3, 1.6.0) ------------------------------------
//
// A spring (spring.ts) is drawn as a coil about the line between its two
// ends, and picked on that line: the pointer is on it within the coil's
// radius on screen (the coil is drawn there), and found from beside it
// within the pick's reach as a cord is.  Where a cord and a spring are both
// within reach, the rule is the overlapping turns' above: of those the
// pointer is on as drawn, the one in front; on neither, the nearer on the
// screen.  The winner then meets the body under the pointer through
// `pickWinner`, as a cord does: a spring's end fixed inside its own body
// (a marker round a slide's centre of mass, which a spring is hung from)
// is the body's.

/** A line under the pointer (a cord's segment or a spring's axis): the
 *  pointer's distance from it and its drawn radius there, in screen
 *  pixels, and its depth along the view direction. */
export interface LineReach {
  offPx: number;
  radiusPx: number;
  depth: number;
}

/** Which of a cord and a spring within the pick's reach the pointer is
 *  on, or null for neither (the module's rule above). */
export function cordOrSpring(cord: LineReach | null, spring: LineReach | null): "cord" | "spring" | null {
  if (!cord) return spring ? "spring" : null;
  if (!spring) return "cord";
  const onC = cord.offPx <= cord.radiusPx + ON_TUBE_SLACK_PX;
  const onS = spring.offPx <= spring.radiusPx + ON_TUBE_SLACK_PX;
  if (onC && onS) return spring.depth < cord.depth ? "spring" : "cord";
  if (onC !== onS) return onC ? "cord" : "spring";
  return spring.offPx < cord.offPx ? "spring" : "cord";
}
