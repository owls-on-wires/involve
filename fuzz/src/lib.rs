//! What the fuzz targets share (rung V.3): where the smoke subset is, a
//! scratch folder per process, the viewer's state over a fixed root, and
//! the structure-aware mutation of a scene document.
//!
//! A target fails by panicking (libFuzzer's panic hook aborts the process
//! and saves the input), so the assertions here are the targets' checks,
//! not error handling: a property that does not hold is the crash being
//! looked for.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use arbitrary::Arbitrary;
use involve_scene::json::{self, DumpOptions, Json};

/// The committed smoke subset's outputs (`tests/golden/smoke/`); a run's
/// scene is the golden run's of its name, or [`SPRING_SCENE`]'s.
#[must_use]
pub fn smoke() -> PathBuf {
    golden().join("smoke")
}

/// The smoke run `T1/spring`'s scene, under the repository: the docs
/// example it is (rung AN.3, 2.0.0's item 1; the written-form copy that sat
/// beside the run's outputs went).  `involve_testkit::SMOKE_DOCS_SCENES` is
/// the workspace's index of it; this crate is outside the workspace, so
/// `crates/involve/tests/files.rs` holds this path to that index.
pub const SPRING_SCENE: &str = "docs/examples/10-spring/scene.json";

/// [`SPRING_SCENE`] as a path.
#[must_use]
pub fn spring_scene() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(SPRING_SCENE)
}

/// Copies the seed file `src` to `dst` (its folder made), or refuses to
/// start naming both (rung AN.3, AN.2's verifier's note 13): a root that
/// silently lost a seed scene would fuzz less than it says, as the
/// `let _ = std::fs::copy` it replaces allowed.
///
/// # Panics
///
/// The file is missing or cannot be copied.
pub fn seed_copy(src: &Path, dst: &Path) {
    #[expect(
        clippy::panic,
        reason = "a root without one of its seed files must not start: stop at once, naming it"
    )]
    fn refuse(src: &Path, dst: &Path, e: &std::io::Error) -> ! {
        panic!(
            "the fuzz root's seed file {} -> {}: {e}",
            src.display(),
            dst.display()
        )
    }
    if let Some(dir) = dst.parent()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        refuse(src, dst, &e);
    }
    if let Err(e) = std::fs::copy(src, dst) {
        refuse(src, dst, &e);
    }
}

/// Copies every file of the folder `src` into `dst` with [`seed_copy`], or
/// refuses to start naming the folder.
///
/// # Panics
///
/// The folder cannot be read, or a file copied.
pub fn seed_copy_dir(src: &Path, dst: &Path) {
    #[expect(
        clippy::panic,
        reason = "a root without one of its seed folders must not start: stop at once, naming it"
    )]
    let rd = std::fs::read_dir(src)
        .unwrap_or_else(|e| panic!("the fuzz root's seed folder {}: {e}", src.display()));
    for e in rd.flatten() {
        if e.path().is_file() {
            seed_copy(&e.path(), &dst.join(e.file_name()));
        }
    }
}

/// The golden runs' scenes and meshes (`tests/golden/`): the smoke runs'
/// scenes since rung AN.1, and the root the other seeds' paths start from.
#[must_use]
pub fn golden() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/golden")
}

/// The ladder's cases (`tests/cases/`): the springs' scenes (rung E.3,
/// 1.6.0) and the twists' (rung J.5, 1.9.0), as seeds and as scenes alone
/// the viewer serves.
#[must_use]
pub fn ladders() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/cases")
}

