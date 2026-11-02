# Involve — Goal

Involve is a mechanism simulator: rigid bodies, cables, contact with friction,
joints and drives, across the six orders of magnitude a cord-driven mechanism
spans (a 15 µg cord segment against a 100 g motor; a 900 mm blade with
0.02 mm fits). It exists to answer one question about a design: *given the
parts where they start, the cords threaded as they will be threaded, and a
motor turning, does the mechanism do what it was designed to do, and if not,
where does it fail?*

Its first design is `radiant-strike-mk2`. Nothing in Involve may know that.
mk2 exports a scene; Involve runs scenes.

## What Involve is, and is not

**Is:**

- Rigid bodies given as watertight meshes (STL), with mass properties.
- Cables (cords, strings) as flexible, nearly inextensible, nearly
  unbendable 1-D bodies that slide over, wrap round and pass through the rigid
  bodies with Coulomb friction. Knots, loops and ties are geometry, not
  special cases.
- Contact between any cable and any body, and between bodies, at the accuracy
  of the meshes.
- Joints (hinge, slide, fixed) and drives (prescribed motion, torque–speed
  motor, an external controller stepped in lockstep).
- Monitors that turn the state into named events: a cord over its break load,
  a cord out of its groove, a knot through its hole, a body jammed, a motor
  stalled.
- Quasi-static to moderate dynamics: strokes of seconds, impacts of
  milliseconds only as loads, not as wave propagation.

**Is not:**

- Multiphysics. No fluids, heat, electromagnetics, or deformable solids other
  than cables.
- A stress analyser. It reports the forces; the margins on parts are judged
  elsewhere (for mk2, in `mechanics.py`).
- A source of material data. Friction coefficients, cord stiffness, spring
  rates are inputs. Involve cannot discover that resin lips are rougher than
  polished aluminium; it can show what follows if they are.
- Accurate for high-frequency dynamics (impact stress, vibration). A 30 N
  tip hit is applied as a slow push; the hard strike is not Involve's job.

## Boundary: files, not language

Involve is defined by what it reads and writes. The solver behind the
boundary may be replaced without changing either side.

- **Scene in** (`scene.json` + the meshes it names): bodies, cables,
  materials, joints, drives, scenario.
- **Trajectory out** (`trajectory.*`): every body's pose, every cable
  particle's position, every constraint force, at a fixed output rate; plus
  `events.csv` (time, kind, where, value) and `summary.md`.
- Rendering is outside Involve. A trajectory is drawn by whatever the design
  project uses (for mk2, `render.py`, which already draws bodies and cords).

Version 1 is Python with NVIDIA Warp kernels (GPU, float64 positions). If
Involve outlives its first design, the solver layer is ported to Rust behind
the same files, when the algorithms are settled and the port is cheap. The
scene and trajectory formats are therefore versioned from the first commit.

## The scene

Everything a run needs; nothing a run could derive.

| Element | Fields | Notes |
|---|---|---|
| **Body** | name, mesh, density or (mass, COM, inertia), kind: `fixed` / `free` / `driven`, initial pose, material | Meshes are watertight and in the body's own frame. Contact uses the mesh exactly: no convex hulls, no primitives. |
| **Cable** | name, polyline of 3-D points at the collapsed state, diameter, EA (axial stiffness), bending stiffness (may be ~0), material, features | The polyline is the real route: through the holes, round the collar, into the groove. Involve resamples it. |
| **Cable feature: knot** | arc position, effective diameter | A bead on the cable that collides as a sphere of that diameter. It holds because it does not fit through the hole. Nothing pins it. |
| **Cable feature: pin** | arc position, body, point in the body | A particle fixed to a body. The only non-emergent attachment. Used where a sub-millimetre detail (a capstan wrap) is modelled separately; every pin reports the tension ratio across it. |
| **Cable feature: end** | free / knot / pin | |
| **Material pair** | friction coefficient per (material, material) | The only place friction is set. |
| **Joint** | hinge / slide / fixed between two bodies, axis, limits | Used sparingly: tier 1 only (see below). A free body touching another body is the default. |
| **Drive** | on a joint: `angle(t)` prescribed; or motor (stall torque, no-load speed, voltage(t)); or `controller` (an external callback given encoder angle and current, returning PWM) | The motor's torque–speed line is the drive in every real run; prescribed angles are for calibration. |
| **Scenario** | gravity vector, duration, drive schedule, external loads (body, point, force(t)), output rate | Forces on a body stand in for things not modelled (for mk2 v1: the LED spring and sheath pull on the tip). |

