// What is selected (rung F.8, 1.7.0; the goal's item 5, the owner on
// 2026-11-19: "cables and springs selectable as bodies are, the selection
// shown in the side column").  Pure: main.ts keeps the selection and wires
// the surfaces, viewer.ts draws its mark; every rule they follow is here.
//
// Until this rung only a body could be selected: `S.selected` was a body's
// index (main.ts, select()), a click on a cord chose nothing (pick.ts,
// clickChooses: a cord gave null unless it was a turn wound on a drum,
// which chose the drum), and neither a cable's row nor a spring's chose
// anything (the record in rung F.8's report gives today's behaviour for
// each kind and each way of choosing).  Now the selection is a kind and an
// index, and a cable or a spring gets what a body gets:
//
// - chosen by a click in the view, a click on its row, or an event's
//   "Frame" when the event names it; a second click on the same element,
//   or Escape, lets it go (`toggled`);
// - marked in the view (viewer.ts: a body boxed, a cord or a coil
//   sleeved in the theme's selection colour) and its row highlighted;
// - read out on the info card (readout.ts: a cord's tension and length, a
//   spring's force, length and k at the frame), compared with the pinned
//   frame (compare.ts);
// - the plot's quantity by default (`plotAfterSelect`: a cord's tension, a
//   spring's force), and so the CSV export's "the plotted quantity"; the
//   read-out table carries it too (export.ts);
// - its row revealed in the column, its section unfolded and the column
//   scrolled the least distance that shows it (`revealScroll`), whichever
//   way it was chosen.  The column is never opened for it (VS Code's
//   explorer reveals the active file only while the explorer is shown):
//   at 360 px the column covers the view, and the view does not move
//   unless the user moves it (ground rule 11).
//
// Prior art (the rung's notes): three.js's editor keeps one `selected`
// that the viewport and the outliner both set and both redraw from; VS
// Code's explorer reveals (unfolds and scrolls the least distance) only a
// visible tree; Onshape's and Fusion 360's browsers highlight the entry of
// a part chosen in the graphics area.  What is different here: the
// selection names a kind beside the index (the editor's is an object), and
// a second click lets it go, as Involve's body selection did since N.6.

import type { RunEvent } from "./api";
import type { EventMark } from "./eventmark";
import { TAP_PIXELS } from "./keys";
import { quantityKey, type Quantity } from "./plot";
import { singularPin } from "./pin";
import { jointSpringOfEvent } from "./jointspring";
import { contactOfEvent } from "./contact";
import { lawOfEvent } from "./law";
import { forceOfEvent } from "./forcelaw";
import { stopOfEvent } from "./stop";

/** The kinds of element that can be selected, in the column's order. */
export const SELECTION_KINDS = ["body", "cable", "spring", "coupling", "pin", "joint_spring", "contact", "law", "force_law", "stop", "load"] as const;
export type SelectionKind = (typeof SELECTION_KINDS)[number];

/** An element selected: its kind and its index in the run's list of that
 *  kind (the summary's bodies and cables, `/api/nodes?springs=1`'s
 *  springs and, since rung U.7 of 1.12.0, `/api/nodes?couplings=1`'s
 *  couplings: the spring's peer, selected as a spring is; since rung W.7
 *  of 1.13.0, `/api/nodes?pins=1`'s pins then slots, pin.ts pinsOf's
 *  one list, its peer too; since rung X.7 of 1.14.0,
 *  `/api/nodes?joint_springs=1`'s joint springs, the spring's peer, whose
 *  rows are in Springs after the point springs'). */
export interface Selection {
  readonly kind: SelectionKind;
  readonly index: number;
}

/** Whether two selections name the same element (null: none). */
export function sameSelection(a: Selection | null, b: Selection | null): boolean {
  if (a === null || b === null) return a === b;
  return a.kind === b.kind && a.index === b.index;
}

/** The selection after choosing `next` while `cur` is selected: a second
 *  choice of the same element lets it go, as a body's name pressed again
 *  did; null lets go whatever is selected. */
export function toggled(cur: Selection | null, next: Selection | null): Selection | null {
  if (next === null || sameSelection(cur, next)) return null;
  return next;
}

