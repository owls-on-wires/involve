//! The golden digests and the smoke subset: what they are, in one place
//! (since 1.4.0: one writer for every frozen output, and the tool that
//! writes it).
//!
//! The **golden set** is 58 runs (T1 34, T2 2, L5 22): their scenes and the
//! meshes they name are committed under `tests/golden/<set>/<run>/` and
//! `tests/golden/<set>/meshes/` (20,422,724 bytes, measured at 1.4.0;
//! a set under 25 MB is committed to the repository), and
//! `tests/golden_digests.json` holds the binary's own digest of each run's
//! four output files.  `crates/involve/tests/golden.rs` runs them and
//! compares, in the fast tier; `regen-golden` (this crate's binary) writes
//! the file, and the smoke subset's outputs, and says what moved.
//!
//! How a digest is made, so that it depends on nothing but the binary's
//! arithmetic ([`digest`]):
//!
//! - every scene is run from the golden root with its relative path
//!   (`L5/cycle/scene.json`), so the scene path the npz meta and summary.md
//!   carry is a constant wherever the checkout is;
//! - summary.md is digested with the two things a run cannot repeat masked:
//!   the wall time and the route checks' CPU seconds ([`masked_summary`]);
//! - trajectory.npz is digested over its members (each one's name, dtype,
//!   shape and bytes, in name order) with the meta's `"involve"`, the
//!   writing binary's version, masked as the wall time is
//!   ([`trajectory_digest`]): a version bump moves no golden.  Before 1.4.0
//!   the file's own sha256 was taken with the stamp set back to 0.2.0 by a hidden hook, now removed;
//! - tendon.npz and events.csv are their files' sha256: neither names the
//!   program, and tendon.npz's digest still covers the zip and deflate
//!   writer (`involve-output`'s) to the byte;
//! - the start checks run as the manifest says each run's do: every run
//!   plainly (`involve run`), the two the set holds as refusals with
//!   `--no-check`.
//!
//! Each run's step counts (summary.md's steps, halvings, Newton iterations
//! and frames) are written beside its digests, so a test that runs the
//! library rather than the binary (`crates/tendon/tests/reference.rs`)
//! reads them without the reference set.

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::json::{DumpOptions, Json, dumps, loads};

/// The four files a run writes, in the order the digests list them.
pub const FILES: [&str; 4] = ["events.csv", "summary.md", "tendon.npz", "trajectory.npz"];

/// The golden sets, in the order the digests' runs sort (`L5`, `T1`, `T2`
/// sort by name; this is the order the runs are started in).
pub const SETS: [&str; 3] = ["T1", "T2", "L5"];

/// The golden set's size: T1 34, T2 2, L5 22.
pub const GOLDEN_RUNS: usize = 58;

/// The repository's root.
#[must_use]
pub fn repo_root() -> PathBuf {
    involve_testkit::repo_root()
}

/// `tests/golden/`: the golden runs' scenes and meshes.
#[must_use]
pub fn golden_dir() -> PathBuf {
    repo_root().join("tests/golden")
}

/// `tests/golden_digests.json`.
#[must_use]
pub fn digests_path() -> PathBuf {
    repo_root().join("tests/golden_digests.json")
}

/// One golden run: `<set>/<run>`, and whether its start checks are
/// skipped (`--no-check`: the manifest holds it as a refusal).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GoldenRun {
    /// `<set>/<run>`, the scene's folder under the golden root.
    pub name: String,
    /// Run with `--no-check`.
    pub no_check: bool,
}

impl GoldenRun {
    /// The command the digests file records for it.
    #[must_use]
    pub fn command(&self) -> String {
        format!(
            "involve run {}/scene.json --out DIR{}",
            self.name,
            if self.no_check { " --no-check" } else { "" }
        )
    }
}

