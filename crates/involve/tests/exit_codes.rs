//! The exit statuses (rung V.2, 1.0.0), one test each against the
//! binary, every one asking that the message names what it is about (the
//! file, the field or the request); the panic hook by the hidden flag that
//! panics on purpose; the viewer's request boundary by the request that
//! panics on purpose.  The smoke subset's scenes, changed in a scratch
//! folder; the fast tier.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use involve_scene::json::Json;

fn run(args: &[&dyn AsRef<std::ffi::OsStr>]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_involve"));
    c.env("INVOLVE_NO_BROWSER", "1");
    for a in args {
        c.arg(a);
    }
    c.output().expect("the binary runs")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn tmp(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
}

/// A case's scene (`tests/cases/<case>/scene.json`) as one line of JSON
/// (rung AN.6: the files are the version-19 writer's, one item a line; the
/// edits below are written against an element on one line, as the scenes
/// were hand-written before the rewrite).
fn case_text(case: &str) -> String {
    one_line(&repo_text(&format!("tests/cases/{case}/scene.json")))
}

/// A file of the repository, by its path from the root.
fn repo_text(rel: &str) -> String {
    std::fs::read_to_string(involve_testkit::repo_root().join(rel)).unwrap()
}

/// A scene's text as one line of JSON (`DumpOptions::compact`).
fn one_line(text: &str) -> String {
    let doc = involve_scene::json::loads(text).unwrap();
    involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::compact())
}

/// A smoke scene's scene.json, `edit` applied to its text, written into
/// `d` (with the meshes it names copied beside it).
fn edited(run: &str, d: &Path, edit: impl Fn(String) -> String) -> PathBuf {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join(run);
    std::fs::create_dir_all(d).unwrap();
    for e in std::fs::read_dir(&src).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "stl") {
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
    }
    let text = std::fs::read_to_string(src.join("scene.json")).unwrap();
    let out = edit(text.clone());
    assert_ne!(out, text, "{run}: the edit changed nothing");
    std::fs::write(d.join("scene.json"), out).unwrap();
    d.join("scene.json")
}

/// The status, asked to be `want`, and stderr, asked to name each of
/// `names`.
fn expect(o: &Output, want: i32, names: &[&str]) {
    let e = stderr(o);
    assert_eq!(o.status.code(), Some(want), "{e}");
    for n in names {
        assert!(e.contains(n), "the message names {n:?}: {e}");
    }
}

