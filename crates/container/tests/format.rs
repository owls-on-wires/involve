//! The one-file formats (GOAL.md, rung V.1): packing is deterministic,
//! unpacking gives every member's bytes back, a scene read from a container
//! has its loose meshes, and every refusal the format names is made, naming
//! the file and the member.  The smoke subset's runs (`tests/smoke/`) are
//! the scenes, so this is the fast tier.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::Write;
use std::path::{Path, PathBuf};

use involve_container::{
    Container, MANIFEST, Manifest, REFUSAL_FILES, RUN_FILES, SCENE, pack, unpack,
};

fn smoke(run: &str) -> PathBuf {
    involve_testkit::smoke_dir().join(run)
}

fn tmp(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
}

fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The smoke runs with their meshes: a scene with two meshes beside it, the
/// faults scene, and r4 with seven meshes in a sibling folder (`../meshes`).
const RUNS: [&str; 3] = ["T1/stop", "T1/faults", "T2/r4_broken"];

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
fn packing_twice_gives_the_same_bytes_and_unpacking_gives_every_member_back() {
    for run in RUNS {
        let src = smoke(run);
        let d = tmp(&format!("pack-{}", run.replace('/', "-")));
        for ext in ["iscene", "isim"] {
            let (a, b) = (d.join(format!("a.{ext}")), d.join(format!("b.{ext}")));
            let pa = pack(&src, &a, None).unwrap_or_else(|e| panic!("{run}: {e}"));
            pack(&src, &b, None).unwrap();
            assert_eq!(read(&a), read(&b), "{run}: .{ext} packed twice differs");
            assert_eq!(pa.bytes, read(&a).len());
            let c = Container::open(&a).unwrap_or_else(|e| panic!("{run}: {e}"));
            // the order: the manifest, the scene, the meshes sorted, the outputs
            let names = c.members().to_vec();
            assert_eq!(names[0], MANIFEST);
            assert_eq!(names[1], SCENE);
            let meshes: Vec<&String> = names.iter().filter(|n| n.starts_with("meshes/")).collect();
            let mut sorted = meshes.clone();
            sorted.sort();
            assert_eq!(meshes, sorted, "{run}");
            assert_eq!(
                names[2..2 + meshes.len()].iter().collect::<Vec<_>>(),
                meshes,
                "{run}"
            );
            let outputs: Vec<&str> = names[2 + meshes.len()..]
                .iter()
                .map(String::as_str)
                .collect();
            if ext == "isim" {
                assert_eq!(outputs, RUN_FILES, "{run}");
                assert!(!c.manifest().refused);
                for o in RUN_FILES {
                    assert!(
                        c.read(o).unwrap() == read(&src.join(o)),
                        "{run}: {o} is the run's file"
                    );
                }
            } else {
                assert!(outputs.is_empty(), "{run}: {outputs:?}");
            }
            assert_eq!(
                c.manifest().name,
                src.file_name().unwrap().to_string_lossy(),
                "{run}"
            );
            // each mesh member is the file the loose scene names, byte for byte
            let loose = involve_scene::Scene::load(src.join("scene.json")).unwrap();
            let packed = c.scene().unwrap();
            for (lb, pb) in loose.bodies.iter().zip(&packed.bodies) {
                let Some(p) = loose.mesh_path(lb) else {
                    continue;
                };
                let m = pb.mesh.as_ref().unwrap();
                assert!(
                    c.read(m).unwrap() == read(&p),
                    "{run}: {m} is {}",
                    p.display()
                );
            }
            // unpacked: the same bytes, member for member, and nothing else
            let u = d.join(format!("u-{ext}"));
            let written = unpack(&a, &u).unwrap_or_else(|e| panic!("{run}: {e}"));
            assert_eq!(written, names);
            let mut files = Vec::new();
            for e in walk(&u) {
                files.push(
                    e.strip_prefix(&u)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
            files.sort();
            let mut want = names.clone();
            want.sort();
            assert_eq!(files, want, "{run}: unpacked files");
            for n in &names {
                assert!(
                    read(&u.join(n)) == c.read(n).unwrap(),
                    "{run}: {n} unpacked"
                );
            }
            // and packed again: the same file (the name kept from involve.json)
            let again = d.join(format!("again.{ext}"));
            pack(&u, &again, None).unwrap();
            assert_eq!(
                read(&again),
                read(&a),
                "{run}: .{ext} unpacked and packed again differs"
            );
            // a zip any tool reads: every member deflated and dated 1980-01-01
            let mut z = zip::ZipArchive::new(std::fs::File::open(&a).unwrap()).unwrap();
            for i in 0..z.len() {
                let f = z.by_index(i).unwrap();
                assert_eq!(
                    f.compression(),
                    zip::CompressionMethod::Deflated,
                    "{run}: {i}"
                );
                let t = f.last_modified().unwrap();
                assert_eq!(
                    (t.year(), t.month(), t.day(), t.hour(), t.minute()),
                    (1980, 1, 1, 0, 0)
                );
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

fn walk(d: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(d).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

#[test]
fn a_scene_read_from_a_container_is_the_loose_scene_with_its_meshes_in_memory() {
    for run in RUNS {
        let src = smoke(run);
        let d = tmp(&format!("scene-{}", run.replace('/', "-")));
        let f = d.join("x.iscene");
        pack(&src, &f, None).unwrap();
        let loose = involve_scene::Scene::load(src.join("scene.json")).unwrap();
        let c = Container::open(&f).unwrap();
        let packed = c.scene().unwrap();
        assert_eq!(packed.path.as_deref(), Some(f.as_path()));
        assert_eq!(packed.bodies.len(), loose.bodies.len());
        let mut n = 0;
        for (lb, pb) in loose.bodies.iter().zip(&packed.bodies) {
            assert_eq!(lb.name, pb.name);
            assert_eq!(lb.guides, pb.guides, "{run}: {}", lb.name);
            assert_eq!(lb.mesh.is_some(), pb.mesh.is_some());
            if lb.mesh.is_none() {
                continue;
            }
            assert_eq!(packed.mesh_path(pb), None, "a member is not a file");
            assert!(packed.mesh_exists(pb));
            assert_eq!(
                packed.mesh_label(pb),
                Some(format!("{}[{}]", f.display(), pb.mesh.as_ref().unwrap()))
            );
            let (lm, pm) = (
                loose.load_mesh(lb).unwrap().unwrap(),
                packed.load_mesh(pb).unwrap().unwrap(),
            );
            assert!(
                lm == pm,
                "{run}: {}'s mesh read from the container differs",
                lb.name
            );
            n += 1;
        }
        assert!(n >= 2, "{run}: {n} meshes");
        // the scenes are one: the same document but for the mesh strings
        let strip = |s: &involve_scene::Scene| {
            let mut d = s.doc().clone();
            if let involve_scene::json::Json::Object(kv) = &mut d
                && let Some((_, involve_scene::json::Json::Array(bs))) =
                    kv.iter_mut().find(|(k, _)| k == "bodies")
            {
                for b in bs {
                    if let involve_scene::json::Json::Object(bkv) = b {
                        bkv.retain(|(k, _)| k != "mesh");
                    }
                }
            }
            d
        };
        assert!(
            strip(&loose) == strip(&packed),
            "{run}: the scene's document changed in packing"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// A zip of `members` written as given (names unchecked), for the
/// refusals.
fn raw_zip(path: &Path, members: &[(&str, &[u8])]) {
    let mut zw = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let o = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (n, b) in members {
        zw.start_file(*n, o).unwrap();
        zw.write_all(b).unwrap();
    }
    zw.finish().unwrap();
}

fn refused(path: &Path) -> String {
    match Container::open(path) {
        Ok(_) => panic!("{}: opened, should be refused", path.display()),
        Err(e) => e.0,
    }
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
fn every_refusal_names_the_file_and_what_is_wrong() {
    let d = tmp("refusals");
    let src = smoke("T1/stop");
    let good = d.join("good.isim");
    pack(&src, &good, None).unwrap();
    let c = Container::open(&good).unwrap();
    let all: Vec<(String, Vec<u8>)> = c.all_members().unwrap();
    let borrow = |m: &[(String, Vec<u8>)]| {
        m.iter()
            .map(|(n, b)| (n.clone(), b.clone()))
            .collect::<Vec<_>>()
    };
    let write_case = |name: &str, m: &[(String, Vec<u8>)]| -> PathBuf {
        let p = d.join(name);
        let refs: Vec<(&str, &[u8])> = m.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
        raw_zip(&p, &refs);
        p
    };
    let shown = |p: &Path| p.display().to_string();
    // not a zip
    let p = d.join("text.isim");
    std::fs::write(&p, b"not a zip").unwrap();
    let e = refused(&p);
    assert!(
        e.starts_with(&shown(&p)) && e.contains("not an Involve container (not a zip"),
        "{e}"
    );
    // a newer layout: refused by its version, named, before anything else is judged
    let mut m = borrow(&all);
    m[0].1 = String::from_utf8(m[0].1.clone())
        .unwrap()
        .replace("\"version\": 1", "\"version\": 2")
        .into_bytes();
    m.push(("future.bin".into(), b"x".to_vec()));
    let p = write_case("newer.isim", &m);
    let e = refused(&p);
    assert!(
        e.contains(".isim format version 2 is newer than this involve")
            && e.contains("(version 1)"),
        "{e}"
    );
    // each member the format needs, missing, named
    for (gone, why) in [
        ("scene.json", "missing member scene.json"),
        (
            "meshes/A.stl",
            "missing member meshes/A.stl (body A's mesh)",
        ),
        ("tendon.npz", "missing member tendon.npz (a run's output)"),
        ("summary.md", "missing member summary.md (a run's output)"),
    ] {
        let m: Vec<_> = borrow(&all)
            .into_iter()
            .filter(|(n, _)| n != gone)
            .collect();
        let p = write_case(&format!("no-{}.isim", gone.replace('/', "-")), &m);
        let e = refused(&p);
        assert!(e.starts_with(&shown(&p)) && e.contains(why), "{gone}: {e}");
    }
    let m: Vec<_> = borrow(&all)
        .into_iter()
        .filter(|(n, _)| n != MANIFEST)
        .collect();
    assert!(refused(&write_case("no-manifest.isim", &m)).contains("no involve.json member"));
    // a refusal's .isim needs its two files, and only those
    let mut m: Vec<_> = borrow(&all)
        .into_iter()
        .filter(|(n, _)| !["trajectory.npz", "tendon.npz"].contains(&n.as_str()))
        .collect();
    m[0].1 = Manifest::new(involve_container::Format::Sim, "stop", true).to_bytes();
    assert!(Container::open(write_case("refusal.isim", &m)).is_ok());
    let short: Vec<_> = m
        .iter()
        .filter(|(n, _)| n != REFUSAL_FILES[0])
        .cloned()
        .collect();
    assert!(
        refused(&write_case("refusal-short.isim", &short))
            .contains("missing member events.csv (a refusal's file)")
    );
    // names that would leave the folder it is unpacked into
    for (bad, why) in [
        ("../evil.txt", "holds '..'"),
        ("meshes/../../evil.stl", "holds '..'"),
        ("/etc/evil", "is an absolute path"),
        ("meshes\\evil.stl", "backslash"),
        ("C:/evil", "holds ':'"),
    ] {
        let mut m = borrow(&all);
        m.push((bad.into(), b"x".to_vec()));
        let p = write_case("badname.isim", &m);
        let e = refused(&p);
        assert!(e.starts_with(&shown(&p)) && e.contains(why), "{bad:?}: {e}");
        assert!(unpack(&p, &d.join("never")).is_err());
        assert!(
            !d.join("never").exists() && !d.join("evil.txt").exists(),
            "{bad:?}: unpack wrote something"
        );
    }
    // a scene naming a mesh outside meshes/ (or out of the container)
    let mut m = borrow(&all);
    m[1].1 = String::from_utf8(m[1].1.clone())
        .unwrap()
        .replace("\"meshes/A.stl\"", "\"../A.stl\"")
        .into_bytes();
    let e = refused(&write_case("outside.isim", &m));
    assert!(
        e.contains("body A's mesh \"../A.stl\" is not a member under meshes/"),
        "{e}"
    );
    // the manifest first; no stranger; no twin; the extension agreeing
    let mut m = borrow(&all);
    m.swap(0, 1);
    assert!(
        refused(&write_case("order.isim", &m)).contains("involve.json is not the first member")
    );
    let mut m = borrow(&all);
    m.push(("notes.txt".into(), b"x".to_vec()));
    assert!(
        refused(&write_case("extra.isim", &m))
            .contains("member \"notes.txt\" is not part of the format")
    );
    let mut m = borrow(&all);
    m.push(("meshes/Z.stl".into(), b"x".to_vec()));
    assert!(
        refused(&write_case("extra-mesh.isim", &m)).contains("a mesh scene.json does not name")
    );
    let mut m = borrow(&all);
    m.push(("dupAAAA1".into(), b"x".to_vec()));
    m.push(("dupAAAA2".into(), b"y".to_vec()));
    let p = write_case("dup.isim", &m);
    let bytes = read(&p);
    let patched: Vec<u8> = {
        let (mut out, mut i) = (Vec::new(), 0);
        while i < bytes.len() {
            if bytes[i..].starts_with(b"dupAAAA2") {
                out.extend_from_slice(b"dupAAAA1");
                i += 8;
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        }
        out
    };
    std::fs::write(&p, patched).unwrap();
    let e = refused(&p);
    assert!(
        e.contains("two members named \"dupAAAA1\"") || e.contains("dupAAAA1"),
        "{e}"
    );
    let p = d.join("good.iscene");
    std::fs::copy(&good, &p).unwrap();
    assert!(refused(&p).contains("its involve.json says format \"isim\", its extension .iscene"));
    // unpacking: into a new or empty folder only
    std::fs::create_dir_all(d.join("full")).unwrap();
    std::fs::write(d.join("full/x"), b"x").unwrap();
    assert!(
        unpack(&good, &d.join("full"))
            .unwrap_err()
            .0
            .contains("not empty")
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn packing_refuses_what_it_cannot_pack() {
    let d = tmp("pack-refusals");
    // an output that is neither format
    assert!(
        pack(&smoke("T1/stop"), &d.join("x.zip"), None)
            .unwrap_err()
            .0
            .contains("must end in .iscene or .isim")
    );
    // a folder without a run, packed as a run
    let s = d.join("scene-only");
    std::fs::create_dir_all(&s).unwrap();
    for f in ["scene.json", "A.stl", "B.stl"] {
        std::fs::copy(smoke("T1/stop").join(f), s.join(f)).unwrap();
    }
    assert!(pack(&s, &d.join("y.iscene"), None).is_ok());
    let e = pack(&s, &d.join("y.isim"), None).unwrap_err().0;
    assert!(e.contains("no events.csv beside the scene"), "{e}");
    // a mesh that is not there
    std::fs::remove_file(s.join("B.stl")).unwrap();
    let e = pack(&s, &d.join("z.iscene"), None).unwrap_err().0;
    assert!(
        e.contains("body B's mesh") && e.contains("is not a file"),
        "{e}"
    );
    // a folder with two scenes and none named scene.json
    let t = d.join("two");
    std::fs::create_dir_all(&t).unwrap();
    for n in ["a.json", "b.json"] {
        std::fs::copy(smoke("T1/hang_down/scene.json"), t.join(n)).unwrap();
    }
    assert!(
        pack(&t, &d.join("t.iscene"), None)
            .unwrap_err()
            .0
            .contains("2 scene files (a.json, b.json)")
    );
    // two different meshes of one name get two members
    let u = d.join("twins");
    std::fs::create_dir_all(u.join("p")).unwrap();
    std::fs::create_dir_all(u.join("q")).unwrap();
    std::fs::copy(smoke("T1/stop/A.stl"), u.join("p/M.stl")).unwrap();
    std::fs::copy(smoke("T1/stop/B.stl"), u.join("q/M.stl")).unwrap();
    let text = std::fs::read_to_string(smoke("T1/stop/scene.json"))
        .unwrap()
        .replace("\"mesh\": \"A.stl\"", "\"mesh\": \"p/M.stl\"")
        .replace("\"mesh\": \"B.stl\"", "\"mesh\": \"q/M.stl\"");
    std::fs::write(u.join("scene.json"), text).unwrap();
    pack(&u, &d.join("twins.iscene"), None).unwrap();
    let c = Container::open(d.join("twins.iscene")).unwrap();
    assert_eq!(c.meshes(), ["meshes/M.stl", "meshes/M-2.stl"]);
    assert!(c.read("meshes/M-2.stl").unwrap() == read(&smoke("T1/stop/B.stl")));
    assert_eq!(c.manifest().name, "twins");
    let _ = std::fs::remove_dir_all(&d);
}
