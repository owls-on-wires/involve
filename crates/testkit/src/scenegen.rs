//! The invariant tester's scenes (rung AI.10, 1.24.0's item 9): valid tendon
//! scenes drawn from the format's grammar by a seeded generator, for
//! `crates/involve/tests/invariants.rs`, which runs each and holds it to
//! invariants that need no known answer (the energy balance, a closed cord's
//! rest length and material coordinate, the method's loss under h/2, the
//! events against the gaps, and forces perturbed within `newton_tol`
//! changing no event).
//!
//! The randomness is splitmix64 ([`SplitMix64`]: Steele, Lea and Flood's
//! generator with Vigna's constants), written here so no dependency is added
//! and `Cargo.lock` does not move; a scene is a pure function of its seed,
//! so a seed the test prints reproduces it on any machine.
//!
//! A scene is a fixed `Frame` and `Anchor` with a stand-in cord between them
//! (every tendon scene has a cord), and one to [`MAX_MODULES`] modules drawn
//! with replacement from [`Kind`]'s productions, each laid on its own line
//! [`SPACING`] apart so they share the step, the Newton solve and the energy
//! record but no geometry.  Each production is a mechanism the format
//! describes (`docs/scene-format.md`): a pendulum with a joint's Coulomb
//! drag, a slide held by a damped spring against its joint's friction, a
//! block pressed by a presser through a contact with friction, a pin lifted
//! off a face, two hinges in a lossy mesh, a belt on two pulleys under a
//! motor, a weight on a damped cord.  Its numbers are drawn within ranges
//! that keep the scene valid (`Scene::validate`, which the test checks
//! before it runs one) and the step resolving its fastest mode
//! (`omega h` well under 1).
//!
//! What it does not produce, on purpose (the rung's record, "documented
//! limits"): a catch (a contact or a coupling's band closing on a moving
//! body), a given motion's corner (a `velocity` or `angle` drive), a law, a
//! pin loop or a mesh.  The ladder's energy walk books a catch and a corner
//! as named jumps; without them the balance is held with none, the
//! strongest form of the bound.  So every contact is laid closed, and a
//! contact's event the generator makes is a close at the lay or an open.

use std::fmt::Write as _;

/// The most modules a scene holds (each its own small mechanism).
pub const MAX_MODULES: usize = 3;

/// The distance between two modules' lines (m, along y): far beyond every
/// production's reach, so no two modules touch.
pub const SPACING: f64 = 0.3;

/// Gravity's size (m/s^2), along -z in every scene.
pub const GRAVITY: f64 = 9.81;

/// The scene's step (s): every production's fastest mode is resolved at it
/// (the stiffest, a belt span on a light pulley, at `omega h` about 0.03).
pub const STEP: f64 = 1e-4;

/// splitmix64: a 64-bit state advanced by the golden gamma and mixed
/// (Steele, Lea and Flood 2014; the constants Vigna's reference uses).
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// A generator seeded with `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next 64 bits.
    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A uniform number in [0, 1): the top 53 bits over 2^53.
    pub fn unit(&mut self) -> f64 {
        let x = self.next_u64() >> 11;
        // 21 bits and 32 bits, each exact in f64, so the sum is exact
        let hi = f64::from(u32::try_from(x >> 32).unwrap_or(0));
        let lo = f64::from(u32::try_from(x & 0xffff_ffff).unwrap_or(0));
        (hi * 4_294_967_296.0 + lo) / 9_007_199_254_740_992.0
    }

    /// A uniform number in [lo, hi).
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// A uniform index below `n` (`n` > 0; 0 for `n` = 0).
    pub fn below(&mut self, n: usize) -> usize {
        let Ok(m) = u64::try_from(n) else { return 0 };
        if m == 0 {
            return 0;
        }
        usize::try_from(self.next_u64() % m).unwrap_or(0)
    }

    /// True with probability `p`.
    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
}