/// The ladder case `case` run by the library and packed as
/// `<dir>/<case>.isim` (rung AN.2, 2.0.0): the viewer's roots read packed
/// runs, and since the committed `examples/ladders/` left the repository
/// each is made here from the case's one copy, `tests/cases/<case>/`, as
/// the viewer's tests make theirs (`crates/viewer/tests/common`): the run's
/// two npz as `involve run` writes them, an `events.csv` with no rows and a
/// `summary.md` with its title alone (the monitors are the CLI's; no root
/// reader reads either), packed by the container crate as `involve pack`
/// packs a run.
///
/// # Panics
///
/// The case is missing, does not load, does not run or cannot be packed:
/// the root would otherwise lose a seed without a word (the owner's ruling
/// at AN.2), so the target refuses to start, naming the case and why.
#[must_use]
pub fn case_isim(case: &str, dir: &Path) -> PathBuf {
    #[expect(
        clippy::panic,
        reason = "a root without one of its seed runs must not start: stop at once, naming it"
    )]
    fn refuse(case: &str, why: &str) -> ! {
        panic!("the fuzz root's seed run {case} (tests/cases/{case}/scene.json): {why}")
    }
    let scene = ladders().join(case).join("scene.json");
    if !scene.is_file() {
        refuse(case, "no such file");
    }
    let sc = involve_scene::Scene::load(&scene).unwrap_or_else(|e| refuse(case, &e.to_string()));
    let run = involve_tendon::run(&sc, None, None).unwrap_or_else(|e| refuse(case, &e.to_string()));
    if let Some(e) = &run.error {
        refuse(case, &format!("the run stopped: {e:?}"));
    }
    let cursor = || std::io::Cursor::new(Vec::new());
    let trajectory = involve_output::trajectory::write_trajectory(cursor(), &run)
        .unwrap_or_else(|e| refuse(case, &e.to_string()))
        .into_inner();
    let tendon = involve_output::tendon::write_tendon(cursor(), &run)
        .unwrap_or_else(|e| refuse(case, &e.to_string()))
        .into_inner();
    let outputs = vec![
        ("trajectory.npz".to_string(), trajectory),
        ("tendon.npz".to_string(), tendon),
        (
            "events.csv".to_string(),
            involve_output::events::events_csv(&[]).into_bytes(),
        ),
        (
            "summary.md".to_string(),
            involve_output::events::summary_text(&[], case, &[]).into_bytes(),
        ),
    ];
    let members = involve_container::scene_members_of_file(&scene)
        .and_then(|m| {
            involve_container::sim_members(&involve_container::default_name(&scene), m, outputs)
        })
        .unwrap_or_else(|e| refuse(case, &e.to_string()));
    let file = dir.join(format!("{case}.isim"));
    involve_container::write_run(&file, &members).unwrap_or_else(|e| refuse(case, &e.to_string()));
    file
}

/// A scratch folder for this process (under the system's temporary
/// folder, named by the target and the process), made on first use.
///
/// # Panics
///
/// The folder cannot be made: the target cannot run.
#[must_use]
pub fn scratch(target: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("involve-fuzz-{target}-{}", std::process::id()));
    #[expect(
        clippy::expect_used,
        reason = "a fuzz target that cannot make its scratch folder cannot run: stop at once"
    )]
    std::fs::create_dir_all(&d).expect("the fuzz target's scratch folder");
    d
}

