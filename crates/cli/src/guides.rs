//! `involve guides MESH` (rung AK.2 of 1.25.0, item 2's first part): a
//! mesh's analytic patches as ready `guides[]` entries.  The STL is read
//! by the reader a scene's meshes are (`load_stl_valid`), segmented by
//! `involve_geom::fit`, and every patch judged by the start check's own
//! rule on that mesh (`involve_monitors::fit`): what prints is what
//! `involve check` takes, and a patch it would refuse is withheld and said
//! so on stderr.
//!
//! Standard output: the entries as one JSON array (each named
//! `<kind>-<k>`), or under `--json` one document a program reads:
//! `guides`, `mesh_deflection`, `inferred`, `patches` (a guide each, in
//! its order: `name`, `kind`, `facets` or `edges`, `residual`),
//! `withheld` and `unfitted`, and `shape` where the whole mesh is one
//! cylinder or one box (rung AK.7).  Standard error: the deflection and
//! how it was found, then a line a patch, then the shape's line.  A flag
//! given twice is refused.  The exit statuses are `involve
//! check`'s: 0, 64 usage, 65 the mesh is not valid, 74 not read.

use std::io::Write;

use involve_geom::fit::Count;
use involve_monitors::fit::count_words;
/// The command's path from a read mesh (rung AK.4: the `guides` fuzz
/// target runs it as the command does): the fitter, each patch's entry
/// written, read back by the scene's reader and validator, and judged on
/// its mesh; `scene_with` reads the printed set back as one scene.
pub use involve_monitors::fit::{Guides, guides, guides_at_most, scene_with, scene_with_shape};
use involve_scene::guides::KINDS;
use involve_scene::json::{DumpOptions, Json, dumps};
use involve_scene::stl::{Cause, load_stl_valid};
use involve_scene::validate::DEFLECTION;

use crate::{EXIT_DATA, EXIT_IO, EXIT_USAGE};

/// The fitter itself, for the `fit` fuzz target (`fuzz/fuzz_targets/fit.rs`),
/// which reaches the geometry crate through this one.
pub use involve_geom::fit::{BodyShape, Fit, Solid, body_shape, fit};

/// A string as a JSON string.
fn text(s: &str) -> String {
    dumps(&Json::Str(s.to_string()), &DumpOptions::compact())
}

fn num(x: f64) -> String {
    if x.is_finite() {
        format!("{x:?}")
    } else {
        "null".into()
    }
}

/// A count as its JSON member: `"facets": 96` or `"edges": 48`.
fn count_member(c: Count) -> String {
    match c {
        Count::Facets(n) => format!("\"facets\": {n}"),
        Count::Edges(n) => format!("\"edges\": {n}"),
    }
}

/// The `--json` document (the `guides` fuzz target reads it back).
#[must_use]
pub fn document(g: &Guides) -> String {
    let entries: Vec<String> = g.kept.iter().map(|k| format!("    {}", k.entry)).collect();
    let patches: Vec<String> = g
        .kept
        .iter()
        .map(|k| {
            format!(
                "    {{\"name\": {}, \"kind\": \"{}\", {}, \"residual\": {}}}",
                text(&k.name),
                k.patch.shape.kind(),
                count_member(k.patch.count),
                num(k.patch.residual)
            )
        })
        .collect();
    let withheld: Vec<String> = g
        .withheld
        .iter()
        .map(|w| {
            format!(
                "    {{\"kind\": \"{}\", {}, \"residual\": {}, \"why\": {}, \"entry\": {}}}",
                w.patch.shape.kind(),
                count_member(w.patch.count),
                num(w.patch.residual),
                text(&w.why),
                w.entry
            )
        })
        .collect();
    let unfitted: Vec<String> = g
        .unfitted
        .iter()
        .map(|u| {
            format!(
                "    {{{}, \"why\": {}}}",
                count_member(u.count),
                text(&u.why)
            )
        })
        .collect();
    let list = |v: &[String]| {
        if v.is_empty() {
            "[]".to_string()
        } else {
            format!("[\n{}\n  ]", v.join(",\n"))
        }
    };
    // a body's `shape` only where the whole mesh is one (rung AK.7): the
    // key is absent otherwise, so a program reads its presence
    let shape = g
        .shape
        .as_ref()
        .map_or_else(String::new, |w| format!(",\n  \"shape\": {}", w.entry));
    format!(
        "{{\n  \"guides\": {},\n  \"mesh_deflection\": {},\n  \"inferred\": {},\n  \"patches\": \
         {},\n  \"withheld\": {},\n  \"unfitted\": {}{shape}\n}}\n",
        list(&entries),
        num(g.deflection),
        g.inferred,
        list(&patches),
        list(&withheld),
        list(&unfitted)
    )
}

