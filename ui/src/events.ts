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
// `joint_past_stop`, `route_unwrap`, `route_fold`, `route_run_out`,
// `motor_stall` and `motor_current` (rung S.3: their values in their own
// units, `MOTOR_UNITS`), and the design check's
// findings in a refusal): forces (`tension`, `limit`), lengths (`depth`,
// `clearance`, `gap`, `wound`, arc positions), angles in degrees (a key
// ending `_deg`), indices (`segment`, `node`), names (`stop`).  A key
// this module does not know is shown as the file gives it, `key value`:
// a later monitor's value is never dropped or given a unit it may not
// have.

import { coordWords, type LawKinds } from "./law";
import { formatNewtons } from "./tension";
import { fmtAngle, fmtLength, fmtNumber } from "./units";

/** Keys whose value is a force (N). */
const FORCES = new Set(["tension", "limit"]);
/** Keys whose value is a length (m). */
const LENGTHS = new Set(["depth", "clearance", "gap", "wound", "s", "s_end", "deepest", "worst", "span", "length", "rest", "slack"]);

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

/** A yes-or-no value (the closing walk-through, round 5, item 1: the
 *  shipped faults run's unwrap read "inside False").  events.csv is
 *  written as the Python reference wrote it, a flag as `True` or `False`
 *  (an output file: its bytes stay), and the server sends the file's word
 *  as the string it is; a JSON boolean is taken as well.  Null: not a
 *  flag. */
export function flagOf(v: number | string | boolean | null): boolean | null {
  if (typeof v === "boolean") return v;
  if (typeof v === "string") {
    const w = v.trim().toLowerCase();
    if (w === "true") return true;
    if (w === "false") return false;
  }
  return null;
}

/** The flags the monitors write, in words: `inside` is the route
 *  monitor's "a neighbouring point on or inside the wrap's (or drum's)
 *  circle" (crates/monitors, route.rs), one of the two ways a cord comes
 *  off a wrap.  Another flag reads `key: yes` or `key: no`. */
const FLAG_WORDS: Record<string, [string, string]> = {
  inside: ["a neighbouring point inside the circle", "no neighbouring point inside the circle"],
  step_failed: ["the step after it failed", "its span passed through zero"],
};

/** What an event is, where its kind reads as a sentence (rung S.1, 1.3.0's
 *  item 3): a `route_run_out` names its cord (`where`'s first part), its
 *  segment and the node it ran out at, "cord slips's segment 1 ran out at
 *  node 1", and its other values follow.  A `twist_slack` (rung J.7,
 *  1.9.0; crates/monitors route.rs) names its cord and its twisted segment
 *  and says what slack means for it, the fabric's helix shorter than its
 *  rest length, "cord sleeve's twisted segment 0 went slack: its helix
 *  shorter than its rest length"; its length, rest and slack follow in the
 *  settings' length (`slack` one of LENGTHS).  Null for every other kind,
 *  or for a run-out without its segment and node. */
