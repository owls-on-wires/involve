//! The CPU this build needs, checked before anything else runs (1.0.0).
//!
//! The x86-64 release binary is built for x86-64-v3 (`.cargo/config.toml`:
//! AVX2, FMA, BMI1/2, LZCNT, MOVBE, F16C; Intel Haswell and AMD Excavator,
//! 2013 - 2015, and later): from 0.2.0 and 1.4.0 because the Newton step's
//! LU was OpenBLAS's arithmetic to the bit and every one of its fused
//! multiply-adds was then one `vfmadd` instead of a call into libm's software
//! `fma`; since 1.4.0, whose LU is plain Rust, for a few per cent of speed (the
//! measurement in `.cargo/config.toml`). The owner's ruling of 2026-11-10:
//! the v3 binary is the one shipped, no v2 artefact. The compiler may use those instructions anywhere in Involve's
//! own code, so on an older CPU the binary used to die of an illegal
//! instruction (SIGILL) at whatever line first used one. [`refuse`] asks the
//! CPU instead, and stops the process with [`crate::EXIT_UNAVAILABLE`] and a
//! message naming what is missing and the build-from-source route.
//!
//! **Why `raw-cpuid` and not `std::arch::is_x86_feature_detected!`**: the
//! std macro is `cfg!(target_feature = "avx2") || <run-time detection>`, so
//! in a build compiled *for* AVX2 it is the constant `true` and never asks
//! the CPU (measured: such a build answers AVX2 and FMA under qemu's
//! Westmere and Sandy Bridge models, then dies of SIGILL). The CPUID
//! instruction itself is `unsafe` in Rust 1.93 (`core::arch::x86_64::__cpuid`;
//! the workspace forbids `unsafe`), so it is reached through `raw-cpuid`'s
//! `native_cpuid::cpuid_count` (1.0.0's record, 1.0.0).
//!
//! **Why it is written the way it is**: the check runs on the CPU it is
//! judging, and every function compiled in this workspace is compiled for
//! x86-64-v3. Even an AVX-less instruction stream is not guaranteed: LLVM
//! copies a 32-byte struct with `vmovdqu` (VEX, AVX) wherever it likes, and
//! the first version of this module, which went through `raw-cpuid`'s
//! `FeatureInfo` structs and built its message with `format!`, died of SIGILL
//! inside the check on qemu's Westmere (no AVX at all) while it worked on
//! Sandy Bridge (AVX without AVX2). So the path a refused CPU takes holds
//! only scalars: the four CPUID registers as `u32`s, one bit mask
//! ([`lacking`]), and the message written as `&'static str` pieces
//! ([`write_message`]) through std's `Stderr` and `process::exit`, which are
//! std's own precompiled code for the x86-64 baseline. That it holds is
//! shown, not assumed: `crates/involve/tests/cpu.rs` runs the binary under
//! qemu's user-mode emulator as a Westmere, a Sandy Bridge and an Ivy
//! Bridge (refused, 69, the message) and as a Haswell (runs).
//!
//! **Which features**: every feature this build was *compiled* to use
//! (`cfg!(target_feature = ...)`) among those the levels x86-64-v2 and v3
//! add over the x86-64 baseline ([`FEATURES`]). A build for v3 checks the v3
//! set; a from-source build for v2 checks the v2 set and runs on a CPU
//! without AVX2; a baseline build checks nothing. On other architectures
//! (arm64: FMA is in its baseline) there is nothing to check.

use std::io::Write;

/// One CPU feature the build may have been compiled to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Feature {
    /// The name the message prints (`target-feature`'s, upper-case).
    pub name: &'static str,
    /// Whether this build was compiled to use it.
    pub compiled: bool,
    /// Whether the x86-64-v2 level has it (else only v3 and later).
    pub in_v2: bool,
}

/// The features of the x86-64 levels v2 and v3 over the baseline, in the
/// order a message names them (the two the LU needs first); bit `i` of a
/// mask ([`lacking`], [`COMPILED`]) is `FEATURES[i]`. `XSAVE` includes the
/// operating system's support of the AVX registers (CPUID's OSXSAVE: the OS
/// has turned XSAVE on, which every system that sets it does for the AVX
/// state; `xgetbv` would ask more precisely, but it is `unsafe` too).
pub const FEATURES: [Feature; 15] = [
    feature("AVX2", cfg!(target_feature = "avx2"), false),
    feature("FMA", cfg!(target_feature = "fma"), false),
    feature("AVX", cfg!(target_feature = "avx"), false),
    feature("BMI1", cfg!(target_feature = "bmi1"), false),
    feature("BMI2", cfg!(target_feature = "bmi2"), false),
    feature("LZCNT", cfg!(target_feature = "lzcnt"), false),
    feature("MOVBE", cfg!(target_feature = "movbe"), false),
    feature("F16C", cfg!(target_feature = "f16c"), false),
    feature("XSAVE", cfg!(target_feature = "xsave"), false),
    feature("SSE3", cfg!(target_feature = "sse3"), true),
    feature("SSSE3", cfg!(target_feature = "ssse3"), true),
    feature("SSE4.1", cfg!(target_feature = "sse4.1"), true),
    feature("SSE4.2", cfg!(target_feature = "sse4.2"), true),
    feature("POPCNT", cfg!(target_feature = "popcnt"), true),
    feature("CMPXCHG16B", cfg!(target_feature = "cmpxchg16b"), true),
];

