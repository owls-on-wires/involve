//! Rung AC.5's tests of every element that touches a body, on a joint of more than one
//! coordinate (1.19.0's item 1; AC.0's derivation, section 3, the inventory): for each row of
//! the inventory and each kind (a ball, a cylindrical joint, a universal, a free body) either
//! the element's Jacobian block against its central difference, or its refusal by name where
//! the element cannot attach.
//!
//! **The central difference.** An additive coordinate (a cylindrical's turn and travel, a
//! universal's two angles, a free body's travel, the hinge carrying the ball) is moved by `+-d`;
//! a ball's or a free body's turn by [`Rotation::turned`]`(+-d e_j)`, the left product the step
//! itself takes (AC.0's section 5), so the difference measures the block against the column the
//! step reads, the angular velocity in the parent's frame, and never `d phi`.  A block passes
//! within [`BOUND`] of its largest entry (notes' decision rule 2); the bound is shown to bite
//! by the same difference taken with the turn moved additively (decision rule 3).
//!
//! **The inventory** is [`INVENTORY`], AC.0's rows in AC.0's order with how each holds on each
//! kind, and `docs/model.md` ("Bodies and their joints", its subsection "Every element on a
//! joint of more than one coordinate") prints it as a table:
//! `the_list_is_ac0s_inventory_on_the_model_page` fails where the two differ by a row or a
//! cell, and `every_inventoried_element_has_its_test` holds that each row has its own test,
//! `<row>_on_every_kind`, running that row's check on each kind, so a row is never listed
//! without its test.

#![expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols: k a kind, q a pose, w a scene's parts, b a body, f a force or a measure"
)]

use involve_geom::num::{V3, dot, matvec, norm, scale, sub, transpose};
use involve_geom::pose::{Rotation, quat_mat};

use super::Solver;
use crate::model::Model;

/// A block's worst gap against its central difference, as a share of its largest entry (the
/// notes' decision rule 2): the difference's truncation at `D` is of the order `D^2` = 1e-12 of
/// the scale and its rounding `eps / D` = 2e-10, so 1e-6 leaves both four orders under it and
/// still catches a column a thousandth wrong.
const BOUND: f64 = 1e-6;

/// The central difference's step (rad or m).
const D: f64 = 1e-6;

/// How an element holds on one kind of joint (the page's cell, [`Held::word`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    /// Its block is built from the body's columns (`Kin::each_col` and its kin), held against
    /// its central difference.
    Columns,
    /// It acts on the one coordinate a drive's `on` names, held there.
    Coordinate,
    /// A row of its own on each coordinate it bears on (rung AC.6: the joint's friction), each
    /// row's column that coordinate's.
    Rows,
    /// It cannot attach: refused by name, the refusal held.
    Refused,
}

impl Held {
    /// The page's word for it.
    fn word(self) -> &'static str {
        match self {
            Held::Columns => "its columns",
            Held::Coordinate => "its coordinate",
            Held::Rows => "a row a coordinate",
            Held::Refused => "refused by name",
        }
    }
}

/// The four kinds, in the page's column order.
const KIND_NAMES: [&str; 4] = ["ball", "cylindrical", "universal", "free"];

/// One row of AC.0's inventory: its name as AC.0 wrote it, how it holds on each of
/// [`KIND_NAMES`], and its check (run on one kind, returning what it measured, for the print).
struct Element {
    name: &'static str,
    held: [Held; 4],
    check: fn(usize) -> String,
}

use Held::{Columns as C, Coordinate as O, Refused as R, Rows as W};

/// AC.0's inventory (`.external` rung AC.0's derivation, section 3: "every element that touches a
/// body"), its rows in its order, each with how it holds on a ball, a cylindrical joint, a
/// universal and a free body.  `docs/model.md` prints it ("Bodies and their joints").
const INVENTORY: &[Element] = &[
    Element {
        name: "Cords, open route (length rows G)",
        held: [C, C, C, C],
        check: check_cord,
    },
    Element {
        name: "Cords, closed (belts)",
        held: [C, C, C, C],
        check: check_belt,
    },
    Element {
        name: "Cords' Q",
        held: [C, C, C, C],
        check: check_cords_q,
    },
    Element {
        name: "Springs (point)",
        held: [C, C, C, C],
        check: check_spring,
    },
    Element {
        name: "Joint springs",
        held: [R, R, R, R],
        check: check_joint_spring,
    },
    Element {
        name: "Stops",
        held: [C, C, C, C],
        check: check_stop,
    },
    Element {
        name: "Contacts (normal and the two friction rows)",
        held: [C, C, C, C],
        check: check_contact,
    },
    Element {
        name: "Couplings",
        held: [R, R, R, R],
        check: check_coupling,
    },
    Element {
        name: "Pins and slots (closed loops)",
        held: [R, R, R, R],
        check: check_loop,
    },
    Element {
        name: "Laws between joints",
        held: [R, R, R, R],
        check: check_law,
    },
    Element {
        name: "Laws' friction",
        held: [R, R, R, R],
        check: check_law_friction,
    },
    Element {
        name: "Loads",
        held: [C, C, C, C],
        check: check_load,
    },
    Element {
        name: "Gravity",
        held: [C, C, C, C],
        check: check_gravity,
    },
    Element {
        name: "Twisted segments",
        held: [R, R, R, R],
        check: check_twist,
    },
    Element {
        name: "Runners (sleeves)",
        held: [R, R, R, R],
        check: check_runner,
    },
    Element {
        name: "Joint friction rows",
        held: [W, W, W, R],
        check: check_joint_friction,
    },
    Element {
        name: "Drives: motor",
        held: [R, R, R, R],
        check: check_motor,
    },
    Element {
        name: "Drives: angle and velocity",
        held: [R, O, O, R],
        check: check_angle,
    },
    Element {
        name: "Reactions (1.17.0)",
        held: [C, C, C, C],
        check: check_reaction,
    },
    Element {
        name: "Generalised mass, a body on the world",
        held: [C, C, C, C],
        check: check_own_mass,
    },
    Element {
        name: "Chain inertia (Kane's force and the mass matrix)",
        held: [C, C, C, C],
        check: check_chain_inertia,
    },
    Element {
        name: "Momenta and kinetic energy",
        held: [C, C, C, C],
        check: check_momenta,
    },
    Element {
        name: "Outputs (q, v)",
        held: [C, C, C, C],
        check: check_outputs,
    },
];

// ---- the scenes -------------------------------------------------------------------------

