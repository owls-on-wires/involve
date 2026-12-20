//! Involve's one-file formats (rung V.1, 1.0.0): a scene in one file
//! (`.iscene`) and a run in one file (`.isim`), so a design can be mailed,
//! attached or opened from a file manager without the folder it was built
//! in.
//!
//! Both are zip files, every member deflated (but, in the `.isim` a run
//! writes, its two `.npz` files: "Stored members" below), in this order:
//!
//! | member | in | what |
//! |---|---|---|
//! | `involve.json` | both | the manifest: `{"format": "iscene" \| "isim", "version": 1, "name", "involve", ["refused"]}` |
//! | `scene.json` | both | the scene, its `mesh` fields naming members (`meshes/A.stl`) |
//! | `meshes/<file>` | both | every mesh the scene names, as the STL's bytes, sorted by name |
//! | `trajectory.npz`, `tendon.npz`, `events.csv`, `summary.md` | `.isim` of a run | the four output files of `involve run`, as written |
//! | `events.csv`, `summary.md` | `.isim` of a refusal | the start checks' refusal, as `involve run` writes it |
//!
//! The manifest comes first so a reader knows what it holds before it reads
//! anything else: `format` (which of the two), `version` (of this layout,
//! [`FORMAT_VERSION`]), `name` (the scene's, for a listing), `involve` (the
//! version of the program that wrote it) and, in an `.isim`, `refused`
//! (true when the start checks refused the scene and the run never
//! started: the two refusal files instead of the four).
//!
//! **Deterministic.**  A packed file's bytes depend only on its members'
//! names and bytes: a fixed member order, every member dated 1980-01-01
//! 00:00 (the zip epoch, as the npz writer dates its members), the same
//! Unix permissions (0644) and system, deflate at a fixed level through
//! `miniz_oxide`, no extra fields and no comment.  Packing twice gives the
//! same sha256.
//!
//! **Stored members** (rung AG.2, the owner's delegate's ruling of
//! 2026-12-10 on AG.0's measurement, which put the pack at 19.9 % of
//! r4's stroke): in the `.isim` `involve run` writes ([`write_run`]),
//! `trajectory.npz` and `tendon.npz` are zips of deflated arrays already,
//! so deflating them again spent the run's instructions on bytes that do
//! not shrink; they are stored (`CompressionMethod::Stored`), as `zip -n
//! .zip` or `jar -0` store what is compressed.  `involve pack` ([`write()`],
//! [`pack`]) still deflates every member: the format's own test
//! (`crates/container/tests/format.rs`) holds that layout, and moving it
//! is a later rung's.  A stored member is the same bytes in and out, so
//! `involve unpack` gives the run's files byte for byte either way, and a
//! reader reads both layouts (the method is the member's own); a file's
//! bytes still depend only on its members and which writer wrote it.
//!
//! **Copied members** (rung AL.7, the owner's note of 2026-12-10 and the
//! ruling Q8 (b)): when `involve run x.iscene` packs its `.isim`
//! ([`write_run_entries`], an [`Entry::Copy`] each), the scene's members
//! (`scene.json`, unless `--duration` rewrote it, and the meshes) arrive
//! deflated in the `.iscene`, so they are copied as they are deflated
//! there (`zip`'s `raw_copy_file`) instead of inflated and deflated again
//! (AL.1 measured that round trip at 10.42 % of `involve run
//! r4_stroke.iscene`).  A member is copied only when its local header's
//! version, flags (the level bits 1 and 2 among them: APPNOTE 4.4.4's
//! "normal", the bits a writer sets for another level), method, date and
//! time and its empty extra field are those Involve's own writer gives a
//! member of that name, and its directory entry's system, attributes,
//! comment and extra fields are too (`own_header`); any other
//! member is read and deflated as before, so the `.isim` is the bytes the
//! deflating writer gives the same content.  The bound: a member another
//! writer deflated at another level without saying so in its header
//! (the zip crate and Python's `zipfile` never set the level bits) is
//! copied as that writer deflated it; its content, and every reader's
//! view of it, are the same, its compressed bytes are that writer's.  A
//! copy is not inflated, so its CRC is not checked here: the run that
//! packs it read every one of these members whole first (the scene from
//! `scene.json`, each body's mesh), through the zip reader, which checks
//! it.
//!
//! **Reading** never extracts to disk: the members are read through the zip
//! reader into memory when they are asked for (a mesh decoded from its
//! bytes, a trajectory read from them).  A container is refused, naming
//! the file and the member, when: it is not a zip; a member's name is
//! absolute, holds `..`, `.`, an empty component, a backslash, a NUL or a
//! `:` (a drive or a stream on Windows) - a name that would point outside
//! a folder it was unpacked into; two members share a name; `involve.json` is not the first member,
//! or is not the manifest; the format is not `iscene` / `isim` or disagrees
//! with the file's extension; the version is newer than this reader's (named,
//! with the version this reader reads); a member the format needs is missing
//! (named, and for a mesh the body that names it); a member is one the
//! format does not have.
//!
//! **Paths.**  Packing reads a loose scene (a `.json` file, or a folder
//! holding one) and its meshes, where [`Scene::mesh_path`] finds them, and
//! rewrites each body's `mesh` to its member's name: `meshes/` and the
//! file's own name, or, when two different files share a name,
//! `meshes/<stem>-2.<ext>` (`-3`, ...) for the second, in body order.  The
//! rewritten `scene.json` is the scene writer's JSON (`indent=1`) of the
//! document as read, so only the `mesh` strings differ from a scene the
//! Python writer wrote.  Units, frames and every value are the scene's.

use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_scene::{MemberSource, Members, Scene};

/// The layout version this program writes and the newest it reads.
pub const FORMAT_VERSION: i64 = 1;
/// The manifest member, first in every container.
pub const MANIFEST: &str = "involve.json";
/// The scene member.
pub const SCENE: &str = "scene.json";
/// The folder the meshes are members of.
pub const MESHES: &str = "meshes/";
/// A run's four output files, in the order they are packed.
pub const RUN_FILES: [&str; 4] = ["trajectory.npz", "tendon.npz", "events.csv", "summary.md"];
/// A refusal's two files, in the order they are packed.
pub const REFUSAL_FILES: [&str; 2] = ["events.csv", "summary.md"];
/// The deflate level every member is written at (`miniz_oxide`'s default;
/// fixed here so a later default cannot change a packed file's bytes).
pub const DEFLATE_LEVEL: i64 = 6;
/// The suffix of the members [`write_run`] stores, not deflated (rung
/// AG.2, the module docs' "Stored members"): a run's `.npz` files.
pub const STORED_SUFFIX: &str = ".npz";

/// Which of the two formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// `.iscene`: a scene and its meshes.
    Scene,
    /// `.isim`: a scene, its meshes and a run's outputs (or its refusal).
    Sim,
}

