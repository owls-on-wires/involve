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

`winch.iscene`, `capstan.iscene`, `tackle.iscene` - three more
`involve-examples` mechanisms for rung N.3's cords drawn as rope
(`e2e/rope.spec.ts`): the winch's cord starts on a drum (its first
node), the tackle's two falls end on drums (their last nodes) after
wraps on moving blocks, and the capstan's cords take whole turns round
a wrap. Copied from `involve-examples` (commit 2ee41a4) `out/<name>/
<name>.iscene` as its `python3 build.py` last wrote them (2026-11-11),
sha256:

- `winch.iscene` `89dda251e26e137defd95b72b47ff12ace2d524d55b21ef15bdebe62c0387d17` (19 kB)
- `capstan.iscene` `c4935fc290293af96b21336cc3a22b01a524064e217a00b944cc76d8f993a8ec` (41 kB)
- `tackle.iscene` `00431188d14ef235368cce9213e61e28cdf615537fb0d3cead46d748f62bdb67` (136 kB)

Copies, not links, run by the suite itself as `relay.iscene` is. If an
example changes, copy it again and say so here.

`counterweight.iscene` - a mass and a counterweight on two slides over a
pulley, with stops at both ends of the car's travel (three stops: the
buffer under it, two at the top), for rung N.6's read-out and plot
(`e2e/features.spec.ts`): a stop's force and a slide's travel against the
run's own `tendon.npz` and `trajectory.npz`. Copied from
`involve-examples` (commit 2ee41a4) `out/counterweight/counterweight.iscene`
as its `python3 build.py` last wrote it (2026-11-12), sha256
`ed8fa275c2d69784733d8a4623dc0e07809603a51617154aaea3ba48362bae9e`
(40 kB). A copy, run by the suite itself as the others are.
