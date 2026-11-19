# Stability

What could make Involve crash, hang or leave a damaged file, class by
class: what Involve does about it, the tests and fuzz targets that hold it
to that, and - as plainly - what is **not** covered. Written at rung V.6
of 1.0.0; a rung that adds a bound, a reader or a test updates it.

"Crash" here means any of: a panic (Involve's hook prints that it is a
bug and exits 70; the viewer answers that request 500 and goes on), an
abort that no hook sees (an allocation failure: exit 134), a hang, or an
output file left half-written under its final name. Every message that
replaces a crash names the file, the field or the request, and the exit
statuses are documented in `involve --help` (0, 1, 2, 64, 65, 70, 74, 130;
`crates/involve/tests/exit_codes.rs`, one test per status).

Where the tests are: `crates/<crate>/tests/<file>.rs` (integration),
`crates/<crate>/src/<file>.rs` (unit, `#[cfg(test)]`), `fuzz/fuzz_targets/`
(libFuzzer, `fuzz/README.md`), `ui/e2e/` (Playwright, the web app and the
server over HTTP). **Tier**: *fast* is plain `cargo test --all` (every
push in CI), *full* is `--features reference` (the reference set; CI's
weekly schedule), *fuzz* is `tools/fuzz.sh` (10 minutes a target at V.3,
2 minutes in CI's schedule), *hand* is a check a rung's builder or
verifier ran once, its result recorded in the batch's `CHANGELOG.md`
section (its files were scratch, not kept), and not repeated by any test.

## 1. Bad input, per reader

Every reader of a file or a request that someone else made. The rule
(V.2, V.3): a refusal by name, never a panic; the reader stays the
format's faithful reading (a valid file reads as it always did - the
golden digests hold that), and the bounds live in one place each.