/// The indefinite article a kind's name takes (`an edge`, `a face`: AK.2's
/// verifier's minor note).
fn article(kind: &str) -> &'static str {
    if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}
/// Standard error's report: the deflection and how it was found, then a
/// line a printed guide, a withheld candidate and an unfitted region.
fn report(g: &Guides, err: &mut dyn Write) {
    // AK.2's verifier (minor): a mesh with no curve infers no deflection
    // from its dihedral angles, so the line names the float32 floor it is;
    // AK.3's third verifier (note 6): a fine cylinder whose sagitta is
    // under that floor is fitted all the same, so the words say the
    // sagitta, not the patch, is what is missing
    let how = match (g.inferred, g.curved) {
        (true, true) => "inferred: the largest curved patch's chordal sagitta",
        (true, false) => {
            "no curved patch's sagitta above the float32 floor 2 U32 |p|max: that floor, held \
             within the format's bounds"
        }
        (false, _) => "as given",
    };
    let _ = writeln!(err, "mesh_deflection {:e} m ({how})", g.deflection);
    for k in &g.kept {
        let _ = writeln!(
            err,
            "{}: {}, {}, residual {:.3e} m",
            k.name,
            k.patch.shape.kind(),
            count_words(k.patch.count),
            k.patch.residual
        );
    }
    for w in &g.withheld {
        let _ = writeln!(
            err,
            "withheld: {} {}, {}: {}",
            article(w.patch.shape.kind()),
            w.patch.shape.kind(),
            count_words(w.patch.count),
            w.why
        );
    }
    for u in &g.unfitted {
        let _ = writeln!(err, "unfitted: {}: {}", count_words(u.count), u.why);
    }
    // rung AK.7: the whole mesh as a body's `shape`, said in text mode
    // here (stdout stays the guides' array) and keyed under --json
    if let Some(w) = &g.shape {
        let what = match w.kind() {
            "box" => "six rectangles tiling one box",
            _ => "one cylinder closed by two discs of its radius",
        };
        let _ = writeln!(
            err,
            "shape: the whole mesh is {what}; a body drawn without it takes \"shape\": {}",
            w.entry
        );
    }
    if let Some(why) = &g.shape_withheld {
        let _ = writeln!(err, "shape withheld: {why}");
    }
}

/// `--kinds`' list (rung AK.4): each a guide kind the format names, once;
/// another word is refused by name, with the list.
fn parse_kinds(list: &str) -> Result<Vec<&'static str>, String> {
    let mut kinds: Vec<&'static str> = Vec::new();
    for k in list.split(',') {
        let Some(&known) = KINDS.iter().find(|&&known| known == k) else {
            return Err(format!(
                "--kinds: {k:?} is not a guide kind; the kinds are {}",
                KINDS.join(", ")
            ));
        };
        if !kinds.contains(&known) {
            kinds.push(known);
        }
    }
    Ok(kinds)
}

