//! The display fields a solver field contradicts (rung AH.4, 1.23.0's item
//! 2): the scene's drawing fields (rung AH.3: a coupling's teeth and the
//! pitch radii beside a typed ratio, a screw's thread `diameter`, a pin's
//! `diameter`) are read by no solver, check or output, but a maker reads
//! the drawing, and a drawn gear of the wrong teeth or a thread drawn
//! inside its own mean radius is a typo the scene's numbers already show.
//! Each is judged from the scene alone, before any stroke is posed, as the
//! spring's sizes are (rung F.3), in the class of its element, each its own
//! region, and each only where the fields it compares are both given:
//!
//! - **WARN** `coupling N: teeth`: `teeth_a` and `teeth_b` beside a typed
//!   `ratio` whose size is not `teeth_a / teeth_b` within [`DISPLAY_FIT`].
//!   `ratio` is `q_b` per `q_a`, and a gear of more teeth turns slower, so
//!   `|ratio| = z_a / z_b` (a worm's `teeth_a` its starts, the same rule).
//!   Written the other way round, `teeth_b / teeth_a` is the reduction, one
//!   over the ratio.  Where the pitch radii derive the ratio, its teeth are
//!   the module's rule's, below, and this one is not judged twice.
//! - **WARN** `coupling N: module`: both teeth and both pitch radii (those
//!   that derive the ratio, or those drawn beside a typed one) on two
//!   hinges on parallel axes, whose modules differ: a pitch radius is `m z
//!   / 2`, one module for both gears of a mesh, so `r_a / z_a` must be `r_b
//!   / z_b` within [`DISPLAY_FIT`].  Crossed axes (a worm, a bevel) are not
//!   judged: a worm's pitch radius is not its starts' module.
//! - **WARN** `coupling N: pitch radii`: both pitch radii drawn beside a
//!   typed `ratio` (ruling Q2 (a): the ratio rules the solver, the radii are
//!   drawn) on two hinges on parallel axes, `r_a / r_b` not `|ratio|`
//!   within [`DISPLAY_FIT`].
//! - **WARN** `screw N: diameter`: a screw's thread `diameter` (its
//!   `tendons.joints[]` entry's, ruling Q7 (a)) at or under twice its mean
//!   `radius`: the thread's outer diameter cannot be inside its mean one.
//! - **WARN** `pin N: diameter`: a loop pin's `diameter` (`tendons.pins[]`)
//!   against the `pin`'s `radius` of the joint it is the pin of, where both
//!   are given: a hinge of one of the pin's two bodies whose axis lies along
//!   the pin's axis (within `involve_geom::consts::MESH_FIT`) through the
//!   pin's point (within `PIN_GAP`'s top, the loop's own closure
//!   tolerance), one pin through three parts; `|d - 2 r|` over
//!   [`DISPLAY_FIT`] of `2 r`.
//! - **WARN** `body NAME: shape` (rung AH.8, 1.23.0, goal-v1.23.0's item 5,
//!   class `plausible`): a body's `shape` beside its given `mass` and
//!   `inertia`, a diagonal of the inertia more than
//!   [`SHAPE_INERTIA_FACTOR`] times off the solid's of that mass either way
//!   (a box `m (b^2 + c^2) / 12`, a cylinder `m r^2 / 2` about its axis and
//!   `m (3 r^2 + L^2) / 12` across it), the solid's principal inertia
//!   turned into the body's frame by the shape's `offset` quaternion.  The
//!   run never derives the inertia from the shape (the scene's numbers
//!   stay as given); a maker who typed one in the wrong unit, or drew a
//!   part ten times its size, sees it here.
//!
//! Lengths in millimetres, as every finding prints them.

use involve_geom::consts::MESH_FIT;
use involve_geom::num::{add, cross, dot, matvec, norm, sub};
use involve_geom::pose::quat_mat;
use involve_scene::tendons::{CouplingRatio, TendonCoupling, TendonPin};
use involve_scene::validate::PIN_GAP;
use involve_scene::{Body, Kind, Scene};

use crate::{Class, Finding, Findings, Level, mm};

/// The share by which a display field may differ from what the solver's
/// fields make of it (rung AH.4): a ratio typed to three significant
/// figures (0.333 for a third is 1e-3 off) fits, and one tooth more or less
/// on a gear of under 200 teeth does not.  Not a value of `involve limits
/// --json`, so `docs/model.md` quotes it beside this name, held by
/// `the_model_page_quotes_the_display_fit`.
pub const DISPLAY_FIT: f64 = 0.005;

