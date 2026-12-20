//! `involve limits [--json]` (rung M.4a, 1.2.0; work-list item 7, the
//! owner's of 2026-11-13): the binary's constants, so that an agent or a
//! scene builder reads them instead of guessing.  As text, a section a
//! line each; with `--json`, one document (`docs/limits.md` names every
//! key and its unit).
//!
//! Derived, never transcribed: every value below is the constant the code
//! enforces (but the `scale` section's, what the release measured: rung
//! AL.4), named where it is defined (`involve_viewer::config::URL_MAX`,
//! `involve_scene::validate::LIMITS`, ...), never a number written again
//! here.  [`TABLE`] is the one table the command and its tests read; the
//! scene's bounds come from `validate::LIMITS` itself, with the fields
//! each bounds from `format::FIELDS`.  The tests
//! (`crates/involve/tests/limits.rs`) hold every `Limit` of `validate.rs`,
//! every constant of `config.rs`, `consts.rs` and the design check, and
//! `docs/scene-format.md`'s bounds to the document, and the keys to
//! `tests/limits_keys.txt`: a key, once printed, is never renamed or
//! dropped, since others read it.
//!
//! Left out on purpose: the GPU probe's block of `version --json` (it
//! reads this machine, not the binary, and can take a second); the
//! decimation's slots and queue are this machine's (half its cores) and
//! say so.

use std::fmt::Write as _;
use std::time::Duration;

use involve_geom::consts as solver;
use involve_scene::json::{DumpOptions, Json, dumps};
use involve_scene::validate::{LIMITS, Limit};
use involve_viewer::config;

/// The document's own version: a reader checks it before the keys.  It
/// changes only if a key's meaning changes, which the rule above forbids,
/// so it is expected to stay 1.
pub const DOCUMENT_VERSION: i64 = 1;

/// One constant's value, as the document writes it.
#[derive(Clone, Copy, Debug)]
pub enum Value {
    /// A whole number.
    Int(i64),
    /// A real number.
    Float(f64),
    /// A list of whole numbers.
    Ints(&'static [i64]),
    /// A value this machine decides (the cores): "this machine's" in the
    /// generated docs, the number on this machine in the command's output.
    Machine(fn() -> i64),
    /// A whole number the code computes in a function rather than holds
    /// in a constant (the decimation's defaults, `Decimation::default`):
    /// read from that function, so it is the code's own.
    Code(fn() -> i64),
}

/// One constant: its key (its section's member in the document), value,
/// unit, what it is, and where the code defines it.
#[derive(Clone, Copy, Debug)]
pub struct Constant {
    /// The key, unique in its section; never renamed or dropped once
    /// printed.
    pub key: &'static str,
    /// The value, the code's own constant.
    pub value: Value,
    /// The unit ("" for a count or a ratio).
    pub unit: &'static str,
    /// What it is and what happens past it.
    pub what: &'static str,
    /// The constant it is, as `crate path: NAME` (`crates/viewer/src/config.rs:
    /// URL_MAX`); the tests find every constant of a file among these.
    pub source: &'static str,
}

/// One section of the document: its key and its constants.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    /// The section's key.
    pub key: &'static str,
    /// What the section holds.
    pub what: &'static str,
    /// Its constants.
    pub constants: &'static [Constant],
}

#[expect(
    clippy::cast_possible_wrap,
    reason = "every constant passed is far below i64::MAX (the largest is 2^32 samples)"
)]
const fn int(x: usize) -> Value {
    Value::Int(x as i64)
}

#[expect(
    clippy::cast_possible_wrap,
    reason = "every constant passed is far below i64::MAX (the largest is 1 GiB)"
)]
const fn int64(x: u64) -> Value {
    Value::Int(x as i64)
}

const fn secs(d: Duration) -> Value {
    Value::Float(d.as_secs_f64())
}

const fn c(
    key: &'static str,
    value: Value,
    unit: &'static str,
    what: &'static str,
    source: &'static str,
) -> Constant {
    Constant {
        key,
        value,
        unit,
        what,
        source,
    }
}

#[expect(
    clippy::cast_possible_wrap,
    reason = "a count of cores, decimation slots or queue places: far below i64::MAX"
)]
fn decimation_jobs() -> i64 {
    involve_viewer::meshes::Decimation::default().jobs as i64
}

#[expect(
    clippy::cast_possible_wrap,
    reason = "a count of cores, decimation slots or queue places: far below i64::MAX"
)]
fn decimation_queue() -> i64 {
    involve_viewer::meshes::Decimation::default().queue as i64
}

#[expect(
    clippy::cast_possible_wrap,
    reason = "the decimations' face budget, 2 M: far below i64::MAX"
)]
fn decimation_faces() -> i64 {
    involve_viewer::meshes::Decimation::default().faces as i64
}

/// The decimation's wait bound in whole seconds (it is one: 120 s).
fn decimation_wait() -> i64 {
    involve_viewer::meshes::Decimation::default()
        .wait
        .as_secs()
        .cast_signed()
}

/// One decimation's time bound in whole seconds (it is one: 300 s).
fn decimation_timeout() -> i64 {
    involve_viewer::meshes::Decimation::default()
        .timeout
        .as_secs()
        .cast_signed()
}

/// The formats read and written.
const FORMATS: &[Constant] = &[
    c(
        "scene_read",
        Value::Ints(&involve_scene::READ_VERSIONS),
        "",
        "the scene format's versions read (`involve_scene`); a newer one is refused by its number",
        "crates/scene/src/legacy/normalize.rs: READ_VERSIONS",
    ),
    c(
        "scene_written",
        Value::Int(involve_scene::TENDON_SCENE_VERSION),
        "",
        // rung F.3: the sentence said "a spring raises it to the newest of `scene_read`", true
        // until a spring's size and the colours added a newer version; it names the spring's
        // constant by its source now, and `the_written_versions_are_the_sentences` holds the order.
        // It said `involve pack` wrote it: the writer is the scene crate's `Scene::to_json` (the
        // owner's ruling on attempt 3's question 4); pack and run copy the file's version.
        // Rung J.1: a node's twist added a newer version, so the size and the colour name their
        // constant by its source and the twist takes "the newest of `scene_read`" (the owner's
        // ruling of 2026-11-30); `the_written_versions_are_the_sentences` holds the order.
        // Rung K.2 (1.10.0): a runner or a bears_on added a newer one again, so the twist names
        // its constant by its source and the runner takes "the newest of `scene_read`".
        // Rung U.2 (1.12.0): a coupling added a newer one again, so the runner names its constant
        // by its source and the coupling takes "the newest of `scene_read`".
        // Rung W.2 (1.13.0): a pin or a slot added a newer one again, so the coupling names its
        // constant by its source and the loop takes "the newest of `scene_read`".
        // Rung X.2 (1.14.0): a screw or a joint spring added a newer one again, so the loop names
        // its constant by its source and the screw takes "the newest of `scene_read`".
        // Rung Y.2 (1.15.0): a contact added a newer one again, so the screw names its constant
        // by its source and the contact takes "the newest of `scene_read`".
        // Rung Z.2 (1.16.0): a law added a newer one again, so the contact names its constant by
        // its source and the law takes "the newest of `scene_read`".
        // Rung AA.2 (1.17.0): a joint's pin added a newer one again, so the law names its constant
        // by its source and the pin takes "the newest of `scene_read`".
        // Rung AB.2 (1.18.0): a belt added a newer one again, so the pin names its constant by its
        // source and the belt takes "the newest of `scene_read`".
        // Rung AC.2 (1.19.0): a joint of more than one coordinate added a newer one again, so the
        // belt names its constant by its source and the joint takes "the newest of `scene_read`".
        // Rung AD.2 (1.20.0): a force law added a newer one again, so the joint names its constant
        // by its source and the force law takes "the newest of `scene_read`".
        // Rung AH.3 (1.23.0): a display field added a newer one again, so the force law names
        // its constant by its source and the display field takes "the newest of `scene_read`"
        "the version `Scene::to_json` (the scene crate's writer) writes a scene with `tendons` \
         and no spring as; a spring raises it to `crates/scene/src/legacy/normalize.rs: \
         SPRING_SCENE_VERSION`, a spring's size or a `color` to `crates/scene/src/legacy/normalize.rs: \
         APPEARANCE_SCENE_VERSION`, a node's `twist` to `crates/scene/src/legacy/normalize.rs: \
         TWIST_SCENE_VERSION`, a `runner` or a `bears_on` to `crates/scene/src/legacy/normalize.rs: \
         RUNNER_SCENE_VERSION`, a coupling (`tendons.couplings`) to \
         `crates/scene/src/legacy/normalize.rs: COUPLING_SCENE_VERSION`, a pin or a slot \
         (`tendons.pins`, `tendons.slots`) to `crates/scene/src/legacy/normalize.rs: \
         LOOP_SCENE_VERSION`, a screw (a body of kind `screw`) or a joint spring (a \
         `tendons.springs` entry with `joint`) to `crates/scene/src/legacy/normalize.rs: \
         SCREW_SCENE_VERSION`, a contact (`scenario.contacts`) to \
         `crates/scene/src/legacy/normalize.rs: CONTACT_SCENE_VERSION`, a law (`tendons.laws`) to \
         `crates/scene/src/legacy/normalize.rs: LAW_SCENE_VERSION`, a joint's pin (a \
         `tendons.joints` entry with `pin_radius` or `pin`) to \
         `crates/scene/src/legacy/normalize.rs: PIN_SCENE_VERSION`, a belt (a cord's `closed` or a \
         node's `teeth`) to `crates/scene/src/legacy/normalize.rs: BELT_SCENE_VERSION`, a joint of \
         more than one coordinate (a body of kind `ball`, `cylindrical` or `universal`, a \
         body's `point`, `axis_a` or `axis_b`, a drive's `on`, or a `free` body beside \
         `tendons`) to `crates/scene/src/legacy/normalize.rs: BALL_SCENE_VERSION`, a force law \
         (`tendons.forces`) to `crates/scene/src/legacy/normalize.rs: FORCE_SCENE_VERSION`, a \
         display field (how a part is drawn, read by no solver: a coupling's `face_width`, a \
         stop's `depth` ...) to `crates/scene/src/legacy/normalize.rs: DISPLAY_SCENE_VERSION`, and \
         the tendon settings' `strict` (the rigid verdict) to the newest of `scene_read`. \
         `involve pack` and `involve run` keep the version the file states",
        "crates/scene/src/legacy/normalize.rs: TENDON_SCENE_VERSION",
    ),
    c(
        "scene_written_without_tendons",
        Value::Int(involve_scene::SCENE_VERSION),
        "",
        "the version `Scene::to_json` writes a scene without `tendons` as",
        "crates/scene/src/legacy/normalize.rs: SCENE_VERSION",
    ),
    c(
        "container",
        Value::Int(involve_container::FORMAT_VERSION),
        "",
        "the .iscene and .isim manifest's version (involve.json); a newer one is refused by name",
        "crates/container/src/lib.rs: FORMAT_VERSION",
    ),
    c(
        "trajectory",
        Value::Int(involve_output::trajectory::TRAJECTORY_VERSION),
        "",
        "trajectory.npz's `involve_trajectory` version",
        "crates/output/src/trajectory.rs: TRAJECTORY_VERSION",
    ),
    c(
        "viewer_protocol",
        Value::Int(involve_viewer::frames::PROTOCOL),
        "",
        "the viewer's protocol version (ui/PROTOCOL.md): additions keep it, a change would not",
        "crates/viewer/src/frames.rs: PROTOCOL",
    ),
    c(
        "scene_json_depth_most",
        int(involve_scene::json::MAX_DEPTH),
        "",
        "the deepest a scene's JSON may nest (arrays and objects); deeper is refused (65)",
        "crates/scene/src/json.rs: MAX_DEPTH",
    ),
];