/// The golden runs, sorted, from the reference manifest's T1, T2 and L5
/// sets (`tests/reference_manifest.json`, `sets`: each run's
/// `start_checks`, `refused...` for the two run with `--no-check`).
///
/// # Errors
///
/// The manifest cannot be read or has no such sets.
pub fn golden_runs(manifest: &Path) -> Result<Vec<GoldenRun>, String> {
    let text =
        std::fs::read_to_string(manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let m = loads(&text).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let Some(Json::Object(sets)) = m.get("sets") else {
        return Err(format!("{}: no sets", manifest.display()));
    };
    let mut runs = Vec::new();
    for (set, v) in sets {
        if !SETS.contains(&set.as_str()) {
            continue;
        }
        let Json::Object(rs) = v else {
            return Err(format!(
                "{}: sets.{set} is not an object",
                manifest.display()
            ));
        };
        for (run, r) in rs {
            let sc = r
                .get("start_checks")
                .and_then(Json::as_str)
                .ok_or_else(|| format!("{}: {run}: no start_checks", manifest.display()))?;
            runs.push(GoldenRun {
                name: run.clone(),
                no_check: sc.starts_with("refused"),
            });
        }
    }
    runs.sort();
    Ok(runs)
}

/// summary.md with the wall time and the route checks' CPU masked.
#[must_use]
pub fn masked_summary(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for l in text.split_inclusive('\n') {
        let (body, nl) = l.strip_suffix('\n').map_or((l, ""), |b| (b, "\n"));
        if body.starts_with("- wall time ") {
            out.push_str("- wall time *");
        } else if let (true, Some(i)) = (body.starts_with("- route checks: "), body.find(" (")) {
            out.push_str(&body[..i]);
            out.push_str(" (* CPU)");
        } else {
            out.push_str(body);
        }
        out.push_str(nl);
    }
    out
}

/// The trajectory meta's JSON with `"involve"` (the writer's version)
/// masked as `"*"`, written as the writer writes it (keys sorted, one
/// line): the comparisons' form of the one field that names the program.
///
/// # Errors
///
/// The text is not a JSON object.
pub fn masked_meta(text: &str) -> Result<String, String> {
    masked_meta_keys(text, &["involve"])
}

/// An npz meta's JSON with each of `keys` masked as `"*"`, keys sorted, one
/// line.
fn masked_meta_keys(text: &str, keys: &[&str]) -> Result<String, String> {
    let Ok(Json::Object(mut kv)) = loads(text) else {
        return Err("the meta is not a JSON object".into());
    };
    for (k, v) in &mut kv {
        if keys.contains(&k.as_str()) {
            *v = Json::Str("*".into());
        }
    }
    Ok(dumps(
        &Json::Object(kv),
        &DumpOptions {
            indent: None,
            sort_keys: true,
            item_sep: ", ".into(),
            key_sep: ": ".into(),
            ensure_ascii: true,
        },
    ))
}

/// trajectory.npz's digest: the sha256 of its members in name order, each
/// as its name, dtype, shape and bytes (C order, little-endian), the
/// `meta` member as [`masked_meta`]'s text.  Every array byte and every
/// other meta byte is held; the writing binary's version is not.
///
/// # Errors
///
/// The file is not an npz this reader reads, or its meta is not JSON.
pub fn trajectory_digest(path: &Path) -> Result<String, String> {
    npz_digest(path, &["involve"])
}

/// An npz's digest over its members (name order; each one's name, dtype,
/// shape and bytes), its meta's `masked` keys masked.
fn npz_digest(path: &Path, masked: &[&str]) -> Result<String, String> {
    let mut z =
        involve_viewer::npz::Npz::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut names = z.files();
    names.sort();
    let mut h = involve_testkit::Sha256::default();
    for n in names {
        let a = z
            .array(&n)
            .map_err(|e| format!("{}: {n}: {e}", path.display()))?;
        h.update(n.as_bytes());
        h.update(b"\0");
        if n == "meta" {
            let text = a
                .to_str()
                .ok_or_else(|| format!("{}: meta is not a string", path.display()))?;
            let m =
                masked_meta_keys(&text, masked).map_err(|e| format!("{}: {e}", path.display()))?;
            h.update(b"meta\0\0");
            h.update(&(m.len() as u64).to_le_bytes());
            h.update(m.as_bytes());
        } else {
            h.update(a.dtype.name().as_bytes());
            h.update(b"\0");
            h.update(format!("{:?}", a.shape).as_bytes());
            h.update(b"\0");
            h.update(&(a.data.len() as u64).to_le_bytes());
            h.update(&a.data);
        }
    }
    Ok(h.hex())
}

/// The digest of one output file with the scene's path masked as well
/// (summary.md's `- scene:` line, the npz metas' `scene`): what moved
/// between two runs of a scene made from different folders, as
/// `regen-golden` compares a run with its previous outputs (the reference
/// set's runs were made in their folders, the smoke subset's named their
/// frozen path).  Never the digests file's: that holds [`digest`].
///
/// # Errors
///
/// As [`digest`].
pub fn content_digest(dir: &Path, file: &str) -> Result<String, String> {
    let p = dir.join(file);
    match file {
        "trajectory.npz" => npz_digest(&p, &["involve", "scene"]),
        "tendon.npz" => npz_digest(&p, &["scene"]),
        "summary.md" => {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let text: String = masked_summary(&text)
                .split_inclusive('\n')
                .map(|l| {
                    if l.starts_with("- scene: ") {
                        "- scene: *\n"
                    } else {
                        l
                    }
                })
                .collect();
            Ok(involve_testkit::sha256(text.as_bytes()))
        }
        _ => digest(dir, file),
    }
}

/// The digest of one output file `file` in the run folder `dir`, as the
/// golden digests define it (the module's list).
///
/// # Errors
///
/// The file cannot be read, or is not what its name says.
pub fn digest(dir: &Path, file: &str) -> Result<String, String> {
    let p = dir.join(file);
    if file == "trajectory.npz" {
        return trajectory_digest(&p);
    }
    let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    if file == "summary.md" {
        let text = String::from_utf8(bytes).map_err(|e| format!("{}: {e}", p.display()))?;
        return Ok(involve_testkit::sha256(masked_summary(&text).as_bytes()));
    }
    Ok(involve_testkit::sha256(&bytes))
}

/// A run's step counts, from summary.md's `- mode tendon: N steps of h s
/// (H halved), I Newton iterations, F frames` line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Accepted steps.
    pub steps: u64,
    /// Halvings.
    pub halved: u64,
    /// Newton iterations.
    pub newton: u64,
    /// Output frames.
    pub frames: u64,
}

