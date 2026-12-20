//! The scene as a typed model (the Python engine's `involve/scene.py`'s dataclasses),
//! read from the written document (`normalize`) and checked as
//! `Scene.load` checks it.
//!
//! The model is a read-only view.  What is written back is the document
//! the model was read from ([`Scene::doc`]), which is exactly what Python's
//! `to_dict` holds: every dataclass field with the value as read, the
//! free-form sections (`tendons`, `guides`, `loads`, ...) with their keys in
//! the order read.  A typed model cannot say whether a scene wrote `2` or
//! `2.0`, or in which order a guide's keys came; the document can, and the
//! Python writer depends on both.  So a tool that changes a scene changes
//! the document and reads it again ([`Scene::from_doc`]), which also checks
//! the change.
//!
//! Units SI (m, kg, s, N, rad).  A body's `position` (m) and `quaternion`
//! (x, y, z, w) place its own frame in the world; its mesh, `com`,
//! `inertia` (about the com), guides and every tendon node are in that own
//! frame.  A joint's `axis` and the scenario's `gravity` (m/s^2, pointing
//! where things fall) and load forces are world vectors.

use std::path::{Component, Path as FsPath, PathBuf};

use crate::error::{Path, SceneError};
use crate::guides::{Guide, parse_guide};
use crate::json::{self, DumpOptions, Json};
use crate::members::MemberSource;
use crate::normalize::normalize;
use crate::read::{Obj, color, int, num, nums, string, table, unlisted, vec3};
use crate::stl::{
    FACET_BYTES, Mesh, StlError, count_facets, count_facets_file, load_stl_valid, read_stl_valid,
};
use crate::tendons::{Looks, Tendons, looks_of, parse_tendons};

/// Body kinds (`scene.KINDS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Never moves.
    Fixed,
    /// Six degrees of freedom: the particle solver's, and since rung AC.2
    /// (1.19.0) the tendon mode's too, read there with its mass and inertia
    /// on the world (no `parent`); its coordinates the com's travel and a
    /// rotation vector ([`Kind::coordinates`]).
    Free,
    /// Translates along `axis`, no rotation.
    Slide,
    /// Rotates about `axis` through its position.
    Hinge,
    /// A hinge whose angle a drive prescribes.
    Driven,
    /// Travels along `axis` and turns about it as it travels, by a turn a
    /// `pitch` (rung X.2, 1.14.0: a lead screw, a threaded lid): its one
    /// coordinate is the travel, in metres as a slide's, the turn
    /// following it by `2 pi q / pitch`, its sign the `hand`'s.
    Screw,
    /// Turns about its `point` in every direction (rung AC.2, 1.19.0: a
    /// printed socket, a tripod head): three coordinates, the rotation
    /// vector of its turn (AC.0's derivation, section 4), no axis.
    Ball,
    /// Turns about its `axis` through its `position` and slides along it
    /// (rung AC.2, 1.19.0: a shaft in a plain bearing): two coordinates,
    /// the `turn` (rad) and the `travel` (m).
    Cylindrical,
    /// Turns about two perpendicular axes through its `point`, `axis_a`
    /// on its parent and `axis_b` carried by the first turn (rung AC.2,
    /// 1.19.0: a gimbal, a Cardan joint): two coordinates, `a` and `b`
    /// (rad).
    Universal,
}

/// A screw's hand (rung X.2, 1.14.0): which way it turns as it advances.
/// A right-hand screw turning positively about its `axis` (by the right
/// hand's rule) advances along +`axis`; a left-hand one along -`axis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// `"right"`: the turn's sign +1.
    Right,
    /// `"left"`: the turn's sign -1.
    Left,
}

impl Hand {
    /// The hand as the scene names it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Hand::Right => "right",
            Hand::Left => "left",
        }
    }

    /// The turn's sign per travel: +1 right, -1 left.
    #[must_use]
    pub fn sign(self) -> f64 {
        match self {
            Hand::Right => 1.0,
            Hand::Left => -1.0,
        }
    }
}

impl Kind {
    /// The kind as the scene names it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Fixed => "fixed",
            Kind::Free => "free",
            Kind::Slide => "slide",
            Kind::Hinge => "hinge",
            Kind::Driven => "driven",
            Kind::Screw => "screw",
            Kind::Ball => "ball",
            Kind::Cylindrical => "cylindrical",
            Kind::Universal => "universal",
        }
    }

    /// True for the kinds with an axis (slide, hinge, driven, since rung
    /// X.2 the screw, and since rung AC.2 the cylindrical joint).
    #[must_use]
    pub fn has_axis(self) -> bool {
        matches!(
            self,
            Kind::Slide | Kind::Hinge | Kind::Driven | Kind::Screw | Kind::Cylindrical
        )
    }

    /// True for the kinds with one joint coordinate (a hinge's or a driven
    /// hinge's angle, a slide's or a screw's travel): what a joint spring
    /// acts on (rung X.2), every kind but `fixed`, `free` and (rung AC.2)
    /// the joints of more than one coordinate.
    #[must_use]
    pub fn has_coordinate(self) -> bool {
        self.coordinates().len() == 1
    }

    /// Its joint's coordinates by name, in their order (rung AC.2, 1.19.0;
    /// AC.0's derivation, sections 4 and 7): none on a `fixed` body, one
    /// on a slide, a hinge, a driven hinge or a screw (`travel`, `angle`),
    /// two on a cylindrical joint (`turn`, `travel`) and on a universal
    /// (`a`, `b`, its two axes'), three on a ball (`rx`, `ry`, `rz`, its
    /// rotation vector) and six on a free body (`x`, `y`, `z` its com's
    /// travel, then `rx`, `ry`, `rz`).
    #[must_use]
    pub fn coordinates(self) -> &'static [&'static str] {
        match self {
            Kind::Fixed => &[],
            Kind::Slide | Kind::Screw => &["travel"],
            Kind::Hinge | Kind::Driven => &["angle"],
            Kind::Cylindrical => &["turn", "travel"],
            Kind::Universal => &["a", "b"],
            Kind::Ball => &["rx", "ry", "rz"],
            Kind::Free => &["x", "y", "z", "rx", "ry", "rz"],
        }
    }

    /// The coordinates a drive's `on` names on a body of this kind (rung
    /// AC.2, 1.19.0): a cylindrical joint's and a universal's, each one a
    /// table can give (an angle or a travel); `None` on every other kind,
    /// a one-coordinate joint's drive needing no `on`, and a ball's or a
    /// free body's turn being a rotation vector, which no table of an
    /// angle gives (AC.0's stop flag S4).
    #[must_use]
    pub fn driven_on(self) -> Option<&'static [&'static str]> {
        match self {
            Kind::Cylindrical | Kind::Universal => Some(self.coordinates()),
            _ => None,
        }
    }

    /// True for the kinds rung AC.2 (1.19.0) added to the tendon mode,
    /// whose joints have more than one coordinate: `ball`, `cylindrical`,
    /// `universal` and the tendon mode's `free`.  Each needs its `mass` and
    /// `inertia` given (it turns, and all but the universal travel or
    /// carry their weight off the point), and none takes a mass from a
    /// mesh.
    #[must_use]
    pub fn is_multi(self) -> bool {
        self.coordinates().len() > 1
    }
}

/// The body kinds' names, in `scene.KINDS`'s order (the screw, rung X.2,
/// then rung AC.2's ball, cylindrical and universal, last).
pub const KINDS: [&str; 9] = [
    "fixed",
    "free",
    "slide",
    "hinge",
    "driven",
    "screw",
    "ball",
    "cylindrical",
    "universal",
];
/// The solver modes (`scene.MODES`).
pub const MODES: [&str; 3] = ["dynamic", "quasistatic", "tendon"];

/// `solver.mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The particle solver, stepping dynamically (the default).
    Dynamic,
    /// The particle solver's fast path (rung G.3).
    Quasistatic,
    /// The tendon mode (rung T.1): what this port runs.
    Tendon,
}

