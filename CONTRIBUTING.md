# Contributing to Involve

The style guide is Google's Rust style guide
(google.github.io/styleguide/rustguide.html; GOAL.md, the owner's rulings of
2026-11-10). GOAL.md here and below is the batch plan of its time, in
history (last at commit 2a13c2fe); since 2026-11-15 each batch's record is
its `CHANGELOG.md` section. Its mechanical half is enforced: `rustfmt.toml` holds its
options and `cargo fmt --all --check` must pass (the options are nightly
ones: `nix-shell nix/dev.nix` gives that rustfmt, CI pins
`nightly-2025-12-04`), and `cargo clippy --all-targets -- -D warnings`
must pass with clippy's `pedantic` group and the guide's lints denied
(`Cargo.toml`, `[workspace.lints.clippy]`; `clippy.toml` exempts tests).
The other half is judgment, and this is the checklist a review goes
through, one line each.

## The review checklist

- **Ownership:** `Rc` / `Arc` only where a value has several owners that
  outlive one another unpredictably; a borrow or a clone of a small value
  first. `Arc` where it crosses threads (the viewer's caches), never `Rc`.
- **`dyn` against generics:** generics for a hot path or a value returned;
  `&mut dyn Trait` where one function serves many callers and the call is
  not hot (the CLI's `&mut dyn Write`, a run's frame callback).
- **`impl Into<String>` / `AsRef<Path>`:** on constructors and loaders a
  person calls with a literal or a path; not on internal functions, where
  the concrete type is clearer.
- **`#[must_use]`:** on every pure function and constructor whose result
  is the point (clippy's `must_use_candidate` finds them); a `Result` has
  it already.
- **`#[non_exhaustive]`:** on a public enum or struct another crate could
  match or build, once the crate is published; the workspace is one
  binary (`publish = false`), so it is not used yet (GOAL.md, V.2).
- **An enum over a `bool`:** a parameter whose meaning is not obvious at
  the call site is an enum (or a named option struct), not `true`.
- **Iterator chains against `for`:** a chain when it reads as one
  transformation; a `for` loop when it has side effects, early exits or
  several accumulators. Numerics keep the order of operations of the
  derivation they implement (the golden digests hold every bit).
- **Macros:** none for what a function or a generic can do; a
  `macro_rules!` only to remove repetition a function cannot.
- **`const fn`:** where clippy's `missing_const_for_fn` would ask it and
  the function is a constructor or a table; not forced on the rest.
- **Imports:** one module per `use` (`imports_granularity = "Module"`), no
  wildcard (`wildcard_imports` is denied, a test module's `use super::*`
  aside), a trait imported where its methods are used, a function called
  through its module (`involve_container::write(...)`), types imported by
  name.
- **Naming:** `as_` cheap and borrowed, `to_` costly or owned, `into_`
  consuming; `new` infallible, `try_new` / `from_` / `load` fallible with
  a `Result`; `foo_mut` the mutable twin of `foo`; `set_` and `with_` for
  setters and builders; no `get_` prefix.
- **Errors:** every message names what it is about - the file, the field
  (`bodies[2](drum).guides[0](top).radius`), or the request - and the
  command line maps each failure to its exit status (`involve --help`:
  0, 1, 2, 64, 65, 70, 74). An error type carries the cause the status
  needs (`involve_container::Cause`).
- **Panics:** no panic reachable from input or I/O. `unwrap` / `expect` /
  `panic!` / `unreachable!` are denied outside tests; where one stays, it
  is an invariant, written as `#[expect(clippy::..., reason = "...")]` at
  the function or statement that holds it, the reason saying why it
  cannot happen. `catch_unwind` is used in two places, each a wall
  around code Involve does not own and each recognised by the hook: the
  viewer's request boundary (`crates/viewer/src/server.rs`, a request
  answers 500 and the server goes on) and the GPU probe
  (`crates/cli/src/gpu.rs`, a driver's panic reports "none"; GOAL.md,
  ruling during V.2). Everywhere else a panic ends the process through
  the hook (exit 70). A third needs a ruling.
- **Allows:** `#[expect]` rather than `#[allow]` (it fails when the lint
  stops firing), always with `reason`, at the narrowest site; a
  crate-level allow only for a whole test crate's `unwrap` / `panic`.
- **Comments:** they say why, with the derivation or the decision record
  they come from (the rung, whose record is its batch's CHANGELOG
  section); a number in a comment is quoted with the expression beside
  it.

## Before a commit

```
nix-shell nix/dev.nix --run 'cargo fmt --all --check \
  && cargo clippy --all-targets -- -D warnings \
  && cargo clippy --all-targets --all-features -- -D warnings \
  && RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace \
  && cargo test --all --features reference'
nix-shell -p valgrind --run 'cargo test --release -p involve --features budgets --test budgets'
nix-shell -p cargo-deny cargo-audit --run 'cargo deny check && cargo audit'
```

Plain `cargo test --all` is the fast tier (a minute or two
here; the reference tests print SKIPPED); it runs the 58 golden runs
against their digests (`crates/involve/tests/golden.rs`, from
`tests/golden/`). `--features reference` is the full tier: the reference
set's oracles, level T and level 5, the golden runs' energy walk. The
budgets (`tests/budgets.toml`) fail a change that makes a run 5 % more
instructions or the viewer's first frame slower than 0.2 s; a baseline
moves only as a named change, its date, commit and reason in the file's
header and the batch's CHANGELOG section (rung C.2 re-based all three
on the new LU, -23 to -27 %).

