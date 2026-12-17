//! The address space a run will need, reckoned before any mesh is read
//! (rung AL.12, 1.26.0's item 5; the owner's Q4 (a)): `involve run` and
//! `involve check` compare it with the process's address-space limit
//! (`ulimit -v`, read from `/proc/self/limits` on Linux) and refuse by name
//! a run the limit would end half-way.  Past the limit an allocation
//! fails, and Rust's standard library aborts on that (134, no hook sees
//! it), so the refusal has to come first and its arithmetic must not count
//! low.
//!
//! The need is a floor and the meshes, each counted in address space, not
//! heap:
//!
//! - [`ADDRESS_FLOOR`]: what the process maps before a scene's meshes, its
//!   program, its libraries, its threads' stacks and its allocator's
//!   arenas, measured as the peak at the first step of a tiny scene (rung
//!   AL.11's measurement, the owner's Q4);
//! - each facet at [`FACET_ADDRESS_RUN`] when the start checks are not
//!   made (`--no-check`), or at [`FACET_ADDRESS_CHECKS`] when they are:
//!   the checks' guide judgment holds more a facet than the run's tree
//!   (AL.11's note 1: 1,462 B of heap at its peak against the tree's 429)
//!   and address space more than heap (a growing buffer's doubling, the
//!   allocator's free blocks), so the slope is measured in address space.
//!
//! Both slopes come from [`ADDRESS_MEASURED`], the least `ulimit -v` the
//! scale ladder's mesh family ran under at two sizes, with the checks and
//! without; the frames are not counted here (`--max-memory` bounds them,
//! [`crate::estimate`]).

/// What the process maps before a scene's meshes (bytes): AL.11's
/// measured `VmPeak` at the first step of `tests/smoke/T1/stop` (146,304 kB
/// on the release binary at 16d670e3, 149,796 kB on the development
/// build), rounded up to whole MiB over the larger: `147 << 20`.  It is far
/// above the least the tiny scene runs under (14,188 kB release, 19,710 kB
/// development, bisected), because glibc reserves an arena's address space
/// and falls back when refused; the margin is what lets a slope measured
/// on one family stand for other meshes.
pub const ADDRESS_FLOOR: u64 = 147 << 20;

/// The measurement the slopes are derived from (rung AL.12, the release
/// binary at 16d670e3 on Linux): for the scale ladder's mesh family
/// (`scalegen mesh N 0.01`), N facets and the least `ulimit -v` (KiB) a run
/// of it passed under, bisected to 256 KiB: with the start checks, and
/// with `--no-check`.
pub const ADDRESS_MEASURED: [(u64, u64, u64); 2] =
    [(65_536, 127_948, 43_837), (262_144, 488_080, 129_398)];

/// The slope of [`ADDRESS_MEASURED`]'s column `col` (1 with the checks, 2
/// without), bytes a facet, rounded up.
const fn slope(col: usize) -> u64 {
    let (a, b) = (ADDRESS_MEASURED[0], ADDRESS_MEASURED[1]);
    let (ya, yb) = if col == 1 { (a.1, b.1) } else { (a.2, b.2) };
    ((yb - ya) << 10).div_ceil(b.0 - a.0)
}

/// The address space a facet takes when the start checks are made
/// (bytes): [`ADDRESS_MEASURED`]'s slope with the checks,
/// `(488,080 - 127,948) x 1024 / 196,608` rounded up.
pub const FACET_ADDRESS_CHECKS: u64 = slope(1);

/// The address space a facet takes in a run without the start checks
/// (bytes): [`ADDRESS_MEASURED`]'s slope with `--no-check`,
/// `(129,398 - 43,837) x 1024 / 196,608` rounded up, a little above the
/// heap's 429 (the mesh cap's figure).
pub const FACET_ADDRESS_RUN: u64 = slope(2);

