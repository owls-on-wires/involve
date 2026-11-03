# Multiphysics — notes toward an expansion of Involve

Status: notes, not a plan. Nothing here is committed to. INVOLVE-GOAL.md
remains the authority for what Involve is; this file records what it could
become if it outlives its first design, why the existing tools did not
serve, and the cases such a simulator would have to cover. Written
2026-11-03 from a conversation about why no off-the-shelf simulator fit the
saber.

## 1. Why nothing off the shelf fit

A physics engine is a bundle of assumptions about what matters. The saber
violates the assumptions of every family at once.

**Game and robotics engines** (Bullet, PhysX, MuJoCo) are built for plausible
motion at interactive rates. Three choices follow, each correct for that goal
and fatal here. Contact is soft or has slop, because a little interpenetration
is invisible on screen and keeps the solver robust. Geometry is simplified to
convex hulls or primitives. Arithmetic is float32 and the iterative solvers
converge to about a millimetre. None of that survives a 0.02 mm fit on a
900 mm part, where the mechanism is the difference between two large numbers.

**Ropes.** A cable is a one-dimensional continuum that slides, wraps and
changes which body it touches. Most engines model one as a chain of rigid
links with ball joints, or as a spring chain. Neither carries friction
integrated along a curve, which is what the capstan equation is. The design
hinges on cords over lips and round collars at ratios of e^(μθ), so the cable
model must produce that as an emergent property.

**Scale disparity.** A cord of a few kN axial stiffness discretised into
15 µg particles has an axial wave speed of kilometres per second. An explicit
integrator must step below the time for a wave to cross one particle: well
under a microsecond at 0.3 mm. Gauss-Seidel constraint solvers propagate
information one particle per sweep, so a load at one end takes thousands of
sweeps to reach the other (rung 0.5 would have needed one substep per
particle under plain XPBD). Involve solves each cable as one banded implicit
system so tension reaches the whole cord in one pass.

The commercial tool that does all this is AGX Dynamics, built for cables on
winches. Chrono is credible but heavy and marginal at groove scale. The
decision was not that nothing could do it, but that the one that could was
closed and the others would each have needed their core assumptions
rewritten.

### What a general FEA code is, and why it was not the fallback

Finite element analysis discretises a continuum into elements, assembles
stiffness, mass and damping from the material law, and solves for
displacements. A general-purpose code (Abaqus, ANSYS Mechanical, LS-DYNA,
Nastran; open: CalculiX, Code_Aster) does this for any geometry and most
physics: solids, shells, beams, truss and cable elements, many material laws,
contact between any surfaces, implicit statics, implicit and explicit
dynamics, coupled thermal-structural.

It could simulate the saber in principle. It would be a long, unhappy run:

- Deformability nobody asked for. A tube meshed as solid elements has stiff
  elastic modes an explicit code must resolve and an implicit one must
  invert. The tube is rigid for every purpose here.
- Contact over long strokes. FEA contact was designed for parts that press
  and deform, not parts that slide hundreds of millimetres past each other.
  Implicit contact convergence is fragile under large sliding; explicit codes
  manage it at microsecond steps.
- Cables. FEA cable elements are fine in tension between two points. A cord
  that wraps a collar and migrates along it is a moving-contact problem the
  element formulation does not help with.
- Scale: millions of degrees of freedom, days of wall time, and a licence
  that costs more than the prototype.

### LS-DYNA, the closest analog in breadth

LS-DYNA is one code, one time loop, spanning rigid bodies, deformable solids,
shells, beams, cables, fluids (ALE, SPH, ICFD), thermal, electromagnetics and
discrete elements. In breadth it is the closest analog. In method it made
the opposite choice to Involve on both defining questions.

- Time integration: explicit central difference with a lumped mass matrix,
  matrix-free, no linear solve. The step is bounded by the wave crossing time
  of the smallest element (about 0.2 µs per mm of steel). Crash analysts
  accept this for 100 ms events and add artificial mass to small elements.
  A Spectra cord at 0.3 mm elements would need tens of nanoseconds; a 2 s
  stroke is tens of millions of steps.