Rule: **the scene is generated, never typed.** For mk2 it is written by a
script in `radiant-strike-mk2/src/` from `mechanics.derive()`, the STLs
`export_stl.py` already writes, the poses `assemble.parts()` already
computes, and the cord routes `animate.py` already lays. A number that appears
in a scene came from the design's single source.

## Physics model

- **Solver:** XPBD (extended position-based dynamics) with substeps. Every
  constraint carries a compliance and an accumulated Lagrange multiplier;
  λ/dt² is reported as the constraint force. Rigid bodies follow Müller et
  al. 2020. Contacts and friction are position-level, Coulomb, projected.
- **Cables:** particle chains at a spacing the geometry sets (≤ 0.3 mm where
  a cable can touch a surface of radius ≤ 1 mm; coarser on free runs if
  profiling demands it). Axial constraints along each cable are solved as one
  banded (tridiagonal) system per substep so tension propagates the whole
  length in one pass; the chain is not relaxed segment by segment.
- **Cable–body contact:** each particle queries the signed distance and
  closest point on each nearby body's mesh (BVH, on the GPU). A particle may
  not come closer to a surface than the cable's radius; a knot, its own.
- **Body–body contact:** contact surfaces sampled with points (density set
  by the clearance to resolve) and queried against the other body's mesh;
  the resulting contacts are solved as rigid-body contact constraints with
  friction. Which surfaces are sampled is decided by proximity in the
  initial scene plus a margin, so no part of the input names "the land".
- **Precision:** positions in float64. Relative accuracy target 10⁻⁷ of the
  scene's extent (0.1 µm on a 1 m scene).
- **Determinism:** the same scene on the same hardware produces the same
  trajectory, to the bit. Parallel constraint solves use graph colouring or
  Jacobi with relaxation, never order-dependent Gauss-Seidel; reductions are
  fixed-order.
- **Performance target:** a 2 s stroke of the mk2 scene (~40k cable
  particles, ~25 bodies) in under 15 minutes on one RTX 3090 Ti. A run that
  takes longer is a finding, not a failure.

## Prescribed vs emergent

What Involve is allowed to be told, by tier. Each tier is a milestone; a later
tier removes something from the prescribed column.

| | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|
| Section-to-section motion | slide joints, coaxial, no limits | free bodies; collars, lands and lips are contact | — |
| Cascade (B moves with C …) | **emergent** | emergent | emergent |
| Cable on drum (winding, payout, grooves) | **emergent** | emergent | emergent |
| Cable over lips and fairleads | **emergent** | emergent | emergent |
| Tackle loop round B's collar | **emergent** | emergent | emergent |
| Knots in holes | **emergent** (beads) | emergent | emergent |
| Capstan wraps | pinned, with tension-ratio report | pinned in the full scene; validated by a stand-alone sub-scene at 0.05 mm resolution | wrapped in the full scene if tier 2 shows the resolution is affordable |
| Drum ↔ motor | rigid, motor angle prescribed | torque–speed motor | the ported firmware drives it |
| No-back | absent (motor holds) | one-way lock as a joint law | — |
| LED helix, sheath | forces on the tip | helix as a cable with bending | — |
| Friction, EA, spring rates | inputs | inputs | inputs |

Nothing in any tier encodes the travel ratio, the drum's winding ratio, the
chain lengths or the direction anything moves. If the cascade does not
emerge, the design (or the solver) is wrong, and Involve says so.

## Monitors and events

Every monitor is a named check that writes an event with a time, a place and
a value. These are the failures Involve exists to catch:

| Event | Detects |
|---|---|
| `cable_overload` | segment tension > the cable's break load / required safety factor |
| `cable_slack` | a run that should be taut (its ends moving apart) carrying zero tension for longer than a threshold; reports what the slack touches |
| `cable_off_groove` | a particle in a drum zone further than half a pitch from its groove's helix, or riding on another turn |
| `cable_climb` | a drum-wound segment whose radius exceeds the winding radius plus one diameter: a coil on top of a coil |
| `pin_ratio` | at a pin: tension ratio across it vs the e^(μθ) capacity the scene declares for the wrap it stands in for |
| `knot_through` | a knot bead whose arc position has passed its hole |
| `path_invalid` | at t = 0: a cable intersecting a body, or a segment spanning a wall (routed through solid) |
| `penetration` | any contact deeper than the resolution target (a solver failure, not a design one) |
| `body_jam` | a driven body's drive at its limit while the stroke's expected motion is absent |
| `body_tilt` | a nominally coaxial body tilted beyond a declared angle |
| `motor_stall` / `motor_current` | from the torque–speed model: stall, or current above a declared limit |
| `stroke_short` / `stroke_over` | the driven stroke ends with the mechanism short of, or past, its declared end state |

