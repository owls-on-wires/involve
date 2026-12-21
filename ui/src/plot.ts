// One quantity plotted over the run, in a strip under the timeline (rung
// N.6, the audit's F-2).  Pure: which quantities there are, each one's
// value at a frame, the strip's range and its line; main.ts draws the
// line (an SVG path) and the playhead, and reads a value at the pointer.
//
// Why.  A mechanism's claims are about a quantity over time - when a body
// lands on its stop and what a cord's tension does then, whether a
// pulling cord carries the friction's share more throughout - and before
// this the only way to see one was to step frame by frame with the
// pointer on a hairline (REPORT.md, F-2).  The ruling's smallest form:
// one strip, one quantity, the playhead shared with the timeline, a value
// read at the pointer.  No second plot, no axes editor, no export.
//
// The quantities.  A cord's tension: the most along it at each frame (its
// segments' tensions in the frame, as the timeline's frames carry them; a
// tendon cord's spans differ across a wrap by friction, so one number a
// frame is the largest, as the cable list's "peak" is over the run).  A
// moving body's coordinate and speed (readout.ts: from the frames); its
// drive and each stop's force, where the run's tendon.npz holds them
// (readout.ts, /api/turns?joints=1).  A spring's force and length (rung
// F.6, 1.7.0: the peer rule, a spring plotted where a cord is), each
// tendon.npz's own number a frame through /api/turns?springs=1 (frames.ts),
// once the first chunk has named the run's springs.  Values are in the
// units shown (mm, deg, N, N m; a spring's length as a slide's travel, in
// the settings' length), so the strip's labels and the read-out agree.
// Which tendon.npz array each quantity shows, and why the others are not
// plotted, is plotted.ts.
//
// Frames not loaded yet are gaps in the line, never zeros: the strip fills
// in as the chunks arrive.

import type { FrameSprings, SpringsMeta } from "./api";
import { bodyCoordinate, coordinateUnit, fmtDrive, fmtNumber, hasJoint, isLinear, shownCoordinate, solverRate, speedAt, type JointBody, type JointsMeta, type V3 } from "./readout";
import { formatNewtons } from "./tension";
import { forceAt, forceSize } from "./loads";
import { dirWords } from "./pin";
import { reactionSize, type FrameReactions } from "./reaction";
import { coordKind, coordLabel, coordName, type CoordsBody, type FrameCoords } from "./coords";
import { forceUnitName, type Units } from "./units";

/** What is plotted. */
export type Quantity =
  | { kind: "tension"; cable: number }
  | { kind: "coordinate"; body: number }
  | { kind: "speed"; body: number }
  | { kind: "drive"; body: number; dof: number; coord?: string; linear?: boolean }
  | { kind: "stop"; stop: number }
  // rung AN.11 (attempt 4): a load's force, |F| from the scene's table read
  // as the solver reads it at each frame's time (loads.ts forceAt): an
  // input the scene holds, not a series of the run's, so the quantity
  // carries its table and no frame need be loaded to read it
  | { kind: "load"; load: number; force: readonly (readonly [number, number, number, number])[] }
  | { kind: "spring_force"; spring: number }
  | { kind: "spring_length"; spring: number }
  | { kind: "twist_angle"; twist: number }
  | { kind: "twist_length"; twist: number }
  | { kind: "runner_z"; runner: number }
  | { kind: "runner_friction"; runner: number }
  | { kind: "runner_normal"; runner: number }
  | { kind: "coupling_force"; coupling: number; linear: boolean }
  | { kind: "coupling_d"; coupling: number; linear: boolean }
  | { kind: "coupling_loss"; coupling: number }
  | { kind: "pin_reaction"; pin: number; component: number }
  | { kind: "slot_reaction"; pin: number }
  | { kind: "screw_turn"; screw: number }
  | { kind: "screw_torque"; screw: number }
  | { kind: "joint_spring_moment"; spring: number; linear: boolean }
  | { kind: "joint_spring_q"; spring: number; linear: boolean }
  | { kind: "contact_normal"; contact: number }
  | { kind: "contact_friction"; contact: number }
  | { kind: "contact_gap"; contact: number }
  | { kind: "law_force"; law: number; linear: boolean }
  | { kind: "law_gap"; law: number; linear: boolean }
  | { kind: "law_friction"; law: number }
  | { kind: "force_law_force"; force: number }
  | { kind: "force_law_length"; force: number }
  | { kind: "reaction_force"; reaction: number }
  | { kind: "reaction_moment"; reaction: number }
  | { kind: "coord"; body: number; series: number; coord: number; name: string }
  | { kind: "coord_rate"; body: number; series: number; coord: number; name: string };

/** A body of more than one coordinate's quantities (rung AC.9, 1.19.0: the
 *  hinge's peer surfaces, each coordinate plotted and exported), named
 *  after what tendon.npz's `q` and `v` columns hold for it: each
 *  coordinate (rad on a turn, m on a travel: coords.ts coordKind) and its
 *  rate; `body` in a quantity is the body's index in the summary, `series`
 *  its index in the run's coords series (`/api/turns?coords=1`, the store's
 *  `coordsBodies`), `coord` the column's index in its q and `name` the
 *  coordinate's name. */
export const COORD_KINDS = ["coord", "coord_rate"] as const;

/** A body's joint reaction's quantities (rung AA.7, 1.17.0: plotted and
 *  exported, the cord's tension's and the contact's peer surfaces), named
 *  after tendon.npz's arrays: the force the body's parent (or the world)
 *  exerts on it through its joint and that force's moment about the
 *  joint's point, each plotted at its size (the world vector's length:
 *  reaction.ts reactionSize, the rule of a contact's friction); `reaction`
 *  in a quantity is the body's index in the run's series (the store's
 *  `reactionNames`, meta.reactions: every body of the scene). */
export const REACTION_KINDS = ["reaction_force", "reaction_moment"] as const;

/** A law's quantities (rung Z.7, 1.16.0: plotted and exported, the
 *  contact's peer surfaces), named after tendon.npz's arrays: its force on
 *  `body_b`'s coordinate (a force on a slide, a moment on a hinge:
 *  `linear`), its gap (in `body_b`'s unit) and its friction at the point
 *  (a force); `law` in a quantity is its index in the run's series (the
 *  store's `lawNames`, meta.laws). */
