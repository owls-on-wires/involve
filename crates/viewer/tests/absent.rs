//! F-1's absent quantities (rung M.4a, 1.2.0; v1.1's N.6 part 2 ruled
//! that what no output file holds is named, not added): `ui/README.md`'s
//! "Absent" item names them, and this holds the list to the files.
//!
//! - A tendon run's `motor_current` is NaN in every frame (the smoke
//!   runs, fast tier; the reference set's tendon runs, full tier), while
//!   `tendon.npz` holds `drive`, `stop_force` and `v`.
//! - A particle run (the reference set's capstan, cascade and r4, full
//!   tier) writes no `tendon.npz`, and its `trajectory.npz` has no
//!   `drive` and no `stop_force`; it has `motor_torque`, which the README
//!   says is held but not read.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::Path;

use involve_viewer::npz::Npz;

/// The README's "Absent" item, from its first line to the next item.
fn readme_absent() -> String {
    let p = involve_testkit::repo_root().join("ui/README.md");
    let text = std::fs::read_to_string(&p).unwrap();
    let start = text
        .find("\n- Absent:")
        .unwrap_or_else(|| panic!("{}: no Absent item", p.display()));
    let rest = &text[start + 1..];
    let end = rest[1..].find("\n- ").map_or(rest.len(), |i| i + 1);
    rest[..end].to_string()
}

fn members(p: &Path) -> Vec<String> {
    Npz::open(p).unwrap().files()
}

/// Every value of a run's `motor_current`, and how many are NaN.
fn currents(p: &Path) -> (usize, usize) {
    let mut z = Npz::open(p).unwrap();
    let a = z.array("motor_current").unwrap().to_f64().unwrap();
    (a.len(), a.iter().filter(|x| x.is_nan()).count())
}

#[test]
fn the_readme_names_what_no_file_holds() {
    let item = readme_absent();
    for name in [
        "`drive`",
        "`stop_force`",
        "`motor_current`",
        "`motor_torque`",
        "`v`",
    ] {
        assert!(
            item.contains(name),
            "the README's Absent item does not name {name}:\n{item}"
        );
    }
    // the smoke runs (tendon runs): motor_current all NaN; the forces in tendon.npz
    let t1 = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
    let mut seen = 0;
    for e in std::fs::read_dir(&t1).unwrap() {
        let dir = e.unwrap().path();
        let traj = dir.join("trajectory.npz");
        if !traj.is_file() {
            continue;
        }
        let (n, nan) = currents(&traj);
        assert_eq!(nan, n, "{}: motor_current not all NaN", traj.display());
        let z = Npz::open(&dir.join("tendon.npz")).unwrap();
        for k in ["drive", "stop_force", "v"] {
            assert!(z.has(k), "{}: no {k} in tendon.npz", dir.display());
        }
        seen += 1;
    }
    println!("{seen} smoke runs: motor_current NaN in every frame");
    assert!(seen >= 5, "{seen}");
}

#[test]
fn a_particle_run_holds_no_drive_or_stop_force() {
    let Some(root) = involve_testkit::reference("F-1's absent quantities on the V runs") else {
        return;
    };
    // the reference set's viewer runs: a particle run (no tendon.npz: capstan, cascade, r4) has
    // no drive and no stop force in its trajectory.npz, and has motor_torque; a tendon run's
    // motor_current is NaN in every frame
    let (mut particle, mut tendon) = (0, 0);
    for e in std::fs::read_dir(root.join("V/runs")).unwrap() {
        let dir = e.unwrap().path();
        let traj = dir.join("trajectory.npz");
        if !traj.is_file() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        if dir.join("tendon.npz").is_file() {
            let (n, nan) = currents(&traj);
            assert!(n > 0 && nan == n, "{name}: {nan} of {n} NaN");
            println!("{name} (tendon): motor_current {n} values, all NaN");
            tendon += 1;
        } else {
            let z = Npz::open(&traj).unwrap();
            let tm = members(&traj);
            assert!(!z.has("drive") && !z.has("stop_force"), "{name}: {tm:?}");
            assert!(z.has("motor_torque"), "{name}: {tm:?}");
            println!(
                "{name} (particle): {} members, none `drive` or `stop_force`",
                tm.len()
            );
            particle += 1;
        }
    }
    assert!(
        particle >= 3 && tendon >= 2,
        "{particle} particle, {tendon} tendon runs"
    );
}