impl Format {
    /// The manifest's `format` and the file's extension: `iscene`, `isim`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Format::Scene => "iscene",
            Format::Sim => "isim",
        }
    }

    /// The format a file's extension names, if it names one.
    #[must_use]
    pub fn of_path(p: &Path) -> Option<Format> {
        match p.extension()?.to_str()? {
            "iscene" => Some(Format::Scene),
            "isim" => Some(Format::Sim),
            _ => None,
        }
    }

    fn of_name(s: &str) -> Option<Format> {
        match s {
            "iscene" => Some(Format::Scene),
            "isim" => Some(Format::Sim),
            _ => None,
        }
    }
}

/// Whether a path names a container by its extension (`.iscene`, `.isim`).
#[must_use]
pub fn is_container(p: &Path) -> bool {
    Format::of_path(p).is_some()
}

/// Why a container could not be read, written, packed or unpacked: the
/// message names the file and, where there is one, the member; the cause
/// says whether the system refused (a file not there or not readable, a
/// folder not writable) or the bytes were wrong, which the command line's
/// exit status tells apart (74 against 65).
#[derive(Clone, Debug, PartialEq)]
pub struct ContainerError(pub String, pub Cause);

/// The two kinds of [`ContainerError`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The bytes were read and are not what the format holds (or a scene
    /// or mesh in them is not valid).
    Data,
    /// The system refused: a file could not be opened, read, written or
    /// renamed, a folder not read or made.
    Io,
}

impl ContainerError {
    /// A refusal of what was read.
    pub fn data(message: impl Into<String>) -> Self {
        ContainerError(message.into(), Cause::Data)
    }

    /// A failure of the system to read or write.
    pub fn io(message: impl Into<String>) -> Self {
        ContainerError(message.into(), Cause::Io)
    }
}

impl std::fmt::Display for ContainerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ContainerError {}

fn fail<T>(msg: impl Into<String>) -> Result<T, ContainerError> {
    Err(ContainerError::data(msg))
}

/// The manifest (`involve.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    /// Which format.
    pub format: Format,
    /// The layout version (1).
    pub version: i64,
    /// The scene's name, for a listing.
    pub name: String,
    /// The version of the program that wrote the file.
    pub involve: String,
    /// `.isim` only: the start checks refused the scene (the refusal's two
    /// files, no run).  False for an `.iscene`.
    pub refused: bool,
}

impl Manifest {
    /// A manifest this program writes.
    #[must_use]
    pub fn new(format: Format, name: &str, refused: bool) -> Manifest {
        Manifest {
            format,
            version: FORMAT_VERSION,
            name: name.to_string(),
            involve: env!("CARGO_PKG_VERSION").to_string(),
            refused: refused && format == Format::Sim,
        }
    }

    /// Its bytes: the scene writer's JSON (`indent=1`), keys in the order
    /// documented, a newline at the end.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut kv = vec![
            ("format".to_string(), Json::Str(self.format.name().into())),
            ("version".to_string(), Json::Int(self.version)),
            ("name".to_string(), Json::Str(self.name.clone())),
            ("involve".to_string(), Json::Str(self.involve.clone())),
        ];
        if self.format == Format::Sim {
            kv.push(("refused".to_string(), Json::Bool(self.refused)));
        }
        let mut s = dumps(&Json::Object(kv), &DumpOptions::scene());
        s.push('\n');
        s.into_bytes()
    }

    /// Reads a manifest's bytes (`file` names the container in a message).
    /// The version is checked before anything else the manifest holds, so
    /// a newer layout is refused by its version whatever else changed.
    ///
    /// # Errors
    ///
    /// Not JSON, an unknown or missing field, another format, or a version this involve does not
    /// read (a newer one named as such).
    pub fn parse(bytes: &[u8], file: &str) -> Result<Manifest, ContainerError> {
        let at = format!("{file}[{MANIFEST}]");
        let Ok(text) = std::str::from_utf8(bytes) else {
            return fail(format!("{at}: not UTF-8 text (the manifest is JSON)"));
        };
        let d = loads(text).map_err(|e| ContainerError::data(format!("{at}: not JSON: {e}")))?;
        let Json::Object(fields) = &d else {
            return fail(format!("{at}: not a JSON object (the manifest)"));
        };
        let format = match d.get("format") {
            Some(Json::Str(s)) => match Format::of_name(s) {
                Some(f) => f,
                None => {
                    return fail(format!(
                        "{at}: format {s:?} is not an Involve container (\"iscene\" or \"isim\")"
                    ));
                }
            },
            other => {
                return fail(format!(
                    "{at}: no format (\"iscene\" or \"isim\"), found {}",
                    other.map_or("nothing".into(), Json::brief)
                ));
            }
        };
        let version = match d.get("version") {
            Some(Json::Int(v)) if *v >= 1 => *v,
            other => {
                return fail(format!(
                    "{at}: version must be an integer >= 1, found {}",
                    other.map_or("nothing".into(), Json::brief)
                ));
            }
        };
        if version > FORMAT_VERSION {
            return fail(format!(
                "{file}: .{} format version {version} is newer than this involve ({}) reads (version {FORMAT_VERSION}); \
                 open it with a newer involve",
                format.name(),
                env!("CARGO_PKG_VERSION")
            ));
        }
        let string = |k: &str| match d.get(k) {
            Some(Json::Str(s)) => Ok(s.clone()),
            other => fail(format!(
                "{at}: {k} must be a string, found {}",
                other.map_or("nothing".into(), Json::brief)
            )),
        };
        let name = string("name")?;
        let involve = string("involve")?;
        let refused = match (format, d.get("refused")) {
            (Format::Sim, Some(Json::Bool(b))) => *b,
            (Format::Sim, other) => {
                return fail(format!(
                    "{at}: refused must be true or false in an .isim, found {}",
                    other.map_or("nothing".into(), Json::brief)
                ));
            }
            (Format::Scene, None) => false,
            (Format::Scene, Some(v)) => {
                return fail(format!(
                    "{at}: an .iscene has no refused field, found {}",
                    v.brief()
                ));
            }
        };
        for (k, _) in fields {
            if !["format", "version", "name", "involve", "refused"].contains(&k.as_str()) {
                return fail(format!(
                    "{at}: unknown field {k:?} in a version {FORMAT_VERSION} manifest"
                ));
            }
        }
        Ok(Manifest {
            format,
            version,
            name,
            involve,
            refused,
        })
    }

    /// The members the format needs besides the manifest, the scene and its
    /// meshes: a run's four files, a refusal's two, or none.
    #[must_use]
    pub fn outputs(&self) -> &'static [&'static str] {
        match (self.format, self.refused) {
            (Format::Scene, _) => &[],
            (Format::Sim, false) => &RUN_FILES,
            (Format::Sim, true) => &REFUSAL_FILES,
        }
    }
}

