//! The workflow the docs teach, run as the pages write it (rung AG.6,
//! 1.22.0, item 6):
//! `docs/building-scenes.md`'s *Checking and running a step* and
//! `docs/cli.md`'s *A worked session* teach one path, in this order: the
//! assets in a folder, `involve pack` making the `.iscene`, `involve run
//! x.iscene` making `x.isim`, `involve view x.isim`, `involve export` for
//! a number; the loose folder (`--out DIR`, `unpack`) after it.
//!
//! Every fenced `involve ...` line under those headings is read and run,
//! in the page's order, in a scratch copy of `docs/` (the pages say "from
//! the folder that holds `docs/`"), with the exit status the page states
//! (the paragraph after its block, `Exit status N.`, as `cli.md` writes
//! it; 0 when the page says nothing).  A line fails the test when it
//! cannot be run (a placeholder, a shell word other than the binary's, a
//! missing input) and when its scene is not under `docs/examples/` or a
//! file an earlier line wrote.  `involve view` never exits: run with
//! `INVOLVE_NO_BROWSER`, its first line must be the address, and it is
//! stopped there.  Prior art (cram's and trycmd's `$` lines in a sandbox
//! copy, rustdoc's doctests) is in the rung's notes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::BufRead as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The sections that teach the path: (file, heading line).  A section
/// runs to the next heading of its level or higher.
const SECTIONS: [(&str, &str); 2] = [
    ("docs/building-scenes.md", "## Checking and running a step"),
    ("docs/cli.md", "## A worked session"),
];

/// Where a page's scenes live, relative to the folder that holds `docs/`.
const SCENES: &str = "docs/examples/";

/// The words before an exit status in the paragraph after a block.
const STATUS: &str = "Exit status ";

/// The first line `involve view` prints (`crates/cli`, the server's
/// address line).
const VIEW_LINE: &str = "Involve UI: http://127.0.0.1:";

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

/// One command a page shows: its words after the binary's name, the exit
/// status the page states, the line as written (for messages).
#[derive(Debug)]
struct Line {
    args: Vec<String>,
    status: i32,
    text: String,
}

/// The lines of `text` from `heading` to the next heading of its level or
/// higher (outside fences).
fn section<'a>(text: &'a str, heading: &str) -> Vec<&'a str> {
    let level = heading.chars().take_while(|&c| c == '#').count();
    let mut lines = text.lines().skip_while(|l| *l != heading);
    assert!(lines.next().is_some(), "no heading {heading:?}");
    let mut fenced = false;
    let mut out = Vec::new();
    for l in lines {
        if l.starts_with("```") {
            fenced = !fenced;
        }
        let hashes = l.chars().take_while(|&c| c == '#').count();
        if !fenced && hashes > 0 && hashes <= level && l[hashes..].starts_with(' ') {
            break;
        }
        out.push(l);
    }
    out
}

/// A command line split into words: whitespace outside quotes, `'...'`
/// and `"..."` kept whole, a `#` word ending the line (a comment).
fn words(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut w = String::new();
    let mut quote = None;
    let mut started = false;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => w.push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started {
                    out.push(std::mem::take(&mut w));
                    started = false;
                }
            }
            None if c == '#' && !started => break,
            None => {
                w.push(c);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return Err(format!("an unclosed quote in {line:?}"));
    }
    if started {
        out.push(w);
    }
    Ok(out)
}

/// The binary's name as a page writes it: `involve`, `./involve`,
/// `../involve`, `involve.exe`.
fn is_binary(w: &str) -> bool {
    matches!(
        w.trim_start_matches("../").trim_start_matches("./"),
        "involve" | "involve.exe"
    )
}

