//! `involve --help` and `involve help COMMAND` (rung V.9): the command
//! line documented where it is used.  Each flag says what it does, its
//! default and why it is there, so a person never needs the README to read
//! a command line; the README and `docs/` say the rest.
//!
//! The texts are plain constants (no parser crate: the CLI is parsed by
//! hand, `lib.rs`).  A test holds them to the parsers: every flag a parser
//! matches appears in its command's text, and every flag a text names is
//! one its parser takes (`tests` below), so a flag cannot be added without
//! its documentation, nor documentation outlive its flag.

/// The overview: `involve`, `involve --help`, `involve help`.  Its last
/// two lines name the documentation folder and where it is: until rung
/// AN.15b the release's tarball of it (rung D.1 of 1.2.1), since AN.15b
/// (2.0.0's item 6b) the folder `docs/` beside the binary in the release's
/// one folder, with `examples/` (`tools/pack_release.sh` lays it out so).
pub const OVERVIEW: &str = "\
Involve: a mechanism simulator for makers.

A scene describes a mechanism - rigid bodies on slides and hinges, cords
over pulleys, through holes and onto drums, friction, motors, stops.
Involve runs it and writes what the design does: where each part goes,
what each cord carries, and every event (a cord through a part, off its
route or past its strength, a joint past its stop).

usage: involve COMMAND [ARGS]

commands:
  run      run a scene and write its outputs (.isim or a folder)
  check    judge a scene without running it: the start checks, the design check
  guides   a mesh's faces, cylinders, bores and edges as guides[] entries
  view     open a run or a scene in the browser (serves one file)
  serve    serve every run and scene under folders to the browser
  pack     pack a scene and its meshes into one .iscene (or a run into .isim)
  unpack   unpack an .iscene or .isim into a folder
  export   write a table of a run (.isim or folder) as CSV
  migrate  rewrite a scene of an earlier format version as version 19
  version  the version, commit, target and GPU (--json for a document)
  limits   the binary's constants: bounds, defaults, caps (--json)
  schema   the scene format as a JSON Schema, for an editor or a validator
  help     this text, or one command's (involve help run)

A scene is a scene.json with the meshes (STL) it names beside it, a folder
holding one, or one file: x.iscene (the scene and its meshes) or x.isim
(that and a run's outputs).  docs/scene-format.md is the scene format,
docs/outputs.md the files a run writes.

Try, from the folder that holds docs/:
       involve pack docs/examples/3-capstan/scene.json -o capstan.iscene
       involve run capstan.iscene        (writes capstan.isim beside it)
       involve view capstan.isim         (opens the viewer in the browser)
       involve export capstan.isim --table tension -o capstan.csv
                                         (a table of the run as CSV)

Every command takes --help (or -h) for its own flags.  involve alone
prints this text on stderr and exits 64 (no command given).

exit status:
  0   done
  1   the run stopped (the step failed, an interrupt, --max-steps or
      --max-wall; its frames up to then are written), or involve check
      --lay's lay failed as a run's first step would
  2   refused to start: the start checks or an enforced design check
      (involve check says why), or more frames than --max-frames or
      --max-memory allow
  64  the command line is wrong (an argument that is not UTF-8 included)
  65  an input was read and is not valid (a scene, a container, a mesh)
  69  this CPU cannot run this build (x86-64: AVX2 and FMA are needed;
      the message says how to build Involve for it)
  70  a bug in Involve (the message says where to report it)
  74  a file could not be read or written (standard output included),
      a port not bound, or an output folder not empty (--force)
  130 a second interrupt stopped the run at once (files not yet renamed
      are left as .part)

environment:
  INVOLVE_UI_PORT     serve's port when --port is not given (default 8790)
  INVOLVE_NO_BROWSER  set: view prints the address and opens no browser
  INVOLVE_TELEMETRY   a file: run appends the solver's telemetry to it, one
                      JSON object a line (docs/cli.md, its Environment)

The documentation is the folder docs/ beside the binary in the release's
folder (start with docs/README.md), and the examples are in examples/.
";

/// `involve help run`.
pub const RUN: &str = "\
involve run: run a scene and write its outputs.

usage:
  involve run SCENE [--out DIR|y.isim] [OPTIONS]
  involve run SCENE SCENE ... [--out DIR] [--jobs N] [OPTIONS]

SCENE is x.iscene, x.isim (the scene inside it), a scene.json with its
meshes beside it, or a folder holding one.  The start checks run first
(a guide face off its part's mesh; path_invalid, the particle solver's
cable through a part, has none to judge, that solver gone): a refusal writes
events.csv and summary.md naming each event and exits 2.  A cord through
a part is not judged there: the run reports it as a route_through_body
event, and the design check as a cord_clearance finding.  Then the run,
and four files: trajectory.npz (every body and cord at each frame),
tendon.npz (the solver's own state), events.csv and summary.md (what the
monitors saw).  docs/outputs.md describes them.

where the outputs go:
  --out DIR         the four files, loose, in DIR (new or empty), and
                    DIR/NAME.isim beside them: the scene as run, its
                    meshes and the same four files in one file (involve
                    unpack gives them back byte for byte).  NAME is an
                    x.iscene's own name, or as involve pack names a loose
                    scene (below).  A refusal (exit 2) leaves its two
                    files and an .isim holding them; a run that writes
                    nothing (a usage error, a scene refused before its
                    start, a cap refused before it starts) leaves no
                    .isim.  No NAME.iscene is written beside a loose
                    scene: unpack the .isim for the scene as run.
  --out y.isim      one file holding the scene, its meshes and the four
                    files.
                    Default: x.iscene runs into x.isim beside it, and a
                    loose scene (a scene file, or a folder holding one)
                    into NAME.isim in the scene file's folder, NAME as
                    involve pack names it: the file's name without .json,
                    or its folder's for a scene.json
                    (wheel/scene.json -> wheel/wheel.isim).  An x.isim
                    needs --out, refused (64) without it (a run is not
                    written over its own .isim).  With several scenes,
                    --out DIR gets one folder per scene (named after the
                    scene file, or its folder when the files share a
                    name), each holding its four files and its
                    NAME.isim; without --out each gets its .isim, two
                    that would write one file refused (64).
  --no-pack         with --out DIR, the four files only, no NAME.isim
                    (a run into an .isim is refused with it (64)).  The
                    pack costs 15.9 % of r4_stroke's instructions and
                    12.2 % of mk2_cycle's (tests/budgets.toml's runs,
                    under callgrind), nearly all of it the meshes'
                    deflate; the budgets pass --no-pack.  Default: the
                    .isim is packed.
  --force           write into a folder that is not empty, or over an
                    existing .isim.  Only the files involve run writes are
                    replaced (in DIR: the four, and DIR/NAME.isim), and
                    .part files a run that did not finish left are
                    removed (each is named); an .isim of another name in
                    DIR is named in a note and left, and under --no-pack
                    every .isim in DIR, NAME.isim too, is named so (it
                    holds an earlier run, not this one).  Default: refused
                    (74), so a run never overwrites what it did not
                    write.

