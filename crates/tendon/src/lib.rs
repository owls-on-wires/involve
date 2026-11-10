//! The tendon mode: rigid bodies on slides and hinges, joined by
//! route-level cords (end, via, wrap and drum nodes), stepped by backward
//! Euler with a semi-smooth Newton solve, a predictor, a line search, step
//! halving, `GAP_HOLD` and the singular-pivot fallback; the motor, the
//! no-back, joint drag and the thrust bearing; the energy record.  The
//! translation of `involve-py/involve/tendon.py`, rung by rung as its
//! design record (`involve-py/docs/INVOLVE-GOAL.md`) explains each fix.
//!
//! Status: rung R.0 has made this crate empty.  Rungs R.3 (prescribed
//! drives) and R.4 (the motor and the rest) fill it.  The named constants
//! (`STEP`, `NEWTON_TOL`, `HALVINGS`, `GAP_HOLD`, `SINGULAR_PIVOT`,
//! `NODE_DRAG` and the others) are in one module, `involve_geom::consts`
//! (rung R.2: the tangent iteration there is the first to read them), with
//! the Python's names, values and reasons; this crate uses them from there.
//!
//! Sign conventions follow the Python: a slide's coordinate is its travel
//! along its axis from the scene's pose (m), a hinge's its angle about its
//! axis by the right-hand rule (rad); a segment's tension is positive in
//! tension and a cord never pushes.
