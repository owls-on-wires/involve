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

## 5. Boundaries: the names, port-based modelling, and the tests

Everything in section 4 rests on cutting a mechanism into pieces that are
simulated separately and joined. The idea has a name in every field, and
whether a cut is legitimate has definite tests.

### The names

- **Reduced-order model (ROM).** The component's full equations projected
  onto a few variables. A railgun's inductance gradient is Maxwell's
  equations reduced to one function of position. The structural version is
  **substructuring** or **component mode synthesis** (Craig-Bampton): a part's
  finite element model reduced to its interface degrees of freedom plus a few
  internal modes, then assembled.
- **Surrogate, metamodel, response surface.** A fitted function of the
  inputs (table, polynomial, neural network) standing in for the component,
  without deriving it from the equations. A force table is a surrogate.
- **Lumped-parameter, 0-D / 1-D model.** A handful of ODEs with no spatial
  extent: the motor as resistance, inductance and torque constant; a dashpot
  as a rate. mk2's `mechanics.py` is a 1-D model of its whole mechanism,
  which is why Involve exists to check it.
- **Behavioural model.** The electronics term: a SPICE or IBIS model that
  describes a chip's terminals without its transistors.
- **Co-simulation.** The component stays a running program with physics
  state of its own; two solvers exchange values at a fixed rate. The
  **Functional Mock-up Interface (FMI)** packages such a component for
  Simulink, Modelica tools and others. Named here for completeness; not
  used (see "Two levels, one solve" below). The tier-3 controller stepped
  in lockstep is not co-simulation in this sense: it carries no physics,
  only the firmware's state, and its inputs and outputs are a sensor reading
  and a duty cycle.
- **Submodelling, global-local analysis.** The reverse direction: run the
  coarse system, then drive a detailed model of one region from its boundary
  values. The tier-2 capstan sub-scene at 0.05 mm is this.
- **System simulation versus component simulation.** The commercial split:
  3-D CFD and FEA for components; Amesim, Simulink, Modelica for the system
  they plug into.

### Port-based modelling and bond graphs

The unifying view is **port-based modelling**. Every component is a box with
ports; each port carries a conjugate pair whose product is power:

| Domain | Effort | Flow |
|---|---|---|
| translation | force | velocity |
| rotation | torque | angular velocity |
| electrical | voltage | current |
| hydraulic / pneumatic | pressure | volume flow |
| thermal | temperature | entropy flow (or heat flow, pseudo-bond) |
| magnetic | magnetomotive force | flux rate |

**Bond graphs** (Paynter, 1961) are the notation: components as elements
(inertia I, compliance C, resistance R, sources Se / Sf, transformers TF,
gyrators GY), connected at 0-junctions (common effort, flows sum) and
1-junctions (common flow, efforts sum). A motor is a gyrator between the
electrical and rotational domains; a lead screw is a transformer; a capstan
is a modulated resistance. Because every bond carries power, interconnecting
components cannot create or destroy energy: the graph is consistent by
construction. **Port-Hamiltonian systems** are the modern formalisation of
the same idea, with the same guarantee, in the language of state-space
models; Modelica's acausal connectors are its engineering implementation,
with a compiler that sorts the equations, finds algebraic loops and reduces
the DAE index.

If the exchange between a component and the rest of a mechanism can be
written as a few such pairs, the component can be cut out and modelled
separately. If it cannot, it cannot.

### The tests for a boundary

A boundary that fails any of these will leak.

1. **Separation of time scales.** The component's internal dynamics settle
   much faster than the system moves, so its behaviour depends on its present
   inputs and not on their history. A magnetic field round an armature at
   bench speed: yes. The velocity skin effect at 2 km/s: no, the current
   distribution has memory. The motor's electrical time constant is
   milliseconds against a 2 s stroke, so the torque-speed line holds, until a
   current limiter oscillates at the mechanism's own rate.