## Output bytes

A golden byte moves only in a named change, regenerated by the tool, with
the tool's print in the batch's record and its CHANGELOG section. The
tool is `regen-golden` (`tools/golden`), the one writer of
`tests/golden_digests.json` and of the smoke subset (`tests/smoke/`):

```
cargo build --release
cargo run --release -p involve-golden --bin regen-golden -- \
    --rung <rung> --cause "<why>" --dry-run
cargo run --release -p involve-golden --bin regen-golden -- \
    --rung <rung> --cause "<why>"
```

It refuses a dirty tree and a binary not built from HEAD, runs the 58
golden runs and the seven smoke runs, and prints per run the files that
moved, `q`'s and `tension`'s largest change and the steps, halvings and
Newton iterations before and after; without `--dry-run` it writes the
digests, the smoke files that moved and the manifest's bookkeeping line,
and when nothing moved it writes nothing. The print is pasted, never
typed: rung C.3's (79 of 232 files of 27 runs moved by the Newton
direction's new arithmetic) is in 1.4.0's CHANGELOG section. A refactor
moves no byte, and the golden test says so on every push.

Read a move on the stick-slip sweeps (`L5/sweep_mu*`) as the
mechanism's: v1.4's rung S.1 shifted their step ends by 1e-13 s and they
moved 0.0136 rad mid-run against the 4.6e-3 rad a linear response gives,
back within 1.4e-4 rad by the last frame, so the motion there is chaotic
and a large mid-run move is not by itself a solver change (rung C.2: a
one-ulp change of one body's mass reproduces such a move).

## Adding a capability

A new law (a spring, a joint, a kind of node) enters by a ladder: cases
whose answers are known before the solver is touched, then the solver
until they pass, then the rest of the program. The harness is
`crates/involve/tests/ladders.rs`; its module doc is the reference and
this section is the order of work.

**The cases first.** A case is a folder `tests/ladders/<name>/` holding
`scene.json` (boxes and cords, no meshes, so the harness stays in the
fast tier) and `flags` (the `involve run` flags, one line), and a value
in the file's `CASES` implementing the `Case` trait: `name` (the
folder), `tier`, `derive(scene, h)` and `read(run)`. `derive` gives each
quantity's expected value from the scene's own numbers (read back from
`scene.json`, never typed) at the step h, with its tolerance, and its
doc comment is the derivation; `read` takes the same quantities, in the
same order, from what the run wrote. `every_ladder_case_holds` fails on a
folder without a case or a case without a folder, runs the cases side by
side and prints a row a quantity: case, quantity, expected, got, error,
tolerance, pass. The tiers:

- `Tier::Convergence`: the case runs at its step h, at h/2 and at h/4,
  each error within its tolerance, and the ratio of successive errors
  within `ORDER_BAND` (0.2) of 2. Backward Euler is first order, its
  error C h + D h^2, so the ratio is 2 (1 + D h / 2C), and each case
  derives D h / C at its coarsest step. On `damped_hang` the period's
  error is h sigma P and D h / C = h omega_d^2 / (3 sigma), 0.051 at the
  scene's step, a ratio of 2 (1 + x) / (1 + x / 2) = 2.0500 against the
  run's 2.0495. The band is wider than that term: a ratio within 0.2 of 2
  admits D h / C from -0.2 / 1.1 = -0.18 to 0.2 / 0.9 = 0.22, four times
  the damped hang's 0.051, so it catches a method that is not first order
  (a ratio near 1 or 4) or a second-order term grown that large, and a
  ratio inside it does not by itself show a term as small as the hang's:
  that is the case's own derivation of D h / C. The case also runs once
  turned and moved, and its derivation on the moved scene must equal the
  scene's own (a body-frame point read as a world one fails there).
