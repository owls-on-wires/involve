//! The scale ladder's scenes (rung AL.3, 1.26.0's item 1): four families of
//! synthetic tendon scenes, each a pure function of a size N, so the cost of
//! a step and the bytes of a run can be measured at growing N and fitted to
//! a power of it (`crates/involve/tests/scale.rs` holds the scenes valid and
//! the fit's arithmetic; the record tables the counts).
//!
//! Each family grows one quantity and holds everything per element the same
//! at every N (a pendulum's mass, a cord's stiffness, a pin's load per unit
//! weight; the drum's inertia grows with its cords), so the motion of one
//! element does not change with N and only the solver's work does:
//!
//! - [`Family::Chain`] (the owner's ruling Q5 (a) of 1.26.0's plan): N
//!   pendulums hinged to the frame, [`PITCH`] apart, linked in series by
//!   N - 1 cords, the first released at [`RELEASE`] rad.  At N = 16 it is
//!   `tests/golden/budget_cord_chain`, the cord-chain class's budget scene,
//!   exactly (a test holds the two read scenes equal).  Laid in rows of
//!   [`ROW`], each row back the way the last came, so the extent grows as N
//!   over `ROW` and no length bound is met before memory.
//! - [`Family::Drum`]: one hinged drum, N cords each wrapped over it between
//!   two weights on vertical slides, the right [`IMBALANCE`] times the left,
//!   the cord gripping the drum (`mu` [`GRIP`], the capstan's `e^(mu pi)`
//!   far above the ratio).  The cords are spread over the drum's fixed
//!   length [`SPREAD`] (at large N they lie on each other: nothing checks a
//!   cord against a cord), so no length grows with N.
//! - [`Family::Contacts`]: N pins on vertical slides seated on one face of
//!   the frame, each lifted by a load that rises at its own rate, so the
//!   pins lift off one by one between a third and two thirds of
//!   [`LIFT_RAMP`] (scenegen's `Lift`, N times on one face).  Each contact
//!   is its own body pair, so none is a coplanar patch's member (a patch is
//!   contacts on one pair, rung AI.8).
//! - [`Family::Mesh`]: one hinged drum whose mesh is meshgen's
//!   [`Shape::Prism`] of N / 4 sides (two fans of `s` facets and `s` quads:
//!   4 s facets), its axis along y, one `cylinder` guide on it and one cord
//!   wrapped over it between two weights.  The scene's `mesh_deflection` is
//!   the polygon's sagitta, `r (1 - cos(pi / s))`, floored at
//!   [`DEFLECTION_FLOOR`], which every measured size is under: the start
//!   checks' cost grows as the deflection falls (AL.3 measured 16384
//!   facets' `involve check` at 1.94 s and 382 MB at 9.5e-9 m, 0.08 s and
//!   27 MB at 1e-6 m), so a deflection that fell with N would be measured
//!   in place of the facets.
//!
//! [`serial_chain`] is the one fixed case of a chain of `parent`s (Q5 (a)):
//! a body `depth` joints from the world, the reader's `CHAIN` bound.
//!
//! A scene is written as `scene/scene.json`, its mesh (the mesh family's)
//! as `meshes/drum.stl`, the scene naming it `../meshes/drum.stl`: the
//! layout `tools/profile.sh --duration` copies a scene in.

use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::meshgen::{Pose, Shape, U32, generate};

// the floor above a vertex's f32 rounding (DEFLECTION_FLOOR's doc)
const _: () = assert!(DEFLECTION_FLOOR > 100.0 * U32 * DRUM_RADIUS);

