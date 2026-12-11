# Issues

How a change to Involve is asked for, and what happens to the request. An
issue on this repository is the unit of work: one defect or one capability,
small enough to become one release. Issues labelled `ready` by a maintainer
are picked up by the release pipeline, built, and shipped as a version whose
number the issue's labels decide. This file is the whole contract; the
pipeline reads nothing else from an issue.

## Writing one

The title is one line in Involve's terms, the way a CHANGELOG entry would
put it: what goes wrong, or what a maker can do afterwards. Not a
diagnosis, not a plan.

```
The strings slide through a runner whose friction is zero
A coil spring element between two nodes, with preload
```

The body is the request in the maintainer's own words. It becomes the
goal's `## Why` and the planner reads it as the draft, so write what you
would tell a careful colleague: enough to plan from, nothing that needs a
conversation to be understood. For a defect, three parts:

- **What happens.** The command, its exit code and message, the frame or
  time, the quantity and its value. Quote output exactly, in a code block.
- **What should happen.** A hand calculation, a physical argument, a
  sentence of `docs/model.md`, or another run that disagrees. "It looked
  wrong" is a lead; say so rather than presenting it as a finding.
- **To reproduce.** The smallest scene that shows it, inline as a code
  block when it fits, with the exact command.

For a capability, say what a maker could do after it that they cannot do
now, and the cases with known answers that would prove it (the ladder in
CONTRIBUTING.md, "Adding a capability"): a static equilibrium, a closed-form
frequency, an energy balance. A capability without a case is planned with a
question back to the maintainer, which costs a round trip.

Attachments: a scene is a code block when it is small. A scene with meshes
or anything from a private design is not attached here; name it and hand it
to the maintainer out of band, and the issue says so.

## Labels

Labels carry everything the pipeline decides from. A maintainer sets the
first two kinds; the pipeline sets and clears the third.

**Kind, which sets the version.** One of these, before `ready`; the version
is fixed when the issue is picked up and does not change after.

| label | the next version is | for |
|---|---|---|
| `bug` (or none) | the next patch (`1.13.0` to `1.13.1`) | a defect, a message, a doc: behaviour already promised |
| `enhancement` | the next minor (`1.13.0` to `1.14.0`) | a new capability, element, output or option |
| `breaking` | the next major (`1.13.0` to `2.0.0`) | a scene written for the last release would read differently, or a CLI flag or output changes meaning |
| `does-not-converge` | the next patch, as `bug` gives: it sets no version by itself | a run stops with "the step does not converge" where it should finish: a named stop, not a crash |

`does-not-converge` is the maintainer's, set beside `bug`: it says which
kind of defect the issue is, and the version comes from the other kind
labels, so on its own (or with `bug`) the next version is the patch.

With more than one kind label the largest bump wins. `breaking` is rare on
purpose: a scene written for the last release runs and means the same
(CONTRIBUTING.md, ground rule 2), so most changes that look breaking are
designed not to be.

**Hand-off.** `ready` means: take it. Until it is set, an issue is notes;
the pipeline does not read it, however it is labelled otherwise. Set it
when the body is complete and the kind label is on.

**State, set by the pipeline.** You never need to add or remove these.

| label | meaning |
|---|---|
| `queued` | a goal exists for the issue and waits its turn, or stopped with a question for the maintainer |
| `building` | the goal is being built now |
| (closed) | released; the closing comment names the release |

## What happens after `ready`

Within a few minutes of the label the pipeline comments the goal's name on
the issue (`goal-v1.10.1`) and adds `queued`. The goal is planned into
rungs, each with a pass line a verifier checks independently. When the
build starts the label becomes `building`. Goals are built in series,
lowest version first, so a patch filed after a minor waits for it.

The build is the process CONTRIBUTING.md describes: cases first, the gate,
an independent verification of each rung, the documentation with the
change, the CHANGELOG section from the record, the tag. The tag is pushed,
CI builds the four binaries and publishes the release, and the next pass
closes the issue with a comment linking the release. From `ready` to a
release is hours for a patch and a day or more for a capability.

Some things stop the pipeline and wait for the maintainer, who is notified:
a plan with a question the body does not answer; a rung that fails its
verification three times; a result that contradicts the issue's expected
behaviour without a derivation that explains it; a change that would reach
outside what the issue names. The issue keeps `queued` while it waits.
Answers go in the maintainer's own notes, not on the issue; a comment on an
issue is read by people, not by the pipeline.

## Limits of the format, on purpose

- One issue is one release. Two issues filed the same evening are two
  releases. Grouping several issues into one version is not supported yet;
  file them as one issue with a numbered list when they must ship together.
- Only a maintainer's issues are picked up. An issue by anyone else is read
  by a maintainer, who files or labels it if it is to be built.
- The body is copied into the goal when the issue is picked up. An edit to
  the issue after that reaches nobody; tell the maintainer instead.
- The pipeline never reads comments. Discussion on an issue is for people.
