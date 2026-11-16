//! Roots, and the one rule every file the server reads obeys
//! (`ui/server/paths.py`): its real path (symlinks resolved) lies under one
//! of the configured roots.  Nothing the client sends is ever joined to a
//! path unchecked: run ids are looked up in the index, and a mesh path comes
//! from a scene file and is checked here (a scene can name
//! `"../meshes/A.stl"`, legitimately, or `"../../../etc/x"`).
//!
//! Paths are compared as text, as Python compares them: `os.path.realpath`
//! then a prefix test on the root's text plus `/`.  Python's `os.path`
//! functions this module stands in for (`realpath`, `abspath`, `relpath`)
//! are written to POSIX's rules; on Windows `std::path` gives the native
//! equivalents.

use std::path::{Component, Path, PathBuf};

/// A path outside every root, or a malformed id (`paths.Refused`; HTTP 400
/// for an id, 403 for a file).
#[derive(Clone, Debug, PartialEq)]
pub struct Refused(pub String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// `os.path.abspath`: joined to the working directory and normalised
/// lexically (`.` dropped, `..` taking off the part before it), without
/// resolving links.
#[must_use]
pub fn abspath(p: &Path) -> PathBuf {
    involve_scene::absolute(p)
}

/// `os.path.realpath` (non-strict), as CPython 3.11's
/// `posixpath._joinrealpath` walks it: the path joined to the working
/// directory *without* lexical normalisation, then each component taken in
/// order - `.` dropped; `..` taking off the part resolved so far; a name
/// appended and, if it is a symlink, replaced by its target resolved the
/// same way (relative to where the link sits); a name that does not exist
/// kept as written, so what follows it is applied lexically.
///
/// The order is the whole point.  Normalising `..` first and resolving links
/// after (what `canonicalize` of an `abspath` does) reads
/// `<root>/run/lnk/../A.stl` as `<root>/run/A.stl`, under the root, while
/// the OS opens `<target of lnk>/../A.stl`, which can be anywhere: a scene's
/// mesh path could then read a file outside every root.  The Python server
/// refused it for that reason, and so does this.
///
/// A symlink loop is answered as Python 3.11 answers it: the looping link
/// and the rest of the path kept as written (the open then fails, as it
/// would).  Hop count is bounded by the `seen` map, as in Python.
#[must_use]
pub fn real(p: &Path) -> PathBuf {
    let start = if p.is_absolute() {
        PathBuf::new()
    } else {
        std::env::current_dir().unwrap_or_default()
    };
    let mut seen: std::collections::HashMap<PathBuf, Option<PathBuf>> =
        std::collections::HashMap::new();
    let (out, _) = join_real(start, p, &mut seen);
    // Python ends with abspath, which only normalises what is left; the walk
    // already left no `.` or `..` behind except above the filesystem root.
    abspath(&out)
}

/// One step of `real`: `rest` resolved onto the already-real `path`;
/// false when a symlink loop stopped the walk (`_joinrealpath`'s `ok`).
fn join_real(
    mut path: PathBuf,
    rest: &Path,
    seen: &mut std::collections::HashMap<PathBuf, Option<PathBuf>>,
) -> (PathBuf, bool) {
    let mut comps = rest.components().peekable();
    while let Some(c) = comps.next() {
        match c {
            // An absolute rest (a link to an absolute target) starts over.
            Component::Prefix(_) | Component::RootDir => {
                if matches!(c, Component::Prefix(_)) {
                    path = PathBuf::from(c.as_os_str());
                } else {
                    let mut root = path
                        .components()
                        .take_while(|x| matches!(x, Component::Prefix(_)))
                        .collect::<PathBuf>();
                    root.push(c.as_os_str());
                    path = root;
                }
            }
            Component::CurDir => {}
            Component::ParentDir => {
                // The part before is already resolved, so taking it off is
                // the real parent (`/..` stays `/`, as on POSIX).
                path.pop();
            }
            Component::Normal(name) => {
                let newpath = path.join(name);
                let is_link = std::fs::symlink_metadata(&newpath)
                    .map(|m| m.file_type().is_symlink())
                    .unwrap_or(false);
                if !is_link {
                    path = newpath;
                    continue;
                }
                match seen.get(&newpath) {
                    Some(Some(resolved)) => {
                        path.clone_from(resolved);
                        continue;
                    }
                    Some(None) => {
                        // A loop: the link and the rest kept as written.
                        let mut out = newpath;
                        out.extend(comps);
                        return (out, false);
                    }
                    None => {}
                }
                seen.insert(newpath.clone(), None);
                let Ok(target) = std::fs::read_link(&newpath) else {
                    path = newpath;
                    continue;
                };
                let (resolved, ok) = join_real(path, &target, seen);
                if !ok {
                    let mut out = resolved;
                    out.extend(comps);
                    return (out, false);
                }
                seen.insert(newpath, Some(resolved.clone()));
                path = resolved;
            }
        }
    }
    (path, true)
}

/// The text of a path (lossy only for a name that is not UTF-8, which the
/// JSON answers could not carry anyway).
#[must_use]
pub fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// The root `path` lies under (its real path), else None (`paths.under`).
#[must_use]
pub fn under(path: &Path, roots: &[PathBuf]) -> Option<PathBuf> {
    let rp = text(&real(path));
    for r in roots {
        let rr = real(r);
        let rt = text(&rr);
        let sep = std::path::MAIN_SEPARATOR;
        if rp == rt || rp.starts_with(&format!("{}{}", rt.trim_end_matches(sep), sep)) {
            return Some(rr);
        }
    }
    None
}

/// `path` if it lies under a root, else Refused (`paths.check`).
///
/// # Errors
///
/// The path is not under any root.
pub fn check<'a>(path: &'a Path, roots: &[PathBuf]) -> Result<&'a Path, Refused> {
    if under(path, roots).is_none() {
        return Err(Refused(format!(
            "outside the server's roots: {}",
            text(path)
        )));
    }
    Ok(path)
}