/** A click or a tap on the 3-D view, as main.ts's pointerup reads it:
 *  `moved` how far the pointer went between press and release (px),
 *  `ruler` whether the ruler is on, `double` whether it was the second of
 *  a double one (keys.ts, DoubleClick), `chooses` what the pick gives
 *  under it (pick.ts, clickChooses; null: the background, nothing drawn). */
export interface ViewClick {
  readonly moved: number;
  readonly ruler: boolean;
  readonly double: boolean;
  readonly chooses: Selection | null;
}

/** The selection after a click or a tap on the view, `cur` selected and
 *  `before` what was selected before the last single click (main.ts's
 *  `beforeClick`).  In order:
 *
 *  - a press that moved past TAP_PIXELS is a drag (an orbit, a pan, a
 *    pinch), not a click: nothing changes;
 *  - the ruler on, a click picks its point and chooses nothing, lets
 *    nothing go (rung M.2);
 *  - the second click of a double one fixes the pivot and selects
 *    nothing: what the first click did is taken back (rung F.8);
 *  - else `toggled`: an element chooses it, the one chosen lets it go, and
 *    the background lets go, as Escape does.
 *
 *  Rung L.2 (1.8.0's item 2, the owner on 2026-11-25: "if the user clicks
 *  off an object, on the background, it is unselected"): until then a
 *  click on nothing changed nothing (main.ts called `choose` only when
 *  the pick gave an element).  Prior art (the rung's notes): three.js's
 *  editor selects null on a click that hits nothing; Blender's "deselect
 *  on nothing".  With it a double-click on the background keeps the
 *  selection: its first click lets go, its second gives `before` back. */
export function clickSelection(cur: Selection | null, before: Selection | null, click: ViewClick): Selection | null {
  if (click.moved > TAP_PIXELS || click.ruler) return cur;
  if (click.double) return before;
  return toggled(cur, click.chooses);
}

/** `sel` if it names an element the run has (`counts`: how many of each
 *  kind), else null. */
export function validSelection(sel: Selection | null, counts: Readonly<Record<SelectionKind, number>>): Selection | null {
  if (!sel || !SELECTION_KINDS.includes(sel.kind)) return null;
  return Number.isInteger(sel.index) && sel.index >= 0 && sel.index < counts[sel.kind] ? sel : null;
}

/** A selection as a short key ("cable:0"), or "" for none: the test hook's
 *  and the rows' data attribute. */
export function selectionKey(sel: Selection | null): string {
  return sel ? `${sel.kind}:${sel.index}` : "";
}

/** The index selected of `kind`, or null when nothing of that kind is. */
export function selectedOf(sel: Selection | null, kind: SelectionKind): number | null {
  return sel && sel.kind === kind ? sel.index : null;
}

/** The class a joint spring's row carries in Springs (rung X.7), which
 *  tells it from a point spring's row in the same list. */
export const JOINT_SPRING_ROW = "joint-spring";

/** A kind's rows in the column, as a selector: its list's items, a point
 *  spring's those of Springs that are not a joint spring's and a joint
 *  spring's those that are (rung X.7: two kinds' rows in one list, each
 *  indexed in its own kind's order). */
export function kindRows(kind: SelectionKind): string {
  const list = kindSection(kind).list;
  if (kind === "spring") return `#${list} .component-item:not(.${JOINT_SPRING_ROW})`;
  if (kind === "joint_spring") return `#${list} .component-item.${JOINT_SPRING_ROW}`;
  return `#${list} .component-item`;
}

/** Where a kind's rows are in the column: the list's id and its section
 *  header's (index.html), the section a selection unfolds. */