An event is not a verdict. The summary groups them; a human decides.

## Calibration: when the solver is trusted

Involve may not be used on a design until it passes these, each a small scene
with a known answer, run as tests:

1. **Capstan.** A cable round a fixed cylinder, θ = 90°, 180°, 540°, held at
   one end, pulled at the other: holding ratio within 5 % of e^(μθ) at
   μ = 0.05, 0.10, 0.30.
2. **Pulley kinematics.** A cable over a frictionless fixed cylinder: motion
   in equals motion out to 0.1 %; tension equal both sides to 0.1 %.
3. **Drum.** A cable anchored to a drum of radius r, drum turned n turns in a
   groove of pitch p: payout = n · sqrt((2πr)² + p²) to 0.1 %; the cable
   stays in its groove (`cable_off_groove` silent).
4. **Sliding tube.** A tube inside another at a declared radial clearance,
   under gravity along the axis then across it: free motion along the axis,
   friction force μN within 5 % of the analytic value, radial play equal to
   the clearance within 10 %, no penetration beyond the resolution target.
5. **Tilt.** The same pair loaded sideways at a lever: tilt angle equal to
   2·clearance/ledge-spacing within 10 %.
6. **Knot.** A bead of 2d against a hole of 1.2d: holds 100 N. The same bead
   against a hole of 3d: passes. The first run's `knot_through` is silent;
   the second's fires.
7. **Stiffness.** A cable of EA hung with a mass: strain = F/EA within 1 %.
   A 1.4 m cable's far end moves within one substep of the near end being
   pulled (the banded solve is doing its job).
8. **Determinism.** Any case above run twice: identical trajectories.
9. **Resolution scaling.** Cases 1, 4 and 6 at half the particle spacing and
   half the substep: answers move by less than the tolerance.

A change to the solver re-runs all nine. A tolerance may be tightened; it may
not be loosened without a note here saying why.

## Stop conditions

### A. Involve simulates mk2 correctly when

The mk2 scene (resin fits, printed handle, the state being ordered) runs
collapsed → extended → locked → retracted → home, driven only by the motor,
and all of the following hold. Target numbers come from `mechanics.py` at run
time, never from this file.

1. **The cascade emerges.** Every moving section travels the same distance as
   every other at every instant, within 1 mm; final travel per section equals
   `L.travel` less the cord stretch `mechanics` predicts under the running
   load, and the lock pull closes the rest: at the lock, every collar seats on
   its land with a gap under 0.05 mm.
2. **The drum agrees.** Blade-string payout over the stroke equals
   `L.drum_payout` within 0.5 mm; hub intake equals `L.drive_intake` within
   0.5 mm; the strings end `L.string_bias` slack within 2 mm and never carry
   tension during extension (`cable_slack` on a *string* during extension is
   expected and is not an event).
3. **Statics agree.** Peak cord tension within 20 % of `L.cord_peak`; drum
   torque during the stroke within 20 % of `L.drum_torque_run`; retraction
   torque within 20 % of `L.drum_torque_retract`. (The 1-D model is itself
   approximate; a larger gap is investigated and recorded, not waved
   through.)
4. **Timing agrees.** Extension and retraction times within 20 % of
   `L.extension_time` and `L.retraction_time` at the scene's friction.
5. **The lock holds.** With the motor off and the tier-2 no-back in place, a
   30 N push on the tip moves it by `L.tip_hit_give` within 20 %, and the
   blade returns when the push is removed.
6. **Home is found.** Retraction ends with B's base on the foot lip within
   0.1 mm, every other section flush with B's top within 0.2 mm, and no
   cable carrying tension above the LED spring's pull.
7. **Three cycles.** Steps 1–6 repeated three times without any cable
   accumulating displacement on the drum (anchor turns identical each cycle
   within 1 particle spacing).