/// The seed scenes for [`Mutation`]s: (the scene file, its document), the
/// tendon scenes of the smoke subset whose meshes are beside them, and
/// (rung M.4b) `tests/fixtures/chain/two_link.json`, a two-link arm on serial
/// joints: its `parent` replaced by a name, null, another type or removed,
/// and its chain's numbers edited, reach the reader's chain rules and the
/// solver's chain; and (rung E.3, 1.6.0) two of the ladder's spring
/// scenes, `spring_preload` (a spring to the world) and `spring_cord` (a
/// spring between two bodies, in series with a cord); and (rung F.3,
/// 1.7.0) the design check's `spring/above_solid` fixture, a version-5
/// scene whose spring gives its `diameter`, `wire_diameter` and `turns` and
/// whose body, cord and spring each give a `color`, so an edit reaches the
/// sizes' and the colours' readers and bounds; and (rung J.1, 1.9.0) the
/// scene crate's `twist_scene.json`, a version-6 sleeve twisted between a
/// ring and a tip, so an edit reaches the twist's reader, its placement
/// rules, its bounds and the model's refusal of it; and (rung U.9, 1.12.0)
/// the ladder's `coupling_train`, a version-8 train of two lossy couplings
/// on three hinges, one by its ratio and one by its pitch radii, so an edit
/// reaches the couplings' reader, their refusals and bounds, the pose's fit
/// of the radii, the viewer's pitch circles and the coupling's rows; and
/// (rung W.2, 1.13.0) the ladder's `fourbar`, a crank-rocker closed by one
/// pin, and the scene crate's `loop_scene.json`, a version-9 linkage of
/// three pins and a slot (four loops, `PINS`'s bound, so one loop repeated
/// and renamed is the fifth) with a fixed body beside them, so an edit
/// reaches the loops' reader, each of their refusals (a body missing or
/// with no coordinate on its chain, both one body, a zero `axis` or
/// `line_dir`, a name twice, a gap at the pose, a loop past `PINS`) and,
/// since rung W.3, the loops' rows and their start refusals: the four-bar
/// builds and steps, the linkage as given is refused as a redundant pin
/// (`tab` and `knee` closing one loop, the pair named; its hinges were
/// given an inertia at W.3 so it gets past the model's mass check to the
/// loops), and an edit tilting the four-bar's rocker hinge is a spatial
/// loop; and (rung AB.2, 1.18.0) the ladder's three belt cases and the
/// scene crate's `belt_scene.json` (a closed cord round a toothed wrap, a
/// via and a wrap, beside an open cord whose wrap gives `teeth: false`), so
/// an edit reaches the belt's reader and each of its refusals an edit can
/// make (an `end`, a `drum` or a `runner` on a closed cord, a node too few,
/// neither `pretension` nor `slack`, `closed` or `teeth` no boolean or
/// null, `teeth` on a via), and the model's refusal of a closed cord and a
/// toothed wrap; and (rung AD.2, 1.20.0) the ladder's three force-law cases
/// and the scene crate's `forces_scene.json` (two magnets, a damper, two
/// bumpers), so an edit reaches the force laws' reader, each of their
/// refusals an edit can make (a field removed, a number out of its rule or
/// its bound, a table out of order, a kind that is none, a name twice) and
/// the model's refusal of a force law.
#[must_use]
pub fn seeds() -> &'static [(PathBuf, Json)] {
    static SEEDS: OnceLock<Vec<(PathBuf, Json)>> = OnceLock::new();
    SEEDS.get_or_init(|| {
        let mut out = Vec::new();
        for run in [
            "T1/stop",
            "T1/faults",
            "T1/hang_down",
            "T1/capstan_180_mu0.3_x1.01",
            // not T1/drum_p1.2mm: its 244 KB drive table is most of a
            // mutation's time; r4_broken has the drum nodes
            "T2/r4_broken",
        ] {
            let f = golden().join(run).join("scene.json");
            out.push((f.clone(), seed_doc(&f)));
        }
        // rung E.3 (1.6.0): springs, one to the world and one between two
        // bodies, so an edit reaches the springs' reader and their lay; rung
        // F.3 (1.7.0): a spring's sizes and the colours
        for f in [
            golden().join("../fixtures/chain/two_link.json"),
            ladders().join("spring_preload/scene.json"),
            ladders().join("spring_cord/scene.json"),
            // rung F.3 (1.7.0): a sized, coloured spring scene
            golden().join("../design/spring/above_solid/scene.json"),
            // rung J.1 (1.9.0): a twisted segment, the scene crate's fixture
            golden().join("../../crates/scene/tests/fixtures/twist_scene.json"),
            // rung U.9 (1.12.0): a running train of two couplings, by a
            // ratio and by pitch radii, each with a loss
            ladders().join("coupling_train/scene.json"),
            // rung W.2 (1.13.0): a loop closed by a pin, and a linkage of
            // three pins and a slot, the loops' bound (rung W.3: with an
            // inertia on its hinges, so the model reaches its loops)
            ladders().join("fourbar/scene.json"),
            golden().join("../../crates/scene/tests/fixtures/loop_scene.json"),
            // rung AB.2 (1.18.0): a belt, the ladder's three closed cords (the reader takes
            // each, the model refuses each at its `closed`) and the scene crate's
            // `belt_scene.json`, a closed cord round a toothed wrap beside an open cord whose
            // wrap gives `teeth: false`
            ladders().join("belt_ratio/scene.json"),
            ladders().join("belt_slip/scene.json"),
            ladders().join("belt_tensioner/scene.json"),
            golden().join("../../crates/scene/tests/fixtures/belt_scene.json"),
            // rung AD.2 (1.20.0): the force laws, the ladder's three cases (a magnet, a damper,
            // a bumper; the reader takes each, the model refuses each at `tendons.forces`) and
            // the scene crate's `forces_scene.json`, a magnet by its closed form and one by a
            // table, a damper to the world and two bumpers, at a rest length and at a preload
            ladders().join("magnet_latch/scene.json"),
            ladders().join("damper_terminal/scene.json"),
            ladders().join("bumper_settle/scene.json"),
            golden().join("../../crates/scene/tests/fixtures/forces_scene.json"),
            // rung AN.4 (2.0.0's item 3): scenes with no cord, an arm on its angle table with
            // `tendons.cables` empty and a spring pendulum with it left out, so an edit reaches
            // the cordless reader and its refusal of bodies alone
            ladders().join("cordless_driven_arm/scene.json"),
            ladders().join("cordless_spring_pendulum/scene.json"),
        ] {
            let doc = seed_doc(&f);
            out.push((f, doc));
        }
        out
    })
}