/// The commands of a section, in order.  In a block that shows output
/// (`$ ` lines), only the `$ ` lines are commands; in another, every line
/// that starts with the binary's name.  A `$ ` line of another program
/// (`ls`, `cat`) is shown output and not run; a non-`$` `cd` line in a
/// command block is refused when it sits among the binary's lines, since
/// the lines after it would run elsewhere.  Other programs' lines
/// (README's step 1 downloads with `sha256sum`, `chmod`, `mv`) are not
/// run and not refused: they leave the folder where it is (AG.6's
/// verifier's note 2 narrowed this comment to what the code does).
fn commands(lines: &[&str]) -> Result<Vec<Line>, String> {
    let mut out: Vec<Line> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        // An indented fence (inside a list item) would be skipped by the
        // column-0 test below and its lines never run: refused by name
        // (AG.6's verifier's note 5).
        if !lines[i].starts_with("```") && lines[i].trim_start().starts_with("```") {
            return Err(format!(
                "{:?}: an indented fence; its commands would not be run (start the fence at \
                 column 0)",
                lines[i]
            ));
        }
        if !lines[i].starts_with("```") {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < lines.len() && !lines[end].starts_with("```") {
            end += 1;
        }
        let block = &lines[start..end.min(lines.len())];
        let prompted = block.iter().any(|l| l.starts_with("$ "));
        let mut found = Vec::new();
        let mut others = Vec::new();
        for l in block {
            let cmd = if prompted {
                match l.strip_prefix("$ ") {
                    Some(c) => c,
                    None => continue,
                }
            } else {
                l
            };
            let ws = words(cmd)?;
            match ws.first() {
                Some(w) if is_binary(w) => found.push(Line {
                    args: ws[1..].to_vec(),
                    status: 0,
                    text: cmd.trim().to_string(),
                }),
                Some(w) if !prompted && w == "cd" => others.push(cmd.trim().to_string()),
                _ => {}
            }
        }
        if !found.is_empty() && !others.is_empty() {
            return Err(format!(
                "a block runs {others:?} among the binary's lines: the lines cannot be run \
                 from the folder that holds docs/"
            ));
        }
        // the paragraph after the block: "Exit status N." states the
        // status of the block's last command (cli.md's form)
        let mut j = end + 1;
        while j < lines.len() && lines[j].trim().is_empty() {
            j += 1;
        }
        if let (Some(last), Some(after)) = (
            found.last_mut(),
            lines.get(j).and_then(|l| l.strip_prefix(STATUS)),
        ) {
            last.status = after
                .trim_end_matches('.')
                .parse()
                .map_err(|_| format!("{STATUS}{after:?} after {:?}", last.text))?;
        }
        out.extend(found);
        i = end + 1;
    }
    Ok(out)
}

/// The commands whose first argument is a scene or a run, read from the
/// folder (the others: `version`, `limits`, `help`).
const READERS: [&str; 6] = ["pack", "run", "check", "view", "export", "unpack"];

