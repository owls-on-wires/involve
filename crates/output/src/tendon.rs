//! tendon.npz and summary.md's notes from a run (`run_tendon`'s writing).
//!
//! tendon.npz holds `meta` (the JSON of [`involve_tendon::run::tendon_meta`]
//! as a 0-d unicode array) and one float64 array a field, a row a frame:
//! `t` (F), `q`, `v` (F x nq), `s`, `slide` (F x inner nodes), `tension`,
//! `length`, `rest` (F x segments), `theta` (F x nodes), `wound` (F x
//! drums), `drive` (F x nq), `stop_force`, `stop_gap` (F x stops),
//! `friction` (F x friction rows), `energy` (F x 8) - the order and shapes
//! `np.asarray(list_of_rows, float)` gives Python's.  A run with a spring
//! (rung E.3, 1.6.0) adds, after them, [`SPRING_FIELDS`]: `spring_force`
//! and `spring_length` (F x springs), its columns named by the meta's
//! `springs`; a run without one writes exactly the fields above, byte for
//! byte as before (no golden run has a spring).  A run with a twisted
//! segment (rung J.4, 1.9.0) adds, after those, [`TWIST_FIELDS`]:
//! `twist_angle` and `twist_length` (F x twisted segments), its columns
//! named by the meta's `twists`; a run without one writes neither (no
//! golden run has a twist).  A run with a runner (rung K.6, 1.10.0) adds,
//! after those, [`RUNNER_FIELDS`]: `runner_z`, `runner_friction` and
//! `runner_normal` (F x runners), its columns named by the meta's
//! `runners`; a run without one writes none of them (no golden run has a
//! runner).  A run with a coupling (rung U.5, 1.12.0's item 4) adds, after
//! those, [`COUPLING_FIELDS`]: `coupling_force`, `coupling_d` and
//! `coupling_loss` (F x couplings), its columns named by the meta's
//! `couplings`; a run without one writes none of them (no golden run has a
//! coupling).  A run with a pin or a slot (rung W.3, goal-v1.13.0's item 5)
//! adds, after those, [`PIN_FIELDS`]: `pin_force` (F x 3 loops), its column
//! triples named by the meta's `pins` then `slots`; a run without one
//! writes none (no golden run has a pin).  After it (rung W.4), a run with a
//! pin writes `pin_reaction` (F x 2 pins) and a run with a slot
//! `slot_reaction` (F x slots), [`REACTION_FIELDS`]: the reactions'
//! components along each loop's normals, which the meta's `pins` and
//! `slots` give with their names.  After them (rung X.5, goal-v1.14.0's
//! item 5), a run with a screw writes [`SCREW_FIELDS`], `screw_turn` and
//! `screw_torque` (F x screws, named by the meta's `screws`), and a run
//! with a joint spring [`JOINT_SPRING_FIELDS`], `joint_spring_moment` and
//! `joint_spring_q` (F x joint springs, named by the meta's
//! `joint_springs`; the owner's ruling 8 (a): arrays of their own, so
//! `spring_force` and `meta.springs` stay the point springs'); a run
//! without one writes none of them (no golden run has either).  After
//! every one of those (rung AA.3, goal-v1.17.0's item 5), a run whose
//! scene has a body in a chain or a joint with a pin (the owner's ruling 5
//! (a)) writes [`JOINT_REACTION_FIELDS`], `reaction_force` and
//! `reaction_moment` (F x bodies x 3, every body named by the meta's
//! `reactions`); a run with neither writes none (no golden run has either).
//! After those (rung AD.4, 1.20.0), a run with a force law writes
//! [`FORCE_FIELDS`], `force_law_force` and `force_law_length` (F x force
//! laws, named by the meta's last key, `forces`, each its name and kind;
//! named so at rung AD.5, goal-v1.20.0's item 4); a run without one writes
//! neither (no golden run has a force law).

use std::io::{Seek, Write};
use std::path::Path;

use involve_scene::json::{DumpOptions, dumps, py_format_g};
use involve_tendon::run::{CouplingFrame, Run, RunnerFrame, TwistFrame, tendon_meta};
use involve_tendon::{ENERGY_KEYS, TState};

use crate::npy::Array;
use crate::npz::NpzWriter;

/// The tendon arrays' names, in tendon.npz's order.
pub const FIELDS: [&str; 15] = [
    "t",
    "q",
    "v",
    "s",
    "slide",
    "tension",
    "length",
    "rest",
    "theta",
    "wound",
    "drive",
    "stop_force",
    "stop_gap",
    "friction",
    "energy",
];

/// The springs' arrays (rung E.3), after [`FIELDS`], written only when the
/// run has a spring: each spring's force (N, positive stretched) and its
/// length (m), a column a spring in the scene's order.
pub const SPRING_FIELDS: [&str; 2] = ["spring_force", "spring_length"];

/// The twisted segments' arrays (rung J.4, 1.9.0), after [`SPRING_FIELDS`]
/// where those are written, and written only when the run has a twisted
/// segment: each one's twist angle (rad) and its helix's length (m), a
/// column a twisted segment in the model's cable order (`meta.twists`).
pub const TWIST_FIELDS: [&str; 2] = ["twist_angle", "twist_length"];

/// The runners' arrays (rung K.6, 1.10.0's item 5), after
/// [`TWIST_FIELDS`], written only when the run has a runner: each runner's
/// place along its guide's axis from the guide's point (m), its friction
/// force along the axis (N, the surface's on the runner) and its normal
/// force on the core (N), a column a runner in the model's order
/// (`meta.runners`, `cord:k:body:guide`).
pub const RUNNER_FIELDS: [&str; 3] = ["runner_z", "runner_friction", "runner_normal"];

/// The couplings' arrays (rung U.5, goal-v1.12.0's item 4), after
/// [`RUNNER_FIELDS`], written only when the run has a coupling: each
/// coupling's multiplier lam (N on a slide b, N m on a hinge b: the force
/// or torque its mesh holds b by), its relative coordinate d = `q_b` - rho
/// `q_a` less its value at the lay (b's units, within the backlash's band)
/// and the energy its mesh's loss has taken since t = 0 (J), a column a
/// coupling in the scene's order (`meta.couplings`, each its `name`).
pub const COUPLING_FIELDS: [&str; 3] = ["coupling_force", "coupling_d", "coupling_loss"];

/// The pins' and slots' array (rung W.3, goal-v1.13.0's item 5), after
/// [`COUPLING_FIELDS`], written only when the run has a pin or a slot: the
/// world force (N) each loop's multipliers put on its `body_a`, three
/// columns a loop (x, y, z), its negative on `body_b`, in the model's order
/// (`meta.pins` then `meta.slots`, each entry its `name`).
pub const PIN_FIELDS: [&str; 1] = ["pin_force"];

/// The reactions' arrays (rung W.4, goal-v1.13.0's item 5), after
/// [`PIN_FIELDS`]: `pin_reaction` (F x 2 pins: two columns a pin, side by
/// side, as `pin_force` has three a loop; every tendon array is a row a
/// frame, and the readers, the ladders' harness among them, take one or two
/// dimensions), written only when the run has a pin, each pin's force on its
/// `body_a` along its two normals (N; the meta's `pins` entry's `normals`,
/// fixed for the run), and `slot_reaction`
/// (F x slots), written only when the run has a slot, each slot's along
/// its line's normal (N; `meta.slots`' `normals`, at the scene's pose: it
/// turns with `body_b`).  Each is the loop's multipliers as the step
/// solved them (`involve_tendon::run::reaction_frame`), so `pin_force` is
/// their sum along the normals.
pub const REACTION_FIELDS: [&str; 2] = ["pin_reaction", "slot_reaction"];

/// The screws' arrays (rung X.5, goal-v1.14.0's item 5), after
/// [`REACTION_FIELDS`], written only when the run has a screw: each
/// screw's turn about its axis since the lay (rad, its travel times s 2 pi
/// / p) and its thread's friction torque about the axis (N m, the friction
/// rows on its travel over its turn per metre), a column a screw in the
/// model's body order (`meta.screws`, each its body's name;
/// `involve_tendon::run::screw_frame`).
pub const SCREW_FIELDS: [&str; 2] = ["screw_turn", "screw_torque"];

/// The joint springs' arrays (rung X.5), after [`SCREW_FIELDS`], written
/// only when the run has a joint spring: each one's moment or force M = k
/// (q - q0) + c dq/dt (N m on a hinge, N on a slide or a screw) and its
/// body's coordinate q (rad or m), a column a joint spring in the scene's
/// order (`meta.joint_springs`, each its `name`;
/// `involve_tendon::run::joint_spring_frame`).
pub const JOINT_SPRING_FIELDS: [&str; 2] = ["joint_spring_moment", "joint_spring_q"];

/// The contacts' arrays (rung Y.3, 1.15.0; goal-v1.15.0's item 4), after
/// [`JOINT_SPRING_FIELDS`], written only when the run has a contact: each
/// contact's normal force (N, never negative) and its gap (m, positive
/// open), F x contacts, then (rung Y.4, the owner's ruling 3 (a)) its
/// friction force on body a (N) and its drawn contact point (m), each a
/// world vector, F x contacts x 3 (rung Y.6: three dimensions, a frame's
/// contact's vector its last axis, as the pass line of goal-v1.15.0's item
/// 4 states it; Y.4 wrote them F x 3 contacts, the same numbers in the same
/// order); the scene's order (`meta.contacts`, each its `name`;
/// `involve_tendon::run::contact_frame`).  The normal force is
/// `contact_normal` since rung Y.6 (Y.3 named it `contact_force`; no
/// release carried that name), the runners' `runner_normal`'s word.
pub const CONTACT_FIELDS: [&str; 4] = [
    "contact_normal",
    "contact_gap",
    "contact_friction",
    "contact_point",
];

