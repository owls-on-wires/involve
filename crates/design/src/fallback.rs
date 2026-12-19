//! What a WARN of a configuration the rigid step may not settle says of the run
//! (rung AI.5, goal-v1.24.0's item 6 and its decision 6: "the design check WARNs at the
//! lay on the configurations that will need the fallback ..., naming the setting").
//!
//! Five WARNs judge such a configuration at the lay, the first four written in 1.23.1 before the
//! fallback existed (rung AJ.7): a holding face past the jam angle (`law NAME: holding
//! jam`, GitHub #19), a free body on two friction faces of a moving part (`contacts A|B:
//! friction faces`, #21), four or more coplanar contacts (`contacts A|B|C|D: coplanar`, #23)
//! and one patch on two near-coplanar faces (`contacts A|B: handover`, #29, narrowed at rung
//! AM.12 to faces parted in their plane, below).  Rung AM.15 added a fifth, GitHub #44's
//! item 7: a law and a contact both closed at the lay on the law's follower coordinate
//! (`law NAME|contact CONTACT: both closed`, `crate::laws`), two normal rows on one
//! coordinate, a stall of [`Reach::Normal`].  An older fifth, rung
//! AJ.8's loop laid at a dead point with friction on it (`loop PINS: friction of ELEMENT`,
//! #22), was retired at rung AI.7: the determined-row rule settles #22's dead point rigidly,
//! no step regularized, so a WARN predicting its stop was a wrong one (the owner's ruling on
//! AI.7, as AJ.10's pin WARN at AI.6).  Since 1.24.0 a step whose rigid solve and rescue
//! fail is solved once more with every friction row regularized (rungs AI.1 and AI.2),
//! unless the scene's `tendons.settings.strict` is true (rung AI.3).  Each WARN now ends with [`words`]: what
//! that fallback does for its configuration, and the setting, as the scene gives it.
//!
//! What the fallback does is measured, not assumed (AI.5's notes, `involve run` on each
//! warned fixture at a5550ada): it finishes those whose stall is in friction rows
//! ([`Reach::Friction`]: #19's minimal with 1 regularized step, #21's with 851; #22's took
//! 12 until rung AI.7's determined-row rule, since which it runs rigid and is not warned),
//! and not the two whose stall is in normal rows ([`Reach::Normal`]: #23's minimal stopped at
//! 0.350303 s and #29's at 0.143010 s, both attempts named), the redundant rows of AI.0's
//! bin (b), which the fallback leaves rigid.  Since rung AI.8 the step solves those two
//! rigidly (coplanar parallel-normal contacts on one pair one patch, a handover between two
//! coplanar faces of one pair taken by the face the patch is over), and the coplanar and
//! handover rules leave such sets unwarned (`involve_tendon::solver::patch::one_patch` and
//! `handed_over`, the step's own predicates): #23's and #29's minimals are among the clean
//! fixtures, and the normal reach's words stand for the sets the coplanar rule still warns
//! of.  Rung AM.12 narrowed the handover's rule: the step takes a handover between faces of
//! two bodies that move apart too (#25's plate, #29's trap on its hinge) where the faces meet
//! or overlap, so the rule warns only of faces parted in their plane by more than `STOP_PAST`,
//! a gap the patch rounds a corner across (a normal row: the normal reach's words), and no
//! docs example or ladder case lays one.  `crates/involve/tests/design.rs`'s
//! `the_coplanar_pads_and_the_handover_run_and_are_not_warned` holds #23's and #29's
//! minimals to their runs through the binary, and
//! `a_dead_point_with_friction_runs_and_is_not_warned` #22's.

/// The setting that withholds the fallback, as a WARN names it (the format's row,
/// `crates/scene/src/format.rs`).
pub const STRICT: &str = "tendons.settings.strict";

