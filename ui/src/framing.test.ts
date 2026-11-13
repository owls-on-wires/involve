import { describe, expect, it } from "vitest";
import { NO_DEBTS, decide, type Cause, type Debts, type Now } from "./framing";

// The framing rule (GOAL.md item 1, rung M.1): the view framed only when
// the user asks, or for the run's own framing before the user has moved
// the camera.  Each sequence below is a path M.1's verifications found.

/** Runs causes in order from a run just opened; each step's decision. */
function walk(steps: [Cause, Now][]): { refit: boolean; frame: boolean; measure: boolean; debts: Debts }[] {
  let debts = decide(NO_DEBTS, "opened", { meshesIn: false, cameraTouched: false }).debts;
  return steps.map(([cause, now]) => {
    const d = decide(debts, cause, now);
    debts = d.debts;
    return d;
  });
}

const loading = { meshesIn: false, cameraTouched: false };
const inUntouched = { meshesIn: true, cameraTouched: false };
const inTouched = { meshesIn: true, cameraTouched: true };
const loadingTouched = { meshesIn: false, cameraTouched: true };

describe("decide: the run's own framing", () => {
  it("a run opened owes its framing on its meshes, and frames on its bodies now", () => {
    const d = decide({ opening: false, stroke: true, late: true }, "opened", loading);
    expect(d).toEqual({ refit: false, frame: true, measure: false, debts: { opening: true, stroke: false, late: false } });
  });
  it("pays the opening's debt when the meshes are in, the camera untouched", () => {
    const [d] = walk([["meshesIn", inUntouched]]);
    expect(d).toEqual({ refit: true, frame: true, measure: false, debts: NO_DEBTS });
  });
  it("pays the stroke's debt when the last chunk comes after the meshes, the camera untouched", () => {
    const [, d] = walk([
      ["meshesIn", inUntouched],
      ["strokeIn", inUntouched],
    ]);
    expect(d).toEqual({ refit: true, frame: true, measure: false, debts: NO_DEBTS });
  });
  it("a stroke in before the meshes waits for them", () => {
    const [a, b] = walk([
      ["strokeIn", loading],
      ["meshesIn", inUntouched],
    ]);
    expect(a!.refit).toBe(false);
    expect(a!.debts).toEqual({ opening: true, stroke: true, late: false });
    expect(b).toEqual({ refit: true, frame: true, measure: false, debts: NO_DEBTS });
  });
  it("a reload that supersedes the opening's load makes the run's framing (the second verification)", () => {
    // the opening's load dead, never reaching meshesIn; the reload's does
    const [d] = walk([["meshesIn", inUntouched]]);
    expect(d!.refit).toBe(true);
  });
});

describe("decide: nothing but the user moves the view once the camera is touched", () => {
  it("a detail reload after the framing refits nothing (the first verification)", () => {
    const [, d] = walk([
      ["meshesIn", inUntouched],
      ["meshesIn", inUntouched],
    ]);
    // the reload's meshes measured (a drum widened, the section's stroke):
    // nothing the camera sees moves
    expect(d).toEqual({ refit: false, frame: false, measure: true, debts: NO_DEBTS });
  });
  it("the stroke in during a reload, after the user's orbit: the reload's end refits nothing (the third verification)", () => {
    const [, mid, end] = walk([
      ["meshesIn", inUntouched], // framed on the meshes
      ["strokeIn", loadingTouched], // orbited, a level picked, the frames in
      ["meshesIn", inTouched], // the level's meshes in
    ]);
    expect(mid!.refit || mid!.frame).toBe(false);
    expect(end!.refit || end!.frame).toBe(false);
    // owed still: the user's next Reset pays it
    expect(end!.debts.stroke).toBe(true);
  });
  it("the user orbiting after the debt is made and before it is paid keeps the view", () => {
    const [, end] = walk([
      ["strokeIn", loading], // the debt made, the camera untouched
      ["meshesIn", inTouched], // orbited since
    ]);
    expect(end).toEqual({ refit: false, frame: false, measure: true, debts: { opening: true, stroke: true, late: false } });
  });
  it("no cause but the user's frames or refits a touched camera", () => {
    for (const opening of [false, true])
      for (const stroke of [false, true])
        for (const cause of ["strokeIn", "meshesIn", "meshLate", "window"] as const)
          for (const meshesIn of [false, true]) {
            const d = decide({ opening, stroke, late: false }, cause, { meshesIn, cameraTouched: true });
            expect(d.refit, `${cause} ${opening} ${stroke} ${meshesIn}`).toBe(false);
            expect(d.frame, `${cause} ${opening} ${stroke} ${meshesIn}`).toBe(false);
          }
  });
  it("never refits while meshes are loading", () => {
    for (const cause of ["opened", "strokeIn", "meshesIn", "meshLate", "asked", "window"] as const)
      for (const cameraTouched of [false, true])
        expect(decide({ opening: true, stroke: true, late: false }, cause, { meshesIn: false, cameraTouched }).refit).toBe(false);
  });
});

