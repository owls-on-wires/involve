//! Copies the built web app into `OUT_DIR/app`, where `include_dir!`
//! compiles it into the binary (src/assets.rs).
//!
//! The app is the TypeScript app in `ui/` (its README).  It is built by
//! npm, not by cargo: `tools/build-app.sh` runs `npm ci && npm run build`
//! there with the nix nodejs.  A debug build must not need node, so when no
//! build is found it is made without the app, serves a placeholder page,
//! and this script says so as a cargo warning.  A release build without the
//! app would ship a viewer that shows nothing, so it fails instead, naming
//! the script to run.
//!
//! Where the build is read from: `INVOLVE_APP_DIST` if set, else
//! `../../ui/dist` from this crate.  The copy is byte for byte and in a
//! fixed order, so the same dist gives the same binary.

use std::fs;
use std::path::{Path, PathBuf};

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(dst)?;
    let mut names: Vec<_> = fs::read_dir(src)?.collect::<Result<Vec<_>, _>>()?;
    names.sort_by_key(std::fs::DirEntry::file_name);
    let mut n = 0;
    for e in names {
        let p = e.path();
        let to = dst.join(e.file_name());
        if p.is_dir() {
            n += copy_tree(&p, &to)?;
        } else {
            fs::copy(&p, &to)?;
            n += 1;
        }
    }
    Ok(n)
}

#[expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a build script fails by panicking: cargo prints the message and stops the build"
)]
fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("app");
    println!("cargo:rerun-if-env-changed=INVOLVE_APP_DIST");
    let dist = match std::env::var_os("INVOLVE_APP_DIST") {
        Some(p) => PathBuf::from(p),
        None => manifest.join("../../ui/dist"),
    };
    // A directory: cargo re-runs this script when anything under it changes
    // (a rebuild of the app), or when it appears.
    println!("cargo:rerun-if-changed={}", dist.display());
    if out.exists() {
        fs::remove_dir_all(&out).expect("clear OUT_DIR/app");
    }
    fs::create_dir_all(&out).expect("create OUT_DIR/app");
    if dist.join("index.html").is_file() {
        let n = copy_tree(&dist, &out).expect("copy the app's dist");
        println!("cargo:rustc-env=INVOLVE_APP_FILES={n}");
    } else if std::env::var("PROFILE").as_deref() == Ok("release") {
        panic!(
            "the web app is not built ({}): a release binary must carry it - run tools/build-app.sh first \
             (or set INVOLVE_APP_DIST to a built dist)",
            dist.display()
        );
    } else {
        println!("cargo:rustc-env=INVOLVE_APP_FILES=0");
        println!(
            "cargo:warning=the web app is not built ({}): `involve serve` will serve a placeholder page; \
             run tools/build-app.sh first",
            dist.display()
        );
    }
}