/// A scene's meshes.
const MESH: &[Constant] = &[
    c(
        "faces_most",
        int(involve_scene::stl::MAX_FACES),
        "",
        "the most facets an STL may have (refused past it, naming the file)",
        "crates/scene/src/stl.rs: MAX_FACES",
    ),
    c(
        "coordinate_most",
        Value::Float(involve_scene::stl::MAX_COORDINATE),
        "m",
        "the largest coordinate a mesh may hold, either sign",
        "crates/scene/src/stl.rs: MAX_COORDINATE",
    ),
    c(
        "merge_digits",
        Value::Int(involve_scene::stl::MERGE_DIGITS as i64),
        "",
        "the decimals a vertex is rounded to when an STL's corners are merged into vertices",
        "crates/scene/src/stl.rs: MERGE_DIGITS",
    ),
    c(
        "facet_bytes",
        int64(involve_scene::stl::FACET_BYTES),
        "bytes",
        "the memory a mesh's facet takes read and indexed (its tree), measured by DHAT: a scene's meshes are sized as their facets times this, from the files' headers, before any is read (involve run --dry-run prints the total)",
        "crates/scene/src/stl.rs: FACET_BYTES",
    ),
    c(
        "memory_most",
        int64(involve_scene::stl::MESHES_MOST),
        "bytes",
        "the most a scene's meshes may take together (facet_bytes a facet), the engine's hard cap, with no flag and separate from run.max_memory_default (the frames'): past it involve run, involve check and involve pack refuse the scene before reading a mesh (2), naming the total, and involve guides a mesh it is given alone (rung AL.13); involve export reads no mesh; the viewer's server.mesh_cache is another bound, on the decimated display meshes it keeps, which it evicts past it and never refuses for",
        "crates/scene/src/stl.rs: MESHES_MOST",
    ),
    // rung AL.12 (1.26.0's item 5): the start checks' peak beside the cap, and the address
    // space a facet is reckoned at against `ulimit -v`
    c(
        "facet_bytes_checks",
        int64(involve_output::address::FACET_HEAP_CHECKS),
        "bytes",
        "the heap a facet takes at the start checks' peak (involve check, and involve run before its first step), measured by DHAT over the scale ladder's mesh family: this is the checks' figure in all, the tree's facet_bytes included, for a mesh under a guide, so a scene under memory_most can peak at their ratio during the checks; the cap counts the run's tree, and the address-space reckoning (run.address_floor) counts this peak",
        "crates/output/src/address.rs: FACET_HEAP_CHECKS",
    ),
    c(
        "facet_address_checks",
        int64(involve_output::address::FACET_ADDRESS_CHECKS),
        "bytes",
        "the address space a facet is reckoned at when the start checks are made: the slope of the least ulimit -v the scale ladder's mesh family ran under with the checks, at two sizes (above facet_bytes_checks: address space is not heap)",
        "crates/output/src/address.rs: FACET_ADDRESS_CHECKS",
    ),
    c(
        "facet_address_run",
        int64(involve_output::address::FACET_ADDRESS_RUN),
        "bytes",
        "the address space a facet is reckoned at in a run with --no-check: the same slope without the checks (above facet_bytes)",
        "crates/output/src/address.rs: FACET_ADDRESS_RUN",
    ),
];

/// `involve run`'s defaults and caps.
const RUN: &[Constant] = &[
    c(
        "max_frames_default",
        int(crate::runctl::DEFAULT_MAX_FRAMES),
        "",
        "`--max-frames`' default: a run of more output frames is refused before it is built (2)",
        "crates/cli/src/runctl.rs: DEFAULT_MAX_FRAMES",
    ),
    c(
        "max_frames_most",
        int(crate::runctl::MAX_FRAMES_LIMIT),
        "",
        "the largest `--max-frames` takes (the viewer numbers frames with 32 bits)",
        "crates/cli/src/runctl.rs: MAX_FRAMES_LIMIT",
    ),
    c(
        "max_memory_default",
        int64(crate::runctl::DEFAULT_MAX_MEMORY),
        "bytes",
        "`--max-memory`' default: a run whose frames would take more is refused before it starts (2)",
        "crates/cli/src/runctl.rs: DEFAULT_MAX_MEMORY",
    ),
    c(
        "max_memory_least",
        Value::Float(crate::runctl::MAX_MEMORY_LEAST),
        "bytes",
        "the least `--max-memory` takes",
        "crates/cli/src/runctl.rs: MAX_MEMORY_LEAST",
    ),
    c(
        "max_memory_below",
        Value::Float(crate::runctl::MAX_MEMORY_BELOW),
        "bytes",
        "`--max-memory` takes a size below this (a whole number of bytes under 2^63)",
        "crates/cli/src/runctl.rs: MAX_MEMORY_BELOW",
    ),
    c(
        "address_floor",
        int64(involve_output::address::ADDRESS_FLOOR),
        "bytes",
        "what the process maps before a scene's meshes, the peak address space at the first step of a tiny scene (rung AL.11's measurement, rounded up to whole MiB): involve run (its --dry-run too) and involve check reckon this plus each facet at mesh.facet_address_checks and the largest guide's samples at start.guide_sample_address (each facet at mesh.facet_address_run alone with --no-check) and, on Linux, refuse before any mesh is read a run whose reckoning passes the soft address-space limit (ulimit -v, read from /proc/self/limits) (2), naming both; on macOS and Windows the limit is not known, the dry run says so and nothing is refused for it. Under about 14 MB the process cannot start far enough to refuse",
        "crates/output/src/address.rs: ADDRESS_FLOOR",
    ),
    c(
        "max_wall_most",
        Value::Float(crate::runctl::MAX_WALL_MOST),
        "s",
        "the longest `--max-wall` takes, above 0 (64 past it)",
        "crates/cli/src/runctl.rs: MAX_WALL_MOST",
    ),
    c(
        "duration_most",
        Value::Float(involve_scene::validate::DURATION.hi),
        "s",
        "the longest `--duration` (and `scenario.duration`, scene_bounds.DURATION), above 0",
        "crates/scene/src/validate.rs: DURATION",
    ),
    c(
        "thread_stack",
        int(crate::RUN_STACK),
        "bytes",
        "a run's thread's stack, whatever thread it runs on",
        "crates/cli/src/lib.rs: RUN_STACK",
    ),
];

