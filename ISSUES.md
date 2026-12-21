# Issues

Bug reports and feature requests go through GitHub Issues on this
repository. This page says what an issue holds so that it can be acted on
without a second round of questions. An issue asks for one thing: one
defect fixed, or one capability added.

## The title

One line, in Involve's terms, the way a CHANGELOG entry would put it: what
goes wrong, or what a maker can do afterwards.

```
The strings slide through a runner whose friction is zero
A coil spring element between two nodes, with preload
```

## A bug report

The body has three parts, in this order.

**What happens.** The command, its exit status and its message, the frame
or time, the quantity and its value. Quote the output exactly, in a code
block. A panic exits 70 and prints the version, the commit, the target,
the command line and the place; paste that message whole.

**What should happen.** A hand calculation, a physical argument, a sentence
of `docs/model.md`, or another run that disagrees. "It looked wrong" is a
lead and can be said as one; say so rather than presenting it as a finding.

**To reproduce.** The smallest scene that shows it and the exact command.
A small scene goes inline as a code block. A scene with meshes goes as one
file: `involve pack` makes it one. A scene from a private design is not
attached; the report says it exists and gives the smallest scene that shows
the same thing.

```markdown
## What happens

    $ involve run winch/scene.json
    stopped at t = 0.4278 s: the step does not converge at h = 1e-5 ... (exit 1)

The drum has turned 1511 deg at the stop; the cord's tension is 10.2 N.

## What should happen

The drum holds 3 kg on a 20 mm radius: 0.59 N m, inside the motor's
2 N m. The run should reach its end at 4.6 s.

## To reproduce

winch.iscene attached (involve pack winch -o winch.iscene), version
1.26.0 on Linux x86-64.
```

## A feature request

Say what a maker could do after the change that they cannot do now, and
how one would know the feature is right: the cases with known answers that
would prove it. A static equilibrium, a closed-form period or an energy
balance each make one. A scene that would use the feature, with the fields
it would need, helps more than a description.

```markdown
## What a maker could do

Model a heavy cord: a washing line or a long tow rope that sags under
its own weight between two posts.

## Known answers

A cord of weight w per metre hung between two points at one height, a
span L apart, at a horizontal tension H: its middle sags
(H/w)(cosh(wL/2H) - 1), the catenary.

## A scene that would use it

docs/examples/1-hang/scene.json with its Weight made a second fixed
hook, a span from the first at its height, and the cord given a mass
per metre beside its EA (a field cords[] does not have: a cord has no
mass today).
```

## Labels

The label says what kind of change the issue asks for, and the kind sets
the version that ships it. With more than one label the largest bump wins.

| Label | The next version is | For |
|---|---|---|
| `bug` (or none) | the next patch (`1.13.0` to `1.13.1`) | a defect, a message, a doc: behaviour already promised |
| `enhancement` | the next minor (`1.13.0` to `1.14.0`) | a new capability, element, output or option |
| `breaking` | the next major (`1.13.0` to `2.0.0`) | a scene written for the last release would read differently, or a flag or output changes meaning |
| `question` | no version | how to model something; the answer often becomes a section of `docs/mechanisms.md` |
| `does-not-converge` | the next patch, as `bug` gives; it sets no version by itself | a run stops with "the step does not converge" where it should finish |

`breaking` is rare: a scene written for the last release runs and means
the same, so most changes that look breaking are designed not to be.

## What happens next

An issue is read, and either taken as written, narrowed to what can be
shown, or answered with a question. A defect that is confirmed becomes a
test case first, one that fails on the release it was reported against;
the fix lands with it, and the release that carries it names the issue in
its CHANGELOG section. A capability enters the same way, through cases
with known answers. An issue stays open until its release ships.

## What an issue is not

- A question about how to model something. Ask it as an issue labelled
  `question`, with the scene; the answer often becomes a section of
  `docs/mechanisms.md`.
- A list of several things. One issue per defect or capability, so each
  can be closed by one change.
- A design. An issue says what and why; how is worked out in the change.