2. **A low-dimensional interface.** Count the port variables. A pin with a
   tension ratio has two. A cord that can leave its groove and land on the
   next turn has no fixed set: what crosses the boundary depends on topology
   the box cannot know. This is why drum winding is emergent and the capstan
   wrap is prescribed.
3. **The inside does not depend on the outside's details.** The outputs
   depend on what crosses the ports, not on what the surroundings look like.
   A capstan's ratio depends on mu and wrap angle only: a good boundary. A
   collar's friction depends on where on the land it touches, which depends
   on the tilt the rest of the stack imposes: a bad one.
4. **Memory, if any, is captured by named state variables.** A thermal mass
   inside the box is fine if the box carries a temperature; hysteresis in a
   latch is fine if it carries a magnetisation. Memory nobody named is where
   surrogates fail silently.
5. **No stiff algebraic loop across the boundary.** If both sides respond
   instantaneously and strongly to each other, exchanging values once per
   step is unstable (the added-mass instability in fluid-structure
   interaction). A stiff coupling is solved monolithically or given a
   compliance. Cables on rigid bodies are such a loop, which is why Involve
   puts both in one solve.
6. **Both sides can be validated separately.** The component has a known
   answer of its own, and the port variables are measurable on the real
   device. Two parallel rails have a textbook inductance gradient; tension
   across a pin can be read with a load cell. A boundary whose port variables
   nobody can observe cannot be trusted.
7. **The question is not inside the box.** Decisive and often forgotten. To
   ask whether the cord jumps off the lip, the lip cannot be a table. To ask
   the muzzle velocity, the field can be. The same component is a valid box
   for one question and an invalid one for the next.

The tier table in INVOLVE-GOAL.md is a record of these decisions: each row
names a component, which side of the boundary it sits on, and the condition
under which it moves. The rule that every change of boundary is written down
with its reason keeps the boundaries honest as the questions change.

### A proposed strategy: a port graph as an input file

Proposal (2026-11-03): a future Involve accepts, alongside the scene, a
bond graph of the mechanism; from the graph it chooses a specialised solver
per component, runs them, and combines the results into larger coupled
simulations where needed.

Assessment: right as the organising idea for everything *around* the 3-D
core, wrong as the top-level description of the core itself, and dangerous
unless the graph is treated as a hypothesis rather than a decomposition.

What is right about it:

- It makes the boundary decisions explicit, machine-readable and generated
  from the design's single source, like the scene. The tier table becomes a
  file instead of prose.
- Ports are a contract. The solver can check power balance across every
  bond at run time, flag extrapolation beyond a table's range, and report
  the port variables as a trajectory, which are exactly the quantities a
  load cell or an ammeter can confirm on the bench.
- Choosing a solver per component type is what Modelica does, and it works:
  circuit elements get a stiff ODE integrator, a thermal network gets a
  large-step implicit solve, a table gets interpolation, a controller is
  stepped in lockstep.
- It separates the reduced forms cleanly: a response map when the component
  passes tests 1 and 2, a reduced dynamic model when it has memory the map
  cannot hold (the forms are set out below), and no reduction at all, the
  component resolved in the scene, when neither holds.

What is wrong, or incomplete:

- **Bond graphs are lumped.** They describe energy exchange between
  components with fixed, scalar ports. The things Involve exists for, a
  cascade that emerges, a cord that migrates along a collar, a knot that
  does or does not pass a hole, a tube that tilts and touches somewhere new,
  are precisely the things with no fixed port set (test 2). The 3-D scene
  cannot be a node in the graph; it must stay one monolithic solve, and the
  graph attaches to it at ports on bodies: a force at a point, a torque on a
  joint, a heat flow into a body, a body's temperature out.
