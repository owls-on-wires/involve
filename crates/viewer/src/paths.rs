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
pub fn abspath(p: &Path) -> PathBuf {
    involve_scene::absolute(p)
}

/// `os.path.realpath` (non-strict): the longest existing ancestor resolved
/// (`canonicalize`), the rest appended as written (after `abspath`'s
/// normalisation), as Python resolves what exists and keeps what does not.
pub fn real(p: &Path) -> PathBuf {
    let a = abspath(p);
    if let Ok(c) = std::fs::canonicalize(&a) {
        return c;
    }
    let mut head = a.clone();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    while let Some(name) = head.file_name().map(|n| n.to_os_string()) {
        head.pop();
        tail.push(name);
        if let Ok(c) = std::fs::canonicalize(&head) {
            let mut out = c;
            for n in tail.iter().rev() {
                out.push(n);
            }
            return out;
        }
    }
    a
}

/// The text of a path (lossy only for a name that is not UTF-8, which the
/// JSON answers could not carry anyway).
pub fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// The root `path` lies under (its real path), else None (`paths.under`).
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
pub fn check<'a>(path: &'a Path, roots: &[PathBuf]) -> Result<&'a Path, Refused> {
    if under(path, roots).is_none() {
        return Err(Refused(format!("outside the server's roots: {}", text(path))));
    }
    Ok(path)
}

/// A client-sent relative path (`paths.safe_rel`): refused if absolute,
/// empty, or holding `..` / `.` / empty components, a backslash or a NUL -
/// before any lookup, so a traversal attempt is answered the same way
/// whether or not the target exists.
pub fn safe_rel(rel: &str) -> Result<&str, Refused> {
    let bad = || Refused(format!("bad path {}", crate::py::str_repr(rel)));
    if rel.is_empty() || rel.contains('\0') || rel.starts_with('/') || rel.contains('\\') {
        return Err(bad());
    }
    if rel.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
        return Err(bad());
    }
    Ok(rel)
}

/// `os.path.relpath(path, start)`: both made absolute (lexically), the
/// common leading components dropped, `..` for each component of `start`
/// left, then the rest of `path`; `.` when they are the same.
pub fn relpath(path: &Path, start: &Path) -> String {
    let parts = |p: &Path| -> Vec<String> {
        abspath(p).components().map(|c: Component| c.as_os_str().to_string_lossy().into_owned()).collect()
    };
    let (a, b) = (parts(path), parts(start));
    let common = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
    let mut parts: Vec<String> = vec!["..".into(); b.len() - common];
    parts.extend(a[common..].iter().cloned());
    if parts.is_empty() { ".".into() } else { parts.join(std::path::MAIN_SEPARATOR_STR) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_rel_refuses_what_python_refuses() {
        for bad in ["", "/x", "a/../b", "a/./b", "a//b", "a/", "..", "a\\b", "a\0b"] {
            assert!(safe_rel(bad).is_err(), "{bad:?}");
        }
        assert_eq!(safe_rel("../x").unwrap_err().0, "bad path '../x'");
        assert!(safe_rel("capstan/trajectory.npz").is_ok());
        assert!(safe_rel("a/.hidden/b..c").is_ok());
    }

    #[test]
    fn relpath_as_python() {
        assert_eq!(relpath(Path::new("/a/b/c.json"), Path::new("/a")), "b/c.json");
        assert_eq!(relpath(Path::new("/a/b"), Path::new("/a/b")), ".");
        assert_eq!(relpath(Path::new("/a/x/y"), Path::new("/a/b/c")), "../../x/y");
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
}