/// A body (`scene.Body`).
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// Its name, unique in the scene.
    pub name: String,
    /// Its joint.
    pub kind: Kind,
    /// Its STL, relative to the scene file (see [`Scene::mesh_path`]).
    pub mesh: Option<String>,
    /// Its material, for the friction table.
    pub material: String,
    /// Its frame's origin in the world (m).
    pub position: [f64; 3],
    /// Its frame's orientation, x y z w.
    pub quaternion: [f64; 4],
    /// Its mass (kg), if given (else from `density` and the mesh).
    pub mass: Option<f64>,
    /// Its centre of mass, body frame.
    pub com: Option<[f64; 3]>,
    /// Its inertia about the com, body frame (3x3; a flat list of 9 is read
    /// as Python's `reshape(3, 3)` reads it).
    pub inertia: Option<[[f64; 3]; 3]>,
    /// Its density (kg/m^3), used when `mass` is not given.
    pub density: Option<f64>,
    /// A slide's, hinge's, driven body's or screw's axis, world frame (at
    /// the scene's pose; with a `parent`, it moves with the parent).
    pub axis: Option<[f64; 3]>,
    /// A screw's pitch (m a turn, the travel a turn), > 0 (rung X.2,
    /// 1.14.0); `None` on every other kind, which the reader refuses one
    /// on.
    pub pitch: Option<f64>,
    /// A screw's hand (rung X.2); `None` on every other kind.
    pub hand: Option<Hand>,
    /// A ball's or a universal's point, the centre it turns about, world
    /// frame at the scene's pose as a hinge's pivot (its `position`) is,
    /// moving with its `parent` (m; rung AC.2, 1.19.0; AC.0's derivation,
    /// section 4, `c_w = C_p(c)`); `None` on every other kind, which the
    /// reader refuses one on.
    pub point: Option<[f64; 3]>,
    /// A universal's first axis, on its parent, world frame at the scene's
    /// pose as a hinge's `axis` is (rung AC.2, 1.19.0); `None` on every
    /// other kind.
    pub axis_a: Option<[f64; 3]>,
    /// A universal's second axis, across `axis_a`, carried by the turn
    /// about it; world frame at the scene's pose (rung AC.2, 1.19.0);
    /// `None` on every other kind.
    pub axis_b: Option<[f64; 3]>,
    /// The body its joint is on (rung M.4b, serial joints): None is the
    /// world, as every scene before M.4b means.  Its pose, axis and joint
    /// are given at the scene's pose and move with the parent's; its
    /// coordinate is relative to the parent.
    pub parent: Option<String>,
    /// The particle solver's surface sample spacing (m).
    pub samples: Option<f64>,
    /// The `cable_off_groove` monitor's grooves (particle mode; kept as read).
    pub grooves: Json,
    /// The particle solver's sample subset (kept as read).
    pub sample_subset: Json,
    /// The particle solver's sample margin (m).
    pub sample_margin: Option<f64>,
    /// A slide's lateral play (m; particle mode).
    pub play: f64,
    /// A slide's joint line point, world (particle mode).
    pub joint_point: Option<[f64; 3]>,
    /// The `body_tilt` monitor's limit (particle mode; kept as read).
    pub tilt: Json,
    /// The particle solver's wrap features on this body (default true).
    pub wrap: bool,
    /// Analytic contact patches of its surface (rung G.1).
    pub guides: Vec<Guide>,
    /// The colour the viewer draws it in, `#rrggbb`, if the scene gives one
    /// (rung F.3, 1.7.0); absent, the viewer colours it by its kind.  No
    /// solver, check or output reads it.
    pub color: Option<String>,
    /// The solid the viewer draws it as when it has no mesh (rung AH.8,
    /// 1.23.0, goal-v1.23.0's item 5: a box or a cylinder in its own frame,
    /// optionally offset), if the scene gives one.  No solver, check or
    /// output reads it: its mass and inertia stay the numbers the scene
    /// gives, and the design check only compares them with it (a WARN past
    /// a factor, `involve_design`'s `SHAPE_INERTIA_FACTOR`).
    pub shape: Option<BodyShape>,
}

/// The types a body's `shape` may be (rung AH.8, the owner's ruling Q5
/// (a)): a sphere is named in the format's docs as a later addition.
pub const SHAPE_TYPES: [&str; 2] = ["box", "cylinder"];

/// The solid of a body's `shape` (rung AH.8), its sizes full lengths as
/// URDF's and SDF's are (not `MuJoCo`'s half sizes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solid {
    /// `{type: box, size: [x, y, z]}`: its three sides along the shape's
    /// own x, y and z (m).
    Box {
        /// Its sides (m).
        size: [f64; 3],
    },
    /// `{type: cylinder, radius, length}`: its axis the shape's own z,
    /// its length along it centred on the shape's origin (m).
    Cylinder {
        /// Its radius (m).
        radius: f64,
        /// Its length along its axis (m).
        length: f64,
    },
}

impl Solid {
    /// The type as the scene names it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Solid::Box { .. } => "box",
            Solid::Cylinder { .. } => "cylinder",
        }
    }

    /// Its principal inertia about its centre, along the shape's own x, y
    /// and z, for a solid of mass `m` (kg m^2): a box's `m (b^2 + c^2) /
    /// 12` about each side's axis, a cylinder's `m r^2 / 2` about its axis
    /// (z) and `m (3 r^2 + L^2) / 12` across it.
    #[must_use]
    pub fn inertia(self, m: f64) -> [f64; 3] {
        match self {
            Solid::Box { size: [a, b, c] } => [
                m * (b * b + c * c) / 12.0,
                m * (a * a + c * c) / 12.0,
                m * (a * a + b * b) / 12.0,
            ],
            Solid::Cylinder {
                radius: r,
                length: l,
            } => {
                let across = m * (3.0 * r * r + l * l) / 12.0;
                [across, across, m * r * r / 2.0]
            }
        }
    }
}

/// A body's `shape` (rung AH.8, 1.23.0): its solid and where it sits in
/// the body's frame (its `offset`, the identity when left out).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyShape {
    /// The solid.
    pub solid: Solid,
    /// The shape's origin in the body's frame (m): its `offset.position`,
    /// `[0, 0, 0]` when left out.
    pub position: [f64; 3],
    /// The shape's orientation in the body's frame, x y z w as given (its
    /// length held to `QUATERNION`'s bound, normalised where used): its
    /// `offset.quaternion`, `[0, 0, 0, 1]` when left out.
    pub quaternion: [f64; 4],
    /// Whether the scene gave an `offset`.
    pub offset: bool,
}

/// A particle-solver cable's pretension (`Cable.pretension`).
#[derive(Clone, Debug, PartialEq)]
pub enum CablePretension {
    /// One tension along the whole cable (N).
    Uniform(f64),
    /// [[s, T], ...]: from arc position s on, tension T (rung P.6).
    Table(Vec<[f64; 2]>),
}

/// A particle-solver cable (`scene.Cable`).  The tendon mode does not read
/// these; they are typed so that a scene that has them is read whole, and
/// kept for phase R.P.
#[derive(Clone, Debug, PartialEq)]
pub struct Cable {
    /// Its name.
    pub name: String,
    /// Its route as laid (world, m).
    pub points: Vec<[f64; 3]>,
    /// Its diameter (m).
    pub diameter: f64,
    /// Its axial stiffness (N).
    pub ea: f64,
    /// Its density (kg/m^3).
    pub density: f64,
    /// Its material.
    pub material: String,
    /// Its features (fixed, pin, knot, mass, cut; kept as read).
    pub features: Json,
    /// The tension it is laid at.
    pub pretension: CablePretension,
    /// The breaking load (N), if judged.
    pub break_load: Option<f64>,
    /// The overload's safety factor.
    pub safety_factor: f64,
    /// Laid slack by this much (m).
    pub slack: f64,
    /// The points are the particles.
    pub particles: bool,
    /// The route as drawn, for the design check (kept as read).
    pub drawn: Json,
    /// The design's running tension (N).
    pub running_tension: Option<f64>,
}

/// A drive's type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveKind {
    /// The joint coordinate prescribed by `angle`'s table.
    Angle,
    /// The joint coordinate prescribed at a constant `velocity`.
    Velocity,
    /// A DC motor: torque-speed line, duty table.
    Motor,
}

/// A motor's current line (`Drive.current`, rung P.5).
#[derive(Clone, Debug, PartialEq)]
pub struct MotorCurrent {
    /// The no-load current (A).
    pub i0: f64,
    /// The stall current (A).
    pub i_stall: f64,
    /// The limit `motor_current` judges, if any (A).
    pub limit: Option<f64>,
}

/// A drive (`scene.Drive`).
#[derive(Clone, Debug, PartialEq)]
pub struct Drive {
    /// The driven body.
    pub body: String,
    /// What kind of drive.
    pub kind: DriveKind,
    /// The coordinate it drives, on a body of more than one (rung AC.2,
    /// 1.19.0): `"turn"` or `"travel"` on a cylindrical joint, `"a"` or
    /// `"b"` on a universal ([`Kind::driven_on`]); required there and
    /// refused on every other kind.
    pub on: Option<String>,
    /// [[t, q], ...] piecewise linear (rad or m).
    pub angle: Option<Vec<[f64; 2]>>,
    /// rad/s (hinge) or m/s (slide).
    pub velocity: Option<f64>,
    /// The motor's stall torque (N m).
    pub stall_torque: Option<f64>,
    /// The motor's no-load speed (rad/s).
    pub noload_speed: Option<f64>,
    /// [[t, duty -1..1], ...].
    pub duty: Option<Vec<[f64; 2]>>,
    /// |torque| <= this (N m).
    pub torque_limit: Option<f64>,
    /// The motor's current line.
    pub current: Option<MotorCurrent>,
    /// `motor_stall` fires after this long stalled (s).
    pub stall_window: Option<f64>,
    /// Stalled: speed under this share of no-load x |duty|.
    pub stall_fraction: f64,
}

/// An external load on a body (`Scenario.loads`).
#[derive(Clone, Debug, PartialEq)]
pub struct Load {
    /// The body loaded.
    pub body: String,
    /// Where, in the body frame (default: its com).
    pub point: Option<[f64; 3]>,
    /// [[t, fx, fy, fz], ...] world (N), piecewise linear.
    pub force: Vec<[f64; 4]>,
}

/// Two faces that can meet (`Scenario.stops`): guide names on two bodies.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    /// The first body.
    pub body_a: String,
    /// Its face guide's name.
    pub face_a: String,
    /// The second body.
    pub body_b: String,
    /// Its face guide's name.
    pub face_b: String,
    /// How it is drawn (rung AH.3, 1.23.0): its block's `depth` behind
    /// face a and its `color`.  No solver, check or output reads it.
    pub looks: Looks,
}