export function eventSentence(e: { kind: string; where: string; values: Record<string, number | string | boolean | null> }): string | null {
  // a reversal crossing a coupling's backlash (rung U.5's `coupling_band`,
  // said since rung U.7): its coupling, its driven body (`where`) and the
  // edge its teeth met, "coupling mesh's teeth met the upper edge of its
  // backlash, on Driven"; its d and force follow as written
  // a closed loop at a singular pose (rung W.4's `loop_singular`, said
  // since rung W.7): its pins and slots (`pins`, joined by `|`) and the
  // first's body_a (`where`), "coupler_rocker's loop at a singular pose,
  // on Coupler"; it grows with the scene's names and the loop's pins, so
  // its row wraps it between its words (`rowParts`, W.7 attempt 3: kept
  // on one line it was cut at 1400 px); its sigma, bound and least_norm
  // follow
  if (e.kind === "loop_singular") {
    const p = e.values.pins;
    if (typeof p !== "string" || p === "") return null;
    const names = p.split("|");
    const who = names.length === 1 ? `${names[0]!}'s loop` : `the loop of ${names.slice(0, -1).join(", ")} and ${names[names.length - 1]!}`;
    return `${who} at a singular pose, on ${e.where}`;
  }
  // the run's first regularized step (rung AI.4's `friction_regularized`,
  // 1.24.0's item 2: "the viewer shows it as it shows the other
  // fallbacks"): the row it softened, by its element where the event
  // names one (`contact`, `law`, `coupling`) else as a joint's on its body
  // (`where`), and why, "contact cup_wall's friction regularized: the
  // step had no rigid answer, on Disc"; its v_t follows (FRICTION_UNITS).
  // An event with no row (`SoftFirst::row` None: no friction row carried a
  // bound, so neither an element nor a body to name) says only that the
  // step was regularized, never "'s joint friction ... on " (AI.4's
  // verifier's minor note 2, fixed at AI.12)
  if (e.kind === "friction_regularized") {
    const named = (["contact", "law", "coupling"] as const).find((k) => typeof e.values[k] === "string" && e.values[k] !== "");
    if (named === undefined && e.where === "") return "a step regularized: it had no rigid answer";
    const what = named === undefined ? `${e.where}'s joint friction` : `${named} ${String(e.values[named])}'s ${named === "coupling" ? "loss" : "friction"}`;
    // since rung AM.13 (GitHub #41, triage 0047) the event carries the
    // rigid attempt's worst row, `rigid_row` its kind and `rigid_element`
    // its element, each its words joined by `_` (crates/cli's
    // `soft_event`); said after the softened row, why and its body, as
    // summary.md's count line says it after the step ("where the rigid
    // step's worst row was the contact friction row of contact ..."), so
    // the sentence through "on BODY" is 1.24.0's (ui/e2e's
    // regularized.spec.ts holds it): the kind's fixed words with `_` back
    // to spaces, the element as written (a name may hold `_`, so its
    // words are not split again); an event without them reads as before
    const rr = e.values.rigid_row;
    const re = e.values.rigid_element;
    const worst = typeof rr === "string" && rr !== "" ? `; the rigid step's worst row the ${rr.replaceAll("_", " ")} row${typeof re === "string" && re !== "" ? ` of ${re}` : ""}` : "";
    return `${what} regularized: the step had no rigid answer, on ${e.where}${worst}`;
  }
  if (e.kind === "coupling_band") {
    const c = e.values.coupling;
    const edge = e.values.edge;
    if (typeof c !== "string" || c === "" || typeof edge !== "string" || edge === "") return null;
    return `coupling ${c}'s teeth met the ${edge} edge of its backlash, on ${e.where}`;
  }
  // a runner at its track's end (rung K.6's `runner_end`, said since rung
  // K.8): its cord, its node and which end, "cord rough's runner at node
  // 3 reached its track's end z1"; its place, friction and normal force
  // follow in the settings' units (RUNNER_UNITS)
  if (e.kind === "runner_end") {
    const node = e.values.node;
    const end = e.values.end;
    if (node === undefined || node === null || typeof end !== "string" || end === "") return null;
    return `cord ${e.where.split("/")[0] ?? ""}'s runner at node ${String(node)} reached its track's end ${end}`;
  }
  if (e.kind === "twist_slack") {
    const seg = e.values.segment;
    if (seg === undefined || seg === null) return null;
    return `cord ${e.where.split("/")[0] ?? ""}'s twisted segment ${String(seg)} went slack: its helix shorter than its rest length`;
  }
  if (e.kind !== "route_run_out") return null;
  const seg = e.values.segment;
  const node = e.values.node;
  if (seg === undefined || seg === null || node === undefined || node === null) return null;
  const cord = e.where.split("/")[0] ?? "";
  return `cord ${cord}'s segment ${String(seg)} ran out at node ${String(node)}`;
}

/** The keys an event's sentence says (`eventSentence`), left out of its
 *  values after it. */