/// The seed of the `k`-th scene of a run seeded with `seed`: splitmix64's
/// `k`-th output, so each scene is reproduced alone from its own seed (the
/// exhibit's folder name).
#[must_use]
pub fn scene_seed(seed: u64, k: u64) -> u64 {
    let mut g = SplitMix64::new(seed.wrapping_add(k.wrapping_mul(0x9e37_79b9_7f4a_7c15)));
    g.next_u64()
}

/// A production of the grammar: one module's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A hinged pendulum, its centre of mass off the axis, with a joint's
    /// Coulomb `drag` or none.
    Swing,
    /// A slide on a horizontal axis held by a damped spring to the world,
    /// with its joint's `mu` against the world.
    SpringSlide,
    /// A block on a horizontal slide under a presser on a vertical slide,
    /// laid touching, a contact with friction between them; a spring pulls
    /// the block.
    Press,
    /// A pin on a vertical slide seated on a fixed face, lifted off it by a
    /// load that rises past its weight (a contact that opens).
    Lift,
    /// Two hinges coupled at a ratio, the driver a pendulum, the mesh's
    /// efficiency 1 or under.
    Gears,
    /// A closed cord on two hinged pulleys, a motor's duty ramped from 0 on
    /// the small one.
    Belt,
    /// A slide on a vertical axis hung by an open damped cord.
    Hang,
}

/// Every production, in the order the generator draws from.
pub const KINDS: [Kind; 7] = [
    Kind::Swing,
    Kind::SpringSlide,
    Kind::Press,
    Kind::Lift,
    Kind::Gears,
    Kind::Belt,
    Kind::Hang,
];

impl Kind {
    /// The production's name, as the test prints it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Swing => "swing",
            Self::SpringSlide => "spring_slide",
            Self::Press => "press",
            Self::Lift => "lift",
            Self::Gears => "gears",
            Self::Belt => "belt",
            Self::Hang => "hang",
        }
    }
}

/// One module: its kind and its drawn numbers (each production reads its
/// own, in its own order; `p` is the module's whole draw).
#[derive(Clone, Debug)]
struct Module {
    kind: Kind,
    p: Vec<f64>,
}

/// One of the metamorphic run's loads: a body, a point of it (its own
/// frame) and the load's unit direction (the world's).
///
/// Placed where the load has a lever on the body's own coordinate (rung
/// AI.10's second attempt, the verifier's defect 1: a load at the centre of
/// mass of a pulley, which the tendon mode takes at its origin on the axis,
/// has no moment, and 128 of the 500 perturbed runs were their base runs):
/// a slide's along its axis, at its origin; a hinge's at a point off its
/// axis at the body's own scale (a pendulum's arm, a pulley's radius),
/// across the lever, so its moment at the lay is the load times that lever.
#[derive(Clone, Debug, PartialEq)]
pub struct Perturb {
    /// The body loaded.
    pub body: String,
    /// The point loaded, in the body's frame (m).
    pub point: [f64; 3],
    /// The load's unit direction, in the world.
    pub dir: [f64; 3],
}

/// A generated scene: its seed, its modules, its duration, and the loads
/// the metamorphic run adds.
#[derive(Clone, Debug)]
pub struct Generated {
    /// The scene's own seed (`scene_seed`'s), the exhibit's folder name.
    pub seed: u64,
    modules: Vec<Module>,
    /// The run's duration (s).
    pub duration: f64,
    /// The metamorphic run's loads: one a module, on one of its moving
    /// bodies drawn, so every module's events are under the check (modules
    /// share no geometry: a load on one cannot move another).
    pub perturb: Vec<Perturb>,
}

/// How a scene is rendered: as drawn, at its step divided, or with the
/// metamorphic load of `size` N added.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Variant {
    /// The scene as drawn, at [`STEP`].
    Base,
    /// At [`STEP`] over this divisor (2 and 4: the refinement's runs).
    Refined(u32),
    /// At [`STEP`], with a constant load of this many newtons at each of
    /// `Generated::perturb`'s points along its direction.
    Perturbed(f64),
}