/// The tendon mode's numerical constants (`involve_geom::consts`).
const SOLVER: &[Constant] = &[
    c(
        "step_default",
        Value::Float(solver::STEP),
        "s",
        "the step when `tendons.settings.step` is left out",
        "crates/geom/src/consts.rs: STEP",
    ),
    c(
        "newton_tol_default",
        Value::Float(solver::NEWTON_TOL),
        "N or N m",
        "the residual a step is accepted at when `tendons.settings.newton_tol` is left out",
        "crates/geom/src/consts.rs: NEWTON_TOL",
    ),
    c(
        "newton_max_default",
        int(solver::NEWTON_MAX),
        "",
        "Newton iterations before a step is halved, when `tendons.settings.newton_max` is left out",
        "crates/geom/src/consts.rs: NEWTON_MAX",
    ),
    c(
        "halvings",
        int(solver::HALVINGS),
        "",
        "how often a step may be halved before the run stops (\"the step does not converge at h = H s: its worst row is the K row of E, residual R, not at float64's floor (Q times it)\"; exit 1)",
        "crates/geom/src/consts.rs: HALVINGS",
    ),
    c(
        "floor_ulps",
        Value::Float(solver::FLOOR_ULPS),
        "",
        "at the smallest step (or at any step where a taut cord's damping is at least the step, a taut segment's tension or an engaged stop's, contact's, pin's or slot's gap row resolves no finer than newton_tol), a residual within this many times one double's reach of every quantity it depends on (the unknowns, the body positions) is accepted",
        "crates/geom/src/consts.rs: FLOOR_ULPS",
    ),
    c(
        "tangent_tol",
        Value::Float(solver::TANGENT_TOL),
        "m",
        "the tangent points' iteration has converged when none moved by more than this",
        "crates/geom/src/consts.rs: TANGENT_TOL",
    ),
    c(
        "tangent_max",
        int(solver::TANGENT_MAX),
        "",
        "the tangent iteration's most passes",
        "crates/geom/src/consts.rs: TANGENT_MAX",
    ),
    c(
        "inside_eps",
        Value::Float(solver::INSIDE_EPS),
        "",
        "a neighbour within this fraction of a wrap's or drum's radius is taken on its circle",
        "crates/geom/src/consts.rs: INSIDE_EPS",
    ),
    c(
        "ref_fallback_x",
        Value::Float(solver::REF_FALLBACK_X),
        "",
        "a wrap's or drum's default ref, and a guide's angles' origin without one, is x made perpendicular to the axis, or y where the axis's x part is this share of its length or more (within the arccosine of this of x)",
        "crates/geom/src/consts.rs: REF_FALLBACK_X",
    ),
    c(
        "route_clearance_radii",
        Value::Float(solver::ROUTE_CLEARANCE_RADII),
        "cord radii",
        "a span's centre line deeper than this inside a body is `route_through_body`",
        "crates/geom/src/consts.rs: ROUTE_CLEARANCE_RADII",
    ),
    c(
        "route_depth_radii",
        Value::Float(solver::ROUTE_DEPTH_RADII),
        "cord radii",
        "`route_through_body` measures a point's depth inside a body from the nearest face within this; with none that near the depth is written inf",
        "crates/geom/src/consts.rs: ROUTE_DEPTH_RADII",
    ),
    c(
        "route_reach",
        Value::Float(solver::ROUTE_REACH),
        "m",
        "a span's start is classed inside or outside by its nearest face within this",
        "crates/geom/src/consts.rs: ROUTE_REACH",
    ),
    c(
        "fold_margin",
        Value::Float(solver::FOLD_MARGIN),
        "rad",
        "a via without a normal folds when its spans are within this of 180 deg (`route_fold`)",
        "crates/geom/src/consts.rs: FOLD_MARGIN",
    ),
    c(
        "stop_past",
        Value::Float(solver::STOP_PAST),
        "m",
        "a stop's gap below minus this is `joint_past_stop`, a contact's is `contact_past`, and a law's (in its body_b coordinate's unit, m or rad) is `law_past`",
        "crates/geom/src/consts.rs: STOP_PAST",
    ),
    // rung AI.4 (1.24.0, the ruling's item 3): the fallback's creep bound, a key as every
    // constant of consts.rs is
    c(
        "soft_creep",
        Value::Float(solver::SOFT_CREEP),
        "m",
        "the creep the regularized friction fallback gives up: the most a stuck friction row moves at its farthest point over the run (its load within 1/sqrt(2) of its bound); each row's transition velocity is this over its lever times the run's duration",
        "crates/geom/src/consts.rs: SOFT_CREEP",
    ),
    c(
        "stop_opposed",
        Value::Float(solver::STOP_OPPOSED),
        "",
        "the most the dot product of a stop's two face normals (in the world, at the scene's pose) may be; a stop whose faces are not that opposed is refused (65)",
        "crates/geom/src/consts.rs: STOP_OPPOSED",
    ),
    c(
        "thrust_lag",
        int(solver::THRUST_LAG),
        "steps",
        "a hinge thrust bearing's normal force is the axial pull this many steps before",
        "crates/geom/src/consts.rs: THRUST_LAG",
    ),
    c(
        "pin_lag_gain",
        Value::Float(solver::PIN_LAG_GAIN),
        "",
        "a joint's mu that reads its reaction (in a chain, or a hinge's at a pin radius) feeds back on itself through the lag with the gain mu pin_radius M d / I_a of the bodies it carries; one at or past this is refused (65)",
        "crates/geom/src/consts.rs: PIN_LAG_GAIN",
    ),
    c(
        "gap_hold",
        Value::Float(solver::GAP_HOLD),
        "m",
        "a closed stop's gap within this of zero is held through the step; a law's gap (in its body_b coordinate's unit, m or rad) above it is open where, besides, the law's force is zero to `newton_tol` or its gap is past the step's reach on the row, `newton_tol` h^2 over the largest coordinate's mass (since 1.23.1), its spells `law_open` and `law_close`",
        "crates/geom/src/consts.rs: GAP_HOLD",
    ),
    c(
        "singular_pivot",
        Value::Float(solver::SINGULAR_PIVOT),
        "",
        "an LU pivot under this fraction of the largest marks the step's Jacobian singular",
        "crates/geom/src/consts.rs: SINGULAR_PIVOT",
    ),
    c(
        "node_drag",
        Value::Float(solver::NODE_DRAG),
        "N s/m",
        "the viscous drag on every node's slide rate",
        "crates/geom/src/consts.rs: NODE_DRAG",
    ),
    c(
        "run_out_steps",
        Value::Float(solver::RUN_OUT_STEPS),
        "steps",
        "a step failing at the smallest step is a segment's run-out (`route_run_out`) when a span or a rest length, shrinking at its last rate, would reach zero within this many steps",
        "crates/geom/src/consts.rs: RUN_OUT_STEPS",
    ),
    c(
        "run_out_pass",
        Value::Float(solver::RUN_OUT_PASS),
        "",
        "a span pointing against its direction at its longest while shorter than this share of that length is a segment's run-out (`route_run_out`): its end passed its node beside it; a share of the span's own longest length (the same share of the rest length, or of the span at the step's start, missed 76 and 79 of 192 run-outs measured for 1.3.1)",
        "crates/geom/src/consts.rs: RUN_OUT_PASS",
    ),
    c(
        "step_absorb",
        Value::Float(solver::STEP_ABSORB),
        "",
        "a frame interval's leftover under this share of the step is its last step's, not a step of its own",
        "crates/geom/src/consts.rs: STEP_ABSORB",
    ),
    c(
        "split_least",
        Value::Float(solver::SPLIT_LEAST),
        "",
        "a step is split where a damped segment comes taut within it, its parts no shorter than this share of the step (the halving's floor, 1 / 2^halvings): a crossing located nearer either end is taken as at that end, the step whole",
        "crates/geom/src/consts.rs: SPLIT_LEAST",
    ),
    c(
        "split_strain",
        Value::Float(solver::SPLIT_STRAIN),
        "newton_tol / EA",
        "a step is split for a damped segment coming taut only where its strain at the unsplit step's end is over this many times newton_tol / EA, the strain a solve resolves (a crossing at that resolution places nothing)",
        "crates/geom/src/consts.rs: SPLIT_STRAIN",
    ),
    c(
        "splits_per_segment",
        int(solver::SPLITS_PER_SEGMENT),
        "",
        "the most times one step is split for one segment coming taut (a step where several come taut splits at the earliest, and its remainder may split again for another)",
        "crates/geom/src/consts.rs: SPLITS_PER_SEGMENT",
    ),
    c(
        "split_iters",
        int(solver::SPLIT_ITERS),
        "",
        "the most solves of a split step's first part spent locating the instant its segment comes taut: three times the halvings that bring the step to split_tol (wherever two solves together did not halve the bracket the next is at its middle, so any three halve it)",
        "crates/geom/src/consts.rs: SPLIT_ITERS",
    ),
    c(
        "split_tol",
        Value::Float(solver::SPLIT_TOL),
        "",
        "a split's instant is located when the bracket its solves leave (a slack point and a taut or failed one) is within this share of the step; the first part ends at its slack end",
        "crates/geom/src/consts.rs: SPLIT_TOL",
    ),
    c(
        "mesh_fit",
        Value::Float(solver::MESH_FIT),
        "",
        "a coupling given by pitch radii has its sign from the scene's pose, which must fit the radii within this share of them (two hinges' axes parallel at a centre distance of the radii's sum or their difference, a rack's axis across the pinion's with its pitch line r_a from the pinion's axis); otherwise the run refuses the coupling (65)",
        "crates/geom/src/consts.rs: MESH_FIT",
    ),
    // rung AB.3 (1.18.0; attempt 1's gate): the belt's parallel wraps, a key as every
    // constant of consts.rs is
    c(
        "belt_parallel",
        Value::Float(solver::BELT_PARALLEL),
        "rad",
        "a closed cord's (a belt's) wraps must turn about parallel axes, each within this angle of the first's line (either sense), since its spans' crossing is judged in the plane normal to that axis; otherwise the run refuses the cord (65)",
        "crates/geom/src/consts.rs: BELT_PARALLEL",
    ),
];

