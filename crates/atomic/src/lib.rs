//! Files written whole or not at all (rung V.4): every file goes to
//! `<name>.part` beside its final name, is flushed and fsynced, and only
//! then renamed over the final name; after the renames the folder itself
//! is fsynced where the platform allows it (Unix: a folder opened for
//! reading can be synced; Windows has no such call from std, and NTFS
//! journals the rename).  A crash, a kill or a full disk therefore never
//! leaves a half-written file under a final name: what is there is either
//! the old file, the new file whole, or nothing, and a `.part` left behind
//! says a write did not finish.
//!
//! A [`Batch`] is the files of one result (a run's four, a refusal's two,
//! one container): each is written to its `.part` in turn, and
//! [`Batch::commit`] renames them in the order they were written - the
//! last one (a run's `summary.md`) is the sign the rest are there.  A
//! batch dropped before its commit removes its `.part` files: a write
//! that failed (a full disk) cleans up after itself.  A process killed
//! mid-write cannot; its `.part` files stay, and the next run names them
//! (`involve run --force` removes them).
//!
//! **The test double.**  This container cannot mount a small tmpfs to fill
//! (no `CAP_SYS_ADMIN`, no user namespaces: GOAL.md's V.4 record), so a
//! full disk is simulated at the one place every byte passes:
//! [`set_byte_budget`] gives the process a number of bytes its `.part`
//! files may still write, after which a write fails as the system's would
//! (`ENOSPC`, "No space left on device (os error 28)" on Unix).  The
//! binary sets it from a hidden environment variable for the tests; it is
//! unlimited otherwise.

pub mod sha256;

use std::io::{self, BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The suffix of a file being written: `summary.md.part`.
pub const PART: &str = ".part";

/// `name` + [`PART`].
#[must_use]
pub fn part_name(name: &str) -> String {
    format!("{name}{PART}")
}

/// A file that could not be written, made or renamed: the path and the
/// system's error, as every message about it shows them
/// (`out/summary.md.part: No space left on device (os error 28)`).
#[derive(Debug)]
pub struct WriteError {
    /// The file (a `.part`, or the final name a rename failed to make).
    pub path: PathBuf,
    /// What the system said.
    pub source: io::Error,
}

impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// The bytes every `.part` file of this process may still write before a
/// write fails as a full disk's does; `u64::MAX` is no limit.
static BUDGET: AtomicU64 = AtomicU64::new(u64::MAX);

/// Sets how many more bytes this process's `.part` files may write before
/// a write fails as on a full disk (the test double: the module docs).
/// `u64::MAX` lifts the limit.
pub fn set_byte_budget(bytes: u64) {
    BUDGET.store(bytes, Ordering::SeqCst);
}

/// The error a full disk gives: the system's own `ENOSPC` on Unix, so the
/// message is the one a real full disk prints.
fn no_space() -> io::Error {
    #[cfg(unix)]
    {
        io::Error::from_raw_os_error(28)
    }
    #[cfg(not(unix))]
    {
        io::Error::new(io::ErrorKind::StorageFull, "no space left on the disk")
    }
}

/// A file whose writes draw on [`BUDGET`].
struct Budgeted {
    file: std::fs::File,
}

impl Write for Budgeted {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let left = BUDGET.load(Ordering::SeqCst);
        if left == u64::MAX {
            return self.file.write(buf);
        }
        if left == 0 {
            return Err(no_space());
        }
        let take = usize::try_from(left).map_or(buf.len(), |l| l.min(buf.len()));
        let n = self.file.write(&buf[..take])?;
        // several runs may write at once (`--jobs`): take what was written
        // from what is left, never below zero
        let _ = BUDGET.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |b| {
            (b != u64::MAX).then(|| b.saturating_sub(n as u64))
        });
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Seek for Budgeted {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

/// One `.part` file being written (handed to the closure of [`Batch::write_with`]): a buffered,
/// seekable writer (a zip writer seeks back to its local headers).
pub struct PartFile {
    w: BufWriter<Budgeted>,
}

impl Write for PartFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.w.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.w.flush()
    }
}

impl Seek for PartFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.w.seek(pos)
    }
}

impl PartFile {
    /// Flushes the buffer and fsyncs the file: its bytes are on the disk
    /// before it is renamed.
    fn finish(self) -> io::Result<()> {
        let b = self
            .w
            .into_inner()
            .map_err(io::IntoInnerError::into_error)?;
        b.file.sync_all()
    }
}

/// Fsyncs the folder `dir`, so the renames in it survive a power cut: on
/// Unix a folder opened for reading can be synced; elsewhere this does
/// nothing (std has no call for it on Windows).  A file system that
/// refuses to sync a folder (`EINVAL`) is taken as one that needs none.
///
/// # Errors
///
/// The folder cannot be opened or synced.
pub fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        match std::fs::File::open(dir)?.sync_all() {
            Err(e) if e.kind() == io::ErrorKind::InvalidInput => Ok(()),
            r => r,
        }
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        Ok(())
    }
}

/// The files of one result, written to `.part` names in a folder and
/// renamed together (the module docs).
pub struct Batch {
    dir: PathBuf,
    /// (part, final) of every file created, in order.
    files: Vec<(PathBuf, PathBuf)>,
    committed: bool,
}

