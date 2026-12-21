//! The one-file commands (rung V.1, 1.0.0): `involve pack`, `unpack`
//! and `view`, and the packing of a run's outputs into an `.isim`.  The
//! formats themselves are the `involve-container` crate's (its module docs
//! are their specification).

use std::io::Write;
use std::path::{Path, PathBuf};

use involve_container::{Container, Entry, Format, REFUSAL_FILES, RUN_FILES};

use crate::{EXIT_DATA, EXIT_IO, EXIT_USAGE, Failure};

/// Packs what a run left in the folder `work` into the `.isim` at `file`:
/// the scene's members (the container's own, unchanged, when the scene came
/// from one; else the loose scene packed as `involve pack` packs it), then a
/// run's four files, or a refusal's two.  `Ok(false)` when the run left
/// neither (it failed before writing anything): no file is written.
///
/// `duration` is a `--duration` that differs from the scene's own (rung
/// AG.1): the recorded scene is then the scene as run, that duration
/// written into its `scenario` ([`scene_as_run`]), so `involve run` of the
/// `.isim` writes the same four files.  `None` records the scene's bytes as
/// they are.  The caps and `--jobs` describe the host and are never
/// recorded.
///
/// From a container, the scene's members are copied as they are deflated
/// there (rung AL.7, `involve_container::write_run_entries`; the
/// `scene.json` a duration rewrote is deflated anew), and the file is the
/// bytes the deflating writer gives the same members.
pub(crate) fn pack_run(
    work: &Path,
    file: &Path,
    scene: &str,
    container: Option<&Container>,
    duration: Option<f64>,
) -> Result<bool, involve_container::ContainerError> {
    let want: &[&str] = if work.join(RUN_FILES[0]).exists() {
        &RUN_FILES
    } else if REFUSAL_FILES.iter().all(|f| work.join(f).exists()) {
        &REFUSAL_FILES
    } else {
        return Ok(false);
    };
    let mut outputs = Vec::with_capacity(want.len());
    for w in want {
        let p = work.join(w);
        let b = std::fs::read(&p)
            .map_err(|e| involve_container::ContainerError::io(format!("{}: {e}", p.display())))?;
        outputs.push((w.to_string(), b));
    }
    let name = run_name(scene, container);
    let at_file = |e: involve_container::ContainerError| {
        involve_container::ContainerError(format!("{}: {}", file.display(), e.0), e.1)
    };
    let Some(c) = container else {
        let members = involve_container::scene_members_of_file(Path::new(scene))?;
        let members = match duration {
            Some(d) => scene_as_run(members, d)?,
            None => members,
        };
        let members = involve_container::sim_members(&name, members, outputs).map_err(at_file)?;
        involve_container::write_run(file, &members)?;
        return Ok(true);
    };
    // the manifest first, then the outputs: the scene's members go between
    let head = involve_container::sim_members(&name, Vec::new(), outputs).map_err(at_file)?;
    let scene_json = match duration {
        Some(d) => scene_as_run(
            vec![(
                involve_container::SCENE.to_string(),
                c.read(involve_container::SCENE)?,
            )],
            d,
        )?
        .pop(),
        None => None,
    };
    let names = c.scene_member_names();
    let mut entries: Vec<Entry<'_>> = Vec::with_capacity(head.len() + names.len());
    let mut head = head.iter().map(|(n, b)| Entry::Bytes(n, b));
    entries.extend(head.next());
    for n in &names {
        entries.push(match &scene_json {
            Some((s, b)) if s == n => Entry::Bytes(s, b),
            _ => Entry::Copy(c, n),
        });
    }
    entries.extend(head);
    involve_container::write_run_entries(file, &entries)?;
    Ok(true)
}

/// The name a run's `.isim` records (its manifest's `name`): a
/// container's own, else the loose scene's as `involve pack` names it
/// ([`involve_container::default_name`]).  The `.isim` a folder run
/// leaves is `DIR/<this>.isim` (rung AG.2).
pub(crate) fn run_name(scene: &str, container: Option<&Container>) -> String {
    match container {
        Some(c) => c.manifest().name.clone(),
        None => involve_container::default_name(Path::new(scene)),
    }
}

/// `NAME.isim`, the file a folder run packs into (rung AG.2), when `name`
/// is one plain file name; else why not (a container's manifest names
/// anything a string holds, and the file must land in the folder given,
/// never beside or under it).
pub(crate) fn pack_file_name(name: &str) -> Result<String, String> {
    let plain = !name.is_empty()
        && name != "."
        && name != ".."
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0', ':']);
    if plain {
        Ok(format!("{name}.isim"))
    } else {
        Err(format!(
            "the scene's name {name:?} is not a file name, so --out DIR has no NAME.isim to              write; give --no-pack, or --out y.isim"
        ))
    }
}

