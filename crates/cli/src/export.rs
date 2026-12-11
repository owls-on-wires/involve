//! `involve export RUN [--table NAME] [--columns a,b] [--frames F..T] -o
//! x.csv` (rung AG.4, release 1.22.0's item 2: a number out of a run
//! without NumPy): one table of a run's outputs, or named columns of it,
//! as the viewer's CSV, from an `.isim` or a run folder alike.
//!
//! **The names.**  The tables and their columns are the claims notation's
//! (`docs/building-scenes.md`'s claims, `ARRAY[NAME]`), read by
//! [`Outputs`], the one resolver: `crates/involve/tests/docs_examples.rs`
//! reads every example's claims through it, so a name the docs' claims use
//! is a name `export` takes.  `tendon.npz`'s tables by the names its `meta`
//! gives their columns (`tension[cord:0]`, `q[Weight]`); `trajectory.npz`'s
//! per-body tables (`X`, `V`, `W`, `Q`, `angle`, `motor_torque`) by body,
//! `.x`, `.y`, `.z` (`.w`) for a vector's components (`X[Car.x]`), and its
//! cords' points as `x[CORD:K.x]`; the derived `tilt` and the sizes the
//! notation adds (`pin_force[NAME]`).  `tension` is `tendon.npz`'s (a
//! segment's), the one name both files have; the trajectory's per-point
//! tension, `ctype` and `cbody` are not tables here (the last two are
//! codes, not quantities, and are refused by name).
//!
//! **The text.**  The viewer's CSV (`ui/src/export.ts`, `tableCsv`):
//! RFC 4180 (a field holding a comma, a quote or a line break quoted, a
//! quote doubled), CRLF line ends, a header `t (s),frame,NAME...`, a row a
//! frame, each number in ECMAScript's shortest form ([`csv_number`],
//! JavaScript's `String(x)`, so the binary's file and the viewer's agree to
//! the byte), an empty cell for a value not finite.
//!
//! **The bounds** (the viewer's own): a container's npz member is read
//! only if its size is at most the viewer's
//! `involve_viewer::config::CONTAINER_TRAJECTORY_MAX`, an array at most
//! that many bytes whatever the zip says ([`involve_viewer::npz::Npz::array_most`]),
//! and the file holds at most [`CELLS_MAX`] cells.
//!
//! **The refusals**, each by name: a table or a column the run does not
//! have (64, the names it has listed), a table that is not numbers (64), a
//! frame range outside the run (64), more cells than [`CELLS_MAX`] (64); a
//! run with no trajectory (a refused run's record, or an `.iscene`: 65); a
//! file not read or written (74).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use involve_container::{Container, Format, REFUSAL_FILES};
use involve_scene::json::{Json, loads};
use involve_viewer::npz::{Dtype, Npz, Shared};

use crate::{EXIT_DATA, EXIT_IO, EXIT_USAGE, Failure};

/// The most cells (the time and frame columns counted) an export writes:
/// the most numbers the viewer holds of a run, its display fields'
/// `involve_viewer::config::VIEW_FIELDS_MAX` bytes as float32, so the
/// command line exports no more than the viewer's table out could.  Past
/// it the export is refused (64), naming the rows and columns asked, and
/// `--columns` or `--frames` narrow it.
pub const CELLS_MAX: u64 =
    involve_viewer::config::VIEW_FIELDS_MAX / std::mem::size_of::<f32>() as u64;

/// The most bytes a run's npz member (a container's) or one of its arrays
/// is read into memory: the viewer's own bound on a container's trajectory
/// member.
pub const READ_MAX: u64 = involve_viewer::config::CONTAINER_TRAJECTORY_MAX;

/// The table written when `--table` is not given: `q`, every joint's
/// coordinate by `meta.dofs`, the viewer's own default read-out (each
/// body's travel or angle).
pub const DEFAULT_TABLE: &str = "q";

/// A refusal of the command line (64).
fn usage(message: impl Into<String>) -> Failure {
    Failure {
        status: EXIT_USAGE,
        message: message.into(),
    }
}

// ---- the run's files --------------------------------------------------------------

/// A run's outputs, where they are: a run folder, or an `.isim` read
/// through its zip reader, never extracted.
pub enum Run {
    /// A folder holding `trajectory.npz` and `tendon.npz`.
    Folder(PathBuf),
    /// An `.isim` holding them.
    Container(Arc<Container>),
}

impl Run {
    /// Opens the run at `path`: a folder of a run's files or an `.isim`.
    ///
    /// # Errors
    ///
    /// The path is not there or not read (74); it is not a container, an
    /// `.iscene` (a scene, no run), or a refused run's record, which holds
    /// no trajectory (65).
    pub fn open(path: &Path) -> Result<Run, Failure> {
        let shown = path.display();
        if path.is_dir() {
            if path.join("trajectory.npz").is_file() && path.join("tendon.npz").is_file() {
                return Ok(Run::Folder(path.to_path_buf()));
            }
            if REFUSAL_FILES.iter().all(|f| path.join(f).is_file()) {
                return Err(Failure::data(format!(
                    "{shown}: a refused run's folder (its {}, no trajectory.npz): no run to \
                     export; its summary.md says why it was refused",
                    REFUSAL_FILES.join(" and ")
                )));
            }
            return Err(Failure::io(format!(
                "{shown}: no trajectory.npz and tendon.npz in this folder: not a run's folder \
                 (involve run --out DIR writes one)"
            )));
        }
        if !path.exists() {
            return Err(Failure::io(format!("{shown}: no such file or folder")));
        }
        let c = Container::open(path).map_err(Failure::from)?;
        match c.manifest().format {
            Format::Scene => Err(Failure::data(format!(
                "{shown}: an .iscene holds a scene, not a run: involve run {shown} writes the \
                 .isim beside it, which export reads"
            ))),
            Format::Sim if !c.has("trajectory.npz") || !c.has("tendon.npz") => {
                Err(Failure::data(format!(
                    "{shown}: a refused run's record (its {}, no trajectory.npz): no run to \
                     export; its summary.md says why it was refused",
                    REFUSAL_FILES.join(" and ")
                )))
            }
            Format::Sim => Ok(Run::Container(c)),
        }
    }

