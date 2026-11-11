# e2e fixtures

`relay.iscene` - the general-mechanism fixture (GOAL.md, ground rules and
rung N.1): two slides on different axes (a lift along z, a shuttle along
x, both box-shaped), one hinge (a weighted bell crank), a cord over a wrap
of more than half a turn (the hoist round the head sheave, 193.9 deg) onto
a drum of several turns (three at the lay, 4.33 at the end of the run),
and two more cords between them. 75 kB, meshes included.

Where it came from: the `relay` example of `involve-examples`
(`/workspace/involve-examples/examples/relay.py`, commit 2ee41a4), built
with `python3 build.py relay` against Involve 1.0.0 and copied from
`out/relay/relay.iscene` (sha256
`3ca59c2813f957deefb57f5e6c8dde77be93e8327fda118a2923662b1ff8cf28`). It
is a copy, not a link: Involve's tests never reach outside this folder.
The suite runs it itself (`involve run`) into a temporary root, so the
run is always this binary's. If the example changes, copy it again and
say so here.