/// A seed scene's document, or the mutation target refuses to start naming
/// the file (AN.3's verifier's note 8: until rung AN.4 a seed that did not
/// read was skipped, so a moved or broken scene dropped out of the seeds
/// with no word).
///
/// # Panics
///
/// The file cannot be read or is not JSON.
fn seed_doc(f: &Path) -> Json {
    #[expect(
        clippy::panic,
        reason = "a mutation target without one of its seed scenes must not start: stop at once, naming it"
    )]
    let doc = std::fs::read_to_string(f)
        .map_err(|e| e.to_string())
        .and_then(|t| json::loads(&t).map_err(|e| e.to_string()))
        .unwrap_or_else(|e| panic!("the fuzz seed scene {}: {e}", f.display()));
    doc
}

/// One step of a path into a document.
#[derive(Clone, Debug)]
enum Step {
    Key(String),
    Item(usize),
}

/// Every value's path in `v`, in document order (the root first).
fn paths(v: &Json, at: &mut Vec<Step>, out: &mut Vec<Vec<Step>>) {
    out.push(at.clone());
    match v {
        Json::Object(kv) => {
            for (k, x) in kv {
                at.push(Step::Key(k.clone()));
                paths(x, at, out);
                at.pop();
            }
        }
        Json::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                at.push(Step::Item(i));
                paths(x, at, out);
                at.pop();
            }
        }
        _ => {}
    }
}

/// The value at `path`, if it is still there.
fn at_mut<'a>(v: &'a mut Json, path: &[Step]) -> Option<&'a mut Json> {
    let mut v = v;
    for s in path {
        v = match (v, s) {
            (Json::Object(kv), Step::Key(k)) => &mut kv.iter_mut().find(|(x, _)| x == k)?.1,
            (Json::Array(a), Step::Item(i)) => a.get_mut(*i)?,
            _ => return None,
        };
    }
    Some(v)
}

/// The numbers a scene's reader and its rules must tell apart: the
/// non-finite, the signed zeros, the edges of a double and of each bound.
const SPECIAL: &[f64] = &[
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    -1.0,
    1.0,
    0.5,
    2.0,
    1e-300,
    -1e-300,
    1e300,
    1e308,
    -1e308,
    f64::MAX,
    f64::MIN_POSITIVE,
    5e-324,
    1e-30,
    1e30,
    1e-9,
    1e-7,
    1e-6,
    1e3,
    1e4,
    1e6,
    1e9,
    3600.0,
    4_294_967_296.0,
    9.0e15,
    -9.0e15,
];