/// The body under test, `B`, of each kind (the order of [`KIND_NAMES`]), off the world's axes,
/// with a com off its joint, an inertia of three moments and a face `pad` (a stop's and a
/// contact's).  The ball is carried by a hinge `Arm`, so its columns are its parent's carried
/// axes and the hinge's column sits in its rows.
const KIND_BODIES: [&str; 4] = [
    r#"{"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "position": [0, 0, 0.3], "mass": 0.05,
        "com": [0.05, 0, 0], "inertia": [[1e-5, 0, 0], [0, 2e-5, 0], [0, 0, 3e-5]]},
       {"name": "B", "kind": "ball", "parent": "Arm", "point": [0.1, 0, 0.3],
        "position": POS, "quaternion": QUAT,
        "mass": 0.02, "com": [0, 0.01, -0.05], "inertia": [[2e-6, 0, 0], [0, 3e-6, 0], [0, 0, 4e-6]],
        "guides": [PAD]}"#,
    r#"{"name": "B", "kind": "cylindrical", "axis": [0.6, 0.8, 0], "position": POS,
        "quaternion": QUAT,
        "mass": 0.03, "com": [0.01, 0, 0.02], "inertia": [[3e-6, 0, 0], [0, 2e-6, 0], [0, 0, 1e-6]],
        "guides": [PAD]}"#,
    r#"{"name": "B", "kind": "universal", "point": [0, 0.3, 0], "position": POS,
        "axis_a": [0, 0.6, 0.8], "axis_b": [1, 0, 0], "quaternion": QUAT, "mass": 0.02, "com": [0, 0.01, 0.005],
        "inertia": [[1e-6, 0, 0], [0, 1.5e-6, 0], [0, 0, 2e-6]], "guides": [PAD]}"#,
    r#"{"name": "B", "kind": "free", "position": POS, "quaternion": QUAT,
        "mass": 0.12, "com": [0.02, 0, 0], "inertia": [[1e-5, 0, 0], [0, 2e-5, 0], [0, 0, 3e-5]],
        "guides": [PAD]}"#,
];

/// `B`'s position on each kind (world, m).
const POSITIONS: [V3; 4] = [
    [0.12, 0.01, 0.28],
    [0.0, -0.3, 0.0],
    [0.01, 0.3, 0.02],
    [0.3, 0.0, 0.0],
];

/// `Wheel`'s position (world, m).
const WHEEL: V3 = [0.0, 0.6, 0.0];

/// `B`'s scene quaternion on each kind (x, y, z, w): turned off the world's axes but the
/// cylindrical's.
const QUATS: [[f64; 4]; 4] = [
    [0.1, 0.2, 0.3, 0.927_361_849_549_570_3],
    [0.0, 0.0, 0.0, 1.0],
    [0.0, 0.0, 0.258_819_045_102_520_74, 0.965_925_826_289_068_3],
    [0.5, 0.5, 0.5, 0.5],
];

/// `B`'s face `pad`, off its origin, facing straight down in the world at the scene's pose (its
/// normal and its `u` the world's -z and x carried into the body's frame by `R0^T`), so it faces
/// `Frame`'s `seat` as a stop's faces must.
fn pad(k: usize) -> String {
    let rt = transpose(&quat_mat(QUATS[k]));
    let (n, u) = (matvec(&rt, [0.0, 0.0, -1.0]), matvec(&rt, [1.0, 0.0, 0.0]));
    format!(
        r#"{{"kind": "face", "name": "pad", "point": [0.01, 0.02, -0.03],
        "normal": [{}, {}, {}], "u": [{}, {}, {}], "u0": -0.01, "u1": 0.01, "v0": -0.01,
        "v1": 0.01}}"#,
        n[0], n[1], n[2], u[0], u[1], u[2]
    )
}

/// The parts of a scene around `B` that an element adds (each a JSON list's inside, or a
/// field; `tendons` the elements' lists and `scenario` the `stops`, `contacts` or `loads`, both
/// at the scene's top level since version 19, rung AN.6).
#[derive(Default)]
struct With {
    cables: Option<String>,
    springs: String,
    tendons: String,
    scenario: String,
    drives: String,
    gravity: Option<&'static str>,
}