/// Runs `lines` in `dir`, in order.  `Err` names the first line that
/// cannot be run, reads a scene a reader of the page does not have, or
/// exits with another status than the page's.
fn run_all(dir: &Path, lines: &[Line]) -> Result<(), String> {
    for l in lines {
        let Some(cmd) = l.args.first() else {
            return Err(format!("{:?}: no command", l.text));
        };
        if l.args.iter().any(|a| {
            a.contains("...")
                || a.contains('<')
                || (a.len() > 1 && a.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        }) {
            return Err(format!("{:?}: a placeholder, not a command line", l.text));
        }
        if READERS.contains(&cmd.as_str()) {
            let Some(input) = l.args.get(1).filter(|a| !a.starts_with('-')) else {
                return Err(format!("{:?}: no scene or run named", l.text));
            };
            let p = Path::new(input);
            // A `..` component would leave docs/examples/ behind a prefix
            // that names it, or reach out of the scratch copy to a file
            // of the checkout no earlier line wrote (AG.6's verifier's
            // note 3): refused by name.
            if p.components().any(|c| c == std::path::Component::ParentDir) {
                return Err(format!(
                    "{:?}: {input} has a `..` component (a page names a scene under {SCENES} \
                     or a file an earlier line wrote, by a plain path)",
                    l.text
                ));
            }
            let written = !p.starts_with("docs") && !p.is_absolute();
            if !(input.starts_with(SCENES) || written) {
                return Err(format!(
                    "{:?}: {input} is not under {SCENES} (every scene a page shows is a file of \
                     docs/examples/)",
                    l.text
                ));
            }
            if !dir.join(p).exists() {
                return Err(format!(
                    "{:?}: {input} does not exist at this line (not under {SCENES}, nor written \
                     by a line before it)",
                    l.text
                ));
            }
        }
        if cmd == "view" {
            view(dir, l)?;
            continue;
        }
        let o = Command::new(BIN)
            .current_dir(dir)
            .args(&l.args)
            .env_remove("INVOLVE_UI_PORT")
            .output()
            .map_err(|e| format!("{:?}: {e}", l.text))?;
        let code = o.status.code();
        println!("{} -> {code:?}", l.text);
        if code != Some(l.status) {
            return Err(format!(
                "{:?} exited {code:?}, the page says {}: {}{}",
                l.text,
                l.status,
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ));
        }
    }
    Ok(())
}

/// `involve view`: its first line the address, then stopped.
fn view(dir: &Path, l: &Line) -> Result<(), String> {
    let mut child = Command::new(BIN)
        .current_dir(dir)
        .args(&l.args)
        .env("INVOLVE_NO_BROWSER", "1")
        .env_remove("INVOLVE_UI_PORT")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{:?}: {e}", l.text))?;
    let mut line = String::new();
    let read = child
        .stdout
        .take()
        .map(|s| std::io::BufReader::new(s).read_line(&mut line));
    let _ = child.kill();
    let _ = child.wait();
    println!("{} -> {}", l.text, line.trim_end());
    if !matches!(read, Some(Ok(_))) || !line.starts_with(VIEW_LINE) {
        return Err(format!(
            "{:?} printed {line:?}, not the address ({VIEW_LINE}...)",
            l.text
        ));
    }
    Ok(())
}

/// The order the pass line asks: the first pack, the first run of a
/// packed scene (an `.iscene`), the first view and the first export, in
/// that order, every one there; and no loose-folder line (a run with
/// `--out` a folder, an unpack) before the first export.
fn in_order(lines: &[Line]) -> Result<(), String> {
    let first = |what: &str, f: &dyn Fn(&Line) -> bool| {
        lines
            .iter()
            .position(f)
            .ok_or_else(|| format!("no {what} line"))
    };
    let is = |l: &Line, c: &str| l.args.first().is_some_and(|a| a == c);
    let input_ends = |l: &Line, ext: &str| {
        l.args
            .get(1)
            .is_some_and(|a| Path::new(a).extension().is_some_and(|e| e == ext))
    };
    let pack = first("involve pack", &|l| is(l, "pack"))?;
    let run = first("involve run x.iscene", &|l| {
        is(l, "run") && input_ends(l, "iscene")
    })?;
    let view = first("involve view x.isim", &|l| {
        is(l, "view") && input_ends(l, "isim")
    })?;
    let export = first("involve export", &|l| is(l, "export"))?;
    if !(pack < run && run < view && view < export) {
        return Err(format!(
            "the path is not taught in order: pack at {pack}, run at {run}, view at {view}, \
             export at {export} (lines counted from 0)"
        ));
    }
    let loose = |l: &Line| {
        is(l, "unpack")
            || (is(l, "run")
                && l.args
                    .windows(2)
                    .any(|w| w[0] == "--out" && Path::new(&w[1]).extension().is_none()))
    };
    if let Some(at) = lines.iter().position(loose) {
        if at < export {
            return Err(format!(
                "{:?} (the loose folder) comes before the path's export",
                lines[at].text
            ));
        }
    } else {
        return Err("the loose folder (run --out DIR, unpack) is not shown".to_string());
    }
    Ok(())
}

/// A copy of `docs/`'s committed kinds of file (pages, scenes, meshes,
/// scripts) under `to/docs`: a run's output another test leaves under
/// `docs/examples/` is not copied.
fn copy_docs(to: &Path) {
    fn walk(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if p.is_dir() {
                walk(&p, &to.join(e.file_name()));
            } else if p
                .extension()
                .is_some_and(|x| ["md", "json", "stl", "py"].iter().any(|k| x == *k))
            {
                std::fs::copy(&p, to.join(e.file_name())).unwrap();
            }
        }
    }
    walk(&root().join("docs"), &to.join("docs"));
}