impl Counts {
    /// The counts of summary.md's text, or None without its line.
    #[must_use]
    pub fn of_summary(text: &str) -> Option<Counts> {
        let line = text
            .lines()
            .find_map(|l| l.strip_prefix("- mode tendon: "))?;
        let word = |after: &str| -> Option<u64> {
            let i = line.find(after)?;
            line[..i].rsplit([' ', '(']).next()?.parse().ok()
        };
        Some(Counts {
            steps: word(" steps of ")?,
            halved: word(" halved)")?,
            newton: word(" Newton iterations")?,
            frames: word(" frames")?,
        })
    }

    /// The counts of the run folder `dir`'s summary.md.
    ///
    /// # Errors
    ///
    /// No summary.md, or no counts line in it.
    pub fn of_run(dir: &Path) -> Result<Counts, String> {
        let p = dir.join("summary.md");
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        Counts::of_summary(&text)
            .ok_or_else(|| format!("{}: no `- mode tendon:` line", p.display()))
    }

    /// As the digests file writes them.
    #[must_use]
    pub fn to_json(self) -> Json {
        let n = |v: u64| Json::Int(i64::try_from(v).unwrap_or(i64::MAX));
        Json::Object(vec![
            ("steps".into(), n(self.steps)),
            ("halved".into(), n(self.halved)),
            ("newton".into(), n(self.newton)),
            ("frames".into(), n(self.frames)),
        ])
    }