describe("decide: the user asks", () => {
  it("Reset view pays what is owed, measured on the meshes, and frames", () => {
    const [, , reset] = walk([
      ["meshesIn", inUntouched],
      ["strokeIn", inTouched],
      ["asked", inTouched],
    ]);
    expect(reset).toEqual({ refit: true, frame: true, measure: false, debts: NO_DEBTS });
  });
  it("Reset view with nothing owed frames without a refit", () => {
    expect(decide(NO_DEBTS, "asked", inTouched)).toEqual({ refit: false, frame: true, measure: false, debts: NO_DEBTS });
  });
  it("Reset view while the meshes load frames and keeps the debt for them", () => {
    const d = decide({ opening: true, stroke: false, late: false }, "asked", loadingTouched);
    expect(d).toEqual({ refit: false, frame: true, measure: false, debts: { opening: true, stroke: false, late: false } });
  });
});

describe("decide: the window resized", () => {
  it("frames an untouched camera, never refits, keeps the debts", () => {
    const debts = { opening: true, stroke: true, late: false };
    expect(decide(debts, "window", inUntouched)).toEqual({ refit: false, frame: true, measure: false, debts });
    expect(decide(debts, "window", inTouched)).toEqual({ refit: false, frame: false, measure: false, debts });
  });
});

describe("decide: a late mesh and a load's measures (M.2)", () => {
  it("a mesh come on a retry after the framing is owed to the user, never paid by the app", () => {
    const [, late, reload, stroke] = walk([
      ["meshesIn", inUntouched], // framed on the meshes, one failed
      ["meshLate", inUntouched], // it came on a retry
      ["meshesIn", inUntouched], // a detail reload, the camera untouched
      ["strokeIn", inUntouched], // the last chunk
    ]);
    expect(late).toEqual({ refit: false, frame: false, measure: true, debts: { opening: false, stroke: false, late: true } });
    expect(reload!.refit || reload!.frame).toBe(false);
    // the stroke's framing paid while untouched; the late debt kept
    expect(stroke).toEqual({ refit: true, frame: true, measure: false, debts: { opening: false, stroke: false, late: true } });
  });
  it("the user's next framing pays it", () => {
    const d = decide({ opening: false, stroke: false, late: true }, "asked", inTouched);
    expect(d).toEqual({ refit: true, frame: true, measure: false, debts: NO_DEBTS });
    // not while the meshes load: kept for them
    expect(decide({ opening: false, stroke: false, late: true }, "asked", loadingTouched).debts.late).toBe(true);
  });
  it("a load in under a moved camera is measured, not refitted", () => {
    const [d] = walk([["meshesIn", inTouched]]);
    expect(d).toEqual({ refit: false, frame: false, measure: true, debts: { opening: true, stroke: false, late: false } });
    // nothing is measured before the meshes are in
    expect(decide(NO_DEBTS, "meshesIn", loadingTouched).measure).toBe(false);
    expect(decide(NO_DEBTS, "meshLate", loadingTouched).measure).toBe(false);
  });
});