impl Batch {
    /// A batch of files in `dir` (which must exist; an empty path is the
    /// working directory).
    #[must_use]
    pub fn new(dir: &Path) -> Batch {
        let dir = if dir.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            dir.to_path_buf()
        };
        Batch {
            dir,
            files: Vec::new(),
            committed: false,
        }
    }

    /// The `.part` path of `name` in this batch's folder.
    #[must_use]
    pub fn part_path(&self, name: &str) -> PathBuf {
        self.dir.join(part_name(name))
    }

    /// Writes the file `name` of the batch: its `.part` created (an old
    /// one replaced), `write` given the writer, then flushed and fsynced.
    /// Renamed only by [`Batch::commit`].
    ///
    /// # Errors
    ///
    /// The `.part` cannot be made, written (`write`'s error), flushed or
    /// synced: the error names the `.part`.
    pub fn write_with(
        &mut self,
        name: &str,
        write: impl FnOnce(&mut PartFile) -> io::Result<()>,
    ) -> Result<(), WriteError> {
        let part = self.part_path(name);
        let err = |source| WriteError {
            path: part.clone(),
            source,
        };
        let file = std::fs::File::create(&part).map_err(err)?;
        // recorded before the first byte: a failure below removes it
        self.files.push((part.clone(), self.dir.join(name)));
        let mut w = PartFile {
            w: BufWriter::new(Budgeted { file }),
        };
        write(&mut w).map_err(err)?;
        w.finish().map_err(err)
    }

    /// [`Batch::write_with`] of `bytes`.
    ///
    /// # Errors
    ///
    /// As [`Batch::write_with`].
    pub fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), WriteError> {
        self.write_with(name, |w| w.write_all(bytes))
    }

    /// Renames every `.part` over its final name, in the order written,
    /// then fsyncs the folder ([`sync_dir`]).
    ///
    /// # Errors
    ///
    /// A rename fails (the error names the final name; the files renamed
    /// before it stay, whole, and the rest's `.part` files are removed), or
    /// the folder cannot be synced.
    pub fn commit(mut self) -> Result<(), WriteError> {
        self.committed = true;
        let files = std::mem::take(&mut self.files);
        for (k, (part, fin)) in files.iter().enumerate() {
            if let Err(source) = std::fs::rename(part, fin) {
                for (p, _) in &files[k..] {
                    let _ = std::fs::remove_file(p);
                }
                return Err(WriteError {
                    path: fin.clone(),
                    source,
                });
            }
        }
        sync_dir(&self.dir).map_err(|source| WriteError {
            path: self.dir.clone(),
            source,
        })
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        if !self.committed {
            for (part, _) in &self.files {
                let _ = std::fs::remove_file(part);
            }
        }
    }
}

/// Writes one file whole (a batch of one): `path.part`, fsynced, renamed
/// to `path`, the folder synced.
///
/// # Errors
///
/// As [`Batch::write_with`] and [`Batch::commit`]; a path with no file
/// name.
pub fn write_file(path: &Path, bytes: &[u8]) -> Result<(), WriteError> {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return Err(WriteError {
            path: path.to_path_buf(),
            source: io::Error::new(io::ErrorKind::InvalidInput, "not a file name"),
        });
    };
    let dir = path.parent().unwrap_or_else(|| Path::new(""));
    let mut b = Batch::new(dir);
    b.write(&name, bytes)?;
    b.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("involve-atomic-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    // one test: the budget is the process's, and tests run side by side
    #[test]
    fn a_batch_is_renamed_whole_or_leaves_nothing() {
        let d = scratch("batch");
        // committed: the final names, no .part
        let mut b = Batch::new(&d);
        b.write("a.txt", b"one").unwrap();
        b.write_with("b.txt", |w| w.write_all(b"two")).unwrap();
        assert_eq!(names(&d), ["a.txt.part", "b.txt.part"]);
        b.commit().unwrap();
        assert_eq!(names(&d), ["a.txt", "b.txt"]);
        assert_eq!(std::fs::read(d.join("b.txt")).unwrap(), b"two");

        // dropped before its commit: its .part files removed, the old
        // files untouched
        let mut b = Batch::new(&d);
        b.write("a.txt", b"new").unwrap();
        drop(b);
        assert_eq!(names(&d), ["a.txt", "b.txt"]);
        assert_eq!(std::fs::read(d.join("a.txt")).unwrap(), b"one");

        // the full disk (the double): the write fails with the system's
        // error naming the .part, which is removed, and nothing is renamed
        set_byte_budget(10_000);
        let mut b = Batch::new(&d);
        b.write("c.bin", &[7u8; 6_000]).unwrap();
        let e = b.write("d.bin", &[8u8; 6_000]).unwrap_err();
        set_byte_budget(u64::MAX);
        assert_eq!(e.path, d.join("d.bin.part"));
        let shown = e.to_string();
        assert!(
            shown.starts_with(&format!("{}: ", d.join("d.bin.part").display())),
            "{shown}"
        );
        #[cfg(unix)]
        assert!(
            shown.ends_with("No space left on device (os error 28)"),
            "{shown}"
        );
        drop(b);
        assert_eq!(names(&d), ["a.txt", "b.txt"]);

        // one file: write_file
        write_file(&d.join("e.txt"), b"whole").unwrap();
        assert_eq!(std::fs::read(d.join("e.txt")).unwrap(), b"whole");
        assert!(!d.join("e.txt.part").exists());

        // a folder that is not there: the error names the .part
        let e = write_file(&d.join("no/such/f.txt"), b"x").unwrap_err();
        assert_eq!(e.path, d.join("no/such/f.txt.part"));
        assert_eq!(e.source.kind(), io::ErrorKind::NotFound);
        let _ = std::fs::remove_dir_all(&d);
    }
}