    /// The npz `member` of the run, its label for messages.
    fn npz(&self, member: &str) -> Result<(Npz, String), Failure> {
        match self {
            Run::Folder(d) => {
                let p = d.join(member);
                let label = p.display().to_string();
                let z = Npz::open(&p).map_err(|e| {
                    if p.is_file() {
                        Failure::data(e.0)
                    } else {
                        Failure::io(e.0)
                    }
                })?;
                Ok((z, label))
            }
            Run::Container(c) => {
                let label = c.label(member);
                let size = c.size(member).unwrap_or(0);
                if size > READ_MAX {
                    return Err(Failure::data(format!(
                        "{label}: {size} bytes, over the {READ_MAX} a run's member is read to \
                         (involve limits: server.container_trajectory)"
                    )));
                }
                let bytes = c.read(member).map_err(Failure::from)?;
                let z = Npz::from_bytes(Shared(Arc::new(bytes)), Path::new(&label))
                    .map_err(|e| Failure::data(e.0))?;
                Ok((z, label))
            }
        }
    }
}

// ---- the resolver (moved from docs_examples.rs, rung AG.4) -------------------------

/// An array of the outputs: its shape and its elements as f64, C order.
pub type Table = (Vec<usize>, Vec<f64>);

/// A run's outputs as the claims notation names them (moved here from
/// `crates/involve/tests/docs_examples.rs` at rung AG.4, so the docs'
/// claims and `involve export` read one resolver): every table of both
/// files by name (its shape, its f64 elements), and the column names their
/// metas give; `alias`, a second name for a table's columns (rung AC.10:
/// `q`, `v` and `drive` by `meta.coords`, in a run that writes it), read
/// where the first names none.  A table read with [`Outputs::read`]'s
/// `only` set to another name has its shape and columns and no elements.
#[derive(Clone, Debug, Default)]
pub struct Outputs {
    /// Each table's shape and elements.
    pub arrays: BTreeMap<String, Table>,
    /// Each table's column names.
    pub columns: BTreeMap<String, Vec<String>>,
    /// A table's columns' second names.
    pub alias: BTreeMap<String, Vec<String>>,
    /// The frames' times (`tendon.npz`'s `t`), s.
    pub t: Vec<f64>,
}

/// The arrays a body of more than one coordinate shares with every body,
/// a column a coordinate, named by `meta.coords` (`Gimbal:a`) beside
/// `meta.dofs`, which repeats the body's name once a coordinate (rung
/// AC.7's layout; rung AC.10, the gimbal's claims).
const COORD_ARRAYS: [&str; 3] = ["q", "v", "drive"];

/// `tendon.npz`'s arrays and the meta list that names their columns.
const TENDON_COLUMNS: [(&str, &str); 14] = [
    ("q", "dofs"),
    ("v", "dofs"),
    ("drive", "dofs"),
    ("tension", "segments"),
    ("length", "segments"),
    ("rest", "segments"),
    ("theta", "nodes"),
    ("s", "inner_nodes"),
    ("slide", "inner_nodes"),
    ("wound", "drums"),
    ("stop_gap", "stops"),
    ("stop_force", "stops"),
    ("friction", "friction"),
    ("energy", "energy"),
];

/// `tendon.npz`'s optional families whose entries are names, each pair the
/// array and the meta list that names its columns, every array of a family
/// written exactly when its meta list is (rung E.3, the springs; J.4, the
/// twisted segments; K.6, the runners; U.5, the couplings).
const FAMILIES: [(&str, &[&str]); 4] = [
    ("springs", &["spring_force", "spring_length"]),
    ("twists", &["twist_angle", "twist_length"]),
    ("runners", &["runner_z", "runner_friction", "runner_normal"]),
    (
        "couplings",
        &["coupling_force", "coupling_d", "coupling_loss"],
    ),
];

/// `tendon.npz`'s screws' and joint springs' arrays (rung X.5, 1.14.0),
/// each pair written only by a run with a screw or a joint spring, and the
/// meta list that names their columns.
const SCREW_COLUMNS: [(&str, &str); 4] = [
    ("screw_turn", "screws"),
    ("screw_torque", "screws"),
    ("joint_spring_moment", "joint_springs"),
    ("joint_spring_q", "joint_springs"),
];

/// `tendon.npz`'s laws' arrays (rung Z.4, 1.16.0), written only by a run
/// with a law (`law_friction` only where one of its laws has friction).
const LAW_ARRAYS: [&str; 6] = [
    "law_force",
    "law_reaction",
    "law_gap",
    "law_opens",
    "law_closes",
    "law_friction",
];

/// `tendon.npz`'s force laws' arrays (rung AD.4, 1.20.0), written only by
/// a run with a force law, named by `meta.forces`' `{name, kind}` entries.
const FORCE_ARRAYS: [&str; 2] = ["force_law_force", "force_law_length"];

/// `trajectory.npz`'s per-body tables, besides `x`.
const TRAJECTORY: [&str; 6] = ["X", "V", "W", "Q", "angle", "motor_torque"];

/// Each component's suffix of a 3-vector column (`NAME.x`).
const XYZ: [&str; 3] = ["x", "y", "z"];

/// One npz being read: its reader, its label, and which table the read is
/// for (`None`: every table).
struct Reader<'a> {
    z: Npz,
    label: String,
    only: Option<&'a str>,
}

impl Reader<'_> {
    /// Whether the elements of the array `a` are read (the table asked, or
    /// `Q` for `tilt`).
    fn wanted(&self, a: &str) -> bool {
        self.only
            .is_none_or(|o| o == a || (o == "tilt" && a == "Q"))
    }

    /// The array `a`: `None` if the file has no such member; else its shape
    /// (its header's) and, when it is wanted, its elements as f64.
    fn load(&mut self, a: &str) -> Result<Option<Table>, Failure> {
        if !self.z.has(a) {
            return Ok(None);
        }
        let named = |e: String| Failure::data(format!("{}: {e}", self.label));
        let (dtype, shape) = self.z.header(a).map_err(|e| named(e.0))?;
        if !self.wanted(a) {
            return Ok(Some((shape, Vec::new())));
        }
        let arr = self.z.array_most(a, READ_MAX).map_err(|e| named(e.0))?;
        let data = arr
            .to_f64()
            .ok_or_else(|| named(format!("{a} is {}, not numbers", dtype.name())))?;
        Ok(Some((arr.shape, data)))
    }

    /// The array `a`, which the file must have.
    fn need(&mut self, a: &str) -> Result<Table, Failure> {
        self.load(a)?
            .ok_or_else(|| Failure::data(format!("{}: no array {a}", self.label)))
    }

    /// The file's `meta`, its JSON.
    fn meta(&mut self) -> Result<Json, Failure> {
        let label = self.label.clone();
        let named = |e: String| Failure::data(format!("{label}: meta: {e}"));
        let m = self
            .z
            .array_most("meta", READ_MAX)
            .map_err(|e| named(e.0))?;
        let text = m
            .to_str()
            .ok_or_else(|| named("not a 0-d unicode string".into()))?;
        loads(&text).map_err(|e| named(e.to_string()))
    }
}

