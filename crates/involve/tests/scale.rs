//! The scale ladder (rung AL.3, 1.26.0's item 1): the four families of
//! `involve_testkit::scalegen` held valid, each held to the bound it meets
//! first, and their measured counts fitted to a power of N.
//!
//! - **Valid at every size**: each family's scene at each of its four sizes
//!   (`Family::sizes`) is read and validated (`Scene::load_valid`) and
//!   passes `involve check` with exit 0; the fast tier runs the two
//!   smallest sizes, the full tier all four.
//! - **The bound each meets first**: a serial chain of `parent`s is refused
//!   at a depth of `CHAIN`'s bound plus one (17) and read at the bound;
//!   the mesh family's text is read at the most facets a multiple of 4
//!   under `faces_most`, and its mesh one prism step past it is refused by
//!   the STL reader by that bound (the full tier: half a gigabyte); the
//!   cords and the contacts (and the chain family, laid in rows) are read
//!   at [`NO_BOUND_TO`], past each family's largest measured size under
//!   [`HEAP_CAP`], so no format bound comes before memory.
//! - **The largest size under 4 GB**: `tests/scale/at4gb.csv` holds the
//!   peak heap (DHAT's t-gmax, or the same count taken natively by the
//!   record's `LD_PRELOAD` counter, the two agreeing where both ran) of
//!   each family's one-step run at the sizes around the cap; this test
//!   derives each family's largest measured size under [`HEAP_CAP`] and
//!   the first over it, and holds the first under `NO_BOUND_TO` (the
//!   mesh's under `faces_most`).  The heap law's own size at 4 GB, also
//!   printed, is an extrapolation and over-estimates it where the step's
//!   storage grows faster than the four sizes' floor lets the law see
//!   (the contacts' law says 8749; the measured size is under a third of
//!   it).
//! - **The fitted laws**: `tests/scale/points.csv` holds the counts the
//!   record measured (`tools/profile.sh` at both `scalegen::DURATIONS`,
//!   callgrind and DHAT, on 1.25.0's source); this test fits each family's
//!   instructions per step, fixed instructions and peak heap to `a N^b`
//!   (`scalegen::Law`), prints the table the record carries, names every
//!   per-step exponent above [`LINEAR_MOST`] as a candidate for the
//!   optimization rungs, and derives each family's largest size under
//!   [`HEAP_CAP`] from the heap's law.  Nothing here asserts a measured
//!   exponent: a rung that lowers one re-measures the points, and the
//!   printed table moves with them.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "sizes and counts of a scene (under 2^52, positive) as the fit's f64 and back"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::Scene;
use involve_scene::stl::{MAX_FACES, read_stl_valid};
use involve_scene::validate::CHAIN;
use involve_testkit::meshgen::{Pose, Shape, generate};
use involve_testkit::scalegen::{DURATIONS, FAMILIES, Family, Law, serial_chain};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The heap the scale ladder's largest size stays under (bytes): the
/// batch's decision, 4 GB of DHAT's t-gmax, so the stress test runs on
/// the runner.
const HEAP_CAP: f64 = 4e9;

/// The size at which the chain's, the drum's and the contacts' texts are
/// read to show that no format bound comes before memory: 2^14, above
/// each family's largest measured size under [`HEAP_CAP`]
/// (`tests/scale/at4gb.csv`; `the_largest_size_under_4_gb` holds it) and
/// above the heap law's size.  Not higher: the reader's time
/// grows faster than N (AL.3 measured the three texts read and validated
/// in about 6 s at 2^14 and 233 s at 2^16), a finding of the record.
const NO_BOUND_TO: usize = 16_384;

/// The per-step exponent above which a family whose model is linear is a
/// candidate for the optimization rungs (the notes' rule D4).
const LINEAR_MOST: f64 = 1.2;

fn tmp(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
}

/// Reads `text` as a scene file at `path` (written there) and validates it.
fn read_valid(text: &str, path: &Path) -> Result<Scene, String> {
    std::fs::write(path, text).unwrap();
    Scene::load_valid(path).map_err(|e| e.to_string())
}