export function kindSection(kind: SelectionKind): { list: string; head: string } {
  switch (kind) {
    case "body":
      return { list: "bodyList", head: "secBodies" };
    case "cable":
      return { list: "cableList", head: "secCables" };
    case "spring":
      return { list: "springList", head: "secSprings" };
    case "coupling":
      return { list: "couplingList", head: "secCouplings" };
    case "pin":
      return { list: "pinList", head: "secPins" };
    // rung X.7: a joint spring's row is in Springs, after the point springs'
    case "joint_spring":
      return { list: "springList", head: "secSprings" };
    // rung Y.8: a contact's row in Contacts, after the Pins
    case "contact":
      return { list: "contactList", head: "secContacts" };
    // rung Z.7: a law's row in Laws, after the Contacts
    case "law":
      return { list: "lawList", head: "secLaws" };
    // rung AD.7: a force law's row in Force laws, after the Laws
    case "force_law":
      return { list: "forceList", head: "secForces" };
    // rung AH.1: a stop's row in Stops, after the Force laws
    case "stop":
      return { list: "stopList", head: "secStops" };
    // rung AN.11 (attempt 4): a load's row in Loads, after the Stops
    case "load":
      return { list: "loadList", head: "secLoads" };
  }
}

/** A law's index in the plot's law series (the turns' `meta.laws` order)
 *  and whether its `body_b`'s coordinate is a slide's, or null where the
 *  series does not name it (rung Z.7). */
export type LawPlotIndex = (k: number) => { index: number; linear: boolean } | null;

/** A force law's index in the plot's force law series (the turns'
 *  `meta.forces` order), or null where the series does not name it (rung
 *  AD.7). */
export type ForcePlotIndex = (k: number) => number | null;

/** A stop's index in the plot's stop series (the turns' joints'
 *  `meta.stops` order, by its name), or null where the series does not name
 *  it (rung AH.1). */
export type StopPlotIndex = (k: number) => number | null;

/** A load's quantity in the plot (rung AN.11, attempt 4: its force from
 *  the scene's table, plot.ts's `load`), or null where none is offered. */
export type LoadPlot = (k: number) => Quantity | null;

/** A contact's index in the plot's contact series (the turns'
 *  `meta.contacts` order), or null where the series does not name it
 *  (rung Y.8). */
export type ContactPlotIndex = (k: number) => number | null;

/** A joint spring's index in the plot's joint spring series (the turns'
 *  `meta.joint_springs` order) and whether its joint is linear (a slide's
 *  or a screw's: its moment a force), or null where the series does not
 *  name it (rung X.7). */
export type JointSpringPlotIndex = (k: number) => { index: number; linear: boolean } | null;

/** A coupling's index in the plot's coupling series (the turns'
 *  `meta.couplings` order) and whether its driven body slides (its force
 *  a force, else a torque: plot.ts PlotCoupling), or null where the
 *  series does not name it (rung U.7). */
export type CouplingPlotIndex = (k: number) => { index: number; linear: boolean } | null;

/** A pin's or slot's index in the plot's pin series (the turns' `pins`
 *  then `slots`, pin.ts decodePins' order), its kind and its components
 *  (a pin's two, a slot's one), or null where the series does not name it
 *  (rung W.7). */
export type PinPlotIndex = (k: number) => { index: number; kind: "pin" | "slot"; components: number } | null;

/** A pin's quantities in the plot's terms: a pin's component `c` of its
 *  `pin_reaction`, a slot's `slot_reaction` (rung W.7). */
export function pinQuantity(at: { index: number; kind: "pin" | "slot" }, c: number): Quantity {
  return at.kind === "pin" ? { kind: "pin_reaction", pin: at.index, component: c } : { kind: "slot_reaction", pin: at.index };
}

// ---- the plot's default ----------------------------------------------------------

/** The quantity a selection plots by default: a cord's tension (the most
 *  along it, the plot's own), a spring's force; a body none (its read-out
 *  gives its coordinate, and a body's selection leaves the plot as 1.6.0
 *  did). `springPlotIndex` maps a spring's index in the column to its
 *  index in the plot's spring series (the turns' `meta.springs` order),
 *  null where the series does not name it. */