/// `involve guides MESH [--deflection D] [--kinds K,...] [--json]`.
pub fn guides_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve guides: {msg}\nusage: involve guides MESH.stl [--deflection D] [--kinds K,...] \
             [--json]"
        );
        EXIT_USAGE
    };
    let (mut mesh, mut deflection, mut json) = (None, None, false);
    let mut kinds: Vec<&'static str> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        // a flag given twice is refused by name, not the last one taken
        // (AK.4's first verifier's note, ruled for AK.7)
        if matches!(a.as_str(), "--deflection" | "--kinds" | "--json") {
            if seen.contains(&a.as_str()) {
                return usage(err, &format!("{a} given twice"));
            }
            seen.push(a.as_str());
        }
        match a.as_str() {
            "--deflection" => match it.next().map(|d| (d, d.parse::<f64>())) {
                Some((_, Ok(d))) if DEFLECTION.lo < d && d <= DEFLECTION.hi => {
                    deflection = Some(d);
                }
                Some((raw, _)) => {
                    return usage(
                        err,
                        &format!(
                            "--deflection {raw:?} is not a deflection > {:e} m and <= {:e} m \
                             (involve limits: DEFLECTION)",
                            DEFLECTION.lo, DEFLECTION.hi
                        ),
                    );
                }
                None => return usage(err, "--deflection needs a length in metres"),
            },
            "--kinds" => match it.next().map(|l| parse_kinds(l)) {
                Some(Ok(k)) => kinds = k,
                Some(Err(msg)) => return usage(err, &msg),
                None => {
                    return usage(
                        err,
                        &format!(
                            "--kinds needs a comma-separated list of {}",
                            KINDS.join(", ")
                        ),
                    );
                }
            },
            "--json" => json = true,
            s if s.starts_with('-') => return usage(err, &format!("unknown option {s:?}")),
            s => {
                if mesh.is_some() {
                    return usage(err, &format!("one mesh, got a second: {s:?}"));
                }
                mesh = Some(s.to_string());
            }
        }
    }
    let Some(mesh) = mesh else {
        return usage(err, "a mesh (an STL file)");
    };
    let m = match load_stl_valid(&mesh) {
        Ok(m) => m,
        Err(e) => {
            let _ = writeln!(err, "involve guides: {e}");
            return match e.cause {
                Cause::Data => EXIT_DATA,
                Cause::Io => EXIT_IO,
            };
        }
    };
    let g = match guides(&m, deflection, &kinds) {
        Ok(g) => g,
        Err(e) => {
            // past the format's bound: no scene could hold what would
            // print (rung AK.4, AK.2's verifier's note 1)
            let _ = writeln!(err, "involve guides: {mesh}: {e}");
            return EXIT_DATA;
        }
    };
    report(&g, err);
    if json {
        let _ = write!(out, "{}", document(&g));
    } else {
        let entries: Vec<String> = g.kept.iter().map(|k| format!("  {}", k.entry)).collect();
        if entries.is_empty() {
            let _ = writeln!(out, "[]");
        } else {
            let _ = writeln!(out, "[\n{}\n]", entries.join(",\n"));
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{KINDS, article, guides_cmd};

    /// `involve help guides` names the kinds `--kinds` takes as the scene
    /// format's list has them (ground rule 9: a number or a list on a page
    /// from the code), and `--kinds` refuses another word by name, 64.
    #[test]
    fn the_kinds_flag_takes_the_formats_kinds_and_refuses_another_by_name() {
        let help = crate::help::GUIDES
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let want = format!("(of {}; comma-separated)", KINDS.join(", "));
        assert!(help.contains(&want), "the help does not say {want:?}");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let post = root
            .join("docs/examples/8-mesh/post.stl")
            .display()
            .to_string();
        let run = |kinds: &str| {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = guides_cmd(
                &[post.clone(), "--kinds".into(), kinds.into()],
                &mut out,
                &mut err,
            );
            (
                code,
                String::from_utf8_lossy(&out).into_owned(),
                String::from_utf8_lossy(&err).into_owned(),
            )
        };
        let (code, _, err) = run("face,groove");
        println!("{err}");
        assert_eq!(code, crate::EXIT_USAGE);
        assert!(err.contains("\"groove\" is not a guide kind"), "{err}");
        let (code, out, err) = run("face");
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("\"name\": \"face-1\"") && out.contains("\"name\": \"face-2\""));
        assert!(!out.contains("cylinder"), "{out}");
    }

    /// AK.2's verifier's minor notes: `an edge`, and a mesh with no curve
    /// says its deflection is the float32 floor, not its dihedral angles'.
    #[test]
    fn the_stderr_lines_say_an_edge_and_name_the_floor() {
        assert_eq!(
            ["edge", "aperture", "face", "rim", "bore"].map(article),
            ["an", "an", "a", "a", "a"]
        );
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let line = |mesh: &str| {
            let path = root.join(mesh).display().to_string();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = guides_cmd(&[path], &mut out, &mut err);
            let text = String::from_utf8_lossy(&err).into_owned();
            assert_eq!(code, 0, "{mesh}: {text}");
            text.lines().next().unwrap_or_default().to_string()
        };
        let flat = line("docs/examples/17-latch/frame.stl");
        let round = line("docs/examples/8-mesh/post.stl");
        println!("{flat}\n{round}");
        assert!(
            flat.contains("no curved patch's sagitta above the float32 floor"),
            "{flat}"
        );
        assert!(
            round.contains("inferred: the largest curved patch's chordal sagitta"),
            "{round}"
        );
    }
}
