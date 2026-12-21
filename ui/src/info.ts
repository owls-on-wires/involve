// The words of the info panel and the status line about what is drawn
// (rung N.6a: the audit's B-8, B-9, U-11 and U-12), pure; main.ts puts them
// on the page.

import { fmtCell, units } from "./units";

/** The bodies' line: how many, how many are shown, the faces drawn of
 *  those shown.  B-9: with every body hidden it still said "Bodies: 5
 *  (7,922 faces drawn)"; hidden bodies draw nothing and are counted so. */
export function bodiesLine(total: number, shown: number, faces: number, loading: number): string {
  const vis = shown < total ? `${shown} of ${total} shown, ` : "";
  const load = loading ? `, ${loading} ${loading === 1 ? "mesh" : "meshes"} loading` : "";
  return `Bodies: ${total} (${vis}${faces.toLocaleString("en-US")} faces drawn${load})`;
}

/** The cables' line: how many, how many shown, the points drawn of those
 *  shown.  The points are the drawn line's (rope.ts: a wrap's arc, a
 *  drum's turns, a fillet), not the trajectory's (N.3's open item, rung
 *  M.3: "Cables: 9 (108 points)" counted the polyline the frames carry,
 *  which on a tendon run is not what is drawn). */
export function cablesLine(total: number, shown: number, points: number, factor = 1): string {
  const vis = shown < total ? `${shown} of ${total} shown` : "";
  const pts = points ? `${points.toLocaleString("en-US")} points drawn` : "";
  const inner = [vis, pts].filter((s) => s).join(", ");
  return `Cables: ${total}${inner ? ` (${inner})` : ""}${widthNote(total, factor)}`;
}

/** The card's peak tension line: the run's peak segment tension, "none (a
 *  scene alone)" for a scene, and nothing at all for a run or a scene with
 *  no cord (rung AN.4, 2.0.0's item 3: a scene may have none, and the card
 *  then states no tension rather than a peak of 0 N it never measured). */
export function peakTensionLine(kind: string, cables: number, max: number, fmt: (n: number) => string): string {
  if (cables <= 0) return "";
  return `Peak tension: ${kind === "trajectory" ? fmt(max) : "none (a scene alone)"}`;
}

/** Rung F.7: what the card adds to a kind's line when the width control
 *  is not 1×, since every cable and spring is otherwise at its true size:
 *  ", drawn 3× their diameter" (nothing for none of the kind). */
export function widthNote(total: number, factor: number): string {
  if (total <= 0 || factor === 1) return "";
  return `, drawn ${Number(factor.toPrecision(3))}× ${total === 1 ? "its" : "their"} diameter`;
}

/** The springs' line (rung F.5, 1.7.0; the owner's ruling on attempt 1's
 *  question 4: the card counts the springs shown, as it counts the
 *  cables): how many, and how many shown when some are hidden.  Empty for
 *  a run with no spring: a "Springs: 0" line on every run's card would
 *  cover more of the model for nothing (the card sits over the view, and
 *  a narrow window drops its counts for that reason, main.ts). */
export function springsLine(total: number, shown: number, factor = 1): string {
  if (total <= 0) return "";
  return `Springs: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}${factor === 1 ? "" : `, wire drawn ${Number(factor.toPrecision(3))}× its diameter`}`;
}

/** The card's pins line (rung W.7, 1.13.0, the springs' peer): "Pins: 2"
 *  (a pin and a slot each one), with how many are shown when some are
 *  hidden; nothing for a run with none. */
export function pinsLine(total: number, shown: number): string {
  if (total <= 0) return "";
  return `Pins: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}`;
}

/** The card's contacts line (rung Y.8, 1.15.0, the springs' peer):
 *  "Contacts: 1", with how many are shown when some are hidden; nothing
 *  for a run with none. */
export function contactsLine(total: number, shown: number): string {
  if (total <= 0) return "";
  return `Contacts: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}`;
}

/** The card's laws line (rung Z.7, 1.16.0, the contacts' peer): "Laws:
 *  1", with how many are shown when some are hidden; nothing for a run
 *  with none. */
