# Changelog

Involve's releases, newest first. Each section says what a user sees
change in that release: what is new, what changed, what was fixed and
the limits that are known. A line names the behaviour and, where it
changed, what it was before. CI publishes a release's section as its
notes on GitHub, so the section is written before the tag is set. The
releases before 2.0.0 were made while the repository was private; their
record is in the repository's history at their tags.

## 2.0.2 - the source in its readers' words (tag `involve-v2.0.2`, 2026-12-23)

A release of words, as 2.0.1 was for the manual, now for the source: no
simulation's number, no scene's meaning and no bound changed. What a
user sees:

- `involve`'s refusal of a scene field written as null states the rule:
  "a value, or the field left out for its default: null is not a value".
  Before, it explained the rule by the program that first wrote the
  format ("Python converts it, and null does not convert").
- The refusal of a spatial loop (a pin of three rows, a spherical joint)
  says why: "is not supported: a pin's two rows close a loop in one
  plane only". Before, it said the loop waited for later work.
- `involve check`'s refusal of a missing `mesh_deflection` says that a
  missing field is no number to judge against, in place of a note on
  how Python converts it; the design check's warning on a line contact
  that is not exact calls the moment's error a known limit of the
  one-point contact, in place of a development step's name.
- The viewer's descriptions of the `slide` and `pin_force` columns, in
  its list of the output's arrays the plot does not show, say what each
  column carries and why it is not plotted, without the development
  steps' names they carried in brackets.
- `regen-golden`, the maintainer's tool that writes the golden digests,
  takes `--change NAME` (the release or the commit a regeneration
  belongs to) in place of the flag it had before, which was named for a
  development step; the old flag is refused by name, pointing at
  `--change`, not taken as an alias. The line it writes into
  `tests/reference_manifest.json` names the change, and it rewrites
  `tests/golden_digests.json` when only the file's header differs,
  keeping every entry, and says "header only".
- The source's comments, doc comments, test titles and lint reasons cite
  the release a behaviour came in ("since 1.23.0") and state the reason
  for a rule themselves; they no longer name the development steps, the
  documents of the record Involve was developed in, or the earlier
  engine as the authority for a rule. A fast test holds every tracked
  file of the source to it.
- No output byte moved: a run, a check or an export gives 2.0.1's bytes,
  except where a file states the version that wrote it.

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