the run:
  --duration S      run for S seconds instead of the scene's
                    scenario.duration (0 < S <= 3600).  Default: the scene's.
                    The override is recorded: the scene an .isim holds is
                    the scene as run, S written into its scenario.duration
                    (every other field kept), and the checks judge that
                    scene, so involve run of that .isim writes the same
                    four files (the scene file's name they quote aside).
                    The caps and --jobs describe the host and
                    are not recorded; nor are --design and --no-check,
                    switches given again to rerun with them.
  --no-check        skip the start checks (and the design check).  Default:
                    they run; a scene they refuse does not start.  For a
                    scene whose geometry is known to be off its meshes on
                    purpose; the run's monitors still report what happens.
  --design          enforce the design check as the scene's
                    \"design_check\": true does: a REFUSE finding stops the
                    run before it starts (2), WARN findings go into
                    summary.md.  Default: not enforced (and not run);
                    involve check always reports it.
  --jobs N          with several scenes, run N side by side (one per
                    thread), N one or more.  Default: one per core.  One
                    run is always serial, so its outputs never depend on
                    N, and --jobs with one scene is refused (64).

caps (a cap reached stops the run as an interrupt does: every file is
written and summary.md says which cap; exit 1):
  --max-steps N     stop after N solver steps, N one or more.  Default: no
                    limit.
  --max-wall S      stop after S seconds of wall-clock time (0 < S <=
                    1000000000).  Default: no limit.
  --max-memory SIZE the most the frames may take in memory, e.g. 512M, 16G
                    or a number of bytes (at least 1 byte, under 9.2e18
                    bytes).  Default: 4G.  A run keeps every frame until
                    it writes them; one whose frames would take more is
                    refused before it starts (2), with the estimate.  A
                    fixed default, not a share of this machine's memory,
                    so the same scene runs or is refused alike everywhere.
                    The meshes have a cap of their own, with no flag
                    (involve limits: mesh.memory_most): a scene whose
                    meshes, sized from their files before any is read,
                    would take more is refused (2), naming the total.
  --max-frames N    the most output frames a run may make (duration x
                    scenario.output_rate + 1), one or more.  Default:
                    100000000 (10^8); at most 4294967295.  Refused before
                    anything is built
                    (2).  It bounds the frame count, not memory (that is
                    --max-memory): the viewer numbers frames with 32 bits,
                    and a count past 10^8 is nearly always a slip in the
                    duration or the output rate.
  --dry-run         build the model and print the frames' memory estimate,
                    the meshes' total beside it, and the address space the
                    run needs against ulimit -v (on Linux; elsewhere the
                    limit is said not to be known); run and write nothing
                    (no --out needed).

progress:
  -q, --quiet       no progress line.  Not with --progress: the two ask
                    for opposite things, refused (64).
  --progress        the progress line even when stderr is not a terminal.
                    Default: one line (simulated time, steps, Newton
                    iterations, steps a second, time left) when stderr is
                    a terminal.

Every file is written as NAME.part, flushed and renamed when whole, so a
crash or a full disk never leaves half a file under its name.  Ctrl-C (or
SIGTERM) finishes the step in progress, writes every file with summary.md
marked stopped, and exits 1; a second Ctrl-C stops at once (130).

exit status: 0 ran, 1 stopped, 2 refused to start, 64 usage, 65 the scene
is not valid, 74 a file not read or written (involve --help lists all).
";

/// `involve help check`.
pub const CHECK: &str = "\
involve check: judge a scene without running it.

usage: involve check SCENE [--out DIR] [--design] [--json] [--lay]
                     [--lay-svg FILE]

The start checks first, as involve run makes them (a guide face off its
part's mesh; path_invalid, the particle solver's cable through a part, has
none to judge, that solver gone), each event on stderr; a cord through a part is
not judged there, but is the design check's cord_clearance finding and the
run's route_through_body event.  A guide_off_mesh event is followed by a
line naming the fix: the patch of the guide's kind that involve guides
fits nearest it on the mesh (\"guide `bar` is 1.0e-3 m off its mesh; the
cylinder fitted there has radius 0.015 about (0, 1, 0)\") and that patch as
a guides[] entry; a guide on that patch's surface whose range runs past it
is told by how much (\"the guide's range runs ... m past the cylinder
fitted there, which has ...\"); else that no patch of the kind is kept
(fitted and passing the start check's rule) within the guide's own
size.  Then the design check: the routes laid at rest and along the drives'
stroke, and each finding (REFUSE or WARN, its class, the region, the
reason and, when it can be named, the adjustment) printed as a
table.  SCENE as for involve run.

  --out DIR         when the scene is refused, write the refusal's
                    events.csv and summary.md into DIR, as involve run
                    would.  Default: nothing is written.
  --design          judge as involve run --design would: a REFUSE finding
                    makes the exit status 2.  Default: the scene's
                    \"design_check\" decides; a finding that is not
                    enforced never changes the status.
  --json            the design check's findings as a JSON document on
                    stdout (the start checks' line goes to stderr); when
                    the start checks refuse, the document is {\"refused\":
                    the count of events, \"guide_off_mesh\": each
                    refused guide's body, guide, name, kind, off and near
                    (m), fitted (its entry, or null) and says (the
                    line)}.  Default: a table.
  --lay             once the start checks pass, the scene at the lay in
                    place of the design check (which is not run): each
                    cord's nodes and their places in the world (m; a
                    wrap's three: in-tangent point, marker, out-tangent
                    point; a drum's take-off), each segment's length, rest
                    length (m) and tension (N), each contact's gap (m),
                    and each point spring and force law (a magnet, a
                    damper, a bumper) with its two ends' bodies and places
                    (m), its length and rest length (m; a magnet and a
                    damper have none) and its tension (N: positive a pull,
                    a push negative (a compressed spring, a bumper), a
                    damper's nothing at rest),
                    as a run's frame 0 holds them (tendon.npz's
                    spring_force and force_law_force; a joint spring is
                    not listed).  Under --json one document: \"scene\",
                    \"cords\" (each \"name\",
                    \"closed\", \"nodes\": each \"body\", \"type\",
                    \"places\"; \"segments\": each \"length\", \"rest\",
                    \"tension\"), \"contacts\" (each \"name\", \"gap\"),
                    \"springs\" (each \"name\", \"kind\": spring, magnet,
                    damper or bumper, \"bodies\": the second null for the
                    world, \"places\": its two ends, \"length\", \"rest\":
                    null for none, \"tension\"); a scene with no cord
                    has \"cords\" empty.  Stdout holds the lay or
                    nothing: a start check's refusal (2) and a lay the
                    model refuses (65) are said on stderr only, and with
                    --design the command line is refused (64), as the
                    design check is not run.  Default: the design check.
  --lay-svg FILE    --lay, and the lay drawn into FILE as SVG (vector
                    only, no raster): three orthographic views at one
                    scale, third-angle, front (x across, z up) with top
                    (x across, y up) above it and side (y across, z up)
                    to its right.  Each cord is a <polyline> through its
                    places, its points in world metres (as --json writes
                    them) under the view's flipping group; each wrap's or
                    drum's circle (a drum's at its take-off) a unit
                    <circle> under the matrix that projects it, or the
                    <line> it is seen edge-on; each spring and force law
                    a <line> between its two ends (data-spring, its index
                    in --json's springs).  The same lay writes the
                    same bytes.  74 when FILE is not written,
                    and then stdout holds nothing.  Default: no picture.

exit status: 0 the scene may start, 1 (--lay) its lay failed as a run's
would, 2 it would be refused, 64 usage, 65 the scene is not valid, 74 a
file not read (or --lay-svg's not written).
";

/// `involve help guides` (rung AK.2 of 1.25.0).
pub const GUIDES: &str = "\
involve guides: a mesh's analytic patches as ready guides[] entries.

usage: involve guides MESH.stl [--deflection D] [--kinds K,...] [--json]

Reads the STL as a scene's mesh is read (in the body's frame, metres) and
splits its facets into patches: a face (an annulus, or the least
rectangle about it and an aperture for each round hole in it), a
cylinder or a bore, an edge (a band tangent to a face: a fillet, straight
or about an axis; or a sharp edge, straight or a circle), a rim where a
bore leaves a face, and a helix where a groove is swept about an axis (a
drum's: the groove's tube, not the land between its turns).  Two facets
turning by less than 0.5 rad are a curve's chords (OCCT's default angular
deflection); more is a sharp edge, except across a groove's section,
whose chords may turn by more, up to the start check's bound on a
tessellation (involve limits: fit.helix_chord_turn).  Each patch is
judged by the start check's own rule (guides_on_mesh) on this mesh before
it prints: one that rule refuses is withheld, and said so on stderr.
Prints the entries as a JSON array, each named KIND-K, ready to paste
into a body's guides and trim.  A rectangle is printed from a corner
(its lower bounds zero, its upper bounds its sides), so its point is
that corner, not its centre: pasted as a contact's guide_a, whose point
is what touches, it moves the touch to the corner, so move its point to
where the part touches (or keep a guide written about that point).  On stderr
the mesh_deflection to give the scene, then a line a patch (its kind,
facets or edges, and residual: the farthest its vertices are from it, in
metres).  Cones, spheres, freeform blends and a groove's land are not
fitted: stderr counts their facets as unfitted.  Where the whole mesh is
one cylinder (one cylinder and two full discs of its radius closing it)
or one box (six rectangles, each a whole face of their box), and the
mesh is closed (every edge in two facets, wound one way each), stderr
also gives the body's shape it is (its type, sizes and offset), which
draws the body with the mesh removed; any other mesh, an open one
included, has none.  A flag given twice is refused (64).

  --deflection D    the mesh's chordal deflection (m, within a scene's
                    mesh_deflection bounds: involve limits, DEFLECTION):
                    chords whose sagitta passes it are faces, not a
                    curve, and a cylinder's vertices may stand off it by
                    up to D.  Default: inferred from the mesh, each
                    curved patch's sagitta R - sqrt(R^2 - c^2 / 4) over
                    its fitted radius R and its widest chord c, the
                    largest, and a cylinder held to its vertices' own
                    rounding to single precision; a mesh inferring more
                    than the format takes (far from its origin) is
                    refused (65).
  --kinds K,...     print only these kinds (of cylinder, bore, edge,
                    helix, aperture, face, rim; comma-separated), named
                    in their own order; another word is refused (64).
                    Default: every kind found.
  --json            one JSON document instead: guides, mesh_deflection,
                    inferred, patches (name, kind, facets or edges,
                    residual), withheld and unfitted, and shape only
                    where the mesh is one cylinder or one box.  Default:
                    the guides[] array, the rest on stderr.

exit status: 0 done, 2 refused (a mesh whose facets, counted from its
file before it is read, would take more than involve limits'
mesh.memory_most), 64 usage, 65 the mesh is not valid, 74 a file not
read.
";

/// `involve help view`.
pub const VIEW: &str = "\
involve view: open a run or a scene in the browser.

usage: involve view FILE [--port P] [--no-browser]

FILE is an .isim (a run), an .iscene, a scene.json or trajectory.npz, or
a folder.  An .isim or .iscene is served alone; any other file is served
with the folder it is in (as involve serve would serve that folder, the
viewer opened on the file's name).  It is served on the loopback address
and the browser is opened on it: the bodies in 3-D, the cords coloured by
tension, a timeline with the events on it.  The address is printed first
(Involve UI: http://127.0.0.1:P/...).  Ctrl-C stops it.

  --port P          the port, 0 to 65535.  Default: 0, a free one the
                    system picks.
  --no-browser      print the address and open no browser (as the
                    environment's INVOLVE_NO_BROWSER does).  Default: the
                    desktop's opener (xdg-open or gio, open, start) is
                    asked to open the address and not waited for (\"asked
                    xdg-open to open ...\"); when none starts, the address
                    is printed again with a note, and an opener that ends
                    in failure says so with the address.

exit status: 0 stopped by a signal, 64 usage, 65 an .isim or .iscene that
is not a valid container, 74 the file missing or not readable, or the port
not bound.
";

/// `involve help serve`.
pub const SERVE: &str = "\
involve serve: serve every run and scene under folders to the browser.

usage: involve serve [--root DIR|FILE ...] [--port P] [--cache DIR]
                     [--host H] [--decimate-jobs N]

Lists every run (a folder with trajectory.npz, an .isim) and every scene
under the roots and shows them in the browser at the address it prints.
It has no authentication, so it binds the loopback address only.  Its
requests, answers and decimations are bounded (GET /api/status shows the
bounds and the load).  Ctrl-C or SIGTERM stops it gracefully: requests
already received are answered (10 s at most), then exit 0; a second
signal stops it at once (130).

  --root DIR|FILE   a folder to list, or one .isim / .iscene to serve;
                    repeat it for several.  Default: the current folder.
  --port P          the port, 0 to 65535 (0: a free one the system
                    picks).  Default: INVOLVE_UI_PORT, else 8790.
  --cache DIR       keep the run index and the decimated meshes on disk,
                    so a restart does not decimate again.  Default: in
                    memory only.  Each entry is checked by its SHA-256 on
                    every read; a damaged one is computed again.
  --host H          the address to bind: a loopback one (127.0.0.1, ::1,
                    localhost).  Default: 127.0.0.1.  Any other is refused
                    (64): the server has no authentication.
  --decimate-jobs N meshes decimated at once for the viewer's coarser
                    levels (1 to 64).  Default: half the cores.  Each takes
                    memory in proportion to its mesh's faces; requests
                    beyond these wait in a queue, and past it get 503 with
                    Retry-After.

exit status: 0 stopped gracefully, 1 requests were still being answered
when the grace ran out, 64 usage, 74 a root missing or the port not bound.
";

/// `involve help pack`.
pub const PACK: &str = "\
involve pack: pack a scene and its meshes into one file.

usage: involve pack SCENE -o x.iscene|x.isim [--name NAME] [--run DIR]
                   [--design] [--no-check]

SCENE is a scene.json or a folder holding one; every mesh it names is
packed with it.  To an .isim, the run's outputs in the scene's folder are
packed too (the four files, or a refusal's two), or those in --run DIR.
The file is a zip archive any unzip tool opens, with an involve.json
manifest first (docs/outputs.md).  The scene is read as involve run reads
it, then checked: the start checks and the design check, their report on
stderr, the lines involve check prints.  A start-check event refuses the
pack (2), as it refuses a run's start; the design check's findings are a
report, and the file is written whatever it says, unless the check is
enforced (--design, or the scene's \"design_check\": true): then a REFUSE
finding refuses the pack (2).  A refused pack writes no file.

  -o, --out FILE    the file to write, ending in .iscene or .isim
                    (required).
  --name NAME       the name the manifest gives the scene, shown by the
                    viewer.  Default: the scene file's name without .json,
                    or its folder's name for a file named scene.json.
  --run DIR         to an .isim, the run's files from DIR (a run folder
                    not beside the scene, as involve run --out DIR wrote
                    it): its four files, or a refusal's two.  Refused
                    with -o x.iscene (64), and when DIR does not hold
                    them, the file named (65).  Default: the scene's
                    folder.
  --design          enforce the design check as the scene's
                    \"design_check\": true does: a REFUSE finding refuses
                    the pack (2).  Default: reported, not enforced.
  --no-check        skip the start checks and the design check: nothing
                    is checked or reported, and the scene is packed as it
                    is, a scene they would refuse too (a packed scene is
                    also how a fault is reported).  Default: they run.

exit status: 0 written, 2 refused (a start-check event, a REFUSE of an
enforced design check, or meshes past mesh.memory_most, as involve run
refuses them, --no-check or not; no file written), 64 usage, 65 the scene or a
mesh not valid (or a run's file missing), 74 a file not read or written.
";

/// `involve help unpack`.
pub const UNPACK: &str = "\
involve unpack: unpack an .iscene or .isim into a folder.

usage: involve unpack FILE -o DIR

Writes every member of FILE into DIR, byte for byte: the scene, its meshes
and, for an .isim, the run's outputs.

  -o, --out DIR     the folder to write (required), new or empty: nothing
                    is overwritten.

exit status: 0 written, 64 usage, 65 not a container, 74 a file not read
or written, or DIR not empty.
";

/// `involve help export` (rung AG.4).
pub const EXPORT: &str = "\
involve export: write a table of a run's outputs as CSV, without NumPy.

usage: involve export RUN [--table NAME] [--columns a,b] [--frames F..T]
                     -o FILE|-

RUN is an .isim or a run folder (the four files involve run writes).
Tables and columns are named as docs/building-scenes.md's claims name
them, ARRAY[NAME]: tendon.npz's tables by the names its meta gives their
columns (q[Weight], tension[cord:0]; tension is tendon.npz's, a segment's),
trajectory.npz's by body, .x .y .z for a vector's components (X[Car.x],
angle[Arm]), its cords' points as x[CORD:K.x], and tilt[BODY]
(docs/outputs.md says what each table holds).  The file is the viewer's
table out: RFC 4180, CRLF line ends, a header t (s),frame,NAME... and a
row a frame, every number in full (the shortest text that reads back to
the same double, as JavaScript writes it), an empty cell for a value
that is not finite.  At most 134217728 cells (involve limits:
export.cells_most); --columns or --frames narrow a larger table.

  -o, --out FILE    the file to write (required), replaced whole if it
                    exists; - writes to standard output.  A line on
                    stderr says the rows and columns written.
  --table NAME      the table.  Default: q, each joint's coordinate.  A
                    name the run has not is refused, its tables listed;
                    ctype and cbody (codes, not quantities) are refused.
  --columns a,b     the columns, in this order, by name (as the header
                    writes them).  Default: every column of the table.
                    A name the table has not is refused, its columns
                    listed.
  --frames F..T     the frames F to T, both written, numbered as the
                    frame column numbers them; F.., ..T or one frame F.
                    Default: every frame.  A frame past the run's last
                    is refused, its range named.

exit status: 0 written, 64 usage (a table, column or frame the run has
not, or too many cells), 65 RUN not a run's outputs (an .iscene, a
refused run's record: no trajectory), 74 a file not read or written.
";

/// `involve help version`.
pub const VERSION: &str = "\
involve version: what this binary is.

usage: involve version [--json]

Prints the version, the git commit it was built from, the target it was
built for and what the GPU probe found (the solver runs on the CPU
whatever it finds; the static Linux release binaries have no probe and say
so).

  --json            the same as a JSON document: version, commit, target,
                    features (the GPU probe built in or not, the CPU
                    features the build requires) and gpu.  Default: four
                    lines of text.
";

/// `involve help limits` (rung M.4a).
pub const LIMITS: &str = "\
involve limits: the binary's constants, for a person, an agent or a scene
builder to read instead of guessing.

usage: involve limits [--json]

Prints every bound a scene is held to (the field, the unit, the least and
the largest value, whether the least is allowed, the reason), the formats'
versions read and written, a scene's meshes' bounds, involve run's
defaults and caps, involve export's bounds, the solver's tolerances, the
start checks' bounds, the design check's thresholds, the fitter's rules,
the viewer's server bounds, what this release measured of a scene's cost
as it grows (scale) and the exit statuses.  Every value but the scale
section's and the address-space reckoning's figures is the constant the
code enforces; the scale section's are measurements, each held by a test
to the measurement it comes from, and so are the figures the reckoning
counts (mesh.facet_bytes_checks, mesh.facet_address_checks,
mesh.facet_address_run, start.guide_sample_address, run.address_floor).
docs/limits.md says what each key is; a key, once printed, is never
renamed or dropped.

  --json            the same as one JSON document.  Default: text, a
                    section a block and a constant a line.
";

/// `involve help schema` (rung AK.8 of 1.25.0).
pub const SCHEMA: &str = "\
involve schema: the scene format as a JSON Schema document (the draft
its $schema names), for an editor's completion and for validating a
scene before a run.

usage: involve schema

Prints one JSON document on stdout, written from the same tables as
docs/scene-format.md: every field with its type, its default where it has
one, whether it is required, and the bounds involve limits prints.
docs/scene.schema.json is this output.  The schema refuses only what the
reader refuses, and takes the older forms the reader still reads (a
switch written as a number, null for a list); the rules between fields (a parent
chain, two axes across, a pin's two points meeting) are involve check's.
It takes no flags.

exit status: 0 printed, 64 usage, 74 standard output not written.
";

/// `involve help migrate` (rung AN.5 of 2.0.0).  Its table of moves and its
/// list of dropped fields are held to `involve_scene::migrate`'s
/// (`the_migrate_text_names_every_move_and_drop` below).
pub const MIGRATE: &str = "\
involve migrate: rewrite a scene of an earlier format version as version 19.

usage: involve migrate SCENE|CONTAINER [-o OUT]

SCENE is a scene.json (or a folder holding one), CONTAINER an x.iscene or
an x.isim (its scene.json is rewritten, every other member kept).  The
scene is read by the reader of the version it states (refused as that
reader refuses it, exit 65) and written in version 19's form, the same
bytes for the same scene; a scene of version 19 is written as it reads,
so migrating twice is migrating once.  The form of version 19 has one
mode and no particle field:

  tendons.cables      to cords, at the top level
  tendons.joints, tendons.springs, tendons.couplings, tendons.pins,
  tendons.slots, tendons.laws, tendons.forces
                      to the same names, at the top level
  tendons.settings    to solver
  scenario.loads, scenario.stops, scenario.contacts
                      to the same names, at the top level
  dropped             the old solver's mode and the particle solver's
                      fields: the top-level cables, a body's density,
                      samples, grooves, sample_subset, sample_margin,
                      play, joint_point, tilt and wrap, and every other
                      field of the old solver

It prints the version read, where it wrote, and what it dropped and
moved, a line a field.  It also drops a stay (a cord whose every node is
on a body fixed to the world, a fixed body with no parent or with a
parent itself on the world: it pulls nothing, and a scene needed a cord
before this form) and a body on the world with no mesh, shape, guides or
mass that only such a stay named; a stay whose removal would leave
nothing to run is kept, and said so.  A fixed body a moving parent
carries moves, so a cord to it is kept.  The old solver's step,
newton_tol or newton_max is dropped: where it differed from
tendons.settings' (the one the run read, kept as solver's), it is named
under \"differed\" with both values.  Refused by name: a scene of the
particle solver that has nothing version 19 runs (bodies alone), and a
body with a mesh and a density but no mass that is not on the world (the
run refused it; give it its mass).  docs/migrating.md has the full table
of old names and new.

  -o, --out OUT     write to OUT, a new file (a container's of its own
                    kind), instead of over the input.  A loose scene's
                    meshes are named relative to its folder, so OUT
                    keeps them beside it.  Default: the input is
                    rewritten in place.

exit status: 0 written, 64 usage, 65 the scene or the container is not
valid (the message names the field), 74 a file not read or written, or
OUT exists.
";

/// `involve help help`.
pub const HELP: &str = "\
involve help: the command line's documentation.

usage: involve help [COMMAND]
       involve COMMAND --help

Without a command, the overview: the commands, the exit statuses and the
environment.  With one, that command's flags: what each does, its default
and why.
";

/// The flags no text documents: hidden test hooks, which only make the
/// binary fail on purpose (`involve version --panic-for-test`, the panic
/// hook's test, rung V.2).
pub const HIDDEN: [&str; 1] = ["--panic-for-test"];

/// The commands, each with its text, in the overview's order.
pub const COMMANDS: [(&str, &str); 13] = [
    ("run", RUN),
    ("check", CHECK),
    ("guides", GUIDES),
    ("view", VIEW),
    ("serve", SERVE),
    ("pack", PACK),
    ("unpack", UNPACK),
    ("export", EXPORT),
    ("migrate", MIGRATE),
    ("version", VERSION),
    ("limits", LIMITS),
    ("schema", SCHEMA),
    ("help", HELP),
];

/// The text of `command`, or `None` for a command Involve does not have.
#[must_use]
pub fn of(command: &str) -> Option<&'static str> {
    COMMANDS
        .iter()
        .find(|(c, _)| *c == command)
        .map(|(_, t)| *t)
}

/// Whether `args` (a command's arguments) ask for its help: `--help` or
/// `-h` anywhere, as every command takes them.
#[must_use]
pub fn asked(args: &[String]) -> bool {
    args.iter().any(|a| a == "--help" || a == "-h")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The flags named in a help text: each `-x` or `--word` that starts
    /// an option line (two spaces, then the flag) in its flag lists.
    fn documented(text: &str) -> Vec<String> {
        let mut flags = Vec::new();
        for l in text.lines() {
            let Some(rest) = l.strip_prefix("  ") else {
                continue;
            };
            if !rest.starts_with('-') {
                continue;
            }
            for w in rest.split([' ', ',']) {
                if w.starts_with('-') && w.len() > 1 {
                    flags.push(w.to_string());
                } else if !w.is_empty() {
                    break;
                }
            }
        }
        flags
    }

    /// The flags a parser matches: the string literals `"-x"` and
    /// `"--word"` in the source of the function `name`.
    fn parsed(source: &str, name: &str) -> Vec<String> {
        let start = source
            .find(&format!("fn {name}("))
            .unwrap_or_else(|| panic!("no fn {name}"));
        let body = &source[start..];
        // to the function's closing brace, at the start of a line
        let end = body.find("\n}\n").map_or(body.len(), |e| e + 2);
        let body = &body[..end];
        let mut flags = Vec::new();
        let mut rest = body;
        while let Some(i) = rest.find("\"-") {
            let tail = &rest[i + 1..];
            let close = tail.find('"').unwrap_or(0);
            let lit = &tail[..close];
            if lit.len() > 1
                && lit
                    .trim_start_matches('-')
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !lit.trim_start_matches('-').is_empty()
            {
                flags.push(lit.to_string());
            }
            rest = &tail[close + 1..];
        }
        flags.sort();
        flags.dedup();
        flags
    }

    /// Every flag a command's parser matches is in its text, and every
    /// flag its text lists is one the parser matches (or the help flags
    /// every command takes).
    #[test]
    fn every_flag_is_documented_and_every_documented_flag_parsed() {
        let lib = include_str!("lib.rs");
        let files = include_str!("files.rs");
        let export = include_str!("export.rs");
        let guides = include_str!("guides.rs");
        let migrate = include_str!("migrate.rs");
        let cases = [
            ("run", lib, "run_cmd"),
            ("check", lib, "check_cmd"),
            ("guides", guides, "guides_cmd"),
            ("serve", lib, "serve_cmd"),
            ("view", files, "view_cmd"),
            ("pack", files, "pack_cmd"),
            ("unpack", files, "unpack_cmd"),
            ("export", export, "parse_args"),
            ("migrate", migrate, "migrate_cmd"),
            ("version", lib, "version_cmd"),
            ("limits", lib, "limits_cmd"),
        ];
        for (cmd, source, func) in cases {
            let text = of(cmd).unwrap();
            let doc = documented(text);
            let parsed = parsed(source, func);
            assert!(!parsed.is_empty(), "{cmd}: no flags found in {func}");
            for f in parsed.iter().filter(|f| !HIDDEN.contains(&f.as_str())) {
                assert!(
                    doc.contains(f),
                    "involve {cmd}: {f} is parsed by {func} but not documented in its help: {doc:?}"
                );
            }
            for f in &doc {
                assert!(
                    parsed.contains(f),
                    "involve {cmd}: {f} is documented but {func} does not parse it: {parsed:?}"
                );
            }
        }
    }

    /// The overview ends naming the documentation folder, its first page
    /// and where the release puts it: beside the binary, with the examples
    /// (rung AN.15b; from rung D.1 of 1.2.1 to AN.15b it named the docs
    /// tarball, a separate asset `tools/pack_release.sh` no longer makes).
    #[test]
    fn the_overview_ends_naming_the_docs_folder_beside_the_binary() {
        let tail: Vec<&str> = OVERVIEW.lines().rev().take(2).collect();
        let tail = format!("{} {}", tail[1], tail[0]);
        for want in ["docs/", "docs/README.md", "beside the binary", "examples/"] {
            assert!(
                tail.contains(want),
                "the overview's last lines {tail:?} do not name {want}"
            );
        }
        assert!(
            !OVERVIEW.contains("tar.gz") && !OVERVIEW.contains(".zip"),
            "the overview names an archive: the docs are a folder beside the binary"
        );
    }

    /// `run`'s and `check`'s help say what the start checks judge: a
    /// particle cable through a part (`path_invalid`), which no scene has
    /// since 2.0.0, never a cord, which the run reports as
    /// `route_through_body` and the design check as `cord_clearance` (1.2.1,
    /// D.3's oddity 1, reworded in D.4; rung AN.7: one solver, its cords no
    /// longer called tendon cords).
    #[test]
    fn the_start_checks_are_said_to_judge_particle_cables_only() {
        for (name, text) in [("run", RUN), ("check", CHECK)] {
            let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
            for want in [
                "path_invalid, the particle solver's cable through a part, has none to judge",
                "ord through a part is not judged there",
                "route_through_body",
                "cord_clearance",
            ] {
                assert!(flat.contains(want), "involve help {name} lacks {want:?}");
            }
            assert!(
                !flat.contains("(a cord laid through a part"),
                "involve help {name} still says the start checks refuse any cord"
            );
        }
    }

    /// `involve help migrate` names every move and every drop
    /// `involve_scene::migrate` makes (rung AN.5): each element list of the
    /// old `tendons` section by its old and new name, the settings' move to
    /// `solver`, each of the scenario's lists that rises, the old solver's
    /// `mode` (rung AN.7: in those words, the old path left to
    /// docs/migrating.md's table, so the pages' grep for it finds nothing),
    /// and each particle field of a body; so the text cannot drift from the
    /// migration.
    #[test]
    fn the_migrate_text_names_every_move_and_drop() {
        let flat = MIGRATE.split_whitespace().collect::<Vec<_>>().join(" ");
        for (new, old) in involve_scene::migrate::ELEMENTS {
            assert!(flat.contains(&format!("tendons.{old}")), "tendons.{old}");
            assert!(flat.contains(new), "{new}");
        }
        assert!(flat.contains("tendons.cables to cords"));
        assert!(flat.contains("tendons.settings to solver"));
        for k in involve_scene::migrate::RISEN {
            assert!(flat.contains(&format!("scenario.{k}")), "scenario.{k}");
        }
        assert!(flat.contains("the old solver's mode"));
        assert!(!flat.contains("solver.mode"));
        assert!(flat.contains("docs/migrating.md"));
        for quoted in ["\"tendons\"", "\"cables\""] {
            assert!(!flat.contains(quoted), "{quoted}");
        }
        for k in involve_scene::migrate::PARTICLE_BODY_FIELDS {
            assert!(flat.contains(k), "a body's {k}");
        }
        for k in involve_scene::migrate::STEP_FIELDS {
            assert!(flat.contains(k), "{k}");
        }
        assert!(flat.contains(&format!("version {}", involve_scene::FORMAT_VERSION)));
    }

    /// Every command the overview lists has a text, and every text is
    /// listed; each text fits a terminal (80 columns).
    #[test]
    fn the_overview_lists_every_command_and_texts_fit_a_terminal() {
        for (cmd, text) in COMMANDS {
            assert!(
                OVERVIEW.contains(&format!("\n  {cmd} ")),
                "the overview does not list {cmd}"
            );
            assert!(text.starts_with(&format!("involve {cmd}: ")), "{cmd}");
        }
        for text in std::iter::once(OVERVIEW).chain(COMMANDS.iter().map(|(_, t)| *t)) {
            for l in text.lines() {
                assert!(l.chars().count() <= 80, "over 80 columns: {l:?}");
            }
        }
    }
}
