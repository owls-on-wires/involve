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
//! - [`linalg`]: the Newton direction (LU, or least-norm when singular),
//!   and the step's products and dots, in Involve's own arithmetic (rung
//!   C.2; from R.6 to C.2 they were the reference's OpenBLAS's, to the bit).
//! - [`interp`]: NumPy's `interp` for one abscissa.
//!
//! Status: rung R.6 - the model and the step: prescribed drives (`angle`,
//! `velocity`), gravity, loads, stops, slide friction, the cord law, the
//! capstan at vias and wraps, drums, `NODE_DRAG`, `GAP_HOLD`,
//! `SINGULAR_PIVOT` (rung R.3); the motor (torque-speed line, torque
//! limit, duty table), the no-back (two-way and one-way), `duty_cap`, an
//! angle table handed to its motor after its last time, a joint's drag,
//! the hinge thrust bearing with `THRUST_LAG`, and the energy record over
//! all of them (rung R.4).  From rung R.6 to C.2 the step's LU, products
//! and dots were the reference's own arithmetic (OpenBLAS's, so mk2's level
//! 5 runs followed the reference step for step); since C.2 they are plain
//! Rust in [`linalg`].  A mass
//! from a mesh's volume is refused by name (no reference scene uses it).
//!
//! Rung E.2 (1.6.0) adds the linear spring (`springs[]`): a
//! stiffness and a damper between two bodies' points, or a body's and the
//! world's, laid at a preload or a rest length; its force enters the
//! momentum rows and the bodies' force (a slide's friction bound sees it),
//! its stored energy `elastic` and its damper's work `damp`.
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
pub mod law;
pub mod linalg;
pub mod loops;
pub mod model;
pub mod run;
pub mod runner;
pub mod solver;
pub mod telemetry;
pub mod traj;

pub use model::Model;
pub use run::{Prepared, Run, Stopped, frame_count, prepare, run, run_with};
pub use solver::{Counters, ENERGY_KEYS, NodeTerms, Solver, TState, lay_refusals, steps_to};
pub use traj::TrajFrame;

/// A refusal of the scene's field at `field` (rung AK.10, 1.25.0's item 8,
/// part 2): in the reader's own form, `field: expected X; found Y; adjust:
/// Z`, made by [`involve_scene::SceneError`]'s `Display` so that the two
/// never differ, its path the document's as the reader writes it
/// (`cords[0](rope).nodes[2]`, `bodies[2](drum).guides[0](top)`:
/// [`at`]) and its adjustment an imperative naming the field or the value.
/// The arguments in [`involve_scene::SceneError::new`]'s order.  Every
/// [`Error::Scene`] this crate makes is made here: the source test
/// `every_scene_error_is_a_refusal` fails on one made another way.
pub(crate) fn refuse(
    field: impl std::fmt::Display,
    found: impl Into<String>,
    expected: impl Into<String>,
    adjust: impl Into<String>,
) -> Error {
    scene(&involve_scene::SceneError {
        file: None,
        field: field.to_string(),
        found: found.into(),
        expected: expected.into(),
        adjust: adjust.into(),
    })
}

/// A [`involve_scene::SceneError`] made the tendon mode's refusal (its text, [`refuse`]'s form).
pub(crate) fn scene(e: &involve_scene::SceneError) -> Error {
    Error::Scene(e.to_string())
}

/// The paths of the scene's items a refusal names (rung AK.10), as the
/// reader labels them (`involve_scene::error::Path`: an item's index and
/// its name, or its body's, in parentheses).
pub(crate) mod at {
    use involve_scene::error::Path;

    /// `bodies[i](name)`.
    pub fn body(i: usize, name: &str) -> Path {
        Path::root().key("bodies").item(i, Some(name))
    }

    /// `<list>[i](label)` at the top level, version 19's layout (rung
    /// AN.7: the lists of the old `tendons` section stand there): a cord
    /// (`cords`), a joint (labelled by its body), a spring, a coupling, a
    /// law, a pin, a slot, a force law.
    pub fn element(list: &str, i: usize, label: &str) -> Path {
        Path::root().key(list).item(i, Some(label))
    }

    /// `drives[i](body)`.
    pub fn drive(i: usize, body: &str) -> Path {
        Path::root().key("drives").item(i, Some(body))
    }

