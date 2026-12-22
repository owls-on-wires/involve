# Changelog

Involve's releases, newest first. Each section says what a user sees
change in that release: what is new, what changed, what was fixed and
the limits that are known. A line names the behaviour and, where it
changed, what it was before. CI publishes a release's section as its
notes on GitHub, so the section is written before the tag is set. The
releases before 2.0.0 were made while the repository was private; their
record is in the repository's history at their tags.

## 2.0.1 - the manual in its readers' words (tag `involve-v2.0.1`, 2026-12-22)

A release of words: no simulation's number, no scene's meaning and no
bound changed. What a user sees:

- The manual no longer cites the record Involve was developed in. The
  scene format's pages, the limits table, the command reference, the
  model and the viewer's protocol named the development step that added
  a field or a bound beside its release; they now give the release alone
  where a behaviour changed in one ("since 2.0.0", "since 1.23.0") and
  drop the step's name where no release went with it.
- `involve schema` and `involve limits` print their descriptions with
  the same change, in wording only: no field, key, bound, default or
  unit moved, and every key 2.0.0 printed is printed.
- `involve limits`' `touch_tol` row names both of its uses. Before: how
  far inside a cord's radius a centre line passes before it touches.
  Now also: how near two bodies' meshes come and still touch rather than
  interfere, which the design check's interference finding reads, as
  [docs/model.md](docs/model.md) already said.
- The viewer's protocol ([docs/protocol.md](docs/protocol.md)) changed
  in its text only: no endpoint, parameter, field, bound or response
  moved, and its version is still 1.
- On an x86-64 CPU older than x86-64-v3 the binary's refusal points at
  [docs/install.md](docs/install.md), "Building from source"; before, it
  pointed at a section of `CONTRIBUTING.md` that page no longer has.
  That section of the install page now names the test, format and lint
  commands.
- [CONTRIBUTING.md](CONTRIBUTING.md) says that pull requests are not
  accepted and that reports go through [ISSUES.md](ISSUES.md);
  [SECURITY.md](SECURITY.md) says where a security fault is reported,
  before it is public. The README's opening table says what a maker does
  with Involve.
- No output byte moved: a run, a check or an export gives 2.0.0's bytes,
  except where a file states the version that wrote it.

## 2.0.0 - the first public release (tag `involve-v2.0.0`, 2026-12-22)

One static binary runs a mechanism described in a scene file, checks it
and carries its own viewer. What 2.0.0 brings over the releases before
it:

- The scene format is version 19 (`involve_scene`), one solver and one
  shape: the bodies, drives, cords, springs, couplings, laws, contacts,
  stops and loads at the file's top level, the gravity, the duration
  and the frame rate in `scenario`. A scene written for an earlier
  version is refused by name, and `involve migrate` rewrites it into
  this form and says what it dropped ([docs/migrating.md](docs/migrating.md)).
- Every element is drawn as the part it is. A spring has a `form`
  (helical, spiral, leaf or strut), a coupling a `kind` (gear, rack,
  worm, bevel or belt), a load is an arrow scaled to the run's largest,
  and every element has a `draw` switch. Before, every spring was a
  helix on its axis and every stop a wire block.
- `involve check --design` reports two parts whose meshes interfere, at
  rest and at each pose of the stroke, naming the pair and the depth.
  Two thin shells passing between each other's vertices are its known
  limit. The check also notes, on its own, a law with no `point`, a
  force law's end off its part and a cord touching nothing.
- [docs/building-scenes.md](docs/building-scenes.md) teaches the scene
  as the parts, with a trigger group
  ([docs/examples/24-trigger](docs/examples/24-trigger)) as its
  exemplar.
- The release is one archive per platform, unpacking to a folder with
  the binary, this file, the README, the licence, the docs and the
  examples ([docs/install.md](docs/install.md)). Before, the binary,
  the docs and the examples were separate downloads.