/// The design check's thresholds (`involve check`, `crates/design`).
const DESIGN: &[Constant] = &[
    c(
        "mass_least",
        Value::Float(involve_design::bodies::MASS.0),
        "kg",
        "a body's mass under this is a finding (`plausible`)",
        "crates/design/src/bodies.rs: MASS",
    ),
    c(
        "mass_most",
        Value::Float(involve_design::bodies::MASS.1),
        "kg",
        "a body's mass over this is a finding (`plausible`)",
        "crates/design/src/bodies.rs: MASS",
    ),
    c(
        "density_least",
        Value::Float(involve_design::bodies::DENSITY.0),
        "kg/m^3",
        "a body's mass over its mesh's volume under this is a finding (a mesh in other units)",
        "crates/design/src/bodies.rs: DENSITY",
    ),
    c(
        "density_most",
        Value::Float(involve_design::bodies::DENSITY.1),
        "kg/m^3",
        "a body's mass over its mesh's volume over this is a finding",
        "crates/design/src/bodies.rs: DENSITY",
    ),
    c(
        "modulus_least",
        Value::Float(involve_design::bodies::MODULUS.0),
        "Pa",
        "a cord's EA over its section under this is a finding (rubber is about this)",
        "crates/design/src/bodies.rs: MODULUS",
    ),
    c(
        "modulus_most",
        Value::Float(involve_design::bodies::MODULUS.1),
        "Pa",
        "a cord's EA over its section over this is a finding (past steel)",
        "crates/design/src/bodies.rs: MODULUS",
    ),
    c(
        "strength_least",
        Value::Float(involve_design::bodies::STRENGTH.0),
        "Pa",
        "a cord's break_load over its section under this is a finding",
        "crates/design/src/bodies.rs: STRENGTH",
    ),
    c(
        "strength_most",
        Value::Float(involve_design::bodies::STRENGTH.1),
        "Pa",
        "a cord's break_load over its section over this is a finding (past the strongest fibres)",
        "crates/design/src/bodies.rs: STRENGTH",
    ),
    c(
        "mu_least",
        Value::Float(involve_design::bodies::MU.0),
        "",
        "a friction coefficient under this is a finding",
        "crates/design/src/bodies.rs: MU",
    ),
    c(
        "mu_most",
        Value::Float(involve_design::bodies::MU.1),
        "",
        "a friction coefficient over this is a finding (more often a typed angle or percentage)",
        "crates/design/src/bodies.rs: MU",
    ),
    c(
        "inertia_triangle_slack",
        Value::Float(involve_design::bodies::TRIANGLE_SLACK),
        "",
        "the relative slack of the inertia's triangle inequality",
        "crates/design/src/bodies.rs: TRIANGLE_SLACK",
    ),
    c(
        "mesh_size_least",
        Value::Float(involve_design::bodies::MESH_SIZE.0),
        "m",
        "a mesh smaller across than this is a finding (other units)",
        "crates/design/src/bodies.rs: MESH_SIZE",
    ),
    c(
        "mesh_size_most",
        Value::Float(involve_design::bodies::MESH_SIZE.1),
        "m",
        "a mesh larger across than this is a finding (millimetres read as metres)",
        "crates/design/src/bodies.rs: MESH_SIZE",
    ),
    c(
        "span_most",
        Value::Float(involve_design::bodies::SPAN_MAX),
        "m",
        "a span longer than this is a finding",
        "crates/design/src/bodies.rs: SPAN_MAX",
    ),
    c(
        "diameter_least",
        Value::Float(involve_design::bodies::DIAMETER.0),
        "m",
        "a cord's diameter under this is a finding",
        "crates/design/src/bodies.rs: DIAMETER",
    ),
    c(
        "diameter_most",
        Value::Float(involve_design::bodies::DIAMETER.1),
        "m",
        "a cord's diameter over this is a finding",
        "crates/design/src/bodies.rs: DIAMETER",
    ),
    c(
        "radius_most",
        Value::Float(involve_design::bodies::RADIUS_MAX),
        "m",
        "a wrap's or drum's radius over this is a finding",
        "crates/design/src/bodies.rs: RADIUS_MAX",
    ),
    c(
        "gravity_standard",
        Value::Float(involve_design::bodies::GRAVITY.0),
        "m/s^2",
        "gravity is 0 or within gravity_tolerance of this, else a finding",
        "crates/design/src/bodies.rs: GRAVITY",
    ),
    c(
        "gravity_tolerance",
        Value::Float(involve_design::bodies::GRAVITY.1),
        "",
        "the share of gravity_standard gravity may be off by",
        "crates/design/src/bodies.rs: GRAVITY",
    ),
    c(
        "angle_near",
        Value::Float(involve_design::routes::ANGLE_NEAR),
        "rad",
        "a wrap's arc or a via's bend this near the end of its range is a finding (`wrap_angle`, `via_angle`)",
        "crates/design/src/routes.rs: ANGLE_NEAR",
    ),
    c(
        "capstan_ratio",
        Value::Float(involve_design::routes::CAPSTAN_RATIO),
        "",
        "a capstan holding ratio past this is a finding (`capstan`)",
        "crates/design/src/routes.rs: CAPSTAN_RATIO",
    ),
    c(
        "bend_diameters_default",
        Value::Float(involve_design::routes::DEFAULT_BEND_DIAMETERS),
        "cord diameters",
        "the least bend radius of a cable that declares no `min_bend_radius` (a `bend_radius` warning)",
        "crates/design/src/routes.rs: DEFAULT_BEND_DIAMETERS",
    ),
    c(
        "coaxial",
        Value::Float(involve_design::routes::COAXIAL),
        "",
        "two directions are parallel, or a point on a line, within this (unit vectors; m)",
        "crates/design/src/routes.rs: COAXIAL",
    ),
    // rung AG.5 (1.22.0): a wrap drawn on the far side of its neighbours' bend
    c(
        "wrap_side_margin",
        Value::Float(involve_design::routes::WRAP_SIDE_MARGIN),
        "rad",
        "a wrap's arc more than this over the turn its neighbours imply is a finding (`wrap_angle`: the cord round the far side, crossing itself; the axis's sign picks the side)",
        "crates/design/src/routes.rs: WRAP_SIDE_MARGIN",
    ),
    c(
        "cord_clearance",
        Value::Float(involve_design::clearance::CORD_CLEARANCE),
        "m",
        "the clearance a cord needs beyond its radius from a part",
        "crates/design/src/clearance.rs: CORD_CLEARANCE",
    ),
    c(
        "touch_tol",
        Value::Float(involve_design::clearance::TOUCH_TOL),
        "m",
        "how far inside a cord's radius a centre line passes before it touches, without mesh_deflection",
        "crates/design/src/clearance.rs: TOUCH_TOL",
    ),
    c(
        "bisections",
        int(involve_design::clearance::BISECT),
        "",
        "bisection steps for an interval's end",
        "crates/design/src/clearance.rs: BISECT",
    ),
    c(
        "join",
        Value::Float(involve_design::clearance::JOIN),
        "",
        "two intervals closer than this fraction of a span are one",
        "crates/design/src/clearance.rs: JOIN",
    ),
    c(
        "stop_rate_none",
        Value::Float(involve_design::stops::RATE_NONE),
        "m per m or rad",
        "a stop's gap changing slower than this with its coordinate does not close",
        "crates/design/src/stops.rs: RATE_NONE",
    ),
    c(
        "stop_on_face",
        Value::Float(involve_design::stops::ON_FACE),
        "m",
        "a sample of face b counts as on face a within this of its edges",
        "crates/design/src/stops.rs: ON_FACE",
    ),
    c(
        "stop_unbounded_reach",
        Value::Float(involve_design::stops::UNBOUNDED_REACH),
        "m",
        "an unbounded face's samples reach this far from its inner edge",
        "crates/design/src/stops.rs: UNBOUNDED_REACH",
    ),
    c(
        "stroke_poses",
        int(involve_design::stroke::STROKE_POSES),
        "",
        "the poses a stroke is checked at, besides a drive table's turning points",
        "crates/design/src/stroke.rs: STROKE_POSES",
    ),
    c(
        "hinge_substep",
        Value::Float(involve_design::stroke::HINGE_SUBSTEP),
        "rad",
        "the largest hinge rotation between two route evaluations",
        "crates/design/src/stroke.rs: HINGE_SUBSTEP",
    ),
    c(
        "hinge_substeps_most",
        int(involve_design::stroke::MAX_SUBSTEPS),
        "",
        "the most sub-steps between two poses (past it, a note says so)",
        "crates/design/src/stroke.rs: MAX_SUBSTEPS",
    ),
    // rung F.3 (the owner's ruling on attempt 5's question 4): the spring class's two sizes
    // rules, keys as every other public constant of the design check
    c(
        "spring_end_coils",
        Value::Float(involve_design::springs::END_COILS),
        "coils",
        "the coils a spring has besides its active `turns` (squared and ground ends, Shigley's \
         Table 10-1): its solid height is (`turns` + this) x `wire_diameter`, and a \
         `min_length` under it is warned",
        "crates/design/src/springs.rs: END_COILS",
    ),
    c(
        "spring_wire_share",
        Value::Float(involve_design::springs::WIRE_SHARE),
        "",
        "the share of a spring's `diameter` its `wire_diameter` must be under (at it or over, \
         warned: the coil has no bore)",
        "crates/design/src/springs.rs: WIRE_SHARE",
    ),
    // rung AA.5 (1.17.0; the owner's ruling 3 (a)): the pin's WARN share
    c(
        "pin_load_share",
        Value::Float(involve_design::pin_loads::PIN_LOAD_SHARE),
        "",
        "the share of a pin's limit, `break_load` / `safety_factor`, its load across it may reach \
         before it is warned (`pin_load`; past the limit it is refused)",
        "crates/design/src/pin_loads.rs: PIN_LOAD_SHARE",
    ),
    // rung AD.5 (1.20.0): the magnet's WARN reads Q and G as central differences of the pose map
    c(
        "force_fd_step",
        Value::Float(involve_design::forces::FD_STEP),
        "m or rad",
        "the central difference's step on a coordinate for a magnet's load at rest, the \
         generalized force on it and its line's dL/dq (`spring`'s force laws)",
        "crates/design/src/forces.rs: FD_STEP",
    ),
];

/// The start checks (`involve check`, and `involve run` before its first
/// step): each guide judged against its body's mesh.
const START: &[Constant] = &[
    c(
        "guide_coverage_least",
        Value::Float(involve_monitors::check::MIN_COVERAGE),
        "",
        "the share of a guide's samples that must lie on its mesh (refused under it, `guides_on_mesh`)",
        "crates/monitors/src/check.rs: MIN_COVERAGE",
    ),
    c(
        "guide_tolerance_deflections",
        Value::Float(involve_monitors::check::TOLERANCE_DEFLECTIONS),
        "deflections",
        "a guide's sample is on its mesh within this many times the deflection derived from the mesh's facets (at least mesh_deflection); a guide whose nearest sample is farther than this many times mesh_deflection is refused (`guides_on_mesh`)",
        "crates/monitors/src/check.rs: TOLERANCE_DEFLECTIONS",
    ),
    c(
        "guide_dense_most",
        int(involve_monitors::check::DENSE_MAX),
        "samples",
        "the most samples a guide is resampled at densely; past it, judged at its first step with a `guide_not_resampled` warning",
        "crates/monitors/src/check.rs: DENSE_MAX",
    ),
    c(
        "samples_most",
        int(involve_monitors::guides::MAX_COUNT),
        "samples",
        "the most samples along one direction of a guide, a route check's interval or a cable (a count past it is refused by name)",
        "crates/monitors/src/guides.rs: MAX_COUNT",
    ),
    c(
        "guide_samples_most",
        int(involve_monitors::guides::SAMPLES_MOST),
        "samples",
        "the most samples a guide is sampled at, its directions' counts multiplied (rung AL.12): fit.patch_samples_most, so a guide involve guides prints is never refused for its count; past it the guide is refused by name with its count, before a sample is made (65)",
        "crates/monitors/src/guides.rs: SAMPLES_MOST",
    ),
    c(
        "guide_sample_address",
        int64(involve_output::address::SAMPLE_ADDRESS),
        "bytes",
        "the address space a guide's sample is reckoned at while the start checks judge it (rung AL.12): the slope of the least ulimit -v involve check passed under for a small mesh with a cylinder guide at two sizes (2,622,096 and 10,481,905 samples). The reckoning (run.address_floor) counts the largest guide's samples, judged one at a time: its first pass (at most guide_samples_most) and, for a curved guide whose dense pass can be made, guide_dense_most beside it, since the dense pass's count depends on the mesh, not read yet",
        "crates/output/src/address.rs: SAMPLE_ADDRESS",
    ),
];