export function lawsLine(total: number, shown: number): string {
  if (total <= 0) return "";
  return `Laws: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}`;
}

/** The card's force laws line (rung AD.7, 1.20.0, the springs' peer):
 *  "Force laws: 3", with how many are shown when some are hidden; nothing
 *  for a run with none. */
export function forcesLine(total: number, shown: number): string {
  if (total <= 0) return "";
  return `Force laws: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}`;
}

/** The card's stops line (rung AH.1, 1.23.0, the contacts' peer): "Stops:
 *  2", with how many are shown when some are hidden; nothing for a run
 *  with none. */
export function stopsLine(total: number, shown: number): string {
  if (total <= 0) return "";
  return `Stops: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}`;
}

/** The card's loads line (rung AN.11, 2.0.0, the stops' peer): "Loads:
 *  2", with how many are shown when some are hidden; nothing for a run
 *  with none. */
export function loadsLine(total: number, shown: number): string {
  if (total <= 0) return "";
  return `Loads: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}`;
}

/** The card's couplings line (rung U.7, 1.12.0, the springs' peer):
 *  "Couplings: 2" with how many are shown when some are hidden; nothing
 *  for a run with none. */
export function couplingsLine(total: number, shown: number): string {
  if (total <= 0) return "";
  return `Couplings: ${total}${shown < total ? ` (${shown} of ${total} shown)` : ""}`;
}

/** The faces a detail level draws for a run: each body's mesh at no more
 *  than `cap` faces (the server's decimation gives the cap, or the mesh
 *  as written where it has fewer), summed.  The closing walk-through, item
 *  2: the menu said "5,000 faces" (the cap, a body) while the info panel
 *  said "12,432 faces drawn" (all the bodies), and on a run whose every
 *  mesh is under the cap all three levels drew the same. */
export function facesAt(meshFaces: readonly number[], cap: number): number {
  let n = 0;
  for (const f of meshFaces) n += Math.min(f, cap);
  return n;
}

/** The faces each detail level draws for a run (`fractions` of the
 *  server's display level `display`, each a cap a body), finest first;
 *  null for every level when the run has no mesh the server decimates. */
export function levelFaces(meshFaces: readonly number[], display: number | null, fractions: readonly number[]): (number | null)[] {
  return fractions.map((f) => (display === null ? null : facesAt(meshFaces, Math.round(display * f))));
}

/** A level is offered only when it draws at most this fraction of the
 *  faces of the finer level offered before it (rung M.3; walk 6: the
 *  tackle's menu offered a level 0.8 % smaller than full, a choice that
 *  changes nothing anyone could see or wait less for).  A tenth fewer
 *  faces is the least saving worth a line in the menu; the levels a run
 *  has (a cap of 100 %, 40 % and 10 % of the server's level a body) differ
 *  by far more wherever the caps bite. */
export const ALIKE_FRACTION = 0.9;

/** The levels the menu offers: each that draws fewer faces than the
 *  finer ones before it by more than a tenth (`ALIKE_FRACTION`; the
 *  closing walk-through, round 3, item 2: on a run whose meshes are all
 *  under the caps the menu said "5,764 faces (full) / 5,764 faces / 5,764
 *  faces", and choosing a coarser one changed nothing).  Level 0, the full
 *  one, is always offered.  The faces never grow as the cap falls
 *  (`facesAt`). */
export function offeredLevels(faces: readonly (number | null)[]): number[] {
  const out: number[] = [];
  faces.forEach((n, i) => {
    const finer = faces[out[out.length - 1]!];
    if (i === 0 || (n !== null && finer !== null && finer !== undefined && n <= finer * ALIKE_FRACTION)) out.push(i);
  });
  return out;
}

/** The offered level the menu shows for `level`, and the level drawn for
 *  it: the coarsest offered level no coarser than it (itself when it is
 *  offered).  A level asked for (by the settings' default) that draws
 *  what a finer one does, or nearly (`offeredLevels`), is shown and drawn
 *  as that one, so the menu never stands on a choice it does not list and
 *  the faces it names are the faces drawn. */