export function plotDefault(
  sel: Selection | null,
  springPlotIndex: (k: number) => number | null = (k) => k,
  couplingPlotIndex: CouplingPlotIndex = () => null,
  pinPlotIndex: PinPlotIndex = () => null,
  jointSpringPlotIndex: JointSpringPlotIndex = () => null,
  contactPlotIndex: ContactPlotIndex = () => null,
  lawPlotIndex: LawPlotIndex = () => null,
  forcePlotIndex: ForcePlotIndex = () => null,
  stopPlotIndex: StopPlotIndex = () => null,
  loadPlot: LoadPlot = () => null,
): Quantity | null {
  if (!sel) return null;
  if (sel.kind === "cable") return { kind: "tension", cable: sel.index };
  if (sel.kind === "spring") {
    const k = springPlotIndex(sel.index);
    return k === null ? null : { kind: "spring_force", spring: k };
  }
  // rung U.7: a coupling's force or torque, as a spring's force
  if (sel.kind === "coupling") {
    const c = couplingPlotIndex(sel.index);
    return c === null ? null : { kind: "coupling_force", coupling: c.index, linear: c.linear };
  }
  // rung W.7: a pin's first component of its reaction, a slot's one
  if (sel.kind === "pin") {
    const at = pinPlotIndex(sel.index);
    return at === null ? null : pinQuantity(at, 0);
  }
  // rung X.7: a joint spring's moment, as a spring's force
  if (sel.kind === "joint_spring") {
    const at = jointSpringPlotIndex(sel.index);
    return at === null ? null : { kind: "joint_spring_moment", spring: at.index, linear: at.linear };
  }
  // rung Y.8: a contact's normal force, as a spring's force
  if (sel.kind === "contact") {
    const at = contactPlotIndex(sel.index);
    return at === null ? null : { kind: "contact_normal", contact: at };
  }
  // rung Z.7: a law's force, as a contact's normal force
  if (sel.kind === "law") {
    const at = lawPlotIndex(sel.index);
    return at === null ? null : { kind: "law_force", law: at.index, linear: at.linear };
  }
  // rung AD.7: a force law's force, as a spring's
  if (sel.kind === "force_law") {
    const at = forcePlotIndex(sel.index);
    return at === null ? null : { kind: "force_law_force", force: at };
  }
  // rung AH.1: a stop's force (its `stop_force`), as a contact's normal force
  if (sel.kind === "stop") {
    const at = stopPlotIndex(sel.index);
    return at === null ? null : { kind: "stop", stop: at };
  }
  // rung AN.11 (attempt 4): a load's force, from the scene's table
  if (sel.kind === "load") return loadPlot(sel.index);
  return null;
}

/** The quantities of the plot's menu a selection reads out over the run
 *  (their keys): a cord's tension, and its twisted segments' twist and
 *  helix length (rung J.7, 1.9.0: a twisted segment is carried by its
 *  cord, selected as it; `twistPlotIndices` maps a cord's index to its
 *  twisted segments' in the plot's series, none where it has none or the
 *  series does not name them); a spring's force and length; a body's none
 *  (its own are every body's read-out already).  The read-out table of the
 *  CSV export carries them (export.ts, tableColumns). */