fn check_section(file: &str, heading: &str) -> Result<usize, String> {
    let text = std::fs::read_to_string(root().join(file)).unwrap();
    let lines = commands(&section(&text, heading)).map_err(|e| format!("{file}: {e}"))?;
    in_order(&lines).map_err(|e| format!("{file}, {heading}: {e}"))?;
    let name = heading.trim_start_matches('#').trim().replace(' ', "-");
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("workflow-{name}"));
    copy_docs(&tmp);
    run_all(&tmp, &lines).map_err(|e| format!("{file}, {heading}: {e}"))?;
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(lines.len())
}

#[test]
fn building_scenes_checking_and_running_runs_as_written() {
    let (f, h) = SECTIONS[0];
    let n = check_section(f, h).unwrap();
    println!("{f}: {n} lines run");
}

#[test]
fn the_cli_pages_worked_session_runs_as_written() {
    let (f, h) = SECTIONS[1];
    let n = check_section(f, h).unwrap();
    println!("{f}: {n} lines run");
}

/// `docs/README.md`'s rows for the two pages say their commands are run.
#[test]
fn the_index_says_the_pages_commands_are_run() {
    let index = std::fs::read_to_string(root().join("docs/README.md")).unwrap();
    for page in ["building-scenes.md", "cli.md"] {
        let row = index
            .lines()
            .find(|l| l.starts_with(&format!("| `{page}` |")))
            .unwrap_or_else(|| panic!("docs/README.md has no row for {page}"));
        assert!(
            row.contains("every `involve` line of its") && row.contains("run by a test"),
            "docs/README.md's row for {page} does not say its commands are run: {row}"
        );
    }
}

// The checker's own refusals, on sections written here: each must be
// refused with its reason, or a page could pass it untested.

/// A section of `body`, read and run in a scratch copy of `docs/`.
fn try_section(name: &str, body: &str) -> Result<(), String> {
    let text = format!("## S\n\n{body}\n");
    let lines = commands(&section(&text, "## S"))?;
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("workflow-{name}"));
    copy_docs(&tmp);
    let r = run_all(&tmp, &lines);
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

#[test]
fn the_checker_refuses_what_a_reader_could_not_run() {
    for (name, body, says) in [
        (
            "missing",
            "```\ninvolve run nowhere.iscene\n```",
            "does not exist at this line",
        ),
        (
            "outside",
            "```\ninvolve check docs/scene-format.md\n```",
            "is not under docs/examples/",
        ),
        (
            "placeholder",
            "```\ninvolve run SCENE --out DIR\n```",
            "a placeholder",
        ),
        (
            "status",
            "```\ninvolve unpack docs/examples/1-hang/scene.json -o x\n```",
            "exited Some(65), the page says 0",
        ),
        (
            "dotdot",
            "```\ninvolve check docs/examples/../scene-format.md\n```",
            "has a `..` component",
        ),
        (
            "indented",
            "- a list item:\n\n  ```\n  involve run nowhere.iscene\n  ```",
            "an indented fence",
        ),
        (
            "cd",
            "```\ncd docs\ninvolve check examples/1-hang/scene.json\n```",
            "among the binary's lines",
        ),
    ] {
        let e = try_section(name, body).expect_err(name);
        println!("{name}: {e}");
        assert!(e.contains(says), "{name}: {e:?} does not say {says:?}");
    }
    // and passes what a reader can: a status the page states, a file an
    // earlier line wrote
    try_section(
        "stated",
        "```\n$ involve unpack docs/examples/1-hang/scene.json -o x\nshown output\n```\n\nExit status 65.\n\n\
         ```\ninvolve pack docs/examples/1-hang -o h.iscene\ninvolve check h.iscene\n```",
    )
    .unwrap();
}

#[test]
fn the_order_is_the_paths() {
    let parse = |body: &str| commands(&section(&format!("## S\n\n{body}\n"), "## S")).unwrap();
    let good = parse(
        "```\ninvolve pack d -o x.iscene\ninvolve run x.iscene\ninvolve view x.isim\n\
         involve export x.isim -o x.csv\ninvolve run d/scene.json --out r\ninvolve unpack x.isim -o u\n```",
    );
    in_order(&good).unwrap();
    for (body, says) in [
        (
            "```\ninvolve run d/scene.json --out r\ninvolve pack d -o x.iscene\ninvolve run x.iscene\n\
             involve view x.isim\ninvolve export x.isim -o x.csv\n```",
            "comes before the path's export",
        ),
        (
            "```\ninvolve pack d -o x.iscene\ninvolve run x.iscene\ninvolve view x.isim\n```",
            "no involve export line",
        ),
        (
            "```\ninvolve pack d -o x.iscene\ninvolve run x.iscene\ninvolve export x.isim -o x.csv\n\
             involve view x.isim\ninvolve unpack x.isim -o u\n```",
            "not taught in order",
        ),
    ] {
        let e = in_order(&parse(body)).expect_err(body);
        assert!(e.contains(says), "{e:?} does not say {says:?}");
    }
}

