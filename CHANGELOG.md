# Changelog

Involve's releases, newest first. Each section says what a user sees
change in that release: what is new, what changed, what was fixed and
the limits that are known. A line names the behaviour and, where it
changed, what it was before. CI publishes a release's section as its
notes on GitHub, so the section is written before the tag is set. The
releases before 2.0.0 were made while the repository was private; their
record is in the repository's history at their tags.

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