- Contact: penalty springs. Penetration is a tuned small number, not zero;
  friction is proportional to the penalty normal force. At a 0.02 mm fit the
  penetration and the clearance are the same order, so the mechanism's
  geometry is partly a solver artefact. Projection puts the particle on the
  surface and reads the force out, the right way round for sub-fit
  clearances.
- Precision: single by default. Determinism: a consistency mode, because the
  default parallel reductions are order-dependent.
- Multiphysics: partitioned. Each physics was added by a different group and
  coupled in a staggered loop, made to work by decades of effort per
  interface.

One LS-DYNA feature is the industrial cousin of the cord-over-lip problem:
seatbelt elements with sliprings, a point the belt passes through at a
friction coefficient, feeding from one side to the other at a tension ratio.
That is a prescribed capstan, Involve's tier-1 pin with a ratio report.
Guided-cable contact does the same for cables through fixed guides.

### What is actually closest

- **By purpose: multibody dynamics codes** (Adams, Simpack, RecurDyn). The
  engineering discipline for mechanisms: rigid bodies, joints and force
  elements, implicit DAE integration with Lagrange multipliers. RecurDyn and
  Simpack have belt, chain and rope toolkits. Weak at what Involve had to
  build: contact from arbitrary meshes and cables that change what they
  touch.
- **By architecture: Project Chrono.** Rigid bodies, finite elements and
  granular matter in one state; contact and joints as constraints solved by
  complementarity, the Lagrange-multiplier cousin of XPBD.
- **By problem: AGX Dynamics.** Built for cables on winches with frictional
  contact. Closed and commercial; rejected in the design record.
- **By monolithic coupling: COMSOL.** One Newton solve over all continuum
  physics; no mechanisms to speak of.

Involve, classified honestly, is a multibody dynamics code with a continuum
cable model and exact-mesh contact, solved by projection. LS-DYNA is a
continuum code that can hold rigid bodies. Both are broad; they start from
opposite ends of the same spectrum.

## 2. Why simulators are specialised, and what makes multiphysics hard

Every simulator is a discretisation of a particular set of equations under a
particular regime, and the regime leaks into every design choice.

| Domain | Equations | The hard part | Natural numerics |
|---|---|---|---|
| Rigid body dynamics | DAE with unilateral constraints | non-smoothness: contact and friction switch on and off | complementarity, projection, event handling |
| Structural FEA | smooth elliptic / hyperbolic PDE, Lagrangian mesh | stiffness, mesh quality | large sparse direct / Krylov solves, implicit |
| Fluids | Navier-Stokes, usually Eulerian | advection, incompressibility, conservation | pressure projection, flux limiters, grids or SPH |
| Thermal | parabolic diffusion | long time scales | implicit, huge steps |
| Magnetostatics | elliptic, often unbounded domain | open boundaries, nonlinear materials | FEM/BEM, lookup tables of force vs pose |

The state variables differ, the integrators differ, the linear algebra
differs, and the notion of accuracy differs: a rigid-body engine's accuracy is
stick-slip thresholds and no tunnelling; an FEA code's is stress to a percent.

Coupling two of these multiplies the difficulties:

- **Time scales rarely match.** The fast physics dictates the step for
  everything unless subcycled.
- **Partitioned coupling can be unstable** even when both halves are stable
  alone (the added-mass instability in fluid-structure interaction is the
  classic case). Monolithic coupling is stable but means writing one solver
  rather than linking two.
- **Discretisations do not align.** Interface data must be interpolated and
  conservation is lost in the transfer.
- **Non-smoothness and stiffness are separate problems** with separate
  remedies, and most couplings bring both.
- **No analytic answer exists for the coupled problem**, so only the halves
  can be validated against theory. Coupled validation is against experiment
  or against nothing.
- **The communities do not overlap.** Each physics module is built by people
  who think in that module's terms.

Involve's own case is mild multiphysics in this sense: cables and rigid
bodies are different discretisations with a six-order mass ratio across their
coupling, and the design record shows most of the solver work so far was at
that interface.

