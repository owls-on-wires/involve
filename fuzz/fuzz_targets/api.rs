//! Every `/api` endpoint through `App::handle` (rung V.3), over a root of
//! the smoke subset's T1 runs and two containers: a method, a path and a
//! query built from the run ids, the parameters' names and arbitrary
//! values (numbers past i64, negative, text), or arbitrary raw text.  A
//! reply is never a panic and never a 5xx.  Since rung E.3 (1.6.0) the root
//! also holds the spring ladder's scenes alone, and `springs` is among the
//! parameters (`/api/nodes?springs=1`: each spring's rest length is the
//! solver's lay).  Since rung F.4 (1.7.0) `looks` is among them too
//! (`/api/run` and `/api/nodes`: the scene's colours and a spring's sizes),
//! and the root holds the smoke spring run, whose `tendon.npz` answers
//! `/api/turns?springs=1`.  Since rung J.5 (1.9.0) `twists` is among them
//! (`/api/nodes?twists=1`: each twisted segment's rest length is the
//! solver's lay; `/api/turns?twists=1`: its angle and length), over the
//! ladder's twist scenes alone and its packed `twist_statics` run.  Since
//! rung K.7 (1.10.0) `runners` is among them (`/api/turns?runners=1`: each
//! runner's place, normal force and friction), and a second root holds the
//! ladder's packed sleeve runs (`sleeve_friction`, three runners;
//! `sleeve_strings`, a twist's `bears_on`) and the three sleeve scenes
//! alone (`/api/nodes`: a runner, its guide and its laid place, and the
//! `bears_on` lists).  Since rung X.6 (1.14.0) `screws` and
//! `joint_springs` are among them (`/api/nodes`: each screw's axis, pitch,
//! hand and radius, each joint spring's body, axis, stiffness, damping,
//! rest and travel; `/api/turns`: their series), over the ladder's screw
//! and joint-spring scenes alone and its packed `screw_lift` and
//! `torsion_lid` runs (`involve_fuzz::app_root`).  Since rung Y.7
//! (1.15.0) and rung Z.6 (1.16.0) `contacts` and `laws` reach the target
//! through its corpus's raw queries (`fuzz/corpus/api/`), not its keys, so
//! every committed seed decodes as it did: over the ladder's contact and
//! law scenes alone and its packed `contact_latch`, `contact_pin_slot`,
//! `cam_liftoff` and `ratchet_clicks_mu` runs (`/api/nodes?laws=1` lays
//! each law's profile through the model; `/api/turns?laws=1` reads its
//! force, gap, friction and `q`).  Since rung AA.6 (1.17.0) `reactions`
//! reaches it the same way, through raw queries, over the packed
//! `chain_reactions` and `pin_friction` runs in the shared root
//! (`/api/turns?reactions=1` reads each body's `reaction_force` and
//! `reaction_moment`, named by `meta.reactions`).  Since rung AB.6 (1.18.0)
//! the shared root holds the ladder's belt scenes alone and its packed
//! `belt_ratio`, `belt_slip` and `belt_tensioner` runs (closed cords:
//! `/api/run` reads each cable's `closed` from the trajectory's meta and
//! checks it against the scene, `/api/nodes` says it), its corpus seeded
//! with requests to every endpoint over them.  Since rung AC.8 (1.19.0)
//! `coords` reaches it through raw queries too, over the ladder's packed
//! `gimbal`, `conical_pendulum` and `dropped_part` runs and its scenes
//! alone with a body of more than one coordinate in the shared root
//! (`/api/turns?coords=1` reads `q` and `v` named by `meta.coords`;
//! `joints=1` and `rates=1` a `meta.dofs` repeating a body; `/api/run` a
//! body's `joint`).  Since rung AD.6 (1.20.0) `forces` reaches it through
//! raw queries too, over the ladder's force-law scenes alone and its packed
//! `magnet_latch`, `damper_terminal` and `bumper_settle` runs in the shared
//! root (`/api/nodes?forces=1` lays a bumper's free length through the
//! solver and, with `looks=1`, gives each its kind's colour;
//! `/api/turns?forces=1` reads `force_law_force` and `force_law_length`,
//! named by `meta.forces`' `{name, kind}` entries).  Since rung AH.1
//! (1.23.0) `stops` reaches it through raw queries too, over the packed
//! runs and scenes alone with a stop already in the shared root
//! (`/api/nodes?stops=1`: each stop's bodies and both faces as data).
//! Since rung AH.4 (1.23.0) `display` reaches it through raw queries too
//! (`/api/run?display=1`: each cable's `width`; `/api/nodes?...&display=1`:
//! each kind's display fields, counted in its cap), over the runs and scenes
//! alone already in the shared root.  Since rung AH.8 (1.23.0) the shared
//! root holds a scene alone that gives every display field and a body's
//! `shape` (`fuzz/scenes/every_display`), so its seeds reach each field's
//! given branch, and `/api/run?display=1` each body's `shape`.  Since rung
//! AN.8 (2.0.0) `draw` reaches it through raw queries too
//! (`/api/nodes?...&draw=1`: each entry's scene `draw`, counted in its
//! kind's cap), seeded over that scene, which gives `draw` on every kind.
//! Since rung AN.9 (2.0.0) `form` reaches it through raw queries too
//! (`/api/nodes?...&form=1`: each spring's and joint spring's drawn form,
//! counted in its list's cap), seeded over that scene, whose spring is a
//! strut and whose joint spring a leaf.  Since rung AN.10 (2.0.0) `sizes`
//! reaches it through raw queries too (`/api/nodes?...&sizes=1`: each
//! slot's, contact's, law's, force law's and coupling's sizes from the
//! scene, counted in its list's cap), seeded over that scene, which gives
//! each of them.
//! Since rung AN.11 (2.0.0) `loads` reaches it through raw queries too
//! (`/api/nodes?...&loads=1`: each load's body, point and force table, its
//! `color` and `draw`, counted in its list's cap), seeded over that scene,
//! whose load gives both.
#![no_main]