/// The scene members with `scenario.duration` set to `duration` in the
/// `scene.json` member (rung AG.1): read by `involve_scene::json`, the key
/// set in its place (a scene with no `scenario` gets one appended, the
/// format's defaults filling the rest as before), written back with
/// `DumpOptions::scene()`, the writer `involve pack` uses; every other
/// field, unknown ones included, and the key order kept.  The meshes are
/// untouched.
fn scene_as_run(
    mut members: Vec<(String, Vec<u8>)>,
    duration: f64,
) -> Result<Vec<(String, Vec<u8>)>, involve_container::ContainerError> {
    use involve_scene::json::{DumpOptions, Json, dumps, loads};
    let bad =
        |m: String| involve_container::ContainerError::data(format!("the recorded scene: {m}"));
    for (name, bytes) in &mut members {
        if name != involve_container::SCENE {
            continue;
        }
        let text = std::str::from_utf8(bytes).map_err(|e| bad(format!("not UTF-8 ({e})")))?;
        let mut doc = loads(text).map_err(|e| bad(format!("not JSON: {e}")))?;
        let Json::Object(kv) = &mut doc else {
            return Err(bad("not an object".into()));
        };
        match kv.iter_mut().find(|(k, _)| k == "scenario") {
            Some((_, sc)) if matches!(sc, Json::Object(_)) => {
                sc.set("duration", Json::Float(duration));
            }
            Some((_, sc)) => {
                *sc = Json::Object(vec![("duration".into(), Json::Float(duration))]);
            }
            None => kv.push((
                "scenario".into(),
                Json::Object(vec![("duration".into(), Json::Float(duration))]),
            )),
        }
        *bytes = dumps(&doc, &DumpOptions::scene()).into_bytes();
    }
    Ok(members)
}

/// The value after a flag, or the usage error.
fn value<'a>(it: &mut std::slice::Iter<'a, String>, flag: &str) -> Result<&'a String, String> {
    it.next().ok_or_else(|| format!("{flag} needs a value"))
}

/// The checks `involve pack` makes before it writes (rung AG.3, the
/// batch's item 5): the start checks and the design check, by the
/// functions `involve check` makes them with (`checks`,
/// `design_report`), their lines on stderr in check's order
/// (check splits them over stdout and stderr; pack's stdout is its own
/// "written" line, so the whole report goes to stderr).  Ok(()) packs.
/// A start-check event refuses (2, question 5's ruling (b): as `run`
/// refuses its start), as does a design REFUSE when the check is enforced
/// (`--design` or the scene's `design_check`), the last line naming
/// `--no-check`, since a packed scene is also how a fault is reported.
/// The tendon model is not built: a scene `run` refuses at the model (65)
/// still packs.
fn pack_checks(src: &str, design: bool, err: &mut dyn Write) -> Result<(), i32> {
    let not_packed = |err: &mut dyn Write| {
        let _ = writeln!(
            err,
            "involve pack: not packed, no file written; --no-check packs the scene anyway (a \
             packed scene is also how a fault is reported)"
        );
        crate::EXIT_REFUSED
    };
    // A scene that does not load is not checked here: the pack goes on to
    // `involve_container::pack_with`, which reads the same file by the same
    // reader (`Scene::load_valid`, after the same `find_scene` for a
    // folder) and refuses it in pack's own words and status, as before
    // AG.3 (files.rs's pack_and_unpack_on_the_command_line holds them).
    // It cannot pack what this could not load, so nothing goes unchecked.
    let Ok((sc, _, scene)) = crate::load_scene(src) else {
        return Ok(());
    };
    // the hint after a guide off its mesh too (rung AK.5): pack's lines
    // are check's
    match crate::checks_hinted(&sc, &scene, None, "pack", true, err)? {
        Some((events, _)) => {
            let _ = writeln!(err, "refused to start: {} event(s)", events.len());
            return Err(not_packed(err));
        }
        None => {
            let _ = writeln!(
                err,
                "{scene}: the start checks pass (path_invalid, guides_on_mesh)"
            );
        }
    }
    let report = crate::design_report(&sc, &scene, "pack", err)?;
    let enforced = crate::design_enforced(&sc, design);
    let _ = write!(err, "{}", report.table(enforced));
    let refusing = report.refusals().count();
    if enforced && refusing > 0 {
        crate::design_refused(&sc, &scene, None, refusing, err);
        return Err(not_packed(err));
    }
    Ok(())
}