/// How far a body's given inertia may be from its `shape`'s solid inertia
/// of the same mass, as a factor either way, before the design check WARNs
/// (rung AH.8, 1.23.0, the owner's ruling of 2026-12-10: 2).  A drawn
/// shape is the part's envelope, not its mass distribution.  A hollow shell
/// (a tube, a box's walls) sits within a factor of 2 of the solid that
/// bounds it and is not warned: a thin-walled tube's `m r^2` about its axis
/// is exactly twice the solid cylinder's `m r^2 / 2`, a shell's extreme.  A
/// part whose mass sits at its envelope's corners or near its centre can be
/// warned though it is real: a frame of four corner posts in a cube is 3
/// times the solid's about the posts' axis, a dense core of 2/5 the drawn
/// radius 0.16 times it (rung AH.8's attempt 2, its verifier's defect 1,
/// `the_shape_margin_holds_shells_and_warns_frames_and_cores`); the WARN
/// asks the maker to look, and a frame or core drawn as its envelope is
/// acknowledged (an `acknowledged` pattern on `plausible:body NAME: shape`).
/// A unit slip (millimetres for metres is 10^6 on an inertia, grams for
/// kilograms 10^3) or a part drawn at the wrong size lands far outside.
/// Not a value of `involve limits --json`, so `docs/model.md` quotes it
/// beside this name, held by `the_model_page_quotes_the_shape_inertia_factor`.
pub const SHAPE_INERTIA_FACTOR: f64 = 2.0;

/// The axes' names as a finding prints them.
const AXES: [&str; 3] = ["x", "y", "z"];

/// Whether `x` is `want` within [`DISPLAY_FIT`] of `want`.
#[must_use]
pub fn fits(x: f64, want: f64) -> bool {
    (x - want).abs() <= DISPLAY_FIT * want.abs()
}

/// The display fields' WARNs (module doc).
pub fn check(scene: &Scene, found: &mut Findings) {
    for b in &scene.bodies {
        shape(b, found);
    }
    let Some(t) = &scene.tendons else { return };
    for c in &t.couplings {
        coupling(scene, c, found);
    }
    for j in &t.joints {
        let (Some(d), true) = (
            j.looks.diameter,
            scene.body(&j.body).is_some_and(|b| b.kind == Kind::Screw),
        ) else {
            continue;
        };
        if d <= 2.0 * j.radius {
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Screw,
                    format!("screw {}: diameter", j.body),
                    format!(
                        "screw {}: its thread's diameter {} is at or under twice its mean \
                         radius {} ({}): a thread's outer diameter is over its mean one, so \
                         the drawing contradicts the thread the run turns",
                        j.body,
                        mm(d),
                        mm(j.radius),
                        mm(2.0 * j.radius)
                    ),
                )
                .body(&j.body)
                .adjust(format!(
                    "a diameter over {} (or the radius the thread has, under {})",
                    mm(2.0 * j.radius),
                    mm(d / 2.0)
                ))
                .severity(2.0 * j.radius - d),
            );
        }
    }
    for p in &t.pins {
        pin(scene, p, found);
    }
}

/// The body-frame diagonal of `b`'s shape's solid inertia at its mass
/// (kg m^2): the solid's principal inertia `p` about its centre turned by
/// the shape's offset `R`, `I = R diag(p) R^T`, whose `k`-th diagonal is
/// `sum_j R[k][j]^2 p[j]`.  `None` without a shape or a mass.
#[must_use]
pub fn shape_inertia(b: &Body) -> Option<[f64; 3]> {
    let (sh, m) = (b.shape.as_ref()?, b.mass?);
    let p = sh.solid.inertia(m);
    let r = quat_mat(sh.quaternion);
    Some(std::array::from_fn(|k| {
        (0..3).map(|j| r[k][j] * r[k][j] * p[j]).sum()
    }))
}

/// How far a given inertia diagonal `g` is from the shape's `s`, as a
/// factor of at least 1 either way (a diagonal given as 0 against a solid,
/// whose diagonals are all over 0, is infinitely far).
#[must_use]
pub fn shape_factor(g: f64, s: f64) -> f64 {
    if g > 0.0 && s > 0.0 {
        (g / s).max(s / g)
    } else {
        f64::INFINITY
    }
}