/// The fitter (`involve guides`, rung AK.2 of 1.25.0).
const FIT: &[Constant] = &[
    c(
        "curve_dihedral",
        Value::Float(involve_geom::fit::CURVE_DIHEDRAL),
        "rad",
        "two facets turning by less than this are a curve's chords, more a sharp edge (OCCT BRepMesh's default angular deflection)",
        "crates/geom/src/fit.rs: CURVE_DIHEDRAL",
    ),
    c(
        "helix_chord_turn",
        Value::Float(involve_geom::fit::HELIX_CHORD_TURN),
        "rad",
        "the most a groove's chord may turn across a helical sweep's section and still be a helix's (rung AK.6): the start check's own bound on a tessellation, past curve_dihedral, since a helicoid strip is no face (a drum's groove cut in chords of 30 degrees is a helix; a hexagon's 60 is not a curve). A coil is fitted only while the clearance between its turns (the pitch less the section's axial width) is wider than the axial span of its groove's widest chord, the one at the inward radial (2 groove_radius sin(extent / m) for m chords, m odd; groove_radius sin(2 extent / m), m even): the section is wrapped into a pitch-long window that opens in the widest gap of its vertices' axial places, at its middle, so a wider chord cuts the groove's arc there (rung AK.13b). The least lead is that span over one less the width's share of the pitch: the fit ladder's drum_groove at its 3 coarse chords (groove_radius 0.0008 m, extent 0.9 rad, its width scaled with the pitch from 0.0024 m at 0.003 m) is fitted down to a lead of 0.0023642 m and not under it, as one helix at every lead it fits. The steepest lead is the start check's (rung AL.13): the scene format's helix is the pipe about the groove's centre line, a circle in the plane normal to it, where the mesh sweeps a circle in the plane through the axis, so the pipe's axial section is wider by about sec(alpha) (tan(alpha) = pitch / (2 pi radius)) and its samples off the inward radial stand inside the part, deeper as the lead steepens; the check refuses a sample deeper than guide_tolerance_deflections times the deflection. drum_groove at its 3 coarse chords and 48 stations a turn (radius 0.012 m) is fitted up to a lead of 0.04624 m, 0.61 of a turn a circumference, and withheld above it, as derived: the samples' depth inside the section's chords at a station reaches the tolerance, and less the rings' sag between stations ((radius - groove_radius cos(extent)) (1 - cos(pi / stations))) passes it, between a lead of 0.04275 m and 0.05637 m. A one-turn coil of 16 stations at its 3 coarse chords is fitted as one helix at every lead from 0.003 m to 0.07725 m, where 1.26.0 printed none at scattered leads, its record naming 0.0618 m (which fits there): its window opened at a vertex, and the wrap's rounding moved one vertex of that node a whole pitch from the rest",
        "crates/geom/src/fit.rs: HELIX_CHORD_TURN",
    ),
    c(
        "f32_unit_roundoff",
        Value::Float(involve_geom::fit::U32),
        "",
        "an STL's float32 coordinate is within this share of its value: a stored vertex within it times its reach of its surface",
        "crates/geom/src/fit.rs: U32",
    ),
    c(
        "vertex_roundoffs",
        Value::Float(involve_geom::fit::VERTEX_ULPS),
        "",
        "a fitted plane, line or circle holds every vertex within this many f32_unit_roundoff times the mesh's reach (a curved one within a quarter of the deflection, if more)",
        "crates/geom/src/fit.rs: VERTEX_ULPS",
    ),
    c(
        "patch_samples_most",
        int(involve_monitors::fit::FIT_SAMPLES_MAX),
        "samples",
        "the most samples the start check's first pass may make of one fitted patch before involve guides withholds it unjudged and says so (four times check.guide_dense_most: a cylinder of 65536 sides at its float32 floor is judged; a facet a kilometre wide at that deflection is not)",
        "crates/monitors/src/fit.rs: FIT_SAMPLES_MAX",
    ),
    c(
        "hint_samples_most",
        int(involve_monitors::fit::HINT_SAMPLES),
        "samples",
        "the most samples of a guide involve check refuses as guide_off_mesh that are measured against each patch of its kind involve guides fits on its mesh, to name the nearest (the guide resampled at the particle spacing, the step doubled until it has at most this many); the patch is named when their largest distance to it is within the guide's own size, half its samples' bounding-box diagonal",
        "crates/monitors/src/fit.rs: HINT_SAMPLES",
    ),
    c(
        "arc_chords_least",
        int(involve_geom::fit::MIN_ARC_CHORDS),
        "chords",
        "the fewest chords of a smooth region on one circle that are a curve (a cylinder, a bore, a fillet or a torus edge, whose sagitta the inferred deflection is); a bend of fewer stays faces, and as many or more on no circle stay unfitted; a cylinder or a bore holds at any count; a profile's arc (a fillet or a torus) is grown while two of its chords' sagitta, r δ² / 2, stands clear of the vertex tolerance, and arcs turning one way that one circle holds whole, the lines between them included, are one arc (rung AK.4: a 4 mm fillet of 512 chords is one fillet); finer still (1024 chords there), it stays unfitted, and no split arc sets the deflection, an arc's sagitta being its fitted radius's over its widest chord",
        "crates/geom/src/fit.rs: MIN_ARC_CHORDS",
    ),
];

/// The viewer's server (`involve serve`, `involve view`).
const SERVER: &[Constant] = &[
    c(
        "port_default",
        Value::Int(involve_viewer::server::DEFAULT_PORT as i64),
        "",
        "`involve serve`'s port when neither --port nor INVOLVE_UI_PORT gives one",
        "crates/viewer/src/server.rs: DEFAULT_PORT",
    ),
    c(
        "workers",
        int(involve_viewer::server::WORKERS),
        "threads",
        "worker threads for the answers that are not decimations",
        "crates/viewer/src/server.rs: WORKERS",
    ),
    c(
        "request_line",
        int(config::REQUEST_LINE_MAX),
        "bytes",
        "the longest request line (414 past it)",
        "crates/viewer/src/config.rs: REQUEST_LINE_MAX",
    ),
    c(
        "header_line",
        int(config::HEADER_LINE_MAX),
        "bytes",
        "the longest header line (431 past it)",
        "crates/viewer/src/config.rs: HEADER_LINE_MAX",
    ),
    c(
        "headers",
        int(config::HEADERS_MAX),
        "",
        "the most header lines (431 past it)",
        "crates/viewer/src/config.rs: HEADERS_MAX",
    ),
    c(
        "head",
        int(config::HEAD_MAX),
        "bytes",
        "the most bytes of a request's line and headers together (431 past it)",
        "crates/viewer/src/config.rs: HEAD_MAX",
    ),
    c(
        "url",
        int(config::URL_MAX),
        "bytes",
        "the longest URL (414 past it)",
        "crates/viewer/src/config.rs: URL_MAX",
    ),
    c(
        "query_params",
        int(config::QUERY_PARAMS_MAX),
        "",
        "the most query parameters (400 past it)",
        "crates/viewer/src/config.rs: QUERY_PARAMS_MAX",
    ),
    c(
        "query_value",
        int(config::QUERY_VALUE_MAX),
        "bytes",
        "the longest query value, decoded (400 past it)",
        "crates/viewer/src/config.rs: QUERY_VALUE_MAX",
    ),
    c(
        "run_id",
        int(config::RUN_ID_MAX),
        "bytes",
        "the longest run id (400 past it)",
        "crates/viewer/src/config.rs: RUN_ID_MAX",
    ),
    c(
        "drain",
        int(config::DRAIN_MAX),
        "bytes",
        "the largest unread request body drained so its connection goes on (larger: closed)",
        "crates/viewer/src/config.rs: DRAIN_MAX",
    ),
    c(
        "idle",
        secs(config::IDLE),
        "s",
        "how long a connection may wait for its next request",
        "crates/viewer/src/config.rs: IDLE",
    ),
    c(
        "head_time",
        secs(config::HEAD_TIME),
        "s",
        "how long a request's line and headers may take from their first byte (408 past it)",
        "crates/viewer/src/config.rs: HEAD_TIME",
    ),
    c(
        "response_time",
        secs(config::RESPONSE_TIME),
        "s",
        "how long an answer may take, a decimation excepted (503 with Retry-After past it)",
        "crates/viewer/src/config.rs: RESPONSE_TIME",
    ),
    c(
        "write_time",
        secs(config::WRITE_TIME),
        "s",
        "how long an answer may take to write (the connection closed past it)",
        "crates/viewer/src/config.rs: WRITE_TIME",
    ),
    c(
        "drain_time",
        secs(config::DRAIN_TIME),
        "s",
        "how long an unread body may take to drain",
        "crates/viewer/src/config.rs: DRAIN_TIME",
    ),
    c(
        "shutdown_grace",
        secs(config::SHUTDOWN_GRACE),
        "s",
        "how long a shutdown waits for the requests in flight",
        "crates/viewer/src/config.rs: SHUTDOWN_GRACE",
    ),
    c(
        "connections",
        int(config::CONNECTIONS_MAX),
        "",
        "the most connections open at once (503 past it)",
        "crates/viewer/src/config.rs: CONNECTIONS_MAX",
    ),
    c(
        "view_fields",
        int64(config::VIEW_FIELDS_MAX),
        "bytes",
        "the most a run's display fields may take in memory (422 naming the numbers past it)",
        "crates/viewer/src/config.rs: VIEW_FIELDS_MAX",
    ),
    c(
        "container_trajectory",
        int64(config::CONTAINER_TRAJECTORY_MAX),
        "bytes",
        "the largest trajectory member of a container read into memory",
        "crates/viewer/src/config.rs: CONTAINER_TRAJECTORY_MAX",
    ),
    c(
        "text_file",
        int64(config::TEXT_FILE_MAX),
        "bytes",
        "the largest summary.md or events.csv the viewer reads",
        "crates/viewer/src/config.rs: TEXT_FILE_MAX",
    ),
    c(
        "stl_file",
        int64(config::STL_BYTES_MAX),
        "bytes",
        "the largest STL (a file or a container's member) the viewer reads",
        "crates/viewer/src/config.rs: STL_BYTES_MAX",
    ),
    c(
        "chunk",
        int(involve_viewer::app::CHUNK_BYTES),
        "bytes",
        "a frame chunk's size when a request does not ask for another",
        "crates/viewer/src/app.rs: CHUNK_BYTES",
    ),
    c(
        "chunk_most",
        int(involve_viewer::app::MAX_CHUNK_BYTES),
        "bytes",
        "the largest frame chunk a request may ask for",
        "crates/viewer/src/app.rs: MAX_CHUNK_BYTES",
    ),
    c(
        "time_axis_most",
        int(involve_viewer::app::T_AXIS_MAX),
        "frames",
        "a run's time axis is sent whole in /api/run up to this many frames",
        "crates/viewer/src/app.rs: T_AXIS_MAX",
    ),
    c(
        "turns_values_most",
        int(involve_viewer::app::TURNS_VALUES_MAX),
        "",
        "the most numbers one /api/turns answer carries",
        "crates/viewer/src/app.rs: TURNS_VALUES_MAX",
    ),
    c(
        "runs_kept",
        int(involve_viewer::app::VIEWS_KEPT),
        "",
        "runs held loaded at once (least recently used out first)",
        "crates/viewer/src/app.rs: VIEWS_KEPT",
    ),
    c(
        "scenes_kept",
        int(involve_viewer::app::SCENES_KEPT),
        "",
        "scenes held read at once",
        "crates/viewer/src/app.rs: SCENES_KEPT",
    ),
    c(
        "containers_kept",
        int(involve_viewer::app::CONTAINERS_KEPT),
        "",
        "containers held open at once",
        "crates/viewer/src/app.rs: CONTAINERS_KEPT",
    ),
    c(
        "display_faces",
        int(involve_viewer::meshes::DISPLAY_FACES),
        "",
        "a body's mesh is decimated to this many faces by default",
        "crates/viewer/src/meshes.rs: DISPLAY_FACES",
    ),
    c(
        "mesh_cache",
        int64(involve_viewer::meshes::MEMORY_CACHE_BYTES),
        "bytes",
        "the meshes held in memory: the viewer's encoded display meshes (each at a face budget), the least recently used dropped past this (the newest is kept whatever its size) and read again when asked; never a refusal. The engine's cap on a scene's meshes is mesh.memory_most, on their full trees, which refuses",
        "crates/viewer/src/meshes.rs: MEMORY_CACHE_BYTES",
    ),
    c(
        "decimate_jobs_most",
        int(crate::MAX_DECIMATE_JOBS),
        "",
        "the most decimations `--decimate-jobs` may run at once",
        "crates/cli/src/lib.rs: MAX_DECIMATE_JOBS",
    ),
    c(
        "decimate_jobs_default",
        Value::Machine(decimation_jobs),
        "",
        "decimations at once without --decimate-jobs: half this machine's cores, at least 1",
        "crates/viewer/src/meshes.rs: Decimation::default",
    ),
    c(
        "decimate_queue_default",
        Value::Machine(decimation_queue),
        "",
        "requests that may wait for a decimation: twice the slots, at least 8 (503 past it)",
        "crates/viewer/src/meshes.rs: Decimation::default",
    ),
    c(
        "decimate_faces",
        Value::Code(decimation_faces),
        "",
        "the faces the running decimations may hold together (a larger mesh runs alone)",
        "crates/viewer/src/meshes.rs: Decimation::default",
    ),
    c(
        "decimate_wait",
        Value::Code(decimation_wait),
        "s",
        "how long a request may wait for a decimation (503 past it)",
        "crates/viewer/src/meshes.rs: Decimation::default",
    ),
    c(
        "decimate_timeout",
        Value::Code(decimation_timeout),
        "s",
        "how long one decimation may run (503, nothing cached, past it)",
        "crates/viewer/src/meshes.rs: Decimation::default",
    ),
    c(
        "decimate_bytes_per_face",
        int(involve_viewer::meshes::BYTES_PER_FACE),
        "bytes",
        "a decimation's state per face of its mesh, measured",
        "crates/viewer/src/meshes.rs: BYTES_PER_FACE",
    ),
    c(
        "free_load_faces",
        int(involve_viewer::meshes::FREE_LOAD_FACES),
        "",
        "a mesh this small asked for at full detail is read without a decimation slot",
        "crates/viewer/src/meshes.rs: FREE_LOAD_FACES",
    ),
    c(
        "retry_after_full",
        int64(involve_viewer::meshes::RETRY_AFTER_FULL),
        "s",
        "Retry-After when the decimation queue was full",
        "crates/viewer/src/meshes.rs: RETRY_AFTER_FULL",
    ),
    c(
        "retry_after_waited",
        int64(involve_viewer::meshes::RETRY_AFTER_WAITED),
        "s",
        "Retry-After when a wait for a decimation passed its bound",
        "crates/viewer/src/meshes.rs: RETRY_AFTER_WAITED",
    ),
    c(
        "npy_header_most",
        int64(involve_viewer::npz::HEADER_MAX),
        "bytes",
        "the longest `.npy` header the viewer reads in a run's npz (422 past it)",
        "crates/viewer/src/npz.rs: HEADER_MAX",
    ),
];

