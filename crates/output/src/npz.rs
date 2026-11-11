//! An npz file: a zip whose members are `<name>.npy`, deflated, as
//! `np.savez_compressed` writes it.  NumPy's reader (`np.load`) takes any
//! zip; the members here are written in the order given, dated 1980-01-01
//! (zipfile's default, which numpy keeps), so a file is the same bytes run
//! to run.  The deflate stream is `miniz_oxide`'s, not zlib's, so the bytes
//! differ from NumPy's own file; the arrays read back are the same.

use std::io::Write;
use std::path::Path;

use crate::npy::{Array, to_bytes};

/// Writes the named arrays to `path` as an npz (`name` without `.npy`).
///
/// # Errors
///
/// The file cannot be written.
pub fn write(path: &Path, arrays: &[(&str, Array)]) -> std::io::Result<()> {
    let file = std::fs::File::create(path)?;
    let mut zw = zip::ZipWriter::new(std::io::BufWriter::new(file));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    for (name, a) in arrays {
        zw.start_file(format!("{name}.npy"), opts)
            .map_err(std::io::Error::other)?;
        zw.write_all(&to_bytes(a))?;
    }
    let mut inner = zw.finish().map_err(std::io::Error::other)?;
    inner.flush()
}
