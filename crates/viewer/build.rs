//! Copies the built web app into `OUT_DIR/app`, where `include_dir!`
//! compiles it into the binary (src/assets.rs).
//!
//! The app is the one TypeScript app of `involve-py/ui/app`: the Python
//! server serves it from disk, this crate from the binary, and there is one
//! source of it.  It is built by npm, not by cargo: `involve/tools/build-app.sh`
//! runs `npm ci && npm run build` there with the nix nodejs (README).  A
//! cargo build must not need node, so when no build is found the binary is
//! made without the app and serves the placeholder page the Python server
//! serves without one (`app.py`), and this script says so as a cargo
//! warning.
//!
//! Where the build is read from: `INVOLVE_APP_DIST` if set, else
//! `../../../involve-py/ui/app/dist` from this crate.  The copy is
//! byte for byte and in a fixed order, so the same dist gives the same
//! binary.

use std::fs;
use std::path::{Path, PathBuf};

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(dst)?;
    let mut names: Vec<_> = fs::read_dir(src)?.collect::<Result<Vec<_>, _>>()?;
    names.sort_by_key(|e| e.file_name());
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

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("app");
    println!("cargo:rerun-if-env-changed=INVOLVE_APP_DIST");
    let dist = match std::env::var_os("INVOLVE_APP_DIST") {
        Some(p) => PathBuf::from(p),
        None => manifest.join("../../../involve-py/ui/app/dist"),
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
    } else {
        println!("cargo:rustc-env=INVOLVE_APP_FILES=0");
        println!(
            "cargo:warning=the web app is not built ({}): `involve serve` will serve a placeholder page; \
             run involve/tools/build-app.sh first",
            dist.display()
        );
    }
}
