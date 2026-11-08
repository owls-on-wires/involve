"""Roots, and the one rule every file the server reads obeys: its real path
(symlinks resolved) lies under one of the configured roots.  Nothing the
client sends is ever joined to a path unchecked - run ids are looked up in
the index, and a mesh path comes from a scene file and is checked here
(a scene can name "../meshes/A.stl", legitimately, or "../../../etc/x")."""

import os

WORKSPACE = "/workspace"
DEFAULT_ROOTS = (os.path.join(WORKSPACE, "involve", "out"),
                 os.path.join(WORKSPACE, "radiant-strike-mk2", "output", "involve"))
# beside the worktree's own (git-ignored) out/: .../involve/out/ui-cache
DEFAULT_CACHE = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
                             "out", "ui-cache")


class Refused(Exception):
    """A path outside every root, or a malformed id (HTTP 400/403)."""


def real(p):
    return os.path.realpath(p)


def under(path, roots):
    """The root `path` lies under (its real path), else None."""
    rp = real(path)
    for r in roots:
        rr = real(r)
        if rp == rr or rp.startswith(rr.rstrip(os.sep) + os.sep):
            return rr
    return None


def check(path, roots):
    """`path` if it lies under a root, else Refused."""
    if under(path, roots) is None:
        raise Refused(f"outside the server's roots: {path}")
    return path


def safe_rel(rel):
    """A client-sent relative path: refused if absolute, empty, or holding
    '..' / '.' components or a NUL - before any lookup, so a traversal
    attempt is answered the same way whether or not the target exists."""
    if not rel or "\x00" in rel or rel.startswith("/") or "\\" in rel:
        raise Refused(f"bad path {rel!r}")
    parts = rel.split("/")
    if any(p in ("", ".", "..") for p in parts):
        raise Refused(f"bad path {rel!r}")
    return rel