/// The slack tie a tendon scene with no cord of its own holds (it pulls nothing).
const TIE: &str = r#"{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.9]},
              {"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}]}"#;

/// The scene of kind k's `B` with `w`: a fixed `Frame` (its face `seat` below every body, its
/// cylinder `sleeve`), a fixed `Anchor`, and a hinge `Wheel` (a coupling's and a law's other
/// body), with no gravity unless `w` gives one.
fn scene(k: usize, w: &With) -> String {
    let q = QUATS[k];
    let body = KIND_BODIES[k]
        .replace("PAD", &pad(k))
        .replace("QUAT", &format!("[{}, {}, {}, {}]", q[0], q[1], q[2], q[3]))
        .replace("POS", &vec3(POSITIONS[k]));
    format!(
        r#"{{"involve_scene": 19, "mesh_deflection": 1e-6,
         "bodies": [{{"name": "Frame", "kind": "fixed", "guides": [
                       {{"kind": "face", "name": "seat", "point": [0, 0, -0.5], "normal": [0, 0, 1],
                         "u": [1, 0, 0], "u0": -1, "u1": 1, "v0": -1, "v1": 1}},
                       {{"kind": "cylinder", "name": "sleeve", "point": [0, 0, 0], "axis": [0, 0, 1],
                         "radius": 0.01, "z0": 0, "z1": 0.5}}]}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {{"name": "Wheel", "kind": "hinge", "axis": [0, 0, 1], "position": {wheel},
                      "mass": 0.1, "com": [0.01, 0, 0],
                      "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
                    {body}],
         "drives": [{drives}],
         "scenario": {{"gravity": {gravity}, "duration": 0.02, "output_rate": 1000}}{scenario},
         "cords": [{cables}], "springs": [{springs}]{tendons},
         "solver": {{"step": 0.001}}}}"#,
        drives = w.drives,
        wheel = vec3(WHEEL),
        gravity = w.gravity.unwrap_or("[0, 0, 0]"),
        scenario = w.scenario,
        cables = w.cables.as_deref().unwrap_or(TIE),
        springs = w.springs,
        tendons = w.tendons,
    )
}

/// A vector as the scene writes it.
fn vec3(v: V3) -> String {
    format!("[{}, {}, {}]", v[0], v[1], v[2])
}

/// The solver of a scene, or the words that refused it (the reader's, the validator's or the
/// model's).
fn built(text: &str) -> Result<Solver, String> {
    let sc = involve_scene::Scene::parse(text, None).map_err(|e| e.to_string())?;
    sc.validate().map_err(|e| e.to_string())?;
    let md = Model::new(&sc, None).map_err(|e| e.to_string())?;
    Solver::new(md).map_err(|e| e.to_string())
}

/// [`built`], which must build.
fn solver(k: usize, w: &With) -> Solver {
    built(&scene(k, w)).unwrap_or_else(|e| panic!("{}: {e}", KIND_NAMES[k]))
}

/// The refusal of kind k's scene with `w`, which must name each of `words`.
fn refused(k: usize, w: &With, words: &[&str]) -> String {
    let Err(msg) = built(&scene(k, w)) else {
        panic!("{}: built", KIND_NAMES[k])
    };
    for word in words {
        assert!(
            msg.contains(word),
            "{}: the refusal does not name {word:?}: {msg}",
            KIND_NAMES[k]
        );
    }
    msg
}

// ---- the central difference -------------------------------------------------------------

/// How a turn coordinate is moved: as the step moves it (a left product), or added to (the
/// decision rule's other arm, to show the bound bites).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Move {
    Turned,
    Added,
}

/// q with coordinate i moved by d: a ball's or a free body's turn by `turned(d e_j)`, every
/// other coordinate by `+ d`.
fn moved(md: &Model, q: &[f64], i: usize, d: f64, how: Move) -> Vec<f64> {
    let mut out = q.to_vec();
    if how == Move::Turned {
        for b in &md.bodies {
            if let Some(r) = b.frame.turn_coords()
                && r.contains(&i)
            {
                let mut e = [0.0; 3];
                e[i - r.start] = d;
                let rot = Rotation {
                    phi: [q[r.start], q[r.start + 1], q[r.start + 2]],
                };
                out[r].copy_from_slice(&rot.turned(e).phi);
                return out;
            }
        }
    }
    out[i] += d;
    out
}

/// The central difference of f at q along coordinate i.
fn diff(md: &Model, q: &[f64], i: usize, how: Move, f: &dyn Fn(&[f64]) -> f64) -> f64 {
    (f(&moved(md, q, i, D, how)) - f(&moved(md, q, i, -D, how))) / (2.0 * D)
}

/// The worst gap between `block` (one entry a coordinate) and f's central difference over
/// every coordinate, as a share of the block's largest entry, with where it is.
fn gap_of(
    md: &Model,
    q: &[f64],
    block: &[f64],
    how: Move,
    f: &dyn Fn(&[f64]) -> f64,
) -> (f64, String) {
    let big = block.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    assert!(big > 0.0, "a block of zeros tests nothing");
    let mut worst = (0.0, String::new());
    for (i, &b) in block.iter().enumerate() {
        let cd = diff(md, q, i, how, f);
        let g = (b - cd).abs() / big;
        if g >= worst.0 {
            worst = (g, format!("column {i}: {b:e} against {cd:e}"));
        }
    }
    worst
}

/// The pose every block is read at: each coordinate off zero, a turn's by up to 0.3 rad.
fn pose(md: &Model) -> Vec<f64> {
    (0..md.nq())
        .map(|i| {
            #[expect(clippy::cast_precision_loss, reason = "an index under 16")]
            let x = 0.1 * ((i % 3) as f64 + 1.0);
            if i % 2 == 0 { x } else { -x }
        })
        .collect()
}

/// The coordinates of `B` (the body under test).
fn coords_of_b(md: &Model) -> std::ops::Range<usize> {
    md.bodies
        .iter()
        .find(|b| b.name == "B")
        .map(|b| b.frame.coords.clone())
        .unwrap_or_default()
}

/// Holds a gap under [`BOUND`], and says it.
fn held(kind: usize, what: &str, (gap, at): (f64, String)) -> String {
    assert!(
        gap <= BOUND,
        "{} {what}: the worst gap {gap:e} of the largest entry, {at}",
        KIND_NAMES[kind]
    );
    format!("{what} {gap:.1e}")
}

/// The cords' and springs' generalised force and their energy at q, the step's evaluation with
/// no damper (`first`), the others' states the solver's.
fn force_and_energy(sol: &mut Solver, q: &[f64]) -> (Vec<f64>, f64) {
    let (v, s, lam, ff, rz) = (
        sol.v.clone(),
        sol.s.clone(),
        sol.lam.clone(),
        sol.ff.clone(),
        sol.rz.clone(),
    );
    let h = sol.model.h;
    let ev = sol
        .evaluate(q, &v, &s, &lam, &ff, &rz, h, 0.0, None, true)
        .unwrap();
    (ev.qc, ev.u)
}

/// A conservative element's block: its generalised force at the pose against the central
/// difference of its energy, `Q = -dU/dq` (the block times the element's force).
fn energy_block(kind: usize, w: &With, what: &str) -> String {
    let mut sol = solver(kind, w);
    let q = pose(&sol.model);
    let (qc, u0) = force_and_energy(&mut sol, &q);
    assert!(u0 > 0.0, "{what}: no energy stored at the pose");
    let neg: Vec<f64> = qc.iter().map(|x| -x).collect();
    let cell = std::cell::RefCell::new(sol);
    let md = cell.borrow().model.clone();
    held(
        kind,
        what,
        gap_of(&md, &q, &neg, Move::Turned, &|x| {
            force_and_energy(&mut cell.borrow_mut(), x).1
        }),
    )
}

// ---- the checks, one a row --------------------------------------------------------------

/// A taut cord from a point of `Frame` to `B`'s face point.
fn cord() -> With {
    With {
        cables: Some(
            r#"{"name": "cord", "EA": 50, "diameter": 0.001, "pretension": 40,
               "nodes": [{"type": "end", "body": "Frame", "point": [0, -1, 0]},
                         {"type": "end", "body": "B", "point": [0.01, 0.02, -0.03]}]}"#
                .into(),
        ),
        ..With::default()
    }
}

/// Cords, open route: the length rows G through `Kin::each_vel` (AC.0's "yes"), held through
/// the cord's energy (`-T G = -dU/dq`).
fn check_cord(k: usize) -> String {
    energy_block(k, &cord(), "the open cord's G")
}