## 3. How an engineer should think about choosing or building a solver

Five questions, in order:

1. **What must the answer be right about, and to what tolerance?** Plausible
   motion, a force to 20 %, or a clearance to 10 µm. This decides more than
   anything else.
2. **What are the fastest time scale and the smallest length scale, and do
   you care about them?** A fast mode you must resolve forces explicit steps
   at that rate. One you must merely not blow up on wants an implicit method
   that damps it. Stiff cords and sub-fit clearances both push toward
   implicit and projection methods.
3. **Is the problem smooth or non-smooth?** Contact, friction, latches and
   impacts are non-smooth. Smooth solvers extended with penalty springs become
   stiff and slow. Non-smooth methods handle switching by construction but
   give up energy conservation and velocity-dependent effects.
4. **What is emergent and what is prescribed?** Every model has inputs that
   stand in for physics it does not do. Write the list down (the tier table
   in INVOLVE-GOAL.md). The things you most want to verify must be emergent,
   or the simulation is a calculator for your own assumptions.
5. **What known-answer cases bracket the regime?** A solver is trusted only on
   problems adjacent to ones it has demonstrably solved. The test ladder is
   that discipline.

Solver families then sort along three axes: time integration (explicit,
implicit, position-based); constraint handling (penalty, Lagrange multipliers
via complementarity, projection with compliance); spatial representation
(rigid, particle, mesh, grid). A tool is a point in that space; the question
is whether its point lies in your regime.

## 4. Architecture of a classical multiphysics mechanism solver

The temptation is one solver per physics, bolted together. That is
co-simulation, where the instabilities and interface errors live. The
principle instead: **one state, one time loop, many local solvers, one
coupling mechanism.**

### One state

Every body type contributes generalised coordinates and velocities to a
single global vector: six per rigid body, three per particle for cloth and
chains, velocity and pressure per fluid cell or particle, a temperature per
node, a magnetisation per element. Each body type provides three interfaces
to the rest of the system, and only these:

- the position and velocity of any material point;
- its **inverse mass operator**: how a unit impulse at a point, along a
  direction, moves it (Involve's `generalized_inv_mass`, which a slide joint,
  a hinge and a free body already expose uniformly);
- a **signed-distance and closest-point query** against its surface.

### One coupling mechanism

Everything that connects bodies is a force or a constraint, and constraints
carry a compliance and an accumulated multiplier (XPBD). Contact is a
unilateral constraint on signed distance. A joint is an equality constraint.
A cord's attachment is a constraint between a particle and a material point.
Fluid incompressibility is a constraint on divergence. Thermal expansion is a
change of rest geometry. A magnetic pull is a force.

Because contact reduces to *sample points against a signed-distance field*,
cloth on a rigid body, a chain in a hole, a rigid body resting on cloth and a
fluid particle against a wall share one code path. The pairwise matrix of
body types is never filled in by hand.

### Many local solvers under one time step

The mechanical state advances by one implicit scheme (theta-method or
implicit Euler), written as a nonlinear equation for the end-of-step
velocities and solved by block iteration:

- **Within a body type, direct and exact.** This is what handles stiffness:
  banded along a chain; block-diagonal for rigid bodies; sparse direct or
  preconditioned CG for cloth and deformable solids; a pressure projection
  for fluid.
- **Between bodies, iterative projection** of the constraints, Jacobi or
  coloured Gauss-Seidel so it stays deterministic, with compliance and
  warm-started multipliers so stiff couplings converge. Stick-slip is decided
  inside the iteration (rung 1.2).
- **A fixed number of passes**, each a Newton-like relinearisation at the
  iterate (rung 1.4), so the work per substep is constant and there is no
  host synchronisation.

This is a nonlinear block Gauss-Seidel over physics domains wrapped in Newton
passes, which is what Involve's `substep` has already grown into for cables
and bodies. A monolithic Newton with this structure as its block
preconditioner is the next step up when the iteration converges too slowly.

### Subcycling for mismatched time scales

