//! `plausible` and `units` (GOAL.md's V.7 scope, classes 8 and 9): the
//! numbers a scene states, each against a documented range.  Every finding
//! here is a WARN: a number outside its range may be right (a lead weight,
//! a rubber cord), but more often it is a slip - a unit, a digit, a field
//! from another part.
//!
//! Each range's reason is at its constant.  The scene's reader has already
//! refused what cannot be computed with (V.3's `validate::LIMITS`: a NaN, a
//! negative mass, a kilometre); these ranges are the narrower ones of a
//! maker's mechanism.

use involve_geom::num::{V3, cross, dot, norm, sub};
use involve_scene::Scene;
use involve_scene::stl::Mesh;
use involve_scene::tendons::NodeKind;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// A body's mass (kg): 10 mg (a printed clip) to a tonne (past anything a
/// person lifts into a mechanism).
pub const MASS: (f64, f64) = (1e-5, 1e3);
/// A body's mass over its mesh's volume (kg/m^3): foam to past tungsten.
/// A mesh in millimetres read as metres is 10^9 too large a volume, a mass
/// in grams 10^3 too large a mass: both land far outside.
pub const DENSITY: (f64, f64) = (50.0, 25_000.0);
/// A cord's modulus, EA over its section (Pa): rubber to steel.
pub const MODULUS: (f64, f64) = (1e6, 4e11);
/// A cord's breaking stress, `break_load` over its section (Pa): a weak
/// elastic to the strongest fibres (UHMWPE about 3.5 `GPa`).
pub const STRENGTH: (f64, f64) = (1e6, 6e9);
/// A friction coefficient: dry pairs between 0 and 1 (few exceed it; a
/// coefficient over 1 is more often a typed angle or percentage).
pub const MU: (f64, f64) = (0.0, 1.0);
/// The relative slack of the inertia's triangle inequality (a tensor
/// rounded to its printed digits).
pub const TRIANGLE_SLACK: f64 = 1e-9;

/// A mesh's size across (m): 0.1 mm to 10 m.  Outside, the mesh is most
/// likely in other units (millimetres read as metres is 1000 times too
/// big).
pub const MESH_SIZE: (f64, f64) = (1e-4, 10.0);
/// A span's longest (m): a maker's cord is under 10 m.
pub const SPAN_MAX: f64 = 10.0;
/// A cord's diameter (m): 10 um (a fibre) to 50 mm (a rope).
pub const DIAMETER: (f64, f64) = (1e-5, 0.05);
/// A wrap's or a drum's radius (m): at most a metre.
pub const RADIUS_MAX: f64 = 1.0;
/// Gravity (m/s^2): 0, or within 5 % of standard gravity 9.81.
pub const GRAVITY: (f64, f64) = (9.81, 0.05);

/// Outside [lo, hi] (a NaN is outside).
fn outside(x: f64, (lo, hi): (f64, f64)) -> bool {
    !(lo..=hi).contains(&x)
}

/// A mesh's enclosed volume (m^3), by the divergence theorem over its
/// faces (its sign the winding's).
fn volume(m: &Mesh) -> f64 {
    let v = |i: u32| m.vertices.get(i as usize).copied().unwrap_or([0.0; 3]);
    m.faces
        .iter()
        .map(|f| dot(v(f[0]), cross(v(f[1]), v(f[2]))) / 6.0)
        .sum::<f64>()
        .abs()
}

/// A mesh's box (lo, hi); None without vertices.
fn bbox(m: &Mesh) -> Option<(V3, V3)> {
    let first = *m.vertices.first()?;
    let (mut lo, mut hi) = (first, first);
    for v in &m.vertices {
        for k in 0..3 {
            lo[k] = lo[k].min(v[k]);
            hi[k] = hi[k].max(v[k]);
        }
    }
    Some((lo, hi))
}