/// Whether `name` is a member name a container may hold: relative, `/`
/// separated, no empty, `.` or `..` component, no backslash, NUL or `:`
/// (a drive, or an alternate stream, on Windows) - a name that, joined to
/// the folder it is unpacked into, stays inside it on every platform.  The error says what is wrong.
///
/// # Errors
///
/// The name breaks one of the rules above; the message says which.
pub fn check_member_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("an empty member name".into());
    }
    if name.contains('\0') {
        return Err(format!("member {name:?} holds a NUL"));
    }
    if name.contains('\\') {
        return Err(format!(
            "member {name:?} holds a backslash (a path separator on Windows)"
        ));
    }
    if name.starts_with('/') {
        return Err(format!("member {name:?} is an absolute path"));
    }
    if name.contains(':') {
        // `C:x` is a drive on Windows, `a:b` a file's alternate stream
        return Err(format!(
            "member {name:?} holds ':' (a drive or a stream on Windows)"
        ));
    }
    if name.split('/').any(|c| c == "..") {
        return Err(format!(
            "member {name:?} holds '..' (a path out of the folder)"
        ));
    }
    if name.split('/').any(|c| c.is_empty() || c == ".") {
        return Err(format!("member {name:?} holds an empty or '.' component"));
    }
    Ok(())
}

/// The meshes a scene document names: (body name, its `mesh` string) for
/// every body with one, in body order.
fn mesh_refs(doc: &Json) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(Json::Array(bodies)) = doc.get("bodies") {
        for (i, b) in bodies.iter().enumerate() {
            if let Some(Json::Str(m)) = b.get("mesh") {
                let name = b
                    .get("name")
                    .and_then(Json::as_str)
                    .map_or_else(|| format!("#{i}"), str::to_string);
                out.push((name, m.clone()));
            }
        }
    }
    out
}

/// An open container: its manifest and member list read and checked, its
/// members read on demand through the zip reader (never extracted).
pub struct Container {
    path: PathBuf,
    manifest: Manifest,
    names: Vec<String>,
    meshes: Vec<String>,
    zip: Mutex<zip::ZipArchive<std::fs::File>>,
}

impl std::fmt::Debug for Container {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Container")
            .field("path", &self.path)
            .field("manifest", &self.manifest)
            .finish_non_exhaustive()
    }
}

/// The member names of the zip at `path`, from its directory alone (no
/// member read, nothing checked): what the viewer's index needs to list a
/// container (whether an `.isim` holds a trajectory) without opening it.
///
/// # Errors
///
/// The file cannot be read or is not a zip.
pub fn member_names(path: &Path) -> Result<Vec<String>, ContainerError> {
    let file = path.display().to_string();
    let f = std::fs::File::open(path).map_err(|e| ContainerError::io(format!("{file}: {e}")))?;
    let zip = zip::ZipArchive::new(f).map_err(|e| {
        ContainerError::data(format!(
            "{file}: not an Involve container (not a zip file: {e})"
        ))
    })?;
    Ok(zip
        .file_names()
        .flatten()
        .map(std::borrow::Cow::into_owned)
        .collect())
}

/// The largest buffer reserved up front for a member: a member's size in
/// the zip's directory is the writer's word, and a corrupt one must not
/// make the reader reserve gigabytes before the first byte is read.
const RESERVE_MAX: u64 = 64 << 20;

fn read_member<R: Read + Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
    file: &str,
) -> Result<Vec<u8>, ContainerError> {
    let mut m = zip
        .by_name(name)
        .map_err(|e| ContainerError::data(format!("{file}[{name}]: {e}")))?;
    let size = m.size();
    let mut buf = Vec::with_capacity(size.min(RESERVE_MAX) as usize);
    (&mut m)
        .take(size.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| ContainerError::data(format!("{file}[{name}]: {e}")))?;
    if buf.len() as u64 != size {
        return fail(format!(
            "{file}[{name}]: {} bytes where the zip's directory says {size}",
            buf.len()
        ));
    }
    Ok(buf)
}

/// A zip local file header's fixed part (APPNOTE 4.3.7): the signature,
/// then version, flags, method, time, date, CRC, two sizes and two lengths.
const LOCAL_HEADER: usize = 30;

/// A directory entry's fields a raw copy keeps (rung AL.7): they must be
/// those Involve's writer gives, or the copy's directory would differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Directory {
    version_made_by: (u8, u8),
    external_attributes: u32,
    system: zip::System,
    /// No comment, no extra field, not encrypted, deflated, not zip64.
    plain: bool,
}

/// The headers Involve's own writer gives a deflated member of one name
/// ([`own_header`]).
#[derive(Clone, Copy, Debug)]
struct Own {
    /// The local header's version, flags, method, time and date (bytes 4
    /// to 14) and its extra field's length (bytes 28 to 30).
    local: ([u8; 10], [u8; 2]),
    directory: Directory,
}

impl Own {
    /// The fields of a local header that a raw copy must match: `None`
    /// when `h` is not a local header.
    fn fields(h: &[u8; LOCAL_HEADER]) -> Option<([u8; 10], [u8; 2])> {
        if h[..4] != *b"PK\x03\x04" {
            return None;
        }
        let mut fixed = [0u8; 10];
        fixed.copy_from_slice(&h[4..14]);
        Some((fixed, [h[28], h[29]]))
    }
}

/// The headers [`zip_entries`] gives a deflated member named `name`,
/// read from a one-member zip it writes (derived from [`deflated`], never
/// transcribed: a header field the options or the zip crate change moves
/// the reference with it).  The level bits are among the flags: the zip
/// crate writes them 00 (APPNOTE's "normal"), as Involve's level 6 is.
fn own_header(name: &str) -> Result<Own, ContainerError> {
    let mut zw = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zw.start_file(name, deflated())
        .and_then(|()| zw.write_all(b"x").map_err(Into::into))
        .map_err(|e| write_error(&e))?;
    let bytes = zw.finish().map_err(|e| write_error(&e))?.into_inner();
    let mut h = [0u8; LOCAL_HEADER];
    h.copy_from_slice(bytes.get(..LOCAL_HEADER).unwrap_or(&[0u8; LOCAL_HEADER]));
    let local = Own::fields(&h).ok_or_else(|| write_error(&"no local header"))?;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| write_error(&e))?;
    let m = z.by_index(0).map_err(|e| write_error(&e))?;
    let directory = Directory {
        version_made_by: m.version_made_by(),
        external_attributes: m.external_attributes(),
        system: m.system(),
        plain: true,
    };
    Ok(Own { local, directory })
}