export function shownLevel(faces: readonly (number | null)[], level: number): number {
  const i = Math.min(Math.max(Math.round(level), 0), Math.max(faces.length - 1, 0));
  if (faces[i] === null || faces[i] === undefined) return 0;
  let shown = 0;
  for (const k of offeredLevels(faces)) if (k <= i) shown = k;
  return shown;
}

/** A mesh detail level as the menu names it: short enough not to be cut
 *  off in the menu (U-10: "50,000 faces a body (serv"); the menu's title
 *  says the rest. */
export function detailLabel(faces: number | null, full: boolean): string {
  if (faces === null) return "-";
  return `${faces.toLocaleString("en-US")} faces${full ? " (full)" : ""}`;
}

/** A detail level as the settings name it (the mesh detail a run opens
 *  with).  A level caps each body's faces, so a mesh under the cap is
 *  drawn whole (round 1, item 2: "40 % of the faces" was not so); round
 *  3, item 2: "At most 40 % of it a body" was not English. */
export function detailSettingLabel(fraction: number): string {
  return fraction >= 1 ? "Full (the server's level)" : `At most ${Math.round(fraction * 100)} % of full`;
}

/** The status line while meshes load (U-11, P-4: a detail change on a
 *  large run took most of a minute with "N meshes loading" in the info
 *  panel alone): how many are in, of how many, at what level; the meshes
 *  already drawn stay until each new one arrives. */
export function meshProgress(done: number, total: number, level: string): string {
  return `meshes at ${level}: ${done} of ${total} in (the server decimates a level it has not made before; the meshes drawn stay until theirs arrive)`;
}

/** The status line when meshes could not be loaded (B-8: it said "5
 *  mesh(es) not loaded: see the body list" while the old meshes were
 *  still drawn, the menu showing the level asked for and the body list
 *  saying nothing).  `kept`: how many of the failed are still drawn at the
 *  level before; `reverted`: the menu went back to it (none came). */
export function meshFailure(failed: number, kept: number, level: string, previous: string | null, reverted: boolean): string {
  const what = `${failed} ${failed === 1 ? "mesh" : "meshes"} not loaded at ${level}`;
  const still = kept ? `: ${kept === failed ? "drawn" : `${kept} drawn`} as before${previous ? ` (${previous})` : ""}` : ": drawn as markers";
  const menu = reverted ? "; the menu is back at the level drawn" : "";
  return `${what}${still}${menu} (the body list marks them; choose the level again to retry)`;
}

/** The status line for a server with nothing to open (U-12: "no runs
 *  under the server's roots", naming neither the roots nor what goes
 *  there). */
export function emptyRootText(roots: readonly string[]): string {
  const where = roots.length ? roots.join(", ") : "(no roots)";
  return (
    `Nothing to open under ${roots.length === 1 ? "the server's root" : "the server's roots"}: ${where}. ` +
    "Put a run there (a folder holding trajectory.npz, or an .isim from involve run) or a scene (an .iscene, a scene .json), " +
    "then press Refresh in the files panel; or start involve serve with --root naming where they are."
  );
}

/** The tooltip for a body under the pointer (rung N.6, F-3: before it,
 *  hovering a body did nothing and same-kind bodies looked alike): its
 *  name and its kind, and, for a body the scene gives no mesh, that what
 *  is drawn is the scene's geometry (glyphs.ts), or (rung AH.9) the words
 *  `noMesh` gives for it: its shape (shape.ts drawnFromWords).  Text, not
 *  markup. */
export function bodyTip(name: string, kind: string, hasMesh: boolean, noMesh = "no mesh: drawn from the scene"): { name: string; detail: string } {
  return { name, detail: `${kind}${hasMesh ? "" : ` (${noMesh})`}` };
}

/** The grid's cell in the legend (F-5): a cell is a tenth of the model's
 *  size, so it changes from run to run and must be said.  `cell` in m.
 *  Nothing while the grid is hidden (`shown`, Settings > Grid: the
 *  closing walk-through, round 4, found the note describing a grid that
 *  was not drawn). */
