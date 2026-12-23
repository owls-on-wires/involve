//! The start checks against the check oracle's answers on workspace scenes
//! with every guide kind and particle cables (frozen in
//! `reference/oracles/check` with its scenes; its `index.orig.json` as made;
//! the reference set's refusals are all `face` guides): `path_invalid`'s
//! events.csv text equal to the byte, every guide's samples and every
//! particle cable's particles equal to the bit (a position-weighted sum of
//! their float64 bit patterns), and - since 1.0.0 changed the rule - no
//! guide refused by `guides_on_mesh` that the oracle's stricter rule
//! passed.
//!
//! Provenance: the oracle was made by the first engine (the earlier Python
//! program's start checks) on 2026-11-10; its `index.orig.json` records the
//! date it was made.
//!
//! The oracle is part of the reference set (1.0.0: its paths relative
//! to `reference/`; three derived scenes named their meshes by absolute
//! path and were written again with relative ones, their size and digest
//! as frozen kept under `frozen`).  Without the set (the fast tier) the
//! test is skipped.  A scene that is not the one the oracle describes fails
//! by name: its size, or its content when its modification time differs
//! (`fresh`, the scene oracle's rule since 1.20.0).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::PathBuf;

use involve_monitors::check::{guides_on_mesh_warned, particles, path_invalid};
use involve_monitors::guides::{compile, curvature_radius, sample};
use involve_output::events::events_csv;
use involve_scene::Scene;
use involve_scene::json::{Json, loads};

/// The reference set's root and the oracle's index, or `None` in the fast
/// tier.
fn oracle() -> Option<(PathBuf, Json)> {
    let root = involve_testkit::reference("the check oracle")?;
    let p = root.join("oracles/check/index.json");
    let t = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    Some((root.clone(), loads(&t).expect("the oracle's index.json")))
}

/// `sum_i` `bits_i` * (i * 0x9E3779B97F4A7C15 + 1) mod 2^64 (the oracle's digest).
fn digest(v: impl IntoIterator<Item = f64>) -> u64 {
    v.into_iter().enumerate().fold(0u64, |acc, (i, x)| {
        acc.wrapping_add(
            x.to_bits().wrapping_mul(
                (i as u64)
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    .wrapping_add(1),
            ),
        )
    })
}

/// Whether the scene at `path` is the one the index entry `e` describes:
/// its size equal to the entry's `size` (else "changed since the oracle was
/// made (its size)"), then its modification time equal to the entry's
/// `mtime` to the microsecond or, when it differs, its sha256 equal to the
/// entry's `sha256` (else "... (its content)").
///
/// The rule and the wording are the scene oracle's `fresh`
/// (`crates/scene/tests/oracle.rs`). 1.20.0 gave this guard
/// the sha256 fallback: it demanded the mtime alone (within 1e-5 s), and
/// the reference set CI's weekly full tier unpacks from the release
/// archive carries one fixed mtime on every file
/// (`tools/pack_reference.sh` packs with `--mtime='2026-01-01 00:00Z'`), so
/// on the runner the mtime never matched and the scheduled full tier had
/// never passed. The mtime stays as the cheap first test for a checkout
/// that holds the files as made; the sha256 decides otherwise.
fn fresh(path: &str, e: &Json) -> Result<(), String> {
    let md = std::fs::metadata(path).map_err(|err| format!("{path}: gone ({err})"))?;
    // the size compared as the integer it is (the index writes it as one)
    let size = match e.get("size") {
        Some(Json::Int(i)) => u64::try_from(*i).ok(),
        _ => None,
    }
    .expect("size, a whole number of bytes");
    if md.len() != size {
        return Err(format!(
            "{path}: changed since the oracle was made (its size)"
        ));
    }
    let mtime = md
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    // The index's mtime is a float of seconds (`st_mtime`): at ~1.8e9 s an f64's
    // ulp is 2^-22 s (2.4e-7), so the same file's two readings agree well
    // inside a microsecond; one that misses by rounding only costs the
    // sha256 read below, never a wrong verdict.
    let mt = e.get("mtime").and_then(Json::as_f64).expect("mtime");
    if (mtime - mt).abs() >= 1e-6 {
        let bytes = std::fs::read(path).map_err(|err| format!("{path}: unreadable ({err})"))?;
        if e.get("sha256").and_then(Json::as_str) != Some(involve_testkit::sha256(&bytes).as_str())
        {
            return Err(format!(
                "{path}: changed since the oracle was made (its content)"
            ));
        }
    }
    Ok(())
}