const SAID: Record<string, readonly string[]> = { route_run_out: ["segment", "node"], twist_slack: ["segment"], runner_end: ["node", "end"], coupling_band: ["coupling", "edge"], loop_singular: ["pins"], friction_regularized: ["row", "contact", "law", "coupling", "rigid_row", "rigid_element"] };

/** A `runner_end`'s values (rung K.8): its place along the guide a length,
 *  its friction and normal force forces, in the settings' units; kept to
 *  the kind, so another kind's `z` or `normal` reads as it did. */
const RUNNER_UNITS: Record<string, "length" | "force"> = { z: "length", friction: "force", normal: "force" };

/** A contact's values (rung Y.8, 1.15.0's item 5; crates/monitors'
 *  route.rs `contacts`): `contact_close` carries its normal and friction
 *  forces (N in the file, the friction the size of its world vector) and
 *  every contact kind its gap (m), all three in the settings' units as the
 *  runner's are (`RUNNER_UNITS`, the drawing's peer, ruling 2 (a)). */
const CONTACT_UNITS: Record<string, "length" | "force"> = { gap: "length", friction: "force", normal: "force" };

/** A force law's event's values (rung AD.7, 1.20.0's item 5; crates/
 *  monitors' `magnet_release` and `bumper_strike`, rung AD.5): a magnet's
 *  `pull` and its `threshold` (half its F0) forces, its `gap` a length; a
 *  bumper's `length` and `rest_length` lengths; each in the settings'
 *  units, as a contact's are (`CONTACT_UNITS`, the spring's peer). */
const FORCE_UNITS: Record<string, "length" | "force"> = { pull: "force", threshold: "force", gap: "length", length: "length", rest_length: "length" };

/** The kinds whose values have their own units table, kept to the kind
 *  so another kind's `normal` or `friction` reads as it did. */
const KIND_UNITS: Record<string, Record<string, "length" | "force">> = {
  runner_end: RUNNER_UNITS,
  contact_close: CONTACT_UNITS,
  contact_open: CONTACT_UNITS,
  contact_past: CONTACT_UNITS,
  magnet_release: FORCE_UNITS,
  bumper_strike: FORCE_UNITS,
};

/** A law's values that are a coordinate (rung Z.7, the Z.7 verifier's
 *  defect 1; crates/monitors' route.rs `law_spells` and `law_past`):
 *  `law_open`'s and `law_close`'s `q_a` is body_a's coordinate where the
 *  spell began (rad on a hinge, m on a slide), `law_past`'s `gap` the
 *  table's gap in body_b's.  Shown in the read-out's units (law.ts
 *  coordWords: degrees, or the settings' length) by the body whose
 *  coordinate it is, given the law's kinds (`LawEvent.law`); without them
 *  the number as written, never another kind's unit (a pawl's gap in
 *  radians was read as mm through LENGTHS). */
const LAW_COORDS: Record<string, Record<string, "a" | "b">> = {
  law_open: { q_a: "a" },
  law_close: { q_a: "a" },
  law_past: { gap: "b" },
};

/** An event as its words take it: its kind and place, and for a law's
 *  event its bodies' kinds (main.ts finds the law its `law` names). */
export interface EventPlace {
  kind: string;
  where: string;
  law?: LawKinds | null;
}

/** An event's values in words, its sentence first where its kind has one
 *  (`eventSentence`), the keys the sentence says left out. */
function valueWords(values: Record<string, number | string | boolean | null>, e?: EventPlace): string[] {
  const lead = e ? eventSentence({ ...e, values }) : null;
  const skip = lead !== null && e ? (SAID[e.kind] ?? []) : [];
  const words = Object.entries(values)
    .filter(([k]) => !skip.includes(k))
    .map(([k, v]) => eventValueWords(k, v, e?.kind, e?.law ?? null));
  return lead !== null ? [lead, ...words] : words;
}

/** A `friction_regularized` event's values in units (rung AI.4): its
 *  `v_t`, the transition rate at a row's farthest point (m/s in the
 *  file), in the settings' length a second. */
const FRICTION_RATES = new Set(["v_t"]);

