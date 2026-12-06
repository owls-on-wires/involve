//! The joints' reactions (rung AA.3, 1.17.0; goal-v1.17.0's item 1,
//! `.external` rung AA.0's derivation, sections 3 and 4): after each
//! accepted step, the force and the moment each body's parent (or the
//! world) exerts on it through its joint, from the leaves of each chain
//! inward.
//!
//! **The pass** is the recursive Newton-Euler algorithm's backward half
//! (Featherstone's *Rigid Body Dynamics Algorithms*, section 5.3) without
//! its forward half: a body's "what moves it" is not computed from q'' but
//! read from the step the solver accepted, its momentum difference over the
//! step, `dp = (p1 - p0) / h` and `dl = (L1 - L0) / h` (`p = m v_c`, `L = I_w w`
//! at (q1, v1) and at (q0, v0)), the numbers `Solver::chain_inertia`
//! differences for Kane's rows.  So the pass needs no second derivative:
//! `(p1 - p0) / h` is `p'(t1) - (h / 2) p''(t1) + O(h^2)`, the same first
//! order as the step's, its centripetal and gyroscopic parts in the
//! momentum's change of direction across the step (AA.0 3.2).  For body b,
//! `o_b` its joint's point at q1 (the body frame's origin carried,
//! `Pose::p`: a hinge's pivot, a slide's, a screw's or a fixed body's
//! origin) and `c_b` its centre of mass,
//!
//! ```text
//! f_b = dp_b - sum_k f_k + sum_children f_c
//! n_b = dl_b + (c_b - o_b) x dp_b - sum_k (x_k - o_b) x f_k
//!       + sum_children [ n_c + (o_c - o_b) x f_c ]
//! ```
//!
//! the sums over the forces `f_k` at the world points `x_k` the step resolved
//! on b ([`Solver::forces_on`]), every child before its parent
//! ([`involve_geom::chain::Tree::order`] reversed), in the world frame at
//! q1, the moment about `o_b`.  The child's reaction acts on the parent
//! negated, which is why it enters the parent's sums with a plus: it is
//! taken out of what else acts on the parent.  A fixed body on the world has
//! dp = dl = 0, and its reaction is what the ground carries there.
//!
//! **What the pass borrows and what it does not.**  The resolved elements
//! (AA.0 4 A) are gravity, the loads, the cords' spans, the springs, the
//! stops, the pins and slots and the contacts.  What the step holds on a
//! coordinate only (AA.0 4 B: a motor, a drive, the joint's friction rows,
//! a joint spring) acts through the joint, so it is in the reaction, along
//! the joint's free direction: the projection identity, `S_i^T w_i =
//! tau_i` to the row's residual, `newton_tol`, for a chained coordinate.
//! An element that acts between two bodies not through a joint and that
//! the step does not resolve into a force at a point (a coupling's mesh,
//! a law, a runner, a twisted segment's torque, a joint's friction against
//! a body other than its parent) is in the reaction only through the
//! projection, along the free direction, and its across-axis part is not:
//! [`Solver::reaction_omits`] names each such element, and the run writes
//! the list beside the arrays, so none is left out silently.

use involve_geom::chain::Joints;
use involve_geom::num::{V3, add, cross, dot, matmul, matvec, norm, scale, sub, transpose};

use involve_geom::consts::PIN_LAG_GAIN;

use super::{Eval, Momentum, Solver, spring_ends};
use crate::Error;

impl Solver {
    /// Every body's [`Momentum`] at `joints` and the rates v (rung AA.3):
    /// [`Solver::momenta`]'s for a body in a chain, to the bit, and the same
    /// formula for every other (a body alone on its joint through its
    /// frame's own column; a fixed body on the world zero).
    pub(super) fn momenta_every(&self, joints: &Joints, v: &[f64]) -> Vec<Momentum> {
        let md = &self.model;
        let kin = md.tree.kin(joints);
        md.bodies
            .iter()
            .map(|b| {
                let pose = &joints.poses[b.i];
                let c = pose.point(b.com);
                let vc = kin.velocity(b.i, c, v);
                let w = kin.omega(b.i, v);
                let iw = matmul(&matmul(&pose.r, &b.inertia), &transpose(&pose.r));
                Momentum {
                    v: vc,
                    w,
                    p: scale(b.mass, vc),
                    l: matvec(&iw, w),
                }
            })
            .collect()
    }

