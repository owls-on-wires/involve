# The design check's fixtures

Rung V.7's acceptance (1.0.0): for each class of the design check a
scene that triggers it and the same scene a step on the safe side of the
threshold - a cord 10 um nearer a block than its radius and 10 um
further than its radius + the 0.1 mm clearance, a wrap 10 um under and
over its minimum bend radius, mu theta 1 % over and under ln 10^4, a stop
1.5 um past and 0.5 um into its face, and so on. `fixtures.json` lists
each scene, its class, the level the check must give (`REFUSE`, `WARN`,
`NOTED` for the one acknowledged by a pattern, `none` for no finding of
that class) and why.

`make.py` wrote them once, by hand, with Python's standard library:

    python3 -I tests/design/make.py

No test runs it or any Python; the files are committed. Every scene is a
cord or two of 0.5 mm, boxes for parts (binary STL, 12 facets), no
gravity unless the fixture is about gravity. The test is
`crates/involve/tests/design.rs`: each scene through `involve check
--json`, and `check` and `run` enforced and not on the clearance pair.

The spring class's pair (`spring/past`, `spring/within`; rung E.5,
1.6.0) was written by hand after the class entered at rung E.3: a
carriage on a slide held 40 mm from the frame by a cord against a
preloaded spring, its travel's `max_length` 10 um under and over the
spring's 40 mm lay. No mesh: the check judges a spring's length alone.

The spring class's size fixtures (rung F.3, 1.7.0) were written from
`spring/within` with Python's standard library, each giving the
spring's optional `diameter`, `wire_diameter` and `turns` (so each is a
version-5 scene): `spring/wire_half` (WARN, a 3 mm wire in a 6 mm coil,
at half its outer diameter) and `spring/wire_under_half` (none, the wire
10 um under half); `spring/below_solid` (WARN, a `min_length` 10 um under
the solid height of 10 active coils and the two end coils of 1 mm wire,
12 mm) and `spring/above_solid` (none, 10 um over it; its carriage, cord
and spring also carry a `color`, which the check does not read).
