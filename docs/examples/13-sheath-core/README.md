# 13-sheath-core: a sheath's stroke on its core, and how many runners

`scene.json` is the sheath of `12-sheath` (radius 13.6743 mm, 168 mm stowed, 10.8 turns, `EA`
15 N, 2.25 N of pretension), now lying on its core. The core is `Stack`, a fixed body. Its
`cylinder` guide `band` runs from the ring to where the tip is at the last pose. Its mesh,
`core.stl`, is made by `make_core.py`.

- The sleeve is 32 twisted segments over 31 runners on the guide.
- The ring turns the fabric back and the tip is drawn out, as in `12-sheath`, over the stroke's
  first 0.3 (0.3 s).
- The strings run through a via on the stack at z = 0.1 m. Runner 19, laid at 0.09975 m,
  bears on that via.
- Fabric on the stack and the strings on the stack both have mu 0.3.
- `route_check` is off. The sleeve lies on the stack by its declaration, so the helix's chords
  cut the stack's flat facets by a fraction of a millimetre. Each of those cuts would be a
  `route_through_body` event that says nothing about the mechanism.

## How many runners

Each runner is a material point of the fabric. Between runners, the model knows only each
segment's length, twist and tension. So the runner count is a resolution, as a mesh's element
count is, and it is chosen the way a mesh is: refine by halving the spacing, and take the
coarsest spacing whose answer the next refinement leaves within the claim's tolerance.

- **The answer** is the bunch's place. That is the slack-weighted centroid along the guide of
  the segments' middles, at the stroke's last pose (t = 0.3 s), where the bunch is deepest.
- **The tolerance** is 2 mm, fixed before the runs. It is about a sixth of the core's radius,
  finer than a maker places a fold by eye.

Each row below is the same stroke at M segments (M - 1 runners), with the bearing runner the
one nearest the via. Each was run by the release binary with `--no-check` on one host. The wall
time is the median of three runs, taken in turn with the other M (M = 64 ran once).

| M | slack segments at the last pose (index: m) | the bunch's centroid (m) | its change from 2M's (m) | the strings' slide (m) | steps (halved) | wall (s) |
|---|---|---|---|---|---|---|
| 4 | 0: 0.142418 | 0.021000 | none at 2M | 0 | 600 (0) | 0.09 |
| 8 | none | none (taut) | | 0 | 600 (0) | 0.10 |
| 16 | 0: 0.015396 | 0.005250 | 0.002625 | 0.034072 | 658 (58) | 0.72 |
| 32 | 0: 0.015020 | 0.002625 | 0.000904 | 0.036774 | 728 (128) | 4.39 |
| 64 | 0: 0.007001 | 0.001721 | | 0.051602 | 1219 (619) | 39.3 |

**The example uses M = 32.** It is the smallest M whose centroid differs from 2M's by less than
2 mm (0.9 mm against M = 64's).

- M = 16 differs from 32 by 2.6 mm.
- M = 4 and 8 are a different regime. A runner beside a slack segment holds its angle only
  when its taut neighbour's twist is at least 2/mu = 6.67 rad. At M <= 8 each segment carries
  67.86/M >= 8.5 rad, so every runner locks. The ring's untwisting then goes into its own
  segment alone: deep at M = 4, and already past and taut again by the last pose at M = 8.
- From M = 16 the runners turn. The untwisting spreads from the ring as the capstan lets it,
  and the tension falls toward the ring (the strings' via loses its added friction, and they
  slip).

**What is resolved and what is not.**

- The place is resolved: the bunch is at the ring, within a segment of it, from M = 16 on.
- The depth is resolved while the bunch stays inside the ring's segment: 0.0154 m at M = 16
  and 0.0150 m at M = 32.
- At M = 64 the ring's segment holds less fabric than the bunch. It is laid 2.6 mm long, and
  runner 1 is at 3.4 mm by the end. That segment untwists through zero at 0.29 s, at
  0.0094 m deep, and the ring then winds it the other way. Its depth at the last pose
  (0.0070 m) is therefore one segment's capacity, not the bunch's.
- The claim's depth is therefore M = 32's. It holds within the tolerance its words give, at
  this runner count.
- The strings' slide is not resolved by the count. It grows with M in the table's slide
  column, and more from M = 32 to 64 than from 16 to 32. The claim's slide is M = 32's, a
  statement about this runner count and not a converged slip.
