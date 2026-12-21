// What the viewer saves (rung M.3, 1.2.0: "image out" and "table out").
// Pure: the table's columns, units and text, the picture's sizes and the
// files' names; main.ts reads the frames and the canvas, viewer.ts renders
// the picture, and the browser saves what is made here.
//
// The table.  The quantity the plot shows (a spring's force or length
// among them since rung F.6), or every body's read-out (each
// moving body's travel or angle and speed, each drive and each stop's
// force where the run's joints are known), a row a frame, from the data
// the viewer has: the frames it has loaded, a frame not loaded yet an
// empty cell, never a zero.  Each column's unit is the settings' (units.ts)
// and is in its header, as "Car: travel (mm)" or "t (ms)"; the numbers
// are the files' own converted to that unit and written in full (the
// shortest decimal that reads back to the same double), not the rounded
// words the panels show, nor quieted (units.ts `quiet`): a table is read by
// a program, which wants the value, residue and all.  The comma-separated
// form is RFC 4180's: a field holding a comma, a quote or a line break is
// quoted, a quote in it doubled, and the lines end CRLF.
//
// The picture.  The 3-D view as drawn, at the window's size or a whole
// multiple of it; a multiple is offered only where the GPU can draw it
// (its largest render size, `maxSide`) and the picture stays under
// IMAGE_MAX_PIXELS, so a size offered is a size made.

import { coordinateUnit, isLinear, type JointBody } from "./readout";
import { coordKind } from "./coords";
import type { Quantity, QuantityOption } from "./plot";
import { M_PER_IN, N_PER_LBF, forceUnitName, timeInMs, type Units } from "./units";

// ---- the table ------------------------------------------------------------------

/** One column of the table: its header (the quantity and its unit) and
 *  how a value as `valueAt` gives it (plot.ts: SI for a force, the units
 *  shown for a coordinate or a speed) is written in that unit. */
export interface Column {
  quantity: Quantity;
  header: string;
  unit: string;
  convert: (v: number) => number;
}

/** A field as RFC 4180 has it: quoted when it holds a comma, a quote or a
 *  line break, a quote in it doubled. */