/// `involve pack SCENE_DIR_OR_JSON -o x.iscene|x.isim [--name NAME] [--run
/// DIR] [--design] [--no-check]`: a loose scene (a scene file, or a folder
/// holding one) and its meshes in one file; to an `.isim`, with the run's
/// outputs (four, or a refusal's two) from beside the scene, or from
/// `--run DIR` (rung AG.2: a run folder that is not beside the scene;
/// refused, 64, for an `.iscene`).  The scene is checked first
/// (`pack_checks`, rung AG.3; `--no-check` skips it).  Exit 0 written,
/// 2 refused (a start-check event, or an enforced design REFUSE), 64
/// usage, 65 the scene or a mesh not valid (or a file the `.isim` needs
/// missing, named), 74 a file not read or written.
pub fn pack_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve pack: {msg}\nusage: involve pack SCENE_DIR_OR_JSON -o x.iscene|x.isim [--name NAME] \
             [--run DIR] [--design] [--no-check]"
        );
        EXIT_USAGE
    };
    let (mut src, mut dst, mut name, mut run) = (None, None, None, None);
    let (mut design, mut no_check) = (false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let r = match a.as_str() {
            "-o" | "--out" => value(&mut it, a).map(|v| dst = Some(v.clone())),
            "--name" => value(&mut it, a).map(|v| name = Some(v.clone())),
            "--run" => value(&mut it, a).map(|v| run = Some(v.clone())),
            "--design" => {
                design = true;
                Ok(())
            }
            "--no-check" => {
                no_check = true;
                Ok(())
            }
            s if s.starts_with('-') => Err(format!("unknown option {s:?}")),
            s if src.is_some() => Err(format!("one scene, got a second: {s:?}")),
            s => {
                src = Some(s.to_string());
                Ok(())
            }
        };
        if let Err(m) = r {
            return usage(err, &m);
        }
    }
    let (Some(src), Some(dst)) = (src, dst) else {
        return usage(err, "a scene and -o FILE");
    };
    if Format::of_path(Path::new(&dst)).is_none() {
        return usage(
            err,
            &format!("-o {dst}: the file must end in .iscene or .isim"),
        );
    }
    if run.is_some() && Format::of_path(Path::new(&dst)) == Some(Format::Scene) {
        return usage(
            err,
            &format!("--run with -o {dst}: an .iscene holds no run (give -o x.isim)"),
        );
    }
    if involve_container::is_container(Path::new(&src)) {
        return usage(
            err,
            &format!("{src} is packed already (involve unpack opens it into a folder)"),
        );
    }
    // an input command's scene (rung AN.6, decision 9): a scene of versions 1
    // to 18 is refused by name with the remedy `involve migrate`, --no-check
    // or not (pack would otherwise copy the old text into the container)
    if let Some(msg) = earlier_version(&src) {
        let _ = writeln!(err, "involve pack: {msg}");
        return crate::EXIT_DATA;
    }
    // the meshes' memory from their headers before any is read, as run and check hold it
    // (rung AL.13, AL.11's verifier's note 2: the checks below read every mesh, and a scene
    // past mesh.memory_most is refused here with run's words and status, --no-check or not);
    // a scene that does not load is left to the reader below, as pack_checks leaves it
    if let Ok((sc, _, scene)) = crate::load_scene(&src)
        && let Err(msg) = crate::meshes_within_cap(&sc, &sc.mesh_bytes())
    {
        let _ = writeln!(err, "involve pack: {scene}: {msg}");
        return crate::EXIT_REFUSED;
    }
    if !no_check && let Err(code) = pack_checks(&src, design, err) {
        return code;
    }
    match involve_container::pack_with(
        Path::new(&src),
        Path::new(&dst),
        name.as_deref(),
        run.as_deref().map(Path::new),
    ) {
        Ok(p) => {
            let meshes = p
                .members
                .iter()
                .filter(|(n, _)| n.starts_with(involve_container::MESHES))
                .count();
            let _ = writeln!(
                out,
                "{dst}: .{} of {:?}, {} members ({meshes} {}), {} bytes",
                p.format.name(),
                p.name,
                p.members.len(),
                // "1 mesh" (rung AL.13, as the dry run's line says it)
                if meshes == 1 { "mesh" } else { "meshes" },
                p.bytes
            );
            0
        }
        Err(e) => {
            let f = Failure::from(e);
            let _ = writeln!(err, "involve pack: {}", f.message);
            f.status
        }
    }
}

