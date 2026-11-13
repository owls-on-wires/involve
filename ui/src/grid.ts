// The grid's squares in round numbers (GOAL.md, rung M.2; the closing
// walk-through, round 5).  Pure: viewer.ts draws the grid it plans, the
// legend (info.ts, gridText) says the square's size.
//
// Why.  Since F-5 the grid was 200 display units cut in 20, so a square
// was a tenth of the model's largest extent: 23.7 mm on one run, 4.81 mm on
// the next.  The legend said so, but a square of 23.7 mm measures nothing
// by eye.  A square is now the round length - 1, 2 or 5 times a power of
// ten, in the length unit the settings show (mm, m or in) - nearest a
// tenth of the model on a log scale, so the grid still reads at the same
// density, and the grid spans about twice the model, as before.  A change
// of length unit plans it again (an inch grid in inches).

/** About this many squares across the model (F-5's tenth). */
export const GRID_CELLS = 10;
/** The grid spans about this many times the model's largest extent (F-5's
 *  200 display units for a model fitted into 100). */
export const GRID_SPAN = 2;
/** The mantissas of a round length. */
export const ROUND_STEPS = [1, 2, 5] as const;

/** The round length (metres) nearest `target` metres on a log scale: 1, 2
 *  or 5 times a power of ten of the unit `unitM` metres long (0.001 for
 *  mm, 1 for m, 0.0254 for in).  A target that is not a positive finite
 *  length gives one unit. */
export function roundCell(target: number, unitM: number): number {
  if (!(target > 0) || !Number.isFinite(target) || !(unitM > 0)) return unitM > 0 ? unitM : 1;
  const x = target / unitM; // in the unit
  const e = Math.floor(Math.log10(x));
  let best = 0;
  let bestErr = Infinity;
  // the candidates around x: each mantissa at the power below, at and above
  for (let k = e - 1; k <= e + 1; k++)
    for (const m of ROUND_STEPS) {
      const c = m * 10 ** k;
      const err = Math.abs(Math.log(c / x));
      if (err < bestErr - 1e-12) [best, bestErr] = [c, err];
    }
  // 10^k made exact in the unit (0.1 * 3 is not 0.3 in binary: the
  // mantissa and the power multiplied once, from the decimal string)
  return Number(best.toPrecision(1)) * unitM;
}

/** Whether `cell` metres is a round length in the unit (`roundCell`'s
 *  set), to a part in 10^9: the tests' check of what is drawn. */
export function isRound(cell: number, unitM: number): boolean {
  if (!(cell > 0) || !(unitM > 0)) return false;
  const x = cell / unitM;
  const e = Math.floor(Math.log10(x) + 1e-12);
  const m = x / 10 ** e;
  return ROUND_STEPS.some((s) => Math.abs(m / s - 1) < 1e-9);
}

/** The grid for a model of largest extent `size` metres: the square's side
 *  (`cell`, metres), how many squares across (`divisions`, even, so the
 *  centre lines cross under the model's centre) and its whole side
 *  (`extent`, metres). */
export function gridPlan(size: number, unitM: number): { cell: number; divisions: number; extent: number } {
  const s = size > 0 && Number.isFinite(size) ? size : 1;
  const cell = roundCell(s / GRID_CELLS, unitM);
  // at least two squares; a round cell is within a factor of about 1.6 of
  // the tenth, so this is about 20, never more than 40
  const divisions = Math.max(2, 2 * Math.ceil((GRID_SPAN * s) / cell / 2));
  return { cell, divisions, extent: divisions * cell };
}