export function selectionQuantities(
  sel: Selection | null,
  springPlotIndex: (k: number) => number | null = (k) => k,
  twistPlotIndices: (cable: number) => readonly number[] = () => [],
  runnerPlotIndices: (cable: number) => readonly number[] = () => [],
  couplingPlotIndex: CouplingPlotIndex = () => null,
  pinPlotIndex: PinPlotIndex = () => null,
  jointSpringPlotIndex: JointSpringPlotIndex = () => null,
  contactPlotIndex: ContactPlotIndex = () => null,
  lawPlotIndex: LawPlotIndex = () => null,
  forcePlotIndex: ForcePlotIndex = () => null,
  stopPlotIndex: StopPlotIndex = () => null,
  loadPlot: LoadPlot = () => null,
): string[] {
  if (!sel) return [];
  if (sel.kind === "cable")
    return [
      quantityKey({ kind: "tension", cable: sel.index }),
      ...twistPlotIndices(sel.index).flatMap((k) => [quantityKey({ kind: "twist_angle", twist: k }), quantityKey({ kind: "twist_length", twist: k })]),
      // rung K.8: and its runners' place, friction and normal force
      ...runnerPlotIndices(sel.index).flatMap((k) => [quantityKey({ kind: "runner_z", runner: k }), quantityKey({ kind: "runner_friction", runner: k }), quantityKey({ kind: "runner_normal", runner: k })]),
    ];
  if (sel.kind === "spring") {
    const k = springPlotIndex(sel.index);
    return k === null ? [] : [quantityKey({ kind: "spring_force", spring: k }), quantityKey({ kind: "spring_length", spring: k })];
  }
  // rung U.7: a coupling's force, d and loss
  if (sel.kind === "coupling") {
    const c = couplingPlotIndex(sel.index);
    return c === null ? [] : [quantityKey({ kind: "coupling_force", coupling: c.index, linear: c.linear }), quantityKey({ kind: "coupling_d", coupling: c.index, linear: c.linear }), quantityKey({ kind: "coupling_loss", coupling: c.index })];
  }
  // rung W.7: a pin's or slot's every component
  if (sel.kind === "pin") {
    const at = pinPlotIndex(sel.index);
    if (at === null) return [];
    const out: string[] = [];
    for (let c = 0; c < at.components; c++) out.push(quantityKey(pinQuantity(at, c)));
    return out;
  }
  // rung X.7: a joint spring's moment and its joint's coordinate
  if (sel.kind === "joint_spring") {
    const at = jointSpringPlotIndex(sel.index);
    return at === null ? [] : [quantityKey({ kind: "joint_spring_moment", spring: at.index, linear: at.linear }), quantityKey({ kind: "joint_spring_q", spring: at.index, linear: at.linear })];
  }
  // rung Y.8: a contact's normal force, friction and gap
  if (sel.kind === "contact") {
    const at = contactPlotIndex(sel.index);
    return at === null ? [] : [quantityKey({ kind: "contact_normal", contact: at }), quantityKey({ kind: "contact_friction", contact: at }), quantityKey({ kind: "contact_gap", contact: at })];
  }
  // rung Z.7: a law's force, gap and friction
  if (sel.kind === "law") {
    const at = lawPlotIndex(sel.index);
    return at === null ? [] : [quantityKey({ kind: "law_force", law: at.index, linear: at.linear }), quantityKey({ kind: "law_gap", law: at.index, linear: at.linear }), quantityKey({ kind: "law_friction", law: at.index })];
  }
  // rung AD.7: a force law's force and length, as a spring's
  if (sel.kind === "force_law") {
    const at = forcePlotIndex(sel.index);
    return at === null ? [] : [quantityKey({ kind: "force_law_force", force: at }), quantityKey({ kind: "force_law_length", force: at })];
  }
  // rung AH.1: a stop's force
  if (sel.kind === "stop") {
    const at = stopPlotIndex(sel.index);
    return at === null ? [] : [quantityKey({ kind: "stop", stop: at })];
  }
  // rung AN.11 (attempt 4): a load's force
  if (sel.kind === "load") {
    const q = loadPlot(sel.index);
    return q === null ? [] : [quantityKey(q)];
  }
  return [];
}

/** What the plot shows after a selection changes: `plot` the quantity
 *  (null: nothing), `auto` whether the selection put it there.  A quantity
 *  the user chose from the menu (`auto` false, `current` not null) is
 *  never replaced.  Otherwise the plot takes the selection's default when
 *  the menu offers it (`offered`, by quantity key), else nothing: letting
 *  the selection go, or choosing a body, takes back what the last
 *  selection put there. */
export function plotAfterSelect(
  sel: Selection | null,
  current: Quantity | null,
  auto: boolean,
  offered: (key: string) => boolean,
  springPlotIndex?: (k: number) => number | null,
  couplingPlotIndex?: CouplingPlotIndex,
  pinPlotIndex?: PinPlotIndex,
  jointSpringPlotIndex?: JointSpringPlotIndex,
  contactPlotIndex?: ContactPlotIndex,
  lawPlotIndex?: LawPlotIndex,
  forcePlotIndex?: ForcePlotIndex,
  stopPlotIndex?: StopPlotIndex,
  loadPlot?: LoadPlot,
): { plot: Quantity | null; auto: boolean } {
  if (current !== null && !auto) return { plot: current, auto: false };
  const d = plotDefault(sel, springPlotIndex, couplingPlotIndex, pinPlotIndex, jointSpringPlotIndex, contactPlotIndex, lawPlotIndex, forcePlotIndex, stopPlotIndex, loadPlot);
  if (d && offered(quantityKey(d))) return { plot: d, auto: true };
  return { plot: null, auto: false };
}