/// `involve export`'s bounds (rung AG.4).
const EXPORT: &[Constant] = &[
    c(
        "cells_most",
        int64(crate::export::CELLS_MAX),
        "",
        "the most cells (the time and frame columns counted) an export writes, the numbers the viewer holds of a run (64 past it: --columns or --frames narrow it)",
        "crates/cli/src/export.rs: CELLS_MAX",
    ),
    c(
        "read_most",
        int64(crate::export::READ_MAX),
        "bytes",
        "the most an export reads of a run's npz member (an .isim's) or of one of its arrays (65 past it)",
        "crates/cli/src/export.rs: READ_MAX",
    ),
];

// The scale ladder's laws (rung AL.4 of 1.26.0, its item 1): what this
// release measured, not a bound it enforces.  Four synthetic families
// (`involve_testkit::scalegen`: N pendulums linked in series by cords, N
// cords over one drum, N contacts on one face, a mesh of N facets under
// one guide), each run for one step writing `SCALE_FRAMES` frames with
// the start checks on.  Each value is held by a test against the
// measurement it comes from (`crates/involve/tests/scale.rs`): the
// largest sizes and their heaps against `tests/fixtures/scale/at4gb.csv` and the
// stress test's `[scale.*]` budgets (`tests/budgets.toml`, whose
// baselines the stress test measures), the exponents against the fits of
// `tests/fixtures/scale/points.csv` and `at4gb.csv` to 0.0005 (three decimals), so a re-measurement
// that moves one fails until the constant is moved with it.

/// The peak heap the scale ladder's largest sizes stay under (bytes):
/// the batch's decision, 4e9 B of DHAT's t-gmax, so the stress test runs
/// on a CI runner.  A whole number of bytes, so the page prints it as
/// every other byte count (AL.4's verifier's note on its first attempt's
/// `4000000000.0`); the tests take their `f64` from it.
pub const SCALE_HEAP_UNDER: u64 = 4_000_000_000;
/// The share of [`SCALE_HEAP_UNDER`] a family's largest size keeps clear
/// of it (the owner's ruling on AL.3's record: a size within 3 % of the
/// cap, the drum's 2496 at 1.1 % under, gives way to the next measured
/// below, so a re-measurement on another host stays under).
pub const SCALE_MARGIN: f64 = 0.03;
/// The frames the scale ladder's one-step runs write (the start's and the
/// step's).
pub const SCALE_FRAMES: usize = 2;
/// The heap a written frame adds, a body a frame (bytes), rounded up: the
/// most of any two of the chain family's runs that differ in their frames
/// alone (`at4gb.csv`'s frames rows: 251 to 339 B, 64 and 256 pendulums at
/// 4, 31 and 301 frames).
pub const SCALE_FRAME_HEAP: usize = 339;
/// The chain family's largest measured size (pendulums) whose heap is at
/// most [`SCALE_HEAP_UNDER`] less [`SCALE_MARGIN`] of it.
pub const SCALE_CHAIN_LARGEST: usize = 5632;
/// The chain's peak heap at [`SCALE_CHAIN_LARGEST`] (bytes).
pub const SCALE_CHAIN_HEAP: u64 = 3_653_946_308;
/// The chain's instructions a step grow as N to this power.
pub const SCALE_CHAIN_STEP: f64 = 2.275;
/// The chain's heap grows as N to this power near its largest size.
pub const SCALE_CHAIN_HEAP_EXPONENT: f64 = 1.967;
/// The drum family's largest size (cords), as [`SCALE_CHAIN_LARGEST`].
pub const SCALE_DRUM_LARGEST: usize = 2432;
/// The drum's peak heap at [`SCALE_DRUM_LARGEST`] (bytes).
pub const SCALE_DRUM_HEAP: u64 = 3_757_294_344;
/// The drum's instructions a step grow as N to this power.
pub const SCALE_DRUM_STEP: f64 = 2.725;
/// The drum's heap grows as N to this power near its largest size.
pub const SCALE_DRUM_HEAP_EXPONENT: f64 = 1.972;
/// The contacts family's largest size (contacts), as
/// [`SCALE_CHAIN_LARGEST`].
pub const SCALE_CONTACTS_LARGEST: usize = 2688;
/// The contacts' peak heap at [`SCALE_CONTACTS_LARGEST`] (bytes).
pub const SCALE_CONTACTS_HEAP: u64 = 3_801_746_623;
/// The contacts' instructions a step grow as N to this power.
pub const SCALE_CONTACTS_STEP: f64 = 2.166;
/// The contacts' heap grows as N to this power near their largest size.
pub const SCALE_CONTACTS_HEAP_EXPONENT: f64 = 1.986;
/// The mesh family's largest size (facets), as [`SCALE_CHAIN_LARGEST`].
pub const SCALE_MESH_LARGEST: usize = 2_490_368;
/// The mesh's peak heap at [`SCALE_MESH_LARGEST`] (bytes).
pub const SCALE_MESH_HEAP: u64 = 3_697_158_632;
/// The mesh's instructions a step grow as N to this power.
pub const SCALE_MESH_STEP: f64 = 0.018;
/// The mesh's heap grows as N to this power near its largest size.
pub const SCALE_MESH_HEAP_EXPONENT: f64 = 0.948;