/// What one edit puts in place of a value.
#[derive(Arbitrary, Debug)]
pub enum Value {
    /// One of [`SPECIAL`].
    Special(u8),
    /// Any double.
    Float(f64),
    /// Any integer.
    Int(i64),
    /// An integer past i64 (a Python int), as digits.
    Big(u8),
    /// A string.
    Str(String),
    /// The name of a body of the scene, or of none.
    Name(u8),
    /// null.
    Null,
    /// A boolean.
    Bool(bool),
    /// The value removed from its object or list.
    Remove,
    /// The value repeated in its list (a duplicate name, a second joint).
    Duplicate,
    /// An empty list or object of the value's kind.
    Empty,
}

/// One edit: the value at the `at`-th path (modulo their count) replaced.
#[derive(Arbitrary, Debug)]
pub struct Edit {
    /// Which value, in document order.
    pub at: u32,
    /// What it becomes.
    pub value: Value,
}

/// A structure-aware input: a seed scene with a few edits, so that most
/// inputs are a valid scene but for the edit (rung V.3's "mostly-valid
/// scenes with one mutation").
#[derive(Arbitrary, Debug)]
pub struct Mutation {
    /// Which seed ([`seeds`], modulo their count).
    pub seed: u8,
    /// One to a few edits (more are ignored).
    pub edits: Vec<Edit>,
    /// Whether a scene the rules take is also run for a few steps.
    pub run: bool,
}

impl Mutation {
    /// The edited document's text (as Python's json writes it, NaN and
    /// Infinity as words) and the seed's file, or None without seeds.
    #[must_use]
    pub fn apply(&self) -> Option<(String, PathBuf)> {
        let seeds = seeds();
        if seeds.is_empty() {
            return None;
        }
        let (file, doc) = &seeds[usize::from(self.seed) % seeds.len()];
        let mut doc = doc.clone();
        let names: Vec<String> = match doc.get("bodies") {
            Some(Json::Array(b)) => b
                .iter()
                .filter_map(|b| b.get("name").and_then(Json::as_str).map(str::to_string))
                .collect(),
            _ => Vec::new(),
        };
        for e in self.edits.iter().take(3) {
            let mut all = Vec::new();
            paths(&doc, &mut Vec::new(), &mut all);
            let path = &all[e.at as usize % all.len()];
            edit(&mut doc, path, &e.value, &names);
        }
        Some((json::dumps(&doc, &DumpOptions::scene()), file.clone()))
    }
}

/// Applies one edit at `path`.
fn edit(doc: &mut Json, path: &[Step], value: &Value, names: &[String]) {
    let new = match value {
        Value::Special(i) => Json::Float(SPECIAL[usize::from(*i) % SPECIAL.len()]),
        Value::Float(x) => Json::Float(*x),
        Value::Int(i) => Json::Int(*i),
        Value::Big(n) => Json::BigInt(format!("1{}", "0".repeat(19 + usize::from(*n) * 2))),
        Value::Str(s) => Json::Str(s.clone()),
        Value::Name(i) => {
            let i = usize::from(*i);
            if i < names.len() {
                Json::Str(names[i].clone())
            } else {
                Json::Str(format!("no-body-{i}"))
            }
        }
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(*b),
        Value::Remove | Value::Duplicate => {
            let Some((last, parent)) = path.split_last() else {
                return;
            };
            let Some(p) = at_mut(doc, parent) else {
                return;
            };
            match (p, last) {
                (Json::Object(kv), Step::Key(k)) if matches!(value, Value::Remove) => {
                    kv.retain(|(x, _)| x != k);
                }
                (Json::Array(a), Step::Item(i)) if *i < a.len() => {
                    if matches!(value, Value::Remove) {
                        a.remove(*i);
                    } else {
                        let c = a[*i].clone();
                        a.insert(*i + 1, c);
                    }
                }
                _ => {}
            }
            return;
        }
        Value::Empty => match at_mut(doc, path) {
            Some(Json::Array(_)) => Json::Array(Vec::new()),
            Some(Json::Object(_)) => Json::Object(Vec::new()),
            _ => Json::Str(String::new()),
        },
    };
    if let Some(v) = at_mut(doc, path) {
        *v = new;
    }
}