/// The four pairs a contact may be (rung Y.2, 1.15.0; Y.0's derivation,
/// section 5): fixed by its two guides' kinds, `guide_a` the convex patch
/// (a face's `point`, a cylinder, an edge) and `guide_b` the surface it
/// meets (a face, or a bore).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactPair {
    /// A face's `point` on a face: the stop's pair, with friction.
    PointOnFace,
    /// A cylinder on a face: the line of the cylinder nearest the face.
    CylinderOnFace,
    /// A cylinder in a bore (parallel, full turn), the clearance their
    /// radii's difference.
    CylinderInBore,
    /// An edge (a torus, or a straight fillet) on a face.
    EdgeOnFace,
}

/// The pairs by their guides' kinds, (`guide_a`'s, `guide_b`'s, the pair):
/// every other combination is refused by name (rung Y.2).  The kinds are
/// [`Guide::kind`]'s words.
pub const CONTACT_PAIRS: [(&str, &str, ContactPair); 4] = [
    ("face", "face", ContactPair::PointOnFace),
    ("cylinder", "face", ContactPair::CylinderOnFace),
    ("cylinder", "bore", ContactPair::CylinderInBore),
    ("edge", "face", ContactPair::EdgeOnFace),
];

impl ContactPair {
    /// The pair `guide_a`'s kind `a` and `guide_b`'s kind `b` make, if
    /// one of [`CONTACT_PAIRS`].
    #[must_use]
    pub fn of(a: &str, b: &str) -> Option<ContactPair> {
        CONTACT_PAIRS
            .iter()
            .find(|(x, y, _)| *x == a && *y == b)
            .map(|(_, _, p)| *p)
    }

    /// The pair in words, as the format page and a refusal say it.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            ContactPair::PointOnFace => "a point on a face",
            ContactPair::CylinderOnFace => "a cylinder on a face",
            ContactPair::CylinderInBore => "a cylinder in a bore",
            ContactPair::EdgeOnFace => "an edge on a face",
        }
    }
}

/// Two patches that touch (`Scenario.contacts`, rung Y.2, 1.15.0): a named
/// pair of guides on two bodies, one-sided (a normal force never negative,
/// zero while the gap is open), with Coulomb friction in the tangent plane.
/// The reader holds its names (each a body of the scene and one guide of
/// it, of the kind its side needs, the two bodies two); the validator the
/// rest ([`crate::validate`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    /// Its name, unique among the contacts (outputs and events name it).
    pub name: String,
    /// The body of the convex patch.
    pub body_a: String,
    /// Its guide: a `face` (its `point`), a `cylinder` or an `edge`.
    pub guide_a: String,
    /// The body of the surface it meets.
    pub body_b: String,
    /// Its guide: a `face` or a `bore`.
    pub guide_b: String,
    /// The friction coefficient, if given; else the friction table's for
    /// the two bodies' materials ([`Scene::contact_mu`]).
    pub mu: Option<f64>,
    /// How its mark is drawn (rung AH.3, 1.23.0): its `color` (the mark's
    /// size stays its force's).  No solver, check or output reads it.
    pub looks: Looks,
}

/// The scenario (`scene.Scenario`).
#[derive(Clone, Debug, PartialEq)]
pub struct Scenario {
    /// Gravity, world (m/s^2).
    pub gravity: [f64; 3],
    /// How long a run is (s).
    pub duration: f64,
    /// Frames a second.
    pub output_rate: f64,
    /// External loads.
    pub loads: Vec<Load>,
    /// The strokes the particle monitors judge (kept as read).
    pub expect: Json,
    /// The runs that should carry tension (particle monitors; kept as read).
    pub taut: Json,
    /// Joint stops.
    pub stops: Vec<Stop>,
    /// Contacts between patches (rung Y.2, 1.15.0).
    pub contacts: Vec<Contact>,
}

/// The solver settings (`scene.SolverSettings`).  The particle solver's
/// fields are typed and kept for phase R.P; the tendon mode reads `mode`.
#[derive(Clone, Debug, PartialEq)]
#[expect(
    missing_docs,
    reason = "the particle solver's settings, named as the scene format names them (phase R.P)"
)]
pub struct SolverSettings {
    pub spacing: f64,
    pub substep: f64,
    pub iterations: i64,
    pub contact_margin: f64,
    pub penetration_target: f64,
    pub slack_tension: f64,
    pub damping: f64,
    pub damping_until: Option<f64>,
    pub theta: f64,
    pub beta_damping: f64,
    pub release_margin: f64,
    pub friction_iterations: i64,
    pub lay_forces: bool,
    pub crease: bool,
    pub wrap: bool,
    pub lay_settle: i64,
    /// `{"omega_dt": target}` (kept as read).
    pub adaptive: Json,
    pub mode: Mode,
    pub step: Option<f64>,
    pub newton_tol: Option<f64>,
    pub newton_max: Option<i64>,
}

/// A friction table entry: the coefficient between two materials.
#[derive(Clone, Debug, PartialEq)]
pub struct Friction {
    /// One material.
    pub a: String,
    /// The other.
    pub b: String,
    /// The coefficient.
    pub mu: f64,
}

/// A design-check refusal the owner accepts (`Scene.acknowledged`).
#[derive(Clone, Debug, PartialEq)]
pub struct Acknowledged {
    /// An fnmatch pattern on a finding's region.
    pub region: String,
    /// Why it is accepted.
    pub reason: Option<String>,
}

/// One body's mesh as [`Scene::mesh_bytes`] sizes it (rung AL.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshSize {
    /// The body's index in [`Scene::bodies`].
    pub body: usize,
    /// Its mesh's facets, counted without reading the mesh.
    pub facets: u64,
    /// The bytes they take read and indexed: `facets` times
    /// [`FACET_BYTES`].
    pub bytes: u64,
}

impl MeshSize {
    /// The scene's total: every mesh's bytes, saturating (a sum past
    /// `u64` is past any cap).
    #[must_use]
    pub fn total(sizes: &[MeshSize]) -> u64 {
        sizes.iter().fold(0u64, |t, m| t.saturating_add(m.bytes))
    }
}

/// A scene: the typed model, the document it was read from, and the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// The file it was loaded from (meshes are relative to it).
    pub path: Option<PathBuf>,
    /// The version the file said (one of [`crate::READ_VERSIONS`]).
    pub read_version: i64,
    /// The friction table.
    pub friction: Vec<Friction>,
    /// The bodies.
    pub bodies: Vec<Body>,
    /// The particle-solver cables.
    pub cables: Vec<Cable>,
    /// The drives.
    pub drives: Vec<Drive>,
    /// The scenario.
    pub scenario: Scenario,
    /// The solver settings.
    pub solver: SolverSettings,
    /// The deflection the meshes were made at (m).
    pub mesh_deflection: Option<f64>,
    /// The least resin wall the design allows (m).
    pub min_wall: Option<f64>,
    /// The design check runs at load (phase R.D).
    pub design_check: bool,
    /// Design-check refusals accepted.
    pub acknowledged: Vec<Acknowledged>,
    /// The tendon mode's section.
    pub tendons: Option<Tendons>,
    /// The container the scene was read from (rung V.1), when it was:
    /// its bodies' `mesh` fields then name members of it, not files.
    pub members: Option<MemberSource>,
    doc: Json,
}

fn kind(o: &Obj) -> Result<Kind, SceneError> {
    let v = o.req("kind", "a body kind")?;
    match v.as_str() {
        Some("fixed") => Ok(Kind::Fixed),
        Some("free") => Ok(Kind::Free),
        Some("slide") => Ok(Kind::Slide),
        Some("hinge") => Ok(Kind::Hinge),
        Some("driven") => Ok(Kind::Driven),
        Some("screw") => Ok(Kind::Screw),
        Some("ball") => Ok(Kind::Ball),
        Some("cylindrical") => Ok(Kind::Cylindrical),
        Some("universal") => Ok(Kind::Universal),
        _ => Err(SceneError::value(
            &o.at("kind"),
            v,
            format!("a body kind, one of {}", KINDS.join(", ")),
        )
        .adjusted(format!("set `kind` to one of {}", KINDS.join(", ")))),
    }
}

/// What a scene with no cord must still have (rung AN.4, 2.0.0's item 3):
/// a drive or another element (a joint entry, a spring, a coupling, a pin,
/// a slot, a law, a force law, a stop, a contact or a load).  A driven arm
/// with nothing attached is a scene; bodies alone, nothing driving, joining
/// or loading them, are refused by name at `tendons.cables`.
fn cordless(s: &Scene, t: &Tendons, raw: &Json, p: &Path) -> Result<(), SceneError> {
    let sc = &s.scenario;
    let any = !t.cables.is_empty()
        || !s.drives.is_empty()
        || !t.joints.is_empty()
        || !t.springs.is_empty()
        || !t.joint_springs.is_empty()
        || !t.couplings.is_empty()
        || !t.pins.is_empty()
        || !t.slots.is_empty()
        || !t.laws.is_empty()
        || !t.forces.is_empty()
        || !sc.stops.is_empty()
        || !sc.contacts.is_empty()
        || !sc.loads.is_empty();
    if any {
        return Ok(());
    }
    Err(SceneError::new(
        &p.key("cables"),
        raw.get("cables").map_or("nothing".into(), Json::brief),
        NOTHING_TO_RUN,
        "add a cord to `tendons.cables`, a drive to `drives`, or another element (a joint \
         entry, a spring, a coupling, a pin, a slot, a law, a force law, a stop, a contact or a \
         load)",
    ))
}