/// What the scale ladder measured (rung AL.4): see the comment above
/// [`SCALE_HEAP_UNDER`].
const SCALE: &[Constant] = &[
    c(
        "heap_under",
        int64(SCALE_HEAP_UNDER),
        "bytes",
        "the peak heap each family's largest size below stays under, by at least margin of it: the bytes the run requested from the allocator and held at once, as DHAT counts them (its t-gmax), not the memory the system gave it, which can be less (a block allocated zeroed and left mostly unwritten counts whole here; the contacts' resident memory near their largest size is about half their heap, tests/fixtures/scale/at4gb.csv's max_rss beside its heap)",
        "crates/cli/src/limits.rs: SCALE_HEAP_UNDER",
    ),
    c(
        "margin",
        Value::Float(SCALE_MARGIN),
        "",
        "the share of heap_under each largest size keeps clear of it: a size measured within it of heap_under gives way to the next size measured below",
        "crates/cli/src/limits.rs: SCALE_MARGIN",
    ),
    c(
        "frames",
        int(SCALE_FRAMES),
        "frames",
        "the frames each measured run wrote (one step: the start's frame and the step's); the heaps below are at this count",
        "crates/cli/src/limits.rs: SCALE_FRAMES",
    ),
    c(
        "frame_heap",
        int(SCALE_FRAME_HEAP),
        "bytes",
        "the most heap a written frame added, a body a frame, measured on the chain family's runs that differ in their frames alone (tests/fixtures/scale/at4gb.csv's frames rows): a run's peak heap is about a family's heap at its size plus this times its bodies times its frames past `frames`, an estimate from the chain alone (the other families' frames rows are not measured); a long run's frames are capped by run.max_memory_default",
        "crates/cli/src/limits.rs: SCALE_FRAME_HEAP",
    ),
    c(
        "chain_largest",
        int(SCALE_CHAIN_LARGEST),
        "pendulums",
        "the most pendulums, each hinged to the frame and linked to the next by a cord, measured to run under heap_under less margin",
        "crates/cli/src/limits.rs: SCALE_CHAIN_LARGEST",
    ),
    c(
        "chain_heap",
        int64(SCALE_CHAIN_HEAP),
        "bytes",
        "the chain's peak heap at chain_largest",
        "crates/cli/src/limits.rs: SCALE_CHAIN_HEAP",
    ),
    c(
        "chain_step_exponent",
        Value::Float(SCALE_CHAIN_STEP),
        "",
        "the chain's instructions a step grow as N to this power (fitted over four sizes far below the largest, each doubling or quadrupling the last): twice the pendulums, this power of two times the time a step",
        "crates/cli/src/limits.rs: SCALE_CHAIN_STEP",
    ),
    c(
        "chain_heap_exponent",
        Value::Float(SCALE_CHAIN_HEAP_EXPONENT),
        "",
        "the chain's peak heap grows as N to this power near chain_largest (fitted over the sizes within a factor 4 of it)",
        "crates/cli/src/limits.rs: SCALE_CHAIN_HEAP_EXPONENT",
    ),
    c(
        "drum_largest",
        int(SCALE_DRUM_LARGEST),
        "cords",
        "the most cords over one drum, each with its own weight, measured to run under heap_under less margin",
        "crates/cli/src/limits.rs: SCALE_DRUM_LARGEST",
    ),
    c(
        "drum_heap",
        int64(SCALE_DRUM_HEAP),
        "bytes",
        "the drum's peak heap at drum_largest",
        "crates/cli/src/limits.rs: SCALE_DRUM_HEAP",
    ),
    c(
        "drum_step_exponent",
        Value::Float(SCALE_DRUM_STEP),
        "",
        "the drum's instructions a step grow as N to this power (fitted over four sizes far below the largest, each doubling or quadrupling the last)",
        "crates/cli/src/limits.rs: SCALE_DRUM_STEP",
    ),
    c(
        "drum_heap_exponent",
        Value::Float(SCALE_DRUM_HEAP_EXPONENT),
        "",
        "the drum's peak heap grows as N to this power near drum_largest (fitted over the sizes within a factor 4 of it)",
        "crates/cli/src/limits.rs: SCALE_DRUM_HEAP_EXPONENT",
    ),
    c(
        "contacts_largest",
        int(SCALE_CONTACTS_LARGEST),
        "contacts",
        "the most pins seated on one face, each its own pair of bodies, measured to run under heap_under less margin",
        "crates/cli/src/limits.rs: SCALE_CONTACTS_LARGEST",
    ),
    c(
        "contacts_heap",
        int64(SCALE_CONTACTS_HEAP),
        "bytes",
        "the contacts' peak heap at contacts_largest",
        "crates/cli/src/limits.rs: SCALE_CONTACTS_HEAP",
    ),
    c(
        "contacts_step_exponent",
        Value::Float(SCALE_CONTACTS_STEP),
        "",
        "the contacts' instructions a step grow as N to this power (fitted over four sizes far below the largest, each doubling or quadrupling the last)",
        "crates/cli/src/limits.rs: SCALE_CONTACTS_STEP",
    ),
    c(
        "contacts_heap_exponent",
        Value::Float(SCALE_CONTACTS_HEAP_EXPONENT),
        "",
        "the contacts' peak heap grows as N to this power near contacts_largest (fitted over the sizes within a factor 4 of it)",
        "crates/cli/src/limits.rs: SCALE_CONTACTS_HEAP_EXPONENT",
    ),
    c(
        "mesh_largest",
        int(SCALE_MESH_LARGEST),
        "facets",
        "the most facets of one mesh under one guide, read, indexed and checked at the start, measured to run under heap_under less margin (below mesh.faces_most, which memory meets first)",
        "crates/cli/src/limits.rs: SCALE_MESH_LARGEST",
    ),
    c(
        "mesh_heap",
        int64(SCALE_MESH_HEAP),
        "bytes",
        "the mesh's peak heap at mesh_largest",
        "crates/cli/src/limits.rs: SCALE_MESH_HEAP",
    ),
    c(
        "mesh_step_exponent",
        Value::Float(SCALE_MESH_STEP),
        "",
        "the mesh's instructions a step grow as N to this power (fitted over four sizes far below the largest, each doubling or quadrupling the last): a step's mesh query does not grow with the facets",
        "crates/cli/src/limits.rs: SCALE_MESH_STEP",
    ),
    c(
        "mesh_heap_exponent",
        Value::Float(SCALE_MESH_HEAP_EXPONENT),
        "",
        "the mesh's peak heap grows as N to this power near mesh_largest (fitted over the sizes within a factor 4 of it)",
        "crates/cli/src/limits.rs: SCALE_MESH_HEAP_EXPONENT",
    ),
];

/// Every section but the scene's bounds and the exit statuses, in the
/// document's order: the one table the command and its tests read.
pub const TABLE: &[Section] = &[
    Section {
        key: "formats",
        what: "the file formats' versions read and written",
        constants: FORMATS,
    },
    Section {
        key: "mesh",
        what: "a scene's meshes (STL), as the reader holds them",
        constants: MESH,
    },
    Section {
        key: "run",
        what: "involve run's defaults and caps",
        constants: RUN,
    },
    Section {
        key: "export",
        what: "involve export's bounds",
        constants: EXPORT,
    },
    Section {
        key: "solver",
        what: "the tendon mode's numerical constants",
        constants: SOLVER,
    },
    Section {
        key: "start",
        what: "the start checks (involve check, and involve run before its first step)",
        constants: START,
    },
    Section {
        key: "design",
        what: "the design check's thresholds (involve check)",
        constants: DESIGN,
    },
    Section {
        key: "fit",
        what: "the fitter's rules (involve guides)",
        constants: FIT,
    },
    Section {
        key: "server",
        what: "the viewer's server (involve serve, view): its bounds and defaults",
        constants: SERVER,
    },
    Section {
        key: "scale",
        what: "what this release measured of a scene's cost as it grows, not a bound it enforces: four families of scenes, each run one step at the largest size whose peak heap stays under heap_under less margin, and the powers of N its cost grows by",
        constants: SCALE,
    },
];

/// The exit statuses, in words (`involve --help` lists them; the
/// constants are `lib.rs`'s `EXIT_` and `runctl::EXIT_KILLED`).
pub const EXIT_STATUSES: &[(i32, &str)] = &[
    (0, "done"),
    (
        crate::EXIT_STOPPED,
        "the run stopped (the step failed, an interrupt, --max-steps or --max-wall); its frames up to then are written; or involve check --lay's lay failed as a run's first step would",
    ),
    (
        crate::EXIT_REFUSED,
        "refused to start: the start checks, an enforced design check, more frames than --max-frames or --max-memory allow, meshes past mesh.memory_most, or more address space than ulimit -v allows (run.address_floor, on Linux)",
    ),
    (crate::EXIT_USAGE, "the command line is wrong"),
    (
        crate::EXIT_DATA,
        "an input was read and is not valid (a scene, a container, a mesh)",
    ),
    (crate::EXIT_UNAVAILABLE, "this CPU cannot run this build"),
    (crate::EXIT_BUG, "a bug in Involve"),
    (
        crate::EXIT_IO,
        "a file could not be read or written, a port not bound, or an output folder not empty",
    ),
    (
        crate::runctl::EXIT_KILLED,
        "a second interrupt stopped the run at once",
    ),
];

/// The fields of the scene format a bound holds (`format::FIELDS`' paths
/// that name it).
fn fields_of(name: &str) -> Vec<&'static str> {
    involve_scene::format::FIELDS
        .iter()
        .filter(|f| f.limits.contains(&name))
        .map(|f| f.path)
        .collect()
}

fn s(x: &str) -> Json {
    Json::Str(x.to_string())
}

fn obj(v: Vec<(&str, Json)>) -> Json {
    Json::Object(v.into_iter().map(|(k, x)| (k.to_string(), x)).collect())
}

/// A value as JSON: `Machine` as this machine's number.
fn value_json(v: Value) -> Json {
    match v {
        Value::Int(i) => Json::Int(i),
        Value::Float(x) => Json::Float(x),
        Value::Ints(xs) => Json::Array(xs.iter().map(|&i| Json::Int(i)).collect()),
        Value::Machine(f) | Value::Code(f) => Json::Int(f()),
    }
}

/// One scene bound as JSON.
fn bound_json(name: &str, l: &Limit) -> Json {
    obj(vec![
        ("what", s(l.what)),
        ("unit", s(l.unit)),
        ("low", Json::Float(l.lo)),
        ("low_inclusive", Json::Bool(!l.open_lo)),
        ("high", Json::Float(l.hi)),
        ("high_inclusive", Json::Bool(true)),
        ("expected", s(&l.expected())),
        ("why", s(l.reason)),
        (
            "fields",
            Json::Array(fields_of(name).into_iter().map(s).collect()),
        ),
    ])
}

/// The version block: `version --json`'s without the GPU probe.
fn version_json() -> Json {
    let cpu: Vec<Json> = crate::cpu::FEATURES
        .iter()
        .filter(|f| f.compiled)
        .map(|f| s(f.name))
        .collect();
    obj(vec![
        ("version", s(crate::VERSION)),
        ("commit", s(crate::COMMIT)),
        ("target", s(crate::TARGET)),
        (
            "features",
            obj(vec![
                ("gpu_probe", Json::Bool(cfg!(feature = "gpu"))),
                ("cpu", Json::Array(cpu)),
            ]),
        ),
    ])
}