/// Cords, closed: a belt laid round three points, one on `B`.
fn check_belt(k: usize) -> String {
    let w = With {
        cables: Some(
            r#"{"name": "belt", "EA": 50, "diameter": 0.001, "pretension": 40, "closed": true,
               "nodes": [{"type": "via", "body": "Anchor", "point": [0, 0, 0.1]},
                         {"type": "via", "body": "Frame", "point": [0.2, 0.1, 0.4]},
                         {"type": "via", "body": "B", "point": [0.01, 0.02, -0.03]}]}"#
                .into(),
        ),
        ..With::default()
    };
    energy_block(k, &w, "the closed cord's G")
}

/// Cords' Q: `qc[a] += -s_p + s_n` from G, coordinate level (AC.0's row): a cord from `Anchor`
/// over a via on `B` to `Frame`, so both its segments pull on `B` and their rows sum on its
/// coordinates, held against the cord's energy.
fn check_cords_q(k: usize) -> String {
    let w = With {
        cables: Some(
            r#"{"name": "cord", "EA": 50, "diameter": 0.001, "pretension": 40,
               "nodes": [{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]},
                         {"type": "via", "body": "B", "point": [0.01, 0.02, -0.03]},
                         {"type": "end", "body": "Frame", "point": [0.2, 0.1, -0.4]}]}"#
                .into(),
        ),
        ..With::default()
    };
    energy_block(k, &w, "the cord's Q over a via")
}

/// A spring from `B`'s face point to a world point, at a preload.
fn spring() -> With {
    With {
        springs: r#"{"name": "s", "body_a": "B", "point_a": [0.01, 0.02, -0.03],
            "point_b": [0.25, 0.05, 0.1], "stiffness": 100, "preload": 3}"#
            .into(),
        ..With::default()
    }
}

/// Springs (point): `kin.each_vel` on both ends (AC.0's "yes").
fn check_spring(k: usize) -> String {
    energy_block(k, &spring(), "the spring's row")
}

/// Joint springs: the reader's refusal (one joint coordinate).
fn check_joint_spring(k: usize) -> String {
    let w = With {
        springs: r#"{"name": "js", "joint": "B", "stiffness": 1, "rest": 0}"#.into(),
        ..With::default()
    };
    refused(
        k,
        &w,
        &[
            // the scene crate's refusal, in version 19's layout (rung AN.6)
            "springs[0](js).joint",
            "one joint coordinate",
            KIND_NAMES[k],
        ],
    )
}

/// Stops: `stop_gap`'s row against its gap's difference, `Frame`'s seat under `B`'s pad.
fn check_stop(k: usize) -> String {
    let w = With {
        scenario: r#", "stops": [{"body_a": "Frame", "face_a": "seat", "body_b": "B",
            "face_b": "pad"}]"#
            .into(),
        ..With::default()
    };
    let sol = solver(k, &w);
    let md = &sol.model;
    let q = pose(md);
    let (g, jg) = sol.stop_gap(0, &md.tree.at(&q));
    assert!(g > 0.0, "the stop open at the pose");
    held(
        k,
        "the stop's row",
        gap_of(md, &q, &jg, Move::Turned, &|x| {
            sol.stop_gap(0, &md.tree.at(x)).0
        }),
    )
}

/// Contacts: `B`'s pad's point on `Frame`'s seat (a point on a face): the normal row against
/// the gap's difference, and each friction row against the difference of the drawn point's
/// travel along its direction, the point carried with `B` (Danskin's, Y.0's section 5).
fn check_contact(k: usize) -> String {
    let w = With {
        scenario: r#", "contacts": [{"name": "c", "body_a": "B", "guide_a": "pad",
            "body_b": "Frame", "guide_b": "seat", "mu": 0.2}]"#
            .into(),
        ..With::default()
    };
    let sol = solver(k, &w);
    let md = &sol.model;
    let q = pose(md);
    let joints = md.tree.at(&q);
    let c = &sol.found(&joints)[0];
    let normal = gap_of(md, &q, &c.j, Move::Turned, &|x| {
        sol.found(&md.tree.at(x))[0].gap.g
    });
    let b = md.contacts[0].a;
    let local = {
        let p = &joints.poses[b];
        matvec(&transpose(&p.r), sub(c.gap.p, p.p))
    };
    let (t, jt) = (c.t, c.jt.clone());
    let mut out = vec![held(k, "the contact's normal row", normal)];
    for (j, (tj, row)) in t.iter().zip(&jt).enumerate() {
        let tj = *tj;
        let f = |x: &[f64]| dot(tj, md.tree.at(x).poses[b].point(local));
        out.push(held(
            k,
            &format!("its friction row {j}"),
            gap_of(md, &q, row, Move::Turned, &f),
        ));
    }
    out.join(", ")
}

/// Couplings: the reader's refusal (one joint coordinate), `B` coupled to `Wheel`.
fn check_coupling(k: usize) -> String {
    let w = With {
        tendons: r#", "couplings": [{"name": "mesh", "body_a": "Wheel", "body_b": "B",
            "ratio": 1}]"#
            .into(),
        ..With::default()
    };
    // the scene crate's refusal, in version 19's layout (rung AN.6)
    refused(k, &w, &["couplings[0](mesh)", KIND_NAMES[k]])
}

/// Pins and slots: `loops::planar`'s refusal (a spatial loop), a pin and a slot between `B`
/// and `Wheel`.
fn check_loop(k: usize) -> String {
    // closed at the scene's pose: `B`'s origin, which is `Wheel`'s point at B's place less its
    // own (Wheel is not turned)
    let at = vec3(sub(POSITIONS[k], WHEEL));
    let pin = With {
        tendons: format!(
            r#", "pins": [{{"name": "p", "body_a": "B", "point_a": [0, 0, 0],
            "body_b": "Wheel", "point_b": {at}, "axis": [0, 0, 1]}}]"#
        ),
        ..With::default()
    };
    let slot = With {
        tendons: format!(
            r#", "slots": [{{"name": "sl", "body_a": "B", "point_a": [0, 0, 0],
            "body_b": "Wheel", "line_point": {at}, "line_dir": [1, 0, 0],
            "axis": [0, 0, 1]}}]"#
        ),
        ..With::default()
    };
    let what = format!("{} joint", KIND_NAMES[k]);
    let a = refused(k, &pin, &["tendons.pins[0](p)", "a spatial joint", &what]);
    let b = refused(
        k,
        &slot,
        &["tendons.slots[0](sl)", "a spatial joint", &what],
    );
    format!("{a} / {b}")
}