/// The laws' arrays (rung Z.3, 1.16.0; goal-v1.16.0's item 1, the force
/// the cases read pulled forward from item 4), after [`CONTACT_FIELDS`],
/// written only when the run has a law: each law's generalised force on
/// body b's coordinate (`Q_b = s (l_0 + l_1)`, b's unit, N or N m) and on
/// body a's (`Q_a`, the reaction through the table's slope, a's unit), F x
/// laws, the scene's order (`meta.laws`, each its `name`;
/// `involve_tendon::run::law_frame`); rung Z.4 adds its gap (`law_gap`,
/// b's unit, positive off the table) and its opens and closes counted at
/// the steps up to each frame (`law_opens`, `law_closes`: the follower's
/// lift-offs and landings, the pawl's clicks; the same at any output rate).
pub const LAW_FIELDS: [&str; 5] = [
    "law_force",
    "law_reaction",
    "law_gap",
    "law_opens",
    "law_closes",
];

/// A law's friction (rung Z.4; rung Z.5, goal-v1.16.0's item 4: "and
/// `law_friction` where a law has a `mu`"), after [`LAW_FIELDS`], written
/// only when one of the run's laws has friction (a `point` and a `mu` above
/// 0, its own or the friction table's: `Law::mu`): each law's friction force
/// (N along the slip's tangent on b, Coulomb's at the law's `point`; 0 for a
/// law without friction), whose shares on the two coordinates `law_force`
/// and `law_reaction` hold.  A run whose laws are all frictionless writes
/// none, as one without a law writes no `law_force`.
pub const LAW_FRICTION_FIELDS: [&str; 1] = ["law_friction"];

/// The joints' reactions (rung AA.3, 1.17.0; goal-v1.17.0's items 1 and
/// 5), after every array above, written only for a run whose scene has a
/// body in a chain or a joint with a pin (the owner's ruling 5 (a),
/// `involve_tendon::Model::reacting`): each body's force (N) and moment
/// about its joint's point (N m) its parent, or the world, exerts on it
/// through its joint, after each accepted step from the leaves of each
/// chain inward (`involve_tendon::run::joint_reaction_frame`), world
/// vectors, F x bodies x 3, every body in the scene's order (`meta.reactions`,
/// each its name; at frame 0 the statics at the scene's pose).
pub const JOINT_REACTION_FIELDS: [&str; 2] = ["reaction_force", "reaction_moment"];

/// The force laws' arrays (rung AD.4, 1.20.0; goal-v1.20.0's item 4's
/// columns, pulled forward for the ladder's `bumper_settle`), after every
/// array above, the joints' reactions included, written only when the run
/// has a force law (`tendons.forces[]`): each one's force P (N, positive a
/// pull: a magnet's; a damper's positive while it lengthens; a bumper's
/// push negative, never positive) and its length L (m, the distance between
/// its two points, a magnet's gap), F x force laws, the scene's order
/// (`meta.forces`, each its `name` and `kind`; `involve_tendon::run::force_frame`).
/// Rung AD.5 named them as goal-v1.20.0's item 4 does, the element then the
/// quantity, as [`SPRING_FIELDS`] are (AD.4 wrote `force_law` and
/// `force_length`, read by nothing outside the tests it changed with them).
pub const FORCE_FIELDS: [&str; 2] = ["force_law_force", "force_law_length"];

/// Whether a run writes [`LAW_FRICTION_FIELDS`] (rung Z.5): one of its
/// laws has friction.
#[must_use]
pub fn has_law_friction(run: &Run) -> bool {
    run.solver.model.laws.iter().any(|l| l.mu > 0.0)
}

/// Writes one array a frame's row of `rows` gives (`row(frame, k)`), F x
/// its width, under `k` (rung X.5: the screws' and the joint springs'
/// blocks).
fn add_rows<W: Write + Seek, T>(
    z: &mut NpzWriter<W>,
    k: &str,
    rows: &[T],
    row: impl Fn(&T) -> &[f64],
) -> std::io::Result<()> {
    add_blocks(z, k, rows, 1, row)
}

/// Writes one array a frame's row of `rows` gives, its row cut into blocks
/// of `each` numbers: F x (width / each) x `each`, or F x width where
/// `each` is 1 (rung Y.6: a contact's friction and point, a world vector a
/// contact).  The bytes of the data are [`add_rows`]'s; only the header's
/// shape differs.
fn add_blocks<W: Write + Seek, T>(
    z: &mut NpzWriter<W>,
    k: &str,
    rows: &[T],
    each: usize,
    row: impl Fn(&T) -> &[f64],
) -> std::io::Result<()> {
    let width = rows.first().map_or(0, |f| row(f).len());
    let mut data = Vec::with_capacity(rows.len() * width);
    for f in rows {
        data.extend_from_slice(row(f));
    }
    let shape = if each == 1 {
        vec![rows.len(), width]
    } else {
        vec![rows.len(), width / each, each]
    };
    z.add(k, &Array::F64 { shape, data: &data })
}

/// The screws' arrays and the joint springs' (rung X.5), after the
/// reactions, each only where the run has one (`Run::screws`,
/// `Run::joint_springs`), then the contacts' (rung Y.3), the laws' (rung
/// Z.3) and the joints' reactions (rung AA.3) likewise: every other run's
/// bytes hold.
fn write_joints<W: Write + Seek>(z: &mut NpzWriter<W>, run: &Run) -> std::io::Result<()> {
    if !run.screws.is_empty() {
        add_rows(z, SCREW_FIELDS[0], &run.screws, |f| &f.turn)?;
        add_rows(z, SCREW_FIELDS[1], &run.screws, |f| &f.torque)?;
    }
    if !run.joint_springs.is_empty() {
        add_rows(z, JOINT_SPRING_FIELDS[0], &run.joint_springs, |f| &f.moment)?;
        add_rows(z, JOINT_SPRING_FIELDS[1], &run.joint_springs, |f| &f.q)?;
    }
    if !run.contacts.is_empty() {
        add_rows(z, CONTACT_FIELDS[0], &run.contacts, |f| &f.normal)?;
        add_rows(z, CONTACT_FIELDS[1], &run.contacts, |f| &f.gap)?;
        add_blocks(z, CONTACT_FIELDS[2], &run.contacts, 3, |f| &f.friction)?;
        add_blocks(z, CONTACT_FIELDS[3], &run.contacts, 3, |f| &f.point)?;
    }
    if !run.laws.is_empty() {
        add_rows(z, LAW_FIELDS[0], &run.laws, |f| &f.force)?;
        add_rows(z, LAW_FIELDS[1], &run.laws, |f| &f.reaction)?;
        add_rows(z, LAW_FIELDS[2], &run.laws, |f| &f.gap)?;
        add_rows(z, LAW_FIELDS[3], &run.laws, |f| &f.opens)?;
        add_rows(z, LAW_FIELDS[4], &run.laws, |f| &f.closes)?;
        if has_law_friction(run) {
            add_rows(z, LAW_FRICTION_FIELDS[0], &run.laws, |f| &f.friction)?;
        }
    }
    // the joints' reactions (rung AA.3) last, only where the run computed them
    // (`Run::joint_reactions`): every other run's bytes hold
    if !run.joint_reactions.is_empty() {
        add_blocks(z, JOINT_REACTION_FIELDS[0], &run.joint_reactions, 3, |f| {
            &f.force
        })?;
        add_blocks(z, JOINT_REACTION_FIELDS[1], &run.joint_reactions, 3, |f| {
            &f.moment
        })?;
    }
    // the force laws (rung AD.4) after them, only where the run has one (`Run::forces`): every
    // other run's bytes hold
    if !run.forces.is_empty() {
        add_rows(z, FORCE_FIELDS[0], &run.forces, |f| &f.force)?;
        add_rows(z, FORCE_FIELDS[1], &run.forces, |f| &f.length)?;
    }
    Ok(())
}

/// A coupling array at one frame (rung U.5): `k` one of
/// [`COUPLING_FIELDS`].
fn coupling_field<'a>(cf: &'a CouplingFrame, k: &str) -> &'a [f64] {
    match k {
        "coupling_force" => &cf.force,
        "coupling_d" => &cf.d,
        _ => &cf.loss,
    }
}

/// A runner array at one frame (rung K.6): `k` one of [`RUNNER_FIELDS`].
fn runner_field<'a>(rf: &'a RunnerFrame, k: &str) -> &'a [f64] {
    match k {
        "runner_z" => &rf.z,
        "runner_friction" => &rf.friction,
        _ => &rf.normal,
    }
}

fn field(ts: &TState, k: &str) -> Vec<f64> {
    match k {
        "t" => vec![ts.t],
        "q" => ts.q.clone(),
        "v" => ts.v.clone(),
        "s" => ts.s.clone(),
        "slide" => ts.slide.clone(),
        "tension" => ts.tension.clone(),
        "length" => ts.length.clone(),
        "rest" => ts.rest.clone(),
        "theta" => ts.theta.clone(),
        "wound" => ts.wound.clone(),
        "drive" => ts.drive.clone(),
        "stop_force" => ts.stop_force.clone(),
        "stop_gap" => ts.stop_gap.clone(),
        "friction" => ts.friction.clone(),
        "energy" => ts.energy.clone(),
        "spring_force" => ts.spring_force.clone(),
        "spring_length" => ts.spring_length.clone(),
        #[expect(
            clippy::unreachable,
            reason = "k is one of FIELDS or SPRING_FIELDS: the only caller, write_tendon, \
                      iterates them (TWIST_FIELDS go to twist_field)"
        )]
        _ => unreachable!("{k}"),
    }
}

/// A twisted segment's array at one frame (rung J.4): `k` one of
/// [`TWIST_FIELDS`].
fn twist_field(tw: &TwistFrame, k: &str) -> Vec<f64> {
    if k == TWIST_FIELDS[0] {
        tw.angle.clone()
    } else {
        tw.length.clone()
    }
}

/// Writes `run`'s tendon.npz to `path`, straight to the file (`involve
/// run` writes through [`write_tendon`] into a `.part`).
///
/// # Errors
///
/// The file cannot be written.
pub fn write_tendon_npz(path: &Path, run: &Run) -> std::io::Result<()> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    write_tendon(file, run).map(|_| ())
}

