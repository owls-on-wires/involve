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
//!
//! Lengths in millimetres, as every finding prints them.

use involve_geom::consts::MESH_FIT;
use involve_geom::num::{add, cross, dot, matvec, norm, sub};
use involve_geom::pose::quat_mat;
use involve_scene::tendons::{CouplingRatio, TendonCoupling, TendonPin};
use involve_scene::validate::PIN_GAP;
use involve_scene::{Kind, Scene};

use crate::{Class, Finding, Findings, Level, mm};

/// The share by which a display field may differ from what the solver's
/// fields make of it (rung AH.4): a ratio typed to three significant
/// figures (0.333 for a third is 1e-3 off) fits, and one tooth more or less
/// on a gear of under 200 teeth does not.  Not a value of `involve limits
/// --json`, so `docs/model.md` quotes it beside this name, held by
/// `the_model_page_quotes_the_display_fit`.
pub const DISPLAY_FIT: f64 = 0.005;

/// Whether `x` is `want` within [`DISPLAY_FIT`] of `want`.
#[must_use]
pub fn fits(x: f64, want: f64) -> bool {
    (x - want).abs() <= DISPLAY_FIT * want.abs()
}

/// The display fields' WARNs (module doc).
pub fn check(scene: &Scene, found: &mut Findings) {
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
    use super::{DISPLAY_FIT, fits};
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
        let cases: [(&str, &str, Class, &str); 5] = [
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
        assert_eq!(n, 2 * 5, "the five pairs' files");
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