/// A law from `Wheel` to `B`, with `extra` fields.
fn law(extra: &str) -> With {
    With {
        tendons: format!(
            r#", "laws": [{{"name": "cam", "body_a": "Wheel", "body_b": "B", "sense": ">=",
            "profile": [[0, 0], [1, 0.01]]{extra}}}]"#
        ),
        ..With::default()
    }
}

/// Laws between joints: the reader's refusal (the coupling's rule).
fn check_law(k: usize) -> String {
    // the scene crate's refusal, in version 19's layout (rung AN.6)
    refused(k, &law(""), &["laws[0](cam)", KIND_NAMES[k]])
}

/// Laws' friction: a law with its point and mu, refused at the law as [`check_law`]'s.
fn check_law_friction(k: usize) -> String {
    refused(
        k,
        &law(r#", "point": [0, 0, 0], "mu": 0.2"#),
        &["laws[0](cam)", KIND_NAMES[k]],
    )
}

/// Loads: `B` pushed at its face point by a constant force; its generalised force `J^T F`
/// against the central difference of `F . x(q)`.
fn check_load(k: usize) -> String {
    let f: V3 = [1.0, 2.0, -3.0];
    let w = With {
        scenario: r#", "loads": [{"body": "B", "point": [0.01, 0.02, -0.03],
            "force": [[0, 1, 2, -3], [1, 1, 2, -3]]}]"#
            .into(),
        ..With::default()
    };
    let sol = solver(k, &w);
    let md = &sol.model;
    let q = pose(md);
    let v = vec![0.0; md.nq()];
    let (qe, ..) = sol.q_ext(&q, &v, 0.0, &md.tree.at(&q));
    let b = md.loads[0].body;
    let x0 = md.loads[0].point;
    held(
        k,
        "the load's row",
        gap_of(md, &q, &qe, Move::Turned, &|x| {
            dot(f, md.tree.at(x).poses[b].point(x0))
        }),
    )
}

/// Gravity: every moving body's weight at its centre of mass through `kin.each_col`, against
/// the difference of `sum m g . c(q)`.
fn check_gravity(k: usize) -> String {
    let w = With {
        gravity: Some("[0.3, -1.2, -9.81]"),
        ..With::default()
    };
    let sol = solver(k, &w);
    let md = &sol.model;
    let q = pose(md);
    let v = vec![0.0; md.nq()];
    let (qe, ..) = sol.q_ext(&q, &v, 0.0, &md.tree.at(&q));
    held(
        k,
        "gravity's row",
        gap_of(md, &q, &qe, Move::Turned, &|x| {
            let j = md.tree.at(x);
            md.bodies
                .iter()
                .map(|b| b.mass * dot(md.g, j.poses[b.i].point(b.com)))
                .sum()
        }),
    )
}

/// Twisted segments: the model's refusal (a hinge's turn by construction).
fn check_twist(k: usize) -> String {
    let w = With {
        cables: Some(
            r#"{"name": "cord", "EA": 500, "diameter": 0.001, "slack": 0.02,
               "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0],
                          "twist": {"radius": 0.002, "axis": [0, 0, -1], "point": [0, 0, 0],
                                    "turns": 1}},
                         {"type": "end", "body": "B", "point": [0.01, 0.02, -0.03]}]}"#
                .into(),
        ),
        ..With::default()
    };
    refused(
        k,
        &w,
        &[
            "expected a twisted segment or a sleeve on bodies of one coordinate",
            &format!("on or under B, a {} joint", KIND_NAMES[k]),
        ],
    )
}

/// Runners: a sleeve on `Frame`'s cylinder whose end is on `B`, refused as a twisted segment.
fn check_runner(k: usize) -> String {
    let w = With {
        cables: Some(
            r#"{"name": "cord", "EA": 500, "diameter": 0.0004, "pretension": 5,
               "nodes": [{"type": "end", "body": "Frame", "point": [0.01, 0, 0],
                          "twist": {"radius": 0.01, "axis": [0, 0, 1], "point": [0, 0, 0],
                                    "turns": 1}},
                         {"type": "runner", "body": "Frame", "guide": "sleeve",
                          "point": [0.01, 0, 0.1], "twist": {"turns": 1}},
                         {"type": "end", "body": "B", "point": [0.01, 0.02, -0.03]}]}"#
                .into(),
        ),
        ..With::default()
    };
    refused(
        k,
        &w,
        &[
            "expected a twisted segment or a sleeve on bodies of one coordinate",
            &format!("on or under B, a {} joint", KIND_NAMES[k]),
        ],
    )
}

/// Joint friction rows (rung AC.6, `model::multi_fric`; AC.4 refused them): a row on each of a
/// ball's three coordinates and a universal's two, a cylindrical's turn (a hinge's row) and
/// travel (a slide's), each row's column its coordinate's alone (a unit entry, the joint's
/// rate relative to its parent), each reading its joint's reaction; a free body's refused by
/// name (no joint).
fn check_joint_friction(k: usize) -> String {
    let w = With {
        tendons: r#", "joints": [{"body": "B", "mu": 0.2, "pin_radius": 0.004}]"#.into(),
        ..With::default()
    };
    if k == 3 {
        // its mu alone: the reader refuses a pin_radius on a free body first
        let w = With {
            tendons: r#", "joints": [{"body": "B", "mu": 0.2}]"#.into(),
            ..With::default()
        };
        return refused(
            k,
            &w,
            &[
                "tendons.joints[0](B).mu",
                "expected no friction on a free body (it has no joint: its 6 coordinates",
            ],
        );
    }
    // one step from the scene's pose: its committed evaluation's rows
    let mut sol = solver(k, &w);
    sol.step(1e-3, 1e-3, 0).unwrap();
    let md = &sol.model;
    let coords = coords_of_b(md);
    let b = md.bodies.iter().find(|b| b.name == "B").unwrap();
    let cols: Vec<usize> = md.fric.iter().map(|fr| fr.col(b)).collect();
    assert_eq!(
        cols,
        coords.clone().collect::<Vec<_>>(),
        "{}: a row a coordinate",
        KIND_NAMES[k]
    );
    assert!(
        md.fric
            .iter()
            .all(|fr| fr.reacts && fr.body == b.i && fr.parent.is_none()),
        "{}: each row reads its joint's reaction",
        KIND_NAMES[k]
    );
    let ev = &sol.last;
    let nq = md.nq();
    for (i, &c) in cols.iter().enumerate() {
        for a in 0..nq {
            let want = if a == c { 1.0 } else { 0.0 };
            assert!(
                ev.jf[i * nq + a].to_bits() == f64::to_bits(want),
                "{}: row {i} column {a}: {}",
                KIND_NAMES[k],
                ev.jf[i * nq + a]
            );
        }
    }
    format!("rows on columns {cols:?}, each a unit on its own")
}