/// Writes `run`'s tendon.npz to `w`, one field at a time: each is gathered
/// from the frames just before it is written (rung V.4; the bytes are
/// those of gathering them all first).
///
/// # Errors
///
/// The writer fails.
pub fn write_tendon<W: Write + Seek>(w: W, run: &Run) -> std::io::Result<W> {
    let meta = dumps(&tendon_meta(&run.solver), &DumpOptions::compact());
    let nfr = run.frames.len();
    let mut z = NpzWriter::new(w);
    z.add("meta", &Array::Str(&meta))?;
    // the springs' arrays only where there are springs (rung E.3): every other run's bytes hold
    let springs: &[&str] = if run.solver.model.springs.is_empty() {
        &[]
    } else {
        &SPRING_FIELDS
    };
    for &k in FIELDS.iter().chain(springs) {
        // sized once: the estimate counts one field, not a doubling's slack
        let mut data =
            Vec::with_capacity(nfr * run.frames.first().map_or(0, |f| field(f, k).len()));
        let mut width = 0;
        for f in &run.frames {
            let row = field(f, k);
            width = row.len();
            data.extend(row);
        }
        if nfr == 0 {
            width = 0;
        }
        let shape = if k == "t" {
            vec![nfr]
        } else {
            vec![nfr, width]
        };
        z.add(k, &Array::F64 { shape, data: &data })?;
    }
    // the twisted segments' arrays (rung J.4) only where the run has one (its frames gathered
    // them, `Run::twists`): every other run's bytes hold
    if !run.twists.is_empty() {
        for k in TWIST_FIELDS {
            let width = run.twists.first().map_or(0, |f| f.angle.len());
            let mut data = Vec::with_capacity(run.twists.len() * width);
            for f in &run.twists {
                data.extend(twist_field(f, k));
            }
            let shape = vec![run.twists.len(), width];
            z.add(k, &Array::F64 { shape, data: &data })?;
        }
    }
    // the runners' arrays (rung K.6) only where the run has one (`Run::runners`): every other
    // run's bytes hold
    if !run.runners.is_empty() {
        for k in RUNNER_FIELDS {
            let width = run.runners.first().map_or(0, |f| f.z.len());
            let mut data = Vec::with_capacity(run.runners.len() * width);
            for f in &run.runners {
                data.extend_from_slice(runner_field(f, k));
            }
            let shape = vec![run.runners.len(), width];
            z.add(k, &Array::F64 { shape, data: &data })?;
        }
    }
    // the couplings' arrays (rung U.5) only where the run has one (`Run::couplings`): every
    // other run's bytes hold
    if !run.couplings.is_empty() {
        for k in COUPLING_FIELDS {
            let width = run.couplings.first().map_or(0, |f| f.force.len());
            let mut data = Vec::with_capacity(run.couplings.len() * width);
            for f in &run.couplings {
                data.extend_from_slice(coupling_field(f, k));
            }
            let shape = vec![run.couplings.len(), width];
            z.add(k, &Array::F64 { shape, data: &data })?;
        }
    }
    // the pins' and slots' array (rung W.3) only where the run has one (`Run::pins`): every
    // other run's bytes hold
    if !run.pins.is_empty() {
        for k in PIN_FIELDS {
            let width = run.pins.first().map_or(0, Vec::len);
            let mut data = Vec::with_capacity(run.pins.len() * width);
            for f in &run.pins {
                data.extend_from_slice(f);
            }
            let shape = vec![run.pins.len(), width];
            z.add(k, &Array::F64 { shape, data: &data })?;
        }
    }
    // the reactions (rung W.4) after it: the loop block split at its pins' rows, each array only
    // where the run has one of its kind, so a run with a pin and no slot writes no empty
    // `slot_reaction`
    if !run.reactions.is_empty() {
        let (pins, slots) = involve_tendon::run::loop_counts(&run.solver);
        let frames = run.reactions.len();
        for (k, rows, shape) in [
            (REACTION_FIELDS[0], 0..2 * pins, vec![frames, 2 * pins]),
            (
                REACTION_FIELDS[1],
                2 * pins..2 * pins + slots,
                vec![frames, slots],
            ),
        ] {
            if rows.is_empty() {
                continue;
            }
            let mut data = Vec::with_capacity(frames * rows.len());
            for f in &run.reactions {
                data.extend_from_slice(f.get(rows.clone()).unwrap_or_default());
            }
            z.add(k, &Array::F64 { shape, data: &data })?;
        }
    }
    write_joints(&mut z, run)?;
    z.finish()
}

/// What the route monitor measured, for the run's notes.
pub struct RouteNotes<'a> {
    /// How many times the spans were checked against the meshes.
    pub checks: usize,
    /// Seconds those checks took.
    pub cpu: f64,
    /// Each (cable, segment, body)'s deepest reach into the body (m), in
    /// key order.
    pub worst: &'a std::collections::BTreeMap<(String, usize, String), f64>,
}

/// summary.md's line for a run of a scene with no cord (rung AN.4, 2.0.0's
/// item 3): tendon.npz's cord tables are then written with no column, and
/// this says why they are empty.
pub const NO_CORDS: &str = "no cords (the scene has none; tendon.npz's cord tables are empty)";