/// A root made once a process for the viewer's targets: the smoke
/// subset's T1 runs (their small meshes: a decimation of r4's 2.7 MB drum
/// takes seconds, which is V.5's per-request time bound, not a reader's
/// fault), `.isim` / `.iscene` files packed from two of them, and the
/// ladder's spring scenes alone (rung E.3, 1.6.0).  Since rung F.4 (1.7.0)
/// the smoke spring run too, so `/api/turns?springs=1` reads a file with a
/// spring's series and `looks=1` a scene with a spring.  Since rung J.5
/// (1.9.0) the ladder's twist scenes alone (`/api/nodes?twists=1` lays
/// each) and its packed `twist_statics` run (an `.isim` of the case's
/// run; since rung AN.2 [`case_isim`]'s, 1.27.0's `examples/ladders/`
/// gone), whose `tendon.npz` answers `/api/turns?twists=1`.
/// Since rung W.6 (1.13.0) the ladder's loop scenes alone (`fourbar`,
/// `crank_slider`, `parallelogram`, `scissor_lift`, `toggle_clamp`:
/// `/api/nodes?pins=1` answers each one's pins) and its packed `fourbar`
/// run, whose `tendon.npz` answers `/api/turns?pins=1` (`pin_reaction`,
/// `meta.pins`' `{name, normals}` entries).  Since rung X.6 (1.14.0) the
/// ladder's screw and joint-spring scenes alone ([`JOINT_CASES`]:
/// `/api/nodes?screws=1` and `&joint_springs=1` answer each one's, and
/// `/api/run` a screw's `kind_colours`) and its packed `screw_lift` and
/// `torsion_lid` runs, whose `tendon.npz` answers `/api/turns?screws=1`
/// (`screw_turn`, `screw_torque`) and `&joint_springs=1`
/// (`joint_spring_moment`, `joint_spring_q`).  Since rung Y.7 (1.15.0)
/// the ladder's contact scenes alone (each `contact_*` case:
/// `/api/nodes?contacts=1` answers each one's pair and guides) and its
/// packed `contact_latch` and `contact_pin_slot` runs, whose `tendon.npz`
/// answers `/api/turns?contacts=1` (`contact_normal`, `contact_gap`, and
/// the F x contacts x 3 `contact_friction` and `contact_point`).  Since
/// rung Z.6 (1.16.0) the ladder's law scenes alone (each case whose scene
/// has `"laws"`: `/api/nodes?laws=1` lays each one's profile through the
/// model) and its packed `cam_liftoff` (two frictionless cams: no
/// `law_friction`) and `ratchet_clicks_mu` (a periodic table with friction)
/// runs, whose `tendon.npz` answers `/api/turns?laws=1` (`law_force`,
/// `law_gap`, `law_friction` and `q`).  Since rung AA.6 (1.17.0) its packed
/// `chain_reactions` (a two-link chain) and `pin_friction` (a world hinge
/// with a pin) runs, whose `tendon.npz` answers `/api/turns?reactions=1`
/// (the F x bodies x 3 `reaction_force` and `reaction_moment`, named by
/// `meta.reactions`).  Since rung AB.6 (1.18.0) the ladder's belt scenes
/// alone and its packed `belt_ratio`, `belt_slip` and `belt_tensioner`
/// runs: closed cords, whose `/api/nodes` and `/api/run` say `closed`, the
/// latter read from the trajectory's meta and checked against the scene.
/// Since rung AC.8 (1.19.0) the ladder's scenes alone with a body of more
/// than one coordinate ([`COORD_CASES`]: `/api/run` gives each such body its
/// `joint`) and its packed `gimbal` (a universal), `conical_pendulum` (a
/// ball on a driven spindle) and `dropped_part` (a free part) runs, whose
/// `tendon.npz` answers `/api/turns?coords=1` (`q` and `v`, named by
/// `meta.coords`) and `joints=1` with a body repeated in `meta.dofs`.
/// Since rung AD.6 (1.20.0) the ladder's force-law scenes alone (each case
/// whose scene has `"forces"`: `/api/nodes?forces=1` lays a bumper's free
/// length through the solver) and its packed `magnet_latch`,
/// `damper_terminal` and `bumper_settle` runs, whose `tendon.npz` answers
/// `/api/turns?forces=1` (`force_law_force` and `force_law_length`, named
/// by `meta.forces`' `{name, kind}` entries).
///
/// # Panics
///
/// A seed it copies or packs cannot be (the root does not start without
/// one, naming it: AN.2's verifier's note 13, AN.3's note 8).
#[must_use]
pub fn app_root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let root = scratch("app").join("root");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::create_dir_all(&root);
        for run in [
            "stop",
            "faults",
            "hang_down",
            "capstan_180_mu0.3_x1.01",
            "spring",
        ] {
            let dst = root.join(run);
            // the run's scene and meshes (the golden run's; `spring`'s is its
            // docs example since rung AN.3) and its outputs (rung AN.1), each
            // copied or the root refuses to start (AN.2's verifier's note 13)
            if run == "spring" {
                seed_copy(&spring_scene(), &dst.join("scene.json"));
            } else {
                seed_copy_dir(&golden().join("T1").join(run), &dst);
            }
            seed_copy_dir(&smoke().join("T1").join(run), &dst);
        }
        // packed or the root refuses to start, naming the run (AN.3's verifier's note 8: until
        // rung AN.4 a pack that failed was dropped with no word)
        for (run, file) in [("stop", "stop.isim"), ("faults", "faults.iscene")] {
            #[expect(
                clippy::panic,
                reason = "a root without one of its packed seeds must not start: stop at once, naming it"
            )]
            if let Err(e) = involve_container::pack(&root.join(run), &root.join(file), None) {
                panic!("the fuzz root's packed seed {file} from {run}: {e}");
            }
        }
        // the springs' scenes alone (rung E.3, 1.6.0): `/api/nodes?springs=1`
        // lays each, and every spring scene of the ladder is one of them
        if let Ok(rd) = std::fs::read_dir(ladders()) {
            for e in rd.flatten() {
                let scene = e.path().join("scene.json");
                let name = e.file_name();
                // rung J.5 (1.9.0): and the twists' scenes; rung W.6
                // (1.13.0): and the loops'; rung X.6 (1.14.0): and the
                // screws' and the joint springs'; rung Y.7 (1.15.0): and
                // the contacts'; rung Z.6 (1.16.0): and every scene with a
                // law (by its text: the cases are named cam_, ratchet_ and
                // law_, and a case added under another name is taken too)
                let n = name.to_string_lossy();
                let looped = LOOP_CASES.contains(&n.as_ref());
                let jointed = JOINT_CASES.contains(&n.as_ref());
                let touching = n.starts_with("contact_");
                let lawful = std::fs::read_to_string(&scene).is_ok_and(|t| t.contains("\"laws\""));
                // rung AB.6 (1.18.0): and the belts' (`/api/nodes`' `closed`, the lay's closed loop)
                let belted = n.starts_with("belt_");
                // rung AC.8 (1.19.0): and the bodies of more than one
                // coordinate's (`/api/run`'s `joint`)
                let several = COORD_CASES.contains(&n.as_ref());
                // rung AD.6 (1.20.0): and every scene with a force law (by its text, as
                // the laws': a magnet, a damper or a bumper)
                let forced =
                    std::fs::read_to_string(&scene).is_ok_and(|t| t.contains("\"forces\""));
                if (n.starts_with("spring_")
                    || forced
                    || belted
                    || several
                    || n.starts_with("twist_")
                    || looped
                    || jointed
                    || touching
                    || lawful)
                    && scene.is_file()
                {
                    seed_copy(&scene, &root.join(&name).join("scene.json"));
                }
            }
        }
        // rung AH.8 (1.23.0, AH.4's verifier's note 3): a scene alone that gives every
        // display field (the scene crate's every-field scene, held to it by
        // `the_fuzz_roots_display_scene_is_every_field`), so `display=1` reaches each
        // field's given branch and not only its null one (the ladders give none)
        let every = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes/every_display");
        seed_copy(
            &every.join("scene.json"),
            &root.join("every_display").join("scene.json"),
        );
        // a twisted run (rung J.5): the ladder run packed, a container (since
        // rung AN.2 run here from its case, [`case_isim`]: a missing case refuses)
        let _ = case_isim("twist_statics", &root);
        // a looped run (rung W.6): the ladder four-bar packed, a container
        let _ = case_isim("fourbar", &root);
        // a screw's run and a joint spring's (rung X.6): the packed ladder
        // runs, containers
        // and (rung Y.7) two contacts' runs: a point on a face, a cylinder
        // in a bore; and (rung Z.6) two laws' runs: two cams without
        // friction, a ratchet's periodic tooth with it; and (rung AA.6)
        // two runs that write the joints' reactions: a chain, a pinned hinge;
        // and (rung AB.6) the three belts' runs: closed cords, their meta's `closed`;
        // and (rung AC.8) three runs with a body of more than one coordinate;
        // and (rung AD.6) the three force laws' runs
        for run in [
            "screw_lift",
            "torsion_lid",
            "contact_latch",
            "contact_pin_slot",
            "cam_liftoff",
            "ratchet_clicks_mu",
            "chain_reactions",
            "pin_friction",
            "belt_ratio",
            "belt_slip",
            "belt_tensioner",
            "gimbal",
            "conical_pendulum",
            "dropped_part",
            // rung AD.6: the three force laws' runs, a magnet, a damper and a bumper
            "magnet_latch",
            "damper_terminal",
            "bumper_settle",
        ] {
            let _ = case_isim(run, &root);
        }
        root
    })
}