/// The coordinates a drive may name on kind k (none on a ball or a free body).
fn drivable(k: usize) -> &'static [&'static str] {
    match k {
        1 => &["turn", "travel"],
        2 => &["a", "b"],
        _ => &[],
    }
}

/// A drive of `kind` on `B`'s coordinate `on`, with `fields`.
fn drive(kind: &str, on: &str, fields: &str) -> With {
    let on = if on.is_empty() {
        String::new()
    } else {
        format!(r#", "on": "{on}""#)
    };
    With {
        drives: format!(r#"{{"body": "B", "type": "{kind}"{on}, {fields}}}"#),
        ..With::default()
    }
}

/// The motor's fields.
const MOTOR: &str = r#""stall_torque": 0.02, "noload_speed": 20, "duty": [[0, 1], [1, 1]]"#;

/// Drives, motor: refused by name on every kind, at its type on a ball or a free body (the
/// reader's: neither takes a drive) and on a cylindrical's or a universal's coordinate by the
/// model (rung AC.5: a motor's torque, current and outputs are a body's one turn's).
fn check_motor(k: usize) -> String {
    let names = drivable(k);
    if names.is_empty() {
        return refused(
            k,
            &drive("motor", "", MOTOR),
            &["drives[0](B).type", KIND_NAMES[k], "neither takes a drive"],
        );
    }
    names
        .iter()
        .map(|on| {
            refused(
                k,
                &drive("motor", on, MOTOR),
                &[
                    "drives[0](B).type: expected a motor on a hinge, a driven hinge or a screw",
                    &format!("found it on {on:?} of B, a {} joint", KIND_NAMES[k]),
                    "; adjust: drive B's coordinate with an `angle` or a `velocity`",
                ],
            )
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

/// Drives, angle and velocity: on a cylindrical's or a universal's coordinate the coordinate
/// given by its table (or its rate by a velocity) and the others free; on a ball or a free body
/// the reader's refusal at its type.
fn check_angle(k: usize) -> String {
    let names = drivable(k);
    let angle = r#""angle": [[0, 0], [0.02, 0.01]]"#;
    if names.is_empty() {
        let a = refused(
            k,
            &drive("angle", "", angle),
            &["drives[0](B).type", KIND_NAMES[k], "neither takes a drive"],
        );
        let v = refused(
            k,
            &drive("velocity", "", r#""velocity": 0.5"#),
            &["drives[0](B).type", KIND_NAMES[k], "neither takes a drive"],
        );
        return format!("{a} / {v}");
    }
    let mut out = Vec::new();
    for (j, on) in names.iter().enumerate() {
        for (kind, fields, rate) in [
            ("angle", angle, 0.01 / 0.02),
            ("velocity", r#""velocity": 0.5"#, 0.5),
        ] {
            let mut sol = solver(k, &drive(kind, on, fields));
            let i = coords_of_b(&sol.model).start + j;
            let given: Vec<usize> = (0..sol.model.nq())
                .filter(|&a| sol.model.pres[a].is_some())
                .collect();
            assert_eq!(
                given,
                vec![i],
                "{}: the {kind} on {on} alone",
                KIND_NAMES[k]
            );
            sol.advance(0.01).unwrap();
            let want = rate * sol.t;
            let g = (sol.q[i] - want).abs() / want;
            out.push(held(
                k,
                &format!("the {kind} on {on}"),
                (g, format!("{} against {want}", sol.q[i])),
            ));
        }
    }
    out.join(", ")
}

/// Reactions: after the steps of a run under gravity and the cord, the reaction on `B` (the
/// force at its frame's origin and the moment about it) along each of its columns, `col_k(o) .
/// f + spin_k . n`, is its row's residual (`inertial - Q`; no drive, no friction): the
/// projection identity (AA.0's section 3.3) with every column of the joint.
fn check_reaction(k: usize) -> String {
    let mut w = cord();
    w.gravity = Some("[0, 0, -9.81]");
    let mut sol = solver(k, &w);
    assert!(
        sol.model.reacting(),
        "a joint of more than one coordinate reacts"
    );
    sol.advance(0.005).unwrap();
    let md = &sol.model;
    let ev = &sol.last;
    let kin = md.tree.kin(&ev.joints);
    let b = md.bodies.iter().find(|b| b.name == "B").unwrap();
    let o = ev.joints.poses[b.i].p;
    let (f, n) = (sol.reaction_force[b.i], sol.reaction_moment[b.i]);
    let size = norm(f) + norm(n);
    assert!(size > 0.0, "the reaction is not zero");
    let mut worst = (0.0_f64, String::new());
    for (j, i) in b.frame.coords.clone().enumerate() {
        let along = dot(kin.coord_col(b.i, j, o), f) + dot(kin.coord_spin(b.i, j), n);
        let r = ev.inertial[i] - ev.qtot[i];
        let row = 1.0 + ev.inertial[i].abs() + ev.qtot[i].abs();
        let g = (along - r).abs() / row;
        if g >= worst.0 {
            worst = (
                g,
                format!("coordinate {j}: {along:e} against the residual {r:e}"),
            );
        }
    }
    held(k, "the reaction along its columns", worst)
}

/// Generalised mass: each coordinate's own scale `Model::m` (`mass |col_k(c)|^2 + spin_k . Iw
/// spin_k` at the scene's pose) against the kinetic energy's second difference in its rate, the
/// mass matrix's diagonal.
fn check_own_mass(k: usize) -> String {
    let mut sol = solver(k, &With::default());
    let joints = sol.last.joints.clone();
    let range = coords_of_b(&sol.model);
    let mut worst = (0.0_f64, String::new());
    for i in range {
        let m = sol.model.m[i];
        let mut ke = |vi: f64| {
            sol.v.iter_mut().for_each(|x| *x = 0.0);
            sol.v[i] = vi;
            sol.kinetic_at(&joints)
        };
        let second = (ke(1e-3) - 2.0 * ke(0.0) + ke(-1e-3)) / 1e-6;
        let g = (m - second).abs() / m;
        if g >= worst.0 {
            worst = (g, format!("coordinate {i}: {m:e} against {second:e}"));
        }
    }
    held(k, "the own mass", worst)
}

/// Chain inertia: at rest the momentum rows' Jacobian in the rates is the mass matrix over h,
/// against the rows' central difference (AC.4's test, kind by kind).
fn check_chain_inertia(k: usize) -> String {
    let mut sol = solver(k, &With::default());
    let nq = sol.model.nq();
    let h = 1e-3;
    let c = super::multi_tests::ctx(&sol, h);
    let all: Vec<usize> = (0..nq).collect();
    let rows: Vec<usize> = coords_of_b(&sol.model).collect();
    let x = vec![0.0; nq];
    let (g, at) = super::multi_tests::worst_gap(&mut sol, &x, &c, &rows, &all);
    held(k, "the mass matrix's rows", (g, at))
}

/// Momenta and kinetic energy: at the pose and some rates, each coordinate's generalised
/// momentum from `momenta` (`col_k(c) . p + spin_k . L` over the bodies it moves) against the
/// kinetic energy's difference in its rate (`dT/dv = M v`).
fn check_momenta(k: usize) -> String {
    let mut sol = solver(k, &With::default());
    let nq = sol.model.nq();
    let q = pose(&sol.model);
    let joints = sol.model.tree.at(&q);
    let v: Vec<f64> = q.iter().map(|x| 10.0 * x).collect();
    let mo = sol.momenta(&joints, &v);
    let kin = sol.model.tree.kin(&joints);
    let mut p = vec![0.0; nq];
    for b in &sol.model.bodies {
        let c = joints.poses[b.i].point(b.com);
        kin.each_col(b.i, c, &mut |i, col| p[i] += dot(col, mo[b.i].p));
        for &a in sol.model.tree.chain(b.i) {
            let fr = &sol.model.bodies[a].frame;
            for (j, i) in fr.coords.clone().enumerate() {
                p[i] += dot(kin.coord_spin(a, j), mo[b.i].l);
            }
        }
    }
    // a coordinate in no chain (`Wheel`): its own mass times its rate, as `kinetic_at` has it
    for i in 0..nq {
        if !sol.model.coupled[i] {
            p[i] = sol.model.m[i] * v[i];
        }
    }
    let big = p.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    let mut worst = (0.0_f64, String::new());
    for i in 0..nq {
        let mut ke = |vi: f64| {
            sol.v.clone_from(&v);
            sol.v[i] = vi;
            sol.kinetic_at(&joints)
        };
        let cd = (ke(v[i] + D) - ke(v[i] - D)) / (2.0 * D);
        let g = (p[i] - cd).abs() / big;
        if g >= worst.0 {
            worst = (g, format!("coordinate {i}: {:e} against {cd:e}", p[i]));
        }
    }
    held(k, "the momenta", worst)
}

/// Outputs: the trajectory's frame at a pose and rates: `B`'s orientation the pose's rotation,
/// and its centre of mass's velocity and its angular velocity against the difference of its
/// place and its turn as the coordinates move along the rates (a turn by `turned(e w)`).
fn check_outputs(k: usize) -> String {
    let mut sol = solver(k, &With::default());
    let md = sol.model.clone();
    let q = pose(&md);
    let v: Vec<f64> = q.iter().map(|x| 10.0 * x).collect();
    sol.q.clone_from(&q);
    sol.v.clone_from(&v);
    sol.last.joints = md.tree.at(&q);
    let fr = sol.traj_frame();
    let b = md.bodies.iter().find(|b| b.name == "B").unwrap();
    let r = md.tree.at(&q).poses[b.i].r;
    let rq = quat_mat(fr.q_body[b.i]);
    let turn_gap = (0..3)
        .flat_map(|a| (0..3).map(move |c| (a, c)))
        .map(|(a, c)| (r[a][c] - rq[a][c]).abs())
        .fold(0.0, f64::max);
    assert!(
        turn_gap <= 1e-12,
        "{}: Q against the pose's turn {turn_gap:e}",
        KIND_NAMES[k]
    );
    // q moved along v by e: every coordinate at once, a turn by turned(e w)
    let along = |e: f64| {
        let mut x = q.clone();
        for (i, vi) in v.iter().enumerate() {
            if md
                .bodies
                .iter()
                .any(|b| b.frame.turn_coords().is_some_and(|r| r.contains(&i)))
            {
                continue;
            }
            x[i] += e * vi;
        }
        for b in &md.bodies {
            if let Some(r) = b.frame.turn_coords() {
                let rot = Rotation {
                    phi: [q[r.start], q[r.start + 1], q[r.start + 2]],
                };
                let d = [e * v[r.start], e * v[r.start + 1], e * v[r.start + 2]];
                x[r.clone()].copy_from_slice(&rot.turned(d).phi);
            }
        }
        md.tree.at(&x).poses[b.i]
    };
    let (up, down) = (along(D), along(-D));
    let vc = scale(1.0 / (2.0 * D), sub(up.point(b.com), down.point(b.com)));
    // the angular velocity from dR R^T, its skew part
    let dr: Vec<Vec<f64>> = (0..3)
        .map(|a| {
            (0..3)
                .map(|c| (up.r[a][c] - down.r[a][c]) / (2.0 * D))
                .collect()
        })
        .collect();
    let rt = transpose(&r);
    let s = |a: usize, c: usize| (0..3).map(|m| dr[a][m] * rt[m][c]).sum::<f64>();
    let w = [s(2, 1), s(0, 2), s(1, 0)];
    let size = norm(fr.v_body[b.i]).max(norm(fr.w_body[b.i]));
    let g = norm(sub(fr.v_body[b.i], vc)).max(norm(sub(fr.w_body[b.i], w))) / size;
    held(
        k,
        "V and W",
        (
            g,
            format!(
                "V {:?} against {vc:?}, W {:?} against {w:?}",
                fr.v_body[b.i], fr.w_body[b.i]
            ),
        ),
    )
}

// ---- the tests ---------------------------------------------------------------------------

/// The row of [`INVENTORY`] named `name`, run on each kind it holds on, its print.
fn holds(name: &str) {
    let e = INVENTORY
        .iter()
        .find(|e| e.name == name)
        .unwrap_or_else(|| panic!("no row {name:?}"));
    for (k, kind) in KIND_NAMES.iter().enumerate() {
        println!("{name} on a {kind}: {}", (e.check)(k));
    }
}

/// The inventory's rows and cells as `docs/model.md` prints them: the table under "Every
/// element on a joint of more than one coordinate", its header and rule skipped.
fn page_rows() -> Vec<Vec<String>> {
    let page = include_str!("../../../../docs/model.md");
    let start = page
        .find("### Every element on a joint of more than one coordinate")
        .expect("the page's inventory");
    page[start..]
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2)
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect()
}

/// The pass line's list: the test module's [`INVENTORY`] is AC.0's inventory as the model page
/// prints it, row for row and cell for cell (the element's name, then a ball's, a cylindrical
/// joint's, a universal's and a free body's word), so a row added to one and not the other, or
/// a kind's handling changed on one side, fails here.
#[test]
fn the_list_is_ac0s_inventory_on_the_model_page() {
    let ours: Vec<Vec<String>> = INVENTORY
        .iter()
        .map(|e| {
            std::iter::once(e.name.to_string())
                .chain(e.held.iter().map(|h| h.word().to_string()))
                .collect()
        })
        .collect();
    let page = page_rows();
    assert_eq!(
        page.len(),
        ours.len(),
        "the page's inventory has {} rows, the test module's {}",
        page.len(),
        ours.len()
    );
    for (p, o) in page.iter().zip(&ours) {
        assert_eq!(p, o, "the page's row against the test module's");
    }
}

/// A row's test's name: its name in lower case, every run of other characters one `_`, then
/// `_on_every_kind`.
fn test_name(row: &str) -> String {
    let mut out = String::new();
    for c in row.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    format!("{}_on_every_kind", out.trim_end_matches('_'))
}

/// Every row of [`INVENTORY`] has its own test in this module, named after it
/// ([`test_name`]), which runs the row's check on each kind ([`holds`]), and no such test names
/// a row the inventory does not hold: a row is never listed without its test, nor tested
/// without its row.
#[test]
fn every_inventoried_element_has_its_test() {
    let src = include_str!("element_tests.rs");
    let tests: Vec<&str> = src
        .lines()
        .filter_map(|l| l.strip_prefix("fn ")?.strip_suffix("() {"))
        .filter(|n| n.ends_with("_on_every_kind"))
        .collect();
    let rows: Vec<String> = INVENTORY.iter().map(|e| test_name(e.name)).collect();
    assert_eq!(tests, rows, "the rows' tests, in the inventory's order");
    for e in INVENTORY {
        let body = format!(
            "fn {}() {{\n    holds({:?});\n}}",
            test_name(e.name),
            e.name
        );
        assert!(
            src.contains(&body),
            "{} does not run its row: {body}",
            test_name(e.name)
        );
    }
}

/// The bound bites (the notes' decision rule 3): the spring's row on the ball and the free body
/// against the difference taken with the turn moved additively (`phi + d e_j`, not the step's
/// left product) misses by far more than [`BOUND`], so a block built on `d phi` rather than on
/// the angular velocity's columns would fail every check above.
#[test]
fn a_turn_moved_additively_misses_the_bound() {
    for k in [0, 3] {
        let mut sol = solver(k, &spring());
        let q = pose(&sol.model);
        let (qc, _) = force_and_energy(&mut sol, &q);
        let neg: Vec<f64> = qc.iter().map(|x| -x).collect();
        let cell = std::cell::RefCell::new(sol);
        let md = cell.borrow().model.clone();
        let (g, at) = gap_of(&md, &q, &neg, Move::Added, &|x| {
            force_and_energy(&mut cell.borrow_mut(), x).1
        });
        println!("{} added: {g:.3e}, {at}", KIND_NAMES[k]);
        assert!(
            g > 10.0 * BOUND,
            "{}: the additive move does not miss: {at}",
            KIND_NAMES[k]
        );
    }
}

// ---- one test a row of the inventory, in its order ----------------------------------------

/// Cords, open route (length rows G): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn cords_open_route_length_rows_g_on_every_kind() {
    holds("Cords, open route (length rows G)");
}

/// Cords, closed (belts): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn cords_closed_belts_on_every_kind() {
    holds("Cords, closed (belts)");
}

/// Cords' Q: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn cords_q_on_every_kind() {
    holds("Cords' Q");
}

/// Springs (point): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn springs_point_on_every_kind() {
    holds("Springs (point)");
}

/// Joint springs: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn joint_springs_on_every_kind() {
    holds("Joint springs");
}

/// Stops: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn stops_on_every_kind() {
    holds("Stops");
}