| Reader | What Involve does | Covered by | Not covered |
|---|---|---|---|
| Scene JSON (`involve run`, `check`, `pack`, the viewer) | `Scene::parse`, then `Scene::validate` before anything is built: every number finite, the structure (names unique, references present, no joint cycle, a body's `parent` another body whose chain ends at the world: rung M.4b; a spring's stiffness > 0, damping >= 0, a preload or a rest length > 0 and its travel's `min_length` under its `max_length`: rungs E.2 and E.3, 1.6.0), 48 range bounds (`validate::LIMITS`, the chain's depth and, since rung E.5, a spring's `stiffness` and `damping` among them); exit 65 naming the field | `scene/tests/fixtures.rs` (malformed documents, versions, bodies, guides, tendons; since rung E.3 `a_springs_travel_is_read_and_refused_by_name` and `a_spring_raises_the_version_written`, version 4 read and the next refused by its number), `scene/tests/validate.rs` (each value refused by name, the structure, the guides' bounds; every smoke scene passes - fast; every reference scene passes - full), `involve/tests/exit_codes.rs` (65); fuzz `scene_json` (arbitrary text, its corpus seeded since rung E.3 with the spring's scenes, a travel refused among them; since rung M.6 with `format::near_misses`, the top-level near misses `check` and `run` note), `scene_mutate` (a valid scene with up to three edits, then `Model::new` and a few steps; its seeds include a two-link arm on serial joints, `tests/chain/two_link.json`) | A scene within every bound can still be one the solver cannot step (it halves to its floor and stops, exit 1 with the reason; not a crash). A cord too stiff for `newton_tol` (a taut segment whose tension one double of its material coordinate moves by `newton_tol` or more) is accepted at float64's floor at its own step, not halved (rung C.2: `scene_mutate`'s input from CI run 43768305159, r4_broken with a cord's `EA` 1e6 N, took 61 s for 2 ms halving every step to the floor, now 0.23 s; `tendon/tests/calibrations.rs`, `a_cord_too_stiff_for_newton_tol_is_not_halved_to_the_floor`, the input in the corpus). `scene_mutate` does not run the start checks (their cost is bounded since V.4, but they are not fuzzed). A newer scene version is refused by its number, not fuzzed beyond that. |
| The design check (`involve check`; `run` when enforced, V.7) | runs on a scene `validate` passed and the start checks did not refuse, its meshes read by the start checks' reader; the stroke's hinge sub-steps capped (20,000 between two poses, a note says so), every interval search bounded (48 bisections), a NaN span or distance skipped, never compared | `involve/tests/design.rs` (each class's fixtures through the binary, `check` and `run` enforced and not), `design/src` unit tests; the reference set's 62 scenes checked by hand (V.7's record) - fast | Not fuzzed: `scene_mutate` does not run it (as it does not run the start checks). Its cost grows with spans x facets x poses: mk2's fine particle meshes take seconds (V.7's record), not bounded by a cap. |
| STL, binary and ASCII (a scene's meshes, the viewer's) | `read_stl_valid`: at least one facet, every coordinate finite and within 1e6, at most 10^7 facets; the viewer reads the declared size before the file (1 GiB) | `scene/src/stl.rs` (binary or ASCII by length, the valid reader's refusals), `scene/tests/oracle.rs` (every reference mesh as trimesh loads it - full), `viewer/src/meshes.rs` (a mesh that is not one); fuzz `stl`, `viewer_mesh` (with the weld, the decimation and IVM1) | A valid mesh of 10^7 facets is read whole into memory (about 1 GB with its tree); see resource exhaustion. |
| `.iscene` / `.isim` containers (zip) | `Container::open`: the zip's directory, the `involve.json` manifest (format, version: a newer one refused by name), member names (no absolute path, no `..`, no NUL, no empty component), a member read at most to its declared size + 1, the viewer's members bounded by declared size (trajectory 1 GiB, text 64 MiB) | `container/src/lib.rs` (member names, the manifest and a newer version), `container/tests/format.rs` (every refusal names the file and what is wrong; packing refuses what it cannot pack), `involve/tests/files.rs`, `viewer/tests/containers.rs`; fuzz `container`, `container_parts` | Two members differing only in case are refused only as members the format does not have (V.1's note). A manifest version beyond i64 is refused as "not an integer >= 1", not as newer (V.1's note). |
| npz / npy (`trajectory.npz`, `tendon.npz` as the viewer reads them) | `viewer::npz`: every member's header and shape checked against its bytes before use; the trajectory's meta checked against its fields' headers at open (a forged cable range refused, V.2); files other tools wrote read as ours (zip64, streamed, stored, Fortran order, `.npy` 2.0 and 3.0, Python 2 shapes) | `viewer/src/npz.rs` (a forged shape refused, not overflowed), `viewer/tests/forged.rs`, `viewer/tests/npz_variants.rs` (13 variants served as the original, 2 refused by name), `viewer/tests/turns.rs` (the turns, the joints and, since rung M.6, the joints' rates `v`: each matched to the scene by `meta.dofs` and refused by name otherwise); fuzz `npz` (with the IVF1 frame encoder, the turns, joints and rates readers) | A big-endian array is refused (422) where it could be byte-swapped. Involve never reads its own npz for physics (a run writes them), so a damaged `tendon.npz` matters only to the viewer and to other tools. |
| `events.csv` (the viewer) | `csv_rows` / `read_events`: `\r\n`, `\n` or `\r` rows, quoting, a damaged row refused by row number (422); with `/api/events?cords=1` (M.4a) each event's tendon cord named from the same row | `viewer/src/events.rs`, `viewer/tests/events_cords.rs`; fuzz `events_csv` (with and without the cords: the same rows read or refused), `api` (the `cords` parameter) | - |
| `summary.md` (the viewer) | served as text, bounded at 64 MiB | `viewer/tests/v_reference.rs` (the frozen responses - full) | Not parsed, so nothing to fuzz; its size bound is tested only through the container member bound. |
| IVM1 (the viewer's mesh cache entries on disk) | `IVC1` + SHA-256 + key + IVM1: a corrupt, truncated or empty entry is removed, said on stderr, counted and computed again; another key's entry is never served | `viewer/src/meshes.rs` (a corrupt or truncated disk entry), `involve/tests/serve_bounds.rs` (a flipped byte); fuzz `ivm1` | - |
| HTTP requests (`involve serve`, `view`) | the vendored `tiny_http` with bounds (vendor/README.md): request line 16 KiB (414), header line 16 KiB, 100 headers, 64 KiB head (431), URL 8 KiB, query 16 parameters (400), HTTP/2.0+ answered 505 and closed, a declared body drained through a fixed buffer | `viewer/tests/http_body.rs`, `http_limits.rs`, `http_versions.rs`, `path_safety.rs` (a symlink then `..` refused), `viewer/src/paths.rs`; fuzz `http` (raw bytes over a socket, with `fuzz/http.dict`) | HTTPS is not served (loopback only). Chunked request bodies close the connection rather than being drained. |
| The viewer's API (`App::handle`) | every endpoint's parameters checked, a reply never 5xx for a bad request; an unreadable run answers 422 naming the file, and the app shows an error page; `/api/nodes?springs=1` (rung E.3) adds the scene's springs, `springs` read as `bends` is (422 naming it), each rest length the solver's lay or, where the model refuses the scene, the scene's own; the springs' answer capped at the turns' 1,048,576 values (`TURNS_VALUES_MAX`), a scene past it 422 naming `springs`, its count and the cap, before any lay | `viewer/tests/v_reference.rs` (150 frozen responses - full), `viewer/tests/springs.rs` (a spring scene alone and its run answer the same springs; without `springs`, or with 0, byte for byte the old answer; `-1`, `x`, `1.5` and empty refused by name; no springs an empty list; a scene the model refuses still lists them; the cap at its edge on `springs_json`, and through `App::handle` a scene of one spring past it refused by name - full), `ui/e2e/server.spec.ts` (11), `ui/e2e/app.spec.ts` (7, the error page among them), `ui/e2e/spring.spec.ts` (a spring drawn, named under the pointer), `involve/tests/exit_codes.rs` (a panic in a request is a 500 and the server goes on); fuzz `api` (since rung E.3 with `springs` among its parameters and the ladder's spring scenes in its root), `scene_mutate` (the springs' answer of each mutated scene, two spring scenes among its seeds) | A run whose `scene.json` is unreadable JSON answers 404 "not under the roots" instead of a 422 naming the scene (V.5's verifier; open). The springs' answer is capped, but the scene it is read from is not: a loose scene file of many springs is read whole (the cap's test reads some 60,000 springs in about a minute, most of it the reader's), before the cap refuses it. |
| Reference manifest (`tests/reference_manifest.json`, the tests' own) | read by the tests and `tools/check_reference.sh` | `involve/tests/reference_set.rs` - full | Test tooling, not shipped. |
| The command line | every argument read as UTF-8 (`args_os`: a non-UTF-8 argument is 64, not a panic); unknown options and missing values 64 | `involve/tests/exit_codes.rs` (64, twice), `cli/src/lib.rs`; `serve_bounds.rs` (`--decimate-jobs` 0, 65, x, -1) | Not fuzzed. `involve serve --help` answers "--help needs a value" (exit 64): consistent, unfriendly (V.2's note). |

## 2. I/O failure, per operation

The rule (V.4): outputs are written to `<name>.part`, fsynced and renamed
(`involve_atomic`), so a final name holds a whole file or nothing; a
failure exits 74 naming the path and the system's words.

| Operation | What Involve does | Covered by | Not covered |
|---|---|---|---|
| Reading a scene, a mesh, a container | 74 (unreadable) or 65 (read but not valid), naming the file | `involve/tests/exit_codes.rs` (74 and 65), `involve/tests/files.rs` | A file that changes while it is read (another process writing it) is read as whatever bytes arrive; not tested. |
| Writing a run's four files (a folder) | `.part`, fsync, rename, the folder synced; a full disk (`ENOSPC`), a read-only target (`EROFS`), a file in the way, a path through a file: 74 naming the `.part` or the target | `involve/tests/fail_well.rs` (a full disk through the byte-budget double `INVOLVE_TEST_DISK_BYTES`, 41 budgets; a target not writable; a target in use refused unless `--force`) - fast | A real full filesystem is the double in the tests; a real 64 MB tmpfs (`/dev/shm`) filled to 14 sizes was run by hand (V.4's verifier). A failing `fsync` (EIO) is reported like any write error but cannot be provoked here. A refused run leaves the empty `--out` folder its pre-run check made (V.4's verifier; no file under a final name). |
| Writing an `.isim` (`involve run x.iscene`) and `involve pack` | the same atomic write | `fail_well.rs` (the `.isim` under the budget), `files.rs` | `pack` interrupted mid-write is not tested on its own (it uses the same `involve_atomic` writer the `.isim` test covers). |
| `involve unpack` | into a new or empty folder only; member names checked first; each member written with a plain write (not through `.part`) | `container/tests/format.rs`, `files.rs` | An unpack that fails part way (a full disk, an interrupt) leaves the members written so far, the last possibly short; not tested. |
| The viewer's mesh cache on disk | written through `involve_atomic`; a write that fails is skipped and the level is served from memory | `serve_bounds.rs` (SIGKILL mid-write leaves only `<hash>.ivc.part`, a restart serves the same bytes) | A cache folder on a full or read-only disk is not tested (the write's error is ignored by design). Old `.ivm` entries and stale `.part` files are left on disk (V.5; ignored, never served). |
| The solver's telemetry file (`INVOLVE_TELEMETRY`, `crates/tendon/src/telemetry.rs`; rung P.1, the row P.2's) | opened (appended to) before the run's first step; a file that cannot be opened, or a write that fails, is said once on stderr naming the file and the system's words, and the run goes on with its exit status and outputs unchanged (telemetry is not the run); after a failed write nothing more is written | `fail_well.rs` (`a_telemetry_file_that_cannot_be_written_is_said_and_the_run_goes_on`: a missing folder, `/dev/full`, and an empty file for a run with no events) - fast | Not atomic: a run killed mid-line leaves a partial last line (one `write` a line, appended). Several runs in one process (`--jobs`) share the file, their lines interleaved whole. |
| Standard output | a write that fails turns exit 0 into 74 | `exit_codes.rs` (74, `/dev/full` where it exists) | - |
| Binding the viewer's port | a port in use or not permitted: 74 naming the address and the system's words | `exit_codes.rs` (a port in use) | A port not permitted (below 1024 without the right) is the same path; not tested (the tests run as root). |

## 3. Interruption

| Case | What Involve does | Covered by | Not covered |
|---|---|---|---|
| SIGINT / SIGTERM / SIGHUP during `involve run` | the step ends, every file is written, `summary.md` says `stopped: interrupted at t = ...`, exit 1 | `fail_well.rs` (SIGINT at a fixed step through the hidden pause hook, SIGTERM; several runs stopped and no more started) - fast | - |
| A second signal while writing | exit 130 at once; only `.part` files remain | `fail_well.rs` | - |
| SIGKILL while writing (a folder, an `.isim`) | nothing under a final name | `fail_well.rs` | Power loss is the same case as far as rename and fsync carry it; not testable here. |
| `--max-steps`, `--max-wall` | stop as an interrupt does (exit 1, files whole) | `fail_well.rs` (caps stop a run as an interrupt does) | - |
| SIGTERM / SIGINT to `involve serve` / `view` | stops accepting, answers the requests received within a 10 s grace, exit 0; 1 naming how many were cut; a second signal 130 | `serve_bounds.rs` | A request in flight when the grace runs out gets no answer (by design, exit 1). |
| SIGKILL of the viewer while caching | only the entry's `.part` remains; a restart serves the same bytes | `serve_bounds.rs` | - |
| Windows: Ctrl-C, Ctrl-Break, closing the console | the same handler (the `ctrlc` crate) | none | **Not run on Windows.** V.8's CI job runs the Windows binary but sends it no console event (that needs `GenerateConsoleCtrlEvent` from a process on the same console); open. The rename over existing files is in the job (below). |

## 4. Resource exhaustion

| Resource | What Involve does | Covered by | Not covered |
|---|---|---|---|
| Memory: a run's frames | the frames reckoned before the first is made; above `--max-memory` (default 4 GiB) refused with the number, exit 2; more frames than `--max-frames` (default 10^8, at most 2^32 - 1) refused before anything is built, naming the flag | `fail_well.rs` (frames past the caps refused before the run; the estimate within a fifth of the measured peak on L5's cycles3 - full) | The estimate covers the frames and the writing, not the model (meshes, trees, cables), which is built before it and counted as measured. An allocation that fails anyway aborts (exit 134; Rust's allocation failure is not a panic, no hook sees it). |
| Memory: the start checks' dense resampling | bounded (V.4: a guide far off a coarse mesh is not resampled past the cap; V.F found 2.7 GB for one guide before) | `fail_well.rs` (a guide far off a coarse mesh - full) | - |
| Memory: meshes | at most 10^7 facets a mesh, coordinates bounded | `scene/src/stl.rs` | Several meshes of 10^7 facets each can need more than a small machine has; there is no total. |
| Memory: the viewer | a run's display fields 512 MiB (422 past it), container members and STL by declared size, the decimations weighted by faces (2 M at once), the queue bounded, 256 connections, a request head 64 KiB | `http_limits.rs`, `viewer/src/meshes.rs`, `tools/load.sh` (20 clients, cold cache, the 218,763-face drum: peak 429.5 MB - hand, V.5) | The load test is not a cargo test (minutes, the reference set). |
| Memory: the fuzz targets | each run with `-rss_limit_mb=2048` | fuzz (all eleven) | - |
| Disk | see I/O failure: `ENOSPC` is 74 with nothing under a final name | `fail_well.rs` (the double), hand (`/dev/shm`) | The viewer's cache does not bound its size on disk (one entry a decimated level; a few MB for the reference set's meshes). |
| File descriptors | a run holds one file open at a time; the server, out of descriptors, leaves connections in the kernel's queue (its accept loop waits 50 ms and goes on) and answers or resets them once descriptors are free, then goes on; a connection accepted with the last descriptor, whose second handle cannot be made, is closed (M.4a: it panicked the server before, vendor/README.md) | `involve/tests/resources.rs` (a run with 1-5 free descriptors; a server with 24 and 25 free after its listening socket, so both parities are met, 64 connections held, then a fresh request answered and SIGTERM exit 0; the shell closes every inherited descriptor above stderr before setting the limit, since one numbered above it does not count against it: on GitHub's runner such a descriptor gave the server hundreds free and the test failed there from v1.0.0 to C.1) - fast, Linux | macOS and Windows limits are not tested. |
| Threads | `involve run --jobs N` (rayon), the viewer's workers (8 + decimations + queue), one thread a connection (at most 256), the decimations bounded by `--decimate-jobs` (1-64) | `serve_bounds.rs` (`--decimate-jobs`), `http_limits.rs` (the connection cap) | **A thread that cannot be created** (the process or the user at its limit) is not handled: Rust's `std::thread::spawn` panics then, and `tiny_http` spawns one a connection, so the viewer ends through the panic hook (reported as a bug, exit 70) instead of refusing that connection. Not tested: the tests run as root, which `RLIMIT_NPROC` does not bind. An open gap. |
| Time | `--max-wall`; the viewer's per-request and per-decimation bounds (30 s, 300 s), head 10 s, idle 30 s, write 60 s, drain 5 s | `fail_well.rs`, `http_limits.rs`, `viewer/src/meshes.rs` | A run has no default wall-time bound (a scene within the bounds may legitimately take an hour). An unknown run id makes the viewer rescan its roots, not rate-limited (V.5; open). |
| CPU instructions (regression) | the budgets: callgrind's count of `involve run` on r4's stroke and mk2's cycle, +5 % fails | `involve/tests/budgets.rs` (`--release --features budgets`; CI's full job) | Not a crash class; listed because a slow path is how a time bound is approached. |

## 5. Concurrency (the viewer)

`involve run` is serial within a run; `--jobs` runs whole runs side by
side, sharing nothing but the output folder's parent (each run its own
folder), and gives the bytes of the lone runs
(`involve/tests/outputs.rs`, side-by-side runs are the lone runs' bytes -
full). The viewer is where threads meet:

| Case | What Involve does | Covered by | Not covered |
|---|---|---|---|
| Many requests for one mesh level | single flight: one computes, the others wait in a bounded queue and find it cached | `viewer/src/meshes.rs` (one request computes a level however many ask), `tools/load.sh` (hand, V.5) | - |
| A full queue, a wait too long | 503 with `Retry-After` (5 s, 30 s) | `viewer/src/meshes.rs` | - |
| Slow or silent clients holding workers | time bounds on every socket call; an unread body drained by the connection's thread; one request in flight a connection | `http_limits.rs` (80 connections declaring bodies never sent; a client that never reads) | - |
| Two servers sharing one cache folder | entries written atomically and verified by digest, so a reader sees a whole entry or none | `serve_bounds.rs` (the kill mid-write; a corrupt entry) | Two live servers writing the same entry at once is not tested; both write a `.part` of the same name, so one rename can carry the other's half-written bytes, which the digest then refuses and recomputes (a wasted decimation, not a wrong mesh). |
| Shutdown while requests run | stop accepting, answer what was received, bounded grace | `serve_bounds.rs` | - |
| A panic while answering | the request answers 500, the server goes on (the one recognised `catch_unwind`, the ruling during rung V.2, 1.0.0) | `exit_codes.rs` | - |

## 6. Platform