/** The motor monitors' values and their units (rung S.3, 1.3.0's
 *  item 6: `motor_stall`, `motor_current`, crates/monitors' motor.rs).
 *  Their `limit` is a current, not the overload's force, so the units
 *  are the event kind's: amperes, newton metres, radians a second and
 *  seconds, as the file gives them (SI; the settings' units are lengths
 *  and forces).  `duty` is a share and has none. */
const MOTOR_UNITS: Record<string, string> = {
  current: "A",
  limit: "A",
  torque: "N m",
  speed: "rad/s",
  threshold: "rad/s",
  noload: "rad/s",
  since: "s",
  window: "s",
};

/** One value in words: its key and its number in the viewer's units; a
 *  motor event's (`kind` starting `motor_`) in its own (`MOTOR_UNITS`). */
export function eventValueWords(key: string, v: number | string | boolean | null, kind?: string, law: LawKinds | null = null): string {
  const side = kind !== undefined ? LAW_COORDS[kind]?.[key] : undefined;
  if (side !== undefined && typeof v === "number" && Number.isFinite(v)) {
    if (law === null) return `${key} ${fmtNumber(v)}`;
    return `${key} ${coordWords(side === "a" ? law.slideA : law.slideB, v)}`;
  }
  if (kind === "friction_regularized" && FRICTION_RATES.has(key) && typeof v === "number" && Number.isFinite(v)) return `${key} ${fmtLength(v)}/s`;
  const motor = kind !== undefined && kind.startsWith("motor_") ? MOTOR_UNITS[key] : undefined;
  if (motor !== undefined && typeof v === "number" && Number.isFinite(v)) return `${key} ${fmtNumber(v)} ${motor}`;
  if (DEPTHS.has(key) && infinite(v)) return `${key} ${DEEP_WORDS}`;
  const flag = flagOf(v);
  if (flag !== null) {
    const w = FLAG_WORDS[key];
    return w ? w[flag ? 0 : 1] : `${key}: ${flag ? "yes" : "no"}`;
  }
  if (typeof v === "number" && Number.isFinite(v)) {
    const ru = kind !== undefined ? KIND_UNITS[kind]?.[key] : undefined;
    if (ru === "length") return `${key} ${fmtLength(v)}`;
    if (ru === "force") return `${key} ${formatNewtons(v)}`;
    if (FORCES.has(key)) return `${key} ${formatNewtons(v)}`;
    if (LENGTHS.has(key)) return `${key} ${fmtLength(v)}`;
    // an angle as fmtAngle gives it, so "in 0 deg" and "out 90 deg" read
    // alike (round 5, item 1: "in 0 deg, out 90.000 deg")
    if (key.endsWith("_deg")) return `${key.slice(0, -4)} ${fmtAngle(v)} deg`;
    if (Number.isInteger(v)) return `${key} ${v}`;
    return `${key} ${fmtNumber(v)}`;
  }
  return `${key} ${String(v)}`;
}

/** Every value of an event in words, in the file's order, comma
 *  separated; given the event's kind and place, its sentence first
 *  (`eventSentence`). */
export function eventValues(values: Record<string, number | string | boolean | null>, e?: EventPlace): string {
  return valueWords(values, e).join(", ");
}

/** An event in one line: its time (already in words), kind, place and
 *  values. */
export function eventLine(time: string, e: EventPlace & { values: Record<string, number | string | boolean | null> }): string {
  const vals = eventValues(e.values, e);
  return `${time}  ${e.kind}  ${e.where}${vals ? `: ${vals}` : ""}`;
}

/** The events' line under the track before one is chosen (round 5 of the
 *  closing walk-through): what the run has and how to go to one.  The line
 *  is kept while a run has events so that choosing one changes its words,
 *  not the bar's height.  Null: a run with none (no line). */
export function eventHint(count: number): string | null {
  if (!(count > 0)) return null;
  return `${count} ${count === 1 ? "event" : "events"}: choose one in the Events list or on the track to go to its frame`;
}

/** A value's words longer than this many characters are put last in an
 *  event's row (`rowValues`). */
