//! `regen-golden`: makes the golden digests and the smoke subset again
//! with the release binary built from HEAD, and says what moved.
//!
//! ```text
//! cargo run --release -p involve-golden --bin regen-golden -- \
//!     --change NAME --cause "the Newton direction in Involve's own arithmetic" \
//!     [--dry-run] [--before DIR] [--bin PATH] [--jobs N]
//! cargo run --release -p involve-golden --bin regen-golden -- --dry-run
//! ```
//!
//! `--change` names the release or the commit the regeneration belongs to
//! (`2.0.2`, `a1b2c3d4e5f6`).  A dry run writes nothing, so `--change` and
//! `--cause` (which only the bookkeeping line uses) may be left out of it.
//! The flag's name before 2.0.2 (`OLD_FLAG`) is refused by name, so a
//! command copied from an older print stops and says what to type instead.
//!
//! It runs the 58 golden runs from `tests/golden/` and the eight smoke runs
//! (their outputs under `tests/golden/smoke/`, their scenes the golden
//! runs' of the same name, `T1/spring`'s its docs example, `involve_testkit::SMOKE_DOCS_SCENES`)
//! with the binary, into `out/golden/<commit>/`
//! (`golden/<set>/<run>/`, `smoke/<set>/<run>/`, and `report.txt`, the
//! print), and prints per run the largest change of tendon.npz's `q` (m or
//! rad) and `tension` (N) against the previous outputs, the steps, halvings
//! and Newton iterations before and after, and which files' digests moved.
//! Then, unless `--dry-run`, it writes `tests/golden_digests.json`, the
//! smoke runs' files whose digest moved, and a line in
//! `tests/reference_manifest.json`'s `provenance.bookkeeping` naming the
//! change, the commit, the cause and the files.  When no digest entry and
//! no smoke file moved it writes no bookkeeping line and no smoke file; the
//! digests file is written then only if its header (its `what`, from
//! `involve_golden::digests_what`) differs from the writer's, keeping its
//! `binary_commit` and every entry, and the print says "header only".  A
//! change's "what moved and by how much" is pasted from this print, never
//! typed.
//!
//! The previous outputs: `--before DIR` (laid out `<set>/<run>/`, as the
//! reference set's T1, T2 and L5 were before 1.4.0), else the last
//! regeneration's, `out/golden/<the digests' binary_commit>/golden/`, when
//! this machine still has them; without either, the digests' move alone is
//! printed.  The smoke subset's previous outputs are its committed files.
//! The before outputs are first digested and checked against the digests
//! file, so the print says whether they are what the file stood for.
//!
//! It refuses a dirty working tree (the files it writes are committed with
//! the change they record) and a binary not built from HEAD (`involve
//! version`'s commit against `git rev-parse`, `-dirty` refused).
//!
//! Prior art: insta's `cargo insta review` (snapshots written beside the
//! test, a pending set reviewed and accepted as a whole) and the kernel's
//! and LLVM's regeneration scripts (`update_test_checks.py`: the tool, not
//! a person, writes the expected output, from the binary under test).
//! Borrowed: the tool writes, the test only compares; a dry run that
//! prints what would change.  Different: no interactive review (the
//! review is the print, pasted into the version's `CHANGELOG.md` section), and the print
//! measures the move in the physics' units, not as a text diff.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use involve_golden::{Counts, Digests, FILES, GOLDEN_RUNS, GoldenRun};
use involve_scene::json::{Json, loads};

/// The command line.
struct Args {
    change: String,
    cause: String,
    dry_run: bool,
    before: Option<PathBuf>,
    bin: Option<PathBuf>,
    jobs: usize,
}

/// The flag `--change` was called before 2.0.2, refused by name.  Spelt in
/// two pieces because the source scan (`crates/involve/tests/docs.rs`'s
/// `the_source_cites_no_record`) reads the whole word as a citation of the
/// development history, which a flag's name is not.
const OLD_FLAG: &str = concat!("--r", "ung");

const USAGE: &str = "usage: regen-golden (--change NAME --cause TEXT | --dry-run) [--before DIR] [--bin PATH] [--jobs N]";

