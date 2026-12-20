//! `involve migrate SCENE|CONTAINER [-o OUT]` (rung AN.5, 2.0.0's item 2):
//! a scene of any earlier format version rewritten as version 19 by
//! `involve_scene::migrate`, with the record of what was dropped and
//! moved printed a line a field.  A container's scene member is rewritten
//! and every other member kept, byte for byte.

use std::io::Write;
use std::path::{Path, PathBuf};

use involve_scene::json;

use crate::{EXIT_IO, EXIT_USAGE, Failure};

/// What is migrated: a loose scene file, or a container's scene member.
enum Source {
    /// A scene file (`scene.json`, or the one in a folder).
    Scene(PathBuf),
    /// An `.iscene` or `.isim`, its format kept.
    Container(PathBuf, involve_container::Format),
}

/// The scene's text from `src`, with the container's members when it is
/// one.
type Read = (String, Option<Vec<(String, Vec<u8>)>>);

fn read(src: &Source) -> Result<Read, Failure> {
    match src {
        Source::Scene(p) => {
            let bytes =
                std::fs::read(p).map_err(|e| Failure::io(format!("{}: {e}", p.display())))?;
            let text = String::from_utf8(bytes).map_err(|e| {
                Failure::data(format!("{}: bytes that are not UTF-8 ({e})", p.display()))
            })?;
            Ok((text, None))
        }
        Source::Container(p, _) => {
            let c = involve_container::Container::open(p)?;
            let members = c.all_members()?;
            let scene = members
                .iter()
                .find(|(n, _)| n == involve_container::SCENE)
                .map(|(_, b)| b.clone())
                .ok_or_else(|| {
                    Failure::data(format!(
                        "{}: no {} member",
                        p.display(),
                        involve_container::SCENE
                    ))
                })?;
            let text = String::from_utf8(scene).map_err(|e| {
                Failure::data(format!(
                    "{}: its {} is not UTF-8 ({e})",
                    p.display(),
                    involve_container::SCENE
                ))
            })?;
            Ok((text, Some(members)))
        }
    }
}

/// The source named on the command line: a container by its extension, a
/// folder by the scene in it, else a scene file.
fn source(arg: &str) -> Result<Source, Failure> {
    let p = Path::new(arg);
    if let Some(f) = involve_container::Format::of_path(p) {
        return Ok(Source::Container(p.to_path_buf(), f));
    }
    if p.is_dir() {
        return Ok(Source::Scene(involve_container::find_scene(p)?));
    }
    Ok(Source::Scene(p.to_path_buf()))
}

/// The path of a source, as written.
fn path_of(src: &Source) -> &Path {
    match src {
        Source::Scene(p) | Source::Container(p, _) => p,
    }
}

/// `involve migrate SCENE|CONTAINER [-o OUT]`: reads the scene by the
/// reader of its version, writes version 19's form over it (or to `OUT`,
/// a new file), and prints the version read, where it was written and the
/// record (`Migration::report`).  Exit 0 written, 64 usage, 65 a scene or
/// container that is not valid, 74 a file not read or written or an `OUT`
/// that exists.
pub fn migrate_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve migrate: {msg}\nusage: involve migrate SCENE|CONTAINER [-o OUT]"
        );
        EXIT_USAGE
    };
    let (mut src, mut dst): (Option<String>, Option<String>) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--out" => match it.next() {
                Some(v) => dst = Some(v.clone()),
                None => return usage(err, &format!("{a} needs a file")),
            },
            s if s.starts_with('-') => return usage(err, &format!("unknown option {s:?}")),
            s if src.is_some() => return usage(err, &format!("one scene, got a second: {s:?}")),
            s => src = Some(s.to_string()),
        }
    }
    let Some(src) = src else {
        return usage(err, "a scene or a container to migrate");
    };
    let fail = |err: &mut dyn Write, f: Failure| {
        let _ = writeln!(err, "involve migrate: {}", f.message);
        f.status
    };
    let source = match source(&src) {
        Ok(s) => s,
        Err(f) => return fail(err, f),
    };
    let target = dst.map_or_else(|| path_of(&source).to_path_buf(), PathBuf::from);
    if target != path_of(&source) && target.exists() {
        return fail(
            err,
            Failure::io(format!(
                "{}: exists (-o writes a new file; without it the input is rewritten in place)",
                target.display()
            )),
        );
    }
    if let Source::Container(_, f) = &source
        && involve_container::Format::of_path(&target) != Some(*f)
    {
        return usage(
            err,
            &format!(
                "-o {}: a container is written as a container of its kind ({})",
                target.display(),
                f.name()
            ),
        );
    }
    let (text, members) = match read(&source) {
        Ok(r) => r,
        Err(f) => return fail(err, f),
    };
    let shown = path_of(&source).display().to_string();
    let m = match json::loads(&text)
        .map_err(|e| format!("{shown}: text that is not JSON: {e}"))
        .and_then(|d| involve_scene::migrate(&d).map_err(|e| e.in_file(&shown).to_string()))
    {
        Ok(m) => m,
        Err(msg) => return fail(err, Failure::data(msg)),
    };
    let new = m.text();
    let written = write_out(&source, members, &target, &new);
    if let Err(f) = written {
        return fail(err, f);
    }
    let _ = write!(
        out,
        "{shown}: version {} to {}, written to {}\n{}",
        m.from,
        involve_scene::FORMAT_VERSION,
        target.display(),
        m.report()
    );
    if out.flush().is_err() {
        return EXIT_IO;
    }
    0
}

/// Writes the migrated scene `new` to `target`: a container's members with
/// its scene replaced (an `.isim` as `involve run` writes one), or the
/// scene's text.
fn write_out(
    source: &Source,
    members: Option<Vec<(String, Vec<u8>)>>,
    target: &Path,
    new: &str,
) -> Result<(), Failure> {
    match (source, members) {
        (Source::Container(_, f), Some(members)) => {
            let members: Vec<(String, Vec<u8>)> = members
                .into_iter()
                .map(|(n, b)| {
                    if n == involve_container::SCENE {
                        (n, new.as_bytes().to_vec())
                    } else {
                        (n, b)
                    }
                })
                .collect();
            if *f == involve_container::Format::Sim {
                involve_container::write_run(target, &members)
            } else {
                involve_container::write(target, &members)
            }
            .map_err(Failure::from)
        }
        _ => std::fs::write(target, new)
            .map_err(|e| Failure::io(format!("{}: {e}", target.display()))),
    }
}