8. **No solver events.** `penetration` and `path_invalid` silent throughout.
9. **Every design event is explained.** Any other event is either a design
   fault recorded in mk2's `GOAL.md` design record with its fix, or a known
   limitation recorded below.

When A holds, Involve has reproduced what `mechanics.py` predicts by
geometry and friction alone, without being told the mechanism. That is the
point at which a *disagreement* between the two becomes a finding about the
design rather than about the simulator.

### B. The design is verified when

Beyond A, the runs that the 1-D model cannot do:

1. A friction sweep (lip friction 0.05 → 0.15 in steps of 0.01) reporting
   where the run current meets the driver limit and where the cascade jams;
   the result recorded in mk2's `GOAL.md` against its open "Friction" item.
2. Blade down, blade up, blade horizontal: the cycle completes in all three.
3. A sideways tip load during the stroke at 1 N: no `body_jam`.
4. The ported firmware (tier 3) drives the motor from simulated encoder counts
   and current and completes home → extend → lock → retract with its real
   windows and timeouts, and faults correctly when a cable is cut.

## Ground rules

- **Derive, never transcribe.** Scenes are generated from the design's single
  source. Targets in tests are read from `mechanics` at run time. Involve's
  own constants (particle spacing, substep, tolerances) live in one file with
  the reason beside each.
- **Guard what erodes silently.** A monitor that can fire must have a test
  that makes it fire. A calibration tolerance is a test, not a comment.
- **Involve knows nothing about the design.** No section letters, no "drum",
  no "tip" in the solver. Those words appear only in the scene the design
  writes and the summary the design reads.
- **An event is data.** The summary lists every event; nothing is filtered
  before a human sees it.
- **Record every change of boundary.** Moving something from prescribed to
  emergent, or back, is recorded in the design record below with the reason.
- **Stop and ask** if: a calibration case cannot meet its tolerance at
  affordable resolution; the performance target is missed by more than 3×;
  stop condition A.3 or A.4 disagree with `mechanics` by more than 50 % and
  the cause is not found within a day; or anything suggests the XPBD model is
  the wrong tool for a feature (e.g. the capstan sub-scene will not converge).
- Commit whenever a change is complete and its tests are clean.

## Staging

| Phase | Delivers | Done when |
|---|---|---|
| 0 | Scene and trajectory formats, versioned; a reader/writer; mk2's scene exporter (`radiant-strike-mk2/src/scene.py`) writing the collapsed scene with every cable routed | mk2's scene loads, `path_invalid` is silent, and a rendered frame of it matches `assemble`'s collapsed STEP by eye |
| 1 | Solver core: cables, cable–body contact, rigid bodies on joints, prescribed drives; calibration cases 1–3, 6–9 | calibration passes; the mk2 scene at tier 1 extends when the drum is turned, and A.1–A.2 hold |
| 2 | Body–body sampled contact, free sections, motor drive, no-back law; calibration 4–5 | A.1–A.8 hold at tier 2 |
| 3 | Firmware port as a controller; sweeps; the B runs | B holds; results in mk2's `GOAL.md` |
| 4 | (If Involve outlives mk2) solver layer in Rust behind the same files | the Rust solver passes calibration and reproduces the Warp trajectories within tolerance |

## Known limitations

Kept current. Each entry says what is not modelled and what stands in for it.

- Capstan wraps are pins with a tension-ratio report (tiers 1–2).
- The no-back is absent (tier 1) or a one-way joint law (tier 2); the spring
  itself is not simulated.
- The LED helix and sheath are forces on the tip (tiers 1–2).
- Impact stress is out of scope; the tip hit is a slow push.
- Cable bending stiffness is approximate (a braid's is small; the model's is
  small and tunable, not measured).
- Friction is position-level Coulomb: no static/dynamic distinction, no
  velocity dependence.

## Design record

Decisions, with reasons, in date order. (Empty: nothing built yet.)

- 2026-11-02: Involve defined. Python + Warp for v1 because the GPU, float64
  and exact mesh queries are available on day one and the surrounding
  pipeline is Python; Rust deferred to phase 4 behind the file boundary.
  XPBD chosen over force-based engines because the two defining features of
  the problem, cord stiffness and sub-fit clearances, are what projection
  handles by construction. Off-the-shelf engines rejected: MuJoCo (convex
  hulls, soft contact), Bullet (slop), PhysX/Isaac (no rope, heavy stack),
  Chrono (credible but CPU, heavy, and marginal at groove scale), AGX (built
  for this, commercial).
