// When the view is framed: the one rule (GOAL.md, rung M.1; the owner's
// item 1: "no UI element changes should shift the view, only user view
// controls"), pure logic; main.ts asks it at every place a framing could
// happen and does what it says, viewer.ts draws it.
//
// Two acts are kept apart.  A *refit* measures the model again - its box
// over the meshes and the stroke (viewer.refit): the root's scale, the
// world's centre and the grid change, so the model changes size and place
// on screen under whatever camera there is.  A *frame* puts the camera at
// the home direction (or the user's chosen one) fitted to that box.
//
// The rule:
// - The user asks for a framing (Reset view, a standard view, Settings'
//   Up, a run opened): the camera is framed, and the model refitted first
//   if a framing is owed and its meshes are in.
// - Anything else - meshes come in, a level's meshes reloaded, a late
//   mesh's retry, the run's last frame chunk - refits and frames only to
//   pay the run's own framing, and only while the camera is as the app
//   left it.  Once the user has moved the camera, nothing that loads,
//   completes or reloads moves the view; the debt waits for the user's
//   next Reset or standard view.
// - The window resized (the canvas is the grid's, not a panel's) frames
//   the camera again only while it is untouched; it never refits.
//
// The run's framing is owed as two debts, not one flag.  The opening's:
// from the run opened until a load's meshes are all in (failed ones
// counted).  The stroke's: from the run's last chunk until its meshes are
// in.  M.1's verifications found three paths, each a fix of the last, by
// which a single `fitOwed` flag let a detail reload re-frame the view:
// every reload refitted (c5001b5); the opening's framing lost when a
// reload superseded its load (d3485f5); and the stroke's debt set under a
// camera the user had already moved, then paid by the reload's end
// (60a07b2: mk2_cycle's scale 242.66 to 90.04, the model a third of its
// size).  Here whether the camera was touched is asked when a debt is
// paid, not when it is made, since the user may orbit in between.

/** The run's framing owed: the opening's (framed on its meshes) and the
 *  stroke's (framed over the whole run's frames). */
export interface Debts {
  readonly opening: boolean;
  readonly stroke: boolean;
}

/** Nothing owed: no run, or its framing made. */
export const NO_DEBTS: Debts = { opening: false, stroke: false };

/** What happened:
 *  - `opened`: a run is being opened (its first framing is viewer.load's
 *    home, on the bodies and the first frame; the meshes' is owed);
 *  - `strokeIn`: the run's last frame chunk is in;
 *  - `meshesIn`: a mesh load's meshes are all in - the opening's, a detail
 *    level's reload, or a late mesh's retry;
 *  - `asked`: the user asked for a framing (Reset view, a standard view,
 *    Settings' Up);
 *  - `window`: the window changed size. */
export type Cause = "opened" | "strokeIn" | "meshesIn" | "asked" | "window";

/** The state the rule reads. */
export interface Now {
  /** Every mesh of the current load in (or failed): what a refit measures. */
  readonly meshesIn: boolean;
  /** The camera moved by the user since it was last framed. */
  readonly cameraTouched: boolean;
}

/** What to do: refit the model first, then frame the camera (or, for
 *  `asked`, let the user's own control frame it), and the debts after. */
export interface Decision {
  readonly refit: boolean;
  readonly frame: boolean;
  readonly debts: Debts;
}

/** The framing rule (the module's comment). */
export function decide(debts: Debts, cause: Cause, now: Now): Decision {
  const owed = debts.opening || debts.stroke;
  switch (cause) {
    case "opened":
      // a new run: its own debts, none of the last run's
      return { refit: false, frame: true, debts: { opening: true, stroke: false } };
    case "strokeIn": {
      // owed whatever the camera: paid now only if it may be
      const d: Debts = { opening: debts.opening, stroke: true };
      return pay(d, now);
    }
    case "meshesIn":
      return pay(debts, now);
    case "asked": {
      // the user's control frames the camera; the model measured first
      // when what it is measured on is in
      const refit = owed && now.meshesIn;
      return { refit, frame: true, debts: refit ? NO_DEBTS : debts };
    }
    case "window":
      return { refit: false, frame: !now.cameraTouched, debts };
  }
}

/** The app's own framing: the debts paid if the meshes are in and the
 *  camera is still as the app left it, else kept. */
function pay(debts: Debts, now: Now): Decision {
  const refit = (debts.opening || debts.stroke) && now.meshesIn && !now.cameraTouched;
  return { refit, frame: refit, debts: refit ? NO_DEBTS : debts };
}