fn want_u64(j: &Json, k: &str) -> u64 {
    j.get(k).and_then(Json::as_str).expect(k).parse().expect(k)
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order the oracle made its answers; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn start_checks_equal_python_on_every_guide_kind_and_particle_cables() {
    let Some((root, ix)) = oracle() else { return };
    let Some(Json::Array(scenes)) = ix.get("scenes") else {
        panic!("index.json: no scenes")
    };
    assert!(!scenes.is_empty());
    let (mut n_guides, mut n_cables, mut n_events) = (0, 0, 0);
    for e in scenes {
        let path = root.join(e.get("path").and_then(Json::as_str).expect("path"));
        let path = path.to_str().expect("a UTF-8 path");
        if let Err(why) = fresh(path, e) {
            panic!("{why}: not the scene the check oracle describes (tools/check_reference.sh)");
        }
        let sc = Scene::load(path).unwrap_or_else(|err| panic!("{path}: {err}"));
        // the samples of every guide, to the bit
        let Some(Json::Array(gs)) = e.get("guides") else {
            panic!("guides")
        };
        let mut k = 0;
        for b in &sc.bodies {
            for (i, g) in b.guides.iter().enumerate() {
                let w = &gs[k];
                k += 1;
                assert_eq!(w.get("body").and_then(Json::as_str), Some(b.name.as_str()));
                let cg = compile(g);
                let sp = sc.solver.spacing;
                let defl = sc.mesh_deflection.unwrap();
                let r = curvature_radius(&cg);
                let step = if r.is_finite() {
                    sp.min((8.0 * r * defl).powf(0.5))
                } else {
                    sp
                };
                let along = (cg.code == involve_monitors::guides::Code::Helix)
                    .then(|| sp.min((8.0 * cg.r * defl).powf(0.5)));
                let (x, n) = sample(&cg, step, along).unwrap();
                let what = format!("{path}: body {} guide {i} ({})", b.name, g.kind());
                assert_eq!(
                    x.len() as f64,
                    w.get("n").and_then(Json::as_f64).unwrap(),
                    "{what}: sample count"
                );
                if let Some(Json::Array(f)) = w.get("first") {
                    let f: Vec<f64> = f.iter().map(|v| v.as_f64().unwrap()).collect();
                    assert_eq!(x[0].to_vec(), f, "{what}: first sample");
                }
                assert_eq!(
                    digest(x.iter().flatten().copied()),
                    want_u64(w, "x"),
                    "{what}: the samples' bits"
                );
                assert_eq!(
                    digest(n.iter().flatten().copied()),
                    want_u64(w, "nrm"),
                    "{what}: the normals' bits"
                );
                n_guides += 1;
            }
        }
        assert_eq!(k, gs.len(), "{path}: guide count");
        // the particles of every particle cable, to the bit
        let Some(Json::Array(cs)) = e.get("cables") else {
            panic!("cables")
        };
        assert_eq!(cs.len(), sc.cables.len());
        for (c, w) in sc.cables.iter().zip(cs) {
            let (x, s, r) = particles(&sc, c).unwrap();
            let what = format!("{path}: cable {}", c.name);
            assert_eq!(
                x.len() as f64,
                w.get("n").and_then(Json::as_f64).unwrap(),
                "{what}: particle count"
            );
            assert_eq!(
                digest(x.iter().flatten().copied()),
                want_u64(w, "x"),
                "{what}: positions"
            );
            assert_eq!(
                digest(s.iter().copied()),
                want_u64(w, "s"),
                "{what}: arc positions"
            );
            assert_eq!(digest(r.iter().copied()), want_u64(w, "r"), "{what}: radii");
            n_cables += 1;
        }
        // the checks' events, to the byte
        let t0 = std::time::Instant::now();
        let pi = path_invalid(&sc).unwrap();
        let t_pi = t0.elapsed().as_secs_f64();
        assert_eq!(
            events_csv(&pi),
            e.get("path_invalid").and_then(Json::as_str).unwrap(),
            "{path}: path_invalid"
        );
        let py = e.get("seconds").unwrap();
        let py_pi = py.get("path_invalid").and_then(Json::as_f64).unwrap();
        n_events += pi.len();
        // the derived scenes (a body moved off its pose) ask path_invalid only: their guides,
        // in the body frame, are the base scene's
        match e.get("guides_on_mesh").and_then(Json::as_str) {
            Some(want) => {
                // since 1.0.0 guides_on_mesh judges a guide against its own mesh's
                // tessellation (a derived deflection D >= the declared d, and a coverage rule),
                // where the oracle held every sample within 2 d.  The oracle's verdicts are no
                // longer the answer, but they bound it: a guide the oracle passed has every
                // sample within 2 d <= 2 D, so it is on, covered and touching under the new rule
                // too - Involve refuses no guide the oracle passed.  Where the oracle refused, the
                // new verdict is printed (r4's fine drum is judged at its helix facets' own D).
                let t0 = std::time::Instant::now();
                let (go, warned) = guides_on_mesh_warned(&sc).unwrap();
                let t_go = t0.elapsed().as_secs_f64();
                let refused_by_python: Vec<(String, String)> = want
                    .lines()
                    .skip(1)
                    .map(|l| {
                        let f: Vec<&str> = l.splitn(4, ',').collect();
                        let guide = f[3]
                            .trim_matches('"')
                            .split(' ')
                            .next()
                            .unwrap_or("")
                            .to_string();
                        (f[2].to_string(), guide)
                    })
                    .collect();
                for ev in &go {
                    let key = (
                        ev.place(),
                        format!(
                            "guide={}",
                            ev.get("guide")
                                .map(involve_monitors::Value::text)
                                .unwrap_or_default()
                        ),
                    );
                    assert!(
                        refused_by_python.contains(&key),
                        "{path}: Involve refuses {key:?}, which the oracle's stricter rule passed: {}",
                        ev.values()
                    );
                }
                println!(
                    "{path}: path_invalid {} events in {t_pi:.2} s (the oracle {py_pi:.1} s), guides_on_mesh {} refused \
                     ({} by the oracle's rule), {} warned, in {t_go:.2} s (the oracle {:.1} s)",
                    pi.len(),
                    go.len(),
                    refused_by_python.len(),
                    warned.len(),
                    py.get("guides_on_mesh").and_then(Json::as_f64).unwrap()
                );
                for w in &warned {
                    println!("  WARN {} {}", w.place(), w.values());
                }
                n_events += go.len();
            }
            None => println!(
                "{path}: path_invalid {} events in {t_pi:.2} s (the oracle {py_pi:.1} s)",
                pi.len()
            ),
        }
    }
    println!(
        "{} scenes: {n_guides} guides' samples, {n_cables} cables' particles, {n_events} events equal",
        scenes.len()
    );
}