- **Thermal** steps at seconds, the mechanism at 0.1 ms. Frictional heat is
  accumulated from the mechanical substeps; expansion changes the rest
  geometry at the thermal step. One-way at the fast scale, two-way at the
  slow scale; stable because the feedback is slow.
- **Magnetostatics** is quasi-static: the field depends on geometry only.
  Solve once per mechanical step, or interpolate a precomputed table of force
  and torque over the relevant poses, and apply as forces.
- **Fluids** in a mechanism are almost always lubrication, damping or drag,
  which belong as reduced models (dashpots, Reynolds films, drag laws). Full
  CFD enters only when the fluid *is* the mechanism, and then it is the slow,
  expensive partner that sets the master step.
- **Gravity** is a uniform field on a bench and an n-body force otherwise;
  trivial either way. Non-inertial frames (a swung handle) enter as body
  forces.
- **Electrical** (motor circuit, driver, battery) is a small stiff ODE;
  implicit, stepped with the mechanics, trivially cheap.

Guiding rule: model each physics at the level the question needs. A motor is
electromagnetics, but for a mechanism it is a torque-speed line until a
question demands cogging torque. The value of one state and one coupling
mechanism is that a reduced model can be swapped for a resolved one in a
single place.

### Disciplines that keep interactions sane

1. **Units, precision, scale.** Float64 positions, SI, every tolerance a
   fraction of scene extent. Mixed-scale problems die from precision before
   physics.
2. **The prescribed-vs-emergent table**, kept per physics and per coupling.
3. **A ladder per physics and per coupling.** Each domain has analytic cases;
   each pairwise coupling needs at least one.
4. **Determinism**: same scene, same hardware, same trajectory to the bit.
5. **Events are data.** Every monitor that can fire has a test that fires it;
   nothing is filtered before a human sees it.

### What the file boundary would need

The scene format would grow, versioned, by: body types beyond rigid (cloth
as a particle sheet with mesh connectivity; deformable solid as a tet mesh;
rod/chain as a cable with bending stiffness and torsion); material records
carrying thermal (conductivity, capacity, expansion, mu(T)), magnetic
(permeability, remanence) and electrical (resistivity) properties alongside
friction pairs; field sources (coils, magnets, heat sources, ambient
temperature, fluid regions with viscosity and density); and circuit elements
(motor windings, driver, battery) with the controller stepped in lockstep as
tier 3 already allows. The trajectory grows by per-node temperature, per-body
heat flow, field forces and circuit state. Rendering stays outside.

## 5. Cases a mechanism-focused classical multiphysics simulator should cover

Each case is a small scene with a known answer where one exists, in the
style of the test ladder; the saber motivates many of them but none is
phrased in the design's terms. Grouped by physics, then couplings, then
failures. ★ marks cases with a closed-form or textbook answer.

### 5.1 Mechanical: bodies, joints, contact

- Telescoping sections on slide joints and as free bodies with lands, lips
  and collars; play, tilt and jam versus clearance ★ (tilt = 2c / ledge
  spacing).
- Four-bar and slider-crank linkages: transmission angle, dead points, output
  motion versus the kinematic solution ★.
- Cam and follower: follower lift versus cam profile; lift-off speed at which
  the follower leaves the cam ★.
- Gear pairs with backlash and tooth contact from the actual tooth meshes;
  transmission error; rattle under reversing load.
- Ratchet and pawl, detents, over-centre toggles: holding torque, release
  force, the snap ★ (energy and spring rate).
- Lead screw and nut with friction: efficiency and back-driving threshold
  versus helix angle and μ ★.
- Ball and plain bearings as bodies in contact: running friction torque,
  radial play.
- Coil springs as helical bodies, not rate constants: rate, buckling, coil
  bind ★ (Wahl / spring formulae).
- Flexures and compliant mechanisms (deformable beams): stiffness and
  stroke ★ (beam theory), fatigue load reporting.
- Snap fits: insertion and retention force from the deflected beam and the
  friction angle ★.
- Latches with a sprung pawl engaging a moving part at speed: catch or
  bounce; impact as a load, not as a wave.
