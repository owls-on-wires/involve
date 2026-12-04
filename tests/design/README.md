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

The closed loops' classes (rung W.5, 1.13.0) are made from the ladder's
loop cases by the same script, its `loops` step alone (the default run
above is left as it was):

    python3 -I tests/design/make.py loops

Each lists itself beside its scenes, as twist's: `pin/fixtures.json` and
`singular/fixtures.json`. `pin/open` and `pin/closed` are the
parallelogram (`tests/ladders/parallelogram`) with its rocker driven too,
by the crank's table but its last angle further, by the delta that leaves
the pin open by 2 eps_p and eps_p / 2 at the end pose (the closed form of
the least-squares gap, `| |P - B| - g |`; eps_p is `PIN_GAP`'s top, 1 um).
`singular/toggle`, `singular/near` and `singular/short` are the toggle
clamp (`tests/ladders/toggle_clamp`) with its jaw driven on, a second past
its last hold, to its toggle (the links straight), and to where the
links' closed-form least singular value is 0.95 and 1.05 of the bound
sqrt(eps_p / L).
