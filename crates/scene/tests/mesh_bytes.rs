//! A scene's meshes sized before they are read (rung AL.11, 1.26.0's item
//! 4): `Scene::mesh_bytes` counts each body's facets (a binary STL's header,
//! an ASCII STL's `vertex` keywords over three) and multiplies them by
//! `stl::FACET_BYTES`, so `involve run` can hold the total against
//! `stl::MESHES_MOST` before a mesh is built.
//!
//! - the count is the reader's on every STL in the tree, binary and ASCII
//!   (the rung's rule D4), from the bytes and from the file alike;
//! - a binary STL is counted from its header and length alone: a sparse file
//!   of five million facets is counted without its records being read;
//! - an ASCII STL is counted however its text falls into the reader's
//!   pieces (a keyword across the header's end and across a 64 KiB read);
//! - the scene's sizes: a body a mesh, in body order, each body that names
//!   a mesh counted (two bodies on one file, twice), a body whose mesh is
//!   not there left out, the total their sum.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::stl::{FACET_BYTES, MESHES_MOST, count_facets, count_facets_file, read_stl};
use involve_scene::{MeshSize, Scene};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Every `.stl` under `d`, but the folders that are not the tree's own
/// (the build's, the reference set's, the outputs', the app's packages).
fn stls(d: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if !matches!(
                name.as_str(),
                "target" | "reference" | "out" | "node_modules" | ".git" | ".external" | "dist"
            ) {
                stls(&p, out);
            }
        } else if name.to_ascii_lowercase().ends_with(".stl") {
            out.push(p);
        }
    }
}

#[test]
fn the_count_is_the_readers_on_every_stl_in_the_tree() {
    let mut files = Vec::new();
    stls(&root(), &mut files);
    files.sort();
    let (mut binary, mut ascii) = (0, 0);
    for f in &files {
        let bytes = std::fs::read(f).unwrap();
        let Ok(mesh) = read_stl(&bytes) else {
            // not an STL the reader takes (a fuzz seed, a refusal's fixture): the reader
            // refuses it by name after the count, whatever the count is
            continue;
        };
        let n = count_facets(&bytes);
        assert_eq!(
            n,
            mesh.faces.len() as u64,
            "{}: counted {n}, the reader made {} faces",
            f.display(),
            mesh.faces.len()
        );
        assert_eq!(count_facets_file(f).unwrap(), n, "{}", f.display());
        let claimed = bytes.len() >= 84
            && (bytes.len() - 84) as u64
                == 50 * u64::from(u32::from_le_bytes(bytes[80..84].try_into().unwrap()));
        if claimed {
            binary += 1;
        } else {
            ascii += 1;
        }
    }
    println!("{binary} binary and {ascii} ASCII STLs counted as the reader reads them");
    assert!(
        binary >= 100 && ascii >= 3,
        "{binary} binary, {ascii} ASCII"
    );
}