/// A client-sent relative path (`paths.safe_rel`): refused if absolute,
/// empty, or holding `..` / `.` / empty components, a backslash or a NUL -
/// before any lookup, so a traversal attempt is answered the same way
/// whether or not the target exists.
///
/// # Errors
///
/// The path breaks one of the rules above.
pub fn safe_rel(rel: &str) -> Result<&str, Refused> {
    let bad = || Refused(format!("bad path {}", crate::py::str_repr(rel)));
    if rel.is_empty() || rel.contains('\0') || rel.starts_with('/') || rel.contains('\\') {
        return Err(bad());
    }
    if rel
        .split('/')
        .any(|p| p.is_empty() || p == "." || p == "..")
    {
        return Err(bad());
    }
    Ok(rel)
}

/// `os.path.relpath(path, start)`: both made absolute (lexically), the
/// common leading components dropped, `..` for each component of `start`
/// left, then the rest of `path`; `.` when they are the same.
#[must_use]
pub fn relpath(path: &Path, start: &Path) -> String {
    let parts = |p: &Path| -> Vec<String> {
        abspath(p)
            .components()
            .map(|c: Component| c.as_os_str().to_string_lossy().into_owned())
            .collect()
    };
    let (a, b) = (parts(path), parts(start));
    let common = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
    let mut parts: Vec<String> = vec!["..".into(); b.len() - common];
    parts.extend(a[common..].iter().cloned());
    if parts.is_empty() {
        ".".into()
    } else {
        parts.join(std::path::MAIN_SEPARATOR_STR)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_rel_refuses_what_python_refuses() {
        for bad in [
            "", "/x", "a/../b", "a/./b", "a//b", "a/", "..", "a\\b", "a\0b",
        ] {
            assert!(safe_rel(bad).is_err(), "{bad:?}");
        }
        assert_eq!(safe_rel("../x").unwrap_err().0, "bad path '../x'");
        assert!(safe_rel("capstan/trajectory.npz").is_ok());
        assert!(safe_rel("a/.hidden/b..c").is_ok());
    }

    #[test]
    fn relpath_as_python() {
        assert_eq!(
            relpath(Path::new("/a/b/c.json"), Path::new("/a")),
            "b/c.json"
        );
        assert_eq!(relpath(Path::new("/a/b"), Path::new("/a/b")), ".");
        assert_eq!(
            relpath(Path::new("/a/x/y"), Path::new("/a/b/c")),
            "../../x/y"
        );
        assert_eq!(relpath(Path::new("/a/b/../c"), Path::new("/a")), "c");
    }

    #[test]
    fn under_is_a_prefix_on_whole_components() {
        let d = std::env::temp_dir().join(format!("involve-viewer-paths-{}", std::process::id()));
        std::fs::create_dir_all(d.join("root/sub")).unwrap();
        std::fs::create_dir_all(d.join("rootx")).unwrap();
        let roots = vec![d.join("root")];
        assert!(under(&d.join("root/sub/f"), &roots).is_some());
        assert!(under(&d.join("root"), &roots).is_some());
        assert!(under(&d.join("rootx/f"), &roots).is_none());
        assert!(under(&d.join("root/../rootx/f"), &roots).is_none());
        assert_eq!(
            check(&d.join("rootx/f"), &roots).unwrap_err().0,
            format!("outside the server's roots: {}", text(&d.join("rootx/f")))
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The attempt-1 escape: a symlink then `..`.  The link is resolved
    /// before the `..` is applied, as `os.path.realpath` does, so
    /// `root/run/lnk/../A.stl` with `lnk -> ../../outside/sub` is
    /// `outside/A.stl` and refused - not `root/run/A.stl`.
    #[cfg(unix)]
    #[test]
    fn a_symlink_then_dotdot_is_resolved_before_the_dotdot() {
        let d = std::env::temp_dir().join(format!("involve-viewer-lnk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("root/run")).unwrap();
        std::fs::create_dir_all(d.join("outside/sub")).unwrap();
        std::fs::write(d.join("outside/A.stl"), b"x").unwrap();
        std::fs::write(d.join("root/run/A.stl"), b"x").unwrap();
        std::os::unix::fs::symlink("../../outside/sub", d.join("root/run/lnk")).unwrap();
        let roots = vec![d.join("root")];
        let p = d.join("root/run/lnk/../A.stl");
        let canon = |q: &str| std::fs::canonicalize(d.join(q)).unwrap();
        assert_eq!(real(&p), canon("outside/A.stl"));
        assert!(under(&p, &roots).is_none());
        assert!(check(&p, &roots).is_err());
        // What does not exist past the link is kept, the link still resolved.
        assert_eq!(
            real(&d.join("root/run/lnk/../none/x")),
            canon("outside").join("none/x")
        );
        // A link that stays inside is fine, and a plain `..` is still lexical
        // on real directories.
        std::os::unix::fs::symlink("sub", d.join("root/run/in")).unwrap();
        std::fs::create_dir_all(d.join("root/run/sub")).unwrap();
        assert!(under(&d.join("root/run/in/../A.stl"), &roots).is_some());
        assert_eq!(
            real(&d.join("root/run/sub/../A.stl")),
            canon("root/run/A.stl")
        );
        // An absolute link target, and a loop (kept as written, as Python).
        std::os::unix::fs::symlink(d.join("outside"), d.join("root/abs")).unwrap();
        assert_eq!(real(&d.join("root/abs/A.stl")), canon("outside/A.stl"));
        std::os::unix::fs::symlink("loop", d.join("root/loop")).unwrap();
        assert_eq!(real(&d.join("root/loop/x")), canon("root").join("loop/x"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
