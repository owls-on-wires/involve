//! The V reference set (0.2.0): the frozen viewer responses, asked of this
//! server.  The responses were frozen on the frozen viewer runs by the
//! first engine (the earlier Python program and its server, with an empty
//! cache) and copied into the reference set for 1.0.0 on 2026-11-11; the
//! manifest records their provenance.
//!
//! `reference/V/api/index.json` lists 150 requests with their status,
//! content type and `x-involve-*` headers, each body in a file beside it.
//! The runs are served from `reference/V/runs` wherever the set lives: the
//! index's `root` is where they were when frozen, and the one response that
//! names its root (`/api/runs`) is compared with that path read as the root
//! served now (1.0.0).  Each is asked of [`App::handle`] and must be the
//! same to the byte, with the same status, type and headers - with one
//! exception: a decimated mesh (a budget under the mesh's face count) was
//! VTK's quadric decimation in the frozen response and is this crate's own
//! here, and the two need not pick the same collapses.  There it must be
//! within the same face budget, report its face count in `x-involve-faces`,
//! and its Hausdorff distance to the mesh as written (the `faces=0`
//! response, itself compared to the byte) must be no worse than the frozen
//! response's, measured the same way (`hausdorff`).  The measured numbers
//! are printed (`--nocapture`), and that print is where they are kept.
//!
//! The reference is git-ignored (233 MB of it here): without it (the fast
//! tier) the test is skipped.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, Reply};
use involve_viewer::hausdorff::hausdorff;
use involve_viewer::meshes::decode;

/// Samples per side of a Hausdorff measurement: about 50 per face of a
/// 5,000-face level, and every full mesh's corners and mid-edges.
const SAMPLES: usize = 250_000;

fn reference() -> Option<PathBuf> {
    Some(involve_testkit::reference("the V responses")?.join("V"))
}

fn s(j: &Json, k: &str) -> String {
    j.get(k)
        .and_then(Json::as_str)
        .unwrap_or_default()
        .to_string()
}