| Case | What Involve does | Covered by | Not covered |
|---|---|---|---|
| Paths that are not UTF-8 | arguments must be UTF-8 (64, naming the problem); file names inside are read as UTF-8 | `exit_codes.rs` (64, an argument that is not UTF-8) | A scene whose mesh path is not UTF-8 cannot be written in JSON anyway. |
| Path separators | scenes name meshes with `/` relative to the scene; joined with the platform's rules | `involve/tests/files.rs`, the smoke subset (Linux; on every platform in V.8's CI job) | A scene written on Windows with `\` separators read on Linux is refused as an input that is not valid (65: "its mesh .../m\A.stl does not exist", as any missing mesh is), not translated; with `--no-check` a tendon run never opens its meshes and runs (V.8 checked both by hand; its files were scratch, not kept). On Windows, the CI job's smoke runs (relative `/` paths, a drive-letter working folder) are the only cover: they ran in C.1's dispatch (CI run 43768305159, r4's two scenes reading their meshes), and `\` in a scene there is untested. |
| Symbolic links | the viewer resolves a link before a `..` (a link then `..` cannot leave the roots) | `viewer/tests/path_safety.rs`, `viewer/src/paths.rs` | - |
| Line endings | JSON treats `\r` as whitespace; `events.csv` reads `\r\n`, `\n` and `\r`; ASCII STL splits on any whitespace | `viewer/src/events.rs`; fuzz `scene_json`, `events_csv`, `stl` | Involve writes `\n` everywhere, on every platform (its outputs are compared byte for byte). |
| Signals on Windows | see interruption | none | **Not run on Windows** (see interruption): open. |
| Rename over an existing file | POSIX `rename` replaces atomically; Windows' `MoveFileEx` with replace is what std uses, and the directory sync is a no-op there | `fail_well.rs` (Linux); `tools/platform-check.sh` (a run, then `--force` over its own four files, the same bytes), in CI's job on each of the four platforms (V.8) | The CI job ran on x86-64 Linux, arm64 Linux and Windows in C.1's dispatch (CI run 43768305159): the run and its `--force` over its own files the same bytes on each. **Not executed on macOS**: its job is refused by GitHub before it starts ("The configuration 'macos-14-arm64-us-xl' is not supported"). |
| CPU features | the x86-64 binaries need x86-64-v3 (AVX2, FMA); `main` asks the CPU (CPUID) before anything else and refuses one that lacks a feature the build was compiled to use: exit 69, the features named, the build-from-source route (`RUSTFLAGS="-C target-cpu=x86-64-v2"`) | `involve/tests/cpu.rs`: under qemu-user as a Westmere (no AVX), Sandy Bridge, Ivy Bridge and Opteron G5 (FMA, no AVX2), refused by name; as a Haswell it runs; the test hook for the words on any machine; `crates/cli/src/cpu.rs` units | A CPU or hypervisor whose CPUID claims a feature it lacks still dies of SIGILL. The check takes OSXSAVE as the OS's AVX support (`xgetbv` is `unsafe`). |
| Static Linux binaries | no GPU probe (`version` says `gpu: none (static build, no probe)`) | `involve/tests/version.rs` (a probe with no loader; a driver that panics) | - |
| Bit equality across platforms | x86-64 glibc to the bit; arm64, macOS, Windows within phase R's tolerances | the golden digests (x86-64, full); `involve/tests/platform.rs` (any binary: the smoke subset, and in the full tier R.8's 38 reference runs, by the tolerances); arm64 under qemu-user (V.8: 38 of 38) | CI's job ran in C.1's dispatch (CI run 43768305159): arm64 Linux natively 7 of 7 smoke runs to the bit; Windows x86-64 7 of 7 within the tolerances, 3 to the bit, its outputs differing in the last bits only (r4's tension 0.6 of the tolerance at worst, the coordinates 1.1e-5 of it; the trajectory meta's rest arc lengths `s` by 3e-18 m where the reference has 9.73e-18, the MSVC runtime's maths functions' rounding). Until C.1 the comparison held the meta's numbers to the bit and failed Windows on that (`involve-v1.1.0`'s run); they are now at the coordinate tolerance and counted in the bits on x86-64 Linux. **macOS arm64 not executed**: its job is refused by GitHub before it starts ("The configuration 'macos-14-arm64-us-xl' is not supported"). An x86-64 CPU without FMA (a from-source v2 build) is within the tolerances, not to the bit: glibc's maths functions take other variants there (V.8). |

## Fuzz targets and their readers

Eleven targets (`fuzz/fuzz_targets/`, the corpus committed under
`fuzz/corpus/`): `scene_json`, `scene_mutate`, `stl`, `viewer_mesh`,
`ivm1`, `container`, `container_parts`, `npz`, `events_csv`, `api`,
`http`. Each ran 10 minutes at V.3 with no crash, timeout (10 s) or
out-of-memory (2 GB); the three faults they found (an HTTP/2.0 request
line hanging its connection, a decimation budget below reach looping, a
1e35 coordinate taking 10 s) and the verifier's (a declared
`Content-Length` aborting the server) each have a regression test in
their crate, as has the timeout CI's run 43768305159 found in
`scene_mutate` (a cord's `EA` 1e6 N halving every step to the floor:
rung C.2, the Scene JSON row). CI runs each 2 minutes on its schedule.

Not fuzzed: the command line, `summary.md` (served, not parsed), the
start checks' geometry (`scene_mutate` skips them), and the solver past
a few steps of a mutated scene.
