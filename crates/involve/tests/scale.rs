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
//! - **The largest size under 4 GB**: `tests/fixtures/scale/at4gb.csv` holds the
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
//! - **The fitted laws**: `tests/fixtures/scale/points.csv` holds the counts the
//!   record measured (`tools/profile.sh` at both `scalegen::DURATIONS`,
//!   callgrind and DHAT, on 1.25.0's source); this test fits each family's
//!   instructions per step, fixed instructions and peak heap to `a N^b`
//!   (`scalegen::Law`), prints the table the record carries, names every
//!   per-step exponent above [`LINEAR_MOST`] as a candidate for the
//!   optimization rungs, and derives each family's largest size under
//!   [`HEAP_CAP`] from the heap's law.  Nothing here asserts a measured
//!   exponent: a rung that lowers one re-measures the points, and the
//!   printed table moves with them.
//! - **The law on the limits page** (rung AL.4): `involve limits`' `scale`
//!   section (`crates/cli/src/limits.rs`' `SCALE_*` constants, written
//!   into `docs/limits.md` by `tools/gen_format_docs.sh`) states each
//!   family's largest size, its heap there, and the exponents its
//!   instructions a step and its heap grow by; every tier holds each
//!   constant against the committed measurement it comes from
//!   (`the_limits_page_holds_the_measured_laws`).
//! - **The stress test** (rung AL.4, the `budgets` feature: the release
//!   profile and a C compiler, about an hour natively): each family run
//!   one step at its largest size (`stress_size`: `at4gb.csv`'s largest
//!   one-step size whose heap keeps `SCALE_MARGIN` clear of the cap), its
//!   instructions counted by the CPU's own counter and its peak heap by
//!   AL.3's DHAT-equal counter (`tests/fixtures/scale/counters/`), both held to the
//!   family's `[scale.*]` budget in `tests/budgets.toml`, never its wall
//!   time:
//!
//! ```text
//! cargo test --release -p involve --features budgets --test scale
//! ```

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
#![allow(
    clippy::float_cmp,
    reason = "a size, a count or a byte count of the budgets file (whole numbers under 2^53) compared with the measured one, exactly"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_cli::limits as lim;
use involve_scene::Scene;
use involve_scene::stl::{MAX_FACES, read_stl_valid};
use involve_scene::validate::CHAIN;
use involve_testkit::meshgen::{Pose, Shape, generate};
use involve_testkit::scalegen::{DURATIONS, FAMILIES, Family, Law, Written, serial_chain};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The heap the scale ladder's largest size stays under (bytes): the
/// batch's decision, 4 GB of DHAT's t-gmax, so the stress test runs on
/// the runner; the limits page's `scale.heap_under` since AL.4.
const HEAP_CAP: f64 = lim::SCALE_HEAP_UNDER as f64;

/// The size at which the chain's, the drum's and the contacts' texts are
/// read to show that no format bound comes before memory: 2^14, above
/// each family's largest measured size under [`HEAP_CAP`]
/// (`tests/fixtures/scale/at4gb.csv`; `the_largest_size_under_4_gb` holds it) and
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

