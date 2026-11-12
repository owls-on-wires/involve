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

/** The cables' line: how many, how many shown, the points of those shown. */
export function cablesLine(total: number, shown: number, points: number): string {
  const vis = shown < total ? `${shown} of ${total} shown` : "";
  const pts = points ? `${points.toLocaleString("en-US")} points` : "";
  const inner = [vis, pts].filter((s) => s).join(", ");
  return `Cables: ${total}${inner ? ` (${inner})` : ""}`;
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

/** A mesh detail level as the menu names it: short enough not to be cut
 *  off in the menu (U-10: "50,000 faces a body (serv"); the menu's title
 *  says the rest. */
export function detailLabel(faces: number | null, full: boolean): string {
  if (faces === null) return "-";
  return `${faces.toLocaleString("en-US")} faces${full ? " (full)" : ""}`;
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
 *  is drawn is the scene's geometry (glyphs.ts).  Text, not markup. */
export function bodyTip(name: string, kind: string, hasMesh: boolean): { name: string; detail: string } {
  return { name, detail: `${kind}${hasMesh ? "" : " (no mesh: drawn from the scene)"}` };
}

/** The grid's cell in the legend (F-5): a cell is a tenth of the model's
 *  size, so it changes from run to run and must be said.  `cell` in m. */
export function gridText(cell: number): string {
  if (!(cell > 0) || !Number.isFinite(cell)) return "";
  return `Grid: one square is ${fmtCell(cell)} ${units().length} across.`;
}

/** The title's version and its tooltip (rung N.7): the server's own, as
 *  `involve version` prints them; never a number written into the app. */
export function brandText(version: string | null, commit: string | null): { version: string; title: string } {
  if (!version) return { version: "", title: "the server did not say its version" };
  return { version, title: `Involve ${version}${commit ? `, commit ${commit}` : ""}` };
}