/// The chain's pendulums' spacing and arm (m): the budget scene's.
pub const PITCH: f64 = 0.1;
/// The first pendulum's release (rad): its centre of mass this far round
/// from below its pivot (the budget scene's).
pub const RELEASE: f64 = 0.3;
/// The chain's pendulums a row: at N <= `ROW` one straight line, as the
/// budget scene's sixteen are.
pub const ROW: usize = 100;
/// The length of drum the cords are spread over, and of the contacts'
/// face the pins stand on (m).
pub const SPREAD: f64 = 0.4;
/// The drum's radius, the mesh family's prism's circumradius (m).
pub const DRUM_RADIUS: f64 = 0.02;
/// The heavier weight of a cord over the drum over the lighter.
pub const IMBALANCE: f64 = 1.2;
/// The friction between a cord and the drum: `e^(GRIP pi)`, about 4.8,
/// is far above [`IMBALANCE`], so every cord grips and the drum turns.
pub const GRIP: f64 = 0.5;
/// A weight's mass, a pin's (kg).
pub const WEIGHT: f64 = 0.1;
/// The drum's inertia a cord (kg m^2): the drum of N cords has N times it,
/// so its angular acceleration is the same at every N.
pub const DRUM_INERTIA: f64 = 1e-5;
/// The time over which a pin's load rises from 0 to its peak (s): pin `k`
/// of N lifts off at `LIFT_RAMP (1 + (k + 1/2) / N) / 3`, between a third
/// and two thirds of it.  Fixed in time, so a run of any duration sees the
/// same loads.
pub const LIFT_RAMP: f64 = 0.03;
/// The least `mesh_deflection` the mesh family gives (m), a CAD export's
/// fine setting: the sagitta of a prism of `pi sqrt(r / (2 floor))` sides
/// (315 at 1e-6 m and [`DRUM_RADIUS`]), so every size of
/// [`Family::sizes`] (1024 sides and more) is written at the floor and the
/// facets alone grow.  Far above the f32 rounding of a vertex (`U32 r`,
/// 1.2e-9 m), which the floor must stay above.
pub const DEFLECTION_FLOOR: f64 = 1e-6;
/// Gravity's size (m/s^2), along -z in every scene.
pub const GRAVITY: f64 = 9.81;
/// The two durations a size is run to (s): `T0`, one output frame (the
/// start's cost and one frame of steps), and `T`, the run.  The steps'
/// cost is the difference of the two runs' instructions over the
/// difference of their steps, free of the start (the record's rule D-1).
pub const DURATIONS: [f64; 2] = [0.01, 0.03];
/// The output rate of every family's scene (Hz): one frame at `T0`.
pub const OUTPUT_RATE: f64 = 100.0;

/// A family of the scale ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// N pendulums linked in series by N - 1 cords (Q5 (a)).
    Chain,
    /// N cords over one drum.
    Drum,
    /// N contacts on one face.
    Contacts,
    /// A mesh of N facets under one guide.
    Mesh,
}

/// Every family, in the record's order.
pub const FAMILIES: [Family; 4] = [Family::Chain, Family::Drum, Family::Contacts, Family::Mesh];

/// What a family's generator wrote: the scene's text, and its meshes'
/// files (a name under `meshes/` and the STL's bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    /// The scene's JSON text.
    pub json: String,
    /// Each mesh: its file's name under `meshes/` and its bytes.
    pub meshes: Vec<(String, Vec<u8>)>,
}