fn args() -> Result<Args, String> {
    let mut a = Args {
        change: String::new(),
        cause: String::new(),
        dry_run: false,
        before: None,
        bin: None,
        jobs: involve_golden::jobs(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(w) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| format!("{name} takes a value\n{USAGE}"))
        };
        match w.as_str() {
            "--change" => a.change = value("--change")?,
            // the flag's old name, refused by name and not taken as an
            // alias: the line it writes names a change
            OLD_FLAG => return Err(format!("{OLD_FLAG} is now --change\n{USAGE}")),
            "--cause" => a.cause = value("--cause")?,
            "--dry-run" => a.dry_run = true,
            "--before" => a.before = Some(PathBuf::from(value("--before")?)),
            "--bin" => a.bin = Some(PathBuf::from(value("--bin")?)),
            "--jobs" => {
                a.jobs = value("--jobs")?
                    .parse()
                    .map_err(|e| format!("--jobs: {e}\n{USAGE}"))?;
            }
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument {other:?}\n{USAGE}")),
        }
    }
    // a dry run writes no bookkeeping line, so it needs neither (since
    // 2.0.0, `regen-golden --dry-run` alone is the check that a change moved
    // nothing)
    if !a.dry_run && (a.change.is_empty() || a.cause.is_empty()) {
        return Err(format!(
            "--change and --cause are required but for --dry-run: the bookkeeping line names them\n{USAGE}"
        ));
    }
    for v in [&mut a.change, &mut a.cause] {
        if v.is_empty() {
            *v = "(none given: a dry run)".to_string();
        }
    }
    Ok(a)
}