export function csvField(s: string): string {
  return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

/** A number in full: the shortest decimal that reads back to the same
 *  double (JavaScript's own), an empty cell for a value not known. */
export function csvNumber(v: number | null): string {
  return v === null || !Number.isFinite(v) ? "" : String(v);
}

/** The unit a quantity is written in under the settings `u`. */
export function columnUnit(q: Quantity, bodies: readonly JointBody[], u: Units): string {
  const F = forceUnitName(u);
  switch (q.kind) {
    case "tension":
    case "stop":
    case "load":
    case "spring_force":
    case "runner_friction":
    case "runner_normal":
    // rung W.7: a pin's or slot's reaction, a force
    case "pin_reaction":
    case "slot_reaction":
    // rung Y.8: a contact's normal force and friction, forces; its gap a
    // length
    case "contact_normal":
    case "contact_friction":
    // rung Z.7: a law's friction, a force at its point
    case "law_friction":
    // rung AA.7: a joint reaction's force, at its size
    case "reaction_force":
    // rung AD.7: a force law's force, a spring's
    case "force_law_force":
      return F;
    case "spring_length":
    case "twist_length":
    case "runner_z":
    case "contact_gap":
    // rung AD.7: a force law's length, a spring's
    case "force_law_length":
      return coordinateUnit("slide");
    // rung Z.7: a law's gap in its body_b's unit
    case "law_gap":
      return coordinateUnit(q.linear ? "slide" : "hinge");
    case "twist_angle":
      // rung J.7: in turns, as the plot and the tube's tooltip say it
      return "turns";
    case "drive":
      return (q.linear ?? isLinear(bodies[q.body]?.kind ?? "")) ? F : F === "lbf" ? "lbf in" : "N m";
    // rung AC.9: a coordinate of a body of several in its own unit (a
    // turn's degrees, a travel's length), its rate over seconds
    case "coord":
      return coordinateUnit(coordKind(q.name));
    case "coord_rate":
      return `${coordinateUnit(coordKind(q.name))}/s`;
    // rung U.7: a coupling's force on a slide, its torque on a hinge, its
    // d in its driven body's coordinate's unit, its loss in J
    case "coupling_force":
      return q.linear ? F : F === "lbf" ? "lbf in" : "N m";
    case "coupling_d":
      return coordinateUnit(q.linear ? "slide" : "hinge");
    case "coupling_loss":
      return "J";
    // rung X.7: a screw's turn in turns (as the plot says it), its friction
    // torque a torque; a joint spring's moment a torque on a hinge and a
    // force on a slide or a screw, its q its joint's coordinate's unit
    case "screw_turn":
      return "turns";
    case "screw_torque":
    // rung AA.7: a joint reaction's moment, at its size, a torque
    case "reaction_moment":
      return F === "lbf" ? "lbf in" : "N m";
    case "joint_spring_moment":
    // rung Z.7: a law's force on a slide body_b, its moment on a hinge's
    case "law_force":
      return q.linear ? F : F === "lbf" ? "lbf in" : "N m";
    case "joint_spring_q":
      return coordinateUnit(q.linear ? "slide" : "hinge");
    case "coordinate":
      return coordinateUnit(bodies[q.body]?.kind ?? "");
    case "speed":
      return `${coordinateUnit(bodies[q.body]?.kind ?? "")}/s`;
  }
}

/** A quantity's element's colour as the scene gives it (rung F.9: a
 *  body's, a cable's or a spring's `color`, "#rrggbb"), null where it
 *  gives none or the quantity is no one element's (a stop). */
export type ColourOf = (q: Quantity) => string | null;

/** A column's words with its element's scene colour after the element's
 *  name (rung F.9: the export names the colour where it names the
 *  element), "Weight (#c0ffee): travel"; the words as they were where the
 *  scene gives no colour, so a scene without colours is written as 1.6.0
 *  wrote it. */
export function withColour(words: string, colour: string | null): string {
  if (colour === null) return words;
  const at = words.indexOf(": ");
  return at < 0 ? `${words} (${colour})` : `${words.slice(0, at)} (${colour})${words.slice(at)}`;
}

/** A quantity's column: its menu words (plot.ts `quantityOptions`, their
 *  unit after the last comma) with the unit in brackets, and its
 *  conversion from what `valueAt` gives.  A force is N under "auto" too: a
 *  column has one unit, not mN under 1 N.  `colourOf`: its element's scene
 *  colour, named after the element (rung F.9, withColour). */
export function column(o: QuantityOption, bodies: readonly JointBody[], u: Units, colourOf: ColourOf = () => null): Column {
  const q = o.quantity;
  const unit = columnUnit(q, bodies, u);
  const name = withColour(o.label.endsWith(`, ${unit}`) ? o.label.slice(0, -(unit.length + 2)) : o.label, colourOf(q));
  const lbf = forceUnitName(u) === "lbf";
  let convert: (v: number) => number = (v) => v;
  const linearDrive = (q.kind === "drive" && (q.linear ?? isLinear(bodies[q.body]?.kind ?? ""))) || (q.kind === "coupling_force" && q.linear) || (q.kind === "joint_spring_moment" && q.linear) || (q.kind === "law_force" && q.linear);
  if (lbf && (q.kind === "tension" || q.kind === "stop" || q.kind === "load" || q.kind === "spring_force" || q.kind === "runner_friction" || q.kind === "runner_normal" || q.kind === "pin_reaction" || q.kind === "slot_reaction" || q.kind === "contact_normal" || q.kind === "contact_friction" || q.kind === "law_friction" || q.kind === "reaction_force" || q.kind === "force_law_force" || linearDrive)) convert = (v) => v / N_PER_LBF;
  else if (lbf && (q.kind === "drive" || q.kind === "coupling_force" || q.kind === "screw_torque" || q.kind === "joint_spring_moment" || q.kind === "law_force" || q.kind === "reaction_moment")) convert = (v) => v / N_PER_LBF / M_PER_IN;
  return { quantity: q, header: `${name} (${unit})`, unit, convert };
}

/** The quantities of a line (a cord, a spring, a cord's twisted segment,
 *  a cord's runner since rung K.8, a coupling since rung U.7 and a pin or
 *  slot since rung W.7, the spring's peers): the read-out table carries
 *  them only for the line selected. */
export const LINE_KINDS: readonly Quantity["kind"][] = [
  "tension",
  "spring_force",
  "spring_length",
  "twist_angle",
  "twist_length",
  "runner_z",
  "runner_friction",
  "runner_normal",
  "coupling_force",
  "coupling_d",
  "coupling_loss",
  "pin_reaction",
  "slot_reaction",
  // rung X.7: a joint spring, the spring's peer (a screw's turn and torque
  // are its body's, carried in the read-out table with every body's)
  "joint_spring_moment",
  "joint_spring_q",
  // rung Y.8: a contact, the spring's peer
  "contact_normal",
  "contact_friction",
  "contact_gap",
  // rung Z.7: a law, the contact's peer
  "law_force",
  "law_gap",
  "law_friction",
  // rung AD.7: a force law, the spring's peer
  "force_law_force",
  "force_law_length",
  // rung AA.7: not a joint reaction's force or moment: each is its body's
  // (its joint's), carried in the read-out table with every body's, as a
  // screw's turn is
];

/** What a table holds: the plotted quantity (a spring's force or length
 *  too, rung F.6; a twisted segment's twist or length, rung J.7), or every
 *  body's read-out (every quantity of the plot's menu but the lines': the
 *  cords' tensions, the springs' and the twists', a body's, as 1.6.0's),
 *  and since rung F.8 the selected cable's or spring's after them (a
 *  cable's with its twist's, rung J.7). */
export type TableKind = "plot" | "readout";

/** The columns of a table of `kind` from the plot's menu `opts`, the
 *  plotted quantity's key `plotted` (null: none plotted, so no plot table);
 *  `selected` the keys of the selected cable's or spring's quantities
 *  (selection.ts, selectionQuantities: a cord's tension, a spring's force
 *  and length), which the read-out table carries after the bodies' as the
 *  card reads them out (rung F.8). */
export function tableColumns(kind: TableKind, opts: readonly QuantityOption[], plotted: string | null, bodies: readonly JointBody[], u: Units, selected: readonly string[] = [], colourOf: ColourOf = () => null): Column[] {
  const ofLine = (o: QuantityOption): boolean => LINE_KINDS.includes(o.quantity.kind);
  const chosen =
    kind === "plot"
      ? opts.filter((o) => o.key === plotted)
      : [...opts.filter((o) => !ofLine(o)), ...selected.map((k) => opts.find((o) => o.key === k && ofLine(o))).filter((o): o is QuantityOption => o !== undefined)];
  return chosen.map((o) => column(o, bodies, u, colourOf));
}

/** The time column's unit: the clock's (units.ts `timeInMs`, the run's span). */
export function timeUnit(span: number, u: Units): "s" | "ms" {
  return timeInMs(span, u) ? "ms" : "s";
}

/** The table's header line's fields, as `tableCsv` writes them: the
 *  time (in the clock's unit), the frame, then each column with its unit. */
export function tableHeader(columns: readonly Column[], span: number, u: Units): string[] {
  return [`t (${timeUnit(span, u)})`, "frame", ...columns.map((c) => c.header)];
}

/** The Export panel's note on a whole table: its rows and every column
 *  of the file (rung M.6, the stranger's walk 4, finding 5: the note said
 *  "7 columns" of a CSV of 9, counting the quantities and not the time
 *  and the frame).  `header` is `tableHeader`'s. */
export function tableSize(rows: number, header: readonly string[]): string {
  const n = header.length;
  return `${rows} ${rows === 1 ? "row" : "rows"}, ${n} ${n === 1 ? "column" : "columns"}`;
}

/** The table as text: a header line (time, frame, each column with its
 *  unit), then a line a frame.  `time(k)` the frame's time (s), `value(c,
 *  k)` a column's value at frame k as `valueAt` gives it (null: not
 *  known).  The time in the clock's unit. */
export function tableCsv(columns: readonly Column[], frames: number, time: (k: number) => number, span: number, u: Units, value: (c: Column, k: number) => number | null): string {
  const tu = timeUnit(span, u);
  const lines = [tableHeader(columns, span, u).map(csvField).join(",")];
  for (let k = 0; k < frames; k++) {
    const t = time(k);
    const cells = [csvNumber(tu === "ms" ? t * 1000 : t), String(k)];
    for (const c of columns) {
      const v = value(c, k);
      cells.push(csvNumber(v === null ? null : c.convert(v)));
    }
    lines.push(cells.join(","));
  }
  return `${lines.join("\r\n")}\r\n`;
}

/** Reads a table back (the tests', and anyone's check that the text is
 *  RFC 4180's): its fields line by line, quoted fields unquoted. */
export function parseCsv(text: string): string[][] {
  const rows: string[][] = [];
  let row: string[] = [];
  let field = "";
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i]!;
    if (quoted) {
      if (ch === '"' && text[i + 1] === '"') {
        field += '"';
        i++;
      } else if (ch === '"') quoted = false;
      else field += ch;
    } else if (ch === '"') quoted = true;
    else if (ch === ",") {
      row.push(field);
      field = "";
    } else if (ch === "\n" || ch === "\r") {
      if (ch === "\r" && text[i + 1] === "\n") i++;
      row.push(field);
      rows.push(row);
      row = [];
      field = "";
    } else field += ch;
  }
  if (field !== "" || row.length) {
    row.push(field);
    rows.push(row);
  }
  return rows;
}