export const LAW_KINDS = ["law_force", "law_gap", "law_friction"] as const;

/** A force law's quantities (rung AD.7, 1.20.0: plotted and exported, the
 *  spring's peer surfaces), named after tendon.npz's arrays: its force
 *  along its line (N, a pull positive) and its length between its points
 *  (a magnet's gap, in the settings' length); `force` in a quantity is its
 *  index in the run's series (the store's `forceNames`, meta.forces). */
export const FORCE_LAW_KINDS = ["force_law_force", "force_law_length"] as const;

/** A law as the plot names it (rung Z.7): its name in the series' order
 *  and whether its `body_b`'s coordinate is a slide's (its force a force,
 *  its gap a length) or a hinge's (a moment, an angle). */
export interface PlotLaw {
  name: string;
  linear: boolean;
}

/** A contact's quantities (rung Y.8, 1.15.0: plotted and exported, the
 *  spring's peer surfaces), named after tendon.npz's arrays: its normal
 *  force, its friction's size (the world vector's length) and its gap;
 *  `contact` in a quantity is its index in the run's series (the store's
 *  `contactNames`, meta.contacts). */
export const CONTACT_KINDS = ["contact_normal", "contact_friction", "contact_gap"] as const;

/** The screws and the joint springs as the plot names them (rung X.7,
 *  1.14.0), in the run's series order (`/api/turns?screws=1&
 *  joint_springs=1`: meta.screws, each screw's body, and meta.joint_springs,
 *  the store's `screwNames` and `jointSpringNames`); `screw` and `spring`
 *  in a quantity are these indices.  A joint spring on a slide or a screw
 *  is `linear`: its moment a force, its q a length. */
export interface PlotScrewParts {
  screws: readonly string[];
  jointSprings: readonly { name: string; linear: boolean }[];
}

/** A screw's and a joint spring's quantities (rung X.7: plotted and
 *  exported, the slide's and the spring's peer surfaces), named after
 *  tendon.npz's arrays. */
export const SCREW_KINDS = ["screw_turn", "screw_torque", "joint_spring_moment", "joint_spring_q"] as const;

/** A pin or a slot as the plot names it (rung W.7, 1.13.0): its kind,
 *  its name and its normals (unit, the world at the scene's pose), in the
 *  run's series order (`/api/turns?pins=1`'s pins then slots, the store's
 *  `pinSeries`); `pin` in a quantity is this index. */
export interface PlotPin {
  kind: "pin" | "slot";
  name: string;
  normals: readonly (readonly number[])[];
}

/** A pin's and a slot's quantities (rung W.7: plotted per component and
 *  exported, the spring's peer surfaces), named after tendon.npz's
 *  arrays. */
export const PIN_KINDS = ["pin_reaction", "slot_reaction"] as const;

/** A coupling as the plot names it (rung U.7, 1.12.0): its name and
 *  whether its driven body (`body_b`) slides, which makes its force a
 *  force (N) and its d a length, else a torque (N m) and an angle; in the
 *  run's series order (tendon.npz `meta.couplings`, the store's
 *  `couplingNames`). */
export interface PlotCoupling {
  name: string;
  linear: boolean;
}

/** A coupling's three quantities (rung U.7: plotted per coupling and
 *  exported, the spring's peer surfaces). */
export const COUPLING_KINDS = ["coupling_force", "coupling_d", "coupling_loss"] as const;

/** A runner as the plot names it (rung K.8, 1.10.0): its cord's name and
 *  its node, in the run's series order (tendon.npz `meta.runners`, the
 *  store's `runnerNames`). */
export interface PlotRunner {
  name: string;
  cable: string;
  node: number;
}

/** A runner's three quantities (rung K.8; the owner's ruling (a) on K.8's
 *  question 4: plotted per runner and exported). */
export const RUNNER_KINDS = ["runner_z", "runner_friction", "runner_normal"] as const;

/** A twisted segment as the plot names it (rung J.7, 1.9.0): its cord's
 *  name, in the run's series order (tendon.npz `meta.twists`, the store's
 *  `twistNames`), matched to `/api/nodes?twists=1` by its name. */
export interface PlotTwist {
  name: string;
  cable: string;
}

/** Radians a turn: the twist angle (tendon.npz `twist_angle`, rad) is
 *  plotted in turns, as the tube's tooltip says it (twist.ts twistTip). */
export const RAD_PER_TURN = 2 * Math.PI;

export interface QuantityOption {
  key: string;
  label: string;
  quantity: Quantity;
}

export function quantityKey(q: Quantity): string {
  switch (q.kind) {
    case "tension":
      return `tension:${q.cable}`;
    case "coordinate":
    case "speed":
      return `${q.kind}:${q.body}`;
    case "drive":
      // rung AC.9: a drive on one of a body's several coordinates keyed by
      // it (gimbal's two drives on Platform shared `drive:2`); every other
      // drive's key is as it was
      return q.coord === undefined ? `drive:${q.body}` : `drive:${q.body}:${q.coord}`;
    case "coord":
    case "coord_rate":
      return `${q.kind}:${q.body}:${q.coord}`;
    case "stop":
      return `stop:${q.stop}`;
    case "load":
      return `load:${q.load}`;
    case "spring_force":
    case "spring_length":
      return `${q.kind}:${q.spring}`;
    case "twist_angle":
    case "twist_length":
      return `${q.kind}:${q.twist}`;
    case "runner_z":
    case "runner_friction":
    case "runner_normal":
      return `${q.kind}:${q.runner}`;
    case "coupling_force":
    case "coupling_d":
    case "coupling_loss":
      return `${q.kind}:${q.coupling}`;
    case "pin_reaction":
      return `${q.kind}:${q.pin}:${q.component}`;
    case "slot_reaction":
      return `${q.kind}:${q.pin}`;
    case "screw_turn":
    case "screw_torque":
      return `${q.kind}:${q.screw}`;
    case "joint_spring_moment":
    case "joint_spring_q":
      return `${q.kind}:${q.spring}`;
    case "contact_normal":
    case "contact_friction":
    case "contact_gap":
      return `${q.kind}:${q.contact}`;
    case "law_force":
    case "law_gap":
    case "law_friction":
      return `${q.kind}:${q.law}`;
    case "force_law_force":
    case "force_law_length":
      return `${q.kind}:${q.force}`;
    case "reaction_force":
    case "reaction_moment":
      return `${q.kind}:${q.reaction}`;
  }
}