/// The names of `meta`'s list `key`, each a string; none when it has no
/// such key.
fn names(meta: &Json, key: &str, label: &str) -> Result<Vec<String>, Failure> {
    match meta.get(key) {
        Some(Json::Array(xs)) => xs
            .iter()
            .map(|x| {
                x.as_str().map(str::to_string).ok_or_else(|| {
                    Failure::data(format!(
                        "{label}: meta.{key}: an entry is not a name: {}",
                        x.brief()
                    ))
                })
            })
            .collect(),
        None => Ok(Vec::new()),
        Some(other) => Err(Failure::data(format!(
            "{label}: meta.{key} is a list, found {}",
            other.brief()
        ))),
    }
}

/// The names of `meta`'s list `key` whose entries are objects with a
/// `name` (`pins`, `slots`, `forces`: rungs W.4, AD.4).
fn object_names(meta: &Json, key: &str, label: &str) -> Result<Vec<String>, Failure> {
    match meta.get(key) {
        Some(Json::Array(xs)) => xs
            .iter()
            .map(|x| {
                x.get("name")
                    .and_then(Json::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| {
                        Failure::data(format!("{label}: meta.{key}: an entry with no name"))
                    })
            })
            .collect(),
        None => Ok(Vec::new()),
        Some(other) => Err(Failure::data(format!(
            "{label}: meta.{key} is a list, found {}",
            other.brief()
        ))),
    }
}

/// Each frame's 3-vectors (`width` = 3 n numbers a frame), then each
/// vector's size after them: the `NAME.x`, `.y`, `.z`, then `NAME` layout
/// of `pin_force`, `contact_friction` and the reactions.
fn with_sizes(data: &[f64], width: usize) -> Vec<f64> {
    if width == 0 {
        return Vec::new();
    }
    let mut wide = Vec::with_capacity(data.len() / 3 * 4);
    for row in data.chunks(width) {
        wide.extend_from_slice(row);
        wide.extend(
            row.chunks(3)
                .map(|f| f.iter().map(|x| x * x).sum::<f64>().sqrt()),
        );
    }
    wide
}

/// `NAME.x`, `.y`, `.z` for each name.
fn xyz(list: &[String]) -> Vec<String> {
    list.iter()
        .flat_map(|n| XYZ.map(|c| format!("{n}.{c}")))
        .collect()
}

/// A body's tilt (rad) from its orientation quaternion (x, y, z, w): the
/// angle between its frame's z axis and the world's, `2 asin(sqrt(x^2 +
/// y^2))`, since the z axis' z component is `1 - 2 (x^2 + y^2)` (rung
/// AC.10: the gimbal's level camera).
#[must_use]
pub fn tilt_of(q: &[f64]) -> f64 {
    match q {
        [x, y, ..] => 2.0 * (x * x + y * y).sqrt().min(1.0).asin(),
        _ => f64::NAN,
    }
}

impl Outputs {
    fn insert(&mut self, a: &str, table: Table, columns: Vec<String>) {
        self.arrays.insert(a.to_string(), table);
        self.columns.insert(a.to_string(), columns);
    }

    /// The run's outputs (`only`: just that table's elements read, every
    /// other table's shape and columns; `None`: every table's elements).
    ///
    /// # Errors
    ///
    /// A file not read (74), or one that is not the format: an array
    /// missing, a family's arrays without its meta list or the list without
    /// them, a shape against its meta, an array not numbers (65).
    pub fn read(run: &Run, only: Option<&str>) -> Result<Outputs, Failure> {
        let mut out = Outputs::default();
        let (z, label) = run.npz("tendon.npz")?;
        let mut r = Reader { z, label, only };
        let meta = r.meta()?;
        out.tendon(&mut r, &meta)?;
        let t_only = Reader {
            z: r.z,
            label: r.label,
            only: Some("t"),
        };
        let mut r = t_only;
        out.t = r.need("t")?.1;
        let (z, label) = run.npz("trajectory.npz")?;
        let mut r = Reader { z, label, only };
        let meta = r.meta()?;
        out.trajectory(&mut r, &meta)?;
        Ok(out)
    }

    /// `tendon.npz`'s tables.
    fn tendon(&mut self, r: &mut Reader, meta: &Json) -> Result<(), Failure> {
        let label = r.label.clone();
        let family = |named: bool, a: &str, key: &str, present: bool| -> Result<(), Failure> {
            match (named, present) {
                (true, false) => Err(Failure::data(format!(
                    "{label}: meta.{key} is written and there is no {a}"
                ))),
                (false, true) => Err(Failure::data(format!(
                    "{label}: {a} is written and meta names no {key}"
                ))),
                _ => Ok(()),
            }
        };
        for (a, key) in TENDON_COLUMNS {
            let table = r.need(a)?;
            self.insert(a, table, names(meta, key, &label)?);
        }
        // a body of more than one coordinate's columns by their
        // coordinates' names (rung AC.10)
        if meta.get("coords").is_some() {
            for a in COORD_ARRAYS {
                self.alias
                    .insert(a.to_string(), names(meta, "coords", &label)?);
            }
        }
        // the families named by a list of names, every array or none
        for (key, arrays) in FAMILIES {
            let named = meta.get(key).is_some();
            for a in arrays {
                let table = r.load(a)?;
                family(named, a, key, table.is_some())?;
                if let Some(table) = table {
                    self.insert(a, table, names(meta, key, &label)?);
                }
            }
        }
        // the screws' and joint springs' arrays (rung X.8), each pair by its list
        for (a, key) in SCREW_COLUMNS {
            let table = r.load(a)?;
            family(meta.get(key).is_some(), a, key, table.is_some())?;
            if let Some(table) = table {
                self.insert(a, table, names(meta, key, &label)?);
            }
        }
        self.loops(r, meta)?;
        self.contacts(r, meta)?;
        // the laws' arrays (rung Z.8): every one but law_friction, or none
        let lawful = meta.get("laws").is_some();
        for a in LAW_ARRAYS {
            let table = r.load(a)?;
            if a != "law_friction" || table.is_some() {
                family(lawful, a, "laws", table.is_some())?;
            }
            if let Some(table) = table {
                self.insert(a, table, names(meta, "laws", &label)?);
            }
        }
        self.reactions(r, meta)?;
        // the force laws' arrays (rung AD.8), both or neither
        let forced = meta.get("forces").is_some();
        for a in FORCE_ARRAYS {
            let table = r.load(a)?;
            family(forced, a, "forces", table.is_some())?;
            if let Some(table) = table {
                self.insert(a, table, object_names(meta, "forces", &label)?);
            }
        }
        Ok(())
    }