    /// Each body's resolved forces at the evaluation `ev` (rung AA.3, AA.0's
    /// section 4 A), `on(body, world point, world force)` for each, in a
    /// fixed order: gravity at the centre of mass, the loads (read at `t`),
    /// the cords' spans (`+P w` on `body_a` at the span's start, `-P w` on
    /// `body_b` at its end, `w` the span's pull, `Eval::f3`'s signs), the
    /// springs, the stops (`+lam n_a` on b and `-lam n_a` on a, both at face
    /// b's point, where the stop's column reads both bodies), the pins and
    /// slots ([`crate::loops::Loop::force`] on `body_a` at `x_a`, its negative
    /// on `body_b`), the contacts (the normal force `lk nu` on a at its
    /// found point and its negative on b at b's, the friction on a at the
    /// drawn point and its negative on b there).  A force of zero is not
    /// passed (a contact's open normal may be NaN).
    fn forces_on(&self, ev: &Eval, t: f64, on: &mut dyn FnMut(usize, V3, V3)) {
        let md = &self.model;
        let poses = &ev.joints.poses;
        for b in &md.bodies {
            if b.mass != 0.0 {
                on(b.i, poses[b.i].point(b.com), scale(b.mass, md.g));
            }
        }
        for ld in &md.loads {
            on(ld.body, poses[ld.body].point(ld.point), ld.at(t));
        }
        for (gc, sg) in ev.geo.iter().zip(&ev.segs) {
            for sp in &gc.spans {
                let p = sg.p[sp.j];
                if p != 0.0 {
                    let w = scale(p, gc.pull(sp));
                    on(sp.body_a, sp.a, w);
                    on(sp.body_b, sp.b, scale(-1.0, w));
                }
            }
        }
        for (sp, se) in md.springs.iter().zip(&ev.springs) {
            let (xa, xb) = spring_ends(sp, &ev.joints);
            let f = scale(se.p, se.dir);
            on(sp.a, xa, f);
            if let Some(b) = sp.b {
                on(b, xb, scale(-1.0, f));
            }
        }
        for (st, &lam) in md.stops.iter().zip(&ev.lam) {
            if lam != 0.0 {
                let xb = poses[st.b].point(st.pb);
                let f = scale(lam, poses[st.a].dir(st.na));
                on(st.b, xb, f);
                on(st.a, xb, scale(-1.0, f));
            }
        }
        let mut row = 0;
        for lp in &md.loops {
            let n = lp.rows();
            let lam = ev.lp.get(row..row + n).unwrap_or(&[]);
            row += n;
            if lam.iter().any(|&l| l != 0.0) {
                let f = lp.force(&ev.joints, lam);
                let (xa, xb) = lp.force_points(&ev.joints);
                on(lp.a, xa, f);
                on(lp.b, xb, scale(-1.0, f));
            }
        }
        for (k, (c, ce)) in md.contacts.iter().zip(&ev.ck).enumerate() {
            let lk = ev.lk.get(k).copied().unwrap_or(0.0);
            if lk != 0.0 {
                let f = scale(lk, ce.gap.nu);
                on(c.a, ce.gap.pa, f);
                on(c.b, ce.gap.pb, scale(-1.0, f));
            }
            let fk = ev.fk.get(2 * k..2 * k + 2).unwrap_or(&[]);
            if fk.iter().any(|&x| x != 0.0) {
                let f = add(scale(fk[0], ce.t[0]), scale(fk[1], ce.t[1]));
                on(c.a, ce.gap.p, f);
                on(c.b, ce.gap.p, scale(-1.0, f));
            }
        }
    }