/** What the plot's values are kept under between renders: the run (its
 *  generation), the quantity, the frames loaded, and the units, since the
 *  values are in the units shown.  The closing walk-through, round 3,
 *  item 1: the key held no units, so after Settings > Lengths = in the
 *  strip's labels kept the millimetres ("max 60.000 in") while the value
 *  at the playhead, made afresh, read 2.3622 in. */
export function seriesKey(generation: number, q: Quantity, loaded: number, u: Units): string {
  return `${generation}|${quantityKey(q)}|${loaded}|${u.length},${u.lengthDigits}|${u.force},${u.forceDigits}|${u.time},${u.timeDigits}`;
}

/** What the plot's menu is made again on a change of: each option's key
 *  and its words.  The words carry the unit ("Car: travel, mm"), so a
 *  change of unit makes the menu again (round 3, item 1: it kept "mm"
 *  and "N" while the strip and the read-out had moved to in and lbf). */
export function menuKey(opts: readonly QuantityOption[]): string {
  return ["none", ...opts.map((o) => `${o.key}=${o.label}`)].join("|");
}

/** The menu: every cord's tension, then where the run's springs are
 *  known (`springs`, null: none, or the server refused them; rung F.6)
 *  each spring's force and length, where its twisted segments are known
 *  (`twists`, the series' order; rung J.7) each one's twist and helix
 *  length after its cord's peers, every moving body's coordinate and
 *  speed, and where the run's joints are known (`meta`, null: none) each
 *  driven body's drive and each stop's force. */
