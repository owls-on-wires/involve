//! The memory a run will take for its frames, reckoned before the first
//! frame is made (rung V.4): `involve run` refuses a run whose frames
//! would pass `--max-memory`, and `--dry-run` prints the reckoning.
//!
//! A run keeps every output frame until it ends, twice over: the
//! trajectory's frame ([`involve_tendon::TrajFrame`]: each body's
//! position, orientation, velocities, angle and motor torque, every route
//! point and its tension) and the tendon arrays ([`involve_tendon::TState`]:
//! coordinates, rates, every segment's tension, length and rest length,
//! every node's turn, the drums, stops, friction rows and energies, and
//! since rung J.4 a twisted segment's angle and length where the model has
//! one, `involve_tendon::run::TwistFrame`, and since rung K.6 the
//! runners' places and forces where it has one,
//! `involve_tendon::run::RunnerFrame`, and since rung W.4 the pins' and
//! slots' forces and multipliers where it has a loop).  The
//! estimate is the bytes of one frame of each - eight bytes a number, as
//! the frame holds them - plus what the allocator adds to each of the
//! frame's arrays, times the frame count; then the writing, which gathers
//! one array of the file at a time beside the frames and encodes it
//! (`.npy` bytes), so it adds at most twice the largest array.  The model
//! itself (the meshes, their trees, the cables) is already built when
//! this is reckoned; `involve run` adds what the process holds then
//! (Linux: `/proc/self/status`) for the peak it prints.

use involve_tendon::{Prepared, TState, TrajFrame};

/// What the allocator adds to a heap block of `bytes`: glibc's malloc
/// rounds a request plus its 8-byte header up to 16 bytes, 32 at least;
/// an empty `Vec` allocates nothing.  Other allocators are within a few
/// bytes of this for the blocks a frame holds.
fn block(bytes: usize) -> usize {
    if bytes == 0 {
        0
    } else {
        (bytes + 8).div_ceil(16).max(2) * 16
    }
}

/// A run's memory, reckoned before its first frame (the module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Estimate {
    /// The frames the run records if it runs to its end.
    pub frames: usize,
    /// The bytes one trajectory frame holds, with its blocks' overhead.
    pub traj_frame: usize,
    /// The bytes one frame of tendon arrays holds, with its blocks'
    /// overhead.
    pub tendon_frame: usize,
    /// The largest array the writing gathers (bytes): trajectory.npz's
    /// route points or a tendon field over every frame.
    pub largest_array: u64,
}

impl Estimate {
    /// The frame buffers: every frame of both kinds (bytes).
    #[must_use]
    pub fn buffers(&self) -> u64 {
        self.frames as u64 * (self.traj_frame + self.tendon_frame) as u64
    }

    /// What the writing adds beside the frames: one array gathered and its
    /// `.npy` bytes (bytes).
    #[must_use]
    pub fn writing(&self) -> u64 {
        self.largest_array.saturating_mul(2)
    }

    /// The frame buffers and the writing: what `--max-memory` limits.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.buffers().saturating_add(self.writing())
    }
}

/// The bytes one trajectory frame holds: its arrays' capacities (what
/// was allocated for them, which a frame built by pushing rounds up), each
/// a heap block.
fn traj_bytes(f: &TrajFrame) -> usize {
    std::mem::size_of::<TrajFrame>()
        + block(f.x_body.capacity() * 24)
        + block(f.q_body.capacity() * 32)
        + block(f.v_body.capacity() * 24)
        + block(f.w_body.capacity() * 24)
        + block(f.angle.capacity() * 8)
        + block(f.x.capacity() * 24)
        + block(f.tension.capacity() * 8)
        + block(f.motor_torque.capacity() * 8)
        + block(f.motor_current.capacity() * 8)
}

/// The lengths and capacities of one frame's tendon arrays (tendon.npz's
/// fields but `t`).
fn tendon_sizes(s: &TState) -> [(usize, usize); 16] {
    let v = |a: &Vec<f64>| (a.len(), a.capacity());
    [
        v(&s.q),
        v(&s.v),
        v(&s.s),
        v(&s.slide),
        v(&s.tension),
        v(&s.length),
        v(&s.rest),
        v(&s.theta),
        v(&s.wound),
        v(&s.drive),
        v(&s.stop_force),
        v(&s.stop_gap),
        v(&s.friction),
        v(&s.energy),
        // the springs' (rung E.3): empty, so nothing, on a run without springs
        v(&s.spring_force),
        v(&s.spring_length),
    ]
}

