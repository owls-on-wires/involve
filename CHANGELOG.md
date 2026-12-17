# Changelog

Involve's versions, newest first. Involve began as a Python research engine
in the `involve-py` folder of its author's workspace (rigid bodies, cords as
particles on a GPU solver, then the tendon mode); phase R ported the tendon
mode to this one Rust binary, v1 made the binary a program of its own, and
from 1.4.0 it is its own reference: its answers are held to derivations
and to its own earlier output, and every file a test compares bytes
against was written by Involve except the frozen fixtures 1.4.0 kept on
purpose, from which nothing new is ever recorded (the scene, geom and
check oracles under `reference/oracles/`, and 131 of the 150 frozen viewer
responses, the Python server's; the other 19 are Involve's).

A batch's design record (what was decided and why, the rulings, the
numbers, what moved) is in one of two places, and the table below
names it for each batch:

- **The Python engine and v1 to v1.4 (releases 1.0.0 to 1.3.0)**: the
  "Design record" section of the batch's GOAL file, in history at the
  commit the table names; the batch's section here is its summary.
- **Phase R (0.2.0), the patch 1.3.1 and every batch from 1.4.0 on**:
  the batch's section here. Their GOAL files in history are plans
  whose record section is empty (phase R) or holds only the drafting
  (1.3.1), and from 1.4.0 the plan is not part of the repository.

Where a comment or a page says "the record", "the design record" or
"V.7's record", it means the place the table gives for that rung's
batch. A comment that cites a batch of the second kind says in words
what it cites, or names the line of the section that holds it.

A comment in the code cites the rung that introduced its line (`rung
V.7, 1.0.0`, `S.2`). The rung's letter names its batch, and a batch's
version name (v1.3, say) is not always its release (1.2.1):

| Rungs | Batch | Release | Its design record |
|---|---|---|---|
| T.1, T.2, 5.2, ... | the Python engine | - | `git show 21b1c453^:INVOLVE-GOAL.md`, "Design record" |
| R | phase R, the port to Rust | 0.2.0 | the 0.2.0 section (its plan: `git show 21b1c453^:RUST-GOAL.md`) |
| V | v1 | 1.0.0 | `git show involve-v1.0.0:GOAL.md`, "Design record" |
| N | v1.1, the viewer batch | 1.1.0 | `git show involve-v1.1.0:GOAL.md`, "Design record" |
| M | v1.2, the viewer as a workbench | 1.2.0 | `git show 2a13c2fe:GOAL-v1.2.md`, "Design record" |
| D | v1.3, the documentation | 1.2.1 | `git show 2a13c2fe:GOAL-v1.3.md`, "Design record" |
| S | v1.4, the solver's standing faults | 1.3.0 | `git show 2a13c2fe:GOAL-v1.4.md`, "Design record" |
| P | v1.5, the patch after the solver batch | 1.3.1 | the 1.3.1 section (its plan as drafted: `git show 2a13c2fe:GOAL.md`) |
| C | the clean-up before the ladders (cited as `goal-v1.4.0`) | 1.4.0 | the 1.4.0 section |
| A | the public repository standing alone | 1.4.1 | the 1.4.1 section |
| B | the run file, the cable and the camera | 1.5.0 | the 1.5.0 section |
| E | the spring | 1.6.0 | the 1.6.0 section |
| F | springs in the viewer | 1.7.0 | the 1.7.0 section |
| G | a cascade's handover to friction (issue 0001) | 1.7.1 | the 1.7.1 section |
| H | the handover's crawl (issue 0001) | 1.7.2 | the 1.7.2 section |
| L | what is seen is what is picked | 1.8.0 | the 1.8.0 section |
| J | the twisted segment | 1.9.0 | the 1.9.0 section |
| K | the runner | 1.10.0 | the 1.10.0 section |
| Q | the mechanisms a maker prints | 1.11.0 | the 1.11.0 section |
| U | the coupling | 1.12.0 | the 1.12.0 section |
| W | the closed loop | 1.13.0 | the 1.13.0 section |
| X | the screw and the joint spring | 1.14.0 | the 1.14.0 section |
| Y | contact | 1.15.0 | the 1.15.0 section |
| Z | laws between joints | 1.16.0 | the 1.16.0 section |
| AA | joint reactions | 1.17.0 | the 1.17.0 section |
| AB | the belt | 1.18.0 | the 1.18.0 section |
| AC | joints of more than one coordinate | 1.19.0 | the 1.19.0 section |
| AD | force laws | 1.20.0 | the 1.20.0 section |
| AE | a strike held, a plot whole, the weekly run | 1.21.0 | the 1.21.0 section |
| AF | the outputs held to hand predictions | 1.21.1 | the 1.21.1 section |
| AG | one file out of every run | 1.22.0 | the 1.22.0 section |
| AH | the parts drawn | 1.23.0 | the 1.23.0 section |
| AJ | fixes after the viewer batch | 1.23.1 | the 1.23.1 section |
| AI | a run that finishes, and says what it gave up | 1.24.0 | the 1.24.0 section |
| AK | guides from the mesh | 1.25.0 | the 1.25.0 section |
| AL | what a scene costs, measured and bounded | 1.26.0 | the 1.26.0 section |

Where a comment once named a probe or a log under a working folder (a
rung's scratch, never committed), the result it quotes is the record;
the script is not kept.

## 1.26.0 - what a scene costs, measured and bounded (tag `involve-v1.26.0`, 2026-12-16)

The performance batch (rungs AL.1-AL.14, AL.8b among them; AL.10, the
writers' buffering, dropped under rule R1 before it ran). In a maker's
words: **a scene that runs here runs on a stranger's machine, and one
that would not is refused by name before it starts.** The owner's
assessment of 2026-12-03 was that Involve is ahead of most open-source
tools and not finished for strangers' machines: three budgets guarded
three scenes against regression, nothing measured how the cost grows with
a scene's size, issue 0001's halvings had no named cause, several large
meshes could exhaust a small machine, and no test showed what the binary
does when memory, disk or the process is taken from it. Every number this
batch decides by is an instruction, allocation or byte count, so that it
holds on the contended host and on the runner alike; wall time is
`tests/runtimes.csv`'s and asserted nowhere (the owner, 2026-12-12).

New: the budgets' heap and allocation kinds and three class scenes; the
scale ladder (`involve-testkit`'s `scalegen`) and its stress test; the
`involve limits` section `scale` and the keys `mesh.memory_most`,
`mesh.facet_bytes`, `mesh.facet_bytes_checks`, `mesh.facet_address_checks`,
`mesh.facet_address_run`, `run.address_floor`, `start.guide_samples_most`
and `start.guide_sample_address`; the refusals of a scene whose meshes
pass the cap and of a run whose reckoned address space passes `ulimit -v`
(exit 2); the fuzz target `limits`; the resource drills
(`crates/involve/tests/resources.rs`). One named golden move, AL.6's (45
of 232 digest entries, 14 L5 runs; its print below). No scene field (the
format stays at version 18), no viewer endpoint or parameter, no event.

The batch's budget scenes, 1.25.0 (AL.1's baseline, `tools/profile.sh` on
the binary of 9271dbf5) and 1.26.0 (the same command at the close, the
release binary of 2d14be49), in instructions under callgrind:

| budget run | instructions 1.25.0 | 1.26.0 | change | allocations 1.25.0 | 1.26.0 | change | peak heap (B) 1.26.0 |
|---|---|---|---|---|---|---|---|
| r4_stroke (`--no-check --no-pack`) | 6,297,457,919 | 5,187,675,187 | -17.62 % | 5,046,391 | 1,669,942 | -66.91 % | 34,953,851 (-255) |
| r4_stroke_checked (`--no-pack`) | 6,464,461,769 | 5,350,021,717 | -17.24 % | 5,090,950 | 1,703,889 | -66.53 % | 34,953,841 (-255) |
| mk2_cycle (to 2.6 s, `--no-check --no-pack`) | 21,359,005,796 | 19,747,432,502 | -7.55 % | 9,871,251 | 2,751,784 | -72.12 % | 137,385,991 (+73) |
| contact (the mixed-mu case) | 23,002,478,844 | 22,596,803,863 | -1.76 % | 41,350,224 | 39,387,199 | -4.75 % | 974,634 (+0) |
| mesh_heavy (the L5 cycle to 0.1 s, `--no-pack`) | 2,597,263,749 | 2,370,398,340 | -8.73 % | 690,232 | 250,166 | -63.76 % | 100,250,031 (+384) |
| cord_chain (`--no-pack`) | 6,645,139,778 | 5,527,676,903 | -16.82 % | 8,464,567 | 4,463,452 | -47.27 % | 1,228,906 (+0) |

The 1.25.0 counts are AL.1's (r4's two and mk2's) and AL.2's (the three
class scenes, staged on 1.25.0's source); mk2's cycle carries AL.6's
+6.06 % inside its -7.55 %. Steps, halvings, Newton iterations and
least-norm directions at the close, from the same rows: r4's stroke 2425
steps, 7369 Newton; mk2's cycle 2611 steps, 11 halved, 8039 Newton, 244
least-norm directions; the contact case 25000 steps, 55065 Newton, 33
least-norm directions. Wall time is `tests/runtimes.csv`'s AL.14 rows.

### The baseline, and the rules that decide the batch (item 0; rung AL.1)

Every number that decides is a count (rule R0): callgrind's instructions,
DHAT's peak heap (t-gmax) and blocks, and the run's own steps, halvings,
Newton iterations and least-norm directions; wall time decides nothing.
`tools/profile.sh` prints such a row a scene and `tools/profile_stages.py`
splits it by stage, the allocator and mem* as a cross-cut (23bf5bcc,
404569ce, f7ee4583, 3081d1b5, c57f4cb6; a binary without line tables
refused by name, exit 65, d9be3c4c). The binary is 1.25.0's (9271dbf5);
the profiling build counts within 0.0012 % of it on r4's stroke. The
record's table holds 163 rows (the budget runs, every example and ladder
case, the exhibits, 25 triage scenes); the budget runs and the named
exhibits:

| scene (flags) | instructions | peak heap (B) | blocks |
|---|---|---|---|
| r4_stroke (`--no-check --no-pack`) | 6,297,457,919 | 34,954,106 | 5,046,391 |
| r4_stroke (`--no-pack`) | 6,464,461,769 | 34,954,096 | 5,090,950 |
| mk2's cycle to 2.6 s (`--no-check --no-pack`) | 21,359,005,796 | 137,385,918 | 9,871,251 |
| `involve guides --json` on mk2's B | 49,330,974,670 | 1,215,773,353 | 9,986,595 |
| the coplanar patch's mixed-mu case | 23,007,459,582 | 975,169 | 41,357,698 |
| the triage's 0027 scene | 44,200,533,631 | 102,917,916 | 28,857,404 |
| issue 0001's minimal scene (callgrind only) | 1,134,585,902,766 | - | - |

By stage:

| stage | r4's stroke | mk2's cycle | exhibits |
|---|---|---|---|
| Newton solve | 71.37 % | 53.86 % | |
| allocator (cross-cut) | 26.41 % | 14.66 % | mixed-mu 43.07 % |
| LU | 10.45 % | 9.76 % | |
| writers (the npz deflate) | 8.78 % (7.80 %) | 18.26 % (16.88 %) | |
| mesh query (per step) | 5.92 % (1.98 %) | 11.92 % (7.74 %) | |
| monitors | 0.74 % | 1.70 % | |
| pack | 0 % (`--no-pack`) | 0 % (`--no-pack`) | issue 0001 0.31 % |
| least-norm/SVD | 0 % | 2.97 % | 0027 26.02 %, issue 0001 11.65 % |

The rules, written before the verdicts: R1 keeps a candidate whose stage
is at least 5 % of a budget run or 20 % of a named exhibit (0027's scene,
issue 0001's minimal, mixed-mu), and names one needing reordered
arithmetic a golden question; R2 keeps an optimization whose count falls
by half its R1 share or 1 % of the run, whichever is smaller, with no
budget run up over 0.03 % and `regen-golden --dry-run` at 0; R3 lands the
one golden move only at -10 % on both 0027's scene and issue 0001's
minimal; R4 lets the profiling build stand for the release binary within
0.03 %; R5 asks two runs within 0.03 % (r4's stroke: 2,298 apart); R6
fits the scale ladder to N^b and keeps the largest size under 4 GB; R7
keeps a refusal whose arithmetic predicts both drill limits.

R1 as written dropped the pack's raw copy, 0 % of the budget runs, which
run `--no-pack`. The owner amended it: "A candidate is measured in the
configuration its own rung names, on the path a user takes", so the
pack's 10.42 % of `involve run r4_stroke.iscene` is AL.7's share
(bcd842a4). The writers' buffering (AL.10) is dropped under R1: the
writers' cost is their deflate, which a buffer does not touch (AL.8b
measured it).

| dropped candidate | r4's stroke | mk2's cycle | 0027's scene |
|---|---|---|---|
| the writers' buffering (their allocator and mem*) | 0.27 % (deflate 7.80 %) | 0.16 % (deflate 16.88 %) | 0.06 % |

### The budgets: three classes, memory, the startup as a count (item 0; rung AL.2)

`tests/budgets.toml` gains a scene for each missing class (31039492):
`contact`, the mixed-mu case, 23,002,478,844 instructions; `mesh_heavy`,
the L5 cycle to 0.1 s with the start checks on (nine meshes, 11.8 MB of
STL), 2,597,263,749; `cord_chain`, the new `budget_cord_chain`
(338e3a99), sixteen pendulums linked in series by 15 cords,
6,645,139,778. Seven `[heap.*]` (DHAT t-gmax) and seven `[allocations.*]`
(DHAT blocks) sections, two staged runs equal to the unit:

| name | heap (B) | allocations |
|---|---|---|
| r4_stroke | 34,953,315 | 5,046,402 |
| mk2_cycle | 137,385,151 | 9,871,343 |
| r4_stroke_checked | 34,953,305 | 5,090,961 |
| contact | 974,634 | 41,350,224 |
| mesh_heavy | 100,249,647 | 690,232 |
| cord_chain | 1,228,906 | 8,464,567 |
| guides_largest | 1,215,773,341 | 9,986,595 |

The startup is a count (Q1 (a)): callgrind's instructions from `involve
serve`'s start to the last byte of the first IVF1 chunk, 295,409,180, and
the bytes read by then, 3,605,883; the 0.2 s it held is a row of
`tests/runtimes.csv` (910608c7). Every process runs from a fixed stage
(a09a4bd1): `env -i`, `/tmp/ib<ten digits>` holding the binary, relative
paths. The environment had moved r4's stroke 1,731,223 instructions
(0.023 %) between two shells; staged, two shells and two stage names
agree within 1,544.

The re-base (the owner's ruling on AL.1's record): the three run budgets
take AL.1's counts, `previous_baseline` d4a8b488's:

| budget | old baseline | new baseline | ratio |
|---|---|---|---|
| r4_stroke | 6,057,396,125 | 6,297,457,919 | 1.0396 |
| mk2_cycle | 20,465,705,932 | 21,359,005,796 | 1.0436 |
| r4_stroke_checked | 6,222,390,788 | 6,464,461,769 | 1.0389 |

The drift came in 1.5.0 to 1.25.0, each step a named change inside the
margin: 1.14.0's X.4 (mk2_cycle +2.80 %), 1.25.0's AK.4 (+4.33 % and
+3.95 %), and 1.24.0's row scales and regularized friction fallback among
the changes between. It is accepted by name, so the batch's
optimizations have the whole 5 %.

### The scale ladder (item 1; rung AL.3)

`scalegen` writes four families from a size N (b1f59f0a): a chain of N
pendulums linked by N-1 cords (Q5 (a); at 16 it is `budget_cord_chain`),
N cords over one drum, N contacts on one face, and a mesh of N facets
under one guide. `tests/scale.rs` reads and checks each at four sizes and
holds which bound each meets first (628cfe2c). `tests/scale/points.csv`
fitted to `a N^b` (residual in brackets):

| family | sizes N | instructions a step: b | peak heap: b |
|---|---|---|---|
| chain | 64 to 512 | 2.28 (0.085) | 1.52 (0.057) |
| drum | 16 to 128 | 2.73 (0.071) | 1.39 (0.117) |
| contacts | 32 to 256 | 2.17 (0.071) | 0.42 (0.245) |
| mesh (facets) | 4096 to 262144 | 0.02 (0.014) | 0.89 (0.195) |

Near the cap the heap grows as N^1.97 (chain, drum), N^1.99 (contacts)
and N^0.95 (mesh): dense n x n storage where the model is linear. The
largest sizes under 4e9 B of t-gmax, measured (b5f14382,
`tests/scale/at4gb.csv`; one step, 2 frames): chain 5632
(3,653,946,308 B), drum 2496 (3,955,601,608), contacts 2752
(3,984,086,561), mesh 2,621,440 facets (3,880,790,504). Past DHAT's reach
an `LD_PRELOAD` counter equal to DHAT to the byte on seven runs counts
the heap. A frame adds 331 B a body (chain 64) and 276 B (chain 256).

### The stress test (item 1; rung AL.4)

`cargo test --release -p involve --features budgets --test scale` runs
each family one step at its largest size (7d8a4646); a size within 3 % of
the cap takes the next measured size down: chain 5632, drum 2432,
contacts 2688, mesh 2,490,368 facets. Both counts are native: the
instructions the CPU retired (`perf_event_open`, 0.954 to 0.995 of
callgrind's), the heap by a counter equal to DHAT's t-gmax to the byte.
The baselines name their CPU and the test refuses by name on another
(769cbb64):

| family | N | instructions (CPU) | peak heap (B) |
|---|---|---|---|
| chain | 5632 | 2,211,273,062,158 | 3,653,946,308 |
| drum | 2432 | 9,771,890,883,628 | 3,757,294,344 |
| contacts | 2688 | 274,773,613,572 | 3,801,746,623 |
| mesh | 2,490,368 | 14,830,467,692,641 | 3,697,158,632 |

The frames take 0.105 % of the peak or less (`frame_heap`, 339 B a body a
frame). `involve limits` gains a `scale` section, each family's size,
heap and exponents held to the measurements (588eb052, 744ef32c). The
gate runs it as its `stress` step from AL.8 on (1694 s at AL.4).

### Issue 0001's halvings traced (item 2; rung AL.5)

On 1.25.0 with `INVOLVE_TELEMETRY`, issue 0001's minimal scene takes
45,893 steps, 413 halved, 16,168 least-norm directions, 284 rescued, 743
stall events, 68.0 s (76adddd2), in 39 episodes from 2.7329 to 3.50055 s;
the capstan via's node is the stalled row in 203 of the 413. Class A (159
halvings, 200 rescues) is AL.6's defect; class B (254, 84) is G.2's slack
corner, and the rescue at depth 0 solves all 225 clock steps that failed
at h, so the halvings come from the first solve's method. None of the
16,168 least-norm directions is the cascade's. 1.7.1's 806 s cascade
(23,312 stall events) is recorded as gone (Q6 (a)). The ladder case
`capstan_short_span` (da295bd4) holds class A alone and was red at 493
halvings against a derived 0.

### The halving cascade's cause, and the batch's one named golden move (item 2; rung AL.6)

Rung AL.5 traced the 413 halvings and 284 rescues of issue 0001's minimal
scene on 1.25.0 to a defect (its class A): a node whose row is the
capstan law reads the next span's tension times `e^(mu theta)`, so a
capstan of seven turns (e 95) into a 0.14 mm span resolves to 95 times
the span's own `EA / L0 ulp(s)`, 4.45e-7 N, 44.5 times `newton_tol`, with
no h in it; `Solver::coarse_segment` measured the span without e and let
no such step stand at its floor, and the floor's test held every row to
its own float floor where the rescue's `floor_filter` lets a row under
`newton_tol` stand. AL.6 (5f077370) weighs the coarse segment by the
largest capstan factor of its two nodes and, where a segment is coarse,
accepts a stalled Newton whose every row is at its float floor or under
`newton_tol` (`Solver::floor_accept`, asked only after the stall, AI.11b's
lesson). The ladder case `capstan_short_span`, red at AL.5 (493 halvings),
halves none. Issue 0001's minimal scene, before and after on one host:
413 -> 317 halved, 284 -> 65 rescued, 16,168 -> 15,074 least-norm
directions, 743 -> 542 stall events, 74.5 -> 53.1 s; what is left is
AL.5's class B, the slack corner, whose cure is the first solve's method.
The named golden move, the owner's delegate's word of 2026-12-16
(4379dad7; ed897f57 is 5f077370's product source):

```
regen-golden: rung AL.6, binary .../target/release/involve (ed897f57be80), 58 golden runs in 18.8 s, 8 smoke runs in 0.8 s
cause: the coarse segment weighs a span by its nodes capstan factor, and a stalled step a coarse segment allows stands where every row is at its float floor or under newton_tol (issue 0001s class A halvings)
before: out/golden/185eeeae4007/golden (232 of 232 files are the digests file's, binary_commit 313fde596183; 0 differ); a file moved below when it moved with the scene's path masked

the golden set (q and tension: tendon.npz's largest |after - before|, m or rad and N)
  L5/cycle                     summary,tendon,trajectory q   2.38e-4  tension   5.92e-3  steps 4541, halved 11, Newton 14205 -> 14043
  L5/cycle_down                summary,tendon,trajectory q   5.21e-4  tension   3.71e-2  steps 4539 -> 4538, halved 9 -> 8, Newton 13820 -> 13741
  L5/cycle_horizontal          summary,tendon,trajectory q   2.56e-4  tension   5.98e-3  steps 4540 -> 4539, halved 10 -> 9, Newton 14206 -> 14080
  L5/cycles3                   summary,tendon,trajectory q   2.61e-3  tension   2.11e-1  steps 16280, halved 29, Newton 47798 -> 47486
  L5/push                      summary,tendon,trajectory q   2.38e-4  tension   5.92e-3  steps 3464, halved 6, Newton 9418 -> 9588
  L5/push_lock_shim            summary,tendon,trajectory q   2.38e-4  tension   5.92e-3  steps 3465 -> 3463, halved 7 -> 5, Newton 9523 -> 9518
  L5/sweep_mu0.05              summary,tendon,trajectory q   2.38e-4  tension   5.92e-3  steps 10856, halved 11, Newton 23811 -> 22219
  L5/sweep_mu0.07              summary,tendon,trajectory q   4.64e-3  tension   5.32e-2  steps 10857, halved 12, Newton 30123 -> 29935
  L5/sweep_mu0.08              summary,tendon,trajectory q   3.27e-4  tension   5.52e-3  steps 10852 -> 10851, halved 7 -> 6, Newton 13599 -> 17425
  L5/sweep_mu0.09              summary,tendon,trajectory q   1.52e-4  tension   4.00e-3  steps 10852 -> 10851, halved 7 -> 6, Newton 16086 -> 14512
  L5/sweep_mu0.1               summary,tendon,trajectory q   1.50e-4  tension   4.13e-3  steps 10853 -> 10852, halved 8 -> 7, Newton 12421 -> 13541
  L5/sweep_mu0.12              events,summary,tendon,trajectory q   1.43e-4  tension   4.21e-3  steps 10854 -> 10852, halved 9 -> 7, Newton 14673 -> 14438
  L5/sweep_mu0.14              events,summary,tendon,trajectory q   1.39e-4  tension   5.50e-3  steps 10854 -> 10853, halved 9 -> 8, Newton 18381 -> 14458
  L5/sweep_mu0.15              events,summary,tendon,trajectory q   1.38e-4  tension   2.12e-2  steps 10855, halved 10, Newton 15754 -> 14780
  moved against the previous outputs: 45 of 232 files, 14 of 58 runs; steps 329606 -> 329596, halvings 172 -> 162, Newton iterations 662319 -> 658265
  the digests file's entries that change: 45 of 232 (old binary_commit 313fde596183, new ed897f57be80)

the smoke subset (tests/smoke/, against its committed files)
  moved: 0 of 32 files
```

Each of the 14 runs takes one step (two in `L5/cycles3`) at its float
floor that 1.25.0 halved (`at float64's floor` 0 -> 1), and goes on from
that state; the stick-slip sweeps read as the mechanism's (CONTRIBUTING,
"Output bytes"). The examples' runs of `capstan_short_span`,
`handover_corner` and `chain_catch` moved with it (ed897f57). The budget
`mk2_cycle` is re-based by name (`tests/budgets.toml`, 2026-12-16):
21,359,005,796 -> 22,652,470,980 instructions (+6.06 %), the cycle to
2.6 s taking 244 least-norm directions after the floor's step where it
took 79; every other budget within its margin.

### The .isim pack copies an .iscene's deflated members raw (item 3; rung AL.7)

`involve run X.iscene` with the pack on inflated every scene member out of
the container and deflated it again into `X.isim`. By the owner's
amendment to R1, a candidate is measured on the path a user takes (the
budget runs are `--no-pack` and cannot see the pack): "the pack's 10.42 %
of `involve run r4_stroke.iscene` (AL.1's supplementary profile) is AL.7's
share". AL.7 (bcd842a4) sends each scene member as a copy:
`Container::copy_raw` reads the member's 30-byte local header and its
directory entry and calls the zip crate's `raw_copy_file` only where both
equal `own_header(name)`, the header Involve's own writer gives that
member (derived from `deflated()`, nothing transcribed), its flags' level
bits 1 and 2 among the fields compared (Q8 (b)). Any other member is read,
its CRC checked, and deflated anew. Each of the eight `examples/*.iscene`
packs the bytes the deflating writer gives; a one-byte damage sweep of a
packed T1/stop (1,605 bytes) refuses by name or copies, never a panic.
AL.8 added a test only a raw copy passes (6f5f7b47); AL.13 made
`docs/outputs.md`'s packed-file sentence true to the copy (be7b9869).
Callgrind (`tools/profile.sh --no-dhat`), the binaries of d92a62ee and
bcd842a4:

| `involve run examples/drum.iscene` | before | after | change |
|---|---|---|---|
| pack on | 464,850,275 | 419,813,966 | -9.69 % |
| `--no-pack` | 416,926,673 | 416,926,191 | -482 (the stage's spread) |
| the pack's share | 47,923,602 (10.31 %) | 2,887,775 (0.69 %) | -94 % |

No budget run (all `--no-pack`) moved by more than 9,615 instructions.
Wall time (3f23e444): 0.116 -> 0.103 s.

### The Newton loop's storage reused across steps (item 3; rung AL.8)

The bottleneck was the allocator: 26.41 % of r4_stroke's instructions at
AL.1, about 400 blocks an evaluation, nearly all a cable's Vecs freed with
the evaluation and allocated again at the next. AL.8's `Store` takes an
evaluation where it is dropped (an iterate, a replaced trial, the last
committed step) and refills the next one's routes, segments and work rows
from it in exactly the room they had, released when the run's steps end
(51a653b1, 05ca90de, c5b82aab, 50ddc33a). Storage only: every value
written as before in the same order
(`a_run_is_the_same_with_its_store_emptied_at_every_step`). There is no
sparse pattern to reuse (the Jacobian is dense, `linalg.rs`' module doc),
and the LU workspace is not kept (another n x n on the peak, the copy of J
still paid). The budget scenes, 3f23e444 and 50ddc33a:

| budget | instructions before | after | change | blocks before | after | peak heap |
|---|---|---|---|---|---|---|
| r4_stroke | 6,299,258,316 | 5,257,998,023 | -16.53 % | 5,046,402 | 1,842,296 | +176 B |
| mk2_cycle (2.6 s) | 22,652,472,342 | 20,998,910,001 | -7.30 % | 9,862,263 | 4,709,926 | +240 B |
| r4_stroke_checked | 6,462,100,720 | 5,422,989,778 | -16.08 % | 5,090,961 | 1,886,855 | +176 B |
| contact | 23,002,480,260 | 22,597,051,332 | -1.76 % | 41,350,224 | 39,390,204 | 0 |
| mesh_heavy (0.1 s) | 2,569,447,773 | 2,480,426,508 | -3.46 % | 678,882 | 399,020 | 0 |
| cord_chain | 6,645,140,998 | 5,538,335,014 | -16.66 % | 8,464,567 | 4,463,445 | 0 |

Steps, halvings, Newton and least-norm counts unchanged; both exhibits'
npz files byte-identical. Re-based by name (eb291dbb, aa82489a;
`tests/budgets.toml`, 2026-12-16, rung AL.8) to 50ddc33a's counts: the
instructions of r4_stroke, mk2_cycle, r4_stroke_checked and cord_chain,
and the allocations of r4_stroke, mk2_cycle, r4_stroke_checked, mesh_heavy
and cord_chain. r4's stroke, wall time: 0.501 -> 0.412 s.

The contacts' dense block, DHAT t-gmax on the one-step scene: N 32, 64 and
128 unchanged (the meshes' load), N 256 38,378,840 -> 38,383,016 B. The
block growing as N^2 is the Newton matrix itself, `Solver::system`'s `jm =
zeros(n * n)` (`crates/tendon/src/solver.rs:3756` at the rung, 8,388,608
B), three alive at the peak (the iterate's and two trials'), 65.6 % of it;
its LU copy is `linalg::newton_dir`'s `j.to_vec()` (`linalg.rs:74`). It is
the dense factor's own storage, so it is named as the contacts family's
memory law: about 3 (4N)^2 8 B at the line search's peak. Measured and not
landed: releasing the replaced trial before the next is evaluated takes
one n x n matrix off the peak, 38,378,840 -> 27,756,966 B (-27.7 %) at N
256; it moves the heaps `tests/scale/at4gb.csv` holds and waits for the
next batch.

### The move's remaining claims, measured and left for the next batch (item 3; rung AL.8b)

AL.6 holds the batch's one golden move, so AL.8b lands no code: the two
other claims on it were built on branches, measured against the binary of
3c93c0ad in one configuration (callgrind's `Collected` through
`tools/profile.sh --no-dhat`, the budgets' staged `env -i` run), and are
recorded here for the next batch with their numbers. `regen-golden
--dry-run` at 3c93c0ad: 0 of 232 entries change, 0 of 32 smoke files.

**The least-norm (SVD) directions.** At 3c93c0ad nalgebra's SVD
(`linalg.rs`' `least_norm`, U and V formed) is 26.20 % of 0027's scene
(11,499,162,753 of 43,889,921,358 instructions; 14,961 directions,
768,609 each), 15.85 % of issue 0001's minimal scene (123,880,104,207 of
781,608,178,773; 15,074 directions, after AL.6, which the share AL.1
measured, 11.65 %, predates), 9.47 % of mk2's cycle to 2.6 s and 0 % of
r4's stroke (the profiling build, within 0.015 % of the release binary's
counts). The candidate: LAPACK's `xGELSY` in Involve's own arithmetic, a
Householder QR of J with column pivoting, the rank read on R's diagonal
at the SVD's cut (`eps n |R_00|`), and a QR of the trapezoid's transpose
for the least-norm solution. Its directions agree with the SVD's to 1e-8
of their size on random systems of rank n, n - 1 and n/2 + 1, and every
ladder case's known answer holds under it (`cargo test --release -p
involve --test ladders`, 28 passed). The counts, 3c93c0ad and the
candidate:

| run | 3c93c0ad | the COD | change |
|---|---|---|---|
| 0027's scene | 43,889,909,380 | 37,825,616,405 | -13.82 % |
| issue 0001's minimal | 781,493,838,357 | 702,353,695,388 | -10.13 % |
| r4_stroke (budget) | 5,257,998,607 | 5,264,526,011 | +0.124 % |
| mk2_cycle (budget) | 20,998,917,550 | 19,555,451,595 | -6.87 % |
| r4_stroke_checked (budget) | 5,422,985,900 | 5,429,510,789 | +0.120 % |
| contact (budget) | 22,597,051,735 | 35,536,885,090 | +57.26 % |
| mesh_heavy (budget) | 2,480,421,881 | 2,483,148,639 | +0.110 % |
| cord_chain (budget) | 5,538,334,980 | 5,538,892,543 | +0.010 % |

A direction costs the COD about 272.5 k instructions on 0027's scene
where the SVD took 768.6 k (its LU stage less the LU's own share scaled
by the Newton iterations, over its 15,114 directions). It meets R3's
10 % on both exhibits (issue 0001's by 0.13 points under callgrind; the
CPU's own counter reads -11.61 %, 683,928,468,020 -> 604,542,756,107)
and fails its budget clause (no budget run up by more than 0.03 %) on
four runs: the mixed-mu contact case takes another path (55,065 ->
63,695 Newton iterations, 33 -> 54 least-norm directions, 19 -> 42 patch
re-solves, +57 %), and three of the four runs that take no least-norm
direction at all (r4's two and mesh_heavy; cord_chain +0.010 %) rise
0.11 to 0.12 % from the LU path's code alone (`newton_dir`'s LU stage on
r4: 635,124,467 -> 642,354,145; the version string's `-dirty`, measured
apart, moves r4 by 1,103). The summary lines it moves: 0027's scene,
87,042 -> 87,521 Newton iterations, 14,961 -> 15,114 least-norm
directions, 37 -> 40 patch re-solves; mk2's cycle to 2.6 s, 2611 ->
2610 steps, 11 -> 10 halved, 8039 -> 8062 Newton iterations, 244 -> 146
least-norm directions; issue 0001's minimal, 45,797 ->
45,659 steps, 317 -> 179 halved, 182,812 -> 167,774 Newton iterations,
15,074 -> 8,383 least-norm directions, 195 -> 205 at float64's floor,
65 -> 56 rescued. Its golden move would be 45 of 232 files of 15 L5 runs
(`regen-golden --dry-run` against 3c93c0ad's outputs: steps 329,596 ->
329,589, halvings 162 -> 155, Newton 658,265 -> 657,556; the largest
changes in `cycles3`, q 2.67e-3, and `cycle_down`, 3.01e-4, both
stick-slip paths; the other 13 runs within 7e-11 m). What the next batch
would need first: the contact case's path held (a rank test nearer the
SVD's, or the SVD kept where the patch's rows are), and `newton_dir`'s
LU path left compiled as it is.

**The npz writers' deflate.** At 3c93c0ad miniz_oxide's
`compress_inner` is 9.34 % of r4's stroke (491,357,154) and 17.06 % of
mk2's cycle to 2.6 s (3,582,935,433). The candidate: the members deflated
at level 1 (miniz's fast path) where they are at its default 6; storing
them is measured beside it as the bound.

| run | 3c93c0ad | level 1 | change | stored | change |
|---|---|---|---|---|---|
| r4_stroke | 5,257,998,607 | 4,855,218,407 | -7.66 % | 4,719,126,327 | -10.25 % |
| mk2_cycle | 20,998,917,550 | 17,976,682,499 | -14.39 % | 17,215,058,642 | -18.02 % |
| r4_stroke_checked | 5,422,985,900 | 5,020,203,042 | -7.43 % | 4,884,111,176 | -9.94 % |
| contact | 22,597,051,735 | 22,555,279,558 | -0.18 % | 22,526,404,173 | -0.31 % |
| mesh_heavy | 2,480,421,881 | 2,389,520,907 | -3.66 % | 2,346,502,233 | -5.40 % |
| cord_chain | 5,538,334,980 | 5,464,644,780 | -1.33 % | 5,432,017,000 | -1.92 % |

Level 1 meets its line (mk2's cycle -14.39 % against 5 %, no budget run
raised), and every member of r4's and the full mk2 cycle's two npz files
inflates to the bytes it inflated to before (Python's `zipfile`, 16
members a file). The files grow: r4's `trajectory.npz` 406,758 ->
448,239 B and `tendon.npz` 582,510 -> 600,566 B; mk2's 3,657,183 ->
4,222,394 B and 5,479,240 -> 5,799,954 B (stored: 3.1 MB, 1.3 MB, 36.6 MB
and 17.9 MB). Its golden move would be 58 of 232 entries, every run's
`tendon.npz` digest (the arrays unchanged: 0 runs moved in q or tension),
and the 8 smoke runs' `tests/smoke/*/tendon.npz` files, which
`regen-golden` writes by digest (its dry run's `moved: 0 of 32` counts the
arrays alone).
Of the two, it is the cheaper move for the next batch: no arithmetic
changes, only the bytes of a deflate stream.

### The mesh query's candidate lists kept (item 3; rung AL.9)

On mk2's cycle the route check walked each mesh's hierarchy from its root
once a piece: 560,442 walks (5.63 % of the run), each allocating its
stack; the monitors' `fire` built its detail at every frame (884,979
blocks). AL.9 keeps the faces one walk of the whole segment finds
(`KeptFaces`), the crossings bit for bit the walk's, while the span has
not moved in the body's frame (skin 0: one piece measured +7.00 %, none
-5.84 %), 24.6 % of mk2's row checks (fd458f38); the monitors make an
event's detail only for an event (932e6adb); the lists drop at the run's
last check (d9b81d51); `nearest` inlined (bdfe1749). Its first attempt
failed on scope alone (`crates/geom/tests/kept_faces.rs` outside its
paths); the second, after the owner widened them, added no commit. The
budget scenes, 8c3b00f8 and bdfe1749:

| budget | instructions before | after | change | blocks before | after | change |
|---|---|---|---|---|---|---|
| mk2_cycle (2.6 s) | 20,998,910,227 | 19,746,879,358 | -5.962 % | 4,709,926 | 2,751,567 | -41.58 % |
| mesh_heavy (0.1 s) | 2,480,423,158 | 2,370,238,647 | -4.442 % | 399,020 | 249,949 | -37.36 % |
| r4_stroke | 5,258,000,974 | 5,187,945,968 | -1.332 % | 1,842,296 | 1,669,758 | -9.37 % |
| r4_stroke_checked | 5,422,982,891 | 5,350,660,889 | -1.334 % | 1,886,855 | 1,703,705 | -9.71 % |
| cord_chain | 5,538,335,109 | 5,538,379,242 | +0.0008 % | 4,463,445 | 4,463,445 | 0 |

contact -0.003 % and guides_largest -0.014 % in instructions; every peak
heap within 216 B. Re-based by name (aa9ec6d0; `tests/budgets.toml`,
2026-12-16, rung AL.9) to bdfe1749's counts: the instructions of mk2_cycle
(19,746,874,288) and mesh_heavy (2,370,239,174, -8.74 % on its AL.2
baseline), the allocations of r4_stroke, mk2_cycle, r4_stroke_checked and
mesh_heavy. Wall time (ad247c20): 1.796 -> 1.614 s. AL.13 hashed the first
and last faces' corners into the list's mesh signature, so a mirror image
through the box's centre is rebuilt (49b806c2, 04bd6dee).

### A hard cap on a scene's mesh memory (item 4; rungs AL.11, AL.13)

`Scene::mesh_bytes` sizes each body's mesh from its file before reading
it: a binary STL from its header and length, an ASCII STL by its `vertex`
keywords, times `stl::FACET_BYTES`, 429 B a facet with its tree (385 in
the tree, 44 beside it while it is built; DHAT's slope, 429.0) (621b0b20).
The cap is `mesh.memory_most`, 4 GiB (4294967296 B), a constant equal to
`run.max_memory_default` (Q2 (a)). `involve run`, its `--dry-run` and
`involve check` refuse a scene past it before reading a mesh, exit 2,
nothing written (96a2ebd7):

```
involve run: <scene>: refused: its meshes would take more than the cap: meshes 4.3 GB (4294968249 B: 2 meshes, 10011581 facets x 429 B, each facet with its tree) against the cap 4.3 GB (4294967296 B, involve limits: mesh.memory_most); the largest, bodies[0](A).mesh <dir>/A.stl, 5005791 facets; decimate the largest meshes (fewer facets), or leave a mesh out of a body the run does not need it on
```

`run --dry-run` prints the meshes' total after the frames' line (mk2's
cycle: `meshes 101.1 MB (101073258 B: 9 meshes, 235602 facets x 429 B,
...)`, +0.82 % against the dry run's heap peak, held within a fifth in the
full tier). `docs/limits.md` states the viewer's `server.mesh_cache` (it
evicts, never refuses) beside the engine's cap (it refuses). The reference
set's largest scene, `design_mk2_f0`, is 3.16 GB (74 %). AL.13 extends the
cap to `involve pack` (run's words and status, with or without
`--no-check`) and to `involve guides` on a lone mesh counted from its
header, and the line says "1 mesh" for one (b3899191, 05ecb551); `involve
export` reads no mesh (the manifest, `scene.json` and the npz members), so
it has nothing to bound
(`export_reads_no_mesh_so_the_cap_has_nothing_to_hold_there`).

### The resource drills (item 5; rung AL.12)

`resources.rs` (full tier) adds three drills (ac1aedc2, 4a4e03b9,
89f1585e), each a `STABILITY.md` line with its exit status (63b9b8d7,
ac53e715, e29ec4f4): a run killed with SIGKILL at the pause hook's step
523 ends by signal 9, leaves the folder empty and the next run exits 0
without `--force`; a run under `ulimit -v` one KiB under its reckoning is
refused by name (2) and at it runs (0), with the checks and with
`--no-check`; a scene at every count and size bound at once is refused 65
by name for its guide's samples and runs 0 with `--no-check`. A full disk
stands as the tree had it:
`a_full_disk_leaves_no_file_under_a_final_name`, the hidden
`INVOLVE_TEST_DISK_BYTES` failing the writes at 41 budgets, each short of
the files exiting 74 (the owner's Q3 (a)). No drill may end 70, 101 or
134.

The address-space reckoning (Q4 (a); 8c47f495, ecc2b252): `involve run`,
its dry run and `involve check` read `ulimit -v` from `/proc/self/limits`
(its reader the new fuzz target `limits`, 022fa55d) and refuse by name,
before a mesh is read, a run whose need passes it: the floor 147 MiB
(154,140,672 B, AL.11's VmPeak), plus 1,876 B a facet with the start
checks or 446 B without, plus 165 B a sample of the largest guide (for a
curved guide whose dense pass can run, that pass's cap of 4,194,304 beside
its first), each an `involve limits` key; `--no-check` is offered only
where its own need fits. A guide's total samples are bounded by the new
key `start.guide_samples_most`, 2^24, equal to `fit.patch_samples_most`,
refused 65 with the count before a sample is made (dbc443f5, 3547fc59). On
macOS and Windows the limit is said not to be known. The drill on the mesh
family (AL.13's three-term print, 3ab781cc): reckoned 976145668 B = the
floor 154140672 B + 65536 facets x 1876 B + the largest guide's 4236724
samples x 165 B; 953267 KiB refused 2, 953268 KiB ran 0.

**Behaviour changes.** Both refuse what 1.25.0 ran, and both err toward a
refusal rather than an abort:

- A scene under a `ulimit -v` between about 14 and 147 MB is now refused
  with exit 2 by the floor (below about 14 MB the process aborts or its
  loader fails before `main`, 14,188 KiB on the release binary).
- A scene with a curved guide on a mesh whose dense judgment pass could
  run is reckoned at no less than 846,200,832 B (the dense cap's 4,194,304
  samples at 165 B plus the floor), whether or not its mesh asks for the
  pass; `docs/examples/13-sheath-core` is reckoned at 916.7 MB and refused
  under `ulimit -v 600000`, a limit it very likely fits. A reckoning that
  measures the dense pass's real need is the next batch's question.

### Carried from 1.25.0 and earlier rungs (item 6; rung AL.13)

**The helix's steep lead, measured (a behaviour change).** The ladder's
coil of 48 stations lost its helix at random from 0.0150 m (4 chords) and
0.0165 m (3 chords), about 0.2 of a turn a circumference. The cause was a
defect: the screw's `refine` stopped once each along-edge was under `tol /
4`, while the weld reads the error up to 24 times larger; it now also
requires its last step settled (45700486). **Steep coils that printed no
helix now print one.** The bound left is the start check's: the format's
pipe about the centre line stands inside the part off the inward radial,
deeper as the lead steepens.
`the_coil_fits_up_to_its_steepest_lead_as_one_helix` holds one helix below
the measured bound, none above, the bound inside the derived bracket, and
`fit.helix_chord_turn`'s row to the numbers:

| drum_groove, 48 stations | measured steepest lead | turn a circumference | derived: fitted to | refused from |
|---|---|---|---|---|
| 3 chords | 0.04624 m | 0.613 | 0.04275 m | 0.05637 m |
| 4 chords | 0.04219 m | 0.560 | 0.03991 m | 0.05276 m |

Before, on 3 chords: intermittent from about 0.0165 m. The sweep takes
5.33 s (180fb75e).

**The rest.** `guides.rs` holds `docs/model.md`'s overrun quote (3.5e-2 m)
(c849e2d7). `--lay-svg`'s view labels never fall below `LABEL_FLOOR_PX`,
10 px (7.5 pt), a narrow view taking a shorter label; 5-drum's side label
7.13 -> 10.06 px (dc303bbb). The budgets parser moved to
`tests/budgets_file/mod.rs`, and the fast tier's `budgets_file.rs` refuses
a malformed copy by its line (bb711d2d). README's budgets passage and the
`budgets` feature's comment name the kinds the file holds, counts only
(ac482622). `tools/profile_stages.py` refuses by name, exit 65, an input
that would put the whole run in `other` (bare addresses, no stage named)
(5e4cd271). `docs/model.md`'s "The step" holds capstan_short_span's
figures to its scene (e10f1e72) and attributes issue 0001's minimal
scene's counts and rung C.2's fuzz-input figures to their measurements
(1d8aca23). `docs/outputs.md`'s packed-file sentence names the level bits
(be7b9869). The budgets' stage refuses a noexec `/tmp` by name and claims
collision-free folder names (efcbd48e). `regen-golden --dry-run` at
05ecb551: 0 of 232, 0 of 32.

### The CI change of 2026-12-15 (after 1.25.0's tag)

1.26.0 is the first release made under it. The macOS and Windows release
binaries are built only when the owner asks (8dfe8b1d): a `targets` job
picks the matrix, the two static Linux binaries on a tag push and by
default, `extra` (macOS arm64 and Windows x86-64) or `all` by hand (`gh
workflow run ci.yml --ref <tag> -f targets=extra`); `publish` runs on a
tag push alone, and the new `attach` job adds a by-hand run's binaries
and their checksums to the tag's release. README's quick start says a
release may carry the Linux two alone. Beside it (221f1825), the fast
tier's job frees the runner's disk before it builds (the image's unused
toolchains, about 25 GB) and builds with line tables only (the debug
build 12 GB with full debuginfo, 5.0 GB with line tables), since 1.25.0's
push filled the runner eight minutes into `cargo test --all`; free space
is printed before and after.

### The close (rung AL.14)

Version 1.26.0 (the workspace, `Cargo.lock` and `fuzz/Cargo.lock` by
`cargo update --workspace --offline`, 13 and 10 entries, the workspace's
own crates alone), README's release names (ee51025d). AL.6's bookkeeping
line in `tests/reference_manifest.json`, regen-golden's own, which AL.6
left out as outside its paths (f7abb10d). The eight examples packed again
(8 of 8 moved by their manifest's stamp); `tools/run_examples.sh` after
the bump:

```
capstan.isim                         19052 bytes  moved
drum.isim                            70302 bytes  moved
faults.isim                          20546 bytes  moved
hang.isim                            13807 bytes  moved
shapes.isim                          14223 bytes  moved
sheath.isim                         567908 bytes  moved
stop.isim                            10989 bytes  moved
twisted-string.isim                 307862 bytes  moved
total of the runs                 13179872 bytes  109 runs; 210 of 210 files new or moved
```

A second run moved 0 of 210; `examples/README.md`'s `spun_shaft` row
19.7 -> 19.8 KB (its run 19,750 B, at the rounding's edge; 8653ad32).
`tools/gen_format_docs.sh` moved `docs/cli.md` alone (its version;
2d14be49); `scene-format.md`, `scene.schema.json`, `limits.md`,
`viewer.md`, `protocol.md` and `tests/limits_keys.txt` unmoved.
`tests/runtimes.csv`'s AL.14 rows: AL.1's five measures again (65e118fc),
and a comment on the AL.8b rows that name d69f289f and 6b77ec23: they
measured local candidate branches (`al8b-least-norm`, `al8b-deflate`)
that the publish does not push, since it pushes `main` and the tag only
(1efe8876).

### What moved

AL.6's named move, its print above: 45 of 232 digest entries, 14 L5
runs, 0 of 32 smoke files, and the examples' runs of
`capstan_short_span`, `handover_corner` and `chain_catch`. No other
golden byte: every other rung's `regen-golden --dry-run` printed `0 of
232` (AL.2, AL.4, AL.5, AL.7, AL.8, AL.8b, AL.9, AL.11, AL.12, AL.13; AL.1
and AL.3 touched no writer), and the close's:

```
regen-golden: rung AL.14, binary .../target/release/involve (65e118fcdad0), 58 golden runs in 15.1 s, 8 smoke runs in 0.7 s
cause: the close: version 1.26.0, pages and examples, no code
  the digests file's entries that change: 0 of 232 (old binary_commit ed897f57be80, new 65e118fcdad0)
  moved: 0 of 32 files
```

The shipped runs moved by their version stamp alone. Budgets re-based by
name, each in `tests/budgets.toml`'s header with its commit: AL.2 (the
three run budgets to 1.25.0's counts, above), AL.6 (`mk2_cycle` +6.06 %),
AL.8 and AL.9 (their tables above).

**The move's price.** AL.6's floor acceptance lets a stalled step stand
only after `newton_max` (30) iterations, so a case that sits at a coarse
span's floor for many steps pays them in full: the ladder case
`chain_catch` takes 7,916 such steps, 54,612 -> 248,909 Newton iterations
(4.6 times) and 1.5 s -> 10.2 s, and the fast tier's ladders file 26.7 s
-> 48.4 s; `mk2_cycle`'s budget rose 6.06 % for the same reason (244
least-norm directions after the floor's step where it took 79). A cheaper floor
acceptance is the next batch's question; it would move goldens.

### Behaviour changes

Each refuses or prints what 1.25.0 did not, and each is in `STABILITY.md`
or the limits page:

- A scene whose meshes alone pass `mesh.memory_most` (4 GiB) is refused,
  exit 2, by `run`, `run --dry-run`, `check`, `pack` and `guides`, before
  a mesh is read (AL.11, AL.13). No shipped or reference scene does
  (the largest, `design_mk2_f0`, is 3.16 GB, 74 %).
- On Linux, a run whose reckoned address space passes `ulimit -v` is
  refused, exit 2, before a mesh is read (AL.12). So a scene under a
  `ulimit -v` between about 14 and 147 MB is now refused by the floor
  alone; and a scene with a curved guide on a mesh whose dense judgment
  pass could run is reckoned at no less than about 846 MB (the dense
  cap's samples at 165 B plus the floor), so `docs/examples/13-sheath-core`
  is refused under a 600 MB limit it very likely fits. Both err toward a
  refusal rather than an abort.
- A guide whose samples would pass `start.guide_samples_most` (2^24) is
  refused, exit 65, with the count (AL.12).
- `involve guides` prints a helix on steep coils where 1.25.0 printed
  none at some leads (AL.13's fix of the screw's refinement).
- The halvings of issue 0001's class A are gone (AL.6): a coarse span at
  its float floor stands.

### Known limits and costs

- **The move's price**: a case at a coarse span's float floor for many
  steps pays `newton_max` iterations at each (`chain_catch` 4.6 times its
  Newton iterations, 1.5 s -> 10.2 s; above).
- **Issue 0001's minimal scene still halves** 317 of its steps and is
  rescued 65 times: AL.5's class B, the slack corner, is the first
  solve's method, not a defect AL.6 fixed; 4 of 1.25.0's 413 halvings
  met `newton_tol` at their last iterate (AL.5's verifier), untested
  after the loop's last line search. Issue 0001's minimal scene has no
  heap row: under DHAT it passes the owner's 30-minute line.
- **The dense Newton system is the memory law at scale**: about 3 (4N)^2
  8 B at the line search's peak on the contacts family (65.6 % of its
  peak at N 256), and the heap near the cap growing as N^1.97 (chain,
  drum) and N^1.99 (contacts) where the model is linear. The largest
  sizes under 4e9 B are bracketed (gaps 512, 64, 64 and 131,072
  facets); the frames' heap is measured on the chain alone. The mesh's
  start takes 2033 s at 2,621,440 facets natively.
- **The stress test is host-specific**: its count is the CPU's, its
  baselines the i7-12700K's; it needs `kernel.perf_event_paranoid` at
  most 2 and `cc`, takes about 28 min, and refuses by name on another
  CPU. CI does not run it.
- **A count moves with the environment and the paths' lengths** (0.041 %
  unstaged on r4's stroke); the stage holds it within 1,544, and the
  startup count spreads 26,643 instructions (0.009 %) between starts. A
  one-step chain counts at most +1.09 % more natively after AL.8 (ratio
  1.00306 at 5632), within `[scale.*]`'s 5 %.
- **A member another writer deflated at another level with the level
  bits left 00**, every other header field Involve's, is copied as that
  writer deflated it: the content the same, the `.isim` not the deflating
  writer's bytes.
- **The kept lists stand only for a span that did not move** in its
  body's frame; a skin does not pay on mk2 and is unmeasured elsewhere.
- **The mesh cap counts the tree, not the start checks' guide
  judgment**: the checks peak at 1,462 B a facet against 429 on the mesh
  family, so a scene under the cap whose meshes are all under guides can
  peak at about 3.4 times the printed total. `serve` takes no cap (the
  viewer's cache evicts). One `faces_most` mesh is under the cap and is
  read: `involve check` took 197.40 s and 5.9 GB of RSS, then refused it
  by name (2).
- **The address reckoning's slopes are measured on two families**; the
  frames, several runs at once and the thread stacks are not reckoned,
  and on macOS and Windows the limit is not known (said in the message
  and on the limits page). Below about 14 MB of `ulimit -v` the process
  aborts or its loader fails before `main`.
- **The steep helix bound's derived bracket is wide** (0.04275 to
  0.05637 m on 3 chords); the one-turn coil of 16 stations still misses
  at 0.0618 m, outside the drums' configuration.

### What waits

- The batch's next golden move: the npz writers' deflate at level 1 (the
  cheaper move, no arithmetic changed; AL.8b), then the least-norm
  direction by a complete orthogonal decomposition once the contact
  case's path holds (AL.8b), and the LU's own arithmetic (8 to 9 %, a
  reordering).
- A cheaper floor acceptance than `newton_max` iterations (AL.6's price
  on `chain_catch`), and AL.5's class B, the slack corner, whose cure is
  the first solve's method; the 4 halvings whose last iterate already met
  `newton_tol` (AL.5's verifier).
- A sparse Newton system: the contacts' (4N)^2 law, the chain's and
  drum's N^1.97 heap and their N^2.28 to N^2.73 step; the contacts' pair
  scan; the fitter's sorts (33 % of the guides budget).
- The replaced line-search trial released before the next is evaluated
  (the contacts' peak -27.7 % at N 256), with `tests/scale/at4gb.csv` and
  the limits page's sizes measured again; the zero-fill of rows every
  element of which is then written.
- f32 frames, a batch of their own (Q7 (a)).
- The stress test on CI's runner with that CPU's baselines, and the
  drills on macOS and Windows (the publishing batch).
- A reckoning of the dense judgment pass by its real need, in place of
  its cap; `facet_deflection`'s reserve a hit deduplicated, bringing the
  checks' peak toward the tree's.
- A fuzz target for the raw copy; a mesh cap in `export`, if wanted,
  sized from the zip directory without inflating a member.

## 1.25.0 - a scene's guides from its mesh (tag `involve-v1.25.0`, 2026-12-15)

The batch "guides from the mesh" (rungs AK.1-AK.14, AK.13b among them).
In a maker's words: **the numbers a guide needs come from the part, not
from a ruler.** A guide is one of seven analytic patches (`cylinder`,
`bore`, `edge`, `helix`, `aperture`, `face`, `rim`) in a body's frame;
cords wrap them, stops and contacts name them, and the start check
`guides_on_mesh` holds each to the body's STL. Before this batch a maker
with an exported or downloaded STL read a hole's centre and radius off a
viewer, typed them in, ran `check` and read how far off they were; an
agent, which cannot look at the mesh, guessed. The owner's premise for
the first release (2026-12-03) is that agents build the scenes and people
review them, so the authoring interface is the format, the docs, the
refusals and the check loop: this batch fits the guides from the mesh,
names the fix in the refusal, ships the format as a JSON Schema, gives
every refusal a field path and an adjustment, and prints the laid scene
as text.

New: the commands `involve guides` and `involve schema`, and `involve
check`'s `--lay` and `--lay-svg FILE`; `guide_off_mesh`'s hint; the
refusals' `; adjust: ...`; the file `docs/scene.schema.json`; the limits
section `fit` (`curve_dihedral`, `f32_unit_roundoff`, `vertex_roundoffs`,
`arc_chords_least`, `patch_samples_most`, `hint_samples_most`,
`helix_chord_turn`); the fuzz targets `fit` and `guides`; the fit ladder
(`tests/fit/`, seven cases). No golden byte moved (every rung's
`regen-golden --dry-run` printed `0 of 232`). No scene field (the scene
format stays at version 18), no viewer endpoint or parameter, no event.
One validation tightened: every numeric field of a guide is now held to
the format's coordinate bound, 1 km either way (`validate::GUIDE`, AK.13b;
before, a guide's `point` alone was), so a scene with a guide radius or
range past 1000 m, which no mesh within the STL reader's bounds could
carry, is refused by name.

### The fitter (items 1 and 4; rungs AK.1 to AK.4)

`involve_geom::fit` takes a body's mesh (the scene crate's `Mesh`, in the
body's frame and in metres) and splits its facets into patches. For a
facetted CAD export this is region growing on facet normals, not scan
reconstruction: facets turning by less than `fit.curve_dihedral`, 0.5 rad
(OCCT BRepMesh's default angular deflection; the owner's Q3 (a)), are a
curve's chords, and more is a sharp edge, so a hexagonal prism's 60
degrees stays six faces. A region on one plane is a `face` (an exact
annulus, or the least rectangle about it with an `aperture` for each
round hole, `radius_out` the nearest side: Q5 (a)); a region whose
normals are all perpendicular to one line is a `cylinder`, or a `bore`
when they point in; a smooth band an extrusion's or a revolution's
profile of lines and arcs (Pottmann and Randrup's line complex for the
axis) is a fillet (`edge`, `radius_major` 0) or a torus (`edge` about an
axis); a dihedral sharper than the curve's is a sharp `edge`
(`radius_minor` 0, straight or a circle), every one printed (Q4 (a)); a
`rim` at every exit where a bore meets a face. A curve is accepted only
from `fit.arc_chords_least` (3) chords (AK.3: two flats always lie on a
circle through their three profile points, and were printed as a wrong
cylinder), and its acceptance tolerance never depends on its own radius
(AK.4: the profile's circle-fit residual against the declared deflection
or the float32 floor). Prior art: the RANSAC shape-detection family
(Schnabel 2007; CGAL's Shape Detection; FreeCAD's reverse-engineering
workbench) is for noisy point clouds and is C++; what is borrowed is the
kinds and the residual as the acceptance test, what is different is that
a facetted CAD mesh has a stated deflection, so normal clustering is
enough and the deflection is the tolerance.

The tolerance is the mesh's own chordal deflection, given (`--deflection
D`) or inferred: each accepted curved patch's sagitta `R - sqrt(R^2 - c^2
/ 4)` over its fitted radius and its widest chord, the largest, and never
less than the float32 floor of the mesh's vertices (`2 U32 |p|max`, the
`f32_unit_roundoff` and `vertex_roundoffs` keys). The inference is
monotone and bounded (AK.4): a dihedral within the float32 floor of its
vertices contributes the floor, not its noise, and a fillet split past the
fine-arc ceiling is not printed as many short fillets. On the manual's
post (128 sides, radius 0.015 m) it is 4.517722160989757e-6 m, which is
0.015 (1 - cos(pi/128)). A mesh whose inferred value passes the format's
bound (1e-2 m) is refused by name, exit 65, with the remedy its source
admits: a mesh nearer its body's origin where the float32 floor is the
source, `--deflection D` where a coarse curve's sagitta is.

Every patch is judged before it prints by the start check's own rule on
the mesh it came from: the entry written, read back by `Scene::parse`,
held to `Scene::validate` (AK.4's first attempt printed guides past the
format's bounds on a mesh reaching past 1000 m), and judged by
`MeshJudge::verdict`, the core `guides_on_mesh` uses. One the rule
refuses is withheld and said so on stderr, by its kind and facet count; a
patch past `fit.patch_samples_most` (2^24) first samples is withheld
unjudged. So a printed guide passes `involve check` on its mesh: the
fast tier's `every_valid_mesh_gives_guides_involve_check_takes` holds it
for every mesh under `docs/examples/` and the fixtures (74 meshes, 73
round-tripped, 1 not valid: `nan_binary.stl`), and the verifiers'
probes (a 65536-sided cylinder, a 1 mm pin at 1 m in 16384 sides, a fine
tube at 0.3 m, a box from 999 to 1001 m) round-trip too.

The ladder (Q1 (a)): `involve-testkit`'s `meshgen` writes a prism, a
tube, a filleted block, a holed plate, a rounded ring, a block and a
drum's groove from their parameters, each facet tagged with its exact
surface; `crates/involve/tests/fit_ladder.rs` derives each case's patches
(kind, fields, count) from `tests/fit/<case>/params.json` alone and holds
the command's output to them within derived tolerances. Each case was
red before its fitter (AK.1's five on `RED` by `unknown command
"guides"`, AK.6's groove and AK.7's block on theirs), and `RED` is empty.
CONTRIBUTING's "Adding a capability" says how a fit case enters.

### `involve guides` (item 2; rungs AK.2, AK.4, AK.7)

`involve guides MESH.stl [--deflection D] [--kinds K,...] [--json]` reads
the STL through the scene's reader and prints a JSON array of `guides[]`
entries named `KIND-K` (`face-1`, `bore-2`, ...), ready to paste and trim:
the angle and z ranges come from the facets present. On stderr: the
`mesh_deflection` (inferred or given, saying which, and naming the
float32 floor when that is its source: "no curved patch's sagitta above
the float32 floor"), a line a patch (kind, facets or edges, residual in
metres), the withheld and the unfitted facets. `--kinds` filters (an
unknown kind refused, 64); `--json` gives one document (guides,
`mesh_deflection`, `inferred`, patches, withheld, unfitted, shape). A
flag given twice is refused (64). Exit statuses as `involve check`'s: 0,
64, 65, 74. Where the whole mesh is one cylinder (two discs of its
radius closing it) or one box (six whole rectangles), and the mesh is
closed (every directed edge once and its reverse once), stderr and
`--json` also offer the body's `shape` (AK.7): 38 boxes and 5 cylinders
among the example and fixture meshes, each drawing its part without the
mesh. The fuzz target `guides` runs the whole command path
(`read_stl_valid`, the fitter, the entry writer, the read-back and the
judge); `STABILITY.md`'s row says so.

The fitter's cost on the reference set's largest mesh (mk2's
B-1fce1caa6037.stl, 2,659,610 facets), with the verification, is held
under callgrind (`tests/budgets.toml`, `[instructions.guides_largest]`;
the owner's Q2 (b): four times `involve check`'s cost of reading that
mesh with one guide, 14.875 G, so 59.5 G): baseline 48,973,075,210
instructions at AK.4 (6cab1543; its starting binary counted
85,596,039,466, over the bound, each plane region's boundary walking
every edge of the mesh), 49,329,275,992 after AK.6's helix and AK.7
(82.9 % of the bound, +0.73 %), `fail_over` 0.05. No wall-clock bound
anywhere in the batch; `tests/runtimes.csv` records the wall time (AK.4
5.8 s; the close 5.28 s, 1.2 GB peak resident, 344 guides printed, 83
withheld, 5950 regions unfitted).

### The hint (item 3; rungs AK.5, AK.13b)

`guide_off_mesh` names the fix: after the unchanged event line, `involve
check` (and `pack`) print the nearest fitted patch of the guide's kind
and the entry it would be (Q6 (a)): "guide `bar` is 1.0e-3 m off its
mesh; the cylinder fitted there has radius 0.015 about (0, 1, 0)", then
`  as a guide: {...}`. A guide on its patch's surface whose range runs
past the patch is told by how much ("the guide's range runs 3.5e-2 m past
the cylinder fitted there", AK.13b), and a guide whose patch is withheld
says none is kept. `check --json` writes `{"refused": N,
"guide_off_mesh": [...]}`. `events.csv` and `summary.md` do not move;
`involve run` prints no hint. The hint fits the body once, of the
guide's kind, within `fit.hint_samples_most` (4096) samples a patch; on
mk2's B it costs `check` 2.5 s more than `run`'s refusal (7.5 against 5.0
s, `tests/runtimes.csv`'s AK.5 row).

### The helix (item 5; rungs AK.6, AK.13b)

A drum's groove prints as a `helix` (Q10 (a): the groove's tube, not
the crest): the unfitted regions sharing one screw, refined until every
along-edge closes within the vertex tolerance, with the fitted cylinder
bands coaxial with them, their axial section's concave arcs of at least
`fit.arc_chords_least` chords, each chord turning under
`fit.helix_chord_turn` (pi/3, the start check's own bound on a
tessellation, held equal by a test). A sweep grows over its neighbours on
its refined screw, so a coarse groove of one turn is one helix. Its phase
is reduced to one turn (a coil swept over whole turns prints 0, not
6.2831853; AK.13b). The ladder's coil residual is 4.06e-7 m (bound 6.3e-7
m); the L5 hub's 2.1e-8 m. The least lead that fits is derived, `span /
(1 - width / pitch)`: 0.0023642 m on the ladder coil's three coarse
chords (measured between 0.0023641205 and 0.0023641663 m), 0.0017398621
m at four chords, 0.000525 m on the L5 hub, and one helix at every lead
it fits (`the_coil_fits_down_to_its_least_lead_as_one_helix`; 60 leads
from 0.0003 to 0.0094 m never more than one helix).

### `involve schema` (item 7; rungs AK.8, AK.13b)

`involve schema` prints the scene format as a JSON Schema (2020-12)
written from the tables `tools/gen_format_docs.sh` reads (`format::FIELDS`,
the reader's defaults, `validate::LIMITS`), shipped as
`docs/scene.schema.json` (166,534 bytes at the close) by that script and
held to the code by `the_scene_schema_is_what_the_code_writes`. Involve's
own validator for the subset it writes (Q7 (a), no new dependency) holds
every committed scene the reader takes (216 containers, every example
and fixture), each limit's out-of-range value (196 probes, 182 refused by
the reader in the limit's own words), each guide number past the
coordinate bound (208 probes, AK.13b) and each required field's removal
(111), and the reverse: no value the reader takes is refused by the
schema (26,064 probes on the docs examples, 0 refused by the schema
alone; the verifier's 5.9 M mutations likewise).
The schema refuses only what the reader refuses and takes the older forms
the reader still reads; the rules between fields (a parent chain, two
axes across, a pin's points meeting, a clearance) are `involve check`'s.
Every numeric guide field carries the coordinate bound (AK.13b). The VS
Code extension's `jsonValidation` names it for `scene.json` and
`*.scene.json` (an `.iscene` is a zip, so not those).

### The refusals for an agent's reading (item 8; rungs AK.9, AK.10, AK.13b)

Every reader and start-check refusal names its field's path and an
adjustment, appended as `; adjust: ...` after `found`, the `path:
expected X; found Y` prefix byte-identical (Q8 (a)): "bodies[1](B).mass:
expected a mass >= 1e-6 and <= 10000 kg; found -1.0; adjust: raise it to
1e-6 kg or more (the value with its sign flipped, 1, is inside)". A
bound's adjustment is derived from its limit (the bound, a sign flip or a
thousandfold slip that lands inside, `Limit::between` where both ends
matter), a type's and a missing field's from the field, an unknown
field's names the nearest known one, every other rule's is written at
it. AK.9's table holds the reader's 243 sites, 153 bound call sites, 31
STL and JSON rows, 80 tendon and 10 start-check rows; AK.10 brought the
tendon model (`involve_tendon::refuse`, 87 sites before, 93 after) and
the start checks (`CheckError::refuse`) to the same form, held by
`refusal_form.rs` in both crates, and `an_adjustment_followed_leads_to_a_scene_that_reads`;
AK.13b's table lists the 9 rows whose words moved after (no path,
expected, found or exit status among them). The fuzz corpora keep every
refusal reachable (29 seeds for the rules no mutation reached).

### The lay as text and as a drawing (item 9; rungs AK.11, AK.12, AK.13b)

`involve check SCENE --lay` prints each route's nodes' places, each
segment's length, rest length and tension at rest, and each contact's
gap, as a table or under `--json`, so an agent inspects a scene with no
browser. "At rest" is the run's frame 0 (Q9 (a), no static solve),
tested equal to `tendon.npz`'s first row and to the viewer's lay bit for
bit on every docs example. Under `--lay` the design check is not run and
stdout is the lay or nothing; `--lay --design` is refused (64); a scene
with no tendons says so and exits 0. `--lay-svg FILE` writes the lay as
three orthographic views (front, top, side, third-angle), cords as
polylines in world metres, curved nodes' circles under exact affine
transforms, each view's label sized to its own view; no raster (a static
binary). An option given as the file (`--lay-svg --json`) is refused by
name (64).

### The manual (item 10; rung AK.13)

`docs/building-scenes.md`'s step 8 derives the post's guide with
`involve guides` (the command, its stdout and stderr), trims the cylinder
to the scene's band, and shows the hint a millimetre off; the page quotes
`make_post.py`'s own print of the deflection, `4.518e-06`, held by
`docs_examples.rs`.

### The close (rung AK.14)

README.md gains its `involve guides` and `involve schema` sections beside
`involve limits`', and its quoted mass refusal ends with its adjustment
(910c758b); step 8's deflection paragraph and `docs/model.md`'s overrun
quote rewrapped (5d206951). Version 1.25.0 (the workspace, `Cargo.lock`
and `fuzz/Cargo.lock` by `cargo update --workspace --offline`, 13 and 10
entries, the workspace's own crates alone; cfcae667). The eight examples
packed again (8 of 8 moved by their manifest's stamp).
`tools/run_examples.sh` after the bump:

```
capstan.isim                         19050 bytes  moved
drum.isim                            70302 bytes  moved
faults.isim                          20547 bytes  moved
hang.isim                            13807 bytes  moved
shapes.isim                          14223 bytes  moved
sheath.isim                         567907 bytes  moved
stop.isim                            10988 bytes  moved
twisted-string.isim                 307862 bytes  moved
total of the runs                 13167921 bytes  108 runs; 208 of 208 files new or moved
```

A second run moved 0 of 208; `examples/README.md` unmoved (3d7cef9d).
`tools/gen_format_docs.sh` moved `docs/cli.md` alone (its version;
61c0cdf7); `scene-format.md`, `scene.schema.json`, `limits.md`,
`viewer.md`, `protocol.md` and `tests/limits_keys.txt` unmoved.
`tests/runtimes.csv`'s AK.14 row: AK.4's measure again (245d88d2).

### What moved

No golden byte. Every rung's `regen-golden --dry-run` that ran printed
`0 of 232` and `moved: 0 of 32 files` against binary_commit
313fde596183: AK.1 at b72cf7f5, AK.2 at 4babcc68, AK.3 at b1c8f293, AK.4
at 73b8117d, AK.5 at 0d604a77, AK.6 at 20697e6a, AK.7 (its second
attempt), AK.9 at b3a50ce2, AK.10 at 2241c388, AK.11 at a74d2d10, AK.13b
at b06245a4 (AK.8, AK.12 and AK.13 touched no writer), and the close:

```
regen-golden: rung AK.14, binary .../target/release/involve (5d2069513bae), 58 golden runs in 17.8 s, 8 smoke runs in 0.8 s
cause: the close: version 1.25.0, pages and examples, no code
  the digests file's entries that change: 0 of 232 (old binary_commit 313fde596183, new 5d2069513bae)
  moved: 0 of 32 files
```

The shipped runs moved by their version stamp alone. Refusal words moved
where AK.9, AK.10 and AK.13b's tables say, each prefix unchanged.

### Known limits and costs

- **Recall over the reference set's oracle guides is low**: of 1082
  guides the reference scenes give, `involve guides` prints a match for
  99 (9.1 %) at the inferred deflection and 171 (15.8 %) at the scenes'
  5e-7 m (held as a floor by the full tier's
  `the_reference_scenes_guides_recall_by_kind`): apertures 12 of 12,
  bores 22 (52) of 257, cylinders 6 (51) of 237, faces 50 (35) of 452,
  rims 9 (21) of 66, edges 0 of 28, helices 0 of 30. The reference meshes
  are freely tessellated exports: most of their curved surfaces are one
  smooth region with blends that is no single extrusion. A printed guide
  still passes the judge; what is lost is recall.
- **A `rim` on a cylindrical `surface` is not fitted**: a rim is printed
  only where a bore meets a plane face; a rim whose surface is a
  cylinder waits for a patch batch.
- **The helix's crest is not fitted** (Q10 (a)): `crest`, `crest_z0` and
  `crest_z1` are never printed; the groove's tube is, and the land
  between turns counts as unfitted. Blade grooves (vertices at chord
  midpoints) and the reference drums (r4's hub one region of 75,203
  facets) print no helix. A groove's sagitta enters the inferred
  deflection (T2's drum 1.7e-9 to 8.66e-6 m).
- **The smallest fitted lead** is `span / (1 - width / pitch)` (0.0023642
  m on the ladder coil's three coarse chords); a **steep lead** (above
  about 0.0058 m on a 0.005 m drum, a lead angle over about 0.18 of a
  turn per circumference) was seen to print no helix at some leads, and
  that bound is not measured.
- **No fillet or torus is fitted on any shipped or reference mesh**: a
  CAD blend that runs round a corner is one smooth region that is no
  single extrusion and stays unfitted (0 of the oracles' 28 edges). The
  ladder's fillets and tori fit; past 1024 chords a fillet is faces.
- **A coarse part about 1 m across is withheld whole** by
  `fit.patch_samples_most` (2^24): a 24-sided cylinder of radius 1 m and
  height 0.5 m infers 8.555e-3 m, its side would take 34.9 M first
  samples and each cap 69.9 M, and only its two edges print.
- **A hexagonal prism's caps are withheld** at the inferred deflection:
  their least rectangle (Q5 (a)) spans off the mesh, while the six sides
  print as six faces (Q3); with `--deflection 1e-3` all eight print.
- **A box with a T-junction, or any mesh not closed, is offered no
  `shape`**; the offer is for a whole mesh that is one cylinder or one
  box only (43 of the 73 valid example and fixture meshes).
- **`--lay` prints cords and contacts only**: point springs and force
  laws are left to the viewer.
- **The hint** reads the guide's kind and place, not its angle ranges;
  it names kept patches only.
- **The schema** carries four relational rules as the reader's
  (`CHAIN`, `PIN_GAP`, `AXES_PARALLEL`, `CLEARANCE`), and a size limit
  at the top only.
- **The fitter's memory** on mk2's B is about 1.2 GB peak resident:
  recorded, not budgeted (the performance batch takes it).

### What waits

- A `rim` on a cylindrical `surface` and the helix's crest, both for a
  patch batch (the plan's item 5 decision), with grooves whose vertices
  sit at chord midpoints and free sweeps.
- The steep-lead bound, measured.
- `--lay`'s springs and force laws.
- The fitter's recall on freely tessellated exports (a mesh-wide noise
  estimate; blends round a corner).
- The run budgets' drift AK.4 measured (mk2_cycle +4.33 %, r4_stroke
  +3.95 %, within their `fail_over` of 5 %).

## 1.24.0 - a run that finishes, and says what it gave up (tag `involve-v1.24.0`, 2026-12-14)

The batch "a run that finishes" (rungs AI.0-AI.12, AI.11b among them).
In a maker's words: **a run that finishes, and says what it gave up.**
A tester who built mechanisms from the docs alone filed fourteen reports
whose run stopped with "the step does not converge" part of the way in
(GitHub #10 to #31; 1.23.1 named each stop's row, "What waits" there).
For a maker on a first run, a stop after seconds of computing is the
costliest outcome the tool has. The owner decided on 2026-12-10 that the
engine gives an answer on the first run without tuning, with the
accuracy it gave up stated, rather than stop. Involve keeps the rigid
problem: most stops were defects of the step, and each was fixed rigidly
(each row's tolerance in its own units, the determined-row rule, one
patch for coplanar contacts, a point let go at its face's border, a
coarse gap row taken at float64's floor). Where Coulomb friction has no
rigid answer (the Painleve class: a jam, a free part on two friction
faces), the step is solved again with the friction rows regularized, as
the other engines solve every step (MuJoCo's soft constraints, Drake's
SAP, ODE's CFM), and the run counts it, marks it, shows it and reports
the creep it allowed. `tendons.settings.strict` restores the stop.

Of the 32 scenes the triage counted as stopping on 1.23.1 (each report's
minimal, scene and twins, #15's lever-heavy twin among them), 21 finish
rigid at 1.24.0, 7 finish through the fallback (each stopping under
`strict`, the largest creep 2.25e-7 m), and 4 still stop, both attempts
named (below, "What waits" and "Known regressions"). No golden byte
moved but AI.6's named move (10 of 232, AI.0's list in advance). One new
scene field (`strict`, scene version 18 where a scene gives it); no new
endpoint or parameter; one new event (`friction_regularized`), one new
limits key (`solver.soft_creep`), new summary.md and stdout counts.

### The audit (rung AI.0)

AI.0 re-ran every stopping report's exhibit on 1.23.1 (55 scenes and 29
one-field probes, with `INVOLVE_TELEMETRY`) and classified each stop
before any remedy, its row's builder by file and line, into three bins:
**(a) tolerance scaling** (a row's band that does not scale with the
step, the mass or the row's units: #17, #25's pin side), **(b) redundant
rows** (rank deficient but solvable: #10, #14's Coulomb side, #15, #20,
#22, #23, #29's minimal), **(c) no rigid solution** (#19, #21), and the
**borders** (#18, #25's faces, #29's far minimal). #22 was moved from
(c) to (b). It probed each remedy with `regen-golden --dry-run` in a
throwaway copy and named the golden files each would move before any
code: the per-row gam 10 of 232 and 2 of 32 smoke files
(`L5/cycle_horizontal` x3, `L5/push_mu0` x3, `L5/stroke_lock_shim` x2,
`T2/r4_broken` x2; smoke `T2/r4_broken` x2), the determined-row rule,
the coplanar merge and the borders none. It derived the transition
velocity (below) and found that no capstan node row is among bin (c)'s
friction rows, so the fallback leaves node rows out (the owner's Q3).

### The fallback: regularized friction (items 1, 2, 3 and 5; rungs AI.1, AI.2, AI.4)

The step tries the rigid solve as before, halving and rescuing as
before. Only where a leaf's rigid solve and its rescue both fail at the
halving's floor does `Solver::regularize` solve that step again from the
same start with every box-form friction row (a joint's, a contact's
tangent pair as a disc, a law's friction, a coupling's loss; a capstan's
node rows stay rigid) on the smooth law `f = -B v / sqrt(v^2 + v_t^2)`
with its analytic Jacobian (AI.1, f3ef3c1e; each row kind's columns held
to a central difference in `soft_tests.rs`). It is counted in
`Counters::regularized`, and a run a regularized step has solved is
armed (the soft solve also at the rescue's depth): on #21's and #22's
minimals, armed 1.63 s and 0.30 s, unarmed over 300 s and 17.0 s (AI.2's
decision rule, measured before; e6d96f73). A regularized step that fails
too stops the run as before, the message naming both attempts:

```
... the step does not converge at h = 3.91e-07 s: its worst row is ...; nor does its regularized step (every friction row on the smooth law): its worst row is ...
```

A scene whose rigid step never fails at the floor is decided as before,
to the byte: no golden run, docs example, smoke run or ladder case but
the fallback's own regularizes a step (`regularized.rs`).

**v_t is derived, not tuned** (decision 3, the owner's Q2). A stuck row
on the smooth law creeps at `v_t s / sqrt(1 - s^2)` under a load at the
share `s` of its bound, so over the run's duration T it creeps at most
`v_t T` at its farthest point while `s <= 1/sqrt(2)`. Held below what the
outputs resolve, `v_t T = SOFT_CREEP`, and `v_t = SOFT_CREEP / (lever T)`
in a row's own units (a hinge's through its lever, a contact's at its
drawn point). `SOFT_CREEP` is `solver.soft_creep` in `involve limits`,
1e-6 m, the constant `STOP_PAST` (Q2 named `MESH_FIT`, whose value is the
same 1e-6 but a unitless share; AI.4's D5 took the length). One
expression, `Soft::vt`, computes it; T is the run's duration, never
under one step (`Solver::soft_span`, AI.1's verifier's note 10).

**Counted, shown, never silent** (decision 2; AI.4, a1a174a0 to
a5550ada). summary.md, after the rescue's line and only where a step was
regularized:

```
851 steps solved with friction regularized at v_t = 1e-05 m/s (at a row's farthest point: 1e-06 m over the run's 0.1 s, each row's v_t that over its lever)
largest creep under the regularized friction: 2.25e-07 m at the farthest point of the contact friction row of contact "cup_floor" (bounded by 1e-06 m while a row's load is within 1/sqrt(2) of its bound)
```

stdout's count line gains `, N regularized`; events.csv gains a
`friction_regularized` event at the first such step, naming the row it
softened and `v_t` (`0.057682,friction_regularized,Disc,row=contact_friction contact=cup_wall v_t=1e-05`);
the viewer says, marks and selects it as it does `loop_singular` ("contact
cup_wall's friction regularized: the step had no rigid answer, on
Disc"; `ui/e2e/regularized.spec.ts`), and an event with no row reads "a
step regularized: it had no rigid answer" (AI.12, AI.4's verifier's note
2). A row's creep is its slip at its farthest point summed over the
regularized steps on which the smooth law held it short of its bound by
more than `newton_tol` (a row at its bound slides as Coulomb's would).
`docs/model.md`'s new section "Regularized friction" states all of it,
with its Proved by.

The bin-(c) ladder cases (AI.2), each red before the fallback and green
after, each held seated or held within the creep bound, its energy
balance closing, its regularized count above zero: `soft_cup` (#21's
free disc on two friction faces of a hinged cup: 851 regularized steps,
creep 2.25e-7 m) and `soft_jam` (#19's ratchet wheel driven into its
law's face past the jam angle: 1 step, creep 1.25e-8 m; its friction at
a convex knot of the table rides the row the step enters, 6bc1137a).
`soft_dead_point` (#22) was AI.2's third and went at AI.7, whose rule
settles #22 rigidly. `soft_jam_envelope.rs` holds the jam across its
named loads, frictions and frame rates; AI.2's 17 pinned stopping
frictions (1.28 to 9) all run since AI.6's per-row gam, so the pinned
list and every page sentence it proved went (0554e5e4), and AI.12 took
out the last, #19's ceiling sentence in "Where the step cannot settle
them yet": #19's own exhibits finish (below).

### `strict` (item 4, rung AI.3)

`tendons.settings.strict`, a bool, default false (261d4dd6, b189b102):
read `true` or `false` only (null, a number, a string, a list or an
object refused by name at `tendons.settings.strict`), written back only
where a scene gives it, and a scene that gives it written as version 18
(`STRICT_SCENE_VERSION`), so 1.23.1 refuses it by its version; every
scene without it reads and writes as before (`looks.rs`, `fixtures.rs`,
the oracles). Under `strict` the fallback is not tried and the stop
says so:

```
...; the regularized fallback was not tried: the scene's `strict` (tendons.settings) is true, the rigid verdict (left out or false, the step is solved again with every friction row regularized, and counted)
```

Its `validate::LIMITS` row, 12 inputs in the `scene_json` fuzz corpus,
`STABILITY.md`'s words (69 range bounds) and `crates/scene/tests/strict.rs`
came with it. No committed scene sets it.

### The energy walk books the switch (item 7, rung AI.3)

A regularized step is a change of model at that step (3b59d6bc): the
ladders' energy walk books it from the frame after it, the scene's
contacts' `mu N` times `solver.soft_creep` times the step over T, read
from the run's own `solver.regularized` telemetry, in two new columns;
a run named in `REGULARIZED` with no soft step fails it. Gravity's work
on a body at rest rounds one ulp a step (`weight_rounding`, decision
rule E3). `docs/model.md`'s "The energy balance" says the answer near
such a step is the regularized one. The term covers contact rows: no
case names a joint's, law's or coupling's (a documented limit).

### The WARNs at the lay (item 6, rungs AI.5, AI.6, AI.7, AI.8)

The five WARNs 1.23.1 put before the fallback each end, since AI.5
(bbabc745, 411a3c45), with what the run does there and
`tendons.settings.strict`, following the scene's own setting: a stall in
friction rows (the holding jam, #19; the friction faces, #21) "takes the
regularized fallback ... its answer near that step the regularized one
... `tendons.settings.strict` true withholds the fallback and stops the
run there instead"; a stall in normal rows (the coplanar pads, #23; the
handover, #29) "leaves these normal rows rigid, so the run can still
stop here". Two WARNs were **retired**, since a finding that predicts a
stop the step no longer makes is a wrong finding (#30's lesson): AJ.10's
**pin or slot laid open beside a law** (#25's pin side; c33decc8, AI.6's
ruling 2 (d)) and AJ.8's **loop at a dead point with friction** (`loop
PINS: friction of ELEMENT`, #22; 9e43f038, AI.7's ruling 3), each scene
now running rigid. The coplanar and handover WARNs leave unwarned what
the patch settles (33db8eef), and fire on what it leaves apart. No WARN
of the family fires on a docs example or a ladder case but the
fallback's two (`soft_cup`, `soft_jam`), each on its own issue's scene.

### Bin (a): each row's tolerance in its own units (item 8, rung AI.6)

Every stop's, contact's, loop's, coupling's and law's row read its gap
over one gam, `h^2 / max(m)`, the heaviest coordinate's: a light gear
beside a heavy one read its band in the heavy one's units, and stalled
(#17's coupling `second`; #25's law `esc_fixed`). Each row now reads its
own, `gam_row = h^2 / m_row`, the mass the row moves seen along it
(de258c65), in the solver and at the monitors' event rule. Ladder cases
`coupling_idle_band` (#17) and `law_pin_lay` (#25), red at cf3a320a,
green after. The named golden move, AI.0's list and nothing else
(65fc3c91):

```
regen-golden: rung AI.6, binary .../target/release/involve (313fde596183), 58 golden runs in 17.5 s, 8 smoke runs in 0.8 s
cause: per-row gam: each row in its own units, GitHub #17
before: out/golden/411a3c45e14a/golden (232 of 232 files are the digests file's, binary_commit 5c2a8c3bf4a0; 0 differ)
  L5/cycle_horizontal          summary,tendon,trajectory q  2.35e-12  tension   4.48e-8  steps 4540, halved 10, Newton 13993 -> 14206
  L5/push_mu0                  summary,tendon,trajectory q  2.38e-14  tension   1.66e-8  steps 1071, halved 1, Newton 2153 -> 2154
  L5/stroke_lock_shim          tendon,trajectory        q  2.22e-16  tension  1.95e-10  steps 10300, halved 0, Newton 25884
  T2/r4_broken                 tendon,trajectory        q  1.30e-27  tension         0  steps 25, halved 0, Newton 42
  moved against the previous outputs: 10 of 232 files, 4 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662319
  the digests file's entries that change: 10 of 232 (old binary_commit 5c2a8c3bf4a0, new 313fde596183)
the smoke subset
  T2/r4_broken                 tendon,trajectory        q  1.30e-27  tension         0  steps 25, halved 0, Newton 42
  moved: 2 of 32 files
```

(313fde59 is de258c65's tree, under the commit's name before its message
was rewritten to cite exhibits by number; the digests file names the
binary by it.) 28 ladder runs moved with it (dd858618; the examples'
bound raised to `EXAMPLE_RUNS_MAX_BYTES` = 16 * 1000 * 1000, as ruled).
`docs/examples/18-cam`'s `law_reaction` claim holds within `newton_tol`
(1e-8 N m), the tolerance of the cam's own row (measured 2.67e-9 N m;
4161f0ad). `docs/model.md`'s "The step" says what a row's scale is.

### Bin (b): the determined-row rule (item 8, rung AI.7)

AF.6's `loop_determined` and U.4's held-downstream split are one rule
(c61462bb, `solver/determined.rs`): a box friction row whose rate the
other engaged rows already fix (a joint's, a loss row on a free
coordinate, a contact's tangent) is not a stick row of its own but takes
the force that rate leaves, so a stuck row no longer repeats a rate and
the step no longer takes a least-norm direction or stops where the load
moves. An engaged contact's stuck tangent is judged before the joints'
drags (a pressed contact is where a mechanism holds; 8278ed0a), and a
determined row at rest within float64's floor of its rate is at rest.
Ladder cases `contact_drag_held` (#20), `contact_latch_trip` (#15),
`dead_point_rub` (#22) and `coupling_brake_rest` (#14's Coulomb side),
each red before and green after; regen-golden 0 of 232 and 0 of 32. Two
event values moved, as the rule's consequence (no golden):
`coupling_backlash`'s catch force and `contact_pin_slot`'s re-close
normal; `docs/outputs.md` states the new values, and the monitors' band
test reads `run::coupling_edge_tol` (1931105f).

### Bin (b): coplanar contacts as one patch (item 8, rung AI.8)

Contacts on one body pair whose normals are parallel within
`patch_parallel = solver.gap_hold / max(reach, PATCH_POINT)` and whose
found points lie on one plane within `PATCH_POINT` (`solver.stop_past`)
are solved as one patch (93f0580e): one normal row engaged at the load's
centre, the plane's two tilts, and one friction pair there, plus a
torsional row about the normal through the centre where the points
spread (its bound the members' `mu_i lk_i` times their arms, MuJoCo's
`condim` 4 the prior art), each judged stuck or slipping as a box. The
friction is split by the members' own bounds (`mu_i lk_i / sum mu_j
lk_j`, 5deb4e6b), and each member's box read along its own face's
tangents: a member turned by theta has on the lead's axes the box `mu
lam / (|cos theta| + |sin theta|)` that fits inside its own, and where
that refuses the stick each member takes its own contact's rows (7449a207;
at one point, only where the turn gives up more than `newton_tol` of
the member's bound, 39c03b4b). A patch whose solution leaves a member off
the plane, or the load's centre outside the hull, is solved again
without it, and a member carried past its face's border at a handover
is held open. summary.md: `N solves again of a step with coplanar
contacts on one patch: R with a member past its face's border held
open, S with each contact on its own rows`; stdout `, N patch
re-solves`. Ladder cases `contact_coplanar_four` (#23),
`contact_coplanar_handover` (#29), `contact_coplanar_twist`,
`contact_coplanar_mixed_mu` and `contact_coplanar_frames`, each red
before; a solver-level test of the one-point patch with a turned member
(AI.12, AI.8's verifier's probe G: held past the patch's box, 1.0455 N,
to the members' own, 1.6004 N, red with the branch taken out). The
verifier's probe A's largest excess over a pad's own box is 9.7e-9 N,
within `newton_tol` (AI.8's report wrote about 1.1e-8 N). regen-golden 0
of 232 (no golden scene has a contact).

### The borders (item 8, rung AI.9)

A step that does not converge carrying a loaded point (a face's `point`,
closed, loaded, not a patch member) past its face's border is split at
the crossing, found by 64 bisections of the share along the start's
relative velocity on the face's own extent test, as `law_split` splits
at a crest (0d8218f6, `solver/border.rs`, the owner's Q5 (a)); each part
one halving deeper. A point within `SPLIT_LEAST` of the scene's step of
its border at a step's start is let go there: held open while less than
`solver.stop_past` in front of the plane. At the halving's floor a
crossing farther in is let go over the whole step. A step that solves is
never split, and a remainder step that solves with the point at the
corner is taken as it solved. summary.md's split line names a border
split; a new line `N loaded points let go at their face's border: C at
the crossing located, R over a whole step at the halving's floor`;
stdout `, N let go at a border`. On the three exhibits: #18's minimal 1
split and 1 let go at the crossing, its scene 1 let go, none over a
whole step (and no exhibit or case of the batch reaches the whole-step
release; `border.rs` says why). The counter of whole-step releases is
`Counters::border_floor_releases` since AI.12 (AI.9's verifier's note
7). Ladder case `contact_border_drop` (#18's minimal), red at 39c03b4b,
green after; regen-golden 0 of 232.

### A coarse gap row at float64's floor (rung AI.11b)

AI.11's re-run found #28's full scene (exhibit 0032), which ran on 1.23.1,
stopping from AI.6 on: its dog's contact row on a heavy output, a gear
turned tens of radians, read over its own small gam, resolved no finer
than `newton_tol` (a found point's double near 0.022 m over gam is 3.2e-8
N, and the coordinate's, 7e-15 rad at 60 rad times its 0.013 m lever,
4.3e-7 N). A stop's and a contact's gap row now counts each coordinate's
double times the gap's rate on it (`coord_reach`, `contact_reach`), and
a stop's, contact's or loop's row coarser than `newton_tol` over its own
gam is accepted at float64's floor on a step whose Newton stalled, at
any depth, every other row under `newton_tol` (b25eb26c, 9e528a02). #28's
scene runs again (150000 steps, 0 halved, 0 rescued, its events those
of 1.23.1). Ladder case `contact_dog_catch`, red before and green
after; `floor.rs`'s far stop is taken at its step (095b96ae).
`coupling_brake_rest`'s shipped run moved in its last digits.
regen-golden 0 of 232.

### The invariant tester (item 9, rung AI.10)

`crates/involve/tests/invariants.rs`'s `random_scenes_keep_the_invariants`
(the full tier): **seed 20261214, 500 scenes** from `involve-testkit`'s
`scenegen` (splitmix64, no dependency; seven productions: belt, gears,
hang, lift, press, spring slide, swing), each valid, run at h, h/2, h/4
and under a load of half `newton_tol` on a body of each module where it
has a lever, and held to five invariants that need no known answer: the
energy balance; a closed cord's rest length and material coordinate;
every loss term shrinking under step refinement; events consistent with
gaps and the solver's tolerance; and the metamorphic check (forces
within `newton_tol` change no event, and every perturbed run moves). All
500 hold; the **allowlist is empty** (Q4 (b)), so no exhibit was filed.
Its cost is a step count, not a wall time: `tests/budgets.toml`'s
`[steps.invariants]`, 8,058,418 steps measured against a budget of
8,310,143 (the nominal 8,058,320 times 1 + RHO / 4), printed with
whether it moved. Seeds 1 to 3 at 1000 scenes each fail none since the
bounds gained their derived terms (a lightly damped cord's share
`z^2/((2+z)(4+z))`, a slip onset's lag). `each_invariant_fails_on_its_defect`
holds each invariant to its own defect in the fast tier.

### The exhibits after the batch (rung AI.11, AI.11b)

| outcome at 1.24.0 | scenes |
|---|---|
| finishes rigid (a defect, fixed) | 21: #14's minimal; #15's minimal, scene and lever-heavy-mesh; #17's minimal and scene; #18's minimal and scene; #19's attempt1; #20's minimal, minimal-own-drag and scene; #22's minimal and scene; #23's minimal, mu0 and scene; #25's minimal and scene; #29's minimal and minimal-far (7 at AI.6, 7 at AI.7, 5 at AI.8, 2 at AI.9) |
| finishes through the fallback (no rigid answer; `strict` stops each) | 7: #10's minimal (31 steps, creep 1.04e-7 m), #19's minimal (1), scene (2) and fine (2), #20's contact (1), #21's minimal (851, 2.25e-7 m) and scene (282) |
| still stops, both attempts named | 4: #10's scene, #25's faces side, #29's scene, #15's lever-heavy twin |

#28's full scene, which ran on 1.23.1, runs (AI.11b). #21's control
finishes through 281 regularized steps (a control, not counted).

### The close (rung AI.12)

The minors of the batch's verifiers ruled to the close: the
`friction_regularized` event with no row (0a217b8a); `fallback.rs`'s
test doc (e60a6aef); regen-golden's bookkeeping line names no goal
(b2dd40a0); the counter's rename and `border.rs`'s reason no test
reaches the whole-step release (a4e00e3e); the invariant tester's count
printed beside `measured_steps` (2ea3c893); README's design-check table
(0f3c6c70); `involve limits`' `floor_ulps` line (ea4f871d); model.md's
#19 ceiling, the loops' coarse rows, the border remainder and a
re-wrapped paragraph (157c257a); the turned-member test (f2d5e31c).
Version 1.24.0 (the workspace, `Cargo.lock` and `fuzz/Cargo.lock` by
`cargo update --workspace --offline`, 13 and 10 entries, the workspace's
own crates alone; 51982d2e). The eight examples packed again (8 of 8
moved by their manifest's stamp; capstan, hang, stop and twisted-string
a byte longer). `tools/run_examples.sh` after the bump:

```
capstan.isim                         19052 bytes  moved
drum.isim                            70301 bytes  moved
faults.isim                          20546 bytes  moved
hang.isim                            13806 bytes  moved
shapes.isim                          14222 bytes  moved
sheath.isim                         567908 bytes  moved
stop.isim                            10988 bytes  moved
twisted-string.isim                 307861 bytes  moved
total of the runs                 13167928 bytes  108 runs; 208 of 208 files new or moved
```

A second run moved 0 of 208; `examples/README.md` unmoved (74a67937).
`tools/gen_format_docs.sh` moved `docs/cli.md` alone (its version, and
the worked session's capstan a byte longer, 771 B; 133a063d);
`scene-format.md`, `limits.md` (moved at ea4f871d by the `floor_ulps`
line), `viewer.md`, `protocol.md` and `tests/limits_keys.txt` unmoved.
`tests/runtimes.csv`'s AI rows: the ladders target at each AI rung's last
commit, each tree by `git archive` with a fresh target, timed one after
another (AI.1 11.3 s to AI.11b 25.6 s; 1.23.1's tag 10.8 s in the same
configuration; f044c78c): the batch's fifteen ladder cases and the
energy walk's alone runs of the regularized cases more than double it,
AI.8's coplanar cases the largest step (18.1 to 24.7 s).

### What moved

One named golden move, AI.6's (above). Every other rung's
`regen-golden --dry-run` printed `0 of 232` and `moved: 0 of 32 files`:
against binary_commit 5c2a8c3bf4a0, AI.0 at 8e85ba88 (the base), AI.1
at f3ef3c1e, AI.2 at 6bc1137a and 1896e6ca, AI.3 at a6872ecc, AI.4 at a5550ada, AI.5
at 411a3c45; against 313fde596183 (AI.6's), AI.6 at c9cdd580, AI.7 at
ac7a44f3, AI.8 at 39c03b4b, AI.9 at a3f45212, AI.10 (no writer
changed), AI.11 (no commit), AI.11b at ed457cc5 (its gate's golden
tests), and the close at f044c78c (the version bump, the examples, the pages and the
runtimes in it):

```
regen-golden: rung AI.12, binary .../target/release/involve (f044c78c2bdd), 58 golden runs in 18.6 s, 8 smoke runs in 0.8 s
cause: close
  the digests file's entries that change: 0 of 232 (old binary_commit 313fde596183, new f044c78c2bdd)
  moved: 0 of 32 files
```

The shipped runs that moved, each a named change: AI.2's three fallback
cases new (`soft_dead_point` removed at AI.7); 28 ladder runs at AI.6
(dd858618); AI.7's four cases new and the moved event values (f3b0cd8e,
ebda05fa); AI.8's five cases new, and three runs' summary.md by the
patch line (3805528d, e6913383, d98aa62b); `contact_border_drop` new
(a3f45212); `contact_dog_catch` new and `coupling_brake_rest`'s last
digits (63f71fb0); every shipped scene and run by its version stamp at
the close. New: the scene field `tendons.settings.strict` (version 18);
the limits key `solver.soft_creep`; the event `friction_regularized`;
summary.md's regularized, patch and border lines and stdout's counts;
the counters `regularized`, `patch_splits`, `patch_releases`,
`border_splits`, `border_crossings`, `border_floor_releases`; the
telemetry events `solver.regularized` and `solver.border`; fifteen ladder
cases (85 to 100). Retired: two WARNs (above).

### The issues

| issue | what | fixed by | on GitHub |
|---|---|---|---|
| #10 | a self-locking worm's turntable | the fallback (its minimal, 31 regularized steps) | open: its scene still stops |
| #14 | a brake's stop, Coulomb side | 8278ed0a (AI.7) | closes |
| #15 | a lever held three ways | de258c65, c61462bb | closes (its lever-heavy twin a known regression) |
| #17 | gears at their bands' edges | de258c65 (AI.6) | closes |
| #18 | a pin past its ramp's border | 0d8218f6 (AI.9) | closes |
| #19 | a pawl past the jam angle | the fallback (1 or 2 regularized steps) | closes |
| #20 | a head pressed, a drag behind a coupling | c61462bb (AI.7) | closes |
| #21 | a free part in a two-face cup | the fallback (851 and 282 steps) | closes |
| #22 | a crank-rocker at its dead point | c61462bb (AI.7) | closes |
| #23 | four coplanar pads | 93f0580e (AI.8) | closes |
| #25 | a pin beside a held law; faces | de258c65 (pin side) | open: its faces side still stops |
| #28 | a gearbox's dogs (the full scene, again) | b25eb26c (AI.11b) | stays closed |
| #29 | a can handed between faces | 93f0580e (minimals) | open: its full scene still stops |

### Known regressions

- **#15's lever-heavy twin** (exhibit 0019's `lever-heavy`, a scene the
  report's author built beside the minimal) ran on 1.23.1 (9014 steps)
  and stops at 1.24.0 at 0.375000 s on contact "trip", both attempts
  named. The cause (AI.7's diagnosis): the dog's touch lands within a
  window from 2e-13 m outside to 1e-11 m inside a step's end while the
  lever is seated on its stop; the stop's row and the trip's normal row
  are then redundant and inconsistent on the lever's one rate, and the
  semismooth step has no pivot to open the stop. AI.6's per-row gam
  moved the seat by about 1e-12 m and with it the side of the step the
  touch lands on (the same window exists on 1.23.1 at a shifted offset);
  the twin with its dog moved 1 um either way runs. The remedy, a
  redundancy-aware active set for normal rows, is a later batch's.

### Known limits and costs

- **The creep bound holds while a row's load is within 1/sqrt(2) of its
  bound**; nearer the bound the smooth law creeps faster
  (`v_t s / sqrt(1 - s^2)`). A row at its bound within `newton_tol` is
  booked as sliding, not creeping.
- **A row's lever reads some of a body's points**: its radius of
  gyration and its stop faces, not its cord nodes or contact patches.
- **The fallback regularizes friction rows only**: a stall in normal
  rows (redundant normals not on one patch, a cylinder handed between
  two body pairs) still stops, both attempts named.
- **The energy walk's soft term covers contact rows**, not a joint's,
  law's or coupling's friction.
- **#19's jam holds on its case and the envelope's named variants**; the
  hold depends on the phase at which the wheel arrives at the knot.
- **The patch's blend costs least-norm directions** where a patch with a
  turned member, or a sliding patch, hands its members their own rows:
  the mixed-mu probe 1.87 s against 0.56 s before the patch; #23's full
  scene 14,961 least-norm directions where it took 106. Recorded, not
  budgeted; the performance batch after 1.25.0 takes it as a baseline.
- **A coarse gap row spends its Newton budget** before it is accepted at
  the floor: #28's full scene takes about 71 s where 1.23.1 took 10 s.
- **A point within `SPLIT_LEAST` of a step of its border is let go at
  the step's start**, up to `SPLIT_LEAST h |w|` early (3.9e-9 m on #18).
- **The viewer shows the fallback's event**, not the patch's re-solves or
  the border's let-go (summary.md and stdout count both).

### What waits

- **#10's full scene**: a self-locking worm lowering the load it
  overhauls has no rigid answer below a step of about 6e-5 s (a negative
  effective inertia), and its regularized step fails too; the energy
  walk's soft term for loss and joint rows comes first.
- **#25's faces side and #29's full scene**: a cylinder band handed
  between faces of two body pairs, which neither the point split nor the
  same-pair patch takes.
- **#15's lever-heavy twin** and the redundancy-aware active set for
  normal rows.
- **#19's jam at a load or friction no variant names**: an impulse in
  the law's normal rows.
- The invariant tester's allowlist is empty; nothing waits there.

## 1.23.1 - fixes after the viewer batch (tag `involve-v1.23.1`, 2026-12-13)

The batch "fixes after the viewer batch" (rungs AJ.0-AJ.14), a patch: no
new capability, kind, scene field, parameter or endpoint. In a maker's
words: **a stop that does not converge says which row failed; a check
passes only what the run runs; a design check WARNs where the step
cannot settle a lay yet, and no WARN predicts the run.** Twenty-two
reports from a tester who built mechanisms from the docs alone (GitHub
#10 to #31) all still reproduced on 1.23.0 (rung AJ.0 re-ran every
minimal scene: each stop and refusal to the triage's digit). Fourteen
are stops of the rigid step, the work of goal-v1.24.0 (below, "What
waits"); the rest are defects a maker meets before or beside the step:
a monitor in the wrong unit (#11), a refusal wider than its reason
(#16), a check that passes what the run refuses (#24), a friction bound
that leaves a contact out (#27), a design check that refuses a working
clutch (#28), two WARNs that predict a run they cannot (#30), an event
written by the gap alone (#13), a roundoff knot (#12), and the docs
items (#26, #31). Each cause was located to its file and line in the
triage, and each fix is small.

What did not move: no golden byte (`regen-golden --dry-run` printed 0
of 232 files and 0 of 32 smoke files at every rung and at the close,
the release's one named move, #27's, included: no golden run has a
contact pressing a world slide or a screw with `mu`), no scene field
or scene version (every scene reads and writes as 1.23.0 wrote it), no
viewer response (the 150 hold; `ui/` gained a test and a comment), no
protocol, no limits key, no budget, and no dependency (the lock files
move by the workspace's own crates alone). Two shipped runs moved by
#13's rule (below), and every shipped scene and run by its version
stamp at the close.

### The base and the audit (rung AJ.0)

AJ.0 re-ran each report's minimal scene with 1.23.0's binary (folder
0014 is #10, and #N is 0014 + (N - 10)): every stop at the triage's time
(#10 0.201450 s, #12's probe 0.688030 s, #14's minimal 2.647939 s
and its full scene 0.485150 s, #15 0.088500 s, #17 0.145240 s, #18 0.866026 s, #19 0.000526
s, #20 0.400000 s, #21 0.057682 s, #22 0.002700 s, #23 0.350303 s, #25
0.000014 s, #29 0.143010 s), #11's `motor_stall` at 0.3 s on a travel of
0.0185 m/s against a threshold of 1.5 rad/s, #13's 4254 law events, #16
refused by check and run, #24 passed by check and refused by run, #28's
REFUSE. No stop's message named a row. Its query for #27 found no
golden or shipped run with a contact on a world slide or a screw with
`mu` (17 such joints; the one contact on them is in the fuzz root
`every_display`, which no run ships), so #27's fix was predicted to move
0 of 232 before any code, and it moved 0.

### The stop names its row (item 1, rung AJ.1; every stop)

`the step does not converge at h = H s` said only `h`; the solver
already knew the worst row. The message keeps 1.23.0's words and adds
the row's kind and element by the scene's names, its residual, and
whether it sat at float64's floor (4f9dbb59):

```
t = 0.0885 s: the step does not converge at h = 3.91e-07 s: its worst row is the contact friction row of contact "latch", residual 0.0198, not at float64's floor (1.2e+15 times it)
```

"at float64's floor (Q times it)" where Q <= 1, "its floor not read"
where no ratio could be formed, and the prefix alone where the solve
failed before Newton stalled. The twelve kinds are `stall_event`'s since
C.2, each mapped to its element by `Solver::row_element`
(`stall_rows_of_every_kind_name_their_element`); the floor is the
measure `at_float_floor` holds each row to (`linalg::row_floor`). #15's
minimal is `fail_well.rs`'s `a_stop_that_does_not_converge_names_its_worst_row`
(28d6c0d3). `STABILITY.md`'s row for the stop, model.md's "The step",
outputs.md's `ABORTED` note and limits.md's `halvings` line quote the new
form (3285193b, 599d489c, 2b32ef92, ad692f58). No output byte but the
message moved. Each 1.23.0 stop now names its row, among them: #10
coupling loss row of `worm`, #15 contact friction row of `latch`, #17
coupling row of `second` (at float64's floor, 0.23 times it), #18
momentum row of `Pin`, #19 law row of `click`, #22 loop row of pin
`knee`, #23 contact row of `tote_c2`, #25 law row of `esc_fixed`.

### A screw's motor monitors read its turn (item 2, #11, rung AJ.2)

`motor_stall` and `motor_current` on a screw judged its travel in m/s
against a threshold in rad/s. They now read `|k v|`, k the screw's turn
per metre (2 pi / pitch), the rate the motor's own line uses (e304b11a):
#11's minimal writes no `motor_stall` (1.23.0: one at 0.3 s); a held
screw's stall reads 7.93e-5 rad/s, its current's speed 15.4252 rad/s
where 1.23.0 read 0.0098 m/s. `a_screws_motor_monitors_read_its_turn_rate`
stands beside `a_motors_current_and_stall_are_its_monitors`; model.md's
"Drives" and "The events" say so (65f5ae58). No shipped run moved.

### The reaction refusal narrowed (item 3, #16, rung AJ.3)

A reaction-read `mu` was refused scene-wide where any element the
reaction omits existed. `Model::reaction_omits` now returns each
element with its bodies, and `refuse_unread_normals` refuses only an
element with bodies both inside and outside the subtree the reacting
joint carries (an element wholly inside or wholly outside cancels in
the subtree's sum) (f915a6ac). #16's minimal and its chained-slide
variant are fixtures under `crates/involve/tests/reactions/`. model.md
says a joint on the world that carries a body is in a chain and reads
its reaction (#31 item 2), and states the refusal's scope (33aef95b).

### `check` refuses what `run` refuses (item 4, #24, rung AJ.4)

The lay's refusals lived in `Solver::new`, which `check` never built.
They are factored into `lay_refusals` (a cable's pretension count, a
spring's preload leaving no rest length, a spring or a force law laid
with its ends at one point), run by `involve check` after `Model::new`,
exit 65 with run's words (d10881f0; the same expressions, so the same
arithmetic). `exit_65_check_refuses_what_run_refuses` gains the four
cases. scene-format.md's `preload` row states the bound, a preload under
k times the length at the lay (b2bd81ca; its words corrected at
cef25793, AJ.4's verifier's note 3); model.md's "Springs" and "The start
checks" (3d4493c4).

### Patches-meet at the stroke pose (item 5, #28, rung AJ.5)

A dog carried into its lug by a drive was judged at the lay's linear
closing and refused, though it ran. A pair whose bodies are both fixed
or prescribed, or whose closer is a drive's, is now judged at the first
stroke pose where its gap is within `solver.stop_past`, the contact
walked in the stroke's own sub-steps and the pose bisected where the gap
passes to past or the patch to behind its plane beyond the extent;
the run's behind flag is carried along (b1b4cf3e, fef53e63, ba32f277).
A pair a free coordinate closes keeps the lay's linear closing. The
fixtures under `tests/design/contact/`: `dog_carried_in` (#28's minimal,
none), `dog_carried_short` (its control, REFUSE), `dog_laid_in` (none)
and `dog_carried_away` (a dog that sweeps past its lug, REFUSE). model.md
names the pose (b3b040f7, 3e7fd84c, d3a33bcf).

### The magnet and free_body WARNs say what they do not count (item 6, #30 and #26, rung AJ.6)

The magnet WARN compares with a relative tolerance, `MAGNET_HOLD_RTOL`
(1e-4 of its pull; #30's balance at 1.3223 N under 1.3223 N is no
longer warned), free_body counts force laws, and neither predicts the
run: each says what it does not count (c9dd17c0, b50e723f, 0d7c2381;
free_body opens "nothing is on it", ab8e25c8). #26: model.md's
"Drives" and outputs.md's `motor_torque` and `drive` rows say a motor's
line acts under an angle table and the drive is what the table adds
beyond it, proved by `a_motor_under_a_table_drives_beside_it`
(eadff9c2). model.md says the contact's walk and the routes' sub-steps
count the hinges up a body's chain (713061ff).

### The WARNs before the fallback (item 7, #19, #21, #22, #23, #29, #25's faces; rungs AJ.7, AJ.8)

Five configurations the rigid step cannot settle yet are named at the
lay, each with the triage's way round it, and each a fixture pair (the
report's minimal and a twin that is not warned):

- **`law NAME: holding jam`** (#19, 3427b7d0): a holding face past the
  jam angle, 90 deg - atan(mu), with `mu > 0`, whose `body_a` no table
  or velocity prescribes, in place of the OK note that promised the
  hold. `law/holding_jam` and `law/holding_jam_mu0`.
- **`contacts A|B: friction faces`** (#21, cc7946bd): a free body seated
  on two or more friction guides of a moving part. Way round: friction on
  one face, or the load ramped in.
- **`contacts A|B|C|D: coplanar`** (#23): more than `COPLANAR_ROWS` (3)
  contacts between two bodies on one plane (`COPLANAR_ANGLE` 1e-6 rad,
  `COPLANAR_OFFSET` 1e-6 m). Way round: three pads.
- **`contacts A|B: handover`** (#29, #25's faces side): one patch on two
  faces within `COPLANAR_ANGLE` and `COPLANAR_OFFSET`. Way round: a
  1e-4 rad tilt (or 3e-5 rad) so the planes cross inside both extents, or
  both contacts frictionless (b03bcf68, AJ.7's verifier's note 6).
- **`loop PINS: friction of ELEMENT`** (#22, 5619f6d2): a loop laid within
  `sigma_s = sqrt(eps_p / L)` of a dead point with a friction row on it
  (its rows' least singular value over their largest, the held column
  removed). Way round: 0.25 rad past the dead point, or no friction
  (`singular/dead_friction`, `_past`, `_mu0`).

model.md's "Contacts" gains "Where the step cannot settle them yet",
"Closed loops" "A dead point with friction on the loop", "Laws between
joints" the limit sentences, and "The design check" each WARN (96a9e0f2,
e762daf6); its "a later batch's" line on a contact's joints is corrected
(#31 item 33).

### The step's cheap fixes (item 8, #13, #12, #25's pin side, #14's stiff side; rungs AJ.9, AJ.10)

- **#13** (4d310ba1): a law is open only with its multiplier at the
  solver's zero or its gap past `max(GAP_HOLD, newton_tol gam)`, the
  step's reach; events only, the step's rows unchanged. #13's minimal
  writes 0 law events where 1.23.0 wrote 4254. Two shipped runs moved
  (9b7249aa): `escapement_strike`'s 392 spurious `law_open` / `law_close`
  rows went (404 events to 12), and `escapement_catch`'s third lift's
  `law_open` lands at 0.6067 s as its first two. model.md and
  outputs.md say so (84346116), and limits.md's `gap_hold` line
  (e53a6360).
- **#12** (72aa32df): a slope change no larger than
  `KNOT_SLOPE_ROUNDOFF` (1e-9) of the slopes is no knot in `Law::convex`
  and `Law::concave`; #12's probe runs past 1.23.0's stop at 0.688030 s
  with no halved step (0fcd70ca).
- **#25's pin side** (41166f94, 9bd5669c): the pin class WARNs a pin
  laid open within eps_p beside a law held at gap 0 on its loop, and
  tells it from one a drive's start value opens on a closed lay, naming
  the drive (`pin/law/open` and `pin/law/closed`).
- **#14's stiff side** (1a4a1c41): `fixed_reach` counts each spring's,
  damper's and force law's ends, its stiffness in the step times one
  double of its ends' points, as a cord's; #14's scene runs past 1.23.0's
  stop at 0.485150 s (ccfbd8d3). Its minimal's Coulomb side still stops.
- model.md's "The step" and the pin bullet (45662c85); a law's friction
  on a loop at its dead point warned as a contact's (f5dd7ff4, AJ.8's
  verifier's note 4).

### A contact's push in a joint's friction bound (item 10, #27, rung AJ.11)

The contact's push of the last accepted step, lagged one step as the
reaction rows and `THRUST_LAG` are, enters the friction bound of a world
slide (across its axis, in its normal force) and of a thread (along the
screw, in its N) (6d769411). #27's minimal pair became two ladder
cases, red first by their own numbers (dc4cea60):

| case | quantity | answer | 1.23.0 | 1.23.1 |
|---|---|---|---|---|
| `slide_pressed` | Hold's friction, -D (N) | -1.5 | -0.981 | -1.5 |
| `slide_pressed` | Slip's acceleration, (D - mu N)/m (m/s^2) | 1.6456 | 6.038 | 1.6456 |
| `thread_pushed` | Hold's friction, (m_s + m_r) g + W (N) | 101.2753 | 0.61435 | 101.2753 |
| `thread_pushed` | Slip's friction, mu_eff N / sin(lambda) (N) | 0.80960983 | 0.13207 | 0.80960983 |

The contact scene matches its bumper twin but for the first steps' slip
(`the_contact_pair_matches_its_bumper_twin_but_for_the_first_steps_slip`,
the place within 5e-17 m of the derived slip). The rung's decision rule
R3 ("more than one step's slack means the lag is wrong") was amended
when `thread_pushed` needed two: the two-step slip was derived
(`lagged_settle`) rather than the lag re-read (AJ.11's verifier's note
9). The cases ship under `examples/ladders/` (473b4cfa); model.md's
"Friction at a joint" says what each bound counts (324ed31f). This was
the release's one named golden move: it moved 0 of 232, as AJ.0
predicted.

### As the rule sizes keeps a shape (item 11, rung AJ.12)

AH.9's open question, decided: "Parts drawn: as the rule sizes" keeps a
body's shape, as it keeps a mesh. The viewer already did (a body's
choices have no size field); a vitest now holds it (37620796, 21e43dd4),
and 1.23.0's known-limits line on it is removed.

### #31's doc items (item 9, rung AJ.13)

The twenty items still applying and the four partly applying are on
the pages, each section's "Proved by" naming the test that shows it on
its smallest scene (16919257 and fourteen new run cases in
`docs_model.rs`, held by `issue_31s_doc_items_are_stated_and_proved`, 29
sentences); item 3 is reworded (a node's drag is `node`, a joint's in
`slide`); item 4 says a `contact_close`'s `normal` is its closing step's
share of the impact and what a coarser `output_rate` reads (0e36c942,
205216e5); item 12 says a coaxial clutch's drag acts on the slip with
`body_b` parented on `body_a` (143fb0c7). Items 11, 24 and 28 to 31 are
answered on the issue as not changes (an existing passage states each).
scene-format.md's `newton_tol` row (811917c9) and README's design-class
table (aa9c7d47, 30de5049) follow.

### The close (rung AJ.14)

AJ.9's verifier's note 6 first: route.rs's `law_spells` doc defines
`law_open` by the new rule (d101f71d). Version 1.23.1 (the workspace,
`Cargo.lock` and `fuzz/Cargo.lock` by `cargo update --workspace
--offline`, 13 and 10 entries, the workspace's own crates alone; the
scene version unchanged). The eight examples were packed again by
`involve pack` (8 of 8 moved by their manifest's stamp, `capstan.iscene`
1157 -> 1156 B). `tools/run_examples.sh` after the bump moved 178 of 178
files (85 ladder scenes and 93 runs, each member equal to 1.23.0's with
the version and commit masked); its example lines and total:

```
capstan.isim                         19050 bytes  moved
drum.isim                            70301 bytes  moved
faults.isim                          20546 bytes  moved
hang.isim                            13805 bytes  moved
shapes.isim                          14223 bytes  moved
sheath.isim                         567908 bytes  moved
stop.isim                            10988 bytes  moved
twisted-string.isim                 307863 bytes  moved
total of the runs                 11628313 bytes  93 runs; 178 of 178 files new or moved
```

A second run moved 0 of 178; `examples/README.md` unmoved.
`tools/gen_format_docs.sh` moved `docs/cli.md` alone (its version, and
the worked session's packed capstan a byte shorter, 770 B);
`scene-format.md`, `limits.md`, `viewer.md`, `protocol.md` and
`tests/limits_keys.txt` unmoved. `tests/runtimes.csv`'s AJ rows: the
ladders target at each AJ rung's last commit, each tree by `git archive`
with a fresh target, timed one after another (AJ.1 11.0 s to AJ.13 10.6,
10.5 to 11.4 between; 1.23.0's tag 11.0 s in the same configuration):
AJ.11's two new ladder cases did not move it.

### What moved

No golden byte. Each rung's `regen-golden --dry-run`, against the golden
digests as G.3 left them (binary_commit 5c2a8c3bf4a0), printed `the
digests file's entries that change: 0 of 232` and `moved: 0 of 32
files`: AJ.0 at f63a4f49, AJ.1 at 4f9dbb59, AJ.2 at ad692f58, AJ.3 at
f915a6ac, AJ.4 at d10881f0, AJ.5 at d3a33bcf, AJ.6 at 0d7c2381, AJ.7 at
d1d1f9d4, AJ.8 at b03bcf68, AJ.9 at 0fcd70ca, AJ.10 at 9bd5669c, AJ.11 at
6d769411 (the named change, #27's:

```
regen-golden: rung AJ.11, binary target/release/involve (6d76941134a5), 58 golden runs in 17.6 s, 8 smoke runs in 0.8 s
cause: #27: a contact's lagged push in the friction bound of a world slide and a thread
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 6d76941134a5)
  moved: 0 of 32 files
```

), AJ.12 and AJ.13 changed no writer (a test, comments and pages), and
the close at 06ac7404 (the version bump, the examples, the pages and
the runtimes in it):

```
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 06ac7404031d)
  moved: 0 of 32 files
```

The shipped runs that moved, each a named change: `escapement_strike`
and `escapement_catch` at AJ.9 (#13's rule: events.csv, summary.md's
event lines and tendon.npz's `law_opens` / `law_closes`; 75105 -> 70387
B and 58433 -> 58434 B); new at AJ.11, `slide_pressed` and
`thread_pushed` with their runs. Every shipped scene and run by its
version stamp at the close. New: the WARNs above; the stop's words; the
constants `MAGNET_HOLD_RTOL`, `KNOT_SLOPE_ROUNDOFF`, `COPLANAR_ANGLE`,
`COPLANAR_OFFSET` and `COPLANAR_ROWS` (none an `involve limits` key;
the coplanar three are `FACING`, `STOP_PAST` and three rows); no new event, column,
field or fuzz target.

### The issues

| issue | what | fixed by | on GitHub |
|---|---|---|---|
| #11 | `motor_stall` on a screw in m/s | e304b11a | closes |
| #12 | a roundoff knot in a 12-digit table | 72aa32df, 0fcd70ca | closes (its probe runs) |
| #13 | `law_open` by the gap alone | 4d310ba1 | closes |
| #14 | a counter's stop: stiff side, Coulomb side | 1a4a1c41 (stiff side) | open for 1.24.0 (Coulomb side) |
| #16 | the reaction refusal scene-wide | f915a6ac, 33aef95b | closes |
| #19 | a pawl past the jam angle | 3427b7d0 (WARN) | open for 1.24.0 |
| #21 | a free body on two friction faces | cc7946bd (WARN) | open for 1.24.0 |
| #22 | a dead point at the lay with friction | 5619f6d2 (WARN) | open for 1.24.0 |
| #23 | four coplanar contacts | cc7946bd (WARN) | open for 1.24.0 |
| #24 | check passes what run refuses | d10881f0 | closes |
| #25 | an open pin beside a held law; a handover | 41166f94, 9bd5669c, cc7946bd (WARNs) | open for 1.24.0 |
| #26 | a drive under a table | eadff9c2 | closes |
| #27 | a contact's push out of a friction bound | 6d769411 | closes |
| #28 | patches-meet at the lay's closing | b1b4cf3e, fef53e63, ba32f277 | closes |
| #29 | a handover at a face's border | cc7946bd (WARN) | open for 1.24.0 |
| #30 | WARNs that predict the run | c9dd17c0 | closes |
| #31 | the docs list | 16919257 (and AJ.13's others) | closes |

Every stop, #10, #15, #17, #18 and #20 among them, names its row
(4f9dbb59).

### Known limits

- **The worst row is the largest residual's**, and its floor ratio is
  that row's own: a stop can say "at float64's floor" while another,
  smaller row is above its floor (#17's coupling `second`, 0.23 times
  it). The row is the step's own solve at the halving's floor, not the
  rescue's; ratios near 1e15 are stuck friction rows at rest, whose
  floor is subnormal-scale.
- **A contact's push in a joint's friction bound is lagged one step**:
  none at the first step, so a pressed slide slips by the first steps'
  slip (1.0e-8 m on `slide_pressed`) before it holds; a contact's
  friction is not counted in the bound, only its normal.
- **Patches-meet at the stroke pose** keeps the lay's verdict for a dog
  turning into its lug from behind, a pair the stroke never closes.
- **A law laid with its gap between `GAP_HOLD` and the step's reach** is
  read open at the lay by the gap alone (no multiplier exists there), so
  a first step that holds it loaded writes a `law_close` for a spell
  that never opened (AJ.9's verifier's note 7); no shipped run has one.
- **The WARNs before the fallback** judge the lay alone: a
  configuration reached later in the run (a jam reached by a turn, a
  coplanar set made by motion) is not warned, and a WARNed lay may still
  run (#25's `scene-tol-default` runs and is warned).
- **#14's minimal is a record, not a guard**: the Coulomb side's stop is
  printed by a test, not asserted as a failure.

### What waits

The fourteen stops of the triage's count, goal-v1.24.0's (the counted
friction fallback, the determined-row rule, the coplanar merge, per-row
gam and the border split). After 1.23.1 two of them run: #12's probe (a
roundoff knot no knot) and #14's scene (its stiff side). The twelve
that still stop each name their row, and six are warned at the lay:

| issue | stop on 1.23.0 | 1.23.1 |
|---|---|---|
| #10 | 0.201450 s | names its row |
| #14's minimal | 2.647939 s | names its row (2.648307 s, contact `brake`'s friction) |
| #15 | 0.088500 s | names its row |
| #17 | 0.145240 s | names its row |
| #18 | 0.866026 s | names its row |
| #19 | 0.000526 s | WARN `holding jam` |
| #20 | 0.400000 s | names its row |
| #21 | 0.057682 s | WARN `friction faces` |
| #22 | 0.002700 s | WARN `friction of ELEMENT` |
| #23 | 0.350303 s | WARN `coplanar` |
| #25 | 0.000014 s | WARN `pin ... law` and `handover` |
| #29 | 0.143010 s | WARN `handover` |

Also waiting: naming the row with the largest floor ratio when the
largest residual is within its floor (AJ.1's verifier's note 2);
#31 items 18's `spline` drives, 24 and 28 to 31 (features); and #31
item 27's per-radian arm of the report's scene 90 (not in the
repository).

## 1.23.0 - the parts drawn (tag `involve-v1.23.0`, 2026-12-12)

The batch "the parts drawn" (rungs AH.0-AH.10). In a maker's words:
**every part drawn as your scene sizes it; a body without CAD drawn from
a box or a cylinder; a stop drawn at last.** Three kinds took their look
from the scene (a body from its mesh and `color`, a cable from `color`
and `diameter`, a spring from its coil's sizes and `color`); every other
kind was a glyph the viewer's rule sized from the scene's extent (a
coupling's circles at 2 % of the scene, a pin at 1 %, a screw's helix 10
% of the scene long), a stop had no drawing at all (the peer table called
it a finding for a later batch: this is that batch), and a body with no
mesh was a marker. The viewer is how a design is checked by eye, and a
picture the rule sized once made the owner ask whether a spring was
hinged (1.7.0); a maker without CAD should still see their parts.

What did not move: no golden byte (`regen-golden --dry-run` printed 0 of
232 files and 0 of 32 smoke files at every rung and at the close, below),
no solver line and none of a run's four files, no frozen viewer response
(the 150 hold; the scene reaches the viewer through the scene endpoint,
and the new data through two new parameters), no existing scene (every
scene and example reads and writes byte for byte as 1.22.0 wrote it: a
display field is written, as version 17, only by a scene that gives one),
no existing picture (each new field's default is what the rule drew, and
the no-shift test gained items 20 to 25), and no dependency (the lock
files move by the workspace's own crates alone).

### The owner's rulings

Ruled 2026-12-10, before the rungs (the owner's) and at the plan (the
owner's delegate, under the owner's standing word):

- **Every kind is in scope**, the body's `shape` included; the fields
  are flat on each element as the spring's are, not a `display` object;
  the Components panel's choices follow the spring's precedent and never
  write back to the scene.
- **Q1, the transport**: (a), one new parameter `display=1` on
  `/api/run` and `/api/nodes`, written into `ui/PROTOCOL.md` in the same
  commit, bounded, refused by name, fuzzed; every existing answer,
  `looks=1` included, byte for byte what it was.
- **Q2, the coupling's radii**: (a), `pitch_radius_a` and `_b` may stand
  beside a typed `ratio` (1.22.0 refused them there); the ratio rules the
  solver, the radii are drawn, and the design check WARNs when they
  disagree with the ratio or with the teeth.
- **Q3, the panel's form**: (a), one Settings choice, "Parts drawn: as
  the scene says / as the rule sizes", beside "Cable colours" and kept
  as it is; a colour override per Components row for the session only;
  show and hide per row as before.
- **Q4, bounds**: (a), one `DISPLAY_LENGTH` row (as `RADIUS`) for every
  display length and one `TEETH` row; no bound relative to the scene's
  extent in this batch.
- **Q5, shapes**: (a), `box` and `cylinder`; `sphere` named in the
  format's docs as a later addition.
- **Q6, `width`**: (a), on every tendon cord.
- **Q7, the screw's `diameter`**: (a), on the screw's `tendons.joints[]`
  entry beside `radius`, with the WARN at or under 2 x `radius`.
- **The shape's inertia WARN** at `SHAPE_INERTIA_FACTOR` = 2.
- On the stop (after AH.1): its guide paragraph in the viewer guide
  (ruling 2), and its blocks picked only where they are drawn (ruling 3,
  AH.6), so a small body under its own stops is chosen again.

### The base and the premises corrected (rung AH.0)

AH.0 wrote no product line: it read every kind's drawing field by field,
shot 252 before-pictures (63 runs, both themes, 1400 and 360 px) and
checked the plan's premises against the code. The corrected ones:

- **The joint spring's four looks were already read and drawn** (since
  1.14.0: `diameter`, `wire_diameter`, `turns`, `color` on a
  `tendons.springs[]` entry naming a joint), so item 2 added no
  joint-spring field. Its coil stays a line, not a tube at its wire
  (below, *What waits*).
- **The drum already drew its wound turns at its `pitch`** (the cord
  draws them; the drum's glyph read `pitch` only for its length), so item
  1 changed no drum drawing: AH.2 held it to `docs/examples/5-drum`'s own
  numbers instead.
- **A screw has no travel field**: its helix is drawn at its pitch, and
  its length stays the rule's (10 % of the scene, the helix's length, not
  its radius as the plan said).
- **The coupling's "12 ticks"** are on a rack's line; a hinge's circles
  are spoked. Its rules keep r_a / r_b = |ratio| (rule 2, a rack, draws
  one circle).
- **`READOUT_HINT` named five kinds** (body, cable, spring, coupling,
  pin), and the stop had no peer-table row.
- **The scene format's newest version was 16**; the display fields'
  version is 17 (`DISPLAY_SCENE_VERSION`).

### A stop drawn at last (items 1 and 3, rungs AH.1, AH.2, AH.6)

**`/api/nodes?stops=1`** (AH.1): a last field `stops`, each stop named as
the run names it (`A.fa|B.fb`, the joints series' that carries
`stop_force`), its bodies by name and index and both faces as the
contact's guide data in their bodies' frames; `[]` for none; byte for
byte the old answer without it. The viewer draws each face as a block
behind it in its body's frame (a rectangle's spans; an annulus from its
inner to its outer radius, at 2 % of the scene's size, or twice its inner
radius if larger, where it is unbounded), a quarter of the face's least
span deep, as its edges over the bodies, placed by its body's pose each
frame, coloured on the cords' ramp by its force (the route's grey in a
scene alone). It has a Stops section in Components, a tooltip naming its
force, and a `joint_past_stop` event chooses and marks it. AH.6 picks a
block only where it is drawn (`pick.ts wireHit`: an edge within the
pick's reach), so the counterweight's 24 x 23 px car at 360 px, which
its three stops covered (9 of its 496 pixels chose it at AH.1), is
chosen again, and draws the blocks' edges at an order of their own.

### What the scene already sized (item 1, rungs AH.0, AH.2, AH.5)

AH.0 found most of item 1 already drawn from the kinematic fields: a
drum's barrel at its radius and a `wrap` node's sheave at its radius (on
a body without a mesh; on a meshed body the mesh is the part, and
drawing a glyph there would move existing pictures, so that stays), the
drum's wound turns at its `pitch` (drawn by the cord), and a coupling's
circles at radii that keep its ratio. So no drawing changed there: AH.2
held the drum to `docs/examples/5-drum`'s own numbers (`rope.test`: its
turns at its radius rising a pitch a turn from its anchor, to 1e-12 m; a
1 % change of the rise fails it) and gave the drum its peer-table row;
the stop was item 1's one new drawing (above). AH.5 also made a docs
example's home view open at one framing (`13-sheath-core` at 1400 x 900
had opened at one of two, 13 px apart, by a race with the events' line;
no-shift item 22).

### The display fields (item 2, rungs AH.3, AH.4, AH.8)

Flat, optional, each with its row in `docs/scene-format.md`, its bound
(`DISPLAY_LENGTH`, 1e-6 to 1000 m, every display length; `TEETH`, 1 to
10000), its refusal by name at its field, and read by no solver, check
or output, the design check aside (below):

| Element | New fields |
|---|---|
| `tendons.couplings[]` | `face_width`, `teeth_a`, `teeth_b`, `color`; `pitch_radius_a` / `_b` now allowed beside a typed `ratio` (drawn, the other derived from the ratio where one is given) |
| a `wrap` node (the sheave) | `width`, `color` |
| a `drum` node | `length` (the barrel), `color` |
| `tendons.pins[]`, `tendons.slots[]` | `diameter` |
| a screw's `tendons.joints[]` entry | `diameter` (the thread's) |
| `scenario.stops[]` | `depth` (face a's block), `color` |
| `tendons.forces[]` (magnet, damper, bumper) | `size`, `color` |
| `tendons.cables[]` (every cord, the belt among them) | `width` |
| `scenario.contacts[]` | `color` (its size stays its force's) |
| `bodies[]` | `shape`: a `box` with `size` [x, y, z], or a `cylinder` with `radius` and `length` along its z, in the body's frame, optionally `offset` (`position`, `quaternion`) |

A scene that gives one is written as version 17; every other scene as
before, byte for byte (`crates/scene/tests/looks.rs`, `shapes.rs`). The
joint spring's four fields already were (above). A field on a node type
that has none is refused naming the type ("an end node"). The
`scene_json` fuzz corpus gained 116 inputs: 81 over the fields (AH.3),
1 stating version 18, refused as newer (AH.4), and 34 giving a body's
shape (AH.8); `STABILITY.md`'s counts are held to `looks.rs` and
`shapes.rs` by a test each.

**`display=1`** (AH.4, AH.8, ruling Q1) on `/api/run` (each cord's
`width`, each body's `shape` as the scene gives it) and `/api/nodes`
(each kind's fields after every other field of its entry, null where not
given; a coupling's as `drawn_radius_a` / `_b`, the radii drawn; a force
law's as `scene_color`, since `looks=1`'s `color` is its kind's), counted
in each kind's cap, refused by name as `looks` is, in `ui/PROTOCOL.md`
and `docs/protocol.md`; without it every answer is byte for byte
1.22.0's. The `api` fuzz target's root holds a scene giving every
display field and a shape, its corpus seeded over both parameters. The
app asks `display=1` last and, from a server that refuses it by name,
asks again without it.

**The WARNs** (`crates/design/src/displays.rs`, `DISPLAY_FIT` = 0.005,
each with a fixture pair under `tests/design/display/` straddling its
threshold; no ladder case and no docs example draws one):

- `coupling N: teeth`: `teeth_a` / `teeth_b` against a typed ratio's
  size (a gear of more teeth turns slower, so |ratio| = z_a / z_b);
- `coupling N: module`: two gears on parallel hinges whose modules 2 r /
  z differ;
- `coupling N: pitch radii`: radii drawn beside a typed ratio, r_a / r_b
  not |ratio|;
- `screw N: diameter`: a thread `diameter` at or under twice its mean
  `radius`;
- `pin N: diameter`: a loop pin's `diameter` against the joint pin it is
  (a hinge of one of its bodies on its axis through its point);
- `body NAME: shape` (class `plausible`): a diagonal of the given inertia
  more than `SHAPE_INERTIA_FACTOR` (2) times off the shape's solid of the
  given mass, either way: a unit slip or a part drawn at the wrong size;
  a hollow shell is within the factor, a frame of corner posts (3.000)
  or a dense core (0.16) is warned and acknowledged.

### The drawings for the fields (item 3, rungs AH.5, AH.6)

Each kind is drawn to its fields where given and to the rule where not,
so a scene without them looks as it did (`turningcases.test` holds the
modules' rule output for a scene with none to the record written before
any drawing changed). A coupling as two gears of their pitch radii, both
faces `face_width` apart, teeth drawn at the count where given
(trapezoids, addendum one module and dedendum 1.25), none on crossed
axes; a sheave at its width and a drum's barrel at its length, in their
colours; a pin and a slot (as its walls) at the diameter; a thread at its
diameter; face a's stop block at its `depth`, in its `color` before the
ramp; a force law's glyph at its `size` and `color`; a contact's mark in
its `color`; a cord the scene gives a `width` as a band that wide and its
diameter thick, so a flat belt reads as one. Hover, the selection's
read-out and the row name each field; `READOUT_HINT` now names the
contact, runner, screw and joint spring too, nine kinds a click reads,
and wraps within the width 1.22.0's hint took. Two fixtures carry the
fields through the e2e suite, `ui/e2e/fixtures/turning.json` and
`showing.json` (`involve check`: 0 WARN); the no-shift test gained items
21 and 23.

### The Components panel's choices (item 4, rung AH.7)

Every row of every kind has the same three choices: shown or hidden (as
since 1.7.0), a colour picked on its swatch for the session (over every
other rule, the parts it carries taking it too, never written to the
scene or sent, kept by a reload of the tab and not by another tab or
run, a reset at Components' head), and Settings' "Parts drawn: as the
scene says / as the rule sizes" (the second draws every part as a scene
without the fields draws it; colours are not sizes and stay), kept in the
browser and never sent. `partchoices.ts` is the pure part, with vitest;
`components.spec` and no-shift item 24 the e2e.

### A body without a mesh (item 5, rungs AH.8, AH.9)

A body's `shape` (above) is drawn as a mesh is where the body has no
mesh (`shape.ts`: a box of 12 triangles, a cylinder a 48-gon), in the
body's `color`, lit, chosen, boxed, cut by the section, fitted by the
home view and shown by its row, with no marker; the solver, the start
checks and the outputs do not read it (the mass and inertia stay the
body's given numbers). `docs/examples/23-shapes`, a car and a
counterweight over a sheave from shapes alone, no mesh file, is quoted
by `docs/building-scenes.md`'s recipe "A mechanism from shapes alone",
run by `docs_examples` against Atwood's acceleration, drop and tension
derived from its masses, and shipped as `examples/shapes.iscene` with
its run. No-shift item 25.

### The close (rung AH.10)

Three earlier verifiers' notes first: `ui/src/fixtures/display.json`
gains the slot's own answer and `decode.test` decodes it (AH.4's note
4); `displays.rs`'s comments name the region `body NAME: shape`, as the
program prints it (AH.8's note 2); README's examples are eight (AH.9's
note 3).

Version 1.23.0 (the workspace, `Cargo.lock` and `fuzz/Cargo.lock` by
`cargo update --workspace --offline`, 13 and 10 entries, the workspace's
own crates alone). The eight examples were packed again by `involve
pack` (all 8 moved by their manifest's stamp, 5 a byte longer:
`capstan.iscene` 1156 -> 1157, `drum.iscene` 47766 -> 47767,
`faults.iscene` 2233 -> 2234, `shapes.iscene` 806 -> 807,
`sheath.iscene` 716 -> 717). `tools/run_examples.sh` after the bump
moved 174 of 174 files (the 83 ladder scenes by their version stamp, the
91 runs by their meta stamp; `RED` empty); its print's example lines
and total:

```
capstan.isim                         19051 bytes  moved
drum.isim                            70301 bytes  moved
faults.isim                          20546 bytes  moved
hang.isim                            13805 bytes  moved
shapes.isim                          14222 bytes  moved
sheath.isim                         567908 bytes  moved
stop.isim                            10988 bytes  moved
twisted-string.isim                 307862 bytes  moved
total of the runs                 11557136 bytes  91 runs; 174 of 174 files new or moved
```

A second run moved 0 of 174; `examples/README.md` unmoved (its sizes
round the same). `tools/gen_format_docs.sh` moved `docs/cli.md` alone
(its version, and the worked session's packed capstan a byte longer,
771 B); `scene-format.md`, `limits.md`, `viewer.md`, `protocol.md` and
`tests/limits_keys.txt` unmoved. `tests/runtimes.csv`'s AH rows: the
ladders target at each AH rung's last commit, each tree by `git archive`
with a fresh target, timed one after another (AH.1 11.1 s to AH.9 11.4,
11.0 to 11.5 between; 1.22.0's tag 11.1 s in the same configuration):
the display fields are read by no run.

### What moved

No golden byte. The `regen-golden --dry-run` of each rung, against the
golden digests as G.3 left them (binary_commit 5c2a8c3bf4a0), printed
`the digests file's entries that change: 0 of 232` and `moved: 0 of 32
files`: AH.0 at 71ef1157, AH.1 at 9f1b8caf, AH.2 at 280c5967, AH.3 at
c1f3fda1 (these four also against the previous outputs: `0 of 232
files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton
iterations 662105 -> 662105`), AH.4 at a8a50c37, AH.5 at 34c172d1, AH.6
at 860e8a18, AH.8 at 8f2d9055 and AH.9 at 9dc83846 (AH.7 changed the app,
its docs and tests alone, no writer), and the close at 52557c3f (the
version bump, the examples, the pages and the runtimes in it), against
AH.9's outputs:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 52557c3fee48)
  moved: 0 of 32 files
```

The shipped `.iscene` and `.isim` files moved by their version stamp, a
named change of the close. New: the scene fields above (version 17); the
parameters `stops=1` (`/api/nodes`) and `display=1` (`/api/run`,
`/api/nodes`); the WARNs above; the bounds `DISPLAY_LENGTH` and `TEETH`;
Settings' "Parts drawn" and the rows' session colours; the stop's
drawing, Stops section and event mark; `docs/examples/23-shapes` and
`examples/shapes.iscene`; the limits keys `scene_bounds.DISPLAY_LENGTH`
and `scene_bounds.TEETH`. No new event, column or fuzz target (the
`scene_json` and `api` corpora grew).

### Known limits

- **A stop outside the home view's box can start off-screen**: the home
  view frames the bodies and cords as before, so no picture moves.
- **A stop's `depth` sizes face a's block only**, as the format says;
  face b keeps the rule's quarter of its least span. A face name shared
  by several face guides of one body is drawn as the first, the one the
  solver takes.
- **Teeth are trapezoids**, not involutes: they show the count and the
  mesh, not the tooth form; on crossed axes (a worm, a bevel) none is
  drawn, and the tooltip says so. The module and pitch-radii WARNs are
  not judged there either.
- **A drum's barrel of a given `length` is never widened**: a run that
  winds past it draws the cord leaving the barrel. A sheave or a drum on
  a body with a mesh is not drawn (the mesh is the part).
- **A pin, a slot and a screw have no `color`** (the format gives them
  none); the width control does not widen the gears' outlines, a slot's
  walls or a screw's helix (screen-space lines).
- **The pin WARN judges a loop pin only where it is a joint's pin** (a
  hinge of one of its bodies on its axis through its point); `DISPLAY_FIT`
  catches one tooth on a gear of under 200 teeth, not larger.
- **The shape WARN's factor of 2** warns a real part whose mass sits at
  its envelope's corners or near its centre (the maker acknowledges it),
  and is judged only where `mass` and `inertia` are both given. A shape
  is drawn only where the body has no mesh; a cylinder is a 48-gon,
  within r (1 - cos(pi/48)), 0.21 % of its radius.
- **A session colour** is per run and per tab; a chosen pin's selection
  mark is measured against the palette's pin colour; a cable's picker
  under "By tension" opens at black; a body's colour does not recolour a
  wrap or drum with a scene `color` of its own.
- **At 1000 x 700 with the column open** the run's card's one more hint
  line moves the home view by that line (the relay 652.0 x 504.1 ->
  652.0 x 488.7, `view.spec` test 15); at 1400 x 900, 1400 x 860 and 360
  x 740 it does not move.
- **A server before 1.23.0** answers `display=1` without the fields (it
  reads only the parameters it knows), so each part is drawn by the rule.

### What waits

- **A band is picked on its centre line**, at the cord's thickness
  radius plus the pick's reach, not across its drawn width (AH.6's
  verifier's note 8): a later rung on cord picking.
- **The joint spring's coil as the linear spring's**, a tube at its
  wire: it would move every joint-spring picture (7 ladder cases and 3
  examples, AH.0's count) unless drawn only where the scene gives
  `wire_diameter`. Its coil keeps its sizes from the scene since 1.14.0
  and is drawn as a line, its scene colour shown where no moment is read.
- **A screw's helix over its travel**: no field gives the travel; the
  helix is drawn at its pitch, its length the rule's.
- **The drawn-line pick rule for the force laws, the laws and the
  couplings** (AH.6 applied it to the stop): it would move where
  `forcelaw.spec`'s hover at a glyph's dot lands.
- **`sphere`** among the shapes (ruling Q5) and a bound relative to the
  scene's extent (ruling Q4).

## 1.22.0 - one file out of every run (tag `involve-v1.22.0`, 2026-12-11)

The batch "one file out of every run" (rungs AG.0-AG.7). In a maker's
words: **every run leaves one file you can open or send; a number comes
out as CSV without NumPy; `pack` tells you what the design check thinks;
a run's file reruns it.** An agent that built 28 mechanisms from the
docs alone ended with no packed file for any of them (it ran with `--out
DIR` to read the outputs loose), had to stage each scene with its run to
pack it, and needed NumPy to read a number out of a run; the owner's own
use is the same shape: collect the assets, make one file, run it, open
the result. The pieces were there (`pack`, `run x.iscene`, `view`), but
the loose folder was what the manual taught, `--out DIR` left no packed
file, `pack` said nothing of the design check, and a run's command-line
overrides were not recorded in the file it wrote. The owner's request,
GitHub #3 of the product repository.

What did not move: no golden byte (`regen-golden --dry-run` printed 0 of
232 files and 0 of 32 smoke files at every rung that changed a writer
(AG.1-AG.5, AG.6a) and at the close, steps
329606, halvings 172 and Newton iterations 662105 unchanged), no solver
line and none of a run's four files (`trajectory.npz`, `tendon.npz`,
`events.csv`, `summary.md`), no scene field (every scene reads and writes
as 1.21.1 wrote it), no viewer endpoint (the 150 frozen responses hold)
and no dependency (the lock files move by the workspace's own crates;
`fuzz/Cargo.lock` gains `involve-cli` and `involve-output` and their
dependencies, each already in the workspace's lock at the same version).

### The owner's rulings

Ruled 2026-12-10, before the rungs (the owner's) and at the plan (the
owner's delegate, under the owner's standing word):

- **The run's parameters stay in the scene** (`scenario`'s duration,
  output rate, gravity, loads, drives; `tendons.settings`' step), the
  command line overriding as `--duration` does; the scene recorded in an
  `.isim` is the scene as run, overrides applied. The caps and `--jobs`
  describe the host and stay out of the record. No sidecar scenario
  file, no several-scenarios file. Loose folders stay as the authoring
  form and `unpack`'s output; `--out DIR` is not deprecated.
- **Question 1, the `.isim`'s place with `--out DIR`**: (a),
  `DIR/NAME.isim`, NAME the name `pack` gives the scene.
- **Question 2, a `NAME.iscene` beside a loose scene**: (a), dropped: the
  `DIR/NAME.isim` records the scene as run and `unpack` recovers it.
- **Question 3, the export's shape**: (a), `involve export`, its columns
  named in the claims notation through one resolver shared with
  `docs_examples.rs`; `-o -` writes to stdout.
- **Question 4, the no-cord rule**: (a), stated as it is in
  `docs/building-scenes.md`; lifting it is a later batch's.
- **Question 5, a start-check event under `pack`**: (b), `pack` refuses
  with exit 2 as `run` refuses its start, printing the same lines;
  `--no-check` packs the scene anyway, since a packed scene is also how a
  fault is reported, and the refusal's last line says so. The design
  check's REFUSE refuses the pack only under `--design` or
  `"design_check": true`, the rule `run` applies.
- **The pack's cost** (AG.0's measurement, ruled the same day): the
  run's `.isim` stores its npz members, already zips of deflated arrays,
  instead of deflating them again; the budgets pass `--no-pack`; the
  remaining share accepted (below).

### The derivation first (rung AG.0)

AG.0 wrote no product line. It read what each item would touch and
measured what the plan assumed:

- **Item 4's reading, the file as read before.** `pack_run` copied the
  scene's members as packed (`crates/cli/src/files.rs`), and
  `--duration` reached only the frame cap, `prepare` and the progress
  line. A scratch run of `docs/examples/1-hang` at `--duration 0.1` into
  `hang.isim` made 11 frames, and its unpacked `scene.json` said
  `"duration": 0.5`, the scene's own: **1.21.1's record did not hold the
  override**, so rerunning the `.isim` ran a different run. `--duration`
  was the only scenario or settings override on the command line. The
  stop condition did not hold: no frozen viewer response or golden run
  reads an `.isim`'s scene, and none of the 90 committed `.isim` under
  `examples/` was made with `--duration`.
- **The wrong side's signature**, derived for a flat wrap: a cord
  bending by phi at the wrap is drawn round its turn phi + 2 asin(r/d),
  and round the far side 2 pi - phi + 2 asin(r/d), an excess of 2 (pi -
  phi): pi against 3.3414262365 rad for `docs/model.md`'s weights 0.2 m
  under a post of radius 0.01, matching the run's `theta` at frame 0 in
  three geometries. 1.21.1's `involve check` on the page's wrong side
  printed `0 warn`.
- **The pack's cost** under callgrind (`--out DIR` against `--out
  x.isim`): 1,205,855,715 instructions on `r4_stroke` (19.91 % of its
  6,057,396,125) and 3,881,967,735 on `mk2_cycle` to 2.6 s (18.97 % of
  20,465,705,932), most of it the meshes' deflate and the npz members
  deflated a second time.
- The 137 lines of `crates/involve/tests/` that assert what a run folder
  holds, each with what item 1 had to do; the npz tables and their
  names; `/api/runs` on a folder holding its `.isim` (two entries).

### The run's record reproduces the run (item 4, rung AG.1)

`involve run x.iscene --duration D` now records D as `scenario.duration`
in the `scene.json` member of the `.isim` it writes, every other field,
its key order and an unknown field kept (`Json::set`, written with the
scene's own `DumpOptions::scene()`); a `--duration` equal to the scene's
own, no override, or a cap (`--max-steps`) leave the member's bytes the
packed scene's. The start checks, the design check, the dry run and the
run itself all judge the scene as run (the overridden duration set in
the typed scene before any of them), so a design finding past D does
not appear in the command-line run and not in its rerun. `--design`,
`--no-check`, the caps and `--jobs` are not recorded: they are switches
or describe the host, and the help says to give them again.

Tests: `a_run_records_its_duration_and_its_isim_reruns_it` (`run
x.iscene --duration D --out a.isim`, `run a.isim --out b`, `run x.iscene
--duration D --out c`: b and c equal under `content_digest` with
`summary.md`'s title line masked, since each names the file it was read
from), `a_run_without_an_override_records_the_scene_unchanged` and
`a_design_checked_run_records_what_its_checks_judged` (`cam_liftoff`
with `"design_check": true`, D three quarters of the way to its latest
finding; red before the fix: `summary.md` 36ad7dcb against 967c3dc3).

### One file out of every run (item 1, rung AG.2)

`involve run SCENE --out DIR` writes the four files and, as its last
write, `DIR/NAME.isim`, the same run in one file (`involve unpack` gives
the folder's four files back, byte for byte), NAME the name `pack` gives
the scene (an `.iscene`'s manifest name, a loose scene's folder name).
`--no-pack` writes the four files alone. A refusal (exit 2) with `--out
DIR` leaves its two files and an `.isim` holding them; a run that writes
nothing (a usage error, a scene refused before its start, a cap refused
before it starts, a dry run) leaves no `.isim` and creates no DIR. The
pack is atomic (`NAME.isim.part`, then a rename); `--force` replaces
`DIR/NAME.isim` and names any other `.isim` it leaves in DIR, and under
`--force --no-pack` it names every `.isim` left, `NAME.isim` too, since
none holds this run. A manifest name that is not one plain file name
is refused (65) by name before anything is written. No `NAME.iscene` is
written beside a loose scene (question 2). `involve pack SCENE -o x.isim
--run DIR` packs a run folder that is not beside the scene.

The `.isim` a run writes stores its npz members
(`CompressionMethod::Stored`) and deflates the scene, the meshes,
`events.csv` and `summary.md`, as the container's doc comment says.
The pack's share, re-measured with AG.0's setup:

| budget | the pack, deflated (AG.0) | the pack, npz stored (AG.2) |
|---|---|---|
| `r4_stroke` | 1,205,855,715 (19.91 %) | 961,558,414 (15.87 %) |
| `mk2_cycle` | 3,881,967,735 (18.97 %) | 2,499,022,131 (12.21 %) |

Nearly all of the rest is the meshes' deflate: within 0.7 % and 0.2 % of
packing the scene and its meshes alone. Accepted by the owner's delegate:
`tests/budgets.toml`'s three instruction budgets pass `--no-pack`, so
R.8's definition of a run's cost holds whatever the pack costs, and
`budgets.rs` fails a budget whose flags lack it. The shares are recorded
in `tests/budgets.toml` and quoted beside `--no-pack` in run's help and
`docs/cli.md` (`limits.rs::the_no_pack_share_is_the_budgets_measurement`
holds the help to the toml). The ladders' run harnesses, `tools/bench.py`
and the two e2e specs that serve a run folder pass `--no-pack`. The
shipped runs grew with the stored members: the 90 under `examples/` from
10,837,374 to 11,542,768 bytes, under `EXAMPLE_RUNS_MAX_BYTES`.

**The viewer's double listing, handed to the next goal.** A run folder
that holds its `NAME.isim` is listed twice by `/api/runs` (AG.0's
scratch serve: `0/1-hang/1-hang.isim` and `0/1-hang/trajectory.npz`).
Question 1's ruling allowed one touch to `crates/viewer/src/index.rs` at
AG.2 to list such a folder once, but that path was not among the rung's,
so it is not done: the next goal lists the folder once, the folder's
entry standing for the `.isim` inside it. The harnesses that serve a run
folder pass `--no-pack`, so their listings do not move.

### `pack` checks the design (item 5, rung AG.3)

`involve pack` runs the start checks and the design check through
`check`'s own functions and prints `check`'s lines on stderr, stdout
keeping its own "written" line. It writes the file whatever the design
report says unless `--design` is given or the scene says
`"design_check": true`: then a REFUSE refuses the pack, exit 2, no file.
A start-check event refuses it, exit 2, no file, with `check`'s lines
and a last line, `involve pack: not packed, no file written; --no-check
packs the scene anyway (a packed scene is also how a fault is
reported)` (question 5). `--no-check` skips both and packs silently.
Held by `pack_prints_the_checks_lines_and_refuses_a_start_check_event`
(pack's stderr equal to `check`'s on `docs/examples/7-design-check`),
`pack_reports_the_design_check_and_refuses_only_when_enforced` and
`exit_2_a_scene_the_start_checks_refuse`. `tools/run_examples.sh` packs
a ladder case run with `--no-check` with it.

### A number out of a run without NumPy (item 2, rung AG.4)

`involve export RUN [--table NAME] [--columns a,b] [--frames F..T] -o
x.csv` writes a table of a run, an `.isim` or a run folder alike, as
CSV in the viewer's export's format: RFC 4180, CRLF line ends, the
header `t (s),frame,NAME...`, each number in ECMAScript's shortest form
(the text JavaScript's `String(x)` gives, a tie broken to the even digit
as JavaScript breaks it: 0 mismatches against node over 400,000
doubles). The tables and columns are named in the claims notation
through the one resolver `docs_examples.rs` now calls
(`involve_cli::export`); `-o -` writes to stdout. Bounded by
`export.cells_most` (134217728, the viewer's display budget in float32)
and `export.read_most` (a member's bytes), in `involve limits` and
`docs/limits.md`; refused by name (an unknown table or column, the int32
code arrays, frames outside the run, 64; a refused run's record or an
`.iscene`, 65; a path not there, 74), each with a test. A fuzz target,
`export_args`, and rows in `STABILITY.md`; an e2e case reads the
binary's CSV back through the viewer's `parseCsv`.

### The check's reach (item 3, rung AG.5)

`involve check` WARNs, under `wrap_angle`, a wrap whose arc exceeds the
turn its neighbours imply by more than `design.wrap_side_margin`
(pi/180 rad, one degree, `FOLD_MARGIN`): the cord goes round the far
side and crosses itself between its tangent points, and the fix is the
sign of the wrap's axis. Judged at each pose of the stroke, reported
once at its worst. The fixture pair straddles the margin one 10 um step
either side of its threshold 0.2 tan(margin/4) = 0.00087267 m:
`tests/design/wrap_angle/crossed` (x = 0.00088, excess 0.017600, WARN;
1.21.1: `0 warn`) and `uncrossed` (x = 0.00087, excess 0.017400, none).
Over the 253 scenes and packed scenes in `docs/examples/`, `examples/`,
`tests/golden/` and `tests/ladders/`, none warns that is drawn right;
the one that warns is the page's own wrong-side example
(`docs/examples/2-incline` variant 2, 253.35 deg against 120.00).
`docs/model.md`'s wrap section says what the check reports, where
1.21.1's said "nothing reports a wrong side".

`docs/building-scenes.md`'s lever (step 4) and winch recipe say that a
motor-only joint is held at rest for the stroke check (`a motor alone
prescribes no angle, so Lever held at rest`) and show how to give the
stroke: an `angle` table of the expected motion in a copy that is
checked, both outputs compared with the binary's. The no-cord rule is
stated as it is (question 4): a tendon scene with no cable is refused by
the reader, exit 65, in `check`, `run` and `pack` alike, held by
`a_tendon_scene_with_no_cable_is_refused_by_name_as_the_page_says`.

### The workflow as the docs' spine (item 6, rung AG.6)

The manual's quick start, `docs/building-scenes.md`'s "Checking and
running a step" and `docs/cli.md`'s worked session teach one path: the
scene and its meshes in a folder; `involve pack` makes the `.iscene` and
reports on it; `involve run x.iscene` makes `x.isim`; `involve view
x.isim`; `involve export` takes a number out. The loose folder comes
after, as the authoring form and `unpack`'s output.
`crates/involve/tests/docs_workflow.rs` runs every fenced `involve` line
under those three headings in a scratch copy of `docs/`, each with the
page's stated exit status, and holds the order (pack, run, view,
export, then the loose folder); it refuses a line a reader could not
run (a missing input, a scene outside `docs/examples/`, a placeholder, a
`..` component, an indented fence, a `cd`).

### The runner's pick bounds (issue 0013, rung AG.6a)

The first full-tier run after 1.21.0 failed one test of 502: F-3's
`pickAt` median at r4's cord points was 24.60 ms on CI's runner against
a bound of 24.60 ms, 16.4 ms times `RUNNER_MARGIN`. That constant was
the `pickAt` median on the Ubuntu snap's chromium (run 48186832515), AE.4
moved the step onto Playwright's chromium, where the pick is 1.5 times
slower, and the one constant bound two measurements whose costs differ
by two. Now one measured constant per measurement, from run 48467728094
on Playwright's chromium (revision 1243, 153.0.8010.12), each times
`RUNNER_MARGIN` through its own `hostBound` call: `pickBody` 12.6 ms
(bound 24.60 -> 18.90 ms) and `pickAt` at the cord points 24.6 ms (bound
24.60 -> 36.90 ms); the development machine's 16 ms unchanged. Not a
retry and not a wider margin. `ISSUES.md`'s kind labels gain
`does-not-converge`, the maintainer's, beside `bug`.

### The close (rung AG.7)

Version 1.22.0 (the workspace, `Cargo.lock` and `fuzz/Cargo.lock` by
`cargo update --workspace --offline`, 13 and 10 entries, the workspace's
own crates alone). The seven examples were packed again by `involve
pack` (all 7 moved by their manifest's stamp, 3 of them a byte longer:
`hang.iscene` 994 -> 995, `stop.iscene` 1603 -> 1604,
`twisted-string.iscene` 745 -> 746). `tools/run_examples.sh` after the
bump moved 173 of 173 files (90 runs of 11542768 B, `RED` empty so no
case skipped): the 83 ladder scenes by `involve.json`'s version stamp,
the 90 runs by `trajectory.npz`'s meta stamp and their npz members now
stored, 8 summaries by their wall time (compared member by member with
the stamp masked: no array moved). Its print's 83 ladder scene lines
and its total (each run's line is likewise `moved`):

```
ladders/belt_hold_slip.iscene          761 bytes  moved
ladders/belt_ratio.iscene              815 bytes  moved
ladders/belt_slip.iscene               930 bytes  moved
ladders/belt_tensioner.iscene         1101 bytes  moved
ladders/bumper_settle.iscene           725 bytes  moved
ladders/cam_lift.iscene               1034 bytes  moved
ladders/cam_liftoff.iscene            1260 bytes  moved
ladders/capstan_slip.iscene            722 bytes  moved
ladders/chain_catch.iscene             982 bytes  moved
ladders/chain_pendulum.iscene          746 bytes  moved
ladders/chain_reactions.iscene         728 bytes  moved
ladders/conical_pendulum.iscene        797 bytes  moved
ladders/contact_detent.iscene          971 bytes  moved
ladders/contact_journal.iscene         926 bytes  moved
ladders/contact_latch.iscene          1009 bytes  moved
ladders/contact_lever_drag.iscene       970 bytes  moved
ladders/contact_lever_hold.iscene       966 bytes  moved
ladders/contact_pin_slot.iscene        851 bytes  moved
ladders/contact_snap.iscene           1034 bytes  moved
ladders/counterweight_lid.iscene       742 bytes  moved
ladders/coupling_arm.iscene            850 bytes  moved
ladders/coupling_backdrive.iscene       755 bytes  moved
ladders/coupling_backlash.iscene       815 bytes  moved
ladders/coupling_catch_loss.iscene       827 bytes  moved
ladders/coupling_hoist.iscene          870 bytes  moved
ladders/coupling_rack.iscene           787 bytes  moved
ladders/coupling_train.iscene          871 bytes  moved
ladders/coupling_worm.iscene           887 bytes  moved
ladders/crank_slider.iscene            870 bytes  moved
ladders/damped_catch.iscene            688 bytes  moved
ladders/damped_hang.iscene             635 bytes  moved
ladders/damper_terminal.iscene         697 bytes  moved
ladders/drawer_slide.iscene            817 bytes  moved
ladders/drive_drag.iscene              678 bytes  moved
ladders/dropped_part.iscene            669 bytes  moved
ladders/escapement_catch.iscene        956 bytes  moved
ladders/escapement_strike.iscene       957 bytes  moved
ladders/fourbar.iscene                 915 bytes  moved
ladders/fourbar_drag.iscene            844 bytes  moved
ladders/free_drop.iscene               634 bytes  moved
ladders/friction_handover.iscene       980 bytes  moved
ladders/friction_tackle.iscene         765 bytes  moved
ladders/gimbal.iscene                  744 bytes  moved
ladders/gimbal_angles.iscene           772 bytes  moved
ladders/handover_corner.iscene         979 bytes  moved
ladders/hinge_lever.iscene             732 bytes  moved
ladders/law_wedge.iscene               809 bytes  moved
ladders/law_wedge_lock.iscene          830 bytes  moved
ladders/law_wedge_smooth.iscene        807 bytes  moved
ladders/living_hinge.iscene            759 bytes  moved
ladders/loaded_wrap.iscene             764 bytes  moved
ladders/magnet_latch.iscene            844 bytes  moved
ladders/parallelogram.iscene           886 bytes  moved
ladders/pendulum_drag.iscene           698 bytes  moved
ladders/pin_friction.iscene            757 bytes  moved
ladders/post_wrap.iscene               696 bytes  moved
ladders/ratchet_clicks.iscene          899 bytes  moved
ladders/ratchet_clicks_mu.iscene       908 bytes  moved
ladders/ratchet_clicks_tenth.iscene       903 bytes  moved
ladders/ratchet_hold.iscene            923 bytes  moved
ladders/scissor_lift.iscene            957 bytes  moved
ladders/screw_lift.iscene              755 bytes  moved
ladders/screw_lock.iscene              736 bytes  moved
ladders/sleeve_bunch.iscene           1095 bytes  moved
ladders/sleeve_friction.iscene         841 bytes  moved
ladders/sleeve_strings.iscene         1007 bytes  moved
ladders/spring_cord.iscene             696 bytes  moved
ladders/spring_preload.iscene          677 bytes  moved
ladders/spring_ring.iscene             688 bytes  moved
ladders/spring_slip.iscene             695 bytes  moved
ladders/spring_stop.iscene             801 bytes  moved
ladders/spun_shaft.iscene              699 bytes  moved
ladders/static_incline.iscene          615 bytes  moved
ladders/tackle.iscene                  716 bytes  moved
ladders/toggle_clamp.iscene            980 bytes  moved
ladders/torsion_lid.iscene             709 bytes  moved
ladders/torsion_swing.iscene           709 bytes  moved
ladders/twist_actuator.iscene          733 bytes  moved
ladders/twist_statics.iscene           715 bytes  moved
ladders/twist_stroke.iscene            739 bytes  moved
ladders/twist_swing.iscene             661 bytes  moved
ladders/winch_stall.iscene            1457 bytes  moved
ladders/world_reactions.iscene         724 bytes  moved
total of the runs                 11542768 bytes  90 runs; 173 of 173 files new or moved
```

A second and a third run moved 0 of 173. `examples/README.md`'s 83
ladder rows give their runs' new sizes. `tools/gen_format_docs.sh`
moved `docs/cli.md` by its version alone (scene-format.md, limits.md,
viewer.md, protocol.md and `tests/limits_keys.txt` unmoved).
`docs/model.md`'s wrong-side paragraph says the WARN is reported once,
at its worst pose (AG.5's verifier's notes 3 and 4).
`tests/runtimes.csv`'s AG rows: the ladders target at each AG rung's
last commit, each tree by `git archive` with a fresh target, timed one
after another with the test executable run directly (AG.1 10.3 s to
AG.6a 11.4, 10.3 to 11.5 between, 1.21.1's tag 11.1 s in the same
configuration): the pack, which the harnesses skip with `--no-pack`,
did not move it.

### What moved

No golden byte. The `regen-golden --dry-run` of each rung that changed a
writer, against the golden digests as G.3 left them (binary_commit
5c2a8c3bf4a0), printed `0 of 232
files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton
iterations 662105 -> 662105` and `moved: 0 of 32 files`: AG.1 at
48cb6fa8, AG.2 at 8539d84d, AG.3 at 177e679e, AG.4 at 220b2165, AG.5 at
d0bcbc01, AG.6a at 0976d867 (AG.0 changed no tracked file, and AG.6 the help text, the docs and
the tests alone, no writer), and the close at be326aaa (the version
bump, the examples and the pages in it):

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new be326aaa66fb)
  moved: 0 of 32 files
```

The shipped `.isim` files moved, a named change of the close: their
npz members stored (AG.2's ruling), their arrays unmoved. New: `involve
export`; `run --no-pack`; `pack --run`, `pack --design` and `pack
--no-check`; the limits keys `export.cells_most`, `export.read_most` and
`design.wrap_side_margin`; the `wrap_angle` wrong-side WARN; the fuzz
target `export_args`. No new scene field, event, column or endpoint.

### Known limits

- **`involve pack` deflates every member**; only the `.isim` `involve
  run` writes stores its npz, so `pack --run DIR` and the run's own
  `.isim` unpack to the same bytes but are not the same file. Whether the
  stored layout extends to `pack` is the owner's (AG.2's verifier's
  question 8).
- **The pack's share is 15.87 % (`r4_stroke`) and 12.21 % (`mk2_cycle`)**
  of a run's instructions, nearly all the meshes' deflate. Copying an
  `.iscene`'s already-deflated mesh members raw into the `.isim` is in
  the ideas file for a later batch.
- **`--design` and `--no-check` are not recorded** in the `.isim`: a run
  made with `--design` has its enforced lines in `summary.md`, and its
  rerun without `--design` does not. `--duration` is the only override a
  run records; a future override flag must be recorded the same way.
- **A wrong side the neighbours nearly fold is not reported**: where the
  neighbours fold the cord within half of `design.wrap_side_margin` of
  straight back, the far side's excess 2 (pi - phi) is under the margin.
  The fix the WARN names, the axis's sign, is right at rest; a wrap
  carried past straight back by the stroke needs the motion changed.
- **`pack` builds no tendon model** (a scene `run` refuses with 65 at the
  model still packs, as a fault report) and prints no near-miss note (a
  misspelt `"desgin_check"` packs without the note `check` prints).
- **`export` reads a table whole**, up to `export.read_most`, even when
  `--frames` narrows it; its time column is always seconds; a column
  name holding a comma cannot be given to `--columns`; and `export RUN
  -o - | head -1` prints two broken-pipe lines and exits 74.
- **`--force --no-pack` leaves a `NAME.isim.part`** an earlier killed
  pack left, unnamed; the next packed `--force` run removes and names
  it. `pack --run DIR` does not check that DIR is a run of SCENE.
- **The viewer lists a run folder holding its `.isim` twice** (above),
  for the next goal.
- **The docs' workflow test runs the commands, not their printed
  output**: README's quick-start numbers (771 bytes, 31 frames) were
  read from the 1.22.0 binary at the close; `docs/cli.md`'s are held by
  its generator.

## 1.21.1 - the outputs held to hand predictions (tag `involve-v1.21.1`, 2026-12-10)

The batch "the outputs held to hand predictions" (rungs AF.0-AF.8), a
patch: no new capability, kind, field, parameter or endpoint. In a
maker's words: **a slipping belt keeps its grip; a lead screw under a
table keeps its thread friction; a gear's loss is the mesh's, not the
catch's; a four-bar's pivot can have friction; the event list counts
landings right.** Six issue reports came out of a test that used the
product only through its docs and compared what a run writes against
hand predictions (each report's scene, an exhibit, is kept outside the
repository; nothing in the gate reads one): five defects in what a run
writes or does (issues 0007, 0008, 0009, 0011 and 0012), and the small
items of the test's log (issue 0010 among them, a docs item).

What did not move: no golden byte (`regen-golden --dry-run` printed 0 of
232 files and 0 of 32 smoke files at every rung from AF.1 to the close,
steps 329606, halvings 172 and Newton iterations 662105 unchanged: no
golden run has a contact, a given coordinate moving under friction, a
lossy coupling through a catch, a slipping closed belt or a dragged
joint in a pin loop), no scene (no reader or writer changed: every scene
reads and writes as 1.21.0 wrote it), no viewer response (no Rust in
`crates/viewer` and nothing under `ui/` changed, so the 150 frozen
responses hold), no dependency (the two lock files move by the
workspace's own crates alone) and no budget (`tests/budgets.toml` did
not move).

### The derivations and the cases, red first (rungs AF.0, AF.1)

AF.0 reproduced each exhibit with 1.21.0's binary, derived each answer
from the scene's numbers and traced each cause to its lines (the record
of each item below). AF.1 made four ladder cases of four exhibits, each
scene the exhibit's as `involve unpack` writes it (a fixed point of
`involve pack` then `involve unpack`), and put each on `RED` through
1.21.0's third outcome (a case that runs and misses its one named
number), each printing its miss:

| case | exhibit | held red by | 1.21.0 read | the answer |
|---|---|---|---|---|
| `belt_hold_slip` | 0007 | the grip, the slack span's tension at the end, 2 T0 / (1 + e^(mu th1)) | 4.4799 N | 5.8537 N +- 1.2e-2 |
| `drive_drag` | 0008 | `drive` at the end, the drag M_f sign(w) | 0 | 0.05 N m +- 1e-8 |
| `coupling_catch_loss` | 0012 | `coupling_loss` over the first frame after the catch, c M_f \|dq_b\| | 0.13490 J | 8.2473e-6 J +- 3.1e-6 |
| `fourbar_drag` | 0009 (cut to 0.5 s, before the stop) | `loop_singular` events over the run | 1 | 0 |

Each case left `RED` at its fix's rung, and `RED` is empty again. The
efficiency-1 twin of the catch is a test
(`a_catch_at_efficiency_one_books_no_mesh_loss`: 0 J at the catch and at
the end). The contact events' case is a unit test on the rule (below).
Each case is shipped under `examples/ladders/` with its run.

### The event list counts landings right (issue 0011, rung AF.2)

A cam dispenser's run wrote `contact_close` and `contact_open` one frame
apart while the gap was open by 17.6 mm and the normal force 4e-20 N:
the rule in `crates/monitors/src/route.rs` closed a spell at any force
over 0, so the solver's zero closed one. **The fix**: a contact closes
above `contact_force_tol(newton_tol) = newton_tol / CONTACT_OPEN_SCALE`
(`crates/tendon/src/solver.rs`), Newton's acceptance on the open row,
whose residual is the force itself (scale 1); never a typed number. The
exhibit (`contact_close`, `contact_open` and all events):

| | closes | opens | events |
|---|---|---|---|
| 1.21.0 | 15 | 14 | 202 |
| 1.21.1 | 11 | 10 | 194 |

The 11 are AF.0's derived landings, 1 + 9 + 1 (the seat, nine landings
under the drive at the cam's zero crossings, one roll-back); the four
pairs gone were at normals of 3.7e-20 to 9.8e-20 N. Only `events.csv`
and `summary.md`'s counts moved; every contact ladder case and
`docs/examples/17-latch` wrote the same bytes. Held by
`a_contacts_force_at_the_solvers_zero_writes_no_event` (a column of
1e-20 N, and one at the tolerance, writes nothing; red at 1.21.0's rule)
and `a_contacts_force_above_the_tolerance_closes_and_opens_once`;
`docs/model.md`'s "The events" and `docs/outputs.md` say it.

### A lead screw under a table keeps its thread friction (issue 0008, rung AF.3)

A joint's friction on a coordinate given by a drive was read and never
written: the solver kept its row as the null `r = ff` (rung 5.2's
reading: a given coordinate's friction enters no free row), so a hinge
on a velocity drive against a drag of 0.05 N m wrote `friction` 0,
`drive` 3.9e-12 N m and no work in the energy's `slide`; in the
issue's bench drill a table-driven screw lost its whole thread friction
and `screw_torque` read 0. AF.0 traced `drive` through every path (a
table, a velocity, a chain, a no-back's hold, a release, a lossy
coupling's given side, a screw): it carried the friction in none.
**The fix** (the owner's ruling (b)): the row is the slip at the given
rate's sign, `ff = -nmax sign(w)` (the drag plus mu times the load), and
stays 0 only at a rate of exactly 0 (a no-back's hold, where it does no
work); it enters the given columns alone, so the motion stays the
drive's, `drive` carries it and the energy's `in` and `slide` its work.
The exhibit:

| | `drive` (N m) | `friction` (N m) | `slide` at 1 s (J) | `in` (J) | `balance` (J) |
|---|---|---|---|---|---|
| 1.21.0 | -1.9e-12 to 0 | 0 | 0 | 0.00035 | 0.000175 |
| 1.21.1 | 0.05 (within 3.9e-12) | -0.05 | 0.05 | 0.05035 | 0.000175 |

Of the 83 ladder runs only `drive_drag`'s moved (its `drive`,
`friction`, energy and `motor_torque`; its `q` and `v` the same); the
19 golden runs AF.0 named (L5's drum, given only under its no-back's
hold) did not move. Held by `tests/ladders/drive_drag` and
`a_given_coordinates_friction_is_its_rows_its_drives_and_slides_at_every_frame`;
`docs/model.md`'s "Friction at a joint" and "Drives" and
`docs/outputs.md`'s `drive`, `friction` and `slide` say it.

### A gear's loss is the mesh's, not the catch's (issue 0012, rung AF.4)

A lossy coupling (efficiency 0.8) whose teeth meet across the backlash
band booked 0.1349 J of `coupling_loss` at the catch, then grew at its
true 0.03 W: `LossBook::step` booked the step's end force over the
step's move, and at a catch that force is the impulse, so the product
was the catch's energy over again (which `balance` already holds), and
it did not shrink with the step. **The fix** (the owner's ruling (a), no
solver split): a step on which the teeth meet books the mesh's slip
work, `(1 / eta - 1)` times the force the mesh passes times the loss's
coordinate's move after contact, the force being the mesh's less the
catch's impulse (the change of the relative rate over its response to a
unit mesh force, read off the step's own Newton matrix, the loss's own
share of the impulse included where the loss rides on a free
`body_a`). The exhibit:

| | the catch's frame | `coupling_loss` at 1 s | `balance` at 1 s |
|---|---|---|---|
| 1.21.0 | 0.134900 J | 0.165318 J | 0.383345 J |
| 1.21.1 | 8.2473e-6 J (the derived c M_f \|dq_b\| to 9e-16) | 0.030426624 J (c M_f \|q_b(T)\|) | 0.518236 J |

A heavy crank driven by a motor, its loss on its own coordinate, books
its catch's four steps under the steady step's at every h from 4e-4 to
2.5e-5 s (1.21.0: 6.4e-4 to 1.15e-3 J over). Held by
`tests/ladders/coupling_catch_loss`,
`a_catch_books_the_meshs_slip_at_every_step_and_no_jump`,
`a_catch_with_its_load_behind_a_train_books_the_meshs_slip_and_no_jump`,
`a_catch_on_a_heavy_crank_books_no_more_than_the_steady_step` and the
energy walk; `docs/model.md`'s "Couplings" and `docs/outputs.md` say
it.

### A slipping belt keeps its grip (issue 0007, rung AF.5)

A motor pulley at full duty under a belt held by a pulley fixed to the
frame: the wrap's marker turned with the pulley, so the belt's material
coordinate advanced by the pulley's surface travel (0.2114 m at 2 s)
while no belt moved, the two spans traded rest length by that much, and
the tensions and the grip decayed for as long as it slipped. 1.18.0's
belt cases held the slip's onset and the ratio, not a sustained slip.
**The fix** (the owner's ruling (a): closed belts in this patch; the
node stays a marker): a closed cord's wrap that slid over a step (`|ds|`
over newton_tol gam, `node_slid`) is rezoned between that step and the
next, its marker held where it stood on the arc, the crossed arc's
material moved from the span it leaves to the other at the upwind
span's strain, and the strain energy that remap releases booked in the
energy's `node`. The exhibit:

| | t (s) | tensions (N) | rest lengths (m) | the motor's turn (rad) | `s` at node 0 (m) |
|---|---|---|---|---|---|
| 1.21.0 | 0.1 | 5.7799, 13.9680 | 0.287350, 0.300210 | 0.35079 | 0.006430 |
| 1.21.0 | 2.0 | 4.4799, 10.8264 | 0.082376, 0.505183 | 10.63434 | 0.211404 |
| 1.21.1 | 0.1 | 5.8586, 14.1582 | 0.294328, 0.293231 | 0.33875 | -0.000548 |
| 1.21.1 | 2.0 | 5.8587, 14.1582 | 0.294378, 0.293181 | 6.80030 | -0.000598 |

The rest lengths move once by the onset's own slip (0.598 mm, the
derived x0 (e - 1) / (e + 1) 0.609 mm) and then hold (2.1e-13 m over the
second second); the ratio stays at the capstan's bound, 2.41664.
`belt_slip`'s and `belt_tensioner`'s onsets (0.296 and 0.297 s) and
ratios (to 10 digits) did not move, nor any of `belt_ratio`'s bytes.
Held by `tests/ladders/belt_hold_slip` and
`a_belt_slipping_keeps_its_segments_rest_lengths` (which replaced AB.4's
`a_belt_slipping_a_segments_length_runs_out_by_name`, the old limit);
`docs/model.md`'s "A belt's slip" and "Nodes" and `docs/outputs.md`'s
`s` and `slide` say what `s` now is.

### A four-bar's pivot can have friction (issue 0009, rung AF.6)

A four-bar on a velocity drive with a drag of 0.05 N m on its rocker
wrote `loop_singular` at the first step (sigma 0.305 against the bound
0.0023, least-norm taken) and stopped at the rocker's first rate
reversal, t = 0.5054 s, "the step does not converge"; drag-free it ran
7 s clean. **The cause** (AF.0, link by link): the drag's row at rest is
the stick, `kf v_r`, and with the crank given the pin's two rows already
fix the rocker's rate, so the saddle has three rate rows on two rate
columns: singular because the stick row repeats the loop's, not because
the loop is near a dead point. **The fix** (the owner's ruling: the hold
first, and it holds; no new unknown, the loop block untouched): a
joint's friction row whose rate a pin loop's rows fix
(`Solver::loop_determined`, a projection by Involve's own Gram-Schmidt
against the loop set's bound) takes the slip at that rate's sign, as a
given coordinate's does, never the stick; a joint the loop leaves a
motion of its own keeps its stick. The exhibit:

| | the 7 s run | events | least-norm |
|---|---|---|---|
| 1.21.0 | stopped at 0.5054 s (5054 steps, 8 halved) | `loop_singular` at 0.0001 s | 1 |
| 1.21.1 | 3501 frames, 70000 steps, 0 halved | none | 0 |

The rocker's angle is the drag-free run's to 1.04e-11 rad at all 3501
frames, its friction -0.05 sign(w) at every frame through three
reversals, and the drag's work in `in` and `slide` alike. Held by
`tests/ladders/fourbar_drag`,
`a_drag_inside_a_driven_loop_slips_at_the_loops_rate_through_a_reversal`,
`a_rate_a_loop_fixes_is_determined_and_a_free_loops_is_not` and (at the
close) `a_drag_inside_an_undriven_loop_holds_it_against_a_weak_motor`
(the same linkage on a motor of 1e-3 N m: the rocker held still, its
friction 2e-3 N m within the drag); `docs/model.md`'s "Closed loops"
and "Friction at a joint" say it.

### The small items (rung AF.7)

- **`winch_stall` checked.** The shipped case had `pitch` 0 with 3.2
  turns wound, which its own design check refused (`drum_capacity`), and
  `examples/README.md` excused it with `--no-check`. It is now wound at
  the cord's diameter (`pitch` 0.001, `pitch >= diameter` asserted), its
  barrel drawn for the 8 mm lever (`radius` = sqrt(R^2 - (pitch / 2
  pi)^2)) and its load hung plumb under the take-off at the stall, both
  derived by its `make_meshes.py`; `check --design` passes (17 poses)
  and the answer stands: the stall 6.240264773952 N (1.21.0
  6.240264773888, the row's tolerance 1e-8), the first stop force at
  0.81 s as before.
- **A flipped stop normal** is refused by the stop's own rule, `stop
  A.land|B.collar: the faces do not face each other (normals not
  opposed)`, judged before the guides are held to their meshes; 1.21.0
  refused it as `guide_off_mesh` with `facing_wrong` among the numbers
  (the owner's ruling (a); `exit_65_a_flipped_stop_normal_names_the_stop`).
- **A drum's static tension** is stated in `docs/model.md`: M = xs (T +
  T^2 / (2 EA)), so T = EA (sqrt(1 + 2 M / (xs EA)) - 1), torque over
  radius less the strain-order term (0.17 % on `winch_stall`), and a
  leaning span adds T (pitch / 2 pi) d / l.
- **A free part's landing** (issue 0010, a docs item): `docs/model.md`
  says, beside the contacts' border rule, that the design check holds a
  body no drive moves at its lay and judges where its gap would close
  seen from there.

Earlier rungs' notes closed on the way: AF.3's (`docs/mechanisms.md`'s
"run since 1.21.1"), AF.4's two wrapping slips, AF.5's on `s`'s wording
(`docs/outputs.md` and `docs/model.md`), AF.6's on `FourBarDrag`'s
comment, and at the close AF.6's stale comment in the slip branch and
its free loop's stick, now held in a run. Left open: the energy walk's
`energy_findings_hold` (ignored in every tier) counts the docs and
golden scenes and not the ladder cases it names (`contact_snap`,
`belt_hold_slip`), AF.5's note 3.

### The close (rung AF.8)

Version 1.21.1 (the workspace, `Cargo.lock` and `fuzz/Cargo.lock` by
`cargo update --workspace --offline`, 13 and 8 entries, the workspace's
own crates alone). The seven examples were packed again by `involve
pack`; `tools/run_examples.sh` after the bump moved 173 of 173 files (90
runs of 10837374 B, `RED` empty so no case skipped), each of them and
the seven scenes by their version stamp alone (`involve.json`,
`trajectory.npz`'s meta and 12 summaries; compared member by member with
the stamp masked); a second run moved 0 of 173.
`tools/gen_format_docs.sh` moved `docs/cli.md` by its version alone
(scene-format.md, limits.md, viewer.md, protocol.md and
`tests/limits_keys.txt` unmoved). `tests/runtimes.csv`'s AF rows: the
ladders target at each AF rung's last commit, each tree by `git
archive` with a fresh target, timed one after another (AF.1 13.3 s to
AF.7 12.5, 12.0 to 13.3 between, 1.21.0's tag 13.4 s in the same
configuration): the four new cases did not move it.

### What moved

No golden byte. Each rung's `regen-golden --dry-run`, against the golden
digests as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of 232 files
the digests file's), printed `0 of 232 files, 0 of 58 runs; steps
329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 ->
662105` and `moved: 0 of 32 files` (the smoke subset's): AF.1 at
b6f10468, AF.2 at 6666d818, AF.3 at 3e804996, AF.4 at 487c1bc4, AF.5 at
425a0748, AF.6 at 014a596b, AF.7 at 117ef556, and the close at 73fedc7c
(the version bump, the examples and the pages in it):

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 73fedc7c43fb)
  moved: 0 of 32 files
```

The shipped runs that moved, each a named change: `belt_slip.isim` and
`belt_tensioner.isim` at AF.5 (item 4: each has a slipping closed belt;
its `s`, rest lengths and tensions after the onset; 182344 -> 180243 B
and 385828 -> 369435 B), `winch_stall`'s scene and run at AF.7 (its
pitch; 891 -> 1457 B and 24310 -> 26051 B), and `docs/outputs.md`'s
quoted `route_slip` row (belt_slip's `slide`, 1.19611e-08 ->
1.17157e-08, the time, place, ratio and bound unchanged). New: the
ladder cases `drive_drag`, `coupling_catch_loss`, `belt_hold_slip` and
`fourbar_drag` with their shipped scenes and runs; the stop's message
for a flipped normal; no new event, column or field.

### Known limits

- **A contact's close under the solver's zero.** A real close whose
  normal force is at or under `newton_tol` (1e-8 N by default) writes no
  event: the solver cannot tell it from 0.
- **A given coordinate at a rate of exactly 0** has no friction (a
  no-back's hold): its stick is undetermined and does no work.
- **A catch on a halved or split step** books its last sub-step's force
  over the whole step's move, the approach included, so it still books
  a jump (AF.4's verifier, a light crank on a motor: 1.98e-5 J at h =
  2e-4 s and 4.71e-6 J at 5e-5 s, some hundreds of steady steps; an
  unhalved catch is clean, and `summary.md` counts the halved steps).
  What would close it: book each sub-step's force times its move at
  the solver's commit. Where the mesh's
  compliance cannot be read (a least-norm step), the row's own force is
  booked, as before.
- **A lossy coupling without backlash downstream of a catch** does not
  converge ("the step does not converge at h = 3.91e-07 s"), at 1.21.0
  and now alike.
- **An open cord slipping on a pulley that turns under it** still
  drains the segment ahead of its wrap's marker by the surface's travel,
  and the run stops by name when it runs out (1.3168 s on AF.0's
  scene, the surface's 0.3359 m against the segment's 0.3314 m), the
  ratio at the bound meanwhile (the owner's ruling (a): measured and
  stated, `an_open_cord_slipping_on_a_turning_wrap_runs_its_segment_out`;
  `capstan_slip`, `post_wrap` and `loaded_wrap` wrap a fixed post and are
  not affected).
- **A belt's rezone is lumped**: a frame shows the solve's state, its
  marker one step's sweep on (about 7e-6 m on issue 0007's scene); steady
  slip is exact.
- **`belt_hold_slip`'s energy walk is a finding** (`MOTOR_STEP`): its
  start, a motor stepped to stall on a light rotor, is not first order
  in its first step, as at 1.21.0.
- **The loop's band.** A joint whose rate a loop leaves free but whose
  share of that motion is under the loop set's bound (`sigma_s`, 2.3e-3
  on `fourbar_drag`) is taken as determined there and slips rather than
  sticks; no shipped scene has one.
- **The rescue's signature** for a given or determined friction row is
  still taken from the trial force; no golden or ladder run rescues one.
- **`winch_stall`'s half-way rows** read 83 % (tension) and 48 % (speed)
  of their tolerances, the lift still leaning on its way up; the stall's
  rows are the case's answer.
- **Two flipped stop faces** are still opposed, so such a scene is
  refused by `guide_off_mesh` with `facing_wrong` among its numbers.

## 1.21.0 - a strike held, a plot whole, the weekly run (tag `involve-v1.21.0`, 2026-12-09)

The batch "a strike held, a plot whole, the weekly run" (rungs
AE.0-AE.7), a fixes release: no new capability, kind, field, parameter
or endpoint. In a maker's words: **a ratchet wheel no longer slips
through a pallet that is still coming down; the viewer's plot waits for
all its data; the weekly CI run passes.** Three things were known wrong
at 1.20.0: issue 0003 (a motor-driven escapement wheel under a
one-sided law passed through the face its pallet had already lowered
onto and ended a half turn wrong, with no `law_past` to say so), issue
0005 (the weekly full-tier job's `e2e` step, on CI's runner for the
first time on 2026-12-08, failed three reference-set tests), and the
ladders' harness gap (`a_wrong_red_row_fails_by_name` no longer reached
`red_check`'s "not 65 naming" branch once `RED` was empty, AD.4's verify
note 5). Six small notes carried from earlier batches close here too.

What did not move: no golden byte (`regen-golden --dry-run` printed 0
of 232 files and 0 of 32 smoke files at AE.1, AE.2 and the close, steps
329606, halvings 172 and Newton iterations 662105 unchanged), no scene
(every scene reads and writes as 1.20.0 wrote it: no reader or writer
changed), no viewer response (no Rust in `crates/viewer` changed, so the
150 frozen responses hold), no dependency (the two lock files move by
the workspace's own crates alone) and no budget (`tests/budgets.toml`
did not move).

### Issue 0003: the strike on a driven follower (rungs AE.0-AE.2)

The exhibit (an issue report's scene, kept outside the repository),
run at its step h = 1e-4 s by 1.20.0: `901 frames, 456 events, 9022
steps (22 halved, 14839 Newton iterations, 1300 least-norm directions,
16 at float64's floor, 27 split, 11 rescued)`, the wheel's `q_a` at the
end -3.1415926535897927 (-pi) where the scene's answer is -pi/2, the
least `law_gap` -9.894e-12 and no `law_past`. `docs/model.md`'s law
section stated it as a known limit ("a follower given by a drive must be
at its seat before the wheel reaches the next face", rung Z.8's
finding), and 1.16.0's section here repeats it; that section is history
and stays as written.

**The cause** (AE.0, link by link, each at its file:line in the
solver): the step over the tooth's foot is committed with the pallet
still above the face (gap +0.0369). The next step's free travel, |v| h
= 3.9e-3 rad, is more than the 1.26e-3 rad of the 0.005 rad face left
above the pallet, so Newton's iterate crosses the crest, where the
law's active rows are the ramp's and the next tooth's (a crest is
concave, so it has no second row) and never the struck face's: the
ramp's row lands `q_a` on its far root, -0.659401, and throws the wheel
on at -1494 rad/s. `law_passed` let the step through, since `q_a` moved
by one piece of the table (its rule, Z.3's, halved a pass over a whole
piece); `law_split` fired at the concave knot but estimated the crest's
instant from that far root and re-split short of the strike until it
was taken whole at the halvings' floor. Every committed state sat on a
table within the row's own tolerance, newton_tol gam = 1e-8 x (h^2 /
max(m)) = 1e-11, and `law_past` reads only the end of a step's gap
against `solver.stop_past` = 1e-6: the error was in the step's path,
which no end-of-step threshold sees, so nothing tripped.

**The answer** (AE.0, derived from the scene's numbers, held by the
ladder case's `derive`): three lifts of the pallet, each strike at
t = 0.232737, 0.432737 and 0.632737 s at 39.07 rad/s, the pallet at
0.149474 rad and the wheel 0.003737 rad up the face (w q_b / y_c), so
the wheel's turn at the end is -3 P = -pi/2 (P = 2 pi / 12).

**The case, red first** (AE.1): `tests/ladders/escapement_strike/`,
its scene the exhibit's as `involve unpack` writes it (a fixed point of
`involve pack` then `involve unpack`; nothing in the gate reads the
exhibit), Static, the wheel's turn at the end -3 P within P / 4 and no
`law_past`. It was held on `RED` by a new outcome: **a case that runs
(exit 0) and reads, and misses the one quantity its row's third column
names** is held red, printed -pi against -pi/2 (the owner's ruling
(a)); a run that exits 0 and reads fails in every other case (the
column naming none or several quantities, or the one it names within
its tolerance: "take it off RED"). The harness's gap closed in the same
rung: `a_wrong_red_row_fails_by_name` reaches "not 65 naming" through a
scene written in the test with a field the format does not have
(`tendons.gears`), not through a ladder case, so the branch is reached
whatever `RED` holds; its rows for the new outcome and their comments
say what happens now. `CONTRIBUTING.md`'s "Cases that wait for a
capability" names the three outcomes.

**The fix** (AE.2, the hold, not the `law_past` floor): a law's step
over **one** crest of its table, with the follower's reach over the
step below the crest's height and the start's rates carrying the
follower into the line of the piece it started on (that line's swept
gap below -max(GAP_HOLD, 4 newton_tol gam)), is halved, not committed,
as Z.3's whole-piece pass is; at the halvings' floor the run stops by
name: `law "<name>"'s q_a passes a crest of its table with the follower
below it in one step at h = ...` (`STABILITY.md`). The swept-gap test is
continuous collision detection's time-of-impact predicate on the line
the step started on; unlike Box2D's, the step is halved rather than
advanced to the impact, so no instant is estimated from a far root. The
exhibit at h = 1e-4 s, before and after:

| | q_a at end | steps | halved | Newton | least-norm | float floor | split | rescued |
|---|---|---|---|---|---|---|---|---|
| 1.20.0 | -3.1415926535897927 | 9022 | 22 | 14839 | 1300 | 16 | 27 | 11 |
| 1.21.0 | -1.5707963267948966 | 9003 | 3 | 13460 | 1145 | 0 | 0 | 0 |

The case left `RED` (empty again) and holds -1.5707963268 to the bit,
in `every_ladder_case_holds` and in the energy walk (three catches and
15 corners named); it also ends at -3 P at h = 5e-5, 2.5e-5, 2e-5 and
1e-5 s. The unit test
`a_step_over_one_crest_with_the_follower_below_it_is_halved_not_committed`
holds the rule's one and none (struck from above the line, and seated
but turning into it; not riding the face, a reach clearing the crest, or
a valley), the taken step ending at the strike, and the named stop.
`escapement_catch` keeps its answers and its run byte for byte; of the
law scenes only `ratchet_hold`'s run moved (a shipped ladder run, not a
golden), its slip wheel at -1.0471975511973282 against -2P to 7.3e-13
(4.0e-13 before), its forces and events the same. `docs/model.md`'s law
section lost the limit's sentences and names the case in its Proved by.

### Issue 0005: the weekly run (rungs AE.0, AE.3, AE.4)

CI run 48186832515 failed three tests of `ui/e2e/` on the runner.

**F-2's nulls** ("a stop's force over mk2's whole cycle is
tendon.npz's", about 500 frames of `null`): a viewer fault, reproduced
on mk2 (491 frames a chunk, 4531 frames) by a Playwright route
answering one chunk's `/api/turns` 503 once, which left
`nulls 491..981 (491 frames)` with the store complete. The cause: the
frames store (`ui/src/frames.ts` `pump`) caught any failure of a
chunk's turns, kept it in `turnsError`, added the chunk's frames
without turns or joints and counted them loaded, so a busy server's 503
(`involve serve` past its response time, likelier on 4 vCPU) left the
stop's series null for good while `complete` said true. A second cause,
also reproduced: the test's `Page.open` could return before the store
existed, and `plotOf` read after a fixed 350 + 150 ms. Fixed on both
sides (AE.3): a retryable turns failure (a 503, or no answer) fails the
chunk, which is asked again as every other side request's is, so its
frames come in with their turns and `complete` is false until they do;
a refusal (422) is still kept in `turnsError`. `plotOf` dropped its
150 ms sleep and waits on the plot's key and a series with a number
wherever the files have one, naming the null frames if it gives up.
The vitest failed on the base and passes; the routed e2e failed on the
base with AE.0's figure exactly and passes, its stop's force
tendon.npz's number for number.

**F-3's pick median and r4's two cuts**: bounds measured on the
development machine that the runner (4 vCPU, Ubuntu's snap chromium)
did not meet: 16.4 ms against 16, and 0.272 % of pixels differing
against `SAME_PICTURE = 0.002`. By the owner's ruling (2026-12-08: the
bounds may rise so the runner passes), each is now a bound per host
(AE.4), chosen by `CI` and printed in the test's line, never a retry,
`ui/e2e/support.ts` `hostBound` refusing by name a pair that erodes
(the runner's not above its measurement, or the development machine's
above the runner's):

| bound | development machine | the runner |
|---|---|---|
| F-3, pickBody's and pickAt's medians | 16 ms (measured 3.90 and 9.20 ms at AE.4; AD.9's 9.10, AC.11's 10.20) | 16.4 x 1.5 = 24.6 ms |
| r4, the share of pixels differing | 0.002 (measured 0.0000 %, twice) | 0.00272 x 1.5 = 0.00408 |

The development machine's bounds did not loosen; the runner's are its
one measurement times `RUNNER_MARGIN` = 1.5.

**The e2e step's browser** (AE.4): the full tier's `e2e` step in
`.github/workflows/ci.yml` installs Playwright's own chromium (`npx
playwright install --with-deps chromium`, the browser the suite is
written against, at the version `ui/package-lock.json` pins with
`@playwright/test` 1.63.0) in place of Ubuntu's `chromium-browser`
snap, whose GL gave r4's 0.27 %; `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD` is
dropped and `CHROMIUM_PATH` is set from Playwright's
`chromium.executablePath()`, the step failing by name when it is empty.
The push-triggered `web app` job installs no browser and did not change.
The development machine still runs nixpkgs' chromium 143.0.7499.40
(Playwright's download cannot run on NixOS); `ui/playwright.config.ts`
and `ui/README.md` say each host's browser.

### The six carried notes (rungs AE.5, AE.6)

- **A joint's mark in a colour of its own** (AC.9's note 3: the
  gimbal's cross nearly lost over the olive Platform in the dark theme):
  every joint kind's mark and a screw's pitch line are drawn in a colour
  chosen against their own body's (`ui/src/theme.ts` `jointMarkColours`:
  the body's colour stepped toward white or black until it stands
  `MIN_DELTA_E` off the body at each of 17 lights and `BOX_MIN_CONTRAST`
  off the background, the hovered mark chosen against the body as drawn
  hovered); `theme.test.ts` holds the floor on every kind's colour and
  the 16-level spread in both themes, screenshots in both themes and at
  360 px, M.1's no-shift tests green.
- **`spun_shaft` opened in the viewer** (AC.10's note 6): `joints.spec.ts`
  runs the ladder case and opens its run, its cylindrical joint's rail
  and ring drawn.
- **The ruler and a closed cord** (AB.7's note 4): `rulerCandidates`
  offers a closed cord's points once, its repeated last point no longer
  a second candidate at point 0 (`ruler.test.ts`).
- **README's design-class table** (AD.9's close note): the `spring`
  class judges the force laws since 1.20.0.
- **`crates/scene/src/lib.rs`'s header** (AB.2's note 3): reflowed at
  "byte / for byte as the", comment lines only.
- **The belt's adjustment names its cause** (AB.5's note 6): the belt
  class's `judge()` names the missing friction at a binding pulley of mu
  0 (e = 1) and gives "laid slack" only at a rest tension of 0, held by
  `a_slipping_belts_adjustment_names_its_cause` on the fixtures
  `belt/frictionless`, `belt/slipping` and `belt/slack`.

Earlier rungs' minor notes closed on the way: `red_miss` refuses a read
of NaN by name (AE.1's note 3), the bumper rows' comments and
`red_check_at`'s unreachable arm (AE.1's notes 1 and 2), CONTRIBUTING's
"got NaN" (AE.1's note 4), `hostBound`'s label printing `CI` as it is
set (AE.4's note 1). Left open, each in a file the close does not touch:
a mirrored `"<="` row in the one-crest unit test (AE.2's note 11, the
sign checked by hand); `ui/src/frames.ts`'s header saying "a 4xx" where
a 429 is retried, and a turns retry's message naming the frames (AE.3's
notes 8 and 9); F-3's comment not saying which median each quoted time
is (AE.4's note 2); `Page.open` returning before the store exists, now
covered by `plotOf`'s wait (AE.0's cause 2); a full-tier test holding
the h = 1e-6 limit's quoted words (AE.2's note 8).

### The close (rung AE.7)

Version 1.21.0 (the workspace, `Cargo.lock` and `fuzz/Cargo.lock` by
`cargo update --workspace --offline`, 13 and 8 entries, the workspace's
own crates alone). `tools/run_examples.sh` after the bump moved 165 of
165 files by their version stamp alone (86 runs of 10318105 B, `RED`
empty so no case skipped); a second run moved 0 of 165; the seven
examples were packed again by `involve pack`. `tools/gen_format_docs.sh`
moved `docs/cli.md` by its version alone (scene-format.md, limits.md,
viewer.md, protocol.md and `tests/limits_keys.txt` unmoved).
`tests/runtimes.csv`'s AE rows: the ladders target at each AE rung's
last commit, each tree by `git archive` with a fresh target, timed one
after another (AE.1 12.8 s to AE.6 12.0, 11.6 to 12.8 between, 1.20.0's
tag 12.7 s in the same configuration): `escapement_strike` and the
one-crest rule did not move it.

### What moved

No golden byte. `regen-golden --rung AE.7 --cause "close" --dry-run` at
e3341db0 (the version bump, the examples and the pages in it), against
the golden digests as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of
232 files the digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new e3341db02cac)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) AE.2's fix changed the step's
arithmetic for a one-sided law and moved no golden (0 of 232 at
fc5c35d6, its print in the same words); of the runs with a law only the
shipped `ratchet_hold` moved, above. New: the stop's words for a step over one
crest; the ladder case `escapement_strike` and its shipped scene and
run; `RED`'s third outcome.

### Known limits

- **A seated follower on a steep face at a small step.** At a step of
  1e-6 s (a hundredth of its scene's) the escapement stops: "the step
  does not converge at h = 3.91e-09 s" at t = 0.432736 s, by name, not a
  silent miss (another cause than issue 0003's, the same before and
  after the fix): the face's line resolves `q_a` to |f'| ulp(q_a) =
  8.9e-15 rad, coarser than newton_tol h^2 / max(m) = 1e-15, so the
  seated row's active set flips. AE.0's crossover on this face is
  h* = 3e-6 s; the scene runs at 1e-4 down to 1e-5 s (`docs/model.md`'s
  law section, the owner's ruling (a)).
- **The one-crest rule's reach.** Halving holds while |v| h / 2^8 is
  less than the face's width above the follower; past it the run stops
  naming the law and the crest. A pass over two or more pieces is Z.3's
  rule, as before.
- **A seated wheel's rows chatter.** While the wheel sits on a face the
  exhibit's run writes `law_open` and `law_close` in pairs every few
  steps (202 pairs, 228 before the fix); the answer is right.
- **The runner's bounds are one measurement on the snap's chromium.**
  The step now runs Playwright's chromium, so the runner's numbers there
  are unmeasured until its next run; a time over 24.6 ms or a share over
  0.00408 is a finding, not a retry. Any `CI` set and not `false` or `0`
  takes the runner's bounds, and the line says so.
- **A server busy for good** keeps a chunk's turns asked again and the
  store not complete, as every frames chunk already is (rung N.6a),
  rather than a complete store whose series is silently null.

## 1.20.0 - force laws (tag `involve-v1.20.0`, 2026-12-08)

The batch "force laws" (rungs AD.0-AD.9), a capability entered by its
ladder. In a maker's words: **a magnet that holds a lid, a damper that
slows it, a bumper that catches it.** Until this release the only force
the tendon solver laid between two points of two bodies was a spring's,
its stiffness times its stretch; a stop or a contact was a constraint,
one-sided by a multiplier. A magnet catch, an air damper and a rubber
foot could not be written, and the ladder's `magnet_latch` and
`damper_terminal`, proposed at Q.7 under 1.11.0's sketch of a force
law, had waited on `RED` since. The batch adds `tendons.forces[]`, each
entry a force along the line between `point_a` on `body_a` and `point_b`
on `body_b` (the world when it names none), with a `kind`: `magnet`
(`F0 (g0 / (g0 + g))^2`, or a table of force against gap ending at 0,
its potential booked in `elastic`), `damper` (`c dL/dt`, its work in
`damp`) and `bumper` (the spring's law gated on compression and clamped
so it never pulls), each stepped through the spring's own kernel, with
outputs, two events, a design check, the protocol and the viewer.

What did not move: no golden byte, and a scene with no force law reaches
none of the new code: it is read, written and run as 1.19.0 did
(`forces_leave_every_scene_before_them_byte_identical`: 162 scenes
without a force law written as 1.19.0 wrote them, 66 of them to their
own bytes, the written forms' digest d0fff1dc at AD.2, and every earlier
walk's count and digest the same, the joints' 156 at 2775f9fb and the
belts' 152 at 0eb94c1e among them; of the 260 scene files hashed in the
repository, the 257 without a force law write the same bytes as at the
parent). `regen-golden --dry-run` printed 0 of 232 files and 0 of 32
smoke files at every rung that built a binary (AD.2 to AD.5, AD.8),
with steps 329606, halvings 172 and Newton iterations 662105 unchanged.
`tendon.npz` keeps every byte of a run without a force law (its two new
arrays and `meta.forces` are written only on a run with one, after every
other array and key), and every viewer answer without the new parameter
is the old one (the 150 frozen responses hold, `v_reference` at AD.6).
The energy record keeps its 8 columns (ruling 5 (a)). No dependency was
added or moved (the two lock files are 1.19.0's at a9ed12d2, and the
version's bump moves the workspace's own crates alone), and
`tests/budgets.toml` did not move.

### The derivation first (rung AD.0)

Before any code, the base was read at `involve-v1.19.0` (fc397fda), the
spring's paths followed stage by stage (reader, lay, law, commit,
outputs, event, design, protocol and app, about 45 file:lines, each the
peer a new kind follows), the three laws derived and the three cases'
closed forms checked by a script against backward Euler by hand. Every
base fact matched the plan, so nothing stopped: the newest format
version 15, so the next 16; 232 golden files of 58 runs; 150 frozen
responses; `energy`'s 8 columns; `docs/examples/` free at 22;
`docs/mechanisms.md`'s 62 catalogue rows, 60 "runs" and 2 waiting for a
force law; the torsion spring the example needs already the joint
spring (1.14.0). Borrowed: the spring's two-point kernel whole (the
ends, the direction, `G = dL/dq`, the residual `qc -= P G`, the force
into the joints' `f3`), only P(L, dL/dt), its slope and the booking
differing by kind; Drake's `LinearSpringDamper` for the element's
shape; Modelica's `Damper` (the dashpot) and `ElastoGap` (a one-sided
spring-damper clamped "so that no attraction occurs"); the pot magnet
datasheets' pull-against-gap fit `F0 / (1 + g/g0)^2`; Simscape's
lookup-table force; the energy record's split, a potential in `elastic`,
dissipation in `damp`. Different: no multiplier, the bumper one-sided as
a force and not a constraint; the gap the distance between the two
points, with no axis and no dipole's torque; a table must end at force
0, so the potential is C1 and Newton's residual has no jump at the last
row; the damping's rate is the step's `(L - L_c) / h`, so the booked
work is never negative to the bit; and the magnet is the step's first
concave potential.

The laws: the magnet's `U = F0 g0 g / (g0 + g)` has slope P (by algebra
and by a central difference at four gaps, 8.0000000032 against 8 at 1
mm), its slope `dF/dg = -2F / (g0 + g)` the step's first negative
stiffness; the table's potential piecewise quadratic, its rows' values
summed as trapezoids; the damper's work `c dL^2 / h >= 0` each step; the
bumper's `P = min(0, k (L - L0) + c dL/dt)` while `L < L0` and 0 past
it, its damping share shown never negative step by step, clamped or
not, and on the steps that cross L0 either way.

The owner's rulings of the planning session: `tendons.forces[]` with a
`kind`, its own arrays and parameter (1 (a)); both the closed form and a
table whose last force is 0 (2 (a)); the damper a kind of its own (3
(a)); g = L between the two points (4 (a)); the magnet's potential in
`elastic` (5 (a)); `magnet_release` at half of F0, a named constant (6
(a)); the bumper never pulls (7 (a)); a stop for a missing tag or
catalogue, the next free number for the example's (8 (a) and (b);
neither arose); and `bumper_settle` a third case (9). The derivation
flagged three readings and two findings, resolved before AD.1: F0 is
F(0), the pull with the points together, and g0 the gap at which the
pull has fallen to a quarter, so a magnet's holding force is the law at
its seat's gap (R1, stated in the format page's rows at AD.2); the
batch's bumper formula mixed sign conventions, and the law is written in
the spring's tension convention, P positive a pull (R2); the old
`magnet_latch` scene, with its `axis`, its two points coincident and a
table ending at 0.32, is retired by rulings 2 (a) and 4 (a) and
rewritten to keep its 8 N and 2 s (R3); the magnet's concave potential
gives backward Euler a per-step gain, still first order, so "never
negative" in the energy prose needs "for a convex potential" (F1); and
`damper_terminal`'s terminal speed carries the solve's error, not the
step's (the step's part 1.45e-11 m/s), so it is step-free (F2). Two
limits of the laws were measured there: `magnet_release` at F0/2 never
arms for a magnet seated farther than `g0 (sqrt 2 - 1)` = 0.414 g0,
where its pull is under the share; and the clamp keeps a critically
damped bumper from rebounding for `beta = v0 / (w x_s) - 1` below the
root of `beta e^(-3 - 1/beta) = 1`, about 20.

### The full tier on the runner (rung AD.0a)

The owner's ruling of the same session: CI's scheduled full tier had
never passed, because the check oracle's freshness guard
(`check_oracle.rs`) asked each scene's mtime to match its index to 1e-5
s, and `tools/pack_reference.sh` packs the reference archive at one
fixed mtime (2026-01-01 00:00Z). The guard now takes the scene oracle's
rule (b1a7d33a): the size, then the mtime to the microsecond, else the
sha256 the index records, so the set unpacked from the archive passes
and a changed scene fails by name ("changed since the oracle was made
(its size)" or "(its content)"). Reproduced both ways on a copy of the
set at the archive's mtime: green, and one byte altered at a kept size
refused naming the scene. The budgets step after it had never run on the
runner; numbers off by more than the margin there are the owner's to
re-baseline.

### The cases, written red (rung AD.1)

The three cases were written on `RED`, each refused by the 1.19.0
binary with exit 65 naming `tendons.forces` ("a field the format's
tendons section does not have"), the refusal quoted at the case:
`magnet_latch` rewritten into the rulings' fields (5e5493e5: `F0` 12.5
N and `g0` 0.004 m, `point_b` on a plate 1 mm behind the seat, no
`axis`; its hold, release and seat's reaction read from the closed form
or a table ending at 0), `damper_terminal`'s terminal speed made
step-free with its tolerance the solve's, `newton_tol / c` plus the
transient left, 2.001e-8 m/s, where `newton_tol` alone had been under
that bound (7c2b3215, AD.0's verify's note), and `bumper_settle`, the
third (5994e8c9: a 0.1 kg part on a vertical slide dropped 1 mm onto a
critically damped bumper, k 1000 N/m, `c = 2 m sqrt(k / m)` = 20 N
s/m, `rest_length` 0.01 m laid at 0.011 m), with its catalogue row
"waits for a force law". AD.0 had sketched `bumper_settle` Static; the
pass line made it Convergence and Energy, and the settle and the strike
are no first-order quantities (the settle is an equilibrium, the
strike's damping impulse misses by `c v0 h (1 - phase)`, whose
coefficient jumps with h), so the case holds the free fall's drop at
the last frame before half the strike time, whose backward Euler error
is `g h t_1 / 2` exactly. Its duration is 0.5 s, AD.0's 1 s cut because
the settle's transient is under a tenth of `newton_tol` by then. Each
derive doc carries AD.0's numbers from its scene; the bumper's asserts
the critical damping, that the clamp never acts (`beta e^(-3 - 1/beta)
< 1`) and the settle's transient, so a rewritten scene that would clamp
fails its derivation rather than passing loosely. Every other ladder row
was unchanged (1667 rows not of the three, identical before and after,
sorted).

The cases left `RED` in the commits that stepped them: `magnet_latch`
and `damper_terminal` at AD.3 (6b5bea52), `bumper_settle` at AD.4
(5e44ecc3), which emptied it. `a_wrong_red_row_fails_by_name`'s rows
name the case that left last (it runs, so each expects exit 0), and
`docs_mechanisms`' mismatch check stages its waiting row on a copy.

### The format (rung AD.2)

`tendons.forces[]` (111ea2b3): each entry a `name` (unique), `kind`,
`body_a`, `point_a`, an optional `body_b` (the world when it names
none) and `point_b`, then its kind's fields: a magnet `F0` and `g0`, or
a `table` of [gap, force] rows; a damper `damping`; a bumper
`stiffness`, `damping` (0 by default) and `rest_length` or `preload`.
Refused by name, each at its field: `F0` and a `table` both or neither;
`g0` missing or beside a table; `F0` or `g0` not above 0; a table whose
first gap is not 0, whose gaps do not strictly increase, whose forces
rise or are negative, or whose last force is not 0 (each at its row,
the order rules after the bounds, so the format's probe of the table's
last number finds its bound); a damper with no damping or damping <= 0
("a damper of none resists nothing"); a bumper's stiffness <= 0 or
left out, damping < 0, both `preload` and `rest_length`, `rest_length`
<= 0, `preload` < 0 (a push at the lay, the builder's reading of ruling
7 (a)); an unknown or missing kind, a field of another kind ("no
stiffness on a magnet: it is a bumper's field"), a body not of the
scene, a name twice, an unlisted field. Three bounds join
`validate::LIMITS`, now 66: `MAGNET_FORCE` (0 to 1e5 N), `MAGNET_GAP`
(1e-6 to 1 m) and `FORCE_TABLE_ROWS` (2 to 1024). A scene whose tendons
give `forces`, an empty list included, is written as version 16
(`FORCE_SCENE_VERSION`, `BALL_SCENE_VERSION + 1`): 1.19.0's reader
refuses the key itself, as it did a law's, coupling's or contact's
(AD.0 had said non-empty); `forces: null` is written as before. Every
earlier scene reads and writes byte-identical (above;
`a_force_law_raises_the_version_written` holds the rest). Until the step
had each law, `Model::new` refused a force law by name (`tendons.forces:
expected no force law: ...`), so the three cases moved from the
reader's refusal to the model's and stayed on `RED`.

`STABILITY.md` names each refusal; `docs/scene-format.md` and
`docs/limits.md` were regenerated by `tools/gen_format_docs.sh`. The
`scene_json` fuzz corpus is seeded with the three cases and a fixture,
each as given and as Involve writes it, and 38 refusals (46 seeds, each
checked through `involve check` to refuse at its field); `scene_mutate`
takes the four as seeds (17 to 21) and 35 inputs reaching each
force-law refusal an edit can make (e1b2e680); each target ran its
corpus and 120 s fuzzed without a crash (508398 and 30483 runs).
`STABILITY.md`'s `scene_mutate` cell says which earlier inputs keep
their seed: an input picks `seeds[seed % seeds.len()]` by its first
byte, so every hand-made input of an earlier rung (byte under 17)
chooses the seed it chose and the fuzzer's own inputs with a larger byte
land on other seeds (e973bf6e; e1b2e680's message said otherwise).

### The step (rungs AD.3 and AD.4)

The magnet and the damper (AD.3, 6b5bea52): each a force P along its
line through the spring's kernel unchanged. The magnet's `P = F(L)`,
the closed form or the table read straight between rows and 0 past its
last, with `kk = dF/dL` (negative) in the Jacobian and `U(L)` in
`elastic`; the damper's `P = c (L - L_c) / h`, `kk = c / h`, its work
`c dL^2 / h` in `damp`. Every reader of a two-point force on a body
reads them: the slide's friction bound and its derivative, the thread's
axial force, the hinge's thrust bearing and the joint reactions'
`forces_on`. A law laid with its two ends at one point is refused by
name at the lay (exit 65, `a_force_law_laid_at_one_point_is_refused_by_name`,
e2d5eeae); a length reaching zero or a line reversing stops the run
naming it. Unit tests derive every bound from a scene's constants: the
magnet's P is its potential's slope to the difference's error
(`a_magnets_pull_is_its_potentials_slope`: 8 N at 1 mm, off by 1.12e-10
against 8.61e-10; a table's rows to 4.34e-13), each law's Jacobian
column is its central difference
(`each_force_laws_jacobian_block_is_its_central_difference`: the closed
form's `kk` -1851.852 N/m at 2 mm, the table piece's -1500, the
damper's 5000, within 6.91e-9 against 3.55e-7), the damper's work a
step is `c dL^2 / h` and never negative over 400 steps
(`a_dampers_work_a_step_is_c_dl2_over_h_never_negative`: 3.664427e-2 J
booked), and a magnet across a rough slide moves its bound by `mu F(L)`
(`a_force_law_across_a_rough_slide_moves_its_friction_bound`).

`magnet_latch` first failed twice, and AD.3 measured before deciding.
Its onset was read past 1 um, and past the release the door runs away
as `e^(w t)`, `w = sqrt(|F'| / m)` = 179 rad/s, so it read 18 mN past
the hold against a tolerance of 4 mN; the onset is now read past
`REST` = 1e-12 m, the detent's practice, its lag `(6 m REST / r)^(1/3)
r` = 2.1e-4 N asserted under a tenth of the tolerance. The energy walk
put 27 frames outside its bound at h = 0.5 ms; AD.0's F1 rule said
"record R and stop", but every frame's R shrank fourfold a halving, so
the record books the magnet whole, and the walk's premise was what
failed: backward Euler overstates the runaway's growth, a second-order
share of about `h w . w t*` (0.65 at 0.5 ms, measured 0.49). The case's
step is 0.125 ms (0.163, measured 0.13, under `ORDER_BAND` 0.2), and its
derive asserts it; no tolerance was loosened. The two new packed runs
brought the examples' runs to 10,170,339 B, over E.4's bound of 10 MB;
the owner's delegate raised it to `12 * 1000 * 1000` (4ce7d483), the
comment keeping the earlier measurements and the room left, and the
next batch past it asks again.

The bumper (AD.4, 5e44ecc3): `solver::bumper_law`, with `s = k (L -
L0) + c dL/dt`, open at `L >= L0` (P and `kk` 0), engaged while `s < 0`
(`P = s`, `kk = k + c/h`) and clamped where `s >= 0` (`P = 0`), its
`k min(0, L - L0)^2 / 2` in `elastic` and its damping share `P - k (L -
L0)` in `damp` (`c dL^2 / h` engaged, `k (L0 - L) dL` clamped, each >=
0). L0 is set at the lay, the `rest_length` or the laid length plus
`preload / k`; a `rest_length` longer than the laid length without a
preload is refused by name at the lay, exit 65
(`exit_65_a_bumper_laid_compressed_without_preload`), with the
shortfall printed: "force law pad: a bumper laid compressed without
preload (0.011 m laid, 0.001 m shorter than its rest_length 0.012 m:
give its push at the lay as preload)". A bumper stated touching is
allowed the laid length's rounding, `LAY_ROUNDING_EPS` (16) eps of its
points' sizes, so it builds wherever it sits (0.036 - 0.025 rounds to
0.010999999999999996; f48b9ab7, AD.4's verify's defect). Newton takes
the active piece's slope at each iterate and the strike is not split at
L0: `bumper_settle` took 0 halvings and 0 rescues at h, h/2 and h/4,
1385 Newton iterations over 1000 steps, so no step-start mode was
needed. Unit tests: the law zero open and the spring's closed
(`a_bumper_is_zero_open_and_the_spring_s_law_closed`, -201 N at 1 mm
pressed), the clamp on a fast rebound
(`a_bumpers_clamp_keeps_it_from_pulling_on_a_fast_rebound`: 32 steps
engaged, 40 clamped, 128 open, P <= 0 and the damping work >= 0 on
each), the Jacobian on each side of L0 and clamped
(`a_bumpers_jacobian_is_its_central_difference_on_each_side_of_l0`),
and `every_force_law_builds_in_the_scene_s_order`. AD.3's verify asked
for the thread and the thrust under test (e7f739ca): a pressed bumper
and a point spring of the same k, c and L0 give `screw_lift`'s nut the
same thread bound, 1519.8334107683634 N, columns, rows and Jacobian
(`a_bumper_on_a_screw_enters_the_threads_normal_force_as_a_spring`),
and a magnet along a rough hinge's axis loads its thrust bearing with
`F0 (g0 / (g0 + L))^2` = 8 N, its bound `mu radius` times it, 1.2e-2 N
m (`a_magnet_along_a_hinges_axis_loads_its_thrust_bearing`).
`docs/model.md`'s energy balance names the new shares (6c24d9c1).
Against AD.3's ladders target, the halvings stayed 1501 and the packed
runs' rescues 505; the 8000 new steps are `bumper_settle`'s four runs.

### The ladder cases and their numbers (rungs AD.1, AD.3 and AD.4)

- **magnet_latch** (Static): a 0.1 kg door on a slide seated on its
  stop, a magnet of `F0` 12.5 N and `g0` 0.004 m across a 1 mm gap, a
  load ramped at 4 N/s. Its hold is `F(L_s) = 12.5 (0.004 / 0.005)^2` =
  8 N, read as the load at the door's onset: 8.002 N (tolerance 4e-3,
  half a frame of the ramp); its release `F(L_s) / r` = 2 s, read
  2.0005 s (1e-3); the seat's reaction at 1 s `F(L_s) / 2` = 4 N, read
  to 8.9e-16 (1e-8). Its step is 0.125 ms (above). The energy walk holds
  it at 0.526 of its bound.
- **damper_terminal** (Convergence): a 0.05 kg part falling against an
  air damper of 0.5 N s/m, `tau = m / c` = 0.1 s. Its terminal speed
  `m g / c` = 0.981 m/s, step-free, read 0.98099999701 (error -2.99e-9,
  tolerance 2.001e-8; the same at h, h/2 and h/4 to 1.2e-9); its speed
  at tau, `v_t (1 - 1/e)` = 0.62011026821 m/s, read 0.61920991883 at h
  (error -9.003e-4, tolerance 1.804e-3), the errors' ratios 1.99792 and
  1.99896 against AD.0's predicted `2 (1 + Dh / 2C)` = 1.99792. The walk
  holds it at 0.0199 of its bound.
- **bumper_settle** (Convergence and Energy): the part's drop at `t_1` =
  7 ms, `g t_1^2 / 2` = 2.40345e-4 m, read 2.5751250e-4 (error 1.717e-5
  = `g h t_1 / 2`, tolerance 3.434e-5), the ratios 2 to 5e-14; its force
  at rest `m g` = 0.981 N, read 0.98100000320 (1e-8), and its
  compression `m g / k` = 9.81e-4 m, read 9.8100000049e-4 (1e-11), each
  the same at h, h/2 and h/4 (8.06e-9 and 3.93e-12); and no frame after
  the strike without a push, since `beta` = 0.42784 gives `beta e^(-3 -
  1/beta)` = 0.0020574 < 1 and a least push of 0.978982 N. Its strike
  at `sqrt(2d / g)` = 0.0142784 s is `bumper_strike`'s. The walk holds
  it at 4.831e-2 of its bound, no catch named (`CATCHES` unchanged), its
  `elastic` from the state and no `damp` below zero.

`every_ladder_case_holds` holds each on its scene translated and turned;
no new case halved a step. `docs/mechanisms.md`'s three rows read "runs"
(63 catalogue rows, 0 waiting).

### The outputs, the events and the design check (rung AD.5)

`tendon.npz` gains **`force_law_force`** (N, P in the spring's sign: a
magnet's pull positive, a bumper's push negative) and
**`force_law_length`** (m, L: a magnet's gap), F x force laws, named by
**`meta.forces`**, each its `{"name", "kind"}` (as `meta.pins` gives a
pin's name beside its normals), the meta's last key; written only on a
run with a force law, so every other run's bytes hold. AD.4 had pulled
the columns forward as `force_law` and `force_length` for
`bumper_settle`'s read; AD.5 named them as the goal does (aee72446).
`a_force_law_run_writes_its_force_and_length_named_by_the_meta` holds
every frame of `bumper_settle` to the law derived from its `q` and `v`.
The three packed ladder runs were rewritten by `tools/run_examples.sh`
for their meta and then their events, no other file moving.

Two events (9c819429, `crates/monitors`): **`magnet_release`**, when a
magnet's pull falls under `MAGNET_RELEASE_SHARE` (0.5) of its F0 (a
table's first force) from at or above it, once a spell and re-armed
above it, a magnet laid under the share never armed (values
`force_law`, `pull`, `gap`, `threshold`); **`bumper_strike`**, when a
bumper's length falls under its free length from at or past it, once a
closing, open again only at or past L0, so a clamped bumper is still
closed (values `force_law`, `speed`, `length`, `rest_length`, the speed
the rate its length closed at the last open frame, `-G v`). Each is on
`body_a`, judged at the output frames. Held by
`a_magnet_pulled_off_is_one_release_and_one_holding_none` (one release
at 0.218 s under a 40 N/s ramp, the pull 6.240 N under 6.25 and the gap
past `g0 (sqrt 2 - 1)` = 1.657 mm; none under the hold, none for a
magnet laid 3 mm off at 4.08 N, never armed) and
`a_bumper_struck_is_one_event_a_closing_and_one_pressed_none` (one
strike at 0.015 s, its speed 0.13734 m/s equal to `g t_open` to 1.3e-16,
against the contact speed 0.14007; none pressed or short of its pad;
undamped, 3 strikes for 3 closings), and through the binary by
`a_force_law_run_writes_its_release_and_strike_rows`:
`2.030000,magnet_release,Door,force_law=catch pull=6.12094
gap=0.00171618 threshold=6.25` and `0.015000,bumper_strike,Part,force_law=pad
speed=0.13734 length=0.00987916 rest_length=0.01`.

The design check judges the force laws in the `spring` class (8016f449;
a class of its own would need README.md's class table, outside the
rung's paths), region **`force <name>`**: a WARN on a magnet whose pull
at its gap at rest is under the load it faces along its line, `P* =
(G^T M^-1 Q) / (G^T M^-1 G)`, Q the generalized force of gravity, the
loads at t = 0, the springs, the joint springs, the cords at their
lay's tension and the other force laws on the free joints, `G = dL/dq`,
each a central difference over `FD_STEP` (1e-6, the `involve limits`
key `design.force_fd_step`); a REFUSE (exit 65) on a bumper laid
compressed beyond its rest length without a preload, judged by the
run's own lay of that law alone, so `check` and `run` cannot disagree,
its adjustment the preload `k (rest_length - laid)` that lays it.
AD.5's verify found the WARN reading `L / h` for a gap under the
difference's step (a magnet laid touching warned at 1000 times its
load); G is now the difference of the line's ends read along its
direction at rest (5b5516ce). The nine fixtures under
`tests/design/force/`, written by `make.py` with their thresholds
derived: `magnet_weak` and `magnet_holds` at 1.01 and 0.99 of `F(L_s)`
= 8 N (WARN, need 8.0800 N; none), `lid_weak` and `lid_holds` at 1.01
and 0.99 of the torsion spring's `k* = (F(L_s) a + m g c) / 1.2`
(WARN, need 8.0878 N; none), `bumper_compressed` (REFUSE, preload 1.0000
N) and `bumper_touching` (none, the lay's rounding builds it),
`magnet_touching_weak` and `magnet_touching_holds` at a gap of 1e-9 m
(WARN at the load, 12.6250 N, and none, the run agreeing with one
release and none) and `magnet_rounded_holds` at a rounding gap of
5.6e-17 m (none); held by `each_class_triggers_and_just_does_not` and
`a_magnet_that_cannot_hold_is_warned_and_a_bumper_laid_compressed_refused`.
The ladder's `bumper_settle` and `damper_terminal` check with no finding.

### The protocol and the viewer (rungs AD.6 and AD.7)

`/api/nodes?forces=1` adds a last field `forces` (d84e5a17): each force
law's name, kind, ends (`body_a`, `body_a_index`, `point_a`, `body_b`,
`body_b_index`, `point_b`) and its kind's parameters under the scene
format's names (a magnet's `F0`, `g0` and `table`, a damper's
`damping`, a bumper's `stiffness`, `damping` and `rest_length` at the
lay, the solver's L0, null where the model or the lay refuses the
scene), and with `looks=1` its kind's colour (`lay::FORCE_COLOURS`,
`#d0453a`, `#8a6fc8`, `#a8643a`, held to `FORCE_KINDS` and to the
protocol's words; the format gives a force law no `color`).
`/api/turns?forces=1` adds a last field `forces`, each one's force and
length a frame from `tendon.npz`, matched to the scene by `meta.forces`'
`{name, kind}` entries; a mismatch by name, kind or count, or a forged
entry, is 422 naming the file. Both are read as `bends` is (`-1`, `x`,
`1.5` and empty each 422 naming `forces`), capped at `TURNS_VALUES_MAX`
(509 magnets of 1024-row tables refused by name, 1049558 values against
1048576), `[]` for a scene with none, and byte for byte the old answer
without them. `crates/viewer/tests/forces.rs` (14 tests) holds the
scene alone and its run answering the same, and the series bit for bit
(`magnet_latch` and `damper_terminal` 5002 values each, `bumper_settle`
1002). The 150 frozen responses hold ("108 of 150 responses the
reference's to the byte; 42 decimated"). Written into `ui/PROTOCOL.md`
("The force laws' series") and `STABILITY.md`'s API and npz rows, and
fuzzed (b5857345): 26 `api` seeds and 3 `npz` seeds, the corpora
replayed clean (1789 and 1078 runs) and 60 s fuzzed clean each (33706
and 37524 runs).

The app draws each force law between its points every frame
(`ui/src/forcelaw.ts`, 578ced68), in its kind's colour: a magnet as its
two faces exactly its gap apart, each with a back plate; a damper as a
dashpot, its cylinder half its lay's length (`DAMPER_CYLINDER_SHARE`) on
`body_a`'s point, the piston moving with L until it reaches the bottom
or the mouth, the rod to `body_b`'s point; a bumper as a pad, its face
at L0 open and at L pressed, its radius keeping its volume up to
`BUMPER_BULGE_MAX` (2). The glyph is `FORCE_GLYPH_SCENE_FRACTION`
(0.005, half the spring's default coil share) of the scene. Hovered
with its law, ends, state, force and length; a Force laws section in
Components after the Laws, with a count, show and hide, kept across a
reload; selected, read out and compared as an element; its force and
length plotted and exported; `magnet_release` and `bumper_strike`
marked by a dot at the glyph, selecting it, their values in the
settings' units (2e7c3e8d). `ui/e2e/forcelaw.spec.ts` (14 tests) holds
each glyph to the run's poses and lengths within 1e-6 m (the magnet's
faces 0.0017161820540 m apart at its release frame, against the run's
gap 0.0017161820789; the pad's face at 0.0090189999995 m settled), the
hover's words to `tendon.npz` within their rounding at 1400 and 360 px,
and a server that refuses `forces` (as one before 1.20.0) drawing the
run as before (ec6f6351); `export.spec.ts` holds the plotted and
exported `force_law_force` and `force_law_length` to the file's arrays
(largest differences 0 and 1.8e-15 mm over 501 frames); the no-shift
test's item 19 holds `bumper_settle` at 1400, 1000 and 360 px in both
themes; screenshots in both themes at 1400 and 360 px. vitest: 981
tests over 60 files. `ui/README.md`'s guide (and `docs/viewer.md`)
describe it, its shares held to the constants; `CONTRIBUTING.md`'s peer
table has a row for each of the three, the spring their peer, and says
what they skip (the scene's colour, the width control) and why.

### The docs and the example (rung AD.8)

`docs/examples/22-lid/` (bbd09b5b): a printed lid 100 mm long, 0.05 kg,
on a hinge with a torsion spring of 0.01 N m/rad, let go 60 degrees
open, closing against an air damper (10 N s/m, 30 mm from the hinge)
onto a rubber pad (a bumper of 2000 N/m and 10 N s/m, 5 mm free, at 80
mm), where a magnet (`F0` 0.5 N, `g0` 0.002 m, across a 0.5 mm cover at
90 mm) holds it until a finger's pull at its front edge, ramped 0.2 N a
second from 1.5 s, opens it. Its `claims.json` holds the closing time,
the pad's strike, 0.6978 s within 0.0005 s, against an RK4 integration
of the lid's equation of motion at a hundredth of the run's step
(0.697761732 s; the run reads 0.6977264 s, backward Euler's first-order
lag of 3.5e-5 s); and the release force in closed form, `(m g d + F0
(g0 / (g0 + g))^2 a - k phi_r) / r` = `(0.05 x 9.81 x 0.05 + 0.32 x 0.09
- 0.01 x 1.447198) / 0.1` = 0.388530 N, within 0.002 N (the run reads
0.389704 N, 0.00117 N above, the dampers' drag as the pad relaxes under
the ramp, derived as 0.00114 N); its events one `bumper_strike` at
0.698 s and one `magnet_release` at 3.490 s; `involve check` with no
finding. Every number is derived from the scene by
`the_lids_closing_time_and_release_force_are_derived_from_its_scene`,
and `the_energy_balance_holds_on_every_docs_example` holds it at 0.384
of its bound, worst at the strike. The example's first draft (a 2 N
magnet, a pad of 20000 N/m and 20 N s/m) struck at 0.321 m/s and the
walk measured 1.5 times its bound at the strike, the bumper's damping
switching on unsplit in the step it closes; the committed scene strikes
at 0.177 m/s. The claims' reader reads `force_law_force[NAME]` and
`force_law_length[NAME]` by `meta.forces`; `building-scenes.md` has the
recipe ("A magnet, a damper, a bumper.") and "A lid, whole".

`docs/model.md`'s "Force laws", after "Springs" (edfb0133): each kind's
law in the spring's convention, the magnet's potential in `elastic` and
the step's share on a concave potential, the damper's work in `damp`,
the bumper's gate and clamp with no multiplier, the lay and its
refusals (65) and the run's stop (exit 1), the version written, the
outputs, the events, the design check and the viewer; its Proved by
names the three ladder cases, AD.3's and AD.4's unit tests, the
reader's, the outputs', the events' and the viewer's tests and the
example, held by
`the_force_laws_section_states_its_rules_and_names_its_proofs` (the
cases, examples and unit tests read from the folders and the sources:
"3 ladder cases, 1 examples and 14 unit tests named").
`docs/mechanisms.md`'s magnet, damper and bumper rows read "runs" and
each links its proof, `model.md#force-laws` (da962625), held by
`every_link_names_a_heading_of_the_folder_and_the_force_law_rows_link_their_proof`.
`docs/scene-format.md`'s `tendons.forces[]` no longer says the tendon
mode refuses a force law, stale since AD.3 and AD.4 (a9ed12d2);
`docs/README.md`'s `model.md` row names the force laws.

### The close (rung AD.9)

- The version is 1.20.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved: 21 version lines in the two files,
  bace0b45); README's release names are 1.20.0's.
- The seven examples are packed by 1.20.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: 163 of 163 files
  moved by their version stamp alone (the `involve` key of each
  manifest, of each run's `meta.npy` and of `summary.md`; every array
  and every other line the same), 85 runs of 10249665 bytes, `RED`
  empty so no case skipped; a second run printed "0 of 163 files new or
  moved" (49dde1b4). Three ladder rows of `examples/README.md` whose
  run's size now rounds to another tenth (`loaded_wrap`, `sleeve_bunch`,
  `spring_preload`) were brought to their files.
  `crates/involve/tests/files.rs` holds every run and ladder scene to
  the binary (17 tests green).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version, 9f48e051); `scene-format.md` (last moved at a9ed12d2, AD.8),
  `limits.md`, `viewer.md`, `protocol.md` and `tests/limits_keys.txt`
  did not move at the close. The docs archive packed by
  `tools/pack_docs.sh` has 103 members, `docs/examples/22-lid/` among
  them.
- `tests/runtimes.csv` has the AD rows: the ladders target's wall time
  on each AD rung's last commit's tree, 12.4 to 13.5 s from AD.0a to
  AD.8 (1.19.0's tag 13.0 s in the same configuration, under a load
  average of 8 to 22), each tree with a target folder of its own: the
  force-law cases run from AD.3 and the time is still the docs
  examples' energy walk's.
- `docs/mechanisms.md` reads "runs" on every row: 63 catalogue rows and
  the 5 of "The ladder's other cases", none waiting.
- The earlier rungs' notes closed here: `building-scenes.md`'s 22-lid
  section no longer states the closing time's step error, which no test
  held, and names the magnet's WARN by its class `spring` and region
  `force <name>` (AD.8's notes 2 and 3, 4f271f4f). Left open, each in a
  file the close does not touch: a force law under test on a thread's
  and a hinge thrust's other readers beyond AD.4's two (AD.3's note 8);
  `ui/PROTOCOL.md`'s `npz` fuzz paragraph naming one scene and one seed
  where the target reads two and is seeded with three, and the fuzz
  crate's `npz.rs` unformatted (AD.6's notes 1 and 2); a comment in
  `ui/src/forcelaw.ts` naming the selection kind `force` for
  `force_law`, and `main.ts` spelling out `lengthName`'s branch (AD.7's
  notes 1 and 2); `TendonForce`'s doc in `crates/scene/src/tendons.rs`
  still saying the tendon mode refuses a force law (AD.8's note 4).

### What moved

No golden byte. `regen-golden --rung AD.9 --cause "close" --dry-run` at
9f48e051 (the version bump, the examples and the pages in it), against
the golden digests as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of
232 files the digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 9f48e051b325)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any AD rung had moved would show here. New:
the scene format's version 16 with `tendons.forces[]` and its kinds
`magnet`, `damper` and `bumper` with their fields; `validate::LIMITS`'
`MAGNET_FORCE`, `MAGNET_GAP` and `FORCE_TABLE_ROWS`; `tendon.npz`'s
`force_law_force`, `force_law_length` and `meta.forces`; the events
`magnet_release` and `bumper_strike`; the design check's force-law
findings in the `spring` class, region `force <name>`, and the `involve
limits` key `design.force_fd_step`; `/api/nodes?forces=1` and
`/api/turns?forces=1`; none moves an earlier byte. The new cases' packed
scenes and runs are examples written by `tools/run_examples.sh`, not
goldens.

### Known limits

- **No dipole's torque.** Each law acts along the line between its two
  points, its gap that line's length (ruling 4 (a)): a magnet has no
  orientation, so a lid turned on its catch feels no twist from it, and
  two magnets side by side pull as two points.
- **A law by table only for the magnet.** A magnet's pull is the closed
  form or a table of force against gap ending at 0; a damper is linear
  (`c dL/dt`) and a bumper is the spring's law, linear in both its
  stiffness and its damping: no nonlinear damper, no damping by a table,
  no progressive rubber.
- **Kelvin-Voigt's force jump at the strike.** A bumper's damping
  switches on in the step it closes, so its force jumps by `c v` at the
  strike, and the step does not split there: the strike's damping
  impulse misses by `c v0 h (1 - phase)`, whose coefficient jumps with
  h, so the strike is no first-order quantity (`bumper_settle` holds the
  free fall before it and the settle after it), and a hard, fast strike
  can put the energy walk past its bound there (22-lid's first draft, a
  pad of 20000 N/m and 20 N s/m struck at 0.321 m/s, measured 1.5 times
  it). The clamp that keeps it from pulling ends a critically damped
  rebound only for `beta e^(-3 - 1/beta) < 1` (`beta` about 20).
- **A bumper acts between its two points.** It has no contact geometry
  (a contact between patches is 1.15.0's), and it is one-sided as a
  force, not a constraint: a strike hard enough to close it to
  zero length stops the run, naming it.
- **`magnet_release` arms at half of F0** (ruling 6 (a)): a magnet seated
  farther than `g0 (sqrt 2 - 1)` = 0.414 g0 pulls under the share at
  rest and never arms, so its letting go is not an event.
- **The magnet's potential is concave**: backward Euler gains a little
  energy a step on it (first order), and a runaway past the release
  grows faster in the step than in time by a second-order share of about
  `h w . w t*`, so `magnet_latch` steps at 0.125 ms.
- **22-lid's release force** reads the ramp at the pad's free length,
  which the dampers delay as it relaxes: 0.00117 N above the closed form
  in the run, the derivation's `(c_b b^2 + c_d c_l^2) rate / (k_b b^2)`
  = 0.00114 N leaving out the magnet's negative stiffness at the seat
  (AD.8's verify measured 0.00119 N); all inside the claim's 0.002 N.

## 1.19.0 - joints of more than one coordinate (tag `involve-v1.19.0`, 2026-12-08)

The batch "joints of more than one coordinate" (rungs AC.0-AC.11), a
capability entered by its ladder. In a maker's words: **a ball socket, a
shaft that turns and slides, a gimbal, a part that is simply free.**
Until this release every body the tendon solver stepped had one
coordinate: a slide's travel, a hinge's angle, a screw's travel. A
printed ball-and-socket, a shaft that turns in a bearing and slides
along it, a camera on a two-axis gimbal could only be built as hinges
and slides in series, and the scene format's `free` kind, which the
particle solver had always read, was refused in the tendon mode. The
batch adds four kinds: `ball` (three coordinates), `cylindrical` (two),
`universal` (two) and the tendon mode's `free` (six), each stepped
through the chain's columns, with friction, outputs, a design check,
the protocol and the viewer.

What did not move: no golden byte (below), and a scene with no joint of
more than one coordinate reaches none of the new code: it is read,
written and run as 1.18.0 did
(`joints_leave_every_scene_before_them_byte_identical`: 156 scenes
without such a joint written as 1.18.0 wrote them, the written forms'
digest 2775f9fb at AC.2, and every earlier walk's digest the same, the
belts' 0eb94c1e among them); the particle solver's `free` body reads as
1.18.0 read it, its `parent` and its drives included
(`the_particle_solvers_free_body_reads_as_it_did`). A body of one
coordinate keeps every line of its old path: the new kinds are new
match arms and no existing arm changed (AC.3), and `regen-golden
--dry-run` printed 0 of 232 files and 0 of 32 smoke files at every rung
that built a binary (AC.2 to AC.7, AC.10), with steps 329606, halvings
172 and Newton iterations 662105 unchanged. Its `tendon.npz` keeps every
byte (`meta.coords` is written only on a run with a body of more than
one coordinate), and every viewer answer without the new parameter is
the old one (the 150 frozen responses hold, `every_v_response` at
AC.8). No dependency was added or moved (the two lock files differ from
1.18.0's by the workspace's own crates' version alone), and
`tests/budgets.toml` did not move.

### The derivation first (rung AC.0)

Before any code, the four kinds' maps, the step's update and the cases'
closed forms were derived, and every element that touches a body
inventoried with whether it goes through the chain's columns (`Kin`):
23 rows, cords to outputs (AC.0's report counted 22; AC.5 read the
table as 23). Borrowed: the motion subspace (each kind its columns S,
one point column and one spin column a coordinate, which `Kin::col` and
`Kin::spin` already were for n = 1, Featherstone ch. 4); the joint-space
inertia summed over the columns that move each body (`chain_inertia`
already was that sum, body first); the angular velocity as a ball's
rate (Featherstone's `S = [I; 0]`, MuJoCo's ball `qvel`); the
multiplicative update of the rotation (MuJoCo's `mju_quatIntegrate`);
Drake's universal and cylindrical as hinges and a slide in series.
Different: a ball's coordinate is the rotation vector `phi = log(R_own)`
(three numbers, `|phi| <= pi`), not a quaternion, so q is as long as v
and every array sized by q keeps a column a rate; the rate is in the
parent's carried frame, as a hinge's axis is, so the update is a left
product, `exp(phi1) = exp(h w1) exp(phi0)`; the step is implicit, so the
update's derivative `h J_l(h w1)` enters Newton's Jacobian where a
one-coordinate joint has `h` (MuJoCo does not carry it); a free body's
travel is its centre of mass's, so its 6 x 6 block is `diag(m I, Iw)`
with no coupling; and no floating base under a chain.

The singularity, named: three hinges in series (an Euler
parameterisation) lose a direction when the middle angle is at a
quarter turn, the gimbal lock; the rotation vector stepped
multiplicatively has three fixed columns at every pose, so the dynamics
has no singular pose and the design check has nothing to refuse there.
The one seam is the output's `log` branch at `|phi| = pi`, where the
coordinate flips sense and the pose, `exp(phi)`, is continuous. A
universal's two spin columns, `R_C a` and `R_C rot(a, alpha) b` with
`a . b = 0`, are independent at every pose. Why the one-coordinate path
is kept rather than specialised: the general block reorders the same
sums (`axial_inertia` against Kane's block, `Frame::vel`'s expanded
product against `dot(cross)`, CRBA's order against `chain_inertia`'s
body-first order), so a body on the world moved into it would move its
last bits; the rule was to dispatch, not specialise.

The owner's rulings of the planning session: hold the batch until
`involve-v1.18.0` was tagged (1 (a); the tag was the batch's start,
3a240374); the ball's friction a moment bound on its reaction, because
1.17.0's reaction-read row exists and a ball has that reaction (2 (a),
applied at AC.6); a free body with a `parent` refused by name (3 (a));
the conical pendulum a bob on a ball under a driven shaft, Static (4
(a), its tier later moved, below); `angle` stays a hinge's and the new
coordinates are read through the protocol's `coords=1` (5 (a)). The
derivation flagged five mismatches with the plan, resolved before AC.1:
`gimbal_angles` (green since Q.1 as two driven hinges) kept as it is
and a new `gimbal` case added on a universal (S1); the dropped part
held to its own catch's closed form, since `damped_catch` is a Books
case with none (S2); the conical pendulum's ball given `"point": [0, 0,
0]` in its scene (S3, at AC.2); a universal's drives named `on: "a"` and
`"b"` (S4); and no REFUSE at a ball's singularity, for there is none
(S5). Later rulings of 2026-12-07: the tendon crate's two exhaustive
matches on `Joint` (`loops.rs`, `model.rs`) and the viewer's
`coupled_frame` each take one new arm (the owner's); a ball's
`tendons.joints[].damping` read by the scene reader, and
`conical_pendulum` a Convergence case with its tolerance twice its
derived first-order lag (`CONE_LAG_MARGIN` = 2) (the owner's delegate's
rulings 1 and 2).

### The cases, written red (rung AC.1)

goal-v1.19.0's three cases were written on `RED` in a commit of their
own, each refused by the 1.18.0 binary with exit 65 and its refusal
quoted at the case: `conical_pendulum` (Q.7's scene, refused at
`ball`), `gimbal` (one body, `Platform`, on a `universal` with
`axis_a` z and `axis_b` x under `gimbal_angles`' two tables, refused at
its first unknown field, `point`) and `dropped_part` (a `free` part of
0.12 kg, its centre of mass [0.02, 0, 0] off its origin, released
turned a third of a turn about (1, 1, 1), on an undamped cord tied at
its centre of mass, refused at `free`). Each derive doc carries AC.0's
numbers from its scene, held by
`the_multi_axis_cases_derive_ac0_s_numbers`, which also holds
`gimbal_angles`' derive and the universal's bit for bit the same. Every
other ladder row was unchanged (the ladders target's output before and
after, sorted, differed by the new rows alone).

### The format (rung AC.2)

`bodies[].kind` gains `ball` (its field `point`), `cylindrical`
(`axis`) and `universal` (`point`, `axis_a`, `axis_b`); `free` (no
joint field) is read beside `tendons`. `point`, `axis_a` and `axis_b`
are world quantities at the scene's pose, moving with the parent, as
`axis` and `position` are. A drive's `on` names its coordinate on a
joint of two (`turn` or `travel` on a cylindrical, `a` or `b` on a
universal). A scene with any of these is written as version 15
(`BALL_SCENE_VERSION`, `BELT_SCENE_VERSION + 1`); every earlier scene is
read and written byte-identical. Refused by name, each at its field: a
missing `point`, `axis`, `axis_a` or `axis_b`; a universal's axes not
square to each other, past a cosine of `AXES_PARALLEL`'s 1e-12 (the
reader's unit-axis tolerance, now naming both its uses); an `on` missing
on a joint of two, naming no coordinate, or given on any other kind; a
drive of any type on a ball, and on a free body in the tendon mode; a
ball, cylindrical, universal or tendon-mode free body without its
`mass` or `inertia`; a tendon-mode free body with a `parent` (ruling 3
(a)); a joint spring, coupling or law on a new kind ("one joint
coordinate"); the three new kinds in a scene with no `tendons`.
`STABILITY.md` names each; the `scene_json` fuzz corpus is seeded with
each kind, the ladder's four scenes and 32 refusals (37 seeds). At
AC.4 the reader took a ball's `tendons.joints[].damping` (a ball's
turn only, refused by name on any other kind, held to `JOINT_DAMPING`),
with six more seeds (120 s fuzzed, 190732 runs, no crash); at AC.6 a
`pin_radius` on a ball, a cylindrical and a universal (their friction's
moment arm).

### The coordinates and the step (rungs AC.3 to AC.5)

`involve_geom` (AC.3): `exp`, `log` (Shepperd's quaternion, `w >= 0`)
and the left Jacobian `J_l` in `num.rs`, `log(exp(v)) = v` within
`1e-13 |v| + 1e-15` below `|v| = pi`; `Joint` gains `Cylindrical`,
`Universal`, `Ball` and `Free`, each with its coordinates' names;
`Frame` carries its coordinate range beside `dof`; `Rotation` is the
ball's and free body's turn, `turned(d)` its left product; `Kin`
yields every column of a new kind. Each kind's columns were held to the
central difference of its pose (H = 1e-6, within 1e-8), the
multiplicative ones through `J_l` and through `Rotation::turned`, on the
ladder's gimbal, conical pendulum and dropped part; the universal's
two spins square at the scene's pose and at eight others (within
1e-15); the cylindrical's two motions commuting; a hinge beside a ball
its old bits (`a_one_coordinate_body_beside_a_new_kind_keeps_its_bits`).

The step (AC.4): `Model::new` builds each kind, one `dofs` entry a
coordinate, each coordinate's own inertia; a body of more than one
coordinate takes the chain's path even on the world (Kane's rows over
its columns, `chain_inertia` pushing each column, a body of one its one
as before); its generalised mass is the n x n block `m c_i . c_j + s_i
. Iw s_j`. A ball's or free body's turn is stepped as `exp(h w1)
exp(phi0)` with `h J_l(h w1)` in the momentum rows' columns, and the
energy record books `h w1` on it, never the jump of `q1 - q0` at the
branch. The multi-coordinate rows' Jacobian matches its central
difference to 1.095e-18 of its largest entry at rest and, through
`J_l`, to 3.069e-9 (9.363e-5 with the identity in its place). AC.0's
rule 3 kept `J_l`: Newton's iterations were the same with it and with
`h I` on every case (conical_pendulum 10641 over 6000 steps, undamped
17693, gimbal 4000 over 4000, dropped_part 1734 over 1500), and it is
the exact derivative. A ball's damping is `-c w` on its turn, booked
as `damp`. A motor on a cylindrical's or a universal's coordinate is
refused by name (AC.5: its torque, current and outputs are a body's one
turn's); an angle or velocity drive works on the named coordinate.

Every element on such a joint (AC.5): `element_tests.rs` holds AC.0's 23
inventory rows on a ball, a cylindrical, a universal and a free body,
one test a row: where the element attaches its Jacobian block against
a central difference (a turn moved by `Rotation::turned`, the step's own
update) within `BOUND` = 1e-6 of the block's largest entry (worst gap
9.2e-9, gravity on the universal), and where it cannot its refusal by
name. The list is the table printed in `docs/model.md`'s "Every element
on a joint of more than one coordinate", held row for row and cell for
cell (`the_list_is_ac0s_inventory_on_the_model_page`); a turn moved
additively instead misses by 5.38e-2 on the ball and 8.01e-3 on the
free body (`a_turn_moved_additively_misses_the_bound`).

### Friction on these joints (rung AC.6)

Ruling 2 (a): every row reads the joint's reaction of the last accepted
step, as 1.17.0's pinned hinge does (AA.4), one row a coordinate
(`Fric::coord`). A ball has three rows, each bounded by `drag + mu
pin_radius |F|` (a ball has no free direction of force, so the whole
reaction bears); a cylindrical a slide's row on its travel (`mu`
radial) and a hinge's on its turn (`mu (pin_radius radial + radius
axial)`); a universal a hinge's row on each axis, its second reading
the load about `axis_b` (`pin_normal_b`). Each bound is derived from its
scene and read from the solver within 1e-9 relative
(`each_rows_bound_is_derived_from_its_scenes_constants`: m = 0.2 kg, mu
= 0.3, a ball's rows 4.943000e-3 N m under gravity along (-0.6, 0,
-0.8), where a hinge's reading of the load gives 4.3544e-3; a
cylindrical's turn 2.943000e-3 N m and travel 5.886000e-1 N; a
universal's `a` 7.532840e-3 and `b` 4.943000e-3 N m). A weighted shaft
of 0.5 kg pulled along its level axis by a load rising at 2 N/s holds
until `t* = mu m g / k` = 0.73575 s and slides after, its rate at 1.2 s
4.319850e-1 m/s against `k (T - t*)^2 / (2 m)` = 4.310561e-1 (tolerance
1.857e-3), its `slide` equal to `mu m g x` to 1e-9
(`a_weighted_shaft_holds_then_slips_past_mu_m_g`); a ball and a
universal hold at 0.9 of `mu r m g` and turn past 1.1 of it
(`a_ball_and_a_universal_hold_under_mu_r_m_g_and_turn_past_it`).
`meta.friction` names such a row `body:coordinate|` (`B:rx|`); every old
row keeps `body|parent`. Refused by name, each with its `STABILITY.md`
line: a ball's `radius`, a `mu` without its radius, a cylindrical's
`drag`, any friction on a free body ("a free body has no joint"),
`flank_angle`, `noback`, `duty_cap` and `pin` on any of them, and a
`parent` not the body's own.

### The ladder cases (rungs AC.1, AC.4 and AC.10)

Taken off `RED` at AC.4 in the commit that stepped them (`free_drop`,
Q.0's free part, with them):

- **conical_pendulum** (Convergence, the delegate's ruling 2): a bob of
  0.05 kg on a ball 0.1 m above its centre of mass, under a driven
  spindle turning at 15 rad/s, damped at c = 0.01 N m s. In the
  turning frame `cos th* = m g L / (w^2 (I1 - I3))`, for the sphere `g
  / (w^2 L)`: th* = 1.1196471717671028 rad. Backward Euler's chord lags
  the steady turn at first order, the rate by `dw = (w h / 2) m w^2 r^2
  / c` and the cone by `2 cot(th*) dw / w`, each tolerance twice its
  lag: at h = 5e-4 s the cone read 1.1169215991 (error -2.726e-3,
  tolerance 4.414e-3) and the rate 14.966206536 (error -3.379e-2,
  tolerance 6.834e-2), the errors' ratios over h, h/2, h/4 1.99817 and
  1.99907 (angle), 1.98904 and 1.99449 (rate).
- **gimbal** (Static): the platform's turn is `q(n_o, alpha) (x) q(n_i,
  beta)`, `gimbal_angles`' answer; its 16 components at 0.5, 1, 1.5 and
  2 s held to `QUAT_ROUND` plus the tables' rounding (6.2e-15 to
  1.9e-14), every pose exact.
- **dropped_part** (Convergence): the part falls its slack of 0.02 m
  and the cord catches it, `EA x^2 / (2 L0) = m g (s + x)`: x =
  0.004836304145990857 m and the peak tension 12.090760364977143 N, the
  errors' ratios 1.98625 and 1.99195; its spin zero within `newton_tol T
  / I_min` = 1.5e-4 rad/s, step-free (a cord column taken at the origin
  would spin it). `free_drop` holds x = 0.0043736 m and 10.934 N
  (ratios 1.98553 and 2.00025).
- **spun_shaft** (Static, AC.10, the ladder's first cylindrical joint):
  `static_incline`'s weight made a shaft that turns and slides, its
  centre of mass 0.01 m off the axis, spun to 10 rad by an angle table
  on its turn and hung on the same damped cord tied on its axis; its
  balance along the axis is `StaticIncline::balance_of`'s whatever its
  turn: travel 1.8128066236e-4 m against 1.8128066280e-4 (tolerance
  1.155e-12), tension 1.5952908433 N against 1.5952908480 (5.183e-7),
  the turn 10 rad exactly.

`every_ladder_case_holds` holds each on its scene translated and
turned. At AC.4 the 1655 earlier rows were identical to AC.1's, sorted,
with 100 new; no new case halved a step (conical_pendulum 6000 steps at
h, gimbal 4000, dropped_part 1500). The energy walk runs over all of
them (`the_energy_balance_holds_on_every_ladder_case`):
conical_pendulum at 9.858e-3 of its bound with one corner of 4.118e-2 J
named (the spindle's table starts at its rate), gimbal 0.320,
dropped_part 0.167, free_drop 0.1954.

### The outputs, the events and the design check (rung AC.7)

`tendon.npz`'s `q`, `v` and `drive` give a body of n coordinates n
adjacent columns; `meta.dofs` repeats its name n times (a reader that
looks a body up by name finds its first column, as before), and
**`meta.coords`**, right after `dofs`, names each column
`body:coordinate` (a ball's `B:rx`, `B:ry`, `B:rz`), written only on a
run with such a body; no array is new. A ball's `q` is `log` of its own
turn within pi and its `v` the angular velocity relative to its parent,
in the parent's frame; a free body's `q` the centre of mass's travel,
then its rotation vector. `trajectory.npz`'s `angle` stays a hinge's
(ruling 5 (a)), bit-zero on the new kinds. `outputs.rs` holds each
kind's columns against the run's poses and rates to 1e-12, and a ball
swung past a half turn (`a_balls_q_is_its_turns_log_through_the_branch`:
301 frames, the largest `|q|` 3.1388031687344364 rad, 2 branch
crossings, the turn continuous). The four packed ladder runs with such
a body were repacked for their meta (4 of 155 files moved, a second
run 0).

No new event: `joint_past_stop` needs no coordinate, and a test holds
it on such bodies (a free part landing on its stop at `m g` to 1e-9
with no row; a cylindrical's foot 1.5 `STOP_PAST` past its land, one
row, `0.000000,joint_past_stop,Part,stop=Land.land|Part.foot
gap=-1.5e-06`). The design check's class **`free_body`**
(`crates/design/src/free.rs`, the classes 18 -> 19): a WARN on a
tendon-mode free body that no cord, spring, stop, contact, pin or slot
reaches, on it or on a body it carries; its adjustment a cord or a
stop. Its fixtures under `tests/design/free_body/` are `loose` and
`floating` (WARN) and `held` (none). The ball has no singular pose, so
no REFUSE (ruling S5); `docs/model.md`'s "The design check" says why.

### The protocol and the viewer (rungs AC.8 and AC.9)

`/api/run` gives a tendon scene's body of more than one coordinate a
last field `joint` (its kind, its coordinates, the scene's `point`,
`axis`, `axis_a` and `axis_b`), and `kind_colours` lists `ball`,
`cylindrical` and `universal` only in a scene with one.
`/api/turns?coords=1` adds a last field `coords`, each such body's `q`
and `v` an n-vector a frame from `tendon.npz`, named by `meta.coords`:
the gimbal's 804, the conical pendulum's 1806 and the dropped part's
18012 numbers equal the file's bit for bit (`tests/coords.rs`). It is
bounded as `springs=1` (2n values a body a frame; `q` and `v` within
`VIEW_FIELDS_MAX`, refused one byte under: 19264 bytes for the conical
run), refused by name (422) as `springs` is, and a file without
`meta.coords` beside such a scene is refused naming the body.
`joints=1`, `rates=1` and `laws=1` accept a body repeated in
`meta.dofs` exactly when `meta.coords` is the scene's, each column a
`joints.dofs` entry with its `coord`, driven by its drive's `on`.
Without the parameter every answer is the old one byte for byte (the
150 frozen responses hold). Written into `ui/PROTOCOL.md` ("The
coordinates") and fuzzed: 21 `api` seeds and 3 `npz` seeds, the corpora
replayed clean (1738 and 1075 runs) and 60 s fuzzed clean each (39441
and 40885 runs).

The app draws each joint at its point (`ui/src/coords.ts`), each half
carried by the part that holds it: a ball as its socket (three great
circles about its point in its parent's frame, a spoke towards its
centre of mass), a universal as its cross (`axis_a`'s arm its parent's,
`axis_b`'s its own), a cylindrical as the slide's rail along its axis
and the hinge's ring with a spoke; a free body as a body, no mark. The
mark is 3 % of the scene (`JOINT_MARK_SCENE_FRACTION`). Hovered and read
out with each coordinate, its rate and its drive (from `coords=1`,
asked only of a run with such a body); carried by its body's row in
Components, picked to its body; the section plane takes a cylindrical's
axis and a universal's `axis_a` through its point; each coordinate and
its rate plotted and exported, a drive on one coordinate keyed and
labelled by it (the gimbal's two drives had shared `drive:2`).
`ui/e2e/joints.spec.ts` reads the poses from the run's files: the
gimbal's cross 1.13e-9 m off its point and its arms 4.46e-8 off their
axes, the conical pendulum's socket 9.13e-9 m off and its spoke 8.09e-8
off the bob's hang (bounds 1e-6 m and 1e-5); `export.spec.ts` holds the
read-out CSV to `tendon.npz`'s `q` and `v` number for number (gimbal
804 values, dropped part 18012); the no-shift test's item 18 holds the
gimbal at 1400, 1000 and 360 px in both themes; screenshots in both
themes at 1400 and 360 px. vitest went from 913 to 942 tests.
`CONTRIBUTING.md`'s peer table has a row for each of the four, the
hinge their peer (AC.10).

### The docs and the example (rung AC.10)

`docs/examples/21-gimbal/`: a camera held level on a two-axis gimbal (a
universal on a universal) while the deck under it rolls and pitches by
angle tables; the gimbal's tables are the deck's negated and swapped,
its axes in the other order, because the inverse of `Rx(a) Ry(b)` is
`Ry(-b) Rx(-a)`. Its `claims.json` holds the camera's tilt (0 within
1e-12 rad; read 7e-18), the deck's largest tilt `acos(cos 0.2 cos 0.1)`
(0.223307 rad; read 0.2233075), the gimbal's holding torque at 3.5 s
with the chain's centripetal share, `-m d (g cos a - |w|^2 h)`
(-0.058774 N m, tolerance 2e-6; read -0.0587742, the share 1.2e-5 and
the terms left out under 1.2e-6), the lead never taut, and, undone in
the deck's order (a variant), the commutator's tilt (0.002224 rad; read
0.0022238); every number derived from the scene
(`the_gimbals_level_tilt_and_holding_torque_are_derived_from_its_scene`).
`docs_examples.rs` reads `tilt[BODY]`, and `q`, `v` and `drive` by
`meta.coords`. `docs/model.md`'s "Bodies and their joints" gains each
kind with its coordinates and its map, its generalised mass as an n x n
block, the multiplicative update and why no pose is singular; "Parents
and chains" their inertia, a block a body with its coupling to each
parent's; each "Proved by" names the five ladder cases with such a
joint, AC.3 to AC.6's tests and the example, held by
`the_joints_of_more_than_one_coordinate_are_on_the_page_with_their_proofs`.
`docs/outputs.md` has the columns' table and `meta.coords`, the
`free_body` class; `docs/scene-format.md` and `docs/limits.md`
regenerated; `building-scenes.md` the gimbal's recipe and "A gimbal,
whole"; `docs/mechanisms.md`'s rows for the ball (`conical_pendulum`),
the universal (`gimbal`), the free body (`free_drop`, `dropped_part`)
and the cylindrical joint (`spun_shaft`) read "runs".

### The close (rung AC.11)

- The version is 1.19.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved: 21 version lines in the two files);
  README's release names are 1.19.0's.
- The seven examples are packed by 1.19.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: 157 of 157 files
  moved by their version stamp (82 runs of 9980469 bytes; the 2 `RED`
  cases, `damper_terminal` and `magnet_latch`, skipped); a second run
  printed "0 of 157 files new or moved". `crates/involve/tests/files.rs`
  holds every run and ladder scene to the binary (17 tests green).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version), and `docs/scene-format.md` with it, where the bodies'
  section still said the tendon mode refused the new kinds (AC.10's
  verifier's note 5; `crates/scene/src/format.rs`); `limits.md`,
  `viewer.md` and `protocol.md` did not move at the close. The docs
  archive packed by `tools/pack_docs.sh` has 100 members,
  `docs/examples/21-gimbal/` among them.
- `tests/runtimes.csv` has the AC rows: the ladders target's wall time
  on each AC rung's last commit's tree, 10.9 to 12.2 s from AC.1 to
  AC.10 (1.18.0's tag 11.8 s in the same configuration), each tree with
  a target folder of its own: the multi-coordinate cases run from AC.4,
  and the time is still the docs examples' energy walk's.
- The earlier rungs' notes closed here: `README.md`'s table of the
  design check's classes gains `screw`, `law`, `pin_load`, `belt` and
  `free_body`, held to `CLASSES` by
  `readme_s_class_table_has_every_class_in_order` (AC.7's note 2);
  `STABILITY.md` names `/api/turns?coords=1`'s reader, its refusals and
  its tests (AC.8's note 2); `crates/viewer/tests/screws.rs` finds the
  screw in `KIND_COLOURS` by name rather than stopping at the literal
  `"ball"` (AC.8's note 5); `JOINT_MARK_SCENE_FRACTION`'s doc no longer
  quotes a ratio to the viewer's private marker fraction (AC.9's note
  2); `spun_shaft`'s mechanisms row says an angle table spins it, and
  the cylindrical's peer-table row names it as the run AC.10 added
  (AC.10's notes). Left open: the mark of a joint drawn in its body's
  own colour (AC.9's note 3, a change of the drawing and its
  screenshots, not the close's), and the 1.18.0 close's three (a ragged
  line in `crates/scene/src/lib.rs`'s doc, the `belt` class's
  adjustment for a frictionless binding pulley, the viewer's ruler
  offering a closed cord's repeated point).

### What moved

No golden byte. `regen-golden --rung AC.11 --cause "the close of
1.19.0: the version bump" --dry-run` at 67fd9fb1 (the version bump, the
examples and the pages in it), against the golden digests as G.3 left
them (binary_commit 5c2a8c3bf4a0, 232 of 232 files the digests file's),
printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 67fd9fb14f34)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any AC rung had moved would show here. New:
the scene format's version 15 with the kinds `ball`, `cylindrical`,
`universal` and the tendon mode's `free`, their fields `point`,
`axis_a`, `axis_b` and a drive's `on`; `meta.coords` and a body's n
adjacent columns of `q`, `v` and `drive`; the joint friction rows named
`body:coordinate|`; the design check's `free_body` class; `/api/run`'s
`joint` and `/api/turns?coords=1`; none moves an earlier byte. The new
cases' packed scenes and runs are examples written by
`tools/run_examples.sh`, not goldens.

### Known limits

- **No planar joint, and no screw with a second coordinate.** The four
  kinds are the batch's; a planar joint (two travels and a turn) and a
  screw that also turns freely are not in it.
- **A free body meets only what it declares.** It lands on the stops
  and contacts its scene names, and on nothing else: no contact beyond
  the declared pairs. Its initial angular velocity cannot be written
  (the format has no field for it), and a free body with a `parent` is
  refused (no floating base under a chain). `free_body` is a structural
  rule: a cord tied to the part but slack at rest counts as holding it.
- **The ball's friction is a box of three rows**, each bounded by
  `drag + mu pin_radius |F|` from the reaction (ruling 2 (a)): turning
  about an axis between its rows' axes it can resist up to sqrt(3)
  times a disc's bound, and a shaft that turns and slides at once up to
  sqrt(2) times one Coulomb bound on its surface's slip, the contacts'
  law and limit (Y.0's ruling 4 (a)). The normal force is the last
  accepted step's reaction, first order, as a hinge's; a universal's
  bound reads its reaction force only, not the moment across its two
  axes.
- **A steady turn is reached at first order.** Backward Euler's chord
  lags it: the conical pendulum's cone by -2.726e-3 rad and its rate by
  -3.379e-2 rad/s at h = 5e-4 s, each halving with h.
- **The rotation vector's branch.** A ball's and a free body's output
  `q` flips sense when the turn passes pi (|q| <= pi); the pose is
  continuous through it. The viewer labels a ball's and a free body's
  turn rates "rate", but they are the angular velocity, not d(rx)/dt;
  the two agree only while the turn's axis is fixed.
- **What these joints do not take.** Joint springs, couplings, laws
  and a law's friction (one joint coordinate each), a motor (an angle
  or velocity drive on a named coordinate works), pins and slots in a
  chain with one (a spatial loop), twisted segments and runners on or
  under one: each refused by name. A joint's `damping` is a ball's only,
  refused out of range in `JOINT_DAMPING`'s words ("a joint spring's
  damping"). `J_l` is in the momentum rows only: a stop or contact on a
  turning body takes `h I` in its turn columns (its residual exact, its
  Newton direction first order in `h |w|`).
- **The gimbal example's level is to rounding** because its tables
  share their rows; tables with rows at different times would turn the
  camera between rows by the difference of their interpolations.
- **The viewer.** A universal's carried section plane is laid by the
  body's whole pose, so a turn `b` tilts it; `coords=1` reads the whole
  of `q` and `v`, so its bound is `2 F nq 8` bytes. No e2e run opens a
  cylindrical joint: its mark is held at the scene's pose and through
  the path the ball and the universal take.

## 1.18.0 - the belt (tag `involve-v1.18.0`, 2026-12-07)

The batch "the belt" (rungs AB.0-AB.9), a capability entered by its
ladder. In a maker's words: **a belt between two pulleys: it drives, it
stretches, and past its grip it slips.** Belts are the printed maker's
second transmission after gears: a GT2 belt between two printed pulleys,
a round belt on a turntable. Until this release Involve's cord had two
ends and a belt has none; everything else a belt is, the cord already
was: it stretches, it wraps a `wrap` on a hinged body, it slips when the
tension ratio across the wrap passes the capstan law. The batch closes
the route and lets the tight and slack sides find their tensions.

What did not move: no golden byte (below), and a scene with no closed
cord and no toothed wrap reaches none of the new code: it is read,
written and run as 1.17.0 did
(`belts_leave_every_scene_before_them_byte_identical`: 152 scenes
without a belt written as 1.17.0 wrote them, the written forms' digest
0eb94c1e the same at AB.2's parent, and every earlier walk's digest the
same); an open cord's segments, nodes and indices are today's integers
in today's order (`Cable::inner_nodes`), so the stop condition on the
open cords' indexing was not met; its `tendon.npz` and `trajectory.npz`
keep every byte (`meta.closed` and the cable's `closed` are written
only for a run with a closed cord), and every viewer answer for a scene
without one is the old one (the 150 frozen responses hold,
`every_v_response` at AB.6). No dependency was added or moved (the two
lock files differ from 1.17.0's by the workspace's own crates' version
alone), and `tests/budgets.toml` did not move.

### The derivation first (rung AB.0)

Before any code, the wrap's torque path, the closed route's indexing and
the three cases' closed forms were derived, and one question measured on
the 1.17.0 binary: does a `wrap` on a hinged body turn it as a drum does,
or does it need the drum's turning term? An Atwood machine whose pulley
is a hinged wrap answered it: the wheel's angular acceleration matched
`-(T_seg0 - T_seg1) R / I` frame by frame to 9.1e-6 and the closed form
218.0000 rad/s^2 to 1.4e-6, over 14 turns past the arc with no event. A
held wrap is a material point of its pulley (its marker is fixed on the
body and the arc is split there), so `(T_out - T_in) R` reaches the body
with no new term. Borrowed: the capstan law `T_tight / T_slack <=
e^(mu theta)` and the standard belt statics (the initial tension shared
by the two sides on fixed centres, the smaller wrap slipping first, a
tensioner fixing the slack side); here the initial tension's role is
derived rather than taken (`sum_j L0_j T_j = T0 L` over the closed path,
so two equal spans give `T1 + T2 = 2 T0`). Different: the belt has no
mass, a held belt has no creep (the strain is lumped per segment), the
slip is lumped at the wrap's marker, and the relation holds for n
pulleys. goal-v1.11.0's two belt cases (rung Q.6) were adopted by name
and scene (ruling 1 (a)), and a third proposed for the tensioner.

The owner's rulings of the planning session: adopt goal-v1.11.0's belt
cases where they exist (1 (a)); `belt_ratio` a Convergence case with the
ratio a step-free row and the ringing's period and decay first order (2
(a)); `teeth: true` allowed on any wrap (3 (a)); a closed cord with
neither `pretension` nor `slack` refused, the message naming `"slack":
0` (4 (a)); the wraps all parallel, crossing checked in their common
plane (5 (a)); `route_slip` only on a closed cord's nodes (6 (a)); the
design check's WARN at the limit over the cord's `safety_factor` (7
(a)); the existing `slide` column carrying the slip (8 (a)).

### The format (rung AB.2)

`tendons.cables[].closed` (a boolean, false when left out): the route's
last node joins its first, so a closed cord has no `end` and every node
is an inner node; its rest length is laid from `pretension` (uniform, or
one a segment, n of them) or `slack` as an open cord's, over the closed
path. A node's `teeth` (a boolean, on a `wrap` only, ruling 3 (a)): a
toothed wrap holds whatever the tension ratio, a timing belt's pulley. A
scene with either is written as version 14 (`BELT_SCENE_VERSION`); every
earlier scene is read and written byte-identical. Refused by name, each
at its field: a closed cord with an `end`, a `drum` or a `runner` node,
with fewer than two nodes, with neither `pretension` nor `slack` (the
message naming `"slack": 0`; an explicit 0 passes, null is neither), with
a node's `twist` or `bears_on`, named by another cord's `bears_on`, a
per-segment pretension not one a node; `teeth` on an end, a via or a
drum; either field not a boolean. At the lay (AB.3), also by name: a
wrap whose axis is not parallel to the first wrap's (within
`solver.belt_parallel`, 1e-6 rad, either sense) and a route whose spans
cross in the plane across the axis (a twisted belt, ruling 5 (a)). The
`scene_json` fuzz corpus is seeded with the three belt cases and the
belt scene and 22 refusals, `scene_mutate` with 22 inputs (240 s
fuzzed, no crash); `STABILITY.md` names each.

### The geometry and the step (rungs AB.3 and AB.4)

`route::closed_cable_geometry` lays n spans, the last from node n - 1
back to node 0, node 0's wrap found from its neighbours n - 1 and 1 by
the same `wrap()` an open route uses; the open functions are unedited.
The material coordinate `s` of every node lives on a circle of the rest
length: the segments' rest lengths are cyclic and sum to the whole, and
their common shift is the belt running round its pulleys. A held node
fixes that shift; on a belt whose every node is smooth the node drag
fixes it (the LU's smallest pivot ratio 4.975e-9 over 2000 steps of
belt_ratio made frictionless, against the rule's 1e-12, no least-norm
direction). The step takes a closed cord through `Cable::inner_nodes`:
an open cord's `(k, k - 1, k, k - 1)`, today's, and a closed cord's `(k,
(k + n - 1) % n, k, k)`, node 0 between the last segment and the first.
The capstan row stands at every node of the circle; slip is the via's
law (the node holds while the ratio is within `e^(mu theta)` and slides
at the bound otherwise); a toothed node's row is the held one in every
pass. A held wrap on a hinge gives its joint `(T_out - T_in) R` to 1e-12
(belt_ratio at 50 ms: Small -2.3521237e-2 N m, Large 5.8803093e-2 N m,
each the joint's own generalised force). The closed cord's Jacobian
blocks match their central difference to 2.4e-7 of a row's scale. A
slip is booked as `node` in the energy record (belt_slip's 0.00788 J,
its tension difference 8.0 N times its slip of 1.0e-3 m).

### The ladder cases (rungs AB.1 and AB.4)

Written red at AB.1 on `RED`, refused naming `.closed`, and taken off it
at AB.4 in the commit that turned them green:

- **belt_ratio** (Convergence): two pulleys of 0.01 and 0.025 m on
  hinges, the small driven by a motor at its torque limit (0.025 N m,
  so the drive is a constant step and the belt's stretch rings exactly
  linearly). The speed ratio r1 / r2 = 0.4 a step-free row (read
  0.39999999187, tolerance 1.855e-7); the ringing's decay 159.22, 157.92
  and 157.25 1/s at h, h/2 and h/4 against sigma = 156.58 1/s, first
  order, and its period against 17.289604 ms, each with D h / C derived
  (zeta 0.396).
- **belt_slip** (Static, a threshold run under and over): two belts of
  one make on fixed centres, their motors' duty ramped to 0.98 and 1.02
  of the derived slip torque `tau* = T_slack (e^(mu theta1) - 1) r1 = 2
  T0 r1 (e - 1) / (e + 1) = 0.078483433` N m (`e^(mu theta1)` =
  2.2917322310): the one under holds (worst ratio 2.252433352 against
  its static 2.249753994), the one over slips at the bound (read
  2.2917322311).
- **belt_tensioner** (Static, the third case the plan allowed): a
  constant-force idler on a slide holding the slack side at `T_slack =
  F / 2 = 10` N (read 10.0000000286, tolerance 9.196e-8), the slip at
  `T_slack (e^(mu theta1) - 1) r1 = 0.051384683` N m, under and over as
  above.

`every_ladder_case_holds` holds each on its scene translated and turned
(`the_belt_cases_derive_the_same_moved`: 36 rows, worst move 2.8e-14),
and the energy walk runs over all three. The 1521 other ladder rows did
not move, nor any earlier run's steps, halvings or Newton iterations.

### The outputs, the event and the design check (rung AB.5)

Each side's tension is its segment's, as an open cord's (`cable:j` from
node j to node (j + 1) % n); `tendon.npz`'s meta names the closed cords
under `closed` and `trajectory.npz`'s marks each `closed: true`, its
points closing the loop; no new array. The slip's length is the existing
`slide` column (ruling 8 (a)). **`route_slip`** (cable/body: `node`,
`ratio`, `bound` = `e^(mu theta)`, `slide`): once a spell at a closed
cord's node whose last step slid past `newton_tol gam`, never on an open
cord (capstan_slip's running cord raises none), nor at a toothed or a
frictionless node (ruling 6 (a)); belt_slip's at the derived pulley,
`0.296000,route_slip,slip/SmallSlip,node=0 ratio=2.29173 bound=2.29173`.

The design check's class `belt` (`crates/design/src/belts.rs`): a closed
cord's grip at rest against its motor's stall torque (or its
`torque_limit`), REFUSE past the capstan limit `r_m dT`, WARN past it
over the cord's `safety_factor` (ruling 7 (a)); on fixed centres `dT =
(e - 1) S0 / (L + L_t (e - 1))`, with a constant-force or sprung
tensioner `T0 (e - 1)` on its side. Its limit is belt_slip's
0.078483433 and belt_tensioner's 0.051384683 N m, derived from the
scenes; its fixtures under `tests/design/belt/` put the stall torque 1e-4
over the limit (REFUSE), 1e-4 under it with a `safety_factor` of 2
(WARN) and 1e-4 under half of it (none), and a toothed belt at ten
times it raises nothing. A loop the derivation does not cover (a via or
a drum on it, two motors, a pulley on a moving centre) is named in the
notes, not judged.

### The protocol and the viewer (rungs AB.6 and AB.7)

`/api/nodes` gives `closed: true` on a closed cord and `teeth: true` on
a toothed wrap, `/api/run` `closed: true` on a closed cord's cable (a
run's from its trajectory meta, refused by name, 422, where the meta's
`closed` is not a bool or not the scene's); no key on any other cord or
wrap, so the 150 frozen responses hold. Written into `ui/PROTOCOL.md`
("A belt"), bounded (no parameter, one value a closed cord or toothed
wrap) and fuzzed (17 `api` seeds, 60 s clean); belt_slip's and
belt_tensioner's tensions and wrap angles from the server equal
`tendon.npz`'s number for number. The app draws a belt as it draws a
cable, closed: every node an inner node, no end knot, the closing span
named by its two nodes in the hover; `route_slip`'s dot at its pulley; a
toothed wrap's solid ridges; its Components row as a cable's ("belt"
beside its peak, show and hide); its tensions plotted and exported, the
closing span's included. `ui/e2e/belt.spec.ts` and the no-shift test's
item 17 hold it, screenshots in both themes at 1400 and 360 px;
`CONTRIBUTING.md`'s peer table has the closed cord's row, the cable its
peer.

### The docs and the example (rung AB.8)

`docs/examples/20-belt/`: a turntable driven by a gearmotor through a
round belt, a sprung idler on a slide holding its slack side, loaded by
a rising force on its rim until the belt slips on the motor's pulley.
Its `claims.json` holds the speed ratio r1 / r2 = 0.25 before the load
(read 0.2500000068), the motor at its duty's speed, the slack side at
the spring's pull over two, the tight over the slack at `e^(mu theta1)
= 1.58996` slipping, the belt's torque at the slip `r2 dT = 0.093298` N m
and the load's 0.093610 N m (that and the turntable's `I alpha`), and
the `belt` REFUSE at full duty (a variant, `involve check` printed
whole); every number derived from the scene
(`the_belts_ratio_and_slip_torque_are_derived_from_its_scene`).
`docs/model.md`'s "Cords" has the closed cord (its segments, the
refusals, the circle of `s`, the lay, no creep, what a slip can slide)
and "Friction at a node" the belt's slip and the toothed wrap, each with
its "Proved by"; `docs/outputs.md` the meta keys, `route_slip` and the
`belt` class; `docs/scene-format.md` and `docs/limits.md` regenerated;
`building-scenes.md` the belt's recipe and "A belt, whole";
`docs/mechanisms.md`'s three belt rows read "runs".

### The close (rung AB.9)

- The version is 1.18.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved); README's release names are 1.18.0's.
- The seven examples are packed by 1.18.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: "total of the runs
  9599471 bytes 77 runs; 147 of 147 files new or moved" (by their
  version stamp), the 4 `RED` cases skipped; a second run printed 0 of
  147. `examples/README.md`'s rows follow their files (`sleeve_bunch`'s
  run 1116.0 KB).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version; `scene-format.md`, `limits.md`, `viewer.md` and `protocol.md`
  did not move at the close, each regenerated by the rung that changed
  it), and the docs archive is packed by `tools/pack_docs.sh` (96
  members, `docs/examples/20-belt/` among them).
- `tests/runtimes.csv` has the AB rows: the ladders target's wall time
  on each AB rung's last commit's tree, 10.7 to 11.2 s from AB.1 to AB.8
  (1.17.0's tag 11.7 s in the same configuration), each tree with a
  target folder of its own: the belt's three cases run from AB.4, and
  the time is still the docs examples' energy walk's.
- The earlier rungs' notes whose files lay outside the close's paths
  are left open: a ragged line break in `crates/scene/src/lib.rs`'s
  crate doc (AB.2's note 3); the `belt` class's adjustment for a belt
  whose binding pulley is frictionless, which names a slack lay although
  the belt has its pretension (`crates/design/src/belts.rs`, AB.5's note
  6); the viewer's ruler offering a closed cord's repeated last point
  (`ui/src/viewer.ts`, AB.7's note 4).

### What moved

No golden byte. `regen-golden --rung AB.9 --cause "the close of 1.18.0:
the version bump" --dry-run` at e7ed4dcc (the version bump, the examples
and the pages in it), against the golden digests as G.3 left them
(binary_commit 5c2a8c3bf4a0, 232 of 232 files the digests file's),
printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new e7ed4dcc432a)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any AB rung had moved would show here. New:
the scene format's version 14 with `closed` and `teeth`, `meta.closed`
and the trajectory's `closed`, the `route_slip` event, the design
check's `belt` class, `solver.belt_parallel` in `involve limits`, the
`closed` and `teeth` keys of `/api/nodes` and `/api/run`; none moves an
earlier byte. The new cases' packed scenes and runs are examples written
by `tools/run_examples.sh`, not goldens.

### Known limits

- **No creep.** A held wrap is a point of its pulley, so at steady
  tensions the speed ratio is r1 / r2 exactly; a real elastic belt lags
  by about `dT / EA` as it leaves the driver stretched and the driven
  pulley slack. The model's ratio moves only while the spans' stretch
  changes (20-belt reads its ratio before the load for that reason).
- **No groove factor.** The grip is the flat capstan law `e^(mu
  theta)`; a V-belt's or a round belt's wedge in a grooved pulley,
  which raises the effective friction by `1 / sin(beta / 2)`, is not
  modelled: give the effective `mu`.
- **No belt mass.** Cords have no mass, so no centrifugal tension and no
  span vibration across the belt; the belt's stretch along its path
  rings, as belt_ratio's ringing shows.
- **Parallel pulleys only.** Every wrap's axis parallel to the first's
  (within `solver.belt_parallel`); a twisted or quarter-turn belt, and a
  route whose spans cross (a crossed belt), are refused by name. A loop
  of vias alone has no common axis and its crossing is not judged.
- **No tooth skipping.** A toothed wrap holds whatever the load; a timing
  belt jumping a tooth, and a chain's polygon effect, are out of this
  batch. The viewer's ridges are a sign, not the pulley's tooth count.
- **What a slip can slide.** A node's place is its wrap's marker, which
  turns with the pulley, so a belt can slip about its shorter segment's
  rest length in all over a run; past that the run stops by name
  (`RanOut` at the segment).
- **The design check is the capstan limit at rest**, quasi-static: the
  dynamic tension in a spin-up is not in it beyond the cord's
  `safety_factor`, and a loop it does not cover is named in the notes,
  not judged. `route_slip` is judged at the output frames: a spell
  shorter than one frame is not seen.

## 1.17.0 - joint reactions (tag `involve-v1.17.0`, 2026-12-06)

The batch "joint reactions" (rungs AA.0-AA.9), a capability entered by
its ladder. In a maker's words: **what each pin carries, and whether it
will hold; friction on a joint in an arm.** A printed pin breaks before
anything else in a printed mechanism, and until this release Involve did
not say what a pin carries. The step knew every generalised force; the
reaction at each joint, the force and moment its parent (or the world)
exerts on the body through it, is one recursion away, from the leaves of
each chain inward. With it two things follow: the design check holds a
pin's load against what it can take (`pin_load`), and friction on a
joint inside a chain, refused until now because the normal force on a
chained joint was not known, takes that normal force from the reaction.
An arm with a stiff elbow, the second scene a maker writes, runs.

What did not move: no golden byte (below), and a scene with neither a
chain nor a pin reaches none of the new code: it is read, written and
run as 1.16.0 did (`pins_leave_every_scene_before_them_byte_identical`:
149 scenes without a joint's pin written as 1.16.0 wrote them, the
written forms' digest 1eed895b the same at the rung's parent, and every
earlier walk's digest the same), its `tendon.npz` keeps every byte (the
arrays are written only for a run with a chain or a pin, ruling 5 (a)),
and every viewer answer without the new parameter is the old one (the
150 frozen responses hold, `every_v_response` at AA.6). No dependency
was added or moved (the two lock files differ from 1.16.0's by the
workspace's own crates' version alone), and `tests/budgets.toml` did
not move.

### The derivation first (rung AA.0)

Before any code, the recursion, the lag and the three cases were derived
and the cases given closed forms from their scenes' numbers, checked by
a one-coordinate probe kept with the rung's record outside the
repository. The reaction is the standard recursive Newton-Euler
backward pass: a body's force and moment at its joint are what moves it
(its mass times its centre's acceleration, its angular momentum's rate)
less what else acts on it (gravity, loads, cords' spans, springs, stops,
pins and slots, contacts), plus its children's reactions, summed from
the leaves inward, the moment taken about each joint's point. Borrowed:
the backward pass and the projection `S_i^T w_i = tau_i` (the reaction
along a joint's free direction is its generalised force), as a check.
Different: there is no forward pass, because the accelerations are read
from backward Euler's own momentum differences, `(p1 - p0) / h` and
`(L1 - L0) / h` with the lever arms at the step's end (what
`chain_inertia` already forms), so no second derivative the step does
not have is taken (the stop condition on that is not met); the frame is
the world's at the step's end; the forces are the step's resolved point
forces. The identity is exact to `newton_tol` for a chained coordinate
(Kane's row) and, for a coordinate in no chain, within `newton_tol +
m r_perp^2 |w0| (1 - cos(h w1)) / h`, a first-order term along the free
axis only.

The friction's normal force from the last accepted step's reaction is
`THRUST_LAG`'s pattern (1.6.0's thrust bearing, the bound set at the lay
and at each commit, no Jacobian column), extended to the full reaction
with the chain beyond and its inertia, and to a radial term on
`pin_radius`. Its error is first order, `|N_{n+1} - N*| <= (3/2) h mu
r_p max|dR_perp/dt|` (plus the thrust's share), and its stability gain
`mu r_p M d / I_a` (M the mass the joint carries, d its centre's
distance from the axis, I_a its inertia about the axis); the probe gave
the pendulum's lagged drop -1.146e-9 rad off the in-step one at h =
5e-4 s, against the method's own error of 7.40e-4.

The owner's rulings of the planning session: after `involve-v1.16.0` was
tagged (1 (a)); the last accepted step's reaction in the friction bound,
kept if the pendulum's order ratios stay within `ORDER_BAND` with no
added halvings, else solved within the step (2 (a)); `pin.break_load`
and `pin.safety_factor` mirroring the cords', the WARN share 0.5 as
`design.pin_load_share` (3 (a)); one `pin` object `{radius, material,
break_load, safety_factor}` (4 (a)); the reaction arrays written only for
a run whose scene has a chained body or a pin (5 (a)); a world hinge
that declares a pin gets the radial term (6 (a)); the body's hover names
its joint's reaction (7 (a)); no `pin_overload` event this batch (8
(a)); the balanced rotor as a fallback Convergence case, not needed (9
(a)).

### The format (rung AA.2)

`tendons.joints[]` gains `pin_radius` (a hinge's, the radius its
friction acts at against the pin's radial load) and `pin` (`radius`,
`material`, `break_load`, `safety_factor`; a hinge's or a slide's), what
the design check holds the joint's load to; a hinge's friction radius is
`pin_radius`, else `pin.radius`. A scene with either is written as
version 13 (`PIN_SCENE_VERSION`); every earlier scene is read and written
byte-identical. Refused by name, each at its field: a radius at or below
0 or out of `RADIUS`, a `break_load` at or below 0 or past `BREAK_LOAD`,
a `safety_factor` below 1 or past `SAFETY_FACTOR`, a pin on a body with
no joint (fixed, free) or on a screw, a `pin_radius` on a body not a
hinge, the two radii unequal, an unlisted field of the pin. The
`scene_json` fuzz corpus is seeded with the pinned arm and the chained
pendulum and 26 refusals; `STABILITY.md` names each.

### The reactions and the friction in chains (rungs AA.3 and AA.4)

After each accepted step, `crates/tendon/src/solver/reaction.rs` takes
each chain's reactions from its leaves inward as derived, the moment
about each joint's point; at the lay, the statics. They are computed
only on a model with a chain or a pin (`Model::reacting`), and
`Solver::reaction_omits` names what acts across a joint without a
resolved point force (a coupling, a law, a runner, a twisted segment's
torque, a friction against a body not the parent): its part across the
joint is in no reaction, and the run says so in `meta.reaction_omits`.

A `mu` on a chained joint, and on a world hinge at a pin radius (ruling
6 (a)), now reads the joint's reaction of the last accepted step
(ruling 2 (a)): a hinge's bound is `drag + mu (pin_radius |R_radial| +
radius |R_axial|)`, a slide's `drag + mu |R_perp|`, in the box row the
world joints' friction already has, with no column for the normal
force's own derivative. Its work is booked in the energy record's
`slide`. AA.4's decision rule kept the lag: on the product, the lagged
and the in-step bound (a test-only switch that re-solves the step at its
own end's reaction) differ by 1.146e-9 rad of the method's 7.406e-4 at
h, 1.5e-6 of it, the order ratios equal to four decimals, and no halving
or rescue added (3000, 6000 and 12000 steps at h, h/2 and h/4, 0 halved,
with and without the friction); `the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`
holds it under a thousandth. `PIN_LAG_GAIN` (0.5, `involve limits`'
`solver.pin_lag_gain`) bounds the lag's feedback: the lag's error grows
by `1 / (1 - g)`, at most 2. "Parents and chains" in `docs/model.md`
lost its refusal paragraph.

### The ladder cases (rungs AA.1, AA.3 and AA.4)

Written red at AA.1 on `RED`, each taken off it in the commit that
turned it green:

- **chain_reactions** (Static, off `RED` at AA.3): a two-link chain at
  rest, the reactions at each hinge against its statics: R1 = 0.4905 N
  (read 0.49050002376), R2 = 0.24525 N (0.24525002722), and the cords'
  tensions that hold it, the elbow cord's T1 = 0.73575 N (0.73575000515)
  and the tip cord's T2 = 0.24525 N (0.24524999570), each within 1.603e-6.
- **world_reactions** (Static, off `RED` at AA.3, the third case the
  plan allowed): a hinge on a stay, a slide and a fixed bracket on the
  world against their force balance: the Lever's 0.98128139515 N up and
  -0.32671884741 N across, the Carriage's 2.943 N and 0.14715 N m, the
  Bracket's 1.0337089470 N, the joints together 4.905 N up and 0
  across, each within 6.269e-8.
- **chain_pendulum** (Convergence, off `RED` at AA.4): a pendulum on a
  chained hinge, m 0.1 kg, c 0.1 m, `mu` 0.1 at `pin_radius` 1.25 mm,
  its amplitude falling by `D = 4 M_f / (m g c) = 4 mu r_p / c = 5.0e-3`
  rad a period; the three drops' order ratios 1.9720, 1.9649 and 1.9573
  (h to h/2) and 1.9569, 1.9549 and 1.9526 (h/2 to h/4), the ignored
  higher terms under a tenth of the method's error; the lag's gain
  1.248751e-3.
- **pin_friction** (Static, off `RED` at AA.4): an arm on a world hinge
  with `mu` 0.3 at `pin_radius` 4 mm under a ramped torque: its reaction
  at rest m g = 1.962 N (error 0), its breakaway `m g c + mu r_p m g =
  0.1985544` N m (read 0.19855399701, within 4.65e-6); the lag's gain
  9.0e-3.

`every_ladder_case_holds` holds each on its scene translated and turned.
The energy walk runs over all four (chain_reactions at 0.2215 of its
bound, world_reactions 0.2125, chain_pendulum 0.1376, pin_friction
0.0576).

### The outputs and the design check (rungs AA.3 and AA.5)

`tendon.npz`'s `reaction_force` and `reaction_moment` (F x bodies x 3,
world, the moment about each joint's point, at frame 0 the lay's
statics), after every other array, named by `meta.reactions` (every
body), with `meta.reaction_omits` where the run has an element the
reactions leave across a joint; written only for a run with a chain or
a pin (ruling 5 (a)), so every other run's members and meta hold. No new
event (ruling 8 (a)).

The design check's class `pin_load` (`crates/design/src/pin_loads.rs`):
each pin with a `break_load`, at rest and at each stroke pose, its
quasi-static load across its joint (the run's statics pass on the
stroke: weights, loads, springs, and at rest the cords' laid
pretension; a hinge's radial part, a slide's across its travel) held to
`break_load / safety_factor`: REFUSE past it, WARN past
`design.pin_load_share` (0.5) of it, region `body B/pin`, the reason in
N and mm, the adjustment the `break_load` that clears it. Its fixtures
under `tests/design/pin/load/` put the load 1 % either side of the limit
(the load m g = 0.9810 N: REFUSE over a 0.9713 N limit, WARN under a
0.9909 N one) and of its share (WARN, none). The two refusals of a reaction-read `mu` are the model's,
so `involve check` refuses them as `involve run` does (65, the same
words).

### The protocol and the viewer (rungs AA.6 and AA.7)

`/api/turns?reactions=1` adds a last field `reactions` (after `laws`):
each body's joint reaction, its force and moment each a world vector a
frame from `tendon.npz`, named by `meta.reactions`; read as `springs`
is (422 naming `reactions`); six values a body a frame in the turns'
cap, the two arrays within `VIEW_FIELDS_MAX`; a run that wrote none
answers `reactions: []`. Written into `ui/PROTOCOL.md`, bounded, refused
by name and fuzzed (17 seeds, the corpus replayed clean, 60 s fuzzed
clean, 69672 runs); the 150 frozen responses hold. The app names a
body's joint reaction in its hover at the frame shown (ruling 7 (a)),
quieting the solver's residue under a millionth of its size in the run;
`reaction_force` and `reaction_moment` are plotted per body at their
size and exported equal to the hypot of the file's vectors bit for bit,
and in the read-out table. `ui/e2e/export.spec.ts` and the no-shift
test's item 16 hold it, screenshots in both themes at 1400 and 360 px;
`CONTRIBUTING.md`'s peer table has the joint reaction's row, the cable's
tension its peer.

### The docs and the example (rung AA.8)

`docs/examples/19-arm/`: a two-link printed arm lifted by a motor at
each joint, friction at both pins. Its `claims.json` holds each pin's
load at rest and held at the end (the carried weights, `(0.15 + 0.1 +
0.2) x 9.81 = 4.4145` N at the shoulder and `(0.1 + 0.2) x 9.81 =
2.943` N at the elbow, within 1e-9), each pin's peak while lifting under
a tenth over them, the friction over the load at `-mu r_p` while turning
(-0.0006 and -0.00045), the forearm's rest at its motor's stall torque
within its friction band, and the `pin_load` REFUSE on an undersized
elbow pin (a variant, `involve check` printed whole); every number
derived from the scene. `docs/model.md` has a "Reactions" paragraph
under "The output quantities", "Parents and chains" rewritten for
friction in chains, "Friction at a joint" the friction from the
reaction, its lag, its gain and its refusals, and "The design check"
`pin_load`, each with its "Proved by"; `docs/outputs.md` the arrays;
`docs/scene-format.md` and `docs/limits.md` regenerated;
`building-scenes.md` the arm's recipe and "An arm, whole";
`docs/mechanisms.md`'s joint rows read "runs".

### The close (rung AA.9)

- The version is 1.17.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved); README's release names are 1.17.0's.
- The seven examples are packed by 1.17.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: "total of the runs
  8982960 bytes 74 runs; 141 of 141 files new or moved" (by their
  version stamp), the 6 `RED` cases skipped; a second run printed 0 of
  141. `examples/README.md`'s rows follow their files (`hinge_lever`'s
  run 73.5 KB, `sleeve_bunch`'s 1115.9 KB).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version, and the packed capstan's size; `scene-format.md`,
  `limits.md`, `viewer.md` and `protocol.md` did not move at the close,
  each regenerated by the rung that changed it), and the docs archive is
  packed by `tools/pack_docs.sh` (92 members, `docs/examples/19-arm/`
  among them).
- `tests/runtimes.csv` has the AA rows: the ladders target's wall time
  on each AA rung's last commit's tree, 11.3 to 12.4 s from AA.1 to AA.8
  (1.16.0's tag 12.0 s in the same configuration): the reaction cases
  run, and the time is still the docs examples' energy walk's.
- The earlier rungs' notes whose files lay outside the close's paths
  are left open: the format page's stale "The tendon mode refuses a
  `mu` beside a pin radius by name ... until the step reads the joint's
  reaction" (`crates/scene/src/format.rs`, AA.8's note 5); the viewer's
  "holds a an integer" in the turns reader's refusal and a comment in
  `crates/viewer/tests/reactions.rs` that says more than its assert
  (AA.6's notes 3 and 4); the `scene_mutate` fuzz corpus without the
  pinned arm (AA.2's note 2); an unknown `pin.material` not refused
  (AA.2's note 3).

### What moved

No golden byte. `regen-golden --rung AA.9 --cause "version 1.17.0"
--dry-run` at f370670f (the version bump, the examples and the pages in
it), against the golden digests as G.3 left them (binary_commit
5c2a8c3bf4a0, 232 of 232 files the digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new f370670ff904)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any AA rung had moved would show here. New:
the scene format's version 13 with `pin_radius` and `pin`, the two
reaction arrays with `meta.reactions` and `meta.reaction_omits`, the
design check's `pin_load` class, `solver.pin_lag_gain` and
`design.pin_load_share` in `involve limits`, the `reactions` parameter
of `/api/turns`; none moves an earlier byte. The new cases' packed
scenes and runs are examples written by `tools/run_examples.sh`, not
goldens.

### Known limits

- **The design check is quasi-static.** `pin_load` counts the weights,
  the loads and the springs at each pose, and the cords' laid
  pretension at rest; it leaves out the cords at the stroke's poses,
  stops, contacts, pins and slots, laws, couplings and the joints'
  friction (which need the solve's multipliers) and the bodies'
  inertia, and its note says so. The dynamic peak is the run's
  `reaction_force`, read after the run.
- **No event for a pin past its limit in the run** (ruling 8 (a)): no
  `pin_overload`.
- **Coulomb only on a pin.** The bound is `mu` times the reaction at
  `pin_radius` (and at `radius` along the axis); rolling bearings and
  lubricated films are out of this batch.
- **The friction reads the last accepted step's reaction**, a first
  order lag (1.5e-6 of the method's error on the pendulum), its gain
  bounded by `solver.pin_lag_gain`.
- **The cases still refused**, by name: a reaction-read `mu` on a model
  whose reactions omit an element (a coupling, a law, a runner, a
  twisted segment, a friction against a body not the parent:
  `meta.reaction_omits`), whose part across the joint the recursion
  cannot give within the step; a hinge whose lag gain reaches
  `solver.pin_lag_gain`, which takes in a joint held against its
  carried weight's moment by its pin's friction alone near level when
  the carried centre lies beyond the radius of gyration (a stiff elbow
  held so takes a `drag` or a motor's stall, as 19-arm's is); a hinge's
  `mu` with neither radius; a joint entry naming another parent; a
  slide on a chained body and a screw in a chain, as before.
- **The reaction's inertia lags half a step**: it is read from backward
  Euler's momentum difference, first order, the step's own; along an
  unchained hinge's free axis it matches the drive to first order only.
- **What is not resolved at a point** (a gear mesh's force across its
  axis, a law, a runner, a twist's torque) is in a reaction only along
  the joint's free direction, named by `meta.reaction_omits`.
- **Stress in bodies** (a beam's bending, a printed wall) is a separate
  tool's; the check judges the pin.

## 1.16.0 - laws between joints (tag `involve-v1.16.0`, 2026-12-06)

The batch "laws between joints" (rungs Z.0-Z.9), a capability entered
by its ladder. In a maker's words: **a cam from its table, a ratchet
from its teeth: the follower lifts, lands and clicks as the real one
would.** A cam is designed as a profile, lift against angle, drawn as a
table and cut from it; a ratchet is a sawtooth, the pawl's angle against
the wheel's. A maker who prints either has the table before the part.
A law (`tendons.laws[]`) takes the part as that table: a named
one-sided relation `q_b >= f(q_a)` (or `<=`) between two bodies' joint
coordinates, `f` read from rows of (q_a, f), linear between them or a
smooth spline through them, optionally repeated with a period (a
ratchet's tooth pitch). The follower may lift off, the pawl may ride
over a tooth, and the force that holds either on its table is never
negative. Cams, ratchets, escapement-like catches and wedges run without
their geometry being meshed or their patches paired: 1.15.0's contact
does the same work for the four shapes of patch it knows, and the law is
the general shape, declared by its table.

What did not move: no golden byte (below), and a scene without a law
reaches none of the new code: it is read, written and run as 1.15.0 did
(`laws_leave_every_scene_before_them_byte_identical`: 137 scenes without
a law written as 1.15.0 wrote them, the walk's digest 7191a3ca the same
at the rung's parent), its `tendon.npz` keeps every byte, and every
viewer answer without the new parameter is the old one (the 150 frozen
responses hold, `every_v_response` at Z.6). No dependency was added or
moved (the two lock files differ from 1.15.0's by the workspace's own 13
crates' version alone), and `tests/budgets.toml` did not move.

### The derivation first (rung Z.0)

Before any code, the law was derived from the stop's row and each case
given a closed form from its scene's own numbers, checked by a script
that read the scenes (kept with the rung's record outside the
repository). With `s = 1` for `">="` and -1 for `"<="`: the gap
`g = s (q_b - f(q_a))`, its Jacobian `(-s f', s)`, the generalised
forces `s lam` on b and `-s f' lam` on a (their virtual work zero); the
contact's normal force at a `point` of b, `kappa lam` with
`kappa = |f' e - u| / |e x u|` (e the point's motion per unit q_b, u
`body_a`'s surface's per unit q_a), which for a radial follower is the
pressure angle's `tan(phi) = f' / (R_p + y)`; the slip along `t = f' e -
u` and the friction box's bound `mu kappa lam`; the natural and the
periodic C^2 spline, f'' linear between rows so its extremes are at
rows; and the five cases below. It found eight mismatches with the plan
(M1 to M8), each settled by a later rung: Q.6's four red cases written
in older fields, a friction bound of `mu lam` that law_wedge's closed
form contradicts (it is `mu kappa lam`), a sawtooth's vertical drop (a
periodic table that closes, its face rows of finite slope, instead), a
valley's two rows, cam_lift's damper taken out so its force's step term
is exact, `law_past` for parity with `contact_past`, the outputs'
names, and the `<=` sense's signs. Borrowed: the stop's one-sided row
`min(g - g_ref, gam lam)` and `GAP_HOLD`, the contact's and the slide's
Alart and Curnier box for the friction, the standard cam dynamics (the
follower leaves where the deceleration the table asks passes what its
return gives, `w* = sqrt(F / (m |f''|))` at a nose), and the cubic
spline's moment equations with Sherman and Morrison's cyclic form for
the periodic one. Different: the profile is the maker's table, not a
surface found between meshes or patches, and the law reads two joint
coordinates, not two bodies' poses.

The owner's rulings of the planning session: `interp` linear or spline,
linear by default, the spline what a lift-off claim reads (2 (a)); a
two-sided law is two entries, no `sense: "both"` (3 (a)); a `point` on
body b for friction, the pressure angle and the drawing (4 (a)); the
design check REFUSEs where a face met in the drive's sense has a
pressure angle at or past 90 deg less atan(mu) (5 (a)); the field is
`tendons.laws[]` (6 (a)).

### The format (rung Z.2)

`tendons.laws[]`: `name`, `body_a`, `body_b`, `profile` (rows of
[q_a, f], q_a strictly increasing, each in its body's unit), `sense`
(`">="` or `"<="`), `period` (optional), `interp` (`"linear"`, the
default, or `"spline"`: natural without a period, periodic with one),
`point` (optional, on body_b in its frame) and `mu` (optional, else the
friction table's for the two bodies' materials, `Scene::law_mu`). A
scene with one is written as version 12 (`LAW_SCENE_VERSION`, an empty
list included); every earlier scene is read and written byte-identical.
Refused by name, each at its field: fewer than two rows, q_a not
strictly increasing (at its row), a period that is not the table's
span, a periodic table that does not close, a fixed or screw body, the
two bodies one, both coordinates given by drives, a `mu` without a
`point`, an unknown sense or interp, a name twice, an unlisted field;
`LAW_ROWS` bounds the table at 2 to 1024 rows, and each q_a and f is
held to its joint's `ANGLE` or `LENGTH`. The `scene_json` fuzz corpus
is seeded with a cam and a ratchet as given and as written, the five
cases and 30 refusals; `STABILITY.md` names each refusal.

### The law in the step (rungs Z.3 and Z.4)

`crates/tendon/src/law.rs` compiles each law: the table linear or the
spline through its rows (its moments by Involve's own tridiagonal
elimination and, periodic, Sherman and Morrison's cyclic form), past a
table without a period its end piece's tangent, and a periodic table's
q_a wrapped to its own double (Cody and Waite's reduction, the pair by
TwoSum and the product's error by fma), so a wheel turned many times
reads its tooth as finely as on its first turn (Z.4, after a staircase
of ulp(0.519) on the face stalled ratchet_hold at the halvings' floor).
Each law is two rows of the stop's form in the step, one each face's
line at a tooth's foot, where the follower sits with both faces
touching (Z.0's M4); `law_force` is their sum and `law_reaction` takes
each through its own face's slope. A step whose q_a would pass a whole
piece of the table below a corner is halved, and at the floor the run
stops naming the law; a step that carries q_a over a crest and ends
with the follower on the next face is split at the crest, counted apart
(`Counters::law_splits`, summary.md's own words for it).

The friction (Z.4), where a law has a `point` and a `mu`: one force along
the slip `t` at the point, the contact's box with the bound
`mu kappa (l_0 + l_1)`; with one coordinate given by a drive, the
kinematic slip's capped row (the box's stick row would share the one
free column with the gap's row); seated in a valley, open, the two
faces locking the pair; its slip read from the line its contact is on,
not a neighbour's across the knot. Its work is booked in the energy
record's `slide`. A law with friction whose point has no normal at the
scene's pose is refused at its `point`.

Lift-off and landing are found at the step (`Solver::law_watch`): a law
is open where its table's gap exceeds `GAP_HOLD` at a committed step's
end, and its opens and closes are counted there, so a click between two
frames is not missed (`ratchet_clicks_tenth` counts the same 24 clicks
with a tenth of the frames).

### The ladder cases (rungs Z.1, Z.3, Z.4 and Z.8)

The five cases of the plan, each against its closed form from its
scene's own numbers, written red at Z.1 on `RED` and taken off it in
the commit that turned each green:

- **cam_lift** (Convergence, off `RED` at Z.3): a natural spline of 9
  rows, no damper, the lift step-free at each row (within 1.05e-12) and
  the law's force first order at each piece's middle,
  `N = m f'' w^2 + k (f + y0) + m g`, 2.5060 to 3.4750 N, its step term
  C h 4.59e-6 to 2.33e-5 N and D = 0.
- **cam_liftoff** (Static, a threshold, off `RED` at Z.4): two cams,
  one turned 2.69 % under `w* = 58.70101 rad/s` (M* = -0.0202594 at
  th* = pi/2, P* = 3.4905 N) and one 2.92 % over: the slow follower
  never opens, the fast one leaves at its nose within its bound.
- **ratchet_hold** (Static, off `RED` at Z.3): a closed periodic tooth,
  face slope 40, two wheels loaded about the threshold `s_f m g c =
  0.07848 N m`: at 0.075 N m (-4.43 %) the wheel holds (its travel back
  0, `law_reaction` the load within 1.5e-10), at 0.081 N m (+3.21 %) it
  slips past its face.
- **ratchet_clicks** (Static, counts, off `RED` at Z.4): n z = 24
  clicks, 12 a turn, each a `law_close` on the next tooth, the back's
  rise 0.0317 rad under half the tooth.
- **law_wedge** (Static, off `RED` at Z.4): a driven wedge under a
  pressed follower, mu 0.2: `P tan(phi + atan mu) = 9.3037778 N`
  forward and `P tan(phi - atan mu) = 3.2623636 N` back,
  P = 11.962 N.

Their siblings: `law_wedge_smooth` (mu = 0, P tan(phi) = 5.981 N each
way, Z.3), `law_wedge_lock` (two free wedges at tan(phi) 0.192 and
0.208 about mu = 0.2: the one under the friction angle holds, the other
is driven back at `a = -F (sin phi - mu cos phi) / M`, Z.4),
`ratchet_clicks_tenth` and `ratchet_clicks_mu` (the clicks with friction
at the pawl's tip, its back never self-locking, 24 closes, Z.4), and
`escapement_catch` (Z.8: a wound escape wheel of 12 teeth let go one
tooth a lift of its driven pallet, three lifts, ending at -3 P within
2.4e-13 with `law_reaction` its motor's `|u| T_s` within 2.4e-10).
`every_law_case_derives_on_its_scene_and_moved` holds each derivation
on its scene translated and turned. The energy walk runs over all of
them: a law's catch (`law_touch`) is named in `CATCHES` (ratchet_hold
at 0.421 of its bound, escapement_catch at 0.360), its corners in
`CORNERS`.

### The outputs, the events and the design check (rungs Z.4 and Z.5)

`tendon.npz`'s `law_force` (b's unit), `law_reaction` (a's),
`law_gap` (b's), `law_opens` and `law_closes`, and where a law has
friction `law_friction` (N), named by `meta.laws`, written only for a run
with one; a `"<="` law at rest writes 0, not -0. The events `law_open`
and `law_close`, once a spell, at the step's time (not a frame's), on
body_b, with the law and q_a, a close naming its tooth for a periodic
law; `law_past` below `-stop_past`; a spell after the last frame
written by the run's closing call; events.csv in time order where a
loop's and a law's spells share an interval. The design check's `law`
class: REFUSE a face the drive pushes up at or past the jam angle
`90 deg - atan(mu)` (ruling 5 (a)), worded by the sense; REFUSE a law
past at rest, its adjustment the move that seats it; WARN a lift-off
along the stroke at the drive's rate, its adjustment the least w* over
the stroke (cam_liftoff's 58.701008 rad/s, Z.0's omega*); WARN a
spline's overshoot past its rows; ten scenes under `tests/design/law/`.
`involve limits` names the law in `stop_past` and `gap_hold`.

### The viewer (rungs Z.6 and Z.7)

`/api/nodes?laws=1` answers each law's bodies, body_a's axis and point,
its sense, interp, period, point, mu and its profile as drawn (the
point's locus in body_a's frame through the solver's table, a degree a
chord at most, a spline's piece eight chords at least);
`/api/turns?laws=1` each law's force, gap, friction and wrapped q_a a
frame, compared to `tendon.npz` bit for bit. Both are written into
`ui/PROTOCOL.md`, bounded, refused by name and fuzzed (23 seeds, 120 s
clean); the 150 frozen responses hold. The app draws the law as its
profile on body_a, placed by its pose each frame so it turns with a
hinge and travels with a slide, a periodic tooth repeated round the
axis, the follower's point a mark on it while closed and off its colour
while open, coloured by its force; hovered with what it bounds, its
state, force, gap and friction; a Laws section after the Contacts with
show and hide; selected, read out and compared as a stop is in its
bodies' read-out; `law_force`, `law_gap` and `law_friction` plotted and
exported equal to the file's; its events' dots at the follower's point.
`ui/e2e/law.spec.ts`, `components.spec.ts`, `export.spec.ts` and the
no-shift test's item 15 hold it, screenshots in both themes at 1400 and
360 px; `CONTRIBUTING.md`'s peer table has the law's row, the contact
its peer.

### The docs and the example (rung Z.8)

`docs/examples/18-cam/`: a motor's cam (an eccentric's rows, a periodic
spline) lifting a spring-returned follower, and a one-tooth ratchet on
the same shaft holding it when the duty goes to zero; its `claims.json`
holds the lift at three rows (0.005, 0.01 and 0.005 m), the lift-off
speed `w* = sqrt(F_n / (m |f''(pi)|)) = 52.22 rad/s` read at the second
nose, and the hold (`law_reaction` 0.004278444 N m, the pawl's
`law_force` 0.00193537 N m), every number derived from the scene; the
energy walk names its pawl's five landings (0.191 of its bound).
`docs/model.md` has a "Laws between joints" section with its "Proved
by", and "The step" the law's crest split; `building-scenes.md` the
recipe and "A cam, whole"; `docs/mechanisms.md`'s cam, ratchet,
escapement and wedge rows read "runs".

### The close (rung Z.9)

- The version is 1.16.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved); README's release names are 1.16.0's.
- The seven examples are packed by 1.16.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: "total of the runs
  8529587 bytes 70 runs; 133 of 133 files new or moved" (by their
  version stamp), the 8 `RED` cases skipped; a second run printed 0 of
  133. `examples/README.md`'s rows follow their files (`hinge_lever`'s
  run 73.6 KB, `parallelogram`'s 61.5 KB).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version; `scene-format.md`, `limits.md`, `viewer.md` and
  `protocol.md` did not move at the close, each regenerated by the rung
  that changed it), and the docs archive is packed by
  `tools/pack_docs.sh` (88 members, `docs/examples/18-cam/` among them).
- `tests/runtimes.csv` has the Z rows: the ladders target's wall time on
  each Z rung's last commit's tree, 11.0 to 12.4 s from Z.1 to Z.8 but
  Z.6's 13.4, the host's (1.15.0's tag 11.5 s in the same
  configuration): the law's cases run, and the time is still the docs
  examples' energy walk's.
- The earlier rungs' notes closed here: `building-scenes.md`'s "A cam,
  whole" rewrapped (Z.8's note 1). The notes whose files lay outside the
  close's paths are left open: the format page's stale "The tendon mode
  refuses a law by name until the step has its rows (rung Z.3)" and the
  period tolerance's wording (`crates/scene/src`, Z.2's note 3 and
  Z.8's); the design check's past threshold printed as "0.00 deg" and
  the `<=` jam adjustment's sign (`crates/design/src/laws.rs`, Z.5's
  notes 1 and 2); the `-period` sign in `ui/PROTOCOL.md` and a
  `profile: null` test (Z.6's notes 1 and 2); 360 px shots of the law's
  read-out (Z.7's note 2); no `solver.split` telemetry for a law's crest
  split (Z.3's note 10).

### What moved

No golden byte. `regen-golden --rung Z.9 --cause "version 1.16.0"
--dry-run` at 8aa740f9, the close's last commit before this section
(the version bump, the examples, the pages and the runtimes in it),
against the golden digests as G.3 left them (binary_commit
5c2a8c3bf4a0, 232 of 232 files the digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 8aa740f986c4)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any Z rung had moved would show here. New:
the scene format's version 12 with `tendons.laws[]`, the law's six
`tendon.npz` arrays and `meta.laws`, the three law events, the design
check's `law` class, the `laws` parameter of `/api/nodes` and
`/api/turns`; none moves an earlier byte. The law cases' packed scenes
and runs are examples written by `tools/run_examples.sh`, not goldens.

### Known limits

- **One-sided.** A law holds one side of its table: a grooved cam or a
  desmodromic follower is two laws, one each `sense` (ruling 3 (a)).
- **Two coordinates.** A law reads two bodies' joint coordinates, each
  body's one joint (a `hinge`, a `driven` hinge or a `slide`), not both
  given by a drive; a law over more coordinates, or a body with more
  than one, is a later batch's.
- **A knife edge at `point`.** Friction, the pressure angle and the
  drawing take the contact at one point of body_b, the law's `point`; a
  roller's radius or a follower's face is the maker's to fold into the
  table, which the law reads as the point's locus.
- **The cam's geometry is not built from its table**: the viewer draws
  the table, and the parts' meshes, if any, are not met.
- **A linear table has corners**: its f'' is zero between rows, so a
  lift-off speed is read from a spline (ruling 2 (a)); a natural
  spline's end slope is not zero, so a cam turned from its table's first
  row gives the follower a velocity step at t = 0, which the energy walk
  books as a corner.
- **No restitution.** A landing takes the follower's speed into the
  table with it, as a stop's catch does.
- **A driven follower must be seated before the wheel reaches the next
  face**: a driven pallet still part-way down when the running wheel
  strikes it can let the wheel through it, a tooth or more further,
  with no `law_past` (Z.8's finding, `docs/model.md`); the step's to
  answer in a later batch.
- **The friction is a box on one slip**: the law's contact has one
  tangent, along the profile, so no friction acts across it.

## 1.15.0 - contact (tag `involve-v1.15.0`, 2026-12-06)

The batch "contact" (rungs Y.0-Y.10), a capability entered by its
ladder. In a maker's words: **parts that touch: a latch, a detent, a
snap-fit, a pin in its slot, with the friction between them.** A latch's
hook on its catch, a detent's nose in its notch, a printed snap-fit's
hook riding over its lip, a lever's tip pushing a slider: each is two
parts that touch at a place the maker knows, push and never pull, and
rub. Involve's only touching was the stop, a point of one body held off
a plane of another with no friction. A contact is that, grown: a named
pair of guides on two bodies (`scenario.contacts[]`), one of four pairs,
its gap and normal found on the two patches in closed form at every
evaluation, its normal force the stop's one-sided row, its friction two
Coulomb box rows in the tangent plane as the slide's. Contact enters as
declared pairs of patches, the way cords meet declared guides, not as
meshes finding each other.

What did not move: no golden byte (below), and a scene without a
contact reaches none of the new code: it is read, written and run as
1.14.0 did (`contacts_leave_every_scene_before_them_byte_identical`: 129
scenes without a contact written as 1.14.0 wrote them, the screws walk's
digest of the written forms the same at the rung's parent), its
`tendon.npz` keeps every byte, and every viewer answer without the new
parameter is byte for byte the old one (the 150 frozen responses hold:
108 to the byte, 42 decimated meshes judged by their measures, at Y.7).
The stop is unchanged: its gap function and its rows hash the same
before and after the contact's code (Y.3), and a stop is never read as
a contact. No dependency was added or moved, and `tests/budgets.toml`
did not move.

### The derivation first (rung Y.0)

Before any code, each case was given a closed form from its scene's own
numbers, checked by an independent script and an independent
integrator (kept with the rung's record outside the repository), under
the owner's rulings of the planning session. It derived, for each of the
four pairs, the gap `g(q)`, its normal, the found points with their
range clamps, the Danskin row (the gap's gradient taken at the found
points, the points' own motion dropping out at a minimum) and a worked
number checked against a central difference: point to plane; the
nearest generator of a cylinder to a plane (its axis's overlap's middle
for a line contact); a cylinder's axis to a bore's, less the clearance;
an edge's torus (or a straight fillet) to a plane. Beyond a face's
extent the gap is the unsigned distance to its border less the radius,
and a core that comes round a face's edge from behind is held open by a
flag until its patch is wholly clear (set on one condition, cleared on
another, the hysteresis of Bullet's and PhysX's contact margins). The
contact point is re-found at every Newton evaluation, not frozen at the
step's start: frozen (MuJoCo's choice) errs by O(h^2) in the gap, 2e-9
m a step at h = 1e-4 on the lever, 2000 times `GAP_HOLD`. Borrowed: the
stop's row `min(g - g_ref, gam lam)` and its `GAP_HOLD`, the slide's
and the runner's box rows, Ericson's segment distances, Stewart and
Trinkle's and Anitescu and Potra's implicit contact with a Coulomb law
(Moreau's, with no restitution), and ODE's `dContactApprox1` and
MuJoCo's pyramidal cone (two independent box rows in a contact frame;
here the bound is the step's own `mu lam`, not a lagged one). Different: no contact is found between meshes, no iteration
inside Newton's, no restitution, and the friction pyramid is two box
rows, not a cone.

The rulings the record cites: 1 (a), `scenario.contacts[]` beside the
stops; 2 (a), the runner's per-frame mark the drawing's peer and the
spring the listing's, a contact compared as a stop is, the stop's
missing drawing a finding for a later batch; 3 (a), `contact_point` and
the friction as a world vector in the outputs; 4 (a), two box rows in a
frame fixed in body a, the anisotropy a known limit; 5 (a), the
snap-fit's beam 1.14.0's joint spring.

### The law (rungs Y.3 and Y.4)

- **The gap.** `crates/geom/src/contact.rs` finds each pair's gap, its
  normal (from b toward a), its found points and the drawn contact
  point in closed form: a projection, clamps, and at most the least of
  four segment-to-segment distances. Nothing iterates, so the batch's
  stop condition (a point that needs an iteration inside Newton's) was
  not met. Each pair's gap and row are held to Y.0's worked number, to
  a brute-force sampling of its patch and to a central difference, in a
  chain too.
- **The normal row** is the stop's: `min(g - g_ref, gam lam) = 0`, with
  `gam_of` and `g_ref` the last step's gap within `GAP_HOLD`, its row
  `nu . (J_a(p_a) - J_b(p_b))` through a chain's columns, appended after
  the loops' block so no earlier index moves. A point on a face with
  `mu` 0 runs as the stop does: `a_point_on_a_face_with_mu_0_is_the_stop`
  printed "contact against stop: 100 of 100 frames to the byte".
- **The friction rows** (Y.4): two tangents, `t1` a direction fixed in
  body a (a cylinder's or an edge's axis, a face's `u`) made normal to
  the contact's normal, and `t2 = nu x t1`; each row `clip(f - k v_t,
  -mu lam, mu lam)` with `k = m_eff / h`, the slip at a's surface point
  (a rolling patch's slip is its surface's), `-sign mu` on `lam` in the
  slip branch (the bound's own derivative), `f = 0` while the pair is
  open and on a null row (a tangent no free coordinate moves).
  `mu` is the contact's own, else the friction table's for the two
  bodies' materials, else 0. The work is booked in `slide` (no new
  energy category): on every case the booked loss equals Coulomb's `sum
  mu lam |v_t| h` to 1.7e-15 J.
- **The model refuses** a pin in a bore whose bodies' chains turn on a
  hinge or a screw more than `TWIST_PARALLEL` off its axis (it would
  tilt in its bore: an edge in a bore, not one of the four pairs).
- No case stalls Newton and none needs the rescue (the batch's
  stick-slip stop condition was not met). Newton iterations a step, the
  point re-found against frozen: the detent 3.41 against 3.66, the
  latch 2.00 against 2.00, the snap-fit 2.04 against 2.00, the levers
  1.003; the detent's 8511 least-norm directions are Y.0's predicted
  redundant holds (the nose stuck on both flanks, four rows on two
  rates).

### The format (rung Y.2)

`scenario.contacts[]`: `name`, `body_a`, `guide_a` (a `face`'s
`point`, a `cylinder` or an `edge`), `body_b`, `guide_b` (a `face` or a
`bore`), and `mu` (optional, else the table's). A scene with one is
written as format version 11; every scene without one is written as
1.14.0 wrote it. Refused by name (exit 65): a name twice, a body not of
the scene, the two bodies one, a guide missing, not on its body or the
name of two patches, a guide not the kind its side takes, two kinds that
are not one of the four pairs, a bore not a full turn, a pin and its
bore not parallel at the scene's pose (`AXES_PARALLEL`, a sine of
1e-12), a clearance not over `CLEARANCE` (`GAP_HOLD`'s value, held equal
by a test), a `mu` past `MU` or null, a field a contact does not have.
`STABILITY.md` names each and counts 62 range bounds (60 before); the
`scene_json` corpus gains 28 seeds (a scene of the four pairs, the six
cases, 21 refusals), each checked through `involve check` to refuse at
its field.

### The ladder cases (rungs Y.1, Y.3, Y.4 and Y.5)

Seven cases, each off `RED` in the commit that turned it green
(`contact_pin_slot` at Y.3, the other six at Y.4). Q.5's five red
contact cases (`lever_block`, `pin_slot`, `latch_hook`, `detent`,
`snap_fit`, in the 1.11.0 section) were renamed into them and rewritten
in 1.15.0's fields; the pin case's journal became a case of its own
(`contact_journal`) at Y.3.

- `contact_lever_hold`: a lever held by a motor at stall presses its
  round tip on a block a pull would drag, Static: N = tau / arm = 5 N
  (diff -5.8e-13), drift 0, the friction holding it 1 N under mu N =
  1.25 N;
- `contact_lever_drag`: the same, pulled past the tip's friction,
  Convergence: the travel 0.01875 m = a T^2 / 2 at a = (F - mu N) / m,
  error ratios 2.0000000008 and 1.9999999984 against `ORDER_BAND` 0.2;
- `contact_pin_slot`: a pin on a driven slide in the bore of a follower,
  Static: the dead travel 2 (R - r) = 1e-3 m, read 9.265e-14 m off; its
  friction rows are null rows (neither slide moves along the pin's axis
  or across it), so its run is the same to the byte at mu 0 and 0.2;
- `contact_journal`: a shaft turning in the bore of a bushing pulled
  onto it, Static: the break-away torque mu N r = 0.01 N m (diff 1e-6
  against 2e-5);
- `contact_latch`: a hook holding a bar's nose under a 20 N pull, then
  turned off it by a ramping motor, Static: the holding force 20 N (diff
  1.3e-11) with no drift, the release torque F (mu d - e) = 0.08 N m
  (read 0.0800266);
- `contact_detent`: a spring-loaded plunger's round nose (an edge) in a
  V notch, Static: the flank's N = P / (cos a - mu sin a) = 6.5271987 N
  (diff 3.5e-3 against 1.485e-2), the release force N (sin a + mu cos a)
  = 4.3941433 N, read both as the flank's push (diff 2.4e-3) and as the
  carriage's load at its release (diff 8.6e-4) against 1e-2;
- `contact_snap`: two printed snap-fit hooks, each beam a joint spring
  of `3 E I / L^3` = 4375 N/m (1.14.0's), pushed over a lip's shallow
  face and pulled back over its steep one, Static: the insertion 4.6425
  N (diff 7.6e-4) and the retention 18.5065 N (diff 8.8e-6) against
  2.5e-2, each read at the crest.

Two reads were corrected at Y.4, each a finding on Y.1's: the detent's
onset read lagged the release by the carriage's inertia, `(6 m ONSET /
rate)^(1/3)`, and the snap-fit's deepest deflection lay past the crest,
where the catch rings. The energy walk holds every case: the friction
booked as `slide`; the snap-fit's tip rings undamped on its beam after
each crest at sqrt(k / m_t) = 2092 rad/s, a mode backward Euler damps
at every step size, so its frames from the crest on are a named finding
(`SNAP_RINGING`, worst 5.76 of the bound at 0.1275 s, the class of
`PUSH_RINGING`). `docs/mechanisms.md`'s seven contact rows say "runs".

### The outputs, the events and the design check (rung Y.6)

`tendon.npz` gains `contact_normal` and `contact_gap` (F x contacts)
and `contact_friction` and `contact_point` (F x contacts x 3, world
vectors, the friction on body a; ruling 3 (a)), named by
`meta.contacts`, after the joint springs' arrays and written only for a
run that has one. Events, each on `body_a` with `contact` and `gap`:
`contact_close` and `contact_open` once a spell (the normal force rising
above zero and falling back to it, judged at the output frames; a
close carries its normal and friction), and `contact_past` below
`-stop_past` as `joint_past_stop`. The design check's `stop` class
covers the contacts, region `contact NAME`: REFUSE past at rest, the
drives moving it past, and patches that do not meet where the gap
closes (the found point beyond the face's extent, a pin outside its
bore's length, a's patch not facing b); WARN a pair that cannot close,
one the stroke never closes, and a line contact a joint tilts. No
ladder contact case draws a finding; four fixtures under
`tests/design/contact/` draw each REFUSE and its near miss.

### The viewer (rungs Y.7 and Y.8)

`contacts=1` on `/api/nodes` (each contact's bodies, its two guides as
the solver takes them in their bodies' frames, its `mu` and whether the
scene gave it) and `/api/turns` (its normal force, friction vector, gap
and point a frame), written into `ui/PROTOCOL.md`, read as `springs` is
(422 naming the parameter), bounded (`TURNS_VALUES_MAX` values,
`VIEW_FIELDS_MAX` bytes), each series held to `tendon.npz` bit for bit
(`crates/viewer/tests/contacts.rs`), and fuzzed (20 `api` seeds). A
contact is drawn as a mark at the run's `contact_point` each frame its
normal force is above zero, its area in proportion to the force and its
colour on the cords' ramp; hovered with its pair, `mu`, normal force,
friction and gap, its two patches outlined; a Contacts section after
the Pins with show and hide; selected, read out and compared as a stop
is, in each of its bodies' read-out too (ruling 2 (a)); `contact_normal`,
the friction's size and `contact_gap` plotted and exported, in N or lbf
and in the settings' length; its events' dots at its point. The e2e
suite's `contact.spec.ts` on the ladder's latch, screenshots in both
themes and at 360 px, and M.1's no-shift test with the Contacts panel.

### The docs and the example (rung Y.9)

`docs/model.md`'s "Contacts" (the four pairs, the gap met at a face's
border, the stop's row, the box rows and their square-root-of-two
limit, `slide`'s booking, what it does not do, what it writes and
refuses), with its "Proved by", and "Stops" saying a stop is a contact
without friction and stays one; `docs/outputs.md`'s arrays and events;
`CONTRIBUTING.md`'s peer row; and `docs/examples/17-latch/`: a steel
hook held shut on its seat by a preloaded torsion spring catches a
lid's front edge while the lid's own spring pushes it open, and a
gearmotor ramping its torque turns the hook off. Its `claims.json`
holds the holding force N = (k theta_rest - m g d) / L = 7.261617 N, the
lid still while held, the release torque N (mu a + b) + k_h (0 -
theta_h) + m_h g x_h = 0.0370553 N m (the claim's read, the motor's
torque where the hook leaves rest, 0.03703 N m, within its frame's
0.0001), and the open lid at 1.494962 rad, each derived from the scene
by `the_latchs_hold_release_and_open_lid_are_derived_from_its_scene`;
`building-scenes.md`'s "A latch, whole" and its recipe. The energy walk
names one frame of it, the release (`LATCH_LET_GO`: the nose leaves the
tooth's border within one step, ratio 3.03 for 2 at that frame, 1.95 at
the next).

### The close (rung Y.10)

- The version is 1.15.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved); README's release names are 1.15.0's.
- The seven examples are packed by 1.15.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: "total of the runs
  7196899 bytes 60 runs; 113 of 113 files new or moved" (by their
  version stamp), the 12 `RED` cases skipped; a second run printed 0 of
  113. `examples/README.md`'s rows follow their files (`hinge_lever`'s
  run 73.5 KB, `parallelogram`'s 61.4 KB).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version and the packed capstan's size; `scene-format.md`, `limits.md`,
  `viewer.md` and `protocol.md` did not move at the close, each
  regenerated by the rung that changed it), and the docs archive is
  packed by `tools/pack_docs.sh` (84 members, `docs/examples/17-latch/`
  among them).
- `tests/runtimes.csv` has the Y rows: the ladders target's wall time on
  each Y rung's last commit's tree, 10.5 to 11.2 s from Y.1 to Y.9 but
  Y.8's 12.8, the host's (1.14.0's tag 11.2 s in the same
  configuration): the seven cases run, and the time is still the docs
  examples' energy walk's.
- The earlier rungs' notes closed here: `docs/model.md`'s "Stops" says
  the stop's twin swaps its sides (Y.9's note 6), and 17-latch's README
  and `building-scenes.md` say the scene carries `make_meshes.py`'s
  numbers rounded (Y.9's note 5). The notes whose files lay outside the
  close's paths are left open: the format page's stale "the tendon mode
  refuses a contact by name until the step has its rows"
  (`crates/scene/src/format.rs`, Y.9's note 1) and the older sentences
  that list what names a body without the contacts, and the `why`
  texts' spaces (Y.2's notes 3 and 4); the record test's
  `DISSIPATION_AGREE` (Y.5's notes 1 and 2); the guide-a face's span in
  `ui/PROTOCOL.md`, `contacts` among the `api` fuzz target's keys and in
  `STABILITY.md`'s viewer row (Y.7's notes 1 to 3); the read-out's hint
  not naming a contact (Y.8).

### What moved

No golden byte. `regen-golden --rung Y.10 --cause "close" --dry-run` at
e1413d91, the close's last commit before this section (the version
bump, the examples, the pages and the runtimes in it), against the
golden digests as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of 232
files the digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new e1413d9140c3)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any Y rung had moved would show here. New:
the scene format's version 11 with `scenario.contacts[]`, the four
`tendon.npz` arrays and `meta.contacts`, the three contact events, the
`stop` class's contact rules and the `contacts` parameter; none moves an
earlier byte. The seven cases' packed scenes and runs are examples
written by `tools/run_examples.sh`, not goldens.

### Known limits

- **Box friction.** The two friction rows are a box in a frame fixed in
  body a (ruling 4 (a)), so a slip diagonal to that frame can carry up
  to sqrt(2) mu lam. Every case slips along one tangent, the other a
  null row.
- **A line contact is borne at its middle point.** A cylinder lying in
  a face's plane, or a rim square to it, touches along a line, and its
  row is taken at the overlap's middle; a joint that tilts the line sees
  that point's row only. The design check WARNs where a joint tilts one;
  no case does.
- **Single-axis bodies only.** Every contact is between bodies on
  single-axis joints or in chains of them; bodies with more than one
  coordinate are a later batch. A pin in a bore whose joints would tilt
  it is refused, and bores are full turns parallel to their pins.
- **No restitution.** A contact takes no energy back, as the stop does.
- **No mesh contact.** Only the four declared pairs of patches touch:
  no contact between meshes, between a mesh and a patch, or between
  patches not in the list (a face on a face is two points on a face).
- **A cylinder or edge given over part of a turn must not cross a face's
  border while its nearest point lies outside its range**: the arc's
  clamp and the border rule's full radius disagree there by r (1 - cos
  alpha), and Newton halves to its floor rather than refusing by name
  (Y.9's finding, stated in `docs/model.md`).
- **The events are judged at the output frames**: a spell shorter than
  an output interval is not seen, and "closed" is a normal force above
  zero, so a touch with no load raises no `contact_close`.
- **The reader does not refuse a contact already past at the scene's
  pose**: the design check REFUSEs it, and `involve run` without the
  check pushes the body out in its first step and writes `contact_past`.
- **The design check judges a pair a hinge closes at rest only**, as
  the stop's: its "where it closes" pose is a slide's.
- **The example's release frame is a finding** in the energy walk
  (`LATCH_LET_GO`, above), and the snap-fit's frames after each crest
  (`SNAP_RINGING`).
- **The friction is plotted and exported as its vector's size**; its
  direction is `tendon.npz`'s.

## 1.14.0 - the screw and the joint spring (tag `involve-v1.14.0`, 2026-12-05)

The batch "the screw and the joint spring" (rungs X.0-X.9), a capability
entered by its ladder. In a maker's words: **a lead screw that lifts and
holds, a spring on a hinge, a living hinge as the spring it is.** A lead
screw on a printer's Z axis, a bolt, a threaded lid: each is one joint
whose travel and turn are tied by a pitch, and whose thread's friction
decides whether a load can turn it back. A torsion spring on a lid, a
clothes-peg's coil, a living hinge's printed web: each is a spring on a
joint's own coordinate, not between two points. Involve's springs joined
two points, and its joints were a slide or a hinge; neither could be
written. The screw is one joint with one coordinate, its travel, the
turn following it; its thread is the slide's friction row on that
travel with a bound of its own, so the efficiency and the self-locking
follow from the bound and are no flag. The joint spring is the point
spring's law on q in place of a length.

What did not move: no golden byte (below), and a scene without a screw
or a joint spring reaches none of the new code: it is read, written and
run as 1.13.0 did (`screws_leave_every_scene_before_them_byte_identical`
holds every committed scene's written form: 115 scenes written as 1.13.0
wrote them, the written forms' digest the same at the rung's parent),
its `tendon.npz` keeps every byte, and every viewer answer without the
new parameters is byte for byte the old one (the 150 frozen responses
hold). No dependency was added or moved, and no budget's baseline or
limit moved (the dearest measure, `mk2_cycle`, at +2.80 % on its
baseline at X.4 against the +5 % limit).

### The derivation first (rung X.0)

Before any code, each of the five cases was given a closed form from its
scene's own numbers, checked by an independent script (kept with the
rung's record outside the repository), under the owner's rulings of the
planning session. It derived the screw's kinematics (the turn `s 2 pi q
/ p`, the Jacobian column `axis + s (2 pi / p) axis x (x - p0)`), its
generalised mass, and the thread's normal force with its inertia term,
every quantity of which the step already knows, so the batch's stop
condition (the axial load an unknown) was not met; it found the thread's
Painleve condition (below), and that backward Euler's own `a h T / 2`
(1.3e-4 m, about 26 000 times the tolerance) is missing from a slip's
drop written as `-a T^2 / 2`, so the self-lock case derives its drop
with h. Borrowed: Shigley's power screws (the raising and lowering
torques, the self-locking criterion, the efficiency, `mu / cos alpha_n`
for a thread with flanks), Drake's `ScrewJoint` (one joint, turn and
travel tied by the pitch), Simscape's lead screw (`hand` as a named
field), MuJoCo's joint `stiffness` and `springref` (the law and its
`rest`), Howell's pseudo-rigid-body pivot (`K = E I / L`), and the
coupling's loss row (self-locking as a consequence of a bound, U.4).
Different: the normal force has an inertia term (Shigley's is statics);
the coordinate is the travel, not the turn; the box row sticks exactly,
with no velocity threshold, so a self-locking screw holds at zero rate,
not at a creep; a joint spring may be laid at a `preload`, the point
springs' convention; and the living hinge's bend under an end moment is
the beam's exact one, not the pivot model's approximation.

The rulings the record cites: 2 (a), the thread's coefficient `mu_eff =
mu / cos(alpha_n)` with an optional `flank_angle`; 3 (a), the normal
force exact within the step (3 (c), the hinge's lagged thrust, the
recorded fallback, was not needed and not built, below); 4 (a), a screw
counts as a hinge for the motor's line; 5, a joint spring laid at
`rest` or at `preload`, refused together; 6 (a), the living hinge's
moment from a weight on a drum; 7 (a), the web's E, b, t and L the
case's constants and its `stiffness` in the scene (no `flexure` block);
8 (a), joint springs in arrays of their own; 9 (a), `min_length` and
`max_length` refused on a joint spring, its travel `max_deflection`;
10 (a), the example's lid a second body. Two of X.0's questions were
answered at X.2: the thread's mean `radius` (half its pitch diameter) on
the screw's `tendons.joints[]` entry, required with a `mu`, and the
screw's `pitch` and `hand` on its body.

### The law (rungs X.3 and X.4)

- **The screw.** A body of kind `screw` is `Joint::Screw`: q its travel
  along its `axis` (m), its turn `2 pi q / pitch` about the same axis
  through its position, positive by the right-hand rule for a `right`
  hand, negative for a `left`. Its generalised mass is `m + I (2 pi /
  p)^2`, I its inertia about the axis (the hinge's form): 199.39 kg on
  the lift case's 2 kg nut, the turn's inertia most of it on a fine
  thread. Its weight and loads act through its column, along the axis
  and as a moment about it.
- **The thread's row.** The slide's friction row on the travel (`jf` =
  1, `kf` = M / h), Coulomb in box form, its bound `mu_eff |N| /
  sin(lambda)` (plus a `drag`, a constant bound in N), lambda =
  `atan(pitch / (2 pi radius))` and phi = `atan(mu_eff)`, with `N = cos
  lambda (m - I / r^2) a - F_z / cos lambda + Q sin lambda tan lambda`
  computed in the step, a the step's own `(v1 - v0) / h` (ruling 3 (a)).
  The bound moves with v1 itself, so its rate column is a new
  `Eval::dnfv` beside `dnf`, skipped where it is zero, so no other row's
  Jacobian moves. From the bound: raising a load W takes `W r tan(lambda
  + phi)`, of which `W p / (2 pi)` lifts it, the raising efficiency
  `tan(lambda) / tan(lambda + phi)`; lowering takes `W r tan(phi -
  lambda)`; the thread self-locks when lambda is at or under phi
  (`mu_eff >= tan(lambda) = p / (2 pi r)`), held a part in a million on
  either side of the edge. Exact in-step N was kept by the decision rule
  written before the run: `screw_lift` at h, h/2 and h/4 took 0
  halvings, no rescue, its torque at `newton_tol`'s level at each h.
- **The Painleve refusal.** A self-locking thread with too little inertia
  about its axis has two ways to slip; it is unique only while `mu_eff
  tan(lambda) |m r^2 - I| < tan(lambda)^2 m r^2 + I`, and a screw outside
  it is refused (65) at the model, naming the inertia to give. Both
  ladder screws are inside it (rho = I / (m r^2) 0.625 against 0.00943 at
  the lift's thread).
- **The motor on a screw** (ruling 4 (a)): its torque turns the screw,
  its force on the travel `k tau` with k = s 2 pi / p, its line's slope on
  the travel `-(stall / w0) k^2`; `motor_torque` reads tau in N m, the
  `drive` series the force on the travel in N.
- **Where a screw cannot go in 1.14.0**, each refused (65) by name: in a
  chain, in a coupling (the reader), in a closed loop (as a spatial
  joint, no angle named), with a `noback` or a `duty_cap` (each reads an
  angle), and with a nut that moves.
- **The joint spring** (rung X.4). A `tendons.springs[]` entry naming a
  body's `joint` acts on that body's coordinate: `M = k (q - q0) + c
  dq/dt`, the rate the step's difference, -M on the coordinate and `k +
  c / h` on `kqq`'s diagonal (the point spring's form, rung E.2), in N m
  on a hinge and N on a slide or a screw. q0 is its `rest`, or `-preload
  / k` (a positive preload pushes toward -q, the point spring's sign; the
  lid held up is laid at -0.24 N m), 0 with neither and on a pure damper.
  Its energy `k (q - q0)^2 / 2` is in `elastic`, its damper's `c dq^2 /
  h` a step in `damp`, and the record closes on backward Euler's own
  loss. On a screw it is axial: it enters the thread's N through F_z (M
  cos lambda in all), held equal to a point spring along the axis. A
  scene without one runs none of it.

### The format (rung X.2)

`bodies[].kind` `screw` with `pitch` (m a turn, > 0) and `hand` (`right`
or `left`), each required on a screw and refused on any other kind; a
screw's `tendons.joints[]` entry with `mu`, `radius` (the thread's mean
radius, required with a `mu`), `drag` and `flank_angle` (a screw's
only); and a `tendons.springs[]` entry naming `joint`, with `stiffness`,
`damping`, `preload` or `rest`, and `max_deflection`, typed in
`Tendons::joint_springs` with its place in the list (ruling 8 (a)), so
every reader of the point springs sees none of them. A scene with a
screw or a joint spring is written as format version 10; every scene
without them is written as 1.13.0 wrote it. Refused by name (exit 65): a
pitch zero, negative, not finite or missing, a hand missing or not
`right` or `left`, a pitch or a hand on another kind, a screw's `mu`
without its `radius`, a `flank_angle` on another kind, a coupling on a
screw; a `joint` naming no body, a fixed one or a free one, a `joint`
beside `body_a`, `point_a`, `body_b`, `point_b`, `rest_length`,
`min_length` or `max_length` (ruling 9 (a)), `preload` and `rest`
together, a stiffness under zero or zero with no damping, a `preload` or
`rest` on a pure damper, a `max_deflection` not over zero, `rest` or
`max_deflection` without `joint`, a name twice among the springs, and a
field the format does not list. Five bounds: `SCREW_PITCH` (1e-5 to 1
m), `FLANK_ANGLE` (0 to 1 rad), `JOINT_STIFFNESS`, `JOINT_DAMPING` and
`JOINT_PRELOAD`, with `rest` and `max_deflection` held to `ANGLE` on a
hinge and `LENGTH` on a slide or a screw; `STABILITY.md` names each and
counts 60 range bounds (55 before). The `scene_json` corpus holds 32
seeds: a lead screw scene (a screw, its thread, a torsion spring, a pure
damper and a spring on the screw's travel), the five cases and 26
refusals, each checked through `involve check` to refuse at its field.

### The ladder cases (rungs X.1, X.3 and X.4)

Each left `RED` in the commit that turned it green (`screw_lift` and
`screw_lock` at X.3, the other three at X.4). `screw_lift` and
`screw_lock` are 1.11.0's `lead_screw_lift` and `lead_screw_selflock`,
renamed and rewritten into 1.14.0's fields:

- `screw_lift`: a motor lifting a 2 kg nut on a 2 mm right-hand thread
  (mu 0.2 on r 4 mm), Static: the lifting torque `F p / (2 pi eta)`
  0.0222961 N m (its error -6.9e-13 against 1.136e-11), the efficiency
  0.280105, the rate of turn 16.62234 rad/s and the lift speed
  5.291056e-3 m/s;
- `screw_lock`: two screws, Static: `Hold` (2 mm, lead angle 4.55 deg
  under the friction angle 11.31 deg) drifts 0, `Slip` (8 mm, 17.66 deg)
  drops -0.2630953 m, backward Euler's own `-a h^2 n (n + 1) / 2` at a =
  0.525928 m/s^2 and n = 2000;
- `torsion_lid`: a lid on a torsion spring (k 0.2 N m/rad, `rest` 1.2
  rad) against its own weight, Static: the root of `k (theta_0 - theta)
  = m g c cos(theta)`, 0.982114 rad (error -1.84e-8 against 3.77e-8);
- `living_hinge`: a flap whose web's stiffness `E b t^3 / (12 L)` is
  0.078125 N m/rad, under a 0.1 kg weight on a 15 mm drum (ruling 6 (a)),
  Static: the stiffness read as M / theta and the deflection 0.188398 rad
  (X.0's 0.188352 corrected at X.1 by the drum's `T^2 / (2 EA)`, the
  winch's moment of a span on its drum);
- `torsion_swing`: the lid's hinge with its axis along gravity, c 0.002,
  laid at a `preload` of -0.24 N m (q0 1.2 rad), Convergence: the decay
  1.3514 /s and the period 0.3835 s, error ratios 1.99859 to 2.03254
  against `ORDER_BAND` 0.2, the measured h-level departures (-1.41e-3,
  3.25e-2) X.0's derived `D h / C` (-1.36e-3, 3.31e-2) to their leading
  term.

Each Static case asserts its transient left at the read is under a tenth
of `newton_tol` (the lift's 1.8e-24 N, the lid's 1.03e-12 N m, the
flap's 1.8e-16 N). The energy walk holds all five: the thread's work is
booked as `slide`, the joint springs' as `damp`. `docs/mechanisms.md`'s
five rows say "runs"; `RED` holds none of them (`snap_fit` stays on it,
waiting for contact between patches). The wrong-`RED`-row guard's kind
rows moved from `screw_lift`, which runs, to `conical_pendulum`. The
ladders target's wall time and halvings did not rise at X.3 (10.72 s and
1493 halvings at X.1, 10.49 s and 1493 at X.3; the four screw runs 0
halvings).

### The outputs, the events and the design check (rung X.5)

`tendon.npz` gains `screw_turn` and `screw_torque` (F x screws: the turn
k q, and the thread's and a `drag`'s friction on the travel over k, the
friction's torque about the axis), named by `meta.screws`, and
`joint_spring_moment` and `joint_spring_q` (F x joint springs: M and the
body's q), named by `meta.joint_springs`, each block after
`slot_reaction` and written only for a run that has one; `meta.springs`
and `spring_force` stay the point springs' (ruling 8 (a)). On
`screw_lift` the motor's torque is the load's `W p / (2 pi)` plus the
friction's, within 1e-9 N m, and the textbook's `W r tan(lambda + phi)`
to 1.3e-12. The event `spring_travel` takes a joint spring past its
`max_deflection` (|q - q0|, NaN beyond), once a spell on its joint's
body with `spring`, `q`, `deflection` and `max_deflection`. The design
check gains the `screw` class (15 classes): a thread that self-locks is
noted with its angles and raising efficiency where a drive turns it
("its raising efficiency tan(lambda) / tan(lambda + phi) is 28.0 %" on
the lift) and WARNed, region `screw NAME: self-locking`, where none
does, its adjustment a motor or a pitch over `2 pi r mu_eff` (5.027 mm
on `screw_lock`'s `Hold`); and the `spring` class judges a joint
spring's travel at rest and at each pose of the stroke by the run's own
rule, a REFUSE in rad on a hinge and mm on a slide or a screw. The five
ladder runs were repacked by `tools/run_examples.sh` (5 of 99 files, each
`tendon.npz` gaining its pair and its meta key, every earlier array
byte-identical).

### The viewer (rungs X.6 and X.7)

`screws=1` on `/api/nodes` (each screw's body, axis and point in its
frame, pitch, hand and thread radius) and `/api/turns` (its turn and
friction torque a frame), and `joint_springs=1` (each joint spring's
body, joint, axis, stiffness, damping, rest (the model's q0), travel and
coil's looks; its moment and q a frame), written into `ui/PROTOCOL.md`,
read as `springs` is (422 naming the parameter), bounded
(`TURNS_VALUES_MAX` 2^20 values, `VIEW_FIELDS_MAX` bytes), each series
held to `tendon.npz` bit for bit (`crates/viewer/tests/screws.rs`), and
fuzzed (17 `api` seeds). The summary's `kind_colours` gains `screw`
(last, `#d0782c`) only in a scene with one; the 150 frozen responses
hold. A screw is drawn as its pitch line, a helix of its pitch about its
axis at its thread's radius with a spoke, placed by its body's pose each
frame (the spoke's turn within 4.4e-8 rad of `screw_turn`), carried by
its body's row, hovered with its turn and friction torque, and read out,
plotted and exported as a linear joint with a turn; a joint spring as a
coil about its joint's axis coloured by its moment, a row in Springs
with show and hide, hovered, selected, its `spring_travel` dot at its
coil. The four arrays are plotted and in the CSV export, number for
number with `tendon.npz`. The peers are the slide (the screw) and the
spring (the joint spring).

### The docs and the example (rung X.8)

`docs/model.md`'s "Bodies and their joints" (the screw's travel and
turn, its generalised mass, on the world), "Friction at a joint" (the
thread: the box row on `mu_eff |N| / sin(lambda)`, the raising and
lowering torques, self-locking, the Painleve refusal), "Drives" (the
motor on a screw) and "Springs" (the joint form, preload or rest, the
living hinge's stiffness), each with its "Proved by"; the scene format
reference regenerated (the screw and the joint spring run, not "refused
by name until the step has" them); `CONTRIBUTING.md`'s two peer rows;
and `docs/examples/16-lead-screw/`: a gearmotor turning a lead screw
that lifts a 1 kg platform (pitch 2 mm, mu 0.2 on r 4 mm) and holds it
with the duty at zero, and a lid on a torsion spring, its `claims.json`
holding the lift's speed (0.00565649 m/s, the lifting torque 0.0111480 N
m against the motor's line), the time to 10 mm from rest (`H / v + 1 /
kappa` = 1.769953 s, backward Euler's lag `h rho / (1 - rho)` exactly `1
/ kappa`), the hold (no drift, the thread's friction torque `W p / (2
pi)` = 0.00312262 N m), the lid's rest angle (0.982114 rad) and its
spring's moment (-0.0435773 N m), each derived from the scene by
`the_lead_screws_lift_hold_and_lid_are_derived_from_its_scene`, and a
variant with an 8 mm lead that no longer holds, falling at 0.00111144
m/s; `building-scenes.md`'s "A lead screw, whole" and its recipe.

### The close (rung X.9)

- The version is 1.14.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved); README's release names are 1.14.0's.
  `ISSUES.md`'s version examples still start from 1.13.0: the file was
  outside the close's paths (a doc no test reads; the next batch's).
- The seven examples are packed by 1.14.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: "total of the runs
  6507897 bytes 53 runs; 99 of 99 files new or moved" (by their version
  stamp), the 17 `RED` cases skipped; a second run printed 0 of 99.
  `examples/README.md`'s rows follow their files (`hinge_lever`'s run
  73.6 KB, `parallelogram`'s 61.5 KB).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version; `scene-format.md`, `limits.md`, `viewer.md` and `protocol.md`
  did not move at the close, each regenerated by the rung that changed
  it), and the docs archive is packed by `tools/pack_docs.sh` (76
  members, `docs/examples/16-lead-screw/` among them).
- `tests/runtimes.csv` has the X rows: the ladders target's wall time
  on each X rung's last commit's tree, 10.2 to 11.0 s from X.1 to X.8
  (1.13.0's tag 10.9 s in the same configuration): the five cases run,
  and the time is still the docs examples' energy walk's.
- The earlier rungs' notes closed here: `docs/model.md`'s "Bodies and
  their joints" names X.3's chained screw test (X.8's note 1), and
  16-lead-screw's README says the lid creeps in just past critical at
  the slower root, not at `c / (2 I_l)` (X.8's note 2, its words; the
  test's rate is left as it is). The notes whose files lay outside the
  close's paths are left open (the reader's words for `max_deflection`
  and a null `hand`, X.2's notes 5 and 6; the slide-on-a-screw friction
  message and the pose test's doc, X.3's notes 4 and 6; the
  `/api/nodes` doc's ordinals and its cap through `App::handle`, X.6's
  notes 2 and 3; the design fixtures under `tests/design/`, X.5's note
  2).

### What moved

No golden byte. `regen-golden --rung X.9 --cause "close" --dry-run` at
fe3f3035, the close's last commit before this section (the version
bump, the examples, the pages and the runtimes in it), against the
golden digests as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of 232
files the digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new fe3f3035e2a0)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any X rung had moved would show here. New:
the scene format's version 10 with the `screw` kind and the joint
spring, the four `tendon.npz` arrays and `meta.screws` and
`meta.joint_springs`, `spring_travel` on a joint spring, the design
check's `screw` class and the `screws` and `joint_springs` parameters;
none moves an earlier byte. The five cases' packed scenes and runs are
examples written by `tools/run_examples.sh`, not goldens.

### Known limits

- **A square or flank-corrected thread only.** The thread is its pitch,
  its mean radius and an effective coefficient `mu / cos(flank_angle)`;
  thread geometry beyond pitch and an effective coefficient is out (no
  collar friction is given to a screw).
- **Linear springs only.** A joint spring's moment is `k (q - q0) + c
  dq/dt`: no nonlinear torsion spring, and no spring with stops (a stop
  beside a spring does that). Its `max_deflection` is judged (the design
  check, `spring_travel`), not enforced. The model takes the `stiffness`
  the scene gives and computes none from a web.
- **No nut body.** A screw turns and travels as one body on the world; a
  nut travelling on a turning screw is a slide body coupled to the
  screw's hinge, 1.12.0's coupling. A screw in a chain, a coupling or a
  closed loop is refused by name.
- **The thread's N leaves out the multipliers**: the stops', the
  couplings' and the loops' and the friction rows' own forces, as the
  slide's normal force does, so a screw clamped against a stop shows no
  torque-tension (the clamp load is the stop's). A joint spring on a
  screw enters N fully, being a force of the step's evaluation.
- **A self-locking screw with too little inertia about its axis is
  refused** (its Painleve case): at the lift's thread, I under about
  3.0e-7 kg m^2 for a 2 kg nut (rho under 0.0094).
- **A screw's momentum row can sit under its own rounding** at
  `newton_tol`: when `M_g |v| / h` is over about 4.5e7 N (one ulp of the
  row over 1e-8 N) the step halves to its floor, failing by halving, not
  by name. The ladder's screws are at about 2e3 N, four orders under.
- **The `motor_stall` monitor reads a screw's rate as a turn rate**: it
  compares |v| (m/s on a screw) with `stall_fraction w0` (rad/s); it
  matters only on a screw whose motor sets `stall_window`, and no case
  does (found at X.3; `crates/monitors/src/motor.rs` reads the coordinate's
  rate unscaled at the close).
- **The design check judges a joint spring on a joint no drive moves at
  its lay alone**, as the point spring's: a lid that falls past its
  travel under gravity is left to the run's `spring_travel`.
- **`screw_torque` is the friction's torque only** (the thread's and a
  drag's), 0 at frame 0 as `coupling_force` and `pin_force` are; the
  motor's is `trajectory.npz`'s `motor_torque`.
- **A joint spring's colour scale in the viewer** is the largest |moment|
  over the frames loaded, so a coil's colour can step as later chunks
  raise it, until the run is all in. Its coil is drawn in its body's
  frame at its joint, and only the hinge's form is exercised end to end
  (the slide's and the screw's by vitest). No test drives an older
  server refusing `screws=1` (the app's fallback), as none does for the
  pins' or couplings'.
- **The `scene_mutate` fuzz corpus has no screw** that steps; the
  `scene_json` corpus (a reader's target, 29 seeds with a screw) and the
  `api` corpus (12) have them.
- **The example claims no stopping point** after its duty drops (the coast under the motor's
  braking line and the thread's friction has no closed form worth the
  page), only the hold and its torque.

## 1.13.0 - the closed loop (tag `involve-v1.13.0`, 2026-12-05)

The batch "the closed loop" (rungs W.0-W.9), a capability entered by its
ladder. In a maker's words: **a linkage: join two parts with a pin, and
the loop closes.** A maker's first mechanism is a linkage: a four-bar, a
crank and slider, a toggle clamp, a scissor lift, a parallelogram keeping
a tray level. Involve's bodies are a tree (a parent each, a loop of
parents refused), so none of these could be written. What closes a loop
is one constraint: a point of one body coincides with a point of
another, or rides on a line of it. With the coupling's equality row in
place (1.12.0), the pin is the same row made geometric: a residual that is
a difference of two world points, its multiplier the pin's reaction.

What did not move: no golden byte (below), and a scene without a pin or
a slot reaches none of the new code: it is read, written and run as
1.12.0 did (`loops_leave_every_scene_before_them_byte_identical` holds
every committed scene's written form), its `tendon.npz` keeps every
byte, and every viewer answer without the new parameter is byte for byte
the old one (the 150 frozen responses hold). No dependency was added or
moved, and no budget moved.

### The derivation first (rung W.0)

Before any code, each of the five loop cases goal-v1.11.0 wrote on `RED`
was given a closed form from its scene's own numbers, checked by an
independent script (kept with the rung's record outside the
repository), under the owner's rulings of the planning session. It
proved that a planar pin's third row (along its axis) is zero at every
pose of a planar loop, so a pin has two rows, not three; derived the
precision a scene is drawn closed to and the singular bound from it
(below); and timed the step's LU to set the loop bound. Borrowed: the
cut joint of the multibody codes (Lagrange multipliers on a spanning
tree; Featherstone's loop joints, MuJoCo's `connect`, Drake's and
Adams' point-coincidence constraints), the stop's two-branch point
Jacobian, and the coupling's equality row and its place in the one
solve. Different: the joint that is cut is the maker's, the pin they
declare, never one the program picks; and the loop is closed by force
alone, each body keeping its one coordinate on its own chain, so the
chain inertia's handling did not change.

### The law (rung W.3)

- **The rows and the reaction.** A pin between `point_a` of `body_a` and
  `point_b` of `body_b` holds `t_j . (x_a - x_b) = 0` for the two unit
  directions `t_1`, `t_2` normal to its `axis` (made at the scene's
  pose, fixed for the run); a slot holds `m . (x_a - x_l) = 0`, one row,
  `m` the unit `axis x line_dir` turning with `body_b`. Each row's
  multiplier is the reaction: the pin's force on `body_a` is `lam_1 t_1 +
  lam_2 t_2`, the slot's `lam m`, and `body_b` takes its negative at the
  same point. The rows are rows of the step beside the stops' and the
  couplings', unknowns of the same solve, linearised at each Newton
  iterate; the loop is closed by force, and a pin does no work (the
  energy walk holds every loop case and the linkage example to that).
- **The two singular measures** (the owner's ruling 2 (a)). `sigma_all`,
  the least singular value of the loop's own rows over every coordinate,
  is checked at the start: a redundant pin (two pins closing one loop in
  one plane) is refused with the pair named, and a change point at rest
  (a parallelogram laid flat) is refused. `sigma_free`, over the
  coordinates no drive gives, is the step's and the design check's: a
  toggle at its dead point drops in `sigma_free` alone (0.454 alpha)
  while its `sigma_all` stays 1. Both are held against the bound
  `sigma_s = sqrt(eps_p / L)` (ruling 3 (a)), `L` the loop's span and
  `eps_p` = 1e-6 m (`scene_bounds.PIN_GAP`, ruling 4 (a) with (i)): a
  scene's coordinates carry six digits, half a unit of the sixth on each
  of a pin's two points; on the toggle the bound is met 0.284 deg short
  of straight against the precision's 0.181 deg.
- **What the step refuses at its start**: a spatial loop (a joint off
  the loop's plane by more than `eps_p / (2 L)`, naming the more-joints
  batch, ruling 7 (a)), a slot whose axis lies along its line, a change
  point at rest, a redundant pin, and a `mu` on a joint a loop moves (its
  bound's normal force does not read the pin's reaction; a `drag` is
  taken; ruling 6 (a)).

### The loop bound

At most `scene_bounds.PINS` = 4 pins and slots together a scene, set
from the LU's cost (W.0): the step's dense LU timed at the golden set's
largest system (85 unknowns, mk2's cycle) plus four unknowns a loop
(a pin's two multipliers and about two coordinates of its bodies); the
largest count whose factor stays within twice the cost at 85 is five
(1.87 times; six cost 2.07), rounded down to a multiple of four: 4. A
scene at the bound costs at most 1.67 times the dearest LU the gate
already pays. A fifth loop is refused by name at the first past the
bound.

### The format (rung W.2)

`tendons.pins[]` (`name`, `body_a`, `point_a`, `body_b`, `point_b`,
`axis`, the axis in `body_a`'s frame) and `tendons.slots[]` (`name`,
`body_a`, `point_a`, `body_b`, `line_point`, `line_dir`, `axis`, the
line and axis in `body_b`'s frame). A scene with one is written as
format version 9; every scene without them is written as 1.12.0 wrote
it. Refused by name (exit 65): a body that is none of the scene's, a
body with no joint coordinate on its chain to the world (the chain
named), both ends on one body, a zero axis or line, a name twice among
the pins and slots, a pin whose points (a slot's point and its line) do
not meet at the scene's pose within `PIN_GAP`, the gap and the world
points named (the scene is drawn closed; the reader never closes it),
more than `PINS` loops, and a field the format does not list.
`STABILITY.md` names each; the `scene_json` corpus holds the five cases
and 16 refusals, and `scene_mutate`'s seeds hold the `fourbar` and a
fixture at `PINS`' bound.

### The ladder cases (rungs W.1 and W.3)

Each left `RED` in the commit that turned it green:

- `fourbar`: a crank-rocker, the rocker's angle against Freudenstein's
  equation (K1 = 3, K2 = 1.2, K3 = 0.8 from its lengths) at each pose of
  an angle table, Static; its `sigma_free` over the turn at least 0.2773,
  81 times the bound;
- `crank_slider`: the slider's place against its closed form through a
  turn, step-free, and the pin's reaction `-m_s x''` at first order in
  the step (ruling 5 (a)), Convergence: error ratios 2.00003 to 2.0010 at
  pi/3 and pi/2 against `ORDER_BAND` 0.2, its step 1/2400 s so the step
  divides the frame;
- `parallelogram`: the coupler's angle constant, its change points kept
  out of the table (`sigma_free` at least 0.2520);
- `scissor_lift`: the height against its actuator's travel and the
  actuator's force through the multipliers (7.5, 9.80196 and 13.3333 N);
- `toggle_clamp`: the force amplification `1 / (2 tan alpha)` at poses
  short of the toggle (28.356, 57.150 and 114.519 N at 10, 5 and 2.5
  deg), with the design check's `singular` finding at the toggle.

`docs/mechanisms.md`'s five rows say "runs"; `RED` holds no loop case.

### The outputs, the events and the design check (rungs W.4 and W.5)

`tendon.npz` gains `pin_force` (F x 3 loops, each pin's and slot's
force on its `body_a` in the world), `pin_reaction` (F x 2 pins, the
components along the pin's two normals) and `slot_reaction` (F x slots),
named by `meta.pins` and `meta.slots` (`{name, normals}`), written only
for a run that has one. The event `loop_singular`, once a spell, at a
step whose loop rows' least singular value is under the bound or whose
solve took the least-norm fallback with a loop row in it, names the
loop's pins with `sigma`, `bound` and `least_norm`; a spell found after
the last output frame is written when the run then fails or stops. The
design check closes each loop at the stroke's poses by Newton over the
coordinates no drive gives: its `pin` class REFUSEs a pin the drives
leave open (an over-constrained table) at the first pose past `eps_p`,
and its `singular` class WARNs at a dead point, naming the loop's
coordinate and the pose (the toggle at straight).

### The viewer (rungs W.6 and W.7)

`pins=1` on `/api/nodes` (each pin's and slot's bodies, points, axis and
line) and `/api/turns` (each one's normals and reaction components a
frame), written into `ui/PROTOCOL.md`, bounded by the springs' cap,
refused by name and fuzzed; the 150 frozen responses hold. A pin is
drawn as a short pin along its axis at the joined point, a slot as its
line on `body_b` with its riding point; hovered and named with its
reaction; listed in the Components column's Pins section with show and
hide; `pin_reaction` and `slot_reaction` plotted and in the CSV export;
a `loop_singular` row selects its pin. The peer is the spring.

### The docs and the example (rung W.8)

`docs/model.md`'s "Closed loops" section with its "Proved by" and
"Parents and chains"' last paragraph (a loop is closed by a pin's force,
each body keeping one parent), the scene format reference regenerated,
`CONTRIBUTING.md`'s peer row, and `docs/examples/15-linkage/`: a
crank-rocker four-bar on a gearmotor with a 5 N load on its rocker, its
`claims.json` holding the rocker's sweep (1.051827 rad, from the two
poses where crank and coupler lie in one line) and the pin's peak
reaction (6.4265 N, the crank 1.4 deg past pointing at the rocker's
pivot), each derived from the scene by
`the_linkages_sweep_and_peak_reaction_are_derived_from_its_scene`, and a
variant with the rocker's pivot moved 1 mm, refused naming the pin.

### The close (rung W.9)

- The version is 1.13.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved); README's release names are 1.13.0's,
  and `ISSUES.md`'s version examples start from it.
- The seven examples are packed by 1.13.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: "total of the runs
  6368968 bytes 48 runs; 89 of 89 files new or moved" (by their version
  stamp), the 21 `RED` cases skipped; a second run printed 0 of 89.
  `examples/README.md`'s rows follow their files (`loaded_wrap`'s run
  16.7 KB, `parallelogram`'s 61.4 KB).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version; `scene-format.md`, `limits.md`, `viewer.md` and `protocol.md`
  did not move at the close, each regenerated by the rung that changed
  it), and the docs archive is packed by `tools/pack_docs.sh` (72
  members, `docs/examples/15-linkage/` among them).
- `tests/runtimes.csv` has the W rows: the ladders target's wall time
  on each W rung's last commit's tree, 10.0 to 10.9 s from W.1 to W.8
  (1.12.0's tag 10.6 s in the same configuration): the five loop cases
  run, and the time is still the docs examples' energy walk's.
- The earlier rungs' notes closed here: the design check's `pin` refusal
  through `check --design` and `run --design` writes the same
  `events.csv` and `summary.md`, held as the coupling's is (W.5's note
  1); the run-failing `loop_singular` test compares the closing call's
  row with a rate of 1000, whose frame on the spell's step is written
  before the step fails, so the frame path is compared too (W.4's note
  4); `STABILITY.md`'s viewer row names `pins=1` and its design row the
  `pin` and `singular` classes (W.6's and W.7's notes); README's
  design-check table gains `twist`, `coupling`, `pin` and `singular`
  (W.5's note 2); `rowParts`' comment says a sentence that fits lays out
  as before (W.7's note 1); and 15-linkage's README paragraph is
  reflowed (W.8's note 5).

### What moved

No golden byte. `regen-golden --rung W.9 --cause "the close"
--dry-run` at 4be22776, the close's last product commit before this
section (the version bump, the examples and the pages in it), against
the golden digests as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of
232 files the digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 4be22776cbe0)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any W rung had moved would show here. New:
the scene format's version 9 with `tendons.pins[]` and
`tendons.slots[]`, the three `tendon.npz` arrays and `meta.pins` and
`meta.slots`, the `loop_singular` event, the design check's `pin` and
`singular` classes and the `pins` parameter; none moves an earlier byte.
The five cases' packed scenes and runs are examples written by
`tools/run_examples.sh`, not goldens.

### Known limits

- **Planar only.** A pin holds its two points in the plane across its
  axis, two rows; every joint on a loop's chains must turn about that
  axis or slide across it (within `eps_p / (2 L)`). A spatial loop (a pin
  of three rows, a spherical joint between chains) is refused by name,
  naming the later batch (more joints).
- **No clearance at the pin.** A pin is exact: no play, rattle or
  contact in its bore, and no friction in it (a `mu` on a joint a loop
  moves is refused; a `drag` is taken). Contact at the pin is the
  contact batch's.
- **A motor-only loop is judged at rest.** The design check poses only
  the scene's drives' tables; a loop that only a motor moves is held at
  its rest pose through the stroke (a note says so), so its dead points
  and its `pin` gaps along the motion are the run's to find
  (`loop_singular`), not the check's. A table handed to its motor is
  held at its last value.
- **The singular class judges poses, not the steps between them**: on
  the toggle the bound is met within 0.284 deg of straight, and at a
  double root `sigma` is resolved to about sqrt(eps) (5.5e-9 left at
  straight).
- **The reaction is first order in the step**, as backward Euler's
  forces are; at a dead centre (x''' = 0) its error is second order, and
  the crank-slider's two-turn test leaves out 15 of 47 reads where `|C|
  h` is under 100 `newton_tol`. A momentum row's Jacobian leaves out the
  loop force's turn with q (`h (dJ/dq)^T lam`), as the stops' columns
  do; Newton still converges in about two iterations a step.
- **A least-norm step is blamed on every loop of the model**, whatever
  made it singular; no committed scene takes one (every loop run's
  summary shows 0 least-norm directions), so the event's
  `least_norm=True` arm is not exercised by a test.
- **No slot scene is committed as a file**: the slot's reader, rows and
  outputs are held by tests that build one (`viewer/tests/pins.rs`'s
  slotted crank-slider, W.4's variant), and the `api` fuzz root has
  none.
- **More than four loops** a scene is refused (the loop bound, above).

## 1.12.0 - the coupling (tag `involve-v1.12.0`, 2026-12-04)

The batch "the coupling" (rungs U.0-U.9), a capability entered by its
ladder. In a maker's words: **two gears, a rack, a worm: say the ratio
and the loss, and the mechanism turns as the teeth would make it.**
Gears are the most printed mechanism there is, and Involve had no way to
say that one joint turns another. A gear pair, a rack and pinion, a worm
drive and a gear train are, to the mechanism, one thing: a ratio between
two joint coordinates, with a loss and a dead band. No teeth need
meeting for the ratio to hold; the teeth decide the ratio's value, the
efficiency and the backlash, and the maker knows all three from the
gears they drew. The step carried inequality rows (a stop's force, a
friction force in box form) and no equality row between coordinates;
the coupling is the smallest such row, and the closed loop's rows (the
batch after) are built on the same mechanism.

What did not move: no golden byte (below), and a scene without a
coupling reaches none of the new code: it is read, written and run as
1.11.0 did (`couplings_leave_every_scene_before_them_byte_identical`
holds every committed scene's written form), its `tendon.npz` keeps
every byte, and every viewer answer without the new parameter is byte
for byte the old one (the 150 frozen responses hold). No dependency was
added or moved, and no budget moved.

### The derivation first (rung U.0)

Before any code, each case was given a closed form from its scene's own
numbers, checked by an independent script (kept with the rung's record
outside the repository), under the owner's rulings of the planning
session: worked after goal-v1.11.0; optional `pitch_radius_a` and
`pitch_radius_b`, the ratio derived from them when `ratio` is left out,
a rack's sign from the pose; the dead band centred at the lay. Borrowed:
the stop's seated row and its catch ("Stops"), the joint friction's box
form with a bound that moves with the unknowns ("Friction at a joint"),
the lossy gear of Modelica's standard library (a Coulomb friction whose
bound is proportional to the torque passed). Different: one row a
coupling, not two stops (two stops at zero backlash hold one rate twice,
a singular step), and one declared efficiency, not a lead angle and a
friction coefficient.

### The law (rungs U.3 and U.4)

- **The row.** A coupling between `body_a` and `body_b` holds `q_b -
  ratio q_a = d`, `d` within `[-backlash / 2, backlash / 2]` centred at
  the scene's pose, through a multiplier `lam`: the torque or force on
  `body_b`, the reaction `-ratio lam` on `body_a`. It is one appended
  unknown a coupling in the step's one solve, beside the stops' and the
  friction's, in the mid form a stop seats by: inside the band the row
  is open (`lam` 0, `d` free), at an edge it seats and holds; at a
  backlash of zero it is the equality `d = 0`. No second solve, no
  change to the LU's layout. Teeth that meet across the band take the
  kinetic energy their closing speed had, as a stop's catch does (the
  energy walk names it, `CATCHES`' `coupling_backlash`).
- **The ratio** is `q_b` per `q_a`, typed, or derived from the pitch
  radii (two hinges: `-(r_a / r_b)` outside at `r_a + r_b`, `+(r_a /
  r_b)` inside at `|r_b - r_a|`; a rack: the pinion's radius, its sign
  from the side the rack lies on). A pose the radii do not fit within
  `mesh_fit` (1e-6 of them) is refused by name.
- **The loss, in `slide`.** An `efficiency` eta is a friction in the mesh
  on `body_a`'s coordinate, in the joint friction's box form, its bound
  `c |ratio lam|`, `c = 1 / eta - 1`: driving from `body_a`, eta of the
  power reaches `body_b`; driven back, `2 - 1 / eta` reaches `body_a`.
  Where `body_a` is given by a drive the loss rides on `body_b`'s
  coordinate, its bound scaled by one over the ratio. The loss's work is
  booked in the energy record's `slide`, with the joints' friction: the
  record is `[f64; 8]` in every run's `tendon.npz` and `summary.md`, and a
  ninth account would have moved 116 of the 232 golden files (U.0's
  count); each coupling's own share is the new `coupling_loss`.
- **Self-locking is a consequence, not a flag**: at eta of one half or
  less `2 - 1 / eta` is not positive, the mesh's stick holds `body_a`
  under any load on `body_b`, and a worm written as `body_a` cannot be
  back-driven.
- **A held train** (rung U.4): a chain of lossy stages held still takes
  the textbook's split, the stage nearest the load holding it (the
  upstream stage's row `f = 0`, as a pivoting solver leaves a redundant
  row out of its basis), not the least-norm split it took on 505 of
  1000 steps before (U.4's probe at 0.5 s).

### The format (rung U.2)

`tendons.couplings[]`: `name`, `body_a`, `body_b`, `ratio` or
`pitch_radius_a` / `pitch_radius_b`, `efficiency` (0 to 1, default 1),
`backlash` (in `body_b`'s units, default 0). A scene with one is written
as format version 8; every scene without the key is written as 1.11.0
wrote it. Refused by name (exit 65): a body with no joint coordinate,
both on one body, joints on different parents (a moving carrier, named
so), both coordinates given by drives, a coupling closing a cycle of
couplings, a ratio of 0, an efficiency outside (0, 1], a negative
backlash, a pitch radius where the pair has none, a name twice; three
range bounds (`RATIO`, `PITCH_RADIUS`, `BACKLASH`). `STABILITY.md` names
each; the `scene_json` corpus holds the seven cases and the refusals,
and since U.9 `scene_mutate`'s seeds hold `coupling_train`.

### The ladder cases (rungs U.1, U.3, U.4)

The four cases goal-v1.11.0 wrote on `RED` were renamed into this
batch's fields and three added (U.1), each red first and leaving `RED`
in the commit that turned it green:

- `coupling_hoist`: a motor through a lossy spur mesh (eta 0.9) to a
  gear racking a load up, the load's rise from the motor's line through
  the ratio and the loss, its Energy tier holding `slide` to the loss
  row's work at every frame;
- `coupling_rack`: a pinion's motor driving a rack, its travel `r
  theta`, its sign from the pose;
- `coupling_worm`: a worm (eta 0.4) lifting a load through its wheel's
  rack, and holding it still once its motor is cut;
- `coupling_backlash`: a driven gear reversing through a dead band of
  0.05 rad, the coast's time across it and the catch at the edge;
- `coupling_arm`: two gears by their pitch radii on a swinging arm (a
  coupling on a chain), their turns invariant to the step;
- `coupling_backdrive`: a hanging load running its pinion backwards
  through a rack of eta 0.7, at `2 - 1 / eta` of its power;
- `coupling_train`: a train of three gears, by a ratio and by pitch
  radii, its speed and its torque through both lossy stages.

`docs/mechanisms.md`'s seven rows say "runs"; `RED` holds no coupling
case.

### The outputs, the events and the design check (rung U.5)

`tendon.npz` gains `coupling_force`, `coupling_d` and `coupling_loss`
(F x couplings), named by `meta.couplings`, written only for a run that
has one. The event `coupling_band`, one per crossing of the dead band,
names the coupling, its edge, `d` and the force. The design check's
`coupling` class REFUSEs a rack whose slide is not across its pinion
and WARNs on a mesh of efficiency at or under one half driven from
`body_b`'s side alone.

### The viewer (rungs U.6 to U.8)

`couplings=1` on `/api/nodes` (each coupling's bodies, joints, ratio,
efficiency, backlash, pitch radii and pitch geometry) and `/api/turns`
(its force, `d` and loss a frame), written into `ui/PROTOCOL.md`,
bounded by the springs' cap, refused by name and fuzzed; the 150 frozen
responses hold. A coupling is drawn as its pitch circles on each body (a
rack as its pitch line), turning with the bodies, hovered and named with
its ratio, torque and band state, listed in the Components column's
Couplings section with show and hide, its three arrays plotted and in
the CSV export. The read-out's hint names it.

### The docs and the example (rung U.8)

`docs/model.md`'s "Couplings" section with its "Proved by", the scene
format reference regenerated, `CONTRIBUTING.md`'s peer row, and
`docs/examples/14-gearbox/`: a motor through a two-stage reduction to a
drum lifting a load, its `claims.json` holding the output torque (m g
r_d), the motor's torque and speed on its line, the load's speed, the
meshes' loss in `slide` and the efficiency, each derived from the scene
by `the_gearboxs_operating_point_is_derived_from_its_scene`; a variant
with a weak motor and a self-locking second stage holding the load, and
one with the drum moved off its mesh, refused naming the coupling.

### The close (rung U.9)

- The version is 1.12.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`, only the
  workspace's own crates moved); README's release names are 1.12.0's.
- The seven examples are packed by 1.12.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: "total of the runs
  5974936 bytes 43 runs; 79 of 79 files new or moved" (by their version
  stamp), the 26 `RED` cases skipped; a second run printed 0 of 79.
  `examples/README.md`'s rows follow their files (`coupling_arm`'s scene
  0.9 KB, `loaded_wrap`'s run 16.6 KB, `spring_preload`'s 17.8 KB).
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version; `scene-format.md`, `limits.md`, `viewer.md` and `protocol.md`
  did not move at the close, each regenerated by the rung that changed
  it), and the docs archive is packed by `tools/pack_docs.sh`.
- `tests/runtimes.csv` has the U rows: the ladders target's wall time
  on each U rung's last commit's tree, 10.1 to 10.7 s from U.1 to U.8
  (1.11.0's tag 10.3 s in the same configuration): the seven coupling
  cases run, and the time is still the docs examples' energy walk's.
- The earlier rungs' notes closed here: `scene_mutate`'s seeds gain
  `coupling_train`, two corpus inputs choosing it (one run, one
  edited), and the target lays each scene's couplings (the owner's
  ruling on U.4's note 6); `loss_rows`' doc says what was measured at eta
  one half (0.4 / 0.5 keeps the textbook's split, 0.5 / 0.5 stays
  least-norm), its test running both pairs and labelling each stage's
  units (U.4's notes 2 and 3); the gearbox's derivation test reads the
  held variant's numbers and the loss's window from `claims.json`, none
  typed (U.8's note 7); the Couplings section and the Components titles
  written into `ui/index.html`, where U.7 had to lay them from the
  script (U.7's note 3).

### What moved

No golden byte. `regen-golden --rung U.9 --cause "the close"
--dry-run` at 571ca076, the close's last product commit (the version
bump, the examples and the pages in it), against the golden digests as
G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of 232 files the digests
file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 571ca076d48d)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The comparison is against the
digests G.3 wrote, so a byte any U rung had moved would show here. New: the scene
format's version 8 and `tendons.couplings[]`, the three `tendon.npz`
arrays and `meta.couplings`, the `coupling_band` event, the design
check's `coupling` class and the `couplings` parameter; none moves an
earlier byte. The seven cases' packed scenes and runs are examples
written by `tools/run_examples.sh`, not goldens.

### Known limits

- **One declared efficiency, no lead angle.** The loss row is the
  textbook's leading order in `mu tan L`: its back share is `2 - 1 /
  eta`, not an independent number (Modelica's LossyGear takes both), and
  it locks at eta of one half exactly where a textbook worm locks at
  `(1 - mu^2) / 2` (0.495 at mu 0.1): a worm stated between the two
  locks here and would just back-drive in the textbook. The gap is
  bounded by `mu^2 / 2` in eta.
- **No moving carrier.** A coupling's two joints must share a parent: a
  planetary train with a moving carrier needs Willis's three-coordinate
  row and is refused by name.
- **No teeth.** The ratio, efficiency and backlash are declared; tooth
  contact, bending and the mesh's stiffness are not modelled. A worm's
  pitch circles, and those of a typed ratio between two hinges, are a
  drawing (the centre distance split by the ratio), and a body on two
  couplings can be drawn with two circles that disagree.
- **A held self-locking train is statically indeterminate** (the
  owner's ruling on U.4's question). Where no stage holds with room to
  spare (the first step from rest, a stage exactly at its bound, both
  stages at eta one half, a motor's rising torque bringing the stage
  nearest the load to its bound) the step takes the least-norm split, at
  most one least-norm direction a step: `coupling_train` takes one a run
  at h, h/2 and h/4, the held pair at 0.5 / 0.5 207 of 5000 steps
  (`a_held_two_stage_coupling_train_is_held_by_the_stage_nearest_the_load`),
  and before U.4's rule a held two-stage lock took 505 of 1000. A stage's
  `coupling_force` there is one admissible split; the totals are
  determinate, and `14-gearbox` claims only those. Two lossy drivers into
  one body (not a chain) are not covered by the rule.
- **`coupling_backlash` takes least-norm directions** where the driven
  gear's drag sticks while the coupling is seated (33, 32 and 2 at h,
  h/2 and h/4), and halves once at its return catch.
- **Outputs.** A halved or split step's `coupling_loss` books its end
  force over the whole step (counted in `summary.md`; no lossy ladder
  case halves); `coupling_loss` sums to `slide` only without joint
  friction; `coupling_band` is judged at output frames; the self-locking
  WARN reads `drives[]` only.
- **The reader's cycle check is cubic on a chain of couplings**: a chain
  of 45,000 couplings was not read in 10 minutes (not a panic; any
  scene that large is far past a printed mechanism).
- **No belt, no closed loop**: a belt or a chain is a later batch's
  closed cord, and a coupling across a closed loop the batch after's.

## 1.11.0 - the mechanisms a maker prints (tag `involve-v1.11.0`, 2026-12-04)

The batch "the mechanisms a maker prints" (rungs Q.0-Q.8), a catalogue,
not a capability. In a maker's words: **the mechanisms you print,
written down as tests, each with the answer it must give; the ones
Involve cannot run yet say what they wait for.** Involve's model is a
tree of bodies on single-axis joints, cords over declared guides,
friction, drives, loads, one-sided stops between a point and a plane,
linear springs, twisted segments and runners: what a cord-driven
mechanism needs, and little of what a printed one is made of (a
four-bar, a gear pair, a lead screw, a snap-fit, a latch, a cam). Before
the model grows nine ways, this batch writes down a maker's first scenes
as ladder cases under `tests/ladders/`, each with a closed form derived
from its scene's own numbers (ground rule 3's first step), and lets the
reader's refusals say which capability each one waits for. The order of
the later batches, and the fields each capability adds, are read from
these cases, not guessed.

What did not move: no solver, reader, output or viewer change (no file
under `crates/*/src` changed in the batch); no golden byte (below); no
dependency added (one lock pin moved at the close, below); no budget.
Every scene written for 1.10.0 reads, writes and runs as it did.

### The catalogue (rung Q.0, and every rung after it)

Q.0 wrote the derivation (outside the repository, as K.0's was): every
mechanism with the maker's words for it, the capability it needs, its
scene in outline, the quantities read and their closed forms, and its
tier, checked by an independent script and by probes on the 1.10.0
binary. The capabilities, in the words the harness's `CAPABILITIES`
holds: none, the coupling, the closed loop, the screw joint, the torsion
spring, contact between patches, a law between two coordinates, joint
reactions, the belt, a joint of more than one axis, a force law.
`docs/mechanisms.md` ("what Involve models") is the catalogue as a
table, 44 rows: the mechanism in a maker's words, its capability, its
case or cases, and its state, runs or waits for the capability named.
`crates/involve/tests/docs_mechanisms.rs` reads the harness's lists and
fails when the page and the lists differ (a case missing, a state or a
capability wrong, a name that is no case), and holds the catalogue at
twenty rows at least (`CATALOGUE_AT_LEAST`, goal-v1.11.0's item 1).

### The live cases and the findings (rung Q.1)

Five new cases run today, green at their tiers and in the energy walk,
and ship packed under `examples/ladders/`:

- `drawer_slide`: a drawer that pops open on a spring, slides with
  friction and stops at its end (Convergence: the arrival time
  0.042939815 s and speed 0.587852022 m/s, first order, the error ratios
  1.991 to 2.043);
- `winch_stall`: a motor winch lifting a load to its stall (Static);
- `counterweight_lid`: a lid on a hinge held open by a counterweight on a
  cord through an eye (Static: it stops in its friction band, [0.961015,
  0.994278] rad, at 0.9683408);
- `pendulum_drag`: **a pendulum slowed by its hinge's friction**
  (Convergence: each half swing's exact energy root, th_1 to th_3 =
  1.5390898306, 1.5079928794, 1.4774659111 rad, with the small-angle
  `4 M_f / (m g l)` a period as its check);
- `gimbal_angles`: **a gimbal's inner body under two angle tables**
  (step-free, `q_z(a) q_x(b)` to 1.1e-14 at h, h/2 and h/4).

The others the model already covers are named, not twinned: a weight on
a ramp (`static_incline`), a block and tackle (`tackle`,
`friction_tackle`), a cord round a post (`capstan_slip`, `post_wrap`,
`loaded_wrap`), a lever on a cord (`hinge_lever`), a plunger onto its
stop (`spring_stop`), a spring dragging a part (`spring_slip`), the
twisted-string actuator and the sleeve (the `twist_*` and `sleeve_*`
cases), the telescoping hoist (`chain_catch` and its handovers).

The findings, none in the solver:

- **The winch's drum winds the cord's rest length** (`docs/model.md`,
  "drum"), so the stall tension is `EA (sqrt(1 + 2 T_s |u| / (r EA)) -
  1)` = 6.2402647739 N, not the rigid cord's `T_s / r` = 6.25 N (0.16 %,
  of order `T / (2 EA)`), and the lift speed `(1 + m g / EA)` times the
  rigid one. The case holds the model's law, met to 1.8e-12 N; the rigid
  value is its limit as EA grows.
- **The counterweighted lid needs its via in front of and above the
  hinge**: Q.0's first geometry rested at a maximum of the potential.
  With one eye the weight's span doubled back as the lid passed under it
  (six `route_fold` events); a second eye clears it, the potential
  unchanged, the run eventless.
- **The chain's reactions wait for an output, not a capability's
  solve**: the two-link arm runs today (exit 0), but no run writes the
  force a hinge carries; its case is on `RED` naming `reaction_force`, and
  the harness holds that its `read` fails naming that array (the owner's
  ruling Q1 (a)).
- **Contact between meshes is not in the catalogue**: contact is between
  declared patches or by a declared law, as cords meet declared guides;
  `docs/mechanisms.md`, "What the catalogue leaves out", says so, and a
  test holds the section.

### The waiting cases (rungs Q.2-Q.7)

Thirty cases wait, each a folder under `tests/ladders/` whose
`scene.json` is written in the fields its capability would add, with a
`Case` whose `derive` is the closed form and whose `read` names what it
will read once the run exists, and a row on the harness's `RED` list of
three columns: the case, the capability, and the field or kind the
refusal must name (the owner's ruling Q3 (a)). `every_ladder_case_holds`
runs each and holds that the reader refuses it with a message whose
named path ends in that field (or, for a kind, whose found value is it),
and that no live case is on the list; `a_wrong_red_row_fails_by_name`
holds that a wrong row fails. `files.rs`'s example-parity pair,
`fixtures.rs`'s walks, the energy walk and `tools/run_examples.sh` and
`tools/pack_examples.sh` skip them: a waiting case has no run to ship.

| Capability | Cases | The reader refuses |
|---|---|---|
| the coupling | `gear_hoist`, `rack_pinion`, `worm_hold`, `backlash_reversal` | `tendons.couplings` |
| the closed loop | `fourbar`, `crank_slider`, `parallelogram`, `scissor_lift`, `toggle_clamp` | `tendons.pins` |
| the screw joint | `lead_screw_lift`, `lead_screw_selflock` | the kind `screw` |
| the torsion spring | `torsion_lid`, `living_hinge` | `.joint` |
| contact between patches | `lever_block`, `pin_slot`, `latch_hook`, `detent`, `snap_fit` (with the torsion spring) | `scenario.contacts` |
| a law between two coordinates | `cam_lift`, `cam_liftoff`, `ratchet_hold`, `ratchet_clicks` | `tendons.laws` |
| the belt | `belt_ratio`, `belt_slip` | `.closed` |
| joint reactions | `chain_reactions`, `pin_friction` | the output `reaction_force`; `.pin` |
| a joint of more than one axis | `conical_pendulum`, `free_drop` | the kinds `ball`, `free` |
| a force law | `magnet_latch`, `damper_terminal` | `tendons.forces` |

A case leaves `RED` in the commit that turns it green
(`CONTRIBUTING.md`, "Adding a capability", has the paragraph on `RED`
cases that outlive a release; K.1's `REFUSED` list is gone).

### The proposed fields, and where they sit

A proposal, not a format: the batch that turns a case green may rename a
field, and the case moves with it. Each is written whole at the head of
its section of `crates/involve/tests/ladders.rs` and in a comment on each
case, following the later plans' rulings of 2026-11-30:

- the coupling: `tendons.couplings[]`, `{body_a, body_b, ratio,
  efficiency, backlash}` with optional `pitch_radius_a`/`pitch_radius_b`;
- the closed loop: `tendons.pins[]` (`body_a`, `point_a`, `body_b`,
  `point_b`) and `tendons.slots[]` (with an `axis`);
- the screw joint: a body of kind `screw`, its thread on its
  `tendons.joints[]` entry (`lead`, `pitch_diameter`, `mu`);
- the torsion spring: a `tendons.springs[]` entry naming a `joint`
  (`stiffness`, `rest_angle`, `damping`), a living hinge's `flexure`
  (`modulus`, `width`, `thickness`, `length`) in place of `stiffness`;
- contact between patches: `scenario.contacts[]` beside the stops,
  `{body_a, guide_a, body_b, guide_b, mu}`, a cylinder against a face;
- a law between two coordinates: `tendons.laws[]`, `{name, driver,
  follower, table}` with `kind: "ratchet"` and `teeth`;
- the belt: `tendons.cables[].closed`, the route closing on itself over
  `wrap`s (a wrap's `teeth` for a toothed belt);
- joint reactions: the output `reaction_force`, and a `pin` object on
  `tendons.joints[]` for a pin's friction;
- a joint of more than one axis: body kinds `ball`, `cylindrical`,
  `universal` and `free`;
- a force law: `tendons.forces[]` of kind `magnet`, `damper` or `bumper`,
  a force between two points (`loads[]` keeps unknown fields silently,
  so it is not used: the owner's ruling Q2 (a)).

### The close (rung Q.8)

- The version is 1.11.0 in the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock` (`cargo update --workspace --offline`); README's
  release names are 1.11.0's.
- `Cargo.lock`'s `pin-project-lite` moved from 0.2.17, yanked on
  crates.io after the bump, to 0.2.19 (`cargo update -p
  pin-project-lite`), so `cargo audit` is clean again. It sits under
  wgpu's wasm side only and is in no release target's default graph, so
  no binary byte depended on it; `regen-golden --dry-run` at that commit
  (b82a08a1) printed 0 of 232 again, and a run of
  `tools/run_examples.sh` moved 0 of 65.
- The seven examples are packed by 1.11.0 and `tools/run_examples.sh`
  rewrote every run and ladder scene after the bump: 65 of 65 files moved
  by their version stamp, 36 runs of 5684813 B, the 30 `RED` cases
  skipped; a second run moved 0 of 65. `examples/README.md`'s
  `loaded_wrap` run is 16.7 KB.
- `docs/cli.md` is regenerated by `tools/gen_format_docs.sh` (its
  version; `scene-format.md`, `limits.md`, `viewer.md` and `protocol.md`
  did not move), and the docs archive is packed by `tools/pack_docs.sh`.
- `tests/runtimes.csv` has the Q rows: the ladders target's wall time
  on each Q rung's last commit's tree, 10.1 to 10.5 s from Q.1 to Q.8
  (1.10.0's tag 10.2 s in the same configuration): thirty-five new
  cases, and the time is still the docs examples' energy walk's.
- The earlier rungs' notes closed here: `free_drop`'s derive no longer
  asserts a frame a step (its peak's miss at the frames' spacing is in
  its tolerance, so its Convergence tier can run once it leaves `RED`);
  `CATALOGUE_AT_LEAST`'s place in `docs_mechanisms.rs`; and
  `docs/README.md`'s mechanisms row names the catalogue's kinds.

### What moved

No golden byte. `regen-golden --rung Q.8 --cause "close" --dry-run` at
6d417bc7, the version bump, against the golden digests as G.3 left them
(binary_commit 5c2a8c3bf4a0, 232 of 232 files the digests file's),
printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 6d417bc759e2)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) No Q rung moved one of the 232.
New: the five live cases' packed scenes and runs, written by
`tools/run_examples.sh`, which are examples, not goldens.

### Known limits

- **A waiting case's numbers are a proposal's.** Its tolerances are the
  static tier's `newton_tol` plus a sampling term; none bounds the
  compliance of the capability's own constraint, which the batch that
  runs it derives (the backlash's coast, 6.25e-5 rad, is under one step
  of travel; `cam_liftoff`'s speed is its 9-row table's Hermite, 58.7102
  rad/s, not the harmonic profile's 59.0805).
- **A refusal names the first unknown key in file order**: a spring
  whose keys are reordered is refused at `.flexure` or `.rest_angle`, not
  `.joint`; `every_ladder_case_holds` then fails loudly, by name.
- **The snap-fit waits for two capabilities**; with its contacts taken
  out it is refused at the torsion spring's `.flexure`
  (`a_case_waiting_for_two_is_refused_for_the_second_without_the_first`).
- **`RED` is one row a line** (`#[rustfmt::skip]`): the tools scripts
  read it with `sed`.

## 1.10.0 - the runner (tag `involve-v1.10.0`, 2026-12-01)

The batch "the runner" (rungs K.0-K.10), a capability entered by its
ladder. In a maker's words: **a sleeve or a band on a part is in the
run, pressing on it, held by friction, bunching where friction holds
it.** 1.9.0 gave a sleeve as one twisted segment between two ends: its
pull, its torque, its slack window, and a drawing that gathered the
slack at the ring by convention. That is a sleeve whose fabric is free
of the core it lies on. A real sheath lies on the blade strings and the
stack, and the core decides three things one segment cannot: where the
fabric bunches (slack pushed along the core and held by friction against
it piles where friction wins), the pressure on the core and the friction
it adds to what runs inside (a fibre under tension T wound at helix angle
a on a radius r presses by `T sin^2(a) / r` a unit length), and a twist
that varies along the sleeve. On a declared surface all three reduce to
laws the solver had: the pressure as tension times curvature, and
Coulomb friction with that pressure as its normal force. What was
missing is a node not fixed to a point of its body: **the runner, a
cord's inner node that slides along a `cylinder` guide of its body with
Coulomb friction against it.** With it a sleeve is a route of twisted
segments over runners, and the bunch is where the solve puts it.

What did not move: no golden byte (below), and a scene without a runner
or a `bears_on` reaches none of the new code: it is read, written and
run as 1.9.0 did (`runners_leave_every_scene_before_them_byte_identical`
and the twists' twin hold every committed scene's written form), its
`tendon.npz` keeps every byte, and every viewer answer without the new
parameter is byte for byte the old one (the 150 frozen responses hold:
`every_v_response` with the reference set, `ok`, at K.7's verifier). A
via with no bearing keeps its row's expressions branch for branch. No
dependency was added or moved, and no budget moved.

### The derivation first (rung K.0)

Before any code, each case was given a closed form and checked against
an independent quasi-static run of the runners' rows (a pure-Python
script, kept with the rung's record outside the repository), under the
owner's rulings: of 2026-11-30, the runner's angle held by Coulomb
friction about the axis in box form; of 2026-12-01, option (d), **the
runner is a material point of the sleeve**: the fabric does not run
through it, so it has no `s` and no capstan row; its unknowns are its
place `z` along the guide and its turn `psi` about it, each held by a
Coulomb row in box form bounded by its normal force. The question of
two frictions on one contact (ruling 3 of 2026-11-25) fell away with the
capstan row. Borrowed: the slide's Coulomb row with its bound's
derivative (E.1's lesson: a bound that moves with the unknowns is in the
Jacobian), the via's hold rule, the energy book's `node`; the band
brake's exponential along a fibre (belt friction) for the held sleeve;
the contact solvers' friction box (two 1-D rows each bounded by mu N, as
ODE and Bullet have it) against the exact cone (Stewart-Trinkle,
Anitescu). Different: no capstan row, a normal force that is the
segments' pressure sum, and a massless node whose rows are statics.

### The model (rungs K.3 and K.4)

- **A runner** is a node of type `runner` with a `body`, the `guide` it
  slides along (a `cylinder` of that body), its `point` as laid
  (projected onto the guide's axis gives its `z`) and the `turns` of the
  segment it starts. It stands between two twisted segments, or between
  a twisted segment and an `end`. A sleeve is one cord: the ring's `end`,
  runners, the far `end`, every segment twisted. A segment's twist is its
  laid turns plus the turn of the node that starts it less the turn of
  the node that ends it, a runner's turn being its `psi`.
- **Its normal force** is the pressure of the half segment either side:
  `N_k = T_k r theta_k^2 / (2 P_k) + T_k+1 r theta_k+1^2 / (2 P_k+1)`,
  each segment's `T r theta^2 / P`, which is `T sin^2(a) / r` over its
  length and equals `T dP/dr` (derived by curvature and by virtual work,
  held by central difference to 1e-7).
- **Its friction.** Along the axis it holds while the segments' net pull
  (each `T S / P`) is at most `mu N_k`, and slides at that bound
  otherwise; about the axis the same with the torque over the radius. mu
  is the friction table's for the cord's material and the guide's body's.
  The rows are the slide row's semi-smooth box with the friction force
  eliminated; the bound enters Newton's Jacobian with its derivative
  (`the_runners_jacobian_blocks_are_their_rows_central_difference`, worst
  column 6.17e-8 of its row's scale against 1e-6). Where both neighbours
  carry nothing the runner holds by the via's hold rule (`NODE_DRAG`).
- **Its track's ends.** At the guide's `z0` or `z1` the runner stops and
  the end carries the rest (held there to the double, its pull 5.038 N
  against `mu N` 3.974 N; the `z0` branch too, at K.9).
- **The sum against the integral.** Held in a chain at its bound, each
  runner passes on `(1 - y) / (1 + y)` of the tension, `y = mu theta /
  (2 max(cos a, sin a))`. As the runners grow many, the log of the ratio
  over the sleeve tends to the capstan's exponent over `max(cos a, sin
  a)`; the error is `E / M` at first order, `-E^3 / (12 M^2)` at second:
  the solver's error times M^2 reads -19.62, -16.13 and -16.12 at M = 4,
  8 and 16 against -16.94, its ratios per doubling 4.866 and 4.002
  against the closed form's 4.861 and 3.986.
- **The pressure on what runs inside** (K.4). A twisted segment or a
  runner may name, in `bears_on`, a `via` or a `wrap` of another cord on
  the same body; that node's holding bound gains `mu N` of the summed
  bearers: it holds while `T_high <= e^(mu theta) T_low + mu N`, mu its
  own pair's. Its row's Jacobian gains `mu dN` over every column N reads,
  the first coupling between two cords' node rows, held by central
  difference within 1e-6 of the row's scale. The added term on the
  strings' via is 0.6380501072357028 N against the derived 0.6380501072357031.
- **The energy.** A runner's slips are booked as the energy record's
  `node` at its two rows' work, `(mu N_k + drag) |dz|` along the axis and
  the same on the arc `r |dpsi|` (K.9, the owner's ruling (a)); a runner
  that starts its step out of its box (a smooth sleeve let go at a lay
  that is not its balance) jumps to balance, and that step books the
  elastic energy the jump releases (K.3's booking, kept for that case
  alone). Accounting only: no step's arithmetic changed. With K.3's
  booking everywhere the sheath example's energy walk stood at 3.5 of
  its bound; with the rows' work it stands at 0.046.
  `a_runners_slips_are_booked_at_their_rows_work_its_angles_too` holds
  each step's `node` to the rows' work within 8 eps. The added friction
  of a `bears_on` is in the via's `node` already: on `sleeve_strings`,
  `∫ mu N |ds|` 0.2108148108 J against what slips past the capstan
  0.2108148107 J.
- **No stall.** The twist feed's stick-slip halves no step and needs no
  rescue (K.5): Newton did not stall on it, so no G.2 trace was written
  and the solver's acceptance is untouched.

### The format (rung K.2)

`tendons.cables[].nodes[]` gains the type `runner` and its `guide`, and
a twist and a runner gain `bears_on: [{cable, node}]`. Each misuse is
refused (65) by name: a guide missing, not a cylinder or on another
body; a runner first or last on its route, beside a via, or without a
twisted side; a `bears_on` naming a cord that is not there, a node past
its route or a node on another body; and in the model (K.3), a sleeve's
runners on more than one guide, a sleeve segment without a twist, an
end's twist cylinder that is not the guide's, a hinge off the axis, a
runner laid off its track. A scene with a runner or a `bears_on` is
written as the format's version 7 (`RUNNER_SCENE_VERSION`); every other
scene as before. The guide's axis, point, radius, `z0` and `z1` became
solver inputs; nothing else about guides changed. `docs/scene-format.md`
regenerated (its node `type` row is now built from the reader's own list
of types), the `scene_json` corpus seeded with 23 inputs, and
`STABILITY.md`'s scene reader row names the refusals.

### The ladder cases (rungs K.1, K.3 to K.5)

Committed red (K.1: 1.9.0's reader refused each by its new field's name,
exit 65), then green with the model, no tolerance loosened; each derives
its answer in closed form from its scene's numbers and holds it moved
(rotated and translated):

| case | tier | what it holds | derived | read |
|---|---|---|---|---|
| `sleeve_friction` (K.3) | Static | 4 twisted segments over 3 runners on a fixed cylinder (r 0.01 m, mu 0.3), the tip drawn: every runner at its bound, the tension falling runner by runner by the chain's ratio | runners at 0.10000637949, 0.20004809047, 0.30031879679 m; tensions 0.021407916, 0.13997933, 0.90881409, 5.6570429 N; N 0.32384280, 2.1016642, 13.048115 N; the tip's force 4.6596249327 N | within 4.5e-13 m, 1.6e-9 N, 3.0e-9 N, 1.1e-10 N |
| `sleeve_bunch` (K.3, K.5) | Convergence, step-free | three sleeves: rough (mu 0.3, laid 9, 9, 8, 7 rad) with its tip drawn back; fed, the same lay, its ring turned back 3 rad; smooth (mu 0): which runner locks first, where and by how much the slack piles, the even spread at mu 0 | rough: runners 1, 2 locked from frame 0, runner 3 slips at frame 36 and locks at the onset (d_on 11.184 mm, frame 56) at 0.296 m, the slack 21.405665 mm; fed: slip at frame 70, lock at 121 (theta_on 1.8050609 rad), the slack 4.8258044 mm; smooth: one tension 0.10452777 N, one helix angle (sin 0.64221986) | the same frames; places within 1.6e-10 m, slack within 8.3e-17 m; smooth within 2.1e-10 m, 1.6e-9 N |
| `sleeve_strings` (K.4) | Static | a cord through a via inside the sleeve's core (S 0.168 m, r 0.0137 m, `EA` 500 N, mu 0.3): the weight slips before the sleeve tightens and holds after | the threshold N* 4.1528849 N at the ring's turn 2.3688187 rad; the slipping speed 7.5945857e-2 m/s; the slide over the hold 0 | 2.3730 rad (4.2e-3 against a frame's 8.4e-3), 7.5945856e-2, 0 |

On a rough core the runners at the fixed end lock first and the slack
piles beside the driven end; with mu zero it spreads evenly. The bunch is
a rate-independent friction element driven monotonically and its runners
are massless, so backward Euler meets each answer at any step: its
errors at h, h/2 and h/4 have no first-order part, and by the owner's
ruling (2026-12-01, option (a)) the tier holds the three to agree within
each quantity's tolerance (37 rows, the widest spread 4.75e-11 N against
1.2e-7), its errors and ratios printed. `every_ladder_case_holds` reads
750 rows, all within. The energy walk is `yes` on all three (the
sleeves' drive tables named in `CORNERS`), the ladders' worst share now
`sleeve_strings`' 0.359. `each_runners_slip_is_booked_as_its_friction_s_work`
holds a locked sleeve's `node` to `∫ mu N |dz|` within 5 % (0.41 % and
0.66 % measured, falling with h).

### The outputs, the events and the design check (rung K.6)

- `tendon.npz` gains `runner_z` (m), `runner_friction` (N) and
  `runner_normal` (N), named by `meta.runners` (`cord:k:body:guide`),
  written only for a run with a runner; `twist_angle` and `twist_length`
  have a column for each of a sleeve's segments (`cable:j`).
- **`runner_end`**, one event a spell, when a runner reaches its track's
  end (within `newton_tol` times the row's own scale), naming the end,
  the place, the friction and the normal force. **`twist_slack`** names
  the segment of a sleeve it is on; 1.9.0's single segment's event is
  byte for byte the old one. `docs/outputs.md` lists them.
- **The design check's `twist` class** judges each segment's stretch
  against its own `max_stretch`, and notes the sleeve's pressure profile
  (each runner's `N_k`, each end's half segment) at rest and at every
  judged pose, and the friction `mu N` it adds to each `bears_on` node.

### The viewer (rungs K.7 and K.8)

- **The protocol grows** (K.7): a runner answers `type: "runner"` on
  `/api/nodes` with its `guide` and its laid `z`; `twists` lists every
  segment of a sleeve; `bears_on` appears only for a scene that names
  one; `runners=1` on `/api/turns` adds each runner's place, normal force
  and friction, bounded by the turns' values cap and `VIEW_FIELDS_MAX`,
  refused by name, fuzzed (`api`), written into `ui/PROTOCOL.md`. A
  sleeve run's `/api/turns` had answered 422 (its runners named `end`);
  the test found it and it was fixed. Every answer without the new
  parameter is byte for byte the old one.
- **Drawn from the solve** (K.8): the tube in sections at the runners'
  places, each segment's fibres at its own twist, its slack as folds in
  its own span (about one radius a fold, their height solved for the
  slack), so the bunch appears where the runners put it; **1.9.0's
  convention of gathering the folds at the ring is removed** from the
  code and from `docs/viewer.md`. Each runner is a collar, hovered and
  named with its place, normal force and friction; `runner_end` on the
  event strip and marked at the runner; the runner's columns plotted and
  in the CSV; a sleeve's segments named one by one; every surface the
  peer rule lists holds for a route of several segments.

### The docs and the example (rung K.9)

- `docs/model.md`'s section **Runners** with its Proved by (the three
  cases, the energy walks, the unit tests, the example), and the twisted
  segment's section its pressure and what it bears on.
- **`docs/examples/13-sheath-core/`**, the sheath of `12-sheath` on its
  core: 32 twisted segments over 31 runners on a stack's cylinder guide,
  the strings through a via at z = 0.1 m that runner 19 bears on, fabric
  and strings at mu 0.3. Its `claims.json`: **it bunches at the ring**,
  the bunch's middle at 2.625 mm (within 2 mm), **15.02 mm deep**; the
  pressure at rest 4.69497 N at runner 19, so **the friction added to
  the strings' via** 1.40849 N (the design check's note gives 1.4085
  N), 0.0004 N once the sleeve unloads, and the strings slip 36.77 mm.
- **The runner count and why.** A runner is a material point of the
  fabric: between two the model knows only a segment's length, twist and
  tension, so the count is a resolution, chosen as a mesh's is: halve
  the spacing and keep the coarsest count whose answer the next
  refinement leaves within the claim's tolerance. The answer is the
  bunch's place, the tolerance 2 mm (fixed before the runs). M = 4 and
  8 lock (every segment carries more than `2 / mu` = 6.67 rad); from M
  = 16 the runners turn; M = 32's centroid differs from M = 64's by 0.9
  mm (M = 16's from 32's by 2.6), so the example uses M = 32 (4.4 s
  in release; M = 64 takes 39 s). The README's table has every count.
  The runs that measured it were the record's generated scenes, which
  differ from `13-sheath-core/scene.json` in ways that do not move the
  result (its M = 32 run agrees with the claims to their digits):
  `mesh_deflection` 1e-6 against 2e-6, no `design_check` against true,
  `involve_scene` 6 against 7, the core named `Core` against `Stack`,
  and the ring's twist `point` given as the origin against defaulted.
- `docs/building-scenes.md`'s recipe "A sleeve on its core, whole";
  `CONTRIBUTING.md`'s peer table with the runner's row (peer: the via)
  and the several-segment route's (peer: the cable's segment).

### The close (rung K.10)

- The version is 1.10.0 (the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock`, by `cargo update --workspace --offline`). README's
  release names are 1.10.0's.
- The seven examples were packed again, and `tools/run_examples.sh`
  wrote every run and ladder scene after the bump. It printed "total of
  the runs 5213164 bytes 31 runs; 55 of 55 files new or moved" (by their
  version stamp); a second run printed 0 of 55.
- `docs/cli.md` was regenerated by `tools/gen_format_docs.sh` (its
  version; `scene-format.md`, `limits.md`, `viewer.md` and `protocol.md`
  did not move), and the docs archive is packed by `tools/pack_docs.sh`.
- `tests/runtimes.csv` has the K rows: the ladders target's wall time
  on each K rung's last commit's tree, 4.8 to 5.3 s from K.1 to K.8
  (1.9.0's tag 4.9 s in the same configuration) and 10.2 s from K.9, the
  docs examples' energy walk, which the target holds, taking in
  13-sheath-core (12 runs in 1.0 s before it, 13 in 8.4 s with it).
- K.9's verifier's note on the example: its README says the strings'
  slide is not resolved by the runner count, the claim's being M = 32's.
  K.6's note (the track's `z0` untested) was closed at K.9.

### What moved

No golden byte. `regen-golden --rung K.10 --cause "version 1.10.0"
--dry-run` at e071be97, the version bump, against the golden digests as
G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of 232 files the digests
file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new e071be9728b2)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) No K rung moved one of the 232.
New: the scene format's version 7, the node type `runner` and
`bears_on`, the three `tendon.npz` arrays and `meta.runners`, the
`runner_end` event, the design check's pressure notes and the `runners`
parameter; none moves an earlier byte. The packed ladder runs that
moved inside the batch (the three sleeve cases' as they entered and as
their columns and booking grew) are examples written by
`tools/run_examples.sh`, not goldens.

### Known limits

- **Cylinder only.** A runner's guide is a `cylinder`; a cone, a drum's
  helix or a face is refused by name. The runner is written so a second
  kind is a second track.
- **Axial friction only.** A runner's friction acts along the guide's
  axis and about it, each its own row; the fabric never slides along its
  own fibre over the core (a runner is a material point: no `s`, no
  capstan row), and a `bears_on` adds to the holding bound of a via or a
  wrap along its own cord only.
- **The double friction of the box (the draft's question 2, ruled as
  option (c) under (d)).** The two rows are each bounded by `mu N_k`, a
  box, not the cone: together they can hold up to sqrt(2) `mu N_k`
  where a cone holds `mu N_k`. The box binds the larger of the two slips
  where the exact sleeve slips along the fibre, so a held sleeve's law
  is the capstan's exponent over `max(cos a, sin a)`: 1.016197 times it
  on the sheath's lay, 1.220656 on K.0's held-sleeve lay. The cone is a
  later release's.
- **Coarse runners on a steep lay lock.** At `y >= 1` every runner holds
  even with one side unloaded (the sheath at M = 4 has y = 2.54); the
  bunch's rule covers lays whose segments carry at least `2 / mu` rad
  beside slack, and outside it the end state depends on the path.
- **The bunch's depth is resolved while it sits inside the ring's
  segment** (15.4 mm at M = 16, 15.0 at M = 32); at M = 64 that segment
  untwists through zero and the depth read is one segment's capacity,
  7.0 mm. The strings' slide is not resolved by the count (34.1, 36.8
  and 51.6 mm at M = 16, 32 and 64); the claim's is M = 32's.
- **The design check does not move a runner**: at every judged pose the
  runners stand at their lay; the run's `runner_normal` is the solved
  profile.
- **Resolution.** The bunch's window runner rests up to `newton_tol /
  k_w` (1.0e-10 m) off its derived place until a later solve polishes
  it; `runner_end` reads the place to `newton_tol` times the row's scale
  (2.44e-12 m on `sleeve_friction`); a smooth sleeve's slack creeps by
  the node drag after its last taut frame and can raise a second
  `twist_slack` spell at the solve's resolution (6.84e-12 m); the bunch
  halves one step at 0.433 s (the smooth sleeve, both tips stopped).
- **The energy's release case** is booked per sleeve: a step where any
  runner of a cord starts out of its box books the elastic release for
  the whole sleeve (on the ladders and the docs examples only at
  `sleeve_bunch`'s smooth lay, once at h and once at h/2).
- **The viewer**: a slack below rounding still draws folds of near-zero
  height; a runner's angle is chained from the twists, not read; a frame
  missing any of a cord's series values draws none of that cord's tubes;
  the hover gives the friction's share `|F| / N`, not mu.
- **Not in this release**: fabric off its surface, folds as geometry,
  self-contact, the hoop stretch round the tip and the ring, and a
  runner on a cord without a twisted segment. Two sentences written
  before K.3 still stand in the scene format reference and in
  `STABILITY.md`, saying the tendon mode refuses a runner and a
  `bears_on`; it has not since K.3 and K.4 (their sources are a later
  change's).

## 1.9.0 - the twisted segment (tag `involve-v1.9.0`, 2026-12-01)

The batch "the twisted segment" (rungs J.1-J.9), a capability entered by
its ladder. In a maker's words: **a fabric sleeve or a twisted string
can be in a run, pulling as its stretch says and going slack where its
path is shorter than its length.** Before it a sleeve twisted round a
stack (a blade's stretch-fabric sheath, bonded to a ring the drum turns,
its closed end over the tip) could only be modelled as two constants, a
load on the tip and a drag on the ring's hinge, each right at one end of
the stroke and wrong between: the real pull follows the fabric's
stretch, the real torque falls to zero as the twist comes out, and the
fabric goes slack where its path is shorter than its relaxed length. A
fibre twisted n turns at radius r over an axial reach S runs a helix of
length `P = sqrt(S^2 + (2 pi r n)^2)`, the twisted string actuator's
kinematics (a motor twisting a string pair to contract it), so the
capability is general, not the sheath's: **a segment of a cord whose
length is the helix between its two nodes, twisted by the relative
rotation of their bodies about an axis.** Everything else (its `EA`, its
lay, the taut-or-slack law, damping, `cable_overload`, the tension
column, the cable's row in the viewer) is the cord's.

What did not move: no golden byte (below), and a scene without a twist
reaches none of the new code: it is read, written and run as 1.8.0 did
(J.1 held the written forms of 93 scenes to one digest, 15198cfb...,
before and after), its `tendon.npz` keeps every byte, and every viewer
answer without the new parameter is byte for byte the old one (the 150
frozen responses hold). No dependency was added or moved, and no budget
moved.

### The model (rung J.3)

- **A twisted segment** is a cord's segment between two `end` nodes,
  declared on the first: `twist` with `radius` r, `turns` n0 (the whole
  turns laid at the scene's pose, fractional allowed), `axis` (a unit
  vector in the node's body's frame) and `point` on it (the body's
  origin when left out). Axis, point and radius are a cylinder guide's
  names, meanings and bounds: the surface the fibre lies on, which the
  arithmetic (`crates/geom/src/twist.rs`, `Cylinder`) takes as a
  parameter. The node's own `point` stays where the fibre is tied.
- **Its angle** is `2 pi n0` plus the first node's body's rotation about
  the axis since the lay, less the second's; **its length** `P =
  sqrt(S^2 + (r theta)^2)`, S the reach between the tie points along the
  axis. **Its tension** is the cord's law on P against the rest length,
  laid as every segment is (at rest, at a `pretension` or with `slack`).
  **Its pull** is the tension times the length's derivative: `T S / P`
  along the axis on the far body, a torque `T r^2 theta / P` on the
  turning one. Both enter Newton's Jacobian analytically, held node by
  node by a central difference at an untwisted, a mid and a many-turn
  pose (`a_twisted_segments_dp_dq_holds_node_by_node_untwisted_mid_and_many_turns_moved`,
  4.3e-10 against `FD_TOL` 1e-5). The geometric term is left out of the
  Jacobian as the cords' and the springs' are: measured with and without
  it, it moved the four cases' Newton iterations by -0.33 % at h and
  removed no halving (J.3's rule asked 5 %).
- **The parallel-axis rule.** A hinge on either node's chain about
  another axis is refused (65) naming the body and the angle off
  (`TWIST_PARALLEL` = 1e-6 rad, a scene's seven digits: a sweep of
  rotations written so is at worst 2.78e-7 rad off).
- **Its line** is the fibre's helix, `TWIST_PER_TURN` = 24 pieces a
  turn: the route check judges the helix, not the chord (a chord through
  a rod the helix winds round raises no `route_through_body`).
- Its stored energy is the cord's; the energy walk holds on all four
  cases.

### The format (rung J.1)

`tendons.cables[].nodes[].twist` is refused by name on a `via`, a
`wrap`, a drum, the route's last end and a route not of two ends; its
radius past `GUIDE` or not above zero, a zero axis, `turns` past
`TWIST_TURNS` and `max_stretch` outside `STRETCH` (> 1, <= 10) each by
its bound's name. A scene with one is written as the format's version 6
(`TWIST_SCENE_VERSION`, one past the colours' 5); every other scene as
before. `docs/scene-format.md` and `docs/limits.md` regenerated, the
`scene_json` corpus seeded with the twisted scene and seven refusals, and
`STABILITY.md`'s scene reader row names them.

### The ladder cases (rungs J.2 and J.3)

Committed red (J.2: the model refused the twist by name, exit 65), then
green with the model (J.3), no tolerance loosened; each derives its
answer in closed form from its scene's numbers and holds it moved:

| case | tier | what it holds | expected | got |
|---|---|---|---|---|
| `twist_statics` | Static | a slide hung on a twisted segment from a ring held by a table: its travel, tension and the ring's holding torque `T r^2 theta / P` | 1.0110044080e-3 m, 2.6834052167 N, 9.1531682451e-3 N m | 1.0110044071e-3, 2.6834052077, 9.1531682145e-3 |
| `twist_stroke` | Static | a ring and a tip each on a table through a stroke whose helix is shorter than the rest length in the middle: the slack window from the quadratic's roots (0.165426 to 0.612440 s), its first and last slack frame, one `twist_slack`, the tension before and after | 0.17 / 0.61 s, 45 frames, 1 event, 6 / 33.369342653 N | the same |
| `twist_actuator` | Static | a ring turned 50 rad lifts the weight: the stiff cord's contraction `L - sqrt(L^2 - (r theta)^2)` within twice the compliance's first-order correction | 2.6794919243e-2 m (tolerance 7.0e-5) | 2.6759919920e-2 |
| `twist_swing` | Convergence | a slide ringing on a ring fixed at -3.25 turns: its decay and period from the linearised stiffness and damping, at h, h/2, h/4 | 69.728 1/s, 2.11628e-2 s | error ratios 1.990, 2.003 (decay), 2.038, 2.015 (period) |

The energy walk is `yes` on all four (the stroke's and the actuator's
table corners named in `CORNERS`). The stroke's plain-cord twin stepped
(10000 steps, 0 halved), so its red was the twist's alone.

### The outputs, the events and the design check (rung J.4)

- `tendon.npz` gives the segment's tension in its cord's columns as every
  segment's, and two new arrays, `twist_angle` (rad) and `twist_length`
  (m), named by `meta.twists` (`["sleeve:0"]`), written only for a run
  with a twisted segment.
- **`twist_slack`**, one event a spell, at the spell's first output frame
  (frame-resolved, by the owner's ruling): on `twist_stroke` at 0.17 s,
  4.574e-3 s after the onset derived in closed form (0.1654257 s), under
  one output interval. `summary.md` names it as it names the others;
  `cable_overload` applies unchanged. `docs/outputs.md` lists both.
- **The design check's `twist` class** judges the segment's stretch `P /
  L0` at rest and at the stroke's poses: REFUSE past its `max_stretch`
  (as `spring` past its travel), the slack poses noted, not warned (a
  sleeve bunches by design). Fixtures under `tests/design/twist/` sit
  1e-4 either side of the stroke's derived 1.3336934.

### The viewer (rungs J.5 to J.7)

- **The protocol grows** (J.5): `twists=1` on `/api/nodes` and
  `/api/turns`, read as `bends` is, written into `ui/PROTOCOL.md`,
  bounded (the turns' values cap; one past it refused by name), refused
  by name on a bad value or a file whose `meta.twists` is not the
  scene's, and fuzzed (`api`, `npz`). Without it every answer is byte
  for byte the old one.
- **Drawn** (J.6): a tube of the twist's radius between its tie points,
  open at the first node and closed by a disc at the far end, eight
  fibre helices turning at the frame's twist (circumferential when
  stowed, straight when untwisted), coloured by its stretch on a ramp to
  its `max_stretch` (the viewer's 1.5 where none is declared), its slack
  drawn as folds whose extra wall is the slack length, gathered at the
  turning body's end. **The folds are a drawing**, as a spring's coil
  is (`docs/viewer.md`). The fibres are white or black, whichever stands
  further from the wall as lit (median ΔE 28.4 to 37.9 drawn).
- **Every surface a cable has** (J.7): carried by its cord's row
  (listed, shown, hidden and selected as its cord), its twist (turns)
  and length plotted and in the CSV, the rest length and `max_stretch`
  drawn across the length's strip, `twist_slack` on the event strip and
  marked in 3-D (a cage round the tube), the read-out's "twisted segment
  0: 2.55 turns, length 279.9 mm, slack by 20.21 mm", the legend's
  stretch scale. `shell.spec.ts`'s no-shift test holds a twisted run.

### The docs and the examples (rung J.8)

- `docs/model.md`'s section **Twisted segments**, its Proved by the four
  ladder cases and both examples.
- **`docs/examples/11-twisted-string/`**, a twisted-string actuator a
  maker would build: a motor stalling a string pair under a 1 kg load.
  It lifts the load 89.7 mm (the stiff cord's 90.1 mm less 0.45 mm of
  stretch) at 68.24 turns, the strings at 7.00 N, and holds the torque
  law `tau = m g r^2 theta / S`, each derived from its scene.
- **`docs/examples/12-sheath/`**, the sheath's stroke with the report's
  numbers (820 mm relaxed, 10.8 turns stowed, so r = 13.67 mm): slack
  from 0.196 to 0.674 of the stroke, 59.1 mm deep at 0.435, its end's
  stretch 1.28, and a `max_stretch` variant the design check refuses.
- `docs/building-scenes.md`'s recipes "A twisted string, whole" and "A
  twisted sleeve, whole"; `CONTRIBUTING.md`'s peer table with the
  spring's row and the twisted segment's.
- Both ship as packed examples, `examples/twisted-string` and
  `examples/sheath`, beside the five (`docs.rs` holds each to `involve
  pack` of its source and to its claims' events).

### The close (rung J.9)

- The version is 1.9.0 (the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock`, by `cargo update --workspace --offline`). README's
  release names are 1.9.0's, and its examples are seven.
- The seven examples were packed again, and `tools/run_examples.sh`
  wrote every run and ladder scene after the bump. It printed "total of
  the runs 3540639 bytes 28 runs; 49 of 49 files new or moved" (by their
  version stamp); a second run printed 0 of 49. `loaded_wrap`'s row in
  `examples/README.md` reads its run's 16647 B as 16.6 KB.
- `docs/cli.md` was regenerated by `tools/gen_format_docs.sh` (its
  version; the other pages it writes did not move), and the docs
  archive is packed by `tools/pack_docs.sh` from it.
- J.8's verifier's two notes on `docs/model.md` (a three-digit axis no
  test ran; the drawn line's point count) were fixed in the words.
- `tests/runtimes.csv` has the J rows: the ladders target's wall time
  on each J rung's last commit's tree, 4.0 to 4.4 s (1.8.0's tag 4.2 s
  in the same configuration), the four twisted cases adding four runs
  to the energy walk at J.3.

### What moved

No golden byte. `regen-golden --rung J.9 --cause close --dry-run` at
8779991c, the version bump with its examples, against the golden digests
as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of 232 files the
digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 8779991c374f)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) No J rung moved one of the 232.
The 150 frozen viewer responses hold (J.5: `v_reference.rs` with
the reference set, 108 to the byte and 42 decimated, `ok`). New: the
scene format's version 6, two `involve limits` keys
(`scene_bounds.TWIST_TURNS`, `scene_bounds.STRETCH`), the two
`tendon.npz` arrays, the `twist_slack` event, the design check's `twist`
class and the `twists` parameter; none moves an earlier byte.

### Known limits

- **The first release twists a segment between two `end` nodes only**:
  a twist next to a `via` or a `wrap` is refused by name.
- **The radius is constant**: the fibre stays on its cylinder whatever
  the twist or the tension. A string pair's strands bedding into each
  other, a fabric's thinning, its radial pressure on what runs inside
  and the friction that follows are not modelled (a later batch's).
- **The geometric term was measured only where a slide is the free
  coordinate**; a ring left free (a motor's) carries `T r^2 S^2 / P^3`
  about its axis, unmeasured.
- **The drawn line's point count is fixed at the lay**: 24 pieces a turn
  of the twist laid (at least a turn's, at most `TWIST_PIECES_MAX`'s
  2400), so a segment twisted far past its lay is drawn coarser (the
  twisted-string example's stalled helix in one turn's pieces); the
  route check samples each frame's own twist. The polyline's length
  differs from P by the tie points' offset.
- **Run-out reads the chord**, and so does the design check's
  `cord_clearance`; only `twist` and the run's route check read the helix.
- **`twist_slack` is frame-resolved**: at most one output interval after
  its onset, and a spell between two frames raises none. The design
  check samples the stroke at its poses (the sleeve's slack judged from
  0.1875 to 0.5625 s against the closed-form 0.1654 to 0.6124 s).
- **The viewer**: a run whose model refused the scene answers
  `rest_length` null and the tube is drawn in the slack colour; the
  folds are a drawing, one radius long each, their height unbounded for
  one fold and a large slack; the fibres are 1-px lines of one colour; the
  tube's mesh is rebuilt every frame; a refusal of `twists=1` because
  `meta.twists` is not the scene's does not name the cord; the event's
  sleeve over a tightly stowed helix covers the tube (its cage shows
  round it).

## 1.8.0 - what is seen is what is picked (tag `involve-v1.8.0`, 2026-11-30)

The batch "what is seen is what is picked" (rungs L.1-L.6), the app's
alone. In a user's words: **clicking a part behind a translucent one
chose the wrong thing, and fading or hiding what you had just clicked
meant finding its row.** 1.7.2's click already passed through a hidden
body or one at opacity 0, but a cord within a few pixels of the pointer
won over the body in front of it, even seen *through* a part at partial
opacity (r4's cords behind bodies at 35 %), and opacity and show or hide
lived only on the element's row in the side column. The owner's rule
(2026-11-25): what the user sees, and then clicks, is the selected item;
to reach what is underneath, hide what is on top; a small popup up and
to the right of the pointer adjusts the part's transparency and hides
it; a click on the background lets go.

What did not move: no golden byte, the solver, the scene format,
`involve limits`'s keys, the server and the protocol (the pick is the
app's; the 150 frozen viewer responses hold, below). A scene written for
1.7.2 reads, writes and runs the same. The view state saved in the
browser's session gains one optional field (below), left out when it
would say nothing, so a memory 1.7.2 wrote reads the same. No dependency
was added or moved, and no budget moved.

### The pick rule (rung L.1)

- **A click or a tap chooses what is drawn nearest under the pointer**,
  among bodies shown and above opacity 0 and cords and springs shown. A
  body at partial opacity is drawn, so it is picked: seeing through a
  part is for looking, hiding it is for reaching what is inside. The
  hover's tooltip names the same thing (one pick, `pickAt`, for both).
- **The cord's reach across the screen stays, its reach through a
  surface goes.** A cord is still found within a few pixels of its line
  (`HOVER_PIXELS`), where it is drawn in front of or on a surface. A
  cord or a spring that lies behind a drawn surface by more than its
  drawn radius is that surface's, wherever it ends (`pick.ts`
  `pickWinner`); 1.7.1 and 1.7.2 gave a body only a cord's own end
  buried in it. A wrap or a fall hidden behind a flange or a plate goes
  to the part in front (the owner's ruling 2); where it is seen, on the
  part's face or in front of it, it stays the cord's.
- **The drum's rules stay**: a turn wound on a drum is named on hover
  and a click on it chooses the drum, and the drum's surface off the
  turn is the drum's. The buried end stays the body's.
- `ui/src/pick.test.ts` holds the rule's nine cases, committed first: on
  1.7.2's `pick.ts` cases 2, 3, 7 and 8 failed (a cord, a wrap, a spring
  and a drum's turn behind a drawn part: "expected 'cord' to be
  'body'"), the five the rule keeps passed.
- **The points that moved.** `walk4.spec.ts` classes every cord point in
  view of three fixtures by both rules (`pickAt` and the tooltip agree
  with L.1's at every one):

| fixture | cord points in view | over a part | behind it by more than the cord's radius | moved (1.7.2's cord to L.1's part) |
|---|---|---|---|---|
| capstan | 6 | 3 | 2 | 2 |
| faults | 12 | 6 | 4 | 4 |
| tackle (frame 100) | 38 | 30 | 30 | 30 |

  On the tackle every point drawn over a part is a fall in a sheave's
  groove behind its flange; the free runs between the sheaves stay the
  cord's.
- **The hover's cost.** 1.7.2 cast no ray at a cord point; L.1 casts one
  for every cord, to know what is in front of it. F-3's measure
  (`features.spec.ts`, r4, 332170 faces, 40 cord points in the view's
  free area, `pickAt` timed in the page) holds the median under a
  16 ms frame:

| build | `pickAt` median at r4's cord points | worst |
|---|---|---|
| 1.7.2's (no ray for a cord) | 0.20 ms | 0.30 ms |
| 1.8.0's, run 1 | 9.40 ms | 13.20 ms |
| 1.8.0's, run 2 | 9.20 ms | 13.00 ms |

  The body pick alone in the same runs: median 2.40 to 2.50 ms. L.1's
  gate measured 9.80 ms (worst 13.70 ms).
- The double-click's pivot and the middle-drag's grab depth follow the
  same rule (`viewer.ts`, through `pickWinner`).

### A click on the background lets go (rung L.2)

A click or a tap where no body, cord or spring is drawn lets the
selection go, as Escape does (1.7.2: a click on nothing changed
nothing). A drag (an orbit, a pan) is not a click, the ruler's clicks
choose nothing and let nothing go, and the double-click still fixes the
pivot and selects nothing (`selection.ts` `clickSelection`, with five
vitest cases written first). `selection.spec.ts` shows each by mouse
and by touch at 360 x 740.

### The popup (rungs L.3 and L.4)

- **What it holds.** When a part is chosen, a small panel comes up with
  its name. A body's has its opacity slider and its show or hide box; a
  cable's or a spring's has the box alone, the controls its row has
  (cords have a thickness, not an opacity, and the popup invents none).
  Each has a **Hide** button, which hides the part and lets the
  selection go: a hidden part is not seen, so it is not chosen, and its
  row's box brings it back. The popup's controls and the row's are one
  state (`setOpacity`, `setBodyShown`, `setCableShown`,
  `setSpringShown`): the row, the popup, the view and the saved view
  state agree.
- **A reload keeps each body's opacity** (the owner's ruling 5 (a)): the
  view memory's optional `opacity` field, by body name, written only for
  a body below 1; with none below 1 the memory is byte-identical to
  1.7.2's.
- **Where it goes.** By the mouse, wholly up and to the right of the
  pointer, `POPUP_GAP_PX` = 10 px off it (its left edge right of the
  point, its bottom edge above it), clear of the tooltip; where there is no room it flips
  left or below, slides along, keeps clear of the read-out card where it
  can, and is clamped into the view (`popup.ts` `placePopup`). **By
  touch, it is centred above the tap point, or below the tap where
  there is no room above** (the owner's ruling 4 (b)), so the finger
  does not cover it. Chosen from its row or by an event's Frame, it goes
  beside the part's mark: a body's box's top-right corner on screen, or
  the cord's or the spring's point nearest the top-right corner of the
  part of it in sight. It follows its point as the view moves (ruling
  6 (a)) and is hidden while the point is off the view or under the
  open side column.
- **Measured** (`selection.spec.ts`, relay at frame 130; 30 lines in
  all, each asserted inside the seen view, not over its point and clear
  of the card): at 1400 x 860 a body clicked at (858, 396) gets a 214 x
  90 popup at (868, 296), above right; at 360 x 740 a body tapped at
  (198, 276) gets 214 x 110 at (91, 156), centred above. A cable's or a
  spring's popup is 134 x 62. The popup's controls stand at least 32 px
  tall under a coarse pointer.
- **When it goes.** It goes with the selection, by every way the
  selection can go (a second click, the background, the card's x,
  Escape, Hide, another run), and comes back with the next pick
  (`popupAfter`).
- **The keyboard and assistive technology.** The first Tab after it
  opens moves into it; each control is named for its part ("Weight
  opacity", "show hoist", "Hide Weight"); Escape in it closes it, lets
  go and gives the focus back. It is a `role="dialog"` named by its
  title, and `polish.spec.ts`'s axe pass runs with it open, in both
  themes at 1400 and 360 px: no serious or critical finding.
- **The view does not move.** The popup lies over the view and the
  panels and moves nothing (ground rule 11): `shell.spec.ts`'s no-shift
  test brings up a body's popup (from its row and by a click, its slider
  moved) and a cable's (its box unticked and ticked), at three sizes in
  both themes and both mouse schemes, holds the canvas and the camera,
  and after Escape compares the picture to the one before, pixel for
  pixel.
- Screenshots with the popup open, for a body, a cable and a spring, in
  both themes at 1400 and 360 px, were looked at (`out/e2e/selection/`).

### The docs (rung L.5)

`ui/README.md`'s "The 3-D view", "What is shown" and "Keys, pointer and
touch" say the rule, the background click and the popup for each kind by
mouse and by touch, Tab and Escape; a reload keeps each body's opacity;
`docs/viewer.md` is regenerated from it. The body row's opacity slider no
longer promises reach: its title is "opacity (lower it to see inside;
hide it to reach what is inside)".

### The close (rung L.6)

- The version is 1.8.0 (the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock`, by `cargo update --workspace --offline`). README's
  release names are 1.8.0's.
- The five examples were packed again, and `tools/run_examples.sh` wrote
  every run and ladder scene after the bump. It printed "total of the
  runs 2431224 bytes 22 runs; 39 of 39 files new or moved" (by their
  version stamp); a second run printed 0 of 39. `loaded_wrap`'s row in
  `examples/README.md` reads its run's 16650 B as 16.7 KB.
- `docs/cli.md` was regenerated by `tools/gen_format_docs.sh` (its
  version; the other pages it writes did not move), and the docs
  archive is packed by `tools/pack_docs.sh` from it.
- `tests/runtimes.csv` has the L rows: the app's fast tier, `npx vitest
  run`'s Duration on each L rung's last commit's tree, 3.68 to 3.75 s
  (1.7.2's tag 3.73 s) as the cases grew from 586 to 632.
- `tools/build-app.sh` and the whole e2e suite at 443e9c54, against
  the release binary built there: 279 passed and 1 skipped (rope.spec's
  `exhibit cycle_no_sheath`, the standing skip) in 35.5 min, shell.spec
  13.7 of them.

### What moved

No golden byte. `regen-golden --rung L.6 --cause close --dry-run` at
728e6f91, the version bump with its examples, against the golden digests
as G.3 left them (binary_commit 5c2a8c3bf4a0, 232 of 232 files the
digests file's), printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 728e6f91e456)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) The 150 frozen viewer responses
hold: `crates/viewer/tests/v_reference.rs` with the reference set,
`every_v_response ... ok`. No `involve limits` key, scene field or
protocol answer moved. The e2e specs that held 1.7.2's cord rule were
rewritten to the new one in L.1, each saying what moved and why:
`rope.spec`'s close-up hides what is in front of the wrap and the drum's
turn before hovering them, `walk4.spec` classes the points (the table
above), `app.spec`'s r4 hover at 0.35 hides the bodies first (ruling 1),
and `export.spec`'s item-4 faults hovers the span's middle, where the
cord is seen.

### Known limits

- **The hover at a cord point costs a ray cast**: 9.2 to 9.8 ms median
  on r4 against 1.7.2's 0.20 ms, under the 16 ms frame F-3 holds; on a
  run larger than r4 it grows with the faces drawn, as the body pick's
  already did.
- **A hidden line nearer on screen can shadow a seen cord's reach.**
  Where the pointer is on no cord's tube, the pick meets the line
  nearest on screen; a hidden cord 1 px off can win over a seen cord
  4 px off, and then loses to the body behind. Found by reading the
  code (L.1's verifier); no fixture point shows it.
- **A cord chosen from its row while it is hidden has no popup in
  sight**: a hidden cord has no drawn points to stand beside (a hidden
  body still has its box). A cord hidden by its popup's own box keeps
  the popup where it was, so the box can be ticked again, and that
  popup does not follow an orbit until the cord is shown.
- **The click anchor on a cord is a share of its drawn points**, not of
  its length: a cord laid again with more points (winding on a drum)
  keeps the share. Within 1.5 px at the click's frame on the fixtures;
  not measured across a winding.
- **The free area is one rectangle**: with the read-out card open at
  1000 x 700 a popup that would fit up and right, above the card, flips
  left (the free area ends at the card).
- **At 360 px with the side column open**, most parts lie under it, and
  their popup waits, hidden, until the column closes.
- **A memory edited by hand** can hold an opacity off the slider's
  0.05 step (drawn as given, the slider snapping to its step), and
  bodies that share a name share one opacity, as they share hiding.

## 1.7.2 - the handover's crawl (tag `involve-v1.7.2`, 2026-11-25)

The batch "the handover's crawl" (rungs H.1-H.4), a second patch for
issue 0001. 1.7.1 made the issue's scenes run to their end, but **a run
that reached its end took minutes where the rest of the run took
seconds**: the minimal scene took 806.3 s where 1.7.0 had stopped after
16.7 s, and almost all of it went on 14 ms of simulated time, 3.487 to
3.5005 s, where the cascade hands over to the slides' friction. A maker
iterating on a design runs the scene many times; 1.7.2 runs it home in
61.2 s, with the counts the run's own summary now gives.

What did not move: no golden byte, the scene format, `involve limits`'s
keys, the viewer and the protocol. A scene written for 1.7.1 reads,
writes and runs the same; a run that never needs the rescue takes the
same steps to the byte. No dependency was added or moved, and no budget
moved.

### The cause (rung H.1)

Traced on three steps of the minimal scene inside the window and on
`handover_corner` at 0.6692 s, which crawls through its own handover the
same way, iterate by iterate at every halving and through the rescue.
Each step fails Newton at h on the wrong piece of a node's equation (G.2's
cause for the stop): the full step lands across a corner, the hold rule's
or a segment's slack corner, the line search halves alpha for 10 to 13
iterates and then crawls at 1/1024 until the active set flips, 20 to 26
of the 30 iterations, and where it lands the residual stays above
`newton_tol` (the minimal scene cycles across the hold rule's jump). The
stall's residual does not fall with h (its median is 1.7e-7 to 2.2e-7 N
at every depth from h to h/128), so every halving fails the same way and
the step was halved to the floor, h / 2^8, and rescued leaf by leaf: the
step at 3.4888 s failed 240 of its tree's 244 leaves. The rescue's first
pass, which drops the hold rule and stops at the first corner, solves the
same step at h in 12 iterations. Of the window's 716 s, 103.5 s went on
failed first solves and 610.5 s on 6962 rescues at the floor, 490.8 s of
that on the 972 the third pass solved after the first two ran their
iterations pinned at a slack corner. Ruled out: that the window is walked
at the floor (each clock step restarts at h; 20.9 % of the window's time
is committed at the floor), and that the cost is the model's (21080 of
the 23312 stalls have their largest residual on a node; no friction row
changes state in any traced iterate). The rescue at h itself is too
coarse: it breaks one of `handover_corner`'s derived rows (B's
acceleration while the line is slack, 2.44e-3 against a tolerance of
5.9e-5); after one halving all 427 rows hold.

### The fix (rung H.3)

A rescue that solves a step **arms the run** for `RESCUE_ARMED` =
2^(`HALVINGS` - 1) = 128 clock steps, and each rescue that solves arms it
anew; while armed, a step that fails at `RESCUE_DEPTH` = 1 halving or
deeper goes to the rescue at that length before it is halved again
(`docs/model.md`, "The step"). The clock's own step is still halved once
first. Only a solved rescue arms the run, and a rescue first runs only
where the run would otherwise stop, so a run that never needed the rescue
is unchanged: `regen-golden` measured it, 0 of 232 (below). It is not
silent: an armed rescue is a `solver.rescue` event whose step is above
the floor's, counted among the rescues below and in `Counters::early`.
Held by `a_solved_rescue_arms_the_run_at_rescue_depth_for_rescue_armed_clock_steps`
(`handover_corner` in a child under `INVOLVE_TELEMETRY`: every rescue's
step h / 2^d to the bit with d from `RESCUE_DEPTH` to `HALVINGS`, the
first at the floor, each above it within `RESCUE_ARMED` + 1 clock steps
of the last solved one, and fewer halvings than unarmed) and
`handover_corners_crawl_halves_each_failed_clock_step_at_most_solver_halvings_times`
(181 halvings over 115 failed clock steps, bound 8 x 115; 1.7.1's
2271 fails it).

### The counts a maker sees (rung H.2)

`summary.md` says `N steps solved by the rescue (M of them by its third
pass)` and the run's line on stdout adds `, N rescued`, as the at-floor
count is said, and only when there were any, so every golden run's
`summary.md` keeps every byte (`docs/outputs.md`). Held by
`a_rescued_run_counts_its_rescues_in_summary_and_on_stdout`
(`handover_corner` in a child, both counts read back against its
`solver.rescue` events) and `the_rescue_line_is_said_only_when_a_step_was_rescued`.
This closes 1.7.1's known limit "summary.md and the run's line on stdout
do not count the rescues".

### The issue's scenes

Each from a copy of the issue's file under `$TMPDIR`, with
`INVOLVE_TELEMETRY` on; "stalls" are `solver.stall` events, and those in
the window 3.487 to 3.5005 s in brackets.

| scene | binary | ends or stops | steps (halved) | Newton iterations | at float64's floor | rescues (by pass 1/2/3) | stalls (window) | wall |
|---|---|---|---|---|---|---|---|---|
| minimal | 1.7.0 | stops at 2.734503 s | 27350 (12) | - | - | - | - | 16.7 s |
| minimal | 1.7.1 | ends at 4.548 s, 4549 frames | 57499 (12019) | 1179916 | 7789 | 8506 (7252/276/978) | 23312 (18677) | 806.3 s |
| minimal | 1.7.2 | ends at 4.548 s, 4549 frames | 45887 (407) | 194092 | 248 | 285 (260/8/17) | 734 (357) | 61.2 s |
| large | 1.7.0 | stops at 2.734503 s | 27350 (12) | - | - | - | - | 18.2 s |
| large | 1.7.1 | ends at 4.548 s, 4549 frames | 57499 (12019) | 1179916 | 7789 | 8506 (7252/276/978) | 23312 (18677) | 843.9 s |
| large | 1.7.2 | ends at 4.548 s, 4549 frames | 45887 (407) | 194092 | 248 | 285 (260/8/17) | 734 (357) | 71.0 s |

The 1.7.0 and 1.7.1 rows are 1.7.1's section's (the 1.7.1 counts
re-measured at H.1 and H.3, every one equal; the wall time 803.4 s and
835.7 s on the minimal scene there, the host shared). The 1.7.2 rows are
the version bump's binary (fe903194), each scene run alone: 13.2 times
faster than 1.7.1 on the minimal scene (806.3 / 61.2) and 11.9 on the
large one (843.9 / 71.0), with 6.08 times fewer Newton iterations (1179916
/ 194092). 277 of the 285 rescues are armed ones, above the floor. The
large scene's solver counts equal the minimal scene's in every column;
its 93 events against 36 are the full design's route checks.

The issue's runs move from the first rescue at 2.7345 s on, since the
steps after it are rescued at a coarser length: nothing moves before it;
over 2.7345 to 3.487 s positions move by up to 5.29e-5 m and tensions by
up to 0.39 N on a scale of 7.0 N; past the window angles move by up to
6.48e-2 rad, and tensions differ by 3.3e-3 N at the last frame. The
36 events keep their kinds (2 `motor_stall`, 27 `route_through_body`, 7
`route_unwrap`), some moving in time or value: ACE_2/D's
`route_through_body` 3.103 to 3.104 s, the three ACE `route_unwrap`
events 3.465 to 3.464 s, SH_0/Ring's 4.011 to 4.013 s, the Drum
`motor_stall`'s speed 1.1e-8 to 1.4e-28, and BDF_1/Drum segment 4's depth
`inf` on 1.7.1 to 0.000713682.

### The close (rung H.4)

- The version is 1.7.2 (the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock`, by `cargo update --workspace --offline`). README's
  release names are 1.7.2's.
- The five examples were packed again, and `tools/run_examples.sh` wrote
  every run and ladder scene after the bump. It printed "total of the
  runs 2431223 bytes 22 runs; 39 of 39 files new or moved" (by their
  version stamp); a second run printed 0 of 39.
- `docs/cli.md` was regenerated by `tools/gen_format_docs.sh` (its
  version; the other pages it writes did not move), and the docs
  archive is packed by `tools/pack_docs.sh` from it.
- `tests/runtimes.csv` has the H rows, the ladders target's wall time
  as the G rows measured it: 43.5 s at H.2, 3.4 s at H.3 (the arming:
  `handover_corner` stops crawling) and 3.3 s at the version bump, where
  G.4's commit took 43.3 s in the same configuration. Its header says
  that each block's comment names what its rows measured (G.4's verifier
  found the header naming the closing gate's time over rows that hold
  the ladders target's).

### What moved

No golden byte. `regen-golden --rung H.4 --cause close --dry-run` at
196ee7b3, the version bump, against the golden digests as G.3 left them
(binary_commit 5c2a8c3bf4a0, 232 of 232 files the digests file's),
printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 196ee7b38340)
  moved: 0 of 32 files
```

(The last line is the smoke subset's; H.2 and H.3 printed the same at
their commits.) No `involve limits` key, scene field or protocol answer
moved. The runs that rescue are not goldens and moved, each by
`tools/run_examples.sh` in a named change (the owner's ruling of
2026-11-25):

- H.2 (60bfb660), "3 of 39 files new or moved": the three ladder runs
  that rescue gained the rescue line (chain_catch.isim 42840 to 42882 B,
  friction_handover.isim 898859 to 898904 B, handover_corner.isim 700033
  to 700077 B).
- H.3 (1f1ba060), "2 of 39": the arming moved chain_catch.isim (42882 to
  39698 B) and handover_corner.isim (700077 to 700184 B); friction_handover
  rescues twice at the floor and no later step fails while it is armed,
  so its run kept its bytes. H.3 (869b5bf4), "3 of 39": the line's words
  (12 B less in each of the three).
- H.4 (fe903194), "39 of 39": the version stamp.

On the ladder cases that rescue, `handover_corner` takes 7181 steps (181
halved, 26919 Newton iterations, 106 rescues) where 1.7.1 took 9271
(2271, 136627, 855), 0.54 s against 3.38 s. `chain_catch`'s run moved
but its cost did not: 54612 Newton iterations against 53628 (+1.8 %),
621 halvings against 912, 397 rescues against 64, 1.25 s both ways, its
armed rescues standing in for halving subtrees that cost about as much.
Every derived row of the three holds.

### Known limits

The known limits that stand are 1.7.1's, less the one closed above
(the counts) and the one this batch is about (1.7.1's "A run that needs
the rescue can be slow": the table above); each would need its own trace
and its own case:

- **Two of the reporter's three variants still stop**: damping 0.002 s on
  every cord stops at t = 1.429102 s in the extension, all three rescue
  passes failing; a step of 1e-5 s stops at t = 3.213860 s.
- **A higher capstan amplification still stops**: `handover_corner` at
  20 and 30 turns. The class is covered at the issue's 7 turns and the
  cases' 14.
- **The third pass's floor on mu is measured, not derived.**
- **`RESCUE_ARMED` is a choice in a flat range**, measured, not derived:
  armed for 10 and for 100 clock steps the minimal scene cost the same
  (60.6 s and 62.0 s, rescued from h, at H.1), armed for the rest of the
  run more (73.0 s); 2^(`HALVINGS` - 1) = 128 gives the same counts as
  100.
- **The halvings guard is loose**: it allows 8 x 115 = 920 halvings on
  `handover_corner` where the fix takes 181, so it tells the crawl
  (2271) from the fix but would let a partial regression of up to about
  5 times pass.

## 1.7.1 - a cascade's handover to friction (tag `involve-v1.7.1`, 2026-11-22)

The batch "a cascade's handover to friction" (rungs G.1-G.4), a patch for
issue 0001, filed from radiant-strike-mk2: **a run stopped with "the step
does not converge" as a cascade's chain cords went slack across sections
held by friction.** The design was mk2 without its sheath's load. Its
cycle stopped in the retraction, "the step does not converge at h =
3.91e-07 s" at t = 2.734503 s, on 1.6.0 and 1.7.0 alike. The model says
the run should go on: a cord whose route is shorter than its length is
slack ("Cords"), and a slide whose cords stop pulling is held by its
joint's friction ("Friction at a joint"). The reporter tried a finer
step, damping on every cord and a looser tolerance, and each stopped too.

What did not move: no golden byte, the scene format, the viewer and the
protocol. A scene written for 1.7.0 reads, writes and runs the same; a
run that never needs the fix below takes the same steps to the byte. No
dependency was added or moved, and no budget moved.

### The cause (rung G.2)

Traced on the smallest red case's stalled step, Newton iterate by
iterate (and on the issue's minimal scene at 2.734503 s, 88 unknowns).
Where a cord goes slack, or comes taut, while cord still runs over its
nodes, a node's equation changes piece across the corner where a segment
carries nothing: on the slack side it is the node's drag, `NODE_DRAG` / h
(a few 1e-3 N/m), on the taut side the corner segment's `EA` / L0 (6.95e4
N/m on the issue's chains, 3.5e7 times the drag at h = 5e-5 s), and where
the node's hold rule switches, its equation jumps by the node's slide
over its compliance, |ds| (1/gam - cd): 0.233 N on `friction_handover`
at the halving's floor. The semi-smooth Newton step lands on the
other piece every time: its line search either crawls (29 of 30 full
steps landed on a newly held row, abs(R) falling 1-2 % an iterate) or
closes a period-2 cycle between the two pieces, and halving the step
keeps both, since the jump scales with the slide and stays 2.3e7 times
`newton_tol`. The Jacobian was right (a central difference of every
friction and cord column at the stall agreed, its few outliers
truncation), every direction was by LU, and the float floor was ruled
out on the two handover stalls. On the reverse, a slack chain coming taut
across stuck slides at a 14-turn capstan, the step's residual stood at
0.088 of its own float floor, amplified by the capstan's e^(mu theta) =
6611, the acceptance vetoed by stuck friction rows.

### The ladder cases (rungs G.1 and G.3b)

Committed red before the solver changed (ground rule 3), each with its
derivation in its `derive` doc, each in the Static tier, and walked by
the energy tier once green:

- **`friction_handover`, the handover to friction.** Two slides
  stacked, each with a constant drag, linked by chain cords over a
  7-turn capstan and lowered by a motor's line against an elastic cord
  whose pull falls through the chain's holding force. The chain goes
  slack at the stroke the statics give (C's drag less its weight along
  the axis), the pair coasts on the elastic cord by backward Euler's
  Coulomb-oscillator recurrence, and comes to rest with each joint's
  friction equal to the load above it. 1.7.0 stopped it at t = 0.6811 s.
- **`chain_catch`, the reverse.** The line laid 0.5 mm slack over a
  14-turn capstan comes taut across the stuck stack: the line carries
  nothing before the catch, and after it each tension is the stall's
  through each via's e^(mu theta) and the stuck slides' frictions hold.
  1.7.0 stopped it at the catch, t = 0.509539 s.
- **`handover_corner`** (G.3b): `friction_handover` at 14 turns, where a
  chain segment comes to rest at its slack corner within one double of
  its strain. Its rows hold on every frame past the handover: each slide
  sliding at its drag, and the lower slide falling at g while the line is
  slack and the upper slide slides on it. G.3's solver stopped it at
  t = 0.692223 s.

All three are shipped as examples (`examples/ladders/`, by
`tools/run_examples.sh`), with their rows in `examples/README.md`.

### The fix (rungs G.3 and G.3b)

A step that fails at the halving's floor, its residual not at the float
floor, is solved once more before the run stops: the **rescue**
(`docs/model.md`, "The step"). It starts from the same guess, first with
every node on its capstan law (no hold rule, so no jump where a segment
crosses slack), then with the hold rule as before; each Newton step goes
no further than where the first equation changes piece, and on with the
other piece's slope; an equation already at float64's floor is not
chased. Where both passes fail (a segment resting at its slack corner
within one double of its strain), a third pass rounds every node's and
every undamped segment's corner by a force mu and brings mu down as the
residual falls (Chen-Harker-Kanzow-Smale smoothing with continuation).
Every pass accepts the step on the unrounded equations only. The rescue
acts only where the run would otherwise stop, so no step any run
converged before moved. It is not silent: each rescue is a
`solver.rescue` event under `INVOLVE_TELEMETRY` (the step, whether it
was solved, its passes and its Newton iterations; `docs/cli.md`), held
by `a_rescue_is_counted_and_written_as_a_solver_rescue_event` and
`a_smoothed_rescue_is_counted_and_written_with_its_third_pass`.

### The issue's scenes

| scene | binary | ends or stops | steps | halved | rescues (solved) | wall |
|---|---|---|---|---|---|---|
| minimal | 1.7.0 | stops at 2.734503 s | 27350 | 12 | - | 16.7 s |
| minimal | G.3's two passes | stops at 3.431337 s | 35346 | 1035 | 647 (646) | 58.2 s |
| minimal | 1.7.1 | ends at 4.548 s, 4549 frames | 57499 | 12019 | 8506 (8506) | 806.3 s |
| large | 1.7.0 | stops at 2.734503 s | 27350 | 12 | - | 18.2 s |
| large | 1.7.1's solver (G.3b) | ends at 4.548 s, 4549 frames | 57499 | 12019 | 8506 (8506) | 843.9 s |

The minimal scene's 1.7.1 row is G.4's, from `cargo build --release` at
the version bump (with
`INVOLVE_TELEMETRY`: 7252 rescues solved by the first pass, 276 by the
second and 978 by the third; 1179916 Newton iterations); the other rows
are the record's (rungs G.3 and G.3b, the same host, the large scene
being mk2's full scene, the issue's own file). The cost
is the halving cascade over 3.487 to 3.5005 s: 12019 halvings, 7789 steps
accepted at float64's floor and 8506 rescues at the halving's floor. No
golden run has such a step.

### The close (rung G.4)

- The version is 1.7.1 (the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock`, by `cargo update --workspace --offline`). README's
  release names are 1.7.1's.
- The five examples were packed again, and `tools/run_examples.sh` wrote
  every run and ladder scene after the bump. It printed "total of the
  runs 2434196 bytes 22 runs; 39 of 39 files new or moved" (by their
  version stamp; the three new cases' six files among them); a second
  run printed 0 of 39. One ladder row's size in `examples/README.md`
  followed its run (loaded_wrap, 16.7 KB to 16.6 KB).
- `docs/cli.md` was regenerated by `tools/gen_format_docs.sh` (its
  version; the other pages it writes did not move), and the docs
  archive is packed by `tools/pack_docs.sh` from it.
- `handover_corner`'s row in `examples/README.md` says the lower slide
  falls at g while the line is slack and the upper slide slides on it,
  not on every slack frame (G.3b's verifier).
- `tests/runtimes.csv` has the G rows: the ladders target's wall time at
  each rung's last commit, 1.5 s at G.1 (red) to 45.8 s at the version
  bump; the G rungs kept no time of their whole gate.

### What moved

No golden byte. `regen-golden --rung G.4 --cause close --dry-run` at
7ba7dd96, the version bump (as at 266f3cbd, the batch's last commit
before it), against the golden digests as G.3 left them (unchanged
since binary_commit 5c2a8c3bf4a0, 232 of 232 files the digests file's),
printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 7ba7dd966d82)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) No `involve limits` key, scene
field or protocol answer moved.

### Known limits

- **A run that needs the rescue can be slow.** The issue's minimal scene
  runs home in 806.3 s, where 1.7.0 stopped after 16.7 s: almost all of
  it in the 14 ms of the handover's cascade above.
- **Two of the reporter's three variants still stop**, each later than
  on 1.7.0, neither traced: damping 0.002 s on every cord stops at
  t = 1.429102 s in the extension (1.7.0: 1.426450 s; the third pass
  does not solve it), and a step of 1e-5 s stops at t = 3.213860 s at
  h = 3.91e-8 s (1.7.0: 2.584994 s). The third, `newton_tol` 1e-6, runs
  to its end (1.7.0 stopped it at 2.832909 s). The scene as built, with
  its default step and tolerance, runs.
- **A higher capstan amplification still stops**: `handover_corner` at
  20 turns stops at t = 0.687584 s and at 30 turns at 0.671187 s. The
  class is covered at the issue's 7 turns and the cases' 14.
- **The third pass's floor on mu is measured, not derived**: at 14 turns
  the rounded system's zero can lie 6.6 `newton_tol` from the exact one.
  No step is accepted on the rounded system.
- summary.md and the run's line on stdout do not count the rescues; only
  `INVOLVE_TELEMETRY` does.

## 1.7.0 - springs in the viewer (tag `involve-v1.7.0`, 2026-11-20)

The batch "springs in the viewer" (rungs F.1-F.10). 1.6.0 added springs,
but the viewer only drew a spring and named it on hover: a spring had no
row in the side column, no quantity in the plot and no column in the CSV
export, though its force and length were in `tendon.npz`. The owner
called that a hard miss on 2026-11-19. It was missed because the goal
listed only those two surfaces and nothing compared the spring with the
cord, its nearest kind. This release fixes that case and adds the rule
and two tests that stop the next kind repeating it. With it come the
ladder cases shipped as examples, a spring's size and an element's colour
in the scene file, and the camera's stalled zoom and crawling pan.

What did not move: no golden byte, and the solver is unchanged. A scene
written for 1.6.0 reads and writes back to its own bytes and runs the
same. The 150 frozen viewer responses hold: the new data comes through
two new parameters. No dependency was added or moved, and no budget
moved.

### The peer rule and its two tests (rungs F.5 and F.6)

- **The rule** (CONTRIBUTING, "Adding a capability", the slice's viewer
  item): a new kind of scene element appears in the viewer everywhere
  its nearest existing kind does. It is drawn, hovered, listed in the
  side column with show and hide, and its output arrays are plottable
  and in the CSV export. A surface the new kind skips is listed in its
  goal with the reason. The springs' worked example says what 1.7.0 gave
  them.
- **Test (a), the side column** (`ui/e2e/components.spec.ts`, with
  `components.test.ts` its vitest twin): for every kind of element
  `/api/run` and `/api/nodes?springs=1` report, the column has its
  section with a count and one row per element. It was committed failing
  first, naming springs (no "Springs" section for the fixture's 2
  springs).
- **Test (b), the output arrays**
  (`every_tendon_array_is_plotted_or_listed_with_its_reason`,
  `crates/involve/tests/outputs.rs`): every array of the output crate's
  own `tendon` lists (`FIELDS`, `SPRING_FIELDS`) is either a quantity the
  viewer plots (`ui/src/plotted.ts`, `PLOTTED`, held to the plot's menu)
  or on `NOT_PLOTTED` with its reason. It was committed failing first,
  naming `spring_force` and `spring_length`.

### Springs in the viewer (rungs F.4 to F.6)

- **The side column is "Components"**, its sections built from what the
  server reports (`components.ts`). It has a Springs section after
  Cables: a count, and a row per spring with show and hide, its hover
  tied both ways to the drawn coil. A hidden spring stays hidden across
  a reload as a hidden cable does, and the run's card counts the springs
  shown. M.1's no-shift test holds the panel's springs at three sizes in
  both themes.
- **A spring's force and length are plot quantities**, in N and the
  settings' length, read from `/api/turns?springs=1` asked beside the
  joints. A spring's length plot draws its `min_length` and `max_length`
  dashed across the strip (the travel `spring_travel` judges), as a
  cord's tension plot draws its overload limit. The CSV export's plotted
  quantity carries them in the settings' units (`spring.spec.ts`: the
  exported force is `tendon.npz`'s `spring_force`, 81 of 81 frames equal
  bit for bit as float32). A server that refuses `springs=1` costs the
  springs' quantities alone.

### Selection (rung F.8)

- **Cables and springs are selectable as bodies are.** The selection is
  a kind and an index (`ui/src/selection.ts`). A click in the view or on
  the row selects; a second click, the x or Escape lets go. A drum's turn
  still selects the drum, and a double-click still fixes the pivot and
  selects nothing.
- **What a selected cable or spring gets.** It is sleeved in the
  selection colour, and its row is highlighted. The card reads a cable's
  tension (the most along it, slack named), its overload share and its
  laid length, or a spring's force, length, k and rest length, in the
  settings' units (a scene alone gives k (L - L0) at the lay and says
  so). The plot defaults to its tension or force (the user's choice is
  kept), the CSV's read-out table carries it, and the pinned frame
  compares it.
- **The row is revealed**, its section unfolded and the column scrolled
  the least that shows it clear of the "more below" cue, whichever way it
  was chosen: the view, the row, or an event's Frame. An event selects a
  spring only by the spring its values name. The view does not move:
  the no-shift test chooses rows with the column scrolled, at sizes
  where it must scroll.
- A double click or tap is timed by its events' own timestamps: under a
  CPU throttled 40 times, 1.6.0 read 4 double taps of 25 as single ones.

### Sizes and colours (rungs F.3, F.7 and F.9)

- **The format's version 5.** `tendons.springs[]` reads an optional
  `diameter`, `wire_diameter` and `turns`. Bodies, `tendons.cables[]`
  and `tendons.springs[]` read an optional `color` (`"#rrggbb"`). Each is
  refused by name, and the sizes are bounded by `DIAMETER` and `TURNS`. A
  scene that gives one is written as `involve_scene` 5
  (`APPEARANCE_SCENE_VERSION`); every other scene keeps the version it
  was written with. The reader takes 1 to 5 and refuses 6 by its number.
  Every JSON scene under `tests/`, `docs/examples` and `reference/` (1057)
  writes the same bytes as at 1.6.0. The solver and the outputs read no
  size or colour: a run with them and without them writes the same files.
- **The design check judges a spring's size.** It warns when
  `wire_diameter` is at least half of `diameter` (no bore), and when
  `min_length` is under the solid height, (`turns` + 2 end coils) x
  `wire_diameter` (Shigley's squared and ground ends). Each rule has a
  fixture pair under `tests/design/spring/`. `involve limits` gains two
  keys: `design.spring_end_coils` and `design.spring_wire_share`.
- **Drawn to size.** Every cable and spring wire is drawn at its true
  diameter: N.6a's 3-pixel minimum is gone. Where a tube is thinner than
  2 px on screen at its own depth, a 1.5 px screen-space hairline in its
  colour runs along it, so the colour still reads at the home view and
  nothing claims a size. The coil is drawn at the scene's diameter, wire
  and turns, its pitch the current length over the turns, its end turns
  tapering onto the attachment points with no straight leg (issue 0002:
  mk2's coil was drawn outside its strings, its legs read as hinges).
  Without sizes, the coil is the viewer's own (1 % of the scene's size,
  not of the length it was laid at), and the hover says the size is the
  viewer's. The width control reads "drawn N× its diameter", 1× by
  default; it widens springs too, and the card says so when it is not 1×.
- **Colours from the scene.** A body is drawn in its colour, or by its
  kind; a spring in its colour, or the magenta. Cables stay coloured by
  tension unless the View's "colour cables by" says scene (the route's
  grey where a cable has none); a scene alone draws its cables in their
  colours. The column's swatches, the hover and the CSV headers name the
  colour and where it came from. The marks drawn over an element
  (selection, hover, event) are measured on the colour it is drawn in,
  in both themes, over a grid of 4096 colours and the tension's scale.
  Where no step of the theme's mark shows, it falls back to the first of
  a fixed list (the theme's mark, ink, paper, the event colour, then
  `#ff0000`) that stands off both the element and the background. The
  exceptions are the known limits below.

### The camera (rung F.2)

- **The wheel's zoom no longer stalls.** Every zoom (the keys, the
  wheel, a pinch and the middle-drag) takes its step from `camera.ts`'s
  `zoomStep`, which carries the target forward at the inner bound. The
  vendored OrbitControls' clamp had moved the camera 0 there.
  `camera.spec.ts` scrolls 50 notches past the bound and sees the camera
  move at every notch (0 travel on r160's controls).
- **The pan no longer crawls.** A pan or a zoom toward the pointer over
  a surface takes its depth from the hover's pick, so the grabbed point
  stays under the pointer (181 px behind it after a deep zoom on r160's
  controls). The middle-drag closes on the grabbed part at the drag's
  rate. With nothing under the pointer, the controls behave as before.
  The vendored file's patches are marked and named in `vendor/README.md`.
  The home view and the standard views did not move.

### The ladder cases as examples (rung F.1)

- `examples/ladders/` holds every case under `tests/ladders/`, 14 of them,
  each a scene with its run beside it. `tools/run_examples.sh` packs
  each `<case>.iscene` from the case's `scene.json`, which stays the one
  copy anyone edits, and runs it from inside the folder with the case's
  own flags (`spring_stop`'s `--no-check`). `files.rs` holds each pack to
  its case byte for byte (the stamp masked), each run to the binary with
  the same ignored fields, and each one opening in the viewer.
  `examples/README.md` has a row per case, its sizes and counts held to
  the files.
- `tools/pack_examples.sh` carries the folder, and refuses a ladder scene
  without its run or a case without its scene. The examples archive is
  839,909 B at the close, against 1.6.0's 170,389 B.

### The protocol's two parameters (rung F.4)

Both are additions within protocol 1, written into `ui/PROTOCOL.md`,
refused by name, bounded and fuzzed. Without them, every answer is byte
for byte 1.6.0's.

- **`springs=1` on `/api/turns`**: each spring's force and length a
  frame, from `tendon.npz`'s `spring_force` and `spring_length` matched
  by `meta.springs`, counted in the turns' cap.
- **`looks=1` on `/api/run` and `/api/nodes`**: the scene's `color` on
  each body and cable, and a spring's `diameter`, `wire_diameter`,
  `turns` and `color` (null where the scene gives none).

The `npz` and `api` fuzz targets and the scene corpora were seeded with
them, and `STABILITY.md`'s rows name them.

### The close (rung F.10)

- The version is 1.7.0 (the workspace, `Cargo.lock` and
  `fuzz/Cargo.lock`, by `cargo update --workspace --offline`). README's
  release names are 1.7.0's.
- The five examples were packed again, and `tools/run_examples.sh` wrote
  every run and ladder scene after the bump. 33 of the 33 files it
  writes moved, by their version stamp alone, 19 runs of 792,471 B together; a second
  run moved 0 of 33.
- `docs/cli.md` was regenerated. `ui/README.md` (and `docs/viewer.md`)
  names the one exception to "measured on the colour the element is
  drawn in": a spring selected and hovered at once. The release's docs
  archive is packed by `tools/pack_docs.sh` from the regenerated pages.

### What moved

No golden byte. `regen-golden --rung F.10 --dry-run` at 79f2310f, the
batch's last commit before the version bump, printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 5c2a8c3bf4a0, new 79f2310f01de)
  moved: 0 of 32 files
```

(The last line is the smoke subset's.) A scene's version written moves
only for a scene that gives a spring's size or a colour. `involve limits`
gained two keys (`design.spring_end_coils`, `design.spring_wire_share`);
none was renamed or dropped.

### Known limits

The owner ruled at F.9 (2026-11-20) to ship these and leave the
stronger guarantee, every mark standing off every colour in every state,
to a later goal:

- **A selected spring's outline can be faint while the pointer is on
  it.** Clicking a spring selects it, and since the pointer is still on
  the spring, the spring is drawn in its hover colour too. The selection
  outline round it is measured against the spring's own colour, not the
  hover colour, so it can be hard to see: on the default magenta, in the
  light theme, with the spring drawn thin, it stands ΔE 10.6 off the
  coil, under the 20 the other marks keep. Move the pointer off the
  spring and the outline shows as measured.
- **A coloured body's highlighted edges can vanish into the
  background.** When a body is hovered or selected, its edges are
  chosen to stand out from the body, but they are not checked against
  the background. On a body coloured near the background's opposite,
  the edges can merge with the background: a `#00ddee` body gets black
  edges, invisible against the dark theme's black. Of the 6345 colours
  tested, 1272 fall under 3:1 against the dark background and 2511
  against the light one. The selection box round a body is checked
  against both and stays visible.
- The mark on a hovered cable or spring is measured on its colour as
  given, opaque, not on its blend.
- The marks leave no margin for the canvas's 8-bit blend: 168 dark and
  157 light line marks come under 20 by less than 0.2 once the blend is
  rounded to 1/255.

## 1.6.0 - the spring (tag `involve-v1.6.0`, 2026-11-18)

The batch "the spring" (rungs E.1-E.5): the first capability to enter by
the ladder method 1.4.0 built (`CONTRIBUTING.md`, "Adding a capability"),
for the lightsaber's blade carriage (a return spring and a preloaded
latch), and because a spring is the smallest law that crosses every
layer: model, solver, monitors, outputs, design check, viewer, docs,
fuzz and STABILITY. A capability release: a scene gains
`tendons.springs[]`, and a scene with a spring is written as version 4.
No golden byte moved (no golden scene has a spring); a scene written for
1.5.0 reads and writes back to its own bytes and runs the same. The 150
frozen viewer responses hold; the new data is a new parameter. No
dependency was added or moved. The integrator did not change: its
measured loss on the spring cases is below, the input to deciding
whether the next batch changes it.

### The harness's three needs (rung E.1)

- **The damped catch's stick/slip stall** (goal-v1.4.0's red rung): at
  2 ms damping the step halved without end at h / 2 where a split landed
  on the slide's stick/slip switch. A slipping slide's friction row now
  carries its bound's derivative, mu |f_perp| through the cords' dP/dq
  and dP/ds; `damped_catch` runs at 2 ms at h, h / 2 and h / 4 and is no
  longer ignored. The slip row's unit test derives its difference from
  the scene's constants, mu (e.u) EA (h + damping) / L0 (u.a), against
  the central difference.
- **A static tier**: a case with no ratio, its equilibrium held to
  `newton_tol` after settling (`static_incline`).
- **A hinge in the invariance tier** (`hinge_lever`): `Q`, `W`, `angle`
  and `reaction` compared under the three rigid motions, the hinge's
  inertia about its axis and its cords' least moment arm in `bounds()`.

### The spring (rungs E.2 and E.3)

- **The scene field** `tendons.springs[]`: two bodies' points, or a
  body's and the world's; `stiffness` k, `damping` c, a `preload` or a
  `rest_length`, and an optional travel `min_length` to `max_length`.
  The reader refuses by name an unknown field or body, a stiffness not
  positive, a damping below zero, a preload with a rest length, a name
  given twice, and a travel whose shortest is not under its longest.
  `springs_leave_every_scene_before_them_byte_identical` reads and
  writes every golden and smoke scene back to its own bytes.
- **The five ladder cases**, red before the law (`tests/ladders/`):
  preloaded equilibrium (static and invariance), natural frequency and
  damped decay (`spring_ring`), in series with a cord (the two-mass
  quartic), against a stop (static, its balance the fall's energy), and
  slip under Coulomb friction (backward Euler's half-swing recurrence;
  convergence and energy). Each derivation is its case's doc comment
  and every tolerance is derived.
- **The law in the step**: P = k (L - L0) + c dL/dt along the line
  between its ends, in the momentum rows (Gauss-Newton k + c / h), in the
  bodies' force and the slide friction bound's derivative; its stored
  energy in `elastic`, its damper's c dL^2 / h in `damp`. A spring with
  no rest length or no line is refused (65); one whose ends pass through
  each other stops the run naming it (1). The five cases pass in every
  tier; a scene without springs runs none of it.
- **The slice** (E.3): a scene with a spring is written as
  `involve_scene` 4 (the reader takes 1 to 4); `tendon.npz` gains
  `spring_force` and `spring_length` (frames x springs, named by the
  meta's `springs`) on a run with a spring only; the run's
  `spring_travel` event (edge-triggered, a spring leaving its travel);
  the design check's `spring` class (REFUSE a spring beyond its travel at
  rest or at a pose of the stroke); the viewer's `/api/nodes?springs=1`
  (the springs as a last field, refused by name, capped at
  `TURNS_VALUES_MAX` values, fuzzed by the `api` target) and the app's
  coil, named under the pointer with k, its length and k (L - L0)
  (`e2e/spring.spec.ts`, both themes and 360 px, the view held);
  `docs/model.md`'s Springs section, `docs/scene-format.md`,
  `docs/outputs.md`, `docs/examples/10-spring` (a carriage pulled out
  against a preloaded return spring); the fuzz corpora grown; the
  STABILITY rows. `fail_well`'s memory estimate counts the springs' two
  lists: a frame's tendon arrays are 824 B, 2 x 24 B over 1.5.0's 776 B.
- E.3 also made view.spec's `settled()` count frames drawn, not wall
  time (a host at load 22 to 30 drew 13 frames a second and test 11
  timed out): still over 9 frames, within 720.

### A run beside every example (rung E.4)

- `examples/` holds each scene's run, `NAME.isim` beside `NAME.iscene`,
  so a reader opens a run in the viewer without running anything.
  `tools/run_examples.sh` is their one writer; `files.rs` fails when a
  committed run is not what the binary writes from its scene (the
  writer's version and summary.md's timing masked, as the goldens mask
  them), when the runs pass 10 MB together, or when one does not open
  in `involve view`. `tools/pack_examples.sh` refuses a scene without
  its run (66). README's step 3 and `examples/README.md` give the rerun
  (`involve run NAME.iscene --force` inside the folder), whose bytes
  are the shipped run's but for its timing.

### The close (rung E.5)

- **The release body.** 1.5.0's publish job sent the whole CHANGELOG,
  132,359 characters, as the release body and GitHub refused it ("body
  is too long", HTTP 422, over its 125,000 characters); every build job
  had passed, and 1.5.0 was published by hand from that run's artifacts
  with its section alone. The publish job now sends the version's own
  section, cut by `tools/release_notes.sh` (the heading `## VERSION - `
  to the next `## `, parse-changelog's rule), which refuses by name (65)
  a section that is missing, empty or over the limit, in characters.
  The fast tier runs it on the workspace's version
  (`crates/involve/tests/release_notes.rs`), so the gate fails before a
  tag can. It cuts 1.5.0's section as 9,708 characters.
- **E.3's three limits**: a spring's `stiffness` and `damping` are
  bounded (`STIFFNESS` above 0 to 1e9 N/m, `SPRING_DAMPING` 0 to 1e6
  N s/m, `validate::LIMITS` now 48, two keys appended to `involve
  limits`); the spring class has its `tests/design` pair
  (`spring/past`, a lay 10 um over its `max_length`, REFUSE;
  `spring/within`, 10 um under, none). The third is a known limit
  below.
- **The smoke subset grows by one spring run**, `tests/smoke/T1/spring`
  (`docs/examples/10-spring`'s scene in Involve's written form), its
  four files written by `regen-golden`. It is not a golden run, so the
  smoke subset is the spring's one frozen run, and every platform's CI
  job holds it to the tolerances (`platform.rs`, eight runs).
- **The examples name the release**: packed again and their runs
  rewritten by `tools/run_examples.sh` after the version bump (each
  scene differs from 1.5.0's only in its manifest's version stamp, each
  run only in the fields E.4's staleness test masks: the version stamps
  and summary.md's timing);
  `every_shipped_example_names_this_release` fails when a shipped
  `.iscene` or `.isim` names another version.
- The version is 1.6.0 (the workspace, `Cargo.lock`, `fuzz/Cargo.lock`);
  `docs/cli.md`, `docs/limits.md` and `docs/scene-format.md` are
  regenerated; README's release names are 1.6.0's.

### The method's loss on springs (the integrator decision's input)

Backward Euler's unbooked loss is the energy record's `balance` (1.4.0's
"Energy"). `ladders.rs`'s `the_method_loss_on_the_spring_cases` walks
the five cases at their step and at half of it and prints the last
frame's balance; a first-order loss halves with the step, and the test
holds B(h) / B(h/2) within 2 (1 -+ `ORDER_BAND`) / (1 -+ `ORDER_BAND` /
2), 1.7778 to 2.1818, on every case but the stop. Its print at the close:

```
case                h (s)   scale (J)    B(h) (J)  B(h/2) (J)  B(h)/scale   B(h/2)/sc   ratio       R (J)
spring_preload     1.0e-4   1.0179e-2   3.8467e-6   1.9257e-6    3.779e-4    1.892e-4   1.998    4.644e-9
spring_ring        1.0e-4   5.0000e-4   1.2182e-5   6.1695e-6    2.436e-2    1.234e-2   1.975    1.565e-7
spring_cord        1.0e-4   1.2057e-3   3.5943e-6   1.8226e-6    2.981e-3    1.512e-3   1.972    5.082e-8
spring_stop        1.0e-4   7.8480e-3   4.6480e-3   4.6480e-3    5.923e-1    5.923e-1   1.000    4.648e-3
spring_slip        1.0e-4   1.5590e-2   1.4884e-4   7.4857e-5    9.547e-3    4.802e-3   1.988    8.715e-7
```

Read: the loss is the step's, first order (ratios 1.972 to 1.998), and
largest where the spring rings: `spring_ring` loses 2.4 % of its energy
scale over its 0.25 s at h = 0.1 ms, beside its damper's own booked
loss. On a lightly damped spring that rings for long (the blade's return
spring after a strike) the method's damping adds to the physical one in
proportion to h w^2 T. `spring_stop`'s loss is its catch (the energy the
fall took that nothing books, R = B at any step), not the method's. The
energy walk over every ladder case holds all five within the bound
(worst share 0.258, `spring_stop`).

### What moved

No golden byte. `regen-golden --rung E.5` at the commit that added the
spring run's scene printed:

```
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 801638c6e059, new 5c2a8c3bf4a0)
  T1/spring                    (no previous outputs)  steps 10000, halved 0, Newton 11471
  moved: 0 of 32 files
```

It wrote the spring run's four files, the digests file's `binary_commit`
and the manifest's bookkeeping line; the seven other smoke runs' 28
files did not move. A scene's version written moves only for a scene
with a spring; `tendon.npz`'s members only on a run with one. `involve
limits` gained two keys (`scene_bounds.STIFFNESS`,
`scene_bounds.SPRING_DAMPING`), none renamed or dropped.

### Known limits

- **A version-3 scene that carries springs is read, not refused** (E.3):
  a file stating 3 with springs is read and written as 4. The five ladder scenes and their fuzz seeds state 3 with
  springs; no release ever wrote one, so nothing a user holds is read
  differently, but a version 3 file is not a promise that it has no
  spring.
- The model does not hold a spring to its travel: the design check
  refuses one beyond it and a run reports `spring_travel` and goes on.
  The check poses the drives alone, so a spring on an undriven joint is
  judged as laid.
- A spring has no contact at zero length: its ends passing through each
  other stops the run.
- The method's loss on a ringing spring is first order in the step
  (above); the integrator is unchanged.
- The release body's limit is checked in characters as GitHub counts
  them; 1.5.0's section cuts to 9,708 characters, where the owner's
  hand-published body was 9,762. The section's text is the same at the
  tag and now and its bounds are the ruling's (the heading to the next),
  so the 54 characters are not the rule's; what the published body
  carried beyond the section is not in the repository to compare.

## 1.5.0 - the run file, the cable and the camera (tag `involve-v1.5.0`, 2026-11-18)

The batch "the run file, the cable and the camera" (rungs B.1-B.5): three
of the maintainer's notes from using 1.4.0 on a real mechanism, and two
faults 1.4.1's release showed in CI. A behaviour release: a loose scene
now runs with no `--out` (an exit status moves, below), and the viewer
draws a cable and turns the view differently. No golden byte moved, no
scene field was added: a scene written for 1.4.1 runs under 1.5.0 and
means the same. The protocol (its page changed in words only) and the
150 frozen viewer responses did not move; no dependency was added or
moved.

### A run writes an `.isim` by default (rung B.1)

- **`involve run scene.json`, or `involve run folder/` holding one, with
  no `--out`** now runs into `NAME.isim` in the scene file's folder,
  `NAME` as `involve pack` names a scene: the file's name without
  `.json`, or its folder's for a file named `scene.json`
  (`wheel/scene.json` writes `wheel/wheel.isim`). 1.4.1 refused it with
  64 and wrote nothing. Several loose scenes each get theirs; two that
  would write one file are refused (64).
- **An existing `NAME.isim` is refused (74)** and nothing is written,
  unless `--force`, as an existing `.isim` already was.
- **The exit statuses that move**: a loose scene with no `--out`, 64
  before, is now a run (0, or the run's own status); a loose scene that
  does not exist, with no `--out`, was 64 (the missing `--out` was seen
  first) and is now 74, the read's refusal, as it already was with
  `--out`. Nothing else: an `x.iscene` input, an `x.isim` input (which
  still needs `--out`, refused 64 without it) and every `--out` form
  write what 1.4.1 wrote, compared file by file on the same scene (52
  files, none differing but `summary.md`'s wall-time line) and held by
  `crates/involve/tests/files.rs`.
- The help, `docs/cli.md`, README's "What a run does" and its one-file
  section, `docs/outputs.md` and `docs/building-scenes.md` say the new
  rule; `the_words_say_where_a_run_goes` fails if a page states 1.4.1's
  refusal or loses the new sentence.

### One colour and one diameter a cable (rung B.2)

- **A cable is drawn at one colour along its whole length**: its largest
  segment tension that frame, on the run's one fixed scale (the scale,
  its ramp, its slack threshold and its per-run maximum did not change).
  1.4.1 coloured each segment by its own tension, so a cord that loses
  most of its tension over a string of wraps changed colour along its
  length: in the exhibit that prompted this, the long cables' tension
  fell by a median 65 to 73 % from end to end. Slack is drawn only when
  every free segment is slack. The turns wound on a drum take the
  cable's colour; the "stored" colour (1.1.0's) is kept for a cable
  wholly wound. `ui/src/tension.ts`'s `cableLook` is the rule, tested in
  `tension.test.ts`.
- **One diameter**: the cable's own, the on-screen minimum (`cordRadius`)
  applied to the whole cable, never a segment at a time; a slack cable
  is no longer drawn at 0.6 of it. `tube.ts`'s `addCable` draws one
  colour and one ring radius, `tube.test.ts` reads the radius back off
  the arrays.
- **The pointer still reads each segment's own tension**, with the
  cable's largest beside it. The legend gains one line, "each cable at
  its largest tension now", the full wording its tooltip (one line: the
  View column has no height to spare for more at 1400 x 860 with the
  faults run's six events listed).
- `e2e/rope.spec.ts` reads every frame's uploaded tube and line arrays
  back, for the fixtures, every shipped example and the docs scenes, and
  holds each cable to one colour (the scale's for its peak, checked
  against `tendon.npz`) and one ring radius. Three rope screenshot
  baselines moved as a named change: `via-corner` and `via-fillet` (the
  slack fold cord at its own diameter; 3,535 and 4,345 of 57,600 pixels
  past a tenth) and `relay-wrap` (bytes only). The viewer's guide and
  `ui/PROTOCOL.md` say the new drawing (rung B.5).

### The camera (rung B.3)

- **A pivot the user fixes.** A double-click (a double tap) on a body or
  a cord fixes the point the view turns about, at the surface point
  under the pointer (on a cord, on the pointer's ray at the cord's
  depth), shown by a ring while the view turns; a double-click on empty
  space, or Reset view, returns it to the model's centre, where a loaded
  run starts. The view turns about it wherever a pan moved the target:
  the camera and its target turn rigidly about the pivot (`camera.ts`'s
  `orbitAbout`, held by vitest to under 1e-6 px through turns to both
  poles), so the pivot keeps its pixel. 1.4.1 turned about the
  orbit target, which a pan moved.
- **Two mouse schemes in Settings (View, Mouse)**: Involve's, the
  default, which are 1.4.1's bindings, and Fusion 360's (middle-drag
  pans, Shift and middle-drag orbits, the wheel zooms to the cursor, the
  left button chooses a body). Every binding, each button with and
  without Shift, Ctrl or Cmd, is a row of `keys.ts`'s table, which the
  Settings help and README are held to word for word. Changing the
  scheme moves nothing on the screen (the no-shift test, run with each).
- Prior art, borrowed: SolidWorks' and Fusion 360's fixed centre set on
  the model with empty space returning the model's centre (here a
  double-click, since a click already chooses a body); Fusion 360's
  bindings; camera-controls' bindings as a table and its rule that fixing
  a point moves nothing. Not taken: Blender's and Onshape's per-drag
  pivot (the point is the user's to fix), TrackballControls (it rolls the
  picture). three's vendored `OrbitControls` (r160) is kept, with two
  marked patches that hand its turn to the pivot; no dependency was
  added.

### CI's two faults from 1.4.1 (rung B.4)

- **The timing bound.** On 1.4.1's tag run (44239781516)
  `bodies_declared_and_never_sent_hold_no_worker` took 16.4 s against an
  8 s bound, while main's run of the same commit took about 2 s: a slow
  runner, not the server. The bound is now derived from what the server
  is configured to do: 40 connections that never send their bodies held
  one after another for `min(head, drain)` each would take 40 s; the test
  fails at three quarters of that, 30 s (1.8 times the slow runner's),
  and asserts the bound stays at least 20 times either timeout.
  `quick()` pins one decimation slot so the workers are 17 on every
  host. Every other time bound in `crates/viewer/tests/http_limits.rs`
  is derived the same way from a configured time or named as a give-up
  with its reason; the cap test polls instead of sleeping 200 ms.
- **The fetch of the reference set.** The scheduled full tier of
  2026-11-16 (43869768147) failed at the fetch: it asked the latest
  release for an `involve-reference-*.tar.zst`, and no release carries
  one. `tools/fetch_reference.sh` now takes the assets of the newest
  release that has them and fails by name when none has (since rung B.5
  a failing `gh` call stops it with `gh`'s message instead of reading as
  "none carries"). `tools/pack_reference.sh` splits an archive over
  GitHub's 2 GiB asset limit into numbered parts and checks they re-join
  to its sha256; `tools/check_reference.sh --from` joins them, checks the
  digest and unpacks `reference/`. The set as it is (1,821 files,
  2,850,034,725 bytes) packs to 550,878,841 bytes, one file. README's
  "The reference set" says how the asset reaches a release: the
  maintainer packs and uploads it by hand, and CI's publish job carries
  the newest release's reference assets to each later one.

### The release (rung B.5)

- The version is 1.5.0 (the workspace, `Cargo.lock`, `fuzz/Cargo.lock`).
  The five shipped examples are packed again by 1.5.0: each differs from
  1.4.1's only in its manifest's `involve` stamp. `docs/cli.md`,
  `docs/viewer.md` and `docs/protocol.md` are regenerated. README's
  release names are 1.5.0's.
- The pages B.2 left describing the old drawing (`ui/README.md`'s "Using
  the viewer" and its `docs/viewer.md`, `ui/PROTOCOL.md` and its
  `docs/protocol.md`) say one colour a cable; the testkit's message for
  a missing reference set and `CONTRIBUTING.md` name the fetch.

### What moved

No golden byte: `regen-golden --dry-run` at the release commit moved 0
of 232 golden files and 0 of 28 smoke files (the version stamp in
`trajectory.npz`'s meta is masked by every comparison of frozen
outputs, rung C.3 of 1.4.0).

### Known limits

- The stored colour is drawn only for a cable wholly wound on a drum,
  and no run in the test suite or the reference set has one, so it is
  held by `cableLook`'s vitest and by the legend's swatch (at least 20
  apart in CIEDE2000 from every other swatch), not by a drawn pixel.
- The legend's cable line must stay one line: with the faults run's six
  events the View column has no pixel to spare at 1400 x 860
  (`e2e/rope.spec.ts` fails if the line wraps).
- The pivot is a world point, not attached to the body or cord it was
  picked on, and not kept across a reload. A view restored from the
  view memory may look away from the model's centre and still turns
  about it. On a cord the pivot is at the cord's centre line, at most
  its drawn radius behind the tube's surface.
- A double-click is two clicks within 500 ms and 10 px (`DOUBLE_MS`,
  `DOUBLE_PX` in `keys.ts`), not the system's setting; there is none
  while the ruler is out. Touch is the same in both schemes.
- `tools/fetch_reference.sh` looks at the newest 100 releases. Until
  the maintainer attaches a packed reference set to a release, the
  scheduled full tier stops at the fetch, saying so.

## 1.4.1 - the public repository standing alone (tag `involve-v1.4.1`, 2026-11-17)

The batch "the public repository standing alone" (rungs A.1, A.2): a
patch of words, ignore rules and the move of text between documents, so
that the repository reads as a program a stranger can build, test,
contribute to and release from its own files, whatever tools they use.
No code path changed, no output byte moved, no scene field was added:
a scene written for 1.4.0 runs under 1.4.1 and means the same. The
protocol and the 150 frozen viewer responses did not move.

### What moved where (rung A.1)

- **`CLAUDE.md` is gone.** It was written for one assistant's harness.
  Its "Building and testing" commands and the toolchain note are now
  `CONTRIBUTING.md`'s "Building and testing"; its fourteen ground rules
  are `CONTRIBUTING.md`'s "Ground rules", each one line with its
  example. Its notes on one development machine (its Nix channel, its
  GPU container, its editor, a folder of sibling checkouts) left the
  repository. `CONTRIBUTING.md` says the repository carries no agent
  configuration on purpose: an assistant's instructions belong in the
  contributor's own tooling.
- **`.gitignore`** lost the rules for `GOAL.md`, `NEXT-GOAL.md` and
  `agents/`, the working plan and pipeline folder of earlier batches,
  none of which is in the tree. `/.external/` (an optional folder of
  sibling tooling that nothing in the repository reads) and the GPU
  compose files stay ignored, their comments rewritten for a stranger.
- **Citations a reader could not follow.** Comments, `STABILITY.md`,
  `CONTRIBUTING.md`, the docs pages, the crates' `description`s, the
  reference manifest's texts and `deny.toml`'s reasons cited `GOAL.md`,
  `RUST-GOAL.md`, `NEXT-GOAL.md`, `agents/`, `out/next/` or `.external/`.
  Each now names the rung and its release (`rung V.7, 1.0.0`), the
  section of this file that holds the fact, or a commit of the public
  history. A scratch path a comment once named (a probe under a working
  folder) is gone, and the result it quoted stays as the record. This
  file's opening gained the table above: each rung letter's batch, its
  release and where its design record is (the GOAL file in history up to
  1.3.0, the section here for phase R, 1.3.1 and from 1.4.0 on). The
  1.4.0 section gained the catch term's factor of three, which
  `crates/involve/tests/ladders.rs` cites.
- **`README.md`** gained "How this is developed": goals by release, a
  ladder of cases first, verification by someone who did not build the
  rung, and the record in each release's section here. Its layout table
  names `CONTRIBUTING.md` and `tests/runtimes.csv`, and
  `tests/runtimes.csv` gained a header saying what its columns are.
- **`tools/fuzz.sh`** checks its `cd` (`|| exit 1`, shellcheck's
  SC2164), the one line of a script that changed.

The text that moved into generated or tested files moved with its
generator: `tests/limits_keys.txt`'s header comes from
`crates/involve/tests/limits.rs`, which now cites rung M.4a of 1.2.0.

### The release (rung A.2)

- The version is 1.4.1 (the workspace, `Cargo.lock`, `fuzz/Cargo.lock`).
  The five shipped examples are packed again by 1.4.1: each differs from
  1.4.0's only in its manifest's `involve` stamp. `docs/cli.md` is
  regenerated (`tools/gen_format_docs.sh`): the version in two lines.
  README's release names are 1.4.1's.
- The last verifier's notes on A.1's words: `CONTRIBUTING.md`'s opening
  said the CHANGELOG table gives each batch's plan, and now says its
  design record; `tests/budgets.toml`'s C.2 comment said 1.4.0's section
  holds its numbers, and now says where each is: the counts in "The
  budgets re-based", the Newton iterations in C.3's print, and the binary
  before the swap with its margins in the comment alone;
  README's test block now names CI's nightly rustfmt and gives the fast
  tier's time as a minute or two, as `CONTRIBUTING.md` does.

### What moved

No golden byte: the version stamp in `trajectory.npz`'s meta is masked
by every comparison of frozen outputs (rung C.3, 1.4.0), so the bump
moves no digest and no smoke file.

## 1.4.0 - the clean-up before the ladders (tag `involve-v1.4.0`, 2026-11-15)

The batch "the clean-up before the ladders" (goal-v1.4.0, rungs C.1-C.5):
the things built for the port and no longer earning their place taken
out, the things a ladder of known answers needs built, on cords, so the
next batch's springs arrive into a working harness. The Newton
direction's arithmetic changed, so golden bytes moved (27 of 58 runs,
below): a behaviour release. No scene field changed: a scene written for
1.3.1 runs under 1.4.0 and means the same. The protocol and the 150
frozen viewer responses did not move.

### CI green on the runner (rung C.1)

- **The descriptor test.** CI's fast tier had failed on every push since
  `involve-v1.0.0` but four (runs 43464688464 on main and 43464691532 on
  the tag `involve-v1.1.0`, whose Windows build then failed; 43763973758
  on the tag `involve-v1.3.0`, whose fast-tier job passed inside a run
  cancelled by its macOS build; and 43766593036 on C.1's first
  diagnostic commit), in `a_server_out_of_descriptors_waits_and_answers_when_they_are_free`.
  GitHub's runner hands its children a pipe pair at descriptors 142 and
  145; the test counted its `ulimit -n` from the highest open
  descriptor, so "24 spare" became a limit of 170 and the server took all
  64 connections and answered the 64th in milliseconds. The test's shell
  now closes every descriptor it inherited above stderr before `ulimit`,
  so the limit is exactly 3 + free; the assertions are unchanged. The
  goal file's hypothesis (the odd count's churn) was refuted by the
  runner's own timing: the failure came 20 ms in, at the even count.
- **The Windows trajectory meta.** `platform.rs` compared the meta to the
  bit and Windows differed in `cables[].s`, the cables' rest arc lengths,
  by 3.2e-18 m, the MSVC runtime's last bit (not a path separator, the
  other hypothesis). The meta is now compared key by key, floats at the
  coordinate tolerance, the failing key named, still to the bit on
  x86-64 Linux; a six-case self-test.
- The runner: the fast tier green three times in a row (runs 43768294757,
  43768305159, 43771250801); the build matrix's x86-64 and arm64 Linux
  (7 of 7 smoke runs to the bit) and Windows (7 of 7 within the
  tolerances, 3 to the bit) green; macOS refused by GitHub before it
  starts (the `macos-14` label, "macos-14-arm64-us-xl"). `STABILITY.md`'s
  platform rows say what the runner showed.

### The Newton direction in Involve's own arithmetic (rung C.2, C.2b)

- **A fuzz slow path, first.** CI's `scene_mutate` timed out on
  r4_broken with a cord's `EA` at 1e6 N: a 0.14 mm segment whose tension
  resolves to `EA / L0` ulp(s) = 2e-7 N, twenty times `newton_tol`, sent
  every step down the whole halving tree (2 ms of scene in 61 s). A step
  whose taut segment cannot resolve finer than `newton_tol` is now
  accepted at float64's floor at its own size: 0.23 s; no array of the
  1,576 measured runs moved. New telemetry: `solver.stall`.
- **The split's locate at a kink** (1.3.1's one deferred fix). Where a
  node holds a segment at its rest length the strain has a kink the
  quadratic cannot aim at: of 1.3.1's 3,459 splits, 600 ended at the cap
  (8 solves) and 596 with the bracket wider than `split_tol`, up to 0.032
  of the step. The locate now aims by the
  taut side's secant where the slack side is flat, steps its aim off
  eight times farther each solve on one side, and bisects wherever two
  solves did not together halve the bracket. Any three solves halve it
  (proved against an adversary in `the_locate_halves_its_bracket_in_any_three_solves`),
  so `solver.split_iters` is derived, 3 ceil(log2(1 / split_tol)) = 60
  (C.2 first said 42 from a wrong guarantee; its verifier found it). On
  the v1.5 sweeps: 0 of 3,289 splits at the cap or wider than
  `split_tol`, at most 37 solves; no golden moved. Outside the golden
  set the locate fix moved 1,005 of the 1,576 runs it was measured on,
  as P.3's locate moved 1,019 of 1,571 (the docs examples 4 of 21, the
  hangs 60 of 60, S.1's stress cords 142 of 300, S.2's sweeps 799 of
  1,132; the goldens and the shipped examples none): the docs examples
  by at most 1.4e-8 N and 7e-13 m, sweep tensions by up to 0.28 N
  (`s2/11_0.01_0.004`), one stop force by 29.5 N at single frames
  (`s2/44_0.01_0.004`), positions by up to 2.2e-5 m; every exit status
  and outcome line the same.
- **The LU.** `linalg.rs` factors with the textbook partial-pivot LU (the
  largest magnitude in the column, row-major, a zero multiplier skipped,
  no blocking, no `mul_add`) and the step's products and dots are plain
  loops summed in one stated order. `openblas.rs` (851 lines, OpenBLAS
  0.3.29's Haswell kernels operation for operation), `lu_oracle.rs` and
  `reference/oracles/lu` (17,898,295 bytes) are gone, and with them the
  rule that no compiler may contract the factor's arithmetic. The
  `SINGULAR_PIVOT` ratio and the least-norm fallback keep their meaning;
  nalgebra's SVD (pinned) is that fallback only. The decision rule,
  written before the swap: (a) every analytic test passes: held; (b)
  every golden run, docs example and shipped example within
  `platform.rs`'s tolerances of 1.3.1: held on T1, T2, the docs and the
  examples, and failed on seven mk2 L5 runs:

  | run | q (rad or m) | tension (N) | steps, halvings, Newton (1.3.1, 1.4.0) |
  |---|---|---|---|
  | cycles3 | 2.6e-3 | 0.282 | 16283, 32, 47725 / 16280, 29, 47798 |
  | sweep_mu0.11 | 1.6e-4 | 6.5e-3 | 10853, 8 / 10852, 7 |
  | sweep_mu0.15 | 1.4e-4 | 5.9e-3 | 10854, 9 / 10855, 10 |
  | push_lock_shim | 9.5e-8 | 2.7e-3 | 3464, 6 / 3465, 7 |
  | cycles3_h0.5ms | 7.4e-11 | 1.3e-5 | 32503, 1 / 32502, 0 |
  | cycle_h0.5ms | 2.6e-12 | 1.9e-7 (1.13 of its tolerance) | equal |
  | sweep_mu0.12 | 6.5e-11 | 5.3e-8 (1.35) | 10853, 8 / 10854, 9 |

  Each agrees with 1.3.1 to about 1e-11 until one discrete decision; a
  one-to-six-ulp change of one body's mass on 1.4.0's own binary
  reproduces 1.3.1's difference exactly (cycles3, sweep_mu0.11), so the
  seven lie inside their own last-bit envelope, and no arithmetic short
  of OpenBLAS's exact bits meets (b) on mk2. The owner ruled (b) met on
  T1, T2, the docs and the examples, mk2 judged by level 5's 42 tests
  with that evidence. (c) the halvings and Newton iterations over the 58
  goldens and the S.1 and S.2 sweeps, within 2 %:

  | | 1.3.1 | 1.4.0 | change |
  |---|---|---|---|
  | halvings | 234 | 227 | -3.0 % |
  | Newton iterations | 70,221,819 | 70,308,984 | +0.12 % |

- **The budgets re-based** (`tests/budgets.toml`, at d4a8b488): r4's
  stroke 7.871 G instructions to 6.057 G (-23.0 %), with its checks
  8.035 G to 6.222 G (-22.6 %), mk2's cycle to 2.6 s 27.919 G to
  20.466 G (-26.7 %): the textbook elimination skips the zero
  multipliers of the step's sparse Jacobian that the blocked kernels
  multiplied through, and mk2's cycle takes fewer least-norm directions
  (155 to 79). The x86-64-v3 baseline now buys speed only: at v2 the 58
  goldens are the same bits, at 6 to 9 % more instructions and 2.8 %
  more wall time on the L5 cycle (`.cargo/config.toml`, README).

### One writer and the tool that writes it (rung C.3)

- **`regen-golden`** (`tools/golden`, crate `involve-golden`): the golden
  digests' one definition, shared by `golden.rs` and the tool, which runs
  the 58 golden runs and the seven smoke runs with the release binary
  built from HEAD (a dirty tree or another binary refused), prints per run
  the files that moved, `q`'s and `tension`'s largest change and the
  steps, halvings and Newton iterations before and after, and writes the
  digests, the smoke files and the manifest's bookkeeping line
  (`--dry-run` writes nothing). From C.5 it writes only the smoke files
  whose digest moved, and nothing when nothing moved (C.3's verifier: a
  regeneration that moved nothing rewrote every smoke summary's wall
  time). Rust, not a script, so the digest cannot have two definitions.
- **One writer.** Every file a test compares bytes against is written by
  Involve: the smoke subset by the binary (the Python provenance and the
  hand edit to its summaries gone), `writer_version` and its hidden hook
  `INVOLVE_TEST_WRITER_VERSION` removed, and trajectory.npz digested over
  its members with the meta's writer version masked, so a version bump
  moves no golden (proved with a 1.4.0-stamped binary before the bump: 0
  of 232 files).
- **The golden check in the fast tier.** The 58 scenes and the 25 meshes
  they name, 20,422,724 bytes (under the owner's 25 MB), are under
  `tests/golden/`, and `the_golden_runs_are_the_golden_digests` runs on
  every push: 28 s here, 125.6 s on the runner (the fast-tier job 6m56s
  to 8m48s).
- **The reference set pruned** to what is read: 2,117 files and
  3,029,617,742 bytes to 1,821 and 2,850,034,725 (the 58 runs' 232 output
  files, 35 `expected.json` no test reads, T2's `check/`, the Python
  engine's 25 guide caches); `oracles/geom`, `oracles/scene`,
  `oracles/check` and all 592 files of `oracles/sources` kept as
  regression fixtures (no closed form covers mesh queries), `V` kept for
  the viewer's frozen responses. `tools/check_reference.sh --prune`
  deletes what the manifest does not list; CI's full job runs it.
- **The LU's own unit tests** (C.2's verifier): a 3x3 that pivots twice
  against its hand factor to the bit, singular and non-finite matrices
  refused, 200 seeded systems against nalgebra's LU within 8 n (2n - 1)
  eps, the products and the dot against their plain sums.

### The ladder harness, on cords (rung C.4)

- **`crates/involve/tests/ladders.rs`**: a case is a folder
  `tests/ladders/<name>/` (`scene.json`, `flags`) and a value of the
  `Case` trait (`name`, `tier`, `derive(scene, h)`, `read(run)`), each
  quantity derived from the scene's own numbers with a tolerance from the
  method and the step. Seven cases: `damped_hang` and `capstan_slip`
  (convergence), `tackle`, `post_wrap` and `loaded_wrap` (invariance),
  `damped_catch` and `friction_tackle` (energy).
- **Convergence**: each case at h, h/2 and h/4 against its closed form,
  the ratio of successive errors within 0.2 of 2 (measured 1.9865 to
  2.0495; the hang's errors are backward Euler's own eigenvalue's to the
  seven digits printed), and once turned and moved, its derivation equal
  to the unmoved one's.
- **Invariance**: translated, rotated and both (bodies, axes, gravity and
  a load's force table), every frame within bounds derived from
  `newton_tol` (measured at most 1.7e-14 m and 7.1e-11 N against bounds of
  4.8e-9 m and 1.1e-3 N or more); run twice, the four files equal to the byte (the suite's
  determinism check, `calibrations.rs`'s in-process twin removed). A
  rescale in units waits for a units field.
- **Energy**: every ladder case and docs example (fast tier) and golden
  run (full tier) walked at h and h/2, the balance's step-free part
  2 B(h/2) - B(h) held at every frame within 0.125 |B(h)| plus the
  rounding floor plus the jumps a run is named for, a stop's catch
  (`CATCHES`) and a given motion's corners (`CORNERS`, 1/2 dv^T M dv at
  each jump of a given rate, derived from the scene: T1/tackle_mu0's
  3.4560e-5 J against the walk's 3.4668e-5 J); each run also held to its
  own record (the balance identity to the bit on all 148 runs, `node` and
  `damp` never below zero). mk2's motor runs and L5/push_mu0 (a load's
  push, no motor) walked at h/2 and h/4 (`FINE`). Two
  energy cases derive `in`, `kinetic` and `elastic` from the state.
  Probes: v1.5's booking fault (2.7e-6 J unbooked) fails five runs on the
  bound and every run with a node on its sign.
- **The catch term bounded** (C.5, C.4b's verifier): a catch takes at
  most the kinetic energy of the bodies the stop's push reaches, the
  frame before, plus the work gravity and the loads did on them over the
  frame, and the sum is cut to `in` + `start`. C.4b summed the whole
  mechanism's energy at every engagement: on mk2's rattling carriage 13.0
  J against an `in` of 6.6 J, so a catch run was judged by its first
  engagement alone; now 1.1e-4 J. Shares before and after, the catch
  runs: L5/cycle_h0.5ms and cycles3_h0.5ms 1.6e-3 to 0.662, docs/4-lever
  0.187 to 0.339, docs/9-counterweight 0.198 to 0.281,
  L5/stroke_lock_shim 0.320 to 0.738, the T1 stop runs and L5/stroke
  unchanged (0.32), the motor runs' worst frame unchanged.
  `a_catch_counted_twice_leaves_the_bound` holds the difference: a
  step-free loss of C.4b's per-catch size from mk2's second engagement
  passes C.4b's term (0.194) and fails this one (7.56). A true catch
  cannot be probed by doubling it: the walk's weights (2 B(h/2) - B(h))
  let a catch show from minus one to two times its take, so the bound
  allows three, and a catch that took twice its bodies' energy still
  sits inside it.
- **Findings exempt frames, not runs** (C.5): `ENERGY_FINDINGS` names
  each run's frames, and every other frame is held to the bound. One
  finding is named at every frame: T1/faults (`Frames::All`), whose stop
  pushes B out of a 1 mm start overlap in one step, an energy in 1/h^2
  the bound's model lacks, its drives' corners (+0.1625 J) cancelling
  it; it still holds the bound, and `energy_findings_hold` says so.
- **A corner past its table's rounding** (C.5b, C.4b's verifier's
  latent fault): a jump of an `angle` table's rate is a corner only past
  16 times the rounding the two rates carry, derived from the rows'
  angles and times over their spacing (`rate_and_rounding`); it was 16
  eps of the larger rate, which a linear table at 1,000 rad exceeds by
  its rounding alone, each such jump a corner of order 1e-27 J the run
  would have had to be named for
  (`linear_table_at_large_angles_has_no_corners`). The golden runs had
  such corners already where a table runs linear after its ramp: 14 of
  them now count fewer (L5/stroke and stroke_lock_shim 9,063 to 1,503
  each, T1's drum runs 3,160
  to 1,002, its tackles 2,068 to 501, its work runs 3,234 to 1,602,
  T2/r4_stroke 2,226 to 1,504), the corners' energy the same to four
  digits and every share and verdict of the walk unchanged.
- **The `expected.json` cross-checks dropped**: level T no longer asks
  whether its derivations equal the Python test's (16 figures, the
  tolerance tables, the route test's event set), level 5 no longer holds
  the ported `drum_path` and the friction grid's crossing to the
  freeze's; every physical assertion kept, and the frozen figures of
  mk2's design code still read.

### Rules and words (rung C.5)

- `CONTRIBUTING.md`: "Output bytes" (a golden byte moves only in a named
  change, regenerated by `regen-golden`, its print in the record and
  the CHANGELOG) and "Adding a capability" (the ladder method from the
  harness as built, the vertical slice, the goldens; the springs' five
  cases as the worked example). `CLAUDE.md`'s ground rules rewritten as
  the fourteen that hold now (C.5b restored the last two, v1's "no system
  library" and v1.3's "a behaviour stated in words is tied to the test or
  example that shows it").
- `docs/model.md`'s "The energy balance" says how the tests hold the
  balance and what a corner of a given motion books; its "Proved by"
  names the walk's tests. `outputs.md` names corners.
- README's and this file's line on the Python engine are history. Of
  the 402 hits of "Python" in `crates/`, 8 comments stated an obligation
  to the Python engine and were rewritten; 179 say why, 169 state a
  format fact, 46 are code.

### The tests

None loosened. New: `the_locate_halves_its_bracket_in_any_three_solves`,
`split_iters_is_three_times_the_bisections_to_split_tol`,
`a_crossing_past_a_kink_is_located_within_its_tolerance`,
`a_cord_too_stiff_for_newton_tol_is_not_halved_to_the_floor`,
`a_coarse_segment_is_one_double_of_its_ends_over_the_tolerance`,
`a_stop_closing_far_out_is_accepted_at_the_halvings_floor_and_nowhere_earlier`
(the halving's floor end to end, which no test reached after the fuzz
fix), the LU's `the_factor_pivots_as_the_hand_factor_does`,
`a_singular_or_not_finite_matrix_has_no_lu_solve`,
`the_lu_solve_is_nalgebras_on_random_well_conditioned_systems`,
`the_products_and_the_dot_are_their_plain_sums`, `ladders.rs`'s
`every_ladder_case_holds`, `the_energy_balance_holds_on_every_ladder_case`,
`the_energy_balance_holds_on_every_docs_example`,
`the_energy_balance_holds_on_every_golden_run` (full tier),
`a_catch_counted_twice_leaves_the_bound` (full tier), `energy_findings_hold`
and `a_damped_catch_over_a_rough_via_onto_a_rough_slide_runs_at_half_its_step`
(both ignored, with their reasons), `regen-golden`'s
`a_smoke_file_is_written_only_where_its_digest_moved` and
`a_regeneration_that_moves_nothing_leaves_the_tree_clean` (ignored: it
needs the release binary of a clean HEAD), `platform.rs`'s meta
self-test. Changed: the descriptor test's arithmetic and its run test's
counts (1 to 5 free, since none free cannot start the test build);
`a_residual_at_float64s_floor_is_accepted` (was `..._at_the_halvings_floor`:
the undamped counterweight at `newton_tol` 1e-14 is now accepted at its
own step, five steps, where it was halved to 1,280 parts); the motor
calibration one Newton iteration fewer (5469); the positions' reach
shown on stress cord 208 (103 runs to its end on the new arithmetic);
`golden.rs` in the fast tier with each run's counts; `outputs.rs`'s
faults and checked runs, `platform.rs`'s runs and `reference.rs` read the
binary's own outputs and `tests/golden/` instead of the reference set's
frozen outputs (`reference.rs`'s 1 % allowance on halvings against
Python became equality with the digests' counts). Removed:
`lu_oracle.rs`, `runs_are_deterministic` (the harness's run-twice rows),
the cross-checks above and `tolerance_is`.

### What moved

Rung C.2's swap moved 27 of the 58 golden runs, 79 of their 232 files,
regenerated in rung C.3 together with the digests' new definition; no
later rung moved a byte, and the version bump moved none (`regen-golden`
at the bump, C.5: 0 digest entries, 0 smoke files). The tool's print:

```
regen-golden: rung C.3, binary /home/midnightmiles/Projects/involve/target/release/involve (801638c6e059), 58 golden runs in 16.3 s, 7 smoke runs in 0.6 s
cause: the Newton direction in Involve's own arithmetic (rung C.2, the owner's ruling on (b): accept), and the digests' new definition (trajectory.npz over its members with the meta's writer version masked; the hidden hook that stamped 0.2.0 removed)
before: reference (58 of 232 files are the digests file's, binary_commit 3a72f0947a16; 174 differ: summary.md, tendon.npz, trajectory.npz); a file moved below when it moved with the scene's path masked

the golden set (q and tension: tendon.npz's largest |after - before|, m or rad and N)
  L5/cycle                     summary,tendon,trajectory q  1.67e-11  tension   3.89e-8  steps 4541, halved 11, Newton 14394 -> 14205
  L5/cycle_down                summary,tendon,trajectory q  3.22e-11  tension   2.43e-8  steps 4539, halved 9, Newton 14110 -> 13820
  L5/cycle_h0.5ms              summary,tendon,trajectory q  2.61e-12  tension   1.87e-7  steps 9060, halved 0, Newton 24660 -> 24730
  L5/cycle_horizontal          summary,tendon,trajectory q  1.01e-10  tension   3.71e-7  steps 4540, halved 10, Newton 14004 -> 13993
  L5/cycles3                   summary,tendon,trajectory q   2.63e-3  tension   2.82e-1  steps 16283 -> 16280, halved 32 -> 29, Newton 47725 -> 47798
  L5/cycles3_h0.5ms            summary,tendon,trajectory q  7.36e-11  tension   1.28e-5  steps 32503 -> 32502, halved 1 -> 0, Newton 84464 -> 84169
  L5/push                      summary,tendon,trajectory q  1.67e-11  tension   2.77e-8  steps 3464, halved 6, Newton 9353 -> 9418
  L5/push_lock_shim            summary,tendon,trajectory q   9.45e-8  tension   2.69e-3  steps 3464 -> 3465, halved 6 -> 7, Newton 9630 -> 9523
  L5/push_mu0                  summary,tendon,trajectory q  4.48e-14  tension   1.15e-8  steps 1071, halved 1, Newton 2152 -> 2153
  L5/stroke                    summary,tendon,trajectory q  2.11e-13  tension   4.42e-9  steps 10300, halved 0, Newton 25928 -> 25932
  L5/stroke_lock_shim          summary,tendon,trajectory q  2.11e-13  tension   5.25e-9  steps 10300, halved 0, Newton 25876 -> 25884
  L5/sweep_mu0.05              summary,tendon,trajectory q  1.67e-11  tension   6.03e-8  steps 10856, halved 11, Newton 22366 -> 23811
  L5/sweep_mu0.06              summary,tendon,trajectory q  7.49e-12  tension   1.08e-7  steps 10856, halved 11, Newton 25493 -> 24411
  L5/sweep_mu0.07              summary,tendon,trajectory q  3.55e-11  tension   2.75e-7  steps 10857, halved 12, Newton 30162 -> 30123
  L5/sweep_mu0.08              summary,tendon,trajectory q  5.41e-11  tension   1.53e-8  steps 10852, halved 7, Newton 15259 -> 13599
  L5/sweep_mu0.09              summary,tendon,trajectory q  1.15e-11  tension   1.38e-8  steps 10852, halved 7, Newton 12459 -> 16086
  L5/sweep_mu0.1               summary,tendon,trajectory q  2.34e-11  tension   2.78e-8  steps 10853, halved 8, Newton 12461 -> 12421
  L5/sweep_mu0.11              events,summary,tendon,trajectory q   1.59e-4  tension   6.49e-3  steps 10853 -> 10852, halved 8 -> 7, Newton 17678 -> 14415
  L5/sweep_mu0.12              summary,tendon,trajectory q  6.49e-11  tension   5.31e-8  steps 10853 -> 10854, halved 8 -> 9, Newton 14146 -> 14673
  L5/sweep_mu0.13              summary,tendon,trajectory q  9.14e-12  tension   1.64e-7  steps 10853, halved 8, Newton 12461 -> 14423
  L5/sweep_mu0.14              summary,tendon,trajectory q  1.03e-11  tension   2.88e-7  steps 10854, halved 9, Newton 14359 -> 18381
  L5/sweep_mu0.15              events,summary,tendon,trajectory q   1.38e-4  tension   5.87e-3  steps 10854 -> 10855, halved 9 -> 10, Newton 14146 -> 15754
  T1/capstan_120_mu0.1_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_120_mu0.1_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_120_mu0.3_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_120_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_180_mu0.1_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_180_mu0.1_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_180_mu0.3_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_180_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_540_mu0.1_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_540_mu0.1_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_540_mu0.3_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_540_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/drum_p0mm                 -                        q         0  tension         0  steps 4500, halved 0, Newton 8060
  T1/drum_p1.2mm               -                        q         0  tension         0  steps 4500, halved 0, Newton 8914
  T1/faults                    -                        q         0  tension         0  steps 200, halved 0, Newton 401
  T1/hang_down                 -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/hang_oblique              -                        q         0  tension         0  steps 3000, halved 0, Newton 4917
  T1/hang_sideways             -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/step_capstan_x0.5         -                        q         0  tension         0  steps 5000, halved 0, Newton 10000
  T1/step_capstan_x2           -                        q         0  tension         0  steps 1250, halved 0, Newton 2500
  T1/step_drum_x0.5            -                        q         0  tension         0  steps 9000, halved 0, Newton 16981
  T1/step_drum_x2              -                        q         0  tension         0  steps 2250, halved 0, Newton 4498
  T1/step_hang_x0.5            -                        q         0  tension         0  steps 6000, halved 0, Newton 9642
  T1/step_hang_x2              -                        q         0  tension         0  steps 1500, halved 0, Newton 2494
  T1/step_stop_x0.5            -                        q         0  tension         0  steps 4000, halved 0, Newton 4006
  T1/step_stop_x2              -                        q         0  tension         0  steps 1000, halved 0, Newton 1004
  T1/step_tackle_x0.5          -                        q         0  tension         0  steps 6000, halved 0, Newton 9522
  T1/step_tackle_x2            -                        q         0  tension         0  steps 1500, halved 0, Newton 2618
  T1/step_work_x0.5            tendon,trajectory        q  5.19e-26  tension         0  steps 8000, halved 0, Newton 18013
  T1/step_work_x2              tendon,trajectory        q  8.12e-25  tension         0  steps 2000, halved 0, Newton 5052
  T1/stop                      -                        q         0  tension         0  steps 2000, halved 0, Newton 2004
  T1/tackle_mu0                -                        q         0  tension         0  steps 3000, halved 0, Newton 5048
  T1/tackle_mu0.2              -                        q         0  tension         0  steps 3000, halved 0, Newton 5089
  T1/work                      tendon,trajectory        q  1.50e-25  tension         0  steps 4000, halved 0, Newton 9379
  T2/r4_broken                 tendon,trajectory        q  1.99e-27  tension         0  steps 25, halved 0, Newton 42
  T2/r4_stroke                 summary,tendon,trajectory q  1.38e-14  tension   1.23e-9  steps 2425, halved 0, Newton 7395 -> 7369
  moved against the previous outputs: 79 of 232 files, 27 of 58 runs; steps 329608 -> 329606, halvings 174 -> 172, Newton iterations 655695 -> 662105
  the digests file's entries that change: 110 of 232 (old binary_commit 3a72f0947a16, new 801638c6e059)
    L5/cycle/summary.md
    L5/cycle/tendon.npz
    L5/cycle/trajectory.npz
    L5/cycle_down/summary.md
    L5/cycle_down/tendon.npz
    L5/cycle_down/trajectory.npz
    L5/cycle_h0.5ms/summary.md
    L5/cycle_h0.5ms/tendon.npz
    L5/cycle_h0.5ms/trajectory.npz
    L5/cycle_horizontal/summary.md
    L5/cycle_horizontal/tendon.npz
    L5/cycle_horizontal/trajectory.npz
    L5/cycles3/summary.md
    L5/cycles3/tendon.npz
    L5/cycles3/trajectory.npz
    L5/cycles3_h0.5ms/summary.md
    L5/cycles3_h0.5ms/tendon.npz
    L5/cycles3_h0.5ms/trajectory.npz
    L5/push/summary.md
    L5/push/tendon.npz
    L5/push/trajectory.npz
    L5/push_lock_shim/summary.md
    L5/push_lock_shim/tendon.npz
    L5/push_lock_shim/trajectory.npz
    L5/push_mu0/summary.md
    L5/push_mu0/tendon.npz
    L5/push_mu0/trajectory.npz
    L5/stroke/summary.md
    L5/stroke/tendon.npz
    L5/stroke/trajectory.npz
    L5/stroke_lock_shim/summary.md
    L5/stroke_lock_shim/tendon.npz
    L5/stroke_lock_shim/trajectory.npz
    L5/sweep_mu0.05/summary.md
    L5/sweep_mu0.05/tendon.npz
    L5/sweep_mu0.05/trajectory.npz
    L5/sweep_mu0.06/summary.md
    L5/sweep_mu0.06/tendon.npz
    L5/sweep_mu0.06/trajectory.npz
    L5/sweep_mu0.07/summary.md
    L5/sweep_mu0.07/tendon.npz
    L5/sweep_mu0.07/trajectory.npz
    L5/sweep_mu0.08/summary.md
    L5/sweep_mu0.08/tendon.npz
    L5/sweep_mu0.08/trajectory.npz
    L5/sweep_mu0.09/summary.md
    L5/sweep_mu0.09/tendon.npz
    L5/sweep_mu0.09/trajectory.npz
    L5/sweep_mu0.1/summary.md
    L5/sweep_mu0.1/tendon.npz
    L5/sweep_mu0.1/trajectory.npz
    L5/sweep_mu0.11/events.csv
    L5/sweep_mu0.11/summary.md
    L5/sweep_mu0.11/tendon.npz
    L5/sweep_mu0.11/trajectory.npz
    L5/sweep_mu0.12/summary.md
    L5/sweep_mu0.12/tendon.npz
    L5/sweep_mu0.12/trajectory.npz
    L5/sweep_mu0.13/summary.md
    L5/sweep_mu0.13/tendon.npz
    L5/sweep_mu0.13/trajectory.npz
    L5/sweep_mu0.14/summary.md
    L5/sweep_mu0.14/tendon.npz
    L5/sweep_mu0.14/trajectory.npz
    L5/sweep_mu0.15/events.csv
    L5/sweep_mu0.15/summary.md
    L5/sweep_mu0.15/tendon.npz
    L5/sweep_mu0.15/trajectory.npz
    T1/capstan_120_mu0.1_x0.99/trajectory.npz
    T1/capstan_120_mu0.1_x1.01/trajectory.npz
    T1/capstan_120_mu0.3_x0.99/trajectory.npz
    T1/capstan_120_mu0.3_x1.01/trajectory.npz
    T1/capstan_180_mu0.1_x0.99/trajectory.npz
    T1/capstan_180_mu0.1_x1.01/trajectory.npz
    T1/capstan_180_mu0.3_x0.99/trajectory.npz
    T1/capstan_180_mu0.3_x1.01/trajectory.npz
    T1/capstan_540_mu0.1_x0.99/trajectory.npz
    T1/capstan_540_mu0.1_x1.01/trajectory.npz
    T1/capstan_540_mu0.3_x0.99/trajectory.npz
    T1/capstan_540_mu0.3_x1.01/trajectory.npz
    T1/drum_p0mm/trajectory.npz
    T1/drum_p1.2mm/trajectory.npz
    T1/faults/trajectory.npz
    T1/hang_down/trajectory.npz
    T1/hang_oblique/trajectory.npz
    T1/hang_sideways/trajectory.npz
    T1/step_capstan_x0.5/trajectory.npz
    T1/step_capstan_x2/trajectory.npz
    T1/step_drum_x0.5/trajectory.npz
    T1/step_drum_x2/trajectory.npz
    T1/step_hang_x0.5/trajectory.npz
    T1/step_hang_x2/trajectory.npz
    T1/step_stop_x0.5/trajectory.npz
    T1/step_stop_x2/trajectory.npz
    T1/step_tackle_x0.5/trajectory.npz
    T1/step_tackle_x2/trajectory.npz
    T1/step_work_x0.5/tendon.npz
    T1/step_work_x0.5/trajectory.npz
    T1/step_work_x2/tendon.npz
    T1/step_work_x2/trajectory.npz
    T1/stop/trajectory.npz
    T1/tackle_mu0/trajectory.npz
    T1/tackle_mu0.2/trajectory.npz
    T1/work/tendon.npz
    T1/work/trajectory.npz
    T2/r4_broken/tendon.npz
    T2/r4_broken/trajectory.npz
    T2/r4_stroke/summary.md
    T2/r4_stroke/tendon.npz
    T2/r4_stroke/trajectory.npz

the smoke subset (tests/smoke/, against its committed files)
  T1/capstan_180_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/drum_p1.2mm               -                        q         0  tension         0  steps 4500, halved 0, Newton 8914
  T1/faults                    -                        q         0  tension         0  steps 200, halved 0, Newton 401
  T1/hang_down                 -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/stop                      -                        q         0  tension         0  steps 2000, halved 0, Newton 2004
  T2/r4_broken                 tendon,trajectory        q  1.99e-27  tension         0  steps 25, halved 0, Newton 42
  T2/r4_stroke                 summary,tendon,trajectory q  1.38e-14  tension   1.23e-9  steps 2425, halved 0, Newton 7395 -> 7369
  moved: 5 of 28 files

written: tests/golden_digests.json, tests/smoke/ (7 runs' four files), tests/reference_manifest.json's bookkeeping line:
  2026-11-16, Involve rung C.3 (goal-v1.4.0 item 3; tools/golden's regen-golden): the Newton direction in Involve's own arithmetic (rung C.2, the owner's ruling on (b): accept), and the digests' new definition (trajectory.npz over its members with the meta's writer version masked; the hidden hook that stamped 0.2.0 removed). The golden digests (tests/golden_digests.json) made again by the release binary at commit 801638c6e059 from tests/golden/ (the T1, T2 and L5 runs' scenes and meshes): 110 of 232 digest entries changed, 79 files of 27 runs moved against the previous outputs; the smoke subset's four files a run (tests/smoke/<set>/<run>/: events.csv, summary.md, tendon.npz, trajectory.npz, 7 runs) written by the same binary, 5 of 28 files moved. The print is out/golden/801638c6e059/report.txt.
```

At the bump (`regen-golden` on 2b704d1c, its print,
`out/golden/2b704d1c5eb9/report.txt`):

```
regen-golden: rung test, binary /home/midnightmiles/Projects/involve/target/release/involve (2b704d1c5eb9), 58 golden runs in 29.4 s, 7 smoke runs in 0.9 s
cause: nothing moves
before: /home/midnightmiles/Projects/involve/out/golden/801638c6e059/golden (232 of 232 files are the digests file's, binary_commit 801638c6e059; 0 differ); a file moved below when it moved with the scene's path masked

the golden set (q and tension: tendon.npz's largest |after - before|, m or rad and N)
  L5/cycle                     -                        q         0  tension         0  steps 4541, halved 11, Newton 14205
  L5/cycle_down                -                        q         0  tension         0  steps 4539, halved 9, Newton 13820
  L5/cycle_h0.5ms              -                        q         0  tension         0  steps 9060, halved 0, Newton 24730
  L5/cycle_horizontal          -                        q         0  tension         0  steps 4540, halved 10, Newton 13993
  L5/cycles3                   -                        q         0  tension         0  steps 16280, halved 29, Newton 47798
  L5/cycles3_h0.5ms            -                        q         0  tension         0  steps 32502, halved 0, Newton 84169
  L5/push                      -                        q         0  tension         0  steps 3464, halved 6, Newton 9418
  L5/push_lock_shim            -                        q         0  tension         0  steps 3465, halved 7, Newton 9523
  L5/push_mu0                  -                        q         0  tension         0  steps 1071, halved 1, Newton 2153
  L5/stroke                    -                        q         0  tension         0  steps 10300, halved 0, Newton 25932
  L5/stroke_lock_shim          -                        q         0  tension         0  steps 10300, halved 0, Newton 25884
  L5/sweep_mu0.05              -                        q         0  tension         0  steps 10856, halved 11, Newton 23811
  L5/sweep_mu0.06              -                        q         0  tension         0  steps 10856, halved 11, Newton 24411
  L5/sweep_mu0.07              -                        q         0  tension         0  steps 10857, halved 12, Newton 30123
  L5/sweep_mu0.08              -                        q         0  tension         0  steps 10852, halved 7, Newton 13599
  L5/sweep_mu0.09              -                        q         0  tension         0  steps 10852, halved 7, Newton 16086
  L5/sweep_mu0.1               -                        q         0  tension         0  steps 10853, halved 8, Newton 12421
  L5/sweep_mu0.11              -                        q         0  tension         0  steps 10852, halved 7, Newton 14415
  L5/sweep_mu0.12              -                        q         0  tension         0  steps 10854, halved 9, Newton 14673
  L5/sweep_mu0.13              -                        q         0  tension         0  steps 10853, halved 8, Newton 14423
  L5/sweep_mu0.14              -                        q         0  tension         0  steps 10854, halved 9, Newton 18381
  L5/sweep_mu0.15              -                        q         0  tension         0  steps 10855, halved 10, Newton 15754
  T1/capstan_120_mu0.1_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_120_mu0.1_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_120_mu0.3_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_120_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_180_mu0.1_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_180_mu0.1_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_180_mu0.3_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_180_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_540_mu0.1_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_540_mu0.1_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/capstan_540_mu0.3_x0.99   -                        q         0  tension         0  steps 2500, halved 0, Newton 2500
  T1/capstan_540_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/drum_p0mm                 -                        q         0  tension         0  steps 4500, halved 0, Newton 8060
  T1/drum_p1.2mm               -                        q         0  tension         0  steps 4500, halved 0, Newton 8914
  T1/faults                    -                        q         0  tension         0  steps 200, halved 0, Newton 401
  T1/hang_down                 -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/hang_oblique              -                        q         0  tension         0  steps 3000, halved 0, Newton 4917
  T1/hang_sideways             -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/step_capstan_x0.5         -                        q         0  tension         0  steps 5000, halved 0, Newton 10000
  T1/step_capstan_x2           -                        q         0  tension         0  steps 1250, halved 0, Newton 2500
  T1/step_drum_x0.5            -                        q         0  tension         0  steps 9000, halved 0, Newton 16981
  T1/step_drum_x2              -                        q         0  tension         0  steps 2250, halved 0, Newton 4498
  T1/step_hang_x0.5            -                        q         0  tension         0  steps 6000, halved 0, Newton 9642
  T1/step_hang_x2              -                        q         0  tension         0  steps 1500, halved 0, Newton 2494
  T1/step_stop_x0.5            -                        q         0  tension         0  steps 4000, halved 0, Newton 4006
  T1/step_stop_x2              -                        q         0  tension         0  steps 1000, halved 0, Newton 1004
  T1/step_tackle_x0.5          -                        q         0  tension         0  steps 6000, halved 0, Newton 9522
  T1/step_tackle_x2            -                        q         0  tension         0  steps 1500, halved 0, Newton 2618
  T1/step_work_x0.5            -                        q         0  tension         0  steps 8000, halved 0, Newton 18013
  T1/step_work_x2              -                        q         0  tension         0  steps 2000, halved 0, Newton 5052
  T1/stop                      -                        q         0  tension         0  steps 2000, halved 0, Newton 2004
  T1/tackle_mu0                -                        q         0  tension         0  steps 3000, halved 0, Newton 5048
  T1/tackle_mu0.2              -                        q         0  tension         0  steps 3000, halved 0, Newton 5089
  T1/work                      -                        q         0  tension         0  steps 4000, halved 0, Newton 9379
  T2/r4_broken                 -                        q         0  tension         0  steps 25, halved 0, Newton 42
  T2/r4_stroke                 -                        q         0  tension         0  steps 2425, halved 0, Newton 7369
  moved against the previous outputs: 0 of 232 files, 0 of 58 runs; steps 329606 -> 329606, halvings 172 -> 172, Newton iterations 662105 -> 662105
  the digests file's entries that change: 0 of 232 (old binary_commit 801638c6e059, new 2b704d1c5eb9)

the smoke subset (tests/smoke/, against its committed files)
  T1/capstan_180_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/drum_p1.2mm               -                        q         0  tension         0  steps 4500, halved 0, Newton 8914
  T1/faults                    -                        q         0  tension         0  steps 200, halved 0, Newton 401
  T1/hang_down                 -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/stop                      -                        q         0  tension         0  steps 2000, halved 0, Newton 2004
  T2/r4_broken                 -                        q         0  tension         0  steps 25, halved 0, Newton 42
  T2/r4_stroke                 -                        q         0  tension         0  steps 2425, halved 0, Newton 7369
  moved: 0 of 28 files

nothing moved: nothing written (the outputs are in /home/midnightmiles/Projects/involve/out/golden/2b704d1c5eb9)
```

The five shipped examples are packed by 1.4.0.

### Known limits

Documented limits of the method, kept apart from the fixes above; none
is a defect of this batch's change.

- **A damped cord caught over a rough via onto a rough slide** (2 ms
  cord damping, 5e-5 s) does not converge: the slide's friction row
  floors at 1.43e-2 N on the stick/slip switch, at 0.081 s. Older than
  the batch (1.3.1 fails identically). The next batch's first solver
  item; `a_damped_catch_over_a_rough_via_onto_a_rough_slide_runs_at_half_its_step`
  is its red rung.
- **mk2's runs move past the platform tolerances under any change of the
  Newton direction's last bit** (the stick-slip chaos rung S.1 found).
  L5/cycles3 can reach a statically indeterminate pair at 13.29 s (slide
  B seated on its stop at 22 N while its stiction ramps to breakaway)
  where the step does not converge: C.2's probe arithmetic (the products
  and dots summed from the last term down) stops there, as does 1 of 30
  variants of the run with one body's mass moved by an ulp or a few;
  1.3.1 carried the same trap, and 1.4.0's own path never enters it (no
  step of the run halves more than once). L5/cycle's stop force splits by
  about 1 N between equally valid solutions at single frames.
- **The energy walk's findings**: mk2's 17 motor runs at 1 ms are outside
  the bound at the one frame where the duty's 1 ms ramp ends (0.021 s, a
  resolution limit: the ratio of its balance from a step to its half is
  still 2.18 at h/16, tending to 2); L5/push_mu0 over one window after
  its push, 0.072 to 0.115 s, named for its under-damped ringing near
  67 Hz, whose step damping at h/2 is past first order (its cause not
  found further; every frame outside the window is judged, the worst
  0.986 of the bound at 0.128 s as the ringing dies away); T1/faults
  is a finding at every frame (`Frames::All`), and holds only because its
  drives' corners cancel a stop pushing B out of a 1 mm start overlap in
  one step, an energy in 1/h^2 the bound's model lacks. The catch term
  does not count a cord's pull within the frame of a catch.
- **The harness has no static tier** (an answer the step does not move)
  and no rescale in units (no units field); a hinge case in the
  invariance tier needs `Q`, `W` and `reaction` compared and the hinge's
  inertia in the bound.
- **macOS**: the build matrix's `macos-14` label is refused by GitHub
  before the job starts; the owner's v1.2 exclusion of macOS and Windows
  builds stands.
- **`cargo clippy` in `fuzz/` fails** on `fuzz_targets/npz.rs`
  (`items_after_statements`: the `static SCENE` inside the target's
  closure, since rung M.6); the gate's clippy covers the workspace, which
  excludes `fuzz/`, and the fuzz hour builds it, so nothing ran it there
  (C.5's verifier found it).
- **L5's two `lock_shim` check folders** are frozen refusals
  `regen-golden` does not write; a change of the refusal format needs its
  own regeneration.

## 1.3.1 - the patch after the solver batch (tag `involve-v1.3.1`, 2026-11-15)

The batch "the patch after the solver batch" (GOAL.md v1.5, rungs
P.1-P.3): seven things 1.3.0's record left standing, three behaviours of
the solver, two facts about the reference set and the Python comparison,
two editorial, and the faults the rungs' verifiers found. No scene field
changed: a scene written for 1.3.0 runs under 1.3.1 and means the same.

- **A damped cord's catch is split at the instant it comes taut** (rungs
  P.1, P.2, P.3). A step in which a segment of a damped cord is slack at
  its start and taut at its end ends where the segment reaches its rest
  length, and the remainder runs from there, so the damper pulls `EA` x
  `damping` x e' from the contact, where the Kelvin-Voigt law jumps; 1.3.0
  ramped that pull in over the step. The clock does not count a split:
  the two parts are one step, every frame's time still its number over
  `output_rate` to the bit. On sixty weights hung end to end, at the
  default step, the first catch's peak against the law's: at a damping
  ratio of ten 0.68 (0.28 in 1.3.0); m / c a step or less 0.66 to 0.81
  (0.28 to 0.44); four to fourteen steps 0.87 to 0.98 (0.71 to 0.91); a
  ratio of 0.8 to 1.5 0.975 to 0.989 (0.948 to 0.978); under 0.8 as
  before. Where m / c is a few steps or less the share also depends on
  where in its step the cord comes taut (at a ratio of ten 0.33 for a
  contact at the step's start to 0.99 at its end). The instant is
  located by solving the first part again, on a bracket that ends on
  the slack side within `solver.split_tol` (1e-6) of the step, in at
  most `solver.split_iters` (8) solves; a crossing is split only where
  the unsplit end's strain is over `solver.split_strain` (1) times
  `newton_tol` / `EA`, the strain a solve resolves; no part is shorter
  than `solver.split_least` (1/256 of the step, the halving's floor),
  and a step splits at most `solver.splits_per_segment` (1) times a
  segment. Rung P.3 made a strain within that resolution count as slack
  in the locate and floored its back-off at one tolerance: a segment that
  reaches its rest length and is held there (cord running over a node
  from a slack neighbour) had left 217 crossings of 1,571 measured runs
  unsplit for want of a slack point, now none. Undamped cords are not
  split, so mk2 meets no split. Halvings are 1.3.0's: the 300 stiff,
  damped stress cords at a step of 1e-5 s 11 runs and 50 halvings (P.1's
  first form took them to 34 and 85). summary.md says "N steps split at
  the instant a damped segment came taut" and the run line "N split",
  both only when there are any.
- **`INVOLVE_TELEMETRY`** (rungs P.1, P.2). Names a JSONL file the solver
  appends to, one event a line: each split (`solver.split`), each of the
  locate's solves (`solver.locate`), each crossing taken whole
  (`solver.unsplit`), and at a run's end the nodes' energy terms
  (`solver.node_terms`). A file that cannot be opened or written is said
  once on stderr and the run goes on; unset, nothing is written and no
  run's numbers change.
- **A node's energy term is the friction loss, never negative** (rung
  P.2). `node` booked everything a slide moves out of the cords'
  accounts, the stored energy carried over the node included, and read
  negative on 485 runs (-2.7e-6 J on trial 3's counterweight over a
  frictionless sheave). It now books the energy flux across the node,
  `P (1 + e/2)` times the slide (and at least the tension difference
  times it, the drag's work inside), and a damped cord's carried stored
  energy goes under `damp`; a term negative within the node row's
  resolution is left to the balance. Negative on no run of 1,571; no
  column added. On a frictionless sheave a damped cord's two segments
  at one tension but different strains make the flux form the larger:
  trial 3's counterweight books 1.245e-8 J, 4.3 times the drag's
  2.869e-9 J. P.3 measured a quasi-static form, `P (1 + P / 2EA)`, that
  books the drag alone there, but it moved the balance by up to 7.4e-10
  J on 396 runs, which its decision rule refused; `model.md` says what
  `node` books.
- **The slide at zero tension stays at the drag's resolution** (rung P.2).
  Between two stretched segments carrying nothing, cord runs over a node
  at the drag's pull (7e-9 N on `T1/work`). Resolving it a hundred times
  tighter stopped 22 golden runs and multiplied the S.2 sweeps' halvings
  3,400 times; `T1/work`'s tensions and `node` did not move. Kept.
- **`run_out_pass` stays 0.05 of the span's longest length** (rung P.2).
  Measured on 1,295 runs with 192 run-outs: 0.05 of the rest length, of
  the span at the step's start, and an absolute `newton_tol L0 / EA` each
  fire on no whole run but miss 76 to 79 run-outs and find 6 or 7 later.
  `involve limits` and `model.md` say what the share is of.
- **A wrap that has come off carries the tension through** (rung P.3,
  P.2's verifier). After `route_unwrap` the wrap's angle goes negative
  and the capstan law ran with it, `e^(mu theta)` under one, so a sliding
  node held the smaller tension on the side the cord came from and
  friction fed energy in (21 of the 300 stress cords, up to 1.33e-2 J of
  negative `against`). The law now reads a negative angle as zero: the
  node carries the tension through, the drag alone. The event and the
  `theta` output are as before; no golden run moved (no golden wrap with
  friction comes off).
- **The V faults scene made again** (rung P.2).
  `reference/V/runs/faults/scene.json` had the fold cord's end driven
  straight through its via, a run-out since 1.3.0; its end is moved 30
  mm aside as `T1/faults`' was, its four outputs made by Involve, and its
  19 viewer responses asked again of `involve serve` by
  `tools/freeze_v_responses.py`: 3 bodies moved, the other 16 and the
  index byte for byte. Old digests (sha256 prefix, size):
  `V/api/faults.frames.0000.ivf` 640beab544ca2f91 23688,
  `faults.run.json` 8b04f4f5536183d1 3872, `faults.summary.txt`
  01698d532bc4a92a 976; `V/runs/faults/scene.json` 44e82badffb3a6ec
  9366, `summary.md` 01698d532bc4a92a 976, `tendon.npz`
  8de805336f170cde 8328, `trajectory.npz` f58039f714f70fb4 8802; the
  scene oracle's `index.json` 2750dc47424033e5 and `scenes/0181.json`
  44e82badffb3a6ec.
- **Where Involve and the Python reference differ by design** (rung P.3).
  1.3.0 named two places; there are three now. A damped segment coming
  taut from slack: Python stops there, 1.3.0 runs it, and 1.3.1 also
  splits the step at the contact, which Python has no notion of. A node
  between two stretched segments carrying nothing: cord runs over it at
  the drag's pull where Python held it, the slide kept at the drag's
  resolution, and its energy booked as above (Python holds that node and
  books nothing; 1.3.0 slid it and booked the whole flux as `node`). A wrap come off: its angle reads as zero where Python used
  the negative angle. Level 5 (mk2, undamped, no wrap coming off) meets
  none of them; the motor calibration meets the first, and its numbers
  now come from a copy of the Python engine patched with Involve's own
  changes, a second implementation of the same algorithm. Written in
  `level_5.rs`'s header and `model.md`'s "Cords".
- **The stick-slip sweeps' sensitivity** (rung P.3). 1.3.0's counted clock
  shifted the `L5/sweep_mu*` runs' step ends by 1e-13 s and they moved
  0.0136 rad mid-run against a linear response of 4.6e-3 rad, back within
  1.4e-4 rad by the last frame: chaotic there. A golden move on those
  runs is read as the mechanism's (`CONTRIBUTING.md`, `golden.rs`'s
  header, `model.md`'s "The step").
- **25.8 degrees** (rung P.3). A wrap's or drum's default `ref` is y where
  the axis's x part is 0.9 or more; the scene format's page said within
  26 degrees of x and the model page 25.8, each typed in. The share is
  now one constant, `solver.ref_fallback_x` in `involve limits`, and the
  pages print acos of it to one decimal: 25.8.
- **The tests.** None loosened. New: `a_heavily_damped_catch_is_split_at_its_contact`
  (836.38 N, 0.70 of the law's, the split model's to 1.4e-6),
  `split_least_is_the_halvings_floor`,
  `the_split_line_is_said_only_when_a_step_was_split`,
  `strings_are_escaped`, `the_locate_lands_on_the_slack_side_within_its_tolerance`,
  `a_crossing_at_the_solves_resolution_is_not_split`,
  `the_splits_floor_is_judged_on_the_located_instant`,
  `a_telemetry_file_that_cannot_be_written_is_said_and_the_run_goes_on`,
  `a_wrap_come_off_carries_the_tension_through`,
  `a_crossing_held_at_its_rest_length_is_located`,
  `the_refs_fallback_angle_is_acos_of_its_share`. Changed: the motor
  calibration's expectations moved with the split (its cord comes taut
  again at 0.0305 s; q 0.7831003890 to 0.7831012812, Newton 5457 to
  5470, the patched Python engine locating the same instant to the bit);
  the heavy catch's bound from 0.5 % to the split model's own response
  to a drift of the locate's tolerance (5.8e-6, 1.30 times `split_tol` h
  over the remainder); the slack-side test reads slack as within the
  solve's resolution; the docs tests' telemetry text and the scene
  format page's angle.
- **What moved.** Rung P.2 moved 54 of the 232 golden files and P.1 and
  P.3 none: 38 runs' `tendon.npz`, the energy array alone (the 15 damped
  T1 runs' `node` and `damp` together by up to 6.24e-6 J,
  `T1/step_tackle_x0.5`; the 22 L5 runs and `T2/r4_stroke`, undamped,
  `node` up and `balance` down by at most 2.18e-13 J, a term within the
  row's resolution left to the balance), and 16 `summary.md` energy
  lines. Every other array byte for byte. The reference set's T1, T2 and
  L5 outputs were made again with them (and every `trajectory.npz`'s
  meta stamp, 1.2.1 to 1.3.0), each with a bookkeeping line in the
  manifest. Of the 150 frozen viewer responses, 3 of the faults run's
  19 moved, as above. Outside the golden set, P.3's locate fix (the slack
  side within the solve's resolution) moved 1,019 of the 1,571 sweep,
  stress and example runs it was measured on: the four splitting docs
  examples by at most 8.2e-8 N, sweep tensions by up to 0.22 N and one
  b1 stop force by 3.0 N at single frames. The five shipped examples are
  packed by 1.3.1. The old golden digests (sha256 prefix):

  ```
  L5/cycle/tendon.npz c06483d0e7133c80
  L5/cycle_down/tendon.npz 6eaad2d3749ace9c
  L5/cycle_h0.5ms/tendon.npz 9404315648eba311
  L5/cycle_horizontal/tendon.npz a5ad4bf601b64358
  L5/cycles3/tendon.npz 9e83d8a730a57b18
  L5/cycles3_h0.5ms/tendon.npz 36c24764f5076d25
  L5/push/tendon.npz f7270f65de3d3dd5
  L5/push_lock_shim/tendon.npz 5aaea6d1733ffe54
  L5/push_mu0/summary.md 7019eae95ceaab9c
  L5/push_mu0/tendon.npz c2203303f4e39b29
  L5/stroke/tendon.npz 6b4b11c9b59b8b90
  L5/stroke_lock_shim/tendon.npz 562db352989f261d
  L5/sweep_mu0.05/tendon.npz 6d01e5550633697c
  L5/sweep_mu0.06/tendon.npz 08e3e9f9abcb2a53
  L5/sweep_mu0.07/tendon.npz 38563c1d407b278f
  L5/sweep_mu0.08/tendon.npz 0f7b55bb8c738fe2
  L5/sweep_mu0.09/tendon.npz eff1a9e82f60c721
  L5/sweep_mu0.1/tendon.npz 15b7fe7418268718
  L5/sweep_mu0.11/tendon.npz 2fb9cc73b6592721
  L5/sweep_mu0.12/tendon.npz e91ed8f7de067f21
  L5/sweep_mu0.13/tendon.npz 602fe382f51f98cd
  L5/sweep_mu0.14/tendon.npz 7c3fcc19ed9c92c2
  L5/sweep_mu0.15/tendon.npz 288ab761e155f661
  T1/capstan_120_mu0.1_x1.01/summary.md 6ab5284e829a4946
  T1/capstan_120_mu0.1_x1.01/tendon.npz ceefdbf542260fc0
  T1/capstan_120_mu0.3_x1.01/summary.md 1a30fbb8dafe58a3
  T1/capstan_120_mu0.3_x1.01/tendon.npz efe7e755430d2d56
  T1/capstan_180_mu0.1_x1.01/summary.md 17ca8cd875e12629
  T1/capstan_180_mu0.1_x1.01/tendon.npz e0f12e7c19c20d84
  T1/capstan_180_mu0.3_x1.01/summary.md b314b1a096ac0840
  T1/capstan_180_mu0.3_x1.01/tendon.npz 88197c0d2307d0b4
  T1/capstan_540_mu0.1_x1.01/summary.md fc7436b676d03499
  T1/capstan_540_mu0.1_x1.01/tendon.npz 563273d9beb7ca68
  T1/capstan_540_mu0.3_x1.01/summary.md a030508ce7eecaa5
  T1/capstan_540_mu0.3_x1.01/tendon.npz 83ec4cb92e3cf6f1
  T1/step_capstan_x0.5/summary.md 2f20a45fa4ad0d19
  T1/step_capstan_x0.5/tendon.npz 0d687c926f2382b7
  T1/step_capstan_x2/summary.md b3aa33139f85e192
  T1/step_capstan_x2/tendon.npz e9acf3c5a8282480
  T1/step_tackle_x0.5/summary.md 7c8e90905c140f68
  T1/step_tackle_x0.5/tendon.npz 8acc436d9301a0db
  T1/step_tackle_x2/summary.md 5b477b52e60fcec1
  T1/step_tackle_x2/tendon.npz 4cc4db5f9db33086
  T1/step_work_x0.5/summary.md 74fa3066e1b3ce17
  T1/step_work_x0.5/tendon.npz 0a102809fb3b1f30
  T1/step_work_x2/summary.md 789e75d75b21dea2
  T1/step_work_x2/tendon.npz 34d6311c6d50ff26
  T1/tackle_mu0/summary.md b3c16f5055167fd9
  T1/tackle_mu0/tendon.npz 26ce8d214255f4ea
  T1/tackle_mu0.2/summary.md f5e29fb2035bf1d7
  T1/tackle_mu0.2/tendon.npz 34aa93ad392b3f17
  T1/work/summary.md de5bd65f2bac0b76
  T1/work/tendon.npz 6490104aefe6bbb8
  T2/r4_stroke/tendon.npz 07ecd896aa21a5fc
  ```

  Trial 3's three mechanisms, built from 1.3.0's docs by a stranger, run
  again on 1.3.1: every number its report asserted is the same to the
  digit (the counterweight's resting tension 14.715 N and buffer force
  4.905 N, its landing, the bracket's least gap 0.008530 m; the
  capstan's angle, holds, slips and accelerations; the arm's angles,
  drives and elbow point) but two of the counterweight's: its catch peak
  41.71347 to 41.71354 N (the split, at 0.4291 s, of a lightly damped
  catch) and its energy `node` -2.741e-6 to +1.245e-8 J.

## 1.3.0 - the solver's standing faults (tag `involve-v1.3.0`, 2026-11-15)

The batch "the solver's standing faults" (GOAL.md v1.4, rungs S.1-S.4):
the six behaviours 1.2.1's pages wrote down as they stood, fixed.

- **The run's clock counts steps** (rung S.1). A frame's time is its
  number over `output_rate`, to the bit, and the steps between two
  frames are counted, each ending at its start plus h, the last at the
  frame itself; a part of a step left over under `solver.step_absorb`
  (0.01) of it joins the last whole step. The clock was a sum of steps,
  and after some 70,000 of them a remainder step of 7e-12 s failed beside
  a seated stop: the docs' undamped counterweight stopped at 7.01 s and
  now runs 20 s, 200000 steps, none halved; a `step` of 3.333333e-5 s or
  a rate of 99.99999 frames a second, each of which left a nanosecond's
  step at every frame, runs whole.
- **A segment that runs out ends the run with an event** (rung S.1). A
  tail drawn up to its via or into its wrap's post, or an end driven
  through its via on a slack cord, stops the run at the step it happens,
  exit 1, "cord C's segment N ran out at node K (the via on B)", and the
  last event is `route_run_out` (`segment`, `node`, `span`, `length`,
  `rest`, `step_failed`). It is found by a span come out reversed or of
  zero length, or by a step failing at the smallest step while a straight
  span or a rest length would reach zero within `solver.run_out_steps`
  (10) steps. Before, the run stopped with "the step does not converge"
  and no event, or ran on with the end through the hole. The viewer's
  row and line say it as a sentence first, and its mark sleeves the
  segment. Of 96 tails run into a via or a post, 96 end so.
  `docs/examples/3-capstan` has a variant whose tail runs into its post.
- **An end that passes its node close beside it runs out too** (rung
  S.2). A span turned round while shorter than `solver.run_out_pass`
  (0.05) of its longest is a run-out: `docs/examples/5-drum`'s weight
  wound in past its take-off, 5.8 mm off the drum's tangent, ends at
  0.8152 s, where it ran on 0.12 s with its tension climbing to 1.3e8 N.
  The share is a choice (the model has no contact between an end and its
  node), and an end passing farther off swings round its node and runs
  on.
- **A damped cord's catch runs** (rungs S.2, S.3). A cord with `damping`
  coming taut from slack, over a via or a wrap, one segment first,
  stopped the run nearly always ("the step does not converge"). Three
  changes: the damping's rate is the cord's own stretch's, counted from
  zero for a segment slack at the step's start, so a segment comes taut
  from zero tension; a node holds only where both its tensions are zero
  and a segment beside it is slack, and not beside a stretched segment
  between two nodes on fixed bodies; and a step that stalls where a taut
  cord's `damping` is at least the step (whose resolution halving only
  coarsens) is accepted at float64's floor at any depth, judged at its
  iterate of least residual. Now run whole: 80 pairs laid slack over a
  post (64 run and 16 run out, where 1 ran and 79 stopped), 32 of 32
  weights dropped over a wrap (none ran), 420 of 420 counterweights
  landing on a buffer, 216 of 216 counterweights of the first trial's
  geometry (70 stopped), and 300 stiff, damped cords at a step of 1e-5 s
  (142 stopped before the fix). summary.md says "N steps accepted with
  the residual at float64's resolution". The peak tension is the
  Kelvin-Voigt law's within about a percent up to a damping ratio of
  0.8, 2-5 % low to 1.5, and 9-29 % low where m / c is 3-14 steps: a
  heavily damped catch needs a shorter step; a stiff, damped cord that
  still stops runs at a larger `newton_tol` (3e-8 N for the one
  `model.md` names). `docs/examples/3-capstan`'s 8 s run and
  `9-counterweight`'s variants say what each now does.
- **A motor's current and stalls are monitored** (rungs S.3, S.4).
  `drives[].current` (`i0`, `i_stall`, `limit`), `stall_window` and
  `stall_fraction` were read and used for nothing. Now a motor with a
  current line has its current in `trajectory.npz`'s `motor_current`
  (`i0` while driven, plus (`i_stall` - `i0`) x |torque| /
  `stall_torque`, from the motor's own torque: 0 while a `noback` holds
  the joint, whatever the hold carries); the event `motor_current` fires
  when it passes `limit`, and `motor_stall` when the joint turns slower
  than `stall_fraction` x `noload_speed` x |duty| for `stall_window`,
  each as the Python reference defined them. The viewer reads their
  values in A, N m, rad/s and s.
- **Two refusals** (rungs S.3, S.4). `involve check` refuses a body
  whose mass would come from its mesh and density with `involve run`'s
  words and status, 65 (it passed it, exit 0), the words now without
  "NotPorted:"; a fixed body that a parent carries is refused with words
  about its mass alone, and a fixed body on the world, which has no use
  for a mass, takes its `density` as nothing. A slide on the world whose
  friction entry names a hinge on the world as the body it slides on is
  refused by name, 65, by both (it took the hinge's material and nothing
  else).
- **The golden outputs regenerated.** The counted clock moved 156 of the
  232 golden files (every frame's `t`, by at most 4.41e-12 s; the
  tensions by at most 1.9e-8 N, but for the stick-slip friction sweeps of
  level 5, which part from their first changed step by up to 0.0136 rad
  mid-run, 1.4e-4 rad at the last frame); rung S.2 moved 11 (`T1/faults`,
  whose fold cord had its end driven straight through its via, a
  run-out now, and has it 30 mm aside, its six events unchanged; and
  `T1/work`'s three runs, whose node slides at its drag between two
  stretched segments carrying nothing, by at most 7.25e-9 N). The reference set's T1,
  T2 and L5 outputs are now Involve's own (Python's frozen ones are
  re-made by `freeze_reference.py`); the 150 frozen viewer responses
  hold.
- **Six checks corrected** where a fix showed the check, not the solver,
  wrong (GOAL.md v1.4's ground rule 5, each derivation in the record):
  two string windows that left out the laid frame at t0 by the summed
  clock's roundoff, now `t > t0`; the motor calibration's duty knot, at
  0.21 s exactly on the counted clock (its new expectations the Python
  engine's to 4e-10 with the knot held so); the 900 m counterweight's
  push at 0.7075 s so that it still meets the halving's floor; the two
  floor calibrations, which asserted a floor the damped catch no longer
  meets and now hold their runs with no step halved, the floor held by a
  scene at a `newton_tol` under float64's resolution; and that floor
  scene's cord undamped, since the damped one's steps are now accepted
  at their own size. No check was loosened.
- **Involve and the Python reference now differ by design** at a damped
  segment coming taut from slack (Python stops there) and at a node
  between two stretched segments carrying nothing (`T1/work`, 7e-9 N).
  Level 5's cables have no damping, so its comparison cannot meet
  either; a copy of the Python engine with the same two changes agrees
  with Involve's motor calibration to 4.2e-10 and 9.1e-10 (its two
  cases).

## 1.2.1 - the documentation (tag `involve-v1.2.1`, 2026-11-14)

- **The documentation ships with the binary** (GOAL.md v1.3, rung D.1).
  The folder `docs/` (its index `docs/README.md`, the scene format, the
  outputs, the limits, the viewer and its protocol, the command line) is
  a release asset of its own, `involve-<version>-docs.tar.gz`, packed by
  `tools/pack_docs.sh` and covered by `SHA256SUMS`; `involve help` ends
  naming the folder and the tarball.
- **The command line's page** (rung D.2). `docs/cli.md` is written from
  the binary: every command's help in full, every flag with its default
  and the `involve limits --json` keys that hold its numbers, the exit
  statuses, the environment variables Involve reads, and a worked session
  on the docs' capstan example with its real output. `involve help run` gives
  `--max-memory`'s range (at least 1 byte, under 9.2e18 bytes), and a
  test holds every number in every help text to the limits table.
- **The model's page and the tutorial** (rungs D.3, D.4). `docs/model.md`
  says what each part of a scene does when it runs, its numbers read back
  from `involve limits --json` by a test. `docs/building-scenes.md` builds
  eight scenes step by step (a weight on a cord, a slide on an incline, a
  capstan, a hinge with a motor and a stop, a drum, a two-link arm, the
  design check and `acknowledged`, a mesh and a guide), each a file of
  `docs/examples/` with its numbers derived by hand, and a fast-tier test
  checks and runs every one and holds each number to its outputs; then
  recipes, reading a run back, and a sketch's questions mapped to fields.
- **Clearer words** (rung D.4). `involve help run` and `check` say the
  start checks judge particle cables (`cables[]`) laid through a part,
  while a tendon cord through a part is the run's `route_through_body`
  event and the design check's `cord_clearance` finding. Three refusals
  say what to do: a mass from a mesh's density ("give the body its
  mass"), a `driven` body without a drive (naming an angle table, a
  velocity or a motor), a hinge's joint entry naming a parent the hinge
  does not have.
- **The help says every bound** (the docs' fix round). `involve help run`
  says `--jobs`, `--max-steps` and `--max-frames` take one or more,
  `--jobs` with one scene and `-q` with `--progress` are refused, and a
  scene.json, a folder or an `.isim` needs `--out`; `view` and `serve`
  give `--port`'s range (0 to 65535, 0 a free port); `unpack` says a
  folder that is not empty exits 74, and `view` that 65 is a damaged
  container (any other file is served with its folder); the overview
  says `involve` alone exits 64 and starts from the docs' own capstan
  example. `docs/cli.md` gains each flag's bounds and the hidden
  `--panic-for-test` hook.
- **A damped cord caught over a via or a wrap** (the docs' fix rounds).
  `docs/model.md` and `docs/building-scenes.md` say when a cord with
  `damping` stops the run at a catch ("the step does not converge"): a
  cord laid with `slack` catching a falling load nearly always, a
  counterweight laid at its working tension and landing on its buffer
  mostly not (52 of 60 ran); and what to do: lay the cord at its working
  tension and keep `damping`, take it out if a catch stops and give the
  ringing time or a larger step. The new example
  `docs/examples/9-counterweight` (a buffer and a top stop beside the
  cord) shows it settled, ringing undamped, and a long undamped run
  stopping on a remainder step. The solver is unchanged.
- **After the first trial** (the docs' fix round 2). The pages say how to
  place a stop's two faces, lay a cord at one tension a segment (step 3's
  capstan now is), that the capstan formula is the inextensible limit,
  that the first frame is the laid state with its forces 0, and that a
  segment shrinking to zero length stops a run with no event. The
  refusals of a scene without a cord say a mechanism with none may carry
  one between two fixed bodies.

## 1.2.0 - the viewer as a workbench (tag `involve-v1.2.0`, 2026-11-14)

The batch "the viewer as a workbench" (GOAL.md, rungs M.1-M.6).

- **After M.5's verification.** Nothing of a body at opacity 0 snaps the
  ruler, its frame point included; Frame is offered only when the chosen
  event's mark has something drawn to frame.
- **The release binary's size budget is gone** (owner, 2026-11-13): the
  instruction budgets and the first-frame budget stay.
- **The workbench shell** (rung M.1). The viewer is laid out as VS
  Code is: a header with "Involve" and the version, an activity bar at
  the far left (Files, Bodies, View, Settings: outline icons, the active
  one marked, the View's badged with the run's event count), one side
  column the window's height showing the active view, the 3-D view, and
  the player (transport, speed, plot menu, clock, track) along the
  bottom right of the column. One view at a time; the active icon
  closes the column. Nothing but the user's own view controls moves the
  3-D view: the column lies over it, and a view opened, switched,
  closed or resized by its sash, a section folded, the plot strip, the
  events' line, the read-out, the status line, a tooltip or a change of
  mesh detail (from the View or the Settings) changes neither the canvas
  nor the camera (until now each panel opened or folded, and each mesh
  detail level loaded, fitted the model again). The fit to the part of the view the
  panels leave is made when the user asks for one (Reset view, a
  standard view, a run opened) and kept; a run whose first meshes are
  replaced by another detail level before they are in is still framed
  on its meshes, as a clean open at that level frames it. When the view
  is framed is one rule (`ui/src/framing.ts`): the user's own framings,
  and the run's own framing only until the user moves the camera - after
  that no load, completion or reload re-frames it (a level picked after
  an orbit, its meshes in after the run's last frames, shrank mk2_cycle
  to a third under the user's camera); a framing still owed is made by
  the next Reset view or standard view. The panels' strips and their
  names written down the screen are gone; the axis triad is at the
  view's top right, the run's card at its bottom right. VS Code's
  density, controls and colour roles in both themes: flat docked
  rectangles, 1-px borders, ~22 px rows, 13 px type; views in
  foldable sections (Bodies and Cables; Camera, Section, Display,
  Events), the file tree with chevrons and indent guides and a
  "Collapse all", the settings laid out as VS Code's settings editor.
  The activity bar is the first Tab stop (the arrows between its icons),
  then the column, the 3-D view, the player; Escape closes the column.
  In a window under 1000 px the column starts closed and opens over the
  view above the player; the Files view says "more below" while its
  tree scrolls on; on a phone's width the player's lists take a row of
  their own. Muted words on a selected row are lighter (AA contrast).
  No output byte, golden digest or frozen viewer response moved.
- **The view and the camera** (rung M.2). Choosing an event places it
  in 3-D while it stays chosen: the cord's segment it names sleeved, a
  node's arc sleeved or its point dotted, the body it names boxed (the
  shipped faults run's events marked nothing in the view). The chosen
  body is boxed in the view too, and Escape lets it go (outside the side
  column; inside, Escape still closes the column). An orthographic box
  in the View's Camera section, kept by Reset view and the standard
  views. A ruler in a new Measure section: a distance between two
  clicked points or an angle among three, each snapped to a body's
  frame or a cord's point within 10 px, else to the surface under the
  pointer, read in the settings' length unit beside the last point. A
  turn wound on a drum can be clicked to choose the drum (the cord took
  every pick); "+" zooms a tenth a press (it was a fifth); a marker is
  never drawn under 4 px; the grid's square is a round length (1, 2 or 5
  x 10^n mm, m or in) about a tenth of the model; Settings' Up says so
  beside the menu when the axis chosen is not the scene's gravity's. A
  reload keeps the bodies and cords hidden, the projection and the
  camera the user moved. A mesh that came on a retry after its load was
  framed is measured at the next Reset view. No output byte, golden
  digest or frozen viewer response moved.
- **Playback, comparison and export** (rung M.3). A loop toggle in the
  player (L): playback goes from the end to the start again. A pin (P):
  the frame shown pinned, its bodies drawn as a ghost with the frame
  shown, its place marked on the track and the plot, and the chosen
  body's read-out and the plot giving both frames' values and the
  difference. An Export action on the View's title: the 3-D view saved
  as a PNG at the window's size or 2-4 times it, with or without the
  panels over it; the plotted quantity or every body's read-out saved
  as CSV over the run, the settings' units in its header, every value
  the files' own in full. Item 4's smaller faults: the clock without
  trailing zeros ("t = 0.5 s / 4.4 s"); no exponent form for lengths
  under a thousandth; the legend's scale from 0 to "peak", its title one
  line; the plot's limit label off the trace; an event's row no longer
  cut, its short values first; "tension, the largest along it" and "the
  largest along this cable now"; near-alike mesh levels not offered;
  the card's count of points drawn; the section's default axis for
  parallel slides; a wrap's front coil read under the pointer (and
  said); an example's run and scenes one item in the tree; the ruler's
  reading kept on screen; the standard views' buttons on one line and
  the mesh detail menu's title naming the level. An address the server
  does not have is now a page with a link back to the viewer (it was
  the API's raw JSON; under `/api` the JSON 404 stands). No output byte,
  golden digest or frozen viewer response moved.
- **The wheel's step is a notch on every screen** (during M.3). The
  camera jumped to its zoom bound at one click of the wheel in a window
  whose device pixel ratio was under 1 (an editor's webview at zoom level
  -0.5, a browser at 90 %), and moved half a step a notch at a ratio of
  2: three r160's OrbitControls divided the delta by the ratio as an
  integer. The wheel's delta is now read as notches by its mode (100 px,
  3 lines or a page), 0.95 a notch, whatever the screen.
- **After M.3's verification.** The picture sizes offered stay under
  Chromium's drawing-buffer budget (about 2^25 pixels), so every size in
  the menu is made; on a run of one frame Loop and Pin are disabled and
  the words say "1 row", "1 frame".
- **A step at float64's floor no longer stops a run** (rung M.4a; N.0's
  finding 4). The counterweight pushed at 0.7 s stopped with "the step
  does not converge at h = 3.91e-07 s": the car landing on its buffer on
  a slack cord as the counterweight fell back onto it, Newton stood on
  the nearest double to the sheave node's root, 1.54e-8 N from it, and
  no smaller step could do better. At the smallest step the halving
  allows, a residual at float64's resolution (every row within four
  times one double's reach of every quantity it depends on: the
  unknowns, and from rung M.4b the body positions, so the same scene
  900 m from the origin runs too) is now accepted; summary.md and the
  run's line say how many steps were. This covers a residual float64
  cannot resolve further, not every step that does not converge (the
  push 40 ms earlier still stops a step later, its residual 1e10 times
  its reach). No run that finished before changes by a byte.
- **A cord come off its wrap drawn straight; what the line does not draw
  stated** (rung M.4a). A cord come off a wrap (the run's
  `route_unwrap`) is drawn as one straight line past the wrap instead of
  folding back on itself; a via's fillet stays as drawn. Where the
  solver's length differs from the line (its negative arc on the wrap;
  the sharp corner it keeps at a via), the hover states the difference,
  and N.3's length test holds drawn plus stated to `tendon.npz` within
  0.1 % on every cord-frame, the 13 it passed over included.
- **A tendon event's cord in `/api/events`** (rung M.4a). With
  `cords=1` each event gains `cord`, the tendon cord its `where` names
  (a tendon run's cords are not the scene's top-level cables, so its
  events' `cable` is null); without the parameter the answer is what it
  was, byte for byte. The app asks for it and marks the event's cord by
  it.
- **What no output file holds, named** (rung M.4a; F-1). `ui/README.md`
  lists them: a particle run's slide drive and stop forces, and a tendon
  run's motor current (NaN in every frame). None was added to a file.
- **A server out of descriptors no longer ends** (rung M.4a). A
  connection accepted with the process's last free descriptor panicked
  the HTTP layer (its second handle could not be made) and `involve
  serve` stopped, refusing every later connection; it is now closed and
  the server goes on. Found as a test that failed once under load.
- **Steadier timing tests** (rung M.4a). `tree.test.ts` times its
  reference sort as it times the build, warmed and the least of three,
  and its rows-and-filter check the same way under the same 50 ms.
- **Mesh decimation about twice as fast, the same meshes** (rung M.4a).
  After each collapse the tracked points' reassignment skips the faces a
  bounding box shows cannot be nearest, and the error check asks a
  point's own face first. mk2's drum to 50,000 faces: 598 G instructions
  to 197 G, 41 s to about 18 s; every decimated mesh keeps its bytes.
- **`involve limits`** (rung M.4a; the owner's item). Prints the binary's
  constants, as text or with `--json` as one document, for an agent or a
  scene builder to read instead of guessing: every bound of the scene
  format with the fields it holds, the formats' versions, `involve run`'s
  defaults and caps, the solver's tolerances, the design check's
  thresholds, the viewer's server bounds and the exit statuses. Each
  value is the constant the code enforces; `docs/limits.md` (generated)
  says what each key is, and a key once printed is never renamed or
  dropped (`tests/limits_keys.txt`).
- **A body's `parent`: serial joints in the scene format** (rung M.4b;
  N.0's finding 3). A body may name the body its joint is on (an
  elbow's upper arm); left out, the world, so every scene reads, runs
  and is written as before, byte for byte (the field is written only
  when set). The parent is another body of the scene, its chain ends
  at the world within 16 parents (`CHAIN`, in `involve limits`), each
  refused by name otherwise; `docs/scene-format.md` says what it means.
- **Serial joints in the tendon mode** (rung M.4b; the first solver
  change since 1.0). A body jointed to a moving body runs: its joint's
  axis and position move with its parent, its coordinate is relative to
  it, and every point's velocity sums the coordinates up its chain (the
  cords' Jacobians, gravity, loads, stops). A chained coordinate's
  momentum row is Kane's (the bodies' momenta differenced over the step
  and projected on its columns), so the arm's inertia couples its
  joints. trajectory.npz's poses are the world's; tendon.npz's `q`,
  `v`, `drive` each joint's own. Calibrated on a two-link arm: its
  static angles under two cords against the closed form (8.5e-9 rad),
  its drives' torques against the weights' moments (1e-16 N m), its two
  swinging modes' periods against the linearised mass matrix (1e-6).
  A joint in a chain may have a drag, not a mu (refused by name). No
  scene without a parent changes by a byte (the golden digests).
- **`involve limits` names the constants it left out** (rung M.4b;
  M.4a's verifier's fault 3): `--max-wall`'s cap (1e9 s, now said by
  the flag's refusal and `involve run --help`), `--max-memory`'s range,
  the start checks' guide coverage and dense-resampling cap, the most
  samples a sampling makes, a scene's JSON nesting depth and the
  viewer's longest `.npy` header. Its test reads their source files, so
  a constant added there without a key fails.
- **`involve limits` prints a value as its JSON does** (rung M.4b; the
  verifier's fault 4): the shortest decimal that reads back (`1e-12`,
  not `9.9999999999999998e-13`), in the text and `docs/limits.md`, and
  the key column as wide as the longest key.
- **A body's parent in `/api/run`, and a chained body's com** (rung
  M.4b). `/api/run?chain=1` adds each body's `parent` (a name, or null
  for the world) as its last field; without it the answer is byte for
  byte what it was. For a body of a chain in a tendon run the summary's
  `com` is the scene's (the tendon mode's), no longer worked out from
  frame 0 as if the body were at its scene pose there: a chain whose
  drives start away from 0 had its meshes drawn off their joints (154 mm
  on `tests/chain/moved_start.json`'s carriage).
- **The viewer draws and reads a chain** (rung M.4b). A body on another
  body's joint is drawn from its frames' world poses as any body is; the
  Bodies view and the read-out say what it is on ("Fore (hinge on
  Upper)"), and its coordinate is its own on its parent: a hinge's angle
  ("angle on Upper"), a slide's travel in its parent's frame ("travel on
  Arm", tendon.npz's `q`), where measured along its world axis the
  parent's motion would have counted as travel. The plot, the pinned
  frame's lines and the table take the same number.
- **Friction against a chained body refused** (rung M.5; M.4b's
  verifier's fault 2). A slide on the world whose joint entry names a
  body in a chain as the body it slides on (`tendons.joints[].parent`)
  is refused by name, a mu or a drag: the friction's slip was read from
  that body's own coordinate, which leaves out its parent's motion.
- **The design check's stroke sub-steps a chain's summed turn** (rung
  M.5; M.4b's verifier's fault 3). Between two poses the routes are laid
  again in steps of at most an eighth of a turn of any body in the
  world, a chained body's turn the sum of its chain's hinges' (five links
  turning the same way were laid in one step where they needed five). A
  scene without a chain is laid as it was.
- **A body's row says whole what it is on** (rung M.5; M.4b's
  verifier's fault 1). In the Bodies view the kind words ("slide on
  Arm") go whole to a second line under the name when they do not fit
  beside it; at 1400 px they were cut ("Carriage slide on ...").
- **A chosen event framed in the view** (rung M.5; the shipped faults
  run was specks at its home view). "Frame" on the events' line under
  the view, or F, turns no camera but moves it to the chosen event's
  mark, centred in the part of the view no panel covers and filling it
  as the home view fills it with the model. Choosing an event still
  moves nothing.
- **After M.5's audit** (`out/next/M.5/audit/report.md`). An event
  chosen while its frame is still loading is marked, named under the
  view and offered to Frame only once that frame is shown (A-1: its
  mark was laid on the frame still shown, and Frame framed a place 43
  mm from the event's). A body at opacity 0 is no longer picked: the
  pointer reaches the body behind it (A-2). A body's or an event's box
  drawn when another run is opened is freed (A-3: one geometry leaked
  a run). The track's event marks lie beside its slider, not inside it
  (A-5: buttons nested in a slider, a serious accessibility finding the
  axe pass now meets on a run with events). The ruler snaps only to
  what is drawn (C-1, the audit's check: with a body at opacity 0 it
  measured that body's unseen surface).

## 1.1.0 - the viewer batch (tag `involve-v1.1.0`, 2026-11-13)

The viewer batch (GOAL.md, rungs N.0-N.7): the viewer made general,
audited, fixed and finished. Every run's numbers are as 1.0.0's: no
output byte, golden digest or frozen viewer response moved; the
trajectory's meta and a packed container's manifest now name 1.1.0 as
their writer (the five `examples/` packed again for it, nothing else in
them changed).

- **The closing walk-through, round 5** (rung N.7). The shipped faults
  run's unwrap no longer reads "inside False": a flag in events.csv
  (written `True` or `False`, as the reference wrote it; the file is
  unchanged) is put in words, "no neighbouring point inside the
  circle", and an event's angles to a thousandth of a degree with
  trailing zeros dropped ("in 0 deg, out 90 deg", not "in 0 deg, out
  90.000 deg"). At 360 px a body's row in the Bodies panel puts its
  name whole on one line and its opacity slider under it (every name
  was cut). A body hovered or chosen draws its edges in the theme's
  marked colour (on black, the lit frame of the relay came to its
  edges' grey and its sheaves vanished). Of the smaller items: times in
  as many decimals as the run's frame step needs ("250 ms", not
  "250.000 ms"); a speed under one float32 step of the frames reads 0
  (a carriage at rest read "-0.0014901 mm/s"), and a number whose
  rounding carries keeps its figures ("1000.0", not "1000.00", beside
  "1500.0"); a press near either end
  of the track is that end's frame; the Settings, Bodies and View
  panels say "more below" while they scroll on; at 360 px the open View
  panel sits under the title; the line under the track is held while a
  run has events (a hint until one is chosen), so choosing one no
  longer grows the bar.
- **The closing walk-through, round 4** (rung N.7). The middle of a
  body drawn as a marker is the body's, to hover and to click (a cord's
  end sits at the marker's centre and won the pick, so clicking the
  middle of the capstan's M1, as the README says to, chose nothing): a
  cord's end buried in the body it is fixed to, deeper than the cord's
  drawn radius, gives the pointer to the body, at any size the marker is
  drawn (a tap on a phone included); anywhere else a cord in reach is
  named first, as before. The events list
  takes the View panel's free height (it was capped at 160 px and cut
  the faults run's sixth event in half with the panel's space unused). A
  depth the route monitor gives as `inf` reads "over 4 cord radii (deep
  inside the part)"; summary.md's "deepest inf mm" is unchanged (an
  output file) and `docs/outputs.md` and the README now say what it
  means. With the grid hidden the legend no longer describes it.
- **The closing walk-through, round 3** (rung N.7). The plot's min and
  max labels and its menu follow a change of units (after Lengths = in
  they kept the millimetres' numbers, "max 60.000 in", and the menu said
  "mm"; forces the same). The mesh detail menu offers only the levels
  that draw differently for the run (a run whose meshes are all under
  the coarser caps offered "5,764 faces" three times), and the settings
  name the levels "At most 40 % of full". Tab runs as the page reads:
  the settings, the files, Bodies, View, the 3-D view, the timeline (the
  view came first in the page and the settings and files after the
  timeline; opening a run moved the first Tab to the Bodies panel). A
  malformed run id in the address is told so ("400 bad run id" was
  hinted as a request larger than the server's limits). Under an
  unreadable run's error page the View panel no longer keeps the run
  before's mesh detail and grid, and the plot's menu says "plot:
  nothing"; at the largest text size the settings grow with their words
  over the files panel. In `involve-examples`, the arm's, mast's and
  counterweight's READMEs name a cord's colour by its place on the
  legend's tension bar, not "warmer" or "the dark end" (the two themes'
  bars run differently).
- **The closing walk-through, round 2** (rung N.7). A tooltip is
  opaque (over the View panel the panel's words showed through it). At
  the largest text size the file tree's names stay whole: the open files
  panel grows with the text, and a row's frames and duration give way
  before its name (they were cut to "a..", "re..." beside a whole meta).
  The timeline's track is a slider in the Tab order: the arrows (Up and
  Down too) step, Page Up and Page Down go a tenth of the run, Home and
  End the ends (a keyboard could only step frame by frame). The settings
  keep Tab inside themselves, and Escape closes them from anywhere (Tab
  went on to the Bodies panel under them; Escape worked only inside).
  On a touch screen a tap's tooltip goes at a press anywhere but the 3-D
  view (it stayed over the model after a tap on the timeline). An
  event's value no longer splits from its unit at a line's end. In
  `involve-examples`, the counterweight's README says why the cord's
  colour barely changes (the scale is a landing spike's) and to plot its
  tension, the winch's to turn the view before closing in on the drum.
- **The closing walk-through, round 1** (rung N.7: a stranger with the
  binary, `involve-examples` and the READMEs walked every example and
  every part of the viewer). The solver's floating-point residue reads 0
  in the read-out and the plot (a drum at rest read "-1.272e-13 deg/s",
  a stop let go "-1.14e-21 mN"): a value under a millionth of its
  quantity's size in the run, never less than the model's size or the
  run's largest force. The mesh detail menu names each level by the
  faces it draws for the run, all bodies together, as the info panel
  counts them (it named the cap a body). An event's values are named and
  in units in its row ("tension 13.2 N, limit 11.1 N", "depth 0.505 mm,
  clearance 0.500 mm"; they were raw SI in the browser's tooltip alone),
  a click on an event or its mark writes it under the track, a cord's
  row gives its overload limit (break load over safety factor), and its
  tension's plot draws that limit across it. The wheel and a pinch zoom
  toward the place under the pointer (they closed in on the model's
  middle, so a part pointed at left the screen), and the README says
  how to pan. The section's menu says "along an axis" and "across an
  axis" (its words were cut off at 1400 px).
- **Polish** (rung N.7). "Involve" and the server's version at the top
  left (from `/api/status`, which now also gives the `commit`; the
  commit on hover), the page's title the run's name. A light theme and a
  dark one, each designed: the 3-D background, grid, edges, the tension
  ramp, the slack and the stored colours chosen for each and their
  colour differences measured in a test; the default follows the system
  (in the VS Code editor, the editor's theme). A settings panel (the gear
  by the title), each setting with its reset and all reset at once,
  remembered in the browser and working without storage: theme;
  typeface, text size and numbers in even-width or monospaced figures;
  the units and digits of lengths (mm, m, in), forces (N, lbf) and times
  (s, ms); the speed, cable width, mesh detail and edges a run opens
  with; the up axis and the grid; motion. Icons on the transport and the
  panels' buttons; one spacing and one type scale; focus rings and AA
  contrast in both themes (an axe-core pass in the e2e suite). Panels
  and folders come in briefly, the camera eases to a reset or standard
  view (the view decided at the click, an action never kept waiting), a
  mesh load shows its progress; none of it under reduced motion, and
  never the simulation. The words read through once (one voice). Fixed
  from the second audit pass: an empty `?run=` opens nothing (it named
  a run ""), the axes triad no longer covers the info panel at 360-420
  px, the status line, the plot's labels, the tooltip of a tap and the
  plot's menu no longer cover what they sat over, and a scene alone's
  read-out says why it has no travel or forces.
- **The UI audit's features, part 2** (rung N.6 of the viewer batch:
  F-1 to F-5). Click, tap or Enter on a body (or its name in the list)
  and the info panel reads its travel or angle and speed at the frame
  shown, its drive's force or torque and its stops' forces; one quantity
  (a cord's tension, a body's travel, angle or speed, a drive, a stop's
  force) plots over the run under the timeline, the playhead shared, a
  value read at the pointer and a press going to its frame. A body under
  the pointer is lit and named with its kind, its row marked, and a row
  hovered lights its body. "along -X", "along -Y" and "along -Z" look
  along each world axis at the home distance; the world's axes and
  gravity are drawn in the view's corner as the camera turns, and the
  legend gives the grid's square. `/api/turns` takes `joints=1` for each
  moving body's drive and each stop's force from `tendon.npz` (without
  it the answer is unchanged; any value above 0 means 1, as for
  `bends`; the reader is bounded, refuses a file of another scene's
  joints by name, and is fuzzed). A run whose joints the server refuses
  (a scene edited after its run) still has its cords laid from their
  turns: only the forces are lost, and the read-out says so.
- **The UI audit's findings acted on, part 1** (rung N.6 of the viewer
  batch). Keys go to the focused control (a slider its arrows, a box or a
  button Space), the 3-D view takes the focus by Tab and its keys orbit,
  pan and zoom; every control shows a focus ring and every show / hide box is
  named; event list items are buttons. In a window under 1000 px the
  panels fold to strips and open one at a time, the timeline wraps and
  the clock stays on screen; the bodies and view panels fold in a wide
  window too, and a trip through a narrow window gives the files panel
  back as it was. `involve serve` says (README) that a folder linked
  into a root is not listed. The home view fits the model into the part of the window
  no panel covers; the zoom is bounded both ways; a cord is never drawn
  under 3 px across at the orbit's centre. A tap on a cord shows its
  tooltip; controls are 32 px tall under a touch screen. The address
  follows playback, a garbled `frame=` opens frame 0 (it hung the page),
  and Back and Forward move between runs. Frames and meshes that failed
  because the server was away are asked for again; a detail change shows
  its progress, keeps what is drawn and says what did not come. Fixed
  too: the clock's stale "loading", a GPU grid leaked at every framing,
  a stale tooltip, an unbounded typed section offset, a retry at the
  wrong frame, the info panel counting hidden bodies, the status line's
  width; an opacity change no longer rebuilds a shader, and the cord's
  tube is built about twice as fast. Outside the app: `involve check`
  refuses a moving tendon body with no mass or inertia about its axis
  with `involve run`'s words; `docs/scene-format.md` says a drum's
  `wound` is an angle in rad and what the tendon mode takes for a left
  out `com` and `inertia`; the route monitor's inside test no longer
  calls a point outside a mesh's box inside (a false
  `route_through_body`). No output byte and no frozen viewer response
  moved.
- **Examples of mechanisms**, outside Involve: `../involve-examples`
  (rung N.0 of the viewer batch) builds eight mechanisms (nine since N.1) in Python and
  CadQuery into scenes, runs them and asserts what each run shows. The
  program is unchanged by it. It found two places where
  `docs/scene-format.md` does not say what the tendon mode does (a
  drum's `wound` is an angle in rad, not a length; a moving body's
  left-out `com` and `inertia` are its origin and none, not the mesh's),
  a two-hinge chain the format cannot express, and one scene whose step
  does not converge; GOAL.md's design record holds the detail.
- **The shipped examples drawn properly in the viewer** (rung N.4). A
  tendon scene opened alone lists its cords and draws them as laid (it
  showed "0 cables" and none: the summary read the particle solver's
  empty list); a body with no mesh is drawn from its scene - a wrap or
  drum on it as a see-through cylinder at the node's radius, a cord's
  end as a knot, a hole as a ring, a moving body as a marker sized to
  its mechanism - where it was a dot 1 % of the scene's size; a run in
  which no cord carries load says so in the legend instead of printing
  the scale's floor (1e-9 N) as ticks. A new endpoint, `/api/nodes`,
  gives each cord's nodes in their bodies' frames. No answer the viewer
  gives for a run changed; a tendon scene alone's `/api/run` and its
  `/api/runs` entry did (ui/PROTOCOL.md).
- **A general section tool** (rung N.1). The section cut no longer
  assumes a telescoping part (one axis from the first sliding body, cut
  through the model's middle, sliders ranged for something long and
  round). The plane is placed by a reference the user picks - a world
  axis, any body with a joint axis (a slide, hinge or driven body,
  through its own axis line), or the view direction taken when chosen -
  and either contains that axis (turned about it from the body's own
  frame x) or is normal to it; it stays where the scene's start put it
  or is carried by its body each frame; the "move" slider spans what is
  visible along the plane's normal over the run, in mm, with a box for
  an exact offset; a flip keeps the other half; the cords can be cut
  too. The panel names the plane ("containing Crank's axis, turned 30
  deg") and says why its default axis is the default. A scene whose
  slides share one axis opens cut as before (r4: the same plane, the
  same picture); one whose do not, or that has none, defaults to world
  up. The e2e suite has its first fixture that is not a lightsaber:
  `involve-examples`' relay (two slides on different axes, a hinge, a
  wrap of more than half a turn, a drum of several turns).
- **A file tree in place of the run drop-down** (rung N.2). A panel at
  the left edge shows what the server serves as it is on disk: its
  roots, the folders, and each run (a loose run is its folder, one
  item), scene alone and container (`.isim`, `.iscene`) with a kind
  mark and, for a run, its frames and duration; an unreadable one
  greyed, the server's reason on hover, opening onto the error page.
  The open item is highlighted with its folders opened, also from a
  `?run=` address; the folders opened are remembered in the browser; a
  filter narrows the tree to matches and their folders; "refresh"
  re-reads the list and keeps the open run; the arrow keys, Home, End
  and Enter work in the tree without reaching the timeline. The panel
  collapses to a strip, and starts as one for a single item (the VS
  Code editor, `involve view FILE`) or a window under 900 px. Built in
  the app from `/api/runs` as it was (the server already walks its
  roots for every request): no protocol change. A run that cannot be
  opened no longer leaves the last run's bodies and legend beside its
  error page.
- **Cords drawn as rope** (rung N.3). A tendon cord is drawn as the
  solver models it, not through the handful of points a trajectory
  keeps: an arc round each wrap (through its whole turns), every turn
  wound on each drum, turning with the drum and paying out and taking
  up as the run does, a fillet at a via on an edge or rim guide, a
  corner at a via without one, straight spans between. Its length is
  the solver's within 0.02 % on every frame tested (0.1 % promised).
  Each cord is one continuous tube (no gaps or crossings at its joints,
  smooth shading, round ends) over the 1-pixel line. The turns on a
  drum carry no tension in the model and have their own colour,
  "stored", in the legend. The tooltip names the place: a span between
  two named nodes, a wrap, a drum's turn ("wound on Drum, turn 3 of
  7"). Two additions to the protocol: `/api/turns` (each wrap's angle
  and each drum's wound length a frame, from the run's `tendon.npz`,
  which the viewer now reads, bounded and refused by name) and
  `/api/nodes?bends=1` (each via's bend radius). Without them every
  answer is as before; `/api/frames` and its format are unchanged. A
  particle run is drawn through its points as before, in the new tube.

## 1.0.0 - v1 (tag `involve-v1.0.0`, 2026-11-11)

Involve as a program of its own: a stranger downloads one file, runs the
examples, opens the result in a browser, and never sees a crash. The
physics is phase R's, bit for bit: on x86-64 Linux every output file of
the 58 golden runs is 0.2.0's, byte for byte, but for the version the
trajectory's meta names (`"involve": "1.0.0"`).

**What a user notices**, against 0.2.0:

- **Binaries.** One file per platform: Linux x86-64 and arm64 (static:
  any distribution, no library needed), macOS arm64, Windows x86-64, with
  `SHA256SUMS`, and `involve-1.0.0-examples.tar.gz` (five small scenes).
  The static Linux binaries have no GPU probe and say so (`gpu: none
  (static build, no probe)`); the solver runs on the CPU everywhere.
- **The x86-64 binary needs an x86-64-v3 CPU** (AVX2 and FMA: Intel
  Haswell, AMD Excavator, 2013 - 2015, or later). On an older CPU it stops
  before anything else with exit 69, naming what the CPU lacks and the
  command that builds Involve for it (`RUSTFLAGS="-C
  target-cpu=x86-64-v2" cargo build --release`: the same bits on a CPU
  with FMA, within the stated tolerances without it, about 2x slower).
- **One file per scene and per run**: `.iscene` and `.isim` (zip
  archives); `involve run x.iscene` writes `x.isim` beside it; `involve
  pack`, `unpack` and `view` (serves one file and opens the browser).
- **The start checks pass on real designs**: a guide is judged against
  its own mesh's tessellation (a stop face may span a notch), so a scene
  that is right runs without `--no-check`.
- **Inputs refused by name**: a NaN, a negative mass, a step of 1e-30 s,
  a field the format does not have - exit 65 naming the file and the
  field, at load. `docs/scene-format.md` lists every field, its default,
  its bounds and every rule (generated from the reader's own tables).
- **Exit statuses** a script can act on: 0 done, 1 stopped, 2 refused to
  start, 64 usage, 65 invalid input, 69 this CPU, 70 a bug (with a report
  saying where to send it), 74 I/O, 130 a second interrupt.
- **Runs that fail well**: every file written whole or not at all; Ctrl-C
  finishes the step and writes everything, marked stopped; a progress line
  on a terminal; caps `--max-steps`, `--max-wall`, `--max-memory` (default
  4G) and `--max-frames` (default 10^8), each refusal naming its flag; an
  output folder that is not empty refused unless `--force`.
- **The viewer bounded**: loopback only, every request, connection and
  decimation limited, a graceful stop on Ctrl-C, an unreadable run shown
  as an error page with the reason.
- **Involve's own design check** (`involve check`): cord clearance, bend
  radius, wrap and via angles, capstan, drum capacity, stops, plausible
  values; opt-in for `involve run` (`--design` or the scene's
  `design_check: true`), never changing a run's outputs.
- **Documentation**: `involve help` and `involve COMMAND --help` for every
  command and flag (what, default, why); `involve version --json`;
  `docs/scene-format.md`, `docs/outputs.md`; the README's quick start.

**Known limits** (`STABILITY.md`): the macOS, Windows and native arm64
binaries are built and checked by CI, which has not run yet (no remote:
their first run is the release's); Windows' console Ctrl-C is untested; a
thread the system refuses to create crashes the viewer (exit 70); a CPU or
hypervisor that lies about its features gets an illegal instruction. Not in
v1: the particle solver, contact, live streaming into the viewer.

The rungs (GOAL.md holds the record of each):

- **V.9** - publishable. `involve help [COMMAND]` and `--help` / `-h` on
  every command, each flag with what it does, its default and why (a test
  holds every parser's flags to its text: `involve serve --help` used to
  say "--help needs a value"); `involve version --json`; `--max-frames N`
  (V.4's 10^8 cap made a flag, at most 2^32 - 1, the refusal naming it;
  the owner's ruling during V.7); `docs/scene-format.md` generated from
  the scene crate's field tables, defaults, bounds and rules
  (`involve_scene::format`, `tools/gen_format_docs.sh`; tests hold the
  table to the reader and the validator, and the file to the generator)
  and `docs/outputs.md`; five examples (`examples/`, the smoke scenes
  packed, 1 - 47 KB) shipped as `involve-<version>-examples.tar.gz`
  (`tools/pack_examples.sh`, reproducible); the README's quick start,
  followed by a stranger from download to viewer; version 1.0.0 (the
  trajectory meta's `involve` with it; the golden digests, made by 0.2.0,
  are compared with that stamp set back by a hidden test hook, so every
  other byte is still compared). No physics byte moved.
- **V.8** - portability. The x86-64 binary (built for x86-64-v3) asks
  the CPU before anything else and refuses one without AVX2 and FMA by
  name - exit 69 (new), the features it lacks, and the from-source
  command `RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release` -
  where it used to die of an illegal instruction (`raw-cpuid` added: std's
  detection is folded to `true` in such a build, and CPUID is `unsafe`).
  The v2 build proven once: the 58 golden runs to the bit on a CPU with
  FMA, about 2x slower (README). Static builds' `involve version` says
  `gpu: none (static build, no probe)`. `crates/involve/tests/platform.rs`:
  any binary on the smoke subset (and the 38 reference runs) judged by
  RUST-GOAL's tolerances; `tools/platform-check.sh` (version, a clean run,
  the comparison) in CI's release job on all four targets. The smoke
  subset gains r4's stroke. `.gitattributes`: test data keeps its line
  endings on Windows. No output byte moved.
- **V.7** - Involve's own design check (`crates/design`), written fresh:
  `involve check` lays the routes at rest and along the drives' stroke
  without solving and prints findings (REFUSE / WARN, class, region,
  time, reason, adjustment) in nine classes - cord clearance to every
  part, bend radius, wrap and via angles, capstan ratio, drum capacity,
  stops, plausible values and units; `--json` for a document. Enforced by
  the scene's `design_check: true` (refused by name until now) or
  `--design`: a REFUSE stops `run` before the solve (exit 2, the refusal
  written as the start checks write theirs) and makes `check` exit 2.
  `acknowledged` patterns on `class:region` turn a finding into a note.
  New optional cable field `min_bend_radius`. Not enforced, `run` does
  not run it: no output byte moved. Fixtures for each class under
  `tests/design/`.
- **V.6** - tests and measures. Two tiers: plain `cargo test --all` is
  the fast tier (22 s here; the reference tests print SKIPPED even when
  `reference/` is there), `--features reference` the full tier (a missing
  set fails it; `INVOLVE_REQUIRE_REFERENCE` is gone). Budgets as tests
  (`tests/budgets.toml`, `--release --features budgets`): callgrind's
  instruction counts of `involve run` on r4's stroke and mk2's cycle
  against R.8's (+5 % fails), the release binary's size (+10 %), the
  time from starting `involve serve` to the cycle's first frame chunk
  (0.2 s). `cargo deny` (`deny.toml`) and `cargo audit`
  (`.cargo/audit.toml`) clean, `cargo doc --no-deps -D warnings` clean
  (its broken doc links fixed), all three in CI on every push; the
  scheduled full tier caches the reference set and runs the budgets.
  `STABILITY.md`: every crash class with what covers it and what does
  not. New tests: a server out of file descriptors recovers, a run with
  none spare runs, a port in use is 74. No output byte moved.
- **V.5** - the viewer bounded. Requests past a size limit are refused
  (414, 431, 400); a connection that sends nothing, a head too slowly, a
  body it declared, or never reads its answer is closed on a time limit
  (the vendored tiny_http's clocks), an unread body drained by its
  connection's thread, at most 256 connections; an answer has 30 s (503,
  `Retry-After`). Decimations bounded: at most `--decimate-jobs N` at
  once (default half the cores), one request computing a level however
  many ask, a bounded queue and wait (503 with `Retry-After`), 300 s
  each. The disk mesh cache's entries written atomically
  (`involve_atomic`) and verified by SHA-256 on every read, a corrupt one
  removed and computed again. Answers' bodies shared, not copied.
  `/api/status`. SIGTERM / Ctrl-C shut the server down gracefully (exit 0;
  a second signal 130). The app shows an unreadable run as an error page
  with the server's reason. npz files other tools wrote are read: Python
  2's `L` in a shape (fifteen variants tested); a refused trajectory's
  message names its file. `tools/load.sh`: twenty clients on a cold cache.
- **V.4** - runs that fail well. Every file `involve run` writes goes to
  `NAME.part`, is fsynced and renamed (the folder synced on Unix), so a
  kill or a full disk leaves no half file under its name; a disk full, a
  read-only or unmakeable target is a message with the path and the
  system's error, exit 74. The output folder must be new or empty and an
  `.isim` must not exist, unless `--force`, which replaces only Involve's
  files and removes the `.part` files a run that did not finish left.
  Ctrl-C / SIGTERM finish the step, write every file and mark summary.md
  `stopped: interrupted at t = ...` (exit 1); a second one stops at once
  (130). A progress line on a terminal (`-q`, `--progress`);
  `--max-steps`, `--max-wall`; a run of more than 10^8 frames, or whose
  frames' memory estimate passes `--max-memory` (default 4G), refused
  before it starts (2); `--dry-run` prints the estimate. The start checks
  no longer resample a guide far off a coarse mesh at millions of points
  (`guide_not_resampled`, capped at 2^22). The `ctrlc` crate. No output
  byte moved.
- **V.3** - inputs refused at load by field name (`involve_scene::validate`):
  every number of a scene finite, each quantity within a documented range
  (`validate::LIMITS`), at least one body, unique names, known bodies, no
  joint cycle - 65 naming the file and the field, where a NaN mass or a
  1e-30 s step reached the model; every reference scene passes. A mesh that is
  not an STL, has no facets, a coordinate that is not finite or past 1e6,
  or claims more than 1e7 facets is refused by name (65) instead of read
  as an empty mesh. `--duration` takes (0, 3600] s. The viewer: a bad
  `events.csv` row is a 422 naming the row (was 500), a truncated npz
  member names its header's shape; a request line of HTTP/2.0 or later no
  longer hangs its connection (`tiny_http` 0.12.0 vendored with a
  one-line fix, `vendor/README.md`); a mesh budget below what a mesh can
  reach no longer loops forever. Eleven libFuzzer targets (`fuzz/`), their
  corpus committed, `tools/fuzz.sh`, a weekly CI job. No output byte
  moved.
- **V.2** - the golden digests (`tests/golden_digests.json`, the 58
  golden runs' sha256, checked by the full tier); Google's Rust style
  (`rustfmt.toml`, the tree reformatted), clippy's `pedantic` group and
  `unwrap_used` / `expect_used` / `panic` denied outside tests,
  `CONTRIBUTING.md`'s review checklist. Exit statuses documented in
  `--help`: a scene that is not valid now exits 65 and a file that cannot
  be read or written 74 (both were 1, which is now only a run that
  stopped); a panic prints a bug report and exits 70; the viewer answers
  a request that panics 500 and serves on. No output byte moved.
- **V.1** - one file per scene and per run: `.iscene` (a scene and its
  meshes) and `.isim` (a run: its scene and outputs, or a refusal), zip
  archives with an `involve.json` manifest (`crates/container`).
  `involve pack`, `unpack` and `view`; `involve run x.iscene` writes
  `x.isim` beside it (`--out x.isim` or `--out DIR` elsewhere);
  `involve check` and `involve serve --root` take containers, and a
  served folder lists the containers in it. `serve` now refuses a root
  that does not exist. A VS Code extension (`vscode/`) opens both kinds
  of file in the viewer. No output byte moved.
- **V.F** - the start checks judge each guide against the mesh its scene
  references, with a deflection derived from that mesh's own facets and a
  coverage rule (`guide_uncovered` warns, a guide off its mesh is refused);
  every level 5 reference scene but the two `lock_shim` variants now starts
  without `--no-check`. No output byte moved.
- **V.0** - standalone: the web app's source moved here (`ui/`, with
  `PROTOCOL.md`, `tools/build-app.sh`, a release build refusing to run
  without it); the reference set copied in (`reference/`, git-ignored, its
  manifest `tests/reference_manifest.json` committed, `tools/check_reference.sh`,
  `tools/pack_reference.sh`) with one helper for every test
  (`crates/testkit`, `INVOLVE_REFERENCE`); a fast tier that needs no
  reference (`tests/smoke/`); the Python ladder's physics assertions
  rewritten as Rust tests (`crates/involve/tests/level_t.rs`, 30;
  `level_5.rs`, 42) and its viewer tests as `@playwright/test`
  (`ui/e2e/`, 22: 7 in the page, 15 of the server); Apache-2.0
  (`LICENSE`, `NOTICE`); `rust-toolchain.toml`; CI
  (`.github/workflows/ci.yml`: fmt, clippy and the fast tier on every push,
  the app's build, the four release targets on an `involve-v*` tag with
  checksums, a scheduled full tier against the released reference set).

## 0.2.0 - phase R (tag `involve-v0.2.0`)

The tendon mode in Rust, accepted against the Python engine's frozen
outputs (R.0 - R.8):

- R.0 the workspace and `involve version` (with a GPU probe);
- R.1 the scene format (JSON versions 1-3, STL, guides), byte for byte;
- R.2 the geometry and the exact mesh queries, to 1e-12 of Python's answers;
- R.3 / R.4 the model and the implicit step (backward Euler, semi-smooth
  Newton, the capstan at wraps and vias, drums, stops, slide friction,
  motors, the no-back, the energy record);
- R.5 `involve run` and `involve check`: the start checks, the route and
  load monitors, trajectory.npz, tendon.npz, events.csv and summary.md as
  the Python engine writes them;
- R.6 mk2 (a telescoping lightsaber blade) end to end: every level 5 run,
  the dense algebra the reference's own (OpenBLAS's LU kernels), 19 of 22
  runs to the bit, the three others chaotic after a least-norm step;
- R.7 `involve serve`: the viewer's server and the web app in the binary;
- R.8 speed and packaging: several runs side by side (`--jobs`), static
  Linux binaries (glibc, not musl: musl's libm differs in the last bits)
  built reproducibly from a tag (`tools/release.sh`).