export function quantityOptions(
  bodies: JointBody[],
  cables: { name: string }[],
  meta: JointsMeta | null,
  springs: SpringsMeta | null = null,
  twists: readonly PlotTwist[] | null = null,
  runners: readonly PlotRunner[] | null = null,
  couplings: readonly PlotCoupling[] | null = null,
  pins: readonly PlotPin[] | null = null,
  screwParts: PlotScrewParts | null = null,
  contacts: readonly string[] | null = null,
  laws: readonly PlotLaw[] | null = null,
  reactions: readonly string[] | null = null,
  coordsBodies: readonly CoordsBody[] | null = null,
  forces: readonly string[] | null = null,
  loads: readonly { name: string; body: string; force: readonly (readonly [number, number, number, number])[] }[] | null = null,
): QuantityOption[] {
  const out: QuantityOption[] = [];
  const add = (quantity: Quantity, label: string): void => {
    out.push({ key: quantityKey(quantity), label, quantity });
  };
  const F = forceUnitName();
  const torque = F === "lbf" ? "lbf in" : "N m";
  cables.forEach((c, j) => add({ kind: "tension", cable: j }, `${c.name}: tension, the largest along it, ${F}`));
  // a spring beside the cords, its peer (the length in the settings' unit,
  // as a slide's travel)
  springs?.names.forEach((name, k) => {
    add({ kind: "spring_force", spring: k }, `${name}: spring force, ${F}`);
    add({ kind: "spring_length", spring: k }, `${name}: spring length, ${coordinateUnit("slide")}`);
  });
  // a twisted segment by its cord's name (rung J.7: it is carried by its
  // cord, which names it everywhere in the viewer), its twist in turns and
  // its helix length in the settings' length, as a spring's
  // a sleeve's several segments each by its segment too (rung K.8: a
  // route of twisted segments over runners; its name `cable:k`)
  twists?.forEach((t, k) => {
    const many = twists.filter((x) => x.cable === t.cable).length > 1;
    const who = many ? `${t.cable}, segment ${t.name.slice(t.name.lastIndexOf(":") + 1)}` : t.cable;
    add({ kind: "twist_angle", twist: k }, `${who}: twist, turns`);
    add({ kind: "twist_length", twist: k }, `${who}: twisted length, ${coordinateUnit("slide")}`);
  });
  // a runner by its cord and its node (rung K.8: carried by its cord, as
  // a twisted segment is), its place along its guide in the settings'
  // length, its friction and its normal force on the core in force
  runners?.forEach((r, k) => {
    const who = `${r.cable}, runner ${r.node}`;
    add({ kind: "runner_z", runner: k }, `${who}: place along its guide, ${coordinateUnit("slide")}`);
    add({ kind: "runner_friction", runner: k }, `${who}: friction, ${F}`);
    add({ kind: "runner_normal", runner: k }, `${who}: normal force, ${F}`);
  });
  // a coupling after the springs' peers (rung U.7): what it carries (a
  // torque on a hinge body_b, a force on a slide), its d in body_b's
  // coordinate's unit, and its loss in J
  couplings?.forEach((c, k) => {
    const kind = c.linear ? "slide" : "hinge";
    add({ kind: "coupling_force", coupling: k, linear: c.linear }, `${c.name}: coupling ${c.linear ? `force, ${F}` : `torque, ${torque}`}`);
    add({ kind: "coupling_d", coupling: k, linear: c.linear }, `${c.name}: coupling d, ${coordinateUnit(kind)}`);
    add({ kind: "coupling_loss", coupling: k }, `${c.name}: coupling loss, J`);
  });
  // a pin's reaction along each of its normals, a slot's along its one
  // (rung W.7, after the couplings): the force on its body_a, in force
  pins?.forEach((p, k) => {
    if (p.kind === "slot") {
      add({ kind: "slot_reaction", pin: k }, `${p.name}: slot reaction along its normal, ${F}`);
      return;
    }
    p.normals.forEach((n, c) => add({ kind: "pin_reaction", pin: k, component: c }, `${p.name}: pin reaction along ${dirWords(n)}, ${F}`));
  });
  // a joint spring after the pins (rung X.7, the spring's peer): its
  // moment (a force on a slide or a screw) and its joint's coordinate
  screwParts?.jointSprings.forEach((js, k) => {
    add({ kind: "joint_spring_moment", spring: k, linear: js.linear }, `${js.name}: joint spring ${js.linear ? `force, ${F}` : `moment, ${torque}`}`);
    add({ kind: "joint_spring_q", spring: k, linear: js.linear }, `${js.name}: joint spring q, ${coordinateUnit(js.linear ? "slide" : "hinge")}`);
  });
  // a contact after the joint springs (rung Y.8, the spring's peer): its
  // normal force, its friction's size and its gap
  contacts?.forEach((name, k) => {
    add({ kind: "contact_normal", contact: k }, `${name}: contact normal force, ${F}`);
    add({ kind: "contact_friction", contact: k }, `${name}: contact friction, ${F}`);
    add({ kind: "contact_gap", contact: k }, `${name}: contact gap, ${coordinateUnit("slide")}`);
  });
  // a law after the contacts (rung Z.7, the contact's peer): its force (a
  // moment on a hinge body_b), its gap in body_b's unit, its friction
  laws?.forEach((l, k) => {
    add({ kind: "law_force", law: k, linear: l.linear }, `${l.name}: law ${l.linear ? `force, ${F}` : `moment, ${torque}`}`);
    add({ kind: "law_gap", law: k, linear: l.linear }, `${l.name}: law gap, ${coordinateUnit(l.linear ? "slide" : "hinge")}`);
    add({ kind: "law_friction", law: k }, `${l.name}: law friction, ${F}`);
  });
  // a force law after the laws (rung AD.7, the spring's peer): its force
  // and its length, as a spring's
  forces?.forEach((name, k) => {
    add({ kind: "force_law_force", force: k }, `${name}: force law force, ${F}`);
    add({ kind: "force_law_length", force: k }, `${name}: force law length, ${coordinateUnit("slide")}`);
  });
  // a screw by its body's name (rung X.7: carried by its body, the slide's
  // peer): its turn in turns, as a twist's, and its friction torque
  screwParts?.screws.forEach((name, k) => {
    add({ kind: "screw_turn", screw: k }, `${name}: screw turn, turns`);
    add({ kind: "screw_torque", screw: k }, `${name}: screw friction torque, ${torque}`);
  });
  // each body's joint reaction after the screws (rung AA.7, the screw's
  // place: a body's own quantities), its force's and its moment's size;
  // every body the series names, a fixed one too (what holds it)
  reactions?.forEach((name, k) => {
    add({ kind: "reaction_force", reaction: k }, `${name}: joint reaction force's size, ${F}`);
    add({ kind: "reaction_moment", reaction: k }, `${name}: joint reaction moment's size, ${torque}`);
  });
  bodies.forEach((b, i) => {
    // rung AC.9: a body of more than one coordinate, each coordinate and
    // its rate by name (coords.ts coordLabel), in the coords series' order
    const k = coordsBodies ? coordsBodies.findIndex((c) => c.body === b.name) : -1;
    if (k >= 0) {
      coordsBodies![k]!.names.forEach((full, c) => {
        const name = coordName(full);
        add({ kind: "coord", body: i, series: k, coord: c, name }, `${b.name}: ${coordLabel(name, false)}`);
        add({ kind: "coord_rate", body: i, series: k, coord: c, name }, `${b.name}: ${coordLabel(name, true)}`);
      });
      return;
    }
    if (!hasJoint(b.kind)) return;
    const lin = isLinear(b.kind);
    const u = coordinateUnit(b.kind);
    add({ kind: "coordinate", body: i }, `${b.name}: ${lin ? "travel" : "angle"}, ${u}`);
    add({ kind: "speed", body: i }, `${b.name}: speed, ${u}/s`);
  });
  if (meta) {
    meta.dofs.forEach((d, k) => {
      if (!d.driven) return;
      const i = bodies.findIndex((b) => b.name === d.body);
      if (i < 0) return;
      // rung AC.9 (AC.8 verify note 1): a drive on one of a body's several
      // coordinates names it, in its coordinate's unit (a travel's a force)
      if (d.coord !== undefined) {
        const linear = coordKind(d.coord) === "slide";
        add({ kind: "drive", body: i, dof: k, coord: d.coord, linear }, `${d.body}: drive on ${d.coord}, ${linear ? F : torque}`);
        return;
      }
      add({ kind: "drive", body: i, dof: k }, `${d.body}: drive, ${isLinear(bodies[i]!.kind) ? F : torque}`);
    });
    meta.stops.forEach((s, k) => add({ kind: "stop", stop: k }, `stop ${s.name}: force, ${F}`));
  }
  // rung AN.11 (attempt 4): each load's force from the scene's table, the
  // stop's peer (a load needs no series of the run's)
  loads?.forEach((l, k) => add({ kind: "load", load: k, force: l.force }, `${l.name} on ${l.body}: force, ${F}`));
  return out;
}

/** What a frame gives the plot: the frame's poses and cords (decode.ts's
 *  Frame, the fields used) and its joints' forces if the run has them. */