/// Where a configuration's stall lies, which decides what the fallback can do for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// In its friction rows (a stuck friction no rigid answer settles): the regularized
    /// step takes the place of the rigid one there (#19's and #21's minimals run through, and #19's jam at every friction AI.2 found it stopping at since rung AI.6's
    /// per-row gam).
    Friction,
    /// In its normal rows (a row the others fix, a share through zero): the fallback
    /// regularizes friction rows only, so it leaves the stall as it is.
    Normal,
}

/// The sentence a WARN of a configuration the rigid step may not settle ends with (rung
/// AI.5): the regularized fallback and [`STRICT`], as `strict` (the scene's value) leaves
/// them, for a stall of reach `reach`.  It starts with a capital and ends with no stop, as a
/// finding's reason does.
#[must_use]
pub fn words(reach: Reach, strict: bool) -> String {
    match (reach, strict) {
        (Reach::Friction, false) => format!(
            "Where the rigid step fails there, the run takes the regularized fallback: it \
             solves that step again with every friction row on a smooth law and counts it in \
             summary.md, its answer near that step the regularized one, whose creep \
             summary.md reports (a regularized step that fails too stops the run, both \
             attempts named); `{STRICT}` true withholds the fallback and stops the run there \
             instead"
        ),
        (Reach::Friction, true) => format!(
            "The scene's `{STRICT}` is true: where the rigid step fails there, the run stops, \
             the regularized fallback not tried (left out or false, the run solves that step \
             again with every friction row on a smooth law, and counts it)"
        ),
        (Reach::Normal, false) => format!(
            "The regularized fallback, which the run takes where the rigid step fails \
             (`{STRICT}` true withholds it), puts friction rows on a smooth law and leaves \
             these normal rows rigid, so the run can still stop here, both attempts named"
        ),
        (Reach::Normal, true) => format!(
            "The scene's `{STRICT}` is true, so the run stops where the rigid step fails, the \
             regularized fallback not tried; left out or false, the fallback puts friction \
             rows on a smooth law and leaves these normal rows rigid, so the run can still \
             stop here"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{Reach, STRICT, words};
    use crate::{Class, Finding, Level};
    use involve_scene::Scene;
    use std::path::{Path, PathBuf};

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// A scene read with its path, so its meshes resolve.
    fn scene_at(path: &Path) -> Scene {
        let sc = Scene::parse(&std::fs::read_to_string(path).unwrap(), Some(path.into())).unwrap();
        sc.validate().unwrap();
        sc
    }

    /// The fallback family's WARNs: the five regions of [`super`]'s module doc.
    fn family(sc: &Scene) -> Vec<Finding> {
        crate::design_check(sc)
            .unwrap()
            .findings
            .into_iter()
            .filter(|f| {
                f.region.ends_with(": holding jam")
                    || f.region.ends_with(": friction faces")
                    || f.region.ends_with(": coplanar")
                    // the handover's, narrowed at rung AM.12 to faces parted: held to none
                    || f.region.ends_with(": handover")
                    // the law and the contact both closed (rung AM.15, #44's item 7)
                    || f.region.ends_with(": both closed")
                    // rung AJ.8's dead point, retired at AI.7: held to none
                    || f.region.contains(": friction of ")
            })
            .collect()
    }

    /// The warned fixtures of the family (rung AJ.7), each its one WARN's region, class and
    /// reach; #23's coplanar pads and #29's handover left at rung AI.8 (the step settles
    /// both, and they are among the clean below).
    const WARNED: [(&str, &str, Class, Reach); 3] = [
        (
            "law/holding_jam",
            "law click: holding jam",
            Class::Law,
            Reach::Friction,
        ),
        (
            "contact/friction_faces",
            "contacts cup_wall|cup_floor: friction faces",
            Class::Stop,
            Reach::Friction,
        ),
        // rung AM.15 (#44's item 7): a cam's law and a seat's contact both holding a gate
        (
            "law/closed_beside",
            "law cam|contact seated: both closed",
            Class::Law,
            Reach::Normal,
        ),
    ];

    /// Each warned fixture's WARN names `strict` and the regularized fallback, in the words
    /// of its reach and of the scene's `strict`: as laid (strict left out) the fallback, and
    /// with `strict` set true the stop.  Each clean twin (the triage's one change) has none of
    /// the family, nor has #22's dead point (`singular/dead_friction`), whose WARN rung AI.7
    /// retired.
    #[test]
    fn each_fallback_warn_names_strict_and_the_fallback() {
        for (rel, region, class, reach) in WARNED {
            let path = root().join("tests/design").join(rel).join("scene.json");
            let mut sc = scene_at(&path);
            for strict in [false, true] {
                sc.tendons.as_mut().unwrap().settings.strict = strict;
                let found = family(&sc);
                let regions: Vec<&str> = found.iter().map(|f| f.region.as_str()).collect();
                assert_eq!(regions, [region], "{rel} strict {strict}");
                let f = &found[0];
                assert_eq!((f.level, f.class), (Level::Warn, class), "{rel}");
                let said = words(reach, strict);
                assert!(
                    f.reason.ends_with(&format!(". {said}")),
                    "{rel}: {}",
                    f.reason
                );
                assert!(said.contains(&format!("`{STRICT}`")), "{rel}");
                assert!(said.contains("regularized fallback"), "{rel}");
                println!("{rel} (strict {strict}): ... {said}");
            }
        }
        for clean in [
            "law/holding_jam_mu0",
            "contact/friction_face_one",
            "singular/dead_friction",
            "singular/dead_friction_past",
            "singular/dead_friction_mu0",
            "contact/coplanar_four",
            "contact/coplanar_three",
            "contact/handover",
            "contact/handover_tilted",
            "law/closed_beside_open",
        ] {
            let path = root().join("tests/design").join(clean).join("scene.json");
            let regions: Vec<String> = family(&scene_at(&path))
                .into_iter()
                .map(|f| f.region)
                .collect();
            assert_eq!(regions, Vec::<String>::new(), "{clean}");
        }
    }

    /// The family's five configurations as their regions are written (rung AM.15): the
    /// regions [`family`] filters by, each with the words a page writes it in.
    const REGIONS: [&str; 5] = [
        "`law NAME: holding jam`",
        "`contacts A|B: friction faces`",
        "`contacts A|B|C|D: coplanar`",
        "`contacts A|B: handover`",
        "`law NAME|contact CONTACT: both closed`",
    ];

    /// The pages name the five (rung AM.15, GitHub #44's item 7, the pass line's "the design
    /// check's list in `docs/model.md` and README's table name five configurations"):
    /// `docs/model.md`'s list under "Where the step cannot settle them yet", which says five,
    /// and `tests/design/README.md`'s table, one row a region (its `|` escaped there, as a
    /// markdown table needs), each region one [`family`] filters by.
    #[test]
    fn the_pages_name_the_five_configurations() {
        let model = std::fs::read_to_string(root().join("docs/model.md")).unwrap();
        let flat = model.split_whitespace().collect::<Vec<_>>().join(" ");
        let at = flat
            .find("**Where the step cannot settle them yet.** Five configurations")
            .expect("model.md's list says five");
        let list = &flat[at..at + flat[at..].find("**What it writes.**").unwrap()];
        let readme = std::fs::read_to_string(root().join("tests/design/README.md")).unwrap();
        for r in REGIONS {
            assert!(list.contains(r), "docs/model.md's list does not name {r}");
            let row = r.replace('|', "\\|");
            let rows = readme
                .lines()
                .filter(|l| l.starts_with("| ") && l.contains(&row))
                .count();
            assert_eq!(rows, 1, "tests/design/README.md's table: {row}");
            let tail = r.trim_matches('`').rsplit(": ").next().unwrap();
            assert!(
                [
                    "holding jam",
                    "friction faces",
                    "coplanar",
                    "handover",
                    "both closed"
                ]
                .contains(&tail),
                "{r}"
            );
        }
        // the list's bullets, its lines joined: one a configuration
        assert_eq!(list.matches(" - *").count(), REGIONS.len());
    }

    /// The four sentences differ where they must: the friction reach's says what the run
    /// gives near the step (`its answer near that step`, since rung AI.5's 411a3c45 took
    /// "goes on" out of it; AI.5's verifier's minor note 3, fixed at AI.12), the normal
    /// reach's that it can still stop, and a strict scene's that the fallback is not tried.
    #[test]
    fn the_words_say_what_the_run_does() {
        assert!(words(Reach::Friction, false).contains("its answer near that step"));
        assert!(words(Reach::Normal, false).contains("can still stop"));
        for reach in [Reach::Friction, Reach::Normal] {
            assert!(!words(reach, true).contains("its answer near that step"));
            assert!(words(reach, true).contains("is true"));
            assert!(words(reach, true).contains("not tried"));
            assert!(!words(reach, false).contains("is true"));
        }
    }

    /// The ladder's cases of the configurations the family judges (rung AI.2: the fallback's,
    /// `REGULARIZED` in `crates/involve/tests/ladders.rs`), each its issue's configuration,
    /// and the WARN its scene draws, in the folders' order.  #22's dead point was the
    /// fallback's `soft_dead_point` until rung AI.7, whose determined-row rule settles it
    /// rigidly (`dead_point_rub`, no step regularized) and whose ruling retired its WARN, so
    /// its scene draws none.
    const FALLBACK_CASES: [(&str, &str); 3] = [
        // (rung AM.2) #32's recliner: its ratchet's faces past the jam angle at mu 0.15
        ("law_pawl_recatch", "law ratchet: holding jam"),
        ("soft_cup", "contacts cup_wall|cup_floor: friction faces"),
        ("soft_jam", "law click: holding jam"),
    ];

    /// No WARN of the family fires on a docs example or a ladder case but the ladder's two
    /// fallback cases (rung AI.5, the pass line's "no WARN fires on any docs example or
    /// ladder scene"): those two are #21's and #19's scenes, which the fallback finishes,
    /// and each draws its own issue's WARN, which is the WARN being right; every other scene
    /// draws none (`dead_point_rub` among them since rung AI.7).  Each scene's design check
    /// is the crate's own ([`crate::design_check`]), its meshes where the scene has them (a
    /// case with no mesh is judged without, as its run is).
    #[test]
    fn no_fallback_warn_on_a_docs_example_or_a_ladder_case_but_the_fallbacks() {
        let mut scenes: Vec<(String, PathBuf)> = Vec::new();
        for dir in ["tests/ladders", "docs/examples"] {
            let mut cases: Vec<PathBuf> = std::fs::read_dir(root().join(dir))
                .unwrap()
                .map(|e| e.unwrap().path().join("scene.json"))
                .filter(|p| p.is_file())
                .collect();
            cases.sort();
            for p in cases {
                let name = p
                    .parent()
                    .and_then(Path::file_name)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                scenes.push((format!("{dir}/{name}"), p));
            }
        }
        let (mut ladders, mut examples) = (0, 0);
        let mut fired: Vec<(String, String)> = Vec::new();
        for (name, path) in &scenes {
            if name.starts_with("tests/") {
                ladders += 1;
            } else {
                examples += 1;
            }
            for f in family(&scene_at(path)) {
                fired.push((name.clone(), f.region));
            }
        }
        println!(
            "{ladders} ladder cases and {examples} docs examples judged; the family's WARNs: \
             {fired:?}"
        );
        // every case and example judged (a folder lost would shrink the walk silently)
        assert_eq!(
            ladders,
            std::fs::read_dir(root().join("tests/ladders"))
                .unwrap()
                .filter(|e| e.as_ref().unwrap().path().is_dir())
                .count()
        );
        assert!(examples > 0);
        let want: Vec<(String, String)> = FALLBACK_CASES
            .iter()
            .map(|(case, region)| (format!("tests/ladders/{case}"), (*region).to_string()))
            .collect();
        assert_eq!(fired, want);
    }
}
