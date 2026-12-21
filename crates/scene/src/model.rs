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
use crate::guides::Guide;
use crate::json::{self, DumpOptions, Json};
use crate::members::MemberSource;
use crate::stl::{
    FACET_BYTES, Mesh, StlError, count_facets, count_facets_file, load_stl_valid, read_stl_valid,
};
use crate::tendons::{Looks, Tendons};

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
    /// How its arrow is drawn (rung AN.11, 2.0.0's item 4): its `draw`
    /// and its `color` (the arrow's length is its force's share of the
    /// run's largest load).  No solver, check or output reads it.
    pub looks: crate::tendons::Looks,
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
    pub(crate) doc: Json,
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
        Scene::load_as(path.as_ref(), false)
    }

    /// Loads a scene file an input command was given (`run`, `check`,
    /// `pack`; rung AN.6, decision 9): [`Scene::load`], but a file of
    /// versions 1 to 18 is refused at `involve_scene` before it is read,
    /// with the remedy `involve migrate` ([`crate::migrate::refuse_earlier`]).
    /// A run's scene (the viewer's, an `.isim`'s) is read by
    /// [`Scene::load`], which reads every version.
    ///
    /// # Errors
    ///
    /// What [`Scene::load`] refuses, or an earlier version; the error names
    /// the file and the field.
    pub fn load_input(path: impl AsRef<FsPath>) -> Result<Scene, SceneError> {
        Scene::load_as(path.as_ref(), true)
    }

    /// [`Scene::load`] (`input` false) or [`Scene::load_input`] (true).
    fn load_as(path: &FsPath, input: bool) -> Result<Scene, SceneError> {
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
        let p = Some(path.to_path_buf());
        if input {
            Scene::parse_input(&text, p, &shown)
        } else {
            Scene::parse(&text, p)
        }
        .map_err(|e| e.in_file(&shown))
    }

    /// Reads a scene from its JSON text (`path`: where it is said to be
    /// from, for its meshes).
    ///
    /// # Errors
    ///
    /// Text that is not JSON, or a field that is wrong; the error names the field's path.
    pub fn parse(text: &str, path: Option<PathBuf>) -> Result<Scene, SceneError> {
        Scene::from_json(&Scene::json_of(text)?, path)
    }

    /// [`Scene::parse`] for an input command (rung AN.6, decision 9): a
    /// document of versions 1 to 18 is refused at `involve_scene` before it
    /// is read, its remedy `involve migrate FILE` (`file`: the scene file or
    /// container as the command was given it).
    ///
    /// # Errors
    ///
    /// Text that is not JSON, an earlier version, or a field that is wrong;
    /// the error names the field's path.
    pub fn parse_input(text: &str, path: Option<PathBuf>, file: &str) -> Result<Scene, SceneError> {
        let d = Scene::json_of(text)?;
        crate::migrate::refuse_earlier(&d, file)?;
        let s = Scene::from_json(&d, path)?;
        s.runnable_as(&d)?;
        Ok(s)
    }

    /// The input commands' refusal of a scene with nothing to run (rung
    /// AN.7, moved here from the reader): a scene of bodies alone, no cord,
    /// drive or other element, is refused at `cords` with
    /// [`crate::NOTHING_TO_RUN`].  The reader of version 19 takes such a
    /// scene (`involve guides`' own scene of one body is one), as a parser
    /// takes a program with no entry point and the linker refuses it.
    /// [`Scene::parse_input`] (so `run`, `check`, `pack` and an `.iscene`
    /// given to them) calls it; a scene of versions 1 to 18 was refused so
    /// as it was read.
    ///
    /// # Errors
    ///
    /// The scene has bodies alone.
    pub fn runnable(&self) -> Result<(), SceneError> {
        self.runnable_as(&self.doc)
    }

    /// [`Scene::runnable`], the refusal's `found` read from `raw`, the
    /// document as given (an empty `cords` list is written as nothing, and
    /// the refusal says what the file said: `[]`).
    ///
    /// # Errors
    ///
    /// The scene has bodies alone.
    pub fn runnable_as(&self, raw: &Json) -> Result<(), SceneError> {
        let Some(t) = &self.tendons else {
            return Ok(());
        };
        if crate::legacy::has_something(self, t) {
            return Ok(());
        }
        Err(SceneError::new(
            &Path::root().key("cords"),
            raw.get("cords").map_or("nothing".into(), Json::brief),
            crate::NOTHING_TO_RUN,
            "add a cord to `cords`, a drive to `drives`, or another element (a joint entry, a \
             spring, a coupling, a pin, a slot, a law, a force law, a stop, a contact or a load)",
        ))
    }

    /// The scene's text parsed, refused as the reader refuses text that is
    /// not JSON.
    fn json_of(text: &str) -> Result<Json, SceneError> {
        json::loads(text).map_err(|e| {
            SceneError::new(
                &Path::root(),
                format!("text that is not JSON: {e}"),
                "a JSON object (a scene)",
                "correct the JSON at the place the parser names",
            )
        })
    }

    /// Reads a scene from a parsed document as a file would hold it.
    ///
    /// # Errors
    ///
    /// A field that is missing, of the wrong type or out of range; the error names its path.
    pub fn from_json(d: &Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
        crate::migrate::read_any(d, path)
    }

    /// Reads the model from a written-form document (as [`Scene::doc`]
    /// gives it) and checks it.
    ///
    /// # Errors
    ///
    /// A field that is missing, of the wrong type or out of range; the error names its path.
    pub fn from_doc(doc: Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
        if crate::migrate::is_current(&doc) {
            return crate::migrate::read_current(&doc, path);
        }
        Scene::from_legacy_doc(doc, path)
    }

    /// The written form: what Python's `to_dict` holds (see the module docs).
    #[must_use]
    pub fn doc(&self) -> &Json {
        &self.doc
    }

    /// The written form of versions 1 to 18 this scene means (rung AN.6):
    /// [`Scene::doc`] for a scene read as one of them, and for a scene read
    /// as version 19 the old written form its elements stand for (`tendons`,
    /// the scenario's `loads`, `stops` and `contacts`).  The viewer answers
    /// from it, so a migrated scene's responses are its old scene's, byte
    /// for byte (ground rule 4: the protocol only grows).
    #[must_use]
    pub fn legacy_doc(&self) -> std::borrow::Cow<'_, Json> {
        if self.read_version == crate::migrate::FORMAT_VERSION {
            std::borrow::Cow::Owned(crate::migrate::legacy_doc(&self.doc))
        } else {
            std::borrow::Cow::Borrowed(&self.doc)
        }
    }

    /// The version this scene is written as: [`crate::FORMAT_VERSION`],
    /// whatever it holds and whichever version it was read as (rung AN.5,
    /// 2.0.0's item 2: one version is written; [`crate::legacy::version`]
    /// is the one the old writer chose).
    #[must_use]
    pub fn version(&self) -> i64 {
        crate::migrate::FORMAT_VERSION
    }

    /// The scene as Involve writes it, version 19's layout
    /// ([`mod@crate::migrate`]'s module docs): `json.dump(d, f, indent=1)`'s
    /// form, no newline at the end.  A scene read as an earlier version is
    /// written in the new layout, its particle fields left out (rung AN.5;
    /// [`crate::legacy::written`] is the old writer's form).
    #[must_use]
    pub fn to_json(&self) -> String {
        if self.read_version == crate::migrate::FORMAT_VERSION {
            json::dumps(&self.doc, &DumpOptions::scene())
        } else {
            let doc = crate::migrate::written(&self.doc, &crate::migrate::Skip::default());
            json::dumps(&doc, &DumpOptions::scene())
        }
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
