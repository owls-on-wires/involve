# The twist class's fixtures

Rung J.4 (1.9.0): the design check's `twist` class judges a twisted
segment's stretch, its helix's length over its rest length, at rest and
at each pose of the stroke against the `max_stretch` its `twist`
declares (REFUSE past it, at the pose where it is stretched most), and
notes where the judged poses find it slack.

The scenes are the ladder's own (`tests/ladders/`), each written with
`design_check: false` and a `max_stretch`, by Python's standard library
from the ladder scene:

- `past` and `within`: `twist_stroke`'s sleeve, untwisted 30 rad by its
  ring's table while its tip's table draws it out 0.35 m. Its stretch is
  largest at the stroke's end, P1 / L0 (7 digits: 1.3336934); `past`
  declares a `max_stretch` 1e-4 under it (REFUSE) and `within` 1e-4 over
  (no finding). Both are slack mid-stroke, which the check notes.
- `taut`: `twist_statics`'s weight hung on a string twisted 3 turns,
  laid at rest and never slack, its `max_stretch` 1.5: no finding and no
  note.

`fixtures.json` lists them in the form of `tests/design/fixtures.json`,
and `crates/involve/tests/design.rs` reads both lists
(`each_class_triggers_and_just_does_not`). Its
`a_twisted_segment_is_refused_past_its_max_stretch_and_its_slack_is_noted`
derives P1 / L0, the slack window and the deepest slack at the judged
poses from the scenes' own numbers and holds the fixtures and the
check's note to them.
