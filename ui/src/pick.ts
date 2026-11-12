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
// surface under the pointer by more than the pick's reach (the cord's
// drawn radius and HOVER_PIXELS at that depth, viewer.ts): the cord's
// end buried in its own body.  Everywhere else the cord wins as before.
//
// Two wider rules were tried first and dropped, each on a test it broke:
// "the pointer takes what it sees" (any body in front of the cord by more
// than its radius) gave the tackle's falls, sitting in its sheaves'
// grooves behind their flanges, to the sheaves; with HOVER_PIXELS of
// depth added it still gave rung N.3's close-up of the relay's wrap ("on
// wrap 1 (Frame)") to the frame, and r4's cords, seen through its parts
// at 35 % opacity, to the parts.  A wrap, a via and a drum are on their
// body by design, and a cord there is what the pointer is meant for.

/** The cord nearest the pointer as viewer.ts finds it: the depth of its
 *  nearest point, how far behind a surface it is still within reach (the
 *  same units), and the bodies its segment ends on. */
export interface CordDepth {
  depth: number;
  reach: number;
  ends: readonly number[];
}

/** Which of a cord and a body under the pointer the pointer is on, or
 *  null for neither. */
export function pickWinner(cord: CordDepth | null, body: { body: number; depth: number } | null): "cord" | "body" | null {
  if (!cord) return body ? "body" : null;
  if (!body) return "cord";
  return cord.ends.includes(body.body) && cord.depth - cord.reach > body.depth ? "body" : "cord";
}