- `Tier::Invariance` (`Rigid(name)`, no derivation): the case runs
  translated, rotated and both, and every frame with the motion undone
  equals the run as written within bounds derived from `newton_tol`; run
  twice, its four files are equal to the byte.
- `Tier::Energy` (`Books(name)`): each account the case can derive from
  its state (`in` from gravity's work, `kinetic`, `elastic`) is held to
  the record at every frame, and each dissipation (`node`, `damp`,
  `slide`) books more than the run's rounding floor. The derivation,
  `from_state`, asserts what it is written for (slides and fixed bodies,
  gravity the one applied force, no drum) and must grow before a hinge
  case or a load joins this tier.

Beside the tiers, every ladder case and docs example (fast tier) and
every golden run (full tier) is walked for energy: run at h and h/2 (a
run named in `FINE`, the step pairs a scene declares with its reason, at
h/2 and h/4: mk2's motor runs, whose 1 ms duty ramp the scene's step
takes in one or two steps, and L5/push_mu0, whose push rings near 67 Hz), and at every frame the balance's step-free part, 2 B(h/2) - B(h), held within
0.125 |B(h)| plus the rounding floor plus the jumps a run is named for (a
stop's catch in `CATCHES`, a given motion's corners in `CORNERS`). A
frame outside is a fault, or a finding named in `ENERGY_FINDINGS` with
its frames and its reason.

The new law's cases are written first, and they fail. The solver is
iterated until they pass, with the convergence and invariance tiers
added for the law and the energy walk holding on every case and run. A
case the solver cannot yet pass stays as an `#[ignore]`d test that says
why, the ladder's red rung, as
`a_damped_catch_over_a_rough_via_onto_a_rough_slide_runs_at_half_its_step`
holds the next solver item.

**Then the vertical slice**, in the change that adds the law:

- the scene field in the reader's tables (`crates/scene`), with every
  existing scene byte-identical through a read and a write, and
  `docs/scene-format.md` regenerated (`tools/gen_format_docs.sh`);
- the model and the solver (`crates/tendon`): the law's rows in the
  step's Newton system;
- the monitors and their events (`crates/monitors`);
- the outputs (`crates/output`, `docs/outputs.md`): new arrays named in
  the meta, no column moved;
- the design check's findings for it (`crates/design`);
- the viewer and its protocol (`ui/`, `ui/PROTOCOL.md`): a new
  parameter or endpoint, no frozen response moved;
- its section of `docs/model.md`, whose "Proved by" names the ladder's
  tests, and an example under `docs/examples/` with its `claims.json`;
- a fuzz target for each new reader and its line in `STABILITY.md`.

**Then the goldens.** A law that no existing scene uses moves no golden
byte; where one moves, it is a named change regenerated by the tool
(above). The smoke subset grows by a run of the new law, written by
`regen-golden`.

**The worked example: springs, the next batch's.** Five cases:

The setting the cases share: a weight of mass m on a slide, its
coordinate x (m) along the slide's axis, measured from the point where
the spring is at its rest length and positive in the direction that
stretches the spring; the spring, stiffness k (N/m), pulls the weight
back with k x (a negative x, a compressed spring, pushes it out). The
scene lays the weight at x0, so the spring's preload, its force at the
first frame, is k x0, positive when stretched. The field names are the
next batch's to choose; these are the law's quantities.

1. Static equilibrium under preload and gravity: the slide vertical, x
   positive down, the spring hung from the world, with a damper c so the
   weight settles. At rest k x = m g, so the weight comes to
   x* = m g / k, a travel of x* - x0 from where it was laid (down when
   the preload k x0 is under the weight, up when over it). The run lasts
   ten decay times 1 / sigma (sigma = c / 2m, case 2) or more, so what
   is left of the swing, |x0 - x*| e^(-sigma t), is under the tolerance
   at the frame read. The step does not move that answer, so its error
   is the solve's and the convergence ratio has nothing to hold; the case
   needs a static tier the harness does not have yet, its tolerance from
   `newton_tol` as the invariance tier derives its bounds, and it runs in
   the invariance tier too.
2. Natural frequency and damped decay: released from the preload, ringing
   at omega_d = sqrt(k / m - sigma^2), sigma = c / 2m; a convergence case
   as `damped_hang` is, its errors backward Euler's own eigenvalue's and
   its band's term derived as above.
3. In series with a cord: the spring and the cord carry one tension, so
   the stiffness is 1 / (1 / k + L0 / EA); a convergence case on the
   period.
4. Against a stop: case 1's vertical weight, undamped, with a stop under
   it at x_s, past x0 and short of x* (face a on the world, its normal
   up, face b's point on the weight's underside). The stop's law
   ("Stops" in `docs/model.md`) makes its force F the gap's multiplier:
   F >= 0, the gap >= 0 and F times the gap zero, F along face a's
   normal, and no energy given back. So the weight falls from x0, strikes
   the stop with the kinetic energy E = m g (x_s - x0) - k (x_s^2 -
   x0^2) / 2, stops dead, and rests there with F = m g - k x_s at every
   later frame (positive because x_s < x* = m g / k), to `newton_tol`'s
   tolerance. The energy walk names the run in `CATCHES`; the catch's
   bound is the walk's own (the bodies' kinetic energy the frame
   before), and E is the derived value the case checks it against.