export interface PlotFrame {
  X: ArrayLike<number>;
  /** Each body's rotation (x y z w): a chained slide's travel is read in
   *  its parent's frame (readout.ts, bodyCoordinate; rung M.4b). */
  Q?: ArrayLike<number>;
  angle: ArrayLike<number>;
  cables: { tension: ArrayLike<number> }[];
  joints?: { drive: number[]; force: number[]; rate?: number[] };
  /** Its springs' force (N) and length (m), in the store's `springsMeta`
   *  order (/api/turns?springs=1, rung F.6; frames.ts `plotFrame`). */
  springs?: FrameSprings;
  /** Its twisted segments' twist angle (rad) and helix length (m), in the
   *  store's `twistNames` order (/api/turns?twists=1, rung J.6; decode.ts
   *  Frame's own field, rung J.7 plots it). */
  twists?: { angle: ArrayLike<number>; length: ArrayLike<number> };
  /** Its runners' place (m), friction and normal force (N), in the
   *  store's `runnerNames` order (/api/turns?runners=1, rung K.8; decode.ts
   *  Frame's own field). */
  runners?: { z: ArrayLike<number>; friction: ArrayLike<number>; normal: ArrayLike<number> };
  /** Its couplings' force (N or N m), d (m or rad) and loss (J), in the
   *  store's `couplingNames` order (/api/turns?couplings=1, rung U.7;
   *  decode.ts Frame's own field). */
  couplings?: { force: ArrayLike<number>; d: ArrayLike<number>; loss: ArrayLike<number> };
  /** Its pins' and slots' reactions (N), an entry each in the store's
   *  `pinSeries` order, its components along its normals
   *  (/api/turns?pins=1, rung W.7; decode.ts Frame's own field). */
  pins?: readonly (ArrayLike<number> | undefined)[];
  /** Its screws' turn (rad) and friction torque (N m), in the store's
   *  `screwNames` order (/api/turns?screws=1, rung X.7; decode.ts Frame's
   *  own field). */
  screws?: { turn: ArrayLike<number>; torque: ArrayLike<number> };
  /** Its joint springs' moment (N m or N) and q (rad or m), in the store's
   *  `jointSpringNames` order (/api/turns?joint_springs=1, rung X.7). */
  jointSprings?: { moment: ArrayLike<number>; q: ArrayLike<number> };
  /** Its contacts' normal force (N), friction on body_a (N, a world
   *  vector) and gap (m), in the store's `contactNames` order
   *  (/api/turns?contacts=1, rung Y.8; decode.ts Frame's own field). */
  contacts?: { normal: ArrayLike<number>; friction: readonly (readonly number[])[]; gap: ArrayLike<number> };
  /** Its laws' force (N or N m), gap (m or rad) and friction (N), in the
   *  store's `lawNames` order (/api/turns?laws=1, rung Z.7; decode.ts
   *  Frame's own field). */
  laws?: { force: ArrayLike<number>; gap: ArrayLike<number>; friction: ArrayLike<number> };
  /** Its force laws' force (N) and length (m), in the store's `forceNames`
   *  order (/api/turns?forces=1, rung AD.7; decode.ts Frame's own field). */
  forces?: { force: ArrayLike<number>; length: ArrayLike<number> };
  /** Its bodies' joint reactions, force (N) and moment (N m), world
   *  vectors in the store's `reactionNames` order (/api/turns?reactions=1,
   *  rung AA.6; decode.ts Frame's own field, rung AA.7). */
  reactions?: FrameReactions;
  /** Its bodies of more than one coordinate's q and v (SI), in the store's
   *  `coordsBodies` order (/api/turns?coords=1, rung AC.8; decode.ts
   *  Frame's own field, rung AC.9: coords.ts FrameCoords). */
  coords?: FrameCoords;
}

/** The value of `q` at frame `i` (in the units shown), or null when the
 *  frame (or, for a speed, both of its neighbours) is not loaded or the
 *  frame does not hold it. */