    /// `tendon.npz`'s loop arrays (rung W.8, 1.13.0), only in a run whose
    /// meta names a pin or a slot, every one or none (`docs/outputs.md`):
    /// `pin_force` (F x 3 loops, the pins then the slots) as `NAME.x`,
    /// `.y`, `.z`, with each loop's size `NAME` after them, `pin_reaction`
    /// (F x 2 pins) as `NAME:0`, `NAME:1`, and `slot_reaction` (F x slots)
    /// as `NAME`.
    fn loops(&mut self, r: &mut Reader, meta: &Json) -> Result<(), Failure> {
        let label = r.label.clone();
        let pins = object_names(meta, "pins", &label)?;
        let slots = object_names(meta, "slots", &label)?;
        let force = r.load("pin_force")?;
        if force.is_some() != (!pins.is_empty() || !slots.is_empty()) {
            return Err(Failure::data(format!(
                "{label}: pin_force is written exactly when meta names a pin or a slot"
            )));
        }
        let Some((shape, data)) = force else {
            return Ok(());
        };
        let named: Vec<String> = pins.iter().chain(&slots).cloned().collect();
        let width = 3 * named.len();
        if shape.iter().skip(1).product::<usize>() != width {
            return Err(Failure::data(format!(
                "{label}: pin_force is F x 3 loops, {} loops named, shape {shape:?}",
                named.len()
            )));
        }
        let frames = shape.first().copied().unwrap_or(0);
        let mut cols = xyz(&named);
        cols.extend(named.iter().cloned());
        let wide = with_sizes(&data, width);
        self.insert("pin_force", (vec![frames, 4 * named.len()], wide), cols);
        for (a, list, per) in [("pin_reaction", &pins, 2), ("slot_reaction", &slots, 1)] {
            let table = r.load(a)?;
            if table.is_some() == list.is_empty() {
                return Err(Failure::data(format!(
                    "{label}: {a} is written exactly when meta names one of its kind"
                )));
            }
            let Some(table) = table else { continue };
            let cols: Vec<String> = if per == 1 {
                list.clone()
            } else {
                list.iter()
                    .flat_map(|n| (0..per).map(move |k| format!("{n}:{k}")))
                    .collect()
            };
            if table.0.iter().skip(1).product::<usize>() != cols.len() {
                return Err(Failure::data(format!(
                    "{label}: {a}'s width is not its {} columns",
                    cols.len()
                )));
            }
            self.insert(a, table, cols);
        }
        Ok(())
    }

    /// `tendon.npz`'s contacts' arrays (rung Y.6, 1.15.0), only in a run
    /// whose meta names one: `contact_normal` and `contact_gap` (F x
    /// contacts) as `NAME`, `contact_friction` (F x contacts x 3) as
    /// `NAME.x`, `.y`, `.z` with each one's size `NAME` after them, and
    /// `contact_point` (F x contacts x 3) as `NAME.x`, `.y`, `.z`.
    fn contacts(&mut self, r: &mut Reader, meta: &Json) -> Result<(), Failure> {
        let label = r.label.clone();
        let named = meta.get("contacts").is_some();
        let list = names(meta, "contacts", &label)?;
        for a in [
            "contact_normal",
            "contact_gap",
            "contact_friction",
            "contact_point",
        ] {
            let Some((shape, data)) = r.load(a)? else {
                if named {
                    return Err(Failure::data(format!(
                        "{label}: meta names contacts and there is no {a}"
                    )));
                }
                continue;
            };
            if !named {
                return Err(Failure::data(format!(
                    "{label}: {a} is written and meta names no contacts"
                )));
            }
            if shape.get(1).copied().unwrap_or(0) != list.len() {
                return Err(Failure::data(format!(
                    "{label}: {a} has a column a contact, {} named, shape {shape:?}",
                    list.len()
                )));
            }
            let frames = shape.first().copied().unwrap_or(0);
            let per = shape.iter().skip(2).product::<usize>();
            if per == 1 {
                self.insert(a, (shape, data), list.clone());
                continue;
            }
            if per != 3 {
                return Err(Failure::data(format!(
                    "{label}: {a} is F x contacts x 3, shape {shape:?}"
                )));
            }
            let mut cols = xyz(&list);
            let width = 3 * list.len();
            if a == "contact_friction" {
                cols.extend(list.iter().cloned());
                let wide = with_sizes(&data, width);
                self.insert(a, (vec![frames, 4 * list.len()], wide), cols);
            } else {
                self.insert(a, (vec![frames, width], data), cols);
            }
        }
        Ok(())
    }

    /// `tendon.npz`'s joints' reactions (rung AA.3, 1.17.0), only in a run
    /// whose meta names them: `reaction_force` (N) and `reaction_moment` (N
    /// m), each F x bodies x 3, as `BODY.x`, `.y`, `.z` with each body's
    /// size `BODY` after them.
    fn reactions(&mut self, r: &mut Reader, meta: &Json) -> Result<(), Failure> {
        let label = r.label.clone();
        let named = meta.get("reactions").is_some();
        let list = names(meta, "reactions", &label)?;
        for a in ["reaction_force", "reaction_moment"] {
            let Some((shape, data)) = r.load(a)? else {
                if named {
                    return Err(Failure::data(format!(
                        "{label}: meta names reactions and there is no {a}"
                    )));
                }
                continue;
            };
            if !named {
                return Err(Failure::data(format!(
                    "{label}: {a} is written and meta names no reactions"
                )));
            }
            if shape.get(1..) != Some(&[list.len(), 3][..]) {
                return Err(Failure::data(format!(
                    "{label}: {a} is F x bodies x 3, {} named, shape {shape:?}",
                    list.len()
                )));
            }
            let frames = shape.first().copied().unwrap_or(0);
            let mut cols = xyz(&list);
            cols.extend(list.iter().cloned());
            let wide = with_sizes(&data, 3 * list.len());
            self.insert(a, (vec![frames, 4 * list.len()], wide), cols);
        }
        Ok(())
    }