/// A number as JSON: Rust's shortest round-trip form (`1e-5`, `0.1`).
fn n(x: f64) -> String {
    format!("{x:?}")
}

/// A point or a vector as JSON.
fn v(a: [f64; 3]) -> String {
    format!("[{}, {}, {}]", n(a[0]), n(a[1]), n(a[2]))
}

/// A diagonal inertia (kg m^2) as JSON.
fn inertia(i: f64) -> String {
    format!("[[{0}, 0, 0], [0, {0}, 0], [0, 0, {0}]]", n(i))
}

/// What a module adds to each list of the scene.
#[derive(Default)]
struct Parts {
    bodies: Vec<String>,
    drives: Vec<String>,
    loads: Vec<String>,
    contacts: Vec<String>,
    cables: Vec<String>,
    joints: Vec<String>,
    springs: Vec<String>,
    couplings: Vec<String>,
    /// The belt's friction pair's mu, where a belt is drawn.
    belt_mu: Option<f64>,
    /// The bodies that move, each with the point and direction a load on
    /// it is placed at (the metamorphic load's candidates; [`Perturb`]).
    moving: Vec<([f64; 3], [f64; 3], String)>,
}

/// A slide's load: at its origin, along its axis `axis`.
fn along(name: &str, axis: [f64; 3]) -> ([f64; 3], [f64; 3], String) {
    ([0.0; 3], axis, name.to_string())
}

/// A hinge's load (every generated hinge turns about the world's y through
/// its origin): at `lever` along its x, across the lever along z, so its
/// moment about the axis at the lay is the load times `lever`.
fn across(name: &str, lever: f64) -> ([f64; 3], [f64; 3], String) {
    ([lever, 0.0, 0.0], [0.0, 0.0, 1.0], name.to_string())
}