impl Container {
    /// Opens the container at `path` and checks it (the module docs' list
    /// of refusals): the zip's directory, the manifest, the scene's mesh
    /// references and the member list.  Nothing but the manifest and
    /// `scene.json` is read.
    ///
    /// # Errors
    ///
    /// Any of the refusals in the module docs; the message names the file and the member.
    pub fn open(path: impl AsRef<Path>) -> Result<Arc<Container>, ContainerError> {
        let path = path.as_ref();
        let file = path.display().to_string();
        let f =
            std::fs::File::open(path).map_err(|e| ContainerError::io(format!("{file}: {e}")))?;
        let mut zip = zip::ZipArchive::new(f).map_err(|e| {
            ContainerError::data(format!(
                "{file}: not an Involve container (not a zip file: {e})"
            ))
        })?;
        let mut names = Vec::with_capacity(zip.len());
        for i in 0..zip.len() {
            let n = match zip.name_for_index(i) {
                Some(Ok(n)) => n.into_owned(),
                _ => return fail(format!("{file}: member {i} has no readable name")),
            };
            check_member_name(&n).map_err(|e| ContainerError::data(format!("{file}: {e}")))?;
            if names.contains(&n) {
                return fail(format!("{file}: two members named {n:?}"));
            }
            names.push(n);
        }
        if names.first().map(String::as_str) != Some(MANIFEST) {
            return fail(if names.iter().any(|n| n == MANIFEST) {
                format!(
                    "{file}: {MANIFEST} is not the first member (an Involve container starts with it)"
                )
            } else {
                format!("{file}: not an Involve container (no {MANIFEST} member)")
            });
        }
        let manifest = Manifest::parse(&read_member(&mut zip, MANIFEST, &file)?, &file)?;
        if let Some(ext) = Format::of_path(path)
            && ext != manifest.format
        {
            return fail(format!(
                "{file}: its {MANIFEST} says format {:?}, its extension .{}",
                manifest.format.name(),
                ext.name()
            ));
        }
        if !names.iter().any(|n| n == SCENE) {
            return fail(format!("{file}: missing member {SCENE}"));
        }
        let scene = read_member(&mut zip, SCENE, &file)?;
        let at = format!("{file}[{SCENE}]");
        let text = std::str::from_utf8(&scene)
            .map_err(|e| ContainerError::data(format!("{at}: not UTF-8 ({e})")))?;
        let doc = loads(text).map_err(|e| ContainerError::data(format!("{at}: not JSON: {e}")))?;
        let mut meshes: Vec<String> = Vec::new();
        for (body, m) in mesh_refs(&doc) {
            if !m.starts_with(MESHES) || check_member_name(&m).is_err() {
                return fail(format!(
                    "{at}: body {body}'s mesh {m:?} is not a member under {MESHES}"
                ));
            }
            if !names.contains(&m) {
                return fail(format!("{file}: missing member {m} (body {body}'s mesh)"));
            }
            if !meshes.contains(&m) {
                meshes.push(m);
            }
        }
        for o in manifest.outputs() {
            if !names.iter().any(|n| n == o) {
                let what = if manifest.refused {
                    "a refusal's file"
                } else {
                    "a run's output"
                };
                return fail(format!("{file}: missing member {o} ({what})"));
            }
        }
        for n in &names {
            let known = n == MANIFEST
                || n == SCENE
                || meshes.contains(n)
                || manifest.outputs().contains(&n.as_str());
            if !known {
                let why = if n.starts_with(MESHES) {
                    "a mesh scene.json does not name"
                } else {
                    "not part of the format"
                };
                return fail(format!(
                    "{file}: member {n:?} is {why} (an .{} version {FORMAT_VERSION})",
                    manifest.format.name()
                ));
            }
        }
        Ok(Arc::new(Container {
            path: path.to_path_buf(),
            manifest,
            names,
            meshes,
            zip: Mutex::new(zip),
        }))
    }

    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Its manifest.
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// Every member's name, in the file's order.
    pub fn members(&self) -> &[String] {
        &self.names
    }

    /// The mesh members the scene names, in body order, each once.
    pub fn meshes(&self) -> &[String] {
        &self.meshes
    }