    /// `trajectory.npz`'s tables: the per-body ones, the cords' points
    /// `x` as `CORD:K.c` (K counted from the cord's own first point), and
    /// each body's `tilt` from `Q`.
    fn trajectory(&mut self, r: &mut Reader, meta: &Json) -> Result<(), Failure> {
        let label = r.label.clone();
        let bodies = names(meta, "bodies", &label)?;
        for a in TRAJECTORY {
            let table = r.need(a)?;
            let per = table.0.get(2).copied().unwrap_or(1);
            if per > 4 {
                return Err(Failure::data(format!(
                    "{label}: {a} is F x bodies (x 3 or 4), shape {:?}",
                    table.0
                )));
            }
            let cols = if per == 1 {
                bodies.clone()
            } else {
                bodies
                    .iter()
                    .flat_map(|b| "xyzw"[..per].chars().map(move |c| format!("{b}.{c}")))
                    .collect()
            };
            if a == "Q" {
                let tilt: Vec<f64> = table.1.chunks(4).map(tilt_of).collect();
                let shape = table.0.iter().take(2).copied().collect();
                self.insert("tilt", (shape, tilt), bodies.clone());
            }
            self.insert(a, table, cols);
        }
        let (shape, data) = r.need("x")?;
        let points = shape.get(1).copied().unwrap_or(0);
        let mut cols = vec![String::new(); points * 3];
        if let Some(Json::Array(cables)) = meta.get("cables") {
            for c in cables {
                let name = c.get("name").and_then(Json::as_str);
                let at = |k: &str| {
                    c.get(k)
                        .and_then(Json::as_f64)
                        .filter(|x| *x >= 0.0 && x.fract() == 0.0)
                };
                let (Some(name), Some(start), Some(end)) = (name, at("start"), at("end")) else {
                    return Err(Failure::data(format!(
                        "{label}: meta.cables: an entry without its name, start and end"
                    )));
                };
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a whole number >= 0 (checked above), a point's index"
                )]
                let (start, end) = (start as usize, end as usize);
                if start > end || end > points {
                    return Err(Failure::data(format!(
                        "{label}: meta.cables: {name}'s points {start}..{end} are not among \
                         x's {points}"
                    )));
                }
                for p in start..end {
                    for (k, axis) in XYZ.iter().enumerate() {
                        cols[p * 3 + k] = format!("{name}:{}.{axis}", p - start);
                    }
                }
            }
        }
        self.insert("x", (shape, data), cols);
        Ok(())
    }

    /// The tables' names, sorted.
    #[must_use]
    pub fn tables(&self) -> Vec<&str> {
        self.columns.keys().map(String::as_str).collect()
    }

    /// The index of the table `array`'s column `name` (by its name, then
    /// by its alias), its shape and elements.
    ///
    /// # Errors
    ///
    /// No such table, or no such column in it, the names it has listed.
    pub fn column(&self, array: &str, name: &str) -> Result<(usize, &Table), String> {
        let (Some(table), Some(cols)) = (self.arrays.get(array), self.columns.get(array)) else {
            return Err(format!(
                "no table {array:?}; the tables: {}",
                self.tables().join(", ")
            ));
        };
        let also = self.alias.get(array);
        cols.iter()
            .position(|c| c == name)
            .or_else(|| also.and_then(|a| a.iter().position(|c| c == name)))
            .map(|i| (i, table))
            .ok_or_else(|| {
                let mut has = cols.clone();
                has.extend(also.into_iter().flatten().cloned());
                format!(
                    "{array} has no column {name:?}; its columns: {}",
                    has.join(", ")
                )
            })
    }

    /// The table `array`'s column `name`, every frame.
    ///
    /// # Errors
    ///
    /// As [`Outputs::column`], or the table's elements were not read or
    /// are not its shape's.
    pub fn series(&self, array: &str, name: &str) -> Result<Vec<f64>, String> {
        let (i, (shape, data)) = self.column(array, name)?;
        let frames = shape.first().copied().unwrap_or(0);
        let width: usize = shape.iter().skip(1).product();
        if i >= width || data.len() != frames * width {
            return Err(format!(
                "{array}: {} elements for its shape {shape:?} and column {i}",
                data.len()
            ));
        }
        Ok((0..frames).map(|f| data[f * width + i]).collect())
    }

    /// The frame `spec` names: `first`, `last` or `t=SECONDS` (a frame's
    /// time, within 1e-9 s).
    ///
    /// # Errors
    ///
    /// Not one of those, or no frame at that time.
    pub fn frame(&self, spec: &str) -> Result<usize, String> {
        match spec {
            "first" if !self.t.is_empty() => Ok(0),
            "last" if !self.t.is_empty() => Ok(self.t.len() - 1),
            _ => {
                let s: f64 = spec
                    .strip_prefix("t=")
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| format!("a frame is first, last or t=SECONDS: {spec:?}"))?;
                self.t
                    .iter()
                    .position(|t| (t - s).abs() < 1e-9)
                    .ok_or_else(|| format!("no frame at t = {s}"))
            }
        }
    }
}

// ---- the text ---------------------------------------------------------------------

/// A field as RFC 4180 has it: quoted when it holds a comma, a quote or a
/// line break, a quote in it doubled (`ui/src/export.ts` `csvField`).
#[must_use]
pub fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// A number as JavaScript's `String(x)` writes it (ECMAScript's
/// `Number::toString`, radix 10), the viewer's `csvNumber`: the shortest
/// digits that read back to the same double, plain from 1e-6 to under
/// 1e21, else `d.ddde±n`; -0 as `0`; an empty cell for a value not finite.
#[must_use]
pub fn csv_number(x: f64) -> String {
    if !x.is_finite() {
        return String::new();
    }
    if x == 0.0 {
        return "0".to_string();
    }
    // Rust's `{:e}` writes the shortest round-trip digits as `d.ddde<p>`
    // (no `+`, no padding): the digits and the power ECMAScript's rule
    // places.  ECMAScript's names: `digits` its k digits, `point` its n
    // (the value is 0.digits x 10^point)
    let (digits, power) = shortest(x.abs());
    let count = i64::try_from(digits.len()).unwrap_or(i64::MAX);
    let point = power + 1;
    let zeros = |c: i64| "0".repeat(usize::try_from(c).unwrap_or(0));
    let body = if count <= point && point <= 21 {
        format!("{digits}{}", zeros(point - count))
    } else if 0 < point && point <= 21 {
        let (whole, frac) = digits.split_at(usize::try_from(point).unwrap_or(0));
        format!("{whole}.{frac}")
    } else if -6 < point && point <= 0 {
        format!("0.{}{digits}", zeros(-point))
    } else {
        let (first, rest) = digits.split_at(1);
        let sign = if point - 1 < 0 { '-' } else { '+' };
        let dot = if rest.is_empty() { "" } else { "." };
        format!("{first}{dot}{rest}e{sign}{}", (point - 1).abs())
    };
    if x < 0.0 { format!("-{body}") } else { body }
}

