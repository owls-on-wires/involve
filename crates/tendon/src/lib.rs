//! The tendon mode: rigid bodies on slides and hinges, joined by
//! route-level cords (end, via, wrap and drum nodes), stepped by backward
//! Euler with a semi-smooth Newton solve, a predictor, a line search, step
//! halving, `GAP_HOLD` and the singular-pivot fallback.  The translation of
//! the Python engine's `involve/tendon.py`, rung by rung as its design record
//! (the Python engine's design record) explains each fix.
//!
//! - [`model`]: the scene made a model (`TendonSolver.__init__`,
//!   `_compile`): bodies, coordinates and masses, drives, slide friction,
//!   stops, loads, cables.
//! - [`solver`]: the lay, the evaluation, the step's system, Newton, the
//!   step and its halving, the commit, the energy record, the readings.
//! - [`run`](mod@run): a run's frames at the scene's output rate (`run_tendon`'s
//!   loop, with a hook at every frame for the route monitor) and
//!   tendon.npz's meta.
//! - [`traj`]: the trajectory's frame and meta (`state()`, `traj_meta()`).
//! - [`linalg`]: the Newton direction (LU, or least-norm when singular).
//! - [`openblas`]: the LU as the reference's OpenBLAS computes it, to the bit
//!   (rung R.6).
//! - [`interp`]: NumPy's `interp` for one abscissa.
//!
//! Status: rung R.6 - the model and the step: prescribed drives (`angle`,
//! `velocity`), gravity, loads, stops, slide friction, the cord law, the
//! capstan at vias and wraps, drums, `NODE_DRAG`, `GAP_HOLD`,
//! `SINGULAR_PIVOT` (rung R.3); the motor (torque-speed line, torque
//! limit, duty table), the no-back (two-way and one-way), `duty_cap`, an
//! angle table handed to its motor after its last time, a joint's drag,
//! the hinge thrust bearing with `THRUST_LAG`, and the energy record over
//! all of them (rung R.4); the step's LU, products and dots in the
//! reference's own arithmetic (`openblas`, rung R.6: mk2's level 5 runs
//! follow the reference step for step until a least-norm step).  A mass
//! from a mesh's volume is refused by name (no reference scene uses it).
//!
//! The named constants (`STEP`, `NEWTON_TOL`, `NEWTON_MAX`, `HALVINGS`,
//! `GAP_HOLD`, `SINGULAR_PIVOT`, `NODE_DRAG` and the others) are in one
//! module, `involve_geom::consts` (rung R.2), with the Python's names,
//! values and reasons; this crate uses them from there.
//!
//! **Serial joints** (rung M.4b, Involve's own: the Python engine had
//! none): a body may be jointed to another moving body (`bodies[].parent`).
//! Its coordinate is relative to its parent; its pose is its parent's
//! carrying motion of its own joint's pose ([`involve_geom::chain`]); a
//! point's velocity per unit rate sums every coordinate up its chain, and
//! a chained coordinate's momentum row is Kane's
//! ([`solver::Solver`]'s `chain_inertia`).  A scene without a parent
//! computes what it always did, by the same arithmetic: the golden digests
//! hold.
//!
//! **Frames and signs** follow the Python: the world frame is right-handed
//! in metres; a slide's coordinate is its travel along its unit world axis
//! from the scene's pose (m), a hinge's its angle about its axis through
//! its position by the right-hand rule (rad); a segment's tension is
//! positive in tension and a cord never pushes; a stop's gap is positive
//! open and its force positive pushing the faces apart; a node's material
//! coordinate grows from the route's first node to its last.

pub mod interp;
pub mod linalg;
pub mod model;
pub mod openblas;
pub mod run;
pub mod solver;
pub mod traj;

pub use model::Model;
pub use run::{Prepared, Run, Stopped, frame_count, prepare, run, run_with};
pub use solver::{Counters, ENERGY_KEYS, Solver, TState, steps_to};
pub use traj::TrajFrame;

/// Why the tendon mode stopped or refused.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The scene is not one the tendon mode can run (Python's
    /// `SceneError` from `TendonSolver.__init__`).
    Scene(String),
    /// The step failed: a rest length not positive, or no convergence at
    /// the last halving (Python's `TendonError`).
    Tendon(String),
    /// The least-norm solve failed on a Jacobian that is not finite
    /// (Python's `LinAlgError`, which stops the run as well).
    Numerical(String),
    /// The scene needs what a later rung ports.
    NotPorted(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Scene(m) => write!(f, "SceneError: {m}"),
            Error::Tendon(m) => write!(f, "TendonError: {m}"),
            Error::Numerical(m) => write!(f, "LinAlgError: {m}"),
            Error::NotPorted(m) => write!(f, "NotPorted: {m}"),
        }
    }
}

impl std::error::Error for Error {}