// -- rung AN.7: the repository's own pages, README.md and ISSUES.md --------------------------------

/// The pages at the repository's top that quote scenes or a run.
const TOP_PAGES: [&str; 2] = ["README.md", "ISSUES.md"];

/// A scene `text` quotes: each ```` ```json ```` block of it, with the
/// path the nearest non-empty line above it names in a code span (`` `docs/examples/<n>-<name>/scene.json` ``),
/// and the block's text.  `Err` names a block that is not so placed, and
/// any other block (fenced, or indented as Markdown's code) holding a
/// JSON key: a scene quoted where no test holds it to a file.
fn quoted_scenes(file: &str, text: &str) -> Result<Vec<(String, String)>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let json_key = |l: &str| {
        l.split('"')
            .collect::<Vec<_>>()
            .windows(3)
            .any(|w| !w[1].is_empty() && w[2].trim_start().starts_with(':'))
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if l.trim_start().starts_with("```") {
            let open = l.trim();
            let end = i
                + 1
                + lines[i + 1..]
                    .iter()
                    .position(|x| x.trim_start().starts_with("```"))
                    .ok_or_else(|| format!("{file}:{}: an unclosed fence", i + 1))?;
            let block = &lines[i + 1..end];
            if open == "```json" {
                let above = lines[..i]
                    .iter()
                    .rev()
                    .find(|x| !x.trim().is_empty())
                    .copied()
                    .unwrap_or("");
                let named = above
                    .split('`')
                    .skip(1)
                    .step_by(2)
                    .find(|w| w.starts_with(SCENES) && w.ends_with("/scene.json"))
                    .ok_or_else(|| {
                        format!(
                            "{file}:{}: a json block whose line above names no \
                             {SCENES}<n>-<name>/scene.json: {above:?}",
                            i + 1
                        )
                    })?;
                out.push((named.to_string(), block.join("\n")));
            } else if let Some(k) = block.iter().position(|x| json_key(x)) {
                return Err(format!(
                    "{file}:{}: a scene's text in a {open} block, not a json block quoting a file \
                     of {SCENES}",
                    i + 2 + k
                ));
            }
            i = end + 1;
            continue;
        }
        if l.starts_with("    ") && json_key(l) {
            return Err(format!(
                "{file}:{}: a scene's text in an indented block, not a json block quoting a \
                 file of {SCENES}",
                i + 1
            ));
        }
        i += 1;
    }
    Ok(out)
}

/// Every scene README.md and ISSUES.md quote is a file of
/// `docs/examples/<n>-<name>/`, byte for byte, which `docs_examples.rs`'s
/// `every_example_runs_and_holds_what_the_page_claims` checks and runs in
/// the fast tier; no other block of them holds a scene's text; README
/// quotes one (its Usage's scene).
#[test]
fn the_top_pages_quote_only_example_scenes_as_they_are() {
    let mut n = 0;
    for file in TOP_PAGES {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        let quotes = quoted_scenes(file, &text).unwrap();
        for (path, block) in &quotes {
            let p = root().join(path);
            let folder = Path::new(path).parent().unwrap();
            assert_eq!(
                folder.parent(),
                Some(Path::new(SCENES.trim_end_matches('/'))),
                "{file} quotes {path}: not a scene of an example's folder"
            );
            let have =
                std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{file} quotes {path}: {e}"));
            assert_eq!(
                block.trim_end(),
                have.trim_end(),
                "{file}'s quotation of {path} is not the file"
            );
        }
        if file == "README.md" {
            assert!(!quotes.is_empty(), "README.md quotes no scene");
        }
        n += quotes.len();
    }
    println!("{n} scenes quoted, each its file");
}