// ---- the files' names -------------------------------------------------------------

/** The longest stem a saved file is given (its name is the run's, which a
 *  deep folder can make long). */
export const STEM_MAX = 80;

/** A file name's stem from a run's name: its last part, letters, digits,
 *  dots, hyphens and underscores kept and anything else an underscore,
 *  at most STEM_MAX characters; "involve" when nothing is left. */
export function fileStem(name: string): string {
  const last = name.split(/[\\/]/).filter((x) => x !== "").pop() ?? "";
  const s = last.replace(/[^A-Za-z0-9._-]+/g, "_").replace(/^[._]+/, "").slice(0, STEM_MAX);
  return s === "" ? "involve" : s;
}

/** The table's file name: the run's stem, what it holds, ".csv". */
export function tableName(run: string, kind: TableKind, plotted: QuantityOption | null): string {
  const what = kind === "readout" ? "readout" : plotted ? fileStem(plotted.label.replace(/,.*$/, "")) : "plot";
  return `${fileStem(run)}_${what}.csv`;
}

/** The picture's file name: the run's stem, the frame, the multiple. */
export function imageName(run: string, frame: number, scale: number): string {
  return `${fileStem(run)}_frame${frame}${scale > 1 ? `_${scale}x` : ""}.png`;
}

// ---- the picture -------------------------------------------------------------------