const fn feature(name: &'static str, compiled: bool, in_v2: bool) -> Feature {
    Feature {
        name,
        compiled,
        in_v2,
    }
}

/// The mask of [`FEATURES`] this build was compiled to use.
pub const COMPILED: u32 = {
    let mut m = 0;
    let mut i = 0;
    while i < FEATURES.len() {
        if FEATURES[i].compiled {
            m |= 1 << i;
        }
        i += 1;
    }
    m
};

/// The mask of [`FEATURES`] that x86-64-v2 has.
const V2: u32 = {
    let mut m = 0;
    let mut i = 0;
    while i < FEATURES.len() {
        if FEATURES[i].in_v2 {
            m |= 1 << i;
        }
        i += 1;
    }
    m
};

/// The hidden test hook: when set (to anything), the check treats this
/// CPU as lacking AVX2 and FMA, so the refusal's words and status are
/// tested on a machine that has them; the real CPUs are tested under qemu
/// (`crates/involve/tests/cpu.rs`). Read only after the CPU passed, so a
/// CPU that lacks a feature never runs the hook's code. Like
/// `INVOLVE_TEST_PANIC`, it can only make the binary refuse.
pub const TEST_LACKS_VAR: &str = "INVOLVE_TEST_CPU_LACKS";

/// The mask of [`FEATURES`] the CPU has.
///
/// Each feature is one test of a CPUID register against a constant and a
/// branch, each step chained to the last through `black_box`. That shape
/// is the point (each was found by qemu, `crates/involve/tests/cpu.rs`):
/// written as fifteen independent shifts and ors, LLVM's SLP vectoriser
/// turned the extraction into `vpbroadcastd` / `vpsrlvd` (AVX2); as a loop
/// over a table of bit numbers, the variable shift became `shrx` (BMI2).
/// A constant mask, a test and an add need nothing beyond the baseline.
#[cfg(target_arch = "x86_64")]
#[inline(never)]
fn cpu_mask() -> u32 {
    use raw_cpuid::native_cpuid::cpuid_count;
    use std::hint::black_box;
    let max = black_box(cpuid_count(0, 0).eax);
    let c1 = black_box(cpuid_count(1, 0).ecx);
    let b7 = black_box(if max >= 7 { cpuid_count(7, 0).ebx } else { 0 });
    let ext_max = black_box(cpuid_count(0x8000_0000, 0).eax);
    let e1 = black_box(if ext_max >= 0x8000_0001 {
        cpuid_count(0x8000_0001, 0).ecx
    } else {
        0
    });
    let mut m = 0u32;
    // (register, its bits for the feature, the feature's bit in the mask):
    // every bit of `bits` must be set
    let mut has = |reg: u32, bits: u32, feature: u32| {
        if black_box(reg) & bits == bits {
            m = black_box(m + feature);
        }
    };
    has(b7, 1 << 5, 1 << 0); // AVX2: leaf 7 EBX 5
    has(c1, 1 << 12, 1 << 1); // FMA: leaf 1 ECX 12
    has(c1, 1 << 28, 1 << 2); // AVX: leaf 1 ECX 28
    has(b7, 1 << 3, 1 << 3); // BMI1: leaf 7 EBX 3
    has(b7, 1 << 8, 1 << 4); // BMI2: leaf 7 EBX 8
    has(e1, 1 << 5, 1 << 5); // LZCNT (ABM): leaf 0x8000_0001 ECX 5
    has(c1, 1 << 22, 1 << 6); // MOVBE: leaf 1 ECX 22
    has(c1, 1 << 29, 1 << 7); // F16C: leaf 1 ECX 29
    has(c1, 3 << 26, 1 << 8); // XSAVE and OSXSAVE: leaf 1 ECX 26 and 27
    has(c1, 1 << 0, 1 << 9); // SSE3: leaf 1 ECX 0
    has(c1, 1 << 9, 1 << 10); // SSSE3: leaf 1 ECX 9
    has(c1, 1 << 19, 1 << 11); // SSE4.1: leaf 1 ECX 19
    has(c1, 1 << 20, 1 << 12); // SSE4.2: leaf 1 ECX 20
    has(c1, 1 << 23, 1 << 13); // POPCNT: leaf 1 ECX 23
    has(c1, 1 << 13, 1 << 14); // CMPXCHG16B: leaf 1 ECX 13
    m
}

