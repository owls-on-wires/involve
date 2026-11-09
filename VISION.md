# Involve — A Physics Simulator for Makers

*Verification for mechanisms designed by agents, and the people working with
them.*

## The idea

An agent can design a mechanism, but it can't hold a prototype. A human
maker learns from a failed print. An agent learns only from what a
simulator tells it. Involve exists to close that loop:

```
  agent designs parts and mechanism
          │
          ▼
  agent writes a scene  ──►  involve check   (is the scene valid? what will it cost?)
          │
          ▼
  involve run  ──►  verdict: each design claim passed or failed, with numbers,
          │          named events, margins, assumptions
          ▼
  agent reads the verdict, changes the design, runs again
          │
          ▼
  first print: confirm the assumptions the verdict named
```

Involve answers one question about a design: *does it do what it was
designed to do; if not, where does it fail; and how sure are we?*

This loop has already run once, end to end. `radiant-strike-mk2`, a
retracting lightsaber, was designed by agents. Its scene exporter was
written by an agent. Agents ran it through Involve's level 5, read the
results, and corrected the design four times before anything was printed:
- the winding fit;
- the load model;
- a groove for the spare turns;
- the homing approach.

The run also found that mk2's friction margin is far narrower than its
design record assumed. That's the proof of concept. This document is about
making it general.

## Who it is for

Makers designing 3D-printed and hobby-scale mechanisms whose behaviour
depends on how parts move against each other, and the agents designing for
them. For example:
- clocks and automata;
- gearboxes and drivetrains;
- latches, ratchets and escapements;
- deployables and telescoping structures;
- cord- and tendon-driven mechanisms;
- print-in-place and compliant mechanisms;
- small robots and camera rigs.

The bar to beat is not Adams or RecurDyn. It is *"we printed three
prototypes to find that out."*

## Principles

1. **Verdicts, not animations.**
   - **The question:** a run answers the design's claims.
   - **The output:** a trajectory is a by-product; the verdict is the product.
2. **Intent lives in the scene.**
   - **Claims:** the designer, agent or human, declares what the mechanism
     should do. For example, "the escape wheel advances one tooth per
     swing", "B travels twice C", "locks within 2 s", "no cord over half its
     strength".
   - **Results:** Involve returns pass or fail for each claim, with the
     measured number and its tolerance.
3. **Every capability is calibrated before it is trusted.**
   - **The ladder:** each physical model climbs a ladder of scenes with
     known answers, analytic where they exist.
   - **Public results:** the calibration report is published with the
     binary. It says what Involve is trusted for, to what accuracy, and what
     it is not trusted for.
4. **Converged by default.** A verdict that changes when the time step
   halves is not a verdict. Involve checks its own step convergence and
   reports "converged to ±x". It never leaves the user to discover that a
   check passed only because of the step size.
5. **Margins over single runs.**
   - **Uncertain inputs:** makers' inputs are uncertain, especially the
     friction of printed surfaces and the clearances a printer actually
     makes.
   - **Default output:** "passes, and stays passing over this range of the
     inputs you have not measured".
   - **What to measure:** the parameter the margin is most sensitive to,
     which is the one to measure on the first print.
6. **Separate the design's failure from the model's.**
   - **Three kinds of result:** every finding says whether the design
     fails, the model can't tell, or an assumption is violated.
   - **When the model can't tell:** the answer is a higher-fidelity run,
     not a design change.
7. **Errors point at what to change.**
   - **What a refusal names:** every event and every refusal names the
     part, the feature, the time and the place.
   - **Fixes:** it suggests a change where one is computable.
8. **The cost is known before the run.**
   - **Estimates:** `involve check` estimates the run time.
   - **Budgets:** `involve run` respects a time budget.
   - **Caching:** results are cached on content, so a small change reruns
     in seconds.
   - **The rule:** no run should surprise anyone with eight hours.
9. **Deterministic.** The same scene on the same version gives the same
   result.
10. **Design-blind.** Involve knows nothing about any design. A design
    exports a scene, and Involve runs scenes.

## What it models

### Today

- **Rigid parts** from the CAD's meshes, with real mass properties.
- **Cords** at two levels of fidelity:
  - routes with capstan friction, helical drums and unilateral segments, at
    minutes a cycle (tendon mode);
  - particle chains in contact with every mesh, for close-up questions
    (particle mode).
- **Joints:** slides and hinges, with stops found from the faces that meet.
- **Drives:** prescribed motion, or a motor with its torque–speed line,
  current limit and no-back.
- **Loads:** gravity in any direction, pushes, and route and load monitors.

### Next: what makers' mechanisms need

| Capability | Mechanisms it unlocks | What it takes |
|---|---|---|
| **Body–body contact with friction and clearance** | Everything below; play, binding, jams | Signed-distance or hydroelastic contact on the meshes, continuous collision detection, implicit and stable at printed-part stiffness |
| **Gears** | Clocks, gearboxes, drivetrains | Tooth contact with backlash and printed-tooth error, plus an ideal-gear element for when teeth don't matter |
| **Short impacts** | Escapements, ratchets, latches, detents | Short contacts with restitution, resolved correctly enough to keep time: impact as an event, not as stress waves |
| **Springs and stored energy** | Mainsprings, torsion and compression springs, rubber bands | Spring elements with their real curves; a mainspring's torque against its turns |
| **Elastic members** | Flexures, living hinges, print-in-place joints, snap fits, leaf springs | Geometrically exact beams and thin shells, not general finite elements |
| **Belts and chains** | Timing belts, chain drives | Cords with teeth, built on tendon mode |
| **Cams and followers** | Automata, sequencers | Contact on swept profiles; follower lift-off as an event |
| **Printed-part realism** | Every printed design | A friction table for PLA, PETG and nylon; clearance and tolerance sweeps; layer anisotropy stated as an assumption |
| **Controller in the loop** | Anything with a motor and firmware | Real firmware compiled to WebAssembly, stepped in lockstep with simulated encoders, current and buttons |
| **Wear and life indicators** | Cord drives, sliding fits, latches | Sliding distance × load at every contact, cycle counts, a ranked "what wears first" list |