export function gridText(cell: number, shown = true): string {
  if (!shown || !(cell > 0) || !Number.isFinite(cell)) return "";
  return `Grid: one square is ${fmtCell(cell)} ${units().length} across.`;
}

/** The title's version and its tooltip (rung N.7): the server's own, as
 *  `involve version` prints them; never a number written into the app. */
export function brandText(version: string | null, commit: string | null): { version: string; title: string } {
  if (!version) return { version: "", title: "the server did not say its version" };
  return { version, title: `Involve ${version}${commit ? `, commit ${commit}` : ""}` };
}

/** The run's name as its card and the browser's tab show it (rung M.6, the
 *  stranger's walk 1: served a folder, every run read "relay/relay",
 *  "tackle/tackle", the run's name being its path under the root less the
 *  extension).  When the file's name is its folder's, the folder is said
 *  once ("relay"; "out/relay/relay" is "out/relay"); any other name is
 *  shown whole.  The whole path is the card's tooltip (`title`). */
export function runLabel(name: string): { text: string; title: string } {
  const parts = name.split("/");
  const n = parts.length;
  const text = n >= 2 && parts[n - 1] !== "" && parts[n - 1] === parts[n - 2] ? parts.slice(0, n - 1).join("/") : name;
  return { text, title: name };
}

/** What an item of the listing is, in the error page's words: a scene
 *  alone (`kind` "scene") or a run (rung M.6, the stranger's walk 3: an
 *  unreadable scene was "This run cannot be shown").  An id the listing
 *  does not hold (a mistyped address) is a run. */
export type Shown = "run" | "scene";

export function shownAs(kind: string | null | undefined): Shown {
  return kind === "scene" ? "scene" : "run";
}

/** The error page's heading. */
export function errorTitle(what: Shown): string {
  return `This ${what} cannot be shown`;
}

/** Whether the server's refusal says the address names no run it has (a
 *  404, or a 400 "bad run id"): the error page then opens the files, where
 *  the runs it has are listed (rung M.6, the stranger's walk 1: a mistyped
 *  address opened on the View). */
export function runNotFound(code: number | null, detail = ""): boolean {
  return code === 404 || (code === 400 && /\bbad run id\b/.test(detail));
}

/** What the server's refusal of a run means to someone looking at it, by
 *  its status and its words (`detail`, the error page's line above the
 *  hint).  A 400 is either a run id the server will not look up (a root
 *  that is not a number, `..`, an empty part: "bad run id ...") or a
 *  request past its bounds ("... at most N", ui/PROTOCOL.md); the closing
 *  walk-through, round 3, item 4: `?run=nope%2Fx.isim` was told "larger
 *  than its limits", which it was not. */
export function errorHint(code: number | null, detail = "", id = "", what: Shown = "run"): string {
  switch (code) {
    case 422:
      // a scene alone is the maker's own file, mended by hand (rung M.6,
      // the stranger's walk 3: "a scene is not a run")
      if (what === "scene")
        return "The server read the scene and refused it (the detail above names the field and what it expects). Correct the scene file, then Try again; `involve check` says the same.";
      return "The server read the file and refused it: it is not a run this viewer can read (the detail above says what). Pick another run, or write the file again with Involve.";
    case 404:
      // the address may be mistyped as well as the file moved (rung M.6:
      // a mistyped run was told it "was moved or deleted")
      return `There is ${id ? `no run named "${id.replace(/^\d+\//, "")}"` : "no such run"} here: the address may be mistyped, or the file moved or deleted. Pick a run from the files.`;
    case 503:
      return "The server is busy or shutting down: try again in a moment.";
    case 400:
      if (/\bbad run id\b/.test(detail))
        return "The address names no run the server can look up: a run id is a root's number, a slash and the file's path under that root (as the files panel opens them). Pick a run from the files.";
      if (/\bat most\b/.test(detail)) return "The server refused the request as larger than its limits (the detail above says which).";
      return "The server refused the request as malformed (the detail above says why). Pick a run from the files.";
    case 414:
      return "The server refused the request as larger than its limits.";
    case null:
      return "The server could not be reached.";
    default:
      return "The server failed to answer; its log says why.";
  }
}