    /// As the digests file holds them, or None.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "counts written as non-negative integers far below 2^53"
    )]
    pub fn from_json(j: &Json) -> Option<Counts> {
        let n = |k: &str| j.get(k).and_then(Json::as_f64).map(|v| v as u64);
        Some(Counts {
            steps: n("steps")?,
            halved: n("halved")?,
            newton: n("newton")?,
            frames: n("frames")?,
        })
    }
}

/// The digests file: each run's command, its four digests and its counts.
#[derive(Clone, Debug, Default)]
pub struct Digests {
    /// The commit of the binary that made them (`involve version`'s).
    pub binary_commit: String,
    /// `<set>/<run>` -> (command, the four digests in [`FILES`]' order,
    /// the counts).
    pub runs: Vec<(String, String, Vec<String>, Counts)>,
}

impl Digests {
    /// Reads `tests/golden_digests.json` (or another file of its form).
    ///
    /// # Errors
    ///
    /// The file cannot be read or is not of the form [`Digests::to_text`]
    /// writes.  A run without counts (a file written before 1.4.0) reads
    /// with zero counts.
    pub fn read(path: &Path) -> Result<Digests, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let d = loads(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let Some(Json::Object(runs)) = d.get("runs") else {
            return Err(format!("{}: no runs", path.display()));
        };
        let mut out = Digests {
            binary_commit: d
                .get("binary_commit")
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_string(),
            runs: Vec::new(),
        };
        for (run, r) in runs {
            let command = r
                .get("command")
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_string();
            let mut files = Vec::new();
            for f in FILES {
                let v = r
                    .get("files")
                    .and_then(|x| x.get(f))
                    .and_then(Json::as_str)
                    .ok_or_else(|| format!("{}: {run}: no {f}", path.display()))?;
                files.push(v.to_string());
            }
            let counts = r
                .get("counts")
                .and_then(Counts::from_json)
                .unwrap_or_default();
            out.runs.push((run.clone(), command, files, counts));
        }
        Ok(out)
    }

    /// The run `name`'s entry.
    #[must_use]
    pub fn run(&self, name: &str) -> Option<&(String, String, Vec<String>, Counts)> {
        self.runs.iter().find(|r| r.0 == name)
    }

    /// The file's text: a scene-style JSON document (`indent=1`) and a
    /// newline.
    #[must_use]
    pub fn to_text(&self) -> String {
        let runs = self
            .runs
            .iter()
            .map(|(run, command, files, counts)| {
                let files = FILES
                    .iter()
                    .zip(files)
                    .map(|(f, d)| ((*f).to_string(), Json::Str(d.clone())))
                    .collect();
                (
                    run.clone(),
                    Json::Object(vec![
                        ("command".into(), Json::Str(command.clone())),
                        ("files".into(), Json::Object(files)),
                        ("counts".into(), counts.to_json()),
                    ]),
                )
            })
            .collect();
        let doc = Json::Object(vec![
            ("what".into(), Json::Str(digests_what())),
            (
                "binary_commit".into(),
                Json::Str(self.binary_commit.clone()),
            ),
            ("runs".into(), Json::Object(runs)),
        ]);
        dumps(&doc, &DumpOptions::scene()) + "\n"
    }
}

/// The digests file's `what`: what the file is and who writes and reads
/// it, its run count [`GOLDEN_RUNS`].  [`Digests::to_text`] writes it, so a
/// change to it reaches the file at the next `regen-golden` (a header-only
/// write when no entry moved), and `crates/golden/tests/digests.rs` holds
/// the committed file's to it.
#[must_use]
pub fn digests_what() -> String {
    format!(
        "Involve's golden digests: the binary's digest of every output file of the {GOLDEN_RUNS} golden runs, \
         each scene run from tests/golden/ by its relative path (so the scene path in the npz meta and \
         summary.md is a constant), summary.md with its wall time and route-check CPU masked, \
         trajectory.npz over its members with the meta's writer version masked, and each run's step \
         counts. A golden byte moves only in a named change: crates/golden's regen-golden runs the set \
         with the release binary and writes this file (crates/golden/src/lib.rs defines the digests); \
         crates/involve/tests/golden.rs runs the set and compares."
    )
}