impl Generated {
    /// The scene of seed `seed`: its modules, numbers and duration drawn.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut g = SplitMix64::new(seed);
        let count = 1 + g.below(MAX_MODULES);
        let modules: Vec<Module> = (0..count)
            .map(|_| {
                let kind = KINDS[g.below(KINDS.len())];
                // every production reads at most this many numbers
                let p = (0..12).map(|_| g.unit()).collect();
                Module { kind, p }
            })
            .collect();
        let duration = (g.range(0.1, 0.3) * 1000.0).round() / 1000.0;
        // the loads are drawn after every module and the duration, so the
        // scenes (and their runs but the perturbed one) are attempt 1's
        let perturb = modules
            .iter()
            .enumerate()
            .map(|(k, m)| {
                let mut parts = Parts::default();
                m.render(k, duration, &mut parts);
                let (point, dir, body) = parts.moving[g.below(parts.moving.len())].clone();
                let sign = if g.chance(0.5) { 1.0 } else { -1.0 };
                Perturb {
                    body,
                    point,
                    // a zero component stays 0, not -0 (the scene text reads plainer)
                    dir: dir.map(|c| if c == 0.0 { 0.0 } else { sign * c }),
                }
            })
            .collect();
        Self {
            seed,
            modules,
            duration,
            perturb,
        }
    }

    /// The modules' production names, in the scene's order.
    #[must_use]
    pub fn kinds(&self) -> Vec<&'static str> {
        self.modules.iter().map(|m| m.kind.name()).collect()
    }

    /// The scene's JSON text for `variant`.
    #[must_use]
    pub fn json(&self, variant: Variant) -> String {
        let mut parts = Parts::default();
        for (k, m) in self.modules.iter().enumerate() {
            m.render(k, self.duration, &mut parts);
        }
        let t = self.duration;
        if let Variant::Perturbed(size) = variant {
            for p in &self.perturb {
                let f = p.dir.map(|c| c * size);
                parts.loads.push(format!(
                    r#"{{"body": "{}", "point": {}, "force": [[0, {}, {}, {}], [{}, {}, {}, {}]]}}"#,
                    p.body,
                    v(p.point),
                    n(f[0]),
                    n(f[1]),
                    n(f[2]),
                    n(t),
                    n(f[0]),
                    n(f[1]),
                    n(f[2])
                ));
            }
        }
        let step = match variant {
            Variant::Refined(d) => STEP / f64::from(d),
            _ => STEP,
        };
        let mut bodies = vec![
            r#"{"name": "Frame", "kind": "fixed"}"#.to_string(),
            r#"{"name": "Anchor", "kind": "fixed", "position": [0, -0.5, 0]}"#.to_string(),
        ];
        bodies.extend(parts.bodies);
        let mut cables = vec![
            r#"{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05, "nodes": [{"type": "end", "body": "Frame", "point": [0, -0.2, 0.1]}, {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}"#
                .to_string(),
        ];
        cables.extend(parts.cables);
        let list = |xs: &[String]| format!("[\n    {}\n  ]", xs.join(",\n    "));
        let mut s = String::from("{\n  \"involve_scene\": 16,\n");
        if !parts.contacts.is_empty() {
            // a scene with guides gives the deflection its meshes were made at
            // (the reader refuses one without); these have no mesh, so the
            // ladder's own value (contact_border_drop's)
            s.push_str("  \"mesh_deflection\": 1e-05,\n");
        }
        if let Some(mu) = parts.belt_mu {
            let _ = writeln!(s, "  \"friction\": [[\"belt\", \"rubber\", {}]],", n(mu));
        }
        let _ = writeln!(s, "  \"bodies\": {},", list(&bodies));
        if !parts.drives.is_empty() {
            let _ = writeln!(s, "  \"drives\": {},", list(&parts.drives));
        }
        let _ = write!(
            s,
            "  \"scenario\": {{\"gravity\": [0, 0, {}], \"duration\": {}, \"output_rate\": 1000",
            n(-GRAVITY),
            n(t)
        );
        if !parts.loads.is_empty() {
            let _ = write!(s, ",\n  \"loads\": {}", list(&parts.loads));
        }
        if !parts.contacts.is_empty() {
            let _ = write!(s, ",\n  \"contacts\": {}", list(&parts.contacts));
        }
        s.push_str("},\n  \"solver\": {\"mode\": \"tendon\"},\n  \"tendons\": {\n");
        let _ = write!(s, "  \"cables\": {}", list(&cables));
        for (key, xs) in [
            ("joints", &parts.joints),
            ("springs", &parts.springs),
            ("couplings", &parts.couplings),
        ] {
            if !xs.is_empty() {
                let _ = write!(s, ",\n  \"{key}\": {}", list(xs));
            }
        }
        let _ = write!(
            s,
            ",\n  \"settings\": {{\"step\": {}}}\n  }}\n}}\n",
            n(step)
        );
        s
    }
}

