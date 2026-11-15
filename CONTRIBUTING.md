# Contributing to Involve

The style guide is Google's Rust style guide
(google.github.io/styleguide/rustguide.html; GOAL.md, the owner's rulings of
2026-11-10). Its mechanical half is enforced: `rustfmt.toml` holds its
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
  they come from (GOAL.md); a number in a comment is quoted with the
  expression beside it.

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

Plain `cargo test --all` is the fast tier (seconds; the reference tests
print SKIPPED). `--features reference` is the full tier, the golden
digests included (`crates/involve/tests/golden.rs`): no output byte may
move unless the change is a design decision with its record in GOAL.md.
When one does, read a move on the stick-slip sweeps (`L5/sweep_mu*`) as
the mechanism's: v1.4's rung S.1 shifted their step ends by 1e-13 s and
they moved 0.0136 rad mid-run against the 4.6e-3 rad a linear response
gives, back within 1.4e-4 rad by the last frame, so the motion there is
chaotic and a large mid-run move is not by itself a solver change.
The budgets (`tests/budgets.toml`) fail a change that makes a run 5 %
more instructions or the viewer's first frame
slower than 0.2 s; a baseline moves only with a record in GOAL.md.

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