#[test]
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the names are the formats' own, matched in lower case as the frozen responses were"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order its derivation makes them"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn every_v_response() {
    let Some(refd) = reference() else { return };
    let idx = loads(&std::fs::read_to_string(refd.join("api/index.json")).unwrap()).unwrap();
    // the runs where the set is now, and the root they were frozen under
    let frozen_root = s(&idx, "root");
    let root = refd.join("runs").canonicalize().expect("V/runs");
    let app = App::new(std::slice::from_ref(&root), None);
    let Some(Json::Array(responses)) = idx.get("responses") else {
        panic!("no responses")
    };
    let threads = std::thread::available_parallelism().map_or(4, std::num::NonZero::get);
    // asked in parallel (the decimations take seconds each, a minute for
    // the largest; the app serialises two asks of one level), answers
    // checked in order
    let next = AtomicUsize::new(0);
    let replies: Vec<Mutex<Option<Reply>>> = responses.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(r) = responses.get(i) else { break };
                    let req = s(r, "request");
                    let (path, query) = req.split_once('?').unwrap_or((&req, ""));
                    *replies[i].lock().unwrap() = Some(app.handle("GET", path, query));
                }
            });
        }
    });
    let mut exact = 0;
    let mut full: HashMap<String, Vec<u8>> = HashMap::new();
    let mut decimated: Vec<(String, usize, Vec<u8>, Vec<u8>)> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for (r, got) in responses.iter().zip(replies) {
        let req = s(r, "request");
        let file = s(r, "file");
        let mut want = std::fs::read(refd.join("api").join(&file)).unwrap();
        if req == "/api/runs" {
            // the run index names the root it serves: the frozen root read as this one
            let text = String::from_utf8(want).expect("/api/runs is UTF-8");
            want = text
                .replace(
                    &format!("\"{frozen_root}\""),
                    &format!("\"{}\"", root.display()),
                )
                .into_bytes();
        }
        let got = got.into_inner().unwrap().expect("asked");
        let status = r.get("status").and_then(Json::as_f64).unwrap() as u16;
        if got.status != status || got.content_type != s(r, "content_type") {
            failures.push(format!(
                "{req}: {} {} (want {status} {})",
                got.status,
                got.content_type,
                s(r, "content_type")
            ));
            continue;
        }
        let Some(Json::Object(want_h)) = r.get("headers") else {
            panic!()
        };
        let header = |k: &str| {
            got.headers
                .iter()
                .find(|(h, _)| h == k)
                .map(|(_, v)| v.clone())
        };
        for (k, v) in want_h {
            if file.ends_with(".ivm") && k == "x-involve-faces" && *got.body != want {
                continue; // a decimation's own count, checked below
            }
            if header(k).as_deref() != v.as_str() {
                failures.push(format!("{req}: header {k} {:?} (want {v:?})", header(k)));
            }
        }
        if *got.body == want {
            exact += 1;
            if file.ends_with(".0.ivm") {
                full.insert(file.trim_end_matches(".0.ivm").to_string(), want);
            }
            continue;
        }
        // a decimated mesh: the budget is the request's faces, or the default
        let budget = req
            .split('&')
            .find_map(|p| p.strip_prefix("faces="))
            .map_or(involve_viewer::meshes::DISPLAY_FACES, |f| {
                f.parse().unwrap()
            });
        let Some((_, gf)) = decode(&got.body) else {
            let at = got
                .body
                .iter()
                .zip(&want)
                .position(|(a, b)| a != b)
                .unwrap_or(got.body.len().min(want.len()));
            let show = |b: &[u8]| {
                String::from_utf8_lossy(&b[at.saturating_sub(60)..(at + 60).min(b.len())])
                    .into_owned()
            };
            failures.push(format!(
                "{req}: not IVM1 and not the reference's bytes ({} vs {} bytes; at byte {at}: {:?} vs {:?})",
                got.body.len(),
                want.len(),
                show(&got.body),
                show(&want)
            ));
            continue;
        };
        let Some((_, wf)) = decode(&want) else {
            failures.push(format!(
                "{req}: differs from the reference ({} vs {} bytes)",
                got.body.len(),
                want.len()
            ));
            continue;
        };
        if gf.len() > budget
            || header("x-involve-faces") != Some(gf.len().to_string())
            || wf.len() <= budget / 2
        {
            failures.push(format!(
                "{req}: {} faces for a budget of {budget}",
                gf.len()
            ));
            continue;
        }
        decimated.push((file, budget, got.body.to_vec(), want));
    }
    println!(
        "{exact} of {} responses the reference's to the byte; {} decimated",
        responses.len(),
        decimated.len()
    );
    // the decimations: each level measured once (`default` is the 50,000
    // level asked without `faces`, the same bytes as `.50000`)
    let mut seen: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    println!(
        "{:<34} {:>7} {:>7} {:>11} {:>11} {:>11} {:>11}",
        "mesh", "budget", "faces", "py dec>full", "py full>dec", "rs dec>full", "rs full>dec"
    );
    for (file, budget, got, want) in &decimated {
        if !seen.insert(got.clone()) {
            continue;
        }
        let stem = file.rsplitn(3, '.').nth(2).unwrap().to_string();
        let full = &full[&stem];
        let (fv, ff) = decode(full).unwrap();
        let (pv, pf) = decode(want).unwrap();
        let (rv, rf) = decode(got).unwrap();
        let (p1, p2) = hausdorff((&pv, &pf), (&fv, &ff), SAMPLES, threads);
        let (r1, r2) = hausdorff((&rv, &rf), (&fv, &ff), SAMPLES, threads);
        let (hp, hr) = (p1.max(p2), r1.max(r2));
        println!(
            "{:<34} {budget:>7} {:>7} {:>11.3e} {:>11.3e} {:>11.3e} {:>11.3e}  {:.3}x",
            file,
            rf.len(),
            p1,
            p2,
            r1,
            r2,
            hr / hp
        );
        if hr > hp {
            failures.push(format!(
                "{file}: Hausdorff {hr:.4e} m against the frozen response's {hp:.4e} m"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