/// The memory of the run `p` will make (the module docs), from the sizes
/// of the frame it starts with: every frame has the same.
#[must_use]
pub fn estimate(p: &Prepared) -> Estimate {
    let sol = p.solver();
    let tf = sol.traj_frame();
    let ts = sol.tstate();
    let frames = p.frames();
    let sizes = tendon_sizes(&ts);
    let mut tendon_frame =
        std::mem::size_of::<TState>() + sizes.iter().map(|&(_, c)| block(c * 8)).sum::<usize>();
    // a twisted segment's frame beside it (rung J.4, `Run::twists`), only where the model has
    // one: every other run's reckoning is as it was
    let mut twist_width = 0;
    if involve_tendon::run::has_twist(sol) {
        let tw = involve_tendon::run::twist_frame(sol);
        twist_width = tw.angle.len();
        tendon_frame += std::mem::size_of::<involve_tendon::run::TwistFrame>()
            + block(tw.angle.capacity() * 8)
            + block(tw.length.capacity() * 8);
    }
    // the runners' frame beside it (rung K.6, `Run::runners`), only where the model has one
    let mut runner_width = 0;
    if involve_tendon::run::has_runner(sol) {
        let rf = involve_tendon::run::runner_frame(sol);
        runner_width = rf.z.len();
        tendon_frame += std::mem::size_of::<involve_tendon::run::RunnerFrame>()
            + block(rf.z.capacity() * 8)
            + block(rf.friction.capacity() * 8)
            + block(rf.normal.capacity() * 8);
    }
    // the pins' and slots' frames beside it (rung W.3's `Run::pins`, rung W.4's
    // `Run::reactions`), only where the model has a loop
    let mut pin_width = 0;
    if involve_tendon::run::has_loop(sol) {
        let pf = involve_tendon::run::pin_frame(sol);
        let rf = involve_tendon::run::reaction_frame(sol);
        pin_width = pf.len();
        tendon_frame += 2 * std::mem::size_of::<Vec<f64>>()
            + block(pf.capacity() * 8)
            + block(rf.capacity() * 8);
    }
    // the screws' and the joint springs' frames beside it (rung X.5, `Run::screws`,
    // `Run::joint_springs`), each only where the model has one
    let mut screw_width = 0;
    if involve_tendon::run::has_screw(sol) {
        let sf = involve_tendon::run::screw_frame(sol);
        screw_width = sf.turn.len();
        tendon_frame += std::mem::size_of::<involve_tendon::run::ScrewFrame>()
            + block(sf.turn.capacity() * 8)
            + block(sf.torque.capacity() * 8);
    }
    let mut jspring_width = 0;
    if involve_tendon::run::has_joint_spring(sol) {
        let jf = involve_tendon::run::joint_spring_frame(sol);
        jspring_width = jf.q.len();
        tendon_frame += std::mem::size_of::<involve_tendon::run::JointSpringFrame>()
            + block(jf.moment.capacity() * 8)
            + block(jf.q.capacity() * 8);
    }
    // the contacts' frames (rung Y.3, `Run::contacts`), only where the model has one
    let mut contact_width = 0;
    if involve_tendon::run::has_contact(sol) {
        let cf = involve_tendon::run::contact_frame(sol);
        contact_width = cf.point.len();
        tendon_frame += std::mem::size_of::<involve_tendon::run::ContactFrame>()
            + block(cf.normal.capacity() * 8)
            + block(cf.gap.capacity() * 8)
            + block(cf.friction.capacity() * 8)
            + block(cf.point.capacity() * 8);
    }
    // the laws' frames (rung Z.3, `Run::laws`), only where the model has one
    let mut law_width = 0;
    if involve_tendon::run::has_law(sol) {
        let lf = involve_tendon::run::law_frame(sol);
        law_width = lf.force.len();
        tendon_frame += std::mem::size_of::<involve_tendon::run::LawFrame>()
            + block(lf.force.capacity() * 8)
            + block(lf.reaction.capacity() * 8)
            + block(lf.gap.capacity() * 8)
            + block(lf.opens.capacity() * 8)
            + block(lf.closes.capacity() * 8)
            + block(lf.friction.capacity() * 8);
    }
    // the force laws' frames (rung AD.4, `Run::forces`), only where the model has one
    let mut force_width = 0;
    if involve_tendon::run::has_force(sol) {
        let ff = involve_tendon::run::force_frame(sol);
        force_width = ff.force.len();
        tendon_frame += std::mem::size_of::<involve_tendon::run::ForceFrame>()
            + block(ff.force.capacity() * 8)
            + block(ff.length.capacity() * 8);
    }
    // the largest array written: a trajectory field over every frame (the
    // route points, x and reaction: 3 numbers a point) or a tendon field
    let widest = [tf.x.len() * 3, tf.q_body.len() * 4]
        .into_iter()
        .chain(sizes.iter().map(|&(n, _)| n))
        .chain([
            twist_width,
            runner_width,
            pin_width,
            screw_width,
            jspring_width,
            contact_width,
            law_width,
            force_width,
        ])
        .max()
        .unwrap_or(0);
    Estimate {
        frames,
        traj_frame: traj_bytes(&tf),
        tendon_frame,
        largest_array: (frames as u64).saturating_mul(widest as u64 * 8),
    }
}

/// `bytes` as a person reads it: `512 B`, `3.4 kB`, `152.3 MB`, `4.2 GB`
/// (powers of 1000).
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "a size shown to one decimal: f64 holds it far closer than that"
)]
pub fn human(bytes: u64) -> String {
    let b = bytes as f64;
    match bytes {
        0..1_000 => format!("{bytes} B"),
        1_000..1_000_000 => format!("{:.1} kB", b / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1} MB", b / 1e6),
        1_000_000_000..1_000_000_000_000 => format!("{:.1} GB", b / 1e9),
        _ => format!("{:.1} TB", b / 1e12),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_as_glibc_rounds_them() {
        assert_eq!(block(0), 0);
        assert_eq!(block(8), 32);
        assert_eq!(block(24), 32);
        assert_eq!(block(25), 48);
        assert_eq!(block(1000), 1008);
        assert_eq!(human(999), "999 B");
        assert_eq!(human(152_345_678), "152.3 MB");
        assert_eq!(human(4_200_000_000), "4.2 GB");
    }
}