impl Module {
    /// Adds the module's bodies, elements and moving bodies to `out`, laid
    /// on line `k` (y = `SPACING` k); `t` is the run's duration.
    #[expect(
        clippy::too_many_lines,
        clippy::many_single_char_names,
        clippy::similar_names,
        reason = "one arm a production, each read beside its own numbers, named as a mechanism's \
                  quantities are (m, k, t, y; a belt's small and large pulleys and their stall)"
    )]
    fn render(&self, k: usize, t: f64, out: &mut Parts) {
        let p = &self.p;
        let at = |i: usize, lo: f64, hi: f64| lo + (hi - lo) * p[i];
        let y = SPACING * f64::from(u32::try_from(k + 1).unwrap_or(1));
        let pre = format!("M{k}");
        let g = GRAVITY;
        match self.kind {
            Kind::Swing => {
                let (m, arm, phi) = (at(0, 0.02, 0.2), at(1, 0.03, 0.12), at(2, 0.3, 1.2));
                let name = format!("{pre}Bob");
                out.bodies.push(format!(
                    r#"{{"name": "{name}", "kind": "hinge", "position": {}, "axis": [0, 1, 0], "mass": {}, "com": {}, "inertia": {}}}"#,
                    v([0.0, y, 0.0]),
                    n(m),
                    v([arm * phi.sin(), 0.0, -arm * phi.cos()]),
                    inertia(0.05 * m * arm * arm)
                ));
                if p[3] < 0.6 {
                    // a drag of up to half the swing's largest gravity moment:
                    // it stops the swing within the run on some draws
                    let drag = at(4, 0.02, 0.5) * m * g * arm;
                    out.joints
                        .push(format!(r#"{{"body": "{name}", "drag": {}}}"#, n(drag)));
                }
                out.moving.push(across(&name, arm));
            }
            Kind::SpringSlide => {
                let (m, kk, mu) = (at(0, 0.05, 0.3), at(1, 50.0, 500.0), at(2, 0.05, 0.5));
                // the spring's pull at the lay, 0.5 to 3 times the joint's
                // friction bound mu m g: some draws stick at once, some slide;
                // its stretch at most 0.4 of its length, so the cart never
                // reaches the spring's world end
                let len = 0.1;
                let pull = (at(3, 0.5, 3.0) * mu * m * g).min(0.4 * kk * len);
                let c = at(4, 0.0, 0.2) * 2.0 * (kk * m).sqrt();
                let name = format!("{pre}Cart");
                out.bodies.push(format!(
                    r#"{{"name": "{name}", "kind": "slide", "position": {}, "axis": [1, 0, 0], "mass": {}}}"#,
                    v([0.0, y, 0.0]),
                    n(m)
                ));
                out.springs.push(format!(
                    r#"{{"name": "{pre}spring", "body_a": "{name}", "point_a": [0, 0, 0], "point_b": {}, "stiffness": {}, "damping": {}, "rest_length": {}}}"#,
                    v([-len, y, 0.0]),
                    n(kk),
                    n(c),
                    n(len - pull / kk)
                ));
                out.joints
                    .push(format!(r#"{{"body": "{name}", "mu": {}}}"#, n(mu)));
                out.moving.push(along(&name, [1.0, 0.0, 0.0]));
            }
            Kind::Press => {
                let (mb, mp, mu) = (at(0, 0.1, 0.5), at(1, 0.02, 0.1), at(2, 0.05, 0.5));
                let press = at(3, 1.0, 10.0);
                let mu_j = at(4, 0.0, 0.3);
                let kk = at(5, 100.0, 1000.0);
                // the bound the block's spring meets: the contact's mu and the
                // joint's under the press and the weights
                let bound = mu * (press + mp * g) + mu_j * (press + (mp + mb) * g);
                // its pull 0.3 to 2 times that, its stretch at most 0.02 m so
                // the nose stays on the block's face (0.1 m either way)
                let pull = (at(6, 0.3, 2.0) * bound).min(0.02 * kk);
                let len = 0.05;
                let (block, presser) = (format!("{pre}Block"), format!("{pre}Presser"));
                out.bodies.push(format!(
                    r#"{{"name": "{block}", "kind": "slide", "position": {}, "axis": [1, 0, 0], "mass": {}, "guides": [{{"kind": "face", "name": "top", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0], "u0": -0.1, "u1": 0.1, "v0": -0.008, "v1": 0.008}}]}}"#,
                    v([0.0, y, 0.0]),
                    n(mb)
                ));
                out.bodies.push(format!(
                    r#"{{"name": "{presser}", "kind": "slide", "position": {}, "axis": [0, 0, 1], "mass": {}, "guides": [{{"kind": "face", "name": "nose", "point": [0, 0, 0], "normal": [0, 0, -1], "u": [1, 0, 0], "u0": -0.002, "u1": 0.002, "v0": -0.002, "v1": 0.002}}]}}"#,
                    v([0.0, y, 0.0]),
                    n(mp)
                ));
                out.loads.push(format!(
                    r#"{{"body": "{presser}", "force": [[0, 0, 0, {0}], [{1}, 0, 0, {0}]]}}"#,
                    n(-press),
                    n(t)
                ));
                out.contacts.push(format!(
                    r#"{{"name": "{pre}press", "body_a": "{presser}", "guide_a": "nose", "body_b": "{block}", "guide_b": "top", "mu": {}}}"#,
                    n(mu)
                ));
                out.springs.push(format!(
                    r#"{{"name": "{pre}pull", "body_a": "{block}", "point_a": [0, 0, 0], "point_b": {}, "stiffness": {}, "damping": {}, "rest_length": {}}}"#,
                    v([len, y, 0.0]),
                    n(kk),
                    n(at(7, 0.0, 0.2) * 2.0 * (kk * mb).sqrt()),
                    n(len - pull / kk)
                ));
                if mu_j > 0.0 {
                    out.joints
                        .push(format!(r#"{{"body": "{block}", "mu": {}}}"#, n(mu_j)));
                }
                out.moving.push(along(&block, [1.0, 0.0, 0.0]));
                out.moving.push(along(&presser, [0.0, 0.0, 1.0]));
            }
            Kind::Lift => {
                let m = at(0, 0.01, 0.1);
                // the load rises from 0 to 1.5 to 3 times the weight over the
                // run: the pin lifts off between a third and two thirds in
                let peak = at(1, 1.5, 3.0) * m * g;
                let (base, pin) = (format!("{pre}Base"), format!("{pre}Pin"));
                out.bodies.push(format!(
                    r#"{{"name": "{base}", "kind": "fixed", "position": {}, "guides": [{{"kind": "face", "name": "top", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}}]}}"#,
                    v([0.0, y, 0.0])
                ));
                out.bodies.push(format!(
                    r#"{{"name": "{pin}", "kind": "slide", "position": {}, "axis": [0, 0, 1], "mass": {}, "guides": [{{"kind": "face", "name": "tip", "point": [0, 0, 0], "normal": [0, 0, -1], "u": [1, 0, 0], "u0": -0.001, "u1": 0.001, "v0": -0.001, "v1": 0.001}}]}}"#,
                    v([0.0, y, 0.0]),
                    n(m)
                ));
                out.loads.push(format!(
                    r#"{{"body": "{pin}", "force": [[0, 0, 0, 0], [{}, 0, 0, {}]]}}"#,
                    n(t),
                    n(peak)
                ));
                out.contacts.push(format!(
                    r#"{{"name": "{pre}seat", "body_a": "{pin}", "guide_a": "tip", "body_b": "{base}", "guide_b": "top", "mu": {}}}"#,
                    n(at(2, 0.0, 0.5))
                ));
                out.moving.push(along(&pin, [0.0, 0.0, 1.0]));
            }
            Kind::Gears => {
                let (m, arm, phi) = (at(0, 0.02, 0.2), at(1, 0.03, 0.1), at(2, 0.3, 1.2));
                let size = at(3, 0.3, 3.0);
                let ratio = if p[4] < 0.5 { -size } else { size };
                let eff = if p[5] < 0.4 { 1.0 } else { at(6, 0.7, 0.98) };
                let i2 = at(7, 0.2, 2.0) * 0.05 * m * arm * arm;
                let (a, b) = (format!("{pre}Driver"), format!("{pre}Follower"));
                out.bodies.push(format!(
                    r#"{{"name": "{a}", "kind": "hinge", "position": {}, "axis": [0, 1, 0], "mass": {}, "com": {}, "inertia": {}}}"#,
                    v([0.0, y, 0.0]),
                    n(m),
                    v([arm * phi.sin(), 0.0, -arm * phi.cos()]),
                    inertia(0.05 * m * arm * arm)
                ));
                out.bodies.push(format!(
                    r#"{{"name": "{b}", "kind": "hinge", "position": {}, "axis": [0, 1, 0], "mass": {}, "inertia": {}}}"#,
                    v([0.05, y, 0.0]),
                    n(m),
                    inertia(i2)
                ));
                out.couplings.push(format!(
                    r#"{{"name": "{pre}mesh", "body_a": "{a}", "body_b": "{b}", "ratio": {}, "efficiency": {}}}"#,
                    n(ratio),
                    n(eff)
                ));
                out.moving.push(across(&a, arm));
                out.moving.push(across(&b, arm));
            }
            Kind::Belt => {
                let (r1, r2) = (at(0, 0.008, 0.015), at(1, 0.015, 0.03));
                let d = at(2, 0.06, 0.1);
                let (i1, i2) = (at(3, 0.5e-5, 2e-5), at(4, 2e-5, 2e-4));
                let ea = at(5, 1000.0, 3000.0);
                let pre_t = at(6, 5.0, 15.0);
                let stall = at(7, 0.02, 0.2);
                let duty = at(8, 0.3, 1.0);
                out.belt_mu = Some(at(9, 0.2, 0.5));
                let (small, large) = (format!("{pre}Small"), format!("{pre}Large"));
                for (name, x, i) in [(&small, 0.0, i1), (&large, d, i2)] {
                    out.bodies.push(format!(
                        r#"{{"name": "{name}", "kind": "hinge", "position": {}, "axis": [0, 1, 0], "mass": 0.05, "material": "rubber", "inertia": {}}}"#,
                        v([x, y, 0.0]),
                        inertia(i)
                    ));
                }
                out.drives.push(format!(
                    r#"{{"body": "{small}", "type": "motor", "stall_torque": {}, "noload_speed": 200, "duty": [[0, 0], [{}, {}]]}}"#,
                    n(stall),
                    n(t),
                    n(duty)
                ));
                out.cables.push(format!(
                    r#"{{"name": "{pre}belt", "closed": true, "EA": {}, "diameter": 0.001, "material": "belt", "damping": 0.002, "pretension": {}, "nodes": [{{"type": "wrap", "body": "{small}", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": {}}}, {{"type": "wrap", "body": "{large}", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": {}}}]}}"#,
                    n(ea),
                    n(pre_t),
                    n(r1),
                    n(r2)
                ));
                out.moving.push(across(&small, r1));
                out.moving.push(across(&large, r2));
            }
            Kind::Hang => {
                let (m, ea, len) = (at(0, 0.02, 0.2), at(1, 200.0, 2000.0), at(2, 0.05, 0.15));
                let damping = at(3, 0.0, 0.01);
                let name = format!("{pre}Weight");
                out.bodies.push(format!(
                    r#"{{"name": "{name}", "kind": "slide", "position": {}, "axis": [0, 0, 1], "mass": {}}}"#,
                    v([0.0, y, -len]),
                    n(m)
                ));
                out.cables.push(format!(
                    r#"{{"name": "{pre}cord", "EA": {}, "diameter": 0.001, "damping": {}, "nodes": [{{"type": "end", "body": "Frame", "point": {}}}, {{"type": "end", "body": "{name}", "point": [0, 0, 0]}}]}}"#,
                    n(ea),
                    n(damping),
                    v([0.0, y, 0.0])
                ));
                out.moving.push(along(&name, [0.0, 0.0, 1.0]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Generated, KINDS, SplitMix64, Variant, scene_seed};

    /// splitmix64's first outputs from seed 0, as Vigna's reference
    /// (`splitmix64.c`) prints them: the generator is the published one.
    #[test]
    fn splitmix64_is_the_reference_generator() {
        let mut g = SplitMix64::new(0);
        assert_eq!(g.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(g.next_u64(), 0x6e78_9e6a_a1b9_65f4);
        assert_eq!(g.next_u64(), 0x06c4_5d18_8009_454f);
    }

    /// A unit draw is in [0, 1) and a range draw within its bounds.
    #[test]
    fn draws_stay_in_their_ranges() {
        let mut g = SplitMix64::new(7);
        for _ in 0..10_000 {
            let u = g.unit();
            assert!((0.0..1.0).contains(&u), "{u}");
            let r = g.range(-2.0, 3.0);
            assert!((-2.0..3.0).contains(&r), "{r}");
            assert!(g.below(5) < 5);
        }
    }

    /// A scene is a function of its seed: the same text twice, another seed
    /// another text, and the variants differ only where they should.
    #[test]
    fn a_scene_is_its_seeds() {
        let a = Generated::new(scene_seed(1, 0));
        let b = Generated::new(scene_seed(1, 0));
        assert_eq!(a.json(Variant::Base), b.json(Variant::Base));
        assert_ne!(
            a.json(Variant::Base),
            Generated::new(scene_seed(1, 1)).json(Variant::Base)
        );
        assert!(a.json(Variant::Refined(2)).contains("\"step\": 5e-5"));
        assert!(a.json(Variant::Refined(4)).contains("\"step\": 2.5e-5"));
        assert!(a.json(Variant::Base).contains("\"step\": 0.0001"));
        let pert = a.json(Variant::Perturbed(5e-9));
        assert_eq!(a.perturb.len(), a.kinds().len(), "a load a module");
        for p in &a.perturb {
            assert!(pert.contains(&format!("\"body\": \"{}\", \"point\"", p.body)));
            let d = p.dir;
            assert!(((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() - 1.0).abs() < 1e-12);
        }
    }

    /// Every load has a lever on its body's coordinate (the verifier's defect
    /// 1 of attempt 1): a hinge's (every generated hinge turns about y
    /// through its origin) is off the axis and across it, its moment about y
    /// at the lay, `point x dir`'s y, at least a millimetre's lever; a
    /// slide's is along the slide's axis.  Over the first thousand scenes,
    /// so every production's bodies are met.
    #[test]
    fn every_load_has_a_lever() {
        for k in 0..1000 {
            let g = Generated::new(scene_seed(2026, k));
            let text = g.json(Variant::Base);
            for p in &g.perturb {
                let at = text.find(&format!("\"name\": \"{}\"", p.body)).unwrap_or(0);
                let decl = &text[at..text[at..].find('}').map_or(text.len(), |e| at + e)];
                let moment = p.point[2] * p.dir[0] - p.point[0] * p.dir[2];
                if decl.contains("\"hinge\"") {
                    assert!(moment.abs() >= 1e-3, "{}: {p:?}", g.seed);
                } else {
                    assert!(decl.contains("\"slide\""), "{}: {decl}", g.seed);
                    let along_x = decl.contains("\"axis\": [1, 0, 0]");
                    let along_z = decl.contains("\"axis\": [0, 0, 1]");
                    let on = if along_x { p.dir[0] } else { p.dir[2] };
                    assert!(along_x ^ along_z, "{}: {decl}", g.seed);
                    assert!((on.abs() - 1.0).abs() < 1e-15, "{}: {p:?} {decl}", g.seed);
                }
            }
        }
    }

    /// Over the first hundred seeds every production is drawn (the grammar
    /// is covered by a run of the size the test makes).
    #[test]
    fn every_production_is_drawn() {
        let mut seen = std::collections::BTreeSet::new();
        for k in 0..100 {
            for name in Generated::new(scene_seed(2026, k)).kinds() {
                seen.insert(name);
            }
        }
        assert_eq!(seen.len(), KINDS.len(), "{seen:?}");
    }
}