- **Who draws the boundary.** A graph given as input means a human decided
  where the cuts go, and the simulator then confirms the decomposition it
  was handed: the "calculator for your own assumptions" failure. The
  simulator can check tests 1 (measure the component's settling time
  against the system's), 5 (detect stiff loops from the graph's structure)
  and 6 (power balance at ports), but it cannot check 3 or 7. So the graph
  must be a *hypothesis*: for every reduced component there is a resolved
  form, and a rung in the ladder runs both and compares. A boundary is kept
  only while that comparison holds, and the tier table records the move
  either way.
- **Combining is merging.** Where the graph has a stiff loop (motor
  inductance against drum inertia; a cable on a light body), the components
  cannot be coupled by trading values between two solvers and must sit in
  one solve. Involve's answer is to make that the only case: a reduced
  component is either a closed-form element inside the one solve, or it is
  resolved in the scene. Two 3-D simulators exchanging values at a port is
  not a thing it does.

### Two levels, one solve

The architecture this leads to (decided 2026-11-03):

- **Level A, the 3-D scene.** Involve as it is: rigid bodies, cables, cloth,
  deformable parts and exact contact in one state and one solve. Everything
  whose ports cannot be fixed in advance lives here.
- **Level B, the port graph.** Reduced components (circuit, thermal network,
  force tables and reduced dynamic models, controller, reduced fluids,
  magnetics tables) as a port-Hamiltonian or Modelica-style connector graph,
  with ports into level A on named bodies and joints.

**No co-simulation.** Level B is not a second simulator that trades values
with level A. Every level-B element is a closed-form law, a table with
derivatives, or a small set of ODEs in named state variables, and all of it
is assembled into the one implicit solve of section 4 with the scene: the
element's port force enters the right-hand side and its derivative with
respect to the port variables enters the matrix, exactly as a cable's
stiffness does. Slow physics (thermal) is subcycled inside that solve, not
run beside it. Where a component is too rich for a closed form and too
coupled for a table, it is not co-simulated at a port: it is put in the
scene, and the scene gets bigger. The instabilities of partitioned coupling
(test 5) are thereby avoided by construction rather than managed.

Both files generated, never typed. The scene says what is in the world; the
graph says what has been reduced, to what, and on what evidence. Every edge
of the graph into level A is a row in the prescribed-vs-emergent table, and
every such row has a rung that tests the cut.

### A 3-D run as a level-B element

The two levels close on themselves: a level-B element may be *made* from a
level-A run. A component is simulated resolved, alone, in its own scene; the
result is reduced; the reduction is attached to a larger scene. The engine
simulated apart from the transmission, then driven into the transmission as
a map, is the familiar case. The reason to do it is cost: a capstan wrap at
0.05 mm or a combustion cycle at microsecond steps cannot live inside a 2 s
stroke, and a reduction is how its answer can.

"The output of a simulation" can be three different things. In order of
cost and generality:

1. **A recording.** Torque against time, played back. Valid only if the
   larger system cannot affect the component, which it almost always can:
   the transmission's load changes the engine's speed and so its torque.
   Involve uses recordings only where that one-way condition holds by
   definition: motion tables and prescribed drive angles, restricted to
   calibration inputs.
2. **A response map.** The component swept over its port variables, settled
   at each point, the conjugate variable recorded: torque as a function of
   speed and throttle. Valid when the component is quasi-static at the
   system's time scale (test 1) and the port is low-dimensional (test 2).
   The tier-2 capstan sub-scene producing a ratio is this form. Tabulate the
   energy or co-energy where one exists and differentiate, so the force is
   conservative and the solve gets a consistent derivative.
3. **A reduced dynamic model.** When the component has memory (a flexible
   shaft's torsional modes, a thermal mass, a clutch's slip history), a map
   is not enough and the 3-D runs are used to identify a small state-space
   model: by step and frequency responses, or by a Craig-Bampton projection
   of the component's modes onto its interface. Valid when the memory is
   real and low-order (test 4). Enters the one solve as ODEs in its named
   states.