    /// Whether the container holds the member `name`.
    pub fn has(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name)
    }

    /// A member as a message names it: `file[member]`.
    pub fn label(&self, name: &str) -> String {
        format!("{}[{name}]", self.path.display())
    }

    /// The size of the member `name` as the zip's directory declares it
    /// (its uncompressed bytes), without reading it; `None` when there is
    /// no such member or the archive cannot be asked (rung V.5: the viewer
    /// bounds what it reads into memory by this first; [`Container::read`]
    /// refuses a member that is not its declared size).
    #[must_use]
    pub fn size(&self, name: &str) -> Option<u64> {
        if !self.has(name) {
            return None;
        }
        let mut z = self.zip.lock().ok()?;
        z.by_name(name).ok().map(|m| m.size())
    }

    /// The bytes of the member `name`, read into memory.
    ///
    /// # Errors
    ///
    /// No such member, or it cannot be read or is not its directory's size.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, ContainerError> {
        let file = self.path.display().to_string();
        if !self.has(name) {
            return fail(format!("{file}: no member {name}"));
        }
        let mut z = self.archive()?;
        read_member(&mut z, name, &file)
    }

    /// The scene, read from `scene.json` (`Scene::parse`, its path the
    /// container's, then `Scene::validate`), its meshes the container's
    /// members.
    ///
    /// # Errors
    ///
    /// `scene.json` cannot be read, is not UTF-8, or is not a valid scene (the field named).
    pub fn scene(self: &Arc<Self>) -> Result<Scene, ContainerError> {
        self.scene_as(false)
    }

    /// The scene as an input command reads it (`involve run x.iscene`,
    /// `check`, `pack`; rung AN.6, decision 9): [`Container::scene`], but a
    /// scene of versions 1 to 18 is refused at `involve_scene` with the
    /// remedy `involve migrate` (`Scene::parse_input`).
    ///
    /// # Errors
    ///
    /// What [`Container::scene`] refuses, or an earlier version.
    pub fn input_scene(self: &Arc<Self>) -> Result<Scene, ContainerError> {
        self.scene_as(true)
    }

    /// [`Container::scene`] (`input` false) or [`Container::input_scene`].
    fn scene_as(self: &Arc<Self>, input: bool) -> Result<Scene, ContainerError> {
        let bytes = self.read(SCENE)?;
        let at = self.label(SCENE);
        let text = String::from_utf8(bytes)
            .map_err(|e| ContainerError::data(format!("{at}: not UTF-8 ({e})")))?;
        let path = Some(self.path.clone());
        let read = if input {
            Scene::parse_input(&text, path, &self.path.display().to_string())
        } else {
            Scene::parse(&text, path)
        };
        // the reader, then Involve's input rules (rung V.3), as for a file
        let mut sc = read
            .and_then(|s| s.validate().map(|()| s))
            .map_err(|e| ContainerError::data(e.in_file(&at).to_string()))?;
        sc.members = Some(MemberSource(self.clone()));
        Ok(sc)
    }

    /// The scene's members (`scene.json` and its meshes, sorted), as they
    /// are, for a container made from this one (`involve run x.iscene`
    /// writes them into `x.isim` unchanged).
    ///
    /// # Errors
    ///
    /// A member cannot be read.
    pub fn scene_members(&self) -> Result<Vec<(String, Vec<u8>)>, ContainerError> {
        self.scene_member_names()
            .into_iter()
            .map(|m| {
                let b = self.read(&m)?;
                Ok((m, b))
            })
            .collect()
    }

    /// The names of [`Container::scene_members`], in its order:
    /// `scene.json`, then the meshes sorted (rung AL.7: the `.isim` a run
    /// packs copies them in this order).
    #[must_use]
    pub fn scene_member_names(&self) -> Vec<String> {
        let mut meshes = self.meshes.clone();
        meshes.sort();
        let mut out = vec![SCENE.to_string()];
        out.extend(meshes);
        out
    }

    /// The zip reader, opened afresh when a panic elsewhere left its lock
    /// poisoned (the viewer catches one at its handler boundary: the style
    /// guide bars using what it left).
    fn archive(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, zip::ZipArchive<std::fs::File>>, ContainerError> {
        match self.zip.lock() {
            Ok(z) => Ok(z),
            Err(poisoned) => {
                let mut z = poisoned.into_inner();
                *z = std::fs::File::open(&self.path)
                    .map_err(|e| e.to_string())
                    .and_then(|f| zip::ZipArchive::new(f).map_err(|e| e.to_string()))
                    .map_err(|e| ContainerError::io(format!("{}: {e}", self.path.display())))?;
                self.zip.clear_poison();
                Ok(z)
            }
        }
    }

    /// Copies the member `name` into `zw` as it is deflated here when its
    /// headers are Involve's own (`own_header`), returning
    /// `None`; else writes nothing and returns its bytes, read whole (the
    /// zip reader checks its CRC), for the caller to deflate.
    fn copy_raw<W: Write + Seek>(
        &self,
        name: &str,
        zw: &mut zip::ZipWriter<W>,
    ) -> Result<Option<Vec<u8>>, ContainerError> {
        let file = self.path.display().to_string();
        if !self.has(name) {
            return fail(format!("{file}: no member {name}"));
        }
        let own = own_header(name)?;
        let mut z = self.archive()?;
        let at = |e: &dyn std::fmt::Display| ContainerError::data(format!("{file}[{name}]: {e}"));
        let m = z.by_name(name).map_err(|e| at(&e))?;
        let directory = Directory {
            version_made_by: m.version_made_by(),
            external_attributes: m.external_attributes(),
            system: m.system(),
            plain: m.comment().is_empty()
                && m.extra_data_fields().next().is_none()
                && !m.encrypted()
                && m.compression() == zip::CompressionMethod::Deflated
                && m.compressed_size().max(m.size()) < zip::ZIP64_BYTES_THR,
        };
        let mut local = [0u8; LOCAL_HEADER];
        {
            let mut f = std::fs::File::open(&self.path)
                .map_err(|e| ContainerError::io(format!("{file}: {e}")))?;
            f.seek(std::io::SeekFrom::Start(m.header_start()))
                .and_then(|_| f.read_exact(&mut local))
                .map_err(|e| at(&e))?;
        }
        if directory == own.directory && Own::fields(&local) == Some(own.local) {
            zw.raw_copy_file(m).map_err(|e| write_error(&e))?;
            return Ok(None);
        }
        drop(m);
        read_member(&mut z, name, &file).map(Some)
    }

    /// Every member's bytes in the file's order.
    ///
    /// # Errors
    ///
    /// A member cannot be read.
    pub fn all_members(&self) -> Result<Vec<(String, Vec<u8>)>, ContainerError> {
        self.names
            .iter()
            .map(|n| Ok((n.clone(), self.read(n)?)))
            .collect()
    }
}

impl Members for Container {
    fn label(&self) -> String {
        self.path.display().to_string()
    }

    fn has(&self, name: &str) -> bool {
        Container::has(self, name)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        Container::read(self, name).map_err(|e| e.0)
    }

    fn size(&self, name: &str) -> Option<u64> {
        Container::size(self, name)
    }
}

/// The zip bytes of `members` (the module docs' deterministic layout).
///
/// # Errors
///
/// The zip writer fails (it writes to memory: a member over zip's limits).
pub fn to_bytes(members: &[(String, Vec<u8>)]) -> Result<Vec<u8>, ContainerError> {
    zip_bytes(members, false)
}

/// The options every deflated member is written with (the module docs'
/// "Deterministic"): the one place they are set, so the header a raw copy
/// must match (`own_header`) is derived from them.
fn deflated() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(DEFLATE_LEVEL))
        .last_modified_time(zip::DateTime::default())
        .system(zip::System::Unix)
        .unix_permissions(0o644)
        .large_file(false)
}

fn write_error(e: &dyn std::fmt::Display) -> ContainerError {
    ContainerError::data(format!("writing a container: {e}"))
}

/// The zip bytes of `members`, the [`STORED_SUFFIX`] members stored when
/// `store` (the `.isim` a run writes), every member deflated otherwise.
fn zip_bytes(members: &[(String, Vec<u8>)], store: bool) -> Result<Vec<u8>, ContainerError> {
    let entries: Vec<Entry<'_>> = members
        .iter()
        .map(|(n, b)| Entry::Bytes(n.as_str(), b.as_slice()))
        .collect();
    Ok(zip_entries(&entries, store)?.0)
}

/// A member of an `.isim` being written by [`write_run_entries`] (rung
/// AL.7): its bytes, or a member of an open container, copied as it is
/// deflated there when its headers are Involve's own (the module docs'
/// "Copied members").
#[derive(Clone, Copy, Debug)]
pub enum Entry<'a> {
    /// A member's name and bytes, written as [`write_run`] writes them.
    Bytes(&'a str, &'a [u8]),
    /// The member of this name in this container.
    Copy(&'a Container, &'a str),
}

impl Entry<'_> {
    /// The member's name.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Entry::Bytes(n, _) | Entry::Copy(_, n) => n,
        }
    }
}