/// `involve check` on `scene`: its exit code and its words.
fn check(scene: &Path) -> (Option<i32>, String) {
    let o = Command::new(BIN)
        .env("INVOLVE_NO_BROWSER", "1")
        .arg("check")
        .arg(scene)
        .output()
        .expect("the binary runs");
    (
        o.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
    )
}

/// Every family's scene at its sizes (the two smallest in the fast tier,
/// all four in the full) is read, validated, and passes `involve check`.
#[test]
fn every_size_reads_and_checks() {
    let sizes = if involve_testkit::full_tier() { 4 } else { 2 };
    for family in FAMILIES {
        for &n in &family.sizes()[..sizes] {
            let dir = tmp(&format!("valid-{}-{n}", family.name()));
            let scene = family.scene(n, DURATIONS[1]).unwrap().write(&dir).unwrap();
            Scene::load_valid(&scene)
                .unwrap_or_else(|e| panic!("{} {n}: the reader refuses: {e}", family.name()));
            let (code, words) = check(&scene);
            assert_eq!(
                code,
                Some(0),
                "{} {n}: involve check: {words}",
                family.name()
            );
            println!("{} {n}: read and checked, exit 0", family.name());
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }
}

/// The chain family at 16 is the cord-chain class's budget scene (the
/// owner's Q5 (a): its rule, grown), model for model.
#[test]
fn the_chain_at_16_is_the_budget_scene() {
    let root = involve_testkit::repo_root();
    let budget = Scene::load(root.join("tests/golden/budget_cord_chain/scene.json")).unwrap();
    let duration = budget.scenario.duration;
    let dir = tmp("chain-16");
    let ours = Scene::load(
        Family::Chain
            .scene(16, duration)
            .unwrap()
            .write(&dir)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(ours.bodies, budget.bodies);
    assert_eq!(ours.tendons, budget.tendons);
    assert_eq!(ours.scenario, budget.scenario);
    assert_eq!(ours.friction, budget.friction);
    assert_eq!(ours.solver, budget.solver);
    assert_eq!(ours.cables, budget.cables);
    assert_eq!(ours.drives, budget.drives);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A serial chain is read at `CHAIN`'s depth and refused one past it, the
/// message naming the bound.
#[test]
fn a_serial_chain_meets_chain_first() {
    let dir = tmp("serial");
    let most = CHAIN.hi as usize;
    let at = read_valid(&serial_chain(most, DURATIONS[1]), &dir.join("at.json"));
    assert!(at.is_ok(), "depth {most}: {at:?}");
    let past = read_valid(
        &serial_chain(most + 1, DURATIONS[1]),
        &dir.join("past.json"),
    );
    let e = past.expect_err("a chain one past CHAIN is refused");
    assert!(e.contains(CHAIN.what), "depth {}: {e}", most + 1);
    println!(
        "serial chain: depth {most} read; depth {} refused: {e}",
        most + 1
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The mesh family's text is read at the most facets under `faces_most`
/// (its mesh not made: the reader reads the text alone); the full tier
/// makes the mesh a prism step past it through meshgen and the STL reader
/// refuses it by that bound.
#[test]
fn the_mesh_meets_faces_most_first() {
    let dir = tmp("mesh-bound");
    let most = MAX_FACES - MAX_FACES % 4;
    let at = read_valid(
        &Family::Mesh.text(most, DURATIONS[1]).unwrap(),
        &dir.join("at.json"),
    );
    assert!(at.is_ok(), "{most} facets: {at:?}");
    if involve_testkit::full_tier() {
        let past = most + 4;
        let sides = u32::try_from(past / 4).unwrap();
        let m = generate(
            &Shape::Prism {
                sides,
                radius: 0.02,
                height: 0.03,
            },
            &Pose::IDENTITY,
        )
        .unwrap();
        assert_eq!(m.faces.len(), past);
        let e = read_stl_valid(&m.stl()).expect_err("past faces_most");
        let words = e.to_string();
        assert!(words.contains(&MAX_FACES.to_string()), "{words}");
        println!("mesh: {most} facets read; {past} refused: {words}");
    } else {
        println!("mesh: {most} facets read; the refusal past it is the full tier's");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// One measured size: the counts of `tools/profile.sh` at both durations.
#[derive(Debug)]
struct Point {
    family: Family,
    n: usize,
    steps0: f64,
    instr0: f64,
    steps1: f64,
    instr1: f64,
    heap: f64,
}

impl Point {
    /// The instructions a step, the two runs' difference over their steps'.
    fn per_step(&self) -> f64 {
        (self.instr1 - self.instr0) / (self.steps1 - self.steps0)
    }

    /// The instructions not in the steps: the short run's less its steps'
    /// share.
    fn fixed(&self) -> f64 {
        self.per_step().mul_add(-self.steps0, self.instr0)
    }
}

/// `tests/scale/points.csv`, a row a measured size.
fn points() -> Vec<Point> {
    let path = involve_testkit::repo_root().join("tests/scale/points.csv");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("family,n,steps_t0,instructions_t0,steps_t,instructions_t,heap_t_gmax")
    );
    lines
        .map(|l| {
            let w: Vec<&str> = l.split(',').collect();
            assert_eq!(w.len(), 7, "{l}");
            let num = |k: usize| w[k].parse::<f64>().unwrap_or_else(|e| panic!("{l}: {e}"));
            Point {
                family: Family::by_name(w[0]).unwrap_or_else(|| panic!("{l}: no family")),
                n: w[1].parse().unwrap(),
                steps0: num(2),
                instr0: num(3),
                steps1: num(4),
                instr1: num(5),
                heap: num(6),
            }
        })
        .collect()
}

/// One quantity's laws over a family's four sizes: over all four, and
/// over each half (the two smallest, the two largest), which the record
/// gives where the four do not follow one power (the notes' rule D3).
struct Laws {
    all: Law,
    low: Law,
    high: Law,
}

/// The residual above which a family's four points are said not to follow
/// one power (the notes' rule D3): an RMS of 10 % in the log.
const ONE_POWER_MOST: f64 = 0.10;

fn laws(pts: &[&Point], y: &dyn Fn(&Point) -> f64) -> Laws {
    let fit = |ps: &[&Point]| {
        Law::fit(&ps.iter().map(|p| (p.n as f64, y(p))).collect::<Vec<_>>()).unwrap()
    };
    let half = pts.len() / 2;
    Laws {
        all: fit(pts),
        low: fit(&pts[..half]),
        high: fit(&pts[half..]),
    }
}

impl Laws {
    /// The exponent and residual as the table writes them, with the
    /// halves' exponents where the four are not one power.
    fn cell(&self) -> String {
        let halves = if self.all.residual > ONE_POWER_MOST {
            format!(" (halves {:.2}, {:.2})", self.low.b, self.high.b)
        } else {
            String::new()
        };
        format!("{:.2} | {:.3}{halves}", self.all.b, self.all.residual)
    }
}

/// The points cover every family at its four sizes, once each; the fits
/// are printed with each family's size at [`HEAP_CAP`]; a family's text
/// at that size (the chain's, the drum's and the contacts') is read by
/// the reader, no format bound before memory.
#[test]
fn the_fitted_laws() {
    let all = points();
    println!(
        "| family | N | bodies | instructions / step | fixed instructions | peak heap (B) | heap / body (B) | heap / N (B) |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for p in &all {
        let bodies = p.family.bodies(p.n) as f64;
        println!(
            "| {} | {} | {} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} |",
            p.family.name(),
            p.n,
            bodies,
            p.per_step(),
            p.fixed(),
            p.heap,
            p.heap / bodies,
            p.heap / p.n as f64
        );
        assert!(p.steps1 > p.steps0 && p.instr1 > p.instr0, "{p:?}");
    }
    println!();
    println!(
        "| family | per step: b | residual | fixed: b | residual | heap: b | residual | heap's law at the two largest | the law's N at 4 GB (extrapolated) |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    let dir = tmp("laws");
    for family in FAMILIES {
        let pts: Vec<&Point> = all.iter().filter(|p| p.family == family).collect();
        let ns: Vec<usize> = pts.iter().map(|p| p.n).collect();
        assert_eq!(ns, family.sizes(), "{}: the points' sizes", family.name());
        let step = laws(&pts, &Point::per_step);
        let fixed = laws(&pts, &Point::fixed);
        let heap = laws(&pts, &|p| p.heap);
        // the heap law's size at 4 GB, from the two largest sizes: an
        // extrapolation, printed beside the measured size of
        // `the_largest_size_under_4_gb`, which is the record's
        let at_cap = heap.high.inverse(HEAP_CAP).floor();
        println!(
            "| {} | {} | {} | {} | {:.4e} N^{:.3} | {at_cap:.0} |",
            family.name(),
            step.cell(),
            fixed.cell(),
            heap.cell(),
            heap.high.a,
            heap.high.b
        );
        if step.all.b > LINEAR_MOST {
            println!(
                "  candidate: {}'s instructions a step grow as N^{:.2}, above {LINEAR_MOST} \
                 where the model is linear",
                family.name(),
                step.all.b
            );
        }
        if fixed.all.b > LINEAR_MOST {
            println!(
                "  candidate: {}'s instructions outside the steps (the read, the start \
                 checks, the setup) grow as N^{:.2}, above {LINEAR_MOST} where they are \
                 linear in what is read",
                family.name(),
                fixed.all.b
            );
        }
        match family {
            Family::Mesh => {
                let first = if at_cap < MAX_FACES as f64 {
                    "memory before faces_most"
                } else {
                    "faces_most before memory"
                };
                println!("  mesh: 4 GB at {at_cap:.0} facets, faces_most {MAX_FACES}: {first}");
            }
            Family::Chain | Family::Drum | Family::Contacts => {
                // the text at NO_BOUND_TO, past the law's size and past the
                // size at which a one-step run's RSS passed 4 GB (the
                // record), is read: no format bound before memory
                let n = NO_BOUND_TO.max(at_cap as usize);
                let text = family.text(n, DURATIONS[1]).unwrap();
                let r = read_valid(&text, &dir.join(format!("{}.json", family.name())));
                assert!(r.is_ok(), "{} at {n}: {:?}", family.name(), r.err());
                println!("  {} at {n}: read, no bound but memory", family.name());
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// One run of `tests/scale/at4gb.csv`: a family's scene at a size, run for
/// `steps` steps writing `frames` frames, its peak heap and its RSS.
#[derive(Debug)]
struct Peak {
    family: Family,
    n: usize,
    frames: usize,
    steps: usize,
    heap: f64,
    rss_kib: Option<f64>,
    tool: String,
}

/// `tests/scale/at4gb.csv`, a row a run.
fn peaks() -> Vec<Peak> {
    let path = involve_testkit::repo_root().join("tests/scale/at4gb.csv");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("family,n,frames,steps,heap_t_gmax,max_rss_kib,tool")
    );
    lines
        .map(|l| {
            let w: Vec<&str> = l.split(',').collect();
            assert_eq!(w.len(), 7, "{l}");
            assert!(w[6] == "dhat" || w[6] == "peakheap", "{l}: the tool");
            Peak {
                family: Family::by_name(w[0]).unwrap_or_else(|| panic!("{l}: no family")),
                n: w[1].parse().unwrap(),
                frames: w[2].parse().unwrap(),
                steps: w[3].parse().unwrap(),
                heap: w[4].parse().unwrap(),
                rss_kib: (w[5] != "-").then(|| w[5].parse().unwrap()),
                tool: w[6].to_string(),
            }
        })
        .collect()
}

/// Where two tools measured one run, they agree within this fraction:
/// both count the live heap's requested bytes, and DHAT's own environment
/// moved its count by a few hundred bytes in the record.
const TOOLS_AGREE: f64 = 1e-4;

/// Each family's largest measured size under [`HEAP_CAP`] and the first
/// over it, from the one-step runs (2 frames, 1 step) of
/// `tests/scale/at4gb.csv`: the heap rises with N in each family, the two
/// tools agree where both ran (each family has such a size), the size under is below [`NO_BOUND_TO`]
/// (the mesh's below `faces_most`), so memory is the bound each meets
/// first; and the frames' heap a body a frame, from the runs that differ
/// in their frames alone, for a stress test that writes more than two.
#[test]
fn the_largest_size_under_4_gb() {
    let all = peaks();
    println!("| family | N | bodies | frames | peak heap (B) | max RSS (B) | heap / RSS | tool |");
    println!("|---|---|---|---|---|---|---|---|");
    for p in &all {
        let rss = p.rss_kib.map(|k| k * 1024.0);
        println!(
            "| {} | {} | {} | {} | {:.0} | {} | {} | {} |",
            p.family.name(),
            p.n,
            p.family.bodies(p.n),
            p.frames,
            p.heap,
            rss.map_or("-".into(), |r| format!("{r:.0}")),
            rss.map_or("-".into(), |r| format!("{:.2}", p.heap / r)),
            p.tool
        );
    }
    println!();
    println!(
        "| family | largest measured N under 4e9 B | its heap (B) | first measured N over | its heap (B) |"
    );
    println!("|---|---|---|---|---|");
    for family in FAMILIES {
        let mut one: Vec<&Peak> = all
            .iter()
            .filter(|p| p.family == family && p.frames == 2 && p.steps == 1)
            .collect();
        one.sort_by_key(|p| p.n);
        let mut both = 0;
        for w in one.windows(2) {
            if w[0].n == w[1].n {
                let d = (w[0].heap - w[1].heap).abs() / w[0].heap;
                assert!(d < TOOLS_AGREE, "the tools differ: {w:?}");
                assert_ne!(w[0].tool, w[1].tool, "one run a tool: {w:?}");
                both += 1;
            } else {
                assert!(w[1].heap > w[0].heap, "the heap rises with N: {w:?}");
            }
        }
        // the native counter stands for DHAT in a family only where the
        // two were run on one of its sizes and agreed
        assert!(both > 0, "{}: no size run under both tools", family.name());
        let under = one
            .iter()
            .rev()
            .find(|p| p.heap < HEAP_CAP)
            .unwrap_or_else(|| panic!("{}: no size under the cap", family.name()));
        let over = one.iter().find(|p| p.heap >= HEAP_CAP);
        println!(
            "| {} | {} | {:.0} | {} | {} |",
            family.name(),
            under.n,
            under.heap,
            over.map_or("not run".into(), |p| p.n.to_string()),
            over.map_or("-".into(), |p| format!("{:.0}", p.heap))
        );
        match family {
            Family::Mesh => assert!(under.n < MAX_FACES, "mesh: faces_most first"),
            Family::Chain | Family::Drum | Family::Contacts => assert!(
                under.n < NO_BOUND_TO,
                "{}: the text is read only to {NO_BOUND_TO}",
                family.name()
            ),
        }
    }
    println!();
    // the frames' heap: runs of one family and size whose steps agree and
    // whose frames differ
    let mut seen = 0;
    for a in &all {
        for b in &all {
            if a.family == b.family && a.n == b.n && a.steps == b.steps && a.frames < b.frames {
                let per = (b.heap - a.heap)
                    / ((b.frames - a.frames) as f64 * a.family.bodies(a.n) as f64);
                assert!(per > 0.0, "more frames, more heap: {a:?} {b:?}");
                println!(
                    "{} {}: {} to {} frames: {per:.0} B a body a frame",
                    a.family.name(),
                    a.n,
                    a.frames,
                    b.frames
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "the frames' rows");
}