/// A body's shape WARN (module doc): its worst axis, where that axis is
/// more than [`SHAPE_INERTIA_FACTOR`] off.
fn shape(b: &Body, found: &mut Findings) {
    let (Some(sh), Some(mass), Some(given), Some(want)) =
        (&b.shape, b.mass, b.inertia, shape_inertia(b))
    else {
        return;
    };
    let worst = (0..3)
        .map(|k| (k, shape_factor(given[k][k], want[k])))
        .filter(|(_, factor)| *factor > SHAPE_INERTIA_FACTOR)
        .max_by(|x, y| x.1.total_cmp(&y.1));
    let Some((k, off)) = worst else { return };
    let solid = match sh.solid {
        involve_scene::Solid::Box { size } => {
            format!("box {} x {} x {}", mm(size[0]), mm(size[1]), mm(size[2]))
        }
        involve_scene::Solid::Cylinder { radius, length } => {
            format!(
                "cylinder of radius {} and length {}",
                mm(radius),
                mm(length)
            )
        }
    };
    found.add(
        Finding::new(
            Level::Warn,
            Class::Plausible,
            format!("body {}: shape", b.name),
            format!(
                "body {}: its inertia about its frame's {} is {:.4e} kg m^2, {:.3} times the \
                 {:.4e} kg m^2 its shape, a {solid}, makes of its mass {} kg as a solid, past \
                 SHAPE_INERTIA_FACTOR {SHAPE_INERTIA_FACTOR} either way: the run uses the \
                 inertia given, so the part drawn or the inertia typed is not the part",
                b.name,
                AXES[k],
                given[k][k],
                given[k][k] / want[k],
                want[k],
                mass
            ),
        )
        .body(&b.name)
        .adjust(format!(
            "an inertia about {} near the shape's {:.4e} kg m^2 (within a factor \
             {SHAPE_INERTIA_FACTOR}), or the shape at the part's size",
            AXES[k], want[k]
        ))
        .severity(off),
    );
}

/// The unit axis (world, at the scene's pose) of a hinge body, if it is
/// one.
fn hinge_axis(scene: &Scene, name: &str) -> Option<[f64; 3]> {
    let b = scene.body(name)?;
    if !matches!(b.kind, Kind::Hinge | Kind::Driven) {
        return None;
    }
    let a = b.axis?;
    let n = norm(a);
    (n > 0.0).then(|| [a[0] / n, a[1] / n, a[2] / n])
}

/// A coupling's WARN in its region `what`.
fn warn(c: &TendonCoupling, what: &str, reason: String, adjust: String, off: f64) -> Finding {
    Finding::new(
        Level::Warn,
        Class::Coupling,
        format!("coupling {}: {what}", c.name),
        reason,
    )
    .body(&c.body_b)
    .adjust(adjust)
    .severity(off)
}

/// A coupling's three WARNs (module doc).
fn coupling(scene: &Scene, c: &TendonCoupling, found: &mut Findings) {
    let l = &c.looks;
    #[expect(
        clippy::cast_precision_loss,
        reason = "tooth counts, bounded by the scene's TEETH (10000), exact in a double"
    )]
    let teeth = match (l.teeth_a, l.teeth_b) {
        (Some(a), Some(b)) if a > 0 && b > 0 => Some((a, b, a as f64, b as f64)),
        _ => None,
    };
    // the radii as the scene gives them: deriving the ratio, or drawn beside a typed one
    let (typed, radii) = match c.ratio {
        CouplingRatio::Given(r) => (Some(r), l.pitch_radius_a.zip(l.pitch_radius_b)),
        CouplingRatio::Radii { a, b } => (None, a.zip(b)),
    };
    if let (Some(r), Some(z)) = (typed, teeth) {
        teeth_ratio(c, r, z, found);
    }
    let parallel = match (hinge_axis(scene, &c.body_a), hinge_axis(scene, &c.body_b)) {
        (Some(ua), Some(ub)) => (dot(ua, ub).abs() - 1.0).abs() <= MESH_FIT,
        _ => false,
    };
    if !parallel {
        return;
    }
    if let (Some((ra, rb)), Some((ia, ib, za, zb))) = (radii, teeth) {
        let (ma, mb) = (2.0 * ra / za, 2.0 * rb / zb);
        if !fits(mb, ma) {
            found.add(warn(
                c,
                "module",
                format!(
                    "coupling {}: its pitch radii {} and {} over its teeth {ia} and {ib} give \
                     modules of {} and {} (2 r / z), {:.2} % apart, past the display's fit \
                     {DISPLAY_FIT}: the two gears of a mesh have one module",
                    c.name,
                    mm(ra),
                    mm(rb),
                    mm(ma),
                    mm(mb),
                    100.0 * (mb / ma - 1.0)
                ),
                format!(
                    "pitch radii at one module: r_b = r_a z_b / z_a = {} for its {ib} teeth \
                     (or the teeth in the radii's proportion, r_b / r_a = {})",
                    mm(ra * zb / za),
                    rb / ra
                ),
                (mb / ma - 1.0).abs(),
            ));
        }
    }
    if let (Some(r), Some((ra, rb))) = (typed, radii) {
        let drawn = ra / rb;
        if !fits(drawn, r.abs()) {
            found.add(warn(
                c,
                "pitch radii",
                format!(
                    "coupling {}: its pitch radii {} and {} drawn beside its ratio {r} make a \
                     ratio of {drawn} (r_a / r_b), {:.2} % off, past the display's fit \
                     {DISPLAY_FIT}: the ratio rules the run, so the gears drawn are not the \
                     mesh it holds",
                    c.name,
                    mm(ra),
                    mm(rb),
                    100.0 * (drawn / r.abs() - 1.0)
                ),
                format!(
                    "pitch_radius_b {} for the ratio (or leave one radius out: the other is \
                     drawn from the ratio)",
                    mm(ra / r.abs())
                ),
                (drawn / r.abs() - 1.0).abs(),
            ));
        }
    }
}