- Tolerance stack: the same mechanism at min, nominal and max material
  conditions; which combination jams.

### 5.2 Cables, cords, belts, chains

- Capstan over cylinders and sharp edges ★ e^(μθ); through holes; over lips
  at speed (Involve's level 1).
- Pulleys and tackles: mechanical advantage and the e^(μπ) per sheave ★.
- Drum winding: single-layer grooved, multi-layer with cross-over, payout
  per turn ★, climb and off-groove events.
- Bowden cable: inner through a curved outer, efficiency versus total bend ★
  (capstan along the path), backlash from the outer's compression.
- Belt drives, flat and V: slip onset at e^(μθ) ★, creep, tension ratio on a
  driving pulley.
- Roller chain on sprockets: polygonal action, chordal speed variation ★,
  slack-side whip.
- Knots and beads against holes: hold or pull-through; a knot's own friction
  (a bight round a post).
- Cloth and sheaths: a fabric sleeve over a sliding tube, friction and
  bunching; a diaphragm seal's stiffness.
- Cord bending stiffness and torsion: a twisted cord's tendency to hockle
  when slack; the minimum bend radius before a braid stands off a sheave.
- Cord elasticity and creep: EA versus load, permanent set after a hold
  (an input, but it must flow through).

### 5.3 Drives and electrical (classical circuit level)

- DC motor: torque-speed line ★, stall, back-EMF, current versus load ★,
  armature inductance and the current rise time.
- PWM driver with a current limit and a battery with internal resistance:
  voltage sag under load ★, the limit cycle a current limiter makes against
  a stiff load.
- Encoder and Hall sensing: counts from the simulated angle, quantisation,
  what a controller sees.
- A controller in the loop (tier 3): homing windows, timeouts, fault
  detection on a cut cable.
- Solenoid plunger: force versus stroke from a lookup or a reluctance model
  ★ (simple geometry), pull-in and drop-out, inductive lag.
- Brushless motor cogging and torque ripple, as a periodic torque table,
  when a question needs it.

### 5.4 Thermal

- Frictional heating at a sliding fit: heat input μ N v ★, temperature rise
  of a thin lip over a stroke, cooling between cycles.
- Thermal expansion closing a clearance: dissimilar materials (a resin collar
  on an aluminium tube) across a 40 K swing ★; the temperature at which a
  fit jams.
- Motor winding heating and derating: resistance rising with temperature ★,
  torque falling at fixed voltage, thermal time constant.
- Heat soak of an enclosed bay: lumped capacity and conductance network ★;
  the steady state and the time to reach it.
- Shrink and press fits: interference pressure versus temperature ★ (Lamé).
- Bimetal strip deflection ★ as a thermal actuator.
- Grease and lubricant viscosity versus temperature, as an input to the
  friction and damping models.
- Thermal fuse or PTC behaviour as a circuit element with a temperature.

### 5.5 Magnetics

- Permanent-magnet latch or detent: holding force versus gap ★ (simple
  geometries), release force, pole-to-pole versus pole-to-plate.
- Magnetic coupling through a non-magnetic wall: transmitted torque and the
  slip angle at which it lets go ★ (dipole model).
- Reed switch actuation: field at the switch versus magnet pose, hysteresis
  in the switching points.
- Eddy-current damping: a conductor moving through a field, drag ∝ velocity
  ★ at low speed.
- Magnetic no-back or brake: holding torque from a magnet-and-plate
  arrangement.
- Ferrous debris attracted into a sliding fit (a jam mechanism worth being
  able to ask about).

### 5.6 Fluids, as reduced models first

- Air dashpot: a piston in a cylinder with a leak, damping force versus
  speed ★; a pneumatic spring's rate ★ (adiabatic).
- Squeeze film in a close fit: the time for two flat parts to close under a
  load ★ (Reynolds).
- Hydrodynamic journal bearing: friction and lift versus speed ★ (Petroff,
  Sommerfeld).
- Hydraulic cylinder with a valve: force, speed, the pressure spike on
  sudden stop (as a load).
- Viscous drag on a fast part in air ★ (quadratic drag), negligible or not.
- Sloshing in a partly filled handle or reservoir as a moving mass (lumped
  pendulum model ★), and only then as resolved fluid if it matters.

### 5.7 Gravity, orientation, frames

- Any mechanism in every orientation: up, down, horizontal, and the worst
  intermediate angle.
- A mechanism swung: centrifugal and tangential body forces from a
  prescribed handle motion ★; what slides that should not.
- Zero-g and reduced-g: a cable-driven mechanism that relies on gravity to
  take up slack fails there; the simulator should show it.
- Orbital or n-body gravity: trivial to include, rarely needed, kept for
  completeness of "classical".

### 5.8 Coupled cases (the reason to have one solver)

- **Friction → heat → friction.** A sliding lip heats, its material's μ(T)
  rises or falls, the drive current follows. Needs mechanics ↔ thermal
  two-way at the slow scale.
- **Current → heat → torque.** Motor warms over three cycles, resistance
  rises, available torque at the driver's current limit falls, the stroke
  slows or stalls.
- **Temperature → clearance → jam.** The expansion case run as a stroke:
  at what temperature does the cascade stop.
- **Magnet latch versus temperature.** Remanence falls with temperature;
  the latch that holds at 20 °C releases at 60 °C.
- **Damping fluid versus temperature.** A dashpot's rate at −10 °C versus
  40 °C changes a timing window.
- **Electrical ↔ mechanical ↔ controller.** The firmware homing sequence
  against a motor that has sagged the battery, with a cable one tolerance
  short.
- **Cable stretch ↔ contact.** A stiff cord against a soft resin lip: the
  lip's local deformation (deformable body) changes the wrap radius and the
  capstan ratio.

### 5.9 Failures and events (negative tests, every monitor made to fire)

- Cable overload, slack, off-groove, climb, knot pull-through, cut mid-stroke.
- Body jam, body tilt, stroke short or over, penetration (solver event).
- Motor stall, over-current, over-temperature; driver limit reached.
- Fit jammed by thermal expansion; latch released by heat; magnet released
  by gap.
- Progressive cable fray: EA and break load falling with cycles as an input
  schedule; when the margin monitor fires.
- Path invalid at t = 0 for any body type (a cord through a wall, a cloth
  sheet threaded through itself).

## 6. What such a simulator would not do

- Deformable solids beyond what a mechanism needs: no plasticity, fracture
  or fatigue computation. It reports loads; margins are judged elsewhere.
- High-frequency dynamics: impacts as loads, not wave propagation; no
  acoustics or vibration analysis.
- Resolved CFD as a default. Reduced fluid models first; a grid or SPH
  fluid only where the fluid is the mechanism, and then as the slow partner.
- Electromagnetics beyond quasi-statics: no radiation, no wave equation, no
  transient skin effect. Circuit-level electrical only.
- Material discovery. Friction, μ(T), remanence, viscosity, EA and their
  temperature dependence are inputs.
- Relativistic or quantum anything. "Classical" is the whole scope.

## 7. If it were built: order of expansion

1. Finish Involve's ladder (levels 2 to 5) as defined. Nothing below is
   worth starting before the cable-and-rigid core is proven on a design.
2. Electrical: motor circuit, driver, battery, controller in the loop. Tiny,
   high value, exercises the subcycling and the lockstep interface.
3. Thermal as a lumped network on bodies with μ(T) and expansion. The first
   true second physics; tests the slow-scale two-way coupling.
4. Deformable bodies, starting with beams (flexures, springs as helices) and
   a soft contact surface (a resin lip), using the same point-vs-SDF contact.
5. Magnetics as pose-dependent force tables, then a dipole model, then
   FEM/BEM only if a case demands it.
6. Cloth and sheaths as particle sheets, reusing the cable solver's structure
   with a 2-D stencil.
7. Reduced fluid models as force elements. Resolved fluid last, if ever.

At each step: the scene and trajectory formats are versioned, the
prescribed-vs-emergent table gains a column, and no step is taken until a
known-answer case for the new physics and for its coupling to the old ones
passes.