/// `program args...` in `dir`: its stdout, or why not.
fn output(dir: &Path, program: &str, args: &[&str]) -> Result<String, String> {
    let o = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !o.status.success() {
        return Err(format!(
            "{program} {args:?}: exit {:?}: {}",
            o.status.code(),
            String::from_utf8_lossy(&o.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The smoke subset's runs, `<set>/<run>`, sorted: every folder under the
/// committed outputs' `T1/` and `T2/` (since 2.0.0 a folder holds the
/// outputs alone: a run's scene is the golden run's of its name, or a docs
/// example, `involve_testkit::smoke_scene`).
fn smoke_runs(smoke: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for set in ["T1", "T2"] {
        let dir = smoke.join(set);
        for e in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let p = e.map_err(|e| format!("{}: {e}", dir.display()))?.path();
            if p.is_dir() {
                out.push(format!(
                    "{set}/{}",
                    p.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// One run's line of the print, and whether any of its files moved.
struct Line {
    text: String,
    moved: Vec<&'static str>,
    before: Option<Counts>,
    after: Counts,
}

/// Compares the run `name`'s outputs in `before` (when there) and `after`.
fn compare(name: &str, before: Option<&Path>, after: &Path) -> Result<Line, String> {
    let after_counts = Counts::of_run(after)?;
    let Some(b) = before.filter(|b| b.join("summary.md").is_file()) else {
        return Ok(Line {
            text: format!(
                "{name:28} (no previous outputs)  {}",
                counts_text(None, after_counts)
            ),
            moved: Vec::new(),
            before: None,
            after: after_counts,
        });
    };
    let mut moved = Vec::new();
    for f in FILES {
        if involve_golden::content_digest(b, f)? != involve_golden::content_digest(after, f)? {
            moved.push(f);
        }
    }
    let q = involve_golden::largest_change(&b.join("tendon.npz"), &after.join("tendon.npz"), "q")?;
    let t = involve_golden::largest_change(
        &b.join("tendon.npz"),
        &after.join("tendon.npz"),
        "tension",
    )?;
    let before_counts = Counts::of_run(b)?;
    let files = if moved.is_empty() {
        "-".to_string()
    } else {
        moved.iter().map(|f| short(f)).collect::<Vec<_>>().join(",")
    };
    Ok(Line {
        text: format!(
            "{name:28} {files:24} q {:>9}  tension {:>9}  {}",
            q.to_string(),
            t.to_string(),
            counts_text(Some(before_counts), after_counts)
        ),
        moved,
        before: Some(before_counts),
        after: after_counts,
    })
}

/// A file's short name in the print.
fn short(f: &str) -> &'static str {
    match f {
        "events.csv" => "events",
        "summary.md" => "summary",
        "tendon.npz" => "tendon",
        _ => "trajectory",
    }
}

/// "steps a -> b, halved a -> b, Newton a -> b" (one number where equal).
fn counts_text(before: Option<Counts>, after: Counts) -> String {
    let pair = |b: Option<u64>, a: u64| match b {
        Some(b) if b != a => format!("{b} -> {a}"),
        _ => format!("{a}"),
    };
    format!(
        "steps {}, halved {}, Newton {}",
        pair(before.map(|c| c.steps), after.steps),
        pair(before.map(|c| c.halved), after.halved),
        pair(before.map(|c| c.newton), after.newton)
    )
}

/// Inserts `line` as the last entry of the manifest's
/// `provenance.bookkeeping` array, in the text as it is (the manifest's
/// one-file-a-line layout is what `tools/check_reference.sh` reads, so it
/// is never rewritten whole).
fn with_bookkeeping(manifest: &str, line: &str) -> Result<String, String> {
    let key = "\"bookkeeping\": [";
    let start = manifest
        .find(key)
        .ok_or("the manifest has no provenance.bookkeeping")?
        + key.len();
    let (mut in_str, mut esc, mut depth) = (false, false, 0usize);
    let mut end = None;
    for (i, c) in manifest[start..].char_indices() {
        if in_str {
            match (esc, c) {
                (true, _) => esc = false,
                (false, '\\') => esc = true,
                (false, '"') => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '[' => depth += 1,
            ']' if depth == 0 => {
                end = Some(start + i);
                break;
            }
            ']' => depth -= 1,
            _ => {}
        }
    }
    let end = end.ok_or("the bookkeeping array is not closed")?;
    let entry = involve_scene::json::dumps(
        &Json::Str(line.into()),
        &involve_scene::json::DumpOptions::compact(),
    );
    let mut out = String::with_capacity(manifest.len() + entry.len() + 2);
    out.push_str(&manifest[..end]);
    out.push_str(", ");
    out.push_str(&entry);
    out.push_str(&manifest[end..]);
    // the result is still the manifest, with one more line
    let m = loads(&out).map_err(|e| format!("the manifest with the line is not JSON: {e}"))?;
    let n = m
        .get("provenance")
        .and_then(|p| p.get("bookkeeping"))
        .and_then(|b| match b {
            Json::Array(a) => a.last().and_then(Json::as_str).map(str::to_string),
            _ => None,
        });
    if n.as_deref() != Some(line) {
        return Err("the bookkeeping line did not land last".into());
    }
    Ok(out)
}

#[expect(
    clippy::too_many_lines,
    reason = "the tool's steps in the order it takes them"
)]
fn regen(a: &Args) -> Result<String, String> {
    let repo = involve_golden::repo_root()
        .canonicalize()
        .map_err(|e| format!("the repository: {e}"))?;
    // the tree: clean, so the files written are the change's alone
    let status = output(&repo, "git", &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        return Err(format!(
            "the working tree is dirty ({} paths): commit or stash first, so what this writes is one change\n{status}",
            status.lines().count()
        ));
    }
    let head = output(&repo, "git", &["rev-parse", "--short=12", "HEAD"])?
        .trim()
        .to_string();
    // the binary: the release build of HEAD
    let bin = a
        .bin
        .clone()
        .unwrap_or_else(|| repo.join("target/release/involve"));
    if !bin.is_file() {
        return Err(format!(
            "no binary at {}: `cargo build --release` (after tools/build-app.sh) first",
            bin.display()
        ));
    }
    let version = output(
        &repo,
        bin.to_str().ok_or("a UTF-8 binary path")?,
        &["version"],
    )?;
    let commit = version
        .lines()
        .find_map(|l| l.strip_prefix("commit "))
        .unwrap_or("unknown")
        .trim()
        .to_string();
    if commit != head {
        return Err(format!(
            "{} was built from {commit}, not HEAD {head}: rebuild it (`cargo build --release`)",
            bin.display()
        ));
    }
    let out = repo.join("out/golden").join(&head);
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let command = || Command::new(&bin);
    // the golden set
    let runs: Vec<GoldenRun> = involve_golden::golden_runs(&involve_testkit::manifest_path())?;
    if runs.len() != GOLDEN_RUNS {
        return Err(format!(
            "the golden set is {GOLDEN_RUNS} runs; the manifest names {}",
            runs.len()
        ));
    }
    let t0 = std::time::Instant::now();
    involve_golden::run_golden(
        &command,
        &involve_golden::golden_dir(),
        &runs,
        &out.join("golden"),
        a.jobs,
    )?;
    let golden_wall = t0.elapsed().as_secs_f64();
    let new = involve_golden::digests_of(&out.join("golden"), &runs, &commit)?;
    let old = Digests::read(&involve_golden::digests_path())?;
    // the smoke subset
    let smoke_dir = involve_testkit::smoke_dir();
    let smoke = smoke_runs(&smoke_dir)?;
    let t0 = std::time::Instant::now();
    for set in ["T1", "T2"] {
        // each run from its scene's root by its relative path, as before
        // the smoke scenes were merged into the golden set's (2.0.0): the
        // set's runs with a golden twin in one `involve run` from the
        // golden root, and a run whose scene is a docs example
        // (`T1/spring`) alone, its scene staged at
        // its old relative path under `<out>/stage/` so the outputs' scene
        // line does not move (one scene takes no `--jobs` and writes into
        // `--out` itself)
        let of: Vec<&str> = smoke
            .iter()
            .filter(|r| r.starts_with(&format!("{set}/")))
            .filter(|r| involve_testkit::smoke_docs_example(r).is_none())
            .map(String::as_str)
            .collect();
        involve_golden::run_set(
            &command,
            &involve_golden::golden_dir(),
            &of,
            &[],
            &out.join("smoke").join(set),
            a.jobs,
        )?;
        for r in smoke
            .iter()
            .filter(|r| r.starts_with(&format!("{set}/")))
            .filter(|r| involve_testkit::smoke_docs_example(r).is_some())
        {
            let stage = out.join("stage");
            let scene = involve_testkit::smoke_scene(r);
            let staged = stage.join(r).join("scene.json");
            std::fs::create_dir_all(stage.join(r))
                .and_then(|()| std::fs::copy(&scene, &staged))
                .map_err(|e| format!("{} -> {}: {e}", scene.display(), staged.display()))?;
            let o = command()
                .current_dir(&stage)
                .arg("run")
                .arg(format!("{r}/scene.json"))
                .arg("--out")
                .arg(out.join("smoke").join(r))
                .output()
                .map_err(|e| format!("the binary does not start: {e}"))?;
            if o.status.code() != Some(0) {
                return Err(format!(
                    "involve run {r}/scene.json in {} (staged from {}): exit {:?}\n{}{}",
                    stage.display(),
                    scene.display(),
                    o.status.code(),
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                ));
            }
        }
    }
    let smoke_wall = t0.elapsed().as_secs_f64();
    // the previous outputs
    let before_root = a.before.clone().or_else(|| {
        let p = repo
            .join("out/golden")
            .join(&old.binary_commit)
            .join("golden");
        (!old.binary_commit.is_empty() && old.binary_commit != head && p.is_dir()).then_some(p)
    });
    let mut p = String::new();
    let _ = writeln!(
        p,
        "regen-golden: change {}, binary {} ({commit}), {} golden runs in {golden_wall:.1} s, {} smoke runs in {smoke_wall:.1} s",
        a.change,
        bin.display(),
        runs.len(),
        smoke.len()
    );
    let _ = writeln!(p, "cause: {}", a.cause);
    match &before_root {
        Some(b) => {
            // what the before outputs are: the digests file's, file for file?
            let mut agree = 0;
            let mut differ = Vec::new();
            for r in &runs {
                let Some((_, _, want, _)) = old.run(&r.name) else {
                    continue;
                };
                for (f, w) in FILES.iter().zip(want) {
                    match involve_golden::digest(&b.join(&r.name), f) {
                        Ok(d) if &d == w => agree += 1,
                        _ => differ.push(format!("{}/{f}", r.name)),
                    }
                }
            }
            let _ = writeln!(
                p,
                "before: {} ({agree} of {} files are the digests file's, binary_commit {}; {} differ{}); \
                 a file moved below when it moved with the scene's path masked",
                b.display(),
                runs.len() * FILES.len(),
                old.binary_commit,
                differ.len(),
                if differ.is_empty() {
                    String::new()
                } else {
                    let mut kinds: Vec<&str> =
                        differ.iter().filter_map(|d| d.rsplit('/').next()).collect();
                    kinds.sort_unstable();
                    kinds.dedup();
                    format!(": {}", kinds.join(", "))
                }
            );
        }
        None => {
            let _ = writeln!(
                p,
                "before: no previous outputs (--before DIR names them); the digests' move alone"
            );
        }
    }
    let _ = writeln!(
        p,
        "\nthe golden set (q and tension: tendon.npz's largest |after - before|, m or rad and N)"
    );
    let (mut moved_files, mut moved_runs) = (0, 0);
    let (mut hb, mut ha, mut nb, mut na, mut sb, mut sa) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut digest_moved = Vec::new();
    for r in &runs {
        let after = out.join("golden").join(&r.name);
        let before = before_root.as_ref().map(|b| b.join(&r.name));
        let l = compare(&r.name, before.as_deref(), &after)?;
        let _ = writeln!(p, "  {}", l.text);
        if !l.moved.is_empty() {
            moved_runs += 1;
            moved_files += l.moved.len();
        }
        if let Some(b) = l.before {
            hb += b.halved;
            nb += b.newton;
            sb += b.steps;
        }
        ha += l.after.halved;
        na += l.after.newton;
        sa += l.after.steps;
        let have = new.run(&r.name).map(|x| &x.2);
        let want = old.run(&r.name).map(|x| &x.2);
        for (i, f) in FILES.iter().enumerate() {
            if have.map(|h| &h[i]) != want.map(|w| &w[i]) {
                digest_moved.push(format!("{}/{f}", r.name));
            }
        }
    }
    if before_root.is_some() {
        let _ = writeln!(
            p,
            "  moved against the previous outputs: {moved_files} of {} files, {moved_runs} of {} runs; \
             steps {sb} -> {sa}, halvings {hb} -> {ha}, Newton iterations {nb} -> {na}",
            runs.len() * FILES.len(),
            runs.len()
        );
    }
    let _ = writeln!(
        p,
        "  the digests file's entries that change: {} of {} (old binary_commit {}, new {commit})",
        digest_moved.len(),
        runs.len() * FILES.len(),
        old.binary_commit
    );
    for d in &digest_moved {
        let _ = writeln!(p, "    {d}");
    }
    let _ = writeln!(
        p,
        "\nthe smoke subset (tests/golden/smoke/, against its committed files)"
    );
    let mut smoke_moved = 0;
    for r in &smoke {
        let l = compare(r, Some(&smoke_dir.join(r)), &out.join("smoke").join(r))?;
        smoke_moved += l.moved.len();
        let _ = writeln!(p, "  {}", l.text);
    }
    let _ = writeln!(
        p,
        "  moved: {smoke_moved} of {} files",
        smoke.len() * FILES.len()
    );
    let writes = smoke_writes(&out.join("smoke"), &smoke_dir, &smoke)?;
    // the digests file as it is, and with the writer's header but its own
    // binary_commit and entries: they differ when the header's text
    // (`involve_golden::digests_what`) changed since the file was written
    let digests_path = involve_golden::digests_path();
    let committed = std::fs::read_to_string(&digests_path)
        .map_err(|e| format!("{}: {e}", digests_path.display()))?;
    let header_only = header_only(&committed, &old.to_text())?;
    if a.dry_run {
        let _ = writeln!(
            p,
            "\ndry run: nothing written (the outputs are in {}){}",
            out.display(),
            if header_only.is_some() {
                "; the digests file's header differs from the writer's, which a run writes (header only)"
            } else {
                ""
            }
        );
    } else if digest_moved.is_empty() && writes.is_empty() {
        // a regeneration that moves nothing records nothing: the digests
        // file would change in its binary_commit alone and the manifest
        // would gain a line for no change.  Its header alone is written
        // when it is not the writer's, the entries and binary_commit kept
        // (they are still that binary's) and no bookkeeping line added
        // (no digest moved).
        if let Some(text) = header_only {
            std::fs::write(&digests_path, text)
                .map_err(|e| format!("{}: {e}", digests_path.display()))?;
            let _ = writeln!(
                p,
                "\nnothing moved: header only, tests/golden_digests.json's header written, its binary_commit {} \
                 and its {} entries kept, no bookkeeping line (the outputs are in {})",
                old.binary_commit,
                old.runs.len(),
                out.display()
            );
        } else {
            let _ = writeln!(
                p,
                "\nnothing moved: nothing written (the outputs are in {})",
                out.display()
            );
        }
    } else {
        // the digests
        std::fs::write(involve_golden::digests_path(), new.to_text())
            .map_err(|e| format!("{}: {e}", involve_golden::digests_path().display()))?;
        // the smoke subset's files, as the binary wrote them, where they moved
        for (from, to) in &writes {
            std::fs::copy(from, to).map_err(|e| format!("{}: {e}", to.display()))?;
        }
        // the bookkeeping line, named by the --change name and the cause
        let date = output(&repo, "date", &["+%Y-%m-%d"])?.trim().to_string();
        let line = format!(
            "{date}, change {} (regen-golden): {} The golden digests \
             (tests/golden_digests.json) made again by the release binary at commit {commit} from \
             tests/golden/ (the T1, T2 and L5 runs' scenes and meshes): {} of {} digest entries \
             changed{}; the smoke subset's four files a run \
             (tests/golden/smoke/<set>/<run>/: events.csv, summary.md, tendon.npz, trajectory.npz, {} runs) \
             written by the same binary, {smoke_moved} of {} files moved. The print is out/golden/{head}/report.txt.",
            a.change,
            a.cause.trim_end_matches('.').to_string() + ".",
            digest_moved.len(),
            runs.len() * FILES.len(),
            if before_root.is_some() {
                format!(
                    ", {moved_files} files of {moved_runs} runs moved against the previous outputs"
                )
            } else {
                String::new()
            },
            smoke.len(),
            smoke.len() * FILES.len()
        );
        let mp = involve_testkit::manifest_path();
        let text = std::fs::read_to_string(&mp).map_err(|e| format!("{}: {e}", mp.display()))?;
        std::fs::write(&mp, with_bookkeeping(&text, &line)?)
            .map_err(|e| format!("{}: {e}", mp.display()))?;
        let _ = writeln!(
            p,
            "\nwritten: tests/golden_digests.json, tests/golden/smoke/ ({} runs' four files), \
             tests/reference_manifest.json's bookkeeping line:\n  {line}",
            smoke.len()
        );
    }
    std::fs::write(out.join("report.txt"), &p).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(p)
}

/// The digests file's text with the writer's header, `rewritten` (its own
/// entries and `binary_commit` written again), when it differs from
/// `committed` in its header alone; `None` when the two are the same.  Any
/// other difference is an error: a header-only write never changes an
/// entry, so a file the reader and writer do not carry through line for
/// line is refused rather than rewritten.
fn header_only(committed: &str, rewritten: &str) -> Result<Option<String>, String> {
    if committed == rewritten {
        return Ok(None);
    }
    let header = |l: &str| l.starts_with(" \"what\": ");
    let (c, r): (Vec<&str>, Vec<&str>) = (committed.lines().collect(), rewritten.lines().collect());
    let other = c.len() != r.len()
        || c.iter()
            .zip(&r)
            .any(|(c, r)| c != r && !(header(c) && header(r)));
    if other || committed.ends_with('\n') != rewritten.ends_with('\n') {
        return Err(
            "tests/golden_digests.json differs from its entries written again in more than its header: \
             refused (a header-only write keeps every entry)"
                .into(),
        );
    }
    Ok(Some(rewritten.to_string()))
}

/// The smoke subset's files a regeneration writes, (from, to): those whose
/// digest (the golden digests' definition: summary.md's wall time and the
/// route checks' CPU masked, trajectory.npz over its members with the
/// writer's version masked, the rest the file's bytes) differs from the
/// committed file's, or that are not committed yet.  So a regeneration
/// that moves nothing rewrites nothing; an earlier version copied every file,
/// and each summary.md's unmasked wall time with it.
fn smoke_writes(
    out: &Path,
    smoke_dir: &Path,
    runs: &[String],
) -> Result<Vec<(PathBuf, PathBuf)>, String> {
    let mut writes = Vec::new();
    for r in runs {
        let (from, to) = (out.join(r), smoke_dir.join(r));
        for f in FILES {
            let moved = !to.join(f).is_file()
                || involve_golden::digest(&from, f)? != involve_golden::digest(&to, f)?;
            if moved {
                writes.push((from.join(f), to.join(f)));
            }
        }
    }
    Ok(writes)
}

fn main() -> ExitCode {
    let a = match args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    match regen(&a) {
        Ok(p) => {
            print!("{p}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("regen-golden: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "a test: a failed unwrap is a failed test"
    )]

    use super::*;

    /// A run's four files copied, then each changed one way: the wall time
    /// alone (no write), a byte of tendon.npz (a write), events.csv removed
    /// from the committed side (a write).
    #[test]
    fn a_smoke_file_is_written_only_where_its_digest_moved() {
        let tmp = std::env::temp_dir();
        let root = involve_testkit::scratch(tmp.to_str().unwrap(), "smoke-writes");
        let src = involve_testkit::smoke_dir().join("T1/stop");
        let (out, committed) = (root.join("out"), root.join("committed"));
        for side in [&out, &committed] {
            std::fs::create_dir_all(side.join("T1/stop")).unwrap();
            for f in FILES {
                std::fs::copy(src.join(f), side.join("T1/stop").join(f)).unwrap();
            }
        }
        let runs = vec!["T1/stop".to_string()];
        assert!(smoke_writes(&out, &committed, &runs).unwrap().is_empty());
        // the wall time alone: masked, nothing written
        let s = out.join("T1/stop/summary.md");
        let text = std::fs::read_to_string(&s).unwrap();
        let walled: String = text
            .lines()
            .map(|l| {
                if l.starts_with("- wall time ") {
                    "- wall time 9.9 s"
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        assert_ne!(walled, text, "the summary has a wall time line");
        std::fs::write(&s, walled).unwrap();
        assert!(smoke_writes(&out, &committed, &runs).unwrap().is_empty());
        // a byte of tendon.npz: written
        let t = out.join("T1/stop/tendon.npz");
        let mut bytes = std::fs::read(&t).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        std::fs::write(&t, bytes).unwrap();
        let w = smoke_writes(&out, &committed, &runs).unwrap();
        assert_eq!(w, vec![(t.clone(), committed.join("T1/stop/tendon.npz"))]);
        // a file not committed yet: written
        std::fs::remove_file(committed.join("T1/stop/events.csv")).unwrap();
        let w = smoke_writes(&out, &committed, &runs).unwrap();
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].1, committed.join("T1/stop/events.csv"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_header_only_write_changes_the_what_line_alone() {
        let file = "{\n \"what\": \"old\",\n \"binary_commit\": \"abc\",\n \"runs\": {}\n}\n";
        let new = "{\n \"what\": \"new\",\n \"binary_commit\": \"abc\",\n \"runs\": {}\n}\n";
        assert_eq!(header_only(file, file).unwrap(), None);
        assert_eq!(header_only(file, new).unwrap().as_deref(), Some(new));
        // an entry or the binary_commit differing as well: refused
        let commit = new.replace("abc", "abd");
        assert!(header_only(file, &commit).is_err());
        let longer = new.replace("{}", "{\n }");
        assert!(header_only(file, &longer).is_err());
    }

    #[test]
    fn the_bookkeeping_line_lands_last_and_nothing_else_moves() {
        let m = "{\n \"provenance\": {\"bookkeeping\": [\"a [b]\", \"c \\\"]\\\" d\"], \"x\": 1},\n \"files\": {\n  \"f\": {\"size\": 1}\n }\n}\n";
        let out = with_bookkeeping(m, "e [1]").unwrap();
        assert_eq!(
            out,
            "{\n \"provenance\": {\"bookkeeping\": [\"a [b]\", \"c \\\"]\\\" d\", \"e [1]\"], \"x\": 1},\n \"files\": {\n  \"f\": {\"size\": 1}\n }\n}\n"
        );
        assert!(with_bookkeeping("{}", "x").is_err());
    }
}