/// `x`'s digits and power of ten as `format!("{x:e}")` writes them
/// (`d.ddde<p>`: the digits without the point, and p).
fn scientific(text: &str) -> (String, i64) {
    let (mant, power) = text.split_at(text.find('e').unwrap_or(text.len()));
    let power = power.get(1..).and_then(|p| p.parse().ok()).unwrap_or(0);
    (mant.chars().filter(char::is_ascii_digit).collect(), power)
}

/// The shortest digits that read back to `x` (> 0) and their power of ten,
/// ECMAScript's choice among them: the one closest to `x`, and of two as
/// close the even one.  Rust's shortest mode (`{:e}`) gives the closest
/// but breaks that tie upward: 577750129299967.25 is `...967.3` to Rust and
/// `...967.2` to JavaScript (246 of 200 000 random doubles at rung AG.4,
/// each such a tie).  A tie is `x` exactly halfway between two candidates
/// of the shortest length k: its exact expansion is those k digits and a
/// 5.  The k + 1 digit rounding finds a candidate tie cheaply; the exact
/// expansion (a double's has at most 767 significant digits) confirms it.
fn shortest(x: f64) -> (String, i64) {
    let (digits, power) = scientific(&format!("{x:e}"));
    let k = digits.len();
    let (finer, fp) = scientific(&format!("{x:.k$e}"));
    if !finer.ends_with('5') || fp != power {
        return (digits, power);
    }
    let (exact, ep) = scientific(&format!("{x:.767e}"));
    let tie = ep == power
        && exact.get(..=k) == Some(finer.as_str())
        && exact.bytes().skip(k + 1).all(|b| b == b'0');
    if !tie {
        return (digits, power);
    }
    // the two candidates: the exact digits cut to k, and that plus one in
    // its last place (a carry through nines lengthens it, its power one up)
    let down = &exact[..k];
    let even = if down
        .bytes()
        .last()
        .is_some_and(|b| (b - b'0').is_multiple_of(2))
    {
        (down.to_string(), power)
    } else {
        let mut up = down.as_bytes().to_vec();
        let mut i = up.len();
        loop {
            if i == 0 {
                up.insert(0, b'1');
                break;
            }
            i -= 1;
            if up[i] == b'9' {
                up[i] = b'0';
            } else {
                up[i] += 1;
                break;
            }
        }
        let carried = up.len() > k;
        let text = String::from_utf8_lossy(&up)
            .trim_end_matches('0')
            .to_string();
        (text, if carried { power + 1 } else { power })
    };
    // kept only if it reads back to x (an exact tie on a rounding boundary
    // need not)
    let (d, p) = &even;
    let back = format!("{}.{}e{p}", &d[..1], &d[1..]).parse::<f64>();
    if back.is_ok_and(|b| b.to_bits() == x.to_bits()) {
        even
    } else {
        (digits, power)
    }
}

/// The header line's fields: the time in seconds, the frame, the columns.
#[must_use]
pub fn header(columns: &[String]) -> Vec<String> {
    let mut h = vec!["t (s)".to_string(), "frame".to_string()];
    h.extend(columns.iter().cloned());
    h
}

// ---- the command line -------------------------------------------------------------

/// The frames asked: `F..T` (both included, either end open), or `F`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frames {
    /// The first frame (`None`: the run's first).
    pub from: Option<usize>,
    /// The last frame, included (`None`: the run's last).
    pub to: Option<usize>,
}

/// Reads `--frames`' value: `F..T`, `F..`, `..T`, `..` or `F`, each a
/// frame's number as the CSV's `frame` column writes it (from 0), both ends
/// included.
///
/// # Errors
///
/// Anything else, named: a number that is not decimal digits or does not
/// fit, or a first frame after the last.
pub fn parse_frames(s: &str) -> Result<Frames, String> {
    let num = |x: &str| -> Result<Option<usize>, String> {
        if x.is_empty() {
            return Ok(None);
        }
        if !x.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!(
                "--frames {s:?}: {x:?} is not a frame's number (F..T, both included, from 0)"
            ));
        }
        x.parse()
            .map(Some)
            .map_err(|_| format!("--frames {s:?}: {x} is past any frame"))
    };
    let f = match s.split_once("..") {
        Some((a, b)) => Frames {
            from: num(a)?,
            to: num(b)?,
        },
        None if s.is_empty() => {
            return Err("--frames: empty (F..T, F.., ..T or F)".to_string());
        }
        None => {
            let k = num(s)?;
            Frames { from: k, to: k }
        }
    };
    if let (Some(a), Some(b)) = (f.from, f.to)
        && a > b
    {
        return Err(format!(
            "--frames {s:?}: the first frame {a} is after the last {b}"
        ));
    }
    Ok(f)
}

impl Frames {
    /// The frames `first..=last` of a run of `n` frames.
    ///
    /// # Errors
    ///
    /// The run has no frame, or a frame asked is past its last.
    pub fn within(self, n: usize) -> Result<(usize, usize), String> {
        let Some(last) = n.checked_sub(1) else {
            return Err("the run has no frame".to_string());
        };
        let (a, b) = (self.from.unwrap_or(0), self.to.unwrap_or(last));
        if a > last || b > last {
            return Err(format!(
                "--frames {}..{}: the run's frames are 0..{last}",
                self.from.map_or(String::new(), |x| x.to_string()),
                self.to.map_or(String::new(), |x| x.to_string())
            ));
        }
        Ok((a, b))
    }
}