/// `w` with its scene written as version 19 (rung AN.6): `scalegen` writes
/// the old layout, which `involve check` and `run` refuse, so its text is
/// read by the library's legacy reader and written by `Scene::to_json`,
/// which drops nothing but the particle solver's fields (a stay is kept; a
/// mesh's path is kept as written, relative to the scene's folder, where
/// `Written::write` puts the scene again).  `scalegen` should write version
/// 19 itself.
fn current(mut w: Written) -> Written {
    w.json = Scene::parse(&w.json, None)
        .unwrap_or_else(|e| panic!("scalegen wrote an unreadable scene: {e}"))
        .to_json();
    w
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
            let scene = current(family.scene(n, DURATIONS[1]).unwrap())
                .write(&dir)
                .unwrap();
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

/// The scale ladder's committed measurements and its two counters (rung
/// AN.1 moved their folder under `tests/fixtures/`).
fn scale_dir() -> PathBuf {
    involve_testkit::repo_root().join("tests/fixtures/scale")
}

/// `tests/fixtures/scale/points.csv`, a row a measured size.
fn points() -> Vec<Point> {
    let path = scale_dir().join("points.csv");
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

/// One run of `tests/fixtures/scale/at4gb.csv`: a family's scene at a size, run for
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

/// `tests/fixtures/scale/at4gb.csv`, a row a run.
fn peaks() -> Vec<Peak> {
    let path = scale_dir().join("at4gb.csv");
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
/// both count the live heap's requested bytes.  The csv's pairs were run
/// under `env -i` from one folder, and agree to the byte; the environment
/// and the paths' lengths move both counts (AL.3's verifier measured
/// DHAT without `env -i` about 370 kB, 9e-5, under the csv's contacts
/// 2752 and 2816; AL.4 the counter 4.2e-4 apart at contacts 512 between
/// two folders, [`LAYOUTS_AGREE`]), so a pair re-measured elsewhere is
/// taken under `env -i` from one folder too.
const TOOLS_AGREE: f64 = 1e-4;

/// Each family's largest measured size under [`HEAP_CAP`] and the first
/// over it, from the one-step runs (2 frames, 1 step) of
/// `tests/fixtures/scale/at4gb.csv`: the heap rises with N in each family, the two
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

/// Where a run of one size and frames was measured in two layouts (its
/// folder's path, the environment: `at4gb.csv`'s rows in the record's
/// folders, the stress test's in its stage), their heaps agree within
/// this fraction: the run keeps strings of its paths, so the heap moves
/// with their lengths (AL.4 measured contacts 512 at 144,864,052 B from a
/// one-letter folder and 144,925,612 B from a 61-letter one, 4.2e-4
/// apart, and 5.4e-4 from the csv's row; at the stress sizes the share
/// is under 1e-4).
const LAYOUTS_AGREE: f64 = 1e-3;

/// The one-step runs of `tests/fixtures/scale/at4gb.csv` (2 frames, 1 step) of
/// `family`, a row a size (the first where two tools measured one), by
/// size.
fn one_step(all: &[Peak], family: Family) -> Vec<&Peak> {
    let mut one: Vec<&Peak> = all
        .iter()
        .filter(|p| p.family == family && p.frames == lim::SCALE_FRAMES && p.steps == 1)
        .collect();
    one.sort_by_key(|p| p.n);
    one.dedup_by_key(|p| p.n);
    one
}

/// A family's stress size (the owner's ruling on AL.3's record): its
/// largest one-step size measured in `at4gb.csv` whose heap keeps
/// `SCALE_MARGIN` of the cap clear, so a size within 3 % of the cap (the
/// drum's 2496, 1.1 % under) gives way to the next measured below it.
fn stress_size(all: &[Peak], family: Family) -> &Peak {
    let most = HEAP_CAP * (1.0 - lim::SCALE_MARGIN);
    one_step(all, family)
        .into_iter()
        .rev()
        .find(|p| p.heap <= most)
        .unwrap_or_else(|| panic!("{}: no size under {most}", family.name()))
}

/// A family's constants on the limits page: largest size, heap there,
/// exponents of the instructions a step and of the heap.
fn limits_of(family: Family) -> (usize, u64, f64, f64) {
    match family {
        Family::Chain => (
            lim::SCALE_CHAIN_LARGEST,
            lim::SCALE_CHAIN_HEAP,
            lim::SCALE_CHAIN_STEP,
            lim::SCALE_CHAIN_HEAP_EXPONENT,
        ),
        Family::Drum => (
            lim::SCALE_DRUM_LARGEST,
            lim::SCALE_DRUM_HEAP,
            lim::SCALE_DRUM_STEP,
            lim::SCALE_DRUM_HEAP_EXPONENT,
        ),
        Family::Contacts => (
            lim::SCALE_CONTACTS_LARGEST,
            lim::SCALE_CONTACTS_HEAP,
            lim::SCALE_CONTACTS_STEP,
            lim::SCALE_CONTACTS_HEAP_EXPONENT,
        ),
        Family::Mesh => (
            lim::SCALE_MESH_LARGEST,
            lim::SCALE_MESH_HEAP,
            lim::SCALE_MESH_STEP,
            lim::SCALE_MESH_HEAP_EXPONENT,
        ),
    }
}

/// A limits page's exponent is its fit's to this (it is written to three
/// decimals).
const EXPONENT_WITHIN: f64 = 0.0005;

/// The heap's law near a family's stress size: fitted over its one-step
/// runs at a quarter of that size and above (the large sizes' law, where
/// the dense storage shows; the four small sizes' law over-estimates the
/// size at the cap, `the_fitted_laws`).
fn heap_law_near(all: &[Peak], family: Family, n: usize) -> Law {
    let pts: Vec<(f64, f64)> = one_step(all, family)
        .into_iter()
        .filter(|p| p.n * 4 >= n)
        .map(|p| (p.n as f64, p.heap))
        .collect();
    assert!(pts.len() >= 2, "{}: {pts:?}", family.name());
    Law::fit(&pts).unwrap()
}

/// One `[scale.<family>]` section of `tests/budgets.toml` (rung AL.4), its
/// keys as written.  `budgets.rs` parses the whole file under its schema
/// (`[scale.*]`'s keys among it); this reads the scale sections alone.
#[derive(Debug, Default)]
struct ScaleBudget {
    line: usize,
    keys: Vec<(String, String)>,
}

impl ScaleBudget {
    fn get(&self, k: &str) -> &str {
        self.keys.iter().find(|(key, _)| key == k).map_or_else(
            || panic!("budgets.toml:{}: no {k}", self.line),
            |(_, v)| v.trim_matches('"'),
        )
    }

    fn num(&self, k: &str) -> f64 {
        self.get(k)
            .parse()
            .unwrap_or_else(|e| panic!("budgets.toml:{}: {k}: {e}", self.line))
    }
}

/// `tests/budgets.toml`'s `[scale.<family>]`.
fn scale_budget(family: Family) -> ScaleBudget {
    let path = involve_testkit::repo_root().join("tests/budgets.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let header = format!("[scale.{}]", family.name());
    let mut out: Option<ScaleBudget> = None;
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with('[') {
            if out.is_some() {
                break;
            }
            if line == header {
                out = Some(ScaleBudget {
                    line: i + 1,
                    keys: Vec::new(),
                });
            }
        } else if let (Some(b), Some((k, v))) = (out.as_mut(), line.split_once('='))
            && !line.starts_with('#')
        {
            b.keys.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out.unwrap_or_else(|| panic!("tests/budgets.toml has no {header}"))
}

/// The scale section of `involve limits` (`docs/limits.md`'s) holds what
/// was measured: each family's largest size is its stress size from
/// `at4gb.csv`, its heap the stress test's `[scale.*]` baseline (and that
/// baseline its `at4gb.csv` row, within [`LAYOUTS_AGREE`]), its exponent a
/// step `points.csv`'s fit over the four sizes and its heap's the fit near
/// the largest size, each to [`EXPONENT_WITHIN`]; the frames' heap is the
/// most the frames rows give a body a frame, rounded up.
#[test]
fn the_limits_page_holds_the_measured_laws() {
    let peaks = peaks();
    let points = points();
    println!(
        "| family | largest N | its heap (B) | the csv's (B) | instructions / step: b | heap near the largest: b |"
    );
    println!("|---|---|---|---|---|---|");
    for family in FAMILIES {
        let (largest, heap, step_b, heap_b) = limits_of(family);
        let at = stress_size(&peaks, family);
        assert_eq!(largest, at.n, "{}: the largest size", family.name());
        let budget = scale_budget(family);
        assert_eq!(budget.num("n"), at.n as f64, "{}", family.name());
        assert_eq!(
            budget.num("frames"),
            lim::SCALE_FRAMES as f64,
            "{}",
            family.name()
        );
        assert_eq!(
            budget.num("heap"),
            heap as f64,
            "{}: the limits page's heap is the stress test's baseline",
            family.name()
        );
        let apart = (heap as f64 - at.heap).abs() / at.heap;
        assert!(
            apart < LAYOUTS_AGREE,
            "{}: the stress heap {heap} and the csv's {} are {apart:.1e} apart",
            family.name(),
            at.heap
        );
        assert!((heap as f64) < HEAP_CAP * (1.0 - lim::SCALE_MARGIN));
        let pts: Vec<&Point> = points.iter().filter(|p| p.family == family).collect();
        let step = laws(&pts, &Point::per_step).all;
        let near = heap_law_near(&peaks, family, at.n);
        assert!(
            (step.b - step_b).abs() <= EXPONENT_WITHIN,
            "{}: the step's exponent is {:.4}, the limits page's {step_b}",
            family.name(),
            step.b
        );
        assert!(
            (near.b - heap_b).abs() <= EXPONENT_WITHIN,
            "{}: the heap's exponent near the largest size is {:.4}, the limits page's {heap_b}",
            family.name(),
            near.b
        );
        println!(
            "| {} | {largest} | {heap} | {:.0} | {:.4} ({step_b}) | {:.4} ({heap_b}) |",
            family.name(),
            at.heap,
            step.b,
            near.b
        );
    }
    // The page's `heap_under` says the bound is requested bytes, not
    // resident memory, which "can be less": the contacts' resident memory
    // near their largest size "about half" their heap (AL.4's verifier's
    // defect on the first attempt's out-of-memory sentence).  "About
    // half" held as within [0.4, 0.6] of the heap, at the stress size's
    // own row of at4gb.csv; a re-measurement that moves it past that
    // fails here until the page's words move with it.
    let contacts = stress_size(&peaks, Family::Contacts);
    let rss = peaks
        .iter()
        .find(|p| {
            p.family == Family::Contacts && p.n == contacts.n && p.steps == 1 && p.rss_kib.is_some()
        })
        .and_then(|p| p.rss_kib)
        .map_or_else(
            || panic!("at4gb.csv: no max_rss_kib at contacts {}", contacts.n),
            |k| k * 1024.0,
        );
    let share = rss / contacts.heap;
    println!(
        "contacts {}: resident {rss:.0} B of a heap of {:.0} B ({share:.3})",
        contacts.n, contacts.heap
    );
    assert!(
        (0.4..=0.6).contains(&share),
        "contacts {}: the resident memory is {share:.3} of the heap, not about half as the \
         limits page's heap_under says",
        contacts.n
    );
    let mut most: f64 = 0.0;
    for a in &peaks {
        for b in &peaks {
            if a.family == b.family && a.n == b.n && a.steps == b.steps && a.frames < b.frames {
                most = most.max(
                    (b.heap - a.heap)
                        / ((b.frames - a.frames) as f64 * a.family.bodies(a.n) as f64),
                );
            }
        }
    }
    assert_eq!(
        most.ceil(),
        lim::SCALE_FRAME_HEAP as f64,
        "the frames' heap a body a frame"
    );
    println!("frames: at most {most:.2} B a body a frame");
}

#[cfg(feature = "budgets")]
mod staged;

/// The stress test (rung AL.4): each family run one step at its largest
/// size, its instructions and its peak heap held to its `[scale.*]`
/// budget.  Callgrind and DHAT would take hours to days at these sizes
/// (AL.3's record: DHAT 2 to 10 h a run; the drum's step alone is about
/// 2e12 instructions), so both are counted natively, each by a counter
/// the record checked against the valgrind tool:
///
/// - the heap by `tests/fixtures/scale/counters/peakheap.c` (AL.3's, preloaded):
///   the requested bytes live at once, DHAT's t-gmax, equal to it to the
///   byte on seven runs across the families (`at4gb.csv`'s pairs);
/// - the instructions by `tests/fixtures/scale/counters/instructions.c`: the user
///   space instructions the CPU retires (`perf_event_open`), every thread,
///   the heap counter's own included (about 58 an allocation: at most
///   0.13 % here, the contacts' 5.8 M allocations in 2.7e11); they are
///   not callgrind's count (the record's ratios: 0.95 to 0.99 of it at a
///   small size of each family), so these budgets hold their own
///   baselines, counted on the CPU each section names.
///
/// Each run is staged as `budgets.rs`' are: a folder of one length
/// (`/tmp/is` and ten digits) holding a copy of the binary and the scene,
/// an empty environment, relative paths.  The wall time is printed, never
/// held.
#[cfg(feature = "budgets")]
mod stress {
    use super::{Family, HEAP_CAP, LAYOUTS_AGREE, lim, peaks, scale_budget, stress_size};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Mutex, OnceLock, PoisonError};
    use std::time::Instant;

    /// One family at a time: each run takes up to 4e9 B (a runner has 16
    /// GB) and the counter is the CPU's.
    static ONE: Mutex<()> = Mutex::new(());

    /// The stages made by this process, for their names.
    static STAGES: AtomicU64 = AtomicU64::new(0);

    /// The counters, compiled once: (the instruction counter, the heap
    /// counter's shared object).
    static COUNTERS: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();

    /// The release profile only: the debug binary would take days here.
    #[cfg(debug_assertions)]
    fn release_profile() {
        panic!(
            "the stress test measures the release binary: cargo test --release -p involve \
             --features budgets --test scale"
        );
    }

    #[cfg(not(debug_assertions))]
    fn release_profile() {}

    /// `cc` on this process's `PATH`; absent, a failure naming it.
    fn cc() -> PathBuf {
        std::env::var_os("PATH")
            .iter()
            .flat_map(std::env::split_paths)
            .map(|d| d.join("cc"))
            .find(|p| p.is_file())
            .unwrap_or_else(|| {
                panic!(
                    "cc is not on PATH (the stress test compiles tests/fixtures/scale/counters/)"
                )
            })
    }

    fn compile(args: &[&str], src: &Path, out: &Path) {
        let o = Command::new(cc())
            .args(["-O2", "-Wall", "-Werror"])
            .args(args)
            .arg("-o")
            .arg(out)
            .arg(src)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "cc {}: {}",
            src.display(),
            String::from_utf8_lossy(&o.stderr)
        );
    }

    fn counters() -> &'static (PathBuf, PathBuf) {
        COUNTERS.get_or_init(|| {
            let src = super::scale_dir().join("counters");
            let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("scale-counters");
            std::fs::create_dir_all(&dir).unwrap();
            let (exe, so) = (dir.join("instructions"), dir.join("peakheap.so"));
            compile(&[], &src.join("instructions.c"), &exe);
            compile(&["-shared", "-fPIC"], &src.join("peakheap.c"), &so);
            (exe, so)
        })
    }

    /// A run's folder, as `budgets.rs`' `Stage`: `/tmp/is` and ten digits,
    /// one length on every host; removed when dropped.  Its `involve` is a
    /// hard link to the process's one copy ([`BINARY`]), made before the
    /// first stage, as `budgets.rs`' stages are (rung AL.5: a copy per
    /// stage, open for writing while another thread spawned, could be
    /// refused at its exec with "Text file busy").
    struct Stage(PathBuf);

    /// The process's one copy of the binary the stages link (rung AL.5).
    static BINARY: OnceLock<PathBuf> = OnceLock::new();

    impl Stage {
        fn new() -> Stage {
            let k = STAGES.fetch_add(1, Ordering::SeqCst);
            assert!(k < 999, "stage {k}: the index 999 names the binary's copy");
            let n = u64::from(std::process::id()) * 1000 + k;
            let dir = PathBuf::from(format!("/tmp/is{:010}", n % 10_000_000_000));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap_or_else(|e| {
                panic!(
                    "{}: {e} (the stress test stages its runs in /tmp)",
                    dir.display()
                )
            });
            let bin =
                BINARY.get_or_init(|| super::staged::staged_binary(Path::new(super::BIN), "is"));
            std::fs::hard_link(bin, dir.join("involve")).unwrap();
            Stage(dir)
        }
    }

    impl Drop for Stage {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The number after `key` in `text` (`t-gmax 123 bytes`).
    fn after(text: &str, key: &str) -> u64 {
        let i = text
            .find(key)
            .unwrap_or_else(|| panic!("no {key:?} in {text}"));
        text[i + key.len()..]
            .split_whitespace()
            .next()
            .and_then(|w| w.parse().ok())
            .unwrap_or_else(|| panic!("no number after {key:?} in {text}"))
    }

    /// The CPU's model, as `/proc/cpuinfo` names it.
    fn cpu() -> String {
        std::fs::read_to_string("/proc/cpuinfo")
            .unwrap_or_default()
            .lines()
            .find_map(|l| l.strip_prefix("model name"))
            .map(|l| l.trim_start_matches([' ', '\t', ':']).to_string())
            .unwrap_or_default()
    }

    /// The instruction count is the CPU's own and host-specific (glibc
    /// picks its string functions by CPU; a `rep` counts as one), so a
    /// baseline holds on the CPU it was counted on only.  Elsewhere the
    /// run is refused by name, never held to another CPU's count with an
    /// untested margin (AL.4's verifier's question on the first attempt;
    /// running it on the runner needs the runner's own baselines, the
    /// owner's to order).
    fn same_cpu(budget: &super::ScaleBudget, family: Family) {
        let here = cpu();
        assert_eq!(
            here,
            budget.get("cpu"),
            "budgets.toml:{}: the [scale.{}] baselines were counted on {:?}, this CPU is {here:?}: \
         the CPU's instruction count is not comparable across CPUs, so this host needs its \
         own baselines",
            budget.line,
            family.name(),
            budget.get("cpu")
        );
    }

    fn stress(family: Family) {
        release_profile();
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let (exe, so) = counters();
        let all = peaks();
        let at = stress_size(&all, family);
        let n = at.n;
        let budget = scale_budget(family);
        assert_eq!(budget.num("n"), n as f64, "budgets.toml:{}", budget.line);
        same_cpu(&budget, family);
        let stage = Stage::new();
        // one step writing two frames: the solver's step as the duration,
        // its inverse as the output rate (AL.3's one-step scene)
        let step = involve_geom::consts::STEP;
        let mut written = family.scene(n, step).unwrap();
        let rate = format!("\"output_rate\": {:?}", (1.0 / step).round());
        let from = format!(
            "\"output_rate\": {:?}",
            involve_testkit::scalegen::OUTPUT_RATE
        );
        assert_eq!(written.json.matches(&from).count(), 1, "{from}");
        written.json = written.json.replacen(&from, &rate, 1);
        let written = super::current(written);
        written.write(&stage.0).unwrap();
        let count = stage.0.join("instructions.txt");
        let t = Instant::now();
        let o = Command::new(exe)
            .env_clear()
            .current_dir(&stage.0)
            .arg(&count)
            .arg("--preload")
            .arg(so)
            .args([
                "./involve",
                "run",
                "scene/scene.json",
                "--no-pack",
                "--out",
                "out",
            ])
            .output()
            .unwrap();
        let wall = t.elapsed().as_secs_f64();
        let (out, err) = (
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr),
        );
        assert_eq!(o.status.code(), Some(0), "{}: {out}{err}", family.name());
        let frames = lim::SCALE_FRAMES;
        assert!(
            out.contains(&format!("{frames} frames,")) && out.contains(" 1 step "),
            "{}: not one step and {frames} frames: {out}",
            family.name()
        );
        let instructions = after(&std::fs::read_to_string(&count).unwrap(), "instructions");
        let heap = after(&err, "peakheap: t-gmax");
        let allocations = after(&err, "bytes,");
        let bodies = family.bodies(n);
        let frames_share = (lim::SCALE_FRAME_HEAP * bodies * frames) as f64;
        println!(
            "{} {n} ({bodies} bodies, {frames} frames): {instructions} instructions (baseline {}), \
             peak heap {heap} B (baseline {}; the csv's {:.0}; the frames' about {frames_share:.0} B, \
             {:.4} %, the rest the solver's and the scene's), {allocations} allocations, \
             {wall:.1} s (not held), on {} (the baselines' {})",
            family.name(),
            budget.get("instructions"),
            budget.get("heap"),
            at.heap,
            100.0 * frames_share / heap as f64,
            cpu(),
            budget.get("cpu")
        );
        let fail_over = budget.num("fail_over");
        let mut bad = Vec::new();
        for (what, got) in [("instructions", instructions), ("heap", heap)] {
            let base = budget.num(what);
            let ratio = got as f64 / base;
            println!(
                "  {what}: {got} / {base:.0} = {ratio:.5} (fails over {:.2})",
                1.0 + fail_over
            );
            if ratio > 1.0 + fail_over {
                bad.push(format!(
                    "{what} {got} is over its budget {base:.0} by {ratio:.4}"
                ));
            }
        }
        assert!(
            bad.is_empty(),
            "{} {n} (budgets.toml:{}): {}",
            family.name(),
            budget.line,
            bad.join("; ")
        );
        assert!((heap as f64) < HEAP_CAP, "{}: over the cap", family.name());
        let apart = (heap as f64 - at.heap).abs() / at.heap;
        assert!(
            apart < LAYOUTS_AGREE,
            "{} {n}: the heap {heap} is {apart:.1e} from at4gb.csv's {:.0}",
            family.name(),
            at.heap
        );
    }

    #[test]
    fn the_chain_at_its_largest_size_within_its_budget() {
        stress(Family::Chain);
    }

    #[test]
    fn the_drum_at_its_largest_size_within_its_budget() {
        stress(Family::Drum);
    }

    #[test]
    fn the_contacts_at_their_largest_size_within_their_budget() {
        stress(Family::Contacts);
    }

    #[test]
    fn the_mesh_at_its_largest_size_within_its_budget() {
        stress(Family::Mesh);
    }
}