/** The multiples of the window's size offered. */
export const IMAGE_SCALES = [1, 2, 3, 4] as const;

/** A picture has at most this many pixels.  Chromium gives a WebGL
 *  drawing buffer of at most about 2^25 pixels whatever the GPU's largest
 *  render size says (asked for 8192 x 4096, 33.6 M, it gave 8145 x 4072,
 *  33.2 M: M.3's verifier, under SwiftShader), and a size it does not give
 *  is refused by name at Save; this cap keeps the sizes offered under that
 *  budget, with a little to spare, so a size offered is a size made.  Some
 *  130 MB of pixels in the browser's canvases while it is made (the WebGL
 *  buffer, the 2-D one it is copied to, the PNG's own). */
export const IMAGE_MAX_PIXELS = 32_000_000;

/** The multiples of a `w` x `h` view (CSS px) that can be drawn: each side
 *  at most `maxSide` (the GPU's largest render size), the picture at most
 *  IMAGE_MAX_PIXELS.  Empty when the view has no size. */
export function imageScales(w: number, h: number, maxSide: number, maxPixels = IMAGE_MAX_PIXELS): number[] {
  if (!(w > 0) || !(h > 0)) return [];
  return IMAGE_SCALES.filter((k) => Math.round(w * k) <= maxSide && Math.round(h * k) <= maxSide && Math.round(w * k) * Math.round(h * k) <= maxPixels);
}

/** A multiple's words in the menu, its size first so a narrow menu cuts
 *  the words after it, not the numbers: "1400 x 830 px (window size)" or
 *  "2800 x 1660 px (2x)". */
export function scaleLabel(k: number, w: number, h: number): string {
  const size = `${Math.round(w * k)} x ${Math.round(h * k)} px`;
  return k === 1 ? `${size} (window size)` : `${size} (${k}x)`;
}

/** A CSS linear gradient's colour stops (the legend's bar, drawn into a
 *  picture with panels): each colour and its place (0 to 1), places not
 *  given spread evenly between their neighbours, as CSS spreads them.
 *  Null when `css` is not a left-to-right linear gradient. */
export function gradientStops(css: string): { colour: string; at: number }[] | null {
  const m = /linear-gradient\((.*)\)\s*$/.exec(css.trim());
  if (!m) return null;
  const parts: string[] = [];
  let depth = 0;
  let cur = "";
  for (const ch of m[1]!) {
    if (ch === "(") depth++;
    if (ch === ")") depth--;
    if (ch === "," && depth === 0) {
      parts.push(cur.trim());
      cur = "";
    } else cur += ch;
  }
  parts.push(cur.trim());
  if (/^(to |[-\d.]+deg)/.test(parts[0] ?? "")) {
    const dir = parts.shift()!;
    if (dir !== "to right" && dir !== "90deg") return null;
  }
  const raw = parts.map((p) => {
    const s = /^(.*?)(?:\s+([-\d.]+)%)?$/.exec(p)!;
    return { colour: s[1]!.trim(), at: s[2] === undefined ? null : Number(s[2]) / 100 };
  });
  if (raw.length < 2) return null;
  if (raw[0]!.at === null) raw[0]!.at = 0;
  if (raw[raw.length - 1]!.at === null) raw[raw.length - 1]!.at = 1;
  for (let i = 1; i < raw.length; i++) {
    if (raw[i]!.at !== null) continue;
    let j = i;
    while (raw[j]!.at === null) j++;
    const a = raw[i - 1]!.at!;
    const b = raw[j]!.at!;
    for (let k = i; k < j; k++) raw[k]!.at = a + ((b - a) * (k - i + 1)) / (j - i + 1);
  }
  return raw.map((r) => ({ colour: r.colour, at: r.at! }));
}
