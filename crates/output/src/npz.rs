//! An npz file: a zip whose members are `<name>.npy`, deflated, as
//! `np.savez_compressed` writes it.  NumPy's reader (`np.load`) takes any
//! zip; the members here are written in the order given, dated 1980-01-01
//! (zipfile's default, which numpy keeps), so a file is the same bytes run
//! to run.  The deflate stream is `miniz_oxide`'s, not zlib's, so the bytes
//! differ from NumPy's own file; the arrays read back are the same.
//!
//! [`NpzWriter`] takes one array at a time (rung V.4): a writer that builds
//! each array just before it is added holds one array's bytes at a time,
//! not the whole file's, which is what the memory estimate
//! ([`crate::estimate`]) counts.  The bytes are those of writing every
//! array at once: each member is deflated on its own.

use std::cell::RefCell;
use std::io::{Seek, Write};
use std::path::Path;
use std::rc::Rc;

use crate::npy::{Array, to_bytes};

/// A zip error as the I/O error it carries (a full disk's `ENOSPC` stays
/// the system's error and message), or wrapped when it is the zip's own.
fn io_of(e: zip::result::ZipError) -> std::io::Error {
    match e {
        zip::result::ZipError::Io(e) => e,
        e => std::io::Error::other(e),
    }
}

/// A copy of `e`: the system's error by its number when it has one (its
/// message is then the system's), else its kind and message.
fn copy(e: &std::io::Error) -> std::io::Error {
    e.raw_os_error().map_or_else(
        || std::io::Error::new(e.kind(), e.to_string()),
        std::io::Error::from_raw_os_error,
    )
}

/// The first error the file under an npz met, shared between the writer
/// under the zip ([`Guard`]) and the [`NpzWriter`] that reports it.
type Failed = Rc<RefCell<Option<std::io::Error>>>;

/// The writer under the zip.  Its first error (a full disk) is kept for
/// the [`NpzWriter`] to return, and from then on it takes and drops every
/// byte, answering the positions a file would have had: the zip writer
/// never sees the failure, so its own state stays whole.  Two things in
/// zip 9.5 make this necessary: an error part-way through a member leaves
/// its bookkeeping behind its position (a debug assertion,
/// `file_end >= self.stats.start`, fails in its finishing), and its `Drop`
/// finishes an unfinished archive and prints
/// `ZipWriter::drop: failed to finalize archive` on stderr when that
/// fails.  The file is abandoned after the error (its `.part` removed), so
/// what the zip writes after it is not wanted; the one message is the
/// caller's.
struct Guard<W> {
    inner: W,
    failed: Failed,
    /// The position and the length of the file as the zip has written it.
    pos: u64,
    len: u64,
}

impl<W> Guard<W> {
    fn advance(&mut self, n: usize) {
        self.pos += n as u64;
        self.len = self.len.max(self.pos);
    }

    fn fail(&mut self, e: std::io::Error) {
        let mut f = self.failed.borrow_mut();
        if f.is_none() {
            *f = Some(e);
        }
    }

    fn has_failed(&self) -> bool {
        self.failed.borrow().is_some()
    }
}

impl<W: Write> Write for Guard<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if !self.has_failed() {
            match self.inner.write(buf) {
                Ok(n) => {
                    self.advance(n);
                    return Ok(n);
                }
                Err(e) => self.fail(e),
            }
        }
        self.advance(buf.len());
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if !self.has_failed()
            && let Err(e) = self.inner.flush()
        {
            self.fail(e);
        }
        Ok(())
    }
}

impl<W: Seek> Seek for Guard<W> {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        if !self.has_failed() {
            match self.inner.seek(pos) {
                Ok(p) => {
                    self.pos = p;
                    return Ok(p);
                }
                Err(e) => self.fail(e),
            }
        }
        let to = match pos {
            std::io::SeekFrom::Start(p) => Some(p),
            std::io::SeekFrom::Current(d) => self.pos.checked_add_signed(d),
            std::io::SeekFrom::End(d) => self.len.checked_add_signed(d),
        };
        let p = to.ok_or_else(|| std::io::Error::other("a seek before the start"))?;
        self.pos = p;
        Ok(p)
    }
}

/// An npz being written to `W`, one array at a time.
pub struct NpzWriter<W: Write + Seek> {
    zw: zip::ZipWriter<Guard<W>>,
    opts: zip::write::SimpleFileOptions,
    failed: Failed,
}

impl<W: Write + Seek> NpzWriter<W> {
    /// An npz written to `w`.
    pub fn new(w: W) -> Self {
        let failed = Failed::default();
        NpzWriter {
            zw: zip::ZipWriter::new(Guard {
                inner: w,
                failed: Rc::clone(&failed),
                pos: 0,
                len: 0,
            }),
            failed,
            opts: zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .last_modified_time(zip::DateTime::default()),
        }
    }

    /// Adds the member `<name>.npy` holding `a`.
    ///
    /// # Errors
    ///
    /// The writer fails.
    pub fn add(&mut self, name: &str, a: &Array) -> std::io::Result<()> {
        self.add_npy(name, &to_bytes(a))
    }

    /// Adds the member `<name>.npy` whose bytes (a whole `.npy` file,
    /// [`to_bytes`]') are `npy`.
    ///
    /// # Errors
    ///
    /// The writer fails.
    pub fn add_npy(&mut self, name: &str, npy: &[u8]) -> std::io::Result<()> {
        self.zw
            .start_file(format!("{name}.npy"), self.opts)
            .map_err(io_of)?;
        self.zw.write_all(npy)?;
        self.check()
    }

    /// The file's first error, if it met one ([`Guard`]): a copy, the
    /// guard keeps it (and stays failed).
    fn check(&self) -> std::io::Result<()> {
        match self.failed.borrow().as_ref() {
            Some(e) => Err(copy(e)),
            None => Ok(()),
        }
    }

    /// Writes the zip's central directory and flushes; returns the writer.
    ///
    /// # Errors
    ///
    /// The writer fails.
    pub fn finish(self) -> std::io::Result<W> {
        let failed = Rc::clone(&self.failed);
        let mut g = self.zw.finish().map_err(io_of)?;
        g.flush()?;
        if let Some(e) = failed.borrow().as_ref() {
            return Err(copy(e));
        }
        Ok(g.inner)
    }
}

/// Writes the named arrays to `path` as an npz (`name` without `.npy`),
/// straight to the file (the run's outputs go through
/// `involve_atomic` instead: [`NpzWriter`]).
///
/// # Errors
///
/// The file cannot be written.
pub fn write(path: &Path, arrays: &[(&str, Array)]) -> std::io::Result<()> {
    let file = std::fs::File::create(path)?;
    let mut w = NpzWriter::new(std::io::BufWriter::new(file));
    for (name, a) in arrays {
        w.add(name, a)?;
    }
    w.finish().map(|_| ())
}