/// The eigenvalues of a symmetric 3 x 3 matrix, ascending (the
/// trigonometric solution of its characteristic cubic).
fn eigen_sym(a: &[[f64; 3]; 3]) -> [f64; 3] {
    let p1 = a[0][1].powi(2) + a[0][2].powi(2) + a[1][2].powi(2);
    let tr = (a[0][0] + a[1][1] + a[2][2]) / 3.0;
    if p1 == 0.0 {
        let mut e = [a[0][0], a[1][1], a[2][2]];
        e.sort_by(f64::total_cmp);
        return e;
    }
    let p2 = (a[0][0] - tr).powi(2) + (a[1][1] - tr).powi(2) + (a[2][2] - tr).powi(2) + 2.0 * p1;
    let p = (p2 / 6.0).sqrt();
    let b: [[f64; 3]; 3] = std::array::from_fn(|i| {
        std::array::from_fn(|j| (a[i][j] - if i == j { tr } else { 0.0 }) / p)
    });
    let det = b[0][0] * (b[1][1] * b[2][2] - b[1][2] * b[2][1])
        - b[0][1] * (b[1][0] * b[2][2] - b[1][2] * b[2][0])
        + b[0][2] * (b[1][0] * b[2][1] - b[1][1] * b[2][0]);
    let phi = (det / 2.0).clamp(-1.0, 1.0).acos() / 3.0;
    let e1 = tr + 2.0 * p * phi.cos();
    let e3 = tr + 2.0 * p * (phi + 2.0 * std::f64::consts::PI / 3.0).cos();
    let e2 = 3.0 * tr - e1 - e3;
    let mut e = [e1, e2, e3];
    e.sort_by(f64::total_cmp);
    e
}