use std::fmt::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

use involve_scene::json::{self, Json};

use arbitrary::Arbitrary;

/// A query parameter's value.
#[derive(Arbitrary, Debug)]
enum Val {
    /// A run id the listing gave (modulo their count).
    Run(u8),
    /// A body's name, or not.
    Body(u8),
    /// An integer, as text.
    Int(i64),
    /// A large or odd number, as text.
    Odd(u8),
    /// Any text.
    Raw(String),
}

#[derive(Arbitrary, Debug)]
struct Request {
    method: u8,
    path: u8,
    raw_path: String,
    params: Vec<(u8, Val)>,
    raw_query: Option<String>,
}

const PATHS: &[&str] = &[
    "/api/runs",
    "/api/run",
    "/api/frames",
    "/api/mesh",
    "/api/events",
    "/api/summary",
    "/api/nodes",
    "/api/turns",
    "/",
    "/index.html",
];
const KEYS: &[&str] = &[
    "run",
    "start",
    "count",
    "body",
    "faces",
    "bends",
    "joints",
    "rates",
    "cords",
    "chain",
    "springs",
    "looks",
    "twists",
    "runners",
    "x",
    "screws",
    "joint_springs",
];
const ODD: &[&str] = &[
    "99999999999999999999",
    "-99999999999999999999",
    "18446744073709551616",
    "9223372036854775807",
    "-9223372036854775808",
    "1e12",
    "1.5",
    "0",
    "-1",
    "+3",
    " 4",
    "0x10",
    "",
    "nan",
    "inf",
];
const BODIES: &[&str] = &["A", "B", "Top", "Wall", "Drum", "", "../A"];

fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            o.push(char::from(b));
        } else {
            let _ = write!(o, "%{b:02X}");
        }
    }
    o
}

/// The runners' root (rung K.7): the ladder's sleeve runs, packed, and its
/// sleeve scenes alone, copied into this process's scratch folder (the
/// viewer only reads under a root; a copy keeps the repository out of it).
fn runners_root() -> PathBuf {
    let root = involve_fuzz::scratch("api-runners").join("root");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::create_dir_all(&root);
    // the runs packed from their cases (rung AN.2: `involve_fuzz::case_isim`,
    // which refuses to start without one, where the copy of 1.27.0's
    // examples/ladders/ skipped a missing file)
    for run in ["sleeve_friction", "sleeve_strings"] {
        let _ = involve_fuzz::case_isim(run, &root);
    }
    for case in ["sleeve_friction", "sleeve_bunch", "sleeve_strings"] {
        // copied or the root refuses to start (AN.2's verifier's note 13)
        involve_fuzz::seed_copy(
            &involve_fuzz::ladders().join(case).join("scene.json"),
            &root.join(case).join("scene.json"),
        );
    }
    root
}

/// The viewer's state over the shared root (`involve_fuzz::app_root`) and
/// the runners' ([`runners_root`]), with the run ids its listing gives.
fn app() -> &'static (involve_viewer::app::App, Vec<String>) {
    static APP: OnceLock<(involve_viewer::app::App, Vec<String>)> = OnceLock::new();
    APP.get_or_init(|| {
        let roots = [involve_fuzz::app_root().to_path_buf(), runners_root()];
        let app = involve_viewer::app::App::new(&roots, None);
        let listing = app.handle("GET", "/api/runs", "");
        let mut ids = Vec::new();
        if let Ok(text) = std::str::from_utf8(&listing.body)
            && let Ok(doc) = json::loads(text)
            && let Some(Json::Array(runs)) = doc.get("runs")
        {
            for r in runs {
                if let Some(id) = r.get("id").and_then(Json::as_str) {
                    ids.push(id.to_string());
                }
            }
        }
        (app, ids)
    })
}

// the roots are built before the first input (libFuzzer's
// `LLVMFuzzerInitialize`, outside the per-input timeout): since rung AN.2
// they run their ladder cases (`involve_fuzz::case_isim`), which took more
// than libFuzzer's 10 s inside the first input and failed every run of
// this target as a timeout (rung AN.3, measured on `tools/fuzz.sh 20 api`)
libfuzzer_sys::fuzz_target!(init: { let _ = app(); }, |r: Request| {
    let (app, ids) = app();
    let method = ["GET", "HEAD", "POST", "get"][usize::from(r.method) % 4];
    let path = if usize::from(r.path) < PATHS.len() * 4 {
        PATHS[usize::from(r.path) % PATHS.len()].to_string()
    } else {
        r.raw_path.clone()
    };
    let query = r.raw_query.clone().unwrap_or_else(|| {
        r.params
            .iter()
            .take(6)
            .map(|(k, v)| {
                let k = KEYS[usize::from(*k) % KEYS.len()];
                let v = match v {
                    Val::Run(i) if !ids.is_empty() => ids[usize::from(*i) % ids.len()].clone(),
                    Val::Run(i) => format!("{i}"),
                    Val::Body(i) => BODIES[usize::from(*i) % BODIES.len()].to_string(),
                    Val::Int(i) => i.to_string(),
                    Val::Odd(i) => ODD[usize::from(*i) % ODD.len()].to_string(),
                    Val::Raw(s) => s.clone(),
                };
                format!("{k}={}", enc(&v))
            })
            .collect::<Vec<_>>()
            .join("&")
    });
    let reply = app.handle(method, &path, &query);
    assert!(
        reply.status < 500,
        "{method} {path}?{query}: {} {}",
        reply.status,
        String::from_utf8_lossy(&reply.body)
    );
});