    /// Every body's joint reaction at the evaluation `ev` (rung AA.3, the
    /// module doc's pass): the force (N) and the moment about its joint's
    /// point (N m) its parent or the world exerts on it, world vectors, the
    /// model's body order.  `mom0` is every body's momentum at the step's
    /// start ([`Solver::momenta_every`]) and h the step; without it (the
    /// lay) the pass is the statics, dp = dl = 0.  The loads are read at t.
    pub(super) fn reactions(
        &self,
        ev: &Eval,
        mom0: Option<&[Momentum]>,
        h: f64,
        t: f64,
    ) -> (Vec<V3>, Vec<V3>) {
        let md = &self.model;
        let poses = &ev.joints.poses;
        let nb = md.bodies.len();
        let o: Vec<V3> = poses.iter().map(|p| p.p).collect();
        // what else acts on each body: its net resolved force, and its moment about o_b
        let mut fe = vec![[0.0; 3]; nb];
        let mut ne = vec![[0.0; 3]; nb];
        self.forces_on(ev, t, &mut |b, x, f| {
            fe[b] = add(fe[b], f);
            ne[b] = add(ne[b], cross(sub(x, o[b]), f));
        });
        let rates = mom0.map(|m0| (m0, self.momenta_every(&ev.joints, &ev.v1)));
        let mut fr = vec![[0.0; 3]; nb];
        let mut nr = vec![[0.0; 3]; nb];
        for &b in md.tree.order().iter().rev() {
            let (dp, dl) = rates.as_ref().map_or(([0.0; 3], [0.0; 3]), |(m0, m1)| {
                (
                    scale(1.0 / h, sub(m1[b].p, m0[b].p)),
                    scale(1.0 / h, sub(m1[b].l, m0[b].l)),
                )
            });
            let c = poses[b].point(md.bodies[b].com);
            // fr[b], nr[b] hold its children's sums already (every child comes first)
            fr[b] = add(fr[b], sub(dp, fe[b]));
            nr[b] = add(nr[b], sub(add(dl, cross(sub(c, o[b]), dp)), ne[b]));
            if let Some(p) = md.tree.parent(b) {
                fr[p] = add(fr[p], fr[b]);
                nr[p] = add(nr[p], add(nr[b], cross(sub(o[b], o[p]), fr[b])));
            }
        }
        (fr, nr)
    }

    /// Sets [`Solver::reaction_force`] and [`Solver::reaction_moment`] from
    /// the evaluation `ev` (rung AA.3): at the lay without `mom0` (the
    /// statics), after each accepted step with it.  Only on a model that
    /// [`crate::model::Model::reacting`]; every other run computes nothing.
    pub(super) fn set_reactions(&mut self, ev: &Eval, mom0: Option<&[Momentum]>, h: f64, t: f64) {
        if self.model.reacting() {
            let (f, n) = self.reactions(ev, mom0, h, t);
            self.pin_normal = self.pin_loads(&ev.joints, &f);
            self.reaction_force = f;
            self.reaction_moment = n;
        }
    }

    /// Each body's pin load from its joint's reaction force `f` at `joints`
    /// (rung AA.4, [`Solver::pin_normal`]): `[radial, axial]`, the sizes of
    /// `f` across the joint's world axis a and along it, `|f - (f . a) a|`
    /// and `|f . a|`, a a hinge's axis ([`involve_geom::chain::Kin::spin`])
    /// or a slide's ([`involve_geom::chain::Kin::col`]); a body with no
    /// coordinate (fixed) carries its whole force as radial.
    pub(super) fn pin_loads(&self, joints: &Joints, f: &[V3]) -> Vec<[f64; 2]> {
        let md = &self.model;
        let kin = md.tree.kin(joints);
        md.bodies
            .iter()
            .zip(f)
            .map(|(b, &fb)| {
                let a = if b.dof().is_none() {
                    [0.0; 3]
                } else if b.is_slide() {
                    kin.col(b.i, joints.poses[b.i].p)
                } else {
                    kin.spin(b.i)
                };
                let na = norm(a);
                if na > 0.0 {
                    let a = scale(1.0 / na, a);
                    let along = dot(fb, a);
                    [norm(sub(fb, scale(along, a))), along.abs()]
                } else {
                    [norm(fb), 0.0]
                }
            })
            .collect()
    }