/// The zip bytes of `entries` ([`zip_bytes`]'s layout), and the names of
/// the members copied raw.
fn zip_entries(
    entries: &[Entry<'_>],
    store: bool,
) -> Result<(Vec<u8>, Vec<String>), ContainerError> {
    let mut zw = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = deflated();
    // the npz members stored (rung AG.2): compressed already
    let stored = opts
        .compression_method(zip::CompressionMethod::Stored)
        .compression_level(None);
    let mut copied = Vec::new();
    for e in entries {
        let name = e.name();
        check_member_name(name).map_err(|e| write_error(&e))?;
        let o = if store && name.ends_with(STORED_SUFFIX) {
            stored
        } else {
            opts
        };
        let bytes = match *e {
            Entry::Bytes(_, b) => std::borrow::Cow::Borrowed(b),
            // a member the run would store is never copied deflated
            Entry::Copy(c, _) if store && name.ends_with(STORED_SUFFIX) => {
                std::borrow::Cow::Owned(c.read(name)?)
            }
            Entry::Copy(c, _) => match c.copy_raw(name, &mut zw)? {
                None => {
                    copied.push(name.to_string());
                    continue;
                }
                Some(b) => std::borrow::Cow::Owned(b),
            },
        };
        zw.start_file(name, o).map_err(|e| write_error(&e))?;
        zw.write_all(&bytes).map_err(|e| write_error(&e))?;
    }
    let bytes = zw.finish().map_err(|e| write_error(&e))?.into_inner();
    Ok((bytes, copied))
}

/// Writes `members` to `path` whole or not at all (rung V.4,
/// `involve_atomic`): to `path.part` beside it, fsynced, then renamed and
/// the folder synced, so a reader never sees half a file and a kill leaves
/// at most the `.part`.
///
/// # Errors
///
/// The bytes cannot be made, or the file cannot be written or renamed (the path named).
pub fn write(path: &Path, members: &[(String, Vec<u8>)]) -> Result<(), ContainerError> {
    write_bytes(path, &to_bytes(members)?)
}

/// [`write()`] for the `.isim` `involve run` writes (rung AG.2): the same,
/// but its `.npz` members stored (the module docs' "Stored members").
///
/// # Errors
///
/// As [`write()`].
pub fn write_run(path: &Path, members: &[(String, Vec<u8>)]) -> Result<(), ContainerError> {
    write_bytes(path, &zip_bytes(members, true)?)
}

/// [`write_run`] of `entries` (rung AL.7, the module docs' "Copied
/// members"): each [`Entry::Copy`] whose headers are Involve's own is
/// copied as it is deflated in its container, any other read and deflated;
/// the file is the bytes [`write_run`] writes for the same members' bytes.
/// Returns the names of the members copied raw, in order.
///
/// # Errors
///
/// As [`write()`], or a member to copy cannot be read.
pub fn write_run_entries(
    path: &Path,
    entries: &[Entry<'_>],
) -> Result<Vec<String>, ContainerError> {
    let (bytes, copied) = zip_entries(entries, true)?;
    write_bytes(path, &bytes)?;
    Ok(copied)
}

/// `bytes` to `path` whole or not at all ([`write()`]).
fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), ContainerError> {
    if path.file_name().is_none() {
        return fail(format!("{}: not a file name", path.display()));
    }
    involve_atomic::write_file(path, bytes).map_err(|e| ContainerError::io(e.to_string()))
}

/// The members of an `.isim`: its manifest, the scene's members
/// (`scene.json` first, then the meshes), then the outputs in the format's
/// order.  `outputs` are (name, bytes), a run's four files or a refusal's
/// two; any other set is refused.
///
/// # Errors
///
/// `outputs` is neither a run's four files nor a refusal's two.
pub fn sim_members(
    name: &str,
    scene: Vec<(String, Vec<u8>)>,
    mut outputs: Vec<(String, Vec<u8>)>,
) -> Result<Vec<(String, Vec<u8>)>, ContainerError> {
    let has = |o: &[(String, Vec<u8>)], n: &str| o.iter().any(|(k, _)| k == n);
    let refused = !has(&outputs, RUN_FILES[0]);
    let want: &[&str] = if refused { &REFUSAL_FILES } else { &RUN_FILES };
    for w in want {
        if !has(&outputs, w) {
            return fail(format!(
                "missing {w} ({})",
                if refused {
                    "a refusal's file"
                } else {
                    "a run's output"
                }
            ));
        }
    }
    if outputs.len() != want.len() {
        return fail(format!(
            "outputs {:?}: a run's four files or a refusal's two",
            outputs.iter().map(|o| &o.0)
        ));
    }
    outputs.sort_by_key(|(k, _)| want.iter().position(|w| w == k));
    let mut out = vec![(
        MANIFEST.to_string(),
        Manifest::new(Format::Sim, name, refused).to_bytes(),
    )];
    out.extend(scene);
    out.extend(outputs);
    Ok(out)
}

/// The members of an `.iscene`: its manifest and the scene's members.
#[must_use]
pub fn scene_container_members(
    name: &str,
    scene: Vec<(String, Vec<u8>)>,
) -> Vec<(String, Vec<u8>)> {
    let mut out = vec![(
        MANIFEST.to_string(),
        Manifest::new(Format::Scene, name, false).to_bytes(),
    )];
    out.extend(scene);
    out
}

/// The scene file a folder holds: `scene.json`, else its only scene file
/// (a `.json` whose first 256 bytes hold the `"involve_scene"` key, as the
/// viewer's index finds them; `expected.json` and hidden files aside).
///
/// # Errors
///
/// The folder cannot be read, or holds no scene file or more than one.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the names are the formats' own, in lower case as the Python engine matched them"
)]
pub fn find_scene(dir: &Path) -> Result<PathBuf, ContainerError> {
    let shown = dir.display();
    let direct = dir.join(SCENE);
    if direct.is_file() {
        return Ok(direct);
    }
    let rd = std::fs::read_dir(dir).map_err(|e| ContainerError::io(format!("{shown}: {e}")))?;
    let mut found: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default();
            n.ends_with(".json")
                && !n.starts_with('.')
                && n != "expected.json"
                && n != MANIFEST
                && is_scene_file(p)
        })
        .collect();
    found.sort();
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => fail(format!(
            "{shown}: no scene file (scene.json, or one .json with \"involve_scene\")"
        )),
        _ => fail(format!(
            "{shown}: {} scene files ({}); name the one to pack",
            found.len(),
            found
                .iter()
                .map(|p| p.file_name().unwrap_or_default().to_string_lossy())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Whether a file is a scene: its first 256 bytes hold `"involve_scene"`
/// (the scene writer writes the version key first).
#[must_use]
pub fn is_scene_file(p: &Path) -> bool {
    let Ok(f) = std::fs::File::open(p) else {
        return false;
    };
    let mut head = Vec::with_capacity(256);
    if f.take(256).read_to_end(&mut head).is_err() {
        return false;
    }
    head.windows(15).any(|w| w == b"\"involve_scene\"")
}

/// The name a scene is given when packed: the scene file's stem, or, for a
/// file named `scene.json`, the folder it is in.
#[must_use]
pub fn default_name(scene_file: &Path) -> String {
    let stem = scene_file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    if stem != "scene" && !stem.is_empty() {
        return stem;
    }
    let abs = involve_scene::absolute(scene_file);
    abs.parent()
        .and_then(|p| p.file_name())
        .map(|f| f.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "scene".into())
}

/// A loose scene's members: `scene.json` (the document with each body's
/// `mesh` rewritten to its member) and each mesh file's bytes as
/// `meshes/<name>`, sorted (the module docs' naming rule).  The scene must
/// load (`Scene::load`), and every mesh it names must be a file.
///
/// # Errors
///
/// The scene does not load, or a mesh it names is not a readable file.
pub fn scene_members_of_file(scene_file: &Path) -> Result<Vec<(String, Vec<u8>)>, ContainerError> {
    let shown = scene_file.display().to_string();
    // read first, so a file that cannot be read is the system's failure
    let raw = std::fs::read(scene_file)
        .map_err(|e| ContainerError::io(format!("{shown}: the file could not be read ({e})")))?;
    let sc = Scene::load_valid(scene_file).map_err(|e| ContainerError::data(e.to_string()))?;
    let text = String::from_utf8(raw)
        .map_err(|e| ContainerError::data(format!("{shown}: not UTF-8 ({e})")))?;
    let mut doc =
        loads(&text).map_err(|e| ContainerError::data(format!("{shown}: not JSON: {e}")))?;
    // each distinct file (by its real path) gets one member
    let mut by_file: Vec<(PathBuf, String)> = Vec::new();
    let mut meshes: Vec<(String, Vec<u8>)> = Vec::new();
    let Some(Json::Array(bodies)) = doc_bodies(&mut doc) else {
        return Ok(vec![(SCENE.to_string(), dumped(&doc))]);
    };
    for (i, b) in bodies.iter_mut().enumerate() {
        let Json::Object(kv) = b else { continue };
        let Some((_, Json::Str(mesh))) = kv.iter_mut().find(|(k, _)| k == "mesh") else {
            continue;
        };
        let body = sc
            .bodies
            .get(i)
            .map_or_else(|| format!("#{i}"), |b| b.name.clone());
        let file = sc.bodies.get(i).and_then(|b| sc.mesh_path(b));
        let Some(file) = file.filter(|_| !mesh.is_empty()) else {
            return fail(format!(
                "{shown}: body {body}'s mesh {mesh:?} names no file"
            ));
        };
        if !file.is_file() {
            return fail(format!(
                "{shown}: body {body}'s mesh {} is not a file",
                file.display()
            ));
        }
        let real = std::fs::canonicalize(&file).unwrap_or_else(|_| file.clone());
        let member = if let Some((_, m)) = by_file.iter().find(|(p, _)| *p == real) {
            m.clone()
        } else {
            let m = member_for(&file, &by_file);
            let bytes = std::fs::read(&file)
                .map_err(|e| ContainerError::io(format!("{}: {e}", file.display())))?;
            by_file.push((real, m.clone()));
            meshes.push((m.clone(), bytes));
            m
        };
        *mesh = member;
    }
    meshes.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = vec![(SCENE.to_string(), dumped(&doc))];
    out.extend(meshes);
    Ok(out)
}

fn doc_bodies(doc: &mut Json) -> Option<&mut Json> {
    match doc {
        Json::Object(kv) => kv.iter_mut().find(|(k, _)| k == "bodies").map(|(_, v)| v),
        _ => None,
    }
}

fn dumped(doc: &Json) -> Vec<u8> {
    dumps(doc, &DumpOptions::scene()).into_bytes()
}

/// The member a mesh file gets: `meshes/<file name>`, or with `-2`, `-3`,
/// ... before the extension when another file has taken that name.
fn member_for(file: &Path, taken: &[(PathBuf, String)]) -> String {
    let fname = file
        .file_name()
        .map_or_else(|| "mesh.stl".into(), |f| f.to_string_lossy().into_owned());
    // a name a member may hold on every platform
    let fname: String = fname
        .chars()
        .map(|c| {
            if c == '\\' || c == '\0' || c == ':' {
                '_'
            } else {
                c
            }
        })
        .collect();
    let fname = if fname == "." || fname == ".." || fname.is_empty() {
        "mesh.stl".to_string()
    } else {
        fname
    };
    let first = format!("{MESHES}{fname}");
    let used = |m: &str| taken.iter().any(|(_, t)| t == m);
    if !used(&first) {
        return first;
    }
    let (stem, ext) = match fname.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (fname.clone(), String::new()),
    };
    // taken.len() + 1 candidates: one of them is free
    (2..=taken.len() + 2)
        .map(|k| format!("{MESHES}{stem}-{k}{ext}"))
        .find(|m| !used(m))
        .unwrap_or(first)
}

/// What [`pack`] wrote.
#[derive(Clone, Debug)]
pub struct Packed {
    /// The format written.
    pub format: Format,
    /// The scene's name in the manifest.
    pub name: String,
    /// Each member and its size in bytes, in the file's order.
    pub members: Vec<(String, usize)>,
    /// The packed file's size in bytes.
    pub bytes: usize,
}

/// `involve pack SRC -o OUT`: a loose scene (a `.json` file, or a folder
/// holding one, [`find_scene`]) packed into `OUT`, whose extension says
/// which format.  An `.isim` takes the run's outputs from the scene's
/// folder: its four files, or, without `trajectory.npz`, a refusal's two.
/// The name is `name` when given, else the `name` of an `involve.json` in
/// the scene's folder (a folder an unpacked container left, so unpacking
/// and packing again gives the same bytes), else [`default_name`].
///
/// # Errors
///
/// The scene does not load, an output is missing, or `OUT` cannot be written; the message names the
/// file.
pub fn pack(src: &Path, out: &Path, name: Option<&str>) -> Result<Packed, ContainerError> {
    pack_with(src, out, name, None)
}

/// [`pack`], the run's outputs of an `.isim` read from the folder `run`
/// when given (`involve pack SCENE -o x.isim --run DIR`, rung AG.2: a run
/// folder that is not beside the scene), else from the scene's folder.
/// `run` with an `.iscene` `OUT` is refused: a scene holds no run.
///
/// # Errors
///
/// As [`pack`]; and `run` given for an `.iscene`, or a file the `.isim`
/// needs missing from `run` (named).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a zip member's u64 size: every release target is 64-bit, where usize holds it"
)]
pub fn pack_with(
    src: &Path,
    out: &Path,
    name: Option<&str>,
    run: Option<&Path>,
) -> Result<Packed, ContainerError> {
    let Some(format) = Format::of_path(out) else {
        return fail(format!(
            "{}: the output must end in .iscene or .isim",
            out.display()
        ));
    };
    let scene_file = if src.is_dir() {
        find_scene(src)?
    } else {
        src.to_path_buf()
    };
    let folder = involve_scene::absolute(&scene_file)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let name = match name {
        Some(n) => n.to_string(),
        None => unpacked_name(&folder).unwrap_or_else(|| default_name(&scene_file)),
    };
    if run.is_some() && format == Format::Scene {
        return fail(format!(
            "{}: an .iscene holds no run (a run folder packs into an .isim)",
            out.display()
        ));
    }
    let scene = scene_members_of_file(&scene_file)?;
    let members = match format {
        Format::Scene => scene_container_members(&name, scene),
        Format::Sim => {
            let (from, whose) = match run {
                Some(r) => (r.to_path_buf(), "in the run folder"),
                None => (folder.clone(), "beside the scene"),
            };
            let want: &[&str] = if from.join(RUN_FILES[0]).exists() {
                &RUN_FILES
            } else {
                &REFUSAL_FILES
            };
            let mut outputs = Vec::new();
            for w in want {
                let p = from.join(w);
                if !p.is_file() {
                    return fail(format!(
                        "{}: no {w} {whose} (an .isim holds a run's four files or a refusal's two)",
                        from.display()
                    ));
                }
                outputs.push((
                    w.to_string(),
                    std::fs::read(&p)
                        .map_err(|e| ContainerError::io(format!("{}: {e}", p.display())))?,
                ));
            }
            sim_members(&name, scene, outputs)?
        }
    };
    write(out, &members)?;
    let bytes = std::fs::metadata(out)
        .map(|m| m.len() as usize)
        .unwrap_or(0);
    Ok(Packed {
        format,
        name,
        members: members.iter().map(|(n, b)| (n.clone(), b.len())).collect(),
        bytes,
    })
}

