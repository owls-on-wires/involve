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
| **Body** | name, mesh, density or (mass, COM, inertia), kind: `fixed` / `free` / `driven`, initial pose, material | Meshes are watertight and in the body's own frame. Contact uses the mesh exactly: no convex hulls, no primitives - except on a body with `guides` (below, level G). |
| **Body: guides** (scene v2, optional) | [{kind, name, ...}] in the body's frame: `cylinder` / `bore` {point, axis, ref, radius, z0, z1, a0, a1}; `edge` {point, axis, ref, radius_major, radius_minor, a0, a1, b0, b1} (radius_major 0: a straight fillet over z0..z1; radius_minor 0: the sharp edge itself); `rim` {point, axis, ref, radius, a0, a1, surface: plane {point, normal} or cylinder {point, axis, radius}} (a round hole's sharp exit through a plane or a tube's wall); `helix` {point, axis, ref, radius, pitch, hand, phase, z0, z1, groove_radius, extent}; `aperture` {point, normal, radius, radius_out}; `face` annulus {point, normal, ref, radius_in, radius_out, a0, a1} or rectangle {point, normal, u, u0, u1, v0, v1} | Analytic patches of the body's surface, written by the design's exporter from its dimensions (`involve/guides.py`: signed distance, closest point, outward normal, NumPy and Warp float64). GEOMETRY, never a behaviour. `check.guides_on_mesh` refuses the scene at t = 0 if any guide's sample is more than 2 x `mesh_deflection` from the body's mesh or faces into the part (GuideOffMesh, event `guide_off_mesh`). Several patches of one surface share a name. Read by the solver from rung G.2. |
| **Scenario: stops** (v2) | [{body_a, face_a, body_b, face_b}] | Two `face` guides that can meet (a land and a collar, a lip and a base): a unilateral constraint on the joint coordinate from rung G.5. Names geometry, never a travel. |
| **Solver: mode** (v2) | `dynamic` (default) / `quasistatic`, with `step` (s), `newton_tol` (N), `newton_max` | Parsed and stored from G.1; read from G.3 (quasi-static stepping). |
| **Scene: design fields** (v2) | `mesh_deflection` (m), `min_wall` (m), `design_check` (bool), `acknowledged` [{region, reason}] | `mesh_deflection` is required when any body has guides. `design_check` runs the design check (below) at load; `acknowledged` are fnmatch patterns on a finding's region the owner accepts. |
| **Cable: design fields** (v2) | `drawn` {points, allow} (m), `running_tension` (N) | The route as drawn and each waypoint's allowance (the design check's drift rule); the tension the design expects the cord to run at (its chord-ripple yardstick). Declared like `Scenario.expect`: no kernel reads them. |
| **Cable** | name, polyline of 3-D points at the collapsed state, diameter, EA (axial stiffness), bending stiffness (may be ~0), material, features | The polyline is the real route: through the holes, round the collar, into the groove. Involve resamples it. |
| **Cable feature: knot** | arc position, effective diameter, optional `hole` (body, point, normal) | A bead on the cable that collides as a sphere of that diameter. It holds because it does not fit through the hole. Nothing pins it. The `hole` is only for the `knot_through` monitor: the plane, in the body's frame, the bead must stay on the normal's side of. |
| **Cable feature: pin** | arc position, body, point in the body | A particle fixed to a body. The only non-emergent attachment. Used where a sub-millimetre detail (a capstan wrap) is modelled separately; every pin reports the tension ratio across it. |
| **Cable feature: end** | free / knot / pin | |
| **Cable feature: fixed** | arc position, optional `motion` table [[t, dx, dy, dz], ...] | A particle held to the world; with `motion`, moved by that displacement from its start (piecewise linear). A prescribed-displacement cable end: for calibration pulls only, like a prescribed drive angle. |
| **Cable feature: cut** | arc position, time | From that time the segment at that arc position has no axial stiffness: the cable is cut there and nothing else changes (rung P.4). A failure case, like a variant's geometry. |
| **Cable: slack** | length (m), default 0 | Laid slack: the rest length is the route's plus this, evenly along it, so a cord laid straight carries nothing until its ends have parted by that much (rung P.4). Not with `pretension`. |
| **Material pair** | friction coefficient per (material, material) | The only place friction is set. |
| **Joint** | hinge / slide / fixed between two bodies, axis, limits | Used sparingly: tier 1 only (see below). A free body touching another body is the default. |
| **Drive** | on a joint: `angle(t)` prescribed; or motor (stall torque, no-load speed, duty(t), optional torque limit - a driver's current chopping -, current line {i0, i_stall, limit} and stall window; rung P.5); or `controller` (an external callback given encoder angle and current, returning PWM) | The motor's torque–speed line is the drive in every real run; prescribed angles are for calibration. |
| **Scenario** | gravity vector, duration, drive schedule, external loads (body, point, force(t)), output rate | Forces on a body stand in for things not modelled (for mk2 v1: the LED spring and sheath pull on the tip). |
| **Tendons** (scene v3, rung T.1) | `cables` [{name, EA, diameter, material, damping, pretension \| slack, break_load, safety_factor, nodes}], `joints` [{body, parent, friction, mu, noback, drag, radius, duty_cap}] (5.2: `drag` a constant Coulomb bound - N on a slide, against its motion over its parent and back on the parent; N m on a hinge -; a hinge's `mu` with `radius`: a thrust bearing, mu x radius x the axial pull; `noback` true (both ways) or +1 / -1 (the way it lets the joint turn while the duty is 0); `duty_cap` [[angle, cap out, cap in], ...]: the motor's duty capped by its joint's angle - a controller's slow-down by position), `settings` {step, newton_tol, newton_max, route_check, route_interval (T.2: the spans against the meshes at most this often, s; 0 every frame)} | The tendon mode's routes (section "Tendon mode"): each cable a list of nodes fixed to bodies, in the body's frame - `end` {body, point}; `via` {body, point, normal?, turns? (T.2: whole turns wrapped on it besides the bend - a capstan anchor), material?}; `wrap` {body, point, axis, radius, turns?} (the cord's centre radius; it turns positively about axis from the first node to the last); `drum` {body, point, axis, ref, radius, pitch, anchor, z, wound} (first or last node only). GEOMETRY: no node says how far anything moves. A scene with it is written as version 3, runs in `solver.mode` `tendon` (run.py dispatches to tendon.py) and needs no particle cables; a scene without it is written as version 2, bit for bit as before. |
| **Solver: adaptive** | `{omega_dt}`, default none (every substep is `substep`) | Rung P.7: the substep chosen at the start of every output interval from the state, interval / ceil(interval x max omega / omega_dt), omega each moving body's on its cords by the coupling guard's measure (with the contacts the margin says the next substep can make); `substep` is then the ceiling. A numerical setting, like `substep`: it names no body and no behaviour. |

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
| Body inertia (level G, 2026-11-06) | fast path (`solver.mode` `quasistatic`, from rung G.3): none - each step an equilibrium; dynamic path: as before | dynamic | dynamic |
| Cord contact surface (level G) | from rung G.2: a body's `guides` where it has them (analytic, proven on its mesh by `guides_on_mesh` at load), its mesh elsewhere; until then (and on every scene without guides) the mesh | as tier 1 | as tier 1 |

Nothing in any tier encodes the travel ratio, the drum's winding ratio, the
chain lengths or the direction anything moves. If the cascade does not
emerge, the design (or the solver) is wrong, and Involve says so.

## Design check (rung G.1)

A boundary on what a scene may ask of the solver, judged before the solver
is built: `involve/design.py`, run at load when `Scene.design_check` is set
(the design's exporter sets it; the ladder's calibration scenes, some of them
deliberate faults, do not).  It judges the scene's own laid cords against the
scene's own meshes with the solver's own constants (read from `solver.py`'s
source, so it needs no GPU) and knows nothing of the design but what the
scene says.

- **Classes.** 1 oblique approach to a sharp straight edge or a ridge rim (the
  pull along it over mu times across it, over the lay's noise; a valley rim -
  a round hole's - centres the cord and is class 4's, rung G.1b); 2 saddle (two edges more than
  SEAT_ANGLE_DEG apart, or an edge beside a floor-and-wall crease); 3 a ridge or
  gap narrower than a particle; 4 tessellated rims (valley: handled, rung 4.3c;
  ridge: the open limitation); 5 long clearance holes inside the contact margin;
  6 anchors (pin ratio against capacity) and the laid statics (balance to the
  lay's noise, no run pushing); 7 resin under every contact and every guide's interior (guides.interior)
  against `min_wall` - 2 deflections; 8 the model's other limits (drift from
  `Cable.drawn`, bridges, the chord ripple of a cord leaving an unwrapped body
  against its `running_tension`).
- **Severities.** REFUSE: the solver cannot run it; the scene is refused
  (`check.DesignUnrunnable`, events `design_unrunnable`).  WARN: it runs, a real
  part misbehaves or a monitor will report it (`design_warning` events in the
  run's events).  NOTE: known and handled.  A refusal is overridden only by
  `Scene.acknowledged` (fnmatch on the finding's region `<body>/<cable>/c<class>`);
  the run starts and its summary says "ran on acknowledged faults".
- **Output.** `design.md` beside `summary.md` (every finding, its number and
  threshold, where, and a proposal in design terms).  The check never alters
  the geometry or the scene.
- **Order at start** (`check.start_checks`): path_invalid, guides_on_mesh,
  the design check.  The solver and the runner both call it.
- **What it does not find** (by construction): a cord state the scene does not
  lay (slack, a cut, a retraction's reversal), cable-cable contact, the wraps a
  pin stands for, anything after t = 0 (a design is checked at several
  extensions by exporting several scenes: mk2's `src/verify_design.py`), and
  the geometry's faults away from the laid cords (the mesh is cropped to 6 mm
  round them).  Rung G.1's validation against the audit's regions.csv lists
  what it found and missed (design record, 2026-11-06).

## Tendon mode (rung T.1, 2026-11-08)

The owner's decision of 2026-11-08 (design record, that date): the
question Involve exists to answer for mk2 - do the cable paths and their
connections make sense, and do they move the mechanism as intended when
run dynamically - is answered at the level of the ROUTE, not of the
cord's contact with the resin.  `involve/tendon.py` (NumPy and SciPy's
neighbourhood on the CPU; no Warp, no GPU) is that model; the particle
solver stays as the close-up tool.

**The model.**

- Bodies on tier-1 joints, one coordinate each: a slide's travel along its
  axis, a hinge's angle.  Masses and the inertia about a hinge's axis from
  the scene.  Gravity in any direction, the scenario's loads, joint stops
  from `Scenario.stops` (two `face` guides; the gap is the faces'
  geometry, never a travel) as unilateral constraints, slide friction
  (Coulomb, mu from the friction table of the body and its joint's
  `parent`, against the joint's reaction across its axis; from rung 5.2
  a joint's constant `drag` besides, and a hinge's thrust bearing), drives
  prescribed (`angle`, `velocity`) or a `motor` (torque-speed line, torque
  limit, a duty table and, from 5.2, a `duty_cap` by the joint's angle)
  with a no-back law (`noback`: the hinge held while the motor's
  duty is 0 - both ways, or from 5.2 one way only).
- Cables as routes: nodes on bodies (`end` - the knot or ball, a fixed
  joint; `via` - a hole or fairlead the cord slides through; `wrap` - round
  a cylinder or rounded edge, the tangent points found from the
  neighbours at every evaluation, the arc a helix when the ends are at
  different axial places; `drum` - a pitched winding paying out r x angle
  with the pitch, the take-off by the tangent construction).  Each
  segment between two nodes has its own rest length; tension EA x strain
  (+ a material damping on the strain rate), zero when slack.  At every
  via and wrap the cord sticks or slides by the capstan law, theta from
  the geometry at that instant: sliding moves rest length from one
  segment to the next with the ratio at e^(mu theta).  This is what makes
  the cascade's stick phase and the anchors' pin ratios emerge.
- Lengths with analytic derivatives (a span's u . (J_b - J_a); a wrap's
  arcs split at a marker fixed on its body, so the envelope theorem
  holds; a drum's take-off's own motion in closed form).  The forces are
  the elastic energy's gradient (the wound cord's energy included).
- Backward Euler, the node slides, stop forces and slide friction as
  unknowns of each step, the complementarity conditions (stick / slide,
  slack, stop, friction) as semi-smooth equations solved by Newton with
  the analytic Jacobian.  Steps set by accuracy (default 0.1 ms), halved
  when Newton does not converge.
- Route validity at every output frame (the tendon mode's path_invalid,
  events not a refusal): `route_through_body` (a span's centre line more
  than a cord radius into a body's mesh, past the runs at its own ends),
  `route_unwrap` (a wrap's angle negative, a neighbour inside its circle,
  a drum paid out past its anchor), `route_fold` (a via's spans folding
  back through its hole), `cable_overload`, `joint_past_stop`.
- Outputs: trajectory.npz in the existing format (the routes' points as
  its particles), tendon.npz (coordinates, node slides, every segment's
  tension, length and rest length, wrap angles, drums' wound lengths,
  drive torques, stop and friction forces, the energy accounts),
  events.csv, summary.md.

**What it cannot show** (each stays with the particle solver as a
close-up question, or with the design check):

- a slack cord's shape (a slack segment carries nothing and has no shape:
  where it hangs, what it snags);
- a cord leaving a groove or a route sideways - a route is given, not
  found: mk2's G.4 finding (slack strings leaving their drum grooves) is
  of this kind;
- knots, a knot through its hole, cable-cable contact, a coil on a coil;
- the cord's contact with the resin at the micron (wear, saddles, a
  corner catch) - the design check (`design.py`, G.1) judges the route
  against the geometry statically and stays the gate on the geometry;
- a body's tilt or play on its joint (tier 1 only).

**Scope** (rung T.1): the seven calibrations below (level T), tier-1
joints; the mk2 exporter writes tendon scenes from rung T.2.

## Monitors and events

Every monitor is a named check that writes an event with a time, a place and
a value. These are the failures Involve exists to catch:

| Event | Detects |
|---|---|
| `cable_overload` | segment tension > the cable's break load / required safety factor |
| `cable_slack` | a run that should be taut (its ends moving apart) carrying zero tension for longer than a threshold; reports what the slack touches |
| `cable_off_groove` | a particle in a drum zone further than half a pitch from its groove's helix, or riding on another turn |
| `cable_climb` | a coil on top of a coil: two parts of a cable on a grooved body, half a turn apart along it, whose centre lines come within one diameter (a wrap crossing onto a previous wrap); or a take-off lagging the walk its groove carries it on by more than half a pitch (moving against the pitch). Revised at rung 2.5 from "radius exceeds the winding radius plus one diameter", which a solver without cable-cable contact never reaches (design record) |
| `pin_ratio` | at a pin: tension ratio across it vs the e^(μθ) capacity the scene declares for the wrap it stands in for |
| `knot_through` | a knot bead whose centre has passed its hole: crossed the plane its `hole` names (rung 1.5, design record) |
| `path_invalid` | at t = 0: a cable intersecting a body, or a segment spanning a wall (routed through solid). The run refuses to start: the solver checks before it builds anything (rung P.4) |
| `penetration` | any contact deeper than the resolution target (a solver failure, not a design one) |
| `body_jam` | a driven body's drive at its limit while the stroke's expected motion is absent |
| `body_tilt` | a nominally coaxial body tilted beyond a declared angle |
| `motor_stall` / `motor_current` | from the torque–speed model: stall (speed under 5 % of no-load x duty, duty not 0, for the drive's stall window - the firmware's own definition), or current above a declared limit (rung P.5) |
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

## Test ladder

The order the solver is built and proved in. Each rung is a small scene,
generated by a script (never hand-typed), run as a test, with an answer known
before the run: analytic where one exists, from `mechanics.py` where the
scene is a reduced saber. A rung is climbed only when every rung below it
still passes; a solver change re-runs the whole ladder below the rung it
touches. The nine calibration cases above are the rungs marked ★; they are
the subset that gates use on a design. Rungs marked ✗ are *negative* tests:
the scene is deliberately wrong and the named monitor must fire (a monitor
that has never fired is untested).

Speed note for every rung with motion: the saber's tip moves ~440 mm/s, so
cables slide over lips at that speed. The substep is set so a particle moves
less than a cable radius (0.18 mm) per substep: dt ≤ 0.18 / 440 ≈ 0.4 ms
before the XPBD "small steps" argument shortens it further. Rungs 1.4 and
2.4 run at this speed on purpose.

### Level 0 — the integrator and the primitives

| Rung | Scene | Measures | Pass |
|---|---|---|---|
| 0.1 | A cable of length ℓ hung between two points L apart, under gravity | shape; horizontal tension H | catenary y = a·cosh(x/a) within 1 % of sag; H = w·a within 1 % (w = weight per length) |
| 0.2 | A mass on a cable, swung at 5° | period | 2π√(ℓ/g)·(1 + θ₀²/16) within 0.5 % over 20 swings; amplitude decays < 1 % (no numerical damping of note) |
| 0.3 | A free rigid body spun about a non-principal axis, no gravity | angular momentum; energy | both conserved within 0.1 % over 10 s (the Dzhanibekov tumble appears) |
| 0.4 | A block on an inclined plane, angle θ, friction μ | sticks or slides; acceleration | sticks iff tan θ < μ (tested either side of the boundary by 2 %); sliding a = g(sin θ − μ cos θ) within 2 % |
| 0.5 | A cable with EA hung with mass m | strain | F/EA within 1 %; the same at EA of Spectra (≈ 6 kN) with a 15 µg segment: stable, no drift ★7 |

### Level 1 — a cable and a fixed body

| Rung | Scene | Measures | Pass |
|---|---|---|---|
| 1.1 | A cable over a frictionless fixed cylinder, pulled at one end | motion and tension on the other side | motion equal to 0.1 %; tension equal to 0.1 % ★2 |
| 1.2 | The same cylinder with friction, wrap θ = 90°, 180°, 540°, μ = 0.05, 0.10, 0.30 | holding ratio | e^(μθ) within 5 % ★1 |
| 1.3 | A cable through a hole in a fixed plate, pulled through | sliding; friction at the hole's edges | slides freely; tension ratio across the plate ≤ e^(μ·π) for the bend it makes |
| 1.4 | A cable over a 0.5 mm wall edge (a section lip) at 440 mm/s for 2 s | tunnelling; tension ratio | no particle ever on the wrong side of the wall; ratio e^(μ·π/2) within 5 % |
| 1.5 | A knot bead of 2d against a hole of 1.2d, then of 3d | holds / passes | holds 100 N; passes the 3d hole; `knot_through` silent then firing ★6 ✗ |
| 1.6 | Rung 1.2 and 1.4 at half spacing and half substep | the same measures | move by less than their tolerance ★9 |
| 1.7 | Any rung above run twice | trajectories | bit-identical ★8 |

### Level 2 — a cable and a moving body

| Rung | Scene | Measures | Pass |
|---|---|---|---|
| 2.1 | Atwood machine: masses m₁, m₂ on a cable over a frictionless fixed cylinder | acceleration; tension | a = g(m₁−m₂)/(m₁+m₂) within 1 %; T = 2m₁m₂g/(m₁+m₂) within 1 % |
| 2.2 | Rung 2.1 with m₁ = 100 g and a cable of 15 µg particles | the same | the same tolerances: the 10⁶ mass ratio converges |
| 2.3 | A free body hanging from a cable by a knot in its hole (no pin) | the hang; the knot | the body hangs; the knot bears the full weight; nothing drifts over 10 s |
| 2.4 | A grooved drum, prescribed rotation, cable anchored in the groove, led off through a fairlead 20 mm away, at the saber's fleet angle (38°) and speed | payout; groove | n·√((2πr)² + p²) within 0.1 %; `cable_off_groove` silent ★3 |
| 2.5 ✗ | Rung 2.4 with one groove zone cut too short for its turns, and separately with the groove's hand reversed | the climb | `cable_climb` fires in both; the payout error is reported |
| 2.6 | A block on a plane pulled by a cable from a drum | stick–slip | starts moving when T > μN within 2 %; steady T = μN within 2 % |
| 2.7 | 2:1 tackle: cable fixed at one end, round a free pulley block carrying weight W, to a drum | speed and tension | block moves at half the cable speed within 1 %; frictionless T = W/2 within 1 %; with friction the two strands differ by e^(μπ) within 5 % |
| 2.8 | Rung 2.7 as the saber does it: the "pulley" is a tube's collar, round which the cable turns in a slot | the loop stays | the cable stays round the collar for the full stroke; same ratios as 2.7 |

### Level 3 — rigid bodies in contact

| Rung | Scene | Measures | Pass |
|---|---|---|---|
| 3.1 | A tube inside another at radial clearance c, on a slide joint, gravity along the axis | friction | moves at g; with the axis tilted, friction μN within 5 % |
| 3.2 | Rung 3.1 with *free* bodies and sampled contact, gravity across the axis | play; penetration | radial play = c within 10 %; no contact deeper than the resolution target ★4 |
| 3.3 | Rung 3.2 with a side load at a lever | tilt | 2c / ledge spacing within 10 % ★5 |
| 3.4 | A collar pulled by a cable until it seats on its parent's land | the stop | motion stops within one particle spacing of the land; cable tension rises to the pull with no penetration beyond target |
| 3.5 | Three tubes with hard stops only, pulled from the innermost | the dumb telescope | they extend in sequence, each stopping on its land; the order and the final lengths are exact |
| 3.6 ✗ | Rung 3.2 with clearance set below the resolution target, the tube driven along the axis | jam | `body_jam` fires; nothing explodes. Below zero (an interference under the target): a positive clearance under the target is resolved and slides, `body_jam` silent - design record 2026-11-04 |

### Level 4 — the cascade, reduced

Scenes built by the mk2 exporter from one reduced layout, r4 (4 sections,
30 mm of travel), so every reference number is `mechanics.py`'s for that
layout: rungs 4.1-4.3 run its A-B-C subset, 4.4-4.6 and 4.8-4.9 the whole
of it, and 4.7 is 4.4 with free bodies.

| Rung | Scene | Measures | Pass |
|---|---|---|---|
| 4.1 | A fixed, B and C on slide joints; one chain A–C over B's top, one drive cord to B's base; the drive cord pulled by prescribed displacement d | the cascade | B moves d and C moves 2d within 1 particle spacing plus the predicted stretch, **with nothing in the scene saying so** |
| 4.2 | Rung 4.1 with three columns and lips at μ = 0.05 | tensions | within 10 % of `_solve_cascade` for that layout; the chain over B's top carries e^(μπ) more on the moving side |
| 4.3a | Rung 4.2 with the tackle round B's collar, mk2 as built until 2026-11-05 (F3: B's drive slots merged) | the fault | the U never bears on B, the cords pull B down, A's anchors fire `pin_ratio` (a finding for mk2) |
| 4.3b | The tackle's U alone round B's filleted web (B fixed), slid at constant length | the U's calibration | no single-substep spike; T_out / T_in at e^(μθ) (1 frictionless) within the derived bound; length through the U the taut path's |
| 4.3c | Rung 4.2 with the tackle round B's collar, mk2 as built now (the web filleted and squared to the loop) | ratio | drive cord moves 2d for B's d; T_h, T_a as `mechanics`; A's pin ratio as `mechanics`' for the stack simulated, under its capacity; the loop stays on B |
| 4.4 | Rung 4.3 driven by a drum with a hub and a barrel at the kinematic ratio, blade strings to a tip | both windings | strings pay out the tip's travel plus the bias and never carry tension during extension; `drive_path_error` as measured by the sim agrees with `mechanics` within 0.5 mm |
| 4.5 ✗ | Rung 4.4 with the hub radius 5 % too large | strings fight the drive | tension appears in the strings during extension; `motor_stall` or `stroke_short` fires |
| 4.6 | Rung 4.4 run backwards: the drum retracts | retraction | the strings take up their slack, then pull the tip home; every chain stays taut; the stack stops on its home stop |
| 4.7 | Rung 4.4 with free bodies (tier 2 contact) | the cascade under play | still within 1 mm of synchrony; the joints tilt no more than rung 3.3 predicts |
| 4.8 ✗ | Rung 4.4 with one chain routed through a wall | invalid path | `path_invalid` fires at t = 0 and the run refuses to start |
| 4.9 ✗ | Rung 4.4 with one chain cut at t = 0.5 s | failure | `cable_slack` on that chain, then `stroke_short`; the summary names the chain |

### Level 5 — the saber (restated for the tendon mode, 2026-11-08)

The owner's decision of 2026-11-08 moved level 5 onto the tendon mode
(section "Tendon mode"): mk2's scene exported with its cords as routes
(`export(..., tendons=True)`, no particle lay), the sections on slide
joints, the drum on its hinge.  Tier 2's free sections and sampled
contact are not part of it (the tendon mode is tier 1); a question the
route model cannot answer is a close-up run of the particle solver.

| Rung | Scene | Pass |
|---|---|---|
| 5.1 | mk2 collapsed, tendon mode: slide joints, the drum's angle prescribed over `L.turns`, every cord a route from the exporter | stop conditions A.1, A.2, A.8 |
| 5.2 | The torque–speed motor drives the drum (its line and torque limit from the design); the stroke ends on the stops (face pairs); slide friction at the lands | A.1–A.4, A.6, A.8 - passed by the main session's ruling of 2026-11-09 on A.1–A.4, A.8 (variant cycle_fixes); A.6 a recorded finding (lip ~0.12 / D's top ~-0.22 mm converged against 0.1 / 0.2; rung 5.2r). Since rung 5.D (2026-11-09) on mk2 AS DESIGNED (no cycle_fixes), every check against mechanics directly: A.6 passes converged (lip 0.0041, worst top +0.055 mm) |
| 5.D | mk2's design decisions on 5.1 / 5.2 (lock play accepted; winding fit, loads corrected; spare turns grooved; homing: lip, back-off, slow approach) | 5.1 and 5.2 on the new design at their bounds against mechanics (5.1's angle-driven seat one-sided, times converged - the rulings of 2026-11-09); mk2's design check deferred (owner) |
| 5.3 | Lock, the no-back law, a 30 N tip push | A.5 - passed 2026-11-09 (A.5 as restated: the 20 % against `L.tip_hit_give` on the frictionless model run, -5.2 %; the design's friction gives 42.7 % less, bounded by it - a finding on mechanics' model; the lock's play costs +0.024 % of the give) |
| 5.4 | Three full cycles: 5.2's motor cycle with 5.3's tip push while LOCKED, three times in one run (`level5.mk2_cycles`), at the scene's step and half of it | A.7, A.9 - passed 2026-11-09 (mk2 as designed: every 5.2 / 5.3 check on each cycle; per-segment rest lengths, node slides and drum wound lengths cycle to cycle within 0.0124 mm against 0.1; no route event) |
| 5.5 | A friction sweep (`level5.mk2_sweep`: the lips' and fairleads' friction 0.05 - 0.15, the design's firmware and its timeouts); blade down, up and horizontal (`mk2_cycle(blade=)`, the exporter's gravity).  The cut cable is B.4's (the firmware faulting), deferred with it | B.1, B.2 (B.3 side load and B.4 firmware deferred: later, if needed) - passed 2026-11-09: mk2 locks at 0.05 and 0.06, times out 0.12 mm short at 0.07 (the creep at MIN_PWM), stalls at 0.08 and above with the motor at its limit; the run current meets the driver's limit at 0.078 (mechanics 0.073); no section ever stops while the drum turns; every run comes home; the cycle completes blade up, down and horizontal |

The old level 5 (tier 2 on the particle solver, rungs 5.2's free
sections and 5.5's firmware port) is not deleted: it is what the particle
solver would be asked if a close-up question needs the whole saber.

### Level G — the fast path (analytic guides + quasi-static stepping)

The plan is `out/fast-path-plan.md` (2026-11-06, the user's go-ahead: "Yes,
go with the new path, stop the workflow now."). Level G runs beside levels
0–5: every mesh case stays in the ladder, and each guide case must meet the
same tolerance as its mesh version.

| Rung | Scene | Pass |
|---|---|---|
| G.1 | Guides and the design check: scene format v2; `guides.py` (NumPy + Warp float64) against `MeshQuery` on a tessellation of each primitive at mk2's deflection; `check.guides_on_mesh`; `design.py` (classes 1–8); mk2's exporter writing r4's guides and stops, and the mk2 layout's routes | every guide kind within the deflection of its tessellation; a guide 0.1 mm off refused; r4's guides on their meshes at f = 0, 0.5, 1 (variant fairleads); the design check REFUSES None, f3, no_hop, drive_web and fairleads_4a, and runs fairleads with WARNs on A's anchor (the statics' ratio over 3.514) and the foot ring's resin (the audit's 0.47; the part's 0.42 under the lip's notches, vs 0.5); agreement with the audit's regions.csv on every cord region both judge; `export(layout='mk2')` at f = 0 and 1 (its design check refuses the drum: recorded) |
| G.1b | mk2's design changed for every REFUSE and WARN the design check found on r4 and mk2 (the owner's decision of 2026-11-07): the squared fairleads the design, the old geometry kept as fault variants (`sharp_foot`, `sharp_skirt`, `short_round`, `narrow_holes`, `as_built`); class 1 leaves a valley rim (a round hole's) to class 4 | mk2's `verify_design.py`: r4 at f = 0, 0.5, 1 runs - no REFUSE, no WARN, every guide on its mesh; r4's design REFUSES nothing and WARNs nothing (test_G_1b_design_r4); the fault variants are REFUSED / WARNed for their faults; a valley rim at C's top-hole obliquity is not class 1, a straight edge or a ridge is (mk2: rung G.1c) |
| G.1c | G.1b landed: mk2's two items the design cannot clear inside its envelope (the drum's chord ripple, the strings' route drift) acknowledged pending the owner - `data/design_open_items.csv`'s REFUSE rows written by the exporter as `Scene.acknowledged` on mk2's design scenes | r4 at f = 0, 0.5, 1 still REFUSE 0 WARN 0; mk2 at f = 0 refused by exactly its six c8 regions (`Drum/ACE_i/c8`, `route/S_i/c8`) and nothing else, and runs once they are acknowledged ("ran on acknowledged faults"); an acknowledgement that leaves a region out still refuses on it (test_G_1c_*); mk2's record two rows (tests/test_design.py) |
| G.2 | The dynamic solver on guides: every cord contact query on a guided body asks its guides (culled by bounding spheres, exact); wraps kept on a guided body's sharp edges only (guided_turns); the calibration cases 1, 2, 3, 6–9 and rungs 1.4, 2.3, 2.7, 2.8, 4.3b, 4.3c with guides; the phantom-wrap fix | the same tolerances as on meshes, every test_G_2_* (both versions in the ladder); a body without guides bit-identical on the CPU backend (the FAST subset's trajectories) |
| G.3t | Solver throughput: profile a substep (kernels, syncs, Python; scaling with the particle count), cut it without changing a result (solver.BLOCK_DIM; the guides' surface bound, reach-started searches and per-substep candidates; the wrap model's sharp-face prefilter and parallel queries) | the profile and before/after table in the record; CPU backend bit-identical to G.2 on the FAST cases, 4.1's and 4.3c's guided runs; GPU deterministic (test_G_3t_throughput) and G.2's guided calibration set passing; test_G_3t_guide_lower, test_G_3t_sharp_clear; the ~3 ms target: not reached (r4 40.6 ms, from 65.6), what is left recorded |
| G.3 | Quasi-static stepping (`solver.mode`) | 2.3's hang exact; 2.7/2.8, 4.1, 4.2 within 2 % of the dynamic runs; 4.3c's tackle; bit-determinism |
| G.4 | r4's whole stroke, quasi-static on guides (the old 4.4b) | rung 4.4's pass list; within 2 % of 4.4a's 98 ms; minutes |
| G.5 | Motor, stops (face pairs), retraction, cut, invalid path | 4.5, 4.6, 4.8, 4.9 as written |
| G.6 | Tier 2 on the fast path (the old 4.7) | 4.7's pass list, or the limitation recorded |

Status (2026-11-08, the owner's decision "stop g4, drop gs, build the
tendon mode, continue to level 5"): G.1, G.1b, G.1c, G.2 and G.3t passed
and stay (the design check gates the geometry; the guides stay in the
particle solver); G.3 (quasi-static stepping) parked, its patches in out/;
G.4 STOPPED (its work parked in out/g4e/attempt5-wip.patch and out/g4d/,
not applied; its open finding on the strings recorded in mk2's GOAL.md);
G.S (implicit coupling) and G.4m DROPPED; G.5 and G.6 SUPERSEDED by level
5 on the tendon mode (the stops, motor, retraction, cut and invalid path
are rungs 5.2 - 5.5's; tier 2 is not part of the tendon mode).  Why: the
particle solver resolves cord-resin contact to a micron (3.5 us
substeps, ~97 min a stroke of r4, 6 - 10 h of mk2's), and its blockers
(groove play, crest climbing, corner catches) answer none of the owner's
question; the route model answers it in seconds.

### Level T — the tendon mode (2026-11-08)

| Rung | Scene | Pass |
|---|---|---|
| T.1 | `involve/tendon.py`; scene format 3 (`tendons`); run.py's mode `tendon`; seven analytic calibrations (scenes/levelT.py, tests/test_levelT.py): (1) hang - static stretch m g L / EA, gravity three ways; (2) capstan - a cord over a fixed post between two masses at 120, 180, 540 deg (theta from the geometry), mu 0.1 and 0.3, at 1 % under and over e^(mu theta); (3) a 2:1 tackle on a drum, mu 0 and 0.2; (4) a drum paying out 2 turns, pitch 0 and 1.2 mm; (5) a slide falling onto its stop (two faces); (6) a block pulled through a fairlead by a drum, rail friction - the work balance; (7) each at half and double the step; the route monitors made to fire | (1) exact (to 10 Newton residuals of stretch); (2) holds below (no slide), slips above with the ratio at e^(mu theta) to 1e-6 and the acceleration within 0.1 %; (3) rate 2 and force ratio 2 (1 + e^(-mu theta) with friction) within 0.1 %; (4) payout n sqrt((2 pi r)^2 + p^2) within 0.1 %, the drive torque the tension's moment within 0.1 %; (5) settles at the face within 1e-9 m, the stop carrying the load within 0.1 %; (6) energy in = friction + kinetic + elastic within 0.1 %; (7) every answer within 0.1 %; the route events fire on their faults and on nothing else; the particle solver bit-identical (the FAST subset's trajectory); the calibration suite under 2 min of CPU |
| T.2 | r4 in the tendon mode from mk2's exporter (`export(..., tendons=True)`: the routes from `intended_routes` / mechanics, no particle lay), the drum's angle prescribed over the stroke | rung 4.4's pass list on the route model: the cascade emerges (B, C, D in synchrony within 1 mm, with nothing in the scene saying so), the stick phase and its break-away, the tackle's rate and A's pin ratio against mechanics, the strings' payout against `L.drum_payout` and slack during extension, the route events silent; agreement with 4.4a's particle stroke to 98 ms recorded; a stroke in under a minute |

The phases in Staging map onto the ladder: phase 1 is levels 0–2, phase 2
is levels 3–4 and rungs 5.1–5.2, phase 3 is 5.3–5.5. Each rung's runtime is
recorded when it first passes; a later solver change that slows any rung by
more than 2× is a finding.

## Stop conditions

### A. Involve simulates mk2 correctly when

The mk2 scene (resin fits, printed handle, the state being ordered) runs
collapsed → extended → locked → retracted → home, driven only by the motor,
and all of the following hold. Target numbers come from `mechanics.py` at run
time, never from this file.

1. **The cascade emerges.** Every moving section travels the same distance as
   every other at every instant, within 1 mm; final travel per section equals
   `L.travel` less the cord stretch `mechanics` predicts under the running
   load, and the lock pull closes the rest: at the lock, B seats on its stop
   under the lock; every other collar stands off its land by its chain's
   take-up plus running stretch as `scene.lock_take_up` derives it, within
   20 %, and carries no load.  (Restated 2026-11-08, rung 5.D, by the main
   session's decision under the owner's delegation - mk2's GOAL.md design
   record, "Involve rung 5.D", decision 1: the lock seats B only, accepted
   as designed; shims sized to the stand-off would be 0.01 - 0.08 mm, under
   the resin printer's accuracy, right at one friction and load only, and
   pre-shortened chains would pull the collapsed stack off home; whether
   the gap costs the lock's stiffness is rung 5.3's tip push, and the
   decision is revisited there if it does.  Until then: "every collar
   seats on its stop" - for the tendon mode every stop's face pair closed
   and carrying load, rung 5.1's; for the particle solver's tier 2 "a gap
   under 0.05 mm".  The exporter's variant `lock_shim` shows full seating
   is reachable.  The two-sided 20 % holds on the motor-driven lock, the
   firmware's profile (rung 5.2's cycle); rung 5.1's lock - a prescribed
   drum angle, then the lock's full-duty pull - flings C - F up their
   slides and leaves them nearer their lands than predicted (-3.6 to
   -20.9 %, step-converged), so there it is held one-sided: 0 <= stand-off
   <= 1.2 x the prediction, the play never larger than predicted - the
   main session's ruling of 2026-11-09, rung 5.D.)
2. **The drum agrees.** Blade-string payout over the stroke equals
   `L.drum_payout` within 0.5 mm; hub intake equals `L.drive_intake` within
   0.5 mm; the strings end `L.string_bias` slack within 2 mm and never carry
   tension during extension (`cable_slack` on a *string* during extension is
   expected and is not an event).  The design's exact geometric payout and
   intake from the exported routes at f 0 and f 1 (`scenes/level5.
   drum_path`) is a second reference, within 0.5 mm too.  (Rung 5.1's
   ruling of 2026-11-08 had made the geometry the only 0.5 mm reference,
   mechanics' fit carrying a known 0.52 / 0.10 mm error - the oblique run
   to a fixed plan distance instead of the fairlead round's moving tangent
   point; rung 5.D corrected the fit in mechanics (`fairlead_run`), so the
   check is against mechanics directly again, as first written.)
3. **Statics agree.** Peak cord tension within 20 % of `L.cord_peak`; drum
   torque during the stroke within 20 % of `L.drum_torque_run`; retraction
   torque within 20 % of `L.drum_torque_retract`. (The 1-D model is itself
   approximate; a larger gap is investigated and recorded, not waved
   through.)
4. **Timing agrees.** Extension and retraction times within 20 % of
   `L.extension_time` and `L.retraction_time` at the scene's friction.
   (Read converged in the tendon mode - Richardson from the scene's step
   and half of it, as A.6's home; the step's own effect on a time held to
   a twentieth of this band, 1 % - the main session's ruling of
   2026-11-09, rung 5.D.)
5. **The lock holds.** With the motor off and the tier-2 no-back in place, a
   30 N push on the tip moves it by `L.tip_hit_give` within 20 %, and the
   blade returns when the push is removed.  (Restated 2026-11-09, rung
   5.3: `L.tip_hit_give` is mechanics' unit-load method at mu 0 - every
   cord's tension uniform between its anchors.  The 20 % is held where
   that model's assumptions hold: the frictionless run, the lips' and
   slides' friction off, the anchors holding (`level5.mk2_push(
   frictionless=True)`).  On the design's friction the lips hold back
   part of the push's tension down the stack, so the give is bounded by
   it - positive and under 1.2 x `L.tip_hit_give` - and its distance
   from it recorded; the chains' tensions under the push are held to
   mechanics' frictional hit statics, `L.chain_peak`, within 20 %.)
6. **Home is found.** Retraction ends with B's base on the foot lip within
   0.1 mm, every other section flush with B's top within 0.2 mm, and no
   cable carrying tension above the LED spring's pull.
7. **Three cycles.** Steps 1–6 repeated three times without any cable
   accumulating displacement on the drum (anchor turns identical each cycle
   within 1 particle spacing).
8. **No solver events.** The tendon mode's route events (`route_through_body`,
   `route_unwrap`, `route_fold`, `joint_past_stop`) silent throughout
   (2026-11-08; for the particle solver it was `penetration` and
   `path_invalid`).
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
   (Run 2026-11-09, rung 5.5: the outcome of every friction in the design
   record; the jam as found is the whole stack stalling with the drum, the
   motor at the driver's limit - no section stops while the drum turns.)
2. Blade down, blade up, blade horizontal: the cycle completes in all three.
   (Run 2026-11-09, rung 5.5: it does.)
3. A sideways tip load during the stroke at 1 N: no `body_jam`.  DEFERRED
   (2026-11-08, the owner's decision for the tendon mode): the tendon mode's
   joints take every load across their axes; later, if needed, as a
   close-up run.
4. The ported firmware (tier 3) drives the motor from simulated encoder counts
   and current and completes home → extend → lock → retract with its real
   windows and timeouts, and faults correctly when a cable is cut.  DEFERRED
   (2026-11-08): later, if needed - the motor's torque-speed line and the
   no-back are in the tendon mode; a controller hook is not built.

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
| T (2026-11-08) | The tendon mode (`tendon.py`, scene v3), its calibrations (level T), mk2's exporter writing routes; level 5 on it | T.1's calibrations pass; r4 (T.2) and mk2 (5.1 - 5.5) run in it; A holds with A.1's seat and A.8's route events as restated; B.1 - B.2 hold, B.3 - B.4 deferred |

From 2026-11-08 phases 2 and 3 run on the tendon mode (phase T); the
particle solver's tier 2 (free sections, sampled contact) is kept for
close-up questions and is no longer on the path to stop condition A.

## Known limitations

Kept current. Each entry says what is not modelled and what stands in for it.

- Tendon mode (rung T.1): what the route model cannot show is in section
  "Tendon mode" (a slack cord's shape, a cord leaving a groove or route
  sideways, knots, cable-cable contact, micron contact, tilt).  Within
  it: the cord wound on a drum is held at the strain it was laid at (a
  drum taking in at a different tension books its wound cord at the
  laid strain); a drum's torque carries a second-order term against the
  free span's moment, about (alpha - beta)^2 / 2 relative, alpha the
  helix angle and beta the span's fleet (3.9e-4 on T.1's 1.2 mm pitch on
  a 6 mm radius; zero without pitch); a wrap's axial walk is a helix
  between the projected tangent points (exact in the wrap's plane; for
  non-parallel neighbouring wraps the tangent points' fixed point is the
  projected one); slide friction takes the joint's net reaction across
  its axis (not two lands' moment couple); the derivative of a node's
  capstan factor e^(mu theta) with the geometry is left out of the
  Newton Jacobian (never out of the residual: it changes how fast a step
  converges, not where); a wrap's or via's capstan acts at a point, the segment
  boundary at the wrap's marker.

- Guides (rung G.1): a `helix` guide is written only over the part of the
  groove's wall where the drum's row mesh (a height field, rows drum_row()
  apart) holds twice the deflection - within acos(2^(-1/3)) = 37.5 deg of
  the groove's floor, the error between rows growing as 1 / cos^3 of the
  wall's slope - and two mesh columns short of each groove's square end;
  the crest's corners beyond it are not guided (a cord there is off its
  groove: cable_off_groove).  The helix's `crest` (rung G.2: the tube to
  its extent, the straight walls up to the crest radius, the land) makes
  the whole grooved barrel one guide, and the ladder's drum (rung 2.4's
  1024-column revolve, its rows fine enough) carries it, so a cord leaves
  its groove by geometry alone; mk2's exporter does not yet write it (its
  row mesh cannot prove a wall beyond 37.5 deg within the deflection): a
  climbing cord on mk2's drum guide finds no wall above that - G.4's to
  close before the drum's take-off is measured on guides.  A guide patch stops 5 um short of every cut
  that ends it (the mesh rounds a concave corner by its deflection), and
  where the part's cuts make a surface's outline (the finger's round,
  oblique to the finger, running out of its inner face; the LED feed's
  groove breaking into a string hole) the exporter clips the patch to the
  resin it computes from build.py's cuts.
- A sharp hole exit is a `rim` (a circle swept onto a plane or a tube's
  wall), queried by 64 samples and 5 rounds of refinement (2.5e-7 m against
  its tessellation): no closed form.
- The design check's class 5 finds the bulkhead's 16.5 mm string holes with
  the taut string 0.06–3 um from their wall on variant fairleads: a string
  laid straight through a slanted hole bears on its wall, so no hole
  diameter clears it (the audit's 5a); the solver runs it (chatter,
  adaptive substeps) and the check WARNs.
- On a guided body (rung G.2) a cord's particles meet the guides; the
  wraps (rung 4.1) stay on the body's SHARP mesh edges only (a hole's
  rim, a plane meeting a bore, a square corner: solver.guided_turns masks
  every mesh feature lying on a rounded guide's interior, within 2 x the
  deflection), and those wraps are still measured round the tessellated
  rim's C1 interpolant (rung 4.3c), not round the exact `rim` guide - a
  wrap against the rim curve itself is not built.  A helix guide (crest
  included) is rounded: no wraps on a guided drum.  The masking reads the
  scene's mesh_deflection; a scene that declares none keeps every sharp
  mesh feature's wrap.  path_invalid still judges a guided body's particles against its mesh
  (the guides lie on it within 2 x the deflection, under the 1 um
  penetration target at mk2's 0.5 um).  The lay stays on the meshes
  (mk2's exporter; involve.guides.GuideQuery has MeshQuery's interface,
  but a guide is a patch the cord runs on, not the part's boundary: a
  taut relaxation crossing material no patch bounds - a slot's side walls,
  a part's end - laid r4's drive 0.63 mm into B and C).
- guides_on_mesh samples each guide at min(spacing, sqrt(8 R delta)) - a
  micron or two on a drum groove's 0.2 mm cutter at mk2's 0.5 um
  deflection (a helix along its groove at the drum's radius instead,
  helix_along: mk2's drum had 1.5 M samples at the cutter's) - so a cold
  check is minutes of CPU, queried 20k samples at a time (QUERY_CHUNK:
  unchunked, mk2's drum took the process past the box's memory and the
  kernel killed it), and on a mesh of long faces (the ladder's cylinders
  and revolves: MeshQuery's bounding spheres as big as the part) through
  points spread over the faces (check._FacePoints, rung G.2: rung 1.1's
  4096-gon's 1.4 M samples in 58 s, not ~18 min).  Its verdicts are cached beside the meshes on the
  mesh bytes and the guides, so a scene at another f or a second start
  is seconds.  The other kinds still sample both directions at the
  tighter curvature.
- The design check stops nothing it cannot see: a part's thin resin away
  from every laid cord and every guide's interior (class 7 measures under
  contacts and over a guide's interior, min_wall in from its edges), and a
  convex corner's own wedge (a hole leaving a face at a slant) reads as
  thin resin wherever a cord or a guide lies on it - real resin, the
  owner's to judge (mk2 GOAL.md, rung G.1).

- The design check's class 1 (an oblique pull along a sharp edge) leaves
  a valley rim - a curved sharp line curving towards the cord either side
  of where it crosses, a round hole's rim - to class 4: such a rim
  self-centres the cord, the pull along it rising against the curve
  (rung G.1b; it had WARNed r4's chain cords at C's top holes, 86.6 deg
  to the rim, 0.051 - 0.054 against mu 0.05).  A rim tessellated so
  coarsely that its chords read as straight lines is not curved to the
  check, and still a class 1 if oblique.
- Class 6 speaks only when an anchor's static ratio is over its pin's
  declared capacity: the margin under it is not reported (mk2's
  mechanics carries it: anchor_wraps on the collapsed ratio with
  capstan_margin).
- A guide is written only where the exporter can say exactly what the
  surface is: mk2's skirt fairlead's face above its round (leaned back
  with the string, rung G.1b) and the string holes' vertical exits
  (their walls part from the slanted holes' by microns) carry none, and
  the cord there meets the mesh.
- The design check's class 8 judges the drum's take-off as chords of an
  unwrapped drum (the particle spacing over crests narrower than a
  particle): on mk2's 28 deg laid fleet the ripple (8.59 N) is over the
  running tension (7.25 N) and the check refuses it, acknowledged pending
  the owner (rung G.1c).  Re-derived for a drum on a helix guide (rung
  G.2, design._ripple): the solver wraps nothing a helix guide covers
  (solver.guided_turns), so the take-off's segment is a chord there too, over the guide's crest corner (as sharp
  as the part is cut) - the same spacing (1 - cos(fleet / 2)) EA / run, a
  helix-guided body judged whatever its Body.wrap says.  The guide
  removes no chord; mk2's open item stands on guides.
- mk2's design check runs at f = 0 only (its meshed export ~4.6 h an
  extension); r4's at f = 0, 0.5 and 1 (rung G.1c).
- Capstan wraps are pins with a tension-ratio report (tiers 1–2).
- The no-back is absent (tier 1) or a one-way joint law (tier 2); the spring
  itself is not simulated.
- The LED helix and sheath are forces on the tip (tiers 1–2).
- Impact stress is out of scope; the tip hit is a slow push.
- Cable bending stiffness is approximate (a braid's is small; the model's is
  small and tunable, not measured).
- Friction is position-level Coulomb: no static/dynamic distinction, no
  velocity dependence.
- Body-body friction is one patch per group of a body pair's contacts
  whose normals lie within 45 deg of each other (rung 3.3): a pair
  touching at several separate places with like normals - a tube on two
  lands on the same side - gets the right total friction at their
  averaged centroid, exact for coplanar contacts.  At most 4 patches a
  pair; a fifth direction joins the nearest.
- A body's contact samples may be chosen by proximity at t = 0
  (`Body.sample_margin`, rung 3.3): a surface further than the margin
  from every other body in the initial scene is never sampled, so a
  motion that later brings it into contact (a section's relieved wall
  meeting a lip after a long stroke) passes through.  The margin is set
  from the motion the scene allows; a scene with large travel samples
  everything that can meet something.
- The normal loads of a body bearing at two places with friction - a
  tube tilted on two bands - are statically indeterminate: the bands'
  axial friction forms a couple about the tilt axis that can carry part
  of the moment, and how much the solver puts there depends on how far
  the normal sweeps converged (rung 3.3, 8 sweeps: the far band's load
  +4.3 % over the frictionless statics at a 20 mm span, +2.4 % at 40 mm,
  each inside the 2 r mu reach of the couple; at 32 sweeps, +1.0 % at
  40 mm).  The
  tilt itself and the across-axis balance are not affected (within
  1.4e-3).
- Body-body contact can hold a resting body in a period-2 bounce that
  never decays, depending on how its face is meshed (rung 2.6): a cube
  whose bottom was a strip of 34 slivers (50 x ~1.5 mm, from end faces
  fanned out to points along its edges) bounced 28 nm and rolled at
  2e-3 rad/s on its plane indefinitely, the normal impulse alternating
  0.4 and 2.0 x m g a substep; the same cube with a two-triangle bottom
  (and level 0's, up to 3000 samples) settles to 1e-10 at once.  Since
  the patch friction's limit is mu x this substep's impulse, the bounce
  let the cube creep at 0.45 mu N.  Cause not traced (the sample layout on
  the slivers, through the Gauss-Seidel sweeps); bodies are meshed with
  their contact faces as few, well-shaped triangles, and a body resting
  on another should be checked for a steady normal impulse.
- A resting body pitches on its contact face under a tangential pull by
  ~5e-6 rad per newton (rung 2.6's 0.12 kg cube, 8 sweeps): the normal
  sweeps leave the loaded edge ~40 nm deep at 0.16 N.  The face itself
  does not slide (tens of picometres), but the centre of mass moves
  ~40 nm along the pull before the break-away; motion is judged at the
  contact.
- A cable on a faceted surface is held, particle by particle, to each
  facet's plane, whose normal can be tilted from the cable's local bisector
  by up to half the facet angle. Frictionless, that leaves a tension ratio of
  about tilt × (turn per particle) at each particle, and where the particle
  spacing aliases with the facet width those ratios add up over a wrap
  instead of cancelling. Measured on a 20 mm cylinder at 1 mm spacing, as a
  side-to-side tension difference: 256 facets, 2.5e-3; 1024, 5.4e-4;
  4096, 2e-5. A round surface whose tension matters to 0.1 % must be meshed
  to about that fineness.
- Single-segment, single-substep tension carries the cord's axial waves.
  Each particle meeting a curve has a normal velocity of v·h/R, and its
  stop excites them: about 5e-4 of the tension rms at 0.3 m/s over a 20 mm
  pulley. Tension comparisons are read through a window several periods of
  the cord's lowest axial mode long, as a load cell would read them.
  Those stops come at v / spacing a second, and a run that speeds up sweeps
  that rate through the masses' own mode on the cord and leaves it ringing:
  rung 2.1's Atwood machine, crossing its 85 Hz mode at 85 mm/s, rings at
  up to 0.55 % of the tension per substep (0.75 % at 1.2 m/s with a 3:1
  mass ratio), centred on the right tension (window 1e-4).  On rung 2.2's
  15 ug Spectra cord at theta = 1 the same sweep, by hand at a 2:1 mass
  ratio (1.3 m/s by the end), rings at up to 1.7 % per substep (windowed
  2.5e-4); at the rung's 10:9 (0.2 m/s), 1.4e-4.

- Cables in frictional contact run at theta = 1 (implicit Euler).  The
  trapezoidal rule (0.5), which level 0 uses for its energy-conserving
  dynamics, is unstable under the stick / slip / release switching of
  contact particles (rung 1.2: blow-up within milliseconds at 0.5, 0.6 and
  0.75).  Implicit Euler's numerical damping is harmless for quasi-static
  measures; a fast frictional run (rung 1.4, 2.x) will show its cost.
  Frictionless, the trapezoidal rule also fails for a light cord leaving a
  surface (rung 2.2: 15 ug particles over a frictionless cylinder blew up
  within 0.1 s at 0.5; stable at 0.75 and 1): a cord that can touch a
  body should run at theta = 1 unless its particles are heavy (rung 2.1's
  0.76 mg run at 0.5).
- Sliding friction's normal load is the trial solve's reaction capped at
  what the cord's two segment tensions and weight press with.  Dynamic
  normal loads beyond that (a cord slapped onto a surface) get no extra
  friction.
- A cord sliding round a tight curve is dragged by the cable's
  stiffness-proportional damping (`beta_damping`, a stabiliser), which acts
  where the cord's curvature jumps from 0 to 1 / R.  Over rung 1.4's lip
  (R the cord's own 0.18 mm radius) at 0.44 m/s and 0.1 ms, frictionless:
  the pulled side carries 2.0 % more than the hold at the default 0.1
  substep, 0.1 % with the damping off; with friction the ratio reads that
  2 % over e^(mu theta) (+2.1 % at mu 0.1, +2.4 % at 0.3).  The
  damping's coefficient is `beta_damping` x the substep, so the drag falls
  with it: at half spacing and half substep (rung 1.6) the ratio at mu 0.1
  reads +0.4 % over e^(mu theta).  The other drag
  rung 1.3 recorded here, the turning stretch of a once-linearised solve,
  is gone since rung 1.4 (Newton passes, design record).
- Friction while a particle slips is a damper whose coefficient is mu N /
  (its slide in the last pass), Coulomb at the passes' fixed point; a
  substep whose passes have not converged applies up to (this slide / last
  slide) x mu N.  Stopping is a slide under 0.1 nm a substep (then the
  particle sticks), so a slipping particle may creep that much.
- A seat (a particle touching several features of one body from different
  directions: a knot on a hole's rim, a cord in a V) is HELD where it is
  while the cone of the features it touches, each widened by its friction
  angle, contains its reaction (seat_holds, rung 1.5).  Validated only as
  calibration case 6 runs it: a 2d bead on round 64-gon holes of 1.2d,
  1.5d and 1.8d (rim half-angles 37 - 64 deg), pulled 1 deg off the axis,
  mu 0.1 (also run by hand at 1.3d - 1.9d and at mu 0 and 0.3), and as
  rung 2.3 runs it: a free 22 g body hung by a 2d bead in its 1.2d neck,
  swinging and bouncing to rest on a taut cord (by hand also at 1.5d and
  1.8d, a 5 deg lean, and dropped 20 um - 5.6 stretches - onto the cord,
  which bounces it slack and back), and as rung 2.8 runs it: a cord
  sliding along a slot's 90 deg floor-and-wall corner, pressed on the wall
  by a strand leaning 1.9 deg, at mu 0 and 0.1 (since that rung a seat's
  touches are only features the particle can rest against, design
  record).  Not validated: a V, a bead pulled out of its seat sideways.  Known to fail: a body DROPPED
  onto its knot from much more than its stretch - rung 2.3's body from
  50 um (with a 1.5d neck) or 100 um (1.2d), 14 - 28 stretches, landing at
  30 - 44 mm/s on a 3.6 um stretch: the cord goes slack for most of each
  bounce, the tail and the bead fly free inside the body, and within
  0.25 s the bead leaves the neck and the body falls (knot_through, where
  the 100 um run's monitor caught it).  A mechanism whose bodies fall onto
  slack cords at that ratio is outside what has been run.  The cone is tested on its support in 32
  directions (a polygon 0.5 % outside a round seat's circle), and "touches"
  means within 2 % of the particle's radius of the closest feature, so a
  bead is caught up to ~SEAT_TOUCH r / (2 sin h) off a round seat's centre
  and rests there: measured 3 - 13 um off the axis and up to 16 um below the
  derived rest height for a 0.36 mm bead.  Once it slips (pulled out of
  the seat), the slip is on the closest feature's plane with that one
  normal load: a wedge's contacts press harder than that (by 1 / cos of
  the half-angle) and their friction along it is that much larger, so a
  cord sliding along a V groove would get mu N, not mu N / cos(half-angle).
  The exception, with `solver.crease` (rung P.6, off by default): a slip
  touching a second wall more than 45 deg from its own slides along the
  crease, held on both planes, friction mu (N1 + N2) - each wall's load
  from the reaction resolved on the two normals.  Run only as P.6 runs it
  (mk2's r4 at rest: the tackle's U in B's slot corners, the foot's
  fairleads, the bulkhead's slots; nothing slides more than a micron), not
  calibrated against a crease of known friction, and not used by any rung
  before P.6.  A wall within the touch band (SEAT_TOUCH r) it does not yet
  press holds it where it is for the substep; one that would have to pull
  lets go for the rest of the substep, so within a substep the crease can
  open but not reopen.  The seat is gathered in float32 body coordinates
  (3e-8 m on a 0.5 m body).
- The cable-to-body coupling is explicit (solver.py step 5: a body takes
  the reactions of the particles on it in the NEXT substep), symplectic
  Euler on the body against the cord's axial spring.  It is stable only
  while omega dt is small, omega^2 = (EA / the free run of cord to whatever
  else holds it) / the body's effective mass along the cord (translation
  and rotation): 2 in theory, less with the cable's stiffness-proportional
  damping applied explicitly (2 / sqrt(1 + 2 beta_damping) = 1.83), and
  measured on rung 2.3's hang at ~1.75 (a 3.74 g body: 1.70 holds 0.5 s,
  1.78 throws the cord to newtons and drops the body).  Light parts on
  short stiff cords - mk2's grams of resin on Spectra - reach it at the
  default substeps: 3.7 g on 0.1 m of 6 kN cord is omega dt 2.0 at 0.5 ms.
  The solver measures it every substep (k_coupling_stiffness) and raises
  CouplingUnstable at COUPLING_LIMIT = 1.4; the remedy is a smaller substep
  (dt scales the measure linearly).  The measure counts each free run's
  static EA / length to the next particle held by something else (a fixed
  particle, a pin, a contact on another body) and sums k w over a body's
  runs (an upper bound on its largest omega^2 for several runs); a run to
  the cable's free end counts nothing, so a body swinging a long, heavy,
  free cord tail (held only by the tail's inertia) is not measured.  A
  coupling that put the body's mass into the cable solve would remove the
  bound and has not been built: implicit cable-body coupling needs a
  monolithic solve with the bodies' DOF inside the cable solve and the
  friction iteration; three partitioned schemes diverged on r4 (rung 4.4,
  attempt 3, 2026-11-06: a per-body or per-pass Newton step on the body
  between the cables' passes cannot converge against friction dampers
  that flip between ~0 and 1e8 N/m as contacts stick and slip, and the
  cross terms between bodies are as large as the diagonal), and an
  added-mass ("inertial") coupling failed rung 2.3's hang calibration
  (4x the weight in 3 substeps).  Not to be retried piecemeal (design
  record, rung 4.4a).
- Contacts are released inside a substep only from pass 2 to the third
  from last (`FIRST_DECISION`, `FREEZE` in solver.py), so with fewer than
  five `friction_iterations` (the default 4) a contact whose reaction pulls
  is let go only after the substep, by the contact refresh.  Rung 1.4's lip
  runs eight.

- A cable laid at a tension (`pretension`) must be laid along a path a
  taut cord would take: the solver places its touching particles on the
  surfaces and sets the rest lengths so every segment carries the laid
  tension, but it does not relax the route (unless solver.lay_settle,
  rung 4.4a, asks it to).  A kink no surface supports
  straightens in the first substep and takes the tension out of the run
  (rung 2.4: a hand-laid climb out of a groove, 90 % of a 0.49 N run lost
  in one substep, a blow-up within 5 ms).  Scene generators relax such
  routes (level2.taut_lay).
- A particle equidistant from many faces of a mesh - a cord centred in a
  round bore it nearly fills - makes every contact query visit all of
  them: rung 2.4's fairlead ring at a 1.5d bore (256 x 64 faces) took
  20 ms of a 30 ms substep for the handful of particles inside it.  Bores
  a cord runs centred through are made wider than the query's reach
  (cord radius + contact_margin), or coarser.
- There is no cable-cable contact: a cord meeting another cord, or
  itself, passes through it.  A coil that would ride on a coil (a climb)
  is therefore never lifted to the winding radius plus a diameter; it
  shows as two wraps' centre lines within a diameter (`cable_climb`'s
  first clause, rung 2.5), seen at the moment the lift would begin, and
  what a real cord does after that - rides the wrap, at a larger radius
  and a larger payout - is not simulated.  The payout a run reports past
  a climb is that of cords passing through each other.
- A wrap that drops into an empty groove frees cord at once: rung 2.5's
  short zone, where the take-off slides off the plain barrel one pitch
  back into the turn it left, falls 0.23 mm in radius, freeing
  2 pi x 0.23 mm = 1.4 mm a turn; the 50 g load falls free on ~56 times
  its cord's stretch and snaps it taut ~16 ms later at 58 N, which bounces
  the whole cord slack, and within ~10 ms more the run blows up (40 kN).
  That is rung 2.3's known-to-fail regime (a body falling onto a slack
  cord from far more than its stretch).  Rung 2.5 stops 10 ms after the
  climb.  Before the snap, the slack cord sliding down across the 0.08 mm
  crests at ~1 m/s needs the substep halved (50 us): at 0.1 ms a particle
  crossed a whole groove in two substeps, was found 193 um inside the
  next ridge, and the refresh's push-out flung the slack tail to 13 m/s.
- `cable_off_groove` judges the axial offset from the groove's centre line
  only (half a pitch), not the radius; a cord touching the drum within
  half a pitch is in its groove or on its own ridge's flank.  The
  transition from the groove to a fleet is resolved by the mesh's facets
  and the particle spacing (0.3 mm against a 0.08 mm crest): the fleet at
  which the simulated cord leaves its groove (14.5 deg on rung 2.4) is
  that resolution's, not converged.
- Body-body normal sweeps are a fixed count (`solver.iterations`, default
  2), not run to convergence.  The projected sweeps (rung 3.1) converge on
  the least correction that clears every sample, but a tube resting in a
  bore needs about 8 to get there: at 4, rung 3.1's tube was walked
  0.33 um round the bore in 0.1 s, and the push-only sweeps it replaced
  walked it 1.5 um at 8.  A scene with curved body-body contact
  sets 8 or more and checks its body is not walked sideways.
  A body held against a stop by a cord converges slower still (rung
  3.4): the cord's explicit pull predicts it pull dt^2 / m into the stop
  every substep (38 um for the 2.1 g collar on 8 N), and the cold sweeps
  share that over the face's 900 touching samples from nothing each
  substep; at 8 they stop at a tilted fixed point (2.8e-5 rad, the face
  168 nm under the land at its axis, the cord +0.21 %, the body sliding
  sideways on the stop at 73 nm/s under 0.8 N of available friction), at
  16 at 5e-7 rad, +3.5e-5 and ~10 nm/s.  Fewer face samples converge
  worse.  A warm start of the sweeps fixed it and broke rung 3.3 (design
  record).
- The body-body sweeps are one GPU thread's float64 work, ~3.7 us per
  touching sample per sweep (rung 3.4: 900 samples on a collar's face,
  16 sweeps, 65 ms a substep seated against 10 ms before).  mk2 seats a
  collar at every joint at the lock: that is the performance target's
  risk, a finding to profile before level 5.
- The explicit coupling's first substep: a body takes the cords' forces
  from the LAST substep, so at t = 0 it has none, even on a cord laid at
  its weight (pretension), and falls g dt^2 onto it (rung 3.4: 0.1 um on
  0.06 m of 6 kN cord, 0.4 - 1.7 x its weight in the first substeps,
  ringing down to +-1.5 % by 0.14 s; the mean over the approach +0.3 %).
- A stop is found only if the trial puts a body's samples less than the
  contact margin into it: a cord's seated pull moves the body pull dt^2 /
  m into the stop each substep before the contacts take it back, and a
  push past `contact_margin` (200 um) is not seen and the body passes
  through.  level3.collar_seat refuses a scene over half the margin; a
  light body on a large pull needs a smaller substep.
- A slipping particle is held to ONE plane, its closest feature's, also
  in a corner (rung 2.8: a cord on a slot's floor pressed on its wall).
  Each substep it slips on the floor or the wall, whichever is closer,
  is pushed a fraction of a micron into the other by the cord's lean, and
  is put back by the refresh: the cord jitters ~1 um across the corner,
  harmlessly at the rung's slow lean (tensions within 7.6e-4 of the
  derived).  A cord SLAPPED onto a wall is not harmless: rung 2.8's
  frictionless wrap, swung 10 mm across in 0.15 s, crossed the slot's floor
  in ~25 ms (~7 mm/s sideways) and one substep at the impact read 62 N on
  a segment of a 1 N cord; swung over 0.3 s, 1.02 N at most.  A slip
  constrained to the corner's line (both normals in the projector, a
  2 x 2 split of the reaction for the normal load) would remove both and
  has not been built.
- A free tube resting in a bore with NO friction has no rest about its
  axis on faceted meshes (rung 3.2, by hand): the bore's flats' normals,
  taken at the tube's vertex samples, miss the tube's axis by up to half a
  flat's angle (1.5 mrad at 1024 flats), and the torques they leave turn
  it.  At 0.2 mm clearance, mu 0, it swung up to 3e-3 rad about the axis
  and still rocked (KE ~1e-10 J) after 0.3 s; at mu 0.1 it is at rest
  (KE 4e-25 J) by 0.2 s.  A tube whose low point is a VERTEX row (not a
  flat) balances on that single line of samples - an inverted pendulum
  of its radius - until it pivots onto the next row (c x column angle /
  2 r about the axis) and then rocks between the two (KE ~1e-13 -
  1e-12 J over 0.2 s, mu 0.1); on a flat, the two rows either side hold
  it.  Both are the meshes' behaviour, not a round tube's: a scene whose
  bodies must come to rest on round, nearly conforming surfaces gives
  them friction, or meshes fine enough that the rocking is below what it
  measures.

- The float32 face pick is checked in float64 for body-body samples
  only (face_distance_checked, rung 3.5).  The cable queries still take
  the float32 pick: on a sliver face (a long bore's flats, 560:1) it can
  name the wrong triangle of a quad for a point within microns of their
  diagonal, and the float64 closest point is then on that diagonal - a
  cord particle there would read microns of depth along the surface.  No
  cable rung has met it (cords meet drums, lips and holes, not long
  bores); a cord run along a sliver-meshed surface wants the check too.
- Re-detect (rung 3.5) runs only where two moving bodies have meshes
  (Solver.bb_chain), and only once a substep: a chain of three moving
  stops pushed into each other in turn would need it repeated.
- A seated stack is expensive: rung 3.5's two seated collars (~1000
  touching samples, two rounds of 8 sweeps) take ~0.1 s a substep, the
  approach ~20 ms.  mk2 seats five.  This is the performance target's
  risk named at rung 3.4, now measured on a stack.
- Position-level contact is inelastic, but a stack is not one body: when
  a child strikes its parent's land the pair shares the child's momentum,
  the cord then accelerates both past the end's speed, and the parent
  coasts ahead of the child while the load pulls the child back (rung
  3.5: B 0.17 mm ahead for ~30 ms at a 48 mm/s arrival).  That is
  physical for free sections with only friction on the parent; it is
  reported, not suppressed.

- An interference fit (a body larger than the hole it is in) is held by
  whatever the projected sweeps produce, not by a material: rigid bodies
  have no elasticity, so the normal load across an interference is the
  impulse that pushes the samples out each substep, which grows as 1 /
  dt^2 and has nothing to do with a press fit's E x strain (rung 3.6:
  0.5 um all round a 1.8 g tube at 0.1 ms, 3.3 kN summed over its 3864
  samples, so friction holds hundreds of newtons).  A jammed body is
  reported (body_jam); the force it is jammed with is not a result.
  It is also the body-body sweeps' worst case - every sample touching,
  every sweep - ~0.3 s a substep for rung 3.6's tube (100 x its sliding
  cost, on a GPU another job shared).
- body_jam's judgement of a prescribed drive needs the drive to advance
  `tol` (in the body's expected motion) within a `window`: a drive slower
  than tol / window is never judged, and a body that creeps at more than
  `follow` of a crawling drive is not a jam.  (The motor branch - a
  stall while the expected motion is absent - was first run at prep P.5,
  test_2_9_motor.)
- The motor (rung P.5) is its torque-speed line and nothing else: no
  winding inductance (the current follows the torque at once), no
  gearbox friction, backlash or compliance (the rotor's inertia is rigidly
  on the drum, times the ratio squared), no voltage sag; the current line
  i = i0 + (i_stall - i0) |tau| / tau_s holds at any duty (a PWM average),
  and the driver's chopping is an exact torque clamp.  Clamped, the motor
  is a torque with no speed term, so a drum stalled at the limit on a
  cord oscillates torsionally with nothing but the cord's numerical
  damping to take it out (P.5's limit stall: +-5 % of the tension at
  0.15 s, a 31 ms period, barely decaying); a real gearbox's friction
  would damp it.  Judge a stall's tension as a mean over whole periods.
- `path_invalid` (check.py) runs on the CPU only (numpy / scipy exact
  queries, proximity.MeshQuery): ~1.5 s on rung 2.4's 340k-face drum, so a
  level-5 scene's check may take minutes - and since rung P.4 the solver
  makes it every time it is built (Solver(check_paths=False) skips it;
  the runner checks once, before Warp, and builds the solver unchecked).  It judges each cable against the
  bodies at t = 0 only; cable-against-cable crossings (two routes laid
  through each other) are not checked - the solver has no cable-cable
  contact either.  A cable wholly inside a body with no particle within
  reach of its surface is found by one ray-parity test of its first
  particle.
- `lay.taut` projects each point against the faces within its clearance
  plus a skin (a Verlet list), so it assumes the route starts outside every
  mesh or within reach of its surface; a hand-laid point deep inside a body
  is not lifted out.  It costs ~5x level2.taut_lay's analytic relaxation
  (48 s against 10 s on rung 2.4's climb).
- `lay.taut_particles` at fine = spacing (the particles laid at the
  solver's spacing all along, as SolverSettings.wrap scenes are) makes a
  cord in a long clearance hole one free block, held only at its ends,
  and _pull's straightening then puts the block's deepest point on the
  body's OUTER skin: a sample deeper inside a body than the query's reach
  reads as outside (rung 4.4's blade strings through the bulkhead's
  0.8 mm slanted holes were laid round the bulkhead's outside, the
  holes' exits 2.3 - 3.0 mm behind; the drift check refused them).  The
  exporter avoids it with the even lay (lay.even_particles, then
  _straighten) for cords whose only held points are their ends; a fix
  in the package was tried at rung 4.4 and reverted.
- A snug blade string (r4: 27.6 mN, 0.8 um of stretch over its 175 mm)
  keeps its laid tension at rest only if its lay is an equilibrium of the
  solver's own model to a fraction of that stretch: laid in the lay's
  model and started as laid, every string went slack within 20 us (rung
  4.4a, attempt 1). Resolved for the whole r4 by solver.lay_settle (the
  cords relaxed at their laid tension in the solver's model before t = 0)
  on mk2's variant `fairleads` (the skirt's fairleads squared to the
  strings: as built they are a saddle, where the settle never comes to
  rest - mk2 GOAL.md): within 0.2 % at rest with the sections held
  (test_4_4a_snug). Two things remain. (1) With the sections free, the
  string's tension follows their settle - D's 20 - 35 nm in the first
  millisecond is 2.5 - 4 % of the stretch, a true change. (2) A snug
  string that starts to slip over the bulkhead's slanted-hole exit rim
  (a tessellated rim crossed at a 5.6 deg turn, wrapped round two of its
  edges) chatters: the one segment over the rim reads 36 - 470 mN for a
  substep against its neighbours' 22 - 26 mN, as the wrap's feature pair
  changes under the slide (the rim-line smoothing of rung 4.3c does not
  remove it); seen on S_0 from 0.18 ms of the free rest on the CPU (out/
  r44a2, trace2.py).  Over the stroke (GPU, to 98 ms) all three strings
  are struck so for single substeps, 1020 substeps over 0.05 N, up to
  341 N on S_1 at 69.4 ms, without a blow-up; rung 4.4b judges whether
  that is the design or the solver (design record, rung 4.4a attempt 2).
- Body.wrap false (rung 4.4a) measures a cord on that body by its
  particle contacts and chords: a segment's chord over a sharp edge is
  short of the cord's path by up to s (1 - cos(theta / 2)) for a turn
  theta over it.  Meant for edges a cord only crosses at a few degrees
  (the exporter's drum: 0.684 um at the 7.74 deg fleet, guarded there by
  drum_chord_error against the hub's running tension).
- The runner (run.py) checks the monitors once per output frame: an event
  is timed to the frame its condition first holds in.  A scene that needs
  an event timed finer raises its output rate.  A condition that holds
  only between two checks is never seen: `penetration` judges the frames,
  not every substep (rung P.3), so a one-substep overshoot between frames
  passes unreported.
- A cord coming taut (rung P.4's slack cord, `Cable.slack`) takes up its
  last nanometres of slack unevenly in the two substeps around the moment
  its ends reach its rest length: the tautest segment 7.7 % over the
  derived EA x strain (0.12 N at strain v dt / L = 2e-5), some still
  slack; implicit Euler evens it out within a substep (0.35 % in the
  next, 1e-5 after).  The trapezoidal rule (theta 0.5) has no numerical
  damping and the unevenness rang for ~50 substeps, so a scene with a
  slack cord that comes taut runs at theta 1.
- A `cut` is felt by a body two substeps late in part: the explicit
  coupling gives a body the cord's force a substep late, and the cut
  substep's own solve releases only two thirds of the cord's stretch, so
  rung 2.7's block fell at 6.7 m/s^2 in the substep after the cut and at
  g (within 0.1 %) from the next.  A cut cord's recoil throws its free
  tail (0.25 m/s on rung 2.7), and a tail drawn round a falling block
  is jerked after it - tensions of a few mN in a cord holding nothing.
- `slack_tension` (1 mN by default) is a numerical zero sized for light
  cords: a heavy cord hanging from its anchor carries its own weight
  (rung 2.7's 1 mm cord, 7.5 mN/m: 2.2 mN on a 0.3 m strand), so a scene
  whose cord weighs more sets slack_tension from it (level2.tackle_cut:
  3 lam g length, the cord's mass at 3 g).  The monitors read it; no
  kernel does.
- A cord laid slack in a V that a heavy load then whips straight blows up
  (rung P.3, found while building cable_slack's negative case): rung 0.5's
  1 kg on its 1 m, 0.36 mm, EA 6 kN cord, laid as a V 31.6 mm out at its
  middle so the mass hangs 2 mm closer than the cord is long, substep
  1e-4 s.  The V's upper leg is taut from the first substep (its material
  falls, its top is fixed), the lower leg too (the mass falls away from
  the held kink), and the microgram particles at the kink are pulled
  sideways by both: the largest tension 0.55 N at 1 ms, 249 N at 2 ms,
  2e6 N at 3 ms, 1e10 N by 5 ms.  Physically a whip; numerically not
  survived.  The same slack laid straight (all the cord falling with the
  mass, rest length 2 mm over the laid) is quiet - zero tension to the
  substep the cord comes taut.  Matters for level 4's slack strings (4.6)
  and the cut chain (4.9): a slack run that is jerked taut through a bend
  is this case.
- On Warp's CPU backend (INVOLVE_CPU=1) `Solver.state()`'s arrays are views
  of the solver's buffers, which the next substep overwrites; a caller that
  keeps states copies them (the trajectory does).  On the GPU they are host
  copies already.
- The explicit coupling's substep is set by the stroke, not its start
  (rung P.6's projection, involve/tools/p6_projection.py): r4's B needs
  2.12e-5 s near f 0.07 against 4.1e-5 collapsed, so a fixed substep
  pays that price for the whole stroke, and 4.4 - 4.9 project over the
  15-min budget at fixed dt (19 - 41 min).  P.7's adaptive substep
  (solver.adaptive, built) follows omega(f) instead, and the projection
  still puts 4.4 / 4.5 / 4.7 / 4.9 over with it (15.5 - 31 min).
  Implicit coupling (plan 3.2, fallback 2) is what removes it (above:
  not built).  That projection does not hold on the whole r4 with wraps
  (rung 4.4a): the guard's measure reads B at 213,700 rad/s held
  (365,000 prospective) collapsed, mainly from chain A-C's segment
  ACE_i[546], one 0.3 mm segment from A's top-anchor pin [547], counted
  as EA / l of that segment; a finite-difference stiffness of B's slide
  with the friction held gives 4.6e7 N/m, a true omega of ~1.3e5 rad/s.
  The measure is an upper bound (sum of k w) and the substep follows it:
  3.3 us collapsed, the stroke measured at rung 4.4a's rate (design
  record).
- The adaptive substep (rung P.7) is held through each output interval:
  chosen from the state at the interval's start, it does not see a cord
  that stiffens on its body later in the interval - a contact made from
  further than the contact margin (the decision counts those within
  it), a free run that shortens, a body that gets lighter along a run's
  direction.  The guard still checks every substep and raises
  CouplingUnstable at 1.4, so a target of 1.2 leaves an interval 17 % of
  omega to grow by; a scene where omega moves faster sets a finer output
  rate.  And the decision counts every free particle within the margin
  of a body as held, so a cord passing close to a body without touching
  it is read as stiffer than it is (a smaller substep, never a larger).
  Measured at rung 4.2 (r4's A-B-C subset, three columns, collapsed):
  chain A-C's C side runs down the 0.5 mm chamber between B's bore and
  C's OD, 0.07 mm clear each side of the 0.36 mm cord - inside the
  0.2 mm contact margin of both walls - and each free particle there is
  read as held by the nearer wall, B and C alternating a particle or two
  apart: runs of 0.3 - 0.6 mm of 5.9 kN cord between B and C.  The
  decision's omega was 365,600 rad/s (B) against 36,470 from the
  contacts actually held (445,400 against 43,230 at rest at f 0.4), so
  the substep ran at 3.28 us where ~33 us would hold omega dt 1.2: ten
  times the substeps.  That, more than the wraps, is what held rung 4.1
  at 4.6 - 5.7 us.  A narrower decision was tried at rung 4.2 and
  dropped (out/rung4.2b/solver_narrow_holds.py): counting a free
  particle only where its normal approach over the interval (and 1/2 g
  T^2) closes its gap, and taking the measure also on the state carried
  on at its velocities to the interval's end (a short run turning toward
  the axis: chain A-C's first segment, k w x10 within 1 ms of the
  collapsed start), it ran at 34 - 50 us but the guard raised twice -
  at 41.9 ms (omega dt 1.42 on a decision of 1.01, the turning run,
  before the second measure) and at 84.5 ms (omega dt 5.3: chain A-C's
  A side, in the chamber between A's bore and B's OD, thrown 90 um
  radially within 1 ms by nothing its velocity showed, came to touch A
  and B a particle apart).  Where a cord runs in a chamber narrower than
  its diameter plus two margins it can bridge the two walls within an
  interval, and only the margin rule sees that before it happens; the
  rule stays, and rung 4.2 runs at 3.6 - 5.7 us (42 min).  Implicit
  coupling (plan 3.2) is what would remove the cost.
- mk2's exporter refuses r4 at f 0.02 and 0.25 - 1 (rung P.6's
  projection): routes.windings' blade-string route has a waypoint at the
  barrel-to-fairlead run (z 110.99 mm) that the taut string leaves by
  3.1 mm, so the exporter's lay check raises.  A route-sketch fault on
  the mk2 side, not a physics one; 4.6 (which starts at f 1) needs it
  fixed in mk2 first.  The projection lays the strings there without the
  check (they couple only to D).
- Wraps (solver.wrap, rung 4.1) measure a segment as the longest of up
  to WRAP_K = 6 features its chord cuts (its own and its neighbours'):
  each is a lower bound, so a segment cutting two edges far apart - a
  hole's two corners closer together than the particle spacing - is
  short by the second's cut. A convex rim seen from outside can instead
  read long. A tessellated fillet (facets turning under
  WRAP_MIN_TURN_DEG) stays chords: its particle contacts carry the turn.
  A sharp rim that is curved along its length (a radial hole meeting a
  bore) is measured round the deepest tangent line of its chain's C1
  interpolant (rung 4.3c, solver docstring "Tessellated rims"): where the
  rim is a valley seen from the cord (any hole's rim from inside it) that
  is the length over the curve; on a RIDGE (a post's rim seen from
  outside) it is still the plain max of the edges' lines, with its kink
  at each vertex.  Chain edges turning 10 deg or more from each other are
  two features (a corner of the part), not one curve.  The search costs
  rung 4.3c's tackle 25 % a substep (35.5 against 28.5 ms).
- Bit-identity with an earlier commit holds on the CPU backend
  (INVOLVE_CPU=1), not always on the GPU: a change to a Warp function
  can change how the CUDA compiler fuses multiply-adds in code whose
  arithmetic did not change (rung 4.3c: rung 4.1's corner, last bits,
  4.6e-10 N).  Compare across commits on the CPU.
  A square edge with both runs lying ON its faces held its tension
  within 1.5 % at the pulled end but 5.9 % at the mass (CPU, not a
  test). Rung 4.1's cascade ran at dt 4.6-5.7 us with wraps against
  8-9.7 us without, 1061 s of simulation for 0.218 s; rung 4.2 traced the
  substep to the adaptive decision's prospective holds in the B-C
  chamber (ten times the held contacts' omega; the adaptive substep's
  limitation above), the wraps' own holds adding the rest.
  A step smaller than the cord's radius across the path of a cord that
  slides along a wall - the cord lying on both the faces either side of
  the step's convex edge - is the same weak case, and worse: mk2's land
  slots stopped build.FACE = 20 um into the bore, and the drive cord
  sliding up A's chamber past that step took single-substep spikes of
  0.5 - 1.7 kN and was thrown through A's wall at 78 ms (rung 4.2's
  first run).  Not solved in the solver: mk2's exporter meshes the
  sections as designed, each slot's floor flush with the wall
  (build.build_section(flush=True); mk2 GOAL.md).  A mesh with such a
  step under a sliding cord is still a scene Involve cannot run.
- Frictionless cords at a wrapped VERTEX: the max of the candidates'
  lengths has a kink across the cord there, and Newton throws the cord
  sideways over it; the wrap's lateral Coulomb friction stops it, so a
  frictionless scene with a cord round a tessellated rim (rung 4.1 at
  mu 0) is not run. With it, the frictionless slide: the exporter lays
  r4 by frictionless statics but leaves B's weight on contacts only
  friction holds, so at mu 0 the rest itself is out of balance (0.62 N,
  non-finite at substep 5, wrap off). Level 4 runs at mechanics'
  friction.
- A stack that falls - nothing holding it, the cords pulling it down -
  past cords running in chambers narrower than their diameter plus two
  contact margins is not run (rung 4.3, mk2 as built): r4's B and C,
  pulled down from home by chain A-C at ~400 m/s^2 once the tackle held
  nothing, reached ~0.3 m/s within a millisecond, and at 1.3 ms ACE_1
  was caught between B and C (penetration on both, a 21.6 kN segment,
  then 51 kN) before B reached the foot's lip.  At 1 kHz decisions the
  adaptive substep did not see the falling stack's cords stiffen on B
  within its interval (CouplingUnstable at 0.13 ms, omega dt 1.47); at
  100 kHz it ran to the catch.  A design whose bodies fall onto their
  stops is judged up to the fall (the as-built run is cut at 1 ms), or
  started standing on them.
- The saddle corner (rungs 4.3, 4.3b): a cord lying in a slot's
  floor-and-wall corner and turning over the slot's end, where two sharp
  edges of ONE body cross at a corner, is wrapped round both at once.
  The wrap model measures a segment round the deeper of the edges its
  chord cuts (the max of the candidates' lengths); at such a corner that
  max has a kink across it, the particle there sits on the kink and
  Newton flips between the two edges from pass to pass.  r4's tackle met
  it twice a column on mk2's square web (rung 4.3: 3 - 25 N
  single-substep spikes on a 0.5 N cord, CouplingUnstable at 39.6 and
  42.4 ms; off wrap, the U's end tensions climbed from 0.5 to 5 - 8 N in
  15 ms of slide).  Tried and not landed: the crossing candidates' C1
  smooth max with the ridge's curvature in the Hessian
  (out/rung4.3c/solver-saddle-blend-nobackward.patch), and four generic
  wrap changes (a soft max, extent-weighted edges, wrap curvature before
  an edge opens, a seated arrival keeping its slip:
  out/rung4.3b-saddle-wip.patch) - 42 to 59 ms, still with spikes.  A
  cord sliding round a SHARP saddle is not runnable.
  Nor is a cord bearing in a CURVED CONCAVE VALLEY - two fillets meeting
  in a crease (a slot's floor-and-wall corner running down into the
  line where the floor's torus fillet and the wall's cylinder fillet
  meet, OCC making no blend patch there), or the square corner a
  fillet's end leaves beside it: the crease and seat rules there threw
  83 N (a particle inside, its closest feature the valley's edge, held
  on the bisector's plane inside both fillets) and 28 N (a particle the
  seat rule stuck at mu 0) at mu 0 on mk2's first filleted web, and each
  local fix exposed the next (rung 4.3b, second attempt,
  out/rung4.3b-wip2.patch; a concave groove of 1.5 cord radii in the
  corner chattered at 30 - 180 N from the first substeps).
  What mk2 does (2026-11-05, owner-sanctioned design changes; mk2
  GOAL.md): fillets the web's base corners (slot_fillet_r 0.54 mm) and
  cuts the two drive slots with walls parallel to the web's mid-line, so
  the fillets' axis is the loop's normal and the loop lies on the web's
  fillets alone, 65 um clear of B's OD (mechanics' tackle_clearance; on
  the radial-walled web the fillets' axis stood 6.9 deg off the loop's
  normal and the loop walked along them into the valley).  The U is
  then a plain contact on a finely faceted convex surface, which rung
  4.3b calibrates (test_4_3b_saddle).  A scene whose cord turns in a
  slot's floor-and-wall corner, or bears where two fillets meet, is
  still not run.
- **The design check is CPU and heavy on a fine mesh** (rung G.1): on
  mk2 (0.5 um deflection, 100 MB meshes) one scene's check is ~18 min of
  CPU and peaks at 12.7 GB (its class-7 wall rays against each part's
  whole mesh, in pieces: design.segment_hits_chunked); r4's is ~2.5 min.
  It judges the cords as laid at t = 0 only, within 6 mm of them (the
  section "Design check" lists what it does not find).
- Throughput (rung G.3t): a substep on the GPU is its kernels' float64
  latency (the host is < 1 ms of it): whole r4 at f 0 on guides 40.6 ms
  a substep (G.2: 65.6), so a dynamic r4 stroke is ~97 min at the
  coupling limit's dt; the ~3 ms target is not reached. Left (the
  record's list): k_cable_relinearize's per-particle wrap geometry
  (8.3 ms; a segment pass changes the GPU bits), k_friction_update on
  r4 (7.7 ms, unexamined), the catch's ownership mesh query (6.8 ms),
  the serial chain solve (6.3 ms). The fast stroke is G.3's
  quasi-static steps, not a faster dynamic substep.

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
- 2026-11-02 (rung 0.4): body-body friction is solved per body pair as one
  contact patch, not per sample.  After the normal sweeps, the pair's summed
  normal impulse Λ, its impulse-weighted centroid and mean normal are formed;
  the bodies' relative tangential motion at the centroid over the substep is
  cancelled up to μΛ, and the twist about the normal up to μΛ·r̄ (r̄ the
  impulse-weighted mean distance of the contacts from the centroid).  Reason:
  per-sample friction, each sample clamped by its own share of the normal
  load in a Gauss-Seidel sweep, does not sum to μN; a block 2 % inside the
  stick cone crept at 3·10⁻⁴ m/s (in the direction gravity does not push as
  much as in the one it does).  Consequence, recorded as a limitation: a
  pair touching at several separate places (a tube on two lands) gets the
  right total friction at an averaged point; if rung 3.3's tilt shows that
  matters, the patch is split by clustering.  Also: `face_distance` uses
  the face's plane when a point's float32-picked face misses it by less than
  the query's error (a seam between coplanar triangles), because the
  edge-to-point direction there gave contact normals up to 25° off and
  inflated a resting face's normal impulse by 2.9 %.
- 2026-11-02 (rung 1.1): scene format: a `fixed` cable feature may carry a
  `motion` table (a prescribed-displacement end, for calibration pulls; a
  prescribed input like a drive angle, never the behaviour under test), and
  `solver.damping_until` limits velocity damping to a settle window at the
  start of a run, so a rest-length start can relax and the run then moves
  undamped.  Physics model, four changes, all found by the first scene in
  which a cable touches a body (a cord over a frictionless cylinder, pulled
  at one end, a mass on the other): (1) a constrained direction's velocity
  after the cable solve is its mean over the substep, not the trapezoidal end
  velocity 2u/dt − v, which alternates sign for a particle held on a surface
  and blew the cord up in 20 ms; (2) a slipping particle is held to the
  tangent plane at the theta-point of its slide, not at its start, whose
  lagging normal was a drag of T·(wrap angle)·θ·v·dt/R (0.75 % of the
  tension per m/s at 0.1 ms on a 20 mm pulley); (3) the stiffness-
  proportional damping acts on the rate of stretch (axial) and on the rate
  of bending (transverse, relative to the turn the neighbouring segments
  share, averaged over two substeps), not on a segment's whole relative
  velocity, which damped rigid turning, a drag of T·angle·β·v/R; the
  transverse damping cannot be dropped (the stiff transverse modes then blow
  up) and must not use a one-substep-old reference (the space-and-time
  zig-zag mode is then undamped at 0.5 mm spacing); (4) frictionless
  contacts never stick, and a free particle that will reach a surface within
  a substep becomes a contact before it crosses (speculative entry), instead
  of crossing and being pushed out by position, a jump that put a 0.2 N
  kick into a 1 N cord at each entry.  Result: motion in = motion out to
  3e-7, side-to-side tension mean 7e-6, windowed worst 3.6e-4 (tolerance
  1e-3).
- 2026-11-02 (rung 1.2): physics model: cable-body Coulomb friction is
  decided inside the substep by an iteration, not once per substep from the
  last substep's reaction.  `solver.friction_iterations` (default 4) trial
  solves, each followed by a contact update: a contact the surface would
  have to pull is released at once; a stuck one whose tangential reaction
  exceeds mu N slips with mu N along that reaction; a slipping one whose
  slide stopped or reversed sticks; a slipping one's friction takes the new
  N, its direction re-projected onto the current tangent plane.  Then the
  applied solve.  Warm-started from the last substep, so a steady slide is
  the fixed point; a released particle the next trial carries back into
  the surface is held along the normal only, without friction, for the
  rest of the substep (it had been flipping stick / free pass by pass and,
  ending stuck, pinned the cord at the tangent point: 640 N against a 1 N
  hold); friction's N is capped by the cord's tension-based normal load
  (slack segments' linearised stiffness had put 1 N pushes into reactions
  where the cord carried 0.07 N, and a slack 540 deg wrap blew up).
  Reasons: decided once per substep, sliding friction mu N dt against a
  microgram particle overshot, the particle ran backwards, and a cord on a
  cylinder with friction blew up within 10 ms; started cold each substep
  (all stuck) the slip front needed ~12 passes to cross a wrap, and with 4
  a 180 deg wrap at mu 0.3 held 2-4x e^(mu theta).  Also: friction scenes
  run at theta = 1 (known limitations).  Result, nine cases (90/180/540
  deg x mu 0.05/0.10/0.30, the 540 deg wrap a helix of 3 d pitch): ratio
  held before slip within 1.6 % of e^(mu theta), ratio while sliding
  within 1.1 % at every 4 ms window (tolerance 5 %).  Scene note: the
  capstan cord is laid at rest length; its pulled end first takes up the
  slack over 20 ms (a prescribed input) because a slack coil's underside
  is held on by nothing but tension and falls off.
- 2026-11-02 (rung 1.3): physics model, two changes, found by the first
  scene with a sharp edge (a cord through a hole in a plate, bent 30 and
  60 deg over the hole's top edge).  (1) Inside / outside at a mesh's edges
  and vertices is decided by the feature's angle-weighted pseudo-normal
  (Baerentzen & Aanaes), not by the float32-picked face's normal: a
  particle just past a 90 deg edge on the wall's side lies behind the top
  face's plane though outside the solid, was signed a cord diameter deep
  when the pick named the top face, and was thrown through the edge to its
  mirror image; the cord jammed at 30 kN on a 1 N hold.  (2) A contact
  particle's friction coefficient is scaled by tanh(mu delta / 2) /
  (mu tan(delta / 2)), delta the turn between its two segments, so that
  its point contact holds e^(mu delta), the capstan for the cord it stands
  for, instead of a point's (1 + mu tan(delta/2)) / (1 - mu tan(delta/2)):
  that was +0.76 % over e^(mu theta) on a 60 deg edge at mu = 0.3 and
  spacing r / 2, and would be +16 % for a 90 deg turn in one particle, as
  on rung 1.4's lip at 0.3 mm spacing over a 0.18 mm cord radius.  On rung
  1.2's cylinder the scaling is 1e-4 of mu.  Tried and NOT kept: putting
  the turning stretch (known limitations) back into the right-hand side
  from each trial solve, a modified Newton step.  It took the frictionless
  edge's drag from 0.7 % to 0.2 % at 0.05 m/s, but the fixed-point
  iteration diverged where the cord is slack and flailing (rung 1.2's
  540 deg wrap, laid slack, blew up within 10 ms; gated to taut or to
  slipping segments it still did, or ran away); taken from the
  start-of-substep velocity instead (explicit) it blew up a cord pulled
  over the edge at 0.1 m/s.  Rung 1.4 needs it solved properly (a
  converged nonlinear solve, or a smaller substep over tight edges).
  Test note: the ladder's pass for 1.3, "ratio <= e^(mu theta)", is
  attained with equality by a cord without bending stiffness (its centre
  wraps the edge on a circle of its own radius), so a strict inequality on
  a computed ratio passes or fails on rounding and would pass an edge with
  no friction; the test checks the same property - the edge holds the
  capstan's ratio for the bend it makes and no more - as calibration case 1
  does, within 5 %, both sides.  Measured at 0.02 m/s and spacing r / 4:
  means within +0.054 %, every window within +0.53 %; the mass rose at the
  pull's speed within 4e-5.
- 2026-11-02 (rung 1.4): physics model, five changes, found by the first
  fast scene over a sharp edge: a 0.36 mm cord bent 90 deg over a 0.5 mm
  wall's lip, sliding at the saber's 0.44 m/s for 2 s.  At 0.44 m/s a
  particle rounds the edge (the cord's centre wraps it at the cord's
  0.18 mm radius) in six 0.1 ms substeps, so every substep turns the
  segments there by a quarter radian and a particle arrives on or leaves
  the edge every few substeps.  (1) Newton passes: where a cable can touch
  a body, every pass after the first re-linearises the elasticity at the
  last iterate (k_cable_relinearize), slip planes at its end; the axial
  damping there is Kelvin-Voigt on the secant rate of stretch, zero for a
  rigid turn (on the start-of-substep direction it read a quarter-radian
  turn as stretching: 58 N of drag per segment at 0.4 m/s); the
  transverse stiffness in the matrix is floored at 1e-4 EA / l, which
  steers the passes without moving their fixed point.  Linearised once, a
  segment turning by alpha ends L alpha^2 / 2 long: 300 N of phantom
  tension on a 1 N cord.  (2) Slip friction is a tangential damper, mu N /
  |slide| from the last pass (the iteratively reweighted form of Coulomb's
  dissipation): it has no stick / slip states to flip within a substep and
  can only take energy out; a slipping particle sticks at the end of a
  substep in which its slide stopped (< 0.1 nm), and a contact arriving
  sliding starts as a slip.  Before: a pass's unconverged iterate reversed
  a slide, stuck a particle the cord was dragging at 0.44 m/s, the next
  pass released a neighbour, it fell microns into the edge, and the cord
  blew up (1e5 N) within 0.35 s at dt 1e-4 and within 0.5 s at 2.5e-5.
  (3) Contact decisions start at the third pass (the first two iterates
  still carry the turning stretch: a corner particle read N < 0 from one,
  was released, fell 45 um into the edge and was thrown out at 200 N); no
  release in the last two passes; a free particle whose iterate enters a
  body is caught at once (k_contact_catch); a released particle re-held in
  the same substep keeps its friction (held frictionless, as rung 1.2 had
  it, the corner's re-held particles took a third of the edge's friction
  away: 1.32-1.46 against e^(0.3 pi/2) = 1.60).  (4) Friction's normal-load
  cap and the turn scaling of mu (rung 1.3) use the iterate's tensions and
  directions, not the start's: the start's lagged an arriving particle's
  turn and cut its friction, and never the leaving one's - a bias that
  grew with speed.  (5) The cable solve is a partitioned block-tridiagonal
  elimination (chunks of 64 particles in parallel, then the separators'
  reduced system), exact like the serial Thomas solve, which cost 16 ms a
  substep at 1500 particles.  Tried and not kept: Coulomb linearised about
  the last slide's direction (blew up within 3 ms on a slow slack start),
  warm-starting the Newton passes from the last substep's increment (blew
  up), smaller substeps on the old scheme (2.5e-5 held 0.44 m/s for 0.07 s,
  the ratio 3-5 % low, then blew up).  Scene: the lip is a wedge of 80 deg
  (wall_prism), so both runs clear their faces by 5 deg - a square lip
  under a 90 deg bend lays both runs along its faces, contacts with no load
  - and spacing is the cord's radius (a chord can then never span the
  corner: it would be sqrt(2) r long); `friction_iterations` 8.  Test
  note: tensions are read through a window of eight periods of the mass
  bouncing on the hanging run (155 ms), the slowest load-cell mode here,
  and the wrong side of the wall is checked after every substep.  Result,
  mu 0.1 and 0.3, 2 s at 0.44 m/s: no particle ever behind both faces of
  the lip; ratio / e^(mu pi/2) +2.1 % and +2.4 % in every window (the
  damping's drag, known limitations); bend 90.0 deg; 9.4 ms a substep at
  5400 particles, 4 minutes a run.  Rung 1.1 now runs Newton passes too
  (25.6 s -> 43 s); rungs 1.2 and 1.3 are faster (partitioned solve).
- 2026-11-03 (rung 1.5): physics model, one change, found by the first
  scene with a particle larger than its neighbours' spacing and a contact
  that is not one point: a 2d knot bead (0.72 mm, one particle of a
  0.36 mm cord at 0.3 mm spacing) pulled against a 1.2d hole in a fixed
  plate.  The bead touches the hole's whole rim at once; the contact held
  it to the tangent plane of the one rim edge the float32 query picked
  (37 deg off the hole's axis), the cord's pull slid it along that plane
  into the opposite rim, the refresh pushed it out of that one, and the
  segment under the bead read 30 - 700 N on a 2 N cord until it blew up at
  landing.  Change: a contact query (contact_query) gathers every feature
  of the body within 20 % of the closest distance (BVH box query, float32,
  each edge and vertex counted once by weighting it 1 / the faces sharing
  it); if two of their directions differ by more than 45 deg and they
  share a side (weighted mean at least 0.3 long), the particle is SEATED:
  its plane's normal is their mean, weighted 1 at the closest distance to
  0 at the band's edge, and its depth the move along that normal that
  clears all of them.  Centred over a round hole that is the hole's axis.
  A convex surface never qualifies (a neighbouring facet's edge is at most
  34 deg off within the band), so every cord on a cylinder, an edge or a
  lip gets the closest feature exactly as before.  Tried and not kept: a
  2 % band (the normal swung from the axis to 30 deg over a few microns of
  offset; the cord's pull threw the bead off the seat); counting each
  edge and vertex from one 'owner' face (the owner's own closest point is
  often elsewhere: 63 of 64 rim corners went uncounted and tilted a
  centred bead's seat by 0.7 deg); the features' signed distances (a
  face's pseudo-normal sign is right only for the mesh's closest feature:
  a cord particle on the hole's axis was given a seat 1.6 m deep); the
  gathering in float64 (1.5 ms per particle query at the 3090 Ti's 1/64
  float64 rate: the knot scene ran 10x slower; float32 on the BVH's own
  vertices costs ~1.5x).  The refresh and the catch query the seat only
  for the body they chose, after the closest feature found a contact.
  The bead's radius is the particle's own (`rad`), already in every face
  query and landing point; that its neighbours lie inside its sphere
  matters to nothing, since cable particles do not collide with each
  other.  Monitors: involve/monitors.py, edge-triggered events {t,
  monitor, cable, body, detail} from solver states, and events.csv.
  `knot_through` fires when the bead's centre crosses the plane its knot's
  `hole` names, not when its arc position passes the cord's crossing of
  the plate: once a bead is through, the cord near it (its tail) may not
  cross the plate at all, so the arc-position test has nothing to compare
  with exactly when it matters, and a bead reaches the far side of a holed
  plate's plane only through the hole or round the plate, both failures to
  hold.  Scene: the bead hangs under the plate and is pulled up through it
  (laid the other way, the tail stood on the bead as a column, buckled onto
  the plate and threw it), the pulled run leaning 1 deg so the seat is
  loaded off its axis (3 deg would route the cord through the hole's wall
  at t = 0).  Result: 1.2d holds, the pulled run at 120.24 N through the
  dwell (the pull's stretch alone: 120.00 N; the bead seats 6.4 um off the
  axis and 4.7 um lower on the rim's near side), knot_through silent; 3d
  passes, knot_through fires once at the substep the bead's centre
  crossed, the pulled run never above 1.5e-4 N.
- 2026-11-03 (rung 1.5, revised after review): physics model, the seat
  changed from a plane to a hold.  The review ran the rung's scene with
  only the hole changed: at 1.3d (a hole the bead does not fit) the dwell
  carried 92 N, under the 100 N hold; at 1.5d 80 N, the bead thrown 1 -
  1.4 mm off the axis as it landed and 35 kN on a segment beside it; at
  1.8d the run blew up and knot_through reported a pass-through that
  cannot happen.  The entry above was validated at 1.2d only.  Cause,
  traced substep by substep at 1.5d: the bead lands 95 um off the axis
  (the 1 deg lean), touches the near side of the rim and slides in on the
  seat's plane; near the centre that plane's normal - the band-weighted
  mean - turns with the bead's offset at about h sin h / (0.2 R_b) per
  metre (h the seat's half-angle asin(R_h / R_b)), and since the plane is
  placed from the last pass's iterate, the turn acts on the bead as an
  explicit lateral spring N |dn/dp| against the cord's implicit T / l.
  With N ~ T that iteration diverges once |dn/dp| l passes ~1: 1.2d
  (h 37 deg) sat just inside, 1.3d - 1.8d (40 - 64 deg) outside - the bead
  crossed the centre in 2 - 9 um steps, a segment beside it took hundreds
  of newtons, then the cord blew up.  Tried and not kept: (1) making that
  spring implicit - dn/dp by central differences of the mean, its
  restoring part a tangential stiffness on the bead's block, a Newton step
  on the seat's normal: the lateral iteration settled, but the plane's
  depth (cleared over the features: a sharp cone) and its normal (a
  smoothed bowl) disagreed, and the refresh's push-out stretched the
  tail's first segment to 400 N; (2) a hold tested on the touching cone's
  support in the reaction's own direction only: a fan of directions (a
  bead touching an arc of the near side) has support far beyond its
  extent in that direction, and the bead was held 11 um off the centre on
  a plane tilted 40 deg; (3) capturing a slipping bead when the seat could
  hold its slip reaction: that reaction lies along the slip plane's
  normal, the touching features' mean, always inside their cone - a bead
  15 um off the centre was caught at no load and later broke loose at
  80 mm/s, a one-substep 213 N spike; (4) the seat's mean plane kept as
  the slip plane: the bead still crossed the centre in 9 um steps, 137 N.
  Change: (a) a seat gathers the features the particle TOUCHES: within
  min(20 % of the closest distance, 2 % of its radius) of it (SEAT_TOUCH);
  the 20 % band was wide to smooth the slip plane, which no longer exists;
  (b) a seated particle is HELD (stuck) while its reaction lies in the
  cone the touching features push along, each widened by its friction
  angle atan(mu): seat_holds, the cone's cross-section's support tested in
  32 directions.  A slipping particle is caught in a seat when the seat
  could hold the cord's own pull on it (its segments' tensions and weight)
  with no friction; a stuck one slips when its reaction leaves the
  friction-widened cone; a frictionless seat holds too (its sideways push
  is its features' normals); (c) slip planes are the closest feature's,
  never a seat's mean.  Convex surfaces never gather a seat, so rungs
  0.x - 1.4 are unchanged in kind (ladder below).  Result, the test now
  run at 1.2d, 1.5d, 1.8d and 3d: 1.2d, 1.5d and 1.8d each hold, the
  pulled run at 120.46 / 120.43 / 120.68 N through the dwell (the pull's
  stretch alone 120.00 N), knot_through silent, the bead seated 13.1 /
  8.0 / 7.0 um off the axis and 9.4 / 8.7 / 13.7 um below the derived rest
  height, no segment ever above the dwell's tension; 3d passes,
  knot_through fires once at the substep the bead's centre crossed, no
  segment above 0.04 N.  By hand: 1.3d, 1.4d, 1.6d, 1.7d, 1.9d hold at
  120.4 - 120.6 N, 3 - 13 um off the axis; 1.2d, 1.5d, 1.8d hold at mu 0
  and mu 0.3; 2.2d passes.  The test asserts at every size the hold
  (>= 100 N through the dwell), the seat (within r of the rest height,
  within R_h of the axis) and a bound on every segment (2 x 1.2 x 100 N),
  so a blow-up cannot pass as a hold.  Ladder below: 23 passed, rung 1.4
  at 240 s and 235 s.
- 2026-11-03 (rung 1.7): determinism, calibration case 8, holds with no
  solver change.  Rung 1.3's hole (60 deg, mu 0.3, the run cut to 0.1 s:
  contacts caught on a sharp edge, stuck, let go, sliding; 4000 substeps)
  run from the same scene file by two fresh Solvers in one process: all
  401 frames' every state array (x, v, X, Q, V, W, tension, ctype, cbody,
  reaction, contact depth, the forces on the plate) np.array_equal; by two
  separate processes: the same SHA-256 of the whole trajectory as each
  other and as the first process.  The test's control moves one particle
  by one ulp at t = 0, and that changes x in every frame, so the check can
  see the smallest difference a float64 can make.  Rung 1.5's knot at
  1.2d (the seat, below) checked the same way by hand: identical.  What
  guarantees it - kept true by every change from here, or this rung fails:
  (1) no atomic operation anywhere in the solver's kernels: each thread
  writes only its own particle, sample, chunk or body; (2) every sum
  across threads is fixed-order: the cable forces on a body are summed in
  CHUNKS strided partials, each serial in particle order, then serially
  over the partials (k_reduce_partial, k_reduce_final); body-body contact
  and its patch friction run as one thread in sample order
  (k_body_body_solve, k_body_body_friction, Gauss-Seidel by design); the
  cable solve is an exact elimination over a partition fixed at
  construction (k_chain_*), not an iteration to a tolerance; (3) a fixed
  amount of work per substep - `friction_iterations` passes, no
  convergence test, no host read-back deciding what runs; (4) every
  device array is created by wp.zeros / wp.full / wp.array from host
  data, never wp.empty; (5) the mesh query's order: Warp builds each mesh's
  BVH on the GPU (LBVH: Morton codes, a stable radix sort, bounds as
  min / max, which do not depend on the order threads arrive in), so the
  tree, and with it the order mesh_query_aabb visits faces, is a function
  of the vertices alone - the seat's weighted sums over the features a
  particle touches (contact_query) follow that order; (6) the build on the
  host iterates lists in scene order, materials sorted by name, dicts only
  in insertion order.  Scope: the same scene, GPU, driver and Warp version
  (1.11.1).  A different GPU or a different Warp may compile the kernels
  differently (FMA contraction, libdevice) and is not covered; the CPU
  backend is not covered either.
- 2026-11-03 (rung 2.1): the Atwood machine passes with no solver change.
  Point masses m1 = 0.12 and m2 = 0.10 kg on the ends of rung 1.1's cord
  over rung 1.1's frictionless 4096-gon cylinder (now built by
  level1.pulley_cylinder for both), nothing held: no fixed particle, pin or
  motion table, the cord on the cylinder by its own tension.  Scene: the
  rest-length start is settled for 0.3 s under rung 1.1's velocity decay
  (100 /s), which also damps the rigid motion - the machine leaves the
  settle at its terminal speed a / c with exactly the Atwood tension in the
  cord (m1 (g - c v) = m2 (g + c v)), so switching the damping off changes
  no force and starts no ringing; then 0.4 s undamped.  Test note: the
  ladder's a = g (m1 - m2) / (m1 + m2) and T = 2 m1 m2 g / (m1 + m2) are
  for a massless cord; this cord's mass (lam L, 0.2 % of the masses) and
  weight (lam g (L1 - L2), growing with the travel) move them by 0.2 -
  0.4 %, a third of the 1 % tolerance, so the test compares with both kept
  (level2.atwood: the travel a cosh, the tension of each side the weight
  less the inertia of what hangs below its read point) - the same
  property, derived exactly - and prints the massless figures too.
  Tension is held to 1 % both through the load-cell window (8 periods of
  the masses' 85 Hz mode) and raw per substep.  Result: acceleration of
  either mass within 3.5e-5 of the derived (massless formula -2.6e-4);
  tension at equal heights, windowed, within 1.1e-4 on both sides, raw
  within 5.5e-3 (known limitations: the arrival kicks' resonance); 22 s.
  By hand at m1 = 0.15, m2 = 0.05 (a = 4.9 m/s^2, 1.2 m/s by the end):
  acceleration within 2e-5, tension windowed 6e-4, raw 7.5e-3.
- 2026-11-03 (rung 2.2): the Atwood machine at the 1e6 mass ratio passes
  with no solver change; the scene runs at theta = 1.  Rung 2.1's machine
  (cylinder, 0.3 m drop, 0.3 s settle, 0.4 s run) with m1 = 100 g, m2 =
  90 g on rung 0.5's Spectra-like cord (0.36 mm, 485 kg/m^3, EA 6 kN, 0.3 mm
  spacing): 15 ug a particle, 6.7e6 times lighter than m1, 2212 particles
  (level2.atwood_light).  At the default theta = 0.5 the cord blew up in the
  settle, at 0.1 s: the particle at the tangent point where the cord leaves
  the cylinder - the surface falls away from the vertical run as
  z^2 / 2R, nanometres - was released and caught every few substeps with
  almost no reaction either way, the trapezoidal rule leaves its transverse
  mode (omega dt ~ 60 on 3 kN/m of geometric stiffness) undamped, and the
  switching kicks grew (0.05 -> 0.12 m/s at that particle) until the cord
  went (1e5 N).  Rung 2.1's 50x heavier particles never did.  The heavy
  ends were not the problem: the exact block-tridiagonal solve converged
  with them at 0.75 and at 1.  Implicit Euler integrates the uniformly
  accelerated machine exactly and damps only its ringing, so the scene
  sets theta = 1, as rungs 1.2 - 1.4 do (known limitations: cables that
  can touch a body).  Not kept as a solver default change: rungs 1.1 and
  2.1 pass at 0.5 and were validated there.  Result: acceleration of
  either mass within 1.1e-4 of the derived value; tension at equal heights,
  windowed (8 periods of the 70 Hz axial mode, 115 ms), within 8.8e-6,
  raw per substep within 1.4e-4; 29 s.  By hand: m2 = 50 g (a = 3.3 m/s^2,
  1.3 m/s): acceleration within 5.2e-5, tension windowed 2.5e-4, raw
  1.7e-2 (known limitations: the arrival kicks' resonance; this rung's
  tolerance is met at its own scene, 10:9); drop 0.6 m (4212 particles):
  acceleration 1.1e-4, tension windowed 6.7e-6, raw 1.4e-4, 37 s.
- 2026-11-03 (rung 2.3): physics model, three changes, found by the first
  scene in which a MOVING body takes a cable's load through a seat: a free
  22 g steel bobbin (level2.hang: a round block whose 1.2d neck opens into
  a counterbore) hung from rung 2.2's 0.36 mm Spectra-like cord by a 2d
  knot bead under the neck, the cord's top end fixed 0.1 m above; no pin,
  no joint.  (1) A particle that ARRIVES in a seat (a free one caught by
  the refresh's speculative entry or push-out, or by k_contact_catch,
  where contact_query gathers a seat) starts STUCK at the seat's landing
  point, not slipping: as a slip it was held to one rim edge's plane, and
  with the body coming down onto it at 20 mm/s it slid along that plane
  into the other rim edges; the refresh pushed it back out by 3.4 um, a
  jump no force accounts for, read as 68 N on the segment above the bead
  under a 0.2 N body.  Whether the seat keeps it is seat_holds' question
  from the next solve, as for any stuck seated particle.  (2) A contact
  the refresh releases (its final reaction pulls) stays free for the next
  substep: it was held ON the surface, so its depth is rounding (7e-17 m),
  and the push-out branch caught it again at once, every substep - the
  cord's tail, flung up against the counterbore's ceiling, hung there
  glued against gravity, its weight released and re-held each refresh.
  With the default four friction passes no release happens inside the
  passes (known limitations), so the refresh's was the only one; if the
  next solve carries the particle back in, k_contact_catch holds it.
  (3) A particle stuck in a seat since the last substep is not re-projected
  by the refresh: the seat's depth is gathered in float32 (4e-10 m on this
  16 mm body), and re-placed by it every substep the bead put +-2.6 % of
  the hung weight of noise into the 0.3 mm segment above it (EA / l0 =
  2e7 N/m), while every other segment read the weight exactly.  A stuck
  particle lands exactly on its body point wherever the body moves, so
  nothing needs re-placing.  Also seat_holds computes its 32 directions'
  cosines and sines once per call, not per face (1.8 ms -> 1 ms for a bead
  on a 64-gon rim; the same values).  The explicit coupling (step 5 of
  the solver: the bead's reaction to the body in the next substep) needed
  no change for this body: the bounce on the cord's 6e4 N/m runs at
  omega dt = 0.83 at the scene's 0.5 ms substep (but see the guard
  below: lighter bodies diverge).  Scene: the cord is laid at its rest length,
  leaning 2 deg, and the body along it with its shoulder on the bead, so
  the run starts with the body dropping its stretch and the whole hang
  swinging; settled by velocity damping of twice the swing's angular
  frequency over 1.5 s (`damping_until`), then 10 s undamped.  The task
  asked for a start 'slightly below the rest height'; with the cord laid
  at rest length (a scene's polyline is its rest length) the body can only
  start at or above it, so the start is the stretch above.  A start that
  drops the body onto the cord from a gap is a known limitation above.
  Test: the stretch of the cord, top to bead, within 1 % of the derived
  stretch; the bead within a cord radius of its seat (rung 1.5's
  tolerance) and the centre of mass below it within the same; the tension
  above the knot m g (plus the bead's and the tail's weight, 1e-6 of it)
  within 1 % every substep of the undamped run, below it the tail's
  weight within 1 % of m g; over the last second the centre of mass moves
  less than a particle spacing and the body turns less than 1 deg.
  Result: tension above the knot within 6.4e-8 of the derived value, below
  it exact to 4 digits; stretch 3.584 um, error under 0.1 nm; bead 3 nm
  off its seat; centre of mass 3.3 nm from the derived height; last
  second 64 nm of residual swing, 3.6e-5 deg; peak segment 0.42 N (the
  dropped stretch's 2 m g = 0.43 N); 164 s.
- 2026-11-03 (rung 2.3, review): a guard on the explicit cable-to-body
  coupling.  The review's spot check hung rung 2.3's bobbin in aluminium
  on a 6 mm radius (3.74 g): at the scene's 0.5 ms its bounce on the cord
  runs at omega dt = sqrt(EA / length / m) dt = 2.0, and within 12 ms the
  segment above the bead read 40 N against 0.037 N and the body fell 170 m
  - silently.  Step 5 is symplectic Euler on the body against the cord's
  axial spring (the cable's implicit solve makes a light cord a
  quasi-static spring EA / L on the body's time scale), stable for omega dt
  under 2 in theory and measured to diverge from ~1.75 (1.70 holds, 1.78
  fails; 1.90 fails with beta_damping 0 too).  Built: (1) the solver
  measures, every substep after the forces are summed, each moving body's
  omega dt on the cords it holds (k_coupling_stiffness: for every particle
  passing force to a free, slide or hinge body, EA / the rest length of
  the free run either side of it to the next particle held by something
  else - a fixed particle, a pin, a contact on another body; a run back to
  the same body or to the cable's free end counts nothing - times the
  body's generalized inverse mass along the run at the particle; summed
  per body in fixed order, omega dt = dt sqrt(sum)), and raises
  CouplingUnstable at COUPLING_LIMIT = 1.4, 80 % of the measured edge,
  with the substep that would pass.  A raise rather than a monitor event:
  past the limit the run is not a result, and an event in a list can go
  unread.  The host reads one value per body each substep (1 - 2 % of
  rung 2.3's substep).  (2) level2.hang refuses a scene over the same
  limit (check_coupling False builds it anyway, for the guard's test).
  (3) Rung 2.3's test runs a second body, the 3.74 g one, at 0.3 ms
  (omega dt 1.2), the full 1.5 s settle and 10 s run; both cases check the
  guard's measure against the scene's derived omega dt within 2 %; a third
  test builds a 2.77 g body at 0.5 ms (omega dt 2.33) and requires the
  solver to raise before any segment exceeds rung 2.3's 4 m g bound.  Not
  built: an implicit coupling (the body's mass in the cable solve, or an
  added mass K dt^2 along the cord, which is stable at any omega dt but
  slows the body's motion along the cord by 1 + (omega dt)^2 in inertia);
  until then a light body on a stiff cord needs its substep
  (known limitations).  Result: the guard reads both hang cases' derived
  omega dt to 4 digits (0.8273, 1.2017) and the refused case's (2.3270),
  raising at the first substep with no segment loaded; the 3.74 g body
  hangs with the tension above the knot within 5.5e-8 of m g, the stretch
  0.612 um to 0.1 nm, the last second 69 nm and 3.9e-5 deg; 278 s (the
  steel case unchanged, 167 s).
- 2026-11-03 (rung 2.4): calibration case 3 passes at a fleet of 10 deg;
  at the saber's 38 deg the ladder's pass is physically wrong, and the
  test checks the same property as the physics has it.  Scene: mk2's
  groove (0.5 mm pitch, a 0.21 mm cutter 0.2 mm deep: 0.08 mm crests) cut
  as a helical ribbon on a 12.5 mm winding radius (level2.grooved_drum,
  1024 columns, watertight), a DRIVEN body turned three turns by an angle
  drive at the rate that moves the helix past the take-off at 0.44 m/s;
  mk2's 0.36 mm Spectra-like cord pinned in the groove (the anchor's pin,
  its ratio reported), wound three and a half turns, led off downward over
  the empty grooves to a fixed fairlead ring 20 mm along the tangent and on
  to a 50 g mass; mu 0.1.  Scene format: `Cable.pretension`, the tension a
  cord is laid at (rest lengths shortened by T / EA); `Body.grooves` read
  by the new `cable_off_groove` monitor (involve/monitors.py: a touching
  particle further than half a pitch along the axis from its groove's
  centre line, or in another turn, the helix coordinate unwrapped along
  the cable from the pin's turn).  Physics model, one change: a
  pretensioned cable starts in its contacts (k_lay_contacts: particles
  laid within LAY_TOUCH = 1 um of a body are stuck contacts on it, placed
  on the surface, and the rest lengths are then set from those positions).
  Started free, the wound cord fell inward under its tension in the first
  solve (4 um for a 15 ug particle at 0.1 ms), was caught slipping with no
  friction yet, and slid round the drum toward its load: 0.49 N fell to
  0.06 N in one substep and the cord blew up within 5 ms.  Cables laid at
  rest length (every rung before) are untouched.  The route itself must be
  a taut cord's path (known limitations): the scene relaxes its take-off
  to the shortest path clear of the groove (taut_lay), a frictionless
  equilibrium.  Result at 10 deg (mk2's max_fleet_lock_deg; the fleet
  rises from 5.8 deg as the take-off walks 1.5 mm up the drum): payout at
  the groove (the cord's material coordinate crossing a fixed half-plane
  in the wound cord, times its strain) within -2.7e-5 of n sqrt((2 pi
  r)^2 + p^2), r the resting radius in the meshed groove (12.500896 mm);
  the mass's descent within 9.3e-5 of the payout of the payout less the run's
  lengthening (0.22 mm); cable_off_groove silent, the furthest touch 131 um
  from the groove's centre (the take-off over the ridge's corner); pin
  ratio at the end 1.035 (the decelerating ramp's 0.70 N is left stuck in
  the wound cord near the take-off), inside the half turn's e^(+-mu pi);
  peak segment 1.33 N (2.7 W); 91 s.  The 38 deg finding: the corner of
  the ridge a cord leaves its groove over is an edge along the groove, and
  a cord turned over an edge keeps its angle to it (frictionless; with
  friction, within mu N of it), so a cord can leave a groove for a run at
  fleet phi only by turning against the groove's lower flank first, and
  with this groove's 0.03 mm of play and 0.02 mm of straight wall that
  holds only to a shallow fleet.  The shortest path from the groove to a
  fairlead (taut_lay, by bisection) leaves the groove cleanly up to 11.6
  deg; beyond it climbs straight out and runs diagonally over the crests
  (at 38 deg, over ten of them).  So at 38 deg 'cable_off_groove silent'
  cannot hold, and test_2_4_fleet_sweep swings the fairlead on a driven arm
  from 10 deg to 38 deg during the payout: the monitor is silent below the
  derived 11.6 deg (in fact up to 14.5 deg: friction holds a little more)
  and fires at 14.5 deg, a particle on the crest of its own ridge (zeta
  -252 um); 76 s.  For mk2 (not changed here; its GOAL.md is its own):
  params.csv's max_fleet_deg 40 'deep grooves; check on the prototype' -
  Involve says a 0.2 mm groove on a 12.5 mm drum holds a cord to ~12 - 15
  deg, so mk2's collapsed 38 deg fleet throws its strings out of their
  grooves.  Not built: the `pin_ratio` monitor (the test reports the
  ratio), `cable_climb` (rung 2.5).
- 2026-11-03 (rung 2.5): `cable_climb`, and the two wrong drums that make
  it fire.  Both are rung 2.4's drum, cord, 50 g load and 0.44 m/s
  (level2.drum).  (a) The zone cut short (cut_turns 3 of the 6 its turns
  need): the groove cut from the zone's lower end, the barrel above it
  plain at the crest's radius (grooved_drum plain_top), the cord wound
  as the full zone would hold it - the turns above the cut continue the
  helix on the plain barrel, and leave it over the groove end's corner by
  the taut path, an 11 deg turn and a 2.4 mm chord to the groove floor.
  Paying out walks the take-off up the groove to the helix's end, onto
  the plain barrel, which cannot hold it against the fleet (10 deg
  against atan(mu) = 5.7 deg): the take-off slides back across the helix,
  against the pitch, a pitch down into the empty turn it just left.  (b)
  The hand reversed: the groove cut left-handed (the drum mirrored along
  its axis), the cord wound in it from the pin with the sense the
  rotation pays out (so the pin is at the zone's lower end and the wraps
  climb to the take-off), the fairlead where the design puts it, below:
  on the wraps' side.  The run leaves tangentially and rises s^2 / 2r off
  the drum, so it lies on the wrap a pitch below once the fleet passes
  fleet_touch (from the lay, by bisection: 9.6 deg; ~atan(p / sqrt(2 r
  d))).  At rung 2.4's fixed 10 deg it only grazes (13 um inside a
  diameter at the start), and the fleet falls as the take-off walks
  toward the fairlead, so (b) runs as rung 2.4's sweep (6 -> 38 deg)
  with the hand reversed.  Built: the monitor (monitors.py), two clauses.
  (1) A wrap crossing onto a previous wrap: segments of the cable near
  the body (touching it or within the groove's radius + 2 d of the axis),
  more than half a turn apart in rest length, closer than one diameter,
  segment to segment.  The ladder's first definition - a drum-wound
  segment at more than the winding radius plus a diameter - cannot fire
  in a solver with no cable-cable contact (known limitations): a cord
  meeting its own wrap passes through it.  The touch is the same event
  seen when the lift would begin.  (2) A take-off moving against the
  groove's pitch: the take-off's axial offset from its groove's centre
  line (in the turns cable_off_groove counts from the pin) lagging the
  axial walk the groove carries it on (by the change in wound angle since
  the first check: toward the pin when paying out, away when winding in)
  by more than half a pitch.  A take-off ahead of its walk is clause 1's
  (onto the wraps of a reversed hand) or cable_off_groove's.  In rung
  2.4's right-handed payout the take-off's lag is that of leaving over
  the ridge behind it (131 um at 10 deg, inside the half pitch), and in
  its sweep past 14.5 deg clause 2 fires with cable_off_groove (the same
  particle, the same check).  Tests: test_2_5_climb_short - clause 2
  fires at 0.5627 turns, the derived earliest (the transition's tangent
  point reaching the take-off's) 0.5529, the take-off on the barrel
  (12.730 mm, R_out) 281 um behind its walk; 10 ms later the payout is
  +1.17e-2 (+571 um) over the helix's for the angle turned, the dropping
  wrap freeing its 1.4 mm a turn; the run stops there (known
  limitations: the slack snap that follows; the substep halved, 50 us).
  test_2_5_climb_hand - clause 1 fires at a fleet of 11.47 deg, over the
  frictionless lay's 9.60 (friction holds the take-off in its groove a
  little longer, as rung 2.4's 11.6 deg became 14.5), the run 0.3598 mm
  from the wrap below; the payout 20 ms later -4.4e-5 of the helix's (the
  cord still in its groove; a real cord lifted onto the wrap would pay out
  at its larger radius, which Involve does not simulate).  Rung 2.4's
  drum test asserts cable_climb silent: the closest approach of wraps half
  a turn apart stays a pitch, the take-off's lag inside the half pitch.
  For mk2 (not changed here): a reversed hand on the blade-string barrel
  puts the fairlead on the wraps' side, and the saber's 38 deg fleet is
  far over fleet_touch; a zone cut short of its turns throws the take-off
  back off the plain barrel at any fleet over atan(mu).
- 2026-11-03 (rung 2.6): stick-slip passes with no solver change; the
  scene needed two things found on the way (known limitations).  Scene
  (level2.stick_slip): level 0's 2 m plane and 50 mm cube (1000 kg/m^3,
  mu 0.3), the cube holed along the pull through its centre (holed_block:
  a 1.2d neck, a 3 mm counterbore); mk2's 0.36 mm Spectra-like cord pinned
  on a plain 10 mm DRIVEN drum (the anchor, its ratio reported), half a
  turn round it at mu 0.1, 0.1 m level to the neck and a 2d knot bead in
  the counterbore - a knot, not a pin, because the cable's force reaches a
  body only through particles attached to or touching it and the ladder
  allows a pin only at the drum's anchor; the bead on the seat is rung
  2.3's emergent attachment, here on a body that slides.  The drum winds
  in at 25 um/s after a minimum-jerk ramp: Coulomb friction here has no
  static / dynamic difference, so the block breaks away with no excess
  force and then slides with an undamped ripple of v sqrt(k m) on the
  cord (0.6 % of mu N at that speed, 28 % at 1 mm/s; measured 0.2 %).
  The cord is laid at a quarter of mu N (pretension): laid slack, the bead
  fell off its seat and was caught again at 10 ms with 2.2 N (6 mu N) on
  the segment behind it.  (1) First built with end faces fanned to points
  along the cube's edges, the cube's bottom was 34 slivers and it never
  stopped bouncing on the plane (period 2, the normal impulse 0.4 / 2.0 x
  m g), so the patch friction held only 0.4 mu m g every other substep and
  the block crept after the drum at T = 0.165 N = 0.45 mu N; with a
  two-triangle bottom it rests still.  (2) Stuck, the cube pitches on its
  bottom face (the sweeps' finite stiffness, ~5e-6 rad/N), which moves its
  centre of mass ~40 nm before the break while the face stays put, so the
  test detects motion at the contact (the bottom centre's material point
  moved 1 nm), not at the centre of mass.  Coupling guard: omega dt 0.069
  at 0.1 ms.  Result: stuck to 22 pm while T < 0.98 mu N; break-away at
  T = mu N +0.25 % (the force the block took, +0.28 %); steady sliding,
  every substep over 37 periods of the 110 Hz bounce, within 0.22 %, the
  mean -7e-6; the slide's mean speed the drum's within 5e-4; the pin's
  ratio 0.76 - 0.77 inside e^(-+0.1 pi); 67 s.
- 2026-11-03 (rung 2.7): the 2:1 tackle passes with no solver change.
  Scene (level2.tackle): rung 1.1's 4096-gon 20 mm cylinder as a SLIDE
  body on a vertical axis, 200 g (W 1.962 N; mass, com and inertia given,
  the mesh only its surface), hanging in the bight of rung 1.1's 1 mm cord
  (EA 1e4, 1 mm spacing): the dead end a fixed particle 0.3 m above the
  block on -x, the half wrap under it, the pulled end 0.3 m above on +x, a
  fixed particle a `motion` table lifts (still through a 0.3 s settle, a
  0.1 s minimum-jerk velocity ramp, then 20 mm/s for 0.4 s) - the
  ladder's "or a prescribed pulled end", a calibration input like rung
  1.1's.  The sheave cannot turn (a slide body never rotates), so the
  cord slides round it: a sheave turning on its axle would carry the cord
  without slip and give equal tensions at any mu, not the property asked
  for.  The cord is laid at W / 2 (pretension), its wrap starting in its
  contacts.  Test note: the ladder's T = W / 2 is for a massless cord; the
  test keeps the half wrap of cord the block carries (lam pi Rc, 2.4e-4
  of the block) and reads each strand 5 d above its tangent point, less
  lam g h; the speed is the least-squares slope of the block's height on
  the pulled end's, against (1 + e_d) / (2 + e_d + e_p), a half moved by
  the strands' strain difference.  Tensions through a window of eight
  periods of the block's 92 Hz bounce on the strands.  Coupling guard
  omega dt 0.058 at 0.1 ms.  Result, steady run (ten bounce periods after
  the ramp to the end): frictionless, speed ratio -1.2e-6 off the derived
  half, both strands within 3.3e-5 of the derived tension in every window
  (+2.5e-4 over the plain W / 2), raw per substep within 4.3e-4; at mu
  0.1, speed ratio +1.8e-6, strand ratio 1.3689 - 1.3691 against
  e^(0.1 pi) = 1.36911 (worst 1.3e-4), the sum within 7.1e-4 of the
  carried weight, raw per substep within 1.9 % (the slide's arrival
  kicks, centred on the derived values); 28 s each.
- 2026-11-03 (rung 2.8): the tackle round a tube's collar in a slot.
  Physics model, one change: a seat's touches are only features the
  particle can rest against (solver.seat_hit's `touch`).  Scene
  (level2.collar_tackle): rung 2.7's tackle, _tackle shared, the pulley
  now a short tube (slotted_collar: a revolve, 4096 flats, watertight;
  bore 6.6 mm, 10 mm long - mk2's B relief and collar_length) whose 10 mm
  collar has a rectangular slot 2d wide and 2d deep cut round it, the
  slot's floor (9.28 mm) the half-round the cord turns on; mk2's 0.36 mm
  Spectra-like cord (rung 2.2's, 0.3 mm spacing), 200 g, 20 mm/s.  Two
  lays: "centred" (rung 2.7's, both strands in the slot's mid-plane) and
  "lean": the pulled end swung 10 mm past the slot's band across the
  turn's plane over the settle (a `motion` table, minimum jerk), so the
  pulled strand draws the wrap onto one wall and leans 1.9 deg off the
  plane for the whole stroke - the case where the slot, not the lay,
  keeps the loop on the collar.  Centred passes with the solver as it
  was (nothing reaches a wall: the cord stays within 0.3 um of the
  mid-plane).  Leaning did not: (1) the touch band (SEAT_TOUCH r of the
  closest) took in the neighbouring facets' edges and vertices up to
  ~0.2 r from the foot point on the flat floor and wall, directions 0.2
  rad off their normals, and in the corner that fan is a cone ALONG the
  groove, which seat_holds read as friction: frictionless, the corner's
  particles stuck and released by turns, the strands differed by 18 - 28 %
  and the ratio read 1.18 - 1.28 against 1.  Fixed: an edge or vertex hit
  counts only where the direction to the particle lies in that feature's
  cone of normals (tested against its pseudo-normal, SEAT_FEATURE_EPS
  1e-5 on the cosine), which a flat edge's neighbours fail and a rim's
  edges (90 deg cones) pass; it can only take seats away, so rungs whose
  particles were never seated are unchanged bit for bit (rung 2.8's
  centred measures are identical to 10 digits).  (2) Laid on the wall at
  the start, a straight leaning strand cuts the wall below the rim (the
  strand must stay in the slot for the ~3.8 mm it takes to clear it): the
  lay started inside the body and blew up in a substep - a scene error,
  hence the swing.  (3) Swung over half the settle, the frictionless wrap
  struck the wall at ~7 mm/s, 62 N for one substep (known limitations);
  over the whole settle, 1.02 N.  The answer: rung 2.7's, plus the lean:
  T_dead + e^(mu a) T_pull cos a = the carried weight (the strand turns
  through a over the rim's edge, a capstan there; the tensions are read
  in the slot), the speed cos a (1 + e_d) / ((1 + e_p) + cos a (1 + e_d)).
  Test: the ladder's ratios as 2.7 (check_tackle) and, every substep, no
  particle in the slot past the band (slot_width / 2 - r from the
  mid-plane, plus the penetration target; centred, no particle anywhere),
  none below the floor, every particle below the axis on the floor within
  1 um and their count the half wrap's within two; leaning, also the
  pulled strand drawn more than a diameter past the band above the rim
  and the cord in the slot on the wall (within 1 um) at some substep of
  the stroke.  Coupling guard omega dt 0.0447 at 0.1 ms.  Result
  (steady run, as rung 2.7's): centred, frictionless, speed +2e-11 off
  the derived, strands within 9.4e-6 in every window, the cord within
  0.28 um of the mid-plane; at mu 0.1, speed -5.5e-6, strand ratio
  1.36907 - 1.36909 against e^(0.1 pi) = 1.36911 (2.6e-5), sum 4.3e-4.
  Leaning, frictionless, speed -3.2e-7, strands within 5.6e-5 of the
  derived (+2.8e-4 over the plain W / 2), ratio 1 within 2.5e-5; at mu
  0.1, speed -3.1e-5, strands within 7.6e-4 (with the rim's e^(mu a)),
  ratio 1.36879 - 1.36887 (2.3e-4), sum 1.6e-3; the cord in the slot on
  the wall at 180.0000 um (the band's edge) and never past it, the pulled
  strand 10.18 mm off the plane above the rim.  Every case: the floor
  never entered (closest 2 nm inside floor + r), 99 - 100 particles below
  the axis (the half wrap's 99.1) within 3.6 nm of the floor, peak
  segment 1.19 N.  Without the touch fix the frictionless lean read
  12 % off on both strands.  Four cases, 213 s.
- 2026-11-03 (rung 3.1): a tube in a tube on a slide joint.  Scene
  format and physics model, three changes.  (1) A slide joint may have
  lateral PLAY (Body.play, m, default 0; Body.joint_point, a point on the
  joint's line, default the initial com).  A rigid slide (play 0, as
  before, bit for bit) moves its body only along the axis and so takes
  every load across it itself: its generalized inverse mass across the
  axis is zero, a contact on it there is skipped, and a tube on such a
  joint in a bore would slide with no normal load and no friction at any
  tilt - the joint quietly carrying what the bore should.  With play > 0
  the joint holds the body's rotation only and keeps its com within
  `play` of the line (a limit applied after the contacts, its move
  reported each substep as state "joint_clamp"): inside the play the body
  translates freely, so its weight across the axis is carried by
  body-body contact and the friction along the axis is that contact's
  mu N.  Rung 3.1's scene sets the play to twice the clearance about the
  bore's axis, so the bore stops the tube first, and the test checks the
  limit never acts.  Still tier 1 (prescribed: coaxial, no rotation); the
  play is a joint's property, it names no surface.  (2) The body-body
  normal sweeps are PROJECTED on each sample's accumulated impulse: a
  sample the later ones lifted clear gives its push back, down to zero.
  Push-only, the first samples visited carried the load and pushed along
  their own normals; on a curved contact (a tube on the low side of a
  bore: samples either side of the contact line, normals leaning +-1.4 and
  2.8 deg round the bore) the first ones in sample order all leaned the
  same way, every substep, and walked the tube round the bore at 0.096 of
  its slide along the axis.  The patch friction resists that sideways slip
  out of the same mu Lam, so the axial friction fell short: near the
  friction angle (2 % over atan(mu), mu 0.3), the 0.1 s slide came out
  5.1 % long (axial friction 0.5 % short), 1.5 um walked sideways.
  Projected, at 8 sweeps the walk is 6e-11 m in 0.1 s (4 sweeps: 0.33 um)
  and the slide within 0.1 %.  Tried and not kept: alternating the sweeps'
  direction (symmetric Gauss-Seidel) - alone it changed nothing (the first
  sweep cleared every sample), with the projection it converged slower (8
  sweeps still walked 0.03 of the slide, 15 nm deep).  Rungs 0.4 and 2.6
  (a block on a plane) pass with it.  (3) Cost: the sweeps are one GPU
  thread's float64 work, and projected sweeps keep revisiting the samples
  they have pushed, so rung 0.4's block ran at 1.9x its recorded time
  (0.95 -> 1.84 ms a substep).  Three things bring it back: the sweeps
  visit only the samples in contact, listed in sample order by chunked
  counts and one fixed-order pass (k_contact_list; looping over all of the
  tube's 5376 samples cost 0.4 ms a sweep for ~60 touching; a library scan,
  wp.utils.array_scan, cost more than it saved); a fixed or driven body's
  inertia is not formed; and the sweeps stop once one moves no sample by
  more than BB_CONVERGED = 1e-13 m (a millionth of the penetration target;
  the same decision every run).  Rung 0.4 0.91 ms a substep, rung 3.1's
  tube 0.59 ms; rung 3.1's measures identical to the digits printed with
  and without the stop.  Also: the
  patch friction's impulse on each pair is kept (state "bb_friction", and
  "bb_lam" each sample's normal impulse) so a test can read the contact's
  N and friction directly.  Scene (level3.sliding_tube): mk2's B relief
  bore (13.2 mm, 0.9 mm wall, 80 mm long, 1024 flats, fixed) and a C-wall
  (0.7 mm) aluminium tube 20 mm long (mk2's overlap) at radial clearance
  0.05 or 0.1 mm, 1.47 g, its outside sampled at its vertices (256 round
  x 21 rings; the vertices on the circle, so the clearance between samples
  and the bore's flats is the named one, not that less a facet's
  sagitta); gravity tilted by phi from the axis as rung 0.4 tilts its
  plane; tilted, the tube starts at rest on the bore's low side (dropped
  from coaxial it would first fall freely along the axis for the few ms
  it takes to cross the clearance).  Result: (a) on the axis, a = g within
  8e-12, no contact; (b) phi 30 and 60 deg x mu 0.1 and 0.3 at 0.05 mm,
  and 60 deg / 0.3 at 0.1 mm: N from the impulses m g sin(phi) within
  3.4e-8, friction from the impulses mu N within 2e-16, from the motion
  m (g cos(phi) - a) = mu m g sin(phi) within 2.4e-10, the tube on the
  bore at the clearance within 0.17 nm and 1e-20 m sideways, the joint's
  limit never reached; static, 2 % either side of atan(0.3): held to the
  bit below, slid 2.9881e-4 m against 2.9851e-4 m above.  9 s the rung.
- 2026-11-03 (rung 3.2): free tubes with sampled contact, play and
  penetration (calibration case 4).  Rung 3.1's pair (mk2's B relief
  bore, 13.2 mm, 1024 flats; a C-wall aluminium tube 20 mm long) with the
  inner tube a FREE body and gravity across the axis, along -y and then
  +y, each run starting coaxial at rest; clearance 0.05 and 0.2 mm, mu
  0.1.  Passes with one solver change, a measure, not a physics change:
  (1) the penetration is measured at the END of each substep
  (k_body_body_depth: every sample re-queried against the meshes at the
  final poses, state "bb_depth_end").  The detect's depth is the trial's,
  taken on the predicted poses before the contact solve: a tube landing
  at sqrt(2 g c) (31 / 63 mm/s) is 1.8 / 4.0 um into the bore there for
  one substep, which the same substep's solve removes; what a trajectory
  shows, and what the `penetration` event will judge, is the end.
  Cost: one mesh query per sample, in parallel; rungs 0.4 and 3.1 run
  in their recorded times (24.5 s against 24.3; 8.4 against 9.2).  The
  trial depth is still held to the target once the tube has landed
  (then it is one substep's g dt^2, 0.1 um).  (2) Sample density, set
  by the clearance as the GOAL says (level3.sample_columns): two nearly
  conforming surfaces, radii r and r + c, part by c phi^2 / 2 at angle
  phi from their line of contact, so samples dphi apart that straddle it
  let the tube sink c dphi^2 / 8 unseen; within the 1 um target that is
  16 columns at 50 um and 32 at 0.2 mm - the closer the fit, the fewer
  samples.  The mesh's own faceting of the round tube (its flats inside
  the circle by r (1 - cos(pi / N))) needs more, 180, and sets the count:
  the samples are the outside's vertices, 180 x 21 rings = 3780 (rung
  3.1's 256-column tube carried 5376).  Rounded to a multiple of 4 and
  turned half a column (tube_mesh's phase) so a flat, not a vertex, faces
  each of +-y: on a vertex the tube balances and rocks (known
  limitations).  Result, both clearances and both sides: the play, half
  the travel between the rests, c within 2.2e-4 (50 um) and 1.8e-4
  (0.2 mm); each rest within 0.56 nm of the meshes' exact touching
  offset (level3.mesh_rest: c + 11.5 / 36.8 nm); deepest contact at a
  substep's end 0.22 / 0.50 nm; the turn about the axis at rest 5.2e-6
  / 7.7e-6 rad (34 / 50 nm at the surface), at most what rolling in the
  bore accounts for while the landing rocks it; tilt 3e-8 rad; at rest
  by 0.06 / 0.2 s, KE 3e-25 J, the axis still to 2e-13 m over the last
  0.05 s.  No change was needed to the sweeps, the patch friction or the
  free body's integration: a light (1.4 g) free tube in a bore is stable
  at 0.1 ms and 8 sweeps.  Four runs of 0.25 s, 27 s the rung.
- 2026-11-03 (rung 3.3): side load at a lever, tilt (calibration case
  5).  Scene format, two additions; physics model, one change.  Scene
  (level3.tilt_tube): rung 3.2's bore (mk2's 13.2 mm relief, 1024 flats)
  and a free aluminium tube carrying two 3 mm bearing bands (collars at
  its ends, 50 um radial clearance, 180 columns of vertices on the circle,
  rings 1 mm apart), relieved between them by mk2's 0.5 mm chamber gap;
  spans 20 mm (mk2's overlap) and 40 mm; mu 0.1, gravity across the axis;
  a side load of 0.2 N along -y at a point on the axis one span beyond
  the +z band, raised over 0.1 s (minimum jerk) and held; 0.8 s.
  (1) Format: `Body.sample_margin` - a sample is kept only if within that
  of another body at the initial poses (k_sample_near), so the scene does
  not name the bands: proximity picks them (default None, every sample,
  as before).  (2) Format: a load's `point` is in the body's scene frame
  (the mesh's, like a knot's hole); the solver had added it to the com
  as if in the com frame, never exercised until this rung (no scene had a
  load).  (3) Physics: body-body friction per PATCH, a pair's contacts
  grouped by normal (PATCH_ANGLE_DEG 45; up to PATCH_MAX 4 per pair),
  each with its own Lam, centroid, normal, lever arm and friction; pairs
  with several patches solved by Gauss-Seidel passes over them
  (PATCH_PASSES 32, accumulated impulses clamped to each patch's disc mu
  Lam and twist +-mu Lam r, stopped once a pass moves no patch by more
  than BB_CONVERGED).  The one-patch scheme of rung 0.4 put a tube
  bearing at -y on one band and +y on the other in ONE patch whose
  centroid lies inside the bore between them; a spin about the tube's
  axis through it moves both contacts and the centroid not at all, and
  the faceted contacts' torque about the axis (rung 3.2's known
  limitation) spun the tube up to 0.05 rad in 0.3 s, accelerating.  With
  patches, 8 passes still left a residual slip each substep and the 40 mm
  tube crept sideways at an accelerating rate (75 - 145 nm per 0.1 s
  over 0.5 s), at 32 it holds to under a nanometre.  A pair with one
  patch takes the one pass it always did, the same arithmetic in the same
  order (rungs 0.4, 2.6, 3.1, 3.2 have one patch).  Not tried: spatial clustering (connected
  contacts) - the normal is what matters, since one patch is exact for
  coplanar contacts however far apart (a rotation about any in-plane
  axis through the centroid moves them along n only).  Result (8
  sweeps, 0.1 ms): tilt from the quaternion (the axis's angle from the
  bore's) 2c / L +4.6e-3 (20 mm) and +2.0e-3 (40 mm), L the span of the
  bands' outer edges, the edges that bear; against the meshes' exact
  limit (level3.mesh_tilt) +2.7e-3 / +1.3e-3, i.e. both bands 0.14 /
  0.07 um into the bore's flats at the end (the deepest contact at any
  substep's end 0.15 / 0.09 um, target 1 um); the tilt's plane 4.5 /
  3.7 deg off the load's (the landing under gravity turns the tube a
  little, and friction holds it); over the last 0.5 s the bands moved
  0.08 / 0.8 nm; across the axis the band loads balance F + m g within
  1.4e-3, the far band +4.3 % / +2.4 % over the frictionless statics
  (known limitations).  1440 samples (proximity kept exactly the bands'
  vertices); ~20 s a run, 43 s the rung.
- 2026-11-04 (rung 3.4): a collar pulled by a cable until it seats on
  its parent's land.  Physics model, one change: the order of the
  substep.  Scene (level3.collar_seat): mk2's B as the FIXED parent
  (land_tube: its 13.2 mm relief stepping in at the mouth to a 10 mm
  land of the child's tube plus the clearance; 1024 flats) and mk2's C as
  a FREE child (collar_tube: a 12.2 mm tube in C's 0.7 mm wall, 20 mm
  long, its 10 mm base collar of B's relief less the clearance; capped,
  the cap's neck a 1.2d 64-gon; outside rings of 180 columns on the
  circle, 0.1 mm rings across the collar's face; ring_revolve zips rings
  of different counts), 50 um radial clearance at both fits, aluminium,
  2.1 g; mk2's 0.36 mm Spectra-like cord, 60 mm from a fixed end on the
  axis down into the neck to a 2d knot bead under the cap, laid at the
  child's weight; gravity along -z; the end raised on a minimum-jerk
  profile over 0.2 s by the collar's 0.5 mm travel plus the stretch that
  brings the cord to 8 N once seated (near mk2's lock_hub_tension), then
  held 0.05 s.  The collar arrives at 3.5 mm/s.  Samples by proximity
  (sample_margin 1.2 x the travel; the child's own bore, 0.75 mm through
  its wall from the land's bore, is kept out by the margin, checked: at
  1 mm it added 10800 samples that can touch nothing).  (1) Found: seated,
  the cord read 5.43 N against the derived 8.00 - T / (1 + (omega dt)^2),
  omega dt 0.69 the child's bounce on the run.  The explicit coupling
  predicts the child pull dt^2 / m (38 um) into the land each substep; the
  cables were solved on that predicted pose, so the stuck bead's target
  was 38 um nearer the pulled end and its tension EA / L0 x 38 um short,
  and the contacts then took the child back down: the stop held it at the
  fixed point of F' = T - (omega dt)^2 F, the bead 25.8 um off its seat on
  the body.  Changed: body-body contact (detect, sweeps, patch friction,
  end depth) is solved right after the bodies' predict, BEFORE the cable
  passes and refresh, which therefore see the poses the contacts leave -
  the substep's final poses.  A scene without sampled bodies runs the same
  arithmetic in the same order as before, bit for bit (every rung but 0.4,
  2.6 and level 3; of those only 2.6 has cables, so only 2.6's numbers can
  move).  (2) Found: 8 cold sweeps leave the seated child tilted and
  sliding (known limitations); the scene runs 16.  Tried and NOT kept: a
  warm start of the sweeps (each sample still on the same body starting
  from a fraction of last substep's impulse, the projection giving back
  what is not needed).  At the full impulse a rocking mode grew (tilt
  1e-8 -> 2e-5 rad in 0.2 s, a contact 182 nm deep); at 0.9 rung 3.4 was
  flat to 1.4e-7 rad, the cord 8.00000 N and the child still to 0.3 nm
  over 1 s at 8 sweeps - but rung 3.3's tube on two bands walked round
  the bore (bands 15 / 47 um over 0.5 s, the tilt's plane 8.7 deg off the
  load): on a curved contact the remembered pushes on samples either side
  of the contact line are not all given back in 8 sweeps, and their
  leaning normals walk the body (rung 3.1's mechanism).  Test note: the
  ladder's 'tension rises to the pull' is checked as the rung asks, the
  raw tension above the bead against EA (l / L0 - 1) with l from the
  end's motion table and the bead's derived seated height, every substep
  of the hold within 2 %, and the climb's slope against EA / L0 within
  2 %.  Before the seat the cord's mean over the approach is checked
  against the weight; not every substep, because of the explicit
  coupling's start (known limitations).  Result: the face 2.99 nm short of
  the land at the end (spacing 300 um; sharper, the target 1 um, either
  side), never dropped back more than that after the contact (no launch);
  deepest contact 0.18 nm; the hold's tension 8.000284 N against 8.000000
  (3.6e-5); the climb's slope +4.7e-3 over EA / L0 (the worst single
  substep with the derived over a tenth of the pull 4.1 %, just after the
  contact); the land's load the cord's pull less the weight within
  2.3e-8; the bead 0.62 nm off its seat, stuck, knot_through silent;
  coupling guard 0.6909 as derived; the child still to 0.48 nm over the
  hold.  5040 samples, 900 touching seated; 10 ms a substep in the
  approach, 65 ms seated (known limitations); 87 s the rung.  Rung 2.6,
  the one other scene with a cord on a sampled body, after the reorder:
  break-away at mu N +0.29 % (was +0.25 %), steady sliding within 2.7e-3
  every substep, mean -9.4e-6, the slide's speed the drum's within
  2.6e-3, 75.6 s (67.2 recorded).  Fast regression subset (levels 0 - 3's
  sub-minute rungs and all of level 3): 31 passed.

- 2026-11-04 (rung 3.5): three tubes with hard stops only, pulled from
  the innermost - the dumb telescope.  Physics model, three changes; scene
  format, none.  Scene (level3.telescope): mk2's A fixed (land_tube, 16 mm
  relief, 1024 flats), B and C free - B a section_tube (child and parent:
  15 mm tube, base collar in A's relief, 13.2 mm relief stepping in to a
  land at its mouth; 256 flats inside), C rung 3.4's collar_tube - 50 um
  radial clearance at all four fits, aluminium, strokes 10 mm (C) and 6 mm
  (B) by construction and read back from the meshes.  GRAVITY ACROSS the
  axis, so friction (mu 0.1 everywhere) decides the order: sliding, C drags
  B by mu m_C g, A holds B by mu (m_B + m_C) g (2.48 x).  mk2's cord from a
  fixed end on C's axis to a bead under C's cap; the end moves by one
  minimum-jerk curve over 0.6 s (the two strokes plus the stretch to 6 N)
  and holds 0.03 s.  A 2 N load on C against the pull (a blade's LED and
  sheath): without a preload above the cord's ring when C strikes B (0.78 N
  at the 48 mm/s arrival) the cord goes slack and snaps, rung 2.3's
  failing regime.  The settle runs rungs 1.x's damping (1000 / s for 20 ms):
  the explicit coupling's first substep throws C 6.5 um back onto its cord.
  Every ring of a child's samples is kept off its parent's end planes (the
  edge guard): B's base flush with A's had B pushed 124 um along the axis
  by A's bore-bottom edge in 20 ms.  Found and changed: (1) The float32 face
  pick on SLIVERS.  The bore's flats are 22.5 mm x 40 um; the query picked
  the wrong triangle of a quad for a C sample 5.8 um from their shared
  diagonal, the float64 closest point landed on the diagonal, and the
  sample read 5.8 um deep with its normal ALONG the bore (the seam guard's
  tolerance is 1e-6 of the face, 22 nm): C was thrown across its bore at
  30 mm/s from rest in the first substeps.  face_distance_checked: where the
  pick's closest point is an edge or a vertex and the point is inside or
  within CHECK_REACH (20 um), every face in a box of that distance is
  evaluated in float64 and the nearest kept - body-body samples only
  (known limitations); an interior pick returns exactly what it did.  (2)
  Patch friction over ALL pairs in one set of passes.  Per pair, B's patch
  with A was solved before C's drag on B arrived, and B crept forward at
  ~90 um/s (9 nm a substep; mu m_C g dt^2 / m_B predicts 6) on a fit holding it
  at 2.5 x the drag; passes over every pair's patches together hold it to
  ~10 nm in 0.2 s.  One pair: the same arithmetic in the same order.  (3)
  Re-detect after the sweeps (k_body_body_redetect).  Seated, B was driven
  ~5 um into A's land every few substeps by the correction that seated C on
  B (A's samples on B were clear in the trial, so not in the list), and
  thrown back off it by the next substep; samples not listed are queried at
  the swept poses and one deeper than a tenth of the target joins the list
  for a second round of sweeps (deepest contact 5.4 um -> ~0.2 um).  Only
  where two moving bodies have meshes (Solver.bb_chain): every scene before
  runs as before.  Tried and not kept: 16 sweeps, 512 flats and three face
  rings (rung 3.4's resolution) - ~8 min a run; at 8 sweeps, 256 flats and
  two rings the lengths and penetration pass and the hold's cord reads ~1 %
  over the seated tension (printed, not a pass criterion of this rung).
  Result: C reaches B's land at 0.360 s having travelled 10.000506 mm
  (stroke 10.000000; spacing 0.3 mm), B having moved at most 20 nm before
  it (tolerance 1 um, the resolution target: a B that friction failed to
  hold moves millimetres); C's arrival kicks B up to 169 um ahead, C
  catches up; B reaches A's land at 0.580 s with C on B's; final B
  5.999657 mm (6), C on B 9.999791 mm (10), faces 0.21 / 0.34 um off their
  lands; deepest contact at a substep's end 0.75 um; before C's arrival the
  cord's mean 2.003267 N against load + mu m_C g 2.002879; the hold's cord
  6.055 N against 6.000, the lands 4.09 / 4.11 N against T - load 4.06.
  14.8 k samples; 160 s the rung (310 s while another job shared the GPU,
  when rungs 1.1, 2.1 and 2.7, which have no body-body contact, also ran
  at 2 - 3 x their recorded times).  Fast regression subset (levels 0 - 3's
  sub-minute rungs and all of level 3) after the changes: 32 passed; rungs
  3.2 - 3.4 in their recorded times (26 / 42 / 85 s against 27 / 43 / 87).

- 2026-11-04 (rung 3.6, negative): clearance below the resolution target
  -> body_jam.  Monitor and summary built; scene format, one field used for
  the first time; physics model unchanged.  (1) `body_jam` (monitors.py):
  `scenario.expect` entries now name the DRIVE that should carry the body
  ({"cable": name} for a cable's moved fixed end, {"body": name} for an
  angle / velocity / motor drive), a `window` and a `follow` share; the
  monitor fires when over a trailing window the drive is at its limit - a
  prescribed drive ADVANCING by more than `tol` in the body's expected
  motion (its advance x travel / its stroke, the scene's own end-state
  declaration), a motor STALLED (speed under 5 % of no-load at its duty) -
  while the body advanced along the axis by less than `follow` of it (a
  motor: less than tol).  The expectation is a yardstick, read by the
  monitor only; nothing in the solver reads it, so it prescribes nothing
  (tier rules).  monitors.write_summary writes summary.md: every event
  grouped by monitor.  (2) The ladder's premise, checked and found wrong
  for a POSITIVE clearance: the rung was written expecting a fit under the
  1 um target to be unresolvable and so to jam.  A rigid tube with any
  positive clearance slides, and Involve resolves it: at c = 0.5 um (rung
  3.2's pair, capped for a cord, driven 0.2 mm along the axis by a cord's
  prescribed end at up to 12.5 mm/s, a 0.5 N load against the pull,
  gravity across the axis, mu 0.1) the tube rests 503.0 nm below the
  bore's axis, its deepest contact at any substep's end 12.9 nm, and it
  follows the drive at 0.997 of every window and travels its 200 um
  exactly; body_jam silent.  A jam asserted there would assert a solver
  error.  So the rung's property - a fit tighter than the solver's
  resolution is reported as a jam, not passed silently or blown up - is
  checked where it is physically true: the clearance below ZERO by half
  the target, an interference of 0.5 um, the tube starting coaxial (the
  least-penetrating pose).  Every contact is then within the target
  (deepest 500.14 nm at a substep's end), so `penetration` cannot see it;
  body_jam is what reports it: it fires 6 ms after the drive starts (the
  drive 11.6 um on, the tube 1.8e-13 m), the cord's tension then climbs
  to the derived bound load + EA D / L0 = 30.5794 N and holds, the tube
  never moves (speed 0 after the settle), positions finite.  The run's
  normal load is the projection's, not a material's (known limitations).
  Control (the rung's 'silent in the correct 3.2 scene'; rung 3.2 itself
  has no drive to judge): the same scene at rung 3.2's 50 um, body_jam
  silent, least follow 0.9975, travel 200.000 um.  Scene
  (level3.jam_tube, level3.capped_tube): the samples and columns as rung
  3.2 (sample_columns; at or below zero clearance the mesh's count, 184);
  rung 3.4's cord, 40 mm run (omega dt 0.92), rung 3.5's load and settle
  (10 ms at 1000 / s: the explicit coupling's first-substep throw, load dt
  / m = 28 mm/s, bounded by the test and damped out before the drive).
  The interference run is the slow one (3864 touching samples every sweep,
  ~0.3 s a substep on a shared GPU, 163 s); the two sliding runs ~16 s
  each.

- 2026-11-04 (prep P.2): Involve's CPU tools.  New modules, no physics
  changed, no scene field added; one new file format (the trajectory).
  (1) involve/meshing.py: revolve and groove_profile (from scenes/level2),
  ring_revolve (from level3), and level2.grooved_drum generalised into
  grooved_revolve(zones, sections, arc_segments, joins, bottom, top) -
  several grooved zones along one axis, each its own helix (r_w, pitch,
  groove, turns, plain periods, hand, phase, z0), joined by revolved
  flange / separator profiles and closed by fans to the axis or by a bore.
  A left-handed zone is built with its columns running backwards round the
  axis (its groove rises along z either way) and its faces turned, and
  every strip is wound outward as it is laid, so the solid is consistently
  wound by construction (trimesh's winding repair needs networkx, which
  this environment lacks).  With one zone and the default ends it is
  rung 2.4's drum vertex for vertex; level2.grooved_drum is now that call.
  Proved: every STL the ladder's generators write (94 files from 66 scene
  calls, every parametrisation levels 0 - 3 run, tests/ladder_scenes.py)
  is byte-identical to what the generators at commit 2f27cb0 write (the
  test takes the old generators from git).  A two-zone drum (hub zone
  left-handed at r 7.26 mm with a 0.3 rad phase, barrel right-handed at
  11.0 mm, a flange, a 2.5 mm bore): watertight; each zone's resting helix
  0.66 - 0.87 um inside a cord radius of the mesh, within the groove arc's
  facet sag (1.01 um); the reversed-hand helix cuts the ridges (to 42 um
  inside).  (2) involve/proximity.py: exact point / segment queries on
  watertight meshes in float64 without Warp (candidates through a k-d tree
  of small faces' centres and a box test of big ones; Ericson's closest
  point with the feature it lies on; the side from that feature's
  angle-weighted pseudo-normal, as the solver signs; segment crossings by
  Moller-Trumbore; ray parity for points out of reach).  (3) involve/lay.py:
  `resample` moved from solver.py (the solver imports it: the CPU tools
  place particles exactly where the solver does), and `taut(points,
  meshes, radius, held)`: taut_lay's coarse-to-fine relaxation, pass for
  pass, projecting onto the meshes instead of the groove's analytic
  section, held points kept and each run between them relaxed alone.  On
  rung 2.4's hand-laid climb against the drum's STL it reproduces
  level2.taut_lay's route within 0.185 um (mean 0.073 um; 326 points; the
  mesh's chord sag and the STL's float32).  (4) involve/check.py:
  path_invalid(scene) - every cable resampled at the scene's spacing, each
  particle at its radius (a knot's bead), the meshes at their poses; a
  particle closer than its radius less the penetration target (or inside),
  or a segment crossing a surface, is invalid; one event per (cable, body)
  at t = 0 with the first offending segment, the crossing point, the count
  of crossing segments and deep particles, and the deepest.  It judges the
  route as LAID, before the solver's k_lay_contacts lands pretensioned
  particles within LAY_TOUCH (1 um, the default target) of a surface onto
  it: a particle the lay would have to move further is the invalid route
  itself.  Every segment is tested, not only those longer than a wall: the
  scene declares no wall thickness.  Silent on every ladder scene (least
  margins -0.31 um, rung 1.6's lip at half spacing, to +258 um); fires on
  rung 1.3's plate with the cord moved 1 mm past the hole's edge (one
  event, 2 segments crossing, the first on a face of the plate inside
  its annulus) and on rung 1.5's bead laid in the hole at the plate's
  mid-plane (one particle, the bead, 0.144 mm = R_b - R_h deep, nothing
  crossing) and inside the wall (0.860 mm = R_b + t / 2, inside).  (5)
  involve/trajectory.py: trajectory.npz, format version 1 (key
  `involve_trajectory`; the reader refuses another): per frame t, body
  X Q V W angle, particle x, tension, ctype, cbody, reaction, bb_depth_end,
  float64 / int32, with a JSON meta (body names, each cable's particle
  range and laid arc positions, sample count, substep, the output
  interval).  Written and read back bit for bit.  (6) involve/run.py:
  `python3 -m involve.run scene.json --out DIR [--duration] [--no-check]`
  - load, path_invalid (any event: refuse, write events.csv and
  summary.md, exit 2, no solver built), solve with the monitors checked
  each output frame, write trajectory.npz, events.csv, summary.md; an
  aborted run writes what it has and re-raises.  Run end to end on Warp's
  CPU backend in the test (rung 1.3, 20 ms): its frames equal a fresh
  solver's states bit for bit.  (7) involve/measure.py: material_crossing
  (rung 2.4's payout marker, any axis), windowed / eight_periods,
  least_squares_ratio, polyline_length, stretch - for level 4; the ladder's
  own tests keep their inline versions, so their recorded measures are
  untouched (they would need a GPU re-run to prove otherwise).
  tests/test_tools.py (CPU), 162 s.
- 2026-11-04 (prep P.3): monitors batch 1 - penetration, pin_ratio,
  cable_overload, cable_slack, stroke_short / stroke_over, body_tilt
  (involve/monitors.py), with their scene fields (format v1, additive,
  each off by default, none read by a solver kernel: scene.py's
  docstring).  Fields: pin feature `capacity`; `Cable.break_load`,
  `Cable.safety_factor`; `Scenario.taut` [{cable, s0, s1, after,
  window}]; `Scenario.expect` entries' `end_tol`, `end`, `end_window`;
  `Body.tilt` {limit, relative_to, axis}.  Decisions: (1) pin_ratio is
  taken across the pin AND the cable's contact with the pinned body
  around it - on each side out to the last particle touching that body
  before the cable touches another body or a held particle, free gaps
  bridged - the tensions compared those leaving that span.  A pin stands
  in for a wrap; what the scene does model of the same anchorage (a
  drum's dead turns) belongs to it, and the plan's tension[p-1] /
  tension[p] is the case with nothing touching beside the pin.  An END
  pin's ratio is its own segment's tension over the tension leaving the
  span: rung 2.4's T_pin / T_takeoff exactly (the gap bridging is what
  makes it so: the cord leaves the groove's bottom three particles before
  it last touches the ridge's corner).  (2) `body_jam` now judges only
  expect entries that carry `tol`, so a stroke's end state can be
  declared without a jam test: on rung 3.5 a jam entry would fire,
  correctly, while the pull stretches the cord against the seated stack.
  (3) A stroke's end defaults to its drive's: a prescribed table's LAST
  CHANGE (the ladder's tables carry a clamp row a second past the
  scenario's end), a motor's duty back to 0 for good, else the scenario's
  end.  (4) body_tilt measures from the scene's lay: the angle between the
  body's axis now and that axis at t = 0 carried with the reference
  body - 'nominally coaxial' is the collapsed state, and a reference that
  turns takes its child's nominal axis with it.  (5) penetration judges
  body samples at the substep's END (bb_depth_end, rung 3.2's decision)
  and cable particles by contact_depth (how far inside a body a particle
  was found before the push-out); each per pair, edge-triggered.  (6)
  Monitors(solver, scene) reads its declarations from `scene`: one run
  judged against several variants that differ only in what they declare
  is each variant's own run to the bit (rung 1.7's determinism; the test
  checks the variants differ in those fields only, and a separate test
  that a run checked every substep by every armed monitor is bit-identical
  to the same run unchecked).  `Solver.state()` gains "bb_other" (the body
  each sample's contact is listed against) for penetration's pair, and
  `Monitors.report()` (every pin's tension, every silent monitor's
  margin) goes into involve.run's summary.md.
  Negative cases (tests/test_monitors.py, 7 tests, 206 s): penetration on
  rung 3.6's 0.5 um interference with the target set to half of it -
  fires at the first check, (inner, outer), depth 500.14 nm (the
  interference to 0.03 %), silent at the 1 um target; pin_ratio on rung
  2.4's anchor pin declared 1.02 - fires 11.5 ms into the turning at the
  first check whose rung-2.4 ratio exceeds it (1.0225; edge-triggered, it
  fires again at each later upward crossing as the take-off's tension
  rings), silent at the capacity of the 3.5 turns wound at the start
  (e^(0.1 x 7 pi) = 9.02; worst 1.136 in the first 30 ms of turning);
  cable_overload on rung 0.5's hang with break_load / SF = 0.9 m g -
  fires at 21 ms at 9.046 N, silent at the sudden load's bound 2 m g (the
  peak 1.664 m g at 41 ms); cable_slack on rung 0.5's hang laid 2 mm
  slack (a negative pretension) - fires at the window's end (10 ms), the
  run first carrying slack_tension at the check after the damped free
  fall's derived 21.65 ms, silent on the hang as laid; body_tilt on rung
  3.3's tube with the limit 0.9 x 2c/L - fires at 25 ms with the tilt the
  test reads from the quaternions, silent at rung 4.7's 1.1 x 2c/L (worst
  1.0046); stroke_short / stroke_over on rung 3.5's telescope, C's travel
  declared 1 mm longer / shorter than the derived stroke_b + stroke_c -
  each fires half the hold after the table's end, shortfall / excess
  1 mm + 0.55 um (C 0.55 um short of seated at that check: the two faces
  208 + 342 nm off their lands, within rung 3.5's target, which it judges
  at the hold's end), silent as derived with end_tol 10 um.  Rung 2.7's
  tackle (the plan's case for cable_slack) does not make a run slack while
  its ends part: lowering its pulled end lets the block down on a taut
  cord.  And a slack V whipped straight blew up (known limitations).
- 2026-11-04 (prep P.4): solver additions without new physics.  (1) The
  solver refuses an invalid scene: Solver.__init__ runs
  check.path_invalid before it builds anything and, on any event, keeps
  the events (Solver.events), writes them to `events_out` if given
  (events.csv, summary.md; check.write_refusal, which involve.run now
  uses too) and to stderr, and raises check.PathInvalid carrying them.
  `check_paths=False` skips it (the runner, which checked already, and a
  test that must build such a scene).  Rung 1.3's plate with the cord 1 mm
  off its hole: exactly one event, cable / plate, segment 234 (s 29.26
  mm): the first offending segment, here one ending at a particle laid
  within a radius of the plate's face (38 such; the two crossing
  segments are 242 and 267).  (2) Cable feature `cut` {s, t} (format v1,
  additive): from the first substep starting at or after t, the segment
  at arc position s has EA = 0 (Solver._apply_cuts, one host write of the
  EA array) - no tension, no stiffness or damping in the solve - and the
  coupling guard's run_stiffness treats it as a free end; nothing else
  changes.  run_stiffness now reads the EA of the run's first segment
  from the EA array (it read EA[i] at the particle: the same value in
  every scene without a cut, so the ladder's arithmetic is unchanged).
  (3) `Cable.slack` (m, format v1, additive): rest lengths = laid arc
  lengths x (1 + slack / laid length), masses the longer cord's; refused
  with a pretension or negative.  (4) Solver.state() gains "l0" and "EA"
  (per segment; EA 0 where a cut has acted) and "cuts_done"; the
  trajectory format is unchanged (v1 records its FIELDS only).  Measured
  (tests/test_monitors.py, test_P4_*): the refusal above; rung 2.7's
  frictionless tackle with the dead strand cut at mid-strand 20 ms into
  the steady pull (level2.tackle_cut) - the block's fall fitted from one
  substep after the cut, 9.809893 m/s^2 (g -1.1e-5), every substep from
  the second after it 9.8001 - 9.8102; cable_slack on the dead strand
  once, the spell from 3 substeps after the cut, the event a window (5
  ms) later; the pulled strand under slack_tension from 0.4 ms after
  the cut (peak after it 4.4 mN, read point 2.6 mN); only the cut
  segment's EA changed; the uncut control silent.  The slack cord (level0.
  slack_cord: 0.1 m of 0.36 mm, EA 6 kN, 1 mm slack, the bottom end drawn
  down at 20 mm/s): zero tension in every segment until the ends were
  the rest length apart (55.00 ms, derived 55.00), then EA x strain per
  segment with its own weight within 3.5e-3 from the third substep on
  (the two before: known limitations).  One decision on the threshold:
  rung 2.7's cord carries its own weight (2.2 mN at the top of a hanging
  0.3 m strand) over the 1 mN default slack_tension, so tackle_cut sets
  slack_tension = 3 lam g length (15 mN, 1.5 % of the loaded 0.98 N): the
  property judged - the strand no longer holds the block - is unchanged,
  and at the cord's weight alone (4.97 mN) a 80 ms fall crossed it once
  (5.5 mN, the tail jerked after the block).  Ladder: the fast subset's
  printed measures are bit-identical to the commit before (P.3).
- 2026-11-04 (prep P.5): the motor, first run.  (1) The model, in
  k_bodies_predict on a `hinge` (a motor on any other kind is now
  refused; it was silently ignored): tau_m = stall x duty - k omega, k =
  stall / noload, its damping term taken implicitly (the speed is the
  substep's end speed, so the line is stable at any substep - explicitly
  it needs k dt / I < 2, which a bare drum without its rotor would not
  get - and its steady speed is the line's exactly); then the clamp
  |tau_m| <= Drive.torque_limit (the driver's current chopping, mk2's
  DRV8874 limit that sets the lock's stall); the cords' torque is added
  after.  A hinge without a motor keeps its arithmetic bit for bit (k 0:
  the divide is by exactly 1).  (2) Drive fields (format v1, additive):
  `torque_limit`, `current` {i0, i_stall, limit}, `stall_window`,
  `stall_fraction` (0.05).  (3) Solver.state() and the trajectory (two
  new FIELDS, still v1: additive) gain "motor_torque" (the applied
  torque, after the clamp) and "motor_current" (from the current line;
  i0 only while the duty is not 0, 0 with no motor, NaN for a motor with
  no current figures).  (4) Monitors `motor_stall` (stalled = duty not 0
  and |omega| under stall_fraction x noload x |duty|, continuously for
  stall_window; fires at the first check that long after the spell
  began) and `motor_current` (current strictly above current.limit - a
  driver chopping at its own limit holds the current AT it, so the limit
  a scene declares is the rating judged, e.g. the carrier's continuous
  current).  (5) mk2's mechanics exposes the motor as a drive reads it
  (motor_noload_speed, motor_i0 / motor_i_stall, motor_inertia = rotor x
  ratio^2, motor_torque_limit = torque(driver_limit)); level2.mk2_motor
  reads them with derive().  Measured (tests/test_level2.py,
  test_2_9_motor; level2.motor_drum: rung 2.6's 10 mm drum on a hinge,
  I 5.57e-5 kg m^2 with the rotor, mk2's cord to rung 2.3's steel bobbin
  on its knot, the duty ramped over mk2's 0.15 s accel_time): hanging
  0.69 kg (W rho half the 0.1377 N m limit), the steady speed 50.0529
  rad/s against the line's 50.0525 (+8e-6), the current 1.29230 A
  against i(W rho) 1.29227; the bobbin's far end fixed, stalled at the
  limit with the run at 13.5294 N x rho = 0.137730 N m (+2.1e-4, mean
  over 3 torsional periods; the clamped motor leaves a +-5 % oscillation
  undamped - known limitations) and at duty 0.234 (half the limit's
  share) at 0.068876 N m (+3.7e-4); motor_stall exactly the stall window
  after the speed fell under 5 %; body_jam's motor branch fires on the
  held bobbin and not on the hanging one; motor_current at the trace's
  crossings of the 2.1 A continuous rating (the hang's spin-up and the
  limit's stall cross it, the duty's stall does not); the coupling
  guard's rotational measure for the drum, sqrt(EA rho^2 / l / I) dt,
  within 3e-4 of the derived value.
- 2026-11-04 (prep P.6): mk2's exporter, and its scene at rest.  (1) The
  exporter is mk2's (radiant-strike-mk2/src/scene.py: layout, meshes,
  bodies, cables, scenario, export, expected); Involve gained only what
  its scene needed, all additive and off by default: Cable.pretension as
  a per-run table (a mid-cord pin standing in for a capstan wrap holds a
  different tension either side), Cable.particles (the exporter's lay
  is the particles, not resampled), solver.lay_forces (the bodies take
  the laid pull from t = 0) and solver.crease; and a multi-groove body's
  cable_off_groove judges each particle against its own zone's groove.
  (2) lay_forces: a laid contact the lay does not press (-f.n under 1e-6
  of the tension) starts FREE.  Why: a taut lay leaves hundreds of
  particles touching faces they carry nothing against (a wrap's edges,
  A's 0.8 mm top flat between the two edges the drive wraps); started
  as contacts they released and re-caught at step 1 (1600 state changes)
  and their friction held a pull the statics did not have.  (3) The
  crease (solver.crease_feature; known limitations, seats): r4 at the
  design mu ran away - the tackle's U in the corners of B's slot, the
  foot's fairleads - while at mu 0.5 it stood.  Cause: a slip on its
  closest feature's plane slides INTO the second wall, the refresh
  pushes it back out, and each cycle pumps tension (a corner is where
  one-plane slip is wrong).  A slipping particle within the touch band of
  a second wall more than 45 deg from its own is now held on both planes
  and slides along the crease, friction on N1 + N2.  The first version
  took the crease only once the particle was inside r of the second wall
  and found none: the wall is found in the touch band and the target set
  r off it.  (4) The rest test reads a run's tension on the blocks of
  free particles more than LAY_TOUCH clear of every body that span
  between two DIFFERENT holders: a free block inside a wrap (between two
  contacts on the same body: A's top flat, a 1.4 um chord over B's
  faceted top at f0 0.1) carries what the wrap's friction holds between
  its sides, not the run's tension (-3.2 to -3.6 % there; the runs
  either side within 0.81 %).  (5) The blade strings' 1 % criterion is
  physically wrong and is replaced: they are laid snug (0.0276 N, a
  strain of 4.7e-6 on 80 mm), so 1 % of their tension is 4 nm of length,
  under the micro-slip their friction-held contacts settle by (S_2 slips
  1.6 um at the bulkhead's slanted hole at step 1).  The same property -
  the run carries at rest what it was laid at - is held as what a snug
  string must stay: never slack, never over twice snug (in no load
  path).  Measured at f0 0: -41.7 .. +5.3 %; f0 0.1: -4.2 .. -0.3 %.
  The pin criterion "ratio 1" is read as the static ratio (with friction
  the anchor at A's top holds a ratio, not 1).  (6) The exporter's lay
  is judged on free particles clear of every body: at a wrap's edge a
  particle touching a face it is not pressed on has a sideways net pull
  up to 5.4e-3 of the tension, which moves it a fraction of a micron
  across the cord and changes no length to first order; the free runs
  are at 1e-13.  A hop of chains_3d's route at f0 > 0 (A's top, drawn
  1.24 mm off the taut cord) is a sketch point, not a waypoint the lay
  must keep.  Measured (tests/test_level4.py, test_P_6_rest; drum held,
  50 ms, the first 20 damped; mu as the scene declares): r4 whole at f0
  0 - 5479 particles, dt 4.1e-5, 49.2 ms a substep; omega dt B 1.1008 /
  1.1043 estimated, C 1.1862 / 1.1911, D 0.4444 / 0.4455; moved 0.005 -
  0.031 um (stretches 11.3 - 11.8 um), 0.004 - 0.007 um over the last
  20 ms; runs ACE0 -0.81 .. -0.01 %, ACE1 -0.16 .. -0.12 %, BD -0.40 ..
  +0.16 %; pins 0.23652 against the static 0.23691, and pin_ratio fires
  at the three A-top anchors and nowhere else - exactly where the
  statics need 4.22 against the wrap's 3.51 (mk2 design record).  At f0
  0.1: 5435 particles, dt 2.2e-5, 50.2 ms; omega dt within 0.5 %; moved
  under 0.003 um; runs within 0.09 %; pins 0.70848 / 0.70854; no event.
  A-B-C subset: 394 / 380 particles, 9.0 / 10.3 ms, runs within 0.04 %,
  no event.  path_invalid, penetration and cable_off_groove silent
  throughout.  (7) The profile's projection (runtimes.csv
  P.6-projection rows: rung-f0 = fixed substep, -adaptive = P.7's; derived
  by involve/tools/p6_projection.py, CPU only, from the exporter's
  coupling estimate exported at 13 extensions f per scene and P.6's four
  measured ms a substep, a line in the particle count; recomputed
  2026-11-04 after the first version took each rung's substep at its
  start).  The substep a stroke needs is not its start's: omega(f) of
  the binding body, at omega dt 1.2, gives dt 4.1e-5 s collapsed (C
  binds), 3.8e-5 at f 0.01, 2.5e-5 at 0.03, 2.12e-5 at 0.07 (B's peak),
  2.2e-5 at 0.1, 2.7e-5 at 0.25, 3.1e-5 at 0.5 - 0.75, 2.5e-5 at 1 (C
  binds again: the 10 mm tackle and B-to-C runs); the A-B-C subset 1.05e-4
  collapsed, 3.9e-5 at its peak (f 0.07).  The collapsed dt differs from
  the plan's 1.66e-5 (plan 3.2) because the plan weighted the ~1 mm run
  from A's top pin to B's top as axial, while laid it is almost radial
  at f = 0 and a slide weights it by (axis . n)^2 ~ 1e-3; it turns axial
  as B rises, which is why B's need doubles by f 0.03.  So a fixed
  substep is the smallest over the f range a rung traverses (at the
  start's dt the guard would raise CouplingUnstable by f ~ 0.02), and
  the adaptive time is the sum over 1 ms intervals of
  ceil(interval omega(f) / 1.2) substeps.  Minutes, fixed / adaptive, at
  f0 0 then f0 0.1: 4.1 1.1 / 0.7, 1.1 / 0.8; 4.2 3.6 / 2.3, 3.4 / 2.5;
  4.3 4.5 / 2.8, 4.2 / 3.1; 4.4 20.5 / 15.5, 19.5 / 16.2; 4.5 41.1 /
  31.0, 38.9 / 32.5; 4.6 (1 to home, no start to choose) 19.1 / 14.3;
  4.7 20.5 / 15.5, 19.5 / 16.2; 4.8 0; 4.9 as 4.4.  Seats, body samples
  and tier 2 are not in the measured ms, so 4.5 - 4.7 are lower bounds.
  Under the user's rule (f0 0 unless it projects over 15 min): 4.1 -
  4.3 start collapsed (f0 0).  4.4, 4.5, 4.7 and 4.9 project over 15 min
  at f0 0 and so would start at f0 0.1 - but f0 0.1 does not bring any
  of them inside the budget (fixed 19.5 min, 5 % less; adaptive 16.2,
  MORE than f0 0's 15.5, since the collapsed start is where the substep
  is long), so the start point is not the lever: P.7 (adaptive) is
  needed (4.4 - 4.9 over 12 min at fixed dt), and even adaptive leaves
  4.4 / 4.7 / 4.9 0.5 min over and 4.5 at 31 min (two runs); those need
  a shorter scenario (4.5's faulty run stopped 20 ms after
  stroke_short, a shorter hold) or implicit coupling (plan 3.2,
  fallback 2), the user's call.  The exporter cannot export r4 at f 0.02
  or 0.25 - 1 as it stands: routes.windings' blade-string route has a
  waypoint (z 110.99 mm, at the run from the barrel to the fairlead) the
  taut cord leaves by 3.1 mm, so lay() refuses; the projection lays the
  strings there without that check (they couple only to D, never the
  binding body), and 4.6 (which starts at f 1) needs the route fixed in
  mk2 first (a known limitation below).
- 2026-11-04 (prep P.7): the adaptive substep (solver.adaptive
  {omega_dt}, off by default; solver.py docstring "The substep").  (1)
  At the start of every output interval the solver reads each moving
  body's omega on its cords with the coupling guard's own measure
  (k_coupling_stiffness: EA / run length x generalized inverse mass,
  from positions, contact states and rest lengths, never dt) and runs
  the interval as N = ceil(interval x max omega / omega_dt) equal
  substeps, at least ceil(interval / solver.substep) - the scene's
  substep becomes the ceiling.  Equal substeps put each interval's end
  on k x interval exactly (Solver.time is set there, not summed), so
  frames sit where a fixed run puts them, and the choice is a function
  of the state: deterministic as the state is.  Everything kept that
  scales with dt is re-read on a change (Solver._set_dt: beta =
  beta_damping x dt and the velocity decay exp(-damping dt)); every
  kernel already took dt per launch (contact entry's v dt, the moved
  particles' targets, the friction dampers).  The runner records a
  frame at each interval's end (trajectory meta "adaptive").  Off, no
  line of the fixed path changes: the FAST regression subset's printed
  measures are byte-identical to HEAD's (out/p7_base.txt against
  out/p7_after.txt).  (2) The decision counts the contacts the coming
  substep can make (k_prospective_holds: a free particle within the
  contact margin of a body is read as held by the nearest), not only
  those held.  Why: the first version read the held contacts only, and
  rung 2.3's light hang starts with its bead laid on the shoulder but
  not yet a contact - omega 0 at t = 0, so the first substep ran at the
  ceiling; at 5e-4 s the bead seated in that substep at omega dt 2.0,
  the cord peaked at 4 x the weight, the bead left its seat and the
  body was thrown off the cord within 16 ms; at 1e-3 s the guard
  raised at the first substep (omega dt 4.0).  A re-split of the rest
  of the interval when a substep's reading went over the target was
  also built and dropped: with the prospective read nothing in the
  ladder triggers it, so it would have been untested code; the held
  interval is a known limitation instead.  (3) Measured
  (tests/test_level4.py): test_P_7_hang_adaptive, rung 2.3's 3.74 g
  bobbin at target 1.2 under a 1 ms ceiling at 10 Hz output - every
  rung 2.3 measure within its tolerance (test_level2.check_hang, the
  same code as rung 2.3: tension above the knot within 5.5e-8, stretch
  error under 0.1 nm, seat 0.000 um, no event), the guard's omega 4036.0
  rad/s at every interval start against the bounce's derived 4005.6
  (+0.76 %, the run counted from the topmost contact), every interval
  at 2.9674e-4 s = 0.1 / 337, within 0.95 % of target / omega (1.2 /
  4005.6 = 2.9958e-4), omega dt chosen 1.1976; 115 intervals, 38755
  substeps (rung 2.3 fixed at 3e-4: 38333).  test_P_7_determinism: 30
  intervals of the same scene at 100 Hz twice in one process and once
  in another - every frame's every array and every decision (start,
  substep, count, omega) bit-identical, SHA-256 equal, and one ulp on
  one particle at t = 0 changes it.
- 2026-11-04 (prep P.8): axial seats on a rigid slide (tier-1 stops).
  (1) The scene (scenes/level4.seat, the exporter's new "AB" subset,
  export(sections=2, motion=, stops=)): r4's A and foot fixed, B on a
  rigid slide (play 0) started 1 mm above home under gravity and a
  column's share of the tip's load, sampled at its mesh's vertices
  where proximity at t = 0 puts them (all 103690: B stands in nested
  tubes, plan 1.7's known cost - 10 ms a substep), held by a cord whose
  end is let down until B stands on the foot's lip and then pulled
  until B's collar meets A's land.  The motion is sized from mechanics
  (the drop lift + home_overtravel, the travel to tops_bases(1)) plus
  the cord's stretch to half its laid tension on the lip and to
  lock_hub_tension on the land; nothing names either stop.  (2) Why a
  test cord on the axis and not the drive cord through A's top hole
  (tried first): see the known limitation on cords moving round sharp
  corners - the ripple made the lip's cord slack (and a slack cord in
  A's 0.07 mm chamber touches A and B a particle apart: adaptive dt fell
  to 8e-6 s) and threw B in the pull.  That route is rung 4.1's.
  (3) The physics change: a contact on a rigid slide that the body could
  clear only by moving more than the contact margin along its axis
  (depth > |axis . n| x contact_margin) is across the axis and skipped
  by the normal sweeps (k_body_body_solve) - the joint carries it.
  Exactly across it already was (w = 0); nearly across it was not: the
  seated collar, driven 18.7 um into the land each substep by the
  trial (F dt^2 / m), had edge samples within that of a cord slot's side
  wall in A's land, whose normal is tangential to 1.6e-9, and the sweep
  slid B 4 km.  Contacts with |axis . n| near 1 are untouched unless
  deeper than the margin, so no earlier rung's arithmetic changes.
  (4) Measured (test_P_8_seat, 2889 substeps of 1.8e-4 s, 45 s): on the
  lip B's base +0.224 nm above mechanics' lip top (the foot mesh's lip
  at the same height), on the land its collar face 0.000 nm from the
  face A's mesh gives; no sample deeper than 0 nm at a substep's end,
  penetration silent, joint_clamp 0; the stops' axial contact loads
  0.4018 N (loads less the cord's pull on the lip) and 5.0028 N (the
  cord's 5.8064 N less the loads on the land) within 3e-12 of the
  balance; the cord's pull on the land 5.8064 N against the 5.8063 N the
  end was sized for.
- 2026-11-04 (level 4, plan finding F1): the ladder's level-4 header
  named "3 and then 4 sections" and rung 4.7 "four sections"; mk2's
  exporter builds one reduced layout, r4 (4 sections, 30 mm of travel),
  and its A-B-C subset is the three-section scene. Reworded: rungs
  4.1-4.3 run r4's A-B-C subset, 4.4-4.6 and 4.8-4.9 the whole of r4, and
  4.7 is 4.4 with free bodies. No pass criterion changed.
- 2026-11-04 (rung 4.1, passes; measured 2026-11-04/05): the moving-
  corner limitation and the cascade on r4's A-B-C subset.
  (1) solver.wrap (the solver docstring, "Wraps"): a segment whose chord
  cuts a sharp edge or vertex is measured as the taut geodesic round it
  at the cord's radius. Tried in order, each measured on rung 1.4's lip
  at mk2's 0.3 mm spacing (wrap off: 195 % peak to peak, the polyline
  23-50 um short): the chord's T / L geometric stiffness (unstable) -> an
  FD Hessian of the wrapped length; wraps switched on by the chord's
  samples (length jumps) -> detection only nominates, the turn alpha
  decides; phi from the detection-time sense (wraps dropped) -> the short
  way at the iterate; tangent-plane contact catches on wrapped particles
  (spikes) -> wrap_owned; the |u|^1.5 law at the surface -> a convex
  quadratic band and the secant radial stiffness (Newton oscillated x ->
  -x); beta geometric damping on wraps (2.5-4 % drag across the edge) ->
  removed, the axial Kelvin-Voigt kept; hand-off dips of 2 % every
  10.9 ms -> detection on the chord's ends and its predicted chord too.
  (2) The calibration, test_4_1_corner (lip, frictionless, 0.3 mm
  spacing, 0.18 mm cord radius, 0.44 m/s), over 1000 steady substeps:
  drawn run T / mg mean 1.00236, rms 0.00043, max |T - mg| / mg 0.299 %;
  hanging run 1.00000, rms 0.00121, max 0.240 %; the polyline round its
  wraps 1.6-18.1 nm from the exact taut path (laid stretch 13.76 um);
  bit-identical twice; events []. 84 s.
  (3) The cascade, test_4_1_cascade, at mechanics' friction (the scene's
  cord-section mu), the no_hop variant (mk2 GOAL.md), f0 = 0, adaptive
  at omega dt 1.2, d = 0.8 x 30 = 24.000 mm min-jerk over 0.2 s, held
  17.68 ms (8 periods at 2843.1 rad/s). 374 particles, 48431 substeps,
  1060.7 s of simulation wall (21.90 ms each; dt 4.6-5.7 us under wrap
  against 8-9.7 us with it off), 1422 s for the test. B moved 23.98789 mm
  against tops_bases 24.00000 + take-up 1.37 um = 24.00137 (-13.48 um);
  C 47.58616 against 48.00000 - 387.64 um = 47.61236 (-26.20 um);
  tolerance 326.32 um (spacing 0.3 mm + sum T l / EA 26.32 um); events
  [] (penetration, cable_slack, pin_ratio silent). Tensions at the hold:
  drive _solve_cascade 1.75040 N, clear segments 1.58726-1.71823 N
  (-9.32 .. -1.84 %); chain A-C 0.79453 N, clear segments 0.93068-
  0.99891 N (+17.14 .. +25.72 %) - printed, not a criterion here (rung
  4.2 is the tensions rung).
  What it took, past the calibration, each found on the cascade with a
  probe (out/rung4.1-scratch4): (a) a single nominated feature per
  segment flipped between the 25 um rim edges of A's bore (a saddle
  curve, 3.6 deg a facet; vertices 581/582 microns apart): 15-24 N
  spikes, an overload of 163 N at 36 ms, non-finite by 50 ms -> WRAP_K =
  6 candidates per segment, deduplicated, the length the max over them
  (each wrap is a lower bound on the true path), and neighbours' features
  shared (k_wrap_share), the winner in slot 0; (b) still non-finite at
  40-50 ms: at a vertex the max-of-lines has a kink across the cord, and
  Newton threw the cord sideways over it each pass -> isotropic Coulomb
  friction at the wrap (the lateral slip along the edge damped with the
  axial, one cone); (c) a 112 N transient at 62.5 ms on the A-C chain
  (recovered next substep) and non-finite at 92.55 ms: k_cable_known's
  crease solve between two faces of A's chamber whose normals were
  opposite (det = 1 - cos^2 = 0, the drive's dv_slip NaN at particles
  134-135) -> a crease needs det > CREASE_MIN_DET (2e-3, ~2.6 deg off
  facing), else the closest wall holds alone. An edge's extent bound in
  seg_slot (a phantom wrap off the edge's line) went in as a safeguard;
  it changed no substep of the cascade. Wrap-off paths are unchanged.
  Why not mu 0 (the rung's first text; amendment A): the exporter lays
  the rest by frictionless statics from the laid particles, but B's
  weight is carried by contacts only friction holds - at mu 0 the same
  rest is out of balance by 0.62 N at the first substep and non-finite
  at substep 5 with wrap OFF; and with wrap on the lateral kink at the
  bore's vertices throws the cord sideways with nothing to stop it (spike
  at 24.6-24.9 ms). The frictionless slide stays a known limitation.
  Also measured: with wrap OFF at design mu the cascade meets the same
  criteria (384 s wall) - amendment C's "wrap off blows up at design mu"
  came from a mu-0 probe. Regression after the change: the fast subset
  31 passed (504 s), rung 1.4's two tests 2 passed (486 s).
- 2026-11-05 (rung 4.2, passed): three columns with lip friction - the
  tensions.  (1) Built: the exporter lays the A-B-C subset on all of the
  layout's columns (export(columns=); a drive cord and a chain A-C at
  each column's angle, the whole tip load on C; the subset's default is
  still rung 4.1's one column), level4.lip_tensions (rung 4.1's cascade
  on three columns, the no_hop variant, f0 = 0, adaptive at omega dt 1.2,
  wrap on; mu = lip_friction 0.05 on cord-section, the subset's only
  contact pair - the scene's cord-fairlead 0.05 and cord-drum 0.1 have no
  body here; no body-body contact at tier 1) and test_4_2_tensions: each
  run's tension read over its clear segments (free, unwrapped, axial),
  time-weighted over a window of 8 periods of the slowest axial mode AT
  the window's pose (5359.8 rad/s at f 0.4, 9.38 ms), centred on the
  minimum-jerk draw's midpoint (t 0.12 s: the largest speed, zero
  acceleration, so the window's mean carries no inertia); against
  _solve_cascade for one column's share of the loads (P / 3 and the
  weights / 3, mechanics' own per-column `loads`): A side T1 = 0.91632
  N, C side T2 = 0.78312, the drive inside A T_a (1 + k1) = 1.70819;
  the wrap at B's top hole from the exporter's taut lay at f 0.4,
  179.957 deg (e^(mu theta) 1.17004; A's top hole 179.743 deg): not pi,
  the runs either side lean by the radial offsets between their ends.
  (2) The first run (3304 s) failed: the drive cord, sliding up A's
  chamber, crossed a 20 um square step at the bottom of A's land slot
  (mk2's build.FACE: the slot cut 20 um into the bore, so the bore below
  stood proud of the slot's floor), took single-substep spikes of 527 N
  at 45.65 ms and 1676 N at 73.91 ms, and at 78.02 ms was thrown through
  A's wall (51 kN), the stack held by the trapped cord from there.  Fixed
  on the mk2 side, not in the solver: build_section(flush=True) slots
  the land and collar rings before their union with the wall, the
  exporter meshes the sections that way (the slots' floors flush, the
  part as designed; the shop's solids unchanged) - mk2 GOAL.md; known
  limitations, Wraps.  (3) Passed (2541.96 s test wall, 2502.9 s of it
  the run: 56,878 substeps of 3.58 - 5.68 us at 44.0 ms each, 1124
  particles; events none; peak segment tension 41.3 N at 132.9 ms, one
  transient): windowed, column 0/1/2 - A side 0.89858 / 0.90647 /
  0.89828 N (-1.94 / -1.08 / -1.97 %), C side 0.76187 / 0.76729 /
  0.76204 (-2.71 / -2.02 / -2.69 %), drive inside A 1.77381 / 1.77500 /
  1.77500 (+3.84 / +3.91 / +3.91 %); A / C at B's top hole 1.17943 /
  1.18139 / 1.17878 against e^(mu theta) 1.17004 (+0.80 / +0.97 /
  +0.75 %); the drive's out / in at A's top hole 1.16889 - 1.17050
  against 1.16983 (printed).  Held at the end (no criterion: a held
  stack's friction is indeterminate): chains A 0.758 - 0.766, C 0.732 -
  0.739 N, drives 1.67 - 1.86 N.  (4) Rung 4.1's carried finding: its
  "+17..+26 % on chain A-C" was the chain's A side (the only clear part
  of it at the hold - the C side runs 0.07 mm off both walls of the B-C
  chamber) printed against T2: T1 = e^(mu pi) T2 is +17 %; its drive at
  -2..-9 % lay between the frictionless statics (1.6153 N) and the moving
  one (1.7504).  Not a model difference.  Rung 4.1 and P.8 re-run on the
  flush meshes: 3 passed in 1835.55 s (4.1's cascade B -12.37 um, C
  -23.34 um against tops_bases + take-up; drive -11.77 .. -0.47 %, chain
  +1.23 .. +8.92 % over _solve_cascade's moving T2 at the hold; P.8 as
  before).  (5) The substep: tried and dropped, a narrower adaptive
  decision (known limitations, the adaptive substep; out/rung4.2b/
  solver_narrow_holds.py) - 34 - 50 us until the guard raised at 41.9
  and 84.5 ms on cords bridging the A-B chamber.  The package is
  unchanged; the rung runs at the margin rule's 3.6 - 5.7 us, 42 min of
  its 45-min budget - recorded as a finding (runtimes.csv): 4.3 - 4.5 on
  the same subset will sit at the budget too.
- 2026-11-05 (rung 4.3a, passed): rung 4.3 (the tackle round B's
  collar) failed three builder attempts on the tackle's saddle corner
  and was split: 4.3a lands what the attempts proved, 4.3b calibrates the
  saddle (known limitations, the saddle corner), 4.3c runs the tackle.
  (1) The solver compiles without Warp's backward pass
  (set_module_options enable_backward False; nothing in Involve
  differentiates): attempt 3 measured the module's compile at 13.5 min
  with the adjoints of the wraps' Hessians and 35 s without.  Checked
  bit-identical here: rung 4.1's corner run, sha256 of every recorded
  array and the final particles, the same with and without (75.7 s run).
  (2) The exporter's tackle (mk2 src/scene.py: export(tackle=True) - one
  cable ACE_i a column, the drive from a drawn end on A's groove line in
  over A's top hole, down A's chamber, through B's collar slot, under B's
  base, up the return slot to A's top anchor (a mid-cord pin with the
  wrap's capacity) and on as chain A-C; held_loop, foot, rest_on, expect,
  output_rate; mk2 test_abc_tackle), level4.tackle / tackle_walk /
  ace_runs / tackle_mode, and test_4_3a_as_built: mk2 AS BUILT (B's two
  drive slots merged at DRIVE_RETURN_DEG, F3), the U laid where the guide
  threads it, B standing on nothing the cords give it.  (3) Attempt 1's
  open item, fixed in the test's reading (_ace_state): the cable's parts
  are now found by index along the cord - where it enters A (after the
  last particle outside A's bore before the pin), the loop's bottom (the
  lowest particle from there to the pin) and the loop itself (the bottom
  and its neighbours joined by non-axial segments: the U between the two
  strands).  Before, "inside A's bore" by radius read the drawn end, past
  B's base once B rose, as the loop's bottom (attempt 1: -20.9 mm), and
  "the particles below B's base" was empty once B fell past the U, so the
  loop check passed on no particle at the as-built run's end; T_h and T_a
  are read over axial unwrapped segments with contacts allowed (the two
  strands run 0.02 mm from A's bore, inside the contact margin: attempt
  1's "no clear segment" in every column).  (4) Measured (60.09 s test
  wall, 568 substeps over 1 ms decided at 100 kHz, 1650 particles):
  pin_ratio at all three of A's anchors at the first frame (10 us; the
  exporter's static ratio 28.399 against the wrap's capacity 3.514, the
  chain against a snug drive); the cords pull B DOWN at every frame
  (-1.01 .. -2.30 N along z); B falls 205.5 um and C 186.9 um in 1 ms;
  the U found in every column at every frame, 15 particles in all, none
  on B at any frame (its lowest centre from 180 um under B's base to
  9.6 um above it as B falls past it into the merged slot); penetration
  and cable_overload silent.  The simulator shows F3 correctly: a pass
  for Involve, a finding for mk2 (its GOAL.md).  The tackle itself is
  parked for 4.3c (out/rung4.3c/: the test, the solver experiments).
- 2026-11-05 (rung 4.3b, third attempt: the calibration passed, the
  stability check did not - parked, out/rung4.3b-attempt3-*.patch;
  landed 2026-11-06 with the A-top-hole chatter moved to rung 4.3c, see
  the entry after this one): the U round mk2's filleted web - a
  calibration, and a design change on the mk2 side.  (1) What the first
  two attempts left (known limitations, the saddle corner): on mk2's
  first filleted web (radial drive slots, the web's base corners and the
  slots' floors filleted) the cord slid into the slot's floor-and-wall
  corner, a curved concave valley where the floor's torus fillet and the
  wall's cylinder fillet meet, and the crease and seat rules threw 83 N
  and 28 N at mu 0; three generic solver changes each fixed one
  mechanism and exposed the next (out/rung4.3b-wip2.patch, not landed).
  (2) Why the cord went there (this attempt, out/rung4.3g's probes on the
  exported lay): the U is one plane - the two strands' vertical lines and
  the chord under B - whose normal is the radius at the web's mid-angle,
  and the radial slots' fillets had their axes 6.9 deg off it; the
  cord's curvature then has a component along the fillet that friction
  (tan 6.9 deg = 0.12 against mu 0.05) cannot hold, and the loop walked
  along the fillet into the corner.  A pulley with a fleet angle.  (3)
  The design change (owner-sanctioned, mk2 GOAL.md "the tackle's web
  squared to the loop"): B's drive slots cut with walls parallel to the
  web's mid-line, so the fillets' axis is the loop's normal; the floor's
  fillet dropped (nothing bears there; OCC refuses it against the
  parallel walls above ~0.36 mm); mechanics' loop plane
  (tackle_strand_r: the strands leave A's top holes over A's bore,
  7.82 mm; tackle_plane 7.701 mm) checked clear of B's OD round the
  fillets (tackle_clearance: 65 um).  The exporter's variants keep the
  radial slots (drive_slots_parallel False).  Two probes on the way: with
  the calibration's ends at the chamber's mid-radius (the first
  scene.saddle; plane 7.632 mm) the cord's sphere reached 3 um into B's
  OD's square corner where the fillet cut the collar away, and the
  frictionless slide threw 3 - 21 N there (a particle seated between the
  fillet and that corner); at mechanics' plane, nothing.  (4) The lay
  (involve.lay.even_particles, scene.lay(even=True)): the particles at
  the solver's spacing all along, the chords evened to 1e-12 m.
  taut_particles' refined U (0.2 mm against the strands' 0.3) lost 7.6 um
  of length as the strands' segments slid in (attempt 2), the tension
  falling 15 % over 25 ms; _relax's own evening left the U's chords
  ~10 % long (each push outward lengthens the chords either side), so
  the arc fractions are shifted by the accumulated chord error each
  round.  (5) test_4_3b_saddle (level4.saddle: B fixed, 307 particles at
  0.30 mm, laid at 2.7576 N; settle 5 ms, minimum-jerk ramp 10 ms to
  0.1 m/s, 25 ms steady; dt 5 us = penetration target / 2v; wrap on as
  HEAD has it - no segment wrapped: the fillet's facets turn up to
  3.48 deg, under WRAP_MIN_TURN_DEG; a fillet is smooth to the wrap
  model while its facets turn under 10 deg, a deflection under R (1 -
  cos 5 deg) = 2.05 um on the 0.54 mm fillet, and the exporter's is
  0.5 um).  The bound (a) is derived term by term in the test's
  docstring: the capstan staircase mu phi_max, the chord elevations
  (frictionless, a particle balances cos e1 / cos e2: at most ln(1 /
  cos(phi_max / 2)) = 0.0222 plus J = 0.0131 for each fillet tangent
  line on the fed side), and the facets' tilt sin(1.74 deg) = 0.0304 a
  radian of turn.  The chord terms were added after the first probe
  showed the frictionless chain carrying 1 % more tension in the turns
  than in the strands (a chain on an arc carries 1 / cos(phi / 2) of the
  run into it while a particle sits on the tangent line) - a property of
  the discretised chain, not a tolerance.  Measured: laid turn 179.814
  deg (e^(mu Theta) 1.16990 at mu 0.05), particle turn 24.08 deg, turn
  radius 0.7191 mm.  mu 0.05: (a) worst / bound 0.563 (|ln(T / T_in) -
  mu Theta_fed| max 0.0796); T_out / T_in of the means 1.16871 (-0.10 %),
  instantaneous 1.100 - 1.243 (the passing rate, v / h = 333 Hz, and the
  strands' 2.3 kHz transverse mode); (b) through-length - taut
  relaxation +4.6 / +1.2 / +0.07 nm at 15 / 27.5 / 40 ms (allowed the
  relaxations' own 77 nm), the chords 15 - 17 um short of it; (c) the
  largest one-substep change 0.0219 N (the first substep), 0.10 of its
  band; (d) bit-identical twice.  mu 0: (a) 0.585 (0.0688); (e)
  |ln(T_out / T_in)| max 0.0607 against 0.1828, of the means -0.073 %;
  (b) +3.6 / +0.8 / +0.8 nm; (c) 0.0587 N (first substep), 0.30 of its
  band.  Events none.  2 passed in 1102.8 s (101 s a run; the rest is
  the CPU relaxations of (b) and the per-substep profile of (a)).
  Criterion (b) reinterpreted, said in the test: the solver's chords
  are micrometres short of the arc on a smooth fillet at this spacing
  (a polyline's property), so the cord's length through the U is taken
  along the taut path between each pair of particles.  The sharp saddle
  and the curved concave valley stay known limitations, reworded.
  Package: lay.even_particles only (no solver change).
  (6) The stability check (out/rung4.3g/tackle_probe.py: level4.tackle,
  mk2 as built now, from t = 0 to 65 ms): no CouplingUnstable (rung 4.3
  on the square web died at 39.6 ms), no monitor events, B drawn up
  4.76 mm; the U quiet.  But from ~22 ms, as the draw speeds up, the
  drawn strand chatters where it leaves A's top hole at each column
  (world z 150.6 - 152.0 mm, r 7.86 - 8.0 mm, the particles 180 um - a
  cord radius - off A's relief wall): one-substep tension changes of 0.3
  - 1.34 N on 1 - 2.4 N segments (median 0.37 of the tension; 3378
  substeps over 0.5 N in 40 - 65 ms), deterministic (the same at
  44.30 ms in two runs).  Not the fillet's; a cord sliding along A's
  top-hole wall and rim at 0.2 - 0.5 m/s.  Spikes by the rung's terms,
  so 4.3b was not passed then: the next step is that contact (A's top
  hole), not the U.
- 2026-11-06 (rung 4.3b landed): the third attempt's two patches
  (out/rung4.3b-attempt3-mk2.patch, -involve.patch) applied to 4610f20
  unchanged and re-verified; the rung is the saddle calibration
  (test_4_3b_saddle), and the stability of the full tackle - the chatter
  at A's top hole the probe found - is rung 4.3c's (known limitations).
  Package: lay.even_particles only (additive; no solver file changed).
  Re-measured, the same to the printed digit as the attempt's: mu 0.05
  (a) worst / bound 0.5634 (max 0.07958), T_out / T_in of the means
  1.16871 against e^(mu Theta) 1.16990; (b) +4.649 / +1.181 / +0.074 nm
  against 78.1 / 76.7 / 76.7 nm allowed, the chords 15.1 - 17.1 um short;
  (c) 0.021858 N, 0.0966 of its band; (d) identical byte for byte.  mu 0:
  (a) 0.5845 (0.06881); (b) +3.636 / +0.784 / +0.766 nm; (c) 0.058747 N,
  0.2985 of its band; (e) |ln(T_out / T_in)| max 0.060735 against
  0.18281, of the means -0.073 %.  No wrapped segment, no events.  '2
  passed, 12 deselected, 22 warnings in 1074.99s (0:17:54)' (97 s of GPU
  a run).  The probe (out/rung4.3b-land/tackle.txt, 980.7 s wall): 'END
  t 65.0000 ms, 34262 substeps, CouplingUnstable: None', no events, B
  +4756.5 um, largest one-substep change 1.3397 N at 62.32 ms (ACE_2,
  19.85 mm above B's base), its per-substep rows bit-identical to the
  attempt's run.  mk2: tests/test_scene.py + test_layouts.py '25 passed',
  test_design -k tackle_web '2 passed'.
- 2026-11-06 (rung 4.3c, passed): the tackle round B on mk2 as built
  now, and the tessellated rim.  (1) The chatter at A's top hole (the
  known limitation rung 4.3b left), diagnosed from a checkpoint at 40 ms
  (out/rung4.3c2/probe.py, trace.py: every substep's contact state,
  wrap candidates and velocities of the drawn strand's particles): no
  particle there was a contact - the strand turning from A's bore into
  the 0.8 mm radial top hole, and out of it down A's groove, is held by
  the wraps round the hole's two rims - and the wrapped segment's
  feature alternated, substep by substep, between the two rim edges
  either side of the hole's bottom vertex (directions (0, -1, -0.035)
  and (0, 1, -0.031): a V of ~3.8 deg along the rim) while the particle
  on the rim moved 1 - 2 um sideways at 0.2 - 0.4 m/s with its sign
  flipping every substep, a ~4-substep limit cycle; the wrapped segment's
  tension jumped 0.4 - 1.3 N with it.  Neither of the design memo's
  mechanisms (out/saddle-design/DESIGN.md: multi-plane contact in
  concave regions, smooth wraps over curved convex surfaces under
  WRAP_MIN_TURN_DEG): the wrap model's max over a sharp tessellated
  rim's edge lines, whose kink at a vertex across the cord the Newton
  passes' matrix cannot see, on a cord that slides through the hole and
  so has no sideways static friction.  (2) The fix, generic (solver
  docstring, "Tessellated rims"): a sharp edge knows the sharp edges
  continuing it within WRAP_MIN_TURN_DEG (rim_neighbours, host; wrap_m
  is now a 4x4 per slot: the edge's length and neighbour flags, the
  neighbours' far vertices, and row 3 the line found), and a segment
  measured round such an edge is measured round the deepest tangent line
  of the chain's C1 interpolant (quadratic Beziers between the edges'
  midpoints, the shared vertex the control point; within 0.4 um of the
  chain on A's hole, inside the mesh's 0.5 um deflection) - the length
  over the curve itself in a valley, C1, its gradient the plain wrap's
  round the optimal line, and seg_hessian adds the envelope's sideways
  stiffness L_xu L_ux / |L_uu|.  The search (safeguarded Newton in u on
  central differences, RIM_NEWTON 6 steps; RIM_ETA 1e-3) runs once a
  segment a refresh in k_rim_lines - at the substep's start, before each
  Newton pass at its iterate, after the apply, and before the host's
  segment lengths (the laid rest lengths) - and every other reader takes
  the line it left: run inside every length, gradient and Hessian it
  made a substep 4.3x slower (124.5 against 28.5 ms), cached 1.25x
  (35.5 ms).  Edges with no such neighbour take the old code path: rung
  4.1's corner on the CPU backend is bit-identical to HEAD (sha256 of
  every recorded array and the final particles); on the GPU it differs
  in the last bits (4.6e-10 N, 2.8e-17 m: the compiler fusing
  multiply-adds differently in the changed functions), and passes as
  before (|T - mg| / mg 0.00299 / 0.00240).  From the same 40 ms
  checkpoint over 150 substeps: largest one-substep change 1.2935 N (HEAD;
  97 % of substeps over 0.1 N) against 0.0201 N.  Over the probe's 20 -
  40.5 ms of draw: HEAD 1471 substeps over 0.3 N of 5451, median 0.174
  N, largest 1.3037 N; now none over 0.3 N, median 0.0011 N, largest
  0.1246 N.  (3) The scene: level4.tackle's variant None (mk2 as built
  now; drive_web is no longer needed) at TACKLE_ADAPTIVE 1.2 (rung 4.2's;
  the as-built run keeps its 0.6, AS_BUILT_ADAPTIVE).  (4)
  test_4_3c_tackle (attempt 3's test restored, its helpers
  _pin_ratios_now and _run_tackle): 1656 particles, 39904 substeps,
  dt 2.54 - 4.63 us, 1413 s of run, 35.4 ms a substep; no CouplingUnstable,
  no events.  The rate: end / B 2.001089 against the walk's 2 (+0.054 %;
  tolerance 1 % + strain 0.022 %), B 11.98995 mm at the end for d 12.
  Windowed (66.6 - 73.4 ms, 8 periods at 7426.5 rad/s): T_h +1.12 /
  -0.69 / -0.68 % of _solve_cascade's 0.92104 N (3 sections, running),
  T_a +1.11 / -0.74 / -0.72 % of 0.78715 N; chain A-C's sides within
  0.53 %.  A's pin, the ratio of the windowed side tensions the
  pin_ratio monitor reads: 1.14582 / 1.17706 / 1.16714 against
  mechanics' running expression max(T_a, T1[0]) / min evaluated for the
  3-section stack, 1.16410 (-1.57 / +1.11 / +0.26 %); r4's
  L.anchor_ratio['A'] 1.44861 is the 4-section figure (chain B-D adds
  to T_a's load) - physically wrong for this scene, as attempt 1 found;
  the largest at any frame 2.4861 (the collapsed static ratio the settle
  leaves, 2.40 - 2.42, at the draw's start) under the capacity 3.51359.
  Attempt 3's pin_ratio firing at 24 - 26 ms (3.58 - 4.56) does not
  recur: it was the chatter's, not the anchor's (mk2 GOAL.md, "the
  tackle as built, run").  The loop: 7 - 11 particles a column, none off
  B's surface at any frame, its bottom 180.000 - 180.004 um under B's
  base.  Criterion reinterpreted, said in the test: "every loop particle
  in contact with B" read as the solver's contact STATE is physically
  wrong on the filleted web - the U's middle particle on the web's flat
  bears no load, the solver releases it and catches it again, and it
  was free, lying on the face, in 61 - 63 of 128 frames (the first run
  of the test failed on that alone); the same property is checked by
  position: a contact on B, an end of a segment wrapped round B's edge,
  or a particle within the penetration target of a cord radius from B's
  surface (_ace_state's b_mesh).  One-substep changes: 0 - 20 ms 0.19 N
  at the second substep (chain A-C's segment beside A's top pin as the
  lay's contacts start, 0.04 N by the fourth, 2.5 mN by 7 ms - the
  0.78 N rung 4.3b's probe printed at the first substep was its reading
  of the unsolved t = 0 tensions, 0, against the laid 0.783 N); the
  draw 0.1246 N at most (22.5 ms, the drawn strand at A's top hole's
  outer rim, 0.44 N cord), 24 substeps over 0.1 N of 31546; the hold
  9 mN.  '1 passed, 14 deselected, 22 warnings in 1448.12s (0:24:08)'.
  The test's print of the largest one-substep change now starts at the
  second substep (a print, changed after that run).
  Re-runs with the change: rung 4.1 (corner, cascade) '2 passed, 13
  deselected, 22 warnings in 1142.53s' - corner max |T - mg| / mg
  0.00299 / 0.00240 as before (CPU bit-identical, above), cascade B
  -16.66 um, C -32.22 um against 326.32 um; rung 4.2 '1 passed, 14
  deselected, 22 warnings in 1839.45s' - A, C, in within -0.28 .. +0.60 %
  of _solve_cascade, the chain at B's top hole A / C 1.16954 against
  1.17004; rungs 4.3a / 4.3b '3 passed, 12 deselected, 22 warnings in
  1126.56s' - the saddle's numbers identical to rung 4.3b's record (its
  web's edges have no rim chain: T_out / T_in of the means 1.16871, (c)
  0.021858 N); the fast regression subset '31 passed, 71 deselected, 22
  warnings in 523.45s'.
- 2026-11-06 (rung 4.4a, landed and measured; not a ladder row): the
  whole r4, its pieces landed from rung 4.4's three attempts, and its
  stroke measured.  (1) Format: `Body.wrap` (default true; scene.py's
  docstring).  False leaves a body's sharp edges out of the wraps (its
  fturn zero, no rims): a cord on it is its particle contacts and chords.
  The exporter sets it on the drum, whose helix crests (0.08 - 0.14 mm,
  two sharp corners closer than the spacing, crossed at the fleet angle)
  threw the drive cords 23 - 57 N a substep at rest when wrapped (attempts
  1 - 2), and guards the chord's error (mk2 scene.drum_chord_error: 0.684
  um at the 7.74 deg fleet, at most 0.84 N on the hub's run against
  run_hub_tension 2.76 N; known limitations).  (2) Bug fixed: a knot's
  bead (0.54 mm radius against the cord's 0.18) was left to wrap
  ownership like any particle (wrap_owned) when its nearest feature was a
  sharp rim, and the wraps hold only the cord's radius: on r4 every bead
  started free 0.19 um inside the band, the snug strings lost their 27.6
  mN within 15 us and the beads flailed at 0.05 - 0.14 m/s, 18 - 20 N a
  landing.  is_bead (a particle larger than a neighbour) now keeps its
  own contact in k_contact_catch, k_particle_contacts and k_lay_contacts.
  test_4_4a_bead (level4.bead_seat: mk2's cord, the exporter's bead and
  snug tension on a cord_hole_diameter 64-gon hole in a plate the tip's
  thickness, wraps on, no gravity; every segment within 1 % of the laid
  T0 at every substep, the bead within the penetration target of its
  seat; wrap off as the control): at HEAD (CPU) the tension fell to 0
  within the 10 ms, now 0.027576 N throughout and the bead still to the
  nm.  (3) k_wrap_detect skips a body with no wrap feature (wrap_any,
  host; the solver docstring "Bodies without wraps, beads") before its
  mesh queries - r4's 274k-face drum was 21.6 of 67.7 ms a substep in
  attempt 2's profile.  Bit-identical on the CPU backend: rung 4.1's
  corner, HEAD 8406c98 against this tree, sha256 8fbe1e36...373c both
  (every recorded array and the final particles; max |T - mg| / mg
  0.00299 / 0.00240); and r4's extend scene 8 substeps with the skip
  against wrap_any forced to 1 on every body, sha256 45cd69a3...a0d0
  both (out/r44a/corner_hash.py, skip_ident.py).  (4) Kept from the
  attempts, mk2 side (mk2 GOAL.md, rung 4.4a): the foot_fairlead variant,
  stroke_angle (export's f1 now defaults to None), the lay-only `bend`
  feature and the strings' even, straightened lay - the last because of
  the lay defect now in the known limitations.  level4.extend / takeoffs
  and test_4_4_extend stay as rung 4.4b's drafts (the test skipped);
  _takeoff_crossing's IndexError (attempt 2's run3) fixed in the measure:
  the wound stretch ends where the cord stands OUT from the winding
  radius, and the pin's segment always counts - the particle attempt 2
  read 0.74 mm under r_w was 0.56 mm inside the barrel (the pin stands on
  the groove floor, solid from 0.02 to beyond 1.5 mm under the cord's
  centre, no anchor hole within 17 deg / 1 mm: out/r44a/anchor.py), the
  discarded inertial mode's penetration; the explicit run below never put
  a string particle 0.1 mm under r_w.  (5) Discarded, not landed:
  solver.adaptive's 'retry' (its retried interval tripped the guard
  itself), coupling_inertia (fails rung 2.3's hang: 4x the weight in 3
  substeps) and three implicit couplings (attempt 3: a per-body or
  per-pass Newton step cannot converge against friction dampers flipping
  between ~0 and 1e8 N/m as contacts stick and slip, the cross terms
  between bodies equal to the diagonal) - known limitations: implicit
  cable-body coupling needs a monolithic solve with the bodies' DOF
  inside the cable solve and the friction iteration.  (6) The coupling
  guard over-counts on r4 (attempt 3's finding, known limitations): B
  read at 213,885 rad/s mainly from ACE_i[546], one 0.3 mm segment from
  A's top-anchor pin [547]; a finite-difference stiffness with the
  friction held is 4.6e7 N/m, a true omega ~1.3e5 rad/s; P.6's 15.5 min
  projection for 4.4 does not hold.  (7) THE MEASUREMENT (out/r44a/
  measure.py, measure.txt, measure/frames.json): level4.extend() -
  variant foot_fairlead, wraps on (none on the drum), explicit coupling,
  solver.adaptive omega dt 1.2, B, C, D+tip on their slides, the drum's
  angle on routes.stroke from f 0 to 1 over L.extension_time after the
  20 ms settle, 5 ms held: 4597 particles, the scene's duration 0.491220
  s (stroke 0.466220 s from 0.02 s).  Solver init 204.6 s (host: the
  features of 7 meshes).  dt 3.279 us (prospective omega 365,239 rad/s,
  B held 213,711; C 28,154, D 10,862) from the start to 27 ms; then 3.759
  us (prospective 318,523, B held 152,750 - 152,012) to the end, but for
  one interval back at 3.279 us at 32 ms (B held 213,057: B's held count
  flips with A's top-anchor contacts).  So B's held omega does fall as B
  leaves A's anchor - 213.7k to 152k by 27 ms, B 14.6 um up, the drum
  4.2 mrad round - not smoothly but by the contact count, and the
  decision's prospective count only 365k to 319k: a 15 % longer substep
  in the window.  71.4 ms a substep in the first interval, 83 - 86 to
  26 ms, 88 - 93.5 after as B, C and D move (B 52.1, C 43.7, D 36.3 um
  up at 33 ms).  Events: pin_ratio at A's top anchor in all three
  columns at the first frame (1 ms: 6.004 / 6.030 / 6.003 against the
  capacity 3.514; the exporter's statics 6.38, mk2's finding) and none
  else to 33 ms.  Largest one-substep tension changes: 0.25 N on ACE_2's
  segment 540 at the first substeps (the lay's contacts starting), then
  only the blade strings at the skirt fairlead's bend (segment 335):
  slack, they are struck 0.1 - 2.3 N for one substep and back to 0
  (17 strikes in 33 ms, none over 2.33 N).  Then at 33.564 ms S_1's
  free run between the barrel and the skirt (segment 316, slack) went
  0 -> 782 N in one substep,
  7 kN, 13 kN, 163 kN within 40 us - rung 2.3's slack-cord regime, the
  plan's risk 4 - and at 33.726 ms the guard raised CouplingUnstable on
  B (omega dt 1.592), the run's end: 10,062 substeps in 862.2 s, 85.69
  ms a substep.  The 50 ms the rung asked for were not reached; the
  strings are the reason, not the coupling (known limitations: the snug
  strings).  Projection for the whole 0.491 s stroke at the window's
  rate - 266 - 305 substeps a simulated ms at 85 - 93 ms each, 25 - 26 s
  of wall a simulated ms - is 3.4 - 3.6 h of GPU (plus the 3.4 min of
  init); that is rung 4.4b's budget at the explicit scheme, an upper
  figure if B's omega keeps falling as B rises (the plan's geometric law
  puts B's substep at f 0.1 1.8x its collapsed value), not a measured one
  past 33.7 ms.  And 4.4b cannot run until the slack blade strings stay
  bounded.
  The same scene on the CPU backend (out/r44a/measure_cpu.txt; 0.30 s a
  substep) runs the same dt history and the same poses to the micron, and
  passes 33.6 ms without the blow-up (a string particle at 2.8 m/s by
  35 ms): where a slack string blows up is decided by last-bit
  differences, as a chaotic regime's is.  Re-runs with the change:
  fast regression subset with test_4_4a_bead '32 passed, 72 deselected,
  22 warnings in 574.14s'; rung 4.3c '1 passed, 16 deselected, 22
  warnings in 1500.44s' (its numbers as recorded: rate 2.001089, T_h
  +1.12 / -0.69 / -0.68 %, 35.70 ms a substep); rung 4.1 (corner,
  cascade) '2 passed, 15 deselected, 22 warnings in 1122.78s' (corner
  0.00299 / 0.00240; cascade B -16.66 um, C -32.22 um, as recorded).
  mk2's CPU tests (test_scene, test_layouts, test_design) '63 passed, 32
  warnings in 679.55s'.  No runtimes.csv row (4.4a is not a ladder row).
- 2026-11-06 (rung 4.4a, attempt 2; not a ladder row): the snug blade
  strings kept at rest, and the stroke measured to 98 ms.  (1) Why the
  strings lost their tension (attempt 1: 27.6 mN to 0 within 20 us, not
  the bead): two causes, one in each code base.  The lay is an
  equilibrium of the lay's model (chords against the meshes), not the
  solver's (wraps round the features, one-plane contacts), and a snug
  string has 0.8 um of stretch over 175 mm - 1 % of its tension is 8 nm
  of path; one 0.3 mm segment at the skirt's bend read 27.8 um longer
  round its wraps than its chord.  And the bend itself is a saddle (mk2
  GOAL.md, rung 4.4a attempt 2): the string, 49.9 deg off radial, turns
  over the skirt groove floor's square edge and is pulled along it by
  0.77 T into the groove's wall - relaxed at constant tension in the
  solver's own model it moved 0.4 - 0.8 um a pass for 1500 passes and
  never came to rest.  (2) Format and physics: `solver.lay_settle`
  (scene.py's docstring; Solver._settle_lay; default 0, every earlier
  scene unchanged): before t = 0 the pretensioned cords run that many
  substeps at solver.substep, every body held, the clock held at 0, the
  rest lengths re-set after each from the solver's own lengths at the
  laid tension, under the run's velocity damping; then the velocities
  are zeroed.  A velocity-zeroing descent (its first version) left a
  90 mm free run's first mode unrelaxed (~600 rad/s, 1e-4 a pass) and it
  rang at 14 mm/s once released.  The exporter sets 400 for the whole r4
  under wraps (r4: 9.1 um the first pass's largest move, 0.39 nm the
  400th; 67.7 s of init on the GPU against attempt 1's 204.6, the rest
  being the wrap-detect skip).  mk2's variant `fairleads` squares the
  skirt's fairleads as foot_fairlead squared the fingers', and
  level4.extend runs it (EXTEND_VARIANT).  (3) test_4_4a_snug
  (level4.snug_hold, CPU child): extend()'s scene, wraps on, 1 ms at the
  substep the free scene's first interval takes (3.279 us, 305
  substeps), B, C and D+tip held where laid; every S_i segment within
  SNUG_TOL 1 % of the exporter's snug(L) 27.576 mN at every substep:
  S_0 0.99926 - 1.00062, S_1 0.99790 - 1.00177, S_2 0.99881 - 1.00094,
  string particles at most 0.037 mm/s.  Why held (the test's docstring):
  free on their slides the sections start in the exporter's
  frictionless statics, not the solver's, and settle 20 - 60 nm in the
  first ms (CPU: B -60, C -49, D -34 nm); D's 34 nm is 4 % of the
  strings' stretch, a true change of tension, so a 1 % bound with free
  sections judges D's settle, not the lay.  Free, the strings read S_1
  0.891 - 1.020, S_2 0.905 - 1.010 over the ms, and S_0 0 - 21.9 x snug:
  its one segment over the bulkhead's slanted-hole exit rim (particles
  341 - 342, laid turns 2.0 / 5.6 deg) went stick -> slip from ~0.18 ms
  and read 36 - 470 mN for single substeps (out/r44a2, trace2.py) - known
  limitations.  (4) THE MEASUREMENT (out/r44a2/measure.py, measure.txt,
  measure/frames.json; attempt 1's measure.py on variant fairleads,
  GPU, a 2580 s budget): solver init 67.7 s, 4592 particles; run to
  98.000 ms of the 0.491220 s scene: 28,848 substeps in 2600.4 s, 90.14
  ms a substep (83.7 - 97.4 an interval), no exception.  dt 3.279 us
  (prospective omega 365,240, B held 213,712, C 28,154, D 10,868) to
  ~27 ms; 3.76 us (B held 152,420) through 30 - 37 ms; back to 3.29 us
  (B 212,217) at 40 ms, falling to 3.05 us (B 258,337, prospective
  392,603) at 66 ms; then 3.58 - 3.60 us (B 151,622 - 154,878,
  prospective 332,455 - 334,201) from 68 ms to the end.  So B's held
  omega does NOT fall steadily as B rises off A's anchor: it switches
  between ~152k and 212 - 258k with A's top-anchor contacts (B 0.031 mm
  up at 30 ms, 0.123 at 40, 0.705 at 68, 1.90 at 98 ms; C 3.42, D 4.93
  mm; the drum 0.527 rad), and the decision only between 319k and 393k.
  Events: pin_ratio at A's top anchor in all three columns at the first
  frame (1 ms: 6.380 against the capacity 3.514 - mk2's finding);
  cable_climb (wrap clause, S_1 21 frames from 45 ms, S_0 3, S_2 1: a
  string's particle at the barrel's take-off within reach of its own
  wound coil, s 0.014 - 0.022 against s_other 0.084 - 0.092);
  cable_off_groove (S_0 3, S_1 4, S_2 1 from 52 ms, zeta 0.25 - 0.35 mm
  off the helix).  Largest one-substep tension changes: 341.07 N on S_1's
  segment 310 at 69.42 ms (0 -> 341 -> 0 in two substeps), 93.6 N on
  it at 70.09 ms, 6.83 N on segment 316 at 42.94 ms, 5.45 N on segment
  330 at 72.02 ms, 3.39 N on S_2's 334 at 20.91 ms; 1020 substeps
  with a change over 0.05 N, 502 over 0.3 N, 29 over 1 N - all on the
  strings (the drive cords' largest 0.25 N at the start); a string
  particle at up to 1.82 m/s (70 ms).  The 50 ms the rung asked for are
  passed; whether the strings' strikes and the climbs are the design or
  the solver is rung 4.4b's to judge.  Projection for the whole 0.491220
  s stroke at the measured rate: 98 ms took 28,848 substeps (3.397 us
  mean); the remaining 393 ms at 3.58 us (the last 30 ms) is 109,800
  more, at 3.05 us (the window's shortest) 128,900: 138,600 - 157,700
  substeps at 90.1 ms = 12,500 - 14,200 s, 3.5 - 3.95 h of GPU plus 68 s
  of init - rung 4.4b's budget at the explicit scheme (attempt 1's
  3.4 - 3.6 h from 33.7 ms holds; B's omega does not lower it).  (5)
  Re-runs with the change: fast regression subset with test_4_4a_bead
  '32 passed, 73 deselected, 22 warnings in 571.40s'; rung 4.1's corner
  bit-identical on the CPU (sha256 8fbe1e36...373c, as attempt 1 and
  HEAD: lay_settle 0 changes nothing); rungs 4.1 (corner, cascade) and
  4.3c (tackle) '3 passed, 15 deselected, 22 warnings in 2612.12s'.  mk2's CPU tests
  (test_scene, test_layouts, test_design) '64 passed, 32 warnings in
  774.63s'.  test_4_4a_snug '1 passed, 17 deselected in 269.97s'.  No
  runtimes.csv row.
- 2026-11-06 (level G, the fast path - the user's decision; a boundary
  change): the user stopped the dynamic level-4 rungs 4.4b - 4.9 ("Yes, go
  with the new path, stop the workflow now.") once rung 4.4a had measured
  the whole r4's stroke at 3.5 - 4 h of GPU (explicit cable-body coupling
  at 3 us substeps, 90 ms a substep of mesh queries) and chose the fast
  path of out/fast-path-plan.md: analytic guides on bodies and
  quasi-static stepping of the tier-1 cascade, the dynamic solver kept for
  the calibrations and the tier-2/3 questions.  The plan's wording of the
  boundary change: "What is lost: dynamic events (one-substep strikes, the
  whip of a cut cable, impact at lands, vibration). Those are tier-3 /
  stop-condition-B questions and stay with the dynamic solver on short
  local scenes."  "Prescribed vs emergent" gains the rows body inertia
  (tier 1 fast path: none, quasi-static; dynamic path: as before) and the
  cord's contact surface (a body's guides where it has them, from rung
  G.2).  Every mesh case stays in the ladder; each guide case meets the
  same tolerance as its mesh version.
- 2026-11-06 (rung G.1, guides and the design check): built over two
  attempts and a machine crash (the tree survived; continued from it).
  (a) Scene format v2 (every addition optional; a v1 scene loads and runs
  as before - the FAST subset unchanged): Body.guides (cylinder, bore,
  edge - a torus section or a straight fillet, radius_minor 0 the sharp
  edge -, rim, helix, aperture, face), Scenario.stops as face-name pairs,
  Solver.mode / step / newton_tol / newton_max (stored, read from G.3),
  Scene.mesh_deflection / min_wall / design_check / acknowledged,
  Cable.drawn / running_tension (declared, no kernel reads them).
  (b) involve/guides.py (NumPy) and _guides_warp.py (Warp float64, the
  same arithmetic): every kind against proximity.MeshQuery on a
  tessellation of the same primitive at mk2's deflection, within that
  deflection, signs and normals included, the helix's groove position and
  the aperture's hole (test_G_1_guide_*; the Warp kernel matches NumPy).
  guides.interior (a patch pulled in from its boundaries; a range under 2 m
  keeps its middle half; a helix by whole turns, its phase being reckoned
  from z0).  (c) check.guides_on_mesh: every guide sampled at min(spacing,
  sqrt(8 R delta)) and held to its mesh within 2 x mesh_deflection,
  facing the part's free space; refused at start with GuideOffMesh (a bore
  0.1 mm off is refused).  Checked in the body's own frame and cached on
  the mesh bytes and the guides (not the pose), so r4 at f = 0.5 and 1
  reuses f = 0's verdicts: r4's cold check is ~6 min of CPU, the drum's
  six helices (~31k samples each, 23 s a helix against the 274k-face
  grooved mesh) most of it.  r4's exported guides lie on their meshes at
  f = 0, 0.5, 1 on variant fairleads ('3 passed ... in 547.06s').
  (d) involve/design.py, the design check (section "Design check"),
  validated: REFUSES r4 None (foot and skirt saddles, the foot's crest),
  f3 (its statics do not close), no_hop and drive_web (B's square web),
  fairleads_4a (S_1/S_2's corner: c1 and c2 at the bulkhead only); runs
  fairleads (the skirt-corner fix and the 0.86 mm string holes landed as
  the exporter's variant) with WARNs: A's top anchor 6.380 against 3.514
  on every column (the exporter's statics: 1 / 0.157), the bulkhead's
  string holes (class 5: the taut string 0.3 - 4.4 um from the 16.5 mm
  slanted hole's wall; D's knot holes 197 - 199 um against the 200 um
  margin), resin (class 7) under the foot ring's groove floor 0.420 mm
  (the audit computed 0.47 against A's relief; the part is 0.05 mm
  thinner under the lip's notches, build_foot's arc_slot cut to A.relief/2
  + 0.05 - the check measures the part), under the squared finger
  fairleads' faces 0.332 mm and under the slanted string holes' first
  half-millimetre 0.04 - 0.08 mm (where each hole leaves the squared
  slot's top at its slant: a resin wedge, the audit's 7c family).  The
  design check on r4 runs in 155 s (CPU, lays cached by the exporter).
  Against the audit's regions.csv (r4, f = 0, the cords' regions): every
  region the audit refuses the check refuses and no other, on None,
  no_hop, drive_web and fairleads_4a (the audit's `fairleads`); every
  audit WARN the check warns or refuses, except three class-7 readings on
  fairleads_4a - A/ACE_0 (0.33 mm at A's top hole) and Bulkhead/S_1, S_2
  (the tangent slot's wedge) - rays from particles at convex corners,
  whose reading depends on which particle the lay puts nearest the corner
  (the audit's own 7d); the check reads S_0's wedge there (0.11 mm).  The
  check finds what the audit had not: the class-5 string holes on every
  variant (the audit judged them in a separate table, 5a), drive_web's
  oblique approach to B's web as a WARN beside its refusal, the resin
  under the guides above.  What it does not find, by construction: the
  geometry's faults away from the laid cords and their guides (the mesh
  is cropped 6 mm round them), anything after t = 0 (a design is checked
  at several f: mk2's verify_design.py), slack, cuts, cable-cable
  contact.  Class 7 under the guides is measured over each patch's
  interior only (guides.interior, min_wall in from every boundary): at
  the patch's edge a wall ray leaves through the cut that ends it within
  microns (attempt 2's first run: 0.14 um - 20 um "walls" at every top
  hole, slot and lip notch - corners, not walls).
  (e) mk2's exporter: export(..., guides=True) writes r4's guides from
  mechanics and build (bores, rims, edges, the drum's helices, apertures,
  faces) and Scenario.stops (A/B, B/C, C/D lands and collars, the foot's
  lip and B's base); design=True writes the design-check fields; the mk2
  layout's routes (intended_routes 'mk2', _routes_n) - see the mk2 results
  below.  expected() leaves a pin ratio NaN where the statics have no row
  (f3's unheld U), which had made f3's design scene unexportable.
  mk2 results (2026-11-07, after a third interruption): mk2's design
  check was killed twice by the box's 20 GB cgroup (memory.max; no swap
  in it), not by the host's 31 GB - MeshQuery.segment_hits builds every
  (segment, face) candidate at once, and a 5 mm wall ray (WALL_DEPTH) on
  mk2's 0.5 um-deflection meshes has ~10k faces in its bounding sphere:
  31 M pairs at once for the guides' class-7 rays.  design.py's
  segment_hits_chunked cuts each ray into pieces two of the mesh's
  largest small faces long and queries 20k pieces a call: the same hits
  (checked against the unchunked call on r4's bulkhead: 4070 = 4070), a
  peak of 12.7 GB; mk2's verify_design.py runs the export and the checks
  each in a fresh process.  mk2 at f = 0: guides on their meshes (0
  off); REFUSED - the drum's chord ripple 14.18 N against the running
  tension 7.25 N on every column (the audit's 8a: 13.65), the foot's and
  the skirt's square-edge saddles (c1, c2, as r4 as built), S_1 laid
  1.9 um inside the skirt at that saddle (path_invalid); WARNs: A's top
  anchor 28.45 against 6.59 (the audit's 27.5), the string holes (c5),
  resin (c7), ridge rims (c4) - 16 REFUSE, 22 WARN, 58 NOTE, 1529 s
  (the design check alone 1110 s).  At f = 1: the saddles and S_1 / S_2
  inside the skirt (1.6, 2.2 um); no ripple or anchor finding there - 14
  REFUSE, 19 WARN, 59 NOTE, 3646 s with its lays cold.  Recorded in mk2
  GOAL.md as the owner's open items (data/design_open_items.csv, 83
  regions over r4 and mk2; mk2's tests/test_design.py holds the check to
  them); the owner decided on 2026-11-07 to fix every REFUSE and WARN on
  r4 proper and mk2 in the design (rung G.1b).  r4 at f = 0 / 0.5 / 1
  through verify_design.py: REFUSE 15 / 17 / 17 (f = 0.5 and 1 also
  PathInvalid: S_1 and S_2 seated microns inside the skirt at its
  saddle), 0 guides off.  Tests: tests/test_levelG.py '26 passed, 22
  warnings in 810.72s (0:13:30)' (CPU, beside mk2's lays); the FAST
  subset '31 passed, 100 deselected, 22 warnings in 525.92s (0:08:45)'.

### Rungs G.1b / G.1c - mk2's design fixed for the design check; its two open items acknowledged (2026-11-07)

- **The decision.** The owner, 2026-11-07 (~03:30 UTC), on G.1's report
  that the design check refuses r4 proper and mk2: "you can adjust the
  models for those" - every REFUSE and WARN fixed in mk2's design, not
  recorded.  G.1b did the design work over three attempts (parked as
  out/rungG.1b-wip3.patch); G.1c landed it.  The design changes are mk2's
  (its GOAL.md design record of 2026-11-07, one entry a change: the
  squared fairleads with their rounds whole the default design; the
  skirt's face leaned with the string; the slot and tangent slot widths;
  the slanted holes' vertical exits and opened skins; string_hole_diameter
  1.2 mm from Involve's own 8-ray hole test and contact margin
  (mechanics.involve_limits() reads them from Involve's source); A's
  anchor wraps sized on the collapsed ratio, 5 on r4 and 7 on mk2; the
  foot ring's groove floor and the fingers' radius for min_resin_wall;
  the drive fairleads mid-walk with max_fleet_lock_deg 10 -> 25, an
  owner-reversible judgement).  The old geometry is kept only as the
  exporter's fault variants sharp_foot, sharp_skirt, short_round,
  narrow_holes and as_built; f3, drive_web and no_hop call as_built, so
  they run as they always ran.  scenes/level4.py's EXTEND_VARIANT and
  scenes/levelG.py's whole() now default to the design (None).
- **Involve's side (G.1b): class 1 leaves a valley rim to class 4**
  (design._classify; test_G_1b_class1_valley_rim): a round hole's rim
  curving up to the cord either side self-centres it.  The only package
  change of the two rungs.
- **The two items the design cannot clear inside its envelope (G.1c).**
  mk2 at f = 0 after G.1b: REFUSE 6, WARN 0, NOTE 62, 0 guides off -
  `Drum/ACE_0..2/c8`, the drum's chord ripple 8.59 N against the 7.25 N
  running tension at the 28.1 deg laid fleet (38.3 deg / 14.18 N at G.1),
  and `route/S_0..2/c8`, the strings' laid cord 0.705 / 0.782 / 0.805 mm
  off drawn waypoint 514 against 0.6 past its 0.237 mm bend allowance.
  Decided by the main session on the owner's behalf (2026-11-07 14:00
  UTC), pending the owner: the ripple is a resolution item of the
  simulator on a meshed, unwrapped drum (every take-off move inside the
  envelope falls short; the hardware that passes - a second thrust washer
  with a lowered eye, or A's OD ~24 mm - is the owner's call), the drift
  likewise under that take-off.  Both are ACKNOWLEDGED: mk2's
  data/design_open_items.csv holds exactly the two rows (region patterns
  `Drum/ACE_*/c8` and `route/S_*/c8`, each reason naming the owner's open
  decision and the date), and the exporter writes a layout's REFUSE rows
  as Scene.acknowledged on the design's design-check scenes
  (scene.acknowledged: mk2 only - r4 has no row - and never a fault
  variant).  Nothing in Involve changed for it: design.py matched
  acknowledgements since G.1.  G.2 re-derives class 8 for a drum on a
  helix guide (on a guide the ripple is not a chord of a mesh); G.4 / G.5
  measure the real take-off with the off_groove monitor.
- **mk2 is checked at f = 0 only** (verify_design.FRACTIONS): its meshed
  export costs ~4.6 h of CPU an extension at ~12 GB once any of build.py,
  mechanics.py or routes.py changes (the mesh and lay caches key on their
  text) - three extensions ~14 h serial.  r4 is checked at f = 0, 0.5 and
  1.  mk2's other extensions come back on the fast path's guides (G.2).
- **Tests.** test_G_1b_design_r4 (r4 runs: no REFUSE, no WARN, no
  path_invalid, every guide on its mesh; A's anchor ratio within its pin's
  capacity; the drum's ripple a NOTE under the running tension);
  test_G_1b_design_{short_round, as_built, sharp_foot, narrow_holes} (each
  fault variant refused / warned for its fault);
  test_G_1_design_{no_hop, drive_web} re-derived (the audit of 2026-11-06
  no longer matches the variants' anchors, eyes and holes): each refused
  exactly where as_built is, plus B's web (class 1 and 2 on every column),
  from the check's own run on as_built; test_G_1c_acknowledged_refusals_run
  (short_round's refusals all acknowledged: the start checks pass, the
  summary says "ran on acknowledged faults", the acknowledged refusals
  still events; one left out: refused on that one alone);
  test_G_1c_mk2_runs_on_its_open_items (mk2's record at f = 0: exactly
  the six c8 regions of the scene's own cables, each acknowledged with
  its row's reason, nothing else, runs).
- **Measured (G.1c).** mk2's verify_design.py: r4 at f = 0 / 0.5 / 1
  runs, REFUSE 0 WARN 0, NOTE 39 / 36 / 42, 0 guides off (447 / 288 /
  279 s with the caches cold after the mechanics edit below; 110 s each
  warm); mk2 at f = 0 "runs on acknowledged faults", REFUSE 6 (the two
  items, each acknowledged with its row's reason) WARN 0 NOTE 62, 0
  guides off, 1598 s with its meshes and lays cached, peak ~12 GB of the
  20 GB cgroup.  The variants at f = 0: no_hop and drive_web each REFUSE
  as_built's 15 regions (Foot c1 / c2 / c3, Bulkhead c1 / c2) plus B's
  c1 and c2 on every column.  mk2 side, after landing: mechanics'
  `_finger_r_in` no longer refuses on the face's resin before `_drum`'s
  fleet and finger-width checks (mk2 tests/test_layouts.py; every value
  on L bit-identical) - which changed the mesh and lay caches' key, so
  the r4 checks and the tests below ran cold; mk2 at f = 0 was not
  re-run for it (its geometry is the same, bit for bit).  Tests:
  tests/test_levelG.py '31 passed, 30 warnings in 3410.90s (0:56:50)'
  (CPU, every r4 scene re-meshed and re-laid; ~14 min warm); mk2's tests
  '67 passed, 30 warnings in 831.61s (0:13:51)'; make_all clean (report
  0 fail, interference none).  No package change in G.1c; the FAST
  subset ran on G.1b's design.py change ('31 passed in 574.87 s', that
  rung's run).

### Rung G.2 - the dynamic solver on guides, calibration carried over (2026-11-07)

Passed on attempt 2.  Attempt 1 (parked as out/rungG.2-attempt1-*.patch)
built the guided contact and passed every guided calibration case but
4.3c's tackle, at 3 - 6 x the mesh path's cost a substep; attempt 2 found
why the tackle failed (the guided body's sharp edges) and why the
substep was dear (no culling), and landed both.

- What was built.  The solver's cord contact queries on a guided body
  ask its guides (involve/_guide_contact.py, float64: the refresh,
  speculative entry, push-out, catch, slip planes, creases, seats, the
  adaptive substep's prospective holds and the lay's contacts); a body
  with no guides runs the same code as before.  The helix's crest (tube,
  walls, land: the whole grooved barrel one guide).  check._FacePoints
  (guides_on_mesh on long-faced meshes: rung 1.1's 4096-gon 58 s, not
  ~18 min).  design._ripple re-derived for a helix-guided drum (class 8:
  the chord over the crest corner, the same spacing (1 - cos(fleet/2))
  EA / run; the guide removes no chord, mk2's open item stands).
  guides.GuideQuery (MeshQuery's interface over guides).  levelG's guided
  makers for every ladder scene below, guides_on_mesh silent on each (the
  drum's helix trimmed two mesh columns short of each groove end, as
  mk2's exporter does).  The phantom-wrap fix of rung 4.4b
  (solver.slot_crosses, PHANTOM_DEPTH; test_4_4b_phantom_wrap, which
  fails at the code before it, 'active [1, 1, 1]').
- Culling (attempt 2).  guides.bound_sphere puts a sphere round every
  guide's patch (closed form; a rim round a cylinder from its curve's
  samples padded by twice their spacing) and every guide search skips a
  guide whose sphere is further than what it keeps (the nearest so far,
  a seat's band, a crease's reach): exact - |sd| is a distance to a point
  of the patch - so the answers are attempt 1's to the bit (the 32 guided
  ladder cases below reproduce attempt 1's printed numbers digit for
  digit).  test_G_2_bound_sphere: every sample inside its sphere, and
  k_guides_nearest (culled the same way) picks the same guide as the
  unculled NumPy query.  4.3c's guided substep 180 -> 34.5 ms (to 30 ms,
  before the change below), 4.3b's saddle 93 -> 16.8 ms.
- Sharp edges keep their wraps (attempt 2; a boundary decision).  The
  rung's premise was that every edge a cord turns over on a guided body
  is a rounded primitive the particles rest on, so k_wrap_detect could
  skip guided bodies.  r4 has sharp edges: the radial top holes come out
  through A's and B's walls with sharp rims (the exporter's `rim` guides,
  as built).  A cord turning over a sharp edge with its particles alone
  cuts the corner on its chords: one particle at a time carries the bend,
  its contact normal off the bisector, and the strand's tension jumps
  across that particle.  Measured on the guided tackle (out/g2b_p5g.npz,
  out/g2b_p4g.npz): symmetric at rest (U tensions 0.33 / 0.32 / 0.32 N),
  then from the draw the tension over A's top hole read 0.093 -> 0.171 ->
  0.144 -> 0.213 -> 0.161 N particle by particle, the drawn end the LOWER
  (friction acting backwards), and the three columns' loads drifted apart
  (column 0's U 0.10 N against 0.45 N at 24.5 ms) and swapped (1.26 N
  against 0 at 29.2 ms): the unloaded loops lost B's base and B, at 57
  mm/s, came back onto two of them - 5 -> 38 contacts in 9 substeps,
  ACE_2's U particles at 13 m/s, B's held omega 22k -> 299k rad/s,
  CouplingUnstable at 30.38 ms.  That is attempt 1's open question
  answered: nothing released the loops, the columns' loads were never
  shared the mesh run's way.  The mesh run at the same instant: 0.414 N
  at the drawn end, 0.354 inside (the slip's direction), the three U's
  0.35 N each, every rim a wrap.  So solver.guided_turns keeps the
  wraps (rung 4.1, and 4.3c's C1 rim) on a guided body's SHARP mesh
  features - every mesh vertex or edge not on the interior (pulled in by
  4 x the tolerance, guides.interior) of a ROUNDED guide (cylinder / bore
  of radius > 0, edge of radius_minor > 0, helix) within 2 x the mesh
  deflection - and solver.guided_wrap_owned leaves a particle a wrap
  carries to the wrap (the mesh path's wrap_owned, the same mesh query).
  With it the guided tackle tracks the mesh run (24.5 ms: 0.413 / 0.353
  N against 0.414 / 0.354; the three U's 0.35 N) and passes.  A wrap
  against the exact `rim` curve (not its tessellation) is not built
  (known limitations).  No ladder scene but the exporter's (solver.wrap
  on: 4.3b, 4.3c) is affected: the level 1-3 scenes run with wraps off.
- Bit-identity (CPU, INVOLVE_CPU=1, HEAD 'ccf29b7' vs this rung's tree,
  culling, guided_turns and the phantom fix included;
  out/g2b_bitid.txt): the FAST subset's trajectories identical file for
  file (sha256 pulley 88fa0354a4fe8dfe, knot a4889484af5b5ce8,
  determinism a320dc27f7ae51b0, atwood 71980b25fadf68db, tackle
  152f4f9d9e13e73f) and P_8's every array identical, its meta differing
  only by the scene's path (HEAD's copy reached the exporter through a
  symlinked radiant-strike-mk2; equal once the prefix is replaced).
- Passed on guides (GPU, out/g2b_gpu1.txt '32 passed, 34 deselected in
  2679.07s', out/g2b_gpu2.txt '3 passed, 63 deselected in 3156.85s'):
  capstan 90/180/540 deg x mu 0.05/0.10/0.30 within 5 % of e^(mu theta)
  (worst sliding +3.65 %, holding +3.57 %; 540 deg, mu 0.30 / 0.10);
  pulley (rise error 3.2e-7, tension (pulled - mass) / T 3.3e-5); knot
  1.2 / 1.5 / 1.8 d hold 100 N with knot_through silent, 3 d passes and
  it fires; lip at 440 mm/s on an edge guide, mu 0.10 / 0.30 (+2.19 /
  +2.54 % mean, nothing on the wrong side); case 9 (capstan holding moved
  -0.16 %, lip -1.6 %); 2.3's hang, steel and light (case 7's stretch
  exact to 0.1 nm); 2.7 tackle mu 0 / 0.1 (speed +1.2e-6, ratio
  1.1e-4); 2.8 collar centred / lean x mu 0 / 0.1; 2.4's drum on the
  helix (payout -9.6e-5 against n sqrt((2 pi r)^2 + p^2); off_groove
  silent, worst touch 131 um of 250); the fleet sweep (silent to 14.5
  deg, the derived frictionless critical 11.64); climb_short
  (cable_climb fires at 0.56 turns); class 8 on the helix (0.1369 N at
  6.05 deg: REFUSE / NOTE as derived); determinism in process and across
  2 processes (sha 1c30b310...).  4.3b's saddle on a guided B: (a) 0.398
  of its bound (meshes 0.563), frictionless 0.432 (0.585); (b) +15..21 nm
  of 73-75 allowed; (d) byte-identical.  4.3c's tackle on the guided
  A-B-C: rate 2.001113 (+0.056 %, 1 %); T_h / T_a within 1.2 % of
  _solve_cascade (10 %); A's pin ratio 1.147 / 1.176 / 1.166 against
  1.164 (-1.5 / +1.0 / +0.1 %, 10 %), pin_ratio silent; the loops on
  B's base every frame; events [].
- Cost a substep, 4.3c's tackle (the rung's measure): meshes 35.4 ms
  (rung 4.3c); guides 48.7 ms (38011 substeps, 1851 s; the same dt 2.5 -
  4.7 us, the coupling's limit, not the contact's).  The expected large
  drop is not there: a guided body still has wraps on its sharp edges
  (k_wrap_detect queries its mesh) and the ownership test queries the
  mesh beside the guides; B's 100 guides cost about as much as its BVH.
  Without the wraps, culled, the substep was 34.5 ms - no cheaper than the
  mesh's either.  What guides buy at G.2 is exactness (no faceted rims),
  not speed; the speed of the fast path is G.3's (quasi-static steps,
  no coupling limit), and a guided body without sharp edges (none on r4)
  would skip the mesh entirely.  The guided test runs: 4.3c 1890 s
  (meshes 1448 s), each saddle 561 - 704 s (export and meshing
  included), the 32 others 2679 s together: over the 15-min budget, by
  the coupling limit's substep count, which G.2 does not change.
- The lay on guides (mk2's exporter): tried in attempt 1 and left - a
  guide is a patch the cord runs on, not the part's boundary; a taut
  relaxation crossing material no patch bounds (a slot's side walls, a
  part's end) laid r4's ACE_1 0.63 mm into B and C (path_invalid on 32
  segments).  The exporter lays on meshes (a comment at the lay says
  why); mk2's export time stays its lays' (f 0.5: 15 - 27 min a cord).
- Not done (carried): mk2 at f 0.5 and 1 (each a ~4.6 h meshed export at
  ~12 GB); mk2's exporter writing the helix crest (its drum guide stops
  37.5 deg up the groove wall; G.4's to close before the take-off is
  measured on guides); the predicted-vs-laid fleet (21.5 vs 28.1 deg) on
  mk2's helix guide (needs the mk2 export).

### Rung G.3t - solver throughput (2026-11-08)

The task: profile a substep, remove its overhead without changing a single
result (bit-identical on the CPU backend against G.2's HEAD 532205b; on
the GPU within tolerance and deterministic), and measure. Target: a
substep under ~3 ms at r4's size (r4's stroke in ~5 min). Not reached;
what is left is below. Worked at inertia scale 1 on the solver as G.2 left
it (the parked G.3 patches not applied); scenes/level4.py takes the
mass-scaling patch's `guides=` hunk only (the cascade and lip scenes on
guides, name suffix `_g`), so 4.1's guided cascade can be built.

**Profile first (out/g3t/prof.py: Warp ScopedTimer kernel timing over 20
substeps after 40, and cProfile).** 4.1's guided cascade (374 particles, 3
bodies, dt 9.71 us), G.2's solver:

| | ms a substep |
|---|---|
| wall | 43.23 |
| GPU kernels (102 launches) | 42.60 |
| memcpy / memset (6) | 0.036 |
| host: Python, launch packing, sync waits | the remainder, < 0.7 |

| kernel (G.2) | ms a substep | launches | a launch |
|---|---|---|---|
| k_contact_catch | 14.11 | 6 | 2.35 ms |
| k_cable_relinearize | 8.07 | 8 | 1.01 ms |
| k_wrap_detect | 7.43 | 1 | 7.43 ms |
| k_particle_contacts | 4.49 | 1 | 4.49 ms |
| k_rim_lines | 3.24 | 10 | 0.32 ms |
| k_chain_chunks | 2.08 | 9 | 0.23 ms |
| k_cable_assemble | 0.84 | 1 | |
| k_wrap_friction | 0.71 | 6 | |
| k_chain_backsolve | 0.64 | 9 | |
| the other 20 | 0.9 | | |

Whole r4 at f 0 on guides (G1_r4_f0_None, 4611 particles, 7 bodies, dt
3.76 us): wall 65.57, kernels 65.40 ms (catch 16.64, relinearize 9.86,
wrap_detect 8.85, friction_update 7.72, particle_contacts 4.70,
chain_chunks 4.59, cable_known 4.58, rim_lines 4.28). Scaling with the
particle count: 12x the particles cost 1.5x the time - a launch is as long
as its slowest thread, not proportional to the threads (the card has
10,752 lanes; r4 is 4,611 threads a launch). cProfile: of the host's
time almost all is the wait in the array copies that sync (the GPU
working); wp.launch's packing is ~0.3 ms a substep. **The overhead is not
the host.** CUDA graphs, device-side flags and batching the syncs could
save at most the < 1 ms between kernels time and wall; they were not done.

What the threads' time is (micro-kernels, out/g3t/mqk*.py, mq.py,
bvh.py, loop.py, perthread.py): a Warp mesh_query_point on 270-310k-face
meshes of ~1 mm triangles costs 40 - 130 us of one thread (dependent DRAM
loads down the BVH; the constructor - sah, median, lbvh - and the leaf size
barely change it); a guide query ~10 us (float64 atan2 / cos / sin at
1/64 rate; a rim's Newton search 109 evaluations); the guide loop itself
0.6 - 1.1 us a guide (the struct's loads, a float64 sqrt), so a search over
the cascade's 225 guides was 130 - 250 us a particle before any query.
k_wrap_detect did all of a particle's 2 passes x 3 bodies x
(WRAP_SAMPLES + 2) mesh queries in one thread.

**Block size (the first and largest cut).** The default block of 256
threads put a launch at r4's sizes on 2 - 19 of the 84 multiprocessors.
Sweep (out/g3t/blockdim*.py, G.2's solver, state sha after 80 substeps):

| block_dim | 256 | 32 | 16 | 8 | 4 | 1 |
|---|---|---|---|---|---|---|
| 4.1 guided cascade, ms a substep | 42.67 | 35.13 | 31.39 | 29.67 | 26.52 | 24.85 |
| whole r4 f 0, ms a substep | 65.42 | | 51.07 | | 57.92 | 97.56 |

The sha is the same at every size (cascade c10cc6d4853dc0db, r4
37b3470927225e75): no thread's arithmetic depends on the block (no shared
memory, no atomics). Every distinct block size compiles the module again
(5 - 9 min, then cached), so the solver takes one, solver.BLOCK_DIM = 8:
near the best of both scenes. All launches go through solver.launch.

**Exact cuts (each skips only work whose answer would be discarded, in
the same visiting order, so ties resolve as before).**
- `_guides_warp.guide_lower`: a lower bound on a patch's |sd| from the
  surface it lies on (cylinder within its angles and end planes, torus,
  plane, shell of revolution for the helix; a rim the max of its two
  surfaces' gaps), minus G_LB_TOL = 1e-9 m; guide_far is the sphere test
  or this. No atan2, no Newton. On r4's guides it culls 94 - 99 % of the
  (point, guide) pairs at 0.4 mm (test_G_3t_guide_lower).
- `g_nearest_within`: every caller of the nearest-guide search uses the
  answer only within a reach, so the search starts from the reach.
- `k_guide_cands` / `g_nearest_cached` / `g_contact_query_cached`: each
  (particle, body)'s guides within rad + margin (x (1 + 1e-6) + CAND_SLACK
  0.1 mm), listed once a substep in index order (CAND_MAX 16, overflow
  falls back), used wherever the search point is within CAND_SLACK of
  where they were taken and the search's reach within the list's; a
  lower bound is a distance to a set, 1-Lipschitz in the point, so a guide
  left out stays beyond the reach. Used by the catch, the refresh, the
  friction's seat_slips, the crease, the prospective holds and the seat
  gathering.
- `sharp_clear`: a guided body's wrap model counts only its sharp faces'
  features; a BVH of those faces alone (6.4 % of A's 296k faces, 5.8 % of
  B's, 5.9 % of C's) answers first, and a point with no sharp face within
  the reach skips the full query (whose face it would have dropped).
  test_G_3t_sharp_clear: 40,000 points a body, 0 missed; half the surface
  cleared.
- `k_wrap_queries`: k_wrap_detect's mesh queries, one thread a (particle,
  pass, body, sample), their faces handed to k_wrap_detect, which does the
  rest as before (7.43 -> 0.44 + 0.24 ms).
- Tried and left: each segment's wrap slot chosen once a Newton pass
  (k_seg_slots, for k_cable_relinearize's four seg_slot calls a segment):
  0.81 -> 0.72 ms a launch, but it changed the GPU state's bits (the
  restructured function inlines differently: FMA contraction), and the
  gain was 0.7 ms a substep. A bounding box beside the sphere (guides.py):
  no gain over guide_lower.

**Results.** CPU backend (INVOLVE_CPU=1, out/g3t/bitid.py, the arrays of
the trajectory - meta's wall times excluded - against G.2's package frozen
at /tmp/claude-0/g3t_head): identical on every case: 1_1 pulley ebe31a75,
1_5 knot 547ca17c, 1_7 determinism 8b19445c, 2_1 atwood 9780007a, 2_7
tackle 34a320a5, P_8 seat 03255f63, G_2 capstan 180/0.3 d8aa7ce6, G_2
knot f149e839, 4.1's guided cascade (206 substeps) feb5b4ee, 4.3c's guided
tackle (0.002 s) cf5b1c22. GPU: 4.1's cascade and 4.3c's tackle give the
same state sha as G.2 after 60 substeps (c10cc6d4853dc0db,
055e2822a00eab7f); whole r4 does not (e6f37e67ccd6d72b against
37b3470927225e75 - the compiled kernels' float64 contraction differs, as
G.2's record notes for any solver change on the GPU); every scene is
deterministic run to run (test_G_3t_throughput: two fresh solvers, 60
substeps, the same sha), and G.2's guided calibration set re-run below.

| ms a substep (wall, out/g3t/measure.txt) | G.2 | G.3t | |
|---|---|---|---|
| 4.1's guided cascade (374 particles) | 43.23 | 23.14 | -46 % |
| 4.3c's guided tackle (1656) | 48.86 | 29.11 | -40 % |
| whole r4 f 0 on guides (4611) | 65.57 | 40.64 | -38 % |

G.3t's kernels on the cascade (22.34 ms): relinearize 6.48, catch 5.70,
particle_contacts 2.44, rim_lines 2.19, chain_chunks 2.13, assemble 0.69,
backsolve 0.64, wrap_friction 0.54, wrap_queries 0.44, wrap_detect 0.24,
guide_cands 0.15. On r4 (40.56 ms): relinearize 8.27, friction_update
7.70, catch 6.83, rim_lines 4.13, particle_contacts 2.54, chain_chunks
2.17, cable_known 1.72, guide_cands 1.58, wrap_queries 1.06, wrap_detect
1.00, wrap_friction 0.90, assemble 0.83.

Projected whole strokes (substeps x the measured substep; the coupling
limit's dt, which G.3t does not change): r4 at f 0, 0.536 s at 3.76 us =
142,600 substeps: 156 min at G.2, **97 min** now. 4.3c's tackle (38,011
substeps): 1851 s at G.2, ~1110 s now - test_G_2_tackle43c took 1128.8 s on the re-run below (G.2: 1889.9). The ~3 ms target is 13x away.

**What is left, and what would cut it next** (r4, 40.6 ms):
- k_cable_relinearize, 8.3 ms (8 x 1.03 ms): a particle's thread computes
  both its segments' wrap geometry (seg_slot over WRAP_K candidates, a
  rim's Newton search, the wrap Hessian) - each segment twice, by its two
  ends. A segment-parallel pass (k_seg_slots, tried) cut 11 % but moved
  the GPU bits; the whole wrap geometry a segment, once, into arrays the
  particle threads read, would halve it. It is not bit-preserving on the
  GPU by construction, so it belongs with a rung that re-runs the
  calibration.
- k_friction_update, 7.7 ms on r4 (0.04 on the cascade): seat_slips on
  r4's seated particles (the drum's helix, the foot ring); unexamined.
- k_contact_catch, 6.8 ms (6 x 1.14): its own-depth wrap ownership test
  still runs the full mesh query on a non-sharp-clear point (a probe:
  1068 -> 698 us a launch without it, 131 us with no body); splitting the
  catch a (particle, body) thread, as k_wrap_queries does, is next.
- k_rim_lines 4.1 ms, k_chain_chunks 2.2 ms: the chain solve's serial
  recurrence a cable (r4's longest ~1,000 particles); a parallel cyclic
  reduction would take it to a few hundred us.
- The rest is the float64 rate: on this card each thread's chain is
  1/64-rate arithmetic. Every remaining hot kernel is one thread's long
  float64 chain; the ~3 ms substep needs either the per-thread chains cut
  by ~10x (the items above together reach ~20 ms) or quasi-static steps
  (G.3: no coupling limit, so 100x fewer steps) - the latter is where the
  5-min stroke comes from, not this rung.

mk2 at f 0: not measured. No guided run export is cached (output/
involve/mk2/G1_mk2_f0_None is empty); the design-check scene
design_mk2_f0 (452 guides, 30,341 particles) does not build in either
solver - `body A: mesh ../meshes/A-fe864f6385e0.stl is not watertight`
(G.2's and this rung's alike: the design check reads it, the solver
refuses it; out/g3t/mk2.txt). At r4's scaling (1.5x the time for 12x the
particles) mk2's substep would be of order 60 ms at G.3t.

G.2's guided calibration set re-run on G.3t's solver (GPU): out/g3t/
g2_set1.txt '32 passed, 39 deselected, 22 warnings in 2392.02s (0:39:52)'
(G.2: 2679.07 s), out/g3t/g2_set2.txt (the saddles and 4.3c's tackle)
'3 passed, 68 deselected, 22 warnings in 2116.79s (0:35:16)' (G.2:
3156.85 s). The FAST subset: '31 passed, 146 deselected, 22 warnings in
477.92s (0:07:57)'.

Tests (tests/test_levelG.py): test_G_3t_guide_lower (the bound never
exceeds |sd| on the primitive cases, the rim cases and r4's guides, and
the culled nearest finds the least |sd| - its guide wherever that is not
a 1-ulp tie between two compilations of guide_query),
test_G_3t_sharp_clear, test_G_3t_throughput[4.1 cascade, 4.3c tackle, r4
f 0] (determinism, ms a substep printed).

### The owner's question and decision: the route level (2026-11-08)

The owner asked (2026-11-08, ~16:30 UTC), after G.4's runs:

> Is the simulator working on too fine a level for what is actually
> needed here? I really just want to make sure that all the cable paths
> and their connections actually make sense, and will cause the movement
> I think they will cause when run dynamically. This means that the model
> for cables really doesn't need to support complex knots; a simple
> 'ball' on the end of the rope would do to hold it in place, or possibly
> even just a fixed joint for a motion study. Keeping level 5 as the end
> goal, is the level of complexity we have necessary?

The main session's answer: no - the particle-on-surface solver resolves
cord-resin contact to a micron, which is what cost level G its runs (3.5
us substeps, ~97 min a stroke of r4, 6 - 10 h of mk2's) and its blockers
(groove play, crest climbing, corner catches), none of which answer the
question.  The owner's decision:

> Let's change course: stop g4, drop gs, build the tendon mode, continue
> to level 5.

What changed (a boundary change, recorded as the ground rules ask):

- G.4 stopped (its work parked in out/g4e/attempt5-wip.patch and
  out/g4d/, not applied); G.S (implicit coupling) and G.4m dropped; G.5
  and G.6 superseded by level 5 on the tendon mode.  Everything committed
  stays: the particle solver is the close-up tool (groove capture, knots,
  slack cords), the design check (G.1 - G.1c, design.py, mk2's
  verify_design.py) gates the geometry, the guides stay.
- New: the tendon mode (section "Tendon mode"), its ladder (level T), level
  5 restated on it, stop conditions A.1 (every collar seats on its stop)
  and A.8 (route events silent) restated, B.3 and B.4 deferred (later, if
  needed), Staging's phase T.
- Prescribed vs emergent: nothing moves to the prescribed column.  A route
  names the nodes a cord passes (as the particle scenes' polylines did:
  the route is geometry); the cascade, the stick phase, the pin ratios,
  the drum's winding and the stops' engagement stay emergent.  What the
  route level gives up is the cord's own search for its path (a cord
  leaving a groove, a slack cord's shape): those are the close-up
  questions.
- mk2's G.4 finding (slack blade strings leaving their drum grooves from
  ~63 ms) stays OPEN in mk2's GOAL.md as a close-up question.

### Rung T.1 - the tendon mode, calibrated (2026-11-08)

Built: `involve/tendon.py` (the model, the solver, the route monitors,
the runner; NumPy on the CPU), scene format 3 (`Scene.tendons`, written
only when present: a scene without it is version 2 bit for bit),
`run.py` dispatching a tendon scene to `tendon.run_tendon`,
scenes/levelT.py, tests/test_levelT.py.  The particle solver unchanged:
CPU backend (INVOLVE_CPU=1, out/g3t/bitid.py against HEAD 385180c's
package frozen at /tmp/claude-0/t1_head) - 1_1 pulley arrays
ebe31a7587c731e3, 2_1 atwood 9780007a5e023ba2, identical to HEAD and to
G.3t's record; the generators' scene files byte-identical.

Measured (tests/test_levelT.py, STEP 0.1 ms; every expectation derived
from the scene in the test):

| Case | Measured | Expected | Error |
|---|---|---|---|
| (1) hang, gravity down / sideways / oblique | stretch 3.924000018e-4 m | m g L / EA = 3.924e-4 | 1.83e-12 - 1.86e-12 m (tol 2e-11: 10 Newton residuals) |
| (2) capstan 120 / 180 / 540 deg, mu 0.1 / 0.3, at 0.99 x e^(mu theta) | no slide at the post (0.0 m), ratio under e^(mu theta) | holds | - |
| (2) the same at 1.01 x | ratio 1.23298679 / 1.87445609 / 1.36910777 / 2.56633240 / 2.56633240 / 16.90202417; acceleration 0.032593 ... 0.048995 m/s^2 | e^(mu theta) to 1e-6; the extensible capstan Atwood's | < 1e-8; < 1e-5 |
| (3) tackle mu 0 | rate 2.0000000, W / T_drum 2.0000000 | 2, 2 | < 1e-7 |
| (3) tackle mu 0.2 | rate 2.0007455, W / T_drum 1.5334881, T_d / T_f 1.8744561 | 2 + (eps_d - eps_f) / (1 + eps_f) = 2.0007455, 1 + e^(-mu pi), e^(mu pi) | < 1e-7 |
| (4) drum, pitch 0 / 1.2 mm, 2 turns | payout 0.075287380 / 0.075325512 m; torque 0.017657485 / 0.017663425 N m | n sqrt((2 pi r)^2 + p^2) / (1 + eps_w) = 0.075287438 / 0.075325570; moment of the tension 0.017657485 / 0.017657863 | 7.7e-7; 8.4e-10 / 3.9e-4 |
| (5) stop | travel -0.004000000000 m, stop force 2.49050001 N | the faces' gap 0.004 m; m g + F = 2.4905 N | 2e-15 m; 4e-9 |
| (6) work | in 0.05948220 J = node 0.01244607 + rail 0.04599358 + damping 0.00044369 + kinetic 0.00056851 + elastic 0 | balance | 5.1e-4 of the input (backward Euler's own dissipation: 1.02e-3 at 2 STEP, 3.0e-4 at STEP / 2) |

What the calibrations found, each fixed in the model or the scene and
recorded here because each is a way the model could have been quietly
wrong:

- **The capstan Atwood's acceleration is an extensible cord's.**  The first
  run's 540 deg / mu 0.3 case slipped at 0.75 % over the inextensible
  formula (after its transient was damped properly: 0.39 %).  Not an
  error: slipping with T1 = 16.9 T2, the strands carry strains 0.78 %
  apart, and rest length w passing the post moves mass i at w (1 +
  eps_i).  The test derives the extensible answer (m1 (1 + eps1) w' = m1
  g - e T2, m2 (1 + eps2) w' = T2 - m2 g_s, by fixed point) and the
  solver meets it to 1e-5; the tackle's rate likewise (2 + (eps_d -
  eps_f) / (1 + eps_f)).  The criterion is the same property (the motion
  the capstan's ratio gives), stated for the cord the scene has.
- **The drum's wound cord holds elastic energy.**  The first drum run gave
  the drive's torque 7.4e-4 under the tension's moment T r (at eps
  1.5e-3: the factor 1 - eps / 2).  The elastic energy left out the cord
  wound on the drum, which leaves with its strain as the drum pays out;
  with it (EA L0w eps_w^2 / 2 in U, EA eps_w^2 / 2 on the drum segment's
  rest-length force) the torque is T r to 8e-10 without pitch.  With
  pitch the remaining 3.9e-4 is second order in the fleet against the
  helix angle (about (alpha - beta)^2 / 2; known limitations).
- **A cord going slack under its damping lost its energy from the books.**
  When a stretched cord relaxes faster than its damping lets it pull (eps
  > 0, eps + beta eps' <= 0) it carries nothing; its elastic part was
  zeroed with the force, so the energy it held vanished (7.4e-6 J at one
  slack in the work case).  The damper takes it now (D = -EA eps), booked
  as the damping's.
- **A drive table's points are impulses.**  The smooth ramp written as 600
  linear pieces stepped the prescribed drum's speed every 0.67 ms; the
  work balance missed 2.1e-5 J of those impulses at every step size (a
  balance a + b h with a step-independent a).  The calibrations' tables
  are written at the step's spacing (levelT.smooth_angle); a design's
  stroke table (mk2's 2001 points over the stroke) is the same kind of
  input, and its impulses are real to the model.
- The route monitors: each fires on its fault (levelT.route_faults:
  route_through_body on a cord through a box at t = 0, depth 10 mm;
  route_unwrap on a post's wrap whose far end is drawn over the post's
  top; route_fold on a via whose far end passes behind its hole's plane;
  cable_overload on a cord holding 10 N against a 5 N strength;
  joint_past_stop on a body started 1 mm past its stop) and nothing else
  fires there; the calibrations' runs are silent.  (The first unwrap
  fault drew the end round the post's side: the cord wrapped further, to
  300 deg, as a real cord would; over the top it unwraps.)

(7) The step halved and doubled (test_T_1_step), the worst relative
change of each case's answers: hang 4.5e-9, capstan 7e-12, tackle 2.1e-9,
drum 5.9e-6, stop 1.2e-8, work 4.7e-4 (the energy put in and dissipated:
backward Euler's first-order dissipation, the one answer the step moves);
all under 1e-3.

Speed.  The first full run of the suite took 5 min 57 s of CPU (the
budget is 2 min): Newton started every step from rest (no slide at the
nodes) and thrashed between a node's stick and its two slides, ~6
iterations a step with ~19 evaluations (the line search's evaluation
thrown away), and the scenes' drive tables were converted on every call.
A predictor (the last step's rates carried on), the accepted trial's
evaluation kept, and the tables as arrays: ~1.4 iterations and 2.4
evaluations a step, the friction tackle's 0.1 s from 8.4 s to 1.06 s of
CPU.  The suite: '23 passed in 78.93s', 70.6 s of CPU (user), on a
machine loaded by other sessions (load 23 on 20 cores).  A step costs
~0.3 - 0.5 ms on these 1 - 2 DOF scenes; the route check ~14 ms a frame
on the fault scene's boxes.

Regression (scene.py and run.py changed): the FAST subset on the GPU,
'1 failed, 30 passed, 169 deselected, 24 warnings in 684.93s'.  The one
failure, test_P_8_seat, is HEAD's and not T.1's: mk2's exporter
(radiant-strike-mk2/src/scene.py:398, committed with G.4's mk2 side in
d8937f8) calls `involve.meshing.arc_segments_for`, which exists only in
G.4's parked work (out/g4e/attempt5-wip.patch, not applied by the
owner's decision); involve/meshing.py is unchanged by T.1.  Open: either
the exporter's line goes back to its G.3 form or the function is
committed alone - for the rung that next exports mk2 (5.1).
test_G_1_scene_format: 1 passed.  CPU bit identity as above.

### Rung T.2 - r4 in the tendon mode (2026-11-08, passed)

First, HEAD's exporter made to run (the open item above): meshing.
arc_segments_for, helix_cutter, subtract and stl_round_trip landed alone
from G.4's parked patch (aec5716; the solver and guide parts stay
parked), tests/test_tools.py test_P2_helix_cutter_subtract;
test_P_8_seat '1 passed ... in 72.11s'.  The guided export
(export(..., guided)) still needs fields the patch's solver side adds
(the guides' cut_z0 / cut_z1, ridge_*, open_z0 / open_z1): not landed;
the tendon export does not need them.

Built.  mk2's side (radiant-strike-mk2/src/scene.py, its own commit):
`export(..., tendons=True, step=)` writes the `tendons` section from
the design's routes - per column ACE_i (the hub's drum node: radius,
pitch and anchor from the hub's coil, its anchor at the take-off with
nothing wound; a wrap round the A foot finger's rounded fairlead; vias
in and out of A's top hole; the tackle's U as two wraps round B's web
fillets; A's top anchor as a via with mechanics' anchor wraps (5) as
turns, on material `capstan`; vias through B's top hole; its end on C's
base), BD_i (B's base, C's top hole, D's base), S_i (the barrel's drum
node, a wrap round the skirt's fairlead, the bulkhead's hole, the tip's
hole, the knot); masses from the resin density as the particle export;
the stops as face pairs; the drum's angle as rung 4.4's stroke_angle.
Each run's rest length is laid at its frictionless static tension on
the routes at f 0 (_tendon_statics: the solver's own G rows, least
squares per run across the columns; residual 2.7e-15 N): chain A-C
1.6634 N, B-D 0.8288 N, the drive 0.4217 N; the strings at snug(L)
27.58 mN.  No particle lay, nothing prescribes travel.  Involve's side:
a via's `turns`; NODE_DRAG (1e-7 N s/m on every node's slide: a taut
stretch between two slack strings was a null mode, Jacobian condition
1e18, 7 - 12 Newton iterations a step with halvings; with it ~3 and
none, the trajectory unchanged to 4 digits); the drum's unwrap event
on a cord whose anchor is at its take-off (wound 0 is not past it);
the span check classed by crossing parity from a locally classified
start instead of a ray per sample (12 s to ~0.7 s a check on r4's 51
spans and 0.3 M face meshes) and settings.route_interval (r4 at 20 ms:
26 checks); scenes/levelT.py r4_stroke / r4_broken (step 2e-4 s: the
stroke at 1e-4 and 2e-4 agreed on every answer below to 1e-4 relative);
tests/test_levelT.py test_T_2_*.

Measured (one stroke, shared by the tests; the drum turned from
drum_angle(L, 0) to (L, 1) after the 20 ms settle, held 5 ms):
(1) Cascade: in step - C against 2 d and D against 3 d for B's d - worst
0.285 mm, at the end (bound 1 mm).  Final travels B 29.9910, C - B
29.8493, D - C 29.8481 mm.  The rung's 'L.travel less the predicted
stretch' missed the routes' own take-up, which is the larger: collapsed,
chain A-C crosses from A's top anchor (at the tackle's strand radius
7.82) to B's top-hole mouth (7.68) level with it, a 0.1397 mm hop;
extended that hop is a 30 mm vertical run, so C rises 0.14 mm less over
B than B rose.  Predicted from the exporter's routes at f 0 and f 1: B
30.0000, C - B 29.8603, D - C 29.8603; got -9.0, -11.0, -12.2 um,
within the cords' stretch bounds 28.3, 14.4, 42.6 um.
(2) Windings: the hub's intake 60.0001 mm against windings_at's
60.0000 (+0.1 um) on every column; the barrel's payout 91.0494 against
91.0266 (+22.8 um; bound 0.5 mm); the strings at most 8.9e-8 N through
the extension (bound 1 % of run_hub_tension, 27.6 mN) - slack.
(3) Tensions, cruise means against _solve_cascade (r4, one column's
share, running, mu 0.05): chain A-C's A side 2.0402 (-0.05 %) and C side
1.7446 (-0.00 %), chain B-D 0.9375 (-0.00 %) / 0.8013 (+0.00 %), the
drive's hub strand 1.527 / 1.539 / 1.551 (-0.85 / -0.09 / +0.70 %) and
anchored strand 1.307 / 1.317 / 1.327 (-0.76 / +0.01 / +0.79 %) on
columns 0 / 1 / 2 (the drive's spread is the columns' take-offs on the
helix; the chains, past A's sticking anchor, see none).  Rung 4.2's
particle run read its three-section stack at -1.1 .. -2.7 % (chain) and
+3.8 % (drive) against the same expression; the route model is an order
closer.
(4) Against 4.4a's particle stroke (tests/data/rung4.4a_frames.json):
B tracks it from the break-away (21 - 22 ms: 0.7 um both) - 29 ms
22.7 / 24.7 um, 50 ms 0.271 / 0.275, 92 ms 1.624 / 1.616 mm (tendon /
particle).  C and D do not: the particle chains hold C and D at or
below B until ~49 ms (its 'stick phase'), the route's start lifting
them at once - C - B 17.4 um at 36 ms, exactly the hop's geometry
(sqrt(zB^2 + 0.14^2) - 0.14 for zB 73.6 um is 18.2 um).  The gap then
stays: at 89 ms C 2.847 / 2.571, D 4.202 / 3.662 mm, ~0.27 mm a stage;
largest 0.559 mm (1.86 % of the travel, under the 5 % the rung
investigates at).  Reading: 0.27 mm a stage is the particle chain's
length over its hop (spacing 0.3 mm against a 0.14 mm hop drawn over a
sharp rim with wraps on) - the particle model taking up a cord it laid
longer than the route; not run down further (under the threshold).
(5) A's top anchor (5.25 turns as the run reads it: 5 and the 90 deg
bend): cruise ratio 1.5615 / 1.5495 / 1.5375 against mechanics' running
1.5505 (+0.71 / -0.06 / -0.84 %), largest 4.464 (at rest), capacity
e^(mu theta) 23.2, the node never slipping (0.000 um).  At rest the
ratio is 3.945 against mechanics' anchor_ratio_collapsed 6.355: the
route at f 0 has the anchor's A-side span horizontal (the hop above),
which lifts B by nothing; mechanics' collapsed case gives the hop a
slope.  Both well under capacity; a finding on the exporter's collapsed
geometry, recorded in mk2 GOAL.md.  (4.3c's particle tackle read
1.15 - 1.18 against 1.164 for its three sections.)
(6) Route events silent over the stroke.  r4_broken (BD_0's two nodes
in C's top hole moved a hole's diameter, cord_hole_diameter 0.8 mm,
down C's land): route_through_body on BD_0, C, segment 1, depth 0.350 mm
(clearance 0.18) at t 0 - and nothing else.
(7) Runtime: 2455 steps of 0.2 ms, 492 frames; CPU 50.6 s (wall 50.7),
of it 26 span checks 17.3 s, the solve 33.3 s (bound 60 s).  The rung's
tests: '7 passed, 23 deselected, 22 warnings in 69.19s'; T.1's
'23 passed, 7 deselected in 45.34s'.

### Rung 5.1 - mk2 in the tendon mode (2026-11-08, passed on attempt 3)

Attempt 1 (parked) built the export and found three things on mk2 as
designed (below); the main session ruled on them (2026-11-08 20:10 UTC,
the owner having delegated design calls of this kind): the "in step"
reading, a derived correcting variant for the lock, the barrel's spare
turns, and the payout.  Attempt 2 (this record) is attempt 1's work with
those rulings; it was parked, because the payout ruling kept A.2's
bound against mechanics and the run was 22 um over it.  Attempt 3 (at
the end of this record) replaced that reference by the design's exact
geometry (the main session's ruling of 20:45 UTC) and passed.

Built:

- mk2's exporter: `tendon_meshes` - every body meshed for the tendon
  mode at its own deflection, TENDON_MESH_SHARE (0.1) of the route
  check's clearance (ROUTE_CLEARANCE_RADII x the cord radius: 18 um on
  mk2), no edge split, each mesh checked as the solver loads it
  (meshing.stl_round_trip) - A 1.9 k faces instead of 2.2 M, the set
  10 MB; a part whose coarse OCC tessellation leaves a T-junction (r4's
  bulkhead at 18 um) is re-meshed at half the deflection until closed.
  r4's T.2 scene changes only in its meshes (route nodes identical,
  masses within 0.15 %); level T re-run on them: '30 passed' (below).
- Why mk2's cached design_mk2_f0 was refused ("body A: mesh not
  watertight"): OCC tessellates A's bores with needle triangles 20 - 50
  nm wide; split_long_edges (MAX_EDGE_MM, the particle solver's float32
  face pick) puts points on both long edges of each needle at the same
  heights, and the STL's float32 metres with the loader's 1e-8 m merge
  merge some pairs and not others: 1546 faces collapsed and 1160 edges
  shared by 4 - 18 faces on A's bore (r 8 - 9, z 86 - 106 mm).  The
  tendon meshes have no split; the particle meshes' mesher is unchanged
  (its source keys r4's caches) - for a particle run of mk2 the fix is
  to collapse needles before the split (open).
- `_chain_route`: chains of any length (mk2: A-C-E with C's base anchor,
  B-D-F with D's) - each intermediate anchor a via with mechanics'
  anchor wraps as turns; r4's routes unchanged node for node.
- The lock: export(..., lock=True) adds the motor (mechanics' line,
  full duty, capped at L.lock_drum_torque) to the drum's angle drive;
  tendon.py: a joint with an angle drive and a motor follows the angle
  to its table's end, then the motor (TendonSolver._released).
- tendon.RouteMonitor: a face beyond the reach is no answer (_inside and
  the depth samples): MeshQuery takes a long sliver face by its box, so
  a point could get a face that is not its nearest and that face's side
  (9 false route_through_body at t 0 on the coarse meshes).
- The barrel's spare turns (ruling 3): `_drum_node` stands each blade
  string's anchor drum_spare_turns (1.5, already in mechanics' cut
  length) further back along its coil's helix, the take-off and every
  span unchanged - at f 1 routes.windings left no turn on the barrel, so
  the lock's first turn past L.turns paid the strings past their anchors
  (route_unwrap).  In the exporter, not routes.py: routes.py is in every
  particle cache's key.
- Variant `lock_shim` (ruling 2) and `scene.lock_take_up`: each stage's
  shortfall at the lock from the design's own routes and statics - the
  chain's hop take-up (its spans laid at f 0 less at f 1) plus its
  stretch, rest length x (T1 - T0) / EA, T0 the laid (frictionless f 0)
  tension and T1 the RUNNING statics at f 1: `_tendon_statics(slide=)`,
  the same balance with the capstan ratio e^(-sign mu theta) at every
  via and wrap the stroke slides the cord over (`_slide_signs`, the
  material's flow between the f 0 and f 1 lays).  The ruling said "the
  exporter's frictionless static solve"; that gives T1 = T0 on every
  chain (vertical chains carry the same weights collapsed and extended)
  and so no stretch, while the run's chains carry the capstan ratio of
  the top holes they slide over (chain A-C 5.79 / 5.35 / 5.00 N at the
  lock against 4.34 frictionless): the running stretch the ruling names
  is the friction's, so the derivation keeps the friction - still the
  exporter's statics, never a number off a run.  The drum's lock torque
  does not enter: the drive's pull ends on B, and C - F hang on the
  chains alone until their collars land.  mk2: S (cumulative, mm) C
  0.1791 (hop 0.1399 + stretch 0.0392), D 0.2363 (+0.0572), E 0.2604
  (+0.0241), F 0.2662 (+0.0058).  B's stop relieved R = sum(S) / 5 =
  0.1884 mm (the blade still extends 5 x L.travel), each collar's top
  moved by S - R: C -0.0093 (a relief), D +0.0479, E +0.0720, F +0.0778
  (shims).  A stop-face variant (STOP_VARIANTS): the design's meshes and
  open items.
- Tests: test_5_1_{cascade, seat, lock_finding, windings, routes,
  runtime}; two runs, lock_shim (the rung's) and the design
  (lock_finding asserts the finding, so a design change shows).  "In
  step" is each section's own travel over its parent against B's
  (ruling 1); test_T_2_cascade now reads it the same way.  The runtime
  tests hold BLAS at one thread (threadpoolctl, installed with uv) and
  print the machine's load.

Measured (mk2 at f 0, 3 columns, step 2e-4 s, the drum turned L.turns
over 2.203 s after the 20 ms settle, then 50 ms of lock):

- In step (lock_shim): worst 0.330 mm at t 2.233 s, in the lock (bound
  1 mm).  Stroke's end own travels B 176.975, C - B 176.783, D - C
  176.728, E - D 176.705, F - E 176.700 mm, each within its stretch
  bound of L.travel less the routes' take-up.
- The seat (lock_shim): every collar within 0.6 um of its land (bound:
  the route clearance, 18 um) - B 0 um carrying 18.1 N, C 0.6 um, D, E,
  F 0 um carrying ~0 (the lock's force ends on B; the collars above are
  on their lands, not pressed).  The as-designed run (lock_finding): B
  seated, 30.9 N; C - F off their lands 0.1847 / 0.2304 / 0.2480 /
  0.2511 mm, no load, against lock_take_up's S 0.1791 / 0.2363 / 0.2604
  / 0.2662: +3.1, -2.5, -4.8, -5.7 % (bound 20 %).
- Windings: hub intake 354.100 against L.drive_intake 354.000 (+0.100);
  barrel payout 898.059 against L.drum_payout 897.538: +0.5215 mm, over
  A.2's 0.5 mm - attempt 2's one failure (attempt 3: the reference
  replaced, below).  Mechanics' winding fit
  (mechanics._drum's stroke(): hypot(D_barrel, wound) to a fixed plan
  distance) is the approximation: the routes' oblique run ends on the
  skirt fairlead's round, whose tangent point moves - over the stroke
  the run shortens 3.289 mm against the fit's 1.961, the take-off's own
  angle on the barrel giving back 0.81 mm.  Ruling 4: correct the fit if
  contained, else keep the bound, record, and leave the rung failing.
  Not contained: the fit sizes L.turns (its bisection), so correcting it
  moves L.turns, the zones, the drum and every part's geometry, and
  mechanics.py's source is in every particle mesh's and lay's cache key
  (r4's level-4 caches would all be rebuilt), besides needing build's
  fairlead round in mechanics.  Recorded in mk2's GOAL.md as a known
  approximation (22 um over the bound on 898 mm).
- Strings: slack through the extension (attempt 1's 14.16 mm at the
  stroke's end against L.string_bias 12.54, within 2 mm; this attempt's
  test stopped at the payout assert before printing it).
- Route events (lock_shim, stroke and lock): none.  cable_overload is
  counted with the route events for A.8 (a cord over its strength is a
  design event; none expected, none fired).
- Runtime (lock_shim): 11366 steps, 2274 frames, Newton 28042, 1
  halving; CPU 237.2 s (wall 265.6 s), BLAS 1 thread, machine load 22.2
  on 20 cpus; span checks 115 in 19.3 s.  Under the 300 s target.

Pytest: tests/test_level5.py '1 failed, 5 passed, 22 warnings in
575.07s (0:09:35)' (test_5_1_windings: 0.0005215 < 0.0005);
tests/test_levelT.py on the coarse meshes '30 passed, 22 warnings in
142.83s (0:02:22)' (T.2: in step 0.143 mm own-travel reading; solve
46.0 s CPU, span checks 1.5 s - 17 s before on the fine meshes - BLAS 1
thread, load 22.1); the fast regression subset '31 passed, 183
deselected, 22 warnings in 610.13s (0:10:10)'; the particle solver
bit-identical to HEAD (INVOLVE_CPU=1, level1.pulley: every trajectory
array's sha256 equal, only meta's scene path differs).

Attempt 3 (2026-11-08, passed), on attempt 2's work with the main
session's rulings of 20:45 UTC:

- A.2's reference (ruling a; stop condition A.2 restated above): the
  run's payout and intake against the design's exact geometry,
  `scenes/level5.drum_path` - in the exporter's routes laid at f 0 and at
  f 1 (`mk2_lay`), each drum node's helix from its anchor to its
  take-off plus the free path round the fairlead's round to node 2 (the
  Bulkhead's string hole, A's top: fixed bodies), worked from the
  exported nodes and poses by its own tangent construction, not by the
  solver and never from the run.  The run's measure is the same cord:
  the wound length plus segments 0 and 1.  Barrel: run 898.0594 mm,
  geometry 898.0605 (-1.1 um); hub: 354.1000 against 354.1004 (-0.4
  um); bound 0.5 mm.  Mechanics kept as the second assertion: run less
  L.drum_payout +0.5215 mm against the fit's error the geometry derives,
  +0.5226 (free path to node 2 shortens 2.4834 mm against the fit's
  1.9607; the take-off's angle gives nothing back, -0.0000; turned helix
  less per-turn x L.turns 1e-13); hub +0.1000 against +0.1004 (the free
  path lengthens 0.1004 where the fit's half-way fairlead is symmetric:
  0).  Bound FIT_TOL 10 % of the fit error.  Attempt 2's decomposition
  (3.289 - 1.961 - 0.81) ended the run at the round's tangent point;
  to the fixed node past it the terms regroup to the same total.
  mechanics.py unchanged (ruling a: not contained).
- A.2's strings in their own test (ruling c), test_5_1_string_slack:
  at most 54.2 mN through the extension (bound 1 % of
  L.run_hub_tension, 72.5 mN); slack at the stroke's end 14.157 mm on
  each string against L.string_bias 12.538 (+1.619, bound 2 mm) - the
  fit's +0.52 plus the 1.110 mm the tip ends short of 5 x L.travel by
  the chains' take-up and stretch.
- mk2's GOAL.md: item 3 rewritten as a recorded mechanics approximation
  (geometry and the fit's error); item 4 OPEN for the owner (ruling d):
  the barrel zone has no groove for the 1.5 spare turns past the anchor.
- Everything else as attempt 2 measured it, re-run: in step worst
  0.3299 mm at t 2.2330 s; stroke's-end own travels B 176.9745, C-B
  176.7829, D-C 176.7279, E-D 176.7050, F-E 176.6997 mm, each within its
  stretch bound; lock_shim seats every collar (B 18.13 N, C 0.6 um, D -
  F 0 um); the as-designed finding +3.1 / -2.5 / -4.8 / -5.7 %; no route
  events.  Runtime (lock_shim): 11366 steps, 1 halving, CPU 146.6 s
  (wall 146.9 s), BLAS 1 thread, load 3.7 on 20 cpus (237.2 s at load
  22.2 in attempt 2); span checks 115 in 16.0 s.

Pytest: tests/test_level5.py '7 passed, 22 warnings in 309.33s
(0:05:09)'.
tests/test_levelT.py '30 passed, 22 warnings in 73.95s (0:01:13)'
(T.2 in step 0.1429 mm; r4 stroke CPU 26.4 s, solve 25.3 s, BLAS 1
thread, load 2.3).  The fast regression subset '31 passed, 184
deselected, 22 warnings in 481.28s (0:08:01)'.  The particle solver
bit-identical to HEAD (INVOLVE_CPU=1, level1.pulley: every trajectory
array's sha256 equal; only meta, which carries the scene's path,
differs).

### Rung 5.2 - mk2 driven by its motor: statics, timing and home (2026-11-08; passed by the main session's ruling of 2026-11-09 on A.1-A.4, A.8; A.6 a recorded finding for rung 5.D - see rung 5.2r below)

`scenes/level5.mk2_cycle` (exporter `export("mk2", tendons=True,
drive="motor", press=..., duration=..., power_off=[...])`): the drum
driven by mk2's own motor - mechanics' torque-speed line
(L.motor_tau_stall, L.motor_noload_speed), the driver's limit
L.motor_torque_limit, the firmware's profile from `firmware_config`
(ACCEL_MS ramp, MIN_PWM start, the slow-down by encoder count:
RAMP_COUNTS, LEDGE_WINDOW_COUNTS, FULL_TRAVEL_COUNTS, HOME_PWM) as a
`duty_cap` by the drum's angle; the sections free on their slides with
the params' joint friction (`drag`), the drum with the no-back's drag
and the thrust washer (mu x radius x the drum's axial pull); the stops
face pairs, plus the tip's underside on A's top (the collapsed stack's
second home stop).  The power is cut (1 + TIME_WINDOW) x the stroke
times after each start (the firmware's stall call comes earlier), the
button pressed STALL_MS after the first: nothing in the scene says where
or when anything stops.  Step 1 ms (CYCLE_STEP: the first 0.4 s at 1 ms
and 0.2 ms agree to 8e-4 relative on every travel, the drum's angle and
the torque - a timing error, held relative: test_5_2_step).

Package (`involve/tendon.py` only; no other package file changed, so no
particle regression): a joint's `drag` (constant Coulomb bound, between
the body and its parent); a hinge's thrust bearing (`mu` x `radius` x
the axial pull, lagged a step: THRUST_LAG); `duty_cap` [[angle, cap out,
cap in]] (the duty's magnitude capped by the joint's angle, d duty/dq
in the Newton Jacobian); `noback` +1 / -1 (one-way: solved free, then
re-solved held if the joint turns the other way); a friction row on a
held joint carries nothing.  The format table updated.

Findings (mk2's GOAL.md, "mk2 driven by its motor (Involve rung 5.2)"):
1. Mechanics' joint friction is applied against the ground (each section's
   absolute speed: power 15 v jf for six sections) - it acts between a
   section and its parent (5 v jf).  The run's cruise torque 0.0978 N m is
   21.6 % under L.drum_torque_run 0.1247; mechanics' own statics with the
   joint friction relative and the scene's resin masses (test _mech52,
   through mechanics._solve_cascade) give 0.0998 (-2.0 %).  Chain A-C's
   A side 7.076 N against 7.076 corrected.  The motor at cruise 71.0 % of
   its limit (mechanics 90.5 %, corrected 72.5 %; "about 94 %" not
   confirmed: mechanics' own number is 90.5 %, the current ratio 91.3 %).
   Its peak is the limit itself (100 %) on each stall; with the power cut
   the no-back holds 0.163 N m at the lock.
2. Retraction: mechanics clips the motor's torque at 0 (L.drum_torque_
   retract 0.0104 is the no-back drag alone); the stack's in-pull through
   the drive cords overhauls the drum - the motor brakes: -0.00646 N m in
   the retraction's direction against mechanics unclipped -0.00594
   (+8.8 %).
3. Times: extension 1.875 s (-14.9 % of L.extension_time 2.203),
   retraction 1.197 s (-16.7 % of 1.436); mechanics' corrected statics
   1.960 / 1.375 s.  Within 20 %.
4. Home as designed: the tip lands on A's top first (10.6 N) with B's base
   0.54 mm off its lip (L.home_overtravel 0.5: the lip cannot be reached
   with the tip's underside on the tops).  Variant home_lip (lip at B's
   collapsed base) fixes it.
5. The two-way no-back holds the home stall: the strings keep 3.0 - 3.2 N
   (their moment 0.117 N m, -15 % of the driver's limit) after the power
   is cut.  Variant noback_one_way (the no-back lets the drum turn the
   extend way while unpowered) releases them to 0.
6. The joints' friction makes the lock's take-up larger (rung 5.1's
   finding): lock_shim re-derived with the joints' drag in the statics
   (`lock_take_up(..., joint_drag=True)`).
7. Chains at home keep their retraction's friction-locked tension (chain
   A-C 2.4 N, the drive 1.5 N): a loop closed through A's anchor, pulling
   on no stop.  A.6's "no cable above the LED spring's pull" is physically
   wrong for them; replaced by: the strings under the spring's pull, and
   the home stops carrying no more than the stack's own in-pull (tip load
   plus weights).
8. Route events: route_unwrap on the drive's hub node (ACE_i node 0),
   -0.04 / -0.06 mm, at the home landing (4.01 and 4.03 s): the hub's
   anchors sit at their take-offs collapsed (mechanics: no turn on the
   hub at f 0) and the landing's rotor overrun pays the hub a hair past
   them.  Explained, and allowed by test_5_2_routes only there, after the
   press, under the cord's diameter.
9. Impacts: the run's peak cord tension (strings at the home landing,
   the rotor's inertia stopped by the strings) and the drive's at the
   lock landing are dynamic, not converged in the step; all under
   L.cord_peak 35.5 N (the tip hit's, rung 5.3's load).  Attempt 3
   replaced the first figures (from runs whose scripts were not kept)
   with the committed study, `tests/level5_steps.py` (through
   run_tendon, after attempt 3's solver fix): home 20.89 / 22.51 / 24.01
   N and lock 14.04 / 14.42 / 14.66 N at 1 / 0.5 / 0.25 ms; the first two
   steps are also test_5_2_half_step's.  The home's rest is
   step-dependent too: see "Attempt 3" below.

A.3's interpretation: L.cord_peak is rung 5.3's tip-hit load; the cycle
is held at its cruise peak against mechanics' running peak (corrected,
within 20 %) and its overall peak under L.cord_peak.  The torques held
within 20 % of mechanics corrected AND the gap to mechanics' figures
within 20 % of the corrections' own, so either model drifting fails.
A.4: extension from the motor's start to B's collar on its land,
retraction from the press to the first home stop closing.

The rung passes on variant cycle_fixes (lock_shim with joint drag,
home_lip, noback_one_way).  Measured on it (attempt 1; attempt 3's
solver fix moved the home's figures - below): in step worst 0.396 mm
(bound 1 mm); every collar on its land at the lock (B 37.1 N, the others
0 - 0.2 um); windings as 5.1 (ACE 354.100 / S 898.061 mm, geometry to
0.1 um); strings carry nothing in the extension; their slack at L.turns
14.579 mm (+2.04 over the bias: the tip 1.531 mm short of 5 x L.travel by
the chains' running stretch, larger with the joints' friction; slack less
that shortfall +0.51, within 2 mm - A.2's slack check held net of the
cascade's shortfall); home B's base 0.095 mm off its lip (0.1), tops
against B's C -0.156, D -0.197, E -0.164, F -0.095 mm (0.2), the tip on
A's top 0.85 N, strings 0 N, the home stops 0.85 N against the in-pull
3.20 N.  Runtime: cycle_fixes 4870 steps, CPU 222 s; design 4743 steps,
CPU 163 s (BLAS 1 thread, load 2.7 - 3.4 on 20 cpus).

Pytest: tests/test_level5.py -k test_5_2 '9 passed, 7 deselected in
446.79s (0:07:26)'; -k test_5_1 '7 passed, 9 deselected in 339.77s
(0:05:39)'; tests/test_levelT.py '30 passed in 77.81s (0:01:17)'.  No
package file but tendon.py changed: no fast regression.

**Attempt 3 (2026-11-08): the solver at the lock stall; the cycle at
half the step.**  The verifier ran the cycle at 0.5 ms through run_tendon
and it stopped at t = 1.98537 s (the lock's stall, the power still on),
every halving down to 2 us failing.  Cause (out/r52c's snapshot of the
step): D seated on C's stop (stop C-D, gap -4.6e-15 m - float64's
roundoff on poses ~0.9 m from the origin) with D's slide friction stuck
on C.  The stop's row asked the step to close that gap, a relative
velocity g0 / h; the stuck friction's row asked for zero; one coordinate,
two inconsistent rows, a residual gmass g0 / h^2 that Newton cannot
remove and each halving makes four times larger (1.6e-8 N at 31 us,
above NEWTON_TOL).  And the pair is statically indeterminate - nothing
says how the load splits between the stop's force and the friction's -
so the Jacobian was singular (cond 1e17 against ~1e8), and the plain
solve's direction carried an arbitrary split of order 1e7 N that the line
search could only shrink.  Fixed in tendon.py, generically: a seated
stop holds the gap it starts the step with when that is within GAP_HOLD
(1e-12 m: 1e4 ulps at 1 m, 1e6 under STOP_PAST) instead of driving it to
zero, so the two rows agree; and a singular Jacobian (an LU pivot under
SINGULAR_PIVOT, 1e-13, of the largest) takes the least-norm Newton
direction (lstsq), which keeps the split where the predictor left it.
NEWTON_TOL and HALVINGS unchanged.  The cycle now runs at 1, 0.5 and
0.25 ms through run_tendon with fewer halvings (1 ms 27, was 183; 0.5 ms
11; 0.25 ms 8) and less CPU (1 ms 166.8 s, was 222.3).

The fix moved the 1 ms run's home: before it, the singular solve chose
the stop / friction split at random wherever a section sat stuck on a
seated stop, and the split decides how much each section's friction
holds as the stack lands.  At 1 ms after the fix: B's base 0.0788 mm off
its lip (was 0.095), tops against B's C -0.1365, D -0.1722, E -0.1419,
F -0.0788 mm (were -0.156 / -0.197 / -0.164 / -0.095); the tip on A's
top 0.805 N; the run's peak 20.89 N.  Everything else as before to the
printed digits (A.1 0.396 mm; windings; A.3 0.09779 N m, -2.0 % of the
corrected statics; A.4 1.8748 / 1.1958 s).

The step study (test_5_2_half_step at 1 / 0.5 ms; tests/level5_steps.py
for 0.25 ms; cycle_fixes):

| step | extension s | retraction s | cruise N m | lip mm | C / D / E / F against B mm | home / lock peak N |
|---|---|---|---|---|---|---|
| 1 ms | 1.87478 | 1.19578 | 0.09779 | 0.0788 | -0.137 / -0.172 / -0.142 / -0.079 | 20.89 / 14.04 |
| 0.5 ms | 1.87438 | 1.19546 | 0.09779 | 0.1003 | -0.156 / -0.198 / -0.166 / -0.100 | 22.51 / 14.42 |
| 0.25 ms | 1.8742 | 1.1954 | 0.09779 | 0.1092 | -0.164 / -0.209 / -0.177 / -0.109 | 24.01 / 14.66 |

The times move 2e-4 relative from 1 to 0.5 ms and the torques < 1e-5
(test_5_2_half_step holds them to STEP_TOL, 1e-3).  The home's rest does
not converge with the step at A.6's resolution: the lip gap moves 21.5
then 8.9 um a halving (ratio 0.41), D's top 25.8 then 10.7 um; the
geometric extrapolation gives the step-converged home at B's base ~0.115
mm off its lip and D ~0.216 mm under B's top - both OUTSIDE A.6's 0.1 /
0.2 mm bounds.  **A.6 on cycle_fixes passes at the scene's 1 ms step
only because the coarse step undershoots the landing; at 0.5 ms the lip
already reads 0.1003 mm (> 0.1).**  Why: the landing is an impact - the
rotor's inertia stopped by the strings, A's anchor slipping - and the
stack stays wherever the sections' friction catches it; how far it gets
is the impact's resolution.  test_5_2_half_step bounds the step's effect
on the home gaps by HOME_STEP_TOL (half A.6's lip band; measured 26 um,
1 ms to 0.5 ms) and prints A.6's verdict at both steps; it does not
claim the margins resolved.  For rung 5.D (the homing fix, firmware's
back-off and the home geometry): its home margins must be read at a
converged step, or the homing must not depend on where an impact leaves
the stack.  Recorded in mk2's GOAL.md beside finding 4.

Attempt 3's tests: tests/test_level5.py -k test_5_2 '10 passed, 7
deselected, 22 warnings in 586.00s (0:09:45)' (cycle_fixes CPU 166.8 s,
design 141.6 s, half step 214.9 s; load 2.7 on 20 cpus) and, after the
tolerance rename below, '10 passed, 7 deselected, 22 warnings in
593.38s (0:09:53)';
tests/test_levelT.py '30 passed, 22 warnings in 80.44s (0:01:20)';
-k test_5_1 '7 passed, 10 deselected, 22 warnings in 299.62s (0:04:59)'.
tendon.py changed, so the fast particle regression ran: '31 passed, 194
deselected, 24 warnings in 505.94s (0:08:25)'; and the particle solver
unchanged - rung 1.1's pulley on the CPU (INVOLVE_CPU=1) at HEAD and
now: every trajectory array identical, sha256 011c6996...8d80e59 both
(the meta differs only by the scene's path).  Also: test_5_2_home_
finding's tolerance renamed STALL_HOLD_TOL (its own reason; was
FINDING_TOL, the same 0.2).

### Rung 5.2r - rung 5.2 closed by ruling; A.6 a converged finding (2026-11-09)

The main session's ruling (2026-11-09 ~00:05 UTC, under the owner's
delegation): rung 5.2 passes on A.1-A.4 and A.8 at its variant
cycle_fixes; A.6 (home: B's base within 0.1 mm of its lip, every top
within 0.2 mm of B's) is NOT passed - at the 1 ms step it held only
through the step's error (lip 0.0788 / 0.1003 / 0.1092 mm, D's top
-0.172 / -0.198 / -0.209 mm at 1 / 0.5 / 0.25 ms; the geometric
extrapolation ~0.115 / -0.216 mm).  It is a recorded design finding
(mk2's GOAL.md, "mk2 driven by its motor", item 9), which rung 5.D
fixes in the design (homing geometry, the firmware's slow final
approach and back-off) and must then pass on a CONVERGED reading.

Done (tests only; no package or mk2 file changed, so no particle
regression):
- `test_level5.richardson(coarse, fine, ratio=2, order=1)`: a converged
  reading of any end-state quantity from two steps (g* = g(h/r) +
  (g(h/r) - g(h)) / (r^p - 1); first order at r = 2: 2 g(h/2) - g(h));
  scalars, arrays or dicts (_reading's).  For the next rungs (5.D's
  home).  Its own check, test_5_2r_richardson: forward Euler on y' = -y
  to t = 1 - the extrapolation's error 1.6e-5 / 3.9e-6 / 9.6e-7 from h
  0.02 / 0.01 / 0.005 (ratio ~4: second order, the first-order term
  cancelled), under 0.1 of the fine run's own; an exact C h (and C h^2
  at order 2) error removed to roundoff.
- test_5_2_home is now the finding test: from the 1 and 0.5 ms runs
  (the fixtures test_5_2_half_step shares) it asserts the converged home
  MISSES A.6 (lip > 0.1 mm or a top > 0.2 mm), so it fails - and must be
  rewritten as A.6's pass - the day the design homes within A.6.  The
  rest of A.6 as 5.2 restated it (strings under the LED spring's pull;
  the home stops carrying no more than the stack's in-pull) still
  asserted.  Measured (first-order Richardson from 1 / 0.5 ms): lip
  0.1218 mm; C -0.1762, D -0.2238, E -0.1906, F -0.1218 mm (D and the lip
  both outside; the first-order figure sits a little beyond the 3-step
  geometric one, 0.115 / -0.216, the halving ratio being 0.41 not 0.5 -
  same side of A.6 either way); strings 0.036 N against 0.896; stops
  0.805 N against the in-pull 3.204 N.
- The level 5 table row and rung 5.2's heading say "passed by the main
  session's ruling of 2026-11-09 on A.1-A.4, A.8; A.6 a recorded finding
  for rung 5.D".

Pytest: tests/test_level5.py -k test_5_2 '11 passed, 7 deselected, 22
warnings in 600.39s (0:10:00)' (cycle_fixes CPU 166.0 s, design 146.1 s,
half step 221.4 s).

### Rung 5.D - mk2's design decisions from rungs 5.1 and 5.2 (2026-11-09; passed in attempt 2 under the main session's rulings)

The decisions (the main session, 2026-11-08, under the owner's
delegation; mk2's GOAL.md, "the decisions on rungs 5.1 and 5.2"): the
lock's play accepted (A.1's seat clause restated above), mechanics'
winding fit and loads corrected, the barrel's spare turns grooved, the
lip at B's collapsed base with the tip clear of A, the firmware's
back-off and slow final approach.  Built in mk2 (mechanics, firmware,
config.h, build, routes, scene) and in the tests: test_5_1_seat (the
as-designed seat, was lock_finding), test_5_1_lock_shim (the variant,
was the seat test), the 5.1 / 5.2 winding, statics and timing checks
against mechanics directly (_mech52 removed), test_5_2_home the A.6
pass on the Richardson reading, the 5.2 cycle on the design (no
cycle_fixes), and test_5_D_winding_fit / _spare_groove / _home_faces /
_firmware.  No package file changed.

Measured: windings - mechanics and the exported routes' geometry equal
to < 1 nm at f 0.5 and 1 (payout 897.53044, intake 354.00000 mm), the
5.1 run's to < 0.1 um; home converged (1 / 0.5 ms Richardson) lip
0.0041 mm, worst top F +0.055 mm (A.6 0.1 / 0.2); strings at home
0.42 N (the spring 0.90); the cruise 0.0978 against L 0.1035 N m
(-5.5 %), retraction -0.0065 against -0.0071 (-9.2 %); extension
1.987 against 1.990 s (-0.2 %), retraction 1.273 against 1.518 s
(-16.2 %); the motor-driven lock: B seated 22.8 N, C - F +1.2 / -5.1 /
-7.2 / -8.0 % of lock_take_up(joint_drag) - with "no load" read as
under NEWTON_TOL (the open stops read +-2e-15 N).

Attempt 1 failed two checks (parked as out/r5d_wip.patch):
- test_5_1_seat: F stands 0.2093 mm off its land against lock_take_up's
  0.2646 (-20.9 %, bound 20 %; C - E -3.6 / -14.3 / -18.9 %).  With the
  intake now exact, B ends rung 5.1's prescribed stroke short by its
  drive's running stretch (0.076 mm; 0.025 at HEAD, where the old fit
  took in 0.10 mm extra), the lock's full-duty pull brings it in at
  8.5 rad/s of drum, and C - F, flung up their frictionless slides, are
  held there by the chains' capstan anchors - nearer their lands than
  the statics' stand-off.  Step-converged (0.2065 mm at 0.1 ms); the
  firmware's MIN_PWM in place of full duty gives 0.2117 (-20.0 %): the
  low-speed torque is the limit either way.
- test_5_2_half_step, 'retraction': 1.27260 / 1.26688 s at 1 / 0.5 ms,
  0.45 % against STEP_TOL 0.1 %.  The time to the slow approach's start
  agrees; the slow approach after it (57.8 / 52.5 ms) is the motor
  decelerating over its 12 ms time constant, a twelfth of it a step -
  backward Euler's first-order lag in the transient.  Its home rest
  agrees to 1.7 um.

The main session's rulings (2026-11-09 03:10 and 14:40 UTC, under the
owner's delegation), applied in attempt 2:
- (i) test_5_1_seat: rung 5.1's lock is entered by a prescribed drum
  angle and then the full-duty pull - not how the design locks.  The
  two-sided 20 % model check stays on the firmware-driven lock
  (test_5_2_cascade, +1.2 / -5.1 / -7.2 / -8.0 %); in 5.1 the design
  property that matters is held: the play never larger than predicted,
  0 <= stand-off <= SEAT_PLAY_MAX (1.2) x lock_take_up, each of C - F
  carrying no load (|F| < NO_LOAD = NEWTON_TOL).  A.1 above says so.
- (ii) test_5_2_half_step: STEP_TOL (0.1 %) was rung 5.2's own choice,
  not a stop condition.  The times are judged on the Richardson-converged
  reading (test_5_2_timing, A.4) and the step's effect on a time bounded
  by TIME_STEP_TOL = TIME_TOL / 20 (1 %), a twentieth of A.4's band, as
  HOME_STEP_TOL is a fraction of A.6's.  The torques keep STEP_TOL (they
  agree to < 1e-5 N m).  A.4 above says so.
- (iii) (the owner: "8 hours is absurd") mk2's design check
  (src/verify_design.py) is NOT run in this rung: the 2.24 mm longer
  drum invalidates its mesh and lay caches, and a cold check re-lays all
  9 cords and re-checks every guide, 8+ hours, and was once killed by
  the box's memory limit.  DEFERRED, to be run separately outside the
  ladder; the tendon runs' own span checks (route_through_body and the
  route events, every frame) cover the cords against the parts for this
  rung.  The memory fixes an interrupted attempt-2 builder made for that
  check (check._FacePoints' point budget, design._line_sep in blocks,
  verify_design's checks a process each) are NOT in this rung: untested
  and outside its scope, they are parked as out/r5d_designcheck_memory.
  patch for the deferred check, so no package file changed here.

Measured in attempt 2 (tests/test_level5.py + test_levelT.py, '51
passed in 731.15s'): 5.1's angle-driven lock C - F at -3.6 / -14.3 /
-18.9 / -20.9 % of lock_take_up (inside [0, 1.2]); the converged
extension 1.9856 s against L 1.9901 (-0.2 %), retraction 1.2612 against
1.5184 (-16.9 %; at 1 / 0.5 ms 1.27260 / 1.26688 s, 0.45 % a halving,
under TIME_STEP_TOL; the time to the slow approach -0.03 % a halving,
the slow approach itself -9.2 %); the cruise torque 0.09778 N m both
steps (-5.5 % against L), the motor at 71.0 % of its limit in the cruise
(mechanics 75.1 %); home converged lip 0.0041 mm, worst top F +0.0553 mm
(1 ms 0.0074 / 0.0762, 0.5 ms 0.0058 / 0.0658; A.6 0.1 / 0.2), strings
at home <= 0.433 N against the LED spring's 0.897; payout and intake
equal mechanics and the geometry to < 0.1 um; string slack, the direct
A.2 check (2 mm): 5.1 at the stroke's end 13.90 mm against string_bias
12.53 (+1.37; the tip 1.38 mm short of 5 x travel), 5.2 at L.turns
14.32 (+1.79; the tip 1.80 short).  CPU: 5.1 137.8 s; the cycle 120.5 s (1 ms) and
190.9 s (0.5 ms); r4 (T.2) 27.0 s.

### Rung 5.3 - the lock: the no-back law, a 30 N tip push (2026-11-09; passed, A.5 as restated)

Scope (the main session's ruling of 2026-11-09 15:20 UTC): a minimal
5.3 - a tendon-mode push scene and test_5_3_* tests, the give as
designed and on lock_shim against `L.tip_hit_give`, the load path, the
route events.  No package file changed; nothing on mk2's code side.

Built: `scenes/level5.mk2_push` - mk2 driven out by its motor exactly as
rung 5.2's cycle (export(drive="motor"), the power cut at the settle +
1.2 x `L.extension_time`: LOCKED, the two-way no-back holding the drum),
then mechanics' tip hit (`load_scenarios`' Tip_hit, 30 N: `tip_hit_force`)
pushed down the blade's axis at the exporter's own tip-load point -
ramped in over PUSH_RAMP 0.2 s from PUSH_WAIT 0.05 s after the cut, held
PUSH_HOLD 0.3 s, ramped out, held 0.3 s.  `frictionless=True`, the model
run: the stack laid extended (export at f 1) with the drum held at its
angle, the friction table's lips and fairleads and the slides' drag at
0, the anchors' (`capstan`) friction kept - at mu 0 an anchor is no
anchor: the first attempt zeroed the whole table and C - F fell off
their chains at the lay.  (The motor-driven extension frictionless rang
for over 10 min of CPU without finishing: abandoned; the ringing is no
part of the question.)

Measured (tests/test_level5.py -k test_5_3, '6 passed, 21 deselected, 22
warnings in 157.68s (0:02:37)'):
- The frictionless model run: give 16.4836 mm against `L.tip_hit_give`
  17.3840 (-5.2 %, inside A.5's 20 %); back to -0.0000 mm.
- mk2 as designed, the design's friction: give 9.9582 mm (-42.7 %);
  lock_shim 9.9558 mm (-42.7 %).  **The play costs the lock nothing**:
  design against lock_shim +0.024 % (PLAY_GIVE_TOL 1 %, a twentieth of
  A.5's band).  The push takes B 0.15 mm off its land and every collar
  further off its own (C - F 1.12 / 2.46 / 3.43 / 3.96 mm): the collars'
  stand-off is in the direction the push opens anyway, so seating them
  changes nothing.  Rung 5.D's decision (1) stands.
- Why the design's give is 43 % under mechanics': the lips' capstan
  friction (mu 0.05 at every top hole and fairlead) holds back part of
  the push's tension down the stack - the chain over B's top carries
  35.06 N on C's side and 29.96 on A's (e^(0.05 pi) = 1.17), and the
  drive's span off the hub rises by 5.75 N a column against the
  frictionless unit load's 0.833 x 30 = 25 N.
  Split by runs (out/, not in the suite): the lips' friction off, the
  slides' drag kept, 16.03 mm (-7.8 %); the drag off, the lips kept,
  10.44 mm - the lips are the effect.  The tensions agree with
  mechanics' own frictional hit statics: chains DF / CE / BD / AC 10.886
  / 20.210 / 28.203 / 35.060 N against `L.chain_peak` 11.011 / 20.441 /
  28.532 / 35.492 (-1.1 to -1.2 %).  So the route model and mechanics
  agree on the statics with friction and on the give without it;
  mechanics' compliance alone leaves the friction out.  A finding on
  mechanics' model (mk2's GOAL.md, "Involve rung 5.3"), conservative for
  the give; the give is still ~10x mk2's `tip_hit_give_limit` (1.0 mm,
  the report's OPEN item), so it closes nothing.
- The return: the tip back to +0.0131 mm (design) / +0.0097 mm
  (lock_shim) of where it stood (RETURN_TOL 0.1 mm, A.6's resolution);
  B reseated on its land at 22.35 N (22.81 before the push: the drive's
  tension relaxed a little through the lips); the drum unmoved, 0 rad.
- The load path under the whole push, at rest: every stop open and
  carrying 0 N (the lands unloaded first, as mechanics says), the
  strings 0 N, the no-back holding 0.2172 N m against mechanics'
  `L.noback_torque` 0.2836 (-23.4 %: mechanics takes the hub tension at
  the lips' friction against the cords throughout - its bound, sized
  with a capacity ratio of 12.9 on it); every cord's peak 35.06 N
  against the working share of its strength, 74 N.  Route events
  silent on all three runs.
- CPU: as designed 69.0 s, lock_shim 70.1 s (3464 steps at 1 ms, 6
  halvings each), frictionless 12.0 s; BLAS at one thread.

The check changed, and why: A.5's "within 20 % of `L.tip_hit_give`" is
the check of a frictionless model; the property it guards - the lock's
stiffness as mechanics derives it - is checked where the model applies
(test_5_3_give_model, 20 %), and on the design the give is bounded by
it (friction can only hold back) with its gap recorded, the chains'
tensions under the push held to mechanics' frictional statics at A.3's
20 %.  Nothing was loosened to pass: the as-designed give misses the
20 % band and the test says so and prints it.

### Rung 5.4 - three full cycles without drift (2026-11-09; passed)

Built: mk2's exporter takes `press` as a list (`scene._motor_drive`,
mk2 side, its own commit): the presses alternate retract / extend as the
firmware's button does from LOCKED and RETRACTED, `power_off` one a
stroke, each stroke ramped from MIN_PWM as the first; the single-press
scenes of 5.2 / 5.3 are byte-identical (scene.json hashed before and
after).  `scenes/level5.mk2_cycles(n=CYCLES=3)`: mk2 as designed, from
home, each cycle 5.2's cycle with 5.3's tip push while LOCKED - extend
from the settle (cycle 1) or the press, power cut at (1 + TIME_WINDOW)
x `L.extension_time`, the push from PUSH_WAIT after the cut (ramp,
hold, ramp out, hold), the button when the push is over, retract, power
cut at (1 + TIME_WINDOW) x `L.retraction_time`, the button STALL_MS
later.  Times only.  `tests/test_level5.py` test_5_4_*: the two runs
(1 ms and 0.5 ms) in two forked processes at once (the fixture
cycles_runs); every check of 5.2 and 5.3 on each cycle; the drift.  No
package file changed.

Two checks restated for several cycles, and why (neither loosened):
- A.1's "in step" is held on every frame but the pushes': under the
  30 N push the locked stack gives by each chain's own compliance,
  unequal by design (3.81 mm out of step under it) - that is A.5's
  give, held by test_5_4_push.  Outside the pushes 0.40 mm (1 mm).
- A.2's "strings carry no tension during extension": cycles 2 and 3
  start from a home stall, which leaves the strings pulling 0.42 N (A.6:
  under the LED spring's 0.90; the no-back holds it), not from the lay.
  The first frame after the press read 159 mN of it.  The strings are
  held slack from where the drum has paid out their stretch at the
  cycle's start (the run's own state: 0.015 mm, within ~1 ms) and never
  tighter than they started anywhere in the extension.  After it they
  carry 0.17 uN against the 59 mN bound, every cycle.

The drum's duty cap is by its absolute angle; the firmware re-zeroes its
count at each home stall (homed()).  Every home stall landed within
0.017 count of the first (ENCODER_COUNTS 1), so the two are the same to
the encoder's resolution (test_5_4_drift holds it).

Measured (tests/test_level5.py -k test_5_4, '9 passed, 27 deselected,
22 warnings in 623.25s (0:10:23)'), cycles 1 / 2 / 3:
- A.7, the drift (cycle n against cycle 1, the worst of any segment,
  node or drum): at the lock 0.0040 / 0.0022 mm, under the push 0.0124
  / 0.0124 mm, at home 0.0057 / 0.0047 mm (1 ms); 0.0008 / 0.0027 /
  0.0028 mm worst at 0.5 ms; DRIFT_TOL 0.1 mm.  Nothing accumulates: the
  cycle-3 differences are no larger than cycle 2's.  The lay to the
  first home (the shake-down, the lay's frictionless statics giving way
  to the stuck tensions) moves 0.074 mm (S_0:3) - printed, not judged.
- A.1 at each lock: B seated (22.8 - 23.0 N), C - F +1.2 / -5.1 / -7.2
  / -8.0 % of lock_take_up's S, the same each cycle to 0.2 %.  At 0.5 ms
  -0.3 / -7.5 / -9.9 / -10.8 %.
- A.2: payout and intake within 0.08 mm of mechanics and the geometry
  (0.000 in cycle 1; cycles 2 and 3 start from the home stall's angle,
  0.017 count off the lay's); slack at L.turns 14.32 mm against
  string_bias 12.53 (+1.79, as 5.2).
- A.3: cruise 0.09778 N m (-5.5 %), retraction -0.00647 (-9.2 %), the
  cruise peak 7.077 N (-3.0 %), identical each cycle; the chains under
  each push -1.1 to -1.2 % of `L.chain_peak`; outside the pushes the
  peak 11.06 N (L.cord_peak 35.49), every cord under 35.06 N (74 N its
  working share), the motor at its 0.1377 N m limit only at the stalls.
- A.4, converged: extension 1.9856 / 1.9855 / 1.9855 s (-0.2 %),
  retraction 1.2611 / 1.2680 / 1.2707 s (-16.9 / -16.5 / -16.3 %).
  The retraction's step effect changes sign after cycle 1 (1.27266 ->
  1.26690 in cycle 1, 1.26747 -> 1.26773 in cycle 2): later cycles
  start from a home whose rest depends on the step.  Under
  TIME_STEP_TOL, but the Richardson reading there is not asymptotic.
- A.5 on every push: give 9.958 / 9.944 / 9.943 mm (1 ms; -0.14 / -0.16
  % of cycle 1's, PLAY_GIVE_TOL 1 %), 9.971 / 9.969 / 9.974 at 0.5 ms;
  the tip back within 0.013 mm, B reseated, the drum unmoved.
- A.6, converged: lip 0.0041 / 0.0052 / 0.0055 mm, worst top F +0.055 /
  +0.062 / +0.064 mm (0.1 / 0.2).  The step from cycle 2 to 3 is a third
  of the step from 1 to 2, so the readings settle rather than build up.
  Strings at home 0.42 - 0.43 N; the home stops carry 0 N against the
  stack's in-pull of 3.20 N.
- A.8 / A.9: no route event at either step in three cycles (5.2's
  explained hub unwrap did not fire either), no design event: nothing
  for mk2's GOAL.md to explain.
- CPU: 1 ms 396.1 s (16280 steps, 29 halvings), 0.5 ms 616.3 s (32502
  steps); span checks 109 s of each; the wall of both at once 617 s,
  RUNTIME_WALL_54 900 s.  That is 24 - 38 s of CPU a simulated second:
  the half step is the rung's cost.  Retraction and home are the only
  readings that need it.


### Rung 5.5 - design sweeps: friction and orientation (2026-11-09; passed)

Scope (the owner's decision of 2026-11-08): B.1 and B.2 in the tendon
mode.  B.3 (a side load) and B.4 (the firmware in the loop, and with it
the cut cable) are deferred, to be done later if needed.  No package
file changed.

Built:
- mk2's exporter takes `blade` ("up", "down" or "horizontal";
  `scene.BLADE`). It turns gravity in the saber's frame and lays the
  routes under it. "up" writes every earlier scene byte for byte
  (L5_mk2_cycle's scene.json hashed before and after). This is in
  mk2's own commit.
- `scenes/level5.mk2_sweep(mu)` is mk2 as designed with the cords'
  friction at every lip and fairlead set to mu (`SWEEP_PAIRS`). That is
  the design's `lip_friction`, mechanics' e^(mu pi) / e^(mu pi/2) and
  the open "Friction" item. Three things keep the design's values:
  the anchors' wraps (`capstan`, string_friction: rung 5.3, at mu 0 an
  anchor is no anchor), the drum, and the joints' drag (a force).
- The firmware stays the design's, built for 0.05, as a rougher
  prototype would run it. The power-offs are its own timeouts
  (EXTEND_TIMEOUT_MS 5.97 s, RETRACT_TIMEOUT_MS 4.555 s). mk2_cycle's
  1.2 x stroke windows would cut a slower stroke short and call it a
  jam.
- `mk2_cycle(blade=)`: rung 5.2's cycle with the blade turned.
- `tests/test_level5.py` test_5_5_*: 14 runs at 1 ms, 8 forked
  processes at once (SWEEP_WORKERS: the 20 GiB cgroup against ~1.4 GB
  of peak RSS per run).

Each friction's outcome is read off the run. Nothing in the scene says
whether the stack locks:
- **locked**: B seated and loaded at the cut.
- **timed out**: the drum still turning, B short of its land at the
  timeout.
- **stalled**: the firmware's own stall test, under one count in
  STALL_MS before B lands.

"A section stops while the drum turns" is A.1's in-step check broken
(IN_STEP, 1 mm), held on every frame.

Measured (tests/test_level5.py -k test_5_5, '6 passed, 36 deselected,
22 warnings in 443.53s (0:07:23)'):

| lip mu | cruise N m (A) | mechanics N m (A) | outcome | extension | at the cut | home lip / worst top mm |
|---|---|---|---|---|---|---|
| 0.05 | 0.09778 (1.755) | 0.10346 (1.846), -5.5 % | locked, B 22.81 N | 1.987 s | seated | 0.0072 / 0.075 |
| 0.06 | 0.11035 (1.957) | 0.11671 (2.059), -5.4 % | locked, B 12.23 N | 2.304 s | seated | 0.0187 / 0.148 |
| 0.07 | 0.12493 (2.190) | 0.13206 (2.304), -5.4 % | timed out | - | B 0.116 mm short, the drum creeping at 0.335 rad/s | 0.0323 / 0.228 |
| 0.08 | at the limit | 0.14984 (2.589) | stalled at 0.42 s | - | B at 3.83 mm | 0.0479 / 0.312 |
| 0.09 - 0.15 | at the limit | 0.170 - 0.389 | stalled at 0.32 s (the stall test's first chance) | - | B at 0.73 - 0.24 mm | <= 0.062 / <= 0.385 |

The A.6 home figures are read at the 1 ms step and are not judged off
the design's friction.

- **Where the run current meets the driver's limit.** The run's cruise
  torque sits at 0.946 x mechanics' across the cruising frictions
  (-5.5 / -5.4 / -5.4 %: the joints' relative friction, rung 5.D's
  figure). Carried along mechanics' curve, it reaches the limit
  (2.395 A, 0.13770 N m) at lip mu **0.0777**. Mechanics' own crossing
  is **0.0733**, and A.3's 20 % band on the torque puts it between
  0.0586 and 0.0907. Every friction above 0.0777 stalls with the motor
  at its limit, and none below it stalls. The motor's limit is what
  stops the stack.
- **Where the cascade jams.** It never jams in B.1's sense. No section
  stops while the drum turns at any friction: worst in-step 0.236 -
  0.511 mm against 1 mm. The chains tie each section to the next
  however rough the lips. The stroke fails in two other ways:
  - **Stall (0.08 and above):** the whole stack and the drum stall
    together within 0.3 - 0.4 s of the start, with the motor at the
    driver's limit. The firmware's stall test fires, which is the
    firmware's jam.
  - **Timeout (0.07, short of the limit):** the stroke runs (cruise at
    91 % of the limit), but through the ledge window the firmware caps
    the duty at MIN_PWM (120, sized at 0.05 with pwm_margin). Its line's
    stall torque, 0.1384 N m, is barely over the 0.1366 N m the stack
    then needs, so the drum creeps at ~0.4 rad/s (~2 counts per
    STALL_MS: no stall called). B is 4 mm short at 2.26 s and still
    0.116 mm short of its land when EXTEND_TIMEOUT cuts the power at
    5.97 s. The prototype would fault, not lock.
- So mk2 as designed locks at lip friction up to 0.06 and no further.
  Mechanics' GOAL.md item ("at 0.08 the run current meets the driver
  limit; at 0.10 the cascade jams") is too generous on both counts.
  This is recorded in mk2's GOAL.md against its open "Friction" item.
- **Every run comes home after the press.** A jammed stroke retracts
  from where it stalled: B's base on its lip within 0.1 mm in every
  run. The tops come home less flush as the friction rises (worst
  0.228 / 0.312 / 0.385 mm at 0.07 / 0.08 / 0.09, over A.6's 0.2 mm,
  which is the design's band). At 0.10 and above the stack hardly left
  home, and the hub's drive cords go a hair past their anchors on the
  return: rung 5.2's explained route_unwrap, 3 events each at 0.11 -
  0.15. There are no other route events.
- **B.2, the cycle completes in all three orientations** (rung 5.2's
  windows, the design's friction):

  | Blade | Extension | Retraction | Cruise N m | Lock B | Home lip / worst top mm |
  |---|---|---|---|---|---|
  | up | 1.9866 s | 1.2726 s | 0.09778 | 22.81 N | 0.0074 / 0.076 |
  | down | 1.8635 s | 1.2910 s | 0.09003 | 28.90 N | 0.0158 / 0.124 |
  | horizontal | 1.9213 s | 1.2813 s | 0.09390 | 25.93 N | 0.0114 / 0.100 |

  C - F carry nothing at the lock. The strings at home pull 0.37 -
  0.42 N against the LED spring's 0.897 N. There are no route events.
  Blade down is the easiest case: gravity, about 0.3 N on the 31 g
  stack, helps the extension, and B seats 6 N harder at the same
  driver's limit. Home is read at the scene's step;
  test_5_2_half_step bounds the step's effect on home in the design's
  orientation.
- **CPU.** One sweep run is 181 - 249 s for its 10.8 s of simulated
  cycle, except 0.07 at 427 s (its 3.7 s creep is all motion). The
  stalled runs spend 136 - 155 s of theirs on span checks. Blade runs
  are 148 - 155 s. Fourteen runs at once took 428 s of wall time
  against RUNTIME_WALL_55, 1200 s.

Two checks are read at the scene's step alone, and why:
- The sweep's outcome. The torques move < 1e-5 N m a halving (rung
  5.2), and the outcome is decided by the motor's line against the
  load by 1 % or more.
- B.2's home. B.2 asks whether the cycle completes. A.6's converged
  reading stays the design orientation's (test_5_2_home).

### Level 5 for the owner: what Involve showed about mk2 (2026-11-09)

The question the owner asked Involve to answer (2026-11-08): do mk2's
cable paths and connections make sense, and do they move the mechanism
as intended when run dynamically?  On the route model (the tendon mode),
from mk2's own exporter and nothing else, the answer is yes - with the
findings below.

**What works as designed.**
- The cascade emerges. With nothing in the scene saying so, the drive
  cords round the tackle under B and the chains A-C-E and B-D-F move
  B - F in step: within 0.4 mm over a 177 mm stroke (A.1; 5.1, 5.2,
  every 5.4 cycle, every orientation and friction).
- The drum's two windings agree with the design's geometry. Payout and
  intake match mechanics and the exported routes to < 0.1 um (A.2,
  after 5.D corrected mechanics' fit). The strings are slack through
  the extension by design.
- Motor-driven statics and timing agree with mechanics:
  - cruise torque -5.5 %;
  - extension -0.2 %;
  - retraction -16.9 %, inside A.4's band, the largest model gap left:
    mechanics assumes B lands at drum speed, while the stack overhauls
    the drum on the slow approach (A.3 / A.4).
- The lock holds. A 30 N tip push gives 9.96 mm, and the tip returns
  within 0.013 mm. The play the lock leaves at C - F costs no stiffness
  (+0.024 %) (A.5).
- Home is found, converged: lip 0.004 mm and tops within 0.064 mm,
  with the strings under the LED spring (A.6, since 5.D's homing
  fixes).
- Three cycles repeat without drift: worst 0.0124 mm against 0.1 mm,
  and the firmware's re-zero is exact to 0.017 count (A.7).
- The cycle completes blade up, down and horizontal (B.2).
- No route event is unexplained anywhere (A.8 / A.9). The one event
  is the hub's drive cords going a hair past their anchors when the
  drum lands home, which the route model has no node for.

**Findings on mk2, each in its GOAL.md design record.**
1. **Friction (5.5, the open item): the margin is narrow.**
   - It locks at lip friction up to 0.06.
   - At 0.07 it times out creeping through the ledge window at
     MIN_PWM.
   - From 0.08 it stalls at the driver's limit within half a second.
   - The current meets the limit at 0.078.
   - Printed resin lips are likely above 0.06, so measure them before
     ordering. A larger MIN_PWM (or a full-duty creep, as LOCKING
     uses) would recover 0.07. Above 0.078 only less friction or more
     motor would help.
2. **The lock seats B only** (5.1). C - F stand off their lands by
   their chains' take-up, 0.21 - 0.34 mm cumulative up the
   stack. Accepted as designed (5.D),
   and shown to cost nothing (5.3).
3. **Homing** (5.2 -> 5.D, fixed): the lip at B's collapsed base, the
   tip clear of A, the firmware's slow final approach. HOME_PWM 11/255
   needs a bench check for the motor's deadband.
4. **Mechanics' model, corrected or noted:**
   - the joints' friction is relative (5.D);
   - the winding fit (5.D);
   - the tip-hit give is the frictionless figure, 43 % over the
     frictional give (5.3, conservative);
   - the no-back torque under a hit is a bound (5.3);
   - the home string pull is 28 % over its stated bound (5.D);
   - the friction margins above (5.5).
5. **Open from levels 4 and G**, acknowledged pending the owner:
   - the drum's fleet ripple at the collapsed fleet;
   - the blade-string route drift (0.7 - 0.8 mm against 0.6);
   - the tip knot (1.92 mm);
   - slack blade strings leaving their drum grooves (a particle
     close-up item: the route model cannot show a cord leaving its
     route).

**Open items for Involve and the design.**
- mk2's design check (`verify_design.py`) has not been run on the
  2.24 mm longer drum (deferred, 5.D). Its memory fixes are parked in
  out/r5d_designcheck_memory.patch, untested.
- B.3 (side load) and B.4 (firmware in the loop, a cut cable) are
  deferred.
- A slipping capstan anchor (friction under ~0.05) stops the tendon
  solver on non-convergence instead of showing the creep (5.4's
  verifier). Any anchor-slip study needs that fixed first.
- Retraction is 16.9 % shorter than mechanics predicts. The landing
  model is mechanics' to revise if the bench disagrees.