/// The whole document (`involve limits --json`).
#[must_use]
pub fn document() -> Json {
    let mut out = vec![
        ("involve_limits", Json::Int(DOCUMENT_VERSION)),
        ("version", version_json()),
        (
            "scene_bounds",
            obj(LIMITS.iter().map(|(n, l)| (*n, bound_json(n, l))).collect()),
        ),
        (
            "scene_rules",
            Json::Array(
                involve_scene::validate::RULES
                    .iter()
                    .map(|r| s(r))
                    .collect(),
            ),
        ),
    ];
    for sec in TABLE {
        out.push((
            sec.key,
            obj(sec
                .constants
                .iter()
                .map(|k| {
                    (
                        k.key,
                        obj(vec![
                            ("value", value_json(k.value)),
                            ("unit", s(k.unit)),
                            ("what", s(k.what)),
                            ("source", s(k.source)),
                        ]),
                    )
                })
                .collect()),
        ));
    }
    out.push((
        "exit_statuses",
        Json::Object(
            EXIT_STATUSES
                .iter()
                .map(|(code, what)| (code.to_string(), s(what)))
                .collect(),
        ),
    ));
    obj(out)
}

/// `involve limits --json`'s text.
#[must_use]
pub fn json_text() -> String {
    let mut opts = DumpOptions::scene();
    opts.indent = Some(2);
    dumps(&document(), &opts) + "\n"
}

/// A value as the text and the docs write it.
fn value_text(v: Value) -> String {
    match v {
        Value::Int(i) => i.to_string(),
        // the shortest decimal that reads back, as the JSON writes it (1e-12, not
        // 9.9999999999999998e-13: M.4a's verifier's fault 4)
        Value::Float(x) => involve_scene::json::py_float_repr(x),
        Value::Ints(xs) => xs
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", "),
        Value::Machine(f) | Value::Code(f) => f().to_string(),
    }
}

/// `involve limits`' text: a section a block, a constant a line (`key =
/// value unit  what`).
#[must_use]
pub fn text() -> String {
    let mut t = String::new();
    let _ = writeln!(
        t,
        "Involve {} ({}, {}): the binary's limits.\n\
         `involve limits --json` gives them as one document; docs/limits.md says\n\
         what each key is.",
        crate::VERSION,
        crate::COMMIT,
        crate::TARGET
    );
    let _ = writeln!(
        t,
        "\nscene_bounds: a scene is refused (65, naming the field) outside these"
    );
    for (name, l) in LIMITS {
        let _ = writeln!(t, "  {name:<14} {}", l.expected());
    }
    // the key column as wide as the longest key (M.4a's verifier's fault 4: 26 was one short of
    // `scene_written_without_tendons`)
    let kw = TABLE
        .iter()
        .flat_map(|sec| sec.constants.iter().map(|k| k.key.len()))
        .max()
        .unwrap_or(0);
    for sec in TABLE {
        let _ = writeln!(t, "\n{}: {}", sec.key, sec.what);
        for k in sec.constants {
            let v = value_text(k.value);
            let unit = if k.unit.is_empty() {
                String::new()
            } else {
                format!(" {}", k.unit)
            };
            let _ = writeln!(t, "  {:<kw$} {:<24} {}", k.key, v + &unit, k.what);
        }
    }
    let _ = writeln!(t, "\nexit_statuses:");
    for (code, what) in EXIT_STATUSES {
        let _ = writeln!(t, "  {code:<4} {what}");
    }
    t
}

/// `docs/limits.md`, written from the same table (`tools/gen_format_docs.sh`;
/// `crates/involve/tests/docs.rs` fails when the committed page is not
/// this): every key with its unit and meaning, the values that do not
/// depend on the machine or the build.
#[must_use]
pub fn reference() -> String {
    let mut t = String::new();
    t.push_str(
        "# Involve's limits\n\n\
         <!-- Generated by tools/gen_format_docs.sh from crates/cli/src/limits.rs; do not edit. -->\n\n\
         `involve limits` prints the binary's constants: the scene format's bounds, the formats' \
         versions, the run's defaults and caps, the solver's tolerances, the design check's \
         thresholds, the viewer's server bounds, what this release measured of a scene's cost as \
         it grows (`scale`) and the exit statuses.  `involve limits --json` prints the same as one \
         JSON document, for an agent or a scene builder to read instead of guessing.  Every value \
         but the `scale` section's is the constant the code enforces; the `scale` section's are \
         measurements, each held by a test to the measurement it comes from.  Every value's \
         `source` names its constant, never a number written twice.  A key, once printed, is never renamed or dropped: others read \
         it (`tests/limits_keys.txt` holds every key printed so far).\n\n\
         The document's top-level keys: `involve_limits` (this document's version, ",
    );
    let _ = write!(t, "{DOCUMENT_VERSION}");
    t.push_str(
        "), `version` (the version block of `involve version --json`: `version`, `commit`, \
         `target`, `features`; not its `gpu`, which probes this machine), `scene_bounds`, \
         `scene_rules`, ",
    );
    let keys: Vec<String> = TABLE.iter().map(|s| format!("`{}`", s.key)).collect();
    t.push_str(&keys.join(", "));
    t.push_str(" and `exit_statuses`.\n\n");
    t.push_str(
        "## scene_bounds\n\n\
         Each bound of the scene format, by the name a refusal uses (`validate::LIMITS`; \
         docs/scene-format.md's Bounds table is the same).  Each is an object: `what`, `unit`, \
         `low`, `low_inclusive`, `high`, `high_inclusive` (always true), `expected` (the bound \
         in a refusal's words), `why` (the reason for it) and `fields` (the scene format's fields \
         it holds, as docs/scene-format.md names them).\n\n\
         | Name | Bounds | Fields |\n|---|---|---|\n",
    );
    for (name, l) in LIMITS {
        let f = fields_of(name);
        let fields = if f.is_empty() {
            "(see docs/scene-format.md)".to_string()
        } else {
            f.iter()
                .map(|p| format!("`{p}`"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let _ = writeln!(t, "| {name} | {} | {fields} |", l.expected());
    }
    t.push_str(
        "\n## scene_rules\n\nThe rules a scene is read under beyond each field's bounds, in \
         words, a string each (docs/scene-format.md's Rules).\n",
    );
    for sec in TABLE {
        let _ = write!(
            t,
            "\n## {}\n\n{}.  Each key is an object: `value`, `unit` (empty for a count or a \
             ratio), `what` and `source` (the constant in the code).\n\n\
             | Key | Value | Unit | What |\n|---|---|---|---|\n",
            sec.key,
            capitalise(sec.what)
        );
        for k in sec.constants {
            let v = match k.value {
                Value::Machine(_) => "this machine's".to_string(),
                v => value_text(v),
            };
            let _ = writeln!(t, "| `{}` | {v} | {} | {} |", k.key, k.unit, k.what);
        }
    }
    t.push_str(
        "\n## exit_statuses\n\nEach status as a string key, its meaning the value \
         (`involve --help` lists the same).\n\n| Status | Meaning |\n|---|---|\n",
    );
    for (code, what) in EXIT_STATUSES {
        let _ = writeln!(t, "| {code} | {what} |");
    }
    t
}

fn capitalise(x: &str) -> String {
    let mut c = x.chars();
    c.next().map_or_else(String::new, |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}

/// Every key the document prints, in its order: each section, each of
/// its keys (`server.url`, `scene_bounds.MASS`, `exit_statuses.130`,
/// `version.commit`), and the members its entries have, once a section
/// (`server.*.value`, `scene_bounds.*.low_inclusive`): what
/// `tests/limits_keys.txt` holds.
#[must_use]
pub fn keys() -> Vec<String> {
    let mut out = Vec::new();
    let Json::Object(top) = document() else {
        return out;
    };
    for (sec, v) in top {
        out.push(sec.clone());
        let Json::Object(kv) = v else { continue };
        let mut members: Vec<String> = Vec::new();
        for (k, e) in kv {
            out.push(format!("{sec}.{k}"));
            if let Json::Object(m) = e {
                for (f, _) in m {
                    let key = format!("{sec}.*.{f}");
                    if !members.contains(&key) {
                        members.push(key);
                    }
                }
            }
        }
        out.extend(members);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_every_source_is_a_file_of_the_workspace() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for sec in TABLE {
            for (i, k) in sec.constants.iter().enumerate() {
                assert!(
                    sec.constants[..i].iter().all(|o| o.key != k.key),
                    "{}.{} twice",
                    sec.key,
                    k.key
                );
                let (file, name) = k.source.split_once(": ").unwrap();
                let text = std::fs::read_to_string(root.join(file)).unwrap();
                let name = name.split("::").next().unwrap();
                assert!(text.contains(name), "{}: {name} is not in {file}", k.key);
            }
        }
        let keys = keys();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(k), "{k} twice");
        }
    }

    #[test]
    fn the_reference_and_the_text_name_every_key() {
        let (doc, txt) = (reference(), text());
        for sec in TABLE {
            for k in sec.constants {
                assert!(doc.contains(&format!("| `{}` |", k.key)), "{}", k.key);
                assert!(txt.contains(&format!("\n  {} ", k.key)), "{}", k.key);
            }
        }
        for (name, _) in LIMITS {
            assert!(doc.contains(&format!("| {name} |")), "{name}");
        }
        assert_eq!(value_text(Value::Ints(&[1, 2, 3])), "1, 2, 3");
        assert_eq!(value_text(Value::Float(1e-8)), "1e-08");
        // every value as the JSON writes it: the shortest decimal that reads back (rung M.4b)
        assert_eq!(value_text(Value::Float(1e-12)), "1e-12");
        assert_eq!(value_text(Value::Float(1e-7)), "1e-07");
        assert_eq!(value_text(Value::Float(0.75)), "0.75");
        for sec in TABLE {
            for k in sec.constants {
                if let Value::Float(x) = k.value {
                    let t = value_text(k.value);
                    assert_eq!(t.parse::<f64>().ok(), Some(x), "{}.{}: {t}", sec.key, k.key);
                    assert_eq!(
                        t,
                        dumps(&Json::Float(x), &DumpOptions::scene()),
                        "{}.{}",
                        sec.key,
                        k.key
                    );
                    assert!(t.len() <= 22, "{}.{}: {t}", sec.key, k.key);
                }
            }
        }
        // the key column is wide enough for every key: the value starts in one column
        let txt = text();
        for sec in TABLE {
            let starts: Vec<usize> = sec
                .constants
                .iter()
                .filter_map(|k| {
                    let line = txt
                        .lines()
                        .find(|l| l.starts_with(&format!("  {} ", k.key)))?;
                    Some(line[2 + k.key.len()..].find(|c: char| c != ' ')? + 2 + k.key.len())
                })
                .collect();
            assert_eq!(starts.len(), sec.constants.len(), "{}", sec.key);
            assert!(
                starts.windows(2).all(|w| w[0] == w[1]),
                "{}: {starts:?}",
                sec.key
            );
        }
    }
}
