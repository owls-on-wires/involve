//! The CPU check (rung V.8, `involve_cli::cpu`): the x86-64 binary is
//! built for x86-64-v3 and refuses, by name and with exit 69, a CPU
//! without AVX2 and FMA, instead of dying of an illegal instruction.
//!
//! Two ways in:
//! - the test hook `INVOLVE_TEST_CPU_LACKS` (any machine the build runs on):
//!   the words and the status, for every command;
//! - the real thing, under qemu's user-mode emulator with older CPU models
//!   (`qemu-x86_64 -cpu Westmere`: no AVX at all; `SandyBridge`: AVX, no
//!   AVX2 or FMA; `IvyBridge`; `Opteron_G5`: AMD's FMA and AVX without AVX2):
//!   qemu reports the model's CPUID and faults on any instruction the model
//!   lacks, so a check that itself used one (it did, twice, while it was
//!   written: `involve_cli::cpu` says how) dies here. A `Haswell` runs. qemu
//!   is `INVOLVE_QEMU_X86_64` or `qemu-x86_64` on the PATH; without either
//!   the test prints SKIPPED, unless `INVOLVE_REQUIRE_QEMU` is set (CI's
//!   checks job and the rung's gate set it), when it fails.

#![cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::PathBuf;
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

fn text(o: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn the_hook_refuses_every_command_by_name() {
    let want = involve_cli::cpu::message(0b11);
    assert!(want.contains("it lacks AVX2, FMA.\n"), "{want}");
    for args in [
        &["version"][..],
        &["--help"],
        &["run", "nowhere.json"],
        &["serve", "."],
        &["no-such-command"],
    ] {
        let o = Command::new(BIN)
            .args(args)
            .env(involve_cli::cpu::TEST_LACKS_VAR, "1")
            .output()
            .unwrap();
        let (out, err) = text(&o);
        assert_eq!(o.status.code(), Some(69), "{args:?}: {err}");
        assert_eq!(err, want, "{args:?}");
        assert!(out.is_empty(), "{args:?}: {out}");
    }
}

#[test]
fn the_message_names_the_requirement_and_the_route() {
    let m = involve_cli::cpu::message(0b11);
    for words in [
        "involve: this CPU cannot run this build of Involve: it lacks AVX2, FMA.",
        "This binary is built for x86-64-v3 (AVX2 and FMA",
        "Build Involve from source for this CPU (docs/install.md, \"Building from source\"):",
        "RUSTFLAGS=\"-C target-cpu=x86-64-v2\" cargo build --release",
        "the same equations, slower",
        "within Involve's stated tolerances",
    ] {
        assert!(m.contains(words), "{words:?} in {m}");
    }
}

/// qemu-x86_64, or `None` when it is not here and not required.
fn qemu() -> Option<PathBuf> {
    if let Some(q) = std::env::var_os("INVOLVE_QEMU_X86_64") {
        return Some(q.into());
    }
    let found = std::env::var_os("PATH").and_then(|p| {
        std::env::split_paths(&p)
            .map(|d| d.join("qemu-x86_64"))
            .find(|q| q.is_file())
    });
    if found.is_none() {
        assert!(
            std::env::var_os("INVOLVE_REQUIRE_QEMU").is_none(),
            "INVOLVE_REQUIRE_QEMU is set and there is no qemu-x86_64 (PATH or INVOLVE_QEMU_X86_64)"
        );
        println!("SKIPPED: no qemu-x86_64 on the PATH (nix-shell -p qemu; CI installs qemu-user)");
    }
    found
}

#[test]
fn older_cpus_are_refused_under_qemu() {
    let Some(q) = qemu() else { return };
    // (model, what it lacks of x86-64-v3, as the message lists it)
    let cases = [
        (
            "Westmere",
            "AVX2, FMA, AVX, BMI1, BMI2, LZCNT, MOVBE, F16C, XSAVE",
        ),
        ("SandyBridge", "AVX2, FMA, BMI1, BMI2, LZCNT, MOVBE, F16C"),
        ("IvyBridge", "AVX2, FMA, BMI1, BMI2, LZCNT, MOVBE"),
        ("Opteron_G5", "AVX2, BMI1, BMI2, MOVBE"),
    ];
    for (model, lacks) in cases {
        for args in [&["version"][..], &["run", "nowhere.json"]] {
            let o = Command::new(&q)
                .args(["-cpu", model, BIN])
                .args(args)
                .output()
                .unwrap();
            let (out, err) = text(&o);
            // qemu's own warnings (features its TCG lacks) aside
            let err: Vec<&str> = err
                .lines()
                .filter(|l| !l.starts_with("qemu-x86_64: warning"))
                .collect();
            let err = err.join("\n");
            assert_eq!(
                o.status.code(),
                Some(69),
                "{model} {args:?}: {:?} {err}",
                o.status
            );
            assert!(
                err.starts_with(&format!(
                    "involve: this CPU cannot run this build of Involve: it lacks {lacks}.\n"
                )),
                "{model}: {err}"
            );
            assert!(
                err.contains("RUSTFLAGS=\"-C target-cpu=x86-64-v2\" cargo build --release"),
                "{model}: {err}"
            );
            assert!(out.is_empty(), "{model}: {out}");
            println!("{model} {args:?}: refused, 69, lacks {lacks}");
        }
    }
    // a CPU that has x86-64-v3 runs: the version, and a run to the bit
    let o = Command::new(&q)
        .args(["-cpu", "Haswell", BIN, "version"])
        .output()
        .unwrap();
    assert!(o.status.success(), "Haswell: {:?} {}", o.status, text(&o).1);
    let scene = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down");
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "cpu-haswell");
    let o = Command::new(&q)
        .args(["-cpu", "Haswell", BIN, "run"])
        .arg(scene.join("scene.json"))
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "Haswell run: {:?} {}",
        o.status,
        text(&o).1
    );
    let read = |p: PathBuf| std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert!(read(out.join("events.csv")) == read(scene.join("events.csv")));
    println!("Haswell: runs (version; T1/hang_down's events.csv the reference's)");
    let _ = std::fs::remove_dir_all(&out);
}