impl Written {
    /// Writes the scene as `dir/scene/scene.json` and each mesh as
    /// `dir/meshes/<name>`, and returns the scene's path.
    ///
    /// # Errors
    ///
    /// A folder or a file that cannot be written, named.
    pub fn write(&self, dir: &Path) -> Result<PathBuf, String> {
        let scene_dir = dir.join("scene");
        let mesh_dir = dir.join("meshes");
        for d in [&scene_dir, &mesh_dir] {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        for (name, bytes) in &self.meshes {
            let p = mesh_dir.join(name);
            std::fs::write(&p, bytes).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        let p = scene_dir.join("scene.json");
        std::fs::write(&p, &self.json).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(p)
    }
}

/// A number as JSON: Rust's shortest round-trip form of `x` rounded to 12
/// decimals (the budget scene's numbers, `0.029552020666`; a sum of
/// pitches, `0.30000000000000004`, written `0.3`).
fn n(x: f64) -> String {
    let r = (x * 1e12).round() / 1e12;
    // -0 is written 0
    format!("{:?}", if r == 0.0 { 0.0 } else { r })
}

/// A point or a vector as JSON.
fn v(a: [f64; 3]) -> String {
    format!("[{}, {}, {}]", n(a[0]), n(a[1]), n(a[2]))
}

/// A diagonal inertia (kg m^2) as JSON.
fn inertia(i: f64) -> String {
    format!("[[{0}, 0, 0], [0, {0}, 0], [0, 0, {0}]]", n(i))
}

/// A count as f64 (exact for every count a scene can hold).
fn f(k: usize) -> f64 {
    f64::from(u32::try_from(k).unwrap_or(u32::MAX))
}

/// A list of JSON objects, one a line.
fn list(xs: &[String]) -> String {
    format!("[\n    {}\n  ]", xs.join(",\n    "))
}

/// The parts of a scene a family fills, written as the scene format's
/// version 19 (rung AN.6: the input commands refuse the earlier versions).
#[derive(Default)]
struct Parts {
    deflection: Option<f64>,
    friction: Vec<String>,
    bodies: Vec<String>,
    loads: Vec<String>,
    contacts: Vec<String>,
    cables: Vec<String>,
}

impl Parts {
    /// The scene's text, run to `duration`: version 19's layout, the cords,
    /// loads and contacts at the top level (rung AN.6).
    fn json(&self, duration: f64) -> String {
        let mut s = String::from("{\n  \"involve_scene\": 19,\n");
        if let Some(d) = self.deflection {
            let _ = writeln!(s, "  \"mesh_deflection\": {},", n(d));
        }
        if !self.friction.is_empty() {
            let _ = writeln!(s, "  \"friction\": [{}],", self.friction.join(", "));
        }
        let _ = writeln!(s, "  \"bodies\": {},", list(&self.bodies));
        let _ = writeln!(s, "  \"cords\": {},", list(&self.cables));
        if !self.loads.is_empty() {
            let _ = writeln!(s, "  \"loads\": {},", list(&self.loads));
        }
        if !self.contacts.is_empty() {
            let _ = writeln!(s, "  \"contacts\": {},", list(&self.contacts));
        }
        let _ = writeln!(
            s,
            "  \"scenario\": {{\"gravity\": [0, 0, {}], \"duration\": {}, \"output_rate\": {}}}\n}}",
            n(-GRAVITY),
            n(duration),
            n(OUTPUT_RATE)
        );
        s
    }
}

impl Family {
    /// The family's name, as the record and the test print it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Chain => "chain",
            Self::Drum => "drum",
            Self::Contacts => "contacts",
            Self::Mesh => "mesh",
        }
    }

    /// The family by its name.
    #[must_use]
    pub fn by_name(name: &str) -> Option<Self> {
        FAMILIES.into_iter().find(|f| f.name() == name)
    }

    /// The four sizes the record measures (the notes' rule D2): a
    /// geometric series of ratio 2 whose largest runs to `DURATIONS[1]`
    /// in about 30 s natively, so under callgrind in about half an hour
    /// (measured at 1.25.0's source: drum 64 to 256 went from 4.7 s to
    /// 257 s for 1000 steps, chain 256 to 1024 from 7.6 s to 844 s; the
    /// record's table); the mesh's facets ratio 4 to 262144 (524288 took
    /// 54 s and 3 GB of RSS natively, its start checks most of it).
    #[must_use]
    pub const fn sizes(self) -> [usize; 4] {
        match self {
            Self::Chain => [64, 128, 256, 512],
            Self::Drum => [16, 32, 64, 128],
            Self::Contacts => [32, 64, 128, 256],
            Self::Mesh => [4096, 16384, 65536, 262_144],
        }
    }