/// What [`Scene::from_doc`] expects of a scene with no cord (rung AN.4),
/// one text, which the format page's rule and the tests quote.
pub const NOTHING_TO_RUN: &str =
    "a cord, a drive or another element (a scene of bodies alone has nothing to run)";

/// Each body of the tendon mode whose joint has more than one coordinate
/// (rung AC.2, 1.19.0: a ball, a cylindrical joint, a universal, a free
/// body) has no `parent` if it is free (AC.0's ruling 3 (a)), and gives
/// its `mass` and its `inertia`, refused by name at the one it
/// leaves out: it turns and travels on them, and the tendon mode takes no
/// mass from a mesh (a hinge with neither is refused by the model, "moves
/// on its joint with no mass"; these are refused as they are read, the
/// mass of a body of several coordinates being needed by every one of
/// them).  `bodies` is the list's path.
fn multi_masses(bodies: &[Body], at: &Path) -> Result<(), SceneError> {
    for (i, b) in bodies.iter().enumerate().filter(|(_, b)| b.kind.is_multi()) {
        let p = at.item(i, Some(&b.name));
        // AC.0's ruling 3 (a): the tendon mode's free body is the world's.  Refused here, in
        // the tendon mode only, so the particle solver's `free` (with a parent, as 1.18.0
        // read it) is unchanged (AC.2 attempt 3, the verifier's defect 1)
        if b.kind == Kind::Free
            && let Some(parent) = &b.parent
        {
            return Err(SceneError::new(
                &p.key("parent"),
                format!("{parent:?} on a free body"),
                "no parent: a free body is on the world (its six coordinates are the world's)",
                format!(
                    "remove `parent` from the free body {:?}, or change its `kind` to a joint on \
                     that parent",
                    b.name
                ),
            ));
        }
        if b.mass.is_none() {
            return Err(SceneError::missing(
                &p.key("mass"),
                format!(
                    "a mass (kg): a {} body moves on its {} coordinates with it, and the tendon \
                     mode takes no mass from a mesh",
                    b.kind.name(),
                    b.kind.coordinates().len()
                ),
            ));
        }
        if b.inertia.is_none() {
            return Err(SceneError::missing(
                &p.key("inertia"),
                format!(
                    "an inertia about the com, body frame (kg m^2): a {} body turns with it",
                    b.kind.name()
                ),
            ));
        }
    }
    Ok(())
}

