//! Writes one of the scale ladder's scenes (rung AL.3,
//! `involve_testkit::scalegen`) into a folder, for `tools/profile.sh` to
//! measure: `scalegen FAMILY N DURATION DIR` writes `DIR/scene/scene.json`
//! and its meshes under `DIR/meshes/` (the contacts' `floor.stl` and
//! `pin.stl`, the mesh family's `drum.stl`; the layout `profile.sh
//! --duration` copies a scene in) and prints the scene's path.  `FAMILY`
//! is `chain`, `drum`, `contacts` or `mesh`; `serial` writes the chain of
//! `parent`s whose last body has N parents.  Exit 64 on a usage error, 73
//! on a file it cannot write.

use std::path::Path;
use std::process::ExitCode;

use involve_testkit::scalegen::{Family, Written, serial_chain};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: scalegen chain|drum|contacts|mesh|serial N DURATION DIR";
    let [family, n, duration, dir] = args.as_slice() else {
        eprintln!("{usage}");
        return ExitCode::from(64);
    };
    let (Ok(n), Ok(duration)) = (n.parse::<usize>(), duration.parse::<f64>()) else {
        eprintln!("scalegen: N a count and DURATION a number of seconds; {usage}");
        return ExitCode::from(64);
    };
    let written = if family == "serial" {
        Ok(Written {
            json: serial_chain(n, duration),
            meshes: Vec::new(),
        })
    } else if let Some(f) = Family::by_name(family) {
        f.scene(n, duration)
    } else {
        Err(format!("no family {family:?}; {usage}"))
    };
    let path = match written {
        Ok(w) => w.write(Path::new(dir)),
        Err(e) => {
            eprintln!("scalegen: {e}");
            return ExitCode::from(64);
        }
    };
    match path {
        Ok(p) => {
            println!("{}", p.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("scalegen: {e}");
            ExitCode::from(73)
        }
    }
}