/// How many runs `involve run` is given to run at once: the machine's
/// cores, at most 8.
#[must_use]
pub fn jobs() -> usize {
    std::thread::available_parallelism()
        .map_or(4, std::num::NonZero::get)
        .min(8)
}

/// Runs `runs` (scene folders relative to `root`) with one `involve run
/// ... --jobs`, `extra` flags added, into folders under `out` named as
/// each scene's folder (`involve run`'s rule for shared stems).  `command`
/// makes the command that starts the binary.
///
/// # Errors
///
/// The binary does not start, or exits other than 0.
pub fn run_set(
    command: &dyn Fn() -> Command,
    root: &Path,
    runs: &[&str],
    extra: &[&str],
    out: &Path,
    jobs: usize,
) -> Result<(), String> {
    if runs.is_empty() {
        return Ok(());
    }
    let scenes: Vec<String> = runs.iter().map(|r| format!("{r}/scene.json")).collect();
    let o = command()
        .current_dir(root)
        .arg("run")
        .args(&scenes)
        .args(extra)
        .arg("--out")
        .arg(out)
        .args(["--jobs", &jobs.to_string()])
        .output()
        .map_err(|e| format!("the binary does not start: {e}"))?;
    if o.status.code() != Some(0) {
        return Err(format!(
            "involve run {extra:?} in {}: exit {:?}\n{}{}",
            root.display(),
            o.status.code(),
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ));
    }
    Ok(())
}

/// Runs every golden run from `root` (the golden root) into `out`, each
/// into `out/<set>/<run>/`: one `involve run` a set and start-check mode,
/// as the digests define.
///
/// # Errors
///
/// A run fails ([`run_set`]) or its folder cannot be moved into place.
pub fn run_golden(
    command: &dyn Fn() -> Command,
    root: &Path,
    runs: &[GoldenRun],
    out: &Path,
    jobs: usize,
) -> Result<(), String> {
    for set in SETS {
        for skip in [false, true] {
            let of: Vec<&str> = runs
                .iter()
                .filter(|r| r.name.starts_with(&format!("{set}/")) && r.no_check == skip)
                .map(|r| r.name.as_str())
                .collect();
            let tmp = out.join(format!(
                ".{set}-{}",
                if skip { "unchecked" } else { "checked" }
            ));
            let extra: &[&str] = if skip { &["--no-check"] } else { &[] };
            run_set(command, root, &of, extra, &tmp, jobs)?;
            for r in of {
                let (_, name) = r.split_once('/').unwrap_or(("", r));
                let to = out.join(r);
                if let Some(parent) = to.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                std::fs::rename(tmp.join(name), &to)
                    .map_err(|e| format!("{}: {e}", to.display()))?;
            }
            let _ = std::fs::remove_dir_all(&tmp);
        }
    }
    Ok(())
}

/// The digests and counts of the runs under `out` (laid out as
/// [`run_golden`] writes them), with `commit` as the binary's.
///
/// # Errors
///
/// A file is missing or unreadable.
pub fn digests_of(out: &Path, runs: &[GoldenRun], commit: &str) -> Result<Digests, String> {
    let mut d = Digests {
        binary_commit: commit.to_string(),
        runs: Vec::new(),
    };
    for r in runs {
        let dir = out.join(&r.name);
        let files = FILES
            .iter()
            .map(|f| digest(&dir, f))
            .collect::<Result<Vec<_>, _>>()?;
        d.runs
            .push((r.name.clone(), r.command(), files, Counts::of_run(&dir)?));
    }
    Ok(d)
}

/// The largest change of one array between two npz files: the largest
/// |after - before| over its elements (NaN against NaN is no change, NaN
/// against a number an infinite one), or why there is no number.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// The largest absolute difference.
    Max(f64),
    /// The two arrays differ in shape (another number of frames).
    Shape(Vec<usize>, Vec<usize>),
    /// One of the files has no such array.
    Absent,
}

