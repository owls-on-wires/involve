//! `interference` (rung AN.12, goal-v2.0.0's item 5): two bodies' meshes
//! overlapping, at rest and at each pose of the stroke the check builds
//! ([`crate::stroke`]).
//!
//! - **WARN** a pair of bodies whose meshes pass into each other at a pose
//!   ([`involve_geom::interference::overlap`]: a face of one crossing a face
//!   of the other by more than the touch tolerance, two faces flush with both
//!   parts on the same side of them, or a vertex of one inside the other),
//!   naming the two bodies, the pose (its time) and the overlap's
//!   depth: the deepest vertex of either mesh inside the other.  A pair
//!   found at several poses keeps its deepest (the finding's severity).
//!   A WARN and not a REFUSE: a shaft through a wall, a pin that misses its
//!   bore, a block buried in the frame run and are judged as a correct
//!   scene is (the solver reads no mesh but a contact's and a stop's), so
//!   the run is not wrong, only the picture; the WARN says the parts as
//!   drawn cannot be the parts as made.
//! - Not judged: a pair a contact, a stop, a law, a pin or a slot names
//!   (`contacts[]`, `stops[]`, `laws[]`, `pins[]`, `slots[]`, either way
//!   round): those are meant to touch, and a contact's or a stop's overlap
//!   under its gap is its own class's business.  A joint's parent and child
//!   are judged: an axle drawn through its parent's bore with no clearance
//!   is a WARN, as the "pin missing its bore" fixture is.  A body with no
//!   mesh (a `shape`, or nothing) is not judged.
//!
//! The touch tolerance is the scene's `mesh_deflection` when it gives one,
//! else [`crate::clearance::TOUCH_TOL`] (1 um), as the clearance class's:
//! two faces within it of each other touch, they do not cross.
//!
//! **What it cannot see** (`docs/model.md`, "The design check"): the depth
//! is a vertex's, so two thin shells, or two long faces, passing through
//! each other between their vertices are found by their crossing faces, and
//! two parts drawn in one place by their flush faces, and both are reported
//! with the depth unmeasured; and a depth is never more than the overlap's
//! own.
//!
//! **Cost.** A pair whose relative pose is the same, bit for bit, as at a
//! pose already judged (two fixed bodies, two bodies on one chain that does
//! not bend between them) is judged once.  The meshes' hierarchies are the
//! ones [`crate::queries`] built for the clearance class; the walk stops at
//! the first crossing, and the depth is measured only for a pair that
//! overlaps.  Regions: `<body a>|<body b>`, in the bodies' order.

use std::collections::{HashMap, HashSet};

use involve_geom::interference::overlap;
use involve_geom::mesh::MeshQuery;
use involve_geom::num::{rowmat, sub};
use involve_geom::pose::Pose;
use involve_scene::Scene;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, at_mm, mm};

/// The pairs of body indices the scene's contacts, stops, laws, pins and
/// slots name (the lower index first).
fn named_pairs(scene: &Scene) -> HashSet<(usize, usize)> {
    let index: HashMap<&str, usize> = scene
        .bodies
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i))
        .collect();
    let mut names: Vec<(&str, &str)> = Vec::new();
    for s in &scene.scenario.stops {
        names.push((&s.body_a, &s.body_b));
    }
    for c in &scene.scenario.contacts {
        names.push((&c.body_a, &c.body_b));
    }
    if let Some(t) = &scene.tendons {
        for l in &t.laws {
            names.push((&l.body_a, &l.body_b));
        }
        for p in &t.pins {
            names.push((&p.body_a, &p.body_b));
        }
        for s in &t.slots {
            names.push((&s.body_a, &s.body_b));
        }
    }
    names
        .into_iter()
        .filter_map(|(a, b)| {
            let (i, j) = (*index.get(a)?, *index.get(b)?);
            Some((i.min(j), i.max(j)))
        })
        .collect()
}

/// The pose taking body j's frame into body i's: `R_i^T (R_j x + p_j - p_i)`.
fn relative(pi: &Pose, pj: &Pose) -> Pose {
    let r: [[f64; 3]; 3] = std::array::from_fn(|c| {
        let col = [pj.r[0][c], pj.r[1][c], pj.r[2][c]];
        rowmat(col, &pi.r)
    });
    // r holds the columns of R_i^T R_j: transposed into rows
    let r: [[f64; 3]; 3] =
        std::array::from_fn(|row: usize| std::array::from_fn(|c: usize| r[c][row]));
    Pose {
        r,
        p: rowmat(sub(pj.p, pi.p), &pi.r),
    }
}