/// `involve export`'s arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    /// The run: an `.isim` or a run folder.
    pub run: String,
    /// The table (`None`: [`DEFAULT_TABLE`]).
    pub table: Option<String>,
    /// The columns, in their order (`None`: every column of the table).
    pub columns: Option<Vec<String>>,
    /// The frames (`None`: every frame).
    pub frames: Option<Frames>,
    /// The file to write, `-` for standard output.
    pub out: String,
}

/// Reads `involve export`'s arguments.
///
/// # Errors
///
/// An unknown option, a value missing, a flag given twice, a column's name
/// empty, `--frames` not a range ([`parse_frames`]), no run or a second,
/// no `-o`: each named.
pub fn parse_args(args: &[String]) -> Result<Args, String> {
    let (mut run, mut table, mut columns, mut frames, mut out) = (None, None, None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |slot_given: bool| -> Result<&String, String> {
            if slot_given {
                return Err(format!("{a} given twice"));
            }
            it.next().ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "-o" | "--out" => out = Some(value(out.is_some())?.clone()),
            "--table" => {
                let v = value(table.is_some())?;
                if v.is_empty() {
                    return Err("--table: empty".to_string());
                }
                table = Some(v.clone());
            }
            "--columns" => {
                let v = value(columns.is_some())?;
                let names: Vec<String> = v.split(',').map(str::to_string).collect();
                if names.iter().any(String::is_empty) {
                    return Err(format!(
                        "--columns {v:?}: an empty name (names separated by commas)"
                    ));
                }
                columns = Some(names);
            }
            "--frames" => frames = Some(parse_frames(value(frames.is_some())?)?),
            s if s.starts_with('-') && s != "-" => return Err(format!("unknown option {s:?}")),
            s if run.is_some() => return Err(format!("one run, got a second: {s:?}")),
            s => run = Some(s.to_string()),
        }
    }
    let Some(run) = run else {
        return Err("a run (an .isim or a run folder) and -o FILE".to_string());
    };
    let Some(out) = out else {
        return Err("-o FILE (or -o - for standard output)".to_string());
    };
    Ok(Args {
        run,
        table,
        columns,
        frames,
        out,
    })
}

/// The members of the run's npz files that are not tables of the claims
/// notation but are arrays of codes, not quantities: refused by name.
fn not_numbers(run: &Run, table: &str) -> Option<String> {
    for member in ["trajectory.npz", "tendon.npz"] {
        let Ok((mut z, _)) = run.npz(member) else {
            continue;
        };
        if !z.has(table) {
            continue;
        }
        let Ok((dtype, _)) = z.header(table) else {
            continue;
        };
        if !matches!(dtype, Dtype::F8 | Dtype::F4) {
            return Some(format!(
                "{table} is {member}'s {} array, codes or text, not numbers: export writes \
                 tables of numbers",
                dtype.name()
            ));
        }
    }
    None
}

/// What `export` writes: the header and the rows, as text, CRLF ends.
///
/// # Errors
///
/// As [`Outputs::series`]; the table's frames are not the run's.
pub fn table_csv(
    out: &Outputs,
    table: &str,
    columns: &[String],
    (first, last): (usize, usize),
    w: &mut dyn Write,
) -> Result<(), Failure> {
    let series: Vec<Vec<f64>> = columns
        .iter()
        .map(|c| out.series(table, c))
        .collect::<Result<_, _>>()
        .map_err(Failure::data)?;
    if series.iter().any(|s| s.len() != out.t.len()) {
        return Err(Failure::data(format!(
            "{table} does not have a row each of the run's {} frames",
            out.t.len()
        )));
    }
    let io = |e: std::io::Error| Failure::io(e.to_string());
    let line: Vec<String> = header(columns).iter().map(|h| csv_field(h)).collect();
    write!(w, "{}\r\n", line.join(",")).map_err(io)?;
    let mut row = String::new();
    for k in first..=last {
        row.clear();
        row.push_str(&csv_number(out.t[k]));
        row.push(',');
        row.push_str(&k.to_string());
        for s in &series {
            row.push(',');
            row.push_str(&csv_number(s[k]));
        }
        row.push_str("\r\n");
        w.write_all(row.as_bytes()).map_err(io)?;
    }
    Ok(())
}

/// The export: the run read, the table and columns resolved, the frames
/// and the cells checked, the text written to `-o`'s file or `stdout`.
fn export(args: &Args, stdout: &mut dyn Write) -> Result<String, Failure> {
    let run = Run::open(Path::new(&args.run))?;
    let table = args.table.as_deref().unwrap_or(DEFAULT_TABLE);
    let outputs = Outputs::read(&run, Some(table))?;
    if !outputs.columns.contains_key(table) {
        if let Some(m) = not_numbers(&run, table) {
            return Err(usage(format!("{}: {m}", args.run)));
        }
        return Err(usage(format!(
            "{}: no table {table:?}; the tables: {}",
            args.run,
            outputs.tables().join(", ")
        )));
    }
    let columns = match &args.columns {
        Some(c) => {
            for name in c {
                outputs
                    .column(table, name)
                    .map_err(|m| usage(format!("{}: {m}", args.run)))?;
            }
            c.clone()
        }
        None => outputs.columns[table].clone(),
    };
    let frames = args
        .frames
        .unwrap_or(Frames {
            from: None,
            to: None,
        })
        .within(outputs.t.len())
        .map_err(|m| usage(format!("{}: {m}", args.run)))?;
    let rows = frames.1 - frames.0 + 1;
    let cells = (rows as u64).saturating_mul(columns.len() as u64 + 2);
    if cells > CELLS_MAX {
        return Err(usage(format!(
            "{}: {rows} rows x {} columns is {cells} cells, over the {CELLS_MAX} an export \
             writes (involve limits: export.cells_most); --columns or --frames narrow it",
            args.run,
            columns.len() + 2
        )));
    }
    if args.out == "-" {
        table_csv(&outputs, table, &columns, frames, stdout)?;
    } else {
        let path = Path::new(&args.out);
        let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(usage(format!("-o {}: not a file name", args.out)));
        };
        let mut batch = involve_atomic::Batch::new(dir);
        let mut failed = None;
        batch
            .write_with(&name.to_string_lossy(), |w| {
                table_csv(&outputs, table, &columns, frames, w).map_err(|f| {
                    let e = std::io::Error::other(f.message.clone());
                    failed = Some(f);
                    e
                })
            })
            .map_err(|e| failed.take().unwrap_or_else(|| Failure::io(e.to_string())))?;
        batch.commit().map_err(|e| Failure::io(e.to_string()))?;
    }
    Ok(format!(
        "{rows} rows ({}..{}), {} columns of {table} -> {}",
        frames.0,
        frames.1,
        columns.len() + 2,
        if args.out == "-" { "stdout" } else { &args.out }
    ))
}