impl std::fmt::Display for Change {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Change::Max(v) if *v == 0.0 => write!(f, "0"),
            Change::Max(v) => write!(f, "{v:.2e}"),
            Change::Shape(a, b) => write!(f, "shape {a:?}->{b:?}"),
            Change::Absent => write!(f, "-"),
        }
    }
}

/// An array's shape and its values.
type Shaped = (Vec<usize>, Vec<f64>);

/// The largest change of `member` from `before` to `after` (two npz
/// files): the measure the earlier comparison scripts used (the
/// largest absolute difference), here in Rust.
///
/// # Errors
///
/// A file cannot be read.
pub fn largest_change(before: &Path, after: &Path, member: &str) -> Result<Change, String> {
    let read = |p: &Path| -> Result<Option<Shaped>, String> {
        let mut z =
            involve_viewer::npz::Npz::open(p).map_err(|e| format!("{}: {e}", p.display()))?;
        if !z.has(member) {
            return Ok(None);
        }
        let a = z
            .array(member)
            .map_err(|e| format!("{}: {member}: {e}", p.display()))?;
        let v = a
            .to_f64()
            .ok_or_else(|| format!("{}: {member} is not numeric", p.display()))?;
        Ok(Some((a.shape, v)))
    };
    let (Some((sa, a)), Some((sb, b))) = (read(before)?, read(after)?) else {
        return Ok(Change::Absent);
    };
    if sa != sb {
        return Ok(Change::Shape(sa, sb));
    }
    let mut m = 0.0f64;
    for (x, y) in a.iter().zip(&b) {
        let d = if (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits() {
            0.0
        } else {
            let d = (y - x).abs();
            if d.is_nan() { f64::INFINITY } else { d }
        };
        m = m.max(d);
    }
    Ok(Change::Max(m))
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "a test: a failed unwrap is a failed test"
    )]

    use super::*;

    #[test]
    fn the_counts_line_is_read() {
        let s = "x\n- mode tendon: 2425 steps of 0.0002 s (3 halved), 7381 Newton iterations, 486 frames\n";
        assert_eq!(
            Counts::of_summary(s),
            Some(Counts {
                steps: 2425,
                halved: 3,
                newton: 7381,
                frames: 486
            })
        );
        assert_eq!(Counts::of_summary("- mode tendon: 12 steps"), None);
        let c = Counts::of_summary(s).unwrap();
        assert_eq!(Counts::from_json(&c.to_json()), Some(c));
    }

    #[test]
    fn the_meta_masks_the_writer_alone() {
        let a = r#"{"bodies": ["A"], "involve": "1.3.1", "scene": "scene.json"}"#;
        let b = r#"{"bodies": ["A"], "involve": "1.4.0", "scene": "scene.json"}"#;
        let c = r#"{"bodies": ["B"], "involve": "1.3.1", "scene": "scene.json"}"#;
        assert_eq!(masked_meta(a).unwrap(), masked_meta(b).unwrap());
        assert_ne!(masked_meta(a).unwrap(), masked_meta(c).unwrap());
        assert_eq!(
            masked_meta(a).unwrap(),
            r#"{"bodies": ["A"], "involve": "*", "scene": "scene.json"}"#
        );
        assert!(masked_meta("[1]").is_err());
    }

    #[test]
    fn the_summary_masks_what_a_run_cannot_repeat() {
        let a = "- route checks: 6 (0.3 s CPU)\n- wall time 0.7 s\n- energy (J): in 1\n";
        let b = "- route checks: 6 (0.9 s CPU)\n- wall time 0.2 s\n- energy (J): in 1\n";
        let c = "- route checks: 6 (0.9 s CPU)\n- wall time 0.2 s\n- energy (J): in 2\n";
        assert_eq!(masked_summary(a), masked_summary(b));
        assert_ne!(masked_summary(a), masked_summary(c));
    }
}