/// The heap a facet takes at the start checks' peak (bytes; AL.11's
/// note 1, carried to `involve limits` at rung AL.12): DHAT's peak over the
/// scale ladder's mesh family with the checks, 389,818,272 B at 262,144
/// facets and 102,360,987 B at 65,536, a slope of
/// `(389,818,272 - 102,360,987) / 196,608`.  The run's tree holds
/// `stl::FACET_BYTES` (429) a facet, which the mesh cap counts; the checks'
/// guide judgment holds this much beside it for a mesh under a guide, so a
/// scene under the cap can peak at their ratio to it (some 3.4 times)
/// during `involve check`.
pub const FACET_HEAP_CHECKS: u64 = (389_818_272 - 102_360_987) / 196_608;

// Both above the heap's figures they stand beside: the tree's `FACET_BYTES` and the checks'
// `FACET_HEAP_CHECKS`, so the reckoning never counts less than the heap it maps.
const _: () = assert!(
    FACET_ADDRESS_RUN > involve_scene::stl::FACET_BYTES && FACET_ADDRESS_CHECKS > FACET_HEAP_CHECKS
);

/// The process's address-space limit, as `/proc/self/limits` states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// `ulimit -v unlimited`.
    Unlimited,
    /// The soft limit, bytes.
    Bytes(u64),
    /// Not known: no `/proc/self/limits` (macOS, Windows), or a text this
    /// reader does not recognise.
    Unknown,
}

/// The soft address-space limit in the text of `/proc/self/limits`: its
/// `Max address space` row's first value, a number of bytes or
/// `unlimited`.  Any other text is [`Limit::Unknown`], never a panic (the
/// file is the kernel's, but the reader holds rule 7 all the same).
#[must_use]
pub fn parse_limits(text: &str) -> Limit {
    let Some(row) = text
        .lines()
        .find_map(|l| l.strip_prefix("Max address space"))
    else {
        return Limit::Unknown;
    };
    match row.split_whitespace().next() {
        Some("unlimited") => Limit::Unlimited,
        Some(v) => v.parse().map_or(Limit::Unknown, Limit::Bytes),
        None => Limit::Unknown,
    }
}

/// This process's address-space limit (Linux: `/proc/self/limits`;
/// elsewhere [`Limit::Unknown`]).
#[must_use]
pub fn limit() -> Limit {
    std::fs::read_to_string("/proc/self/limits").map_or(Limit::Unknown, |t| parse_limits(&t))
}

/// The address space a run of `facets` facets is reckoned to need
/// (bytes): [`ADDRESS_FLOOR`] and each facet at the checks' figure or the
/// run's (the module docs), saturating.
#[must_use]
pub fn need(facets: u64, checks: bool) -> u64 {
    let per = if checks {
        FACET_ADDRESS_CHECKS
    } else {
        FACET_ADDRESS_RUN
    };
    ADDRESS_FLOOR.saturating_add(facets.saturating_mul(per))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slopes_are_their_measurements() {
        assert_eq!(FACET_ADDRESS_CHECKS, 1876);
        assert_eq!(FACET_ADDRESS_RUN, 446);
        assert_eq!(FACET_HEAP_CHECKS, 1462);
        // every measured point is under its need: the reckoning never counts low there
        for (n, with, without) in ADDRESS_MEASURED {
            assert!(need(n, true) >= with << 10, "{n} with the checks");
            assert!(need(n, false) >= without << 10, "{n} without");
        }
        assert_eq!(need(u64::MAX, true), u64::MAX);
    }

    #[test]
    fn the_limit_is_read_from_the_kernels_table() {
        let row = |v: &str| {
            format!(
                "Limit                     Soft Limit           Hard Limit           Units     \n\
                 Max cpu time              unlimited            unlimited            seconds   \n\
                 Max address space         {v}            unlimited            bytes     \n"
            )
        };
        assert_eq!(parse_limits(&row("unlimited")), Limit::Unlimited);
        assert_eq!(parse_limits(&row("524288000")), Limit::Bytes(524_288_000));
        for odd in [
            "",
            "Max address space",
            "Max address space  -1  x",
            "garbage\n\u{0}",
        ] {
            assert_eq!(parse_limits(odd), Limit::Unknown, "{odd:?}");
        }
        assert_eq!(parse_limits(&row("1e9")), Limit::Unknown);
    }
}