/// Contacts (normal and the two friction rows): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn contacts_normal_and_the_two_friction_rows_on_every_kind() {
    holds("Contacts (normal and the two friction rows)");
}

/// Couplings: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn couplings_on_every_kind() {
    holds("Couplings");
}

/// Pins and slots (closed loops): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn pins_and_slots_closed_loops_on_every_kind() {
    holds("Pins and slots (closed loops)");
}

/// Laws between joints: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn laws_between_joints_on_every_kind() {
    holds("Laws between joints");
}

/// Laws' friction: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn laws_friction_on_every_kind() {
    holds("Laws' friction");
}

/// Loads: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn loads_on_every_kind() {
    holds("Loads");
}

/// Gravity: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn gravity_on_every_kind() {
    holds("Gravity");
}

/// Twisted segments: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn twisted_segments_on_every_kind() {
    holds("Twisted segments");
}

/// Runners (sleeves): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn runners_sleeves_on_every_kind() {
    holds("Runners (sleeves)");
}

/// Joint friction rows: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn joint_friction_rows_on_every_kind() {
    holds("Joint friction rows");
}

/// Drives: motor: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn drives_motor_on_every_kind() {
    holds("Drives: motor");
}

/// Drives: angle and velocity: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn drives_angle_and_velocity_on_every_kind() {
    holds("Drives: angle and velocity");
}

/// Reactions (1.17.0): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn reactions_1_17_0_on_every_kind() {
    holds("Reactions (1.17.0)");
}

/// Generalised mass, a body on the world: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn generalised_mass_a_body_on_the_world_on_every_kind() {
    holds("Generalised mass, a body on the world");
}

/// Chain inertia (Kane's force and the mass matrix): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn chain_inertia_kane_s_force_and_the_mass_matrix_on_every_kind() {
    holds("Chain inertia (Kane's force and the mass matrix)");
}

/// Momenta and kinetic energy: on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn momenta_and_kinetic_energy_on_every_kind() {
    holds("Momenta and kinetic energy");
}

/// Outputs (q, v): on a ball, a cylindrical joint, a universal and a free body ([`INVENTORY`]'s row).
#[test]
fn outputs_q_v_on_every_kind() {
    holds("Outputs (q, v)");
}