/// `plausible` and `units` on the scene's bodies, cords, friction and
/// gravity.
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the scene's numbers in the order the scope lists them"
)]
pub fn check(scene: &Scene, meshes: &[Option<Mesh>], found: &mut Findings) {
    let warn =
        |class, region: String, reason: String| Finding::new(Level::Warn, class, region, reason);
    for (bi, b) in scene.bodies.iter().enumerate() {
        let mq = meshes.get(bi).and_then(Option::as_ref);
        if let Some((lo, hi)) = mq.and_then(bbox) {
            let size = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
            if outside(size, MESH_SIZE) {
                found.add(
                    warn(
                        Class::Units,
                        format!("body {}/mesh", b.name),
                        format!(
                            "its mesh is {size:.6e} m across, outside {:e} - {:e} m: is it in \
                             millimetres, or metres read as millimetres?",
                            MESH_SIZE.0, MESH_SIZE.1
                        ),
                    )
                    .body(&b.name),
                );
            }
        }
        let Some(m) = b.mass else { continue };
        if outside(m, MASS) {
            found.add(
                warn(
                    Class::Plausible,
                    format!("body {}/mass", b.name),
                    format!(
                        "its mass {m:e} kg is outside {:e} - {:e} kg",
                        MASS.0, MASS.1
                    ),
                )
                .body(&b.name),
            );
        }
        if let Some(mq) = mq {
            let v = volume(mq);
            if v > 0.0 && outside(m / v, DENSITY) {
                found.add(
                    warn(
                        Class::Plausible,
                        format!("body {}/density", b.name),
                        format!(
                            "its mass over its mesh's volume is {:.4e} kg/m^3 ({m:e} kg in \
                             {v:.4e} m^3), outside {:e} - {:e}: the mass, or the mesh's units",
                            m / v,
                            DENSITY.0,
                            DENSITY.1
                        ),
                    )
                    .body(&b.name),
                );
            }
        }
        if let Some(i) = &b.inertia {
            let e = eigen_sym(i);
            let bad_tri = e[2] > (e[0] + e[1]) * (1.0 + TRIANGLE_SLACK);
            if e[0] <= 0.0 || bad_tri {
                found.add(
                    warn(
                        Class::Plausible,
                        format!("body {}/inertia", b.name),
                        format!(
                            "its principal moments {:.4e}, {:.4e}, {:.4e} kg m^2 are not a \
                             body's: each must be positive and at most the sum of the other two",
                            e[0], e[1], e[2]
                        ),
                    )
                    .body(&b.name),
                );
            } else if let Some(mq) = mq
                && m > 0.0
            {
                let com: V3 = b.com.unwrap_or([0.0; 3]);
                let reach = mq
                    .vertices
                    .iter()
                    .map(|v| norm(sub(*v, com)))
                    .fold(0.0, f64::max);
                let k = (e[2] / m).sqrt();
                if k > reach * (1.0 + TRIANGLE_SLACK) {
                    found.add(
                        warn(
                            Class::Plausible,
                            format!("body {}/inertia", b.name),
                            format!(
                                "its radius of gyration sqrt(Imax / m) = {} is past its mesh's \
                                 farthest point from its centre of mass, {}: the inertia or the \
                                 mass is off",
                                mm(k),
                                mm(reach)
                            ),
                        )
                        .body(&b.name),
                    );
                }
            }
        }
    }
    // cords: the tendon mode's and the particle solver's
    let mut cords: Vec<(&str, f64, f64, Option<f64>)> = scene
        .cables
        .iter()
        .map(|c| (c.name.as_str(), c.diameter, c.ea, c.break_load))
        .collect();
    if let Some(t) = &scene.tendons {
        cords.extend(
            t.cables
                .iter()
                .map(|c| (c.name.as_str(), c.diameter, c.ea, c.break_load)),
        );
    }
    for (name, d, ea, brk) in cords {
        if outside(d, DIAMETER) {
            found.add(
                warn(
                    Class::Units,
                    format!("cable {name}/diameter"),
                    format!(
                        "its diameter {} is outside {} - {}",
                        mm(d),
                        mm(DIAMETER.0),
                        mm(DIAMETER.1)
                    ),
                )
                .cable(name),
            );
        }
        let area = std::f64::consts::PI * d * d / 4.0;
        let e = ea / area;
        if outside(e, MODULUS) {
            found.add(
                warn(
                    Class::Plausible,
                    format!("cable {name}/EA"),
                    format!(
                        "EA {ea:e} N over its section ({:.4e} m^2) is a modulus of {e:.4e} Pa, \
                         outside {:e} - {:e} (rubber to steel)",
                        area, MODULUS.0, MODULUS.1
                    ),
                )
                .cable(name),
            );
        }
        if let Some(brk) = brk {
            let s = brk / area;
            if outside(s, STRENGTH) {
                found.add(
                    warn(
                        Class::Plausible,
                        format!("cable {name}/break_load"),
                        format!(
                            "break_load {brk:e} N over its section is {s:.4e} Pa, outside \
                             {:e} - {:e}",
                            STRENGTH.0, STRENGTH.1
                        ),
                    )
                    .cable(name),
                );
            }
        }
    }
    for f in &scene.friction {
        if outside(f.mu, MU) {
            found.add(warn(
                Class::Plausible,
                format!("friction {}|{}", f.a, f.b),
                format!("mu {} is outside {} - {}", f.mu, MU.0, MU.1),
            ));
        }
    }
    if let Some(t) = &scene.tendons {
        for j in &t.joints {
            if let Some(mu) = j.mu
                && outside(mu, MU)
            {
                found.add(
                    warn(
                        Class::Plausible,
                        format!("joint {}/mu", j.body),
                        format!("mu {mu} is outside {} - {}", MU.0, MU.1),
                    )
                    .body(&j.body),
                );
            }
        }
        for c in &t.cables {
            for (k, n) in c.nodes.iter().enumerate() {
                let r = match &n.kind {
                    NodeKind::Wrap { radius, .. } | NodeKind::Drum { radius, .. } => *radius,
                    _ => continue,
                };
                if r > RADIUS_MAX {
                    found.add(
                        warn(
                            Class::Units,
                            format!("{}/node {k}", c.name),
                            format!("its radius {r} m is over {RADIUS_MAX} m"),
                        )
                        .cable(&c.name)
                        .body(&n.body),
                    );
                }
            }
        }
    }
    let g = norm(scene.scenario.gravity);
    if g != 0.0 && (g - GRAVITY.0).abs() > GRAVITY.1 * GRAVITY.0 {
        found.add(warn(
            Class::Units,
            "gravity".into(),
            format!(
                "its magnitude {g:.4} m/s^2 is neither 0 nor within {:.0} % of {} m/s^2: is it in \
                 mm/s^2?",
                GRAVITY.1 * 100.0,
                GRAVITY.0
            ),
        ));
    }
}

/// `units` on the routes at rest: a span longer than [`SPAN_MAX`].
pub fn spans(st: &Stroke, found: &mut Findings) {
    let Some(rest) = st.poses.first() else { return };
    for (c, geo) in st.model.cables.iter().zip(&rest.geo) {
        for sp in &geo.spans {
            if sp.len > SPAN_MAX {
                found.add(
                    Finding::new(
                        Level::Warn,
                        Class::Units,
                        format!("{}/segment {}", c.name, sp.j),
                        format!("the span is {} m long, over {SPAN_MAX} m", sp.len),
                    )
                    .cable(&c.name),
                );
            }
        }
    }
}