// ---- the reveal -----------------------------------------------------------------

/** The column's scroll that shows a row (`row`, its top and bottom on the
 *  page) inside the scrolled box (`box`, its top and bottom) moving the
 *  least distance, from `scrollTop`: unchanged when the row is in sight
 *  already, else its top brought to the box's top (a row above, or one
 *  taller than the box) or its bottom to the box's bottom.  The box's own
 *  scroll, never the page's.
 *
 *  `max` is the box's largest scroll (scrollHeight - clientHeight) and
 *  `cue` the height of the "more below" cue (layout.ts, moreBelow;
 *  style.css .scroll-more), which lies over the box's bottom while there
 *  is more below, within `slack` px (moreBelow's): a row under it is not
 *  in sight (rung F.8's screenshot at 1400 x 250: the last spring's row
 *  revealed under the cue).  So the row's bottom is brought to the cue's
 *  top, and where what is left below it is no more than the cue, the box
 *  is scrolled to its end, where the cue is gone. */
export function revealScroll(row: { top: number; bottom: number }, box: { top: number; bottom: number }, scrollTop: number, opt: { max?: number; cue?: number; slack?: number } = {}): number {
  const max = opt.max ?? Infinity;
  const cue = opt.cue ?? 0;
  const slack = opt.slack ?? 2;
  const covered = (top: number): number => (max - top > slack ? cue : 0);
  const height = row.bottom - row.top;
  if (row.top >= box.top && row.bottom <= box.bottom - covered(scrollTop)) return scrollTop;
  if (row.top < box.top || height > box.bottom - box.top - cue) return Math.min(max, Math.max(0, scrollTop - (box.top - row.top)));
  const down = scrollTop + (row.bottom - (box.bottom - cue));
  return max - down <= cue ? max : Math.min(max, down);
}

// ---- an event's "Frame" -----------------------------------------------------------

/** What framing an event selects: the spring its `spring` value names (the
 *  one value that names a spring: `spring_travel`, crates/monitors
 *  route.rs, whose `where` is the spring's body), else the cord its mark is
 *  on (eventmark.ts; a `twist_slack` names its twisted segment's cord, which
 *  carries it, rung J.7), else nothing.  An event that names only a body (a
 *  joint's) selects nothing: framing it boxes the body, as
 *  before.  `where` is never matched against the springs' names: a name is
 *  unique only within its own kind (validate.rs, duplicate, per list), so a
 *  body or a cable may share a spring's name, and no monitor writes a
 *  spring's name there (attempt 2 of rung F.8: a joint's event on a body
 *  named as a spring was, selected that spring).  Since rung U.7 (1.12.0)
 *  the coupling its `coupling` value names (`coupling_band`, whose `where`
 *  is its driven body), by the same rule: by that value alone; since rung
 *  W.7 (1.13.0) the first pin or slot a `loop_singular`'s `pins` value
 *  names (the loop's, joined by `|`; its `where` is the first's body_a),
 *  by that value alone too; since rung X.7 (1.14.0) the joint spring a
 *  `spring_travel`'s `spring` value names (its `where` the spring's body),
 *  a spring's name being unique across the point and the joint springs
 *  (one `springs[]` list).  Since rung AH.1 (1.23.0) the stop a
 *  `joint_past_stop`'s `stop` value names (its `where` the stop's body_b),
 *  by that value alone; a stop the run does not list selects nothing, as
 *  before.  Since rung AI.4 (1.24.0) a `friction_regularized` names the
 *  row it softened by its element's value (`contact`, `law`, `coupling`)
 *  and is selected by it through the same rules, kind-free; one naming a
 *  joint's friction selects nothing, its body boxed at Frame. */