/// summary.md's notes for a tendon run (`run_tendon`'s `notes`, in its
/// words): the scene, the span checks and their time, the steps, halvings,
/// Newton iterations and frames, the wall time, the energy accounts, each
/// span's deepest reach into a body, the error that stopped the run, and
/// (rung V.4) the interrupt or cap that stopped it: `stopped: interrupted
/// at t = ...`.
#[must_use]
pub fn run_notes(run: &Run, route: &RouteNotes, wall: f64) -> Vec<String> {
    let sol = &run.solver;
    let c = sol.counters;
    let e = sol.energy();
    let scene = sol
        .model
        .scene_path
        .clone()
        .unwrap_or_else(|| "None".into());
    let mut notes = vec![
        format!("scene: {scene}"),
        format!("route checks: {} ({:.1} s CPU)", route.checks, route.cpu),
        format!(
            "mode tendon: {} steps of {} s ({} halved), {} Newton iterations, {} frames",
            c.steps,
            py_format_g(sol.model.h, 6),
            c.halvings,
            c.newton_iters,
            run.traj.len()
        ),
        format!("wall time {wall:.1} s"),
        format!(
            "energy (J): {}",
            ENERGY_KEYS
                .iter()
                .zip(e)
                .map(|(k, v)| format!("{k} {}", py_format_g(v, 6)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ];
    // a scene with no cord (rung AN.4, 2.0.0's item 3): said, after the energy line so every
    // line placed by index above keeps its place, and only then, so a run with a cord (every
    // golden run) writes the lines it always did
    if sol.model.cables.is_empty() {
        notes.push(NO_CORDS.to_string());
    }
    // steps accepted at float64's floor (rung M.4a; since rung S.3 at the halving's floor or on a
    // step a damped cord's stiffness sets, and since rung H.3 in a step the rescue solved at any
    // depth, so the line no longer says "at the smallest step size"): said only when there were any, so a run with none (every golden run) writes the
    // lines it always did
    if c.at_floor > 0 {
        notes.insert(
            3,
            format!(
                "{} step{} accepted with the residual at float64's resolution (within {} times \
                 one double's reach of every quantity it depends on)",
                c.at_floor,
                if c.at_floor == 1 { "" } else { "s" },
                py_format_g(involve_tendon::linalg::FLOOR_ULPS, 6)
            ),
        );
    }
    // steps split at the instant a damped segment came taut (rung P.1, 1.3.1's item 1):
    // said only when there were any, after the floor's line, so a run with none writes the lines
    // it always did
    // (rung Z.3) or at a law's crest (`Counters::law_splits`, part of `splits`): said apart, in
    // a line of its own words where every split was a law's, and the two counts where both kinds
    // split a run; a run without a law's split writes the line it always did
    if c.splits > 0 {
        let at = if c.at_floor > 0 { 4 } else { 3 };
        notes.insert(at, split_note(c.splits, c.law_splits, c.border_splits));
    }
    // steps the rescue solved (rung G.3, issue 0001: at the halving's floor, and since rung H.3 above
    // it while a rescue that solved has the run armed), and how many of those its third pass did
    // (G.3b): said only when there were any (rung H.2, closing 1.7.1's known
    // limit "summary.md and the run's line on stdout do not count the rescues"), after the floor's
    // and the split's lines, so a run with none (every golden run) writes the lines it always did
    if c.rescued > 0 {
        let at = 3 + usize::from(c.at_floor > 0) + usize::from(c.splits > 0);
        notes.insert(at, rescue_note(c.rescued, c.smoothed));
    }
    // steps the regularized fallback solved (rung AI.4, 1.24.0's item 2: counted, shown, never
    // silent): their count with the transition velocity, and the run's largest creep with its
    // row (`involve_tendon::solver::SoftLog`), said only when there were any, after the
    // rescue's line, so a run with none (every golden run) writes the lines it always did
    // the place after the floor's, the split's and the rescue's lines, where the fallbacks'
    // lines go in turn
    let after =
        3 + usize::from(c.at_floor > 0) + usize::from(c.splits > 0) + usize::from(c.rescued > 0);
    fallback_notes(run, &mut notes, after);
    for ((cable, j, body), d) in route.worst {
        notes.push(format!(
            "route {cable} segment {j} in {body}: deepest {} mm",
            py_format_g(d * 1e3, 4)
        ));
    }
    if let Some(err) = &run.error {
        notes.push(format!("ABORTED at t = {:.6} s: {err}", sol.t));
    }
    // a run stopped from outside (rung V.4): an interrupt or a cap, and
    // where its frames end (the last output frame before it)
    if let Some(st) = &run.stopped {
        notes.push(format!(
            "stopped: {} at t = {:.6} s; the frames end at t = {:.6} s",
            st.reason,
            st.t,
            run.traj.last().map_or(0.0, |f| f.t)
        ));
    }
    notes
}

/// The fallbacks' lines of summary.md (rung AI.9 took them out of [`run_notes`]: its own
/// line made that too long), each at `after` and on: the regularized steps' two (rung AI.4),
/// the coplanar patch's (rung AI.8), the border's let-go line (rung AI.9), the steps on a
/// thread's push of the step before (rung AM.10) and the lossy coupling's (rung U.5), each
/// said only when there were any.
fn fallback_notes(run: &Run, notes: &mut Vec<String>, after: usize) {
    let c = &run.solver.counters;
    let soft = if c.regularized > 0 {
        let lines = soft_notes(c.regularized, &run.solver.soft_log);
        let n = lines.len();
        for (i, line) in lines.into_iter().enumerate() {
            notes.insert(after + i, line);
        }
        n
    } else {
        0
    };
    // steps solved again for a coplanar patch (rung AI.8, the owner's ruling 3 on its second
    // attempt: the patch's re-solves shown beside the other fallbacks', not only in
    // telemetry): said only when there were any, after the regularized steps' lines, so a run
    // with no patch (every golden run: none has a contact) writes the lines it always did
    let patch = if c.patch_releases + c.patch_splits > 0 {
        notes.insert(after + soft, patch_note(c.patch_releases, c.patch_splits));
        1
    } else {
        0
    };
    // loaded points let go at their face's border (rung AI.9, the owner's ruling Q5 (a): how
    // often each path was taken, the located crossing and the halving floor's whole step),
    // said only when there were any, after the patch's line, so a run that never lets one go
    // (every golden run: none has a contact) writes the lines it always did
    let border = if c.border_crossings + c.border_floor_releases > 0 {
        notes.insert(
            after + soft + patch,
            border_note(c.border_crossings, c.border_floor_releases),
        );
        1
    } else {
        0
    };
    // steps solved on a screw's thread reading its contacts' push of the step before (rung
    // AM.10, attempt 5: the halving floor's last try, `Solver::lag_push`, recorded where the
    // other fallbacks are, not only on stdout and in telemetry): said only when there were
    // any, after the border's line, so a run that never takes it (every golden run: none has
    // a contact on a screw) writes the lines it always did
    let lagged = if c.push_lagged > 0 {
        notes.insert(
            after + soft + patch + border,
            push_lag_note(c.push_lagged, run.solver.push_lag_first.as_ref()),
        );
        1
    } else {
        0
    };
    // steps whose couplings' loss was booked at the step's end force over the whole step, the
    // solver having halved or split it (rung U.5, `involve_tendon::run::LossBook`): said only
    // when there were any, after the rescue's line (since rung AI.4 after the regularized
    // steps' two, since rung AI.8 after the patch's, since rung AM.10 after the lagged
    // push's), so a run with none writes the lines it always did
    if run.loss_split > 0 {
        notes.insert(
            after + soft + patch + border + lagged,
            format!(
                "{} step{} halved or split with a lossy coupling: its coupling_loss booked at \
                 the step's end force over the whole step",
                run.loss_split,
                if run.loss_split == 1 { "" } else { "s" }
            ),
        );
    }
}

/// summary.md's split line (rung P.1; rung Z.3: `law` of the `splits` a law's crest's,
/// `Counters::law_splits`; rung AI.9: `border` of them a loaded point's face's border's,
/// `Counters::border_splits`): one kind's own words where every split was of that kind, so
/// every run before Z.3 writes the line it did, and each kind's count where two or more split
/// the run.
fn split_note(splits: usize, law: usize, border: usize) -> String {
    let steps = format!("{splits} step{}", if splits == 1 { "" } else { "s" });
    let damped = splits - law - border;
    let kinds = [
        (damped, "a damped segment came taut"),
        (law, "a law's follower reached a crest of its table"),
        (border, "a loaded point reached its face's border"),
    ];
    let some: Vec<&(usize, &str)> = kinds.iter().filter(|(n, _)| *n > 0).collect();
    if let [(_, what)] = some.as_slice() {
        format!("{steps} split at the instant {what} (each counted once above)")
    } else {
        let each: Vec<String> = some
            .iter()
            .map(|(n, what)| format!("{n} at the instant {what}"))
            .collect();
        format!(
            "{steps} split: {} (each counted once above)",
            each.join(", ")
        )
    }
}

/// summary.md's line for the loaded points let go at their face's border (rung AI.9;
/// `model.md`, "The gap and its normal"): at the crossing the split located
/// (`Counters::border_crossings`) and over a whole step at the halving's floor, the crossing
/// not located (`Counters::border_floor_releases`).
#[must_use]
pub fn border_note(crossings: usize, releases: usize) -> String {
    let n = crossings + releases;
    format!(
        "{n} loaded point{} let go at {} face's border: {crossings} at the crossing located, \
         {releases} over a whole step at the halving's floor",
        if n == 1 { "" } else { "s" },
        if n == 1 { "its" } else { "their" }
    )
}

/// summary.md's line for the steps solved on a screw's thread reading its contacts' push of
/// the step before (rung AM.10, attempt 5; `model.md`, the screw's section): at the halving's
/// floor, where the step with the push a column of its own, its rescue and its regularized
/// step all failed (`Counters::push_lagged`), with the first such step's end, screw and
/// contact (`Solver::push_lag_first`).
#[must_use]
pub fn push_lag_note(n: usize, first: Option<&involve_tendon::solver::PushLagFirst>) -> String {
    let steps = format!(
        "{n} step{} at the halving's floor solved on a thread's push of the step before (the \
         load's mass out of the thread's normal)",
        if n == 1 { "" } else { "s" }
    );
    match first {
        Some(f) => format!(
            "{steps}: the first at t = {} s, h = {} s, {}, {}",
            py_format_g(f.t, 6),
            py_format_g(f.h, 6),
            f.pushed.as_ref().map_or_else(
                || "no contact pushing a screw at that step or the one before".to_string(),
                |(body, contact)| format!("screw {body} pushed by contact {contact}")
            ),
            f.how
        ),
        None => steps,
    }
}

/// summary.md's line for a coplanar patch's steps solved again (rung AI.8; `model.md`,
/// "Coplanar contacts, one patch"): the solves again with a member the step carried past its
/// face's border held open (`Counters::patch_releases`) and with each contact on its own rows
/// (`Counters::patch_splits`, a patch that did not hold: a body tipping about an edge,
/// landing on one).  A step solved again with a member released and then with no patch counts
/// in both, so the total is solves, not steps.
#[must_use]
pub fn patch_note(releases: usize, splits: usize) -> String {
    let n = releases + splits;
    format!(
        "{n} solve{} again of a step with coplanar contacts on one patch: {releases} with a \
         member past its face's border held open, {splits} with each contact on its own rows",
        if n == 1 { "" } else { "s" }
    )
}

/// summary.md's rescue line (rung H.2): the steps the rescue solved and, of
/// those, the ones its third pass solved (`Counters::rescued`,
/// `Counters::smoothed`).  Since rung H.3 it no longer says "at the
/// halving's floor": a rescue that solved arms the run, and an armed run
/// rescues above the floor too (`Counters::early`, part of `rescued`).
#[must_use]
pub fn rescue_note(rescued: usize, smoothed: usize) -> String {
    format!(
        "{rescued} step{} solved by the rescue ({smoothed} of them by its third pass)",
        if rescued == 1 { "" } else { "s" }
    )
}

/// summary.md's lines for the regularized fallback (rung AI.4, 1.24.0's item 2; rung AM.13,
/// GitHub #41, triage 0047), in this order:
///
/// - the steps it solved (`Counters::regularized`) and the transition velocity at a row's
///   farthest point, `SOFT_CREEP / T` (each row's own is that over its lever), with what it
///   comes from; since AM.13 the first step's end and the rigid attempt's worst row there
///   (`SoftFirst::stalled`, booked since AI.4 and printed nowhere until 1.26.0);
/// - the run's largest creep (`SoftLog::largest`) and its row, beside the bound `SOFT_CREEP`,
///   or that no row crept;
/// - (AM.13) where that creep passes `SOFT_CREEP`, a line saying so, by how many times, with
///   the row's largest load share while it crept, to six digits or as `1 - x` where those
///   round to one (the share `s` the bound is written in:
///   `SOFT_CREEP s / sqrt(1 - s^2)`, past the bound for `s` over `1/sqrt(2)`); 0047's control
///   printed a 0.00092 m creep beside its 1e-06 m bound and said nothing;
/// - (AM.13) one line per softened row (`SoftLog::rows`, in the order first met): its
///   regularized steps, its slip at its bound and its creep below it, so a row the fallback
///   took to its bound (0047's worm's loss row at each band catch) is named with what it did.
#[must_use]
pub fn soft_notes(regularized: usize, log: &involve_tendon::solver::SoftLog) -> Vec<String> {
    let g = |v: f64| py_format_g(v, 3);
    let delta = involve_tendon::solver::SOFT_CREEP;
    let steps = |n: usize| format!("{n} step{}", if n == 1 { "" } else { "s" });
    let first = log.first.as_ref().map_or_else(String::new, |f| {
        let at = format!("; the first at t = {} s", py_format_g(f.t, 6));
        match &f.stalled {
            Some(st) => format!("{at}, where the rigid step's worst row was {}", st.said()),
            None => at,
        }
    });
    let count = format!(
        "{} solved with friction regularized at v_t = {} m/s (at a row's farthest point: {} m \
         over the run's {} s, each row's v_t that over its lever){first}",
        steps(regularized),
        g(log.vt()),
        g(delta),
        g(log.span)
    );
    let largest = log.largest();
    let creep = largest.map_or_else(
        || {
            "largest creep under the regularized friction: none (no friction row held below \
             its bound)"
                .to_string()
        },
        |b| {
            format!(
                "largest creep under the regularized friction: {} m at the farthest point of {} \
                 (bounded by {} m while a row's load is within 1/sqrt(2) of its bound)",
                g(b.creep),
                b.row.said(),
                g(delta)
            )
        },
    );
    let mut lines = vec![count, creep];
    if let Some(b) = largest.filter(|b| b.creep > delta) {
        // the share to six digits, or its distance from the bound where those round to 1
        // (0047's control: `lockcam` at 1 - 2.34e-12, which `%.6g` prints as `1`)
        let six = py_format_g(b.share, 6);
        let share = if six == "1" {
            format!("1 - {}", g(1.0 - b.share))
        } else {
            six
        };
        lines.push(format!(
            "largest creep past its bound: {} m is {} times {} m, the load of {} at up to {} \
             of its bound while it crept (the creep grows as s / sqrt(1 - s^2), s the load's \
             share, past the bound for s over 1/sqrt(2))",
            g(b.creep),
            g(b.creep / delta),
            g(delta),
            b.row.said(),
            share
        ));
    }
    for b in &log.rows {
        lines.push(format!(
            "regularized {}: {}, slip at its bound {} m, creep below it {} m",
            b.row.said(),
            steps(b.steps),
            g(b.slip),
            g(b.creep)
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slide hanging on a cord, the fields the tendon mode reads.
    const HANG: &str = r#"{"involve_scene": 3,
     "bodies": [{"name": "Top", "kind": "fixed"},
                {"name": "Load", "kind": "slide", "position": [0, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}],
     "scenario": {"duration": 0.01, "output_rate": 200.0},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                             "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                       {"type": "end", "body": "Load", "point": [0, 0, 0]}]}]}}"#;

    /// The hang with a spring beside its cord (rung E.3): the load's point
    /// to the world 0.1 m below it, laid at a preload of 0.5 N.
    const SPRUNG: &str = r#"{"involve_scene": 4,
     "bodies": [{"name": "Top", "kind": "fixed"},
                {"name": "Load", "kind": "slide", "position": [0, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}],
     "scenario": {"duration": 0.01, "output_rate": 200.0},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                             "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                       {"type": "end", "body": "Load", "point": [0, 0, 0]}]}],
                 "springs": [{"name": "s", "body_a": "Load", "point_a": [0, 0, 0],
                              "point_b": [0, 0, -0.5], "stiffness": 100.0, "preload": 0.5}]}}"#;

    /// The names of the members of an npz's bytes (its zip's local headers).
    fn members(bytes: &[u8]) -> Vec<String> {
        let mut out = Vec::new();
        let mut i = 0;
        while i + 30 <= bytes.len() {
            if bytes[i..i + 4] == [0x50, 0x4b, 0x03, 0x04] {
                let n = usize::from(u16::from_le_bytes([bytes[i + 26], bytes[i + 27]]));
                out.push(String::from_utf8_lossy(&bytes[i + 30..i + 30 + n]).into_owned());
            }
            i += 1;
        }
        out
    }

    /// Rung E.3's arrays: a run with a spring writes `spring_force` and
    /// `spring_length` after the fifteen fields and names their columns in
    /// the meta's last key, `springs`; a run without one writes the fifteen
    /// alone and no `springs` key (the golden runs' bytes).  The frames
    /// carry the spring's law: at the lay its force is the preload and its
    /// length the lay's, 0.1 m.
    #[test]
    fn a_spring_adds_its_force_and_length_and_nothing_else_does() {
        let names = |sc: &str| {
            let sc = involve_scene::Scene::parse(sc, None).unwrap();
            let run = involve_tendon::run(&sc, None, None).unwrap();
            let w = write_tendon(std::io::Cursor::new(Vec::new()), &run).unwrap();
            (members(&w.into_inner()), run)
        };
        let npy = |ks: &[&str]| -> Vec<String> { ks.iter().map(|k| format!("{k}.npy")).collect() };
        let (plain, run) = names(HANG);
        let mut want = npy(&["meta"]);
        want.extend(npy(&FIELDS));
        assert_eq!(plain, want);
        assert!(tendon_meta(&run.solver).get("springs").is_none());
        assert!(run.frames.iter().all(|f| f.spring_force.is_empty()));
        let (sprung, run) = names(SPRUNG);
        want.extend(npy(&SPRING_FIELDS));
        assert_eq!(sprung, want);
        let meta = tendon_meta(&run.solver);
        let involve_scene::json::Json::Object(kv) = &meta else {
            panic!("an object")
        };
        assert_eq!(kv.last().map(|(k, _)| k.as_str()), Some("springs"));
        assert_eq!(
            meta.get("springs"),
            Some(&involve_scene::json::Json::Array(vec![
                involve_scene::json::Json::Str("s".into())
            ]))
        );
        let first = &run.frames[0];
        assert!((first.spring_force[0] - 0.5).abs() < 1e-12, "{first:?}");
        assert!((first.spring_length[0] - 0.1).abs() < 1e-12, "{first:?}");
        assert_eq!(first.spring_length.len(), 1);
    }

    /// A ring turned by an angle table over a slide hung on a cord twisted
    /// 3 turns at 5 mm about z (`twist_statics`'s cord and bodies), the
    /// ring's table turning it -1 rad over the run (rung J.4).
    const TWISTED: &str = r#"{"involve_scene": 6,
     "bodies": [{"name": "Ring", "kind": "hinge", "axis": [0, 0, 1], "mass": 0.05,
                 "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
                {"name": "Load", "kind": "slide", "position": [0, 0, -0.1], "axis": [0, 0, -1], "mass": 0.2}],
     "drives": [{"body": "Ring", "type": "angle", "angle": [[0, 0], [0.01, -1]]}],
     "scenario": {"gravity": [0, 0, -9.81], "duration": 0.01, "output_rate": 200},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "string", "EA": 500, "diameter": 0.0004, "damping": 0.01,
                             "nodes": [{"type": "end", "body": "Ring", "point": [0.005, 0, 0],
                                        "twist": {"radius": 0.005, "turns": 3, "axis": [0, 0, 1]}},
                                       {"type": "end", "body": "Load", "point": [0.005, 0, 0]}]}],
                 "settings": {"step": 0.0001}}}"#;

    /// Rung J.4's arrays: a run with a twisted segment writes
    /// `twist_angle` and `twist_length` after the fifteen fields and names
    /// their columns in the meta's last key, `twists` (`cable:0`); a run
    /// without one writes neither and holds no twist frame (the spring's
    /// test above holds the plain run's members).  The frames carry the
    /// twist's law, each number from the scene's: at the lay the angle is
    /// 2 pi n0 and the length sqrt(S^2 + (r theta)^2), S the 0.1 m between
    /// the tie points along the axis; at the last frame the ring has turned
    /// its table's -1 rad, so the angle is 2 pi n0 - 1; and every frame's
    /// length is the `length` column's segment 0, to the bit (one state).
    #[test]
    fn a_twisted_segment_adds_its_angle_and_length_and_nothing_else_does() {
        let sc = involve_scene::Scene::parse(TWISTED, None).unwrap();
        let run = involve_tendon::run(&sc, None, None).unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        let w = write_tendon(std::io::Cursor::new(Vec::new()), &run).unwrap();
        let npy = |ks: &[&str]| -> Vec<String> { ks.iter().map(|k| format!("{k}.npy")).collect() };
        let mut want = npy(&["meta"]);
        want.extend(npy(&FIELDS));
        want.extend(npy(&TWIST_FIELDS));
        assert_eq!(members(&w.into_inner()), want);
        let meta = tendon_meta(&run.solver);
        let involve_scene::json::Json::Object(kv) = &meta else {
            panic!("an object")
        };
        assert_eq!(kv.last().map(|(k, _)| k.as_str()), Some("twists"));
        assert_eq!(
            meta.get("twists"),
            Some(&involve_scene::json::Json::Array(vec![
                involve_scene::json::Json::Str("string:0".into())
            ]))
        );
        assert_eq!(run.twists.len(), run.frames.len());
        let doc = sc.doc();
        let num = |path: &[&str]| -> f64 {
            let mut j = doc;
            for k in path {
                j = match k.parse::<usize>() {
                    Ok(i) => match j {
                        involve_scene::json::Json::Array(v) => &v[i],
                        _ => panic!("{k}"),
                    },
                    Err(_) => j.get(k).unwrap(),
                };
            }
            j.as_f64().unwrap()
        };
        let tw = ["tendons", "cables", "0", "nodes", "0", "twist"];
        let n0 = num(&[&tw[..], &["turns"]].concat());
        let r = num(&[&tw[..], &["radius"]].concat());
        let reach = -num(&["bodies", "1", "position", "2"]);
        let turn = num(&["drives", "0", "angle", "1", "1"]);
        let theta0 = std::f64::consts::TAU * n0;
        let first = &run.twists[0];
        assert!((first.angle[0] - theta0).abs() < 1e-12, "{first:?}");
        let p0 = reach.hypot(r * theta0);
        assert!(
            (first.length[0] - p0).abs() < 1e-12,
            "{first:?} against {p0}"
        );
        let last = run.twists.last().unwrap();
        assert!((last.angle[0] - (theta0 + turn)).abs() < 1e-12, "{last:?}");
        for (f, t) in run.frames.iter().zip(&run.twists) {
            assert_eq!(f.length[0].to_bits(), t.length[0].to_bits(), "t = {}", f.t);
        }
        // a run without a twist holds no twist frame
        let plain = involve_tendon::run(
            &involve_scene::Scene::parse(HANG, None).unwrap(),
            None,
            None,
        )
        .unwrap();
        assert!(plain.twists.is_empty());
        assert!(tendon_meta(&plain.solver).get("twists").is_none());
    }

    /// The floor's line (rung M.4a, its words narrowed in M.4b to what the check proves, and in
    /// S.3 to no step size, the acceptance now also on a damped cord's step at any depth): said
    /// only when a step was accepted there, after the step line, never claiming that no double
    /// is nearer the root.
    #[test]
    fn the_floor_line_says_what_the_check_proves() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("float64")), "{plain:?}");
        run.solver.counters.at_floor = 2;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert!(notes[2].starts_with("mode tendon:"), "{notes:?}");
        assert_eq!(
            notes[3],
            "2 steps accepted with the residual at float64's resolution (within 4 times one \
             double's reach of every quantity it depends on)"
        );
        assert!(!notes[3].contains("nearer"));
        run.solver.counters.at_floor = 1;
        assert!(run_notes(&run, &route, 0.0)[3].starts_with("1 step accepted"));
    }

    /// The split's line (rung P.1): said only when a step was split, after the floor's line.
    #[test]
    fn the_split_line_is_said_only_when_a_step_was_split() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("split")), "{plain:?}");
        run.solver.counters.splits = 3;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert!(
            notes[3].starts_with("3 steps split at the instant"),
            "{notes:?}"
        );
        run.solver.counters.at_floor = 1;
        run.solver.counters.splits = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert!(notes[3].starts_with("1 step accepted"), "{notes:?}");
        assert!(notes[4].starts_with("1 step split at"), "{notes:?}");
        // (rung Z.3) a law's crest: its own words where every split was a law's, both counts where
        // both kinds split the run; one line either way
        run.solver.counters.at_floor = 0;
        run.solver.counters.splits = 2;
        run.solver.counters.law_splits = 2;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert_eq!(
            notes[3],
            "2 steps split at the instant a law's follower reached a crest of its table (each \
             counted once above)"
        );
        run.solver.counters.splits = 3;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(
            notes[3],
            "3 steps split: 1 at the instant a damped segment came taut, 2 at the instant a law's \
             follower reached a crest of its table (each counted once above)"
        );
        // (rung AI.9) a loaded point's border: its own words alone, each count beside the others
        run.solver.counters.splits = 1;
        run.solver.counters.law_splits = 0;
        run.solver.counters.border_splits = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(
            notes[3],
            "1 step split at the instant a loaded point reached its face's border (each counted \
             once above)"
        );
        run.solver.counters.splits = 4;
        run.solver.counters.law_splits = 2;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(
            notes[3],
            "4 steps split: 1 at the instant a damped segment came taut, 2 at the instant a law's \
             follower reached a crest of its table, 1 at the instant a loaded point reached its \
             face's border (each counted once above)"
        );
    }

    /// The border's let-go line (rung AI.9): said only when a loaded point was let go at its
    /// face's border, after the patch's line, each path's count in it.
    #[test]
    fn the_border_line_is_said_only_when_a_point_was_let_go() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("let go")), "{plain:?}");
        run.solver.counters.border_crossings = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert_eq!(
            notes[3],
            "1 loaded point let go at its face's border: 1 at the crossing located, 0 over a \
             whole step at the halving's floor"
        );
        run.solver.counters.border_floor_releases = 2;
        run.solver.counters.patch_splits = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 2);
        assert!(notes[3].starts_with("1 solve again"), "{notes:?}");
        assert_eq!(
            notes[4],
            "3 loaded points let go at their face's border: 1 at the crossing located, 2 over a \
             whole step at the halving's floor"
        );
    }

    /// The lagged push's line (rung AM.10, attempt 5): said only when a step was solved on a
    /// thread's push of the step before, after the border's line and before the lossy
    /// coupling's, with the first step's screw and contact.
    #[test]
    fn the_lagged_push_line_is_said_only_when_a_step_took_it() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("push")), "{plain:?}");
        run.solver.counters.push_lagged = 14;
        run.solver.push_lag_first = Some(involve_tendon::solver::PushLagFirst {
            t: 0.0509375,
            h: 1.5625e-5,
            pushed: Some(("Screw".into(), "tip".into())),
            how: "rigid",
        });
        run.solver.counters.border_crossings = 1;
        run.loss_split = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 3);
        assert!(notes[3].contains("let go"), "{notes:?}");
        assert_eq!(
            notes[4],
            "14 steps at the halving's floor solved on a thread's push of the step before (the \
             load's mass out of the thread's normal): the first at t = \
             0.0509375 s, h = 1.5625e-05 s, screw Screw pushed by contact tip, rigid"
        );
        assert!(notes[5].contains("lossy coupling"), "{notes:?}");
        // no contact named where none pushed a screw (rung AM.10, attempt 6)
        let none = involve_tendon::solver::PushLagFirst {
            t: 0.0509375,
            h: 1.5625e-5,
            pushed: None,
            how: "regularized",
        };
        assert_eq!(
            push_lag_note(2, Some(&none)),
            "2 steps at the halving's floor solved on a thread's push of the step before (the \
             load's mass out of the thread's normal): the first at t = 0.0509375 s, h = \
             1.5625e-05 s, no contact pushing a screw at that step or the one before, \
             regularized"
        );
        assert_eq!(
            push_lag_note(1, None),
            "1 step at the halving's floor solved on a thread's push of the step before (the \
             load's mass out of the thread's normal)"
        );
    }

    /// The rescue's line (rung H.2): said only when a step was rescued, after
    /// the floor's and the split's lines, with the third pass's share.
    #[test]
    fn the_rescue_line_is_said_only_when_a_step_was_rescued() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("rescue")), "{plain:?}");
        run.solver.counters.smoothed = 0;
        run.solver.counters.rescued = 5;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert_eq!(
            notes[3],
            "5 steps solved by the rescue (0 of them by its third pass)"
        );
        run.solver.counters.rescued = 1;
        run.solver.counters.smoothed = 1;
        run.solver.counters.at_floor = 1;
        run.solver.counters.splits = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 3);
        assert!(notes[3].starts_with("1 step accepted"), "{notes:?}");
        assert!(notes[4].starts_with("1 step split at"), "{notes:?}");
        assert_eq!(notes[5], rescue_note(1, 1));
        assert!(
            notes[5].starts_with("1 step solved by the rescue"),
            "{notes:?}"
        );
        assert!(notes[6].starts_with("wall time"), "{notes:?}");
    }

    /// The regularized fallback's lines (rung AI.4, 1.24.0's item 2; rung AM.13, GitHub #41):
    /// said only when a step was regularized, right after the rescue's line and before the
    /// lossy coupling's; the count with `v_t = SOFT_CREEP / T` and (AM.13) the first step's
    /// end and the rigid attempt's worst row, then the largest creep and its row, or none,
    /// (AM.13) a line where that creep passes `SOFT_CREEP` with its row's load share, and one
    /// line per softened row with its steps, its slip at its bound and its creep below it.
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "the lines' four cases (none, rows, the first step, a creep past its bound) on one run's notes, in order"
    )]
    fn the_regularized_lines_are_said_only_when_a_step_was_regularized() {
        use involve_tendon::solver::{
            SOFT_CREEP, SoftBook, SoftFirst, SoftLog, SoftRow, SoftStalled,
        };
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(
            !plain.iter().any(|n| n.contains("regularized")),
            "{plain:?}"
        );
        // the run's own T, 0.01 s: v_t = SOFT_CREEP / T
        let span = sc.scenario.duration;
        run.solver.counters.regularized = 3;
        run.solver.soft_log = SoftLog {
            first: None,
            span,
            rows: vec![],
        };
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 2);
        let g = |v: f64| py_format_g(v, 3);
        assert_eq!(
            notes[3],
            format!(
                "3 steps solved with friction regularized at v_t = {} m/s (at a row's farthest \
                 point: {} m over the run's {} s, each row's v_t that over its lever)",
                g(SOFT_CREEP / span),
                g(SOFT_CREEP),
                g(span)
            )
        );
        assert_eq!(
            notes[4],
            "largest creep under the regularized friction: none (no friction row held below its \
             bound)"
        );
        let row = |name: &str| SoftRow {
            kind: "contact friction",
            element: format!("contact {name:?}"),
            body: "Disc".into(),
            named: Some(("contact", name.into())),
        };
        let book = |name: &str, steps: usize, slip: f64, creep: f64, share: f64| SoftBook {
            row: row(name),
            steps,
            slip,
            creep,
            share,
        };
        // the largest of the rows' creeps, the first of equal ones; a row at its bound alone
        // (slip, no creep) listed with the rest
        run.solver.soft_log.rows = vec![
            book("wall", 1, 0.0, 2e-7, 0.5),
            book("floor", 1, 0.0, 5e-7, 0.6),
            book("lid", 1, 0.0, 5e-7, 0.6),
            book("flank", 1, 3e-5, 0.0, 0.0),
        ];
        run.solver.soft_log.first = Some(SoftFirst {
            t: 0.0042,
            row: Some(row("wall")),
            stalled: Some(SoftStalled {
                kind: "coupling loss",
                element: "coupling \"worm\"".into(),
            }),
        });
        run.solver.counters.regularized = 1;
        run.solver.counters.rescued = 1;
        run.loss_split = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 8, "{notes:#?}");
        assert!(
            notes[3].starts_with("1 step solved by the rescue"),
            "{notes:?}"
        );
        assert!(
            notes[4].starts_with("1 step solved with friction regularized at v_t = "),
            "{notes:?}"
        );
        assert!(
            notes[4].ends_with(
                "; the first at t = 0.0042 s, where the rigid step's worst row was the coupling \
                 loss row of coupling \"worm\""
            ),
            "{notes:?}"
        );
        assert_eq!(
            notes[5],
            format!(
                "largest creep under the regularized friction: 5e-07 m at the farthest point of \
                 the contact friction row of contact \"floor\" (bounded by {} m while a row's load \
                 is within 1/sqrt(2) of its bound)",
                g(SOFT_CREEP)
            )
        );
        assert_eq!(
            notes[6],
            "regularized the contact friction row of contact \"wall\": 1 step, slip at its \
             bound 0 m, creep below it 2e-07 m"
        );
        assert_eq!(
            notes[9],
            "regularized the contact friction row of contact \"flank\": 1 step, slip at its \
             bound 3e-05 m, creep below it 0 m"
        );
        assert!(
            notes[10].starts_with("1 step halved or split with a lossy coupling"),
            "{notes:?}"
        );
        assert!(notes[11].starts_with("wall time"), "{notes:?}");
        // a creep past the bound (0047's control: 0.00092 m against 1e-06 m) is said, with
        // its row's load share while it crept; one within it is not
        run.solver.soft_log.rows[1] = book("floor", 5644, 0.0, 920.0 * SOFT_CREEP, 0.999_999);
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 9, "{notes:#?}");
        assert_eq!(
            notes[6],
            format!(
                "largest creep past its bound: {} m is 920 times {} m, the load of the contact \
                 friction row of contact \"floor\" at up to 0.999999 of its bound while it \
                 crept (the creep grows as s / sqrt(1 - s^2), s the load's share, past the \
                 bound for s over 1/sqrt(2))",
                g(920.0 * SOFT_CREEP),
                g(SOFT_CREEP)
            )
        );
        assert!(
            notes[8].contains("\"floor\": 5644 steps, slip at its bound 0 m"),
            "{notes:?}"
        );
        // a share that six digits round to 1 is said as its distance from the bound
        run.solver.soft_log.rows[1].share = 1.0 - 3e-7;
        let notes = run_notes(&run, &route, 0.0);
        assert!(
            notes[6].contains(" at up to 1 - 3e-07 of its bound while it crept"),
            "{notes:?}"
        );
    }

    /// The coplanar patch's line (rung AI.8, the owner's ruling 3 on its second attempt): said
    /// only when a patch's step was solved again, after the regularized steps' lines and
    /// before the lossy coupling's; its count the two kinds' sum.
    #[test]
    fn the_patch_line_is_said_only_when_a_patch_step_was_solved_again() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("patch")), "{plain:?}");
        run.solver.counters.patch_releases = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert_eq!(
            notes[3],
            "1 solve again of a step with coplanar contacts on one patch: 1 with a member past \
             its face's border held open, 0 with each contact on its own rows"
        );
        run.solver.counters.patch_splits = 2;
        run.solver.counters.regularized = 1;
        run.solver.soft_log.span = sc.scenario.duration;
        run.loss_split = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 4);
        assert!(
            notes[3].starts_with("1 step solved with friction regularized"),
            "{notes:?}"
        );
        assert_eq!(
            notes[5],
            "3 solves again of a step with coplanar contacts on one patch: 1 with a member past \
             its face's border held open, 2 with each contact on its own rows"
        );
        assert!(
            notes[6].starts_with("1 step halved or split with a lossy coupling"),
            "{notes:?}"
        );
    }

    /// The couplings' split-step line (rung U.5): said only when a step
    /// with a lossy coupling was halved or split (`Run::loss_split`, the
    /// steps whose `coupling_loss` was booked at the step's end force),
    /// after the floor's, the split's and the rescue's lines, before the
    /// wall time.
    #[test]
    fn the_coupling_loss_line_is_said_only_when_a_lossy_step_was_split() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("coupling")), "{plain:?}");
        run.loss_split = 2;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert_eq!(
            notes[3],
            "2 steps halved or split with a lossy coupling: its coupling_loss booked at the \
             step's end force over the whole step"
        );
        run.loss_split = 1;
        run.solver.counters.at_floor = 1;
        run.solver.counters.splits = 1;
        run.solver.counters.rescued = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert!(
            notes[5].starts_with("1 step solved by the rescue"),
            "{notes:?}"
        );
        assert!(notes[6].starts_with("1 step halved or split"), "{notes:?}");
        assert!(notes[7].starts_with("wall time"), "{notes:?}");
    }

    /// A self-locking screw (`screw_lock`'s `Hold`: m 2 kg, p 2 mm, mu 0.2
    /// on r 4 mm, so `mu_eff` 0.2 >= tan(lambda) = p / (2 pi r) = 0.0796) at
    /// rest under its weight beside a lid on a torsion spring
    /// (`torsion_lid`'s, its damper off so its moment at a frame is k (q -
    /// q0) alone), over a few frames (rung X.5).
    const SCREWED: &str = r#"{"involve_scene": 10,
     "bodies": [{"name": "Frame", "kind": "fixed"},
                {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
                {"name": "Hold", "kind": "screw", "position": [0, 0, 0.1], "axis": [0, 0, 1],
                 "pitch": 0.002, "hand": "left", "mass": 2,
                 "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 2e-5]]},
                {"name": "Lid", "kind": "hinge", "axis": [0, -1, 0], "mass": 0.1, "com": [0.08, 0, 0],
                 "inertia": [[1e-5, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}],
     "scenario": {"gravity": [0, 0, -9.81], "duration": 0.02, "output_rate": 100},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                             "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                       {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
                 "joints": [{"body": "Hold", "mu": 0.2, "radius": 0.004}],
                 "springs": [{"name": "torsion", "joint": "Lid", "stiffness": 0.2, "rest": 1.2}],
                 "settings": {"step": 0.0005}}}"#;

    /// Rung X.5's arrays: a run with a screw and a joint spring writes
    /// `screw_turn`, `screw_torque`, then `joint_spring_moment` and
    /// `joint_spring_q`, after the fifteen fields (no `spring_force`: the
    /// owner's ruling 8 (a)), named by the meta's last two keys, `screws`
    /// (the body) and `joint_springs` (the spring's name), and no
    /// `springs` key; the plain runs' members are the spring test's above.
    /// The frames carry the laws, each number from the scene's: the turn is
    /// s 2 pi q / p of the travel the `q` column holds (left hand, s = -1);
    /// the held screw's friction holds its weight on the travel, m g, so
    /// its torque is m g over the turn per metre, s m g p / (2 pi), from
    /// the first step on (0 at the lay, before any step); the joint spring's
    /// coordinate is the lid's `q` column to the bit and its moment k (q -
    /// q0), -k q0 = -0.24 N m at the lay.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the laws' symbols as the doc names them (m, p, g, k, w)"
    )]
    fn a_screw_and_a_joint_spring_add_their_arrays_and_nothing_else_does() {
        use involve_scene::json::Json;
        let sc = involve_scene::Scene::parse(SCREWED, None).unwrap();
        sc.validate().unwrap();
        let run = involve_tendon::run(&sc, None, None).unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        let w = write_tendon(std::io::Cursor::new(Vec::new()), &run).unwrap();
        let npy = |ks: &[&str]| -> Vec<String> { ks.iter().map(|k| format!("{k}.npy")).collect() };
        let mut want = npy(&["meta"]);
        want.extend(npy(&FIELDS));
        want.extend(npy(&SCREW_FIELDS));
        want.extend(npy(&JOINT_SPRING_FIELDS));
        assert_eq!(members(&w.into_inner()), want);
        let meta = tendon_meta(&run.solver);
        let Json::Object(kv) = &meta else {
            panic!("an object")
        };
        let keys: Vec<&str> = kv.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys[keys.len() - 2..], ["screws", "joint_springs"]);
        assert!(meta.get("springs").is_none(), "{keys:?}");
        assert_eq!(
            meta.get("screws"),
            Some(&Json::Array(vec![Json::Str("Hold".into())]))
        );
        assert_eq!(
            meta.get("joint_springs"),
            Some(&Json::Array(vec![Json::Str("torsion".into())]))
        );
        let doc = sc.doc();
        let num = |path: &[&str]| -> f64 {
            let mut j = doc;
            for k in path {
                j = match k.parse::<usize>() {
                    Ok(i) => match j {
                        Json::Array(v) => &v[i],
                        _ => panic!("{k}"),
                    },
                    Err(_) => j.get(k).unwrap(),
                };
            }
            j.as_f64().unwrap()
        };
        let (m, p) = (
            num(&["bodies", "2", "mass"]),
            num(&["bodies", "2", "pitch"]),
        );
        let g = -num(&["scenario", "gravity", "2"]);
        let (k, q0) = (
            num(&["tendons", "springs", "0", "stiffness"]),
            num(&["tendons", "springs", "0", "rest"]),
        );
        let turn = -2.0 * std::f64::consts::PI / p;
        let dofs: Vec<String> = run
            .solver
            .model
            .dofs
            .iter()
            .map(|&i| run.solver.model.bodies[i].name.clone())
            .collect();
        assert_eq!(dofs, ["Hold", "Lid"]);
        assert_eq!(run.screws.len(), run.frames.len());
        assert_eq!(run.joint_springs.len(), run.frames.len());
        let hold = m * g / turn;
        for (f, ((ts, sf), jf)) in run
            .frames
            .iter()
            .zip(&run.screws)
            .zip(&run.joint_springs)
            .enumerate()
        {
            assert_eq!((sf.turn.len(), sf.torque.len()), (1, 1));
            assert!(
                (sf.turn[0] - turn * ts.q[0]).abs() <= 1e-12,
                "frame {f}: {sf:?}"
            );
            let want = if f == 0 { 0.0 } else { hold };
            assert!(
                (sf.torque[0] - want).abs() <= 1e-9 * hold.abs(),
                "frame {f}: torque {} against {want}",
                sf.torque[0]
            );
            assert_eq!(jf.q[0].to_bits(), ts.q[1].to_bits(), "frame {f}");
            assert!(
                (jf.moment[0] - k * (ts.q[1] - q0)).abs() <= 1e-12,
                "frame {f}: {jf:?}"
            );
        }
        println!(
            "held: torque {:e} N m against s m g p / (2 pi) {hold:e}; the lid's moment at the lay {}",
            run.screws[1].torque[0], run.joint_springs[0].moment[0]
        );
        assert!((run.joint_springs[0].moment[0] + k * q0).abs() <= 1e-15);
    }

    /// Rung Y.3's arrays: a run with a contact writes `contact_normal` (Y.3's
    /// `contact_force`, renamed at rung Y.6) and `contact_gap` after the
    /// fifteen fields, F x contacts, and rung Y.4's `contact_friction` and
    /// `contact_point`, F x contacts x 3 since rung Y.6 (each frame's
    /// contact's world vector its last axis: the headers' shapes are read
    /// here), named by the meta's last key, `contacts` (each its name).  The
    /// ladder's pin in its slot (`tests/cases/contact_pin_slot`), its
    /// first frames: the pin bears on the slot's forward wall at the pose
    /// (its gap 0, force 0 at the lay), and from the first step it pushes
    /// the follower against its drag, its force positive and its gap held
    /// under a nanometre (a thousandth of `STOP_PAST`: the row holds it to
    /// `GAP_HOLD`, which this crate does not depend on the geometry crate
    /// to read).
    #[test]
    fn a_contact_adds_its_arrays() {
        use involve_scene::json::Json;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/cases/contact_pin_slot/scene.json");
        let sc = involve_scene::Scene::load(&path).unwrap();
        sc.validate().unwrap();
        let run = involve_tendon::run(&sc, Some(0.02), None).unwrap();
        assert!(run.error.is_none(), "{:?}", run.error);
        let w = write_tendon(std::io::Cursor::new(Vec::new()), &run).unwrap();
        let bytes = w.into_inner();
        let npy = |ks: &[&str]| -> Vec<String> { ks.iter().map(|k| format!("{k}.npy")).collect() };
        let mut want = npy(&["meta"]);
        want.extend(npy(&FIELDS));
        want.extend(npy(&CONTACT_FIELDS));
        assert_eq!(members(&bytes), want);
        assert_eq!(
            CONTACT_FIELDS,
            [
                "contact_normal",
                "contact_gap",
                "contact_friction",
                "contact_point"
            ]
        );
        // each array's header shape (the members deflated, as np.savez_compressed's): F x 1 for
        // the two scalars, F x 1 x 3 for the two vectors (one contact)
        let nf = run.frames.len();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut shape = |k: &str| -> String {
            let mut b = Vec::new();
            std::io::Read::read_to_end(&mut zip.by_name(&format!("{k}.npy")).unwrap(), &mut b)
                .unwrap();
            let text = String::from_utf8_lossy(&b);
            let at = text.find("'shape': (").unwrap() + 10;
            text[at..at + text[at..].find(')').unwrap()].to_string()
        };
        let (two, three) = (format!("{nf}, 1"), format!("{nf}, 1, 3"));
        assert_eq!(
            CONTACT_FIELDS.map(&mut shape),
            [two.clone(), two, three.clone(), three]
        );
        let meta = tendon_meta(&run.solver);
        assert_eq!(
            meta.get("contacts"),
            Some(&Json::Array(vec![Json::Str("pin_in_slot".into())]))
        );
        assert_eq!(run.contacts.len(), nf);
        assert!(run.contacts[0].gap[0].abs() <= 1e-9);
        assert!(run.contacts[0].normal[0] == 0.0);
        for f in &run.contacts[1..] {
            assert!(f.normal[0] > 0.0 && f.gap[0].abs() <= 1e-9, "{f:?}");
            assert_eq!((f.friction.len(), f.point.len()), (3, 3), "{f:?}");
        }
    }

    /// Rung AA.3's arrays and the owner's ruling 5 (a): the hang with a
    /// design check's pin on its slide (a radius, no `mu`: the joint as it
    /// was) writes every member the plain hang writes, each to the byte but
    /// the meta, then `reaction_force` and `reaction_moment` (F x 2 x 3, both
    /// bodies); its meta is the plain hang's keys, each value the same, then
    /// `reactions`, the two bodies' names.  So no existing member moves: a
    /// run gains the arrays and the key and nothing else.  The load's
    /// reaction along its slide's axis is its drive and friction, none, to
    /// `newton_tol` after every step (a slide's column is constant, so the
    /// projection identity holds on a coordinate in no chain too: AA.0's
    /// section 3.3); at frame 0, the statics, it is the load's weight and
    /// the cord's laid pull, reversed.
    #[test]
    fn a_pinned_run_adds_its_reactions_and_no_member_moves() {
        use involve_scene::json::Json;
        let pinned_text = HANG.replacen(
            r#""tendons": {"cables""#,
            r#""tendons": {"joints": [{"body": "Load", "pin": {"radius": 0.002}}], "cables""#,
            1,
        );
        assert_ne!(pinned_text, HANG);
        let write = |text: &str| {
            let sc = involve_scene::Scene::parse(text, None).unwrap();
            let run = involve_tendon::run(&sc, None, None).unwrap();
            let w = write_tendon(std::io::Cursor::new(Vec::new()), &run).unwrap();
            (w.into_inner(), run)
        };
        let (plain, plain_run) = write(HANG);
        let (pinned, run) = write(&pinned_text);
        assert!(!plain_run.solver.model.reacting() && run.solver.model.reacting());
        let npy = |ks: &[&str]| -> Vec<String> { ks.iter().map(|k| format!("{k}.npy")).collect() };
        let mut want = members(&plain);
        want.extend(npy(&JOINT_REACTION_FIELDS));
        assert_eq!(members(&pinned), want);
        let read = |bytes: &[u8], k: &str| -> Vec<u8> {
            let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
            let mut b = Vec::new();
            std::io::Read::read_to_end(&mut zip.by_name(&format!("{k}.npy")).unwrap(), &mut b)
                .unwrap();
            b
        };
        for k in FIELDS {
            assert_eq!(read(&plain, k), read(&pinned, k), "{k} moved");
        }
        let (Json::Object(a), Json::Object(b)) =
            (tendon_meta(&plain_run.solver), tendon_meta(&run.solver))
        else {
            panic!("objects")
        };
        assert_eq!(b[..a.len()], a[..]);
        assert_eq!(
            b[a.len()..],
            [(
                "reactions".to_string(),
                Json::Array(vec![Json::Str("Top".into()), Json::Str("Load".into())])
            )]
        );
        let nf = run.frames.len();
        let shape = String::from_utf8_lossy(&read(&pinned, "reaction_force")).into_owned();
        assert!(shape.contains(&format!("'shape': ({nf}, 2, 3)")), "{shape}");
        let md = &run.solver.model;
        let axis = md.bodies[1].frame.axis;
        for (f, fr) in run.joint_reactions.iter().enumerate().skip(1) {
            let along: f64 = (0..3).map(|k| fr.force[3 + k] * axis[k]).sum();
            assert!(along.abs() <= md.newton_tol, "frame {f}: {along}");
        }
        let t0 = run.frames[0].tension[0];
        let w = md.bodies[1].mass * md.g[2];
        // the cord pulls the load up (towards Top, along -axis), its weight pulls it down
        let r0 = &run.joint_reactions[0].force[3..6];
        assert!(
            (r0[2] - (-w - t0)).abs() <= 4.0 * f64::EPSILON * w.abs(),
            "{r0:?}"
        );
    }

    /// A shaft on a cylindrical joint (a turn and a travel along z) and a bob on a ball under
    /// it, hung on a cord, both of more than one coordinate (rung AC.7).
    const JOINTED: &str = r#"{"involve_scene": 15,
     "bodies": [{"name": "Top", "kind": "fixed"},
                {"name": "Shaft", "kind": "cylindrical", "axis": [0, 0, 1], "mass": 0.1,
                 "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 2e-6]]},
                {"name": "Bob", "kind": "ball", "parent": "Shaft", "point": [0, 0, -0.05],
                 "position": [0, 0, -0.05], "mass": 0.05, "com": [0.01, 0, -0.05],
                 "inertia": [[2e-6, 0, 0], [0, 2e-6, 0], [0, 0, 2e-6]]}],
     "scenario": {"gravity": [0, 0, -9.81], "duration": 0.01, "output_rate": 200.0},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                             "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0.1]},
                                       {"type": "end", "body": "Shaft", "point": [0, 0, 0]}]}]}}"#;

    /// Rung AC.7's meta: a run with a body of more than one coordinate writes the arrays a run
    /// of one-coordinate bodies writes (no new array: `q`, `v` and `drive` hold its n columns)
    /// and `meta.coords` right after `dofs`, one `body:coordinate` a column, parallel to
    /// `dofs`, which names the body once a column; a run without one writes no `coords`, so
    /// its meta's keys are as they were.
    #[test]
    fn a_body_of_several_coordinates_names_each_column_and_nothing_else_does() {
        use involve_scene::json::Json;
        let run_of = |sc: &str| {
            let sc = involve_scene::Scene::parse(sc, None).unwrap();
            let run = involve_tendon::run(&sc, None, None).unwrap();
            let w = write_tendon(std::io::Cursor::new(Vec::new()), &run).unwrap();
            (members(&w.into_inner()), run)
        };
        let (plain, run) = run_of(HANG);
        assert!(tendon_meta(&run.solver).get("coords").is_none());
        let (jointed, run) = run_of(JOINTED);
        // no array of its own: the chain's reactions (rung AA.3, 1.17.0, a run with a body on
        // a parent: the ball's on the shaft) after the fifteen, as any chain writes them
        assert_eq!(jointed[..plain.len()], plain[..], "no new array");
        assert_eq!(
            jointed[plain.len()..],
            ["reaction_force.npy", "reaction_moment.npy"]
        );
        let meta = tendon_meta(&run.solver);
        let Json::Object(kv) = &meta else {
            panic!("an object")
        };
        let keys: Vec<&str> = kv.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys[..2], ["dofs", "coords"], "{keys:?}");
        let strs = |k: &str| -> Vec<String> {
            match meta.get(k) {
                Some(Json::Array(v)) => v
                    .iter()
                    .map(|j| j.as_str().unwrap_or_default().to_string())
                    .collect(),
                other => panic!("{k}: {other:?}"),
            }
        };
        // the names come from the joints' own lists, in coordinate order
        let md = &run.solver.model;
        let mut want_dofs = Vec::new();
        let mut want_coords = Vec::new();
        for b in md.bodies.iter().filter(|b| b.dof().is_some()) {
            for c in b.frame.joint.coord_names() {
                want_dofs.push(b.name.clone());
                want_coords.push(format!("{}:{c}", b.name));
            }
        }
        assert_eq!(strs("dofs"), want_dofs);
        assert_eq!(strs("coords"), want_coords);
        assert_eq!(
            strs("coords"),
            ["Shaft:turn", "Shaft:travel", "Bob:rx", "Bob:ry", "Bob:rz"]
        );
        // q, v and drive are F x nq, nq the coordinates' count
        let nq = want_coords.len();
        for f in &run.frames {
            assert_eq!((f.q.len(), f.v.len(), f.drive.len()), (nq, nq, nq));
        }
    }
}