/// `involve export` (rung AG.4).
pub fn export_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let a = match parse_args(args) {
        Ok(a) => a,
        Err(m) => {
            let _ = writeln!(
                err,
                "involve export: {m}\nusage: involve export RUN [--table NAME] [--columns a,b] \
                 [--frames F..T] -o FILE|-"
            );
            return EXIT_USAGE;
        }
    };
    match export(&a, out) {
        Ok(said) => {
            let _ = writeln!(err, "{said}");
            0
        }
        Err(f) => {
            let _ = writeln!(err, "involve export: {}", f.message);
            debug_assert!([EXIT_USAGE, EXIT_DATA, EXIT_IO].contains(&f.status));
            f.status
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|x| (*x).to_string()).collect()
    }

    /// ECMAScript's `Number::toString`, case by case: the exponent's edges
    /// (1e21 the first with one, 1e-7 too, 1e-6 the last without), -0, and
    /// the empty cell for a value not finite (rung AG.4's pass line).
    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        let cases: [(f64, &str); 20] = [
            (1e21, "1e+21"),
            (1e-7, "1e-7"),
            (1e-6, "0.000001"),
            (-0.0, "0"),
            (0.0, "0"),
            (f64::NAN, ""),
            (f64::INFINITY, ""),
            (f64::NEG_INFINITY, ""),
            (1e20, "100000000000000000000"),
            (123_456_789_012_345_680_000.0, "123456789012345680000"),
            (1.5e21, "1.5e+21"),
            (-2.5e-7, "-2.5e-7"),
            (0.1, "0.1"),
            (0.1 + 0.2, "0.30000000000000004"),
            (-1.25, "-1.25"),
            (5e-324, "5e-324"),
            (f64::MAX, "1.7976931348623157e+308"),
            (0.000_123, "0.000123"),
            // a tie between two shortest candidates, broken to the even
            // digit as JavaScript breaks it (Rust's own `{:e}` says .3)
            // (the doubles 577750129299967.25 and 932690656965131.25, by
            // their bits: a literal with the .25 is more than an f64 holds
            // in clippy's count)
            (f64::from_bits(0x4300_6baf_79ce_8ffa), "577750129299967.2"),
            (f64::from_bits(0x430a_8237_ba59_905a), "932690656965131.2"),
        ];
        for (x, want) in cases {
            assert_eq!(csv_number(x), want, "{x:e}");
        }
    }

    #[test]
    fn a_field_is_quoted_as_rfc_4180_has_it() {
        assert_eq!(csv_field("Weight.x"), "Weight.x");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field("two\nlines"), "\"two\nlines\"");
    }

    #[test]
    fn a_frame_range_is_read_or_refused_by_name() {
        let f = |a, b| Frames { from: a, to: b };
        assert_eq!(parse_frames("2..5"), Ok(f(Some(2), Some(5))));
        assert_eq!(parse_frames("2.."), Ok(f(Some(2), None)));
        assert_eq!(parse_frames("..5"), Ok(f(None, Some(5))));
        assert_eq!(parse_frames(".."), Ok(f(None, None)));
        assert_eq!(parse_frames("7"), Ok(f(Some(7), Some(7))));
        for bad in [
            "",
            "a..b",
            "-1..2",
            "5..3",
            "1...2",
            "99999999999999999999999",
        ] {
            let e = parse_frames(bad).unwrap_err();
            assert!(e.starts_with("--frames"), "{bad:?}: {e}");
        }
        assert_eq!(f(Some(2), None).within(10), Ok((2, 9)));
        assert_eq!(f(None, None).within(1), Ok((0, 0)));
        assert_eq!(
            f(Some(3), Some(10)).within(10).unwrap_err(),
            "--frames 3..10: the run's frames are 0..9"
        );
        assert_eq!(f(None, None).within(0).unwrap_err(), "the run has no frame");
    }

    #[test]
    fn the_arguments_are_read_or_refused_by_name() {
        let a = parse_args(&s(&[
            "x.isim",
            "--table",
            "X",
            "--columns",
            "Car.x,Car.z",
            "--frames",
            "0..3",
            "-o",
            "-",
        ]))
        .unwrap();
        assert_eq!(a.run, "x.isim");
        assert_eq!(a.table.as_deref(), Some("X"));
        assert_eq!(a.columns, Some(s(&["Car.x", "Car.z"])));
        assert_eq!(a.out, "-");
        for (bad, says) in [
            (&["x.isim"][..], "-o FILE"),
            (&["-o", "a.csv"][..], "a run"),
            (&["x", "y", "-o", "a"][..], "a second"),
            (&["x", "--table"][..], "needs a value"),
            (
                &["x", "--table", "q", "--table", "v", "-o", "a"][..],
                "twice",
            ),
            (&["x", "--columns", "a,,b", "-o", "a"][..], "empty name"),
            (&["x", "--bogus", "-o", "a"][..], "unknown option"),
        ] {
            let e = parse_args(&s(bad)).unwrap_err();
            assert!(e.contains(says), "{bad:?}: {e}");
        }
    }

    /// The cap is the viewer's: the numbers its display fields hold.
    #[test]
    fn the_cell_cap_is_the_viewers_display_budget_in_float32() {
        assert_eq!(
            CELLS_MAX * 4,
            involve_viewer::config::VIEW_FIELDS_MAX,
            "export.cells_most is VIEW_FIELDS_MAX / size_of::<f32>()"
        );
    }

    /// A table read back: `t`, `frame`, the columns, the frames asked.
    #[test]
    fn a_table_is_written_with_its_header_and_a_row_a_frame() {
        let mut o = Outputs {
            t: vec![0.0, 0.01, 0.02],
            ..Outputs::default()
        };
        o.insert(
            "X",
            (vec![3, 2], vec![1.0, -0.0, 1e21, 1e-7, f64::NAN, 2.5]),
            s(&["A,1", "B"]),
        );
        let mut w = Vec::new();
        table_csv(&o, "X", &s(&["B", "A,1"]), (1, 2), &mut w).unwrap();
        assert_eq!(
            String::from_utf8(w).unwrap(),
            "t (s),frame,B,\"A,1\"\r\n0.01,1,1e-7,1e+21\r\n0.02,2,2.5,\r\n"
        );
    }
}