    /// The friction rows that read their joint's reaction and that the
    /// reaction cannot give a normal force for, refused by name at the lay
    /// (rung AA.4, 1.17.0: goal-v1.17.0's boundary, "a friction coefficient
    /// on a chained joint whose normal force the recursion cannot give
    /// within the step ... stays refused with its reason"), `joints` the
    /// scene's pose:
    ///
    /// - on a model whose reactions leave an element out
    ///   ([`Solver::reaction_omits`]: a coupling's mesh, a law, a runner, a
    ///   twisted cord, a friction against a body not the joint's parent),
    ///   whose part across a joint is in no reaction, so the pin's load
    ///   would be short of it wherever it acts (refused wherever it is, not
    ///   only on the bodies the joint carries: before rung AA.4 no such mu
    ///   ran at all, so no scene that ran stops);
    /// - a hinge whose lagged bound feeds back on itself with a gain at or
    ///   past [`PIN_LAG_GAIN`] ([`Solver::pin_lag_gain`]).
    ///
    /// # Errors
    ///
    /// [`Error::Scene`] naming the joint's field and the reason.
    #[expect(
        clippy::neg_cmp_op_on_partial_ord,
        reason = "a negated comparison refuses a NaN gain too"
    )]
    pub(super) fn refuse_unread_normals(&self, joints: &Joints) -> Result<(), Error> {
        let md = &self.model;
        let Some(first) = md.fric.iter().find(|f| f.reacts) else {
            return Ok(());
        };
        let omits = self.reaction_omits();
        if !omits.is_empty() {
            return Err(Error::Scene(format!(
                "tendons.joints[]({}).mu: expected a mu that reads its joint's reaction (a joint \
                 in a chain, or a hinge at a pin radius) on a model whose reactions hold every \
                 force across a joint; found {} acting between bodies not through a joint, \
                 whose part across the joint the reaction leaves out (joint friction on {}: its \
                 normal force would be short of it)",
                md.bodies[first.body].name,
                omits.join(", "),
                md.bodies[first.body].name
            )));
        }
        for fr in md.fric.iter().filter(|f| f.reacts) {
            let g = self.pin_lag_gain(fr, joints);
            if !(g < PIN_LAG_GAIN) {
                let name = &md.bodies[fr.body].name;
                return Err(Error::Scene(format!(
                    "tendons.joints[]({name}).mu: expected a pin's friction whose lag feeds back \
                     under {PIN_LAG_GAIN} (mu pin_radius M d / I_a, the bodies {name} carries \
                     turning about its axis); found {g:e} (mu {}, pin_radius {} m): give its \
                     bodies their inertia about the axis, or a smaller pin",
                    fr.mu, fr.pin_radius
                )));
            }
        }
        Ok(())
    }

    /// The gain with which a reaction-read hinge's lagged bound feeds back
    /// on itself (rung AA.4, [`PIN_LAG_GAIN`]'s): mu `pin_radius` M d /
    /// `I_a` at `joints`, M the mass of the bodies the joint carries (its
    /// body and every one under it), d their centre's distance from the
    /// hinge's axis and `I_a` their inertia about it (each body's own about
    /// its centre, turned into the world, and m r^2); 0 for a slide's row
    /// and for a hinge with no pin radius (a torque about the axis does not
    /// move the thrust along it), infinite for bodies with mass off the
    /// axis and no inertia about it.
    pub(crate) fn pin_lag_gain(&self, fr: &crate::model::Fric, joints: &Joints) -> f64 {
        let md = &self.model;
        let b = &md.bodies[fr.body];
        if b.is_slide() || fr.pin_radius <= 0.0 || fr.mu <= 0.0 {
            return 0.0;
        }
        let kin = md.tree.kin(joints);
        let a = kin.spin(fr.body);
        let a = scale(1.0 / norm(a), a);
        let o = joints.poses[fr.body].p;
        let perp = |x: V3| {
            let r = sub(x, o);
            sub(r, scale(dot(r, a), a))
        };
        let carried = |mut k: usize| loop {
            if k == fr.body {
                return true;
            }
            match md.tree.parent(k) {
                Some(p) => k = p,
                None => return false,
            }
        };
        // M d is |sum m r_perp|, the carried bodies' first moment across the axis
        let (mut mr, mut ia) = ([0.0; 3], 0.0);
        for c in md.bodies.iter().filter(|c| carried(c.i)) {
            let pose = &joints.poses[c.i];
            let r = perp(pose.point(c.com));
            let iw = matmul(&matmul(&pose.r, &c.inertia), &transpose(&pose.r));
            mr = add(mr, scale(c.mass, r));
            ia += dot(a, matvec(&iw, a)) + c.mass * dot(r, r);
        }
        let md_ = norm(mr);
        if md_ == 0.0 {
            0.0
        } else if ia > 0.0 {
            fr.mu * fr.pin_radius * md_ / ia
        } else {
            f64::INFINITY
        }
    }

    /// Whether the model has a friction row whose normal force is its
    /// joint's reaction (rung AA.4, [`crate::model::Fric::reacts`]).
    pub(super) fn reads_reaction(&self) -> bool {
        self.model.fric.iter().any(|f| f.reacts)
    }

    /// The measurement's in-step reaction (rung AA.4's decision rule, test
    /// only: [`super::PinNormalFrom::InStep`]): given the step solved to `ev`
    /// from the committed state, the pin loads of its own end
    /// ([`Solver::reactions`] with the step's start momenta) put in
    /// [`Solver::pin_normal`]; returns the largest change of a load over
    /// the loads' size, so the caller re-solves the step until it is under
    /// its tolerance (a fixed point, AA.0's `AA.0-pendulum.py` "in-step"
    /// map).
    pub(super) fn settle_in_step(&mut self, ev: &Eval, h: f64, t1: f64) -> f64 {
        let mom0 = self.momenta_every(&self.last.joints, &self.v);
        let (f, _) = self.reactions(ev, Some(&mom0), h, t1);
        let new = self.pin_loads(&ev.joints, &f);
        let mut size = 0.0_f64;
        let mut change = 0.0_f64;
        for (a, b) in new.iter().zip(&self.pin_normal) {
            for k in 0..2 {
                size = size.max(a[k].abs());
                change = change.max((a[k] - b[k]).abs());
            }
        }
        self.pin_normal = new;
        if size > 0.0 { change / size } else { 0.0 }
    }

    /// The elements whose across-axis part the joints' reactions leave out
    /// on this model (rung AA.3: no silent fallback, the module doc), each
    /// named by its kind and its name: `coupling:<name>` (the mesh's force),
    /// `law:<name>`, `runner:<cord:k:body:guide>`, `twist:<cord>` (its torque
    /// about its axis) and `friction:<body>|<other>` (a joint's friction
    /// against a body that is not its joint's parent); empty on a model
    /// with none.  tendon.npz's `meta.reaction_omits`.
    #[must_use]
    pub fn reaction_omits(&self) -> Vec<String> {
        let md = &self.model;
        let mut out = Vec::new();
        out.extend(md.couplings.iter().map(|c| format!("coupling:{}", c.name)));
        out.extend(md.laws.iter().map(|l| format!("law:{}", l.name)));
        if !md.runners.is_empty() {
            out.extend(
                crate::run::runner_names(self)
                    .into_iter()
                    .map(|r| format!("runner:{r}")),
            );
        }
        out.extend(
            md.cables
                .iter()
                .filter(|c| c.twist.is_some() || c.sleeve.is_some())
                .map(|c| format!("twist:{}", c.name)),
        );
        out.extend(
            md.fric
                .iter()
                .filter(|f| f.parent.is_some() && f.parent != md.tree.parent(f.body))
                .map(|f| {
                    format!(
                        "friction:{}|{}",
                        md.bodies[f.body].name,
                        f.parent.map_or("", |p| md.bodies[p].name.as_str())
                    )
                }),
        );
        out
    }
}