### Not in scope

Fluids, heat, electromagnetics beyond a motor's line, general deformable
solids, stress analysis, wave dynamics and real-time game physics. Each is
a crowded field, and each would dilute the purpose. Involve reports the
forces; strength is judged elsewhere.

## Built for agents

Agents will write most scenes and read most results, so the interface is
designed for them first and for people second.

- **A self-documenting scene format.** Every field has a JSON Schema
  entry with its units, frame and meaning. The format makes the subtle
  mistakes hard to make: frames, units and part orientations. Those were
  where mk2's real bugs were.
- **Three verbs**, exposed through a CLI, a local JSON API and an MCP
  server:
  - `check`: validate the scene, list problems with fixes, estimate the
    cost;
  - `estimate`: the cost at each fidelity;
  - `run`: run within a budget and return the verdict.
- **Machine-readable results first:**
  - `verdict.json` holds each claim's status, number, tolerance,
    convergence, sensitivity and assumptions;
  - events give part, feature, time and place;
  - a query API answers "tension of cord X at t", "gap between A and B over
    time" or "when did C stop";
  - rendered key frames and plots serve agents that can see;
  - a Markdown summary serves the person checking the agent's work.
- **Fidelity on request.** Start quick: tendon-level or ideal joints, in
  seconds. Escalate to contact-level or particle-level runs only when the
  verdict is "the model can't tell".
- **Documentation for an agent reading it cold.** For each element there
  is a worked example: the scene, the claims, the verdict, and what a wrong
  scene looks like and what Involve says about it.

## The honest risk

An agent will believe the simulator. A pass computed on unmeasured friction
is worse than no simulation, because it closes the question. So every
verdict carries its assumptions and its sensitivity to them. For example:
"passes at μ = 0.05; fails above 0.065; μ is an input you have not
measured; measure it on the first print by …". The bench stays in the
loop where it matters.

## Form

- **One binary.** It is a single Rust executable with no dependencies,
  with the web viewer embedded.
- **Hardware use.** The CPU solves the small implicit systems. The GPU,
  through `wgpu` on Vulkan, Metal or DX12, takes the large contact and
  particle work when present, and the binary falls back to CPU threads
  when it isn't.
- **In the browser.** A WebAssembly build of the quick fidelity runs a
  scene entirely in the browser.
- **The viewer.** It replays any run frame by frame:
  - parts can be hidden or made translucent;
  - cords are drawn at true diameter and coloured by tension;
  - a section plane shows the inside;
  - events are marked on the timeline.

  Live runs stream into it.
- **The contract for the port.** The scene format and the calibration
  ladder are the contract. The Rust solver is accepted when it passes
  every calibration and reproduces today's trajectories within tolerance.

## Reference designs

Each new class of mechanism gets a reference design: a real maker
project, carried through Involve end to end, with its findings recorded. It
proves the capability, and it shows agents and people what a good scene and
a good verdict look like.

1. **mk2, a retracting lightsaber (done).** Cords, drums, telescoping
   sections, a motor and a no-back. It found a narrow friction margin, a
   wrong load model, a winding offset and an impact-dependent home.
2. **A 3D-printed pendulum clock (next).** Gears, an escapement, a
   pendulum and a weight or spring drive. It tests body contact, gear
   teeth, repeated short impacts and long runs. The claims are clear: it
   keeps time, it keeps running, and it doesn't jam over the clearances a
   printer makes.
3. **A print-in-place compliant mechanism.** Flexures, snap fits and
   living hinges. It tests the elastic members and printed-part realism.
4. **A small geared, motor-driven robot joint.** Gears with backlash, a
   motor and firmware in the loop. It tests the controller interface.

## Roadmap

| Phase | Delivers | Done when |
|---|---|---|
| **R** | The Rust port: tendon mode, the scene format, the viewer and the CLI, in one binary | Every T-level calibration passes; mk2's level 5 reproduces within tolerance |
| **C** | Body–body contact with friction and clearance; short impacts | A contact calibration ladder (blocks, wedges, pegs in holes, bouncing and settling, binding) passes |
| **M** | The mechanism library: gears, springs, cams, ratchets, belts | Each element is calibrated; the pendulum clock runs, keeps time and its verdict reads true |
| **A** | The agent interface: schema, claims in the scene, `verdict.json`, sensitivity, query API, MCP server | An agent with no prior context designs, checks and corrects a mechanism from the docs alone |
| **E** | Elastic members; printed-part realism | The compliant reference design passes |
| **L** | Controller in the loop; wear and life indicators | Firmware compiled to WebAssembly drives mk2's motor through a full cycle and faults correctly on a cut cord |

Phase A runs alongside the others: every capability ships with its schema,
its claims and its worked example, or it doesn't ship.

---

*Involve's working specification, test ladder and design record are in
`INVOLVE-GOAL.md`. This document is the direction; that one is the
contract.*