/// The ladder's loop cases (rung W.1, 1.13.0), whose scenes alone
/// [`app_root`] holds since rung W.6: each closes a loop by a pin.
const LOOP_CASES: [&str; 5] = [
    "fourbar",
    "crank_slider",
    "parallelogram",
    "scissor_lift",
    "toggle_clamp",
];

/// The ladder's cases with a body of more than one coordinate (rungs AC.1
/// and AC.4, 1.19.0), whose scenes alone [`app_root`] holds since rung
/// AC.8: a ball under a driven spindle, a universal under two angle
/// tables, and a free part caught by a cord and one let fall.
const COORD_CASES: [&str; 4] = ["conical_pendulum", "gimbal", "dropped_part", "free_drop"];

/// The ladder's screw and joint-spring cases (rung X.1, 1.14.0), whose
/// scenes alone [`app_root`] holds since rung X.6: two screws (one lifting
/// under a motor, one self-locking), and three springs on a hinge (a lid,
/// a lid released to swing, a living hinge).
const JOINT_CASES: [&str; 5] = [
    "screw_lift",
    "screw_lock",
    "torsion_lid",
    "torsion_swing",
    "living_hinge",
];

/// The viewer's state over [`app_root`], with the run ids its listing
/// gives.
#[must_use]
pub fn app() -> &'static (involve_viewer::app::App, Vec<String>) {
    static APP: OnceLock<(involve_viewer::app::App, Vec<String>)> = OnceLock::new();
    APP.get_or_init(|| {
        let root = app_root().to_path_buf();
        let app = involve_viewer::app::App::new(std::slice::from_ref(&root), None);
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