#[test]
fn exit_0_a_run_that_ran() {
    let d = tmp("exit0");
    let sc =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down/scene.json");
    let o = run(&[&"run", &sc, &"--out", &d.join("out")]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let help = run(&[&"--help"]);
    assert_eq!(help.status.code(), Some(0));
    // the statuses are documented in --help, each one
    let text = String::from_utf8_lossy(&help.stdout).into_owned();
    for code in ["0 ", "1 ", "2 ", "64 ", "65 ", "70 ", "74 "] {
        assert!(
            text.contains(&format!("\n  {code}")),
            "--help lists {code}: {text}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn exit_1_a_run_that_stopped() {
    // T1/drum_p1.2mm with its drum turned the other way, four turns: it
    // winds the cord in until the step cannot converge
    let d = tmp("exit1");
    let sc = edited("T1/drum_p1.2mm", &d.join("in"), |t| {
        let mut j = involve_scene::json::loads(&t).unwrap();
        let involve_scene::json::Json::Object(top) = &mut j else {
            panic!("a scene is an object")
        };
        let drives = top.iter_mut().find(|(k, _)| k == "drives").unwrap();
        let involve_scene::json::Json::Array(ds) = &mut drives.1 else {
            panic!("drives is a list")
        };
        let involve_scene::json::Json::Object(d0) = &mut ds[0] else {
            panic!("a drive is an object")
        };
        let angle = d0.iter_mut().find(|(k, _)| k == "angle").unwrap();
        angle.1 = involve_scene::json::loads("[[0.0, 0.0], [0.45, -40.0]]").unwrap();
        involve_scene::json::dumps(&j, &involve_scene::json::DumpOptions::scene())
    });
    let out = d.join("out");
    let o = run(&[&"run", &sc, &"--out", &out]);
    expect(&o, 1, &[sc.to_str().unwrap(), "stopped at t = "]);
    // its frames up to the stop are written
    assert!(out.join("trajectory.npz").exists());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn exit_2_a_scene_the_start_checks_refuse() {
    // T1/stop with its land guide lifted 0.1 mm off A's top face
    let d = tmp("exit2");
    let sc = edited("T1/stop", &d.join("in"), |t| {
        t.replace(
            "\"name\": \"land\",\n     \"point\": [\n      0,\n      0,\n      0\n     ]",
            "\"name\": \"land\",\n     \"point\": [\n      0,\n      0,\n      0.0001\n     ]",
        )
    });
    let o = run(&[&"check", &sc]);
    expect(&o, 2, &["guide_off_mesh", "refused to start"]);
    let o = run(&[&"run", &sc, &"--out", &d.join("out")]);
    expect(&o, 2, &["refused to start; see ", "summary.md"]);
    // rung AG.3: pack refuses it too, no file written, and its help's exit
    // status line says 2
    let x = d.join("x.iscene");
    let o = run(&[&"pack", &sc, &"-o", &x]);
    expect(&o, 2, &["guide_off_mesh", "not packed", "--no-check"]);
    assert!(!x.exists());
    let help = run(&[&"help", &"pack"]);
    let flat = String::from_utf8_lossy(&help.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        flat.contains("exit status: 0 written, 2 refused"),
        "pack's help: {flat}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// A binary STL of `n` facets at `p` as a sparse file: its header and a
/// first record whose x is NaN, the rest never written (zeros).  The
/// reader refuses it (65, the NaN) if it ever reads the records; the mesh
/// cap sizes it from the header and the length alone.
fn sparse_stl(p: &Path, n: u64) {
    let f = std::fs::File::create(p).unwrap();
    f.set_len(84 + 50 * n).unwrap();
    let mut head = vec![0u8; 84 + 50];
    head[80..84].copy_from_slice(&u32::try_from(n).unwrap().to_le_bytes());
    head[84 + 12..84 + 16].copy_from_slice(&f32::NAN.to_le_bytes());
    let mut f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
    f.write_all(&head).unwrap();
}

#[test]
fn exit_2_a_scene_whose_meshes_pass_their_cap() {
    use involve_scene::stl::{FACET_BYTES, MESHES_MOST};
    // rung AL.11: T1/stop's two meshes replaced by sparse STLs of half the cap's facets and
    // one more each, so together they pass it; refused before either is read (their NaN
    // would be a 65), by run, its dry run and check alike, and nothing written
    let d = tmp("exit2-meshes");
    let half = MESHES_MOST / FACET_BYTES / 2 + 1;
    let sc = edited("T1/stop", &d.join("in"), |t| {
        t.replace("\"mesh\": \"B.stl\"", "\"mesh\": \"C.stl\"")
    });
    sparse_stl(&d.join("in/A.stl"), half + 1);
    sparse_stl(&d.join("in/C.stl"), half);
    let total = (2 * half + 1) * FACET_BYTES;
    assert!(total > MESHES_MOST);
    let names = [
        "refused: its meshes would take more than the cap",
        &format!(
            "({total} B: 2 meshes, {} facets x {FACET_BYTES} B",
            2 * half + 1
        ),
        &format!("({MESHES_MOST} B, involve limits: mesh.memory_most)"),
        &format!("bodies[0](A).mesh {}", d.join("in/A.stl").display()),
    ];
    let out = d.join("out");
    let o = run(&[&"run", &sc, &"--out", &out]);
    expect(&o, 2, &names);
    assert!(!out.exists(), "a refused run made its folder");
    expect(&run(&[&"run", &sc, &"--dry-run"]), 2, &names);
    expect(&run(&[&"check", &sc]), 2, &names);
    // the same scene under the cap (C the smoke scene's own B beside A): the reader reads A,
    // and refuses its NaN by name (65)
    std::fs::copy(d.join("in/B.stl"), d.join("in/C.stl")).unwrap();
    let o = run(&[&"check", &sc]);
    expect(&o, 65, &["A.stl", "not finite"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn exit_64_a_command_line_that_is_wrong() {
    for (args, names) in [
        (vec!["frobnicate"], vec!["unknown command \"frobnicate\""]),
        (
            vec!["run", "a.json", "--frob"],
            vec!["involve run", "--frob"],
        ),
        (vec!["check"], vec!["involve check: a scene"]),
        (vec!["serve", "--port", "x"], vec!["--port \"x\""]),
        (vec!["pack", "x", "-o", "y.zip"], vec!["-o y.zip"]),
        // rung V.3: --duration within the scene's own bound (1e300 ran
        // until killed)
        (
            vec!["run", "a.json", "--out", "d", "--duration", "1e300"],
            vec!["--duration needs a time in seconds: a duration > 0 and <= 3600 s"],
        ),
        (
            vec!["run", "a.json", "--out", "d", "--duration", "0"],
            vec!["a duration > 0"],
        ),
    ] {
        let a: Vec<&dyn AsRef<std::ffi::OsStr>> = args
            .iter()
            .map(|s| s as &dyn AsRef<std::ffi::OsStr>)
            .collect();
        expect(&run(&a), 64, &names);
    }
}

/// An argument that is not UTF-8 (a Unix path can be any bytes): a usage
/// error naming the argument, never `std::env::args`'s panic, which
/// before V.2's second pass aborted the process (134) when the panic
/// hook read the arguments the same way.
#[cfg(unix)]
#[test]
fn exit_64_an_argument_that_is_not_utf8() {
    use std::os::unix::ffi::OsStrExt;
    let bad = std::ffi::OsStr::from_bytes(b"a\xff.json");
    for args in [
        vec![&"check" as &dyn AsRef<std::ffi::OsStr>, &bad],
        vec![&"run", &bad, &"--out", &"x"],
        vec![&"version", &bad],
    ] {
        expect(&run(&args), 64, &["not valid UTF-8", "a\u{fffd}.json"]);
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a paragraph, each beside its edit; rung AN.6 set two edits in the document"
)]
fn exit_65_an_input_that_is_not_valid() {
    let d = tmp("exit65");
    // a field of the wrong type: the message names the file and the field
    let sc = edited("T1/hang_down", &d.join("field"), |t| {
        let i = t.find("\"duration\": ").unwrap() + "\"duration\": ".len();
        let j = i + t[i..].find([',', '\n']).unwrap();
        format!("{}\"long\"{}", &t[..i], &t[j..])
    });
    let o = run(&[&"check", &sc]);
    expect(
        &o,
        65,
        &[sc.to_str().unwrap(), "scenario.duration", "\"long\""],
    );
    let o = run(&[&"run", &sc, &"--out", &d.join("out")]);
    expect(&o, 65, &[sc.to_str().unwrap(), "scenario.duration"]);
    // not JSON at all
    let bad = d.join("bad.json");
    std::fs::write(&bad, "{ not json").unwrap();
    expect(&run(&[&"check", &bad]), 65, &[bad.to_str().unwrap()]);
    // a damaged container
    let iscene = d.join("bad.iscene");
    std::fs::write(&iscene, b"PK\x03\x04 not really").unwrap();
    expect(
        &run(&[&"check", &iscene]),
        65,
        &[iscene.to_str().unwrap(), "not an Involve container"],
    );
    // a mesh the scene names that is not there: the scene's fault, found
    // by the start checks (a loose scene's meshes are its own part)
    let sc = edited("T1/stop", &d.join("mesh"), |t| t + " ");
    std::fs::remove_file(d.join("mesh/A.stl")).unwrap();
    expect(&run(&[&"check", &sc]), 65, &["A.stl"]);
    // a mesh that is not an STL (rung V.3; V.2 read it as an empty mesh
    // and refused the guide on it, 2): the file named, the reason said
    let sc = edited("T1/stop", &d.join("notstl"), |t| t + " ");
    std::fs::write(d.join("notstl/A.stl"), b"twenty bytes of text").unwrap();
    for o in [
        run(&[&"check", &sc]),
        run(&[&"run", &sc, &"--out", &d.join("notstl_out")]),
    ] {
        expect(&o, 65, &["notstl/A.stl", "not an STL: 20 bytes"]);
    }
    // a scene's number that is not finite (rung V.3: "mass": NaN stopped
    // the run at t = 0 with "SVD did not converge"): refused at load, the
    // body named; check and run alike
    let sc = edited("T1/stop", &d.join("nan"), |t| {
        t.replacen("\"mass\": 0.05", "\"mass\": NaN", 1)
    });
    for o in [
        run(&[&"check", &sc]),
        run(&[&"run", &sc, &"--out", &d.join("nan_out")]),
    ] {
        expect(
            &o,
            65,
            &[
                sc.to_str().unwrap(),
                "bodies[1](B).mass",
                "a finite number",
                "NaN",
            ],
        );
    }
    // a value out of its bound: a step of 1e-30 s
    let sc = edited("T1/stop", &d.join("step"), |t| {
        t.replacen("\"step\": 0.0001", "\"step\": 1e-30", 1)
    });
    expect(
        &run(&[&"check", &sc]),
        65,
        &[
            sc.to_str().unwrap(),
            // the version-19 reader's path (rung AN.6: `tendons.settings` is `solver`)
            "solver.step",
            "a step >= 1e-7 and <= 1 s",
        ],
    );
    // a guide's extent beyond any sample count (rung V.2's second pass:
    // `u0 = 1e308` overflowed `ceil(x) + 1`, exit 70): the scene file, the
    // body's guide by its place in the file, the step
    let sc = edited("T1/stop", &d.join("u0"), |t| {
        t.replacen("\"u0\": -0.01,", "\"u0\": 1e308,", 1)
    });
    for o in [
        run(&[&"check", &sc]),
        run(&[
            &"run",
            &sc,
            &"--out",
            &d.join("u0out"),
            &"--duration",
            &"0.02",
        ]),
    ] {
        expect(
            &o,
            65,
            &[
                sc.to_str().unwrap(),
                // since rung V.3 the input rules refuse it at load, by its
                // field (GUIDE's bound); the count's own bound, which
                // refused it in V.2, stays behind them (guides::tests)
                "bodies[0](A).guides[0](land).u0",
                "a guide's number >= -1000 and <= 1000",
            ],
        );
    }
    // the design check asked for: refused by name until rung V.7, run
    // since (tests/design.rs); T1/stop's one finding is a WARN, so it passes
    // (rung AN.6: version 19's writer leaves a false `design_check` out, so it is added)
    let sc = edited("T1/stop", &d.join("design"), |t| {
        assert!(!t.contains("design_check"), "{t}");
        edit_doc(&t, |top| {
            top.push(("design_check".into(), Json::Bool(true)));
        })
    });
    let o = run(&[&"check", &sc]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("design check: 0 refuse, 1 warn"),
        "{}",
        String::from_utf8_lossy(&o.stdout)
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// A scene's text with `edit` applied to its top-level members, written as
/// Involve writes a scene (rung AN.6: version 19's writer leaves a null and
/// a false `design_check` out, so a field is set in the document rather than
/// by replacing its `null` in the text).
fn edit_doc(t: &str, edit: impl FnOnce(&mut Vec<(String, Json)>)) -> String {
    let mut doc = involve_scene::json::loads(t).unwrap();
    let Json::Object(top) = &mut doc else {
        panic!("a scene is an object")
    };
    edit(top);
    involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::scene())
}

/// The object `top[list][i]`'s members.
fn item<'a>(top: &'a mut [(String, Json)], list: &str, i: usize) -> &'a mut Vec<(String, Json)> {
    let Some((_, Json::Array(a))) = top.iter_mut().find(|(k, _)| k == list) else {
        panic!("no list {list}")
    };
    let Json::Object(kv) = &mut a[i] else {
        panic!("{list}[{i}] is not an object")
    };
    kv
}

/// `kv[key] = v`, added last when it is not there.
fn set(kv: &mut Vec<(String, Json)>, key: &str, v: Json) {
    match kv.iter_mut().find(|(k, _)| k == key) {
        Some((_, x)) => *x = v,
        None => kv.push((key.to_string(), v)),
    }
}

/// 1.1.0 (the viewer batch), N.0's finding 2, ruled in N.6: `involve
/// check` passed a driven drum with no `inertia` that `involve run` then
/// refused before its first step ("moves on its joint with no mass"; the
/// tendon mode takes a left-out inertia as zero).  Check now refuses it
/// with run's words and status.  T1/drum's drum, its angle table made a
/// motor (so nothing prescribes it) and its inertia left out.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a paragraph, each beside its edit; rung AN.6 set the drum's edit in the document"
)]
fn exit_65_check_refuses_what_run_refuses() {
    let d = tmp("exit65check");
    let sc = edited("T1/drum_p1.2mm", &d, |t| {
        edit_doc(&t, |top| {
            let drum = item(top, "bodies", 0);
            assert!(
                drum.iter().any(|(k, _)| k == "inertia"),
                "the drum's inertia"
            );
            drum.retain(|(k, _)| k != "inertia");
            let drive = item(top, "drives", 0);
            assert!(
                drive.iter().any(|(k, _)| k == "angle"),
                "the drive's angle table"
            );
            drive.retain(|(k, _)| k != "angle");
            set(drive, "type", Json::Str("motor".into()));
            set(drive, "stall_torque", Json::Float(0.05));
            set(drive, "noload_speed", Json::Float(50.0));
        })
    });
    let why = "moves on its joint with no mass";
    let c = run(&[&"check", &sc]);
    expect(&c, 65, &["involve check", "Drum", why]);
    let r = run(&[&"run", &sc, &"--out", &d.join("out")]);
    expect(&r, 65, &["involve run", "Drum", why]);
    // the same reason, word for word, after the command's name
    let tail = |o: &Output| {
        stderr(o)
            .lines()
            .find(|l| l.contains(why))
            .map(|l| l[l.find("Drum").unwrap()..].to_string())
    };
    assert_eq!(tail(&c), tail(&r));
    let _ = std::fs::remove_dir_all(&d);
    // Rung AJ.4 (1.23.1, GitHub #24, triage 0028): the lay's own refusals
    // (`involve_tendon::lay_refusals`, what `Solver::new` refuses as it lays),
    // which check passed (0) and run refused (65).  docs/examples/10-spring
    // with its design check off (so neither command's design gate speaks
    // first) and one field edited: #24's spring, its preload over its
    // stiffness past its laid length (#24's minimal: 0.04 m laid, k 10, preload
    // 5); a pretension list off the cord's one segment (the scene's reader
    // refuses it first, at the field, for both commands); the spring's far
    // end on the carriage's point; and a magnet laid the same way.
    // one line (rung AN.6, as `case_text`), and the design check left out: version 19's writer
    // leaves out a `false` one
    let spring = one_line(&repo_text("docs/examples/10-spring/scene.json")).replacen(
        r#", "design_check": true"#,
        "",
        1,
    );
    assert!(
        !spring.contains("design_check"),
        "the example runs its design check"
    );
    let carriage = r#""position": [0.04, 0, 0]"#;
    assert!(spring.contains(carriage), "the carriage sits at x = 0.04 m");
    let preload = r#""stiffness": 200, "damping": 1, "preload": 2"#;
    let frame_end = r#""body_b": "Frame", "point_b": [0, 0, 0]"#;
    for (name, text, field, why) in [
        (
            "preload",
            spring.replacen(preload, r#""stiffness": 10, "damping": 1, "preload": 5"#, 1),
            "spring return",
            "its preload over its stiffness leaves no rest length (0.04 m laid, -0.46 m at rest)",
        ),
        (
            "pretension",
            spring.replacen(r#""pretension": 2"#, r#""pretension": [2, 2]"#, 1),
            // the version-19 reader's path (rung AN.6)
            "cords[0](pull).pretension",
            "a tension for each of the route's 1 segments",
        ),
        (
            "spring_point",
            spring.replacen(
                frame_end,
                r#""body_b": "Frame", "point_b": [0.04, 0, 0]"#,
                1,
            ),
            "spring return",
            "laid with its two ends at one point (no direction to pull along)",
        ),
        (
            "force_point",
            spring.replacen(
                r#""springs": ["#,
                r#""forces": [{"kind": "magnet", "name": "catch", "body_a": "Carriage",
                     "point_a": [0, 0, 0], "body_b": "Frame", "point_b": [0.04, 0, 0],
                     "F0": 1, "g0": 0.004}],
    "springs": ["#,
                1,
            ),
            "force law catch",
            "laid with its two ends at one point (no line to act along)",
        ),
    ] {
        assert_ne!(text, spring, "{name}: the edit changed nothing");
        let d = tmp(&format!("exit65check_{name}"));
        std::fs::create_dir_all(&d).unwrap();
        let sc = d.join("scene.json");
        std::fs::write(&sc, &text).unwrap();
        let c = run(&[&"check", &sc]);
        expect(&c, 65, &["involve check", field, why]);
        let r = run(&[&"run", &sc, &"--out", &d.join("out")]);
        expect(&r, 65, &["involve run", field, why]);
        assert!(
            !d.join("out").join("summary.md").exists(),
            "{name}: no run written"
        );
        // the same words after the command's name
        let tail = |o: &Output| {
            stderr(o)
                .lines()
                .find(|l| l.contains(why))
                .map(|l| l[l.find(field).unwrap()..].to_string())
        };
        assert_eq!(tail(&c), tail(&r), "{name}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// Rung AF.7 (1.21.1, the owner's ruling Q5 (a)): a stop whose face's
/// normal is written flipped is refused by the stop's own rule, naming the
/// stop, by `involve check` and `involve run` alike (65, the same words
/// after the command's name), and never as the `guide_off_mesh` that
/// 1.21.0's start checks wrote first (exit 2, its numbers saying the guide
/// lies on the mesh, only its `facing_wrong` count naming the cause).
/// T1/stop with its collar's normal turned from -z to +z, so it faces the
/// land's way.  As written the scene checks (0).
#[test]
fn exit_65_a_flipped_stop_normal_names_the_stop() {
    let d = tmp("exit65flipped");
    let sc = edited("T1/stop", &d, |t| {
        let at = t.find("\"name\": \"collar\"").unwrap();
        let n = at + t[at..].find("\"normal\": [").unwrap();
        let end = n + t[n..].find(']').unwrap();
        let flipped = t[n..end].replacen("-1", "1", 1);
        assert_ne!(flipped, t[n..end], "the collar's normal is -z as written");
        format!("{}{flipped}{}", &t[..n], &t[end..])
    });
    let why = "stop A.land|B.collar: the faces do not face each other (normals not opposed)";
    let c = run(&[&"check", &sc]);
    expect(&c, 65, &["involve check", why]);
    assert!(
        !stderr(&c).contains("guide_off_mesh"),
        "the stop's rule is judged before the guides': {}",
        stderr(&c)
    );
    let r = run(&[&"run", &sc, &"--out", &d.join("out")]);
    expect(&r, 65, &["involve run", why]);
    assert!(!stderr(&r).contains("guide_off_mesh"), "{}", stderr(&r));
    assert!(
        !d.join("out").join("events.csv").exists(),
        "a scene's error writes no run"
    );
    // as written, the same scene passes the start checks
    let ok = run(&[
        &"check",
        &involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/scene.json"),
    ]);
    assert_eq!(ok.status.code(), Some(0), "{}", stderr(&ok));
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AA.4 (1.17.0): a joint's `mu` that reads its reaction where the
/// reaction cannot give it is refused by `involve check` and `involve run`
/// alike (65), each naming the joint's field and the reason, the same
/// words after the command's name: the ladder's chained pendulum with its
/// pin grown until the lag's gain passes `solver.pin_lag_gain`, and the
/// ladder's geared arm with a pin's friction on its pinion beside the
/// coupling its reactions leave out.  The pendulum as written runs (0).
#[test]
fn exit_65_a_pins_friction_the_reaction_cannot_give() {
    let pendulum = case_text("chain_pendulum");
    let geared = case_text("coupling_arm");
    // each edit below takes (rung AN.6: a version-19 scene's step is its `solver`'s and its
    // joints a top-level list)
    assert!(pendulum.contains(r#""mu": 0.1, "pin_radius": 0.00125"#));
    assert!(geared.contains(r#""solver": {"step": 0.0005}"#));
    for (name, text, field, why) in [
        (
            "gain",
            pendulum.replacen(
                r#""mu": 0.1, "pin_radius": 0.00125"#,
                r#""mu": 0.9, "pin_radius": 0.06"#,
                1,
            ),
            "tendons.joints[0](Bob).mu",
            "whose lag feeds back under",
        ),
        (
            "omits",
            geared.replacen(
                r#""solver": {"step": 0.0005}"#,
                r#""joints": [{"body": "Pinion", "mu": 0.2, "pin_radius": 0.002}], "solver": {"step": 0.0005}"#,
                1,
            ),
            "tendons.joints[0](Pinion).mu",
            "found coupling:mesh",
        ),
    ] {
        let d = tmp(&format!("exit65pin_{name}"));
        std::fs::create_dir_all(&d).unwrap();
        let sc = d.join("scene.json");
        std::fs::write(&sc, &text).unwrap();
        let c = run(&[&"check", &sc]);
        expect(&c, 65, &["involve check", field, why]);
        let r = run(&[&"run", &sc, &"--out", &d.join("out")]);
        expect(&r, 65, &["involve run", field, why]);
        assert!(!d.join("out").join("summary.md").exists(), "{name}: no run written");
        let tail = |o: &Output| {
            stderr(o)
                .lines()
                .find(|l| l.contains(why))
                .map(|l| l[l.find(field).unwrap()..].to_string())
        };
        assert_eq!(tail(&c), tail(&r), "{name}");
        let _ = std::fs::remove_dir_all(&d);
    }
    let d = tmp("exit65pin_runs");
    std::fs::create_dir_all(&d).unwrap();
    let sc = d.join("scene.json");
    std::fs::write(&sc, &pendulum).unwrap();
    expect(&run(&[&"check", &sc]), 0, &[]);
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AJ.3 (GitHub #16, triage 0020): a `mu` that reads its joint's
/// reaction is refused only where an element the reactions leave out acts
/// across the subtree the joint carries.  #16's two minimal scenes, as the
/// report packed them (a world slide with mu carrying a hinge, or a chained
/// slide with mu, beside a coupling between two gears on the world that
/// touch neither), check and run (0), a run written, which 1.23.0 refused
/// (65); the same scene given a law from a gear to the carriage (one end in
/// the carriage's subtree, the other outside) is refused (65) by `check`
/// and `run` with 1.17.0's words, naming the joint and the law alone, no
/// run written.
#[test]
fn exit_65_a_reaction_read_mu_only_beside_an_element_across_its_joint() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for case in ["minimal", "minimal-chained-slide"] {
        let sc = here.join(format!("tests/reactions/triage-0020-{case}.iscene"));
        let d = tmp(&format!("exit65omit_{case}"));
        expect(&run(&[&"check", &sc]), 0, &[]);
        let out = d.join("out");
        expect(&run(&[&"run", &sc, &"--out", &out]), 0, &[]);
        assert!(out.join("summary.md").exists(), "{case}: a run written");
        let _ = std::fs::remove_dir_all(&d);
    }
    let minimal = std::fs::read_to_string(
        involve_testkit::repo_root().join("crates/tendon/tests/reactions/triage-0020-minimal.json"),
    )
    .unwrap();
    let couplings = r#""couplings": ["#;
    assert!(minimal.contains(couplings));
    let across = minimal.replacen(
        couplings,
        r#""laws": [{"name": "lock", "body_a": "GearA", "body_b": "Carriage", "sense": "<=",
              "profile": [[0, 1], [1, 1]]}],
  "couplings": ["#,
        1,
    );
    let d = tmp("exit65omit_across");
    std::fs::create_dir_all(&d).unwrap();
    let sc = d.join("scene.json");
    std::fs::write(&sc, &across).unwrap();
    let field = "tendons.joints[0](Carriage).mu";
    let why = "expected a mu that reads its joint's reaction (a joint in a chain, or a hinge at \
               a pin radius) on a model whose reactions hold every force across a joint; found \
               law:lock acting between bodies not through a joint, whose part across the joint \
               the reaction leaves out (joint friction on Carriage: its normal force would be \
               short of it)";
    let c = run(&[&"check", &sc]);
    expect(&c, 65, &["involve check", &format!("{field}: {why}")]);
    let r = run(&[&"run", &sc, &"--out", &d.join("out")]);
    expect(&r, 65, &["involve run", &format!("{field}: {why}")]);
    assert!(
        !stderr(&c).contains("coupling:mesh"),
        "the coupling outside is not named"
    );
    assert!(!d.join("out").join("summary.md").exists(), "no run written");
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AB.3 (1.18.0): a closed cord is laid by the model before it is
/// refused, so what its lay finds is what `involve check` and `involve
/// run` say (65), each naming the cord's field and the reason, the same
/// words after the command's name, no run written: the ladder's belt with
/// Large's wrap tilted 1e-3 rad off Small's (the wraps not parallel, the
/// owner's ruling 5 (a)), at that wrap's `axis`; with Large's wrap reversed
/// (a crossed belt: its two spans cross in the plane normal to the axis),
/// at the cord's `nodes`, both spans named; and (rung AB.4, the step
/// solving a closed cord) as written, checked and run (0), a run written.
#[test]
fn exit_65_a_belt_tilted_or_crossed() {
    let belt = case_text("belt_ratio");
    let large = r#"{"type": "wrap", "body": "Large", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.025}"#;
    assert!(
        belt.contains(large),
        "the ladder's belt names its large wrap"
    );
    let with = |axis: &str| belt.replacen(large, &large.replace("[0, 1, 0]", axis), 1);
    for (name, text, field, why) in [
        (
            "tilted",
            with("[0.001, 1, 0]"),
            "tendons.cables[0](belt).nodes[1](Large).axis",
            "expected a wrap about an axis parallel to the cord's first wrap's",
        ),
        (
            "crossed",
            with("[0, -1, 0]"),
            "tendons.cables[0](belt).nodes",
            "expected a route that does not cross itself",
        ),
    ] {
        let d = tmp(&format!("exit65belt_{name}"));
        std::fs::create_dir_all(&d).unwrap();
        let sc = d.join("scene.json");
        std::fs::write(&sc, &text).unwrap();
        let c = run(&[&"check", &sc]);
        expect(&c, 65, &["involve check", field, why]);
        let r = run(&[&"run", &sc, &"--out", &d.join("out")]);
        expect(&r, 65, &["involve run", field, why]);
        assert!(
            !d.join("out").join("summary.md").exists(),
            "{name}: no run written"
        );
        let tail = |o: &Output| {
            stderr(o)
                .lines()
                .find(|l| l.contains(why))
                .map(|l| l[l.find(field).unwrap()..].to_string())
        };
        assert_eq!(tail(&c), tail(&r), "{name}");
        assert!(tail(&c).is_some(), "{name}");
        let _ = std::fs::remove_dir_all(&d);
    }
    let d = tmp("exit65belt_written");
    std::fs::create_dir_all(&d).unwrap();
    let sc = d.join("scene.json");
    std::fs::write(&sc, &belt).unwrap();
    expect(&run(&[&"check", &sc]), 0, &[]);
    expect(&run(&[&"run", &sc, &"--out", &d.join("out")]), 0, &[]);
    assert!(
        d.join("out").join("summary.md").exists(),
        "written: a run written"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung J.1 (1.9.0): the scene format reads a twisted segment; rung J.3:
/// the tendon mode runs one.  `involve run` and `involve check` take the
/// scene crate's twisted fixture, a sleeve from a ring to a tip (0, a run
/// written); a twist out of its bounds is refused as every field is, by
/// its path (65); and a twist whose ring turns on a hinge about another
/// axis is refused naming the cable, the twist and the ring (65: the
/// owner's ruling 1 of 2026-11-25), with no run written, the angle it is
/// off named; since attempt 3, the sleeve tilted 30 degrees by a quaternion
/// and its axes written to 7 decimals runs (0).
#[test]
fn a_twisted_segment_runs_and_one_out_of_its_bounds_or_its_axis_is_refused_65() {
    let d = tmp("exit65twist");
    std::fs::create_dir_all(&d).unwrap();
    let src = involve_testkit::repo_root().join("crates/scene/tests/fixtures/twist_scene.json");
    // one line (rung AN.6): the edits below name a body's members on one line
    let text = one_line(&std::fs::read_to_string(&src).unwrap());
    let sc = d.join("scene.json");
    std::fs::write(&sc, &text).unwrap();
    let out = d.join("out");
    expect(&run(&[&"run", &sc, &"--out", &out]), 0, &[]);
    assert!(out.join("tendon.npz").exists(), "no run written");
    expect(&run(&[&"check", &sc]), 0, &[]);
    // out of its bounds: the field's path, as any other field's
    let bad = d.join("radius.json");
    let edited = text.replacen("\"radius\": 0.0137", "\"radius\": 0", 1);
    assert_ne!(edited, text);
    std::fs::write(&bad, edited).unwrap();
    expect(
        &run(&[&"run", &bad, &"--out", &d.join("out2")]),
        65,
        &["nodes[0](Ring).twist.radius", "a twist's radius > 0"],
    );
    assert!(!d.join("out2").join("tendon.npz").exists(), "a run written");
    // rung J.3, attempt 3: the ring and the tip tilted 30 degrees about x,
    // every axis and the quaternion written to 7 decimals, runs (the
    // parallel tolerance is the scene's precision); its refusal below names
    // the angle off
    let tilt = d.join("tilt.json");
    // (rung AN.6: set in the document, the writer having written each body's members in the
    // table's order)
    let vec = |t: &str| involve_scene::json::loads(t).unwrap();
    let edited = edit_doc(&text, |top| {
        let ring = item(top, "bodies", 1);
        assert_eq!(ring[0], ("name".into(), Json::Str("Ring".into())));
        set(ring, "quaternion", vec("[0.2588190, 0, 0, 0.9659258]"));
        set(ring, "axis", vec("[0, -0.5, 0.8660254]"));
        let tip = item(top, "bodies", 2);
        assert_eq!(tip[0], ("name".into(), Json::Str("Tip".into())));
        set(tip, "position", vec("[0, -0.084, 0.1454923]"));
        set(tip, "axis", vec("[0, -0.5, 0.8660254]"));
    });
    assert_eq!(edited.matches("0.8660254").count(), 2);
    std::fs::write(&tilt, edited).unwrap();
    let out4 = d.join("out4");
    expect(&run(&[&"run", &tilt, &"--out", &out4]), 0, &[]);
    assert!(out4.join("tendon.npz").exists(), "no run written");
    // the ring's hinge off the twist's axis
    let tilted = d.join("tilted.json");
    let edited = edit_doc(&text, |top| {
        let ring = item(top, "bodies", 1);
        assert_eq!(ring[0], ("name".into(), Json::Str("Ring".into())));
        set(ring, "axis", vec("[0, 0.001, 1]"));
    });
    assert_ne!(one_line(&edited), text);
    std::fs::write(&tilted, edited).unwrap();
    let out3 = d.join("out3");
    let names = [
        // rung AK.10: the field's path as the reader writes it, and an adjustment
        "tendons.cables[0](sleeve).nodes[0](Ring).twist: expected",
        "; adjust: write body Ring's `axis` parallel to the twist's `axis`",
        "body Ring's hinge turns about an axis not parallel to the twist's: 1.000e-3 rad off it",
    ];
    expect(&run(&[&"run", &tilted, &"--out", &out3]), 65, &names);
    assert!(!out3.join("tendon.npz").exists(), "a run written");
    expect(&run(&[&"check", &tilted]), 65, &names);
    let _ = std::fs::remove_dir_all(&d);
}

/// A body whose mass would come from its `density` and mesh: `involve run`
/// refuses it (65) with words that say what to give it, and no history of
/// the engine (1.2.1, D.3's oddity 2, reworded in D.4), and since
/// rung S.3 `involve check` refuses it with the same words and status
/// (1.3.0's item 4: check passed it, exit 0).  T1/stop's slide B, its
/// mass replaced by a density.  And the other kind: the same body with its
/// mass and the density both given, which both take (the mass is the
/// body's; the density is not read), exit 0.  Since rung S.4 (S.3's
/// verifier's fault 5) the words carry no `NotPorted:`, and a fixed body
/// is judged by what its mass is for: carried by a parent (T1/stop's
/// fixed A on B), refused with words about its mass alone; on the world,
/// its density read as nothing and the run the smoke run's.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "each case beside its edit; rung AN.6 added the version-19 refusal and the migration's"
)]
fn a_mass_from_density_is_refused_saying_to_give_the_mass() {
    // Version 19 (rung AN.6, the owner's ruling of 2026-12-19 on AN.5's question 2): `density`
    // left the format, so a scene that gives it is refused by name; the refusal the run made of a
    // density beside a mesh with no mass (rung AK.10's words) is now `involve migrate`'s, made of
    // the scene as it was written for version 18, so a scene that did not run before does not
    // run after.  The old text is the smoke scene's old written form (`Scene::legacy_doc`).
    let dir0 = tmp("density_v19");
    let sc0 = edited("T1/stop", &dir0, |t| {
        assert!(t.contains("\"mass\": 0.05,"), "{t}");
        t.replacen("\"mass\": 0.05,", "\"density\": 1000.0,", 1)
    });
    let refused = [
        "bodies[1](B).density: expected a field of the scene format's version 19",
        "a field of the particle solver, which no version runs",
        "adjust: remove `density`, or run `involve migrate`",
    ];
    expect(&run(&[&"check", &sc0]), 65, &refused);
    expect(
        &run(&[&"run", &sc0, &"--out", &dir0.join("out")]),
        65,
        &refused,
    );
    let dir = tmp("density_mass");
    let sc = edited("T1/stop", &dir, |t| {
        old_text(&t).replacen(
            "\"mass\": 0.05,\n   \"com\": null,\n   \"inertia\": null,\n   \"density\": null",
            "\"mass\": null,\n   \"com\": null,\n   \"inertia\": null,\n   \"density\": 1000.0",
            1,
        )
    });
    // an input command refuses the old version first, with the one remedy
    expect(
        &run(&[&"run", &sc, &"--out", &dir.join("out")]),
        65,
        &["involve_scene", "involve migrate"],
    );
    let words = [
        "bodies[1](B).mass: expected a body's mass (kg): a mass from its mesh and density is not \
         computed",
        "adjust: give the body its mass (kg) (a moving body), and its com and inertia if it turns",
    ];
    let migrated = run(&[&"migrate", &sc, &"-o", &dir.join("m.json")]);
    expect(&migrated, 65, &words);
    assert!(
        !dir.join("m.json").exists(),
        "a refused migration writes nothing"
    );
    for stale in ["rung", "CHANGELOG", "reference set", "NotPorted"] {
        assert!(!stderr(&migrated).contains(stale), "{}", stderr(&migrated));
    }
    // a fixed body that a parent carries weighs on it: its mass, and nothing about turning
    // (rung S.4, S.3's verifier's fault 5)
    let dir3 = tmp("density_carried");
    let fixed_a = "\"mass\": null,\n   \"com\": null,\n   \"inertia\": null,\n   \"density\": null";
    let sc3 = edited("T1/stop", &dir3, |t| {
        old_text(&t).replacen(
            fixed_a,
            "\"parent\": \"B\",\n   \"mass\": null,\n   \"com\": null,\n   \"inertia\": null,\n   \"density\": 1000.0",
            1,
        )
    });
    let o = run(&[&"migrate", &sc3, &"-o", &dir3.join("m.json")]);
    expect(
        &o,
        65,
        &[
            "bodies[0](A).mass: expected a body's mass (kg)",
            "give the body its mass (kg) (its parent carries its weight)",
        ],
    );
    // a fixed body on the world has no use for a mass: its density is dropped by the migration,
    // and the migrated scene's run is the smoke run's (the first of the scene's nulls is the
    // fixed body A's)
    let dir4 = tmp("density_fixed");
    let sc4 = edited("T1/stop", &dir4, |t| {
        old_text(&t).replacen(
            fixed_a,
            "\"mass\": null,\n   \"com\": null,\n   \"inertia\": null,\n   \"density\": 1000.0",
            1,
        )
    });
    // the mass given beside the density: the migration drops the density, and the run is the
    // smoke run's
    let dir2 = tmp("density_and_mass");
    let sc2 = edited("T1/stop", &dir2, |t| {
        old_text(&t).replacen(
            "\"mass\": 0.05,\n   \"com\": null,\n   \"inertia\": null,\n   \"density\": null",
            "\"mass\": 0.05,\n   \"com\": null,\n   \"inertia\": null,\n   \"density\": 1000.0",
            1,
        )
    });
    for (sc, d, why) in [
        (
            &sc4,
            &dir4,
            "the run read it as nothing on a body fixed to the world",
        ),
        (&sc2, &dir2, "beside a mass"),
    ] {
        let m = run(&[&"migrate", sc]);
        assert_eq!(m.status.code(), Some(0), "{}", stderr(&m));
        let said = String::from_utf8_lossy(&m.stdout).into_owned();
        assert!(
            said.contains(".density: 1000") && said.contains(why),
            "{said}"
        );
        let checked = run(&[&"check", sc]);
        assert_eq!(checked.status.code(), Some(0), "{}", stderr(&checked));
        let ran = run(&[&"run", sc, &"--out", &d.join("out"), &"-q"]);
        assert_eq!(ran.status.code(), Some(0), "{}", stderr(&ran));
    }
    // their arrays are the smoke run's (the meta names the scene's path, which differs)
    let smoke = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/tendon.npz");
    let mut mine = involve_viewer::npz::Npz::open(&dir2.join("out/tendon.npz")).unwrap();
    let mut theirs = involve_viewer::npz::Npz::open(&smoke).unwrap();
    let mut fixed4 = involve_viewer::npz::Npz::open(&dir4.join("out/tendon.npz")).unwrap();
    for name in ["t", "q", "v", "tension", "stop_force"] {
        let (x, y) = (mine.array(name).unwrap(), theirs.array(name).unwrap());
        assert_eq!(x.shape, y.shape, "{name}");
        assert!(
            x.to_f64().unwrap() == y.to_f64().unwrap(),
            "the density beside a mass changes {name}"
        );
        let z = fixed4.array(name).unwrap();
        assert!(
            z.to_f64().unwrap() == y.to_f64().unwrap(),
            "a fixed body's density changes {name}"
        );
    }
    for d in [&dir0, &dir, &dir2, &dir3, &dir4] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// A version-19 scene's text as the old writer wrote it (rung AN.6): its old
/// written form (`Scene::legacy_doc`), which `involve migrate` reads back to
/// the same scene, for a test of what the migration does with a field
/// version 19 no longer has.
fn old_text(t: &str) -> String {
    let sc = involve_scene::Scene::parse(t, None).unwrap();
    involve_scene::json::dumps(&sc.legacy_doc(), &involve_scene::json::DumpOptions::scene())
}

#[test]
fn exit_74_a_file_that_cannot_be_read_or_written() {
    let d = tmp("exit74");
    let none = d.join("none.json");
    expect(&run(&[&"check", &none]), 74, &[none.to_str().unwrap()]);
    expect(
        &run(&[&"run", &none, &"--out", &d.join("out")]),
        74,
        &[none.to_str().unwrap()],
    );
    // an output folder that cannot be made: under a file
    std::fs::write(d.join("file"), b"").unwrap();
    let sc =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down/scene.json");
    let out = d.join("file/out");
    expect(
        &run(&[&"run", &sc, &"--out", &out]),
        74,
        &[out.to_str().unwrap()],
    );
    let iscene = d.join("x.iscene");
    expect(
        &run(&[&"unpack", &iscene, &"-o", &d.join("u")]),
        74,
        &[iscene.to_str().unwrap()],
    );
    // a mesh the scene names that is a folder: the system will not read
    // it (74, not 65), its path said once
    let sc = edited("T1/stop", &d.join("meshdir"), |t| t + " ");
    let mesh = d.join("meshdir/A.stl");
    std::fs::remove_file(&mesh).unwrap();
    std::fs::create_dir(&mesh).unwrap();
    let o = run(&[&"check", &sc]);
    expect(&o, 74, &[sc.to_str().unwrap(), mesh.to_str().unwrap()]);
    assert_eq!(
        stderr(&o).matches(mesh.to_str().unwrap()).count(),
        1,
        "{}",
        stderr(&o)
    );
    // standard output that cannot be written (rung V.2's second pass: a
    // report lost to a full disk used to exit 0)
    if Path::new("/dev/full").exists() {
        for args in [
            vec![&"version" as &dyn AsRef<std::ffi::OsStr>],
            vec![&"--help"],
            vec![
                &"check",
                &involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR"))
                    .join("T1/stop/scene.json"),
            ],
        ] {
            let full = std::fs::OpenOptions::new()
                .write(true)
                .open("/dev/full")
                .unwrap();
            let mut c = Command::new(env!("CARGO_BIN_EXE_involve"));
            c.args(args.iter().map(AsRef::as_ref)).stdout(full);
            let o = c.output().unwrap();
            expect(&o, 74, &["standard output could not be written"]);
        }
        // involve schema says it once, in main's line, as involve limits
        // does (AK.8's verifier's note: rung AK.13b holds it)
        let said: Vec<String> = ["schema", "limits"]
            .iter()
            .map(|cmd| {
                let full = std::fs::OpenOptions::new()
                    .write(true)
                    .open("/dev/full")
                    .unwrap();
                let o = Command::new(env!("CARGO_BIN_EXE_involve"))
                    .arg(cmd)
                    .stdout(full)
                    .output()
                    .unwrap();
                expect(&o, 74, &["standard output could not be written"]);
                let e = stderr(&o);
                assert_eq!(e.lines().count(), 1, "{cmd}: one line: {e}");
                e
            })
            .collect();
        assert_eq!(said[0], said[1], "schema's line is limits'");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn exit_70_a_panic_is_reported_as_a_bug() {
    let o = run(&[&"version", &"--panic-for-test"]);
    let e = stderr(&o);
    assert_eq!(o.status.code(), Some(70), "{e}");
    for want in [
        "involve: this is a bug in Involve",
        &format!("involve {}", env!("CARGO_PKG_VERSION")),
        "commit ",
        "target ",
        "command: involve version --panic-for-test",
        "panic: a deliberate panic for the test of the hook",
        "at: crates/cli/src/lib.rs:",
        "Please report it to ",
    ] {
        assert!(e.contains(want), "the report says {want:?}: {e}");
    }
    // stderr only: stdout stays clean for what a script reads
    assert!(
        o.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&o.stdout)
    );
}

/// GET `path` from `addr`: (status line, body).
fn get(addr: &str, path: &str) -> (String, String) {
    let mut s = std::net::TcpStream::connect(addr).unwrap();
    write!(
        s,
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut r = Vec::new();
    s.read_to_end(&mut r).unwrap();
    let r = String::from_utf8_lossy(&r).into_owned();
    let (head, body) = r.split_once("\r\n\r\n").unwrap_or((&r, ""));
    (
        head.lines().next().unwrap_or("").to_string(),
        body.to_string(),
    )
}

#[test]
fn a_panic_answering_a_request_is_a_500_and_the_server_goes_on() {
    let root = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop");
    let mut child = Command::new(env!("CARGO_BIN_EXE_involve"))
        .args(["serve", "--port", "0", "--root"])
        .arg(&root)
        .env("INVOLVE_TEST_PANIC", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    let mut line = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let i = line.find("http://").unwrap() + 7;
    let addr = line[i..].split('/').next().unwrap().to_string();
    let (status, body) = get(&addr, involve_viewer::server::PANIC_PATH);
    let (after, _) = get(&addr, "/api/runs");
    let (again, _) = get(&addr, involve_viewer::server::PANIC_PATH);
    let _ = child.kill();
    let _ = child.wait();
    let mut e = String::new();
    child.stderr.take().unwrap().read_to_string(&mut e).unwrap();
    assert!(status.contains(" 500"), "{status}");
    assert!(
        body.contains(&format!("GET {}", involve_viewer::server::PANIC_PATH)),
        "the 500 names the request: {body}"
    );
    assert!(after.contains(" 200"), "the server goes on: {after}");
    assert!(again.contains(" 500"), "and answers the next one: {again}");
    assert!(e.contains("involve: this is a bug in Involve"), "{e}");
    assert!(e.contains("the request was answered 500"), "{e}");
}

#[test]
fn exit_74_a_port_in_use() {
    // I/O failure: a port another process holds
    // is the system's refusal, named with the address
    let held = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = held.local_addr().unwrap().port().to_string();
    let root = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
    let o = run(&[&"serve", &"--port", &port, &"--root", &root]);
    expect(&o, 74, &[&format!("127.0.0.1:{port}"), "os error"]);
}

/// Rung AD.4 (1.20.0; goal-v1.20.0's item 2): a bumper laid compressed
/// beyond its rest length without `preload` is refused by name at the lay,
/// exit 65, no run written: the ladder's `bumper_settle` (laid open, its
/// line `L_lay` = 11 mm against `rest_length` 10 mm) with its rest length
/// made longer than the lay, naming the bumper, both lengths and the
/// field to give.  The same compression given as `preload` runs (0), as
/// does the case as written.
#[test]
fn exit_65_a_bumper_laid_compressed_without_preload() {
    let case = case_text("bumper_settle");
    let rest = r#""rest_length": 0.01}"#;
    assert!(
        case.contains(rest),
        "the ladder's bumper names its rest length"
    );
    for (name, text, want, names) in [
        (
            "compressed",
            case.replacen(rest, r#""rest_length": 0.012}"#, 1),
            65,
            vec![
                "involve run",
                "force law pad: a bumper laid compressed without preload",
                "0.011 m laid, 0.001 m shorter than its rest_length 0.012 m",
                "give its push at the lay as preload",
            ],
        ),
        (
            "preloaded",
            case.replacen(rest, r#""preload": 1}"#, 1),
            0,
            vec![],
        ),
        ("as_written", case.clone(), 0, vec![]),
    ] {
        let d = tmp(&format!("exit65bumper_{name}"));
        std::fs::create_dir_all(&d).unwrap();
        let sc = d.join("scene.json");
        std::fs::write(&sc, &text).unwrap();
        let r = run(&[
            &"run",
            &sc,
            &"--quiet",
            &"--no-check",
            &"--out",
            &d.join("out"),
        ]);
        expect(&r, want, &names);
        assert_eq!(
            d.join("out").join("summary.md").exists(),
            want == 0,
            "{name}: a run written only where it runs"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// Rung AG.4: `involve export` refuses by name what the run has not (64):
/// a table, a column (the names it has listed), a table of codes (`ctype`,
/// `cbody`), a frame past the run's last.
#[test]
fn exit_64_an_export_of_what_the_run_has_not() {
    let d = tmp("export64");
    let sc =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down/scene.json");
    let out = d.join("out");
    let o = run(&[&"run", &sc, &"--out", &out, &"--no-pack"]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let o = run(&[&"export", &out, &"--table", &"nope", &"-o", &"-"]);
    expect(
        &o,
        64,
        &["no table \"nope\"", "the tables: ", "tension", "X"],
    );
    let o = run(&[
        &"export",
        &out,
        &"--table",
        &"X",
        &"--columns",
        &"nope.x",
        &"-o",
        &"-",
    ]);
    expect(
        &o,
        64,
        &["X has no column \"nope.x\"", "its columns: ", ".x, "],
    );
    for codes in ["ctype", "cbody"] {
        let o = run(&[&"export", &out, &"--table", &codes, &"-o", &"-"]);
        expect(
            &o,
            64,
            &[codes, "trajectory.npz's int32 array", "not numbers"],
        );
    }
    let o = run(&[&"export", &out, &"--frames", &"0..100000", &"-o", &"-"]);
    expect(&o, 64, &["--frames 0..100000", "the run's frames are 0.."]);
    let o = run(&[&"export", &out, &"--frames", &"5..2", &"-o", &"-"]);
    expect(&o, 64, &["--frames \"5..2\"", "after the last"]);
    // nothing written to stdout by a refusal, nor a file left
    let csv = d.join("x.csv");
    let o = run(&[&"export", &out, &"--table", &"nope", &"-o", &csv]);
    expect(&o, 64, &["nope"]);
    assert!(o.stdout.is_empty() && !csv.exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AG.4: `involve export` of a run with no trajectory is refused by
/// name (65): a refused run's record (its `.isim` and its folder) and an
/// `.iscene`, a scene with no run; a run not there is 74.
#[test]
fn exit_65_an_export_of_a_run_with_no_trajectory() {
    let d = tmp("export65");
    // T1/stop with its land guide lifted: the start checks refuse it
    let sc = edited("T1/stop", &d.join("in"), |t| {
        t.replace(
            "\"name\": \"land\",\n     \"point\": [\n      0,\n      0,\n      0\n     ]",
            "\"name\": \"land\",\n     \"point\": [\n      0,\n      0,\n      0.0001\n     ]",
        )
    });
    let isim = d.join("x.isim");
    let o = run(&[&"run", &sc, &"--out", &isim]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    let o = run(&[&"export", &isim, &"-o", &"-"]);
    expect(
        &o,
        65,
        &[
            isim.to_str().unwrap(),
            "a refused run's record",
            "no trajectory.npz",
        ],
    );
    let folder = d.join("folder");
    let o = run(&[&"run", &sc, &"--out", &folder, &"--no-pack"]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    let o = run(&[&"export", &folder, &"-o", &"-"]);
    expect(&o, 65, &["a refused run's folder", "no trajectory.npz"]);
    let iscene = d.join("x.iscene");
    let o = run(&[&"pack", &sc, &"-o", &iscene, &"--no-check"]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let o = run(&[&"export", &iscene, &"-o", &"-"]);
    expect(
        &o,
        65,
        &[iscene.to_str().unwrap(), "holds a scene, not a run"],
    );
    let o = run(&[&"export", &d.join("nothing.isim"), &"-o", &"-"]);
    expect(&o, 74, &["nothing.isim", "no such file"]);
    let _ = std::fs::remove_dir_all(&d);
}

/// A binary STL of `tris` (each three corners), as an exporter writes it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the STL's format is f32 and a u32 count"
)]
fn stl_of(tris: &[[[f64; 3]; 3]]) -> Vec<u8> {
    let mut b = vec![b' '; 80];
    b.extend_from_slice(&(tris.len() as u32).to_le_bytes());
    for t in tris {
        b.extend_from_slice(&[0u8; 12]);
        for p in t {
            for x in p {
                b.extend_from_slice(&(*x as f32).to_le_bytes());
            }
        }
        b.extend_from_slice(&[0u8; 2]);
    }
    b
}

#[test]
fn involve_guides_exits_0_64_65_and_74_by_name() {
    // rung AK.4: `involve guides` exits as `involve check` does, each
    // refusal naming what it is about
    let d = tmp("guides-exits");
    std::fs::create_dir_all(&d).unwrap();
    let post = involve_testkit::repo_root().join("docs/examples/8-mesh/post.stl");
    // 0: the manual's post, its guides on stdout
    let o = run(&[&"guides", &post]);
    expect(&o, 0, &["mesh_deflection"]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("\"name\": \"cylinder-1\""));
    // 64: no mesh, an unknown option, a kind the format does not name, a
    // deflection out of the format's bounds
    expect(&run(&[&"guides"]), 64, &["a mesh", "usage: involve guides"]);
    expect(&run(&[&"guides", &post, &"--fast"]), 64, &["\"--fast\""]);
    expect(
        &run(&[&"guides", &post, &"--kinds", &"face,groove"]),
        64,
        &["\"groove\" is not a guide kind", "cylinder, bore, edge"],
    );
    expect(
        &run(&[&"guides", &post, &"--deflection", &"-1"]),
        64,
        &["--deflection", "DEFLECTION"],
    );
    // 65: bytes that are no STL, a NaN coordinate, and a mesh so far from
    // its origin that its float32 floor (2 U32 |p|max) is past the format's
    // bound on a deflection (AK.2's verifier's note 1: one facet at 100 km)
    let junk = d.join("junk.stl");
    std::fs::write(&junk, b"solid nothing here\nendsolid\x00\x01").unwrap();
    expect(&run(&[&"guides", &junk]), 65, &[junk.to_str().unwrap()]);
    let nan = involve_testkit::repo_root().join("crates/scene/tests/fixtures/nan_binary.stl");
    expect(&run(&[&"guides", &nan]), 65, &["NaN"]);
    let far = d.join("far.stl");
    let k = 1e5;
    std::fs::write(
        &far,
        stl_of(&[[[k, k, k], [k + 0.01, k, k], [k, k + 0.01, k]]]),
    )
    .unwrap();
    let o = run(&[&"guides", &far]);
    let bound = format!(
        "past the format's bound of {:e} m",
        involve_scene::validate::DEFLECTION.hi
    );
    expect(
        &o,
        65,
        &[
            far.to_str().unwrap(),
            "the inferred mesh_deflection",
            "the float32 floor",
            &bound,
            "--deflection",
            "nearer its body's origin",
        ],
    );
    assert!(o.stdout.is_empty(), "nothing printed past the bound");
    // the same mesh given a deflection in bounds is fitted
    expect(
        &run(&[&"guides", &far, &"--deflection", &"1e-3"]),
        0,
        &["as given"],
    );
    // 74: no such file, a folder
    let none = d.join("none.stl");
    expect(&run(&[&"guides", &none]), 74, &[none.to_str().unwrap()]);
    expect(&run(&[&"guides", &d]), 74, &[d.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&d);
}

/// `involve migrate` (rung AN.5): 0 written, with the versions and the
/// record on stdout; 64 the command line (no scene, an unknown option, a
/// container written as another kind); 65 a scene its version's reader
/// refuses, or text that is not JSON; 74 a scene that cannot be read and an
/// `-o` that exists.  A docs example (`17-latch`, version 11, a stay and
/// its `Anchor`) is migrated loose and packed: the written scene reads, runs
/// and migrates again to the same bytes.  Since rung AN.6 the example's file
/// is version 19, so its version-11 text is the migrate fuzz target's seed of
/// that version (`fuzz/corpus/migrate`, the file before the rewrite), beside
/// the example's meshes; and since `involve pack` refuses version 11 the old
/// container is packed by the library (`involve_container::pack`, which
/// reads every version, as the readers of a run's scene do).
#[test]
fn migrate_exits_by_cause() {
    let d = tmp("migrate");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let src = repo.join("docs/examples/17-latch");
    let dir = d.join("latch");
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(&src).unwrap() {
        let p = e.unwrap().path();
        std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
    }
    let seeds: Vec<PathBuf> = std::fs::read_dir(repo.join("fuzz/corpus/migrate"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            std::fs::read_to_string(p).is_ok_and(|t| {
                t.contains("\"involve_scene\": 11,") && t.contains("\"name\": \"Anchor\"")
            })
        })
        .collect();
    assert_eq!(
        seeds.len(),
        1,
        "the corpus's one version-11 seed, 17-latch's: {seeds:?}"
    );
    let scene = dir.join("scene.json");
    std::fs::copy(&seeds[0], &scene).unwrap();
    let new = dir.join("scene19.json");
    let o = run(&[&"migrate", &scene, &"-o", &new]);
    expect(&o, 0, &[]);
    let said = String::from_utf8_lossy(&o.stdout).to_string();
    println!("{said}");
    assert!(
        said.contains("version 11 to 19")
            && said.contains("tendons.cables[0](stay)")
            && said.contains("bodies[3](Anchor)")
            && said.contains("tendons.cables: to `cords`"),
        "{said}"
    );
    let text = std::fs::read_to_string(&new).unwrap();
    assert!(text.starts_with("{\n \"involve_scene\": 19,"));
    // in place: the version-19 scene written as it reads
    let o = run(&[&"migrate", &new]);
    expect(&o, 0, &[]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("nothing dropped or moved"));
    assert_eq!(std::fs::read_to_string(&new).unwrap(), text);
    // it runs
    let o = run(&[&"run", &new, &"--out", &d.join("run"), &"--no-pack", &"-q"]);
    expect(&o, 0, &[]);
    // a container: its scene rewritten, the meshes kept
    let packed = d.join("latch.iscene");
    // the command refuses the old version, naming the remedy; the library packs it
    expect(
        &run(&[&"pack", &scene, &"-o", &packed]),
        65,
        &["involve_scene", "involve migrate"],
    );
    assert!(!packed.exists(), "a refused pack writes nothing");
    involve_container::pack(&scene, &packed, None).unwrap();
    expect(
        &run(&[&"run", &packed, &"--out", &d.join("old.isim"), &"-q"]),
        65,
        &["involve_scene", "involve migrate"],
    );
    expect(&run(&[&"migrate", &packed]), 0, &[]);
    let o = run(&[&"run", &packed, &"--out", &d.join("packed.isim"), &"-q"]);
    expect(&o, 0, &[]);
    // the command line
    expect(&run(&[&"migrate"]), 64, &["a scene or a container"]);
    expect(&run(&[&"migrate", &scene, &"--frob"]), 64, &["--frob"]);
    expect(
        &run(&[&"migrate", &packed, &"-o", &d.join("x.json")]),
        64,
        &["iscene"],
    );
    // the files
    expect(
        &run(&[&"migrate", &d.join("absent.json")]),
        74,
        &["absent.json"],
    );
    expect(&run(&[&"migrate", &scene, &"-o", &new]), 74, &["exists"]);
    // the data
    let bad = d.join("bad.json");
    std::fs::write(&bad, "{\"involve_scene\": 3,").unwrap();
    expect(&run(&[&"migrate", &bad]), 65, &["not JSON"]);
    std::fs::write(&bad, "{\"involve_scene\": 99}").unwrap();
    expect(&run(&[&"migrate", &bad]), 65, &["involve_scene", "19"]);
    std::fs::write(
        &bad,
        "{\"involve_scene\": 3, \"bodies\": [{\"name\": \"A\", \"density\": \"x\"}]}",
    )
    .unwrap();
    expect(&run(&[&"migrate", &bad]), 65, &["bodies[0](A)"]);
}