export function eventSelection(
  e: RunEvent | null | undefined,
  mark: EventMark | null,
  springNames: readonly string[],
  couplingNames: readonly string[] = [],
  pinNames: readonly string[] = [],
  jointSpringNames: readonly string[] = [],
  contactNames: readonly string[] = [],
  lawNames: readonly string[] = [],
  forceNames: readonly string[] = [],
  stopNames: readonly string[] = [],
): Selection | null {
  if (!e) return null;
  // rung AH.1: a stop's event (joint_past_stop) by its `stop` value alone
  const st = stopOfEvent(e.kind, e.values, stopNames);
  if (st >= 0) return { kind: "stop", index: st };
  // rung AD.7: a force law's event (magnet_release, bumper_strike) by its
  // `force_law` value alone (its `where` is body_a)
  const fl = forceOfEvent(e.values, forceNames);
  if (fl >= 0) return { kind: "force_law", index: fl };
  // rung Z.7: a law's event (law_open, law_close, law_past) by its `law`
  // value alone (its `where` is body_b)
  const lw = lawOfEvent(e.values, lawNames);
  if (lw >= 0) return { kind: "law", index: lw };
  // rung Y.8: a contact's event (contact_close, contact_open,
  // contact_past) by its `contact` value alone (its `where` is body_a)
  const ct = contactOfEvent(e.values, contactNames);
  if (ct >= 0) return { kind: "contact", index: ct };
  const named = typeof e.values?.spring === "string" ? e.values.spring : null;
  const k = named === null ? -1 : springNames.indexOf(named);
  if (k >= 0) return { kind: "spring", index: k };
  const js = jointSpringOfEvent(e.values, jointSpringNames);
  if (js >= 0) return { kind: "joint_spring", index: js };
  const coupled = typeof e.values?.coupling === "string" ? e.values.coupling : null;
  const c = coupled === null ? -1 : couplingNames.indexOf(coupled);
  if (c >= 0) return { kind: "coupling", index: c };
  const p = e.kind === "loop_singular" ? singularPin(e.values?.pins, pinNames) : -1;
  if (p >= 0) return { kind: "pin", index: p };
  if (mark && mark.cable !== null) return { kind: "cable", index: mark.cable };
  return null;
}

/** The read-out's hint while nothing is selected (index.html writes
 *  1.6.0's; main.ts sets this one).  It sits in the run's card, whose size
 *  at the opening decides the free part the home view is fitted to
 *  (camera.ts largestFree: the part with the largest least side): a hint
 *  that wrapped to one more line moved the home view of spring.spec.ts's
 *  "the view does not move when the springs load" (rung F.8's record:
 *  51.01 against 51.94 in the camera's x), and one that widened the card
 *  moved the relay's in view.spec.ts (rung W.7).  Until rung AH.6 it was
 *  held no longer than index.html's, so it named five kinds; since AH.6 it
 *  names nine kinds a click reads, the contact, the runner, the screw and
 *  the joint spring among them (goal-v1.23.0's item 3; the law, the force
 *  law and the stop, which a click also reads, it leaves to their rows) and wraps within the width
 *  1.22.0's hint took (`HINT_WIDTH_OF`), so the card keeps its width: at
 *  1400 x 900 a docs example's free part is the one beside the card, its
 *  width the card's, and the example opens as it did (AH.6's record, 0 px
 *  outside the card); where the part above the card is the larger (1000 x
 *  700) the card's one more line moves the home view, as view.spec.ts
 *  records. */
export const READOUT_HINT = "Click a body, cable, spring, coupling, pin, contact, runner, screw or joint spring to read it.";

/** The hint whose width the card keeps (rung AH.6): 1.22.0's
 *  READOUT_HINT, measured unwrapped at the hint's own font when the page
 *  starts (main.ts), the new hint's max-width set to it in `em` so a text
 *  size change scales it with the hint. */
export const HINT_WIDTH_OF = "Click a body, cable, spring, coupling or pin to read it.";

/** A width in pixels as `em` of a font `fontPx` pixels high (the CSS
 *  max-width the hint takes), or null where either is not a size. */
export function hintWidthEm(widthPx: number, fontPx: number): string | null {
  return widthPx > 0 && fontPx > 0 && Number.isFinite(widthPx) && Number.isFinite(fontPx) ? `${widthPx / fontPx}em` : null;
}

/** The words for what is selected, for the read-out's clear button
 *  ("clear the selected cable"). */
export function clearWords(sel: Selection | null): string {
  return sel ? `clear the selected ${sel.kind.replace("_", " ")}` : "clear the selection";
}