export const ROW_LONG_CHARS = 24;

/** An event's values in words in the order its row lays them (rung M.3;
 *  rounds 3 and 5 and walk 6: the faults run's route_through_body row
 *  read "segment 0," alone on its line, then "depth over 4 cord radii
 *  (deep inside the part)," on the next and "clearance 0.250 mm" on a
 *  third).  Each value is kept whole on its line (round 2), so a value
 *  longer than what is left of a line goes to the next and leaves a short
 *  one stranded before it.  The short values come first, in the file's
 *  order, and the long ones after them, so the short ones share the first
 *  line and a long one starts a line of its own.  The title and the line
 *  under the track keep the file's order (`eventValues`). */
export function rowValues(values: Record<string, number | string | boolean | null>, e?: EventPlace): string[] {
  const lead = e ? eventSentence({ ...e, values }) : null;
  const words = valueWords(values, e).slice(lead !== null ? 1 : 0);
  // a kind's sentence first, whatever its length (rung S.1)
  const head = lead !== null ? [lead] : [];
  return [...head, ...words.filter((w) => w.length <= ROW_LONG_CHARS), ...words.filter((w) => w.length > ROW_LONG_CHARS)];
}

/** An event's row values (`rowValues`) each with whether it wraps (rung
 *  W.7, attempt 3's verifier: the loop_singular sentence, kept on one
 *  line, was cut at the 1400 px column's edge).  A kind's sentence
 *  (`eventSentence`) is prose that grows with the scene's names, so it
 *  wraps between its words; every other value stays whole on its line
 *  (round 2, M.3).  A sentence that fits its row lays out as before; one
 *  too long for it, a cord's or a coupling's as well as loop_singular's,
 *  now wraps where it was cut (W.9: W.7's verifier's minor note 1). */
export function rowParts(values: Record<string, number | string | boolean | null>, e?: EventPlace): { words: string; wraps: boolean }[] {
  const said = e ? eventSentence({ ...e, values }) !== null : false;
  return rowValues(values, e).map((words, k) => ({ words, wraps: said && k === 0 }));
}

/** The track's marks (rung M.6, the stranger's walk 3, finding 3): the
 *  events at one time share one mark, as they are drawn at one place (the
 *  shipped faults run's six events made four marks, and only the top one
 *  of each pair took the click).  The events' indices grouped by their
 *  time, each group in the file's order, the groups in the order of their
 *  first event. */
export function markGroups(times: readonly number[]): number[][] {
  const at = new Map<number, number[]>();
  const out: number[][] = [];
  times.forEach((t, k) => {
    const g = at.get(t);
    if (g) g.push(k);
    else {
      const fresh = [k];
      at.set(t, fresh);
      out.push(fresh);
    }
  });
  return out;
}

/** The event a click on a shared mark chooses: the next of its events
 *  after the one shown, in turn, else its first. */
export function nextOfMark(group: readonly number[], shown: number | null): number {
  const i = shown === null ? -1 : group.indexOf(shown);
  return group[(i + 1) % group.length] ?? group[0] ?? 0;
}

/** A mark's title: its event's line, or for a shared mark how many events
 *  it holds and each one's line. */
export function markTitle(lines: readonly string[]): string {
  if (lines.length <= 1) return lines[0] ?? "";
  return `${lines.length} events at this time (a click chooses the next):\n${lines.join("\n")}`;
}

/** The Events list's row marked as the chosen one (rung M.6, the
 *  stranger's walk 4, finding 3: choosing an event wrote it under the
 *  track and marked it in the view, but its row in the list looked like
 *  every other and said nothing to a screen reader).  The chosen event's
 *  row while its line is written under the track (`marked`: its frame
 *  shown, main.ts renderEventNote), else none; the row then carries
 *  `aria-current` and the selected rows' background. */
export function currentRow(count: number, shown: number | null, marked: boolean): number | null {
  if (!marked || shown === null || !Number.isInteger(shown)) return null;
  return shown >= 0 && shown < count ? shown : null;
}