A fourth form, two 3-D scenes running at once and exchanging port values,
is co-simulation and is excluded: if a component is too coupled for forms
1 to 3, it goes into the scene.

**What the sub-scene declares.** A scene that will be reduced carries a
*port*: a body or a joint whose effort and flow are the exchanged pair
(torque and speed on a shaft; force and velocity at a pin; tension and
payout at a cord end). A sweep harness prescribes one variable of the pair
and measures the other. Which one is prescribed matters: swept at prescribed
speed the result is torque as a function of speed, an impedance form; at
prescribed torque, speed as a function of torque, an admittance form. The
larger scene needs the form whose input it can supply, and a component that
can stall or lock is representable in only one of them. The sweep records
its own validity with the result: the range sampled, the settling criterion
met at each point, every input it assumed (friction, temperature, EA). That
metadata travels with the table so the larger scene fires an extrapolation
event when it asks outside the range, and so the comparison rung knows what
conditions it is checking.

**Where the cut fails for 3-D components.** The seven tests, two of which
bite especially hard here. A port that is a *contact* rather than a joint
(an engine on its mounts, a collar on its land) is a port only while the
contact persists in the same place; if the system can lift or tilt the
component, the port set changes and the table is meaningless. And a
component that exchanges anything other than through its port (a cord
passing into it, heat out of it) cannot be cut there. A drum-and-motor
sub-scene producing torque against angle sounds like an engine map, but the
cords leaving the drum *are* the system: the port would have to carry every
cord's tension and payout and the drum's winding state, which is not a
low-dimensional port, so the drum stays in the scene. A no-back mechanism is
the opposite case: its port is a shaft, its output a one-way torque law with
a little memory, and a resolved sub-scene of its sprag or pawl can produce a
form-3 model for the full scene.

**In Involve.** A scene gains an optional port declaration; a sweep harness
runs a ported scene over a grid of port states and writes a map or an
identified model with its metadata; a larger scene loads that as a level-B
element on a named body or joint. The ladder rule applies unchanged: for
every component reduced this way there is a rung that runs a small case both
ways, reduced and resolved, and the reduction stays in use only while they
agree.

## 6. Cases a mechanism-focused classical multiphysics simulator should cover

Each case is a small scene with a known answer where one exists, in the
style of the test ladder; the saber motivates many of them but none is
phrased in the design's terms. Grouped by physics, then couplings, then
failures. ★ marks cases with a closed-form or textbook answer.

### 6.1 Mechanical: bodies, joints, contact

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

### 6.2 Cables, cords, belts, chains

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

### 6.3 Drives and electrical (classical circuit level)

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

### 6.4 Thermal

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

### 6.5 Magnetics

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

### 6.6 Fluids, as reduced models first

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

### 6.7 Gravity, orientation, frames

- Any mechanism in every orientation: up, down, horizontal, and the worst
  intermediate angle.
- A mechanism swung: centrifugal and tangential body forces from a
  prescribed handle motion ★; what slides that should not.
- Zero-g and reduced-g: a cable-driven mechanism that relies on gravity to
  take up slack fails there; the simulator should show it.
- Orbital or n-body gravity: trivial to include, rarely needed, kept for
  completeness of "classical".

### 6.8 Coupled cases (the reason to have one solver)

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

### 6.9 Failures and events (negative tests, every monitor made to fire)

- Cable overload, slack, off-groove, climb, knot pull-through, cut mid-stroke.
- Body jam, body tilt, stroke short or over, penetration (solver event).
- Motor stall, over-current, over-temperature; driver limit reached.
- Fit jammed by thermal expansion; latch released by heat; magnet released
  by gap.
- Progressive cable fray: EA and break load falling with cycles as an input
  schedule; when the margin monitor fires.
- Path invalid at t = 0 for any body type (a cord through a wall, a cloth
  sheet threaded through itself).

## 7. What such a simulator would not do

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

## 8. If it were built: order of expansion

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
