// The address bar (rung N.6a: the audit's B-1, B-7, B-11, U-7 and U-19),
// pure logic; main.ts reads `location` and calls `history` with what this
// says.
//
// `?run=ID&frame=N` opens a run at a frame, and is kept up to date so that
// a view can be reloaded or shared.  Three things went wrong with it
// (N.6's audit, 1.1.0; its report not kept):
//
// - B-1: `frame=abc` or `frame=12.7` left the page "loading" for good: the
//   clamp `Math.min(Math.max(frame, 0), n - 1)` keeps NaN as NaN and a
//   fraction as a fraction, and no frame has either index.  A frame in
//   the address is now read as the nearest whole frame, anything that is
//   not a number as 0 (as `-5` already gave 0 and `99999` the last).
// - B-11: while playing the address was never written (only on a pause),
//   so a link copied during play was stale.  It is now written while
//   playing too, at most once every ADDRESS_INTERVAL_MS: browsers limit
//   how often a page may replace its history entry (Chromium warns and
//   throttles at about a hundred in ten seconds), and a frame a refresh
//   would be far over that.
// - U-7 and U-19: opening a run replaced the history entry, so Back left
//   the viewer instead of going to the run before.  Opening a run from the
//   file tree (or a retry onto another run) now adds an entry; the first
//   run a page opens, a frame change and a Back or Forward replace or
//   write nothing.  The section, the camera and hidden bodies stay out of
//   the address (owner, item 3; the U-7 ruling).

/** While playing, the address is written at most this often (ms). */
export const ADDRESS_INTERVAL_MS = 1000;

/** The frame an address asks for, before the run's length is known: the
 *  nearest whole number at or above 0; 0 for anything that is not a
 *  finite number (a missing, empty or garbled `frame=`). */
export function frameParam(raw: string | null): number {
  if (raw === null || raw.trim() === "") return 0;
  const v = Number(raw);
  if (!Number.isFinite(v)) return v === Infinity ? Number.MAX_SAFE_INTEGER : 0;
  return Math.max(0, Math.round(v));
}

/** A frame asked for, clamped to a run of `n` frames: a whole index in
 *  0 .. n - 1 (0 for a run with none, or a request that is not a number). */
export function clampFrame(frame: number, n: number): number {
  if (!(n > 0)) return 0;
  const f = Number.isFinite(frame) ? Math.round(frame) : frame === Infinity ? n - 1 : 0;
  return Math.min(Math.max(f, 0), n - 1);
}

/** The address of a run at a frame (the query string, the page's own path
 *  kept by the caller), and the theme the page was opened with if one was
 *  (rung N.7: the VS Code pane names the editor's; kept, so a reload in
 *  the pane keeps it). */
export function runAddress(id: string, frame: number, theme: "light" | "dark" | null = null): string {
  return `?run=${encodeURIComponent(id)}&frame=${frame}${theme ? `&theme=${theme}` : ""}`;
}

/** What was asked for by an address: the run (null: none named, or named
 *  empty - `?run=` opened nothing and said the roots were empty beside a
 *  tree of 36 items, N.6's second pass, S-1), the frame, and a theme
 *  ("light" or "dark"; anything else is none). */
export function readAddress(search: string): { run: string | null; frame: number; theme: "light" | "dark" | null } {
  const p = new URLSearchParams(search);
  const t = p.get("theme");
  return { run: p.get("run") || null, frame: frameParam(p.get("frame")), theme: t === "light" || t === "dark" ? t : null };
}

/** Why a run is being opened, which decides what happens to the history:
 *  - "start": the page's first run (from its address or the first in the
 *    list): the entry the page was opened with is replaced;
 *  - "user": a run opened from the file tree, or a retry onto a run other
 *    than the one in the address: a new entry, so Back returns;
 *  - "history": a Back or Forward: the browser has moved already, nothing
 *    is written;
 *  - "retry": the same run tried again: replaced. */
export type OpenCause = "start" | "user" | "history" | "retry";

export function historyAction(cause: OpenCause, sameRun: boolean): "push" | "replace" | "none" {
  if (cause === "history") return "none";
  if (cause === "user" && !sameRun) return "push";
  return "replace";
}

/** Whether the frame shown should be written to the address now: always
 *  when paused (a step, a scrub), and while playing once
 *  ADDRESS_INTERVAL_MS has passed since the last write. */
export function addressDue(playing: boolean, lastWriteMs: number, nowMs: number): boolean {
  return !playing || nowMs - lastWriteMs >= ADDRESS_INTERVAL_MS;
}