    /// The scene's moving and fixed bodies at size `n` (the per-body
    /// bytes' divisor).
    #[must_use]
    pub const fn bodies(self, n: usize) -> usize {
        match self {
            // the frame and the pendulums, or the pins
            Self::Chain | Self::Contacts => n + 1,
            // the frame, the drum, two weights a cord
            Self::Drum => 2 * n + 2,
            // the frame, the drum, two weights
            Self::Mesh => 4,
        }
    }

    /// The least size the family's scene is made at.
    #[must_use]
    pub const fn least(self) -> usize {
        match self {
            Self::Chain => 2,
            Self::Drum | Self::Contacts => 1,
            // a prism of 3 sides
            Self::Mesh => 12,
        }
    }

    /// The family's scene at size `n`, run to `duration` (s), with its
    /// meshes.
    ///
    /// # Errors
    ///
    /// A size under [`Self::least`], or a mesh's not a multiple of 4.
    pub fn scene(self, n: usize, duration: f64) -> Result<Written, String> {
        self.make(n, duration, true)
    }

    /// The family's scene's text alone at size `n` (its meshes not made:
    /// the reader's bounds read the text, and a mesh of `faces_most`
    /// facets is half a gigabyte).
    ///
    /// # Errors
    ///
    /// As [`Self::scene`].
    pub fn text(self, n: usize, duration: f64) -> Result<String, String> {
        Ok(self.make(n, duration, false)?.json)
    }

    /// The scene, its meshes made when `meshes`.
    fn make(self, n: usize, duration: f64, meshes: bool) -> Result<Written, String> {
        if n < self.least() {
            return Err(format!(
                "a {} of {n}: the least is {}",
                self.name(),
                self.least()
            ));
        }
        match self {
            Self::Chain => Ok(chain(n, duration)),
            Self::Drum => Ok(drum(n, duration)),
            Self::Contacts => contacts(n, duration, meshes),
            Self::Mesh => mesh(n, duration, meshes),
        }
    }
}

/// Where pendulum `k` (from 0) of the chain hangs: along x in rows of
/// [`ROW`], each row back the way the last came, the rows [`PITCH`] apart
/// along y.
fn chain_place(k: usize) -> [f64; 3] {
    let (row, col) = (k / ROW, k % ROW);
    let col = if row % 2 == 0 { col } else { ROW - 1 - col };
    [PITCH * f(col), PITCH * f(row), 0.0]
}