/// The checker refuses a quotation that is not its file's place or text.
#[test]
fn the_top_pages_checker_refuses_a_scene_it_cannot_hold() {
    for (body, says) in [
        (
            "Some text.\n\n```json\n{\"bodies\": []}\n```\n",
            "names no docs/examples/",
        ),
        (
            "```markdown\n## A scene\n\n    {\"springs\": [{\"name\": \"s\"}]}\n```\n",
            "a scene's text in a ```markdown block",
        ),
        (
            "A report:\n\n    {\"cords\": []}\n",
            "a scene's text in an indented block",
        ),
    ] {
        let e = quoted_scenes("t.md", body).expect_err(body);
        assert!(e.contains(says), "{e:?} does not say {says:?}");
    }
    let ok = quoted_scenes(
        "t.md",
        "`docs/examples/1-hang/scene.json`:\n\n```json\n{}\n```\n\n```sh\ninvolve run x\n```\n",
    )
    .unwrap();
    assert_eq!(
        ok,
        [(
            "docs/examples/1-hang/scene.json".to_string(),
            "{}".to_string()
        )]
    );
}

/// `line` with a run's wall time (`, W s -> `) written as `W`: the one
/// number of the line that is the machine's, not the code's.
fn wall_time_masked(line: &str) -> String {
    let Some(at) = line.find(" s -> ") else {
        return line.to_string();
    };
    let Some(comma) = line[..at].rfind(", ") else {
        return line.to_string();
    };
    format!("{}, W{}", &line[..comma], &line[at..])
}

/// README.md's Usage runs as written: the quoted scene's folder copied
/// into a scratch folder, its `$ involve run scene.json` prints the lines
/// the page shows (stdout, the wall time aside) and exits 0, and every
/// `involve` line after it (the view, the export) runs there with the
/// status the page gives, as `run_all` runs the docs pages' lines.
#[test]
fn the_readmes_usage_runs_and_prints_as_written() {
    let text = std::fs::read_to_string(root().join("README.md")).unwrap();
    let usage = section(&text, "## Usage");
    let quotes = quoted_scenes("README.md", &usage.join("\n")).unwrap();
    let [(scene, _)] = quotes.as_slice() else {
        panic!("README.md's Usage quotes {} scenes, not one", quotes.len())
    };
    let folder = root().join(Path::new(scene).parent().unwrap());
    let name = folder.file_name().unwrap().to_owned();
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "workflow-readme");
    let dir = tmp.join(&name);
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(&folder).unwrap() {
        let p = e.unwrap().path();
        if p.extension()
            .is_some_and(|x| ["md", "json", "stl", "py"].iter().any(|k| x == *k))
        {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    // the shown run: the `$ ` line and the lines after it in its block
    let at = usage
        .iter()
        .position(|l| l.starts_with("$ ") && is_binary(&words(&l[2..]).unwrap()[0]))
        .expect("README.md's Usage shows no `$ involve` line");
    let shown: Vec<String> = usage[at + 1..]
        .iter()
        .take_while(|l| !l.starts_with("```"))
        .map(|l| wall_time_masked(l))
        .collect();
    assert!(!shown.is_empty(), "README.md's run shows no output");
    let args = words(&usage[at][2..]).unwrap();
    let o = Command::new(BIN)
        .current_dir(&dir)
        .args(&args[1..])
        .output()
        .unwrap();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let printed: Vec<String> = String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(wall_time_masked)
        .collect();
    assert_eq!(
        shown, printed,
        "README.md's run is not what `{}` prints in {scene}'s folder",
        usage[at]
    );
    // the lines after its block (the closing fence skipped): the results' view and export
    let rest: Vec<&str> = usage[at..]
        .iter()
        .skip_while(|l| !l.starts_with("```"))
        .skip(1)
        .copied()
        .collect();
    let lines = commands(&rest).unwrap();
    assert!(
        lines
            .iter()
            .any(|l| l.args.first().is_some_and(|a| a == "export")),
        "README.md's Usage has no export line after its run"
    );
    run_all(&dir, &lines).unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    println!(
        "README.md's Usage: {scene} run as shown, {} lines after it",
        lines.len()
    );
}