5. With slide friction: the slide level, its normal load the weight's
   m g, a friction coefficient mu (the static and the sliding one equal),
   undamped, laid at x0 > d where d = mu m g / k (the spring's force
   over the friction's limit, so the weight slips). Each half swing is a
   harmonic motion at omega = sqrt(k / m) about a centre shifted by d
   against the motion, the friction's force switching sign at each turn:
   from a turn x_n the weight swings about c_n = d sign(x_n) for a time
   pi / omega, x(t) = c_n + (x_n - c_n) cos(omega (t - t_n)), to the next
   turn x_(n+1) = 2 c_n - x_n, so each turn is 2 d nearer the middle,
   |x_n| = x0 - 2 n d; it sticks at the first turn with |x_n| <= d, where
   the spring's k |x_n| no longer overcomes mu m g. Choose x0 so that
   (x0 - d) / 2d is half way between two integers, so the turn it sticks
   at is not near a boundary at any of the steps. Backward Euler's error
   is first order: its eigenvalue on the undamped swing has modulus
   1 / sqrt(1 + omega^2 h^2) a step, so over the pi / (omega h) steps of
   a half swing the swing about its centre, |x_n| - d, is multiplied by
   e^(-pi omega h / 2) to third order in h (its phase error is second
   order, and a turn falls inside a step where the speed is zero, an
   error of order h^2 in x), so the first turn's error is (x0 - d)
   (1 - e^(-y)), y = pi omega h / 2, and D h / C = -y / 2 =
   -pi omega h / 4 for the band. A convergence case on the turns x_1 and
   x_2 (read as the extremes of x), and an energy case whose `slide`
   books the friction's work, k (x0^2 - x_f^2) / 2 in the closed form,
   x_f the turn it sticks at. If the switch's own error proves larger
   than that form, the case compares instead with the same equation
   integrated in the test by a fourth-order Runge-Kutta at h / 100 with
   each turn located by its zero speed.

The spring's stored energy and its damper's loss go into the energy
record (`elastic` and `damp`, or accounts of their own named in the
meta), `Books` derives them from the state once `from_state` has the
spring's two accounts (it asserts slides and fixed bodies today, and a
hinge needs its inertia and angle added the same way), and the walk
holds the record's identity to the bit.

## The shipped examples

`examples/` holds the smoke runs of the tests (`tests/smoke/T1/`), packed
by `involve pack`; `crates/involve/tests/docs.rs` holds each to its smoke
scene and to the events its run gives. After a change to the container
format, pack them again (the release tarball ships `examples/README.md`,
which speaks of the tarball's own files, so these commands live here):

```
involve pack tests/smoke/T1/capstan_180_mu0.3_x1.01/scene.json -o examples/capstan.iscene --name capstan
involve pack tests/smoke/T1/hang_down/scene.json -o examples/hang.iscene --name hang
involve pack tests/smoke/T1/drum_p1.2mm/scene.json -o examples/drum.iscene --name drum
involve pack tests/smoke/T1/stop/scene.json -o examples/stop.iscene --name stop
involve pack tests/smoke/T1/faults/scene.json -o examples/faults.iscene --name faults
```