export function valueAt(
  q: Quantity,
  i: number,
  n: number,
  frame: (k: number) => PlotFrame | undefined,
  time: (k: number) => number,
  bodies: JointBody[],
  meta: JointsMeta | null = null,
): number | null {
  const f = frame(i);
  switch (q.kind) {
    case "tension": {
      const t = f?.cables[q.cable]?.tension;
      if (!t) return null;
      let m = 0;
      for (let k = 0; k < t.length; k++) if ((t[k] as number) > m) m = t[k] as number;
      return m;
    }
    case "coordinate":
    case "speed": {
      const b = bodies[q.body];
      if (!b) return null;
      const at = (k: number): number | null => {
        const g = frame(k);
        if (!g) return null;
        return bodyCoordinate(bodies, q.body, g);
      };
      // a speed at the run's ends is the solver's rate where the run gave
      // it (readout.ts, speedAt; rung M.6), as the read-out's is
      const v = q.kind === "coordinate" ? at(i) : speedAt(i, n, at, time, (k) => solverRate(b.name, meta, frame(k)?.joints));
      return v === null ? null : shownCoordinate(b.kind, v);
    }
    case "drive": {
      const v = f?.joints?.drive[q.dof];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    // rung AC.9: a coordinate in its unit shown (a turn's degrees, a
    // travel's length), its rate the same over seconds
    case "coord":
    case "coord_rate": {
      const v = (q.kind === "coord" ? f?.coords?.q : f?.coords?.v)?.[q.series]?.[q.coord];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate(coordKind(q.name), v) : null;
    }
    case "stop": {
      const v = f?.joints?.force[q.stop];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "load": {
      if (!q.force.length || i < 0 || i >= n) return null;
      const v = forceSize(forceAt(q, time(i)));
      return Number.isFinite(v) ? v : null;
    }
    case "spring_force": {
      const v = f?.springs?.force[q.spring];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "spring_length": {
      const v = f?.springs?.length[q.spring];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate("slide", v) : null;
    }
    case "twist_angle": {
      const v = f?.twists?.angle[q.twist];
      return typeof v === "number" && Number.isFinite(v) ? v / RAD_PER_TURN : null;
    }
    case "twist_length": {
      const v = f?.twists?.length[q.twist];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate("slide", v) : null;
    }
    case "runner_z": {
      const v = f?.runners?.z[q.runner];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate("slide", v) : null;
    }
    case "runner_friction":
    case "runner_normal": {
      const v = q.kind === "runner_friction" ? f?.runners?.friction[q.runner] : f?.runners?.normal[q.runner];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "coupling_force":
    case "coupling_loss": {
      const v = q.kind === "coupling_force" ? f?.couplings?.force[q.coupling] : f?.couplings?.loss[q.coupling];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "pin_reaction":
    case "slot_reaction": {
      const v = f?.pins?.[q.pin]?.[q.kind === "pin_reaction" ? q.component : 0];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "coupling_d": {
      const v = f?.couplings?.d[q.coupling];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate(q.linear ? "slide" : "hinge", v) : null;
    }
    // rung X.7: a screw's turn in turns (a twist's unit), its torque as it is
    case "screw_turn": {
      const v = f?.screws?.turn[q.screw];
      return typeof v === "number" && Number.isFinite(v) ? v / RAD_PER_TURN : null;
    }
    case "screw_torque": {
      const v = f?.screws?.torque[q.screw];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "joint_spring_moment": {
      const v = f?.jointSprings?.moment[q.spring];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "joint_spring_q": {
      const v = f?.jointSprings?.q[q.spring];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate(q.linear ? "slide" : "hinge", v) : null;
    }
    // rung Y.8: a contact's normal force and friction's size as they are,
    // its gap a length in the settings' unit (a spring's length's rule)
    case "contact_normal": {
      const v = f?.contacts?.normal[q.contact];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "contact_friction": {
      const v = f?.contacts?.friction[q.contact];
      const m = v && v.length === 3 ? Math.hypot(v[0]!, v[1]!, v[2]!) : NaN;
      return Number.isFinite(m) ? m : null;
    }
    case "contact_gap": {
      const v = f?.contacts?.gap[q.contact];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate("slide", v) : null;
    }
    // rung Z.7: a law's force and friction as they are, its gap in
    // body_b's unit (a joint spring's q's rule)
    case "law_force": {
      const v = f?.laws?.force[q.law];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "law_friction": {
      const v = f?.laws?.friction[q.law];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "law_gap": {
      const v = f?.laws?.gap[q.law];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate(q.linear ? "slide" : "hinge", v) : null;
    }
    // rung AD.7: a force law's force as it is, its length in the settings'
    // unit (a spring's rule)
    case "force_law_force": {
      const v = f?.forces?.force[q.force];
      return typeof v === "number" && Number.isFinite(v) ? v : null;
    }
    case "force_law_length": {
      const v = f?.forces?.length[q.force];
      return typeof v === "number" && Number.isFinite(v) ? shownCoordinate("slide", v) : null;
    }
    // rung AA.7: a joint reaction's force and moment at their size (the
    // world vector's length, N and N m), as a contact's friction is
    case "reaction_force":
    case "reaction_moment": {
      const r = f?.reactions;
      const m = reactionSize(q.kind === "reaction_force" ? r?.force[q.reaction] : r?.moment[q.reaction]);
      return Number.isFinite(m) ? m : null;
    }
  }
}

/** The quantity over the whole run: a value a frame, NaN where not known. */
export function series(
  q: Quantity,
  n: number,
  frame: (k: number) => PlotFrame | undefined,
  time: (k: number) => number,
  bodies: JointBody[],
  meta: JointsMeta | null = null,
): Float64Array {
  const out = new Float64Array(n);
  for (let i = 0; i < n; i++) out[i] = valueAt(q, i, n, frame, time, bodies, meta) ?? NaN;
  return out;
}

/** The least and the most of the known values (the strip's labels), or
 *  null when none is known. */
export function plotExtent(v: ArrayLike<number>): [number, number] | null {
  let lo = Infinity;
  let hi = -Infinity;
  for (let i = 0; i < v.length; i++) {
    const x = v[i] as number;
    if (!Number.isFinite(x)) continue;
    if (x < lo) lo = x;
    if (x > hi) hi = x;
  }
  return lo > hi ? null : [lo, hi];
}

/** The strip's vertical range over the known values: [lo, hi], widened
 *  a little so the line does not run along the edges, and never empty (a
 *  constant is drawn mid-strip).  `also`: values the strip must hold too
 *  (a cord's overload limit, a spring's travel: `plotLimits`, each drawn
 *  as a line across it). */
export function plotRange(v: ArrayLike<number>, also: number | readonly number[] | null = null): [number, number] | null {
  const e = plotExtent(v);
  if (!e) return null;
  let [lo, hi] = e;
  for (const a of also === null ? [] : typeof also === "number" ? [also] : also) {
    if (!Number.isFinite(a)) continue;
    lo = Math.min(lo, a);
    hi = Math.max(hi, a);
  }
  if (hi === lo) {
    const pad = Math.abs(hi) > 0 ? Math.abs(hi) * 0.1 : 1;
    return [lo - pad, hi + pad];
  }
  const pad = (hi - lo) * 0.05;
  return [lo - pad, hi + pad];
}

/** Frame i's place across a strip `w` wide (the timeline's: frame 0 at
 *  the left edge, the last at the right), and back. */
export function xOfFrame(i: number, n: number, w: number): number {
  return n > 1 ? (i / (n - 1)) * w : 0;
}

/** Within this many pixels of either end of the track (or the plot's
 *  strip), a press is at that end's frame (the closing walk-through,
 *  round 5: a click at the very right of the counterweight's track gave
 *  frame 539 of 540).  Frames 2.5 px apart leave the last one a target
 *  1.25 px wide at the edge, which a click "at the end" misses; a frame
 *  wider than this has its own half-width there already, so nothing
 *  changes for a short run. */
export const END_SNAP_PX = 6;

export function frameAtX(x: number, n: number, w: number, snap = END_SNAP_PX): number {
  if (n < 2 || !(w > 0)) return 0;
  if (x >= w - snap) return n - 1;
  if (x <= snap) return 0;
  return Math.min(Math.max(Math.round((x / w) * (n - 1)), 0), n - 1);
}

/** A value's height in a strip `h` tall (y down) over `range`. */
export function yOfValue(x: number, range: [number, number], h: number): number {
  const [lo, hi] = range;
  return h - ((x - lo) / (hi - lo || 1)) * h;
}

/** The line as an SVG path in a box `w` x `h` (y down): a move at the
 *  start of each run of known values, gaps where they are not. */
export function plotPath(v: ArrayLike<number>, range: [number, number], w: number, h: number): string {
  const n = v.length;
  const [lo, hi] = range;
  const span = hi - lo || 1;
  const parts: string[] = [];
  let pen = false;
  for (let i = 0; i < n; i++) {
    const x = v[i] as number;
    if (!Number.isFinite(x)) {
      pen = false;
      continue;
    }
    const px = xOfFrame(i, n, w);
    const py = h - ((x - lo) / span) * h;
    parts.push(`${pen ? "L" : "M"}${px.toFixed(2)} ${py.toFixed(2)}`);
    pen = true;
  }
  return parts.join("");
}

/** A value of the quantity in words, its unit with it. */
export function fmtValue(q: Quantity, v: number | null, bodies: JointBody[]): string {
  if (v === null || !Number.isFinite(v)) return "-";
  switch (q.kind) {
    case "tension":
    case "stop":
    case "load":
    case "spring_force":
    case "runner_friction":
    case "runner_normal":
    case "pin_reaction":
    case "slot_reaction":
    case "contact_normal":
    case "contact_friction":
    case "law_friction":
    case "force_law_force":
    case "reaction_force":
      return formatNewtons(v);
    case "spring_length":
    case "twist_length":
    case "runner_z":
    case "contact_gap":
    case "force_law_length":
      return `${fmtNumber(v, "slide")} ${coordinateUnit("slide")}`;
    case "twist_angle":
    case "screw_turn":
      return `${fmtNumber(v)} ${Math.abs(v) === 1 ? "turn" : "turns"}`;
    case "screw_torque":
    case "reaction_moment":
      return fmtDrive("hinge", v);
    case "joint_spring_moment":
    case "law_force":
      return fmtDrive(q.linear ? "slide" : "hinge", v);
    case "law_gap":
    case "joint_spring_q": {
      const kind = q.linear ? "slide" : "hinge";
      return `${fmtNumber(v, kind)} ${coordinateUnit(kind)}`;
    }
    case "drive":
      return q.linear === undefined ? fmtDrive(bodies[q.body]?.kind ?? "hinge", v) : fmtDrive(q.linear ? "slide" : "hinge", v);
    case "coord":
    case "coord_rate": {
      const kind = coordKind(q.name);
      return `${fmtNumber(v, kind)} ${coordinateUnit(kind)}${q.kind === "coord_rate" ? "/s" : ""}`;
    }
    case "coupling_force":
      return fmtDrive(q.linear ? "slide" : "hinge", v);
    case "coupling_d": {
      const kind = q.linear ? "slide" : "hinge";
      return `${fmtNumber(v, kind)} ${coordinateUnit(kind)}`;
    }
    case "coupling_loss":
      return `${fmtNumber(v)} J`;
    case "coordinate":
    case "speed": {
      const kind = bodies[q.body]?.kind ?? "";
      return `${fmtNumber(v, kind)} ${coordinateUnit(kind)}${q.kind === "speed" ? "/s" : ""}`;
    }
  }
}

// ---- the sizes of things in the run (the closing walk-through) ---------------

/** The run's own sizes, for `quantityScale`: the model's largest side (m,
 *  the framing box's), the run's span (s) and its largest force (N:
 *  `runForceScale`). */
export interface RunScale {
  size: number;
  duration: number;
  force: number;
}

/** The size a quantity has in the run, in its shown units (the read-out's
 *  and the plot's: mm or the length unit, deg, N, N m), for `quiet`
 *  (units.ts): the larger of what the run's own sizes make of its
 *  dimension (a slide's travel the model's size, a hinge's half a turn,
 *  a speed either over the run's span, a force the run's largest, a
 *  torque that force at the model's size) and, when given, the largest of
 *  its own values. */
export function quantityScale(q: Quantity, bodies: JointBody[], s: RunScale, values?: ArrayLike<number>): number {
  const size = Number.isFinite(s.size) && s.size > 0 ? s.size : 0;
  const span = Number.isFinite(s.duration) && s.duration > 0 ? s.duration : 1;
  const force = Number.isFinite(s.force) && s.force > 0 ? s.force : 0;
  let dim = 0;
  switch (q.kind) {
    case "coordinate":
    case "speed": {
      const kind = bodies[q.body]?.kind ?? "";
      const d = isLinear(kind) ? shownCoordinate(kind, size) : 180;
      dim = q.kind === "speed" ? d / span : d;
      break;
    }
    case "drive":
      dim = (q.linear ?? isLinear(bodies[q.body]?.kind ?? "")) ? force : force * size;
      break;
    case "coord":
    case "coord_rate": {
      const kind = coordKind(q.name);
      const d = kind === "slide" ? shownCoordinate(kind, size) : 180;
      dim = q.kind === "coord_rate" ? d / span : d;
      break;
    }
    case "tension":
    case "stop":
    case "load":
    case "spring_force":
    case "runner_friction":
    case "runner_normal":
    case "pin_reaction":
    case "slot_reaction":
    case "contact_normal":
    case "contact_friction":
    case "law_friction":
    case "force_law_force":
    case "reaction_force":
      dim = force;
      break;
    case "spring_length":
    case "twist_length":
    case "runner_z":
    case "contact_gap":
    case "force_law_length":
      dim = shownCoordinate("slide", size);
      break;
    case "twist_angle":
    case "coupling_loss":
    case "screw_turn":
      // a twist, an energy lost, a screw's turn: no size the run's give
      // it, its own values say
      dim = 0;
      break;
    case "screw_torque":
    case "reaction_moment":
      dim = force * size;
      break;
    case "joint_spring_moment":
    case "law_force":
      dim = q.linear ? force : force * size;
      break;
    case "law_gap":
    case "joint_spring_q":
      dim = q.linear ? shownCoordinate("slide", size) : 180;
      break;
    case "coupling_force":
      dim = q.linear ? force : force * size;
      break;
    case "coupling_d":
      dim = q.linear ? shownCoordinate("slide", size) : 180;
      break;
  }
  let own = 0;
  if (values) {
    for (let i = 0; i < values.length; i++) {
      const a = Math.abs(values[i] as number);
      if (Number.isFinite(a) && a > own) own = a;
    }
  }
  return Math.max(dim, own);
}

/** The run's largest force (N): its cords' peak tension (the summary's)
 *  and every stop's force and every slide's drive in the frames loaded. */
export function runForceScale(tensionMax: number, frames: Iterable<PlotFrame | undefined>, linearDof: readonly boolean[]): number {
  let m = Number.isFinite(tensionMax) && tensionMax > 0 ? tensionMax : 0;
  for (const f of frames) {
    const j = f?.joints;
    if (!j) continue;
    for (const x of j.force) if (Number.isFinite(x) && Math.abs(x) > m) m = Math.abs(x);
    j.drive.forEach((x, k) => {
      if (linearDof[k] && Number.isFinite(x) && Math.abs(x) > m) m = Math.abs(x);
    });
  }
  return m;
}

/** A cord's overload limit (N): its break load over its safety factor (1
 *  when none is given), the tension `cable_overload` judges against
 *  (docs/scene-format.md); null for a cord with no break load. */
export function overloadLimit(c: { break_load: number | null; safety_factor: number | null }): number | null {
  if (c.break_load === null || !(c.break_load > 0)) return null;
  const f = c.safety_factor !== null && c.safety_factor > 0 ? c.safety_factor : 1;
  return c.break_load / f;
}

/** A line drawn across the strip at a rating the run is judged against:
 *  its value (in the units shown, as the quantity's), its label, and
 *  whether it is a lower bound (its label tried below the line first, so
 *  a spring's two labels do not sit on each other). */
export interface PlotLimit {
  value: number;
  label: string;
  lower: boolean;
}

/** The ratings drawn across `q`'s strip.  A cord's tension: its overload
 *  limit (`overloadLimit`, what `cable_overload` judges).  A spring's
 *  length (the owner's ruling on F.6's attempt 1, as the cord's limit):
 *  its travel, `min_length` and `max_length` where the scene gives them,
 *  what `spring_travel` judges, in the settings' length as the strip's
 *  values are.  A twisted segment's helix length (rung J.7, 1.9.0): its
 *  rest length, under which the fabric is slack (what `twist_slack`
 *  judges), and its stretch bound `max_stretch` times that where the
 *  scene declares one (what the design check judges).  A spring's force
 *  and a twist angle: none (no rating judges them), and none for the
 *  other quantities.  `springs` the scene's (api.ts SpringInfo, the
 *  fields used), matched by name to `springsMeta`, whose order the
 *  quantity's index is in; `twists` the twisted segments' rest length and
 *  bound in the series' order (`PlotTwist`'s). */
export function plotLimits(
  q: Quantity,
  cables: readonly { break_load: number | null; safety_factor: number | null }[],
  springs: readonly { name: string; min_length: number | null; max_length: number | null }[],
  springsMeta: SpringsMeta | null,
  twists: readonly { rest_length: number | null; max_stretch: number | null }[] = [],
  couplings: readonly { backlash: number }[] = [],
): PlotLimit[] {
  // rung U.7: a coupling's d between its backlash's edges, dashed across
  // its strip as a spring's travel is (in the couplings' series order)
  if (q.kind === "coupling_d") {
    const b = couplings[q.coupling]?.backlash ?? 0;
    if (!(b > 0) || !Number.isFinite(b)) return [];
    const at = shownCoordinate(q.linear ? "slide" : "hinge", b / 2);
    return [
      { value: -at, label: `band edge ${fmtValue(q, -at, [])}`, lower: true },
      { value: at, label: `band edge ${fmtValue(q, at, [])}`, lower: false },
    ];
  }
  if (q.kind === "tension") {
    const c = cables[q.cable];
    const lim = c ? overloadLimit(c) : null;
    return lim === null ? [] : [{ value: lim, label: `limit ${formatNewtons(lim)}`, lower: false }];
  }
  if (q.kind === "twist_length") {
    const t = twists[q.twist];
    const rest = t?.rest_length ?? null;
    if (rest === null || !Number.isFinite(rest)) return [];
    const at = (m: number): number => shownCoordinate("slide", m);
    const out: PlotLimit[] = [{ value: at(rest), label: `rest ${fmtValue(q, at(rest), [])}: slack under it`, lower: true }];
    const s = t?.max_stretch ?? null;
    if (s !== null && Number.isFinite(s)) out.push({ value: at(rest * s), label: `max_stretch ${s}: ${fmtValue(q, at(rest * s), [])}`, lower: false });
    return out;
  }
  if (q.kind !== "spring_length") return [];
  const name = springsMeta?.names[q.spring];
  const s = name === undefined ? undefined : springs.find((x) => x.name === name);
  if (!s) return [];
  const out: PlotLimit[] = [];
  const add = (m: number | null, field: string, lower: boolean): void => {
    if (m === null || !Number.isFinite(m)) return;
    const value = shownCoordinate("slide", m);
    out.push({ value, label: `${field} ${fmtValue(q, value, [])}`, lower });
  };
  add(s.min_length, "min_length", true);
  add(s.max_length, "max_length", false);
  return out;
}

// ---- the limit's label (rung M.3, item 4) ------------------------------------

/** Where the limit's label sits on its line: at the strip's right or left
 *  end, above the line or below it. */
export interface LabelPlace {
  side: "right" | "left";
  above: boolean;
  /** How many of the trace's segments cross the label's box there (0:
   *  clear). */
  crossings: number;
}

/** Where the limit's label reads clear of the trace (walk 6: on the faults
 *  run the tension spiked through "limit 11.1 N" at the strip's right,
 *  where the label always sat).  `shown` the values drawn, `range` the
 *  strip's, `limit` the line's value; `w` and `h` the label's width and
 *  height as fractions of the strip's drawing (0 to 1).  The places are
 *  tried in order - right above, right below, left above, left below (below
 *  first for a `lower` bound) - and
 *  the first the trace does not cross is taken, else the one it crosses
 *  least (the first of those).  A segment crosses the box when it spans
 *  the box's frames and its values' heights overlap the box's: a spike
 *  between two frames is a segment, so a trace that jumps over the label
 *  between two of its points still counts. */
export function limitLabelPlace(shown: ArrayLike<number>, range: [number, number], limit: number, w: number, h: number, lower = false): LabelPlace {
  const n = shown.length;
  const ly = yOfValue(limit, range, 1);
  // a lower bound's label tries below its line first (F.6: a spring's
  // min_length, whose label would otherwise face max_length's)
  const order: { side: "right" | "left"; above: boolean }[] = [
    { side: "right", above: !lower },
    { side: "right", above: lower },
    { side: "left", above: !lower },
    { side: "left", above: lower },
  ];
  const width = Math.min(Math.max(w, 0), 1);
  let best: LabelPlace | null = null;
  for (const o of order) {
    const x0 = o.side === "right" ? 1 - width : 0;
    const x1 = o.side === "right" ? 1 : width;
    const y0 = o.above ? ly - h : ly;
    const y1 = o.above ? ly : ly + h;
    let crossings = 0;
    for (let i = 0; i + 1 < n; i++) {
      const a = shown[i] as number;
      const b = shown[i + 1] as number;
      if (!Number.isFinite(a) || !Number.isFinite(b)) continue;
      const xa = xOfFrame(i, n, 1);
      const xb = xOfFrame(i + 1, n, 1);
      if (xb < x0 || xa > x1) continue;
      const ya = yOfValue(a, range, 1);
      const yb = yOfValue(b, range, 1);
      if (Math.max(ya, yb) < y0 || Math.min(ya, yb) > y1) continue;
      crossings++;
    }
    if (crossings === 0) return { ...o, crossings };
    if (best === null || crossings < best.crossings) best = { ...o, crossings };
  }
  return best ?? { side: "right", above: true, crossings: 0 };
}