/// N pendulums linked in series by N - 1 cords.
fn chain(count: usize, duration: f64) -> Written {
    let mut p = Parts::default();
    p.bodies
        .push(r#"{"name": "Frame", "kind": "fixed"}"#.to_string());
    for k in 0..count {
        let com = if k == 0 {
            [PITCH * RELEASE.sin(), 0.0, -PITCH * RELEASE.cos()]
        } else {
            [0.0, 0.0, -PITCH]
        };
        p.bodies.push(format!(
            r#"{{"name": "Bob{}", "kind": "hinge", "position": {}, "axis": [0, 1, 0], "mass": {}, "com": {}, "inertia": {}}}"#,
            k + 1,
            v(chain_place(k)),
            n(WEIGHT),
            v(com),
            inertia(1e-6)
        ));
    }
    for k in 1..count {
        p.cables.push(format!(
            r#"{{"name": "link{k}", "EA": 2000, "diameter": 0.001, "damping": 0.002, "nodes": [{{"type": "end", "body": "Bob{k}", "point": [0, 0, {lo}]}}, {{"type": "end", "body": "Bob{}", "point": [0, 0, {lo}]}}]}}"#,
            k + 1,
            lo = n(-PITCH)
        ));
    }
    Written {
        json: p.json(duration),
        meshes: Vec::new(),
    }
}

/// Where cord `k` of N lies along the drum (m): spread evenly over
/// [`SPREAD`] about its middle.
fn spread(k: usize, count: usize) -> f64 {
    SPREAD * ((f(k) + 0.5) / f(count) - 0.5)
}

/// The weights of a cord over the drum at `y`: the light one at -x and
/// the heavy at +x, under the drum's sides, and the cord from the light
/// one over the top (a wrap turns positively about +y from -x to +x).
fn hang(p: &mut Parts, tag: &str, y: f64, radius: f64) {
    let drop = 0.15;
    for (side, x, mass) in [
        ("Light", -radius, WEIGHT),
        ("Heavy", radius, WEIGHT * IMBALANCE),
    ] {
        p.bodies.push(format!(
            r#"{{"name": "{side}{tag}", "kind": "slide", "position": {}, "axis": [0, 0, 1], "mass": {}}}"#,
            v([x, y, -drop]),
            n(mass)
        ));
    }
    p.cables.push(format!(
        r#"{{"name": "cord{tag}", "EA": 2000, "diameter": 0.001, "material": "cord", "damping": 0.002, "nodes": [{{"type": "end", "body": "Light{tag}", "point": [0, 0, 0]}}, {{"type": "wrap", "body": "Drum", "point": {}, "axis": [0, 1, 0], "radius": {}}}, {{"type": "end", "body": "Heavy{tag}", "point": [0, 0, 0]}}]}}"#,
        v([0.0, y, 0.0]),
        n(radius)
    ));
}

/// N cords over one drum.
fn drum(count: usize, duration: f64) -> Written {
    let mut p = Parts::default();
    p.friction.push(format!(r#"["cord", "drum", {}]"#, n(GRIP)));
    p.bodies
        .push(r#"{"name": "Frame", "kind": "fixed"}"#.to_string());
    p.bodies.push(format!(
        r#"{{"name": "Drum", "kind": "hinge", "material": "drum", "axis": [0, 1, 0], "mass": 1, "inertia": {}}}"#,
        inertia(DRUM_INERTIA * f(count))
    ));
    for k in 0..count {
        hang(&mut p, &(k + 1).to_string(), spread(k, count), DRUM_RADIUS);
    }
    Written {
        json: p.json(duration),
        meshes: Vec::new(),
    }
}

/// A box from `corner` to `corner + size` as an STL (meshgen's
/// [`Shape::Block`], moved).
fn block(corner: [f64; 3], size: [f64; 3]) -> Result<Vec<u8>, String> {
    let pose = Pose {
        position: corner,
        quaternion: [0.0, 0.0, 0.0, 1.0],
    };
    Ok(generate(&Shape::Block { size }, &pose)?.stl())
}

/// N pins seated on one face of the frame, each lifted in turn.  The
/// frame's face is the top of a block (`meshes/floor.stl`) and each pin's
/// tip the bottom of one (`meshes/pin.stl`, one file every pin names), so
/// the start checks hold every guide to its mesh.
fn contacts(count: usize, duration: f64, meshes: bool) -> Result<Written, String> {
    let mut p = Parts {
        // no mesh: the ladder's own value for guides without one
        // (scenegen's, contact_border_drop's)
        deflection: Some(1e-5),
        ..Parts::default()
    };
    let half = SPREAD / 2.0 + 0.01;
    p.bodies.push(format!(
        r#"{{"name": "Frame", "kind": "fixed", "mesh": "../meshes/floor.stl", "guides": [{{"kind": "face", "name": "floor", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": {}, "v1": {}}}]}}"#,
        n(-half),
        n(half)
    ));
    // a stand-in cord between the frame and itself, beside the pins: every
    // tendon scene had a cord before rung AN.4, and the measurements and
    // budgets of this family were taken with it, so it stays
    p.cables.push(format!(
        r#"{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05, "nodes": [{{"type": "end", "body": "Frame", "point": {}}}, {{"type": "end", "body": "Frame", "point": {}}}]}}"#,
        v([0.1, -0.1, 0.1]),
        v([0.1, 0.1, 0.1])
    ));
    let weight = WEIGHT * GRAVITY;
    for k in 0..count {
        let pin = format!("Pin{}", k + 1);
        p.bodies.push(format!(
            r#"{{"name": "{pin}", "kind": "slide", "mesh": "../meshes/pin.stl", "position": {}, "axis": [0, 0, 1], "mass": {}, "guides": [{{"kind": "face", "name": "tip", "point": [0, 0, 0], "normal": [0, 0, -1], "u": [1, 0, 0], "u0": -0.001, "u1": 0.001, "v0": -0.001, "v1": 0.001}}]}}"#,
            v([0.0, spread(k, count), 0.0]),
            n(WEIGHT)
        ));
        // the load passes the weight at LIFT_RAMP (1 + (k + 1/2) / N) / 3
        let lift = LIFT_RAMP * (1.0 + (f(k) + 0.5) / f(count)) / 3.0;
        p.loads.push(format!(
            r#"{{"body": "{pin}", "force": [[0, 0, 0, 0], [{}, 0, 0, {}]]}}"#,
            n(LIFT_RAMP),
            n(weight * LIFT_RAMP / lift)
        ));
        p.contacts.push(format!(
            r#"{{"name": "seat{}", "body_a": "{pin}", "guide_a": "tip", "body_b": "Frame", "guide_b": "floor", "mu": 0.3}}"#,
            k + 1
        ));
    }
    // the pin's block a 1 cm square, 5 cm tall: 0.1 kg in 5e-6 m^3, a
    // steel pin's density, which the design check's plausible range holds
    let (side, tall, depth) = (0.005, 0.05, 0.01);
    let files = if meshes {
        vec![
            (
                "floor.stl".to_string(),
                block([-0.01, -half, -depth], [0.02, 2.0 * half, depth])?,
            ),
            (
                "pin.stl".to_string(),
                block([-side, -side, 0.0], [2.0 * side, 2.0 * side, tall])?,
            ),
        ]
    } else {
        Vec::new()
    };
    Ok(Written {
        json: p.json(duration),
        meshes: files,
    })
}

/// The mesh family's drum's length along y (m).
const BARREL: f64 = 0.03;

/// A drum whose mesh has N facets, under one guide, one cord over it.
fn mesh(facets: usize, duration: f64, meshes: bool) -> Result<Written, String> {
    if !facets.is_multiple_of(4) {
        return Err(format!(
            "a mesh of {facets} facets: a prism's are 4 a side, so a multiple of 4"
        ));
    }
    let sides = u32::try_from(facets / 4).map_err(|_| format!("{facets} facets"))?;
    // the prism about z from 0 to BARREL, turned so z is y (-90 deg about x:
    // (x, y, z) -> (x, z, -y)) and centred
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let pose = Pose {
        position: [0.0, -BARREL / 2.0, 0.0],
        quaternion: [-half, 0.0, 0.0, half],
    };
    let files = if meshes {
        let m = generate(
            &Shape::Prism {
                sides,
                radius: DRUM_RADIUS,
                height: BARREL,
            },
            &pose,
        )?;
        vec![("drum.stl".to_string(), m.stl())]
    } else {
        Vec::new()
    };
    let sagitta = DRUM_RADIUS * (1.0 - (PI / f64::from(sides)).cos());
    let mut p = Parts {
        deflection: Some(sagitta.max(DEFLECTION_FLOOR)),
        ..Parts::default()
    };
    p.friction.push(format!(r#"["cord", "drum", {}]"#, n(GRIP)));
    p.bodies
        .push(r#"{"name": "Frame", "kind": "fixed"}"#.to_string());
    p.bodies.push(format!(
        r#"{{"name": "Drum", "kind": "hinge", "mesh": "../meshes/drum.stl", "material": "drum", "axis": [0, 1, 0], "mass": 0.3, "inertia": {}, "guides": [{{"kind": "cylinder", "name": "barrel", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": {}, "z0": {}, "z1": {}}}]}}"#,
        inertia(DRUM_INERTIA),
        n(DRUM_RADIUS),
        n(-BARREL / 2.0),
        n(BARREL / 2.0)
    ));
    // the cord's centre on the barrel's surface: its radius out
    hang(&mut p, "", 0.0, DRUM_RADIUS + 0.0005);
    Ok(Written {
        json: p.json(duration),
        meshes: files,
    })
}

/// A serial chain whose last body has `depth` parents above it (the
/// reader's `CHAIN` counts a body's parents): `depth + 1` hinged links,
/// each the `parent` of the next, the first on the world.  With a stand-in
/// cord between two points of the frame (every tendon scene had a cord
/// before rung AN.4; kept, so the measurements taken with it stand).
/// Written as version 19, as every family is (rung AN.6).
#[must_use]
pub fn serial_chain(depth: usize, duration: f64) -> String {
    let mut p = Parts::default();
    p.bodies
        .push(r#"{"name": "Frame", "kind": "fixed"}"#.to_string());
    for k in 0..=depth {
        let parent = if k == 0 {
            String::new()
        } else {
            format!(r#", "parent": "Link{k}""#)
        };
        let com = if k == 0 {
            [PITCH * RELEASE.sin(), 0.0, -PITCH * RELEASE.cos()]
        } else {
            [0.0, 0.0, -PITCH]
        };
        p.bodies.push(format!(
            r#"{{"name": "Link{}", "kind": "hinge"{parent}, "position": {}, "axis": [0, 1, 0], "mass": {}, "com": {}, "inertia": {}}}"#,
            k + 1,
            v([0.0, 0.0, -PITCH * f(k)]),
            n(WEIGHT),
            v(com),
            inertia(1e-6)
        ));
    }
    p.cables.push(format!(
        r#"{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05, "nodes": [{{"type": "end", "body": "Frame", "point": {}}}, {{"type": "end", "body": "Frame", "point": {}}}]}}"#,
        v([0.5, -0.1, 0.1]),
        v([0.5, 0.1, 0.1])
    ));
    p.json(duration)
}

/// A power law fitted to a family's points: `y = a N^b`, by least squares
/// on `ln y` against `ln N` (trend-prof's fit), and the RMS of the log
/// residuals (`ln y - ln (a N^b)`, a relative error).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    /// The coefficient a.
    pub a: f64,
    /// The exponent b.
    pub b: f64,
    /// The RMS of the log residuals.
    pub residual: f64,
}

impl Law {
    /// The least-squares law through `points` (N, y), every N and y > 0.
    ///
    /// # Errors
    ///
    /// Fewer than two points, a point not positive, or every N the same.
    pub fn fit(points: &[(f64, f64)]) -> Result<Self, String> {
        if points.len() < 2 {
            return Err(format!("{} points: a law needs two", points.len()));
        }
        if let Some(p) = points
            .iter()
            .find(|(x, y)| !(*x > 0.0 && *y > 0.0 && x.is_finite() && y.is_finite()))
        {
            return Err(format!("the point {p:?} is not positive and finite"));
        }
        let k = f(points.len());
        let (sx, sy) = points
            .iter()
            .fold((0.0, 0.0), |(sx, sy), (x, y)| (sx + x.ln(), sy + y.ln()));
        let (mx, my) = (sx / k, sy / k);
        let (sxx, sxy) = points.iter().fold((0.0, 0.0), |(sxx, sxy), (x, y)| {
            let (dx, dy) = (x.ln() - mx, y.ln() - my);
            (dx.mul_add(dx, sxx), dx.mul_add(dy, sxy))
        });
        if sxx <= 0.0 {
            return Err("every N the same: no exponent".to_string());
        }
        let b = sxy / sxx;
        let ln_a = b.mul_add(-mx, my);
        let ss = points.iter().fold(0.0, |s, (x, y)| {
            let r = y.ln() - b.mul_add(x.ln(), ln_a);
            r.mul_add(r, s)
        });
        Ok(Self {
            a: ln_a.exp(),
            b,
            residual: (ss / k).sqrt(),
        })
    }

    /// The law's value at `n`.
    #[must_use]
    pub fn at(&self, n: f64) -> f64 {
        self.a * n.powf(self.b)
    }

    /// The N at which the law reaches `y` (its inverse; `b` > 0).
    #[must_use]
    pub fn inverse(&self, y: f64) -> f64 {
        (y / self.a).powf(1.0 / self.b)
    }
}

#[cfg(test)]
mod tests {
    use super::{FAMILIES, Family, Law, serial_chain};

    /// The fit recovers an exact power law, its residual 0, and its
    /// inverse is the inverse.
    #[test]
    fn the_fit_recovers_a_power() {
        let pts: Vec<(f64, f64)> = [16.0, 64.0, 256.0, 1024.0]
            .iter()
            .map(|&x: &f64| (x, 3.0 * x.powf(1.5)))
            .collect();
        let law = Law::fit(&pts).unwrap();
        assert!((law.b - 1.5).abs() < 1e-12, "{law:?}");
        assert!((law.a - 3.0).abs() < 1e-9, "{law:?}");
        assert!(law.residual < 1e-12, "{law:?}");
        assert!((law.inverse(law.at(500.0)) - 500.0).abs() < 1e-9);
        // a point off the law by a factor e: residual sqrt(1/4 - ...) > 0
        let mut off = pts.clone();
        off[2].1 *= std::f64::consts::E;
        assert!(Law::fit(&off).unwrap().residual > 0.1);
        assert!(Law::fit(&pts[..1]).is_err());
        assert!(Law::fit(&[(1.0, 1.0), (1.0, 2.0)]).is_err());
        assert!(Law::fit(&[(1.0, 0.0), (2.0, 2.0)]).is_err());
    }

    /// A scene is a function of its size: the same text twice, the sizes'
    /// counts of bodies and cords as [`Family::bodies`] says, and a size
    /// under the least refused.
    #[test]
    fn a_scene_is_its_size() {
        for family in FAMILIES {
            let [n0, ..] = family.sizes();
            let a = family.scene(n0, 0.1).unwrap();
            assert_eq!(a, family.scene(n0, 0.1).unwrap());
            let bodies = a.json.matches("\"kind\": ").count()
                - a.json.matches("\"kind\": \"face\"").count()
                - a.json.matches("\"kind\": \"cylinder\"").count();
            assert_eq!(bodies, family.bodies(n0), "{}", family.name());
            assert!(family.scene(family.least() - 1, 0.1).is_err());
            assert_eq!(Family::by_name(family.name()), Some(family));
        }
        assert!(Family::Mesh.scene(1026, 0.1).is_err());
        // every measured size's deflection is the floor (the facets alone grow)
        for n in Family::Mesh.sizes() {
            let t = Family::Mesh.text(n, 0.1).unwrap();
            assert!(t.contains("\"mesh_deflection\": 1e-6,"), "{n}");
        }
        let m = Family::Mesh.scene(1024, 0.1).unwrap();
        assert_eq!(m.meshes.len(), 1);
        assert_eq!(Family::Contacts.scene(16, 0.1).unwrap().meshes.len(), 2);
        // 80 bytes of header, the count, 50 bytes a facet
        assert_eq!(m.meshes[0].1.len(), 84 + 50 * 1024);
        assert_eq!(serial_chain(3, 0.1).matches("\"parent\"").count(), 3);
        assert!(!Family::Mesh.text(1024, 0.1).unwrap().is_empty());
    }
}