/// The teeth against a typed ratio (module doc): `z` the counts and their
/// doubles.
fn teeth_ratio(c: &TendonCoupling, r: f64, z: (i64, i64, f64, f64), found: &mut Findings) {
    let (ia, ib, za, zb) = z;
    let want = za / zb;
    if !fits(r.abs(), want) {
        found.add(warn(
            c,
            "teeth",
            format!(
                "coupling {}: its teeth {ia} on {} and {ib} on {} make a ratio of {} \
                 (teeth_a / teeth_b: the gear of more teeth turns slower), but its ratio \
                 is {r}, {:.2} % off, past the display's fit {DISPLAY_FIT}: the gears drawn \
                 are not the ratio the run holds",
                c.name,
                c.body_a,
                c.body_b,
                want,
                100.0 * (r.abs() / want - 1.0)
            ),
            format!(
                "teeth in the ratio's proportion (teeth_a / teeth_b = {}), or the ratio \
                 the teeth make, {want}",
                r.abs()
            ),
            (r.abs() / want - 1.0).abs(),
        ));
    }
}

/// A loop pin's WARN against the joint pin it is (module doc).
fn pin(scene: &Scene, p: &TendonPin, found: &mut Findings) {
    let Some(d) = p.looks.diameter else { return };
    let Some(td) = &scene.tendons else { return };
    let Some(first) = scene.body(&p.body_a) else {
        return;
    };
    // the pin's point and axis in the world, at the scene's pose (body_a's frame)
    let turn = quat_mat(first.quaternion);
    let at = add(first.position, matvec(&turn, p.point_a));
    let axis = matvec(&turn, p.axis);
    let size = norm(axis);
    if size <= 0.0 {
        return;
    }
    let axis = [axis[0] / size, axis[1] / size, axis[2] / size];
    for name in [&p.body_a, &p.body_b] {
        let (Some(b), Some(u)) = (scene.body(name), hinge_axis(scene, name)) else {
            continue;
        };
        let Some(jp) = td
            .joints
            .iter()
            .find(|j| &j.body == name)
            .and_then(|j| j.pin.as_ref())
        else {
            continue;
        };
        let along = (dot(u, axis).abs() - 1.0).abs() <= MESH_FIT;
        let off = norm(cross(sub(at, b.position), u));
        if !along || off > PIN_GAP.hi {
            continue;
        }
        let want = 2.0 * jp.radius;
        if !fits(d, want) {
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Pin,
                    format!("pin {}: diameter", p.name),
                    format!(
                        "pin {}: its diameter {} is not twice the radius {} of {name}'s \
                         joint pin ({}), whose axis it lies on: one pin through the parts, \
                         drawn at one size and loaded at another, {:.2} % apart, past the \
                         display's fit {DISPLAY_FIT}",
                        p.name,
                        mm(d),
                        mm(jp.radius),
                        mm(want),
                        100.0 * (d / want - 1.0)
                    ),
                )
                .body(name)
                .adjust(format!(
                    "a diameter of {} (or {name}'s pin radius {})",
                    mm(want),
                    mm(d / 2.0)
                ))
                .severity((d / want - 1.0).abs()),
            );
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DISPLAY_FIT, SHAPE_INERTIA_FACTOR, fits, shape_factor, shape_inertia};
    use crate::{Class, Level, design_check};
    use involve_scene::Scene;
    use involve_scene::json::{Json, loads};

    /// The file name of each display fixture, `scene.display` and not
    /// `scene.json` (`tests/design/display/make.py`'s `SCENE`): these are the
    /// only committed scenes that give display fields, and the scene
    /// crate's `looks_leave_every_scene_before_them_byte_identical`
    /// (`crates/scene/tests/looks.rs`, ground rule 2) holds every `*.json`
    /// scene under `tests/design` to giving none.  The reader takes any file
    /// name, as `involve check` does.
    const SCENE: &str = "scene.display";

    fn fixtures() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/design")
    }

    /// Each display WARN's fixture pair (`tests/design/display/`, made by
    /// its `make.py`, listed in `tests/design/fixtures.json`, which
    /// `crates/involve/tests/design.rs` runs through the binary): the
    /// warned scene gives its one WARN in its region and class, the clean
    /// one none of that class, and no other finding of any class.
    #[test]
    fn each_display_warn_has_its_fixture_pair() {
        let cases: [(&str, &str, Class, &str); 6] = [
            (
                "teeth_off",
                "teeth_fit",
                Class::Coupling,
                "coupling mesh: teeth",
            ),
            (
                "module_off",
                "module_fit",
                Class::Coupling,
                "coupling mesh: module",
            ),
            (
                "radii_off",
                "radii_fit",
                Class::Coupling,
                "coupling mesh: pitch radii",
            ),
            (
                "screw_inside",
                "screw_outside",
                Class::Screw,
                "screw Nut: diameter",
            ),
            ("pin_off", "pin_fit", Class::Pin, "pin knuckle: diameter"),
            // rung AH.8 (1.23.0): a body's shape against its given inertia
            (
                "shape_off",
                "shape_fit",
                Class::Plausible,
                "body Lid: shape",
            ),
        ];
        let list =
            loads(&std::fs::read_to_string(fixtures().join("fixtures.json")).unwrap_or_default())
                .unwrap();
        let listed: Vec<(String, String, String)> = match &list {
            Json::Array(a) => a
                .iter()
                .map(|f| {
                    let s = |k: &str| f.get(k).and_then(Json::as_str).unwrap_or("").to_string();
                    (s("scene"), s("class"), s("want"))
                })
                .collect(),
            _ => Vec::new(),
        };
        for (warned, clean, class, region) in cases {
            for (case, want) in [(warned, "WARN"), (clean, "none")] {
                let rel = format!("display/{case}/{SCENE}");
                assert!(
                    listed.contains(&(rel.clone(), class.name().into(), want.into())),
                    "tests/design/fixtures.json lists {rel} as {} {want}",
                    class.name()
                );
                let sc = Scene::load(fixtures().join(&rel)).unwrap();
                let r = design_check(&sc).unwrap();
                let got: Vec<(Level, Class, &str)> = r
                    .findings
                    .iter()
                    .map(|f| (f.level, f.class, f.region.as_str()))
                    .collect();
                if want == "WARN" {
                    assert_eq!(got, [(Level::Warn, class, region)], "{rel}");
                    println!("{rel}: {}", r.findings[0].reason);
                } else {
                    assert_eq!(got, [], "{rel}");
                }
            }
        }
    }

    /// No display fixture is a `*.json` file (see `SCENE`): one would fail
    /// the scene crate's ground-rule-2 guard for a reason this test names.
    /// AH.4's first attempt wrote them as `scene.json` and that guard failed
    /// the fast tier.
    #[test]
    fn no_display_fixture_is_a_json_scene() {
        let mut n = 0;
        for e in std::fs::read_dir(fixtures().join("display"))
            .unwrap()
            .flatten()
        {
            let Ok(rd) = std::fs::read_dir(e.path()) else {
                continue;
            };
            for f in rd.flatten() {
                let p = f.path();
                assert!(
                    p.extension().is_none_or(|x| x != "json"),
                    "{}: a display fixture is named {SCENE}, since looks.rs holds every \
                     *.json scene under tests/design to giving no display field",
                    p.display()
                );
                n += 1;
            }
        }
        assert_eq!(n, 2 * 6, "the six pairs' files");
    }

    /// The pairs straddle their thresholds as `make.py` says, re-derived
    /// here from [`DISPLAY_FIT`]: a change of the fit, or of a scene, fails
    /// here before the binary's test reads a pair on the wrong side.
    #[test]
    fn each_display_pair_straddles_its_threshold() {
        let (over, under) = (1.0 + 2.0 * DISPLAY_FIT, 1.0 + DISPLAY_FIT / 2.0);
        let load =
            |case: &str| Scene::load(fixtures().join(format!("display/{case}/{SCENE}"))).unwrap();
        let coupling = |case: &str| {
            load(case)
                .tendons
                .and_then(|t| t.couplings.into_iter().next())
                .unwrap()
        };
        for (case, f) in [("teeth_off", over), ("teeth_fit", under)] {
            let c = coupling(case);
            let teeth = (c.looks.teeth_a.unwrap(), c.looks.teeth_b.unwrap());
            assert_eq!(teeth, (20, 40), "{case}");
            let involve_scene::tendons::CouplingRatio::Given(r) = c.ratio else {
                panic!("{case}: a typed ratio")
            };
            assert!((r - 0.5 * f).abs() < 1e-12, "{case}: {r}");
        }
        for (case, f) in [("module_off", over), ("module_fit", under)] {
            let c = coupling(case);
            let involve_scene::tendons::CouplingRatio::Radii {
                a: Some(ra),
                b: Some(rb),
            } = c.ratio
            else {
                panic!("{case}: radii")
            };
            assert!(
                (ra - 0.01).abs() < 1e-15 && (rb - 0.02 * f).abs() < 1e-12,
                "{case}"
            );
        }
        for (case, f) in [("radii_off", over), ("radii_fit", under)] {
            let c = coupling(case);
            let (ra, rb) = (
                c.looks.pitch_radius_a.unwrap(),
                c.looks.pitch_radius_b.unwrap(),
            );
            assert!((ra / rb - 0.5 * f).abs() < 1e-12, "{case}");
        }
        for (case, step) in [("screw_inside", -1e-5), ("screw_outside", 1e-5)] {
            let j = load(case).tendons.unwrap().joints.remove(0);
            assert!((j.looks.diameter.unwrap() - (2.0 * j.radius + step)).abs() < 1e-12);
        }
        for (case, f) in [("pin_off", over), ("pin_fit", under)] {
            let t = load(case).tendons.unwrap();
            let r = t.joints[0].pin.as_ref().unwrap().radius;
            assert!((t.pins[0].looks.diameter.unwrap() - 2.0 * r * f).abs() < 1e-12);
        }
        // rung AH.8: the shape's solid inertia is SHAPE_INERTIA_FACTOR times 1.05 and over
        // 1.05 the inertia given, on every axis (make.py's SHAPE_STEP)
        for (case, k) in [
            ("shape_off", SHAPE_INERTIA_FACTOR * 1.05),
            ("shape_fit", SHAPE_INERTIA_FACTOR / 1.05),
        ] {
            let sc = load(case);
            let b = sc.body("Lid").unwrap();
            let (given, want) = (b.inertia.unwrap(), shape_inertia(b).unwrap());
            for a in 0..3 {
                assert!((want[a] / given[a][a] - k).abs() < 1e-9, "{case} {a}");
                assert!((shape_factor(given[a][a], want[a]) - k).abs() < 1e-9);
            }
        }
    }

    /// The shape's solid inertia is the textbook's, turned by its offset:
    /// a box's `m (b^2 + c^2) / 12` and a cylinder's `m r^2 / 2` and `m (3
    /// r^2 + L^2) / 12`, the cylinder laid along x by a quarter turn about
    /// y swapping its axis's diagonal onto x; the factor is symmetric and
    /// infinite for a diagonal given as 0.
    #[test]
    fn the_shape_inertia_is_the_solids() {
        let text = |shape: &str| {
            format!(
                r#"{{"involve_scene": 17, "bodies": [{{"name": "P", "kind": "hinge",
                "axis": [0, 0, 1], "mass": 2.0, "shape": {shape}}}]}}"#
            )
        };
        let one = |shape: &str| {
            let sc = Scene::parse(&text(shape), None).unwrap();
            shape_inertia(&sc.bodies[0]).unwrap()
        };
        let b = one(r#"{"type": "box", "size": [0.3, 0.2, 0.1]}"#);
        let want = [
            2.0 * (0.04 + 0.01) / 12.0,
            2.0 * (0.09 + 0.01) / 12.0,
            2.0 * (0.09 + 0.04) / 12.0,
        ];
        for k in 0..3 {
            assert!((b[k] - want[k]).abs() < 1e-15, "box {k}");
        }
        let c = one(r#"{"type": "cylinder", "radius": 0.05, "length": 0.4}"#);
        let (axial, across) = (2.0 * 0.0025 / 2.0, 2.0 * (3.0 * 0.0025 + 0.16) / 12.0);
        assert!((c[2] - axial).abs() < 1e-15 && (c[0] - across).abs() < 1e-15);
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let laid = one(&format!(
            r#"{{"type": "cylinder", "radius": 0.05, "length": 0.4,
            "offset": {{"quaternion": [0, {h}, 0, {h}]}}}}"#
        ));
        assert!((laid[0] - axial).abs() < 1e-12 && (laid[2] - across).abs() < 1e-12);
        assert!((shape_factor(1.0, 3.0) - 3.0).abs() < 1e-15);
        assert!((shape_factor(3.0, 1.0) - 3.0).abs() < 1e-15);
        assert!(shape_factor(0.0, 1.0).is_infinite());
        assert!(
            SHAPE_INERTIA_FACTOR >= shape_factor(2.0, 1.0),
            "a factor of 2 is not warned"
        );
    }

    /// What the shape WARN compares (rung AM.15, GitHub #44's item 10, triage 0050, the page's
    /// sentence): the given inertia's diagonal alone, against the solid's about its own centre
    /// turned by the offset's rotation.  A box's own inertia given about its centre with a
    /// `com` half a metre off and the shape's offset moved there is not warned (the centre
    /// the inertia is taken about is not judged), nor are products of inertia given beside
    /// the right diagonal (they are not read); a diagonal three times off is.
    #[test]
    fn the_shape_warn_reads_the_diagonal_about_the_solids_centre() {
        let warned = |com: &str, inertia: &str| {
            let text = format!(
                r#"{{"involve_scene": 17, "bodies": [{{"name": "P", "kind": "hinge",
                "axis": [0, 0, 1], "mass": 2.0, "com": {com}, "inertia": {inertia},
                "shape": {{"type": "box", "size": [0.3, 0.2, 0.1],
                "offset": {{"position": {com}}}}}}}]}}"#
            );
            let sc = Scene::parse(&text, None).unwrap();
            let mut found = crate::Findings::default();
            super::shape(&sc.bodies[0], &mut found);
            !found.list().is_empty()
        };
        let d = [
            2.0 * (0.04 + 0.01) / 12.0,
            2.0 * (0.09 + 0.01) / 12.0,
            2.0 * (0.09 + 0.04) / 12.0,
        ];
        let diag = |k: f64| format!("[[{}, 0, 0], [0, {}, 0], [0, 0, {}]]", k * d[0], d[1], d[2]);
        assert!(!warned("[0, 0, 0]", &diag(1.0)));
        assert!(!warned("[0.5, 0, 0]", &diag(1.0)));
        let products = format!(
            "[[{}, 0.001, 0], [0.001, {}, 0], [0, 0, {}]]",
            d[0], d[1], d[2]
        );
        assert!(!warned("[0, 0, 0]", &products));
        assert!(warned("[0, 0, 0]", &diag(3.0)));
    }

    /// The margin's claim (rung AH.8's attempt 2, its verifier's defect 1):
    /// a hollow shell is within [`SHAPE_INERTIA_FACTOR`] of its solid on
    /// every axis and not warned, while a frame of four corner posts in a
    /// cube and a dense core inside a wider cylinder are past it and
    /// warned, though both are real parts.  Each inertia is the textbook's
    /// for the part, of the same mass as the solid.
    #[test]
    fn the_shape_margin_holds_shells_and_warns_frames_and_cores() {
        let solid = |shape: &str| {
            let text = format!(
                r#"{{"involve_scene": 17, "bodies": [{{"name": "P", "kind": "hinge",
                "axis": [0, 0, 1], "mass": 1.0, "shape": {shape}}}]}}"#
            );
            shape_inertia(&Scene::parse(&text, None).unwrap().bodies[0]).unwrap()
        };
        let worst = |given: [f64; 3], want: [f64; 3]| {
            (0..3)
                .map(|k| shape_factor(given[k], want[k]))
                .fold(1.0_f64, f64::max)
        };
        // a thin-walled tube of radius r and length l, its mass on its wall
        let (r, l) = (0.05_f64, 0.1_f64);
        let cyl = solid(&format!(
            r#"{{"type": "cylinder", "radius": {r}, "length": {l}}}"#
        ));
        let across = r * r / 2.0 + l * l / 12.0;
        let tube = worst([across, across, r * r], cyl);
        assert!(tube <= SHAPE_INERTIA_FACTOR, "a tube is {tube}");
        // four corner posts at (+-a/2, +-a/2) along z in an a-sided cube:
        // about z each is a^2/2 away squared; about x, a^2/4 plus the
        // post's own length's a^2/12
        let a = 0.2_f64;
        let cube = solid(&format!(r#"{{"type": "box", "size": [{a}, {a}, {a}]}}"#));
        let side = a * a / 4.0 + a * a / 12.0;
        let posts = worst([side, side, a * a / 2.0], cube);
        assert!((posts - 3.0).abs() < 1e-12 && posts > SHAPE_INERTIA_FACTOR);
        // a solid core of radius rc = 2 r / 5 and the drawn length
        let rc = 2.0 * r / 5.0;
        let core_across = (3.0 * rc * rc + l * l) / 12.0;
        let core = worst([core_across, core_across, rc * rc / 2.0], cyl);
        assert!((core - 1.0 / 0.16).abs() < 1e-9 && core > SHAPE_INERTIA_FACTOR);
        println!(
            "tube {tube:.3}, corner posts {posts:.3}, core {core:.3} \
             (SHAPE_INERTIA_FACTOR {SHAPE_INERTIA_FACTOR})"
        );
    }

    /// No solver reads a body's `shape` (rung AH.8's pass line): the
    /// counterweight lid's ladder run with the warned fixture's box and
    /// without it gives the same frames, poses and tendon arrays, value for
    /// value, and the meta beside them (both read as the ladder's file, so
    /// its path is the same); the scene's mass and inertia are
    /// the numbers given, not the shape's (whose inertia is
    /// `SHAPE_INERTIA_FACTOR x 1.05` of them, so a solver that read it would
    /// move the lid differently).  The outputs are written from these
    /// frames; `crates/scene/tests/shapes.rs` holds that no file under
    /// `crates/tendon/src` or `crates/output/src` names the shape's types.
    #[test]
    fn a_shape_is_read_by_no_solver_and_its_inertia_stays_as_given() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        // both read as the ladder's file, so the meta's `scene` (its path) is the same
        let path = root.join("tests/ladders/counterweight_lid/scene.json");
        let read = |p: &std::path::Path| {
            Scene::parse(&std::fs::read_to_string(p).unwrap(), Some(path.clone())).unwrap()
        };
        let plain = read(&path);
        let shaped = read(&fixtures().join(format!("display/shape_off/{SCENE}")));
        let (a, b) = (plain.body("Lid").unwrap(), shaped.body("Lid").unwrap());
        assert!(a.shape.is_none() && b.shape.is_some());
        assert_eq!((a.mass, a.inertia, a.com), (b.mass, b.inertia, b.com));
        let want = shape_inertia(b).unwrap();
        assert!(
            (0..3).all(|k| (want[k] / b.inertia.unwrap()[k][k] - 1.0).abs() > 0.5),
            "the shape's inertia is not the one given"
        );
        let duration = Some(0.2);
        let (ra, rb) = (
            involve_tendon::run::run(&plain, duration, None).unwrap(),
            involve_tendon::run::run(&shaped, duration, None).unwrap(),
        );
        assert!(ra.error.is_none() && !ra.traj.is_empty());
        let text = |r: &involve_tendon::run::Run| {
            format!("{:?}", (&r.traj, &r.frames, &r.traj_meta, &r.error))
        };
        assert_eq!(text(&ra), text(&rb));
        println!(
            "counterweight_lid with and without a shape: {} frames, the same to the bit",
            ra.traj.len()
        );
    }

    /// `docs/model.md` quotes the shape's factor beside its name,
    /// `SHAPE_INERTIA_FACTOR` (2), as [`DISPLAY_FIT`] is quoted.
    #[test]
    fn the_model_page_quotes_the_shape_inertia_factor() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/model.md");
        let page = std::fs::read_to_string(&p).unwrap_or_default();
        let want = format!("`SHAPE_INERTIA_FACTOR` ({SHAPE_INERTIA_FACTOR})");
        assert!(page.contains(&want), "docs/model.md quotes {want}");
    }

    /// No ladder case and no docs example draws a display WARN: the rule
    /// judges only fields the scene gives, and none gives one yet.
    #[test]
    fn no_ladder_case_or_example_draws_a_display_warn() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut n = 0;
        for dir in ["tests/ladders", "docs/examples"] {
            let Ok(rd) = std::fs::read_dir(root.join(dir)) else {
                continue;
            };
            for e in rd.flatten() {
                let p = e.path().join("scene.json");
                let Ok(sc) = Scene::load(&p) else { continue };
                let mut found = crate::Findings::default();
                super::check(&sc, &mut found);
                assert!(
                    found.list().is_empty(),
                    "{}: {:?}",
                    p.display(),
                    found.list()
                );
                n += 1;
            }
        }
        assert!(n > 50, "{n} scenes");
        println!("{n} ladder and example scenes: no display WARN");
    }

    #[test]
    fn the_fit_is_relative_and_closed() {
        assert!(fits(1.0 + DISPLAY_FIT / 2.0, 1.0));
        assert!(!fits(1.0 + 2.0 * DISPLAY_FIT, 1.0));
        assert!(fits(-0.5, -0.5));
        // a ratio typed to three significant figures fits; a tooth on 100 does not
        assert!(fits(0.333, 1.0 / 3.0));
        assert!(!fits(100.0 / 101.0, 1.0));
    }

    /// `docs/model.md` quotes the fit beside its name, `DISPLAY_FIT`
    /// (0.005): the number is not a key of `involve limits --json`, so its
    /// page's test does not hold it, and this does.
    #[test]
    fn the_model_page_quotes_the_display_fit() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/model.md");
        let page = std::fs::read_to_string(&p).unwrap_or_default();
        let want = format!("`DISPLAY_FIT` ({DISPLAY_FIT})");
        assert!(page.contains(&want), "docs/model.md quotes {want}");
    }
}