/// The relative pose's bits, the cache's key.
fn bits(p: &Pose) -> [u64; 12] {
    let mut k = [0u64; 12];
    for (n, x) in p.r.iter().flatten().chain(p.p.iter()).enumerate() {
        k[n] = x.to_bits();
    }
    k
}

/// The `interference` findings over the stroke's poses (module doc); `tol`
/// the touch tolerance.
pub fn check(
    scene: &Scene,
    st: &Stroke,
    meshes: &[Option<MeshQuery>],
    tol: f64,
    found: &mut Findings,
) {
    let exempt = named_pairs(scene);
    let names: Vec<&str> = st.model.bodies.iter().map(|b| b.name.as_str()).collect();
    let mut seen: HashSet<(usize, usize, [u64; 12])> = HashSet::new();
    let pairs: Vec<(usize, usize)> = (0..meshes.len())
        .flat_map(|i| (i + 1..meshes.len()).map(move |j| (i, j)))
        .filter(|&(i, j)| meshes[i].is_some() && meshes[j].is_some())
        .filter(|p| !exempt.contains(p))
        .collect();
    for (k, pose) in st.poses.iter().enumerate() {
        for &(i, j) in &pairs {
            let (Some(a), Some(b)) = (&meshes[i], &meshes[j]) else {
                continue;
            };
            let (Some(pi), Some(pj)) = (pose.poses.get(i), pose.poses.get(j)) else {
                continue;
            };
            let rel = relative(pi, pj);
            if !seen.insert((i, j, bits(&rel))) {
                continue;
            }
            let Some(o) = overlap(a, b, &rel, tol) else {
                continue;
            };
            let (na, nb) = (names[i], names[j]);
            // the first pose is rest ([`Stroke::poses`])
            let when = if k == 0 {
                "at rest".to_string()
            } else {
                format!("at the stroke's pose t = {} s", pose.t)
            };
            let depth = o.depth();
            let how = match (o.crossing, o.deepest) {
                (_, Some(d)) => {
                    let (inner, outer) = if d.of_b { (nb, na) } else { (na, nb) };
                    format!(
                        "{inner}'s vertex at {} (its frame) is {} inside {outer}",
                        at_mm(d.point),
                        mm(d.depth)
                    )
                }
                (Some(_), None) if o.flush => "faces of the two lie flat on each other with both \
                                               parts on the same side of them and no vertex of \
                                               either inside the other (two parts drawn in one \
                                               place, or flush and shifted): the depth is not \
                                               measured, the check's limit"
                    .to_string(),
                (Some(_), None) => "their faces cross with no vertex of either inside the other \
                                    (two thin walls or long faces passing through each other): \
                                    the depth is not measured, the check's limit"
                    .to_string(),
                (None, None) => "one lies inside the other".to_string(),
            };
            // no vertex inside: "0.000 mm deep" would read as no overlap
            let deep = if o.deepest.is_some() {
                format!("{} deep", mm(depth))
            } else {
                "the depth unmeasured".to_string()
            };
            let reason = format!(
                "{na}'s and {nb}'s meshes overlap {when}, {deep}: {how}; no contact, stop, law, \
                 pin or slot names the pair"
            );
            let adjust = format!(
                "move or reshape {na} or {nb} so their parts do not pass into each other \
                 at this pose{}; or, if they are meant to bear on each other, give the pair a \
                 contact or a stop",
                if o.deepest.is_some() {
                    format!(" (by {} now)", mm(depth))
                } else {
                    String::new()
                }
            );
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Interference,
                    format!("{na}|{nb}"),
                    reason,
                )
                .body(na)
                .at(pose.t)
                .adjust(adjust)
                // a crossing with no depth measured still outranks none
                .severity(depth + f64::MIN_POSITIVE),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::relative;
    use crate::clearance::TOUCH_TOL;
    use crate::{Class, design_check, meshes};
    use involve_geom::pose::Pose;
    use involve_scene::Scene;

    /// The fixture `tests/design/interference/<name>` (made by its
    /// `make.py`, the report scenes by `involve migrate`).
    fn fixture(name: &str) -> Scene {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design/interference")
            .join(name)
            .join("scene.json");
        Scene::load(&p).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    /// Body `name`'s mesh's extent along axis k: (least, most), in its frame.
    fn extent(sc: &Scene, name: &str, k: usize) -> (f64, f64) {
        let i = sc.bodies.iter().position(|b| b.name == name).unwrap();
        let m = meshes(sc).unwrap()[i].clone().unwrap();
        let lo = m
            .vertices
            .iter()
            .map(|v| v[k])
            .fold(f64::INFINITY, f64::min);
        let hi = m
            .vertices
            .iter()
            .map(|v| v[k])
            .fold(f64::NEG_INFINITY, f64::max);
        (lo, hi)
    }

    /// The one interference finding of a scene: (region, t, depth).
    fn found(sc: &Scene) -> Vec<(String, f64, f64)> {
        design_check(sc)
            .unwrap()
            .findings
            .iter()
            .filter(|f| f.class == Class::Interference)
            .map(|f| (f.region.clone(), f.t, f.severity - f64::MIN_POSITIVE))
            .collect()
    }

    /// Rung AN.12's pass line: each WARN fixture's depth is the overlap
    /// derived from its parts (their meshes' extents and their bodies'
    /// positions, read here), within the scene's mesh tolerance (its
    /// `mesh_deflection`, else the touch tolerance the check uses); the
    /// pose is the one the overlap is deepest at; the clean fixtures have
    /// no finding.
    #[test]
    fn each_fixtures_depth_is_its_derived_overlap() {
        let tol = |sc: &Scene| sc.mesh_deflection.filter(|m| *m > 0.0).unwrap_or(TOUCH_TOL);
        // the shaft's mid ring on the wall's mid-plane: half the wall's thickness (x)
        let sc = fixture("shaft_through_wall");
        let (lo, hi) = extent(&sc, "Frame", 0);
        let want = (hi - lo) / 2.0;
        let got = found(&sc);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, "Frame|Shaft");
        assert!(got[0].1 <= 0.0, "deepest at rest: {got:?}");
        assert!(
            (got[0].2 - want).abs() <= tol(&sc),
            "{got:?} against {want}"
        );
        // the pin's mid ring on the boss's mid-plane: half the boss's thickness (z)
        let sc = fixture("pin_missing_bore");
        let (lo, hi) = extent(&sc, "Frame", 2);
        let want = (hi - lo) / 2.0;
        let got = found(&sc);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, "Frame|Pin");
        assert!(
            (got[0].2 - want).abs() <= tol(&sc),
            "{got:?} against {want}"
        );
        // the arm's end past the block's face at the last pose: its length less the face's y
        let sc = fixture("arm_into_block");
        let arm_l = extent(&sc, "Arm", 0).1;
        let face = extent(&sc, "Frame", 1).0;
        let want = arm_l - face;
        let got = found(&sc);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, "Frame|Arm");
        assert!((got[0].1 - sc.scenario.duration).abs() < 1e-12, "{got:?}");
        assert!(
            (got[0].2 - want).abs() <= tol(&sc),
            "{got:?} against {want}"
        );
        // report 0052's Anchor, a cube in the left wall: the wall's two faces are the frame's
        // vertex planes in y nearest the cube's centre on either side (its mesh's 7.5 and 4.5 mm
        // off the slot's middle); the nearer of them to the centre, less the cube's half-size
        let sc = fixture("trigger_0052");
        let fi = sc.bodies.iter().position(|b| b.name == "Frame").unwrap();
        let frame = meshes(&sc).unwrap()[fi].clone().unwrap();
        let ay = sc
            .bodies
            .iter()
            .find(|b| b.name == "Anchor")
            .unwrap()
            .position[1];
        let below = frame
            .vertices
            .iter()
            .map(|v| v[1])
            .filter(|y| *y < ay)
            .fold(f64::NEG_INFINITY, f64::max);
        let above = frame
            .vertices
            .iter()
            .map(|v| v[1])
            .filter(|y| *y > ay)
            .fold(f64::INFINITY, f64::min);
        let half = extent(&sc, "Anchor", 1).1;
        let want = (ay - below).min(above - ay) - half;
        let got = found(&sc);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, "Frame|Anchor");
        assert!(
            (got[0].2 - want).abs() <= tol(&sc),
            "{got:?} against {want}"
        );
        for clean in ["shaft_short", "pin_in_bore", "cordless_0051"] {
            assert!(found(&fixture(clean)).is_empty(), "{clean}");
        }
    }

    /// Rung AN.12's third attempt (the verifier's defect 1): a block buried
    /// in the wall with one face flush is warned at half the wall's
    /// thickness (its inner face on the wall's mid-plane), whichever of its
    /// vertices its STL lists first; a part drawn in the wall's place is
    /// warned with the depth unmeasured, by its flush faces.
    #[test]
    fn a_flush_block_or_two_parts_in_one_place_are_warned() {
        for name in ["block_flush_first_on_face", "block_flush_first_inside"] {
            let sc = fixture(name);
            let (lo, hi) = extent(&sc, "Frame", 0);
            let want = (hi - lo) / 2.0;
            let got = found(&sc);
            assert_eq!(got.len(), 1, "{name}: {got:?}");
            assert_eq!(got[0].0, "Frame|Block", "{name}");
            assert!(got[0].1 <= 0.0, "{name}: at rest: {got:?}");
            assert!(
                (got[0].2 - want).abs() <= TOUCH_TOL,
                "{name}: {got:?} against {want}"
            );
        }
        // the first fixture's STL lists a vertex on the flush face first: the case the
        // first vertex alone missed
        let sc = fixture("block_flush_first_on_face");
        let bi = sc.bodies.iter().position(|b| b.name == "Block").unwrap();
        let first = meshes(&sc).unwrap()[bi].clone().unwrap().vertices[0];
        assert!(
            (first[0] - extent(&sc, "Frame", 0).0).abs() < 1e-12,
            "{first:?}"
        );
        let sc = fixture("parts_coincident");
        let rows: Vec<_> = design_check(&sc)
            .unwrap()
            .findings
            .into_iter()
            .filter(|f| f.class == Class::Interference)
            .collect();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].region, "Frame|Part");
        assert!(
            rows[0].reason.contains("the depth unmeasured"),
            "{}",
            rows[0].reason
        );
        assert!(
            rows[0].reason.contains("lie flat on each other"),
            "{}",
            rows[0].reason
        );
    }

    /// A pair a contact names is not judged: report 0052's scene, its
    /// stroke and meshes as the check builds them, judged with and without a
    /// contact between Frame and Anchor added to the scene the names are read
    /// from (the pair is what counts, not the contact's guides).
    #[test]
    fn a_pair_a_contact_names_is_not_judged() {
        let sc = fixture("trigger_0052");
        let st = crate::stroke::Stroke::new(&sc).unwrap().unwrap();
        let mq = crate::queries(&meshes(&sc).unwrap());
        let judge = |names: &Scene| {
            let mut f = crate::Findings::default();
            super::check(names, &st, &mq, TOUCH_TOL, &mut f);
            f.list()
                .iter()
                .map(|x| x.region.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(judge(&sc), ["Frame|Anchor"]);
        let mut named = sc.clone();
        let mut c = named.scenario.contacts[0].clone();
        c.name = "anchor_in_wall".into();
        c.body_a = "Anchor".into();
        c.body_b = "Frame".into();
        named.scenario.contacts.push(c);
        assert!(judge(&named).is_empty());
    }

    /// The relative pose takes a point of body j's frame to the same world
    /// point seen in body i's frame.
    #[test]
    fn the_relative_pose_is_the_world_seen_from_body_i() {
        let (c, s) = (0.6f64, 0.8f64);
        let pi = Pose {
            r: [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
            p: [0.1, -0.2, 0.3],
        };
        let pj = Pose {
            r: [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
            p: [-0.4, 0.5, 0.05],
        };
        let x = [0.01, 0.02, -0.03];
        let world = pj.point(x);
        let rel = relative(&pi, &pj).point(x);
        let back = pi.point(rel);
        for k in 0..3 {
            assert!((back[k] - world[k]).abs() < 1e-15, "{back:?} {world:?}");
        }
    }
}
