// An event's numbers in words (the closing walk-through, item 3).  Pure:
// main.ts writes them in the event's row, the timeline mark's title and
// the line under the track when an event is chosen.
//
// Why.  The events list and the marks gave an event's values only in the
// browser's own tooltip and as the file holds them: "tension=13.2092
// limit=11.1333", "depth=0.000505252 clearance=0.0005", raw SI with no
// units, so a stranger following the faults example's README ("compare
// the tension with the rating") had to know that the numbers are newtons
// and metres and do the comparison by eye.  Each value is now named and
// put in the units the rest of the viewer uses (units.ts: the settings'
// length and force units and digits), and shown where it can be read
// without hovering.
//
// What each key is.  The monitors write a small, known set
// (crates/monitors: `route_through_body`, `cable_overload`,
// `joint_past_stop`, `route_unwrap`, `route_fold`, and the design check's
// findings in a refusal): forces (`tension`, `limit`), lengths (`depth`,
// `clearance`, `gap`, `wound`, arc positions), angles in degrees (a key
// ending `_deg`), indices (`segment`, `node`), names (`stop`).  A key
// this module does not know is shown as the file gives it, `key value`:
// a later monitor's value is never dropped or given a unit it may not
// have.

import { formatNewtons } from "./tension";
import { fmtLength, fmtNumber } from "./units";

/** Keys whose value is a force (N). */
const FORCES = new Set(["tension", "limit"]);
/** Keys whose value is a length (m). */
const LENGTHS = new Set(["depth", "clearance", "gap", "wound", "s", "s_end", "deepest", "worst"]);

/** Keys whose value is how deep a cord goes into a part (m), which the
 *  route monitor gives as infinite past its reach (below). */
const DEPTHS = new Set(["depth", "deepest", "worst"]);

/** An infinite depth in words (the closing walk-through, round 4, item
 *  3: "depth inf" was shown with nothing to say what it means).  The
 *  route monitor (crates/monitors, route.rs) measures a span's depth in
 *  a part from the nearest face within 4 cord radii of each point it
 *  samples inside; a point with no face that near is deeper than the
 *  check measures, and the file says `inf` (summary.md "deepest inf mm",
 *  an output file, keeps its words: docs/outputs.md says what they mean).
 *  The server sends the file's `inf` as the string it is (JSON has no
 *  infinity); a number is taken as well. */
export const DEEP_WORDS = "over 4 cord radii (deep inside the part)";

function infinite(v: number | string | boolean | null): boolean {
  if (typeof v === "number") return v === Infinity;
  return typeof v === "string" && /^\+?(inf|infinity)$/i.test(v.trim());
}

/** One value in words: its key and its number in the viewer's units. */
export function eventValueWords(key: string, v: number | string | boolean | null): string {
  if (DEPTHS.has(key) && infinite(v)) return `${key} ${DEEP_WORDS}`;
  if (typeof v === "number" && Number.isFinite(v)) {
    if (FORCES.has(key)) return `${key} ${formatNewtons(v)}`;
    if (LENGTHS.has(key)) return `${key} ${fmtLength(v)}`;
    if (key.endsWith("_deg")) return `${key.slice(0, -4)} ${fmtNumber(v)} deg`;
    if (Number.isInteger(v)) return `${key} ${v}`;
    return `${key} ${fmtNumber(v)}`;
  }
  return `${key} ${String(v)}`;
}

/** Every value of an event in words, in the file's order, comma
 *  separated. */
export function eventValues(values: Record<string, number | string | boolean | null>): string {
  return Object.entries(values)
    .map(([k, v]) => eventValueWords(k, v))
    .join(", ");
}

/** An event in one line: its time (already in words), kind, place and
 *  values. */
export function eventLine(time: string, e: { kind: string; where: string; values: Record<string, number | string | boolean | null> }): string {
  const vals = eventValues(e.values);
  return `${time}  ${e.kind}  ${e.where}${vals ? `: ${vals}` : ""}`;
}