#[test]
fn a_binary_stl_is_counted_from_its_header_and_length_alone() {
    let dir = scratch("al11-sparse");
    let facets: u32 = 5_000_000;
    let sparse = dir.join("sparse.stl");
    let file = std::fs::File::create(&sparse).unwrap();
    // the records are never written: a sparse file of 84 + 50 facets bytes, zeros past the header
    file.set_len(84 + 50 * u64::from(facets)).unwrap();
    drop(file);
    let mut head = vec![0u8; 84];
    head[80..84].copy_from_slice(&facets.to_le_bytes());
    {
        use std::io::{Seek, SeekFrom, Write};
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .open(&sparse)
            .unwrap();
        file.seek(SeekFrom::Start(0)).unwrap();
        file.write_all(&head).unwrap();
    }
    assert_eq!(count_facets_file(&sparse).unwrap(), u64::from(facets));
    // a header whose count is not the length's is not binary: read as text, no `vertex`
    let short = dir.join("short.stl");
    let file = std::fs::File::create(&short).unwrap();
    file.set_len(84 + 50 * u64::from(facets) - 1).unwrap();
    drop(file);
    {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .open(&short)
            .unwrap();
        file.write_all(&head).unwrap();
    }
    assert_eq!(count_facets_file(&short).unwrap(), 0);
    // a file that is not there is refused by name, as the reader refuses it
    let refused = count_facets_file(dir.join("none.stl")).unwrap_err();
    assert_eq!(refused.cause, involve_scene::stl::Cause::Io);
    assert!(
        refused
            .to_string()
            .contains("none.stl: could not be read: "),
        "{refused}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_ascii_stl_is_counted_however_its_text_is_read() {
    let fixture =
        std::fs::read_to_string(root().join("crates/scene/tests/fixtures/tet_ascii.stl")).unwrap();
    let faces = read_stl(fixture.as_bytes()).unwrap().faces.len() as u64;
    assert_eq!(faces, 4);
    // the keyword across the header's 84 bytes, then across the first 64 KiB read after them,
    // and in capitals (the reader lower-cases the text)
    for pad in [
        0,
        80,
        81,
        82,
        83,
        84,
        84 + 65_536 - 3,
        84 + 65_536,
        2 * 65_536 + 17,
    ] {
        let padded = format!("{}{}", " ".repeat(pad), fixture.replace("vertex", "VerTex"));
        let d = scratch(&format!("al11-ascii-{pad}"));
        let p = d.join("tet.stl");
        std::fs::write(&p, &padded).unwrap();
        assert_eq!(
            read_stl(padded.as_bytes()).unwrap().faces.len() as u64,
            faces
        );
        assert_eq!(count_facets(padded.as_bytes()), faces, "pad {pad}");
        assert_eq!(count_facets_file(&p).unwrap(), faces, "pad {pad}");
        let _ = std::fs::remove_dir_all(&d);
    }
    // a near miss is not the word: `vertvertex` is one, `verte x` none
    assert_eq!(count_facets(b"vertvertex vertvertex vertvertex"), 1);
    assert_eq!(count_facets(b"verte x verte x verte x"), 0);
}

#[test]
fn a_scenes_meshes_are_sized_a_body_each() {
    let d = scratch("al11-scene");
    let fixtures = root().join("crates/scene/tests/fixtures");
    let ascii = fixtures.join("tet_ascii.stl");
    let grid = fixtures.join("grid_binary.stl");
    let grid_faces = read_stl(&std::fs::read(&grid).unwrap())
        .unwrap()
        .faces
        .len() as u64;
    let doc = format!(
        r#"{{"involve_scene": 3, "bodies": [
  {{"name": "Frame", "kind": "fixed"}},
  {{"name": "A", "kind": "fixed", "mesh": "{ascii}"}},
  {{"name": "B", "kind": "fixed", "mesh": "{grid}"}},
  {{"name": "C", "kind": "fixed", "mesh": "missing.stl"}},
  {{"name": "D", "kind": "fixed", "mesh": "{grid}"}}
]}}"#,
        ascii = ascii.display(),
        grid = grid.display()
    );
    let p = d.join("scene.json");
    std::fs::write(&p, &doc).unwrap();
    let sc = Scene::load(&p).unwrap();
    let sizes = sc.mesh_bytes();
    let want = [(1, 4), (2, grid_faces), (4, grid_faces)].map(|(body, facets)| MeshSize {
        body,
        facets,
        bytes: facets * FACET_BYTES,
    });
    assert_eq!(sizes, want);
    assert_eq!(MeshSize::total(&sizes), (4 + 2 * grid_faces) * FACET_BYTES);
    assert!(MeshSize::total(&sizes) < MESHES_MOST);
    let _ = std::fs::remove_dir_all(&d);
}

/// The constant is the derivation's sum (its doc comment), and the cap is
/// the frames' default (the owner's Q2 (a): equal to it, separate from it).
#[test]
fn the_facets_bytes_and_the_cap_are_their_derivations() {
    assert_eq!(FACET_BYTES, 385 + 44);
    assert_eq!(MESHES_MOST, 4 * 1024 * 1024 * 1024);
}
