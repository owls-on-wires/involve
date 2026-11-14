// A chosen event framed in the view (GOAL.md, rung M.5; work-list item 5:
// the shipped faults run is specks at its home view, N.4's item 12).  Pure:
// main.ts asks for a framing when the user does, viewer.ts gives the mark's
// points as drawn and moves the camera.
//
// Since rung M.2 a chosen event is marked in 3-D - a box round the body it
// names, a sleeve over its cord's segment, a dot at a node's point - but on
// a run whose model is large beside the place (the faults run: eleven
// bodies spread over a metre, a fold a few millimetres long) the mark is a
// speck at the home view.  The user frames it: the "Frame" control on the
// events' line under the view, or F.  The view moves only then (ground rule
// 6: a chosen event alone moves nothing; framing is a view control, as
// Reset view is), keeping the direction the user looks from, with the mark
// at the centre of the part of the view no panel covers and its sphere
// filling it as the home view fills it with the model.
//
// The sphere: centred on the box of the mark's points, its radius the
// box's half diagonal - never under a share of the model's size, so a
// mark with no extent (a dot, a segment of a cord a micrometre long) is
// shown with its surroundings, not zoomed to the camera's inner bound.
//
// What is fitted (M.6, walk 2's finding 1): the place on the cord when the
// mark draws one - the sleeve over the segment or the node's arc the event
// names - and the body's box only when it does not.  The examples' faults
// run's route_through_body event names the lift cord's segment 0 and the
// Frame body (mast, arm, brace and base, the whole machine): fitting both
// zoomed out to the machine, so the span that runs into the brace was never
// shown.  The box stays drawn; it is not framed.  A dot (a node's point, a
// particle) is a place without extent, framed with the body's box as before.

/** The least radius framed, as a share of the model's largest extent
 *  (`size`): a 1 m mechanism framed no closer than a 30 mm ball. */
export const EVENT_FRAME_LEAST = 0.03;

export interface EventFrame {
  /** The sphere's centre (the world, metres). */
  centre: [number, number, number];
  /** Its radius (metres). */
  radius: number;
}

/** The sphere to frame for a mark drawn through `points` (the world,
 *  metres), on a model whose largest extent is `size` (metres); null when
 *  there is nothing finite to frame. */
export function eventFrame(points: readonly (readonly number[])[], size: number): EventFrame | null {
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  let n = 0;
  for (const p of points) {
    if (p.length < 3 || !p.slice(0, 3).every(Number.isFinite)) continue;
    for (let a = 0; a < 3; a++) {
      lo[a] = Math.min(lo[a]!, p[a]!);
      hi[a] = Math.max(hi[a]!, p[a]!);
    }
    n++;
  }
  if (!n) return null;
  const centre: [number, number, number] = [(lo[0]! + hi[0]!) / 2, (lo[1]! + hi[1]!) / 2, (lo[2]! + hi[2]!) / 2];
  const half = Math.hypot(hi[0]! - lo[0]!, hi[1]! - lo[1]!, hi[2]! - lo[2]!) / 2;
  const least = Number.isFinite(size) && size > 0 ? size * EVENT_FRAME_LEAST : 0;
  const radius = Math.max(half, least);
  return radius > 0 ? { centre, radius } : null;
}

/** The parts of a chosen event's mark as drawn (the world, metres): its
 *  body's box corners, the sleeve's points over its segment or arc, its
 *  dot.  Empty where the mark draws none. */
export interface MarkParts {
  box: readonly (readonly number[])[];
  sleeve: readonly (readonly number[])[];
  dot: readonly (readonly number[])[];
}

/** The points a framing of the mark fits: the sleeve alone when it is
 *  drawn (the place on the cord the event names), else the box and the
 *  dot. */
export function eventFramePoints(parts: MarkParts): (readonly number[])[] {
  return parts.sleeve.length ? [...parts.sleeve] : [...parts.box, ...parts.dot];
}

/** A chosen event's state at the frame asked for (`want`) and the frame
 *  shown (`shown`), its own frame `at` (rung M.5, the audit's A-1): kept
 *  while the frame asked for is its frame (a step or a play away lets it
 *  go), and marked - its line, its mark in 3-D, Frame offered - only once
 *  its frame is the one shown.  While that frame loads the picture is
 *  another frame's, so a mark laid then was on the wrong frame's cord and
 *  Frame framed a place the event did not happen at. */
export function eventState(want: number, shown: number, at: number): { kept: boolean; marked: boolean } {
  const kept = at >= 0 && want === at;
  return { kept, marked: kept && shown === at };
}