/// The refusal of a loose scene (a file, or a folder holding one) that says
/// one of versions 1 to 18 (`involve_scene::migrate::refuse_earlier`, its
/// remedy `involve migrate`), or that has bodies alone and nothing to run
/// (`Scene::runnable`, rung AN.7: the reader takes such a scene, and the
/// input commands refuse it, `pack` here before the container's reader), in
/// the file's words; None for any other scene, and for one that cannot be
/// found or read, which the reader refuses in its own words after.
fn earlier_version(src: &str) -> Option<String> {
    let p = Path::new(src);
    let file = if p.is_dir() {
        involve_container::find_scene(p).ok()?
    } else {
        p.to_path_buf()
    };
    let text = std::fs::read_to_string(&file).ok()?;
    let d = involve_scene::json::loads(&text).ok()?;
    let shown = file.display().to_string();
    if let Err(e) = involve_scene::migrate::refuse_earlier(&d, &shown) {
        return Some(e.in_file(&shown).to_string());
    }
    let scene = involve_scene::Scene::from_json(&d, Some(file.clone())).ok()?;
    scene
        .runnable_as(&d)
        .err()
        .map(|e| e.in_file(&shown).to_string())
}

/// `involve unpack x.iscene|x.isim -o DIR`: every member into `DIR`, the
/// same bytes, `DIR` new or empty.  Exit 0, 64 usage, 65 the file is not
/// a container (or `DIR` is not empty), 74 a file not read or written.
pub fn unpack_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve unpack: {msg}\nusage: involve unpack x.iscene|x.isim -o DIR"
        );
        EXIT_USAGE
    };
    let (mut src, mut dst) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let r = match a.as_str() {
            "-o" | "--out" => value(&mut it, a).map(|v| dst = Some(v.clone())),
            s if s.starts_with('-') => Err(format!("unknown option {s:?}")),
            s if src.is_some() => Err(format!("one file, got a second: {s:?}")),
            s => {
                src = Some(s.to_string());
                Ok(())
            }
        };
        if let Err(m) = r {
            return usage(err, &m);
        }
    }
    let (Some(src), Some(dst)) = (src, dst) else {
        return usage(err, "a file and -o DIR");
    };
    match involve_container::unpack(Path::new(&src), Path::new(&dst)) {
        Ok(m) => {
            let _ = writeln!(out, "{dst}: {} members from {src}", m.len());
            0
        }
        Err(e) => {
            let f = Failure::from(e);
            let _ = writeln!(err, "involve unpack: {}", f.message);
            f.status
        }
    }
}

/// What `involve view FILE` serves: the root, and the run to open (its id
/// in the server's index, `<root number>/<path under the root>`).  A
/// container is served as a root of its own (that one file, nothing beside
/// it); a folder as a root; a loose scene or trajectory from its folder.
///
/// # Errors
///
/// The file does not exist, or a loose file is not a scene or a trajectory.
pub fn view_root(file: &Path) -> Result<(PathBuf, Option<String>), String> {
    let shown = file.display();
    if !file.exists() {
        return Err(format!("{shown}: no such file or folder"));
    }
    if file.is_dir() {
        return Ok((file.to_path_buf(), None));
    }
    let fname = file
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    if involve_container::is_container(file) {
        return Ok((file.to_path_buf(), Some(format!("0/{fname}"))));
    }
    let folder = involve_scene::absolute(file)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    Ok((folder, Some(format!("0/{fname}"))))
}

/// The browser openers tried, in order, for this platform: the command and
/// its arguments before the URL.
fn openers() -> Vec<(&'static str, Vec<&'static str>)> {
    if cfg!(target_os = "macos") {
        vec![("open", vec![])]
    } else if cfg!(windows) {
        vec![("cmd", vec!["/C", "start", ""])]
    } else {
        vec![("xdg-open", vec![]), ("gio", vec!["open"])]
    }
}