/// Each drive's `on` (rung AC.2, 1.19.0), refused by name: left out on a
/// body of more than one drivable coordinate (a cylindrical joint, a
/// universal), naming one it does not have, or given on any other body;
/// and a drive on a ball or a free body, whose turn is a rotation vector
/// that no table of an angle gives (AC.0's stop flag S4), refused at its
/// `type` in the tendon mode (`tendon`); the particle solver's `free`
/// body takes its drives as 1.18.0 read them (a ball is the tendon mode's
/// only).  A drive naming no body of the scene is the validator's to
/// refuse.  `drives` is the list's path.
fn drives_on(bodies: &[Body], drives: &[Drive], tendon: bool, at: &Path) -> Result<(), SceneError> {
    for (i, d) in drives.iter().enumerate() {
        let Some(b) = bodies.iter().find(|b| b.name == d.body) else {
            continue;
        };
        let p = at.item(i, Some(&d.body));
        if b.kind == Kind::Ball || (tendon && b.kind == Kind::Free) {
            return Err(SceneError::new(
                &p.key("type"),
                format!(
                    "{:?} on body {}, a {} body",
                    drive_type_name(d.kind),
                    b.name,
                    b.kind.name()
                ),
                "a drive on a joint whose coordinate a table gives: a ball's and a free body's \
                 turn is a rotation vector, not an angle, and neither takes a drive",
                format!(
                    "remove this drive, or set its `body` to a body other than {:?} that is \
                     not a ball or a free body",
                    b.name
                ),
            ));
        }
        match (b.kind.driven_on(), &d.on) {
            (Some(names), None) => {
                return Err(SceneError::missing(
                    &p.key("on"),
                    format!(
                        "the coordinate it drives, {}: a {} body has {}",
                        quoted_or(names),
                        b.kind.name(),
                        names.len()
                    ),
                ));
            }
            (Some(names), Some(on)) if !names.contains(&on.as_str()) => {
                return Err(SceneError::new(
                    &p.key("on"),
                    format!("{on:?} on body {}, a {} body", b.name, b.kind.name()),
                    format!(
                        "the coordinate it drives, {} (a {}'s)",
                        quoted_or(names),
                        b.kind.name()
                    ),
                    format!("set `on` to {}", quoted_or(names)),
                ));
            }
            (None, Some(on)) => {
                return Err(SceneError::new(
                    &p.key("on"),
                    format!("{on:?} on body {}, a {} body", b.name, b.kind.name()),
                    "no on: a drive names its coordinate on a cylindrical joint (\"turn\" or \
                     \"travel\") or a universal (\"a\" or \"b\") only; on any other body it \
                     drives its one coordinate",
                    format!("remove `on` (body {} has one coordinate to drive)", b.name),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// A drive's type as the scene names it.
fn drive_type_name(k: DriveKind) -> &'static str {
    match k {
        DriveKind::Angle => "angle",
        DriveKind::Velocity => "velocity",
        DriveKind::Motor => "motor",
    }
}

/// Names quoted and joined by "or": `"a" or "b"`.
fn quoted_or(names: &[&str]) -> String {
    let q: Vec<String> = names.iter().map(|n| format!("{n:?}")).collect();
    match q.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => q.join(""),
    }
}

fn mode(o: &Obj) -> Result<Mode, SceneError> {
    let v = o.req("mode", "a solver mode")?;
    match v.as_str() {
        Some("dynamic") => Ok(Mode::Dynamic),
        Some("quasistatic") => Ok(Mode::Quasistatic),
        Some("tendon") => Ok(Mode::Tendon),
        _ => Err(SceneError::value(
            &o.at("mode"),
            v,
            format!("a solver mode, one of {}", MODES.join(", ")),
        )
        .adjusted(format!("set `mode` to one of {}", MODES.join(", ")))),
    }
}

fn boolean(o: &Obj, key: &str) -> bool {
    o.get(key).is_some_and(Json::truthy)
}

fn rows2(o: &Obj, key: &str, what: &str) -> Result<Option<Vec<[f64; 2]>>, SceneError> {
    o.some(key)
        .map(|t| {
            Ok(table(t, &o.at(key), 2, what)?
                .into_iter()
                .map(|r| [r[0], r[1]])
                .collect())
        })
        .transpose()
}

/// A screw's thread on its body (rung X.2, 1.14.0): its `pitch`, the
/// travel a turn, > 0 and finite, and its `hand`, `"right"` or `"left"`,
/// both required on a screw and refused by name on every other kind (a
/// pitch on a hinge is a slip, not a screw).  Null is "not given", as a
/// `parent`'s is: both are written only when set.
fn thread(o: &Obj, kind: Kind) -> Result<(Option<f64>, Option<Hand>), SceneError> {
    let (pitch, hand) = (o.some("pitch"), o.some("hand"));
    if kind != Kind::Screw {
        if let Some((key, v)) = [("pitch", pitch), ("hand", hand)]
            .into_iter()
            .find_map(|(k, v)| v.map(|v| (k, v)))
        {
            return Err(SceneError::new(
                &o.at(key),
                format!("{} on a {} body", v.brief(), kind.name()),
                format!("no {key}: a screw's thread only (`kind` \"screw\")"),
                format!("remove `{key}`, or set `kind` to \"screw\""),
            ));
        }
        return Ok((None, None));
    }
    let what = "a screw's pitch, its travel a turn, > 0 and finite (m)";
    let p = num(o.req("pitch", what)?, &o.at("pitch"))?;
    if !(p > 0.0 && p.is_finite()) {
        return Err(SceneError::new(
            &o.at("pitch"),
            p.to_string(),
            what,
            "set `pitch` to the screw's travel a turn, a finite number > 0 (m)",
        ));
    }
    let what = "a screw's hand, \"right\" or \"left\" (a right-hand screw turning positively \
                about its axis advances along it)";
    let h = o.req("hand", what)?;
    let hand = match h.as_str() {
        Some("right") => Hand::Right,
        Some("left") => Hand::Left,
        _ => {
            return Err(SceneError::value(&o.at("hand"), h, what)
                .adjusted("set `hand` to \"right\" or \"left\""));
        }
    };
    Ok((Some(p), Some(hand)))
}

/// The fields of a joint of more than one axis on its body (rung AC.2,
/// 1.19.0): a ball's `point`, a universal's `point`, `axis_a` and
/// `axis_b`, each required on its kinds and refused by name on every other
/// (a point on a hinge is a slip: a hinge turns about its `position`); a
/// ball's or a universal's `axis` refused (a ball has none, a universal's
/// are its two).  (A free body's `parent` is refused in the tendon mode
/// only, by `multi_masses`: the particle solver's `free` reads as 1.18.0
/// read it.)  Null is "not given", as a `parent`'s is: each
/// is written only when set.  Their sizes and the universal's axes across
/// each other are the validator's (`validate.rs`, `LENGTH`, `DIRECTION`,
/// `AXES_PARALLEL`'s bound).
type JointFields = (Option<[f64; 3]>, Option<[f64; 3]>, Option<[f64; 3]>);

fn joint_fields(o: &Obj, kind: Kind) -> Result<JointFields, SceneError> {
    // (the field, the kinds it is on, what it is)
    let fields: [(&str, &[Kind], &str); 3] = [
        (
            "point",
            &[Kind::Ball, Kind::Universal],
            "a ball's or a universal's point, [x, y, z] in the world at the scene's pose (m), \
             the centre it turns about",
        ),
        (
            "axis_a",
            &[Kind::Universal],
            "a universal's first axis, [x, y, z] in the world at the scene's pose, on its parent",
        ),
        (
            "axis_b",
            &[Kind::Universal],
            "a universal's second axis, [x, y, z] in the world at the scene's pose, across \
             axis_a",
        ),
    ];
    let mut out = [None; 3];
    for (k, (key, on, what)) in fields.iter().enumerate() {
        let given = o.some(key);
        if !on.contains(&kind) {
            if let Some(v) = given {
                let kinds: Vec<String> = on.iter().map(|x| format!("{:?}", x.name())).collect();
                return Err(SceneError::new(
                    &o.at(key),
                    format!("{} on a {} body", v.brief(), kind.name()),
                    format!(
                        "no {key}: {} only (`kind` {})",
                        if on.len() == 1 {
                            "a universal's"
                        } else {
                            "a ball's or a universal's"
                        },
                        kinds.join(" or ")
                    ),
                    format!("remove `{key}`, or set `kind` to {}", kinds.join(" or ")),
                ));
            }
            continue;
        }
        let v = o.req(key, what)?;
        out[k] = Some(vec3(v, &o.at(key))?);
    }
    if matches!(kind, Kind::Ball | Kind::Universal)
        && let Some(v) = o.some("axis")
    {
        return Err(SceneError::new(
            &o.at("axis"),
            format!("{} on a {} body", v.brief(), kind.name()),
            "no axis on a ball or a universal: a ball turns about its `point` every way, and a \
             universal's axes are its `axis_a` and `axis_b`",
            if kind == Kind::Ball {
                "remove `axis` (a ball turns about its `point`)"
            } else {
                "remove `axis` (a universal's axes are its `axis_a` and `axis_b`)"
            },
        ));
    }
    Ok((out[0], out[1], out[2]))
}

#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn body(v: &Json, path: Path) -> Result<Body, SceneError> {
    let o = Obj::of(v, path, "a body")?;
    let q = nums(
        o.req("quaternion", "four numbers [x, y, z, w]")?,
        &o.at("quaternion"),
        Some(4),
        "four numbers [x, y, z, w]",
    )?;
    let inertia = match o.some("inertia") {
        None => None,
        Some(i) => {
            // np.asarray(I, float).reshape(3, 3): [[...] x3] or a flat 9
            let what = "a 3x3 inertia [[Ixx, Ixy, Ixz], [...], [...]] (or its 9 numbers)";
            let flat = match i {
                Json::Array(rows)
                    if rows.len() == 3 && rows.iter().all(|r| matches!(r, Json::Array(_))) =>
                {
                    let mut f = Vec::new();
                    for (k, r) in rows.iter().enumerate() {
                        f.extend(nums(r, &o.at("inertia").item(k, None), Some(3), what)?);
                    }
                    f
                }
                _ => nums(i, &o.at("inertia"), Some(9), what)?,
            };
            Some([
                [flat[0], flat[1], flat[2]],
                [flat[3], flat[4], flat[5]],
                [flat[6], flat[7], flat[8]],
            ])
        }
    };
    let guides = o
        .list("guides", "guides")?
        .into_iter()
        .map(|(p, g)| parse_guide(g, &p))
        .collect::<Result<_, _>>()?;
    let name = o.string("name")?;
    let kind = kind(&o)?;
    let (pitch, hand) = thread(&o, kind)?;
    let (point, axis_a, axis_b) = joint_fields(&o, kind)?;
    Ok(Body {
        name,
        kind,
        mesh: o.string_opt("mesh")?,
        material: o.string("material")?,
        position: o.vec3("position")?,
        quaternion: [q[0], q[1], q[2], q[3]],
        mass: o.f64_opt("mass")?,
        com: o.vec3_opt("com")?,
        inertia,
        density: o.f64_opt("density")?,
        axis: o.vec3_opt("axis")?,
        pitch,
        hand,
        point,
        axis_a,
        axis_b,
        parent: o.string_opt("parent")?,
        samples: o.f64_opt("samples")?,
        grooves: o.get("grooves").cloned().unwrap_or(Json::Null),
        sample_subset: o.get("sample_subset").cloned().unwrap_or(Json::Null),
        sample_margin: o.f64_opt("sample_margin")?,
        play: o.f64("play")?,
        joint_point: o.vec3_opt("joint_point")?,
        tilt: o.get("tilt").cloned().unwrap_or(Json::Null),
        wrap: boolean(&o, "wrap"),
        guides,
        // rung F.3 (1.7.0): null is "not given", as a `parent`'s is (both are written only when set)
        color: o
            .some("color")
            .map(|v| color(v, &o.at("color")))
            .transpose()?,
        // rung AH.8 (1.23.0): null is "not given", as the colour's is (both written only when set)
        shape: o
            .some("shape")
            .map(|v| body_shape(v, o.at("shape")))
            .transpose()?,
    })
}

/// What a body's `shape` is, as a refusal says it (rung AH.8).
const SHAPE_EXPECTED: &str = "a shape {\"type\": \"box\", \"size\": [x, y, z]} or {\"type\": \"cylinder\", \"radius\": r, \"length\": l}, optionally with an \"offset\" {\"position\", \"quaternion\"}";

/// A body's `shape` (rung AH.8, 1.23.0): its type, the sizes that type
/// needs and no other's, and its optional offset, each refused by name;
/// null inside it is refused, as every display field's is (rung AH.3).
fn body_shape(v: &Json, path: Path) -> Result<BodyShape, SceneError> {
    if !matches!(v, Json::Object(_)) {
        return Err(SceneError::value(&path, v, SHAPE_EXPECTED).adjusted(
            "replace `shape` with an object {\"type\": \"box\", \"size\": [x, y, z]} or \
             {\"type\": \"cylinder\", \"radius\": r, \"length\": l}",
        ));
    }
    let o = Obj::of(v, path, "a body's shape")?;
    unlisted(
        o.kv,
        &o.path,
        &["type", "size", "radius", "length", "offset"],
        "shape",
    )?;
    let ty = o.req(
        "type",
        "\"box\" or \"cylinder\" (a \"sphere\" is a later addition)",
    )?;
    let solid = match ty.as_str() {
        Some("box") => {
            for k in ["radius", "length"] {
                if o.get(k).is_some() {
                    return Err(SceneError::new(
                        &o.at(k),
                        format!("{k:?} on a box"),
                        "a box's `size` [x, y, z] only (a `radius` and a `length` are a cylinder's)",
                        format!(
                            "remove `{k}`, giving the box's sides in `size`, or set `type` to \"cylinder\""
                        ),
                    ));
                }
            }
            let what = "a box's three sides [x, y, z] (m)";
            let s = nums(o.req("size", what)?, &o.at("size"), Some(3), what)?;
            Solid::Box {
                size: [s[0], s[1], s[2]],
            }
        }
        Some("cylinder") => {
            if o.get("size").is_some() {
                return Err(SceneError::new(
                    &o.at("size"),
                    "\"size\" on a cylinder".to_string(),
                    "a cylinder's `radius` and `length` only (a `size` is a box's)",
                    "remove `size`, giving the cylinder's `radius` and `length`, or set `type` to \"box\"",
                ));
            }
            let radius = num(o.req("radius", "a cylinder's radius (m)")?, &o.at("radius"))?;
            let length = num(
                o.req("length", "a cylinder's length along its axis (m)")?,
                &o.at("length"),
            )?;
            Solid::Cylinder { radius, length }
        }
        _ => {
            return Err(SceneError::value(
                &o.at("type"),
                ty,
                "\"box\" or \"cylinder\" (a \"sphere\" is a later addition)",
            )
            .adjusted("set `type` to \"box\" or \"cylinder\""));
        }
    };
    let (mut position, mut quaternion, mut offset) = ([0.0; 3], [0.0, 0.0, 0.0, 1.0], false);
    if let Some(x) = o.get("offset") {
        let off = Obj::of(
            x,
            o.at("offset"),
            "a shape's offset {\"position\", \"quaternion\"}",
        )?;
        unlisted(
            off.kv,
            &off.path,
            &["position", "quaternion"],
            "shape's offset",
        )?;
        if let Some(p) = off.get("position") {
            position = vec3(p, &off.at("position"))?;
        }
        if let Some(q) = off.get("quaternion") {
            let what = "four numbers [x, y, z, w]";
            let n = nums(q, &off.at("quaternion"), Some(4), what)?;
            quaternion = [n[0], n[1], n[2], n[3]];
        }
        offset = true;
    }
    Ok(BodyShape {
        solid,
        position,
        quaternion,
        offset,
    })
}

fn cable(v: &Json, path: Path) -> Result<Cable, SceneError> {
    let o = Obj::of(v, path, "a cable")?;
    let points = match o.req("points", "the route as laid, [[x, y, z], ...]")? {
        Json::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, p)| vec3(p, &o.at("points").item(i, None)))
            .collect::<Result<_, _>>()?,
        x => {
            return Err(SceneError::value(
                &o.at("points"),
                x,
                "the route as laid, [[x, y, z], ...]",
            ));
        }
    };
    let pretension = match o.req("pretension", "a tension (N) or [[s, T], ...]")? {
        t @ Json::Array(_) => CablePretension::Table(
            table(t, &o.at("pretension"), 2, "[[s, T], ...]")?
                .into_iter()
                .map(|r| [r[0], r[1]])
                .collect(),
        ),
        t => CablePretension::Uniform(crate::read::num(t, &o.at("pretension"))?),
    };
    Ok(Cable {
        name: o.string("name")?,
        points,
        diameter: o.f64("diameter")?,
        ea: o.f64("EA")?,
        density: o.f64("density")?,
        material: o.string("material")?,
        features: o.get("features").cloned().unwrap_or(Json::Null),
        pretension,
        break_load: o.f64_opt("break_load")?,
        safety_factor: o.f64("safety_factor")?,
        slack: o.f64("slack")?,
        particles: boolean(&o, "particles"),
        drawn: o.get("drawn").cloned().unwrap_or(Json::Null),
        running_tension: o.f64_opt("running_tension")?,
    })
}

fn drive(v: &Json, path: Path) -> Result<Drive, SceneError> {
    let o = Obj::of(v, path, "a drive")?;
    let t = o.req("type", "a drive type")?;
    let kind = match t.as_str() {
        Some("angle") => DriveKind::Angle,
        Some("velocity") => DriveKind::Velocity,
        Some("motor") => DriveKind::Motor,
        _ => {
            return Err(SceneError::value(
                &o.at("type"),
                t,
                "a drive type: angle, velocity or motor",
            )
            .adjusted("set `type` to \"angle\", \"velocity\" or \"motor\""));
        }
    };
    let current = match o.some("current") {
        None => None,
        Some(c) => {
            let c = Obj::of(
                c,
                o.at("current"),
                "a motor's current line {i0, i_stall, limit}",
            )?;
            Some(MotorCurrent {
                i0: c.f64("i0")?,
                i_stall: c.f64("i_stall")?,
                limit: c.f64_opt("limit")?,
            })
        }
    };
    Ok(Drive {
        body: o.string("body")?,
        kind,
        on: o.string_opt("on")?,
        angle: rows2(&o, "angle", "[[t, angle], ...]")?,
        velocity: o.f64_opt("velocity")?,
        stall_torque: o.f64_opt("stall_torque")?,
        noload_speed: o.f64_opt("noload_speed")?,
        duty: rows2(&o, "duty", "[[t, duty], ...]")?,
        torque_limit: o.f64_opt("torque_limit")?,
        current,
        stall_window: o.f64_opt("stall_window")?,
        stall_fraction: o.f64("stall_fraction")?,
    })
}

fn scenario(v: &Json, path: Path) -> Result<Scenario, SceneError> {
    let o = Obj::of(v, path, "the scenario")?;
    let loads = o
        .list("loads", "loads {body, point, force}")?
        .into_iter()
        .map(|(p, l)| {
            let l = Obj::of(l, p, "a load {body, point, force}")?;
            let what = "[[t, fx, fy, fz], ...] (N, world)";
            let force = table(l.req("force", what)?, &l.at("force"), 4, what)?;
            Ok(Load {
                body: l.string("body")?,
                // ld.get("point", b.com): absent the com, null refused
                point: l.vec3_strict("point")?,
                force: force
                    .into_iter()
                    .map(|r| [r[0], r[1], r[2], r[3]])
                    .collect(),
            })
        })
        .collect::<Result<_, SceneError>>()?;
    let stops = o
        .list("stops", "stops {body_a, face_a, body_b, face_b}")?
        .into_iter()
        .map(|(p, s)| {
            let s = Obj::of(s, p, "a stop {body_a, face_a, body_b, face_b}")?;
            Ok(Stop {
                body_a: s.string("body_a")?,
                face_a: s.string("face_a")?,
                body_b: s.string("body_b")?,
                face_b: s.string("face_b")?,
                // rung AH.3 (1.23.0): a stop's display fields, null refused as a contact's `mu`
                // is (a stop's other keys are kept unread, as Python kept them)
                looks: looks_of(&s, &["depth", "color"])?,
            })
        })
        .collect::<Result<_, SceneError>>()?;
    let contacts = contacts(&o)?;
    Ok(Scenario {
        gravity: o.vec3("gravity")?,
        duration: o.f64("duration")?,
        output_rate: o.f64("output_rate")?,
        loads,
        expect: o.get("expect").cloned().unwrap_or(Json::Null),
        taut: o.get("taut").cloned().unwrap_or(Json::Null),
        stops,
        contacts,
    })
}

/// The scenario's contacts (rung Y.2, 1.15.0): each an object of the
/// fields the format's table lists for `scenario.contacts[]` (any other
/// refused, as the tendons section's are since rung M.6), its names
/// strings, its `mu` a number when given (null refused: left out, it is
/// the friction table's); the names unique among the contacts.  What needs
/// the bodies (each name a body and one guide of it, the kinds, the pair,
/// the geometry) is the validator's.
fn contacts(o: &Obj) -> Result<Vec<Contact>, SceneError> {
    let names: Vec<&str> = crate::format::FIELDS
        .iter()
        .filter(|f| crate::format::section_of(f.path) == "scenario.contacts[]")
        .map(|f| crate::format::name_of(f.path))
        .collect();
    let out: Vec<Contact> = o
        .list(
            "contacts",
            "contacts {name, body_a, guide_a, body_b, guide_b, mu}",
        )?
        .into_iter()
        .map(|(p, c)| {
            let c = Obj::of(
                c,
                p,
                "a contact {name, body_a, guide_a, body_b, guide_b, mu}",
            )?;
            unlisted(c.kv, &c.path, &names, "contact")?;
            Ok(Contact {
                name: c.string("name")?,
                body_a: c.string("body_a")?,
                guide_a: c.string("guide_a")?,
                body_b: c.string("body_b")?,
                guide_b: c.string("guide_b")?,
                mu: c.f64_strict("mu")?,
                looks: looks_of(&c, &["color"])?,
            })
        })
        .collect::<Result<_, SceneError>>()?;
    let mut seen = std::collections::HashSet::new();
    if let Some((i, c)) = out
        .iter()
        .enumerate()
        .find(|(_, c)| !seen.insert(c.name.as_str()))
    {
        return Err(SceneError::new(
            &o.at("contacts").item(i, Some(&c.name)).key("name"),
            format!("{:?}, a second time", c.name),
            "a name unique among the contacts (outputs and events name a contact by it)",
            format!("rename this contact or the earlier {:?}", c.name),
        ));
    }
    Ok(out)
}

fn solver(v: &Json, path: Path) -> Result<SolverSettings, SceneError> {
    let o = Obj::of(v, path, "the solver settings")?;
    let i = |k: &str| int(o.req(k, "an integer")?, &o.at(k));
    Ok(SolverSettings {
        spacing: o.f64("spacing")?,
        substep: o.f64("substep")?,
        iterations: i("iterations")?,
        contact_margin: o.f64("contact_margin")?,
        penetration_target: o.f64("penetration_target")?,
        slack_tension: o.f64("slack_tension")?,
        damping: o.f64("damping")?,
        damping_until: o.f64_opt("damping_until")?,
        theta: o.f64("theta")?,
        beta_damping: o.f64("beta_damping")?,
        release_margin: o.f64("release_margin")?,
        friction_iterations: i("friction_iterations")?,
        lay_forces: boolean(&o, "lay_forces"),
        crease: boolean(&o, "crease"),
        wrap: boolean(&o, "wrap"),
        lay_settle: i("lay_settle")?,
        adaptive: o.get("adaptive").cloned().unwrap_or(Json::Null),
        mode: mode(&o)?,
        step: o.f64_opt("step")?,
        newton_tol: o.f64_opt("newton_tol")?,
        newton_max: o.int_opt("newton_max")?,
    })
}

fn friction(v: &Json, path: &Path) -> Result<Vec<Friction>, SceneError> {
    let what = "[material, material, mu]";
    let Json::Array(rows) = v else {
        return Err(SceneError::value(
            path,
            v,
            format!("a friction table [{what}, ...]"),
        ));
    };
    rows.iter()
        .enumerate()
        .map(|(i, r)| {
            let p = path.item(i, None);
            match r {
                Json::Array(x) if x.len() == 3 => Ok(Friction {
                    a: string(&x[0], &p.item(0, None))?,
                    b: string(&x[1], &p.item(1, None))?,
                    mu: crate::read::num(&x[2], &p.item(2, None))?,
                }),
                _ => Err(SceneError::value(&p, r, what)),
            }
        })
        .collect()
}

fn list_of<T>(
    d: &Obj,
    key: &str,
    what: &str,
    f: fn(&Json, Path) -> Result<T, SceneError>,
) -> Result<Vec<T>, SceneError> {
    d.list(key, what)?
        .into_iter()
        .map(|(p, v)| f(v, p))
        .collect()
}

impl Scene {
    /// Loads the scene file at `path` (`Scene.load`): parses it, makes the
    /// document Python would write, reads and checks the model.
    ///
    /// # Errors
    ///
    /// The file cannot be read, is not JSON, or a field is wrong; the error names the file and the
    /// field's path.
    pub fn load(path: impl AsRef<FsPath>) -> Result<Scene, SceneError> {
        let path = path.as_ref();
        let shown = path.display().to_string();
        let text = std::fs::read(path).map_err(|e| {
            SceneError::new(
                &Path::root(),
                format!("the file could not be read ({e})"),
                "a scene file",
                "give the path of a scene file that exists and can be read",
            )
            .in_file(&shown)
        })?;
        let text = String::from_utf8(text).map_err(|e| {
            SceneError::new(
                &Path::root(),
                format!("bytes that are not UTF-8 ({e})"),
                "a UTF-8 JSON file",
                "save the file as UTF-8",
            )
            .in_file(&shown)
        })?;
        Scene::parse(&text, Some(path.to_path_buf())).map_err(|e| e.in_file(&shown))
    }

    /// Reads a scene from its JSON text (`path`: where it is said to be
    /// from, for its meshes).
    ///
    /// # Errors
    ///
    /// Text that is not JSON, or a field that is wrong; the error names the field's path.
    pub fn parse(text: &str, path: Option<PathBuf>) -> Result<Scene, SceneError> {
        let d = json::loads(text).map_err(|e| {
            SceneError::new(
                &Path::root(),
                format!("text that is not JSON: {e}"),
                "a JSON object (a scene)",
                "correct the JSON at the place the parser names",
            )
        })?;
        Scene::from_json(&d, path)
    }

    /// Reads a scene from a parsed document as a file would hold it.
    ///
    /// # Errors
    ///
    /// A field that is missing, of the wrong type or out of range; the error names its path.
    pub fn from_json(d: &Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
        let (doc, read_version) = normalize(d)?;
        let mut s = Scene::from_doc(doc, path)?;
        s.read_version = read_version;
        Ok(s)
    }

    /// Reads the model from a written-form document (as [`Scene::doc`]
    /// gives it) and checks it.
    ///
    /// # Errors
    ///
    /// A field that is missing, of the wrong type or out of range; the error names its path.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn from_doc(doc: Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
        let d = Obj::of(&doc, Path::root(), "a scene")?;
        let get = |k: &str| d.get(k).cloned().unwrap_or(Json::Null);
        let tendons_raw = d.some("tendons").cloned();
        let mut s = Scene {
            path,
            read_version: d.int_opt("involve_scene")?.unwrap_or(0),
            friction: friction(&get("friction"), &d.at("friction"))?,
            bodies: list_of(&d, "bodies", "bodies", body)?,
            cables: list_of(&d, "cables", "cables", cable)?,
            drives: list_of(&d, "drives", "drives", drive)?,
            scenario: scenario(&get("scenario"), d.at("scenario"))?,
            solver: solver(&get("solver"), d.at("solver"))?,
            mesh_deflection: d.f64_opt("mesh_deflection")?,
            min_wall: d.f64_opt("min_wall")?,
            design_check: boolean(&d, "design_check"),
            acknowledged: d
                .list("acknowledged", "{region, reason}")?
                .into_iter()
                .map(|(p, a)| {
                    let a = Obj::of(a, p, "an acknowledged finding {region, reason}")?;
                    Ok(Acknowledged {
                        region: a.string("region")?,
                        reason: a.string_opt("reason")?,
                    })
                })
                .collect::<Result<_, SceneError>>()?,
            tendons: None,
            members: None,
            doc: Json::Null,
        };
        s.validate_g1()?;
        // tendon.validate: when there is a section, or the mode says tendon
        if tendons_raw.is_some() || s.solver.mode == Mode::Tendon {
            let p = d.at("tendons");
            let Some(t) = &tendons_raw else {
                return Err(
                    SceneError::missing(&p, "a tendons section (solver.mode is 'tendon')")
                        .adjusted(
                            "add a `tendons` section (its `cables` may be empty), or set \
                         `solver.mode` to \"dynamic\" or \"quasistatic\"",
                        ),
                );
            };
            // rung AN.4 (2.0.0's item 3): a section's `cables` may be empty or absent (until then
            // refused, "a tendons section with at least one cable", and a mechanism with no cord
            // carried a slack stay between two fixed bodies); a scene of bodies alone is refused
            // below ([`cordless`])
            if s.solver.mode != Mode::Tendon {
                let m = d.at("solver").key("mode");
                let found = d
                    .get("solver")
                    .and_then(|x| x.get("mode"))
                    .map_or("nothing".into(), Json::brief);
                return Err(SceneError::new(
                    &m,
                    found,
                    "\"tendon\" (a scene with tendons runs in the tendon mode)",
                    "set `solver.mode` to \"tendon\", or remove the `tendons` section",
                ));
            }
            let t_raw = t;
            let t = parse_tendons(t, &p, &s.bodies, &s.drives)?;
            // rung AC.2 (1.19.0): the tendon mode reads a free body (until then refused here,
            // "expected a tier-1 joint in the tendon mode"), and each joint of more than one
            // coordinate is given its mass and inertia; `Model::new` refuses each by name until
            // the step has its coordinates
            multi_masses(&s.bodies, &d.at("bodies"))?;
            cordless(&s, &t, t_raw, &p)?;
            s.tendons = Some(t);
        } else if let Some((i, b)) = s
            .bodies
            .iter()
            .enumerate()
            .find(|(_, b)| b.kind.is_multi() && b.kind != Kind::Free)
        {
            // rung AC.2 (1.19.0): a ball, a cylindrical joint and a universal are the tendon
            // mode's (the particle solver's `free` reads as it did)
            return Err(SceneError::new(
                &d.at("bodies").item(i, Some(&b.name)).key("kind"),
                format!("{:?} in a scene with no tendons section", b.kind.name()),
                "a ball, a cylindrical joint or a universal in the tendon mode only (a scene \
                 with a `tendons` section)",
                "change this body's `kind`, or add a `tendons` section and set `solver.mode` to \
                 \"tendon\"",
            ));
        }
        drives_on(&s.bodies, &s.drives, s.tendons.is_some(), &d.at("drives"))?;
        for (i, b) in s.bodies.iter().enumerate() {
            if b.kind.has_axis() && b.axis.is_none() {
                return Err(SceneError::missing(
                    &d.at("bodies").item(i, Some(&b.name)).key("axis"),
                    format!("an axis (world frame): a {} body has one", b.kind.name()),
                ));
            }
        }
        s.doc = doc;
        Ok(s)
    }

    /// Rung G.1's rules (`Scene.validate_g1`): a scene with guides
    /// declares the deflection its meshes were made at, and every stop
    /// names two face guides that exist.  (The mode and each guide are
    /// checked as they are read.)
    fn validate_g1(&self) -> Result<(), SceneError> {
        let root = Path::root();
        if self.bodies.iter().any(|b| !b.guides.is_empty())
            && !self.mesh_deflection.is_some_and(|m| m > 0.0)
        {
            return Err(SceneError::new(
                &root.key("mesh_deflection"),
                self.mesh_deflection
                    .map_or("nothing".to_string(), |m| m.to_string()),
                "the deflection the meshes were made at, > 0 (a scene with guides: guides_on_mesh floors each guide's derived deflection at it)",
                "set `mesh_deflection` to the deflection the meshes were made at, a number > 0",
            ));
        }
        for (i, st) in self.scenario.stops.iter().enumerate() {
            let p = root.key("scenario").key("stops").item(i, None);
            for (bk, b, fk, face) in [
                ("body_a", &st.body_a, "face_a", &st.face_a),
                ("body_b", &st.body_b, "face_b", &st.face_b),
            ] {
                let Some(body) = self.bodies.iter().find(|x| &x.name == b) else {
                    return Err(SceneError::new(
                        &p.key(bk),
                        format!("{b:?}"),
                        "the name of a body of the scene",
                        format!(
                            "set `{bk}` to one of the scene's bodies: {}",
                            crate::tendons::offered_bodies(
                                &self
                                    .bodies
                                    .iter()
                                    .map(|x| x.name.as_str())
                                    .collect::<Vec<_>>()
                            )
                        ),
                    ));
                };
                if !body
                    .guides
                    .iter()
                    .any(|g| g.name.as_deref() == Some(face.as_str()) && g.is_face())
                {
                    let faces: Vec<&str> = body
                        .guides
                        .iter()
                        .filter(|g| g.is_face())
                        .filter_map(|g| g.name.as_deref())
                        .collect();
                    return Err(SceneError::new(
                        &p.key(fk),
                        format!(
                            "{face:?} (body {b}'s face guides: {})",
                            if faces.is_empty() {
                                "none".into()
                            } else {
                                faces.join(", ")
                            }
                        ),
                        format!("the name of a face guide on body {b}"),
                        if faces.is_empty() {
                            format!("add a face guide named {face:?} to body {b}")
                        } else {
                            format!(
                                "set `{fk}` to one of {}, or add a face guide named {face:?} to \
                                 body {b}",
                                faces.join(", ")
                            )
                        },
                    ));
                }
            }
        }
        Ok(())
    }

    /// The written form: what Python's `to_dict` holds (see the module docs).
    #[must_use]
    pub fn doc(&self) -> &Json {
        &self.doc
    }

    /// The version this scene is written as: 3 with tendons, else 2.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a version number: an integer the reader has checked"
    )]
    pub fn version(&self) -> i64 {
        self.doc
            .get("involve_scene")
            .and_then(Json::as_f64)
            .map_or(0, |v| v as i64)
    }

    /// The scene as Python's `Scene.save` writes it: `json.dump(d, f,
    /// indent=1)`, no newline at the end.
    #[must_use]
    pub fn to_json(&self) -> String {
        json::dumps(&self.doc, &DumpOptions::scene())
    }

    /// Writes the scene to `path` as `Scene.save` does (its folder made if
    /// need be), and remembers the path.
    ///
    /// # Errors
    ///
    /// The folder or the file cannot be written.
    pub fn save(&mut self, path: impl AsRef<FsPath>) -> std::io::Result<()> {
        let path = path.as_ref();
        let abs = absolute(path);
        if let Some(dir) = abs.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.to_json())?;
        self.path = Some(path.to_path_buf());
        Ok(())
    }

    /// The body named `name` (`Scene.body`).
    #[must_use]
    pub fn body(&self, name: &str) -> Option<&Body> {
        self.bodies.iter().find(|b| b.name == name)
    }

    /// A law's friction coefficient (rung Z.2, 1.16.0): 0 without a `point`
    /// (the owner's ruling 4 (a) puts friction at the point, and the reader
    /// refuses a `mu` without one); else its `mu` when given, and the
    /// friction table's for its two bodies' materials when not, as a
    /// contact's ([`Scene::contact_mu`]).
    #[must_use]
    pub fn law_mu(&self, l: &crate::tendons::TendonLaw) -> f64 {
        if l.point.is_none() {
            return 0.0;
        }
        l.mu.unwrap_or_else(|| match (self.body(&l.body_a), self.body(&l.body_b)) {
            (Some(a), Some(b)) => self.mu(&a.material, &b.material),
            _ => 0.0,
        })
    }

    /// A contact's friction coefficient (rung Y.2; Y.0's section 11): its
    /// `mu` when given, else the friction table's for its two bodies'
    /// materials ([`Scene::mu`], 0 when the table has none); 0 for a body
    /// the scene does not have (the validator refuses that first).
    #[must_use]
    pub fn contact_mu(&self, c: &Contact) -> f64 {
        c.mu.unwrap_or_else(|| match (self.body(&c.body_a), self.body(&c.body_b)) {
            (Some(a), Some(b)) => self.mu(&a.material, &b.material),
            _ => 0.0,
        })
    }

    /// A contact's pair and its two guides: `None` when a body or a guide
    /// is not the scene's, a name is shared by several patches, or the
    /// kinds are not one of [`CONTACT_PAIRS`] (each refused by the
    /// validator, by name).
    #[must_use]
    pub fn contact_pair(&self, c: &Contact) -> Option<(ContactPair, &Guide, &Guide)> {
        let one = |body: &str, guide: &str| {
            let mut it = self
                .body(body)?
                .guides
                .iter()
                .filter(|g| g.name.as_deref() == Some(guide));
            let g = it.next()?;
            it.next().is_none().then_some(g)
        };
        let (a, b) = (one(&c.body_a, &c.guide_a)?, one(&c.body_b, &c.guide_b)?);
        Some((ContactPair::of(a.kind(), b.kind())?, a, b))
    }

    /// The friction coefficient between two materials (`Scene.mu`): the
    /// first entry naming the pair, either way round; 0 if none.
    #[must_use]
    pub fn mu(&self, a: &str, b: &str) -> f64 {
        for f in &self.friction {
            if (f.a == a && f.b == b) || (f.a == b && f.b == a) {
                return f.mu;
            }
        }
        0.0
    }

    /// Where a body's mesh is (`Scene.mesh_path`): its `mesh` joined to the
    /// folder of the scene file's absolute path (the working directory if
    /// the scene has no file), as `os.path.join(os.path.dirname(
    /// os.path.abspath(path)), mesh)` makes it.
    ///
    /// None for a scene read from a container ([`Scene::members`]): its
    /// meshes are members, not files, and are read with
    /// [`Scene::load_mesh`] / [`Scene::mesh_file_bytes`].
    pub fn mesh_path(&self, body: &Body) -> Option<PathBuf> {
        if self.members.is_some() {
            return None;
        }
        let mesh = body.mesh.as_ref()?;
        let base = match &self.path {
            Some(p) => absolute(p)
                .parent()
                .map(FsPath::to_path_buf)
                .unwrap_or_default(),
            None => std::env::current_dir().unwrap_or_default(),
        };
        Some(base.join(mesh))
    }

    /// A body's mesh as a message names it: its file's path, or
    /// `container[member]`; None for a body without a mesh.
    #[must_use]
    pub fn mesh_label(&self, body: &Body) -> Option<String> {
        match &self.members {
            Some(m) => body.mesh.as_ref().map(|n| m.label(n)),
            None => self.mesh_path(body).map(|p| p.display().to_string()),
        }
    }

    /// Whether a body has a mesh that is there: its file exists, or the
    /// container holds the member (a container missing one is refused when
    /// it is opened, so this is true for every mesh a container names).
    #[must_use]
    pub fn mesh_exists(&self, body: &Body) -> bool {
        match (&self.members, &body.mesh) {
            (Some(m), Some(n)) => m.0.has(n),
            (None, _) => self.mesh_path(body).is_some_and(|p| p.exists()),
            (Some(_), None) => false,
        }
    }

    /// The bytes of a body's mesh file (the file's, or the member's read
    /// into memory), None for a body without one.  Named `mesh_bytes` until
    /// rung AL.11, which gave that name to the meshes' sizing; nothing
    /// called it by the old name.
    #[must_use]
    pub fn mesh_file_bytes(&self, body: &Body) -> Option<Result<Vec<u8>, String>> {
        match &self.members {
            Some(m) => body.mesh.as_ref().map(|n| m.0.read(n)),
            None => self
                .mesh_path(body)
                .map(|p| std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))),
        }
    }

    /// Each body's mesh's bytes in memory once read and indexed (rung
    /// AL.11, 1.26.0's item 4), reckoned before any mesh is read: its
    /// facets ([`count_facets_file`] of its file, the header of a binary
    /// STL and the text of an ASCII one; [`count_facets`] of a container's
    /// member) times [`FACET_BYTES`], which derives the bytes a facet and
    /// its tree hold.  A body in `bodies` order, each mesh as often as
    /// bodies name it (the run reads it once a body).  A body whose mesh is
    /// not there, or cannot be read to be counted, is left out: the reader
    /// that follows refuses it by name ([`Scene::load_mesh`]), or, where
    /// no reader asks for it, it takes no memory.
    #[must_use]
    pub fn mesh_bytes(&self) -> Vec<MeshSize> {
        let mut sizes = Vec::new();
        for (i, b) in self.bodies.iter().enumerate() {
            if b.mesh.is_none() || !self.mesh_exists(b) {
                continue;
            }
            let facets = match (&self.members, &b.mesh) {
                (Some(m), Some(n)) => m.0.read(n).ok().map(|bytes| count_facets(&bytes)),
                _ => self.mesh_path(b).and_then(|p| count_facets_file(p).ok()),
            };
            if let Some(facets) = facets {
                sizes.push(MeshSize {
                    body: i,
                    facets,
                    bytes: facets.saturating_mul(FACET_BYTES),
                });
            }
        }
        sizes
    }

    /// A body's mesh read ([`load_stl_valid`] of its file, or
    /// [`read_stl_valid`] of the member's bytes, the error naming
    /// `container[member]`), None for a body without one.  The valid
    /// readers (rung V.3): a file that is not an STL, has no facets or a
    /// vertex that is not finite is refused by name, where trimesh read it
    /// as an empty or a spiked mesh.
    pub fn load_mesh(&self, body: &Body) -> Option<Result<Mesh, StlError>> {
        match &self.members {
            Some(m) => {
                let name = body.mesh.as_ref()?;
                let label = m.label(name);
                Some(match m.0.read(name) {
                    Ok(bytes) => read_stl_valid(&bytes).map_err(|mut e| {
                        e.file = Some(label);
                        e
                    }),
                    Err(e) => Err(StlError {
                        file: Some(label),
                        message: format!("could not be read: {e}"),
                        // the container opened and lists the member: a
                        // member that does not inflate is damaged bytes
                        cause: crate::stl::Cause::Data,
                    }),
                })
            }
            None => self.mesh_path(body).map(load_stl_valid),
        }
    }
}

/// `os.path.abspath`: joined to the working directory and normalised
/// lexically (`.` dropped, `..` taking off the part before it), without
/// resolving links.
#[must_use]
pub fn absolute(p: &FsPath) -> PathBuf {
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    let mut out = PathBuf::new();
    for c in joined.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c.as_os_str()),
        }
    }
    out
}
