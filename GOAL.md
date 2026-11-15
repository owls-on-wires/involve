# Involve - GOAL: the patch after the solver batch, v1.5

**Status: started 2026-11-15 by the owner** (`/goal`: "this next goal is a
patch version. go ahead and work those items now."). This document is
the authority for Involve. v1.4 is done (tag `involve-v1.3.0` =
d9613959; its GOAL.md, with every ruling and record, is `GOAL-v1.4.md`,
in history: `git show 2a13c2fe:GOAL-v1.4.md`, as are `GOAL-v1.3.md` and
`GOAL-v1.2.md` named below; the owner deleted the three from the tree and
untracked this file on 2026-11-15, and `.gitignore` keeps GOAL.md and
NEXT-GOAL.md out from then on);
v1.3 is tag `involve-v1.2.1` (`GOAL-v1.3.md`), v1.2 tag `involve-v1.2.0`
(`GOAL-v1.2.md`), v1.1 tag `involve-v1.1.0`, v1 tag `involve-v1.0.0`.
This batch ends as tag `involve-v1.3.1`.

## Why

v1.4 fixed the six behaviours v1.3's pages had written down, and its
record left seven things standing: three behaviours of the solver, two
facts about the reference set and the Python comparison, two editorial.
None blocked the release; each is small enough for a patch, and the
owner's direction is to work them now rather than carry them into
another behaviour batch.

## The work: the seven

1. **The heavily damped catch is under-resolved at the default step.**
   A damped cord coming taut from slack: the Kelvin-Voigt law's pull
   jumps to c times the speed at the instant of contact, and the step
   ramps it in over the step the cord came taut in. Where m / c is a few
   steps the peak is 9 to 29 % low (three to fourteen steps), under half
   where it is a step or less (`docs/model.md` "Cords", the sixty hangs
   of `out/next/S.2/verify1/kv/`). S.2's verifier modelled the remedy:
   a step ending at the instant the segment comes taut (an event step),
   then the remainder, recovers 0.68 of the law's peak at a damping
   ratio of ten against 0.28 today, 0.99 at 0.84 against 0.95. Build it:
   when a slack segment's route length will cross its cord length
   within a step, the step ends at the crossing (located within the
   step; bounded: at most one split per segment per step, and no split
   shorter than the halving's floor), the remainder is stepped as the
   counted clock requires (S.1's rule: a frame's time is still `f /
   output_rate` to the bit, the frame's steps counted, a split step
   adding none to the count of frames). The S.2 sweeps still run whole;
   the catch calibration (`crates/tendon/tests/calibrations.rs`) keeps
   its peak within its band and gains a heavy-damping case whose peak
   is within the verifier's recovered share of the law's; the model
   page's bands are re-measured on the sixty hangs and rewritten. Where:
   `GOAL-v1.4.md` "S.2 verified" (fault 2 and its table), "S.3 built"
   (fault 2's docs), the S.4 record's last paragraph.
2. **A node between two stretched segments carrying nothing.** With both
   segments stretched and no tension to speak of (a damped cord relaxing
   faster than its damping lets it pull), cord runs over the node at the
   drag's pull alone, resolved at the tolerance over the drag: 7e-9 N at
   `T1/work`, and the energy balance's `node` term, defined as energy
   lost to friction, reading -2.7e-6 J on trial 3's counterweight catch
   with mu 0 (`out/next/S.4/trial3/report.md`, finding 2). A loss
   cannot be negative. Find why the term goes negative (the booking's
   sign where the slide and the tension difference disagree within the
   tolerance, or the drag's own work left out), make `node` what the
   page says it is (nonnegative, and the drag's work either inside it or
   named as its own small term, the page saying which), and say whether
   the slide at zero tension itself should be resolved tighter (the
   `T1/work` 7e-9 N) or left as the drag's: a decision with its
   measurement. Where: `docs/model.md` "Friction at a node" and "The
   energy balance"; `crates/tendon/src/solver.rs` `energy`.
3. **`run_out_pass` as a fixed share, 0.05.** S.1's run-out event fires
   when a segment's end has gone past its node by that share (of what:
   read the code and say). At 0.02 the drum wind-in returned to S.1's
   symptom; at 0.1 three more pairs of the 80-scene sweep ran out; S.2's
   verifier called 0.05 defensible. Decide whether the threshold should
   stay a constant, scale with the span, or be set per route: measure
   each on the S.1 and S.2 sweeps (`out/next/S.1/`, `out/next/S.2/`) and
   the docs examples, with the decision rule written first (keep the
   definition that stops no true run-out later and fires on no sweep
   that ran whole under 0.05). The ruling and its table go in the
   record; the limits page follows (`involve limits --json`).
4. **`reference/V/runs/faults/scene.json` keeps the old fold end**, the
   fold cord's end on Back driven straight through its via, which the
   binary since S.2 stops at 0.051 s with `route_run_out`. Its outputs
   are the frozen files (`tests/reference_manifest.json`) and its 19
   frozen viewer responses (`reference/V/api/faults.*`,
   `every_v_response`), not re-run, so nothing has moved. Change the
   scene as `T1/faults`' was in S.2 (the end moved 30 mm aside; the
   S.2 record says how), run it with the fixed binary for its four
   output files, freeze its viewer responses again from Involve's own
   server (a tool under `tools/`, since the Python freeze tool is
   outmoded and Involve does not refer to it), update the manifest's
   sizes, digests and provenance, and check the e2e fixture
   `ui/e2e/fixtures/faults.iscene` and the examples' faults scene are
   not the old form. Where: `GOAL-v1.4.md` "S.2 verified" (minor fault
   3), "S.3 built" (the open list).
5. **Involve and the Python reference differ by design** at a damped
   segment coming taut from slack (Python stops there) and at a node
   between two stretched segments carrying nothing (item 2's case).
   Level 5 cannot show either (its cables have no damping). The
   divergence is in v1.4's record only; it belongs where the comparison
   lives: `crates/involve/tests/level_5.rs`'s header, `docs/model.md`
   where it names the Python reference, and the CHANGELOG's 1.3.0
   section if it does not already say so (it does, in part: check).
   After item 1 the first divergence grows (Python has no event step):
   say so in the same places.
6. **The stick-slip sweeps are chaotic to a 1e-13 s shift** (S.1's
   record: the mid-run 0.0136 rad against a 4.6e-3 rad response to the
   perturbation, re-converging by the last frame). A future golden move
   there must be read as the mechanism's, not the solver's. Record it
   where a golden move is judged: `CONTRIBUTING.md`'s checklist on
   moving a golden byte, `tests/golden_digests.json`'s neighbour
   documentation (`crates/involve/tests/golden.rs`'s header), and the
   model page's "The step" where it says what a step's rounding does.
7. **26 against 25.8 degrees.** `docs/scene-format.md` says a `ref`
   falls back to y for an axis "within 26 deg of x"; `docs/model.md`
   says 25.8. Both transcribe acos(0.9). Derive the figure in one place
   (the constant 0.9 is the rule; the angle is printed from it to one
   decimal, 25.8, wherever a page or a message states it:
   `crates/scene/src/format.rs`'s two strings, `guides.rs`'s comment,
   the model page), regenerate the pages.

## Ground rules

v1's ten, v1.1's five, v1.2's seven, v1.3's six and v1.4's five hold
(`GOAL-v1.2.md`, `GOAL-v1.3.md`, `GOAL-v1.4.md`; v1.4's rule 1, a
golden byte moves at the main session's discretion with the files
regenerated and the old digests kept in the record; rule 4, the scene
format may change with every scene migrated; rule 5, a calibration may
be corrected as its own commit with its derivation), with what a patch
adds:

1. **No scene field changes.** Item 1 is internal to the step; a scene
   written for 1.3.0 runs under 1.3.1 and means the same. A fix that
   needs a field stops and asks.
2. **The protocol holds and the frozen responses hold**, item 4's 19
   faults responses excepted: those are regenerated by Involve's own
   server, their digests replaced in the same commit, the old kept in
   the record. No other response moves.
3. **The reference set's provenance is written as it happens**: every
   regeneration adds a `bookkeeping` line to the manifest naming the
   rung, the rule and the files.
4. **Measure before ruling.** Items 2 and 3 end in a decision; the
   decision rule is written in the builder's record before the
   measurement runs, and the record carries the table that decided it.

Process as v1.4's: an Opus builder and an independent Opus verifier a
rung, three attempts, ntfy to the owner, the gate v1.3's
(`out/next/D.6/gate.sh`, `gate_b.sh`), scratch under `out/next/<rung>/`.

## Ladder

| Rung | Delivers | Pass |
|---|---|---|
| **P.1** | Item 1, the event step at the instant a segment comes taut | The sixty hangs' peaks within the verifier's recovered shares or better (0.68 at ratio 10, 0.99 at 0.84, the bands in between from `out/next/S.2/verify1/report.md`'s table), the model page's bands re-measured; every S.2 sweep runs whole (64 + 16 run-outs of 80, 32 of 32, 420 of 420, 216, 32, 16 + 16) and S.3's 300 stress cords at 1e-5; the frame times unchanged to the bit; the split bounded and its bound in `involve limits --json`; the catch calibration green with its heavy-damping case; the goldens regenerated under v1.4's rule 1 with the record saying what moved and by how much; the verifier's own model of the split agreeing with the binary |
| **P.2** | Items 2, 3, 4 | `node` nonnegative on every golden run, every docs example and the sixty hangs, the page saying what it books; the zero-tension slide ruled with its measurement; `run_out_pass` ruled by the written decision rule with its table over the sweeps; the V faults scene changed, its four outputs and 19 responses regenerated by Involve, the manifest and provenance updated, `every_v_response` and the reference-set test green; the e2e faults fixture checked |
| **P.3** | Items 5, 6, 7; the closing check | The divergence and the chaos recorded where named; 25.8 derived; the CHANGELOG's 1.3.1 section; version 1.3.1 (the shipped examples packed by it, the pages regenerated); the gate green; the trial's three mechanisms re-run on the binary with their numbers compared with trial 3's (the counterweight's catch peak expected to move with item 1; the record says by how much); the tag `involve-v1.3.1`; the release built twice from the tag byte-identical; the golden test on the asset |

## Stop conditions

- **Done** when P.1-P.3 have passed with their record entries and the
  tag is set.
- **Stop and ask**: a fix that needs a scene field (rule 1); a rung
  that cannot meet its pass line after three attempts reports to the
  owner as always.

## Design record

Newest last.

### 2026-11-15 - drafted from v1.4's open items

The seven items are v1.4's S.4 record's last paragraph and trial 3's
findings 2 and 7, each traced to where v1.4 found it. The ladder puts
the one real solver change first (item 1, which moves golden bytes and
re-measures the model page), the two rulings and the reference
regeneration second, and the words with the release third. Items 5-7
are editorial and sit with the closing check so they are written once
the behaviours are final (item 5's text depends on item 1).

What a patch means here: a scene written for 1.3.0 runs under 1.3.1
and means the same (rule 1), and the viewer's protocol and frozen
responses hold except where item 4 regenerates a run whose scene was
wrong (rule 2). Golden bytes move under v1.4's rule 1 because item 1
changes what the solver computes at a damped catch; the record will say
by how much, as S.1's and S.2's did.