/// Asks the desktop's opener to open `url` and does not wait for it (rung
/// M.6, walk 4's finding 2: in a container `xdg-open` can hang, and the
/// command used to wait five seconds and then say the browser had opened):
/// Ok(the opener) when one started, else Err(what each said).  Whether a
/// browser shows the page is the opener's to do; a thread of its own reaps
/// it, and one that ends in failure says so on stderr, with the address.
fn open_browser(url: &str) -> Result<String, String> {
    let mut why = Vec::new();
    for (cmd, pre) in openers() {
        let child = std::process::Command::new(cmd)
            .args(&pre)
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        match child {
            Ok(mut child) => {
                let (said, at) = (cmd.to_string(), url.to_string());
                // reaped (no zombie), never joined: the server does not wait on it
                let _ = std::thread::Builder::new()
                    .name("opener".into())
                    .spawn(move || {
                        if let Ok(st) = child.wait()
                            && !st.success()
                        {
                            let _ = writeln!(
                                std::io::stderr(),
                                "involve view: {said} ended with {st}; open {at}"
                            );
                        }
                    });
                return Ok(cmd.to_string());
            }
            Err(e) => why.push(format!("{cmd}: {e}")),
        }
    }
    Err(why.join("; "))
}

/// The query value of a run id (`encodeURIComponent`'s escaping).
fn query_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// `involve view FILE [--port P] [--no-browser]`: `involve serve` on that
/// one file (a container), folder, or a loose scene's folder, on a free
/// loopback port unless one is given, and the browser opened on it
/// (`xdg-open`, `open` or `start`; `--no-browser` or `INVOLVE_NO_BROWSER`
/// set skips it).  The URL is printed first, as `involve serve` prints its
/// own (`Involve UI: http://127.0.0.1:P/...`), then `asked xdg-open to
/// open ADDRESS` (the opener is not waited for: `open_browser`), or the
/// address again with a note when no opener could be started.  Serves
/// until SIGINT or SIGTERM, then shuts down as `involve serve` does
/// ([`crate::serve_until_signalled`]).
pub fn view_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve view: {msg}\nusage: involve view FILE [--port P] [--no-browser]"
        );
        EXIT_USAGE
    };
    let (mut file, mut port, mut browser) =
        (None, 0u16, std::env::var_os("INVOLVE_NO_BROWSER").is_none());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let r = match a.as_str() {
            "--port" => value(&mut it, a).and_then(|v| {
                v.parse::<u16>()
                    .map(|p| port = p)
                    .map_err(|_| format!("--port {v:?} is not a port number"))
            }),
            "--no-browser" => {
                browser = false;
                Ok(())
            }
            s if s.starts_with('-') => Err(format!("unknown option {s:?}")),
            s if file.is_some() => Err(format!("one file, got a second: {s:?}")),
            s => {
                file = Some(s.to_string());
                Ok(())
            }
        };
        if let Err(m) = r {
            return usage(err, &m);
        }
    }
    let Some(file) = file else {
        return usage(err, "a file (.isim, .iscene, a scene) or a folder");
    };
    let (root, run) = match view_root(Path::new(&file)) {
        Ok(x) => x,
        Err(e) => {
            let _ = writeln!(err, "involve view: {e}");
            return if Path::new(&file).exists() {
                EXIT_DATA
            } else {
                EXIT_IO
            };
        }
    };
    if involve_container::is_container(&root)
        && let Err(e) = Container::open(&root)
    {
        let f = Failure::from(e);
        let _ = writeln!(err, "involve view: {}", f.message);
        return f.status;
    }
    let host = "127.0.0.1";
    let mut config = involve_viewer::config::Config {
        commit: crate::COMMIT.to_string(),
        ..involve_viewer::config::Config::default()
    };
    crate::test_shutdown_grace(&mut config);
    let server = match involve_viewer::server::Server::bind_with(
        host,
        port,
        std::slice::from_ref(&root),
        None,
        config,
    ) {
        Ok(s) => s,
        Err(e) => {
            let _ = writeln!(err, "involve view: {e}");
            return EXIT_IO;
        }
    };
    let query = run.map_or(String::new(), |r| format!("?run={}", query_escape(&r)));
    let url = format!("http://{host}:{}/{query}", server.port);
    let _ = writeln!(out, "Involve UI: {url}  (roots: {})", root.display());
    let _ = out.flush();
    if browser {
        match open_browser(&url) {
            Ok(cmd) => {
                let _ = writeln!(out, "asked {cmd} to open {url}");
            }
            Err(why) => {
                let _ = writeln!(out, "no browser could be opened ({why}); open {url}");
            }
        }
        let _ = out.flush();
    }
    crate::serve_until_signalled(&server, "involve view", err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_ids_are_escaped_as_the_app_escapes_them() {
        assert_eq!(query_escape("0/x y.isim"), "0%2Fx%20y.isim");
        assert_eq!(query_escape("0/a&b#c"), "0%2Fa%26b%23c");
    }
}
