//! Rung AJ.1's test of the stop's row (goal-v1.23.1's item 1): on one model with a row of every
//! kind `Solver::row_element` names (the words telemetry's `solver.stall` has written since rung
//! C.2), each row of the step's system maps to its kind and to its element by the scene's
//! names.  The rows expected are written from the scene, element by element in the step's
//! block order, and their count is held to the length of the step's unknowns as `Solver::solve`
//! lays its predictor out from the solver's own state, so a block the map miscounts, or a kind
//! the model lacks, fails here.

use super::{Solver, Stall};
use crate::model::Model;

/// Every kind of row: a free hinge `Arm` with a joint drag (a friction row; its `mu` would read the reaction, which the couplings, laws and runners here leave short, rung AA.4), a face `pad` on a stop and
/// a contact; a cord with a via (a node row); a sleeve of three runners driven at its end
/// (`Tip`); a pinion and rack meshing at an efficiency under 1 (a coupling and its loss); a
/// crank, rod and slider closed by a pin (a loop); a wheel and pawl on a law.
const SCENE: &str = r#"{"involve_scene": 15, "mesh_deflection": 1e-6,
 "friction": [["fabric", "rough", 0.3]],
 "bodies": [
  {"name": "Frame", "kind": "fixed", "material": "rough", "guides": [
    {"kind": "face", "name": "seat", "point": [0, 0, -0.5], "normal": [0, 0, 1],
     "u": [1, 0, 0], "u0": -1, "u1": 1, "v0": -1, "v1": 1},
    {"kind": "cylinder", "name": "sleeve", "point": [0, 0, 0], "axis": [0, 0, 1],
     "radius": 0.01, "z0": 0, "z1": 0.5}]},
  {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
  {"name": "Tip", "kind": "slide", "position": [0, 0, 0.4], "axis": [0, 0, 1], "mass": 0.01},
  {"name": "Arm", "kind": "hinge", "axis": [0, -1, 0], "position": [0.3, 0, 0], "mass": 0.05,
   "com": [0.03, 0, 0], "inertia": [[1e-6, 0, 0], [0, 2e-5, 0], [0, 0, 2e-5]],
   "guides": [{"kind": "face", "name": "pad", "point": [0.05, 0, -0.02], "normal": [0, 0, -1],
               "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]},
  {"name": "Lid", "kind": "hinge", "axis": [0, -1, 0], "position": [-0.3, 0, 0], "mass": 0.05,
   "com": [0.03, 0, 0], "inertia": [[1e-6, 0, 0], [0, 2e-5, 0], [0, 0, 2e-5]],
   "guides": [{"kind": "face", "name": "foot", "point": [0.05, 0, -0.02], "normal": [0, 0, -1],
               "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]},
  {"name": "Pinion", "kind": "hinge", "position": [0, 2, 0.3], "axis": [1, 0, 0], "mass": 0.01,
   "inertia": [[2e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
  {"name": "Rack", "kind": "slide", "position": [0, 2.01, 0.3], "axis": [0, 0, 1], "mass": 0.5},
  {"name": "Crank", "kind": "driven", "position": [0, 3, 0], "axis": [0, -1, 0], "mass": 0.01,
   "com": [0.0075, 0, 0], "inertia": [[2e-7, 0, 0], [0, 2e-7, 0], [0, 0, 2e-7]]},
  {"name": "Rod", "kind": "hinge", "parent": "Crank", "position": [0.015, 3, 0], "axis": [0, -1, 0],
   "mass": 0.02, "com": [0.025, 0, 0], "inertia": [[4e-6, 0, 0], [0, 4e-6, 0], [0, 0, 4e-6]]},
  {"name": "Slider", "kind": "slide", "position": [0.065, 3, 0], "axis": [1, 0, 0], "mass": 0.05},
  {"name": "Wheel", "kind": "hinge", "position": [0, 4, 0.3], "axis": [0, -1, 0], "mass": 0.05,
   "inertia": [[5e-6, 0, 0], [0, 1e-5, 0], [0, 0, 5e-6]]},
  {"name": "Pawl", "kind": "hinge", "position": [-0.03, 4, 0.32], "axis": [0, -1, 0], "mass": 0.01,
   "com": [0.02, 0, 0], "inertia": [[1e-7, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}
 ],
 "drives": [
  {"body": "Tip", "type": "angle", "angle": [[0, 0], [0.2, 0.002]]},
  {"body": "Crank", "type": "angle", "angle": [[0, 0], [0.2, 0.1]]}
 ],
 "scenario": {"gravity": [0, 0, 0], "duration": 0.2, "output_rate": 100,
  "stops": [{"body_a": "Frame", "face_a": "seat", "body_b": "Arm", "face_b": "pad"}],
  "contacts": [{"name": "touch", "body_a": "Lid", "guide_a": "foot", "body_b": "Frame",
                "guide_b": "seat", "mu": 0.2}]},
 "solver": {"mode": "tendon"},
 "tendons": {
  "cables": [
   {"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
    "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.9]},
              {"type": "via", "body": "Anchor", "point": [0, 0, 1.0]},
              {"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}]},
   {"name": "sleeve", "EA": 500, "diameter": 0.0004, "material": "fabric",
    "nodes": [
     {"type": "end", "body": "Frame", "point": [0.01, 0, 0],
      "twist": {"radius": 0.01, "axis": [0, 0, 1], "point": [0, 0, 0], "turns": 1.1140846016432675}},
     {"type": "runner", "body": "Frame", "guide": "sleeve", "point": [0.01, 0, 0.1],
      "twist": {"turns": 1.1140846016432675}},
     {"type": "runner", "body": "Frame", "guide": "sleeve", "point": [0.01, 0, 0.2],
      "twist": {"turns": 1.1140846016432675}},
     {"type": "runner", "body": "Frame", "guide": "sleeve", "point": [0.01, 0, 0.3],
      "twist": {"turns": 1.1140846016432675}},
     {"type": "end", "body": "Tip", "point": [0.01, 0, 0]}]}],
  "joints": [{"body": "Arm", "drag": 0.002}],
  "couplings": [{"name": "rack", "body_a": "Pinion", "body_b": "Rack", "pitch_radius_a": 0.01,
                 "efficiency": 0.7, "backlash": 0}],
  "pins": [{"name": "rod_slider", "body_a": "Rod", "point_a": [0.05, 0, 0], "body_b": "Slider",
            "point_b": [0, 0, 0], "axis": [0, -1, 0]}],
  "laws": [{"name": "hold", "body_a": "Wheel", "body_b": "Pawl", "sense": ">=",
            "period": 0.5235987755982988, "point": [0.03, 0, 0],
            "profile": [[0, 0], [0.5185987755982988, 0.2], [0.5235987755982988, 0]]}],
  "settings": {"step": 0.001}}}"#;

fn solver() -> Solver {
    let sc = match involve_scene::Scene::parse(SCENE, None) {
        Ok(s) => s,
        Err(e) => panic!("the scene reads: {e}"),
    };
    if let Err(e) = sc.validate() {
        panic!("the scene validates: {e}");
    }
    let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("the model builds: {e}"));
    Solver::new(md).unwrap_or_else(|e| panic!("the solver builds: {e}"))
}

/// The rows the scene's elements make, in the step's block order (`Solver::system`'s), each
/// written from the scene: its kind and its element.
fn expected(sol: &Solver, free: &[usize]) -> Vec<(&'static str, String)> {
    let md = &sol.model;
    let mut rows: Vec<(&'static str, String)> = free
        .iter()
        .map(|&q| ("momentum", format!("body {:?}", md.bodies[md.dofs[q]].name)))
        .collect();
    // the cord's via, node 1 of its route; the sleeve's runners are its nodes 1 to 3, each a
    // material coordinate (a node row) before the runner block's z and psi
    rows.push(("node", "cable \"cord\"'s node 1 (a via)".into()));
    for k in 1..=3 {
        rows.push(("node", format!("cable \"sleeve\"'s node {k} (a runner)")));
    }
    rows.push(("stop", "stop \"Frame.seat|Arm.pad\"".into()));
    rows.push(("friction", "body \"Arm\"".into()));
    for k in 1..=3 {
        for _ in 0..2 {
            rows.push(("runner", format!("cable \"sleeve\"'s node {k} (a runner)")));
        }
    }
    rows.push(("coupling", "coupling \"rack\"".into()));
    rows.push(("coupling loss", "coupling \"rack\"".into()));
    for _ in 0..2 {
        rows.push(("loop", "pin \"rod_slider\"".into()));
    }
    rows.push(("contact", "contact \"touch\"".into()));
    for _ in 0..2 {
        rows.push(("contact friction", "contact \"touch\"".into()));
    }
    for _ in 0..2 {
        rows.push(("law", "law \"hold\"".into()));
    }
    rows.push(("law friction", "law \"hold\"".into()));
    rows
}

#[test]
fn stall_rows_of_every_kind_name_their_element() {
    let sol = solver();
    let md = &sol.model;
    // the free coordinates at the lay: every one no drive prescribes
    let free: Vec<usize> = (0..md.nq()).filter(|&i| md.pres[i].is_none()).collect();
    let want = expected(&sol, &free);
    // the step's unknowns as `Solver::solve` lays its predictor out, block by block from the
    // solver's own state: the map's count must be the system's
    let n = free.len()
        + sol.s.len()
        + sol.lam.len()
        + sol.ff.len()
        + sol.rz.len()
        + sol.lc.len()
        + sol.fl.len()
        + sol.lp.len()
        + sol.lk.len()
        + sol.fk.len()
        + sol.ll.len()
        + sol.lf.len();
    assert_eq!(
        n,
        want.len(),
        "the rows the scene makes against the step's unknowns"
    );
    let got: Vec<(&'static str, String)> = (0..n).map(|i| sol.row_element(i, &free, n)).collect();
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "row {i}");
    }
    // every kind `stall_event` names is among them
    for kind in [
        "momentum",
        "node",
        "stop",
        "friction",
        "runner",
        "coupling",
        "coupling loss",
        "loop",
        "contact",
        "contact friction",
        "law",
        "law friction",
    ] {
        assert!(got.iter().any(|(k, _)| *k == kind), "no {kind} row");
    }
}

#[test]
fn stall_message_says_the_row_its_residual_and_the_floor() {
    let above = Stall {
        kind: "contact friction",
        element: "contact \"touch\"".into(),
        resid: 3.21e-5,
        ratio: 4500.0,
        cycle: false,
    };
    assert_eq!(
        above.said(),
        ": its worst row is the contact friction row of contact \"touch\", residual 3.21e-05, \
         not at float64's floor (4.5e+03 times it)"
    );
    let at = Stall {
        kind: "momentum",
        element: "body \"Arm\"".into(),
        resid: 2e-8,
        ratio: 0.5,
        cycle: false,
    };
    assert_eq!(
        at.said(),
        ": its worst row is the momentum row of body \"Arm\", residual 2e-08, at float64's floor \
         (0.5 times it)"
    );
}

/// Rung AM.5's model (GitHub #40's deadbeat clock, exhibit 0046, and #10's worm turntable,
/// exhibit 0014, cut to the two rows they stop on): a wheel and pawl on a law (`hold`, as
/// [`SCENE`]'s) and a pinion and rack meshing at an efficiency under 1 with a backlash, so that
/// at the lay the mesh sits inside its band and its loss row is on its open branch, `r = f`.
/// No drive and no stop, and one slack cord between two fixed bodies (a tendons section holds
/// one): the step's unknowns are the four rates, the coupling's force and its loss, the law's
/// two multipliers and its friction.
const CYCLE: &str = r#"{"involve_scene": 15,
 "bodies": [
  {"name": "Frame", "kind": "fixed"},
  {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
  {"name": "Pinion", "kind": "hinge", "position": [0, 2, 0.3], "axis": [1, 0, 0], "mass": 0.01,
   "inertia": [[2e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
  {"name": "Rack", "kind": "slide", "position": [0, 2.01, 0.3], "axis": [0, 0, 1], "mass": 0.5},
  {"name": "Wheel", "kind": "hinge", "position": [0, 4, 0.3], "axis": [0, -1, 0], "mass": 0.05,
   "inertia": [[5e-6, 0, 0], [0, 1e-5, 0], [0, 0, 5e-6]]},
  {"name": "Pawl", "kind": "hinge", "position": [-0.03, 4, 0.32], "axis": [0, -1, 0], "mass": 0.01,
   "com": [0.02, 0, 0], "inertia": [[1e-7, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}
 ],
 "scenario": {"gravity": [0, 0, 0], "duration": 0.1, "output_rate": 100},
 "solver": {"mode": "tendon"},
 "tendons": {
  "cables": [{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
              "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.9]},
                        {"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}]}],
  "couplings": [{"name": "rack", "body_a": "Pinion", "body_b": "Rack", "pitch_radius_a": 0.01,
                 "efficiency": 0.7, "backlash": 0.002}],
  "laws": [{"name": "hold", "body_a": "Wheel", "body_b": "Pawl", "sense": ">=",
            "period": 0.5235987755982988, "point": [0.03, 0, 0],
            "profile": [[0, 0], [0.5185987755982988, 0.2], [0.5235987755982988, 0]]}],
  "settings": {"step": 0.001}}}"#;

/// Rung AM.5's pass line: a law row and a coupling loss row stalled on their `r = l` side, each
/// residual its row's whole load, say so: the row, the load, "an active-set cycle" and the two
/// remedies, in place of the floor ratio (about `1 / (4 eps)` there whatever the row, so "not at
/// float64's floor" told a maker nothing and the page read it as "the tolerance does not
/// decide", GitHub #40).  Each row's residual and load are the step's own system evaluated at an
/// iterate that leaves the row open with a load on it (the law's gap opened by the pawl's rate
/// past `gam l`; the mesh inside its band), checked equal to the bit before the message is read;
/// the same law row engaged keeps the floor ratio's words.
#[test]
fn a_row_stalled_with_its_whole_load_names_an_active_set_cycle() {
    let sc = involve_scene::Scene::parse(CYCLE, None).unwrap_or_else(|e| panic!("{e}"));
    sc.validate().unwrap_or_else(|e| panic!("{e}"));
    let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}"));
    let mut sol = Solver::new(md).unwrap_or_else(|e| panic!("{e}"));
    let nq = sol.model.nq();
    let h = sol.model.h;
    let ctx = super::Ctx {
        free: (0..nq).collect(),
        presi: Vec::new(),
        qp: Vec::new(),
        vp: vec![0.0; nq],
        h,
        t1: sol.t + h,
        gref: Vec::new(),
        mom0: Vec::new(),
    };
    // the blocks: four rates, the coupling's lc, its loss f, the law's two rows and its friction
    let n = nq + sol.s.len() + 1 + 1 + 3;
    let (lc, fl, ll) = (n - 5, n - 4, n - 3);
    let pawl = sol.model.laws[0].b;
    let (load, loss) = (4.08e-5, 4.51e-3);
    let eval = |sol: &mut Solver, pawl_rate: f64, lam: f64| {
        let mut x = vec![0.0; n];
        x[pawl] = pawl_rate;
        x[ll] = lam;
        x[fl] = loss;
        let (r, _, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
        let gap = ev.law[0].row(0, sol.model.laws[0].s, ev.q1[pawl]);
        println!(
            "pawl rate {pawl_rate} rad/s, l {lam}: law row 0's gap {gap:?}, r {:.6e}",
            r[ll]
        );
        (x, r)
    };
    // the pawl lifted off the wheel at 1 rad/s for one step: its gap h rad past gam l
    let (x, r) = eval(&mut sol, 1.0, load);
    assert_eq!(r.len(), n, "the step's rows");
    assert_eq!(
        r[ll].to_bits(),
        x[ll].to_bits(),
        "the law row on its r = l side"
    );
    assert_eq!(
        r[fl].to_bits(),
        x[fl].to_bits(),
        "the loss row on its r = f side"
    );
    assert_eq!(
        x[lc].to_bits(),
        0.0f64.to_bits(),
        "no force through the teeth"
    );
    let said = |sol: &Solver, i: usize, r: &[f64], x: &[f64]| {
        let (kind, element) = sol.row_element(i, &ctx.free, n);
        Stall::of(kind, element, (r[i], Some(x[i])), 1.1e15).said()
    };
    let law = said(&sol, ll, &r, &x);
    println!("law: {law}");
    assert_eq!(
        law,
        ": its worst row is the law row of law \"hold\", residual 4.08e-05, its whole load: an \
         active-set cycle (the row's force set and released in turn), which a larger newton_tol \
         or a smaller step (tendons.settings) may settle"
    );
    let mesh = said(&sol, fl, &r, &x);
    println!("loss: {mesh}");
    assert_eq!(
        mesh,
        ": its worst row is the coupling loss row of coupling \"rack\", residual 0.00451, its \
         whole load: an active-set cycle (the row's force set and released in turn), which a \
         larger newton_tol or a smaller step (tendons.settings) may settle"
    );
    // the same row engaged (the pawl pressed into the wheel): its residual is its gap over gam,
    // not its load, and the floor ratio is said as before
    let (x, r) = eval(&mut sol, -1.0, load);
    assert_ne!(r[ll].to_bits(), x[ll].to_bits(), "the law row engaged");
    let engaged = said(&sol, ll, &r, &x);
    println!("engaged: {engaged}");
    assert!(
        engaged.ends_with(", not at float64's floor (1.1e+15 times it)")
            && !engaged.contains("cycle"),
        "{engaged}"
    );
    // a rate row whose residual happens to equal its unknown is no load: the ratio is said
    let (kind, element) = sol.row_element(pawl, &ctx.free, n);
    let rate = Stall::of(kind, element, (1.0, Some(1.0)), 1.1e15).said();
    assert!(
        rate.starts_with(": its worst row is the momentum row of body \"Pawl\""),
        "{rate}"
    );
    assert!(!rate.contains("cycle"), "{rate}");
}

/// Rung AM.5's guard of the stop's own path (attempt 1's verifier, note 5): the cycle is read in
/// `Solver::stall_row`, which takes the worst residual's row `at` and the iterate's entry
/// `x.get(at)` as that row's load, so the step's unknowns must be laid out row for row with its
/// rows.  The test above builds the message through [`Stall::of`] from indices it chose; this one
/// hands `stall_row` the step's own residual, Jacobian and evaluation at the [`CYCLE`] model's
/// open-law iterate, with every row but the one under test zeroed (the momentum rows at that
/// iterate carry more than the law's 4.08e-5 N m, the pawl's own inertia over the step at
/// 1 rad/s), and reads what it picks: the row, the cycle, and the floor ratio the cycle's words
/// replace, the load over 4 ulps of itself, inside `[1 / (4 eps), 1 / (2 eps))` whatever the row
/// (an ulp of `v` is above `eps |v| / 2` and at most `eps |v|`).
#[test]
fn stall_row_reads_the_cycle_on_the_rows_own_load() {
    let sc = involve_scene::Scene::parse(CYCLE, None).unwrap_or_else(|e| panic!("{e}"));
    sc.validate().unwrap_or_else(|e| panic!("{e}"));
    let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}"));
    let mut sol = Solver::new(md).unwrap_or_else(|e| panic!("{e}"));
    let nq = sol.model.nq();
    let h = sol.model.h;
    let ctx = super::Ctx {
        free: (0..nq).collect(),
        presi: Vec::new(),
        qp: Vec::new(),
        vp: vec![0.0; nq],
        h,
        t1: sol.t + h,
        gref: Vec::new(),
        mom0: Vec::new(),
    };
    let n = nq + sol.s.len() + 1 + 1 + 3;
    let (fl, ll) = (n - 4, n - 3);
    let pawl = sol.model.laws[0].b;
    let (lo, hi) = (0.25 / f64::EPSILON, 0.5 / f64::EPSILON);
    for (row, load, kind, words) in [
        (ll, 4.08e-5, "law", "law \"hold\", residual 4.08e-05"),
        (
            fl,
            4.51e-3,
            "coupling loss",
            "coupling \"rack\", residual 0.00451",
        ),
    ] {
        let mut x = vec![0.0; n];
        x[pawl] = 1.0;
        x[row] = load;
        let (r, jm, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(r.len(), n, "the step's rows");
        let only: Vec<f64> = (0..n).map(|i| if i == row { r[i] } else { 0.0 }).collect();
        let stall = sol.stall_row(&only, &jm, &x, &ev, &ctx);
        println!(
            "{kind} row {row}: r {:e}, x {:e}, ratio {:e} ({lo:e} to {hi:e}), cycle {}",
            r[row], x[row], stall.ratio, stall.cycle
        );
        assert_eq!(stall.kind, kind, "the row stall_row picked");
        assert!(stall.cycle, "{kind}: its residual is its load");
        assert!(
            (lo..hi).contains(&stall.ratio),
            "{kind}: the ratio the cycle's words replace, {:e}",
            stall.ratio
        );
        assert_eq!(
            stall.said(),
            format!(
                ": its worst row is the {kind} row of {words}, its whole load: an active-set \
                 cycle (the row's force set and released in turn), which a larger newton_tol or \
                 a smaller step (tendons.settings) may settle"
            )
        );
    }
}