/// The name in a folder's `involve.json`, when it holds one this reader
/// reads (a folder an unpacked container left).
fn unpacked_name(folder: &Path) -> Option<String> {
    let b = std::fs::read(folder.join(MANIFEST)).ok()?;
    Manifest::parse(&b, &folder.display().to_string())
        .ok()
        .map(|m| m.name)
}

/// `involve unpack FILE -o DIR`: every member of the container written to
/// `DIR/<member>`, the same bytes, in the file's order (the manifest
/// included).  The container is checked first ([`Container::open`]), so
/// no member name can leave `DIR`; `DIR` must not exist or be empty.
/// Returns the members written.
///
/// # Errors
///
/// The container is refused, `DIR` is not empty, or a member cannot be written.
pub fn unpack(file: &Path, dir: &Path) -> Result<Vec<String>, ContainerError> {
    let c = Container::open(file)?;
    let shown = dir.display();
    if dir.exists() {
        let mut rd =
            std::fs::read_dir(dir).map_err(|e| ContainerError::io(format!("{shown}: {e}")))?;
        if rd.next().is_some() {
            // the output folder refused, as one not writable is (74)
            return Err(ContainerError::io(format!(
                "{shown}: not empty (unpack writes into a new or empty folder)"
            )));
        }
    }
    std::fs::create_dir_all(dir).map_err(|e| ContainerError::io(format!("{shown}: {e}")))?;
    for n in c.members() {
        let bytes = c.read(n)?;
        let p = n.split('/').fold(dir.to_path_buf(), |p, c| p.join(c));
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| ContainerError::io(format!("{}: {e}", parent.display())))?;
        }
        std::fs::write(&p, &bytes)
            .map_err(|e| ContainerError::io(format!("{}: {e}", p.display())))?;
    }
    Ok(c.members().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_names_that_would_leave_a_folder_are_refused() {
        for bad in [
            "",
            "/etc/x",
            "../x",
            "a/../../x",
            "a/./b",
            "a//b",
            "a/",
            "a\\b",
            "a\0b",
            "C:/x",
            "c:x",
            "a/b:c",
            "..",
        ] {
            assert!(check_member_name(bad).is_err(), "{bad:?}");
        }
        for good in [
            "involve.json",
            "meshes/A.stl",
            "meshes/a..b.stl",
            "meshes/.hidden",
            "meshes/a b.stl",
        ] {
            assert!(check_member_name(good).is_ok(), "{good:?}");
        }
    }

    #[test]
    fn the_manifest_round_trips_and_a_newer_version_is_refused_by_name() {
        let m = Manifest::new(Format::Sim, "capstan", true);
        assert_eq!(Manifest::parse(&m.to_bytes(), "x.isim").unwrap(), m);
        let text = String::from_utf8(m.to_bytes()).unwrap();
        assert!(
            text.starts_with("{\n \"format\": \"isim\",\n \"version\": 1,"),
            "{text}"
        );
        let newer = text.replace("\"version\": 1", "\"version\": 2");
        let e = Manifest::parse(newer.as_bytes(), "x.isim").unwrap_err().0;
        assert!(
            e.contains("format version 2 is newer") && e.contains("reads (version 1)"),
            "{e}"
        );
        let s = Manifest::new(Format::Scene, "a", false);
        assert!(!String::from_utf8(s.to_bytes()).unwrap().contains("refused"));
        assert!(
            Manifest::parse(b"{\"format\": \"zip\"}", "x")
                .unwrap_err()
                .0
                .contains("not an Involve container")
        );
        assert!(Manifest::parse(b"[]", "x").is_err());
    }

    #[test]
    fn a_second_file_of_the_same_name_gets_a_numbered_member() {
        let taken = vec![(PathBuf::from("/a/A.stl"), "meshes/A.stl".to_string())];
        assert_eq!(member_for(Path::new("/b/A.stl"), &taken), "meshes/A-2.stl");
        assert_eq!(member_for(Path::new("/b/B.stl"), &taken), "meshes/B.stl");
        let taken2 = [
            taken.clone(),
            vec![(PathBuf::from("/c/A.stl"), "meshes/A-2.stl".into())],
        ]
        .concat();
        assert_eq!(member_for(Path::new("/d/A.stl"), &taken2), "meshes/A-3.stl");
    }

    /// Rung AG.2: in a run's `.isim` the npz members are stored and the
    /// rest deflated; `involve pack`'s layout deflates every member; each
    /// reads back as the same bytes.
    #[test]
    fn the_npz_members_are_stored_and_the_rest_deflated() {
        let npz = vec![7u8; 4096];
        let text = b"t,kind\n".repeat(200);
        let members = vec![
            ("summary.md".to_string(), text.clone()),
            ("trajectory.npz".to_string(), npz.clone()),
            ("tendon.npz".to_string(), npz.clone()),
        ];
        for store in [true, false] {
            let bytes = zip_bytes(&members, store).unwrap();
            let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
            for (name, want) in &members {
                let mut m = z.by_name(name).unwrap();
                let method = m.compression();
                let stored = store && name.ends_with(STORED_SUFFIX);
                assert_eq!(
                    method,
                    if stored {
                        zip::CompressionMethod::Stored
                    } else {
                        zip::CompressionMethod::Deflated
                    },
                    "{name}"
                );
                assert_eq!(m.compressed_size() == m.size(), stored, "{name}");
                let mut got = Vec::new();
                m.read_to_end(&mut got).unwrap();
                assert_eq!(&got, want, "{name}");
            }
        }
    }
}