/// The mask of [`FEATURES`] this build was compiled to use that the CPU
/// lacks; 0 when it can run this build (always on a CPU that is not
/// x86-64). With [`TEST_LACKS_VAR`] set, a CPU that passed is answered as
/// lacking AVX2 and FMA (where the build uses them).
#[must_use]
#[inline(never)]
pub fn lacking() -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        // `COMPILED - (have & COMPILED)` is `COMPILED & !have`, written so
        // that it cannot become BMI1's `andn` (the opaque value hides the
        // identity from the optimiser)
        let m = COMPILED - std::hint::black_box(cpu_mask() & COMPILED);
        if m != 0 {
            return m;
        }
        if std::env::var_os(TEST_LACKS_VAR).is_some() {
            return COMPILED & 0b11;
        }
        0
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        0
    }
}

/// The refusal's message for the mask `lacking` (non-zero), handed to `put`
/// a static piece at a time (no allocation, no formatting: the module says
/// why): what the CPU lacks, what this build is for, and the build-from-
/// source route - for x86-64-v2 when the CPU lacks only v3's features,
/// else for the baseline x86-64.
pub fn write_message(lacking: u32, put: &mut dyn FnMut(&'static str)) {
    put("involve: this CPU cannot run this build of Involve: it lacks ");
    let mut first = true;
    // the bit doubled each time, not `1 << i`: a variable shift is BMI2's
    // `shlx` in this build (the scalar path, as in `cpu_mask`)
    let mut bit = 1u32;
    for f in &FEATURES {
        if lacking & std::hint::black_box(bit) != 0 {
            if !first {
                put(", ");
            }
            put(f.name);
            first = false;
        }
        bit = std::hint::black_box(bit + bit);
    }
    put(".\nThis binary is built for ");
    put(if COMPILED & !V2 != 0 {
        "x86-64-v3 (AVX2 and FMA: Intel Haswell, AMD Excavator, 2013 - 2015, and later)"
    } else {
        "x86-64-v2 (SSE4.2 and POPCNT: Intel Nehalem, AMD Bulldozer, 2008 - 2011, and later)"
    });
    put(".\nBuild Involve from source for this CPU (docs/install.md, \"Building from source\"):\n");
    put(if lacking & V2 == 0 {
        "    RUSTFLAGS=\"-C target-cpu=x86-64-v2\" cargo build --release\n"
    } else {
        "    RUSTFLAGS=\"-C target-cpu=x86-64\" cargo build --release\n"
    });
    // what such a build gives (1.0.0's record, 1.0.0): to the bit on a CPU
    // with AVX2 and FMA (the 58 golden runs); on one without, glibc's maths
    // functions take their non-FMA variants and some last bits differ,
    // within the tolerances every other platform is held to
    put(
        "Such a build computes the same equations, slower (each fused multiply-add is a \
         call into libm's fma); on this CPU some results may differ in their last bits \
         (the C library's maths functions), within Involve's stated tolerances.\n",
    );
}

/// The refusal's message as one string (for tests and documentation).
#[must_use]
pub fn message(lacking: u32) -> String {
    let mut s = String::new();
    write_message(lacking, &mut |p| s.push_str(p));
    s
}

/// The check `main` makes first: returns when this CPU can run this build;
/// otherwise writes the message to stderr and exits with
/// [`crate::EXIT_UNAVAILABLE`] (69).
pub fn refuse() {
    let m = lacking();
    if m == 0 {
        return;
    }
    let mut err = std::io::stderr();
    // a message that cannot be written still ends in 69
    write_message(m, &mut |p| {
        let _ = err.write_all(p.as_bytes());
    });
    std::process::exit(crate::EXIT_UNAVAILABLE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_machine_runs_this_build() {
        // the tests run on a machine the build is for (a v3 CPU here)
        if std::env::var_os(TEST_LACKS_VAR).is_none() {
            assert_eq!(lacking(), 0);
        }
    }

    #[test]
    fn the_message_names_what_is_missing_and_the_route() {
        let m = message(0b11);
        assert!(m.contains("it lacks AVX2, FMA.\n"), "{m}");
        assert!(
            m.contains("    RUSTFLAGS=\"-C target-cpu=x86-64-v2\" cargo build --release\n"),
            "{m}"
        );
        // a CPU without SSE4.2 (bit 12) needs the baseline
        let m = message(1 << 12);
        assert!(m.contains("it lacks SSE4.2.\n"), "{m}");
        assert!(m.contains("target-cpu=x86-64\" cargo"), "{m}");
    }

    #[test]
    fn the_masks_are_features_order() {
        assert_eq!(FEATURES[0].name, "AVX2");
        assert_eq!(FEATURES[1].name, "FMA");
        assert_eq!(V2.count_ones(), 6);
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    #[test]
    fn a_v3_build_checks_the_v3_set() {
        // x86-64-v3 is v2 plus the nine above it: all fifteen compiled
        assert_eq!(COMPILED, (1 << FEATURES.len()) - 1);
        assert!(message(1).contains("built for x86-64-v3"));
    }
}