    /// `<list>[i]` of the lists that stood in the old `scenario` (`stops`,
    /// `contacts`; version 19's top level, rung AN.7), labelled where the
    /// reader labels it (a contact by its name; a stop has none).
    pub fn risen(list: &str, i: usize, label: Option<&str>) -> Path {
        Path::root().key(list).item(i, label)
    }

    /// `solver.<field>`: a field of the step's settings (the old
    /// `tendons.settings`, version 19's `solver`, rung AN.7).
    pub fn solver(field: &str) -> Path {
        Path::root().key("solver").key(field)
    }

    /// Body `bi`'s guide named `guide` in `sc` (`bodies[2](drum).guides[0](top)`),
    /// or the body's `guides` when it has no guide of that name.
    pub fn guide(sc: &involve_scene::Scene, bi: usize, guide: &str) -> Path {
        let b = &sc.bodies[bi];
        let p = body(bi, &b.name).key("guides");
        match b
            .guides
            .iter()
            .position(|g| g.name.as_deref() == Some(guide))
        {
            Some(k) => p.item(k, Some(guide)),
            None => p,
        }
    }

    /// The names in `names`, quoted and joined (`"a", "b"`), or `none`:
    /// what an adjustment offers.
    pub fn names<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
        let v: Vec<String> = names.into_iter().map(|n| format!("{n:?}")).collect();
        if v.is_empty() {
            "none".to_string()
        } else {
            v.join(", ")
        }
    }
}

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
    /// A cord's segment ran out (rung S.1, 1.3.0's item 3): its span
    /// passed through zero length, or the step failed with its length or
    /// rest length within one step of zero.  The run stops there; the
    /// route monitor writes it as a `route_run_out` event.
    RanOut(Box<RunOut>),
}

/// A segment run out (rung S.1, 1.3.0's item 3): which, where and when.
///
/// The tendon mode has no contact between a cord's end and the node it is
/// drawn up to: a tail end pulled up to its via (or a via's cord pulled
/// through to its last millimetre) has a segment whose length and rest
/// length go to zero together, where the cord law `EA (L / L0 - 1)` has no
/// limit and Newton cannot converge; an end driven past its via, the cord
/// slack, passes through the hole and its span comes out the other side.
/// Either way the mechanism the scene describes is gone (a knot meets the
/// post), and the model has no reading of what comes after, so the run
/// stops, naming the segment, rather than stopping with "the step does not
/// converge" and nothing to say why (D.5's trial 1, finding J).
#[derive(Clone, Debug, PartialEq)]
pub struct RunOut {
    /// The solver's time when it was found (s): the end of the step the
    /// span passed zero in, or the last committed step before the one that
    /// failed.
    pub t: f64,
    /// The cord's name.
    pub cable: String,
    /// The segment (segment j runs from node j to node j + 1; a closed
    /// cord's last, n - 1, from node n - 1 back to node 0).
    pub segment: usize,
    /// The node it ran out at: the segment's node that is not an end (the
    /// later one when neither is).
    pub node: usize,
    /// That node's type (`via`, `wrap`, `drum`, `end`).
    pub node_type: &'static str,
    /// The node's body.
    pub body: String,
    /// The segment's straight span's length then (m): what went to zero
    /// where the span ran out (passed through its node, of zero length, or
    /// turned round short beside it); at a failed step the span or the rest
    /// length, whichever was near zero.
    pub span: f64,
    /// The segment's length then (m): the span and, beside a wrap, the
    /// half of the wrap's arc the segment holds.
    pub length: f64,
    /// Its rest length then (m).
    pub rest: f64,
    /// Whether the step after it failed (true) or the span was found
    /// passed through zero or turned round beside its node (false).
    pub step_failed: bool,
}

impl std::fmt::Display for RunOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "t = {} s: cord {}'s segment {} ran out at node {} (the {} on {})",
            involve_scene::json::py_format_g(self.t, 6),
            self.cable,
            self.segment,
            self.node,
            self.node_type,
            self.body
        )
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Scene(m) => write!(f, "SceneError: {m}"),
            Error::Tendon(m) => write!(f, "TendonError: {m}"),
            Error::Numerical(m) => write!(f, "LinAlgError: {m}"),
            Error::RanOut(r) => write!(f, "TendonError: {r}"),
        }
    }
}

impl std::error::Error for Error {}
