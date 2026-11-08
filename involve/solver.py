"""The solver: implicit cables, XPBD-style rigid bodies, Coulomb contact.

Why cables are not plain XPBD (found on the test ladder, rung 0.2): XPBD
projects the axial constraint implicitly but leaves a cord's *transverse*
motion explicit, and a light cord under tension T carries transverse waves at
sqrt(T / mass-per-length) - about 850 m/s for Spectra at 35 N, which at 0.3 mm
spacing would need sub-microsecond substeps.  So every cable is integrated by
a theta-method (trapezoidal at theta = 0.5, implicit Euler at 1) linearised
once per substep, whose system matrix carries both the axial stiffness
EA/l and the geometric stiffness T/l.  That matrix is block-tridiagonal
(3x3 blocks) along the cable and is solved exactly, one cable per thread.
Contacts and pins enter that solve as constrained directions (a projector per
particle), so a particle on a surface stays on it implicitly; its reaction
force comes out of the solve and sets the Coulomb limit for stick/slip, which
is what makes the capstan effect emerge.

Damping in the cable solve (rung 1.1): stiffness-proportional, beta, on the
axial stiffness against the rate of stretch, and on the geometric stiffness
against the rate of BENDING only - a segment's relative velocity less the
rigid turn its neighbours share (their turning rate, averaged over the last
two substeps).  Applied to the whole relative velocity it damped a segment's
turning, a drag on any cord running round a curve.  A constrained direction's
velocity after the solve is its mean over the substep (u / dt), not the
theta-method's end velocity, which alternates sign for a particle held on a
surface.

At construction (rung 2.4): cables laid at a tension (Cable.pretension)
start in their contacts - every particle laid within LAY_TOUCH of a body
is a stuck contact on it, placed on the surface (k_lay_contacts) - and
their rest lengths are set from the particles as placed, so the start
carries exactly the laid tension.  Started free, a wound cord fell inward
under its tension in the first solve, was caught slipping with no friction
yet and slid round the drum toward its load.  Cables laid at rest length
are untouched.

Settled before t = 0 (rung 4.4a, SolverSettings.lay_settle, off by
default): the pretensioned cords are run `lay_settle` substeps at
solver.substep with every body held, their rest lengths re-set after each
from the lengths the solver measures (round the wraps) at their laid
tensions, under the velocity damping of the run's settle; then the
velocities are zeroed and the clock starts.  A lay made in the lay's own
model (chords against the meshes) is not at rest in the solver's (wraps,
one-plane contacts): r4's snug blade strings, 0.8 um of stretch over
175 mm, lost their tension to the difference within 20 us.

Laid from an exporter (rung P.6, both settings off by default, so every
earlier rung runs as it did): with SolverSettings.lay_forces the bodies
take the laid cords' pull from t = 0 (_lay_forces), and a laid contact the
lay does not press - a cord lying straight along a wall, the last particle
of a wrap - starts free where it is, not stuck: released by the first
refresh and caught again a substep later at a landing point a fraction of
a micron along the cord, 1600 of mk2's r4 particles changed state in the
first substep.  With SolverSettings.crease a slipping particle that
touches a second wall of its body more than SEAT_ANGLE_DEG from the one it
slides on - a cord pulled along a slot's corner - slides along the CREASE,
held on both planes (crease_feature, projector2), a wall that would have
to pull letting go for the rest of the substep; held to one plane, the
cord in the corner of the tackle's U slid microns into the wall each
substep and the refresh's push-outs ran its tension away within a
millisecond.

Before anything is built (rung P.4): the routes are checked as they will
be laid (check.path_invalid: CPU, float64, the scene's own resampling and
radii), and a scene with a cable laid into a body or a segment through a
wall refuses to start - Solver raises PathInvalid after writing the events
(check_paths=False skips it).  A cable may be laid slack (Cable.slack: the
rest lengths longer than the laid ones by slack / laid length, evenly),
and a `cut` feature zeroes one segment's EA from a time on (_apply_cuts,
at the start of the first substep at or after it); neither changes any
arithmetic of a scene that does not use it.

One substep:

1. Bodies predict (velocities take gravity, loads, the motor and the cable
   forces from the last substep; poses integrate; the angular update is a
   midpoint step with the gyroscopic term).  A motor (rung P.5) turns a
   hinge on its torque-speed line, the line's damping implicit, its torque
   clamped to the drive's torque_limit (a driver's current chopping); the
   applied torque and the current it draws are in state() (motor_torque,
   motor_current).
2. Cables: assemble, then the passes (rungs 1.2, 1.4): constrain, solve,
   update - `friction_iterations` times - then constrain, solve and apply.
   Each particle's state is free / fixed / pinned / in contact (stick or
   slip); fixed particles land on their target (moved by a `motion` table
   if they have one); contact particles are constrained to their surface
   point's motion (normal only when slipping, on the tangent plane at the
   theta-point of the substep so the reaction does not lag the slide).
   Where a cable can touch a body, every pass after the first is a Newton
   step (k_cable_relinearize): the elasticity re-linearised at the last
   iterate, slip planes placed where the iterate ends - a cord over a sharp
   edge turns a segment by a quarter radian a substep at 0.44 m/s, and the
   once-linearised solve read that turn as hundreds of newtons of stretch.
   From pass FIRST_DECISION on, each update reads the trial solve's
   reactions: a contact the surface would have to pull is released (not in
   the last FREEZE passes, which settle the Newton steps on the contacts as
   they are); a free particle whose iterate enters a body becomes a contact
   (k_contact_catch); a stuck one whose tangential reaction exceeds mu N
   slips with friction mu N along that reaction for one pass; a slipping
   one's friction is a tangential damper of coefficient mu N / |its slide|
   from this trial (Coulomb at the fixed point, dissipative on the way
   there; it stops a slide that is ending without a stick decision a phantom
   pass could take).  N is the trial's, capped at the normal load the
   cord's own tensions and weight make at the iterate (a slack segment's
   linearised stiffness puts pushes into the reaction).  The iteration is
   warm-started from the last substep (states and friction coefficients),
   so a steady slide is already its fixed point.  A particle's friction
   coefficient is scaled for the turn it makes, so its point contact holds
   the capstan's e^(mu delta) for its turn delta, not a point's larger
   (1 + mu tan(delta/2)) / (1 - mu tan(delta/2)) (rung 1.3).  A cable that
   can touch no body and has no friction solves once.
   The solve itself is a partitioned block-tridiagonal elimination
   (k_chain_chunks, k_chain_separators, k_chain_backsolve): chunks of
   CHAIN_CHUNK particles in parallel, then the separators' reduced system
   per cable - exact, like the serial Thomas solve it replaced, whose
   one-thread recurrence cost 16 ms a substep at 1500 particles.
3. Contact refresh: every particle is queried against every nearby body's
   mesh (float32, in the body's own frame).  A free particle that will reach
   a surface within the next substep becomes a contact before it crosses
   (speculative entry); one already inside is pushed out.  New contacts
   slip if they arrive sliding or the pair is frictionless (mu = 0 never
   sticks), else stick - except one arriving into a seat, which sticks at
   the seat's landing point (rung 2.3); a slipping contact whose slide
   stopped (under SLIDE_EPS) sticks; a contact whose final reaction pulls
   is released, and stays free for the next substep (rung 2.3: caught again
   at once by its rounding-level depth, it was glued to any surface it hung
   under).

Cables in frictional contact need theta = 1 (rung 1.2): the trapezoidal rule
is unstable under the stick / slip / free switching of contact particles
(blow-up within milliseconds at theta = 0.5, 0.6 and 0.75), implicit Euler
is not.  Free cords and frictionless contact with heavy particles (rung 1.1,
rung 2.1's 0.76 mg cord) run at 0.5; a light cord leaving a frictionless
surface does not (rung 2.2: 15 ug particles over a cylinder blew up within
0.1 s at 0.5, stable at 0.75 and 1), so such scenes set theta = 1.
4. Body-body contacts - solved right after step 1, BEFORE the cables
   (rung 3.4), so steps 2 and 3 see the poses the contacts leave: a body a
   cord holds against a stop (a collar pulled onto its land) is predicted
   pull dt^2 / m into it by step 5's explicit force, and solved after the
   cables the cord met that predicted pose, its stuck bead that much nearer
   the pulled end - the stop then held the body at T / (1 + (omega dt)^2),
   0.68 of the pull at omega dt 0.69.  Sampled surface points against the
   other meshes.
   The sweeps start cold every substep (warm-starting them from the last
   substep's impulses was tried at rung 3.4 and not kept: design record).
   The normal corrections are applied sequentially in a fixed order
   (Gauss-Seidel, `iterations` sweeps: a Jacobi average loses most of a
   resting face's support), each sample's impulse accumulated and
   projected (rung 3.1): a sample the later ones have lifted clear gives
   its push back, down to zero, so the sweeps converge to the smallest
   correction that clears every sample, not to whichever the first sample
   visited made.  The sweeps visit only the samples in contact
   (k_contact_list) and stop once one moves no sample by more than
   BB_CONVERGED.  On a curved contact - a tube on
   the low side of a bore - the plain one-way, push-only sweep let the
   first samples either side of the contact line carry the load along
   normals leaning one way round the bore, and walked the tube round it.
   A slide joint with lateral play (Body.play, K_SLIDE_PLAY) leaves its
   body's translation across the axis to these contacts.  A rigid slide
   (play 0) carries it in the joint: a contact on it that the body could
   clear only by moving further along its axis than the contact margin
   (depth > |axis . n| x contact_margin) is across the axis and skipped
   (rung P.8: a seated collar's edge samples, driven microns into a land
   by the trial, picked a cord slot's side wall, tangential to 1e-9, and
   were cleared by a 4 km slide).  Friction is
   then solved per contact PATCH: each body pair's contacts grouped by
   normal (within PATCH_ANGLE_DEG of a patch's first; rung 3.3), each
   patch's summed normal impulse, its impulse-weighted centroid and mean
   normal; the relative tangential motion at the centroid is cancelled up
   to mu x the sum, and twist about the normal up to mu x sum x the mean
   lever arm.  Per-sample friction, clamped by each sample's own share of
   the load, blurred the stick/slip threshold by sample order (rung 0.4);
   one patch for a pair bearing on opposite sides of a bore (a tube
   tilted on two bands) left a spin about the tube's axis unresisted
   (rung 3.3).  A pair with several patches is solved by Gauss-Seidel
   passes over them (PATCH_PASSES, stopped on convergence), each patch's
   accumulated impulse held to its own mu x Lam; a pair with one takes
   the single pass it always did.
   Which of a body's surfaces carry samples may be decided by proximity
   at t = 0 (Body.sample_margin, k_sample_near, rung 3.3): a scene's
   input never names "the land".
   Three bodies in a stack (rung 3.5: A holds B, B holds C).  The contact
   list is the trial's, so a sample the sweeps push into a surface it was
   not listed on - the middle section driven into its own stop by the
   inner one's correction - was left there and thrown back next substep;
   after the sweeps every unlisted sample is queried again
   (k_body_body_redetect) and one deeper than REDETECT_FRACTION of the
   target joins the list for a second round of sweeps (none: nothing more
   runs).  The patch friction makes its passes over EVERY pair's patches
   together, so a middle section held by its parent takes back the drag
   its sliding child puts on it.  And a sample's face pick is checked in
   float64 (face_distance_checked): on a bore's sliver flats the float32
   query picked the wrong triangle of a quad and read a sample on the
   surface as 5.8 um deep along it.
   Last (rung 3.2), every sample is queried again against the meshes at
   the substep's final poses (k_body_body_depth, state "bb_depth_end"):
   the penetration left after the solve, which is what the resolution
   target judges.  The detect's depth ("bb_depth") is the trial's - the
   predicted poses - and holds a landing body's overshoot of v dt.
5. Forces on bodies from cables: minus the reaction on every attached or
   touching particle, summed per body in fixed order (deterministic).
   The body takes them in the next substep's predict (step 1), so the
   body-body contacts of step 4 carry them too: an explicit
   coupling, symplectic Euler on the body against the cord's axial spring
   (the implicit solve makes a light cord a quasi-static spring EA / L on
   the body's time scale), stable only for omega dt under ~1.75 measured
   (2 in theory).  So the same step measures each moving body's omega dt
   on the cords it holds (k_coupling_stiffness) and raises
   CouplingUnstable at COUPLING_LIMIT (rung 2.3's review: a 3.7 g body on
   0.1 m of 6 kN cord at 0.5 ms, omega dt 2.0, fell silently).
6. Velocities from the pose change.

The substep (rung P.7).  Fixed by default: every substep is
solver.substep.  With solver.adaptive {omega_dt} it is chosen at the start
of every output interval (1 / scenario.output_rate) from the state: the
guard's own measure (k_coupling_stiffness, on the current positions,
contacts and rest lengths - nothing that depends on dt) gives each moving
body's omega on its cords, and the interval runs N equal substeps, N =
ceil(interval x max_b omega_b / omega_dt), at least ceil(interval /
substep) - the scene's substep is the ceiling, so a scene with no body on
a cord (omega 0) runs at it.  The decision counts the contacts the coming
substeps can make as well as those held (k_prospective_holds: a free
particle within the contact margin of a body is read as held by it),
because a contact made inside a substep stiffens the coupling in that
same substep: rung 2.3's hang starts with its bead laid on the body's
shoulder but not yet a contact, and chosen from the held contacts alone
(omega 0) its first substep ran at the ceiling and threw the body off.  Equal substeps land every interval's end on
its time exactly (Solver.time is set to k x interval there, not summed),
so output frames are where a fixed run puts them, and the decision is a
function of the state at the interval's start: as deterministic as the
state.  Everything that scales with the substep is re-read when it
changes (Solver._set_dt): the stiffness-proportional damping beta =
beta_damping x dt and the velocity decay exp(-damping dt); the rest takes
dt as a launch argument each substep (contact entry's predicted v dt
inside the contact margin, the moved particles' targets at t + dt, the
friction dampers' slide).  The substep is held through the interval, so
a cord that stiffens on its body within one (a contact made from further
than the margin, a run that shortens) is not re-read: the guard still
checks every substep and raises at COUPLING_LIMIT, so a target of 1.2
leaves 17 % of omega for an interval to grow by (a known limitation;
a scene sets its output rate fine enough for that).

Positions are float64 throughout; only the mesh queries are float32, in
frames small enough for that to be far inside the precision target.  The
float32 query only picks the face; distance, normal and closest point are
recomputed in float64 (face_distance), with a guard for points over a seam
between coplanar faces, where the float32 pick can be the neighbour.  Where
the closest point is an edge or a vertex, inside / outside is decided by
that feature's angle-weighted pseudo-normal (precomputed per face,
pseudo_normals), not by the picked face's normal, which is wrong on the far
side of a sharp edge (rung 1.3).

Seats (rung 1.5): a particle's contact is one plane, through one normal.  A
particle touching several features of a body at once from different
directions - a knot bead on the rim of a hole it does not fit, a cord in a
V - has no single closest point: held to one rim edge's tangent plane, a
bead was slid by the cord's pull into the opposite rim, pushed back, and so
on until the cord blew up.  contact_query gathers every feature the
particle touches - within SEAT_TOUCH r of the closest distance (and never
more than SEAT_BAND of it), a BVH box query in float32 - and, if two of
their directions differ by more than SEAT_ANGLE_DEG and they share a side,
answers with their mean as the normal and the depth that clears all of
them: a centred bead's seat is the hole's axis.  The gate keeps every
convex surface on the closest feature, exactly as before.  A seated
particle is then HELD, not slipped on that plane (seat_holds): a sphere in
a round hole it does not fit is located in all three directions, so a
slipping particle whose seat could hold the cord's pull on it without
friction sticks there (the refresh), and a stuck one slips only when its
reaction leaves the cone of the features it touches, each widened by its
friction angle (k_friction_update).  Slip planes (k_cable_known) are the
closest feature's: a bead sliding in along one side of a rim touches only
that side.  Only the refresh and the catch query seats, for the body they
chose, after the closest feature has decided there is a contact.

Touches (rung 2.8: a cord in a slot, pressed on its floor and one wall).
"Touches" is a distance - within SEAT_TOUCH r of the closest - and on a
flat or gently convex face that band also takes in the edges and vertices
of neighbouring facets up to ~0.2 r from the foot point, at directions up
to 0.2 rad off the face's normal.  A round seat's cone is wide anyway; a
V's or a slot corner's has no width along the groove, and the fan gave it
one: seat_holds held a FRICTIONLESS cord sliding along the corner, and the
strands differed by 18 - 28 %.  So a hit on an edge or a vertex counts
only where the direction to the particle lies in that feature's cone of
normals (seat_hit's `touch`, tested against its pseudo-normal): a flat
edge's cone is its face's normal alone, a rim edge's the 90 deg between
its faces.  The gate only gets stricter, so a particle that was not
seated is still not, bit for bit.

Seats on moving bodies (rung 2.3: a free body hung by a knot bead in its
hole).  A particle that ARRIVES in a seat - a free one caught by the
refresh or the catch where the seat gathers several features - is stuck at
the seat's landing point, not slipped: slipping, it was held to one rim
edge's plane, slid along it into the others as the hole's body came down
onto it, and the refresh pushed it back out by microns, a jump that read
as 68 N on a 0.3 mm Spectra segment.  A particle stuck in a seat since the
last substep is not re-projected by the refresh: the seat's depth is
float32 (seat_hit), and re-placing the bead by it each substep put
+-2.6 % of the hung weight of noise into the segment above it.  A stuck
particle lands exactly on its body point (k_cable_known), wherever the
body has moved, so nothing needs re-placing; the body takes the bead's
reaction in the next substep (step 5).

The turning stretch (rung 1.3's known error, solved in rung 1.4): linearised
once per substep, a segment that TURNS through alpha in a substep ends
L alpha^2 / 2 longer than the solve allowed for (|d + du| = L + n.du +
|du_perp|^2 / 2L), read next substep as EA alpha^2 / 2 of tension - a drag
on a cord sliding round a curve, 0.7 % of the tension at 0.05 m/s over a
plate's edge at 0.1 ms, and hundreds of newtons at the lip's 0.44 m/s.  The
Newton passes take the stretch along the segments as they end the substep,
so only the change since the last pass is second order.  Putting the
turning stretch back into the right-hand side from each trial (rung 1.3's
attempt) was a modified Newton step without the geometric stiffness of the
iterate and diverged on slack cords.

Wraps (SolverSettings.wrap, rung 4.1): a cord drawn MOVING round a sharp
edge at a spacing over its radius changes its polyline's length as
particles pass the edge - the chord between particles either side of it
cuts the corner, by up to l (1 - 1/sqrt 2) at 90 deg - and on a short,
stiff cord that is the whole tension (rung P.8: +-1 N on 5.9 kN cord;
rung 1.4's lip at 0.3 mm: 195 % peak to peak).  With wrap on, a segment
whose chord comes within WRAP_REACH x r of a sharp convex edge or vertex
of a mesh (a feature whose faces turn >= WRAP_MIN_TURN_DEG: feature_turns)
is measured as the taut geodesic round a cylinder (edge) or sphere
(vertex) of the cord's radius r about it: l2 = r phi + E(rho_a) +
E(rho_b), E(rho) = t - r acos(r / rho) with t = sqrt(rho^2 - r^2), L =
sqrt(l2^2 + dz^2) (wrap_geom), whenever its turn alpha = phi - acos(r /
rho_a) - acos(r / rho_b) is positive - so the length, its gradient and
the tension are continuous as a particle rides onto, round and off the
arc, and the particles may sit anywhere along it.  Its tension acts at
the ends along the wrap's gradients, and the body takes the difference
at the wrap point (k_wrap_forces).  What made it hold, each found by
measuring: (1) k_wrap_detect only NOMINATES the nearest such feature -
sampling the chord and the chord as it is headed (x + v dt) at the
Chebyshev nodes and both ends - and alpha alone decides activity, so the
wrap does not switch with the samples; phi is the short way about the
axis at the iterate, never a stale detection-time sense.  (2) E grows as
|u|^1.5 off the surface (u = rho - r) and its curvature is ~1/t there,
so the radius is a convex quadratic within WRAP_BAND x r of the surface
(wrap_end: matching E's value and slope there, mirrored inside), and the
Newton passes take the secant (E'/u) stiffness radially (wrap_secant) -
the exact Hessian made them oscillate x -> -x.  (3) The Hessian is a
central difference of the analytic gradient (wrap_hessian).  (4) A
contact on a wrapped feature within own_depth of it is the wrap's, not
a contact's (wrap_owned): held to a tangent plane it fought the wrap.
(5) No geometric (beta) damping on a wrap - it read 2.5-4 % of drag
across the edge; the axial Kelvin-Voigt term stays, measured from the
start's wrapped length (relin_force_from).  (6) A tessellated rim (r4's
drive turning down over the inner rim of A's 0.8 mm radial top hole, a
saddle curve drawn as 25 um edges turning 3.6 deg each) is many edges:
k_wrap_detect keeps up to WRAP_K distinct candidates the samples
nominate, k_wrap_share adds the neighbouring segments', and the segment
is measured round the one it wraps LONGEST at the iterate (seg_slot) -
the cord must clear them all, and round a hole's rim each edge's line
runs outside the rim beyond its own edge, so the longest is the rim's
own edge there and the length is the max of continuous functions.
An edge counts only where the cord crosses it (its wrap point within the
edge, give or take a cord radius): its line runs on past its ends, and
far from them a line can cross a chord where there is no material (a
phantom wrap; a safeguard - on rung 4.1's cascade it changed no
substep).  That holds for whether a segment wraps at all, not only for
which candidate it wraps (slot_crosses, rung 4.4b): with no candidate
crossed and active, seg_slot's fallback to the first slot used to be
measured anyway, and a slack blade string beside the skirt's bottom rim,
its far end 83 um from the extended line of an edge it lay 0.3 mm beyond
(450 um clear of the part, so inside the line's cord-radius cylinder),
read 3.8 um shorter than its chord as that phantom switched on and off
between the Newton passes: the passes diverged and threw 14 particles at
20 - 100 m/s, 357 N in the string the next substep.  And an edge is a
phantom for a segment one of whose ends lies deeper than PHANTOM_DEPTH r
inside the line's cylinder beyond the edge's own extent: wrap_geom takes
an end inside the cylinder as on it, which is not continuous with the
chord as that end's wrap switches on (the same string 35 ms later, an end
110 um inside the cylinder 284 um past an edge's end: 76 um over its
chord at the first pass, the string thrown at 18 m/s).  A cord riding an
edge's arc sinks fractions of a micron into the cylinder, never 0.1 r.  Nominated by the samples' nearest feature alone it flipped between the
slanting edges either side of the bottom one (from a cord radius up,
their secants stand nearer), whose lines pass 0.5 um under the cord:
15-24 N on a 0.32 mm segment of 0.67 N cord.  (7) A wrap's friction is
Coulomb in the contact's tangent plane, along the cord's path AND
sideways along the edge (wrap_lateral), one limit on the resultant
slip.  The max over a rim's lines has a kink at each vertex (the rim's
slope turns by its 3.6 deg there) and the sideways stiffness the Newton
passes see is only the segment's T / L, so without sideways friction the
cord resting at a vertex was thrown 16 um across the rim in one substep
(2.8 m/s) and the run went non-finite at 45 ms; held by mu N sideways as
by the slide, it ran on.  Limits: one feature per segment at a time (a
segment spanning two edges, a hole's two corners closer than the
spacing, takes the deeper), round a convex rim seen from OUTSIDE (a
post's sharp edge) the neighbouring edges' lines run inside the rim and
the max can stand up to (edge x turn) proud of it, frictionless the
vertex kink still throws the cord sideways, and a tessellated fillet
stays chords (its facets turn under WRAP_MIN_TURN_DEG).  Off (the
default), no arithmetic of an earlier rung changes.

Tessellated rims (rung 4.3c).  A sharp edge of the part that is curved
along its length - the rim where a radial hole meets a bore - is meshed as
a chain of short straight edges turning a few degrees each (A's 0.8 mm top
hole: 25 um edges, 3.6 - 4 deg).  Measured round the deepest of their
lines, a cord crossing the bottom of such a hole sits in a V across the
cord: the length has a kink at the vertex and the sideways force jumps
sign as the cord crosses it, with nothing in the Newton passes' matrix to
see it; a SLIDING cord has no sideways static friction, and on rung 4.3c's
tackle the drawn strand rattled across the bottom vertex of every column's
hole - 1 - 2 um sideways at 0.2 - 0.4 m/s, alternating every substep, the
wrapped segments' tension jumping 0.3 - 1.3 N a substep.  The CAD rim is
smooth.  So each sharp edge knows the sharp edges continuing it at each end
within WRAP_MIN_TURN_DEG (rim_neighbours, host; k_wrap_detect writes their
far vertices into the slot, wrap_m rows 1 - 2), and a segment measured round
such an edge is measured round the deepest tangent line of the chain's C1
interpolant - at each end the quadratic Bezier from the edge's midpoint to
its neighbour's, the shared vertex its control point (slot_line, its
search in k_rim_lines once a segment a refresh: at the substep's start,
before every Newton pass at its iterate, after the apply; row 3 of the
slot holds the line found).  In a valley (a hole's rim from inside it) that
is the length round the curve itself where the cord crosses it, C1, its
gradient the plain wrap's round the optimal line (the envelope theorem);
seg_hessian adds the envelope's sideways stiffness (rim_envelope).  On a
ridge the optimum is a Bezier's end - the plain max as before.  An edge
with no such neighbour takes the plain path, the arithmetic of rung 4.1:
on the CPU backend rung 4.1's corner is bit-identical; on the GPU it
differs in the last bits (4.6e-10 N, 2.8e-17 m), the CUDA compiler fusing
multiply-adds differently in the changed functions.

Bodies without wraps, beads (rung 4.4a).  A body whose Body.wrap is False
has no wrap features (its fturn is zero, its rims none): a cord on it is
its particle contacts and chords, as with wrap off - the exporter's drum,
whose 0.08 - 0.14 mm helix crests a take-off crosses at the fleet angle
(two sharp corners closer than the spacing, crossed at a few degrees):
wrapped, they threw the drive cords 23 - 57 N a substep at rest.
k_wrap_detect skips a body with no wrap feature at all (wrap_any) before
querying its mesh: every sample there would fail the fturn test anyway,
so the result is bit-identical, and r4's 274k-face drum no longer costs
a third of a substep.  And a knot's bead (a particle larger than a
neighbour, is_bead) is never left to the wraps (wrap_owned): its wraps
are at the cord's radius, so it is never on one, and its own contact is
what seats it on a hole's sharp rim.

Guides (rung G.2).  A body with guides (Body.guides: guides.py's
analytic patches, proven on its mesh by check.guides_on_mesh) is met by
its cords through the guides alone, never its mesh: the contact refresh,
the speculative entry and catch, the push-out, the seats, the creases
(k_cable_known's second wall) and the lay's contacts (k_lay_contacts) ask
the nearest guide (_guide_contact.py, float64 throughout: the guide's
answer is exact, so there is no float32 pick to recompute).  Each kernel
branches on the body's (start, count) in `gofs`; the mesh path's
arithmetic is untouched, so a scene with no guides runs bit-identically
(proved on the CPU backend against the previous commit: rung G.2).  The
seat on a guide: an answer from a patch's interior is a feature (a
plane), and a round hole's edge - an aperture's inner circle, a rim's
curve - is RING_N points with the edge's cone test.  Every guide query
skips a guide whose bounding sphere is further than the answer kept
(guides.bound_sphere; exact - _guide_contact, "Cost").  Wraps on a guided
body (guided_turns): none on its rounded guides (a cylinder, a bore, a
fillet, a rounded rim, a helix - the particles rest on them, their facets
wrap nothing), and the wrap model of rung 4.1 kept on its SHARP edges -
a hole's rim, a plane meeting a bore, a square corner - which are as sharp
on the guides as on the mesh: a cord turning over a sharp edge with its
particles alone cuts the corner on its chords, one particle at a time on
the edge, its contact's normal off the bisector of the bend, and on r4's
guided tackle the strands' tensions jumped by 30 - 70 % across that one
particle at A's and B's top holes (rung G.2, attempt 1: the columns' loads
drifted apart under the draw and B threw its loops, CouplingUnstable).
A particle whose nearest mesh feature is such a wrapped edge is left to
the wrap (guided_wrap_owned: the mesh path's wrap_owned, the same query),
every other contact is the guides'.  The helix's crest (guides.py) makes a
cord in a drum's groove held there by geometry alone: cable_off_groove
reads where the cord is, it guards nothing.

Throughput (rung G.3t).  A substep's cost on the GPU is its kernels'
latency, not the host's: on 4.1's guided cascade the kernels were 42.6 of
43.2 ms a substep at G.2, so launches, syncs and Python together are
under 1 ms and CUDA graphs or device-side flags would save no more.  A
launch lasts as long as its slowest thread, whose chain of float64
arithmetic (1/64 rate on the card) and dependent BVH loads is what costs.
So the rung cut the chains, each cut exact - it skips only work whose
answer would be discarded, in the same order, so the CPU backend's
results are bit-identical to G.2's (the design record):
- BLOCK_DIM: 8 threads a block, so r4's few thousand threads spread over
  the card's multiprocessors (its comment);
- the guides' searches (_guide_contact, "Cost, rung G.3t"): a surface
  lower bound beside the sphere, searches that start from their reach,
  and each (particle, body)'s candidates taken once a substep
  (k_guide_cands) and reused by the catch, the refresh, the friction's
  slip test, the crease, the prospective holds and the seat gathering;
- the wrap model's mesh queries on a guided body: sharp_clear asks a mesh
  of the body's sharp faces alone first (a point clear of every sharp face
  has no wrap feature within the reach, so the full query's answer would
  be dropped), and k_wrap_queries runs k_wrap_detect's queries one thread
  a (particle, pass, body, sample) instead of one thread a particle doing
  every one in turn.
"""

import math
import os
import sys

import numpy as np
import trimesh

from . import gpu
from .check import PathInvalid, path_invalid, start_checks, write_refusal  # noqa: F401 (PathInvalid: raised here, imported by callers)
from .lay import LAY_TOUCH, cable_points, resample  # noqa: F401 (moved there, rungs P.2 / P.6; Solver uses them)
from .scene import Scene, piecewise, segment_pretension
from . import _guide_contact as gc
from ._guides_warp import GuideW, to_warp as guides_to_warp
from .guides import compile_guide, interior as guide_interior, query as guide_query_np

wp = gpu.warp()
# No autodiff anywhere in the solver: without the adjoint kernels Warp
# compiles the module in a fraction of the time (rung 4.3: ~13.5 min with
# them, once the wraps' Hessians were in, against 35 s without; results
# bit-identical); the forward code is the same.
wp.set_module_options({"enable_backward": False})
DEVICE = gpu.device()
# Threads per block of every solver launch (rung G.3t).  A substep is ~100
# launches of kernels with one thread a particle (or a cable, a chunk, a
# body), and at r4's sizes (374 - 4,600 particles) Warp's default block of
# 256 threads put the whole launch on 2 - 19 of the RTX 3090 Ti's 84
# multiprocessors, eight warps sharing each one's two float64 units and its
# memory pipe, while the rest sat idle: the substep's cost was the longest
# thread's chain of float64 arithmetic and dependent BVH loads, stretched
# by that sharing (out/g3t: 42.7 ms a substep on 4.1's guided cascade at
# 256, 35.1 at 32, 31.4 at 16, 29.7 at 8).  Smaller blocks spread the same
# threads over more multiprocessors.  Nothing a thread computes depends on
# the block (no shared memory, no atomics: every sum is the fixed-order
# k_reduce_*), so the results are bit-identical at any block size (the
# state's sha after 80 substeps, the same at every size measured); the CPU
# backend runs one thread a block whatever is asked.
BLOCK_DIM = 8


def launch(kernel, *args, **kw):
    """wp.launch at the solver's block size (BLOCK_DIM)."""
    kw.setdefault("block_dim", BLOCK_DIM)
    return wp.launch(kernel, *args, **kw)



K_FIXED, K_FREE, K_SLIDE, K_HINGE, K_DRIVEN = 0, 1, 2, 3, 4
KIND_CODE = {"fixed": K_FIXED, "free": K_FREE, "slide": K_SLIDE, "hinge": K_HINGE, "driven": K_DRIVEN}
# A slide joint with lateral play (rung 3.1, Body.play > 0): the body does
# not rotate and translates freely in all three directions, its com held
# within `play` of the joint's line by a limit (k_bodies_finalize).  Inside
# the play the joint carries no lateral load, so a tube in a bore rests on
# the bore - body-body contact carries its weight across the axis, and the
# friction along the axis is that contact's mu N.  A rigid slide (play 0,
# K_SLIDE) takes the lateral load itself, so a contact on it never sees a
# normal load across the axis (its generalized inverse mass there is zero).
# Internal only: the scene's kind is still "slide".
K_SLIDE_PLAY = 5
C_FREE, C_FIXED, C_PIN, C_STICK, C_SLIP = 0, 1, 2, 3, 4
CHUNKS = 128
# Particles per chunk of the partitioned cable solve (k_chain_chunks): the
# serial depth is ~3 x this per chunk plus one step per separator, least
# near sqrt(particles); 64 suits the 1e3 - 1e4 particle cables of the
# ladder (rung 1.4: ~5400).
CHAIN_CHUNK = 64
# The friction iteration's last passes in which no contact is released
# (Solver.substep): the active set may only grow (k_contact_catch) while
# the Newton passes settle on it.
FREEZE = 2
# The first pass whose iterate the contact decisions are taken from
# (Solver.substep): pass 0 is linearised at the start of the substep, pass
# 1 is the first Newton step from it, and neither is converged where the
# cord turns fast over an edge (rung 1.4).
FIRST_DECISION = 2

f64 = wp.float64
vec3d = wp.vec3d
mat33d = wp.mat33d
mat44d = wp.mat44d
# A slipping particle whose slide over a substep is below this has stopped
# (k_friction_update: the friction damper's coefficient is mu N / max(slide,
# this), so a stopped particle is held to this creep per substep, and at the
# end of such a substep it sticks).  0.1 nm: far below any length the ladder
# measures (rung 1.2 judges slip from a 1 nm rise of its mass).
SLIDE_EPS = wp.constant(f64(1e-10))
# k_cable_relinearize: the floor on a segment's transverse stiffness in the
# Newton passes' matrix, as a fraction of EA / length (a preconditioner: it
# does not move the passes' fixed point).
TFLOOR = wp.constant(f64(1e-4))
# contact_query's seat (rung 1.5): features within a band of the closest
# distance count as touching a particle at once; if two of their directions
# differ by more than SEAT_ANGLE_DEG the particle is seated and its contact
# normal is their weighted mean.  The band is at most SEAT_BAND x the
# closest distance, which keeps a convex facet's neighbour within
# atan(sqrt(2 x 0.2 + 0.2^2)) = 34 deg (contact_query), and 45 deg is above
# that and far below a seat's spread (a 2d bead on a 1.2d hole: 74 deg
# across the rim; on a 1.8d hole, 128 deg; a 60 deg V: 120 deg).
SEAT_BAND = wp.constant(f64(0.2))
SEAT_ANGLE_DEG = 45.0
SEAT_COS = wp.constant(f64(math.cos(math.radians(SEAT_ANGLE_DEG))))
# ... and only if their weighted mean is at least this long: the contacts
# share a side, as in a seat (0.8 for the bead's rim, 0.5 for a 60 deg V).
# Below it they surround the particle - a cord on the axis of a tube it
# nearly fills sees the whole wall at once, and the mean of those normals is
# noise - and the closest feature is used, as before.
SEAT_SPAN = wp.constant(f64(0.3))
# ... and never wider than SEAT_TOUCH x the particle's radius: the features
# a seat gathers are those the particle TOUCHES.  The band was 20 % of the
# distance alone at first, to turn a seat's normal smoothly as a bead moved
# off its centre on the seat's plane: a bead 100 um off a 1.5d hole's
# centre, touching only the near side of the rim, still counted most of the
# far side - its plane was tilted 21 deg toward the centre where the near
# edge's is 29 - and the normal turned with the bead's offset at a rate the
# slip plane, placed from the last iterate, applied only explicitly.  On
# 1.3d - 1.8d holes (half-angles 40 - 64 deg, a steeper turn) the bead was
# thrown off the seat at landing and the cord blew up (rung 1.5's review).
# A seat now holds its particle (seat_holds) instead of slipping it on that
# plane, and needs no smooth normal: 2 % of r catches a bead within
# ~SEAT_TOUCH r / (2 sin h) of a round seat's centre (h its half-angle;
# under 5 um for a 0.36 mm bead on any hole it does not fit) and a bead
# off-centre touches one side only.
SEAT_TOUCH = wp.constant(f64(0.02))
# seat_hit (rung 2.8): an edge or vertex hit counts as a touch only if the
# direction to the particle lies in that feature's cone of normals, to this
# tolerance on the cosine: 1e-5 admits directions up to 4.5 mrad outside the
# cone, far above the float32 direction's error (~1e-9 m over the ~1e-4 m
# from a cord particle to its surface, 1e-5 rad), and far below the 0.2 rad
# fan the touch band admits round a flat face's foot point.
SEAT_FEATURE_EPS = wp.constant(wp.float32(1e-5))
# seat_holds tests a force against a seat's cone in this many directions
SEAT_DIRS = 32
assert gc.SEAT_DIRS == SEAT_DIRS        # the guides' seat_holds (rung G.2) tests the same directions
vec_dirs = wp.types.vector(length=SEAT_DIRS, dtype=wp.float32)
# The explicit cable-to-body coupling (step 5) is symplectic Euler on the
# body against the cord's axial spring: in theory stable only while
# omega dt < 2, omega^2 = (EA / run length) / the body's effective mass along
# the cord, and less with the cable's stiffness-proportional damping applied
# explicitly to the body (omega dt < 2 / sqrt(1 + 2 beta_damping), 1.83 at
# the default 0.1).  Measured on rung 2.3's hang with a 3.74 g body (the
# substep varied, 0.5 s each): 1.50 and 1.70 hold, 1.78, 1.80 and 1.90 throw
# the cord to newtons and drop the body (at beta 0, 1.90 and 1.96 still
# fail).  The guard (k_coupling_stiffness) raises CouplingUnstable at this
# limit, 80 % of the measured edge.
COUPLING_LIMIT = 1.4
# k_lay_contacts' band, LAY_TOUCH (1 um): in lay.py since rung P.6, where an
# exporter reads it without Warp (the reason is beside it there).
# Wraps (rung 4.1, SolverSettings.wrap; the docstring's "Wraps"): a segment
# whose chord cuts a SHARP convex feature of a body - an edge whose faces
# turn by at least WRAP_MIN_TURN_DEG, or a vertex with such an edge - is
# measured round that feature, not along its chord.  Below the threshold a
# chord across the feature is short of the wrap by at most
# r (psi - 2 sin(psi / 2)) ~ r psi^3 / 24: 40 nm at 10 deg for a 0.36 mm
# cord, 1e-3 of the laid stretch of mk2's shortest runs, so the facets of a
# drum (0.35 deg), of a 64-gon bore (5.6 deg) or of a tessellated fillet
# (~5 deg at 0.5 um deflection) stay chords, and their particle contacts
# keep the turns that their friction acts on.
WRAP_MIN_TURN_DEG = 10.0
WRAP_MIN_TURN = wp.constant(f64(math.radians(WRAP_MIN_TURN_DEG)))
# k_wrap_detect samples a chord at this many points, spaced as Chebyshev
# nodes (denser toward the ends, where a chord leaving a particle that sits
# on the edge's arc first dips under it): a cut whose every sample misses
# lies within ~(pi / (2 (n + 1)))^2 / 2 of a segment from its end - a cut
# of tens of nanometres deep, a length error of nanometres.
WRAP_SAMPLES = 9
# k_wrap_detect keeps up to this many distinct candidate features a
# segment's samples nominate (the nearest by the samples' distance), and
# the segment is measured round the one it wraps longest (seg_slot).  Why
# more than one (rung 4.1): the cord of r4's drive lies in the bottom of a
# 0.8 mm radial hole and turns down over its inner rim, a saddle curve the
# mesh draws as 25 um edges turning 3.6 deg each; the samples' nearest
# feature flipped between the edges either side of the bottom one, whose
# lines pass 0.5 um under the cord there, and each flip changed the
# segment's length by tens of nanometres - 15-24 N on a 0.32 mm segment of
# 0.67 N cord.  Six: the segment's own few and its neighbours' (k_wrap_share).
WRAP_K = wp.constant(6)
# wrap_end smooths each end's term within this fraction of the cord's radius
# of the offset surface (45 nm at 0.18 mm; why so narrow: wrap_end);
# wrap_hessian's step is a quarter of it, so the geometric stiffness
# resolves the band
WRAP_BAND = wp.constant(f64(2.5e-4))
# k_wrap_detect nominates a feature within this many cord radii of a sample;
# the samples are at most ~0.05 mm apart on a 0.3 mm chord, so a chord that
# cuts the offset cylinder has a sample within (r + 0.03 mm) of the feature
WRAP_REACH = wp.constant(f64(2.0))


class CouplingUnstable(RuntimeError):
    """A moving body is too light for the cords it holds at this substep:
    the explicit coupling of step 5 would diverge (rung 2.3's review: a
    3.7 g body on 0.1 m of 6 kN Spectra at 0.5 ms, omega dt 2.0, threw its
    cord to 1e4 N within 12 ms and fell)."""


# ---------------------------------------------------------------------------
# Warp functions
# ---------------------------------------------------------------------------
@wp.func
def to_f32(v: vec3d):
    return wp.vec3(wp.float32(v[0]), wp.float32(v[1]), wp.float32(v[2]))


@wp.func
def to_f64(v: wp.vec3):
    return vec3d(f64(v[0]), f64(v[1]), f64(v[2]))


@wp.func
def body_point(X: vec3d, Q: wp.quatd, local: vec3d):
    return X + wp.quat_rotate(Q, local)


@wp.func
def body_local(X: vec3d, Q: wp.quatd, p: vec3d):
    return wp.quat_rotate_inv(Q, p - X)


@wp.func
def inv_inertia_world(Q: wp.quatd, invI: mat33d):
    R = wp.quat_to_matrix(Q)
    return R * invI * wp.transpose(R)


@wp.func
def identity3():
    return mat33d(f64(1.0), f64(0.0), f64(0.0), f64(0.0), f64(1.0), f64(0.0), f64(0.0), f64(0.0), f64(1.0))


@wp.func
def zero3():
    return mat33d(f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0), f64(0.0))


@wp.func
def rot_exp(Q: wp.quatd, w: vec3d, dt: f64):
    """Rotate Q by angular velocity w over dt (exact for constant w)."""
    a = wp.length(w) * dt
    if a < f64(1e-14):
        return Q
    return wp.quat_from_axis_angle(w / wp.length(w), a) * Q


@wp.func
def closest_point_triangle(p: vec3d, a: vec3d, b: vec3d, c: vec3d):
    """Ericson, Real-Time Collision Detection 5.1.5, in float64.  Returns the
    closest point and the feature it lies on: 0 the face's interior, 1 2 3
    the vertices a b c, 4 5 6 the edges ab ac bc (face_distance signs by the
    feature's pseudo-normal; rung 1.3)."""
    ab = b - a
    ac = c - a
    ap = p - a
    d1 = wp.dot(ab, ap)
    d2 = wp.dot(ac, ap)
    if d1 <= f64(0.0) and d2 <= f64(0.0):
        return a, 1
    bp = p - b
    d3 = wp.dot(ab, bp)
    d4 = wp.dot(ac, bp)
    if d3 >= f64(0.0) and d4 <= d3:
        return b, 2
    vc = d1 * d4 - d3 * d2
    if vc <= f64(0.0) and d1 >= f64(0.0) and d3 <= f64(0.0):
        return a + ab * (d1 / (d1 - d3)), 4
    cp = p - c
    d5 = wp.dot(ab, cp)
    d6 = wp.dot(ac, cp)
    if d6 >= f64(0.0) and d5 <= d6:
        return c, 3
    vb = d5 * d2 - d1 * d6
    if vb <= f64(0.0) and d2 >= f64(0.0) and d6 <= f64(0.0):
        return a + ac * (d2 / (d2 - d6)), 5
    va = d3 * d6 - d5 * d4
    if va <= f64(0.0) and (d4 - d3) >= f64(0.0) and (d5 - d6) >= f64(0.0):
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))), 6
    denom = f64(1.0) / (va + vb + vc)
    return a + ab * (vb * denom) + ac * (vc * denom), 0


@wp.func
def face_feature(pl: vec3d, b: int, face: int,
                 mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                 vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
                 fpn: wp.array(dtype=vec3d)):
    """Signed distance (float64) from a body-frame point to one face of the
    body's mesh, with the outward unit direction from the closest point, the
    closest point, and the feature it lies on (closest_point_triangle's code;
    0 also for the seam guard's plane).  The float32 mesh query only chooses
    the face; a particle on a 0.5 m body penetrates by tens of nanometres
    per substep, below float32 there."""
    gf = face_off[b] + face
    vo = vert_off[b]
    a = mverts[vo + mfaces[3 * gf]]
    bb = mverts[vo + mfaces[3 * gf + 1]]
    cc = mverts[vo + mfaces[3 * gf + 2]]
    n = wp.normalize(wp.cross(bb - a, cc - a))
    c, feat = closest_point_triangle(pl, a, bb, cc)
    # Seam guard (rung 0.4).  The float32 query's barycentrics carry an error
    # of ~1e-7 of the face's size, so a point over the seam between two
    # coplanar triangles (a block's centre on a plane's diagonal) may get
    # the neighbouring face.  Its float64 closest point then lies on the
    # shared edge, and the direction (p - c) / |p - c| - at 1e-7 m depth, of
    # the same order as that miss - points anywhere: normals of
    # [-0.31, 0.31, 0.90] were seen, which inflated a resting face's summed
    # normal impulse by 2.9 % and with it the friction limit.  When the
    # point's projection onto the face's plane is within the query's error of
    # the triangle, the true closest face is a coplanar neighbour (or this
    # one): use the plane's distance and normal.  The tolerance scales with
    # the face, so on a convex edge it changes a distance by at most 1e-6 of
    # the face's size.
    hp = wp.dot(pl - a, n)
    pp = pl - n * hp
    tol = f64(1e-6) * wp.max(wp.length(bb - a), wp.max(wp.length(cc - a), wp.length(cc - bb)))
    if wp.length(pp - c) <= tol:
        return hp, n, pp, 0
    d = pl - c
    dist = wp.length(d)
    # The sign: inside or outside.  Where the closest point is the face's
    # interior, the face's normal decides.  Where it is an edge or a vertex,
    # that face's normal is not enough (rung 1.3): a cord over a plate's
    # 90 deg edge has its centre a radius from the edge, and a particle just
    # past the edge on the wall's side lies BEHIND the top face's plane while
    # outside the solid.  The float32 pick may name either face of the edge
    # (both have the same closest point), and naming the top face called the
    # particle a cord diameter deep and pushed it out through the edge - to
    # its mirror image on the plate's top face, inside the cord's own
    # wrap; the cord jammed at 30 kN.  The sign there comes from the
    # feature's angle-weighted pseudo-normal (Baerentzen & Aanaes 2005: the
    # sum of the edge's two face normals; at a vertex, the incident face
    # normals weighted by their angles at it), which is exact for any point
    # of a watertight mesh whose closest point is that feature.
    sn = n
    if feat > 0:
        sn = fpn[6 * gf + feat - 1]
    sgn = f64(1.0)
    if wp.dot(d, sn) < f64(0.0):
        sgn = f64(-1.0)
    dirn = n
    if dist > f64(1e-12):
        dirn = d * (sgn / dist)
    return sgn * dist, dirn, c, feat


@wp.func
def face_distance(pl: vec3d, b: int, face: int,
                  mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                  vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
                  fpn: wp.array(dtype=vec3d)):
    """face_feature without the feature: (signed distance, outward
    direction, closest point)."""
    sd, dirn, c, feat = face_feature(pl, b, face, mverts, mfaces, vert_off, face_off, fpn)
    return sd, dirn, c


@wp.func
def closest_point_triangle32(a: wp.vec3, b: wp.vec3, c: wp.vec3):
    """closest_point_triangle in float32, for the origin (the caller has put
    the query point there): the closest point and its feature code."""
    ab = b - a
    ac = c - a
    ap = -a
    d1 = wp.dot(ab, ap)
    d2 = wp.dot(ac, ap)
    if d1 <= 0.0 and d2 <= 0.0:
        return a, 1
    bp = -b
    d3 = wp.dot(ab, bp)
    d4 = wp.dot(ac, bp)
    if d3 >= 0.0 and d4 <= d3:
        return b, 2
    vc = d1 * d4 - d3 * d2
    if vc <= 0.0 and d1 >= 0.0 and d3 <= 0.0:
        return a + ab * (d1 / (d1 - d3)), 4
    cp = -c
    d5 = wp.dot(ab, cp)
    d6 = wp.dot(ac, cp)
    if d6 >= 0.0 and d5 <= d6:
        return c, 3
    vb = d5 * d2 - d1 * d6
    if vb <= 0.0 and d2 >= 0.0 and d6 <= 0.0:
        return a + ac * (d2 / (d2 - d6)), 5
    va = d3 * d6 - d5 * d4
    if va <= 0.0 and (d4 - d3) >= 0.0 and (d5 - d6) >= 0.0:
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))), 6
    denom = 1.0 / (va + vb + vc)
    return a + ab * (vb * denom) + ac * (vc * denom), 0


@wp.func
def seat_hit(p: wp.vec3, mesh_id: wp.uint64, face: int, fpn: wp.array(dtype=vec3d), gface0: int):
    """One face as contact_query's gathering sees it, from the float32 mesh
    the BVH holds: the unsigned distance from p (body frame, float32) to
    it, the unit direction from its closest point to p, and the feature
    code.  Float32 because float64 for every face in the box, at the RTX
    3090 Ti's 1/64 rate, cost ~1.5 ms per particle query (a seated bead on
    a 64-gon hole's rim gathers 256 faces): one bead made a substep 10x
    slower.  The error is float32's on the body-frame coordinates, 3e-8 m
    on a 0.5 m body, inside the precision target (1e-7 of the scene); it
    moves a seat's normal and depth, never whether a convex surface is
    one.  Unsigned, with the direction from the feature to the point: the
    point is outside the body (contact_query's sd0 > 0), and face_feature's
    pseudo-normal sign is right only for the mesh's closest feature - for
    another face's closest point it can flip both the sign and the
    direction (a cord particle on a hole's axis was given a rim edge
    'behind' it and a seat 1.6 m deep).

    The fourth value, `touch`, is 1 where the closest point is one the
    particle can rest against - a local minimum of its distance over the
    surface - and 0 where it is only near one (rung 2.8).  A face's
    interior always is; an edge or a vertex is where the direction to the
    point lies in that feature's cone of normals: tested against its
    pseudo-normal pn (fpn, the sum of its faces' normals), the direction
    within the angle between pn and this face's normal, dn . pn >= pn . n
    - SEAT_FEATURE_EPS (exact for an edge, whose cone is the arc between
    its two faces' normals; for a vertex, each incident face tests its own
    side of the cone).  Why: the touch band (SEAT_TOUCH r) is a distance,
    and on a FLAT or gently convex face it also takes in the edges and
    vertices of the neighbouring facets within ~0.2 r of the true foot
    point, at directions up to 0.2 rad from the face's normal.  In a round
    seat that spread only widens an already wide cone; in a V or a slot's
    corner (rung 2.8: a cord pressed on a slot's floor and wall) it is a
    spread ALONG the groove, where the true cone has none, and seat_holds
    read it as friction: a frictionless cord sliding along the corner was
    held (stuck) by its own floor's facets, released, caught again, and
    the wrap's segments jumped between 0 and 5 N on a 1 N cord.  A flat
    edge's cone is its face's normal alone, so its neighbours' hits fall
    out; a rim edge (90 deg between its faces) keeps every direction a
    bead on it can have."""
    m = wp.mesh_get(mesh_id)
    a = m.points[m.indices[3 * face]] - p
    bb = m.points[m.indices[3 * face + 1]] - p
    cc = m.points[m.indices[3 * face + 2]] - p
    c, feat = closest_point_triangle32(a, bb, cc)
    dist = wp.length(c)
    fn = wp.normalize(wp.cross(bb - a, cc - a))
    dirn = fn
    if dist > 1e-30:
        dirn = -c / dist
    touch = int(1)
    if feat > 0:
        pn = to_f32(fpn[6 * (gface0 + face) + feat - 1])
        if wp.dot(dirn, pn) < wp.dot(pn, fn) - SEAT_FEATURE_EPS:
            touch = 0
    return dist, dirn, feat, touch


@wp.func
def contact_query(pl: vec3d, b: int, face: int, r: f64, mesh_id: wp.uint64,
                  mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                  vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
                  fpn: wp.array(dtype=vec3d), fown: wp.array(dtype=int)):
    """A particle of radius r against body b's mesh, at body-frame point pl,
    the float32 query having picked `face`: (signed distance, outward unit
    normal, closest point, seated), in the form face_distance gives them -
    the caller's contact sits at cl + normal r, its depth is r - distance;
    seated is 1 where the answer is a seat's (below), else 0.

    Usually that is face_distance's answer for the closest feature, exactly.
    The exception is a SEAT (rung 1.5): a particle touching several features
    of the body at once from different directions - a knot bead on the rim
    of a hole it does not fit, a cord in a V.  There the closest point is
    not one point: a bead centred over a round hole is equally close to the
    whole rim, the float32 pick names any rim edge, and held to that one
    edge's tangent plane (37 deg from the hole's axis for a 2d bead on a
    1.2d hole) the cord's pull slid it along the plane into the opposite
    rim, the refresh pushed it out of that one, and so on: the segment under
    the bead read 30 - 700 N on a 2 N cord and blew up at landing.  So every
    feature of the mesh the particle touches - within a band of the closest
    distance, SEAT_TOUCH r but at most SEAT_BAND of it - is gathered
    (a BVH box query, float32: seat_hit; a hit on an edge or a vertex
    weighted by 1 / the faces sharing it, `fown`, so each counts once), and
    if two of their directions differ by more than the seat angle
    (SEAT_COS) and their weighted mean is at least SEAT_SPAN long (they
    share a side; a cord on a tube's axis is surrounded, not seated), the
    contact's normal is their mean,
    weighted 1 at the closest distance falling to 0 at the band's edge, and
    its depth along that normal is the move along it that clears every one
    of them, max_k (r - d_k) / (n . n_k), each linearised.  Centred in a
    round seat the normal is the seat's axis.  The callers (the refresh,
    the catch) place the particle with it and record that it is seated;
    what holds it there is seat_holds (k_particle_contacts,
    k_friction_update), not this plane.

    Why the gate.  A convex surface never qualifies: a particle at distance
    h from a face sees a neighbouring facet's closest point (their shared
    edge, x along the face) at sqrt(h^2 + x^2), inside the band only for
    x < h sqrt(2 b + b^2), i.e. at most atan(sqrt(2 b + b^2)) = 34 deg from
    the face's normal at b = SEAT_BAND = 0.2 (or less, at the narrower
    SEAT_TOUCH band), under the 45 deg gate; the edge's two faces give the
    same point.  There the answer is face_distance's, bit for bit - rungs
    1.1 - 1.4, whose cords touch only convex surfaces, are unchanged.  A
    concave surface whose radius is comparable to the particle's distance
    from it can be gathered as a seat if enough of it lies within the touch
    band - a cord in a round hole it nearly fills; a cord on the ladder's
    64-gon holes touches one flat facet of the wall.  A centre inside the body
    (sd0 <= 0) is never a seat: it is pushed out along the closest feature,
    as before.

    What it does not model: a slipping seat's friction.  A particle pulled
    out of its seat slips on one plane through one normal load; a wedge's
    contacts press harder than that (by 1 / cos of the half-angle), and
    their friction, along the seat, is that much larger (known
    limitations).  A held one is held by the whole cone (seat_holds)."""
    sd0, n0, c0, f0 = face_feature(pl, b, face, mverts, mfaces, vert_off, face_off, fpn)
    # A centre inside the body is a deep penetration, pushed out along the
    # closest feature as before; a seat is a centre outside touching several.
    if sd0 <= f64(0.0):
        return sd0, n0, c0, 0
    band = wp.min(SEAT_BAND * sd0, SEAT_TOUCH * r)
    reach = sd0 + band
    h = reach * f64(1.0 + 1e-6) + f64(1e-9)
    hv = vec3d(h, h, h)
    query = wp.mesh_query_aabb(mesh_id, to_f32(pl - hv), to_f32(pl + hv))
    k = int(0)
    acc = wp.vec3()
    wsum = float(0.0)
    mind = float(1.0)
    n0f = to_f32(n0)
    p32 = to_f32(pl)
    lim = wp.float32(sd0 + band)
    bandf = wp.float32(band)
    sd0f = wp.float32(sd0)
    while wp.mesh_query_aabb_next(query, k):
        dist, dn, ft, tc = seat_hit(p32, mesh_id, k, fpn, face_off[b])
        if dist <= lim and tc == 1:
            mind = wp.min(mind, wp.dot(dn, n0f))
            share = int(1)
            if ft > 0:
                share = fown[6 * (face_off[b] + k) + ft - 1]
            w = (float(1.0) - (dist - sd0f) / bandf) / float(share)
            acc = acc + dn * w
            wsum = wsum + w
    if mind >= wp.float32(SEAT_COS) or wp.length(acc) < wp.float32(SEAT_SPAN) * wsum:
        return sd0, n0, c0, 0
    nbf = wp.normalize(acc)
    # the move along the seat's normal that clears every gathered feature
    s32 = float(-1.0e30)
    rf = wp.float32(r)
    query2 = wp.mesh_query_aabb(mesh_id, to_f32(pl - hv), to_f32(pl + hv))
    k2 = int(0)
    while wp.mesh_query_aabb_next(query2, k2):
        dist2, dn2, ft2, tc2 = seat_hit(p32, mesh_id, k2, fpn, face_off[b])
        if dist2 <= lim and tc2 == 1:
            cs = wp.dot(nbf, dn2)
            if cs > float(0.1):
                s32 = wp.max(s32, (rf - dist2) / cs)
    if s32 < float(-1.0e29):
        return sd0, n0, c0, 0
    nb = wp.normalize(to_f64(nbf))
    s = f64(s32)
    land = pl + nb * s
    return r - s, nb, land - nb * r, 1


@wp.func
def seat_holds(pl: vec3d, b: int, face: int, r: f64, F: vec3d, mu: f64, mesh_id: wp.uint64,
               mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
               vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
               fpn: wp.array(dtype=vec3d)):
    """Whether a seated particle (contact_query) at body-frame point pl can
    be held where it is by the force F (body frame) that the surface must
    supply: 1 if F lies in the cone the features it touches (contact_query's
    band: within SEAT_TOUCH r of the closest) can push along, each widened by its
    friction angle atan(mu), else 0.  The cone is taken about the touching
    directions' mean a: F = N a + Ft is held if N > 0 and Ft leans from a no
    further than atan(S(u)) + atan(mu), S(u) = max_k (n_k . u) / (n_k . a)
    the touching features' furthest lean toward u = Ft / |Ft| (the cone's
    support).  For a round seat, half-angle h, S = tan h in every direction:
    a 2d bead centred on a 1.2d hole holds any pull within 37 + 6 deg of
    the hole's axis, as a real one does.  For a V, S is zero along the
    groove: a cord in it holds only mu N along it.  (In between, the support
    over-states the cone of a fan of directions; known limitations.)

    Why a seat is HELD, not a slip on its plane (rung 1.5): a sphere pulled
    into a round hole it does not fit is located in all three directions -
    any lateral move lifts it off the rim's far side or drives it into the
    near side - so no plane through one normal is its contact.  Held to the
    seat's plane, the bead could slide on it, and only the next query's
    tilted plane pushed it back: at 1.3d - 1.8d (half-angles 40 - 64 deg)
    it was thrown off the seat at landing and the cord blew up (35 kN)."""
    sd0, n0, c0, f0 = face_feature(pl, b, face, mverts, mfaces, vert_off, face_off, fpn)
    if sd0 <= f64(0.0):
        return 0
    p32 = to_f32(pl)
    lim = wp.float32(sd0 + wp.min(SEAT_BAND * sd0, SEAT_TOUCH * r))
    h = lim * wp.float32(1.0 + 1e-6) + wp.float32(1e-9)
    hv = wp.vec3(h, h, h)
    acc = wp.vec3()
    query = wp.mesh_query_aabb(mesh_id, p32 - hv, p32 + hv)
    k = int(0)
    while wp.mesh_query_aabb_next(query, k):
        dist, dn, ft, tc = seat_hit(p32, mesh_id, k, fpn, face_off[b])
        if dist <= lim and tc == 1:
            acc = acc + dn
    if wp.length(acc) <= float(0.0):
        return 0
    a = to_f64(wp.normalize(acc))
    N = wp.dot(F, a)
    if N <= f64(0.0):
        return 0
    # The cone's cross-section at unit height along a: each touching
    # direction n_k is the point p_k = n_k / (n_k . a) - a, its friction cone
    # (to first order in mu) a disc about it of radius mu / (n_k . a)^2; the
    # force is held if f = F / N - a lies in their convex hull, tested on
    # the hull's support in SEAT_DIRS directions (a circumscribed polygon:
    # 0.5 % wide of a round seat's circle at 32).
    f = to_f32(F / N - a)
    af = to_f32(a)
    e1 = wp.normalize(wp.cross(af, wp.vec3(1.0, 0.0, 0.0)))
    if wp.abs(af[0]) > float(0.9):
        e1 = wp.normalize(wp.cross(af, wp.vec3(0.0, 1.0, 0.0)))
    e2 = wp.cross(af, e1)
    smax = vec_dirs()
    # the directions' cosines and sines, once (rung 2.3: evaluated per face
    # inside the loop below, 2 x 32 per rim face, they made this one
    # thread - a stuck bead on a 64-gon rim, 256 faces - 1.8 ms a call;
    # the values are the same, computed the same way)
    dc = vec_dirs()
    ds = vec_dirs()
    for j in range(SEAT_DIRS):
        smax[j] = float(-1.0e30)
        th = float(2.0 * math.pi) * float(j) / float(SEAT_DIRS)
        dc[j] = wp.cos(th)
        ds[j] = wp.sin(th)
    muf = wp.float32(mu)
    query2 = wp.mesh_query_aabb(mesh_id, p32 - hv, p32 + hv)
    k2 = int(0)
    while wp.mesh_query_aabb_next(query2, k2):
        dist2, dn2, ft2, tc2 = seat_hit(p32, mesh_id, k2, fpn, face_off[b])
        if dist2 <= lim and tc2 == 1:
            ca = wp.dot(dn2, af)
            if ca > float(0.1):
                pk = dn2 / ca - af
                x1 = wp.dot(pk, e1)
                x2 = wp.dot(pk, e2)
                rho = muf / (ca * ca)
                for j in range(SEAT_DIRS):
                    smax[j] = wp.max(smax[j], x1 * dc[j] + x2 * ds[j] + rho)
    f1 = wp.dot(f, e1)
    f2 = wp.dot(f, e2)
    for j in range(SEAT_DIRS):
        if f1 * dc[j] + f2 * ds[j] > smax[j]:
            return 0
    return 1


# ---------------------------------------------------------------------------
# Wraps (rung 4.1): a segment measured round the sharp feature its chord cuts
# ---------------------------------------------------------------------------
@wp.func
def wrap_end(u: f64, r: f64, w: f64):
    """(E, dE/du) for a wrap's end a height u off its offset surface
    (wrap_geom): E the end's leg less the arc it saves, t - r acos(r / rho)
    at rho = r + u (t = sqrt(rho^2 - r^2)), its slope t / rho.  Within the
    band |u| < w, the quadratic A u^2 + B with E's value and slope at w; for
    u <= -w (inside the surface) mirrored, E(r + |u|).

    Why: exact, E ~ (2 sqrt2 / 3) u^1.5 / sqrt r, whose slope sqrt(2u / r)
    is continuous but not Lipschitz at the surface - and the Newton passes
    on a square-root law oscillate (x -> -x) instead of converging: two
    particles on rung 1.4's lip arc at 0.3 mm held a 0.4-1.4 N imbalance
    across their segment for substeps until the cord tore.  Flat inside the
    surface left a particle's depth a null direction of the solve (one
    sank 0.4 um).  A smoothing of the radius instead (rho -> r + s(u))
    made the length concave near the band's edge - a negative stiffness of
    ~-7e4 T N/m against a particle's 3 N/m of m / dt^2, which held a
    segment stretched (the design record, rung 4.1).  This quadratic is
    convex, C1 and Lipschitz; it is exact beyond the band and short of E by
    at most B ~ E(w) / 4 within it - 0.17 nm at w = r / 4000 = 45 nm on a
    0.18 mm cord (E(w) itself grows as w^1.5: 0.48 um at 3.6 um, which is
    why the band is so narrow)."""
    a = wp.abs(u)
    if a >= w:
        rho = r + a
        t = wp.sqrt(rho * rho - r * r)
        d = t / rho
        if u < f64(0.0):
            d = -d
        return t - r * wp.acos(r / rho), d
    rw = r + w
    tw = wp.sqrt(rw * rw - r * r)
    Ew = tw - r * wp.acos(r / rw)
    dw = tw / rw
    A = dw / (f64(2.0) * w)
    return A * u * u + (Ew - dw * w * f64(0.5)), f64(2.0) * A * u


@wp.func
def wrap_geom(xa: vec3d, xb: vec3d, o: vec3d, e0: vec3d, m0: vec3d, r: f64):
    """The length of a cord of radius r from xa to xb taut round a sharp
    feature (world frame): an edge - the line through o along the unit e0
    - or, with e0 zero, a vertex at o; m0 unused by the geometry (k_wrap_
    detect keeps the edge's extent there for seg_slot; the wrap goes the
    short way round the axis, which for two ends outside a convex feature
    is its outside).
    The cord's centre wraps the feature
    on its offset surface, a cylinder (a sphere) of radius r: tangent from
    each end to that surface, round it, and - for an edge - developed
    along it, so the length is sqrt(l2^2 + dz^2), l2 the taut length in
    the plane across the edge and dz the ends' separation along it (the
    tangent planes and the cylinder unroll into one plane, where the taut
    cord is straight).  A vertex wraps in the plane through it and both
    ends (a great circle).

    Returns (active, length, ga, gb, point, alpha): ga and gb the
    gradients of the length with respect to xa and xb - the unit vectors
    from each end's tangent point back to the end, so the cord pulls each
    end along -g, toward the feature, as a taut cord does along its own
    line - the point on the feature its pressure acts through (the
    resultant of a cord's pressure on a cylinder passes through the axis),
    and the angle wrapped.  Inactive (0) where the chord clears the offset
    surface (alpha <= 0: the segment is its chord, and the wrap's length
    and gradients meet the chord's there).  Where an end lies inside the offset surface
    (rho < r) it is taken on it: its leg is empty, its gradient along the
    surface."""
    zero = vec3d()
    e = e0
    pa = xa - o
    pb = xb - o
    if wp.length(e0) < f64(0.5):
        cr = wp.cross(pa, pb)
        lc = wp.length(cr)
        if lc <= f64(1.0e-30):
            return int(0), f64(0.0), zero, zero, zero, f64(0.0)
        e = cr / lc
    za = wp.dot(e, pa)
    zb = wp.dot(e, pb)
    qa = pa - e * za
    qb = pb - e * zb
    ra0 = wp.length(qa)
    rb0 = wp.length(qb)
    if ra0 <= f64(0.0) or rb0 <= f64(0.0):
        return int(0), f64(0.0), zero, zero, zero, f64(0.0)
    # the angle between the ends about the axis, the short way round (the
    # exterior: both ends lie outside a convex feature's material, whose
    # wedge is less than 180 deg), and its sense - a from b counter-
    # clockwise about e (sg = +1) or clockwise.  Not measured from m: the
    # feature's outward direction is the detection's, at the substep's
    # start, and a particle riding the arc crosses it within the substep -
    # a test of "the ends either side of m" switched a wrap off with alpha
    # > 0, a jump of the length (the design record, rung 4.1).
    cz = wp.dot(e, wp.cross(qa, qb))
    phi = wp.atan2(wp.abs(cz), wp.dot(qa, qb))
    if phi <= f64(0.0):
        return int(0), f64(0.0), zero, zero, zero, f64(0.0)
    sg = f64(1.0)
    if cz < f64(0.0):
        sg = f64(-1.0)
    # Active where the chord cuts the offset surface (alpha > 0, exact; an
    # end inside the surface has no tangent and wraps from where it is)
    al = phi - wp.acos(wp.min(r / wp.max(ra0, r), f64(1.0))) - wp.acos(wp.min(r / wp.max(rb0, r), f64(1.0)))
    if al <= f64(0.0):
        return int(0), f64(0.0), zero, zero, zero, f64(0.0)
    # the taut length across the edge: the arc over the whole angle between
    # the ends, plus each end's leg less the arc it saves (wrap_end,
    # smoothed within WRAP_BAND r of the surface)
    Ea, dEa = wrap_end(ra0 - r, r, r * WRAP_BAND)
    Eb, dEb = wrap_end(rb0 - r, r, r * WRAP_BAND)
    l2 = r * phi + Ea + Eb
    dz = zb - za
    L = wp.sqrt(l2 * l2 + dz * dz)
    # each end's in-plane gradient: from its tangent point to the end,
    # (t / rho) u - s (r / rho) (e x u), s the sense the wrap leaves it in
    # (+1: toward increasing angle about e); continuous to -s (e x u), the
    # surface's tangent, as the end reaches the surface (t -> 0)
    ua = qa / ra0
    sa = sg
    ga2 = ua * dEa - wp.cross(e, ua) * (sa * r / ra0)
    ub = qb / rb0
    sb = -sg
    gb2 = ub * dEb - wp.cross(e, ub) * (sb * r / rb0)
    ga = ga2 * (l2 / L) - e * (dz / L)
    gb = gb2 * (l2 / L) + e * (dz / L)
    pt = o + e * ((za + zb) * f64(0.5))
    return int(1), L, ga, gb, pt, al


@wp.func
def slot_geom_plain(j: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                    wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
                    X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """wrap_geom for candidate slot j (k_wrap_detect's) round its own edge's
    line (or vertex), the feature taken from its body's frame to the world;
    inactive if the slot is empty.  seg_slot ranks the candidates by this."""
    zero = vec3d()
    b = wrap_b[j]
    if b < 0:
        return int(0), f64(0.0), zero, zero, zero, f64(0.0)
    o = body_point(X[b], Q[b], wrap_o[j])
    e = wp.quat_rotate(Q[b], wrap_e[j])
    return wrap_geom(xa, xb, o, e, vec3d(), r)


# The tessellated rim (rung 4.3c).  A sharp edge of the part that is CURVED
# along its length - the rim where A's 0.8 mm radial top hole meets its
# bore, a saddle curve - is meshed as a chain of short straight edges (25 um
# on A's hole), each turning a few degrees from the last (3.6 - 4 deg
# there).  Measured round the deepest of their lines (seg_slot), a cord
# crossing the rim at the bottom of the hole sits in a V: the two edges
# either side of the bottom vertex rise away from it, and the length has a
# kink across the cord there - the force sideways jumps from +T alpha
# sin(delta / 2) to - as the cord crosses, with nothing in the Newton
# passes' matrix to see it coming.  A cord SLIDING through the hole has no
# sideways static friction (Coulomb acts on the resultant slip), so on the
# full tackle the drawn strand rattled across the bottom vertex of every
# column's hole: 1 - 2 um sideways with alternating 0.2 - 0.4 m/s every
# substep, a limit cycle of ~4 substeps, the wrapped segments' tension
# jumping 0.3 - 1.3 N a substep on 1 - 2.4 N cord (rung 4.3c's diagnosis,
# out/rung4.3c2/trace.py).  The CAD rim is smooth, with the curvature the
# chain approximates (turn / edge length), and so is what a real cord
# lies on.  So a candidate edge whose rim neighbours are known
# (rim_neighbours: the sharp edge at each end continuing it within
# WRAP_MIN_TURN_DEG) is measured round the deepest TANGENT LINE of the
# rim's C1 interpolant: at each end a quadratic Bezier from the edge's
# midpoint to its neighbour's, its control point the shared vertex - the
# parabola tangent to both edges at their midpoints, off the chain by at
# most a quarter of the edge times the turn (0.4 um on A's hole: inside
# the mesh's own 0.5 um deflection from the CAD).  The length is the max
# over the curve's tangent lines (u in [0, 1] of each Bezier, and the edge's
# own line, which is each Bezier's end tangent): where the curve is a
# valley seen from the cord (a hole's rim from inside the hole - every
# other tangent line runs outside the curve, shallower) that is the
# length round the curve itself where the cord crosses it, and by the
# envelope theorem its gradient is the plain wrap's round the optimal
# line - C1 across the vertex, with the sideways stiffness the curvature
# gives (seg_hessian adds it).  Where the curve is a ridge (a post's rim
# seen from outside) the optimum is a Bezier's end and the answer is the
# plain max, as before.  RIM_NEWTON fixed Newton steps find the optimum
# (deterministic); RIM_ETA is the step of the finite differences
# in u that the Newton steps and seg_hessian's envelope term use.
RIM_NEWTON = 6
RIM_ETA = wp.constant(f64(1e-3))
RIM_MIN_TURN = 1e-6         # rad: collinear neighbours are one line (same_feature), nothing to smooth


@wp.func
def rim_curve(m: mat44d, o: vec3d, e: vec3d, side: int, u: f64):
    """Point and unit tangent (body frame) at parameter u of the rim's
    interpolant at one end of a candidate edge (o, unit e, its length and
    neighbours in m: row 0 (length, has the start's neighbour, has the
    end's), rows 1 and 2 the neighbours' far vertices): side 0 the quadratic
    Bezier from the start's neighbour's midpoint, through control point o,
    to this edge's midpoint; side 1 from this edge's midpoint, through its
    end, to the end's neighbour's midpoint."""
    le = m[0, 0]
    mid = o + e * (le * f64(0.5))
    p0 = mid
    c = o + e * le
    p2 = (c + wp.vec3d(m[2, 0], m[2, 1], m[2, 2])) * f64(0.5)
    if side == 0:
        p0 = (o + wp.vec3d(m[1, 0], m[1, 1], m[1, 2])) * f64(0.5)
        c = o
        p2 = mid
    w = f64(1.0) - u
    B = p0 * (w * w) + c * (f64(2.0) * u * w) + p2 * (u * u)
    T = (c - p0) * w + (p2 - c) * u
    return B, wp.normalize(T)


@wp.func
def rim_length(xa: vec3d, xb: vec3d, m: mat44d, o: vec3d, e: vec3d, side: int, u: f64, b: int,
               X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd), r: f64):
    """The segment's length measured round the tangent line of the rim's
    interpolant at u (rim_curve): the wrap's where it wraps, the chord's
    where it clears it (continuous at alpha -> 0)."""
    Bl, Tl = rim_curve(m, o, e, side, u)
    wa, Lw, ga, gb, pw, al = wrap_geom(xa, xb, body_point(X[b], Q[b], Bl), wp.quat_rotate(Q[b], Tl), vec3d(), r)
    if wa == 0:
        return wp.length(xb - xa)
    return Lw


@wp.func
def rim_slot(j: int, wrap_m: wp.array(dtype=mat44d)):
    """1 if candidate slot j is an edge of a tessellated rim (it has a rim
    neighbour at either end: slot_line smooths it), else 0 - and then every
    caller takes the plain path, the arithmetic of rung 4.1 as it was."""
    m = wrap_m[j]
    if m[0, 1] > f64(0.5) or m[0, 2] > f64(0.5):
        return 1
    return 0


@wp.func
def slot_line(j: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
              wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
              X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd), search: int):
    """The line (world: a point, a unit direction - zero for a vertex)
    segment (xa, xb) is measured round for candidate slot j: its own edge's,
    or on a tessellated rim the deepest tangent line of the rim's
    interpolant (above: "The tessellated rim"); and which (side 0 / 1 of
    the edge, the curve parameter u; side -1 for the edge's own line).
    The search runs in k_rim_lines (search 1), once a segment per refresh;
    every other caller (search 0) reads the line it left in the slot."""
    b = wrap_b[j]
    if b < 0:
        return vec3d(), vec3d(), int(-1), f64(0.0)
    ol = wrap_o[j]
    el = wrap_e[j]
    m = wrap_m[j]
    o = body_point(X[b], Q[b], ol)
    e = wp.quat_rotate(Q[b], el)
    best_side = int(-1)
    best_u = f64(0.0)
    if m[0, 1] < f64(0.5) and m[0, 2] < f64(0.5):
        return o, e, best_side, best_u
    if search == 0 and m[3, 2] > f64(0.5):
        # the tangent line k_rim_lines found for this segment at the last
        # refresh (row 3: side, u, valid): measured round it or round the
        # edge's own line, whichever is longer here - a fixed max of two
        # lines, so smooth in the particles between refreshes
        cs = int(m[3, 0])
        if cs >= 0:
            wa0, L0, ga0, gb0, pw0, al0 = wrap_geom(xa, xb, o, e, vec3d(), r)
            f0 = wp.length(xb - xa)
            if wa0 != 0:
                f0 = L0
            if rim_length(xa, xb, m, ol, el, cs, m[3, 1], b, X, Q, r) > f0:
                Bc, Tc = rim_curve(m, ol, el, cs, m[3, 1])
                return body_point(X[b], Q[b], Bc), wp.quat_rotate(Q[b], Tc), cs, m[3, 1]
        return o, e, best_side, best_u
    wa, Lw, ga, gb, pw, al = wrap_geom(xa, xb, o, e, vec3d(), r)
    best = wp.length(xb - xa)
    if wa != 0:
        best = Lw
    else:
        # a chord clear of the edge's line by more than the interpolant
        # can stand off it (a quarter of either edge, by its 10 deg turn at
        # most) wraps none of the tangent lines either
        le0 = m[0, 0]
        reach = r + f64(0.25) * le0
        for side in range(2):
            if m[0, 1 + side] > f64(0.5):
                pn = wp.vec3d(m[1 + side, 0], m[1 + side, 1], m[1 + side, 2])
                reach = wp.max(reach, r + f64(0.25) * wp.length(pn - ol) + f64(0.25) * le0)
        pa = xa - o
        dd = xb - xa
        # the chord's least distance to the line (o, e)
        w = dd - e * wp.dot(e, dd)
        ww = wp.dot(w, w)
        tq = f64(0.0)
        if ww > f64(0.0):
            tq = wp.clamp(-wp.dot(pa - e * wp.dot(e, pa), w) / ww, f64(0.0), f64(1.0))
        q = pa + dd * tq
        if wp.length(q - e * wp.dot(e, q)) > reach:
            return o, e, best_side, best_u
    # each end's interpolant: its tangent lines run from this edge's own
    # (the Bezier's end at this edge's midpoint: u = 1 on side 0, u = 0 on
    # side 1) to the neighbour's.  Where the length does not grow moving
    # off this edge's own line into the curve, the optimum is not inside
    # it (the side the cord does not cross, in a valley; a ridge's whole
    # curve) and the edge's own line stands; else safeguarded Newton steps
    # in u on central differences (RIM_ETA), a fixed count.
    h = RIM_ETA
    for side in range(2):
        if m[0, 1 + side] < f64(0.5):
            continue
        u0 = f64(1.0)
        sgn = f64(-1.0)
        if side == 1:
            u0 = f64(0.0)
            sgn = f64(1.0)
        us = u0 + sgn * h
        fs = rim_length(xa, xb, m, ol, el, side, us, b, X, Q, r)
        if fs <= best:
            continue
        for it in range(RIM_NEWTON):
            up = wp.min(us + h, f64(1.0))
            um = wp.max(us - h, f64(0.0))
            fp = rim_length(xa, xb, m, ol, el, side, up, b, X, Q, r)
            fm = rim_length(xa, xb, m, ol, el, side, um, b, X, Q, r)
            gd = (fp - fm) / (up - um)
            cv = (fp - f64(2.0) * fs + fm) / (h * h)
            step = f64(0.25) * sgn
            if gd < f64(0.0):
                step = f64(-0.25)
            else:
                step = f64(0.25)
            if cv < f64(0.0):
                step = wp.clamp(-gd / cv, f64(-0.5), f64(0.5))
            un = wp.clamp(us + step, f64(0.0), f64(1.0))
            fn = rim_length(xa, xb, m, ol, el, side, un, b, X, Q, r)
            if fn > fs:
                us = un
                fs = fn
        if fs > best:
            best = fs
            best_side = side
            best_u = us
    if best_side < 0:
        return o, e, best_side, best_u
    Bl, Tl = rim_curve(m, ol, el, best_side, best_u)
    return body_point(X[b], Q[b], Bl), wp.quat_rotate(Q[b], Tl), best_side, best_u


@wp.func
def slot_geom(j: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
              wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
              X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """wrap_geom for candidate slot j round the line slot_line gives (its
    edge's own, or the tessellated rim's deepest tangent); inactive if the
    slot is empty."""
    if rim_slot(j, wrap_m) == 0:
        return slot_geom_plain(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    o, e, side, u = slot_line(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q, 0)
    return wrap_geom(xa, xb, o, e, vec3d(), r)


# How deep inside an edge line's cord-radius cylinder (a fraction of the
# radius) a segment's end may lie beyond the edge's own extent before the
# edge is a phantom for it (slot_crosses, rung 4.4b).
PHANTOM_DEPTH = wp.constant(f64(0.1))


@wp.func
def slot_crosses(j: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                 wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
                 X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """1 if candidate slot j's feature is one segment (xa, xb) can wrap: a
    vertex, or an edge whose wrap point lies within the edge, give or take
    a cord radius, and neither of whose ends lies deep inside the line's
    cylinder beyond the edge's ends.  An edge's line runs on past its ends,
    and far from them it can cross a segment's chord where there is no
    material at all (a phantom wrap); 0 for an empty slot."""
    b = wrap_b[j]
    if b < 0:
        return 0
    le = wrap_m[j][0, 0]
    if le > f64(0.0):
        ow = body_point(X[b], Q[b], wrap_o[j])
        ew = wp.quat_rotate(Q[b], wrap_e[j])
        za = wp.dot(ew, xa - ow)
        zb = wp.dot(ew, xb - ow)
        sw = f64(0.5) * (za + zb)
        if sw < -r or sw > le + r:
            return 0
        # an end deep inside the line's cylinder of radius r where the line
        # runs past the edge (rung 4.4b): there is no edge there, and
        # wrap_geom, which takes an end inside the cylinder as on it, is
        # not continuous with the chord as such an end's wrap switches on -
        # a slack string beside the skirt's bottom rim, its end 110 um
        # inside the cylinder 284 um past the edge's end, read 76 um longer
        # than its chord at the first Newton pass.  A cord riding an edge's
        # arc sinks only fractions of a micron into it (wrap_end).
        deep = r * (f64(1.0) - PHANTOM_DEPTH)
        if (za < f64(0.0) or za > le) and wp.length((xa - ow) - ew * za) < deep:
            return 0
        if (zb < f64(0.0) or zb > le) and wp.length((xb - ow) - ew * zb) < deep:
            return 0
    return 1


@wp.func
def seg_slot(i: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
             wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
             X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """The slot of segment i's candidate features (k_wrap_detect: up to
    WRAP_K, slots i WRAP_K ...) the segment is measured round at (xa, xb):
    the active one whose wrap is LONGEST - the cord must clear every
    feature, and round the deepest cut it clears the others too (exactly
    so round a hole's rim, whose edges' lines run outside the rim on either
    side of their own edge: see "Wraps" in the module docstring) - or the
    first slot if none is active (the segment is then its chord).  Chosen
    by the exact length at the iterate, never by the samples, so the
    segment's length is the max of continuous functions: continuous as the
    cord moves from one edge of a tessellated rim to the next."""
    j0 = i * WRAP_K
    best = j0
    best_L = f64(-1.0)
    for k in range(WRAP_K):
        j = j0 + k
        b = wrap_b[j]
        if b < 0:
            continue
        # an edge counts only where the cord crosses it (slot_crosses)
        if slot_crosses(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q) == 0:
            continue
        wa, Lw, ga, gb, pw, al = slot_geom_plain(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
        if wa != 0 and Lw > best_L:
            best_L = Lw
            best = j
    return best


@wp.func
def seg_wrap(i: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
             wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
             X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """Segment i (particles at xa, xb) round the feature of its candidates
    it is measured round there (seg_slot), its body at pose (X, Q):
    wrap_geom's answer; inactive if it has none."""
    j = seg_slot(i, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    # seg_slot falls back to the first slot when no candidate is active
    # and crossed; a phantom there must not wrap either (rung 4.4b: a
    # slack blade string's segment beside the skirt's bottom rim, one end
    # 83 um from the line of a rim edge it lay 0.3 mm beyond the end of -
    # 450 um clear of the part - read 3.8 um shorter than its chord as the
    # wrap switched on, and the Newton passes threw the string at 100 m/s)
    if slot_crosses(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q) == 0:
        zero = vec3d()
        return int(0), f64(0.0), zero, zero, zero, f64(0.0)
    return slot_geom(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)


@wp.func
def wrap_grads(xa: vec3d, xb: vec3d, o: vec3d, e: vec3d, m: vec3d, r: f64):
    """The length's gradients at (xa, xb): round the feature where it wraps
    it, along the chord where it does not (the wrap's length and gradients
    are continuous where it opens: alpha -> 0 is the chord)."""
    wa, Lw, ga, gb, pw, al = wrap_geom(xa, xb, o, e, m, r)
    if wa == 0:
        n = wp.normalize(xb - xa)
        return -n, n
    return ga, gb


@wp.func
def wrap_hessian(xa: vec3d, xb: vec3d, o: vec3d, e: vec3d, m: vec3d, r: f64):
    """The wrapped length's second derivatives (Haa, Hab, Hbb: d2L / dxa
    dxa, dxa dxb, dxb dxb), by central differences of wrap_grads at a
    hundredth of the cord's radius, symmetrised.  This is the wrap's
    geometric stiffness (T H): what turns an end's pull as the end moves.
    The chord's is (I - n n^T) / L; a wrap's is (I - u u^T) / t in the
    plane across the edge, t the end's straight leg to its tangent point,
    which a particle near the edge makes short - 1e5 N/m at 1 N on a 10 um
    leg against the 3 N/m a 0.3 mm particle of 0.36 mm cord takes at
    0.1 ms (m / dt^2).  With the chord's in its place the solve was
    explicit in the stiffest direction it has, and a particle hovering
    over rung 1.4's lip at 0.3 mm chattered on and off it within 2 ms and
    tore through (the design record, rung 4.1)."""
    h = r * WRAP_BAND * f64(0.25)
    Haa = mat33d()
    Hab = mat33d()
    Hba = mat33d()
    Hbb = mat33d()
    for k in range(3):
        ek = vec3d()
        ek[k] = f64(1.0)
        a1, b1 = wrap_grads(xa + ek * h, xb, o, e, m, r)
        a0, b0 = wrap_grads(xa - ek * h, xb, o, e, m, r)
        c1, d1 = wrap_grads(xa, xb + ek * h, o, e, m, r)
        c0, d0 = wrap_grads(xa, xb - ek * h, o, e, m, r)
        Haa = Haa + wp.outer((a1 - a0) / (f64(2.0) * h), ek)
        Hba = Hba + wp.outer((b1 - b0) / (f64(2.0) * h), ek)
        Hab = Hab + wp.outer((c1 - c0) / (f64(2.0) * h), ek)
        Hbb = Hbb + wp.outer((d1 - d0) / (f64(2.0) * h), ek)
    Haa = (Haa + wp.transpose(Haa)) * f64(0.5)
    Hbb = (Hbb + wp.transpose(Hbb)) * f64(0.5)
    Hab = (Hab + wp.transpose(Hba)) * f64(0.5)
    return Haa, Hab, Hbb


@wp.func
def wrap_secant(xa: vec3d, xb: vec3d, o: vec3d, e0: vec3d, r: f64):
    """The radial stiffening of each end of a wrap (wrap_hessian adds it):
    (E'(u) / u - E''(u)) (l2 / L) u_hat u_hat^T where it is positive, u the
    end's height off the offset surface, E its term of the length
    (wrap_end), u_hat its radial direction.

    Why: E grows as |u|^1.5 off the surface, and Newton on |u|^1.5 is
    x -> x - f' / f'' = -x - it swings between the two sides for ever: the
    passes left a particle riding rung 1.4's lip arc 2 um off it, or deep in
    it, whatever their count.  With the secant E'(u) / u in place of E'' a
    radial pull onto the surface converges in one step; elsewhere it at
    most doubles a stiffness (2 E'' for |u|^1.5), which changes how the
    passes converge, not where.  Within the band E is quadratic and the two
    agree (no change)."""
    e = e0
    pa = xa - o
    pb = xb - o
    zero = mat33d()
    if wp.length(e0) < f64(0.5):
        cr = wp.cross(pa, pb)
        lc = wp.length(cr)
        if lc <= f64(1.0e-30):
            return zero, zero
        e = cr / lc
    wa, Lw, ga, gb, pw, al = wrap_geom(xa, xb, o, e0, vec3d(), r)
    if wa == 0:
        return zero, zero
    qa = pa - e * wp.dot(e, pa)
    qb = pb - e * wp.dot(e, pb)
    # l2 / L: the in-plane share of the developed length
    Ea, dEa = wrap_end(wp.length(qa) - r, r, r * WRAP_BAND)
    Eb, dEb = wrap_end(wp.length(qb) - r, r, r * WRAP_BAND)
    dz = wp.dot(e, pb) - wp.dot(e, pa)
    l2 = wp.sqrt(wp.max(Lw * Lw - dz * dz, f64(0.0)))
    k = l2 / Lw
    Sa = wrap_secant_end(qa, r) * k
    Sb = wrap_secant_end(qb, r) * k
    return Sa, Sb


@wp.func
def wrap_secant_end(q: vec3d, r: f64):
    """wrap_secant for one end, its in-plane offset q from the axis."""
    rho = wp.length(q)
    u = rho - r
    w = r * WRAP_BAND
    if wp.abs(u) <= w:
        return mat33d()
    E, dE = wrap_end(u, r, w)
    rr = r + wp.abs(u)
    t = wp.sqrt(rr * rr - r * r)
    d2 = r * r / (rr * rr * t)
    extra = dE / u - d2
    if extra <= f64(0.0):
        return mat33d()
    uh = q / rho
    return wp.outer(uh, uh) * extra


@wp.func
def rim_envelope(xa: vec3d, xb: vec3d, j: int, side: int, u: f64, wrap_b: wp.array(dtype=int),
                 wrap_o: wp.array(dtype=vec3d), wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d),
                 r: f64, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """The envelope's share of a rim wrap's Hessian (slot_line's tangent
    line at u, interior to its Bezier): the length is max over u of L(x, u),
    so d2/dx2 = L_xx + L_xu L_ux / |L_uu| at the optimum - the sideways
    stiffness the rim's curvature gives, which a fixed line has not (along
    its own edge a line's wrap does not lengthen).  L_xu and L_uu by central
    differences in u (RIM_ETA); zero where L_uu is not negative (not a
    maximum: the optimum is a Bezier's end, a line of the chain)."""
    z = mat33d()
    b = wrap_b[j]
    h = RIM_ETA
    if side < 0 or u < f64(2.0) * h or u > f64(1.0) - f64(2.0) * h:
        return z, z, z
    m = wrap_m[j]
    ol = wrap_o[j]
    el = wrap_e[j]
    B1, T1 = rim_curve(m, ol, el, side, u + h)
    B0, T0 = rim_curve(m, ol, el, side, u - h)
    Bm, Tm = rim_curve(m, ol, el, side, u)
    w1, L1, ga1, gb1, p1, a1 = wrap_geom(xa, xb, body_point(X[b], Q[b], B1), wp.quat_rotate(Q[b], T1), vec3d(), r)
    w0, L0, ga0, gb0, p0, a0 = wrap_geom(xa, xb, body_point(X[b], Q[b], B0), wp.quat_rotate(Q[b], T0), vec3d(), r)
    wm, Lm, gam, gbm, pm, am = wrap_geom(xa, xb, body_point(X[b], Q[b], Bm), wp.quat_rotate(Q[b], Tm), vec3d(), r)
    if w1 == 0 or w0 == 0 or wm == 0:
        return z, z, z
    Luu = (L1 - f64(2.0) * Lm + L0) / (h * h)
    if Luu >= f64(0.0):
        return z, z, z
    da = (ga1 - ga0) / (f64(2.0) * h)
    db = (gb1 - gb0) / (f64(2.0) * h)
    k = f64(-1.0) / Luu
    return wp.outer(da, da) * k, wp.outer(da, db) * k, wp.outer(db, db) * k


@wp.func
def seg_hessian(i: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
                X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """wrap_hessian for segment i's feature (seg_slot's at xa, xb, round
    slot_line's line), its body at (X, Q), with each end's radial secant
    stiffening (wrap_secant) and, round a tessellated rim's tangent line,
    the envelope's sideways term (rim_envelope)."""
    j = seg_slot(i, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    if rim_slot(j, wrap_m) == 0:
        b = wrap_b[j]
        o0 = body_point(X[b], Q[b], wrap_o[j])
        e0 = wp.quat_rotate(Q[b], wrap_e[j])
        Haa0, Hab0, Hbb0 = wrap_hessian(xa, xb, o0, e0, vec3d(), r)
        Sa0, Sb0 = wrap_secant(xa, xb, o0, e0, r)
        return Haa0 + Sa0, Hab0, Hbb0 + Sb0
    o, e, side, u = slot_line(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q, 0)
    Haa, Hab, Hbb = wrap_hessian(xa, xb, o, e, vec3d(), r)
    Sa, Sb = wrap_secant(xa, xb, o, e, r)
    if side >= 0:
        Ea, Eab, Eb = rim_envelope(xa, xb, j, side, u, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
        Haa = Haa + Ea
        Hab = Hab + Eab
        Hbb = Hbb + Eb
    return Haa + Sa, Hab, Hbb + Sb


@wp.func
def seg_hessian_plain(i: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                      wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
                      X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """wrap_hessian for segment i's feature (round slot_line's line) without
    the secant stiffening: the bending-rate damping's (a damping is a force;
    the secant is only a Newton step's Jacobian, and as a damping
    coefficient it pushed a particle on the arc 2 um off it)."""
    j = seg_slot(i, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    if rim_slot(j, wrap_m) == 0:
        b = wrap_b[j]
        return wrap_hessian(xa, xb, body_point(X[b], Q[b], wrap_o[j]), wp.quat_rotate(Q[b], wrap_e[j]), vec3d(), r)
    o, e, side, u = slot_line(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q, 0)
    return wrap_hessian(xa, xb, o, e, vec3d(), r)


@wp.func
def wrap_radius(i: int, rad: wp.array(dtype=f64)):
    """The cord's radius over segment i: the smaller of its particles' (a
    knot bead's radius is its own, not the cord's)."""
    return wp.min(rad[i], rad[i + 1])


@wp.func
def is_bead(i: int, rad: wp.array(dtype=f64)):
    """1 if particle i is bigger than a neighbour along the particle array
    (a knot's bead, rung 4.4a).  A bead is never left to the wraps
    (wrap_owned): its wraps are at the cord's radius (wrap_radius), so it is
    never on a wrap's cylinder, and its own contact - a bead seated on a
    hole's sharp rim - is what holds it.  Left to the wraps (as it was to
    rung 4.3c) a bead seated on the tip's hole rim was held by nothing: on
    r4 every string's bead starts 0.19 um inside the own_depth band, the
    snug strings lost their 27.6 mN within 15 us and their beads flailed at
    0.05 - 0.14 m/s, landing at 18 - 20 N a time (the design record, rung
    4.4a; test_4_4a_bead).  A particle's neighbour in the array may be
    another cable's first or last (a cord particle as well, or a bead,
    which is larger: neither makes a cord particle a bead)."""
    m = rad[i]
    if i > 0:
        m = wp.min(m, rad[i - 1])
    if i + 1 < rad.shape[0]:
        m = wp.min(m, rad[i + 1])
    if rad[i] > m:
        return 1
    return 0


@wp.func
def sharp_clear(sharp: wp.uint64, pl: vec3d, reach: f64):
    """1 if no face of a body's SHARP-FACE mesh (Solver._build_bodies: the
    faces with a wrap feature, an edge or vertex turning at least
    WRAP_MIN_TURN) lies within reach of body-frame point pl - or the body
    has none (sharp 0) - so a full-mesh query at that reach whose answer
    counts only if its face has a wrap feature (k_wrap_detect's samples,
    wrap_owned) can be skipped: its answer would be discarded.  Rung G.3t:
    a query of a 300k-face body's BVH costs 40 - 130 us of one thread's
    latency on the RTX 3090 Ti (DRAM-bound traversal; out/g3t/mq.txt), and
    the substep's wrap tests made up to 66 of them per thread; the
    sharp-face meshes (~6 % of the faces of r4's guided A, B and C) are
    cheap to ask and say "nothing" for most particles.  Exact: the full
    query's face F has float32 distance < reach; were F a sharp face, the
    same triangle (the same float32 vertices, in the same order) is in the
    sharp mesh and its distance the same, below the prefilter's reach,
    widened by 1e-4 of it and 0.1 um against the BVH's float32 box
    rounding (~1e-9 m at r4's 25 mm) - so the prefilter never says clear
    where the full query would have counted."""
    if sharp == wp.uint64(0):
        return 1
    q = wp.mesh_query_point_no_sign(sharp, to_f32(pl), wp.float32(reach * f64(1.0001) + f64(1.0e-7)))
    if q.result:
        return 0
    return 1


@wp.func
def wrap_owned(pl: vec3d, b: int, face: int, sd: f64, r: f64, own_depth: f64, mverts: wp.array(dtype=vec3d),
               mfaces: wp.array(dtype=int), vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
               fpn: wp.array(dtype=vec3d), fturn: wp.array(dtype=f64)):
    """1 if a particle at pl (body b's frame; its nearest face `face`, at
    signed distance sd) leaves its contact with b to the wraps (rung 4.1):
    wraps on (own_depth >= 0), its nearest feature a sharp edge or vertex -
    one a segment would wrap (k_wrap_detect's test) - and no deeper inside
    the cord's offset than own_depth.

    Why: a wrap carries the cord's pressure on the feature to the body
    itself (k_wrap_forces), and a particle on the feature's arc is pulled
    only along it (its gradients are the surface's tangents), so its own
    contact carries nothing - and what it did instead was hold the particle
    to a tangent PLANE at its closest point (k_contact_catch), which a
    particle sliding round a 0.18 mm arc at 0.44 m/s (27 um a substep) left
    by s^2 / 2r = 2 um, off the cylinder, where the wrap's length grows as
    the 3/2 power of that: 33 nm for 0.6 um, 1 N on a 0.3 mm segment of
    1e4 N cord - the tension spiked at every catch and the cord tore
    through the lip within 0.27 s (the design record, rung 4.1).  Left to
    the wrap, the particle is pulled onto the cylinder from outside and
    feels nothing inside it (the length is flat there).  Deeper than
    own_depth (half the penetration target) the contact holds it again, as
    a backstop."""
    if own_depth < f64(0.0):
        return 0
    if r - sd > own_depth:
        return 0
    sd2, dirn2, cl2, feat = face_feature(pl, b, face, mverts, mfaces, vert_off, face_off, fpn)
    if feat == 0:
        return 0
    if fturn[6 * (face_off[b] + face) + feat - 1] < WRAP_MIN_TURN:
        return 0
    return 1


@wp.func
def guided_wrap_owned(i: int, pl: vec3d, b: int, r: f64, reach: f64, own_depth: f64, rad: wp.array(dtype=f64),
                      mesh: wp.array(dtype=wp.uint64), mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                      vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                      fturn: wp.array(dtype=f64), sharp: wp.array(dtype=wp.uint64)):
    """wrap_owned for a particle near a GUIDED body (rung G.2): the body's
    wraps are on its sharp edges only (guided_turns), and a particle whose
    nearest mesh feature is one of them is left to the wraps exactly as on
    the mesh path - the same mesh query, the same test - so the guides
    answer every contact but the ones a wrap carries.  0 with wraps off
    (own_depth < 0) or for a bead (is_bead: its own contact seats it)."""
    if own_depth < f64(0.0):
        return 0
    if is_bead(i, rad) != 0:
        return 0
    # the sharp faces first (rung G.3t, sharp_clear): no wrap feature
    # within reach, nothing for the full query below to find
    if sharp_clear(sharp[b], pl, reach) != 0:
        return 0
    q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(reach))
    if not q.result:
        return 0
    sd, dirn, cl = face_distance(pl, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
    return wrap_owned(pl, b, q.face, sd, r, own_depth, mverts, mfaces, vert_off, face_off, fpn, fturn)


@wp.func
def same_feature(o1: vec3d, e1: vec3d, o2: vec3d, e2: vec3d):
    """1 if two candidate features of one body are the same for a wrap: two
    vertices at one point, or two edges on one line (k_wrap_detect)."""
    l1 = wp.length(e1)
    l2 = wp.length(e2)
    if l1 == f64(0.0) and l2 == f64(0.0):
        if wp.length(o2 - o1) < f64(1e-12):
            return 1
        return 0
    if l1 == f64(0.0) or l2 == f64(0.0):
        return 0
    if wp.abs(wp.dot(e1, e2)) < f64(1.0) - f64(1e-12):
        return 0
    w = o2 - o1
    if wp.length(w - e1 * wp.dot(w, e1)) < f64(1e-12):
        return 1
    return 0


@wp.kernel
def k_rim_lines(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d), dt: f64,
                theta: f64, use_iter: int, cable_of: wp.array(dtype=int), c_end: wp.array(dtype=int),
                rad: wp.array(dtype=f64), wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d),
                X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """Each segment's tangent line round a tessellated rim (slot_line's
    search: "The tessellated rim"), at the particles as they are (use_iter
    0) or at the passes' iterate, x + (v + theta dv) theta dt, as
    k_cable_relinearize takes it (1); left in row 3 of the slot the
    segment is measured round (side, u, valid), every other slot of the
    segment cleared.  One search a segment a refresh: run inside every
    length, gradient and Hessian the passes take, it made a substep 4 x
    slower (rung 4.3c)."""
    i = wp.tid()
    c = cable_of[i]
    j0 = i * WRAP_K
    for k in range(WRAP_K):
        mk = wrap_m[j0 + k]
        mk[3, 0] = f64(-1.0)
        mk[3, 1] = f64(0.0)
        mk[3, 2] = f64(0.0)
        wrap_m[j0 + k] = mk
    if i >= c_end[c] - 1:
        return
    if wrap_b[j0] < 0:
        return
    xa = x[i]
    xb = x[i + 1]
    if use_iter != 0:
        xa = x[i] + (v[i] + dv[i] * theta) * (theta * dt)
        xb = x[i + 1] + (v[i + 1] + dv[i + 1] * theta) * (theta * dt)
    r = wrap_radius(i, rad)
    j = seg_slot(i, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    if rim_slot(j, wrap_m) == 0:
        return
    o, e, side, u = slot_line(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q, 1)
    mj = wrap_m[j]
    mj[3, 0] = f64(side)
    mj[3, 1] = u
    mj[3, 2] = f64(1.0)
    wrap_m[j] = mj


@wp.kernel
def k_wrap_queries(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dt: f64,
                   cable_of: wp.array(dtype=int), c_end: wp.array(dtype=int),
                   rad: wp.array(dtype=f64), EA: wp.array(dtype=f64), nb: int,
                   X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                   mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), wrap_any: wp.array(dtype=int),
                   sharp: wp.array(dtype=wp.uint64), wq_face: wp.array(dtype=int)):
    """k_wrap_detect's mesh queries, one thread each (rung G.3t): segment i,
    pass p (the chord as it is / as it is headed), body b, sample k, at
    wq_face[((i 2 + p) nb + b) S + k] (S = WRAP_SAMPLES + 2) - the face the
    full mesh query at reach r WRAP_REACH returns, or -1 where it returns
    none or where k_wrap_detect would not ask (the same tests, the same
    arithmetic, in the same order: the segment's end and EA, the body's
    mesh and wrap features, its bounding sphere, sharp_clear).
    k_wrap_detect then reads the face where it made the query.  Why: one
    thread a segment made up to 2 x nb x S = 66 (r4's A-B-C) dependent
    BVH traversals of 300k-face meshes, 40 - 130 us each on the RTX 3090
    Ti, and the launch lasted as long as its slowest segment (6.4 ms of
    4.1's guided 31 ms substep, out/g3t); spread over threads they overlap.
    The queries are pure functions of the same inputs, so the faces - and
    everything k_wrap_detect makes of them - are the same to the bit."""
    tid = wp.tid()
    S = WRAP_SAMPLES + 2
    k = tid % S
    rest = tid // S
    b = rest % nb
    rest = rest // nb
    pass_ = rest % 2
    i = rest // 2
    wq_face[tid] = -1
    c = cable_of[i]
    if i >= c_end[c] - 1:
        return
    if EA[i] == f64(0.0):
        return
    if mesh[b] == wp.uint64(0):
        return
    if wrap_any[b] == 0:
        return
    r = wrap_radius(i, rad)
    xa = x[i] + v[i] * (dt * f64(pass_))
    d = x[i + 1] + v[i + 1] * (dt * f64(pass_)) - xa
    half = wp.length(d) * f64(0.5)
    mid = xa + d * f64(0.5)
    if wp.length(mid - X[b]) > bound[b] + half + r:
        return
    t = f64(0.5) - f64(0.5) * wp.cos(f64(3.141592653589793) * f64(k) / f64(WRAP_SAMPLES + 1))
    pl = body_local(X[b], Q[b], xa + d * t)
    if sharp_clear(sharp[b], pl, r * WRAP_REACH) != 0:
        return
    q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(r * WRAP_REACH))
    if q.result:
        wq_face[tid] = q.face


@wp.kernel
def k_wrap_detect(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dt: f64,
                  cable_of: wp.array(dtype=int), c_end: wp.array(dtype=int),
                  rad: wp.array(dtype=f64), EA: wp.array(dtype=f64), nb: int,
                  X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                  mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64),
                  mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                  vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                  fturn: wp.array(dtype=f64), wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                  wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), wrap_k: wp.array(dtype=f64),
                  wrap_sd: wp.array(dtype=f64), rim_nb: wp.array(dtype=int), wrap_any: wp.array(dtype=int),
                  wq_face: wp.array(dtype=int)):
    """Each segment's wrap candidates (SolverSettings.wrap, rung 4.1), from
    the particles at x and the bodies at (X, Q): the chord sampled at
    WRAP_SAMPLES points (Chebyshev nodes) against every body near it; of
    the samples whose nearest feature is an edge or a vertex turning by at
    least WRAP_MIN_TURN (fturn) and lies within WRAP_REACH cord radii, the
    WRAP_K nearest distinct ones are the segment's candidate features: each
    its body, a point on it and its direction (zero for a vertex) and the
    outward direction there (the nearest sample's), in the body's frame
    (k_wrap_share then joins its neighbours' and puts the one it wraps
    longest first).  The segment is measured round whichever candidate it
    wraps longest at the iterate (seg_slot).  Faces are skipped (a chord sagging into
    a flat or a concave corner is not wrapping anything), as are blunt
    features.  Whether the segment then wraps is wrap_geom's answer, alpha
    > 0, exact for the chord as it is - not this sampling's: a chord
    cutting the offset cylinder between two samples dips up to
    (gap / 2)^2 / 2r into it, 1.7 um at 0.3 mm, and its wrap is then 0.3
    um longer than the chord, 10 N on a 0.3 mm segment of 1e4 N cord - so
    a wrap that switched on or off by the samples jumped by that, and one
    that opens by alpha -> 0 is continuous."""
    i = wp.tid()
    c = cable_of[i]
    j0 = i * WRAP_K
    for k in range(WRAP_K):
        wrap_b[j0 + k] = -1
        wrap_sd[j0 + k] = f64(1e30)
    if i >= c_end[c] - 1:
        return
    if EA[i] == f64(0.0):
        return
    r = wrap_radius(i, rad)
    count = int(0)
    # the chord as it is and as it is headed (x + v dt): a particle that
    # rides onto the arc within the substep leaves a chord whose start lies
    # wholly in a face's region - its wrap missed for the substep, measured
    # as its chord 0.1 um short round a 0.15 rad cut, and found the next
    # (rung 4.1)
    for pass_ in range(2):
        xa = x[i] + v[i] * (dt * f64(pass_))
        d = x[i + 1] + v[i + 1] * (dt * f64(pass_)) - xa
        half = wp.length(d) * f64(0.5)
        mid = xa + d * f64(0.5)
        for b in range(nb):
            if mesh[b] == wp.uint64(0):
                continue
            # a body with no wrap feature (Body.wrap False, or no sharp
            # edge): every sample's feature would fail the fturn test
            # below, so skipping its mesh queries changes nothing - and on
            # r4 the drum's 274k-face mesh was 21.6 of 67.7 ms a substep
            # (rung 4.4a)
            if wrap_any[b] == 0:
                continue
            if wp.length(mid - X[b]) > bound[b] + half + r:
                continue
            for k in range(WRAP_SAMPLES + 2):
                # the Chebyshev nodes and both ends: an end on the arc lies in
                # the edge's own region while every interior sample of its chord
                # can lie past the face's normal - missed, the segment was its
                # chord, 0.2 um short round a 0.2 rad cut (rung 4.1)
                t = f64(0.5) - f64(0.5) * wp.cos(f64(3.141592653589793) * f64(k) / f64(WRAP_SAMPLES + 1))
                pl = body_local(X[b], Q[b], xa + d * t)
                # the mesh query's face, made by k_wrap_queries (rung
                # G.3t: -1 where it found none, or where no sharp face is
                # within reach and every answer would fail the fturn test
                # below - sharp_clear)
                qface = wq_face[((i * 2 + pass_) * nb + b) * (WRAP_SAMPLES + 2) + k]
                if qface < 0:
                    continue
                sd, dirn, cl, feat = face_feature(pl, b, qface, mverts, mfaces, vert_off, face_off, fpn)
                if feat == 0:
                    continue
                if fturn[6 * (face_off[b] + qface) + feat - 1] < WRAP_MIN_TURN:
                    continue
                if sd >= r * WRAP_REACH:
                    continue
                gf = face_off[b] + qface
                vo = vert_off[b]
                va = mverts[vo + mfaces[3 * gf]]
                vb = mverts[vo + mfaces[3 * gf + 1]]
                vc = mverts[vo + mfaces[3 * gf + 2]]
                o = va
                e = vec3d()
                le = f64(0.0)
                if feat == 2:
                    o = vb
                elif feat == 3:
                    o = vc
                elif feat == 4:
                    e = wp.normalize(vb - va)
                    le = wp.length(vb - va)
                elif feat == 5:
                    e = wp.normalize(vc - va)
                    le = wp.length(vc - va)
                elif feat == 6:
                    o = vb
                    e = wp.normalize(vc - vb)
                    le = wp.length(vc - vb)
                # one slot a feature: an edge met through either of its faces
                # (or a collinear edge: the same line, the same wrap) and a
                # vertex met through any of its faces are the same candidate,
                # kept at the nearest sample's distance and direction
                dup = int(-1)
                worst = int(-1)
                worst_sd = f64(-1.0)
                for kk in range(WRAP_K):
                    jj = j0 + kk
                    if wrap_b[jj] < 0:
                        continue
                    if wrap_b[jj] == b and same_feature(wrap_o[jj], wrap_e[jj], o, e) != 0:
                        dup = jj
                    if wrap_sd[jj] > worst_sd:
                        worst_sd = wrap_sd[jj]
                        worst = jj
                slot = int(-1)
                if dup >= 0:
                    if sd < wrap_sd[dup]:
                        slot = dup
                elif count < WRAP_K:
                    slot = j0 + count
                    count = count + 1
                elif sd < worst_sd:
                    slot = worst
                if slot >= 0:
                    wrap_b[slot] = b
                    wrap_o[slot] = o
                    wrap_e[slot] = e
                    # wrap_m: row 0 the edge's length from o along e (the
                    # feature's extent, seg_slot) and whether the rim it
                    # belongs to continues past its start / its end (rung
                    # 4.3c: rim_neighbours, slot_line); rows 1 and 2 those
                    # neighbours' far vertices, body frame
                    mm = mat44d()
                    mm[0, 0] = le
                    if feat >= 4:
                        for end in range(2):
                            nv = rim_nb[2 * (6 * gf + feat - 1) + end]
                            if nv >= 0:
                                pv = mverts[vo + nv]
                                mm[0, 1 + end] = f64(1.0)
                                mm[1 + end, 0] = pv[0]
                                mm[1 + end, 1] = pv[1]
                                mm[1 + end, 2] = pv[2]
                    wrap_m[slot] = mm
                    wrap_sd[slot] = sd


@wp.kernel
def k_wrap_share(cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                 x: wp.array(dtype=vec3d), rad: wp.array(dtype=f64), EA: wp.array(dtype=f64),
                 X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                 cand_b: wp.array(dtype=int), cand_o: wp.array(dtype=vec3d), cand_e: wp.array(dtype=vec3d),
                 cand_m: wp.array(dtype=mat44d), cand_sd: wp.array(dtype=f64),
                 wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d), wrap_e: wp.array(dtype=vec3d),
                 wrap_m: wp.array(dtype=mat44d), wrap_sd: wp.array(dtype=f64), wrap_k: wp.array(dtype=f64)):
    """Each segment's candidates (k_wrap_detect's, in cand_*) joined by its
    two neighbours' own (rung 4.1), in the free slots, then the one it
    wraps longest now put first (wrap_body_motion reads the first).  Why
    the neighbours': a segment's samples nominate the features nearest to
    THEM, and over a tessellated rim those of a segment lying a cord radius
    above the rim (r4's drive along the floor of A's top hole, to the
    rim's edge) are the rim's slanting edges either side of the bottom one,
    whose secants stand nearer than the bottom edge from up there - while
    the next segment, going down over the rim, nominates the bottom edge.
    Round different lines the particle between the two segments is pulled
    sideways by the difference, on a cord held sideways only by the rim's
    curvature.  With its neighbours' candidates each segment takes the
    longest of all of them; a candidate it does not wrap is its chord and
    changes nothing (seg_slot).  A segment whose first candidate's body
    changed loses its friction damper (wrap_k), one that keeps it keeps it
    (warm, as a slipping particle's)."""
    i = wp.tid()
    c = cable_of[i]
    j0 = i * WRAP_K
    b_old = wrap_b[j0]
    for k in range(WRAP_K):
        wrap_b[j0 + k] = cand_b[j0 + k]
        wrap_o[j0 + k] = cand_o[j0 + k]
        wrap_e[j0 + k] = cand_e[j0 + k]
        wrap_m[j0 + k] = cand_m[j0 + k]
        wrap_sd[j0 + k] = cand_sd[j0 + k]
    if i >= c_end[c] - 1 or EA[i] == f64(0.0):
        wrap_k[i] = f64(0.0)
        return
    count = int(0)
    for k in range(WRAP_K):
        if cand_b[j0 + k] >= 0:
            count = count + 1
    for side in range(2):
        nbr = i - 1 + 2 * side
        if nbr < c_start[c] or nbr >= c_end[c] - 1:
            continue
        for k in range(WRAP_K):
            jn = nbr * WRAP_K + k
            bn = cand_b[jn]
            if bn < 0 or count >= WRAP_K:
                continue
            dup = int(0)
            for kk in range(WRAP_K):
                jj = j0 + kk
                if wrap_b[jj] == bn and same_feature(wrap_o[jj], wrap_e[jj], cand_o[jn], cand_e[jn]) != 0:
                    dup = 1
            if dup != 0:
                continue
            jj = j0 + count
            wrap_b[jj] = bn
            wrap_o[jj] = cand_o[jn]
            wrap_e[jj] = cand_e[jn]
            wrap_m[jj] = cand_m[jn]
            wrap_sd[jj] = cand_sd[jn]
            count = count + 1
    if count == 0:
        wrap_k[i] = f64(0.0)
        return
    r = wrap_radius(i, rad)
    first = seg_slot(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    if first == j0:
        bestn = j0
        for kk in range(WRAP_K):
            if wrap_b[j0 + kk] >= 0 and wrap_sd[j0 + kk] < wrap_sd[bestn]:
                bestn = j0 + kk
        first = bestn
    if first != j0:
        tb = wrap_b[j0]
        to = wrap_o[j0]
        te = wrap_e[j0]
        tm = wrap_m[j0]
        ts = wrap_sd[j0]
        wrap_b[j0] = wrap_b[first]
        wrap_o[j0] = wrap_o[first]
        wrap_e[j0] = wrap_e[first]
        wrap_m[j0] = wrap_m[first]
        wrap_sd[j0] = wrap_sd[first]
        wrap_b[first] = tb
        wrap_o[first] = to
        wrap_e[first] = te
        wrap_m[first] = tm
        wrap_sd[first] = ts
    if wrap_b[j0] != b_old:
        wrap_k[i] = f64(0.0)


@wp.func
def wrap_len(i: int, xa: vec3d, xb: vec3d, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
             wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), r: f64,
             X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """Segment i's length: round its wrap if it has an active one, else its
    chord."""
    wa, Lw, ga, gb, pw, al = seg_wrap(i, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    if wa != 0:
        return Lw
    return wp.length(xb - xa)


@wp.func
def wrap_slide(xa0: vec3d, xb0: vec3d, dxa: vec3d, dxb: vec3d, ga: vec3d, gb: vec3d, du: vec3d):
    """A wrap's slide over the substep, material from a toward b positive:
    the mean of its two ends' motions along the cord's path there (-ga at
    a, gb at b), relative to the feature (du, the body's motion at it)."""
    return f64(0.5) * (wp.dot(-ga, dxa - du) + wp.dot(gb, dxb - du))


@wp.func
def wrap_body_motion(i: int, wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                     X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                     Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd)):
    """How far the wrapped feature of segment i moved over the substep: its
    first candidate's (k_wrap_detect puts the one the segment wraps longest
    at the detection there; the candidates of one segment lie within a few
    cord radii of each other, and are on one body but where two bodies'
    edges meet - the collapsed tops)."""
    j = i * WRAP_K
    b = wrap_b[j]
    return body_point(X[b], Q[b], wrap_o[j]) - body_point(Xp[b], Qp[b], wrap_o[j])


@wp.func
def wrap_lateral(i: int, xa: vec3d, xb: vec3d, ga: vec3d, gb: vec3d, wrap_b: wp.array(dtype=int),
                 wrap_o: wp.array(dtype=vec3d), wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d),
                 r: f64, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd)):
    """The unit direction a wrap's cord slips SIDEWAYS on its feature (rung
    4.1): the edge's direction, less its part along the cord's mean path
    there (gb - ga); zero for a vertex, or where the cord runs along the
    edge.  Coulomb friction is isotropic in the contact's tangent plane:
    the wrap's friction (k_wrap_friction) acts on the slip along the cord's
    path and along this, with one limit on their resultant."""
    j = seg_slot(i, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    b = wrap_b[j]
    if b < 0:
        return vec3d()
    e = wp.quat_rotate(Q[b], wrap_e[j])
    if rim_slot(j, wrap_m) != 0:
        # round a tessellated rim, the tangent line's (slot_line)
        o, e1, side, u = slot_line(j, xa, xb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q, 0)
        e = e1
    if wp.length(e) == f64(0.0):
        return vec3d()
    t = gb - ga
    lt = wp.length(t)
    if lt > f64(0.0):
        t = t / lt
    el = e - t * wp.dot(e, t)
    le = wp.length(el)
    if le < f64(1e-6):
        return vec3d()
    return el / le


@wp.kernel
def k_wrap_friction(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d),
                    rad: wp.array(dtype=f64), l0: wp.array(dtype=f64), EA: wp.array(dtype=f64),
                    pmat: wp.array(dtype=int), bmat: wp.array(dtype=int), mu_table: wp.array2d(dtype=f64),
                    wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d), wrap_e: wp.array(dtype=vec3d),
                    wrap_m: wp.array(dtype=mat44d), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                    Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd), dt: f64, theta: f64, beta: f64,
                    wrap_k: wp.array(dtype=f64)):
    """A wrap's friction (the capstan over the angle it wraps), from a trial
    solve's iterate - k_friction_update's scheme for a slipping particle,
    on the wrap's slide: a damper on the slide (wrap_slide) whose
    coefficient is the capstan's limit over this iterate's slide,
    2 N tanh(mu alpha / 2) / |slide| (SLIDE_EPS at least), so at the
    passes' fixed point a sliding wrap carries e^(mu alpha) between its
    two ends' tensions (T_b - T_a = 2 Tmean tanh(mu alpha / 2)) and a wrap
    that is not sliding is held by the damper as a stopped particle is.
    Frictionless pairs and segments that do not wrap: none."""
    i = wp.tid()
    if wrap_b[i * WRAP_K] < 0:
        return
    za = x[i] + (v[i] + dv[i] * theta) * (theta * dt)
    zb = x[i + 1] + (v[i + 1] + dv[i + 1] * theta) * (theta * dt)
    r = wrap_radius(i, rad)
    wa, Lw, ga, gb, pw, al = seg_wrap(i, za, zb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    b = wrap_b[seg_slot(i, za, zb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)]
    mu = mu_table[pmat[i], bmat[b]]
    if wa == 0 or mu <= f64(0.0):
        wrap_k[i] = f64(0.0)
        return
    N = wp.max(EA[i] * (Lw / l0[i] - f64(1.0)), f64(0.0))
    Fmax = f64(2.0) * N * wp.tanh(mu * al * f64(0.5))
    du = wrap_body_motion(i, wrap_b, wrap_o, X, Q, Xp, Qp)
    dxa = (v[i] + dv[i] * theta) * dt
    dxb = (v[i + 1] + dv[i + 1] * theta) * dt
    u = wrap_slide(x[i], x[i + 1], dxa, dxb, ga, gb, du)
    # and sideways along the edge (wrap_lateral): one Coulomb limit on the
    # resultant slip
    el = wrap_lateral(i, za, zb, ga, gb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    ue = f64(0.5) * (wp.dot(el, dxa - du) + wp.dot(el, dxb - du))
    wrap_k[i] = Fmax / wp.max(wp.sqrt(u * u + ue * ue), SLIDE_EPS)


@wp.kernel
def k_wrap_forces(x: wp.array(dtype=vec3d), xp: wp.array(dtype=vec3d), cable_of: wp.array(dtype=int),
                  c_end: wp.array(dtype=int), rad: wp.array(dtype=f64), l0: wp.array(dtype=f64),
                  EA: wp.array(dtype=f64), wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                  wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), wrap_k: wp.array(dtype=f64),
                  X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                  Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd), dt: f64, theta: f64, beta: f64,
                  force_body: wp.array(dtype=int), force_lin: wp.array(dtype=vec3d), force_ang: wp.array(dtype=vec3d)):
    """After the cable solve (step 5): the force each wrapped segment puts
    on the body it wraps - minus the sum of what it applies to its two
    particles, which no particle's reaction carries (its ends are pulled
    along the cord's path, not into a surface): the axial force N (elastic,
    with the Kelvin-Voigt damping on the wrap's rate of stretch, as
    k_cable_relinearize forms it) along -ga and -gb, and the friction
    damper's pull, at the substep's theta-point (xp + theta (x - xp)).
    It acts through the feature's line (wrap_geom's point)."""
    i = wp.tid()
    force_body[i] = -1
    force_lin[i] = vec3d()
    force_ang[i] = vec3d()
    if wrap_b[i * WRAP_K] < 0:
        return
    r = wrap_radius(i, rad)
    za = xp[i] + (x[i] - xp[i]) * theta
    zb = xp[i + 1] + (x[i + 1] - xp[i + 1]) * theta
    wa, Lw, ga, gb, pw, al = seg_wrap(i, za, zb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    if wa == 0:
        return
    L0 = wrap_len(i, xp[i], xp[i + 1], wrap_b, wrap_o, wrap_e, wrap_m, r, Xp, Qp)
    N = wp.max(EA[i] * (Lw / l0[i] - f64(1.0)) + beta * (EA[i] / l0[i]) * (Lw - L0) / (theta * dt), f64(0.0))
    Fa = -ga * N
    Fb = -gb * N
    if wrap_k[i] > f64(0.0):
        du = wrap_body_motion(i, wrap_b, wrap_o, X, Q, Xp, Qp)
        u = wrap_slide(xp[i], xp[i + 1], x[i] - xp[i], x[i + 1] - xp[i + 1], ga, gb, du)
        Fa = Fa - (-ga * f64(0.5)) * (wrap_k[i] * u)
        Fb = Fb - (gb * f64(0.5)) * (wrap_k[i] * u)
        el = wrap_lateral(i, za, zb, ga, gb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q) * f64(0.5)
        ue = wp.dot(el, x[i] - xp[i] - du) + wp.dot(el, x[i + 1] - xp[i + 1] - du)
        Fa = Fa - el * (wrap_k[i] * ue)
        Fb = Fb - el * (wrap_k[i] * ue)
    b = wrap_b[seg_slot(i, za, zb, wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)]
    F = -(Fa + Fb)
    force_body[i] = b
    force_lin[i] = F
    force_ang[i] = wp.cross(pw - X[b], F)


@wp.kernel
def k_wrap_eval(x: wp.array(dtype=vec3d), cable_of: wp.array(dtype=int), c_end: wp.array(dtype=int),
                rad: wp.array(dtype=f64), wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d),
                X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                out_len: wp.array(dtype=f64), out_ga: wp.array(dtype=vec3d), out_gb: wp.array(dtype=vec3d),
                out_pt: wp.array(dtype=vec3d), out_on: wp.array(dtype=int), out_body: wp.array(dtype=int)):
    """Every segment's length and end gradients as the solver measures them
    (round its wrap, or its chord: ga = -n, gb = n), the wrap's point and
    whether it is active - for the host (the laid rest lengths, the laid
    forces, Solver.segment_lengths).  A cable's last entry is 0."""
    i = wp.tid()
    c = cable_of[i]
    out_len[i] = f64(0.0)
    out_ga[i] = vec3d()
    out_gb[i] = vec3d()
    out_pt[i] = vec3d()
    out_on[i] = 0
    out_body[i] = -1
    if i >= c_end[c] - 1:
        return
    d = x[i + 1] - x[i]
    L = wp.length(d)
    out_len[i] = L
    out_ga[i] = -d / L
    out_gb[i] = d / L
    r = wrap_radius(i, rad)
    wa, Lw, ga, gb, pw, al = seg_wrap(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    if wa != 0:
        out_len[i] = Lw
        out_ga[i] = ga
        out_gb[i] = gb
        out_pt[i] = pw
        out_on[i] = 1
        out_body[i] = wrap_b[seg_slot(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)]


@wp.kernel
def k_wrap_holds(ctype: wp.array(dtype=int), cbody: wp.array(dtype=int), cable_of: wp.array(dtype=int),
                 c_start: wp.array(dtype=int), c_end: wp.array(dtype=int), wrap_b: wp.array(dtype=int),
                 out_type: wp.array(dtype=int), out_body: wp.array(dtype=int)):
    """The coupling guard's holders with wraps (rung 4.1): a free particle
    at either end of a wrapped segment is counted as held by the body the
    segment wraps - the wrap passes the cord's pull to that body (k_wrap_
    forces) as a contact would, and the free runs either side of it are
    what that body is coupled through.  Otherwise the particle's own
    state."""
    i = wp.tid()
    out_type[i] = ctype[i]
    out_body[i] = cbody[i]
    if ctype[i] != C_FREE:
        return
    c = cable_of[i]
    b = int(-1)
    if i < c_end[c] - 1 and wrap_b[i * WRAP_K] >= 0:
        b = wrap_b[i * WRAP_K]
    elif i > c_start[c] and wrap_b[(i - 1) * WRAP_K] >= 0:
        b = wrap_b[(i - 1) * WRAP_K]
    if b >= 0:
        out_type[i] = C_STICK
        out_body[i] = b


@wp.func
def generalized_inv_mass(kind: int, inv_m: f64, invIw: mat33d, axis: vec3d, r: vec3d, n: vec3d):
    """1 / effective mass of a body for a unit impulse along n at r from its com."""
    if kind == K_FREE:
        rn = wp.cross(r, n)
        return inv_m + wp.dot(rn, invIw * rn)
    if kind == K_SLIDE:
        an = wp.dot(axis, n)
        return an * an * inv_m
    if kind == K_SLIDE_PLAY:
        return inv_m
    if kind == K_HINGE:
        rn = wp.cross(r, n)
        ia = wp.dot(axis, invIw * axis)
        c = wp.dot(rn, axis)
        return c * c * ia
    return f64(0.0)


@wp.func
def apply_body_impulse(kind: int, inv_m: f64, invIw: mat33d, axis: vec3d, r: vec3d, p: vec3d,
                       X: vec3d, Q: wp.quatd, ang: f64, Q0: wp.quatd):
    """Pose after a positional impulse p (mass x length) at r.  Returns
    (X, Q, angle)."""
    if kind == K_FREE:
        X = X + p * inv_m
        dth = invIw * wp.cross(r, p)
        Q = rot_exp(Q, dth, f64(1.0))
    elif kind == K_SLIDE:
        X = X + axis * (wp.dot(axis, p) * inv_m)
    elif kind == K_SLIDE_PLAY:
        X = X + p * inv_m
    elif kind == K_HINGE:
        da = wp.dot(wp.cross(r, p), axis) * wp.dot(axis, invIw * axis)
        ang = ang + da
        Q = wp.quat_from_axis_angle(axis, ang) * Q0
    return X, Q, ang


# ---------------------------------------------------------------------------
# Cables: implicit theta-method, block tridiagonal
# ---------------------------------------------------------------------------
@wp.kernel
def k_cable_seg_omega(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), cable_of: wp.array(dtype=int),
                      c_end: wp.array(dtype=int), seg_w: wp.array(dtype=vec3d), seg_w_prev: wp.array(dtype=vec3d),
                      seg_w_ref: wp.array(dtype=vec3d)):
    """Each segment's rate of turning, d x (v[i+1] - v[i]) / |d|^2, at the
    start of the substep, and the reference the bending-rate damping in
    k_cable_assemble uses: its mean with the previous substep's.  Why the
    mean: the reference is explicit, the damped velocity implicit, and for
    the mode that zig-zags in space AND alternates every substep (the
    stiffest transverse mode, which the trapezoidal rule leaves neutral) a
    one-substep-old reference equals minus the old velocity, i.e. the new
    one, and the damping cancelled exactly: the cord blew up within 0.1 s of
    sliding at 0.5 mm spacing.  Averaged over two substeps that mode's
    reference vanishes, while a steady turn's is unchanged to O(dt)."""
    i = wp.tid()
    w = vec3d()
    if i < c_end[cable_of[i]] - 1:
        d = x[i + 1] - x[i]
        w = wp.cross(d, v[i + 1] - v[i]) / wp.dot(d, d)
    seg_w_ref[i] = (w + seg_w_prev[i]) * f64(0.5)
    seg_w_prev[i] = w
    seg_w[i] = w


@wp.func
def neighbour_turn(j: int, first: int, last: int, seg_w: wp.array(dtype=vec3d)):
    """The mean turning rate of segment j's neighbours (j-1, j+1) within
    the cable; a segment with none uses its own (no bending to damp)."""
    s = vec3d()
    k = f64(0.0)
    if j > first:
        s = s + seg_w[j - 1]
        k = k + f64(1.0)
    if j + 1 < last:
        s = s + seg_w[j + 1]
        k = k + f64(1.0)
    if k == f64(0.0):
        return seg_w[j]
    return s / k


@wp.kernel
def k_cable_assemble(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), mass: wp.array(dtype=f64),
                     cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                     l0: wp.array(dtype=f64), EA: wp.array(dtype=f64),
                     seg_w: wp.array(dtype=vec3d),
                     g: vec3d, dt: f64, theta: f64, beta: f64,
                     D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                     tension: wp.array(dtype=f64), n_seg: wp.array(dtype=vec3d),
                     rad: wp.array(dtype=f64), wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                     wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), wrap_k: wp.array(dtype=f64),
                     Xs: wp.array(dtype=vec3d), Qs: wp.array(dtype=wp.quatd),
                     Xe: wp.array(dtype=vec3d), Qe: wp.array(dtype=wp.quatd)):
    """Per particle: its diagonal block, its super-diagonal block (segment to
    the next particle) and its right-hand side, for the system
    (M + (dt beta + theta^2 dt^2) K) dv
        = dt F - theta dt^2 K v - dt beta (Ka v + Kg (v - v_turn)),
    K = Ka + Kg the axial and geometric stiffness, v_turn the part of a
    segment's relative velocity that is the rigid turning its neighbours
    share.

    Why the damping is split (rung 1.1).  Stiffness-proportional damping on
    the axial part damps the rate of stretch: material damping, objective.
    On the geometric part, applied to the whole relative velocity, it also
    damped the rate at which a taut segment TURNS, which no material does:
    a cord running round a pulley turns every segment as it goes, and that
    was a drag of T x (wrap angle) x beta v / R - 0.15 % of the tension per
    m/s on a 20 mm pulley, as if the pulley had friction.  The transverse
    damping cannot simply go: the trapezoidal rule leaves the stiff
    transverse modes (omega dt ~ 7 at 1 mm, 1 N) undamped and the cord blew
    up within 0.15 s of sliding; damping only the increment dv was stable
    but let them ring at 0.4 % of the tension.  So it damps BENDING rate:
    each segment's relative velocity less (mean turning rate of its two
    neighbours) x the segment.  A cord turning uniformly round a curve has
    no bending rate and feels nothing; a zig-zag mode, whose neighbours turn
    the other way, is damped twice over.  The neighbours' rates are taken at
    the start of the substep (explicit), so the matrix stays tridiagonal.

    This is the first pass's system, linearised at the start of the
    substep; the passes after it re-linearise at their iterate
    (k_cable_relinearize, rung 1.4).

    A wrapped segment (rung 4.1, wrap_geom; the bodies at the substep's
    start pose Xs, Qs) is measured round its feature: its tension from the
    wrapped length, its pull on each end along that end's gradient (-ga,
    -gb: along the cord's path, not the chord), its axial stiffness
    EA / l0 g g^T (so the off-diagonal block is EA / l0 ga gb^T, the
    chord's -EA / l0 n n^T when the wrap opens), the chord's geometric
    stiffness (a preconditioner here: the Newton passes move only how the
    passes converge with it, not where), and the wrap's friction damper
    (wrap_k, warm from the last substep; k_wrap_friction) on its slide
    relative to the body's motion at the feature (Xe, Qe the end pose).
    Every other segment's arithmetic is the chord's, unchanged."""
    i = wp.tid()
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    I3 = identity3()
    F = g * mass[i]                     # (sliding friction enters per iteration, in k_cable_constrain)
    Kd = zero3()
    Kv = vec3d()
    cs = theta * theta * dt * dt
    cv = theta * dt * dt
    cb = dt * beta
    # segment ahead (i, i+1)
    wa = int(0)
    Lw = f64(0.0)
    ga = vec3d()
    gb = vec3d()
    pw = vec3d()
    al = f64(0.0)
    if i < last and wrap_b[i * WRAP_K] >= 0:
        wa, Lw, ga, gb, pw, al = seg_wrap(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m, wrap_radius(i, rad),
                                          Xs, Qs)
    if wa != 0:
        d = x[i + 1] - x[i]
        L = wp.length(d)
        n = d / L
        n_seg[i] = n
        T = wp.max(EA[i] * (Lw / l0[i] - f64(1.0)), f64(0.0))
        kax = EA[i] / l0[i]
        Haa, Hab, Hbb = seg_hessian(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m, wrap_radius(i, rad), Xs, Qs)
        Kaa = wp.outer(ga, ga) * kax
        Kab = wp.outer(ga, gb) * kax
        tension[i] = T
        F = F - ga * T
        # The Kelvin-Voigt damping (cb) of the geometric part T H acts on
        # the ends' motion less the cord's slide along its path (wrap_slide;
        # -ga s at a, gb s at b) - the wrap's bending rate, as the chord's
        # form above takes its segment's rate less its neighbours' turn.  A
        # particle riding the arc turns its gradient at v / r, and damping
        # that was a drag of beta T v / r - 3 % of the tension across rung
        # 1.4's frictionless lip at 0.44 m/s; without the geometric damping
        # at all the cord's transverse modes over the lip grew and it tore.
        # Explicit (the start's velocities), as the chord's turn is.
        Kd = Kd + (Kaa + Haa * T) * cs + Kaa * cb
        Kv = Kv + (Kaa * v[i] + Kab * v[i + 1]) * (cv + cb) + (Haa * v[i] + Hab * v[i + 1]) * (T * cv)
        U[i] = (Kab + Hab * T) * cs + Kab * cb
        if wrap_k[i] > f64(0.0):
            du = wrap_body_motion(i, wrap_b, wrap_o, Xe, Qe, Xs, Qs)
            Ja = -ga * f64(0.5)
            Jb = gb * f64(0.5)
            kw = wrap_k[i]
            u0 = wp.dot(Ja, v[i] * dt - du) + wp.dot(Jb, v[i + 1] * dt - du)
            Kv = Kv + Ja * (kw * u0 * dt)
            Kd = Kd + wp.outer(Ja, Ja) * (kw * theta * dt * dt)
            U[i] = U[i] + wp.outer(Ja, Jb) * (kw * theta * dt * dt)
            # the sideways slip along the edge, the same damper (wrap_lateral)
            Je = wrap_lateral(i, x[i], x[i + 1], ga, gb, wrap_b, wrap_o, wrap_e, wrap_m, wrap_radius(i, rad),
                              Xs, Qs) * f64(0.5)
            ue0 = wp.dot(Je, v[i] * dt - du) + wp.dot(Je, v[i + 1] * dt - du)
            Kv = Kv + Je * (kw * ue0 * dt)
            Kd = Kd + wp.outer(Je, Je) * (kw * theta * dt * dt)
            U[i] = U[i] + wp.outer(Je, Je) * (kw * theta * dt * dt)
    elif i < last:
        d = x[i + 1] - x[i]
        L = wp.length(d)
        n = d / L
        n_seg[i] = n
        eps = L / l0[i] - f64(1.0)
        T = f64(0.0)
        if eps > f64(0.0):
            T = EA[i] * eps
        # The Jacobian keeps the axial stiffness even when the segment is
        # slack (the force is one-sided, the matrix is not): a chain that
        # starts exactly at rest length would otherwise see no stiffness at
        # all, overshoot, and chatter between taut and slack.
        Ka = wp.outer(n, n) * (EA[i] / l0[i])
        Kg = (I3 - wp.outer(n, n)) * (T / L)
        K = Ka + Kg
        tension[i] = T
        F = F + n * T
        Kd = Kd + K * (cs + cb)
        # v[i] - v[i+1] for a rigid turn at w is -(w x d)
        vturn = -wp.cross(neighbour_turn(i, first, last, seg_w), d)
        Kv = Kv + (K * cv + Ka * cb) * (v[i] - v[i + 1]) + Kg * ((v[i] - v[i + 1] - vturn) * cb)
        U[i] = -K * (cs + cb)
    else:
        tension[i] = f64(0.0)
        n_seg[i] = vec3d()
        U[i] = zero3()
    # segment behind (i-1, i)
    wb = int(0)
    Lw2 = f64(0.0)
    ga2 = vec3d()
    gb2 = vec3d()
    pw2 = vec3d()
    al2 = f64(0.0)
    if i > first and wrap_b[(i - 1) * WRAP_K] >= 0:
        wb, Lw2, ga2, gb2, pw2, al2 = seg_wrap(i - 1, x[i - 1], x[i], wrap_b, wrap_o, wrap_e, wrap_m,
                                               wrap_radius(i - 1, rad), Xs, Qs)
    if wb != 0:
        d2 = x[i] - x[i - 1]
        L2 = wp.length(d2)
        n2 = d2 / L2
        T2 = wp.max(EA[i - 1] * (Lw2 / l0[i - 1] - f64(1.0)), f64(0.0))
        kax2 = EA[i - 1] / l0[i - 1]
        Haa2, Hab2, Hbb2 = seg_hessian(i - 1, x[i - 1], x[i], wrap_b, wrap_o, wrap_e, wrap_m,
                                       wrap_radius(i - 1, rad), Xs, Qs)
        Kbb = wp.outer(gb2, gb2) * kax2
        Kba = wp.outer(gb2, ga2) * kax2
        F = F - gb2 * T2
        Kd = Kd + (Kbb + Hbb2 * T2) * cs + Kbb * cb
        Kv = Kv + (Kbb * v[i] + Kba * v[i - 1]) * (cv + cb) + (Hbb2 * v[i] + wp.transpose(Hab2) * v[i - 1]) * (T2 * cv)
        if wrap_k[i - 1] > f64(0.0):
            du2 = wrap_body_motion(i - 1, wrap_b, wrap_o, Xe, Qe, Xs, Qs)
            Ja2 = -ga2 * f64(0.5)
            Jb2 = gb2 * f64(0.5)
            kw2 = wrap_k[i - 1]
            u02 = wp.dot(Ja2, v[i - 1] * dt - du2) + wp.dot(Jb2, v[i] * dt - du2)
            Kv = Kv + Jb2 * (kw2 * u02 * dt)
            Kd = Kd + wp.outer(Jb2, Jb2) * (kw2 * theta * dt * dt)
            Je2 = wrap_lateral(i - 1, x[i - 1], x[i], ga2, gb2, wrap_b, wrap_o, wrap_e, wrap_m,
                               wrap_radius(i - 1, rad), Xs, Qs) * f64(0.5)
            ue02 = wp.dot(Je2, v[i - 1] * dt - du2) + wp.dot(Je2, v[i] * dt - du2)
            Kv = Kv + Je2 * (kw2 * ue02 * dt)
            Kd = Kd + wp.outer(Je2, Je2) * (kw2 * theta * dt * dt)
    elif i > first:
        d2 = x[i] - x[i - 1]
        L2 = wp.length(d2)
        n2 = d2 / L2
        eps2 = L2 / l0[i - 1] - f64(1.0)
        T2 = f64(0.0)
        if eps2 > f64(0.0):
            T2 = EA[i - 1] * eps2
        Ka2 = wp.outer(n2, n2) * (EA[i - 1] / l0[i - 1])
        Kg2 = (I3 - wp.outer(n2, n2)) * (T2 / L2)
        K2 = Ka2 + Kg2
        F = F - n2 * T2
        Kd = Kd + K2 * (cs + cb)
        vturn2 = wp.cross(neighbour_turn(i - 1, first, last, seg_w), d2)
        Kv = Kv + (K2 * cv + Ka2 * cb) * (v[i] - v[i - 1]) + Kg2 * ((v[i] - v[i - 1] - vturn2) * cb)
    D[i] = I3 * mass[i] + Kd
    rhs[i] = F * dt - Kv


@wp.func
def seg_stiffness(d: vec3d, l0: f64, EA: f64):
    """A segment's tension (one-sided), direction, and axial and geometric
    stiffness at the vector d between its particles, as k_cable_assemble
    forms them (the axial kept when slack)."""
    L = wp.length(d)
    n = d / L
    eps = L / l0 - f64(1.0)
    T = f64(0.0)
    if eps > f64(0.0):
        T = EA * eps
    Ka = wp.outer(n, n) * (EA / l0)
    Kg = (identity3() - wp.outer(n, n)) * (T / L)
    return T, n, Ka, Kg


@wp.func
def relin_force(xa: vec3d, xb: vec3d, za: vec3d, zb: vec3d, l0: f64, EA: f64, dt: f64, theta: f64, beta: f64):
    """One segment of k_cable_relinearize, from particle a to b: the axial
    force N along the iterate's direction n (elastic plus Kelvin-Voigt
    damping on the secant rate of stretch, one-sided), the iterate's axial
    stiffness Ka, the transverse stiffness of N at the iterate, and the
    start's geometric stiffness Kg0 (the bending-rate damping's)."""
    d = zb - za
    T, n, Ka, Kg = seg_stiffness(d, l0, EA)
    T0, n0, Ka0, Kg0 = seg_stiffness(xb - xa, l0, EA)
    Ld = wp.length(d)
    N = wp.max(T + beta * (EA / l0) * (Ld - wp.length(xb - xa)) / (theta * dt), f64(0.0))
    KgN = (identity3() - wp.outer(n, n)) * (wp.max(N, TFLOOR * EA) / Ld)
    return N, n, Ka, KgN, Kg0


@wp.func
def relin_force_from(xa: vec3d, xb: vec3d, za: vec3d, zb: vec3d, l0: f64, EA: f64, dt: f64, theta: f64, beta: f64,
                     L_start: f64):
    """relin_force for a segment whose iterate is its chord but that has a
    wrap candidate (rung 4.1): the secant rate of stretch from L_start, its
    length at the start as the solver measures it (round its wrap if that
    was active) - from the start's chord, a wrap that opened within the
    substep read the corner it cut at the start (~20 nm at 0.3 mm) as a
    stretch over one substep, beta EA / l0 x 20 nm / dt = 0.07 N on a 1 N
    cord, a spike at every hand-off over rung 1.4's lip."""
    d = zb - za
    T, n, Ka, Kg = seg_stiffness(d, l0, EA)
    T0, n0, Ka0, Kg0 = seg_stiffness(xb - xa, l0, EA)
    Ld = wp.length(d)
    N = wp.max(T + beta * (EA / l0) * (Ld - L_start) / (theta * dt), f64(0.0))
    KgN = (identity3() - wp.outer(n, n)) * (wp.max(N, TFLOOR * EA) / Ld)
    return N, n, Ka, KgN, Kg0


@wp.kernel
def k_cable_relinearize(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d),
                        mass: wp.array(dtype=f64), cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int),
                        c_end: wp.array(dtype=int), l0: wp.array(dtype=f64), EA: wp.array(dtype=f64),
                        seg_w: wp.array(dtype=vec3d), g: vec3d, dt: f64, theta: f64, beta: f64,
                        D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                        rad: wp.array(dtype=f64), wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d),
                        wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d), wrap_k: wp.array(dtype=f64),
                        Xs: wp.array(dtype=vec3d), Qs: wp.array(dtype=wp.quatd),
                        Xe: wp.array(dtype=vec3d), Qe: wp.array(dtype=wp.quatd)):
    """A Newton step (rung 1.4): k_cable_assemble's system re-linearised at
    the last pass's iterate dv_k.  The theta-method evaluates the elastic
    force at z = x + theta dt (v + theta dv); about z_k = z(dv_k), with
    each segment's axial force N(z_k) along its iterate direction n,
        (M + theta^2 dt^2 K_N + theta dt beta Ka + dt beta Kg0) dv
            = dt (sum of n N + m g) + (theta^2 dt^2 K_N + theta dt beta Ka) dv_k
              - dt beta Kg0 (v - v_turn),
    K_N = Ka(z_k) + (I - n n^T) N / |d|, relative velocities and blocks per
    segment.  N is the elastic tension plus a Kelvin-Voigt damping force on
    the SECANT rate of stretch, (|d(z_k)| - |d(x)|) / (theta dt), one-sided
    (a cord cannot push).  At the fixed point the dv_k terms cancel: the
    theta-method's nonlinear equation, with the stretch damped along the
    segments as they are, and the bending rate as at the start of the
    substep (k_cable_assemble).

    Why (rung 1.4).  Linearised once, at x, a segment that TURNS through
    alpha in a substep is wrong twice over.  (1) It ends L alpha^2 / 2
    longer than the solve allowed for, read next substep as EA alpha^2 / 2
    of tension; a cord sliding at 0.44 m/s round the 0.18 mm radius its
    centre makes over a lip turns its segments by up to alpha = v dt / r =
    0.24 rad a substep: 300 N of phantom tension on a 1 N cord.  (2) The
    damping: its axial part damps the rate of stretch n . v_rel along the
    START direction n, but the end velocity of a turning segment is
    perpendicular to its END direction, so a rigid turn reads as stretching
    at omega L sin(alpha) - 0.05 m/s at the lip, which EA beta / l0
    (1100 N s/m at 90 um) made a 58 N drag per turning segment: frictionless,
    the pulled side carried five times the hold at 0.4 m/s.  The secant
    rate is zero for a rigid turn of any size.  Damping taken along the
    iterate's direction but on the velocities (n n^T v_rel) diverged: its
    transverse stiffness, rate x c / |d|, is not in the matrix.

    The transverse block of K_N is floored at TFLOOR x EA / |d|.  That is
    in the matrix only (it multiplies dv - dv_k), so it changes how the
    passes converge, not where: a slack or just-taut segment otherwise has
    no transverse stiffness at all, and a pass could swing it through any
    angle - which, re-linearised there, the next pass read as a stretch.
    A slack segment keeps its axial stiffness in the matrix, as in
    k_cable_assemble: the matrix then bounds the Hessian of the (convex)
    one-sided spring energy from above, so a pass cannot overshoot a
    segment going slack."""
    i = wp.tid()
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    cs = theta * theta * dt * dt
    cb = dt * beta
    zi = x[i] + (v[i] + dv[i] * theta) * (theta * dt)
    F = g * mass[i]
    Kd = zero3()
    Kn = vec3d()
    # A wrapped segment (rung 4.1): k_cable_assemble's wrap terms at the
    # iterate - the wrapped length's force N along -ga / -gb (its
    # Kelvin-Voigt damping on the wrapped length's secant rate: the chord's
    # would read the chord shortening as the segment slides round the
    # feature, a drag), EA / l0 g g^T, the chord's transverse block, and the
    # friction damper.  The bodies: the end pose at the iterate, the start
    # pose at the start.
    wa = int(0)
    Lw = f64(0.0)
    ga = vec3d()
    gb = vec3d()
    pw = vec3d()
    al = f64(0.0)
    if i < last and wrap_b[i * WRAP_K] >= 0:
        zj0 = x[i + 1] + (v[i + 1] + dv[i + 1] * theta) * (theta * dt)
        wa, Lw, ga, gb, pw, al = seg_wrap(i, zi, zj0, wrap_b, wrap_o, wrap_e, wrap_m, wrap_radius(i, rad), Xe, Qe)
    if wa != 0:
        zj = x[i + 1] + (v[i + 1] + dv[i + 1] * theta) * (theta * dt)
        rw = wrap_radius(i, rad)
        L0w = wrap_len(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m, rw, Xs, Qs)
        kax = EA[i] / l0[i]
        N = wp.max(EA[i] * (Lw / l0[i] - f64(1.0)) + beta * kax * (Lw - L0w) / (theta * dt), f64(0.0))
        # the geometric stiffness at the iterate (wrap_hessian) at its
        # tension, and the bending-rate damping's at the start
        # (the geometric damping on the start's bending rate, the ends'
        # motion less the slide: k_cable_assemble says why)
        HaaN, HabN, HbbN = seg_hessian(i, zi, zj, wrap_b, wrap_o, wrap_e, wrap_m, rw, Xe, Qe)
        TN = wp.max(N, TFLOOR * EA[i])
        Kaa = wp.outer(ga, ga) * kax
        Kab = wp.outer(ga, gb) * kax
        F = F - ga * N
        Kd = Kd + Kaa * (cs + theta * cb) + HaaN * (TN * cs)
        Kn = Kn + (Kaa * dv[i] + Kab * dv[i + 1]) * (cs + theta * cb) + (HaaN * dv[i] + HabN * dv[i + 1]) * (TN * cs)
        U[i] = Kab * (cs + theta * cb) + HabN * (TN * cs)
        if wrap_k[i] > f64(0.0):
            du = wrap_body_motion(i, wrap_b, wrap_o, Xe, Qe, Xs, Qs)
            Ja = -ga * f64(0.5)
            Jb = gb * f64(0.5)
            kw = wrap_k[i]
            u0 = wp.dot(Ja, v[i] * dt - du) + wp.dot(Jb, v[i + 1] * dt - du)
            Kn = Kn - Ja * (kw * u0 * dt)
            Kd = Kd + wp.outer(Ja, Ja) * (kw * theta * dt * dt)
            U[i] = U[i] + wp.outer(Ja, Jb) * (kw * theta * dt * dt)
            Je = wrap_lateral(i, zi, zj, ga, gb, wrap_b, wrap_o, wrap_e, wrap_m, rw, Xe, Qe) * f64(0.5)
            ue0 = wp.dot(Je, v[i] * dt - du) + wp.dot(Je, v[i + 1] * dt - du)
            Kn = Kn - Je * (kw * ue0 * dt)
            Kd = Kd + wp.outer(Je, Je) * (kw * theta * dt * dt)
            U[i] = U[i] + wp.outer(Je, Je) * (kw * theta * dt * dt)
    elif i < last:
        zj = x[i + 1] + (v[i + 1] + dv[i + 1] * theta) * (theta * dt)
        N, n, Ka, KgN, Kg0 = relin_force(x[i], x[i + 1], zi, zj, l0[i], EA[i], dt, theta, beta)
        if wrap_b[i * WRAP_K] >= 0:
            N, n, Ka, KgN, Kg0 = relin_force_from(x[i], x[i + 1], zi, zj, l0[i], EA[i], dt, theta, beta,
                                                  wrap_len(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m,
                                                           wrap_radius(i, rad), Xs, Qs))
        KN = Ka * (cs + theta * cb) + KgN * cs
        vturn = -wp.cross(neighbour_turn(i, first, last, seg_w), x[i + 1] - x[i])
        vr = v[i] - v[i + 1]
        F = F + n * N
        Kd = Kd + KN + Kg0 * cb
        Kn = Kn + KN * (dv[i] - dv[i + 1]) - Kg0 * ((vr - vturn) * cb)
        U[i] = -(KN + Kg0 * cb)
    else:
        U[i] = zero3()
    wb = int(0)
    Lw2 = f64(0.0)
    ga2 = vec3d()
    gb2 = vec3d()
    pw2 = vec3d()
    al2 = f64(0.0)
    if i > first and wrap_b[(i - 1) * WRAP_K] >= 0:
        zh0 = x[i - 1] + (v[i - 1] + dv[i - 1] * theta) * (theta * dt)
        wb, Lw2, ga2, gb2, pw2, al2 = seg_wrap(i - 1, zh0, zi, wrap_b, wrap_o, wrap_e, wrap_m,
                                               wrap_radius(i - 1, rad), Xe, Qe)
    if wb != 0:
        zh = x[i - 1] + (v[i - 1] + dv[i - 1] * theta) * (theta * dt)
        rw2 = wrap_radius(i - 1, rad)
        L0w2 = wrap_len(i - 1, x[i - 1], x[i], wrap_b, wrap_o, wrap_e, wrap_m, rw2, Xs, Qs)
        kax2 = EA[i - 1] / l0[i - 1]
        N2 = wp.max(EA[i - 1] * (Lw2 / l0[i - 1] - f64(1.0)) + beta * kax2 * (Lw2 - L0w2) / (theta * dt), f64(0.0))
        HaaN2, HabN2, HbbN2 = seg_hessian(i - 1, zh, zi, wrap_b, wrap_o, wrap_e, wrap_m, rw2, Xe, Qe)
        TN2 = wp.max(N2, TFLOOR * EA[i - 1])
        Kbb = wp.outer(gb2, gb2) * kax2
        Kba = wp.outer(gb2, ga2) * kax2
        F = F - gb2 * N2
        Kd = Kd + Kbb * (cs + theta * cb) + HbbN2 * (TN2 * cs)
        Kn = Kn + (Kbb * dv[i] + Kba * dv[i - 1]) * (cs + theta * cb) \
            + (HbbN2 * dv[i] + wp.transpose(HabN2) * dv[i - 1]) * (TN2 * cs)
        if wrap_k[i - 1] > f64(0.0):
            du2 = wrap_body_motion(i - 1, wrap_b, wrap_o, Xe, Qe, Xs, Qs)
            Ja2 = -ga2 * f64(0.5)
            Jb2 = gb2 * f64(0.5)
            kw2 = wrap_k[i - 1]
            u02 = wp.dot(Ja2, v[i - 1] * dt - du2) + wp.dot(Jb2, v[i] * dt - du2)
            Kn = Kn - Jb2 * (kw2 * u02 * dt)
            Kd = Kd + wp.outer(Jb2, Jb2) * (kw2 * theta * dt * dt)
            Je2 = wrap_lateral(i - 1, zh, zi, ga2, gb2, wrap_b, wrap_o, wrap_e, wrap_m, rw2, Xe, Qe) * f64(0.5)
            ue02 = wp.dot(Je2, v[i - 1] * dt - du2) + wp.dot(Je2, v[i] * dt - du2)
            Kn = Kn - Je2 * (kw2 * ue02 * dt)
            Kd = Kd + wp.outer(Je2, Je2) * (kw2 * theta * dt * dt)
    elif i > first:
        zh = x[i - 1] + (v[i - 1] + dv[i - 1] * theta) * (theta * dt)
        N2, n2, Ka2, KgN2, Kg02 = relin_force(x[i - 1], x[i], zh, zi, l0[i - 1], EA[i - 1], dt, theta, beta)
        if wrap_b[(i - 1) * WRAP_K] >= 0:
            N2, n2, Ka2, KgN2, Kg02 = relin_force_from(x[i - 1], x[i], zh, zi, l0[i - 1], EA[i - 1], dt, theta, beta,
                                                       wrap_len(i - 1, x[i - 1], x[i], wrap_b, wrap_o, wrap_e,
                                                                wrap_m, wrap_radius(i - 1, rad), Xs, Qs))
        KN2 = Ka2 * (cs + theta * cb) + KgN2 * cs
        vturn2 = wp.cross(neighbour_turn(i - 1, first, last, seg_w), x[i] - x[i - 1])
        vr2 = v[i] - v[i - 1]
        F = F - n2 * N2
        Kd = Kd + KN2 + Kg02 * cb
        Kn = Kn + KN2 * (dv[i] - dv[i - 1]) - Kg02 * ((vr2 - vturn2) * cb)
    D[i] = identity3() * mass[i] + Kd
    rhs[i] = F * dt + Kn


@wp.func
def projector(t: int, n: vec3d):
    I3 = identity3()
    if t == C_SLIP:
        return I3 - wp.outer(n, n)
    if t != C_FREE:
        return zero3()
    return I3


@wp.func
def projector2(t: int, n: vec3d, n2: vec3d):
    """projector, for a slipping particle that may slide in a CREASE
    (SolverSettings.crease, rung P.6): with a second normal n2 (nonzero)
    the particle is held on both planes and free only along the line they
    share.  With n2 zero it is projector, the same arithmetic."""
    P = projector(t, n)
    if t == C_SLIP and wp.length(n2) > f64(0.0):
        e2 = wp.normalize(n2 - n * wp.dot(n, n2))
        P = P - wp.outer(e2, e2)
    return P


@wp.func
def sel_normal2(t: int, i: int, cn2_slip: wp.array(dtype=vec3d)):
    """The crease's second normal of a slipping particle (zero: none)."""
    if t == C_SLIP:
        return cn2_slip[i]
    return vec3d()


# k_cable_known: a crease's two walls must turn by more than this from facing
# each other (1 - cos^2 of the angle between their normals; 2e-3 ~ 2.6 deg)
CREASE_MIN_DET = wp.constant(f64(2e-3))


@wp.func
def crease_feature(pl: vec3d, b: int, n1: vec3d, r: f64, mesh_id: wp.uint64,
                   mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                   vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
                   fpn: wp.array(dtype=vec3d)):
    """For a slipping particle at body-frame point pl whose closest feature's
    outward direction is n1: the feature of the body it ALSO penetrates
    (within SEAT_TOUCH r of touching) from a direction more than SEAT_ANGLE_DEG off
    n1 - the other wall of a crease it is pressed into.  Returns (found,
    its outward direction, the point a particle of radius r rests at on its
    plane), body frame; the deepest such feature if several.  The faces are
    gathered as contact_query's are (float32, seat_hit's touch test: a
    flat face's neighbours' edges are not a second wall) and the chosen
    one's closest point recomputed in float64.  Why (rung P.6): a slip is
    held to ONE plane (k_cable_known), and a cord pulled along a slot's
    corner - pressed on its floor and its side wall, rounding the edge at
    the bottom of a tackle's U - slid on the floor's plane straight into
    the wall, microns in a substep (its pull into the wall over the
    segments' geometric stiffness), and the refresh pushed it back out: a
    jump no force accounts for, tens of newtons on the 60 um segments
    round the edge, and the cords of mk2's r4 ran away within a
    millisecond at any substep."""
    h = r * (f64(1.0) + SEAT_TOUCH) + f64(1e-9)
    hv = vec3d(h, h, h)
    query = wp.mesh_query_aabb(mesh_id, to_f32(pl - hv), to_f32(pl + hv))
    k = int(0)
    best = int(-1)
    p32 = to_f32(pl)
    n1f = to_f32(n1)
    bestd = wp.float32(h)
    while wp.mesh_query_aabb_next(query, k):
        dist, dn, ft, tc = seat_hit(p32, mesh_id, k, fpn, face_off[b])
        if tc == 1 and dist < bestd and wp.dot(dn, n1f) < wp.float32(SEAT_COS):
            bestd = dist
            best = k
    if best < 0:
        return 0, vec3d(), vec3d()
    gf = face_off[b] + best
    vo = vert_off[b]
    a = mverts[vo + mfaces[3 * gf]]
    bb = mverts[vo + mfaces[3 * gf + 1]]
    cc = mverts[vo + mfaces[3 * gf + 2]]
    c, feat = closest_point_triangle(pl, a, bb, cc)
    d = pl - c
    dist64 = wp.length(d)
    if dist64 >= h or dist64 <= f64(1e-12):
        return 0, vec3d(), vec3d()
    n2 = d / dist64
    if wp.dot(n2, n1) >= SEAT_COS:
        return 0, vec3d(), vec3d()
    # a wall it touches (within the seat's touch band, SEAT_TOUCH r) but
    # does not yet press holds it where it is (it may not come closer this
    # substep: a speculative contact, as k_particle_contacts' entry); one it
    # is inside, at the radius
    return 1, n2, c + n2 * wp.max(dist64, r)


@wp.func
def sel_normal(t: int, i: int, cnormal: wp.array(dtype=vec3d), cn_slip: wp.array(dtype=vec3d)):
    """The constraint normal a particle uses in its current state: a slipping
    particle's is the tangent plane's at the theta-point of its slide
    (k_cable_known), a stuck one's the surface normal at its stuck point."""
    if t == C_SLIP:
        return cn_slip[i]
    return cnormal[i]


@wp.func
def sel_known(t: int, i: int, dv_known: wp.array(dtype=vec3d), dv_slip: wp.array(dtype=vec3d)):
    if t == C_SLIP:
        return dv_slip[i]
    return dv_known[i]


@wp.kernel
def k_cable_constrain(cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                      ctype: wp.array(dtype=int), cnormal: wp.array(dtype=vec3d), dv_known: wp.array(dtype=vec3d),
                      cn_slip: wp.array(dtype=vec3d), dv_slip: wp.array(dtype=vec3d),
                      fric_force: wp.array(dtype=vec3d), cfmode: wp.array(dtype=int),
                      ckt: wp.array(dtype=f64), cub: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d),
                      dt: f64, theta: f64,
                      D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                      Dp: wp.array(dtype=mat33d), Up: wp.array(dtype=mat33d), bp: wp.array(dtype=vec3d),
                      cn_used: wp.array(dtype=vec3d), cn2_slip: wp.array(dtype=vec3d),
                      cn2_used: wp.array(dtype=vec3d)):
    """Apply each particle's projector P (free: I; stick/pin/fixed: 0; slip:
    tangent plane): solve P A P dv' = P (b - A (I-P) dv_known), dv = P dv'
    + (I-P) dv_known.  A slipping particle's sliding friction (friction_at,
    its coefficient set by k_friction_update) is added here, to its
    diagonal block and right-hand side, not in the assembly, because the
    friction iteration changes it, and the states, between solves of the
    same substep."""
    i = wp.tid()
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    I3 = identity3()
    t = ctype[i]
    ni = sel_normal(t, i, cnormal, cn_slip)
    n2i = sel_normal2(t, i, cn2_slip)
    cn_used[i] = ni
    cn2_used[i] = n2i
    P = projector2(t, ni, n2i)
    ki = sel_known(t, i, dv_known, dv_slip)
    b = rhs[i] - D[i] * ((I3 - P) * ki)
    Df = zero3()
    if t == C_SLIP:
        if cfmode[i] == 1:
            b = b + fric_force[i] * dt
        else:
            # the damper -k_t u_t (friction_at), u_t = ((v + theta dv) dt -
            # body motion) on the tangent plane: its dv part on the left,
            # the rest on the right
            Pt = projector2(t, ni, n2i)
            Df = Pt * (ckt[i] * theta * dt * dt)
            b = b - Pt * ((v[i] * dt - cub[i]) * (ckt[i] * dt))
    if i < last:
        tn = ctype[i + 1]
        Pn = projector2(tn, sel_normal(tn, i + 1, cnormal, cn_slip), sel_normal2(tn, i + 1, cn2_slip))
        b = b - U[i] * ((I3 - Pn) * sel_known(tn, i + 1, dv_known, dv_slip))
        Up[i] = P * U[i] * Pn
    else:
        Up[i] = zero3()
    if i > first:
        tm = ctype[i - 1]
        Pm = projector2(tm, sel_normal(tm, i - 1, cnormal, cn_slip), sel_normal2(tm, i - 1, cn2_slip))
        b = b - wp.transpose(U[i - 1]) * ((I3 - Pm) * sel_known(tm, i - 1, dv_known, dv_slip))
    Dp[i] = P * (D[i] + Df) * P + (I3 - P)
    bp[i] = P * b + (I3 - P) * ki


@wp.kernel
def k_chain_chunks(chunk_a: wp.array(dtype=int), chunk_b: wp.array(dtype=int),
                   chunk_l: wp.array(dtype=int), chunk_r: wp.array(dtype=int),
                   Dp: wp.array(dtype=mat33d), Up: wp.array(dtype=mat33d), bp: wp.array(dtype=vec3d),
                   Di: wp.array(dtype=mat33d), y: wp.array(dtype=vec3d), ZL: wp.array(dtype=mat33d),
                   xa: wp.array(dtype=vec3d), xb: wp.array(dtype=vec3d),
                   XLa: wp.array(dtype=mat33d), XLb: wp.array(dtype=mat33d),
                   XRa: wp.array(dtype=mat33d), XRb: wp.array(dtype=mat33d)):
    """Partitioned block-tridiagonal solve, step 1 of 3 (one thread per
    chunk).  A cable's particles are split into chunks of up to CHAIN_CHUNK
    interior particles separated by single 'separator' particles.  With the
    separators' values unknown, each chunk's interior I satisfies
        A_II x_I = b_I - E_a C_L x_sL - E_b C_R x_sR,
    C_L = Up[a-1]^T the coupling of its first particle a to the separator
    before it, C_R = Up[b] of its last particle b to the one after.  Block
    Thomas on A_II gives, at a and b only (all the reduced system needs),
    the three parts of x_I: A_II^-1 b_I (xa, xb), A_II^-1 E_a C_L (XLa, XLb)
    and A_II^-1 E_b C_R (XRa, XRb).  The factorisation (Di) is kept for step
    3.  A chunk with no separator before (after) it has C_L (C_R) = 0.

    Why partitioned (rung 1.4): the Thomas recurrence is serial along the
    cable, one GPU thread doing ~2 us of float64 3x3 work per particle; a
    cable of 1500 particles cost 16 ms a substep, and the 2 s slide over a
    lip needs ~5400 at the cord-radius spacing the edge asks for, with nine
    solves per substep.  (CHAIN_CHUNK 64 to 96 measured best there, 9.3 ms
    a substep in all; 24 and 128 cost 12 and 11 ms.)  Split, the serial depth is ~3 x CHAIN_CHUNK here
    plus one step per separator in step 2.  The system is symmetric
    positive definite (the cable's stiffness plus mass, with constrained
    directions replaced by the identity), so eliminating the chunks first
    needs no pivoting and the separators' Schur complement is again SPD.
    A cable of up to CHAIN_CHUNK particles is one chunk, no separators, and
    steps 1 and 3 are then exactly the serial Thomas solve."""
    k = wp.tid()
    a = chunk_a[k]
    b = chunk_b[k]
    I3 = identity3()
    CL = zero3()
    if chunk_l[k] >= 0:
        CL = wp.transpose(Up[a - 1])
    Di[a] = wp.inverse(Dp[a])
    y[a] = Di[a] * bp[a]
    ZL[a] = Di[a] * CL
    for i in range(a + 1, b + 1):
        Lm = wp.transpose(Up[i - 1])
        S = Dp[i] - Lm * (Di[i - 1] * Up[i - 1])
        Di[i] = wp.inverse(S)
        y[i] = Di[i] * (bp[i] - Lm * y[i - 1])
        ZL[i] = Di[i] * (-(Lm * ZL[i - 1]))
    CR = zero3()
    if chunk_r[k] >= 0:
        CR = Up[b]
    # back-substitution, carried for the three right-hand sides at once;
    # only the values at a and b are kept
    xv = y[b]
    XL = ZL[b]
    XR = Di[b] * CR
    xb[k] = xv
    XLb[k] = XL
    XRb[k] = XR
    for m in range(1, b - a + 1):
        i = b - m
        G = Di[i] * Up[i]
        xv = y[i] - G * xv
        XL = ZL[i] - G * XL
        XR = -(G * XR)
    xa[k] = xv
    XLa[k] = XL
    XRa[k] = XR


@wp.kernel
def k_chain_separators(c_sep0: wp.array(dtype=int), c_sep1: wp.array(dtype=int), sep_node: wp.array(dtype=int),
                       sep_lc: wp.array(dtype=int), sep_rc: wp.array(dtype=int),
                       Dp: wp.array(dtype=mat33d), Up: wp.array(dtype=mat33d), bp: wp.array(dtype=vec3d),
                       xa: wp.array(dtype=vec3d), xb: wp.array(dtype=vec3d),
                       XLa: wp.array(dtype=mat33d), XLb: wp.array(dtype=mat33d),
                       XRa: wp.array(dtype=mat33d), XRb: wp.array(dtype=mat33d),
                       Si: wp.array(dtype=mat33d), SU: wp.array(dtype=mat33d), sy: wp.array(dtype=vec3d),
                       dv: wp.array(dtype=vec3d)):
    """Step 2 of 3 (one thread per cable): the separators' reduced system.
    Separator s sits between chunk L (last particle b) and chunk R (first
    particle a); substituting x_b and x_a from step 1 into its row
        Dp[s] x_s + Up[s-1]^T x_b + Up[s] x_a = bp[s]
    leaves a block-tridiagonal system in the separators alone (coupled to
    the previous separator through chunk L's XLb, to the next through chunk
    R's XRa), solved by block Thomas.  Its solution goes straight into dv."""
    c = wp.tid()
    j0 = c_sep0[c]
    j1 = c_sep1[c]
    if j1 <= j0:
        return
    for j in range(j0, j1):
        s = sep_node[j]
        lc = sep_lc[j]
        rc = sep_rc[j]
        Ul = wp.transpose(Up[s - 1])
        Ur = Up[s]
        Sd = Dp[s] - Ul * XRb[lc] - Ur * XLa[rc]
        r = bp[s] - Ul * xb[lc] - Ur * xa[rc]
        SU[j] = -(Ur * XRa[rc])               # to the next separator (zero for the last: XRa is)
        if j > j0:
            Lo = -(Ul * XLb[lc])              # to the previous separator
            Sd = Sd - Lo * (Si[j - 1] * SU[j - 1])
            r = r - Lo * sy[j - 1]
        Si[j] = wp.inverse(Sd)
        sy[j] = Si[j] * r
    xs = sy[j1 - 1]
    dv[sep_node[j1 - 1]] = xs
    for m in range(1, j1 - j0):
        j = j1 - 1 - m
        xs = sy[j] - Si[j] * (SU[j] * xs)
        dv[sep_node[j]] = xs


@wp.kernel
def k_chain_backsolve(chunk_a: wp.array(dtype=int), chunk_b: wp.array(dtype=int),
                      chunk_l: wp.array(dtype=int), chunk_r: wp.array(dtype=int),
                      Up: wp.array(dtype=mat33d), bp: wp.array(dtype=vec3d),
                      Di: wp.array(dtype=mat33d), y: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d)):
    """Step 3 of 3 (one thread per chunk): with the separators known, each
    chunk's interior is a tridiagonal solve whose end rows carry the
    separators' coupling on the right-hand side; step 1's factorisation is
    reused."""
    k = wp.tid()
    a = chunk_a[k]
    b = chunk_b[k]
    ba = bp[a]
    if chunk_l[k] >= 0:
        ba = ba - wp.transpose(Up[a - 1]) * dv[a - 1]
    y[a] = Di[a] * ba
    for i in range(a + 1, b + 1):
        bi = bp[i]
        if i == b and chunk_r[k] >= 0:
            bi = bi - Up[b] * dv[b + 1]
        y[i] = Di[i] * (bi - wp.transpose(Up[i - 1]) * y[i - 1])
    if a == b and chunk_r[k] >= 0:
        y[a] = Di[a] * (ba - Up[b] * dv[b + 1])
    dv[b] = y[b]
    for m in range(1, b - a + 1):
        j = b - m
        dv[j] = y[j] - Di[j] * (Up[j] * dv[j + 1])


@wp.func
def row_residual(i: int, first: int, last: int, D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d),
                 rhs: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d)):
    r = D[i] * dv[i] - rhs[i]
    if i < last:
        r = r + U[i] * dv[i + 1]
    if i > first:
        r = r + wp.transpose(U[i - 1]) * dv[i - 1]
    return r


@wp.kernel
def k_cable_apply(x: wp.array(dtype=vec3d), xp: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d),
                  cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                  D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                  dv: wp.array(dtype=vec3d), ctype: wp.array(dtype=int), cnormal: wp.array(dtype=vec3d),
                  fric_force: wp.array(dtype=vec3d), cfmode: wp.array(dtype=int),
                  ckt: wp.array(dtype=f64), cub: wp.array(dtype=vec3d), cslide: wp.array(dtype=f64),
                  dt: f64, theta: f64, decay: f64, reaction: wp.array(dtype=vec3d), cn2: wp.array(dtype=vec3d)):
    i = wp.tid()
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    # reaction force on a constrained particle: the residual of its
    # unconstrained row, less the sliding friction (which the row's
    # right-hand side did not carry; k_cable_constrain added it), so that
    # `reaction` is the constraint force alone
    t = ctype[i]
    n2 = sel_normal2(t, i, cn2)
    Ff = friction_at(i, t, cfmode, ckt, fric_force, cnormal[i], n2, v, dv, cub, dt, theta)
    r = row_residual(i, first, last, D, U, rhs, dv) - Ff * dt
    if t == C_FREE:
        reaction[i] = vec3d()
    else:
        reaction[i] = r / dt
    if t == C_SLIP:
        # the friction applied, and the slide it was applied over: the next
        # substep's start (warm: a steady slide is the passes' fixed point)
        # and k_particle_contacts' test for a stopped slide
        u = (v[i] + dv[i] * theta) * dt - cub[i]
        ut = u - cnormal[i] * wp.dot(u, cnormal[i])
        if wp.length(n2) > f64(0.0):
            ut = projector2(t, cnormal[i], n2) * u
        sl = wp.length(ut)
        fric_force[i] = Ff
        ckt[i] = wp.length(Ff) / wp.max(sl, SLIDE_EPS)
        cslide[i] = sl
        cfmode[i] = 0
    xp[i] = x[i]
    x[i] = x[i] + (v[i] + dv[i] * theta) * dt
    # Constrained directions (all three for fixed / pinned / stuck, the
    # normal for slipping) land exactly where k_cable_known put them, so
    # their velocity is the mean over the substep, v + theta dv = u / dt,
    # not the theta-method's end velocity v + dv = 2 u / dt - v (at theta =
    # 0.5): that one alternates sign every substep for a particle resting on
    # a surface or starting to move with a pulled end, and through K v in
    # its neighbours' rows it pumped energy into the cord until a cable over
    # a cylinder blew up within 20 ms (rung 1.1; no level-0 rung has a cable
    # touching a body).  Free directions keep the theta-method's update.
    I3 = identity3()
    P = projector2(ctype[i], cnormal[i], n2)
    v[i] = P * (v[i] + dv[i]) * decay + (I3 - P) * (v[i] + dv[i] * theta)


@wp.kernel
def k_cable_known(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), ctype: wp.array(dtype=int),
                  cbody: wp.array(dtype=int), clocal: wp.array(dtype=vec3d), cnormal_local: wp.array(dtype=vec3d),
                  X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                  Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd), ftarget: wp.array(dtype=vec3d),
                  rad: wp.array(dtype=f64), mesh: wp.array(dtype=wp.uint64),
                  mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                  vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                  fown: wp.array(dtype=int), margin: f64,
                  dt: f64, theta: f64, dv_known: wp.array(dtype=vec3d), cnormal: wp.array(dtype=vec3d),
                  dv_slip: wp.array(dtype=vec3d), cn_slip: wp.array(dtype=vec3d),
                  dv: wp.array(dtype=vec3d), use_iter: int, cub: wp.array(dtype=vec3d),
                  crease: int, cn2_slip: wp.array(dtype=vec3d), cdrop: wp.array(dtype=int),
                  gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW),
                  cand_pt: wp.array(dtype=vec3d), cand_n: wp.array(dtype=int), cand_j: wp.array(dtype=int)):
    """The velocity change every constrained particle must make this substep
    so that it lands where it must: pinned/stuck particles on their body
    point; slipping ones on the (moving) surface, normal direction only;
    fixed ones on their world target (their start, or where a `motion`
    table has moved it by the end of this substep).

    A slipping particle's plane is the surface's tangent plane at the point
    it passes at the theta-point of the substep (its start in the body's
    start pose blended with its free prediction in the body's end pose),
    not where it started (rung 1.1).  The reaction acts along that plane's
    normal; taken from the start point, it lags the slide by v dt / R on a
    curve of radius R, and its tangential part, summed over a wrap whose
    normal forces add to T x (wrap angle), is a drag of T x angle x
    theta v dt / R: 0.24 % of the tension per 0.1 m/s on a 20 mm pulley at
    0.1 ms, which a frictionless pulley must not have.  At the theta-point
    the lag cancels to first order.  The particle then ends a second-order
    distance off the surface, which the contact refresh projects away.

    With use_iter (the passes after the first, rung 1.4) the slide's end is
    the last pass's iterate, x + (v + theta dv) dt, not the free prediction
    x + v dt: the plane is then the tangent plane where the particle is
    actually going, and at the passes' fixed point the particle ends ON the
    surface (the plane at the closest point of its own end).  Over a lip's
    edge, which the cord's centre rounds on a circle of the cord's radius,
    a particle at 0.44 m/s turns 14 deg about the edge in a 0.1 ms substep;
    held to the plane of its free prediction it ended microns off the
    circle, and on a 90 um segment a micron sideways is EA (1 um / 90 um)^2
    / 2 = 0.6 N of stretch when the refresh projects it back."""
    i = wp.tid()
    t = ctype[i]
    dv_known[i] = vec3d()
    dv_slip[i] = vec3d()
    if crease != 0:
        cn2_slip[i] = vec3d()
        if use_iter == 0:
            cdrop[i] = 0
    if t == C_FREE:
        return
    u = vec3d()
    if t == C_FIXED:
        u = ftarget[i] - x[i]
    else:
        b = cbody[i]
        pw = body_point(X[b], Q[b], clocal[i])
        n = wp.quat_rotate(Q[b], cnormal_local[i])
        u = pw - x[i]
        # the substep's motion of the body point under the particle, which
        # its friction's slide is measured against (k_friction_update)
        cub[i] = pw - body_point(Xp[b], Qp[b], clocal[i])
        cnormal[i] = n
        # A contact particle gets both targets: the stuck one above and the
        # slipping one here, because the friction iteration may move it
        # between the two states within this substep (k_friction_update).
        if t == C_STICK or t == C_SLIP:
            ns = n
            ps = pw
            pl0 = body_local(Xp[b], Qp[b], x[i])
            xe = x[i] + v[i] * dt
            if use_iter != 0:
                xe = x[i] + (v[i] + dv[i] * theta) * dt
            pl1 = body_local(X[b], Q[b], xe)
            pm = pl0 * (f64(1.0) - theta) + pl1 * theta
            if gofs[2 * b + 1] > 0:
                # a guided body (rung G.2): the nearest guide's plane, and
                # a crease's second wall from its guides (_guide_contact)
                gj, gh = gc.g_nearest_cached(pm, b, rad[i] + margin, i, X.shape[0], rad[i] + margin, gofs, guides,
                                              cand_pt, cand_n, cand_j)
                if wp.abs(gh.sd) <= rad[i] + margin:
                    ns = wp.quat_rotate(Q[b], gh.n)
                    ps = body_point(X[b], Q[b], gh.cp + gh.n * rad[i])
                    if crease != 0 and cdrop[i] == 0:
                        gfound, gn2l, gp2l = gc.g_crease(pm, b, gh.n, rad[i], gofs, guides, SEAT_TOUCH, SEAT_COS)
                        gn2 = wp.quat_rotate(Q[b], gn2l)
                        gcc = wp.dot(ns, gn2)
                        gdet = f64(1.0) - gcc * gcc
                        if gfound != 0 and gdet > CREASE_MIN_DET:
                            gp2 = body_point(X[b], Q[b], gp2l)
                            ga1 = wp.dot(ps - x[i], ns)
                            ga2 = wp.dot(gp2 - x[i], gn2)
                            gal = (ga1 - gcc * ga2) / gdet
                            gbe = (ga2 - gcc * ga1) / gdet
                            cn_slip[i] = ns
                            cn2_slip[i] = gn2
                            dv_slip[i] = ((ns * gal + gn2 * gbe) / dt - v[i]) / theta
                            dv_known[i] = (u / dt - v[i]) / theta
                            return
                cn_slip[i] = ns
                dv_slip[i] = (ns * (wp.dot(ps - x[i], ns)) / dt - v[i]) / theta
                dv_known[i] = (u / dt - v[i]) / theta
                return
            q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pm), wp.float32(rad[i] + margin))
            if q.result:
                # the closest feature's plane, never a seat's (rung 1.5): a
                # particle in a seat is held there (seat_holds), and one
                # slipping touches the feature it slides on - a seat's mean
                # plane let a bead slide across a rim's centre and turned
                # under it as it went (SEAT_TOUCH)
                sd, dirn, cl = face_distance(pm, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
                ns = wp.quat_rotate(Q[b], dirn)
                ps = body_point(X[b], Q[b], cl + dirn * rad[i])
                if crease != 0 and cdrop[i] == 0:
                    # a crease (SolverSettings.crease; crease_feature):
                    # the second wall it is pressed into holds it too, and
                    # it lands on both planes, moved only within their span
                    found, n2l, p2l = crease_feature(pm, b, dirn, rad[i], mesh[b], mverts, mfaces, vert_off,
                                                     face_off, fpn)
                    n2 = wp.quat_rotate(Q[b], n2l)
                    cc = wp.dot(ns, n2)
                    det = f64(1.0) - cc * cc
                    # two walls that FACE each other (normals within ~2.6 deg
                    # of opposite: a slot no wider than the cord, not a
                    # corner) have no crease line to slide along, and the two
                    # planes' system is singular - det 0 made the drive's
                    # dv_slip NaN between two faces of A's chamber at 92.5 ms
                    # of rung 4.1's cascade; the closest one holds it alone
                    if found != 0 and det > CREASE_MIN_DET:
                        p2 = body_point(X[b], Q[b], p2l)
                        a1 = wp.dot(ps - x[i], ns)
                        a2 = wp.dot(p2 - x[i], n2)
                        al = (a1 - cc * a2) / det
                        be = (a2 - cc * a1) / det
                        cn_slip[i] = ns
                        cn2_slip[i] = n2
                        dv_slip[i] = ((ns * al + n2 * be) / dt - v[i]) / theta
                        dv_known[i] = (u / dt - v[i]) / theta
                        return
            cn_slip[i] = ns
            dv_slip[i] = (ns * (wp.dot(ps - x[i], ns)) / dt - v[i]) / theta
    dv_known[i] = (u / dt - v[i]) / theta


@wp.func
def friction_at(i: int, t: int, cfmode: wp.array(dtype=int), ckt: wp.array(dtype=f64),
                fric_force: wp.array(dtype=vec3d), n: vec3d, n2: vec3d,
                v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d), cub: wp.array(dtype=vec3d), dt: f64, theta: f64):
    """A slipping particle's sliding friction at the solve's iterate dv (rung
    1.4): the damper -k_t u_t, u_t its tangential slide over the substep
    relative to the body point under it, k_t = mu N / max(last slide,
    SLIDE_EPS) (ckt, set by k_friction_update); or, in the pass after it
    breaks loose from stick (cfmode 1), the fixed force fric_force.  Zero
    for any other state."""
    if t != C_SLIP:
        return vec3d()
    if cfmode[i] == 1:
        return fric_force[i]
    u = (v[i] + dv[i] * theta) * dt - cub[i]
    if wp.length(n2) > f64(0.0):
        return -(projector2(t, n, n2) * u) * ckt[i]
    return -(u - n * wp.dot(u, n)) * ckt[i]


@wp.func
def seat_slips(i: int, x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d),
               dt: f64, theta: f64, b: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd), R: vec3d,
               mu: f64, rad: wp.array(dtype=f64), mesh: wp.array(dtype=wp.uint64),
               mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
               vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
               margin: f64, gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW),
               cand_pt: wp.array(dtype=vec3d), cand_n: wp.array(dtype=int), cand_j: wp.array(dtype=int)):
    """k_friction_update's test for a stuck particle in a seat: 1 if the
    seat (seat_holds, friction mu) cannot supply its reaction R at the
    iterate's end point, 0 if it can (or nothing is found there).  On a
    guided body (rung G.2) the guides' seat (_guide_contact.g_seat_holds)."""
    xi = x[i] + (v[i] + dv[i] * theta) * dt
    plh = body_local(X[b], Q[b], xi)
    if gofs[2 * b + 1] > 0:
        gj, gh = gc.g_nearest_cached(plh, b, rad[i] + margin, i, X.shape[0], rad[i] + margin, gofs, guides,
                                      cand_pt, cand_n, cand_j)
        if wp.abs(gh.sd) > rad[i] + margin:
            return 0
        return 1 - gc.g_seat_holds(plh, b, gj, rad[i], wp.quat_rotate_inv(Q[b], R), mu, gofs, guides, SEAT_BAND,
                                   SEAT_TOUCH)
    qh = wp.mesh_query_point_sign_normal(mesh[b], to_f32(plh), wp.float32(rad[i] + margin))
    if not qh.result:
        return 0
    return 1 - seat_holds(plh, b, qh.face, rad[i], wp.quat_rotate_inv(Q[b], R), mu, mesh[b],
                          mverts, mfaces, vert_off, face_off, fpn)


@wp.kernel
def k_friction_update(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d),
                      cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                      D: wp.array(dtype=mat33d), U: wp.array(dtype=mat33d), rhs: wp.array(dtype=vec3d),
                      ctype: wp.array(dtype=int), cbody: wp.array(dtype=int), clocal: wp.array(dtype=vec3d),
                      cn_used: wp.array(dtype=vec3d), cnormal: wp.array(dtype=vec3d),
                      fric_force: wp.array(dtype=vec3d),
                      cfmode: wp.array(dtype=int), ckt: wp.array(dtype=f64), cub: wp.array(dtype=vec3d),
                      X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                      pmat: wp.array(dtype=int), bmat: wp.array(dtype=int), mu_table: wp.array2d(dtype=f64),
                      l0: wp.array(dtype=f64), EA: wp.array(dtype=f64), mass: wp.array(dtype=f64), g: vec3d,
                      dt: f64, theta: f64, allow_release: int,
                      cseat: wp.array(dtype=int), rad: wp.array(dtype=f64), mesh: wp.array(dtype=wp.uint64),
                      mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                      vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                      margin: f64, cn2_used: wp.array(dtype=vec3d), cdrop: wp.array(dtype=int),
                      wrap_b: wp.array(dtype=int), wrap_o: wp.array(dtype=vec3d), wrap_e: wp.array(dtype=vec3d),
                      wrap_m: wp.array(dtype=mat44d), gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW),
                      cand_pt: wp.array(dtype=vec3d), cand_n: wp.array(dtype=int), cand_j: wp.array(dtype=int)):
    """One pass of the Coulomb friction iteration (rungs 1.2, 1.4), between
    two solves of the same substep.  From the trial solve: each contact
    particle's constraint force R (the residual of its row, less its sliding
    friction at the iterate), its normal part N and tangential part Rt.

    - N <= 0: the surface would have to pull; the particle is released now
      - unless allow_release is 0 (the substep's last FREEZE passes, in
      which the Newton steps settle on the contacts as they are; N is then
      taken as 0).  If a later trial carries a released particle back into
      the body, k_contact_catch holds it again, its friction coefficient
      kept from before.
    - Stuck, |Rt| > mu N: it slips; for the next pass its friction is the
      fixed force mu N along Rt (the force that would have held it, so it
      can slow the slide but never reverse it) (cfmode 1).
    - Slipping: friction is a tangential DAMPER, -k_t (slide), with
      k_t = mu N / max(|slide|, SLIDE_EPS), N and the slide this trial's.
      At the fixed point that is Coulomb's mu N against the slide; while
      the passes converge it is a force that opposes whatever tangential
      motion the next solve makes, so it can only take energy out.

    Why the damper (rung 1.4), and why slip never turns to stick inside the
    passes.  The old update turned a slipping particle to stick when a trial
    showed its slide stopped or reversed, and friction was mu N along a
    remembered direction.  Over a 0.5 mm lip at 0.44 m/s a trial's iterate
    is never exactly converged (a segment there turns 0.25 rad a substep):
    one pass's few newtons of unconverged tension reversed a slide, stuck a
    particle the cord was dragging at 0.44 m/s, the next pass's reaction
    released a neighbour, which fell microns into the edge, and the cord
    blew up.  Coulomb friction as a damper whose coefficient is updated
    from the last slide (the iteratively-reweighted form of |slide|, a
    majorise-minimise iteration for the friction's dissipation) has no
    states to flip: a slider whose trial slide shrinks feels a stiffer
    damper and stops (k_t -> mu N / SLIDE_EPS, a stick to SLIDE_EPS per
    substep), one dragged harder slides, and a phantom pull lasting one pass
    changes one pass's coefficient, nothing more.  The stick state proper is
    reached from slip at the end of a substep whose slide was under
    SLIDE_EPS (k_particle_contacts), and left, as before, when the stuck
    reaction exceeds mu N.  Why the damper is not used for stick -> slip:
    from rest (slide 0) its coefficient starts infinite and the slide could
    only grow by |Rt| / (mu N) a pass.  Tried and not kept: Coulomb's law
    linearised about the last slide's direction (mu N along it, the damper
    only across it), which converges faster while sliding; a slow, slack
    cord's slides changed direction pass by pass, the fixed force followed
    them, and the lip's cord blew up within 3 ms of the start.

    Why a released particle is no longer re-held without friction (rung
    1.2's rule, for a release / re-stick cycle that ended stuck and pinned a
    tangent point): with slip a damper there is no stick to end in, and
    over the lip, where unconverged passes released and re-caught the
    corner's particles every few substeps, the frictionless re-holds took a
    third of the edge's friction away (the ratio at mu 0.3 fell from 1.60
    to 1.32-1.46).  And why no decision before pass FIRST_DECISION: the
    first two iterates still carry newtons of turning stretch; a corner
    particle read N < 0 from one, was released, fell 45 um into the edge
    within the next pass and was thrown out at 200 N.

    Convergence.  N is the previous pass's (a fixed-point iteration): round
    a wrap, friction moves tension and tension sets N (rung 1.2).  The
    iteration starts warm: states, k_t and the friction forces carry over
    from the last substep, and a steady slide is already its fixed point.

    The normal load friction is taken from: the reaction, but never more
    than the cord can press with - its two segments' tensions and its
    weight, resolved on the normal (rung 1.2: a slack segment's linearised
    stiffness puts pushes into a stuck particle's reaction; a slack 540 deg
    wrap blew up).  Since rung 1.4 the tensions and directions are the
    iterate's, at the end of the substep, like the reaction they bound:
    taken from the start of the substep, the bound lagged the turn of a
    particle just arriving on a lip's edge (none, at the start, for a
    particle still on the straight run), cut its friction, and never cut
    that of the one leaving (whose start turn was larger than its end one),
    a bias that made friction weaken with speed."""
    i = wp.tid()
    t = ctype[i]
    b = cbody[i]
    if b < 0:
        return
    if t != C_STICK and t != C_SLIP:
        return
    mu = mu_table[pmat[i], bmat[b]]
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c] - 1
    n = cn_used[i]
    n2 = sel_normal2(t, i, cn2_used)
    Ff = friction_at(i, t, cfmode, ckt, fric_force, n, n2, v, dv, cub, dt, theta)
    R = (row_residual(i, first, last, D, U, rhs, dv) - Ff * dt) / dt
    N = wp.dot(R, n)
    crease = int(0)
    lam2 = f64(0.0)
    if wp.length(n2) > f64(0.0):
        # A slip in a crease (SolverSettings.crease): the reaction is the
        # two walls' pushes, R = l1 n + l2 n2 (+ friction).  A wall that
        # would have to pull lets go of it for the rest of the substep
        # (cdrop); the floor's own release is the usual one, on l1.
        crease = 1
        cc = wp.dot(n, n2)
        r1 = wp.dot(R, n)
        r2 = wp.dot(R, n2)
        det = f64(1.0) - cc * cc
        N = (r1 - cc * r2) / det
        lam2 = (r2 - cc * r1) / det
        if lam2 <= f64(0.0):
            lam2 = f64(0.0)
            if allow_release != 0:
                cdrop[i] = 1
    if N <= f64(0.0):
        if allow_release != 0:
            # The surface would have to pull: the particle leaves it, here,
            # not a substep later (rung 1.2: left to the contact refresh, a
            # particle at a tangent point was released and at once
            # re-captured by speculative entry, stuck, and held the pulled
            # run against a reaction pointing INTO the cylinder).
            ctype[i] = C_FREE
            fric_force[i] = vec3d()
            cfmode[i] = 0
            return
        N = f64(0.0)
    if mu <= f64(0.0):
        ckt[i] = f64(0.0)
        if t == C_STICK and cseat[i] != 0:
            # a frictionless seat (rung 1.5) holds by its geometry alone
            # (seat_holds at mu 0); a pull it cannot hold slips the particle
            if seat_slips(i, x, v, dv, dt, theta, b, X, Q, R, f64(0.0), rad, mesh, mverts, mfaces, vert_off,
                          face_off, fpn, margin, gofs, guides, cand_pt, cand_n, cand_j) != 0:
                ctype[i] = C_SLIP
                cfmode[i] = 0
                fric_force[i] = vec3d()
        return
    # The cord's own press on the normal, at the iterate (see above).
    xi = x[i] + (v[i] + dv[i] * theta) * dt
    Fc = g * mass[i]
    na = vec3d()
    nb_ = vec3d()
    # a wrapped segment (rung 4.1) pulls along the cord's path at the
    # particle (-ga ahead, gb behind), with the wrapped length's tension
    wa = int(0)
    Lw = f64(0.0)
    ga = vec3d()
    gb = vec3d()
    pw = vec3d()
    al = f64(0.0)
    if i < last and wrap_b[i * WRAP_K] >= 0:
        xj = x[i + 1] + (v[i + 1] + dv[i + 1] * theta) * dt
        wa, Lw, ga, gb, pw, al = seg_wrap(i, xi, xj, wrap_b, wrap_o, wrap_e, wrap_m, wrap_radius(i, rad), X, Q)
    if wa != 0:
        na = -ga
        Fc = Fc + na * (EA[i] * wp.max(Lw / l0[i] - f64(1.0), f64(0.0)))
    elif i < last:
        d = x[i + 1] + (v[i + 1] + dv[i + 1] * theta) * dt - xi
        L = wp.length(d)
        na = d / L
        Fc = Fc + na * (EA[i] * wp.max(L / l0[i] - f64(1.0), f64(0.0)))
    wb = int(0)
    Lw2 = f64(0.0)
    ga2 = vec3d()
    gb2 = vec3d()
    pw2 = vec3d()
    al2 = f64(0.0)
    if i > first and wrap_b[(i - 1) * WRAP_K] >= 0:
        xh = x[i - 1] + (v[i - 1] + dv[i - 1] * theta) * dt
        wb, Lw2, ga2, gb2, pw2, al2 = seg_wrap(i - 1, xh, xi, wrap_b, wrap_o, wrap_e, wrap_m,
                                               wrap_radius(i - 1, rad), X, Q)
    if wb != 0:
        nb_ = gb2
        Fc = Fc - nb_ * (EA[i - 1] * wp.max(Lw2 / l0[i - 1] - f64(1.0), f64(0.0)))
    elif i > first:
        d2 = xi - x[i - 1] - (v[i - 1] + dv[i - 1] * theta) * dt
        L2 = wp.length(d2)
        nb_ = d2 / L2
        Fc = Fc - nb_ * (EA[i - 1] * wp.max(L2 / l0[i - 1] - f64(1.0), f64(0.0)))
    if crease != 0:
        # the cord's press, resolved on the two walls the same way, bounds
        # each wall's load; friction is mu x their sum (Coulomb at each)
        cc2 = wp.dot(n, n2)
        f1 = -wp.dot(Fc, n)
        f2 = -wp.dot(Fc, n2)
        det2 = f64(1.0) - cc2 * cc2
        N = wp.min(N, wp.max((f1 - cc2 * f2) / det2, f64(0.0))) + wp.min(lam2, wp.max((f2 - cc2 * f1) / det2, f64(0.0)))
    else:
        N = wp.min(N, wp.max(-wp.dot(Fc, n), f64(0.0)))
    # The friction coefficient a particle stands in for (rung 1.3).  A
    # particle is a point contact where the cord turns by delta between its
    # two segments; Coulomb's law at a point, friction mu N with N =
    # (T1 + T2) sin(delta / 2) along the bisector, holds a tension ratio of
    # (1 + mu tan(delta/2)) / (1 - mu tan(delta/2)) - more than the capstan's
    # e^(mu delta) for the length of cord the particle stands for, by
    # mu (1 + mu^2) delta^3 / 12 per particle.  On rung 1.2's 20 mm cylinder
    # at 1 mm spacing (delta = 0.05 rad) that is 1e-5; on a plate's edge,
    # which the cord's centre wraps at the cord's own radius, delta is the
    # spacing over the radius - 0.5 rad at r / 2 - and a 60 deg bend at
    # mu = 0.3 held 0.8 % over e^(mu theta).  So the point contact is given
    # mu_d = tanh(mu delta / 2) / tan(delta / 2), with which its ratio is
    # exactly e^(mu delta): the cord's own wrap over the turn the particle
    # makes, at any spacing.  (delta -> 0: mu_d -> mu.)  The turn is the
    # iterate's (rung 1.4), as for the bound above.
    if i > first and i < last:
        cd = wp.clamp(wp.dot(nb_, na), f64(-1.0), f64(1.0))
        hd = f64(0.5) * wp.acos(cd)
        if hd > f64(1e-6):
            mu = wp.tanh(mu * hd) / wp.tan(hd)
    if t == C_STICK:
        Rt = R - n * wp.dot(R, n)
        rl = wp.length(Rt)
        slips = int(0)
        if rl > mu * N:
            slips = 1
        if cseat[i] != 0:
            # A seated particle (rung 1.5) is held while the features it
            # touches, with their friction, can supply its reaction
            # (seat_holds) - not while |Rt| <= mu N about one normal: a bead
            # on a rim is pushed by the whole rim at once.
            slips = seat_slips(i, x, v, dv, dt, theta, b, X, Q, R, mu, rad, mesh, mverts, mfaces, vert_off,
                               face_off, fpn, margin, gofs, guides, cand_pt, cand_n, cand_j)
        if slips != 0 and rl > f64(0.0):
            ctype[i] = C_SLIP
            cfmode[i] = 1
            fric_force[i] = Rt * (mu * N / rl)
        return
    # slipping: its slide over the substep (the mean velocity) less the
    # motion of the body's material point under it
    u = (v[i] + dv[i] * theta) * dt - cub[i]
    ut = u - n * wp.dot(u, n)
    if crease != 0:
        ut = projector2(t, n, n2) * u
    s = wp.length(ut)
    ckt[i] = mu * N / wp.max(s, SLIDE_EPS)
    cfmode[i] = 0


@wp.kernel
def k_contact_catch(x: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dv: wp.array(dtype=vec3d),
                    dt: f64, theta: f64, rad: wp.array(dtype=f64),
                    ctype: wp.array(dtype=int), cbody: wp.array(dtype=int), clocal: wp.array(dtype=vec3d),
                    cnormal_local: wp.array(dtype=vec3d), cnormal: wp.array(dtype=vec3d),
                    fric_force: wp.array(dtype=vec3d),
                    dv_slip: wp.array(dtype=vec3d), cn_slip: wp.array(dtype=vec3d),
                    nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                    mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64),
                    mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                    vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                    fown: wp.array(dtype=int), margin: f64, cfmode: wp.array(dtype=int), ckt: wp.array(dtype=f64),
                    cn2_slip: wp.array(dtype=vec3d), own_depth: f64, fturn: wp.array(dtype=f64),
                    gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW),
        sharp: wp.array(dtype=wp.uint64),
        cand_pt: wp.array(dtype=vec3d), cand_n: wp.array(dtype=int), cand_j: wp.array(dtype=int)):
    """Between passes (rung 1.4): a free particle whose iterate ends inside a
    body - closer to its surface than its radius - becomes a slipping
    contact, held to the tangent plane at its end's closest point, so the
    next pass stops it at the surface with a reaction its neighbours share.
    Its friction coefficient is the one it had before a release in this
    substep (zero for a particle new to the body) and is updated from the
    next pass's reaction (k_friction_update).

    Why: speculative entry (k_particle_contacts) decides from the start of
    the substep, from the particle's velocity; but in one implicit solve a
    free particle goes where its stiff neighbours put it, which that
    velocity does not foresee.  At the start of rung 1.4 a slack cord
    settling round a 0.18 mm lip put a free particle 8 um into the wall's
    face in one solve (its last velocity said 0.2 um); the refresh pushed
    it back out sideways, and on a 90 um segment that stretch is 40 N - the
    cord blew up within 20 substeps.  Caught at the iterate, the particle
    never enters, and its neighbours see the stop in the same substep.  A
    particle released in this substep is first offered to the friction
    iteration's own recapture test (the plane it left, frictionless), then
    to this one.  Why a caught particle has friction (once held frictionless
    for its first substep, like a re-captured one): a cord sliding over an
    edge at 0.44 m/s puts a new particle on it every few substeps, most of
    them caught here, and their first substep's share of the bend then held
    no friction - the tension ratio fell short of the capstan's."""
    i = wp.tid()
    if ctype[i] != C_FREE:
        return
    r = rad[i]
    xe = x[i] + (v[i] + dv[i] * theta) * dt
    best = int(-1)
    best_face = int(-1)
    best_depth = f64(0.0)
    for b in range(nb):
        if mesh[b] == wp.uint64(0):
            continue
        if wp.length(xe - X[b]) > bound[b] + r + margin:
            continue
        pl = body_local(X[b], Q[b], xe)
        if gofs[2 * b + 1] > 0:
            # a guided body (rung G.2): its nearest guide, unless a wrap
            # on one of its sharp edges carries the particle
            gj, gh = gc.g_nearest_cached(pl, b, r + margin, i, nb, r + margin, gofs, guides, cand_pt, cand_n, cand_j)
            if wp.abs(gh.sd) > r + margin:
                continue
            if guided_wrap_owned(i, pl, b, r, r + margin, own_depth, rad, mesh, mverts, mfaces, vert_off, face_off,
                                 fpn, fturn, sharp) != 0:
                continue
            if r - gh.sd > best_depth:
                best_depth = r - gh.sd
                best = b
                best_face = gj
            continue
        q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(r + margin))
        if not q.result:
            continue
        sd, dirn, cl = face_distance(pl, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
        if is_bead(i, rad) == 0 and wrap_owned(pl, b, q.face, sd, r, own_depth, mverts, mfaces, vert_off, face_off, fpn, fturn) != 0:
            continue
        depth = r - sd
        if depth > best_depth:
            best_depth = depth
            best = b
            best_face = q.face
    if best < 0:
        return
    # caught: its plane, a seat's if it is seated (contact_query; only here,
    # once the closest feature says it entered - the seat's gathering is the
    # costly part of a query)
    plb = body_local(X[best], Q[best], xe)
    sdb = f64(0.0)
    best_dir = vec3d()
    best_cl = vec3d()
    seated = int(0)
    if gofs[2 * best + 1] > 0:
        sdb, best_dir, best_cl, seated = gc.g_contact_query_cached(plb, best, best_face, r, gofs, guides, SEAT_BAND,
                                                                   SEAT_TOUCH, SEAT_COS, SEAT_SPAN, i, nb, r + margin,
                                                                   cand_pt, cand_n, cand_j)
    else:
        sdb, best_dir, best_cl, seated = contact_query(plb, best, best_face, r, mesh[best], mverts, mfaces, vert_off,
                                                       face_off, fpn, fown)
    n = wp.quat_rotate(Q[best], best_dir)
    land = best_cl + best_dir * r
    ctype[i] = C_SLIP
    if seated != 0:
        # into a seat: held at its landing point (k_particle_contacts,
        # speculative entry, says why)
        ctype[i] = C_STICK
    cfmode[i] = 0
    cbody[i] = best
    clocal[i] = land
    cnormal_local[i] = best_dir
    cnormal[i] = n
    fric_force[i] = vec3d()
    ps = body_point(X[best], Q[best], land)
    cn_slip[i] = n
    cn2_slip[i] = vec3d()
    dv_slip[i] = (n * (wp.dot(ps - x[i], n)) / dt - v[i]) / theta


@wp.kernel
def k_set_moving(idx: wp.array(dtype=int), pos: wp.array(dtype=vec3d), ftarget: wp.array(dtype=vec3d)):
    """Moved fixed particles: where each must be at the end of this substep."""
    k = wp.tid()
    ftarget[idx[k]] = pos[k]


@wp.func
def arrival_state(i: int, x: wp.array(dtype=vec3d), xp: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d), dt: f64,
                  Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                  X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd), b: int, n: vec3d,
                  pmat: wp.array(dtype=int), bmat: wp.array(dtype=int), mu_table: wp.array2d(dtype=f64),
                  cslide: wp.array(dtype=f64)):
    """The state a particle starts a contact in: slipping if the pair is
    frictionless (rung 1.1) or if it arrives sliding - its velocity relative
    to the body's point under it, along the surface, carries it further than
    SLIDE_EPS in a substep - else stuck.  Why not always stuck (as before
    rung 1.4): a cord running over an edge at 0.44 m/s brings a new particle
    onto it every few substeps; stuck, each held the whole cord still for a
    pass, a tangential reaction of the cord's whole drive that the next pass
    had to undo.  Arriving as a slip, its friction is zero for its first
    pass and then mu N against its slide (k_friction_update)."""
    if mu_table[pmat[i], bmat[b]] <= f64(0.0):
        return C_SLIP
    pl = body_local(X[b], Q[b], x[i])
    vb = (x[i] - body_point(Xp[b], Qp[b], pl)) / dt
    vr = v[i] - vb
    s = wp.length(vr - n * wp.dot(vr, n)) * dt
    cslide[i] = s
    if s > SLIDE_EPS:
        return C_SLIP
    return C_STICK


@wp.kernel
def k_particle_contacts(x: wp.array(dtype=vec3d), xp: wp.array(dtype=vec3d), v: wp.array(dtype=vec3d),
                        dt: f64, Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                        rad: wp.array(dtype=f64), pmat: wp.array(dtype=int),
                        ctype: wp.array(dtype=int), cbody: wp.array(dtype=int), clocal: wp.array(dtype=vec3d),
                        cnormal_local: wp.array(dtype=vec3d), cnormal: wp.array(dtype=vec3d), cN: wp.array(dtype=f64),
                        fric_force: wp.array(dtype=vec3d), reaction: wp.array(dtype=vec3d),
                        contact_depth: wp.array(dtype=f64),
                        nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                        mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), bmat: wp.array(dtype=int),
                        mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                        vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                        fown: wp.array(dtype=int), mu_table: wp.array2d(dtype=f64), margin: f64, release_margin: f64,
                        cfmode: wp.array(dtype=int), ckt: wp.array(dtype=f64), cslide: wp.array(dtype=f64),
                        cseat: wp.array(dtype=int), cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int),
                        c_end: wp.array(dtype=int), l0: wp.array(dtype=f64), EA: wp.array(dtype=f64),
                        mass: wp.array(dtype=f64), g: vec3d, wrap_b: wp.array(dtype=int),
                        wrap_o: wp.array(dtype=vec3d), wrap_e: wp.array(dtype=vec3d), wrap_m: wp.array(dtype=mat44d),
                        own_depth: f64, fturn: wp.array(dtype=f64), gofs: wp.array(dtype=int),
                        guides: wp.array(dtype=GuideW),
        sharp: wp.array(dtype=wp.uint64),
        cand_pt: wp.array(dtype=vec3d), cand_n: wp.array(dtype=int), cand_j: wp.array(dtype=int)):
    """After the cable solve: refresh every particle's contact.  A particle in
    contact: read its reaction; a pull away from the surface releases it
    (stick and slip were settled inside the substep by k_friction_update;
    a slipping particle keeps its friction coefficient as the next
    substep's first guess, and one whose slide stopped sticks).  Then
    re-query the mesh so stick/slip particles carry the surface point and
    normal under them, and free particles inside a body are pushed out or,
    about to reach it, caught (arrival_state decides stick or slip)."""
    i = wp.tid()
    t = ctype[i]
    contact_depth[i] = f64(0.0)
    cseat[i] = 0
    if t == C_FIXED or t == C_PIN:
        return
    r = rad[i]
    released = int(0)
    if t == C_STICK or t == C_SLIP:
        # Stick / slip was decided by the friction iteration inside the
        # substep (k_friction_update); here only release, from the final
        # reaction: a surface that pulls the particle in lets it go.
        b0 = cbody[i]
        n0 = cnormal[i]
        R = reaction[i]
        N = wp.dot(R, n0)                 # > 0: the surface pushes the particle out
        mu = mu_table[pmat[i], bmat[b0]]
        if N <= f64(0.0):
            t = C_FREE
            released = 1
        elif mu <= f64(0.0):
            # Frictionless: nothing holds the particle tangentially, ever.
            # Without this a particle that touches sticks for its first
            # substep and re-sticks whenever its slide pauses, and each stuck
            # substep carries a tangential reaction that a frictionless
            # surface cannot (rung 1.1: tension equal both sides of a pulley).
            t = C_SLIP
        elif t == C_SLIP and cslide[i] < SLIDE_EPS:
            # its slide has stopped (k_friction_update's damper held it to
            # less than SLIDE_EPS): it sticks from the next substep, until
            # its stuck reaction exceeds mu N
            t = C_STICK
        cN[i] = N
    if t != C_SLIP:
        fric_force[i] = vec3d()
        ckt[i] = f64(0.0)
        cfmode[i] = 0
    best = int(-1)
    best_face = int(-1)
    best_depth = f64(-1.0e30)
    best_n = vec3d()
    best_land = vec3d()
    for b in range(nb):
        if mesh[b] == wp.uint64(0):
            continue
        if wp.length(x[i] - X[b]) > bound[b] + r + margin:
            continue
        pl = body_local(X[b], Q[b], x[i])
        if gofs[2 * b + 1] > 0:
            # a guided body (rung G.2): its nearest guide, unless a wrap
            # on one of its sharp edges carries the particle
            gj, gh = gc.g_nearest_cached(pl, b, r + margin, i, nb, r + margin, gofs, guides, cand_pt, cand_n, cand_j)
            if wp.abs(gh.sd) > r + margin:
                continue
            if guided_wrap_owned(i, pl, b, r, r + margin, own_depth, rad, mesh, mverts, mfaces, vert_off, face_off,
                                 fpn, fturn, sharp) != 0:
                continue
            if r - gh.sd > best_depth:
                best_depth = r - gh.sd
                best = b
                best_face = gj
            continue
        q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(r + margin))
        if not q.result:
            continue
        sd, dirn, cl = face_distance(pl, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
        if is_bead(i, rad) == 0 and wrap_owned(pl, b, q.face, sd, r, own_depth, mverts, mfaces, vert_off, face_off, fpn, fturn) != 0:
            continue
        depth = r - sd
        if depth > best_depth:
            best_depth = depth
            best = b
            best_face = q.face
    seated = int(0)
    if best >= 0:
        # the chosen body's contact, a seat's if the particle is seated
        # (contact_query), queried once, for that body only
        plb = body_local(X[best], Q[best], x[i])
        sdb = f64(0.0)
        dirb = vec3d()
        clb = vec3d()
        if gofs[2 * best + 1] > 0:
            sdb, dirb, clb, seated = gc.g_contact_query_cached(plb, best, best_face, r, gofs, guides, SEAT_BAND,
                                                               SEAT_TOUCH, SEAT_COS, SEAT_SPAN, i, nb, r + margin,
                                                               cand_pt, cand_n, cand_j)
        else:
            sdb, dirb, clb, seated = contact_query(plb, best, best_face, r, mesh[best], mverts, mfaces, vert_off,
                                                   face_off, fpn, fown)
        best_depth = r - sdb
        best_n = wp.quat_rotate(Q[best], dirb)
        best_land = clb + dirb * r
        cseat[i] = seated
        if seated != 0 and t == C_SLIP:
            # A slipping particle that has come into a seat whose features
            # could hold it against what the cord pulls it with, WITHOUT
            # friction (seat_holds at mu 0), is held there from the next
            # substep, as a stuck one (rung 1.5): a bead sliding in along one
            # side of a rim reaches the centre and stops on it, as a real one
            # is stopped by the far side.  The force is the cord's - its two
            # segments' tensions and its weight, at the end of this substep -
            # not the slip's reaction: that one lies along the plane the
            # particle slid on, whose normal is the mean of the features it
            # touches and so always inside their cone; tested with it, a
            # bead 15 um off a 1.5d hole's centre, touching a 140 deg arc of
            # the near side, was held there.  Where only friction could hold
            # it, the rule is the usual one: it sticks when its slide stops.
            # This holds a frictionless pair too: a seat's sideways push is
            # its features' normal forces, not friction.
            c = cable_of[i]
            Fc = g * mass[i]
            # (a wrapped segment pulls along the cord's path, rung 4.1)
            wa = int(0)
            Lw = f64(0.0)
            ga = vec3d()
            gb = vec3d()
            pw = vec3d()
            al = f64(0.0)
            if i < c_end[c] - 1 and wrap_b[i * WRAP_K] >= 0:
                wa, Lw, ga, gb, pw, al = seg_wrap(i, x[i], x[i + 1], wrap_b, wrap_o, wrap_e, wrap_m,
                                                  wrap_radius(i, rad), X, Q)
            if wa != 0:
                Fc = Fc - ga * (EA[i] * wp.max(Lw / l0[i] - f64(1.0), f64(0.0)))
            elif i < c_end[c] - 1:
                d = x[i + 1] - x[i]
                Fc = Fc + wp.normalize(d) * (EA[i] * wp.max(wp.length(d) / l0[i] - f64(1.0), f64(0.0)))
            wb = int(0)
            Lw2 = f64(0.0)
            ga2 = vec3d()
            gb2 = vec3d()
            pw2 = vec3d()
            al2 = f64(0.0)
            if i > c_start[c] and wrap_b[(i - 1) * WRAP_K] >= 0:
                wb, Lw2, ga2, gb2, pw2, al2 = seg_wrap(i - 1, x[i - 1], x[i], wrap_b, wrap_o, wrap_e, wrap_m,
                                                       wrap_radius(i - 1, rad), X, Q)
            if wb != 0:
                Fc = Fc - gb2 * (EA[i - 1] * wp.max(Lw2 / l0[i - 1] - f64(1.0), f64(0.0)))
            elif i > c_start[c]:
                d2 = x[i] - x[i - 1]
                Fc = Fc - wp.normalize(d2) * (EA[i - 1] * wp.max(wp.length(d2) / l0[i - 1] - f64(1.0), f64(0.0)))
            Fs = wp.quat_rotate_inv(Q[best], -Fc)
            holds = int(0)
            if gofs[2 * best + 1] > 0:
                holds = gc.g_seat_holds(plb, best, best_face, r, Fs, f64(0.0), gofs, guides, SEAT_BAND, SEAT_TOUCH)
            else:
                holds = seat_holds(plb, best, best_face, r, Fs, f64(0.0), mesh[best], mverts, mfaces, vert_off,
                                   face_off, fpn)
            if holds != 0:
                t = C_STICK
                fric_force[i] = vec3d()
                ckt[i] = f64(0.0)
                cfmode[i] = 0
    if best < 0:
        ctype[i] = C_FREE
        cbody[i] = -1
        return
    if t == C_FREE:
        if released != 0:
            # Let go because the surface would have to pull (above): it
            # stays free for the next substep, whatever its depth.  It was
            # held ON the surface, so its depth is rounding (1e-17 m), and
            # as a free particle 'inside' the push-out below caught it
            # again at once - every substep: a cord's tail lying against
            # the ceiling of a hole's counterbore (rung 2.3) hung there,
            # glued, its weight released and re-held each refresh.  If the
            # next solve carries it back into the body, the passes catch
            # it (k_contact_catch).
            if best_depth > f64(0.0):
                x[i] = x[i] + best_n * best_depth
            ctype[i] = C_FREE
            cbody[i] = -1
            return
        if best_depth > f64(0.0):
            x[i] = x[i] + best_n * best_depth
            contact_depth[i] = best_depth
            t = arrival_state(i, x, xp, v, dt, Xp, Qp, X, Q, best, best_n, pmat, bmat, mu_table, cslide)
            if seated != 0:
                t = C_STICK                 # arriving into a seat (rung 2.3: see below)
            cN[i] = f64(0.0)
        else:
            # Speculative entry (rung 1.1): a free particle that will reach
            # the surface within the next substep, at its velocity relative
            # to the body, becomes a contact now, before it crosses, landing
            # point the surface point under it.  The next implicit solve then
            # stops its approach with a reaction its neighbours share.  The
            # alternative - let it cross, then push it out by the depth - is
            # a position jump that no force accounts for: at the tangent
            # point of a wrap it lengthened the segment to the wrapped
            # neighbour by depth x sin(turn per particle), a 0.2 N kick on a
            # 1 N cord at every entry, which rang through the cable as
            # 1e-3 tension noise.  The push-out stays for particles that are
            # already inside (the start, or faster than one substep allows).
            pl = body_local(X[best], Q[best], x[i])
            vb = (x[i] - body_point(Xp[best], Qp[best], pl)) / dt
            approach = -wp.dot(v[i] - vb, best_n) * dt
            if best_depth + approach <= f64(0.0):
                ctype[i] = C_FREE
                cbody[i] = -1
                return
            t = arrival_state(i, x, xp, v, dt, Xp, Qp, X, Q, best, best_n, pmat, bmat, mu_table, cslide)
            if seated != 0:
                # Arriving into a seat (rung 2.3): stuck at the seat's
                # landing point, not slipping.  A slip is held to ONE
                # feature's plane (k_cable_known), and a particle that
                # arrives touching several - a bead on a hole's whole rim,
                # the hole's body falling onto it at 20 mm/s - slid along
                # that one rim edge's plane into the others, and the refresh
                # pushed it back out by microns: a position jump no force
                # accounts for, 68 N on the 0.3 mm Spectra segment above
                # the bead.  Held at the seat's landing point (contact_query
                # clears every feature it touches), it lands on the seat
                # and nowhere else; whether the seat can keep it is
                # k_friction_update's question from the next solve on
                # (seat_holds; released if the seat would have to pull).
                t = C_STICK
            cN[i] = f64(0.0)
            fric_force[i] = vec3d()
            ckt[i] = f64(0.0)
            cfmode[i] = 0
            ctype[i] = t
            cbody[i] = best
            cnormal[i] = best_n
            cnormal_local[i] = wp.quat_rotate_inv(Q[best], best_n)
            clocal[i] = best_land
            return
    else:
        if best_depth < -release_margin:
            ctype[i] = C_FREE
            cbody[i] = -1
            return
        if seated != 0 and t == C_STICK and ctype[i] == C_STICK and cbody[i] == best:
            # Stuck in a seat since the last substep (rung 2.3): left where
            # the solve put it, on its body point, not re-projected.  The
            # seat's depth is gathered in float32 (contact_query), 4e-10 m
            # on a 16 mm body: re-placed by it every substep, the bead
            # jittered by that much, and on the 0.3 mm Spectra segment above
            # it (EA / l0 = 2e7 N/m) that read as +-2.6 % of the hung
            # weight, every substep, while the rest of the cord was exact.
            # The point it is held to was placed when it was caught - on the
            # seat - and a stuck particle does not move on the body.
            ctype[i] = t
            cnormal[i] = best_n
            cnormal_local[i] = wp.quat_rotate_inv(Q[best], best_n)
            return
        if best_depth > f64(0.0):
            contact_depth[i] = best_depth
        x[i] = x[i] + best_n * best_depth
    ctype[i] = t
    cbody[i] = best
    cnormal[i] = best_n
    cnormal_local[i] = wp.quat_rotate_inv(Q[best], best_n)
    clocal[i] = body_local(X[best], Q[best], x[i])


@wp.kernel
def k_lay_contacts(x: wp.array(dtype=vec3d), laid: wp.array(dtype=int), rad: wp.array(dtype=f64),
                   pmat: wp.array(dtype=int), ctype: wp.array(dtype=int), cbody: wp.array(dtype=int),
                   clocal: wp.array(dtype=vec3d), cnormal_local: wp.array(dtype=vec3d),
                   cnormal: wp.array(dtype=vec3d), cseat: wp.array(dtype=int),
                   nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                   mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), bmat: wp.array(dtype=int),
                   mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                   vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                   fown: wp.array(dtype=int), mu_table: wp.array2d(dtype=f64), band: f64, own_depth: f64,
                   fturn: wp.array(dtype=f64), gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW),
        sharp: wp.array(dtype=wp.uint64)):
    """At construction, for the particles of cables laid at a tension
    (Cable.pretension, rung 2.4): one laid within `band` of touching a
    body (or inside it) starts as a contact on it - stuck, at rest, unless
    the pair is frictionless - placed on the surface (its landing point).
    Why: a pretensioned cord is in equilibrium only with the reactions of
    the surfaces it is laid on.  Started free, the first solve let a wound
    cord's every particle fall inward under its tension's curvature (T x
    turn per particle: 4 um in a 0.1 ms substep for 15 ug on a 12.5 mm
    drum), k_contact_catch caught them SLIPPING with no friction yet, and
    the whole wound cord slid round the drum toward its load: the tension
    it was laid at fell from 0.49 N to 0.06 N in one substep and the cord
    blew up within 5 ms (rung 2.4).  A cable laid at rest length (every
    rung before 2.4) carries no load at t = 0 and is left as it was."""
    i = wp.tid()
    if laid[i] == 0 or ctype[i] != C_FREE:
        return
    r = rad[i]
    best = int(-1)
    best_face = int(-1)
    best_depth = f64(-1.0e30)
    for b in range(nb):
        if mesh[b] == wp.uint64(0):
            continue
        if wp.length(x[i] - X[b]) > bound[b] + r + band:
            continue
        pl = body_local(X[b], Q[b], x[i])
        if gofs[2 * b + 1] > 0:
            # a guided body (rung G.2): its nearest guide, unless a wrap
            # on one of its sharp edges carries the particle
            gj, gh = gc.g_nearest_within(pl, b, r + band, gofs, guides)
            if wp.abs(gh.sd) > r + band:
                continue
            if guided_wrap_owned(i, pl, b, r, r + band, own_depth, rad, mesh, mverts, mfaces, vert_off, face_off,
                                 fpn, fturn, sharp) != 0:
                continue
            if r - gh.sd > best_depth:
                best_depth = r - gh.sd
                best = b
                best_face = gj
            continue
        q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(r + band))
        if not q.result:
            continue
        sd, dirn, cl = face_distance(pl, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
        if is_bead(i, rad) == 0 and wrap_owned(pl, b, q.face, sd, r, own_depth, mverts, mfaces, vert_off, face_off, fpn, fturn) != 0:
            continue
        depth = r - sd
        if depth > best_depth:
            best_depth = depth
            best = b
            best_face = q.face
    if best < 0 or best_depth < -band:
        return
    plb = body_local(X[best], Q[best], x[i])
    sdb = f64(0.0)
    dirb = vec3d()
    clb = vec3d()
    seated = int(0)
    if gofs[2 * best + 1] > 0:
        sdb, dirb, clb, seated = gc.g_contact_query(plb, best, best_face, r, gofs, guides, SEAT_BAND, SEAT_TOUCH,
                                                    SEAT_COS, SEAT_SPAN)
    else:
        sdb, dirb, clb, seated = contact_query(plb, best, best_face, r, mesh[best], mverts, mfaces, vert_off,
                                               face_off, fpn, fown)
    land = clb + dirb * r
    x[i] = body_point(X[best], Q[best], land)
    t = C_STICK
    if mu_table[pmat[i], bmat[best]] <= f64(0.0) and seated == 0:
        t = C_SLIP
    ctype[i] = t
    cbody[i] = best
    clocal[i] = land
    cnormal_local[i] = dirb
    cnormal[i] = wp.quat_rotate(Q[best], dirb)
    cseat[i] = seated


@wp.kernel
def k_particle_body_forces(x: wp.array(dtype=vec3d), ctype: wp.array(dtype=int), cbody: wp.array(dtype=int),
                           reaction: wp.array(dtype=vec3d), fric_force: wp.array(dtype=vec3d),
                           X: wp.array(dtype=vec3d),
                           force_body: wp.array(dtype=int), force_lin: wp.array(dtype=vec3d), force_ang: wp.array(dtype=vec3d)):
    i = wp.tid()
    t = ctype[i]
    if t == C_FREE or t == C_FIXED:
        force_body[i] = -1
        force_lin[i] = vec3d()
        force_ang[i] = vec3d()
        return
    b = cbody[i]
    F = -(reaction[i] + fric_force[i])
    force_body[i] = b
    force_lin[i] = F
    force_ang[i] = wp.cross(x[i] - X[b], F)


@wp.func
def run_stiffness(i: int, step: int, first: int, last: int, b: int,
                  x: wp.array(dtype=vec3d), ctype: wp.array(dtype=int), cbody: wp.array(dtype=int),
                  l0: wp.array(dtype=f64), EA_seg: wp.array(dtype=f64)):
    """The axial stiffness, and its direction, that the free run of cord on
    one side (`step` -1 or +1) of particle i - held by body b - puts on b:
    EA / the run's rest length to the first particle held by anything else
    (a fixed particle, or a pin or contact on another body).  Zero if the
    run ends at the cable's free end (only its inertia holds it: see
    k_coupling_stiffness) or back on body b (a span between two points of
    one body pulls the body against itself).  A segment with no axial
    stiffness (a `cut`, rung P.4: EA_seg 0) is a free end too.  The
    stiffness is formed with the EA of the run's first segment (a cable's
    EA is uniform; before P.4 it was read at particle i, the same value
    wherever no cut has acted)."""
    j = i
    L = f64(0.0)
    EA = f64(-1.0)
    held = int(0)                      # 1: another holder found; -1: a free end or body b again
    while held == 0:
        jn = j + step
        if jn < first or jn >= last:
            held = -1
        else:
            sj = j
            if step > 0:
                L = L + l0[j]
            else:
                L = L + l0[jn]
                sj = jn
            j = jn
            t = ctype[j]
            if EA < f64(0.0):
                EA = EA_seg[sj]
            if EA_seg[sj] == f64(0.0):
                held = -1
            elif t == C_FIXED:
                held = 1
            elif t != C_FREE:
                if cbody[j] == b:
                    held = -1
                else:
                    held = 1
    if held < 0:
        return f64(0.0), vec3d()
    d = x[j] - x[i]
    dl = wp.length(d)
    n = vec3d()
    if dl > f64(0.0):
        n = d / dl
    return EA / L, n


@wp.kernel
def k_coupling_stiffness(x: wp.array(dtype=vec3d), ctype: wp.array(dtype=int), cbody: wp.array(dtype=int),
                         cable_of: wp.array(dtype=int), c_start: wp.array(dtype=int), c_end: wp.array(dtype=int),
                         l0: wp.array(dtype=f64), EA: wp.array(dtype=f64),
                         kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                         inv_m: wp.array(dtype=f64), invI_body: wp.array(dtype=mat33d), axis: wp.array(dtype=vec3d),
                         out_body: wp.array(dtype=int), out_val: wp.array(dtype=vec3d)):
    """The explicit coupling's stability measure (step 5, CouplingUnstable):
    for each particle that passes force to a moving body, k w summed over
    the free runs of cord either side of it - k the run's axial stiffness
    (run_stiffness), w the body's generalized inverse mass along the run at
    the particle (translation and rotation).  Per body, the sum of k w is
    an upper bound on the largest omega^2 of the body on its cords (the
    trace of W^1/2 K W^1/2 bounds its largest eigenvalue)."""
    i = wp.tid()
    out_body[i] = -1
    out_val[i] = vec3d()
    t = ctype[i]
    if t == C_FREE or t == C_FIXED:
        return
    b = cbody[i]
    kb = kind[b]
    if kb == K_FIXED or kb == K_DRIVEN:
        return
    c = cable_of[i]
    first = c_start[c]
    last = c_end[c]
    invIw = inv_inertia_world(Q[b], invI_body[b])
    r = x[i] - X[b]
    s = f64(0.0)
    k1, n1 = run_stiffness(i, -1, first, last, b, x, ctype, cbody, l0, EA)
    if k1 > f64(0.0):
        s = s + k1 * generalized_inv_mass(kb, inv_m[b], invIw, axis[b], r, n1)
    k2, n2 = run_stiffness(i, 1, first, last, b, x, ctype, cbody, l0, EA)
    if k2 > f64(0.0):
        s = s + k2 * generalized_inv_mass(kb, inv_m[b], invIw, axis[b], r, n2)
    out_body[i] = b
    out_val[i] = vec3d(s, f64(0.0), f64(0.0))


@wp.kernel
def k_prospective_holds(x: wp.array(dtype=vec3d), ctype: wp.array(dtype=int), cbody: wp.array(dtype=int),
                        rad: wp.array(dtype=f64), nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                        mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64),
                        mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                        vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                        margin: f64, out_type: wp.array(dtype=int), out_body: wp.array(dtype=int),
                        gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW),
                        cand_pt: wp.array(dtype=vec3d), cand_n: wp.array(dtype=int), cand_j: wp.array(dtype=int)):
    """The adaptive substep's decision (rung P.7, Solver.coupling_omega):
    the contacts the coming substeps can hold a particle by, not only the
    ones it holds now.  A free particle within the contact margin of a
    body's surface (outside by less than the margin, or inside) is counted
    as held by the nearest such body - k_coupling_stiffness then reads the
    runs to it as it will read them once the contact is made.  Why: a
    contact made inside a substep stiffens the body's coupling in that
    same substep, before any decision can see it; rung 2.3's hang starts
    with the bead laid on the body's shoulder but not yet a contact (omega
    0 by the held contacts alone), and a first substep at the ceiling
    (0.5 ms, omega dt 2.0 once the bead seats) threw the 3.74 g body off
    its cord.  Fixed bodies count (a run ends at them); a pinned, stuck or
    slipping particle keeps its own holder.  Ties go to the lower body
    index (strict <), so the answer is order-fixed."""
    i = wp.tid()
    out_type[i] = ctype[i]
    out_body[i] = cbody[i]
    if ctype[i] != C_FREE:
        return
    r = rad[i]
    best = int(-1)
    best_d = f64(1.0e30)
    for b in range(nb):
        if mesh[b] == wp.uint64(0):
            continue
        if wp.length(x[i] - X[b]) > bound[b] + r + margin:
            continue
        pl = body_local(X[b], Q[b], x[i])
        if gofs[2 * b + 1] > 0:
            gj, gh = gc.g_nearest_cached(pl, b, r + margin, i, nb, r + margin, gofs, guides, cand_pt, cand_n, cand_j)       # a guided body (rung G.2)
            if wp.abs(gh.sd) > r + margin:
                continue
            if gh.sd - r <= margin and gh.sd < best_d:
                best_d = gh.sd
                best = b
            continue
        q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(r + margin))
        if not q.result:
            continue
        sd, dirn, cl = face_distance(pl, b, q.face, mverts, mfaces, vert_off, face_off, fpn)
        if sd - r <= margin and sd < best_d:
            best_d = sd
            best = b
    if best >= 0:
        out_type[i] = C_STICK
        out_body[i] = best


@wp.kernel
def k_coupling_check(kind: wp.array(dtype=int), coup_sum: wp.array(dtype=vec3d), dt: f64,
                     coup_wdt: wp.array(dtype=f64), coup_peak: wp.array(dtype=f64)):
    b = wp.tid()
    w = dt * wp.sqrt(wp.max(coup_sum[b][0], f64(0.0)))
    coup_wdt[b] = w
    coup_peak[b] = wp.max(coup_peak[b], w)


@wp.kernel
def k_reduce_partial(n: int, which: wp.array(dtype=int), lin: wp.array(dtype=vec3d), ang: wp.array(dtype=vec3d),
                     part_lin: wp.array(dtype=vec3d), part_ang: wp.array(dtype=vec3d)):
    b, c = wp.tid()
    sl = vec3d()
    sa = vec3d()
    for i in range(c, n, CHUNKS):
        if which[i] == b:
            sl = sl + lin[i]
            sa = sa + ang[i]
    part_lin[b * CHUNKS + c] = sl
    part_ang[b * CHUNKS + c] = sa


@wp.kernel
def k_reduce_final(part_lin: wp.array(dtype=vec3d), part_ang: wp.array(dtype=vec3d),
                   out_lin: wp.array(dtype=vec3d), out_ang: wp.array(dtype=vec3d)):
    b = wp.tid()
    sl = vec3d()
    sa = vec3d()
    for c in range(CHUNKS):
        sl = sl + part_lin[b * CHUNKS + c]
        sa = sa + part_ang[b * CHUNKS + c]
    out_lin[b] = sl
    out_ang[b] = sa


@wp.kernel
def k_add_forces(F: wp.array(dtype=vec3d), T: wp.array(dtype=vec3d), F2: wp.array(dtype=vec3d),
                 T2: wp.array(dtype=vec3d)):
    b = wp.tid()
    F[b] = F[b] + F2[b]
    T[b] = T[b] + T2[b]


# ---------------------------------------------------------------------------
# Bodies
# ---------------------------------------------------------------------------
@wp.kernel
def k_bodies_predict(kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                     Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                     V: wp.array(dtype=vec3d), W: wp.array(dtype=vec3d),
                     inv_m: wp.array(dtype=f64), I_body: wp.array(dtype=mat33d), invI_body: wp.array(dtype=mat33d),
                     axis: wp.array(dtype=vec3d), angle: wp.array(dtype=f64),
                     F_cable: wp.array(dtype=vec3d), T_cable: wp.array(dtype=vec3d),
                     F_ext: wp.array(dtype=vec3d), T_ext: wp.array(dtype=vec3d),
                     motor_stall: wp.array(dtype=f64), motor_k: wp.array(dtype=f64), motor_duty: wp.array(dtype=f64),
                     motor_limit: wp.array(dtype=f64), motor_tau: wp.array(dtype=f64),
                     drive_angle: wp.array(dtype=f64), Q0: wp.array(dtype=wp.quatd),
                     g: vec3d, dt: f64):
    """Step 1: each body's velocity takes gravity, the loads and the
    cords' force and torque from the last substep, and its pose integrates.

    A hinge's motor (rung P.5): the torque-speed line tau_m = stall x duty
    - (stall / noload) omega, its damping term taken IMPLICITLY - the speed
    it is evaluated at is the end of the substep's, so the line is stable
    at any substep (explicitly it needs k dt / I < 2: a bare drum with no
    rotor inertia would not get it) and the steady speed is the line's
    exactly - then clamped to |tau_m| <= motor_limit (> 0; 0 or less: no
    limit), the driver's current chopping: at the limit the motor gives a
    constant torque whatever its speed, as a current regulator does.  The
    applied motor torque is recorded in motor_tau (state "motor_torque").
    A hinge with no motor (stall 0, k 0) takes the arithmetic it had
    before (the divide is by exactly 1)."""
    b = wp.tid()
    Xp[b] = X[b]
    Qp[b] = Q[b]
    k = kind[b]
    if k == K_FIXED:
        return
    if k == K_DRIVEN:
        ang = drive_angle[b]
        W[b] = axis[b] * ((ang - angle[b]) / dt)
        angle[b] = ang
        Q[b] = wp.quat_from_axis_angle(axis[b], ang) * Q0[b]
        return
    m = f64(1.0) / inv_m[b]
    F = F_cable[b] + F_ext[b] + g * m
    T = T_cable[b] + T_ext[b]
    if k == K_FREE:
        V[b] = V[b] + F * (inv_m[b] * dt)
        wb = wp.quat_rotate_inv(Q[b], W[b])
        tb = wp.quat_rotate_inv(Q[b], T)
        k1 = invI_body[b] * (tb - wp.cross(wb, I_body[b] * wb))
        wm = wb + k1 * (dt * f64(0.5))
        k2 = invI_body[b] * (tb - wp.cross(wm, I_body[b] * wm))
        wb = wb + k2 * dt
        W[b] = wp.quat_rotate(Q[b], wb)
        X[b] = X[b] + V[b] * dt
        Q[b] = rot_exp(Q[b], W[b], dt)
    elif k == K_SLIDE:
        ax = axis[b]
        V[b] = ax * (wp.dot(ax, V[b]) + wp.dot(ax, F) * inv_m[b] * dt)
        X[b] = X[b] + V[b] * dt
    elif k == K_SLIDE_PLAY:
        V[b] = V[b] + F * (inv_m[b] * dt)
        X[b] = X[b] + V[b] * dt
    elif k == K_HINGE:
        ax = axis[b]
        invIw = inv_inertia_world(Q[b], invI_body[b])
        ia = wp.dot(ax, invIw * ax)
        om = wp.dot(ax, W[b])
        tau_c = wp.dot(ax, T)
        tau_m = motor_stall[b] * motor_duty[b] - motor_k[b] * om
        dom = (tau_c + tau_m) * ia * dt / (f64(1.0) + motor_k[b] * ia * dt)
        tau_a = tau_m - motor_k[b] * dom             # the line at the substep's end speed
        lim = motor_limit[b]
        if lim > f64(0.0) and wp.abs(tau_a) > lim:
            tau_a = wp.sign(tau_a) * lim
            dom = (tau_c + tau_a) * ia * dt
        motor_tau[b] = tau_a
        om = om + dom
        W[b] = ax * om
        angle[b] = angle[b] + om * dt
        Q[b] = wp.quat_from_axis_angle(ax, angle[b]) * Q0[b]


@wp.kernel
def k_bodies_finalize(kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                      Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                      V: wp.array(dtype=vec3d), W: wp.array(dtype=vec3d), axis: wp.array(dtype=vec3d),
                      angle: wp.array(dtype=f64), dt: f64, decay: f64,
                      joint_pt: wp.array(dtype=vec3d), play: wp.array(dtype=f64), joint_clamp: wp.array(dtype=f64)):
    """Velocities from the pose change (after contact corrections).

    A slide joint with play (K_SLIDE_PLAY) first applies its limit: a com
    further than `play` from the joint's line (through joint_pt along the
    axis) is moved back onto the play's cylinder, and the move is recorded
    in joint_clamp (0 while the joint carries no lateral load)."""
    b = wp.tid()
    k = kind[b]
    if k == K_FIXED or k == K_DRIVEN:
        return
    if k == K_SLIDE_PLAY:
        ax = axis[b]
        d = X[b] - joint_pt[b]
        lat = d - ax * wp.dot(ax, d)
        ll = wp.length(lat)
        joint_clamp[b] = f64(0.0)
        if ll > play[b]:
            X[b] = X[b] - lat * ((ll - play[b]) / ll)
            joint_clamp[b] = ll - play[b]
        V[b] = ((X[b] - Xp[b]) / dt) * decay
        return
    V[b] = ((X[b] - Xp[b]) / dt) * decay
    if k == K_SLIDE:
        return
    dq = Q[b] * wp.quat_inverse(Qp[b])
    vv = vec3d(dq[0], dq[1], dq[2])
    s = wp.length(vv)
    if s < f64(1e-18):
        W[b] = vec3d()
        return
    ang = f64(2.0) * wp.atan2(s, dq[3])
    W[b] = vv * (ang / s / dt * decay)
    if k == K_HINGE:
        om = wp.dot(axis[b], W[b])
        W[b] = axis[b] * om


@wp.func
def sample_deepest(pw: vec3d, a: int, nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                   mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), margin: f64,
                   mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                   vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d)):
    """A world point of body a's samples against every other body's mesh:
    (its deepest penetration, that body or -1, the closest point and the
    outward normal there in that body's frame).  Depth 0 and body -1 when
    the point is inside nothing."""
    best = f64(0.0)
    hit = int(-1)
    cl_best = vec3d()
    n_best = vec3d()
    for b in range(nb):
        if b == a or mesh[b] == wp.uint64(0):
            continue
        if wp.length(pw - X[b]) > bound[b] + margin:
            continue
        pl = body_local(X[b], Q[b], pw)
        q = wp.mesh_query_point_sign_normal(mesh[b], to_f32(pl), wp.float32(margin))
        if not q.result:
            continue
        sd, dirn, cl = face_distance_checked(pl, b, q.face, mesh[b], mverts, mfaces, vert_off, face_off, fpn)
        depth = -sd
        if depth > best:
            best = depth
            hit = b
            cl_best = cl
            n_best = dirn
    return best, hit, cl_best, n_best


# face_distance_checked re-examines a body-body sample's float32 face pick
# only where the picked face puts it inside or within this of the surface.
# 20 um: the mis-pick seen (rung 3.5) was 5.8 um on a 560:1 sliver, so a
# point the wrong face puts 20 um out is out by at least 14 um on any face.
CHECK_REACH = wp.constant(f64(2e-5))


@wp.func
def face_distance_checked(pl: vec3d, b: int, face: int, mesh_id: wp.uint64,
                          mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                          vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int),
                          fpn: wp.array(dtype=vec3d)):
    """face_distance for a body-body sample, with the float32 pick of the
    face checked in float64 (rung 3.5).

    The float32 mesh query's closest point carries an error that grows with
    a face's aspect ratio, not just its size: on a bore's flats - slivers
    22.5 mm long and 40 um wide (1024 round a 13.2 mm bore, one row) - it
    picked the wrong one of a quad's two triangles for a sample 5.8 um
    from their shared diagonal.  The float64 closest point on the wrong
    triangle is then on that diagonal, 5.8 um ALONG the bore's surface from
    the sample, and face_feature reads it as a contact 5.8 um deep with its
    normal along the surface (the seam guard's tolerance, 1e-6 of the face's
    size, is 22 nm there): rung 3.5's first probe threw a 2.9 g tube across
    its bore at 30 mm/s from rest.  So where the picked face's closest point
    is an edge or a vertex - which is where a mis-pick lands - every face
    whose box lies within that distance of the point is evaluated in float64
    and the smallest distance kept (the true closest face is among them:
    its closest point is no further).  An interior closest point (or the
    seam guard's plane) is taken as before, so a correct pick returns
    exactly what face_distance does; a genuine edge contact (a corner on a
    flat, a sample on a lip) finds the same edge from its other faces at
    the same distance.  Only a point the picked face puts inside, or
    outside by less than CHECK_REACH, is checked: a mis-pick only ever
    reports a point further from the surface than it is, so a point
    reported further out than that is no contact either way, and checking
    every sample in the margin (B's bore vertices against C's convex tube,
    most of them a corner or an edge away) cost 6 ms a substep in rung
    3.5's 20 k samples.  Body-body samples only: the cable queries keep
    face_distance (known limitations)."""
    sd, dirn, cl, feat = face_feature(pl, b, face, mverts, mfaces, vert_off, face_off, fpn)
    if feat == 0 or sd > CHECK_REACH:
        return sd, dirn, cl
    h = wp.abs(sd) * f64(1.0 + 1e-6) + f64(1e-8)
    hv = vec3d(h, h, h)
    query = wp.mesh_query_aabb(mesh_id, to_f32(pl - hv), to_f32(pl + hv))
    k = int(0)
    while wp.mesh_query_aabb_next(query, k):
        if k == face:
            continue
        sd2, dirn2, cl2, feat2 = face_feature(pl, b, k, mverts, mfaces, vert_off, face_off, fpn)
        if wp.abs(sd2) < wp.abs(sd):
            sd = sd2
            dirn = dirn2
            cl = cl2
    return sd, dirn, cl


@wp.kernel
def k_body_body_detect(s_body: wp.array(dtype=int), s_local: wp.array(dtype=vec3d),
                       nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                       mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), margin: f64,
                       mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                       vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                       c_body: wp.array(dtype=int), c_local_b: wp.array(dtype=vec3d), c_normal_b: wp.array(dtype=vec3d),
                       c_depth: wp.array(dtype=f64), c_lam: wp.array(dtype=f64)):
    """Every sample point against every other body: the deepest penetration,
    stored as the closest point and normal in the other body's frame.  This
    is the TRIAL's depth - the poses as predicted, before this substep's
    contact solve corrects them (k_body_body_depth measures what is left)."""
    i = wp.tid()
    a = s_body[i]
    c_lam[i] = f64(0.0)
    pw = body_point(X[a], Q[a], s_local[i])
    best, hit, cl, dirn = sample_deepest(pw, a, nb, X, Q, mesh, bound, margin, mverts, mfaces,
                                         vert_off, face_off, fpn)
    c_body[i] = hit
    c_depth[i] = best
    if hit >= 0:
        c_local_b[i] = cl
        c_normal_b[i] = dirn


@wp.kernel
def k_body_body_depth(s_body: wp.array(dtype=int), s_local: wp.array(dtype=vec3d),
                      nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                      mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), margin: f64,
                      mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                      vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                      c_depth_end: wp.array(dtype=f64)):
    """Every sample's penetration at the END of the substep (rung 3.2): the
    poses after the contact solve and friction, queried afresh against the
    meshes (not the solve's own linearised residual, which would miss a
    sample the solve pushed into a face it was not listed on).  This is the
    depth the trajectory shows and the `penetration` measure judges: the
    trial depth (k_body_body_detect, before the solve) includes a landing
    body's predicted overshoot of v dt, which the same substep removes."""
    i = wp.tid()
    a = s_body[i]
    pw = body_point(X[a], Q[a], s_local[i])
    best, hit, cl, dirn = sample_deepest(pw, a, nb, X, Q, mesh, bound, margin, mverts, mfaces,
                                         vert_off, face_off, fpn)
    c_depth_end[i] = best


@wp.kernel
def k_body_body_redetect(s_body: wp.array(dtype=int), s_local: wp.array(dtype=vec3d),
                         nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                         mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64), margin: f64,
                         mverts: wp.array(dtype=vec3d), mfaces: wp.array(dtype=int),
                         vert_off: wp.array(dtype=int), face_off: wp.array(dtype=int), fpn: wp.array(dtype=vec3d),
                         threshold: f64, c_body: wp.array(dtype=int), c_local_b: wp.array(dtype=vec3d),
                         c_normal_b: wp.array(dtype=vec3d), c_depth: wp.array(dtype=f64),
                         c_lam: wp.array(dtype=f64), done: wp.array(dtype=int)):
    """Rung 3.5: after the normal sweeps, every sample NOT in the contact
    list is queried again at the poses the sweeps left; one now deeper than
    `threshold` joins the list (impulse 0, its closest point and normal from
    this query) and clears `done`, so the sweeps run again with it.

    Why: the list is the trial's - samples penetrating at the predicted
    poses.  In a stack of stops (a collar seated on its parent's land, the
    parent's collar seated on ITS parent's) the sweeps push the middle body
    into the outer stop by the inner one's correction, and the outer stop's
    samples, clear in the trial, are not in the list: rung 3.5's B was
    driven 5 um into A's land every few substeps of the seated hold, thrown
    back off it by the next substep's correction (a position-level
    correction is a velocity), and bounced so for as long as the cord
    pulled."""
    i = wp.tid()
    if c_body[i] >= 0:
        return
    a = s_body[i]
    pw = body_point(X[a], Q[a], s_local[i])
    best, hit, cl, dirn = sample_deepest(pw, a, nb, X, Q, mesh, bound, margin, mverts, mfaces,
                                         vert_off, face_off, fpn)
    if hit >= 0 and best > threshold:
        c_body[i] = hit
        c_depth[i] = best
        c_local_b[i] = cl
        c_normal_b[i] = dirn
        c_lam[i] = f64(0.0)
        done[0] = 0


@wp.kernel
def k_sample_near(s_body: wp.array(dtype=int), s_local: wp.array(dtype=vec3d),
                  nb: int, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                  mesh: wp.array(dtype=wp.uint64), bound: wp.array(dtype=f64),
                  margin: wp.array(dtype=f64), near: wp.array(dtype=int)):
    """Rung 3.3 (Body.sample_margin): is each candidate sample, at the
    initial poses, within its body's margin of another body's mesh (outside
    by less than the margin, or inside near a face)?  The query's own reach
    is the margin, so a sample further from every face is not found.
    float32 is ample: the margin is a choice of the scene (hundreds of um),
    not a contact depth."""
    i = wp.tid()
    a = s_body[i]
    near[i] = 0
    pw = body_point(X[a], Q[a], s_local[i])
    for b in range(nb):
        if b == a or mesh[b] == wp.uint64(0):
            continue
        if wp.length(pw - X[b]) > bound[b] + margin[a]:
            continue
        pl = body_local(X[b], Q[b], pw)
        q = wp.mesh_query_point_no_sign(mesh[b], to_f32(pl), wp.float32(margin[a]))
        if q.result:
            near[i] = 1


# The normal sweeps stop once a sweep moves no sample by more than this
# (k_body_body_solve).  1e-13 m: a millionth of the penetration target, so
# the sweeps left out change nothing a test reads; projected, the sweeps
# give back fractions of a push each time round and would otherwise run all
# `iterations` (rung 0.4's block: twice the time of the push-only sweeps).
BB_CONVERGED = wp.constant(f64(1e-13))
# k_body_body_redetect adds a sample to the contact list after the sweeps
# only if it is deeper than this fraction of the penetration target: the
# miss it exists for (rung 3.5) was 5 um, while sub-nanometre residues of
# the sweeps' own convergence are left to them (and to the end-depth
# measure) rather than re-running the sweeps for them every substep.
REDETECT_FRACTION = 0.1
# Samples per thread of the contact list (k_contact_count / k_contact_list).
LIST_CHUNK = 64


@wp.kernel
def k_contact_count(c_body: wp.array(dtype=int), ns: int, cnt: wp.array(dtype=int)):
    """How many samples of each chunk of LIST_CHUNK are in contact."""
    k = wp.tid()
    n = int(0)
    for i in range(k * LIST_CHUNK, wp.min(ns, (k + 1) * LIST_CHUNK)):
        if c_body[i] >= 0:
            n += 1
    cnt[k] = n


@wp.kernel
def k_contact_offsets(cnt: wp.array(dtype=int), nchunk: int, off: wp.array(dtype=int), ccount: wp.array(dtype=int)):
    """Each chunk's first place in the list (one thread, fixed order)."""
    total = int(0)
    for k in range(nchunk):
        off[k] = total
        total += cnt[k]
    ccount[0] = total


@wp.kernel
def k_contact_list(c_body: wp.array(dtype=int), ns: int, off: wp.array(dtype=int), clist: wp.array(dtype=int)):
    """The samples in contact, in sample order, so the one-thread sweeps
    visit only them (rung 3.1: 5376 samples on a tube, ~60 touching;
    looping over all of them cost 0.4 ms a sweep).  The same samples in the
    same order as skipping the rest.  Chunked counts and one fixed-order
    pass over the chunks, not a library scan (wp.utils.array_scan, tried
    first, cost ~1 ms a substep in its own overhead: rung 0.4 ran at twice
    its recorded time)."""
    k = wp.tid()
    j = off[k]
    for i in range(k * LIST_CHUNK, wp.min(ns, (k + 1) * LIST_CHUNK)):
        if c_body[i] >= 0:
            clist[j] = i
            j += 1


@wp.kernel
def k_body_body_solve(ns: int, s_body: wp.array(dtype=int), s_local: wp.array(dtype=vec3d),
                      c_body: wp.array(dtype=int), c_local_b: wp.array(dtype=vec3d), c_normal_b: wp.array(dtype=vec3d),
                      kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                      inv_m: wp.array(dtype=f64), invI_body: wp.array(dtype=mat33d), axis: wp.array(dtype=vec3d),
                      angle: wp.array(dtype=f64), Q0: wp.array(dtype=wp.quatd), c_lam: wp.array(dtype=f64),
                      clist: wp.array(dtype=int), ccount: wp.array(dtype=int), done: wp.array(dtype=int),
                      margin: f64):
    """Gauss-Seidel over every body-body contact's NORMAL constraint, in
    sample order, in one thread (a Jacobi
    average loses most of a resting face's support).  Each sample's
    positional impulse is accumulated in c_lam; friction is solved
    afterwards per body pair from their sum (k_body_body_friction), not
    here: see that kernel for why.

    Projected on the accumulated impulse (rung 3.1).  Push-only, the first
    samples visited took the whole load and pushed along their own normals
    until every sample was clear; on a curved contact - a tube on the low
    side of a bore, samples either side of the contact line - those
    normals lean one way round the bore, the same way every substep, and
    the tube was walked round the bore at ~0.1 of its slide along the axis
    (1.5 um in 0.1 s near the friction angle), a sideways slip that the
    patch friction resisted out of the axial friction's mu N: a 5 % long
    slide at 2 % over the friction angle.  Projected, a sample the later
    ones have lifted clear gives its push back (never below zero), and the
    sweeps converge on the smallest correction that clears every sample,
    which is symmetric where the contact is: at 8 sweeps the tube's
    sideways walk was 6e-11 m in 0.1 s.  (Alternating the sweeps'
    direction, tried with it, converged slower - 8 sweeps still walked the
    tube at 0.03 of its slide - and alone changed nothing: the first sweep
    cleared every sample and the rest had nothing to do.)  Rungs 0.4 and
    2.6, a block on a flat face, pass as before."""
    if done[0] != 0:
        return
    nc = ccount[0]
    moved = f64(0.0)                   # the largest correction this sweep made at a sample
    for ii in range(nc):
        i = clist[ii]
        b = c_body[i]
        if b < 0:
            continue
        a = s_body[i]
        pa = body_point(X[a], Q[a], s_local[i])
        pb = body_point(X[b], Q[b], c_local_b[i])
        n = wp.quat_rotate(Q[b], c_normal_b[i])
        depth = wp.dot(pb - pa, n)
        if depth <= f64(0.0) and c_lam[i] <= f64(0.0):
            continue
        ra = pa - X[a]
        rb = pb - X[b]
        # A fixed (or driven) body takes no part: its inverse mass is zero
        # and an impulse leaves it where it is, so skip its inertia (this
        # one thread's float64 work is the sweeps' cost).
        ka = kind[a]
        kb = kind[b]
        moves_a = ka != K_FIXED and ka != K_DRIVEN
        moves_b = kb != K_FIXED and kb != K_DRIVEN
        invIa = mat33d()
        invIb = mat33d()
        wa = f64(0.0)
        wb = f64(0.0)
        if moves_a:
            if ka == K_FREE or ka == K_HINGE:
                invIa = inv_inertia_world(Q[a], invI_body[a])
            wa = generalized_inv_mass(ka, inv_m[a], invIa, axis[a], ra, n)
        if moves_b:
            if kb == K_FREE or kb == K_HINGE:
                invIb = inv_inertia_world(Q[b], invI_body[b])
            wb = generalized_inv_mass(kb, inv_m[b], invIb, axis[b], rb, n)
        # A rigid slide (K_SLIDE, play 0) holds its body on its line: the
        # joint carries every load across the axis, and the body can clear
        # a contact only by moving along it, depth / |axis . n| for a
        # sample at `depth` along n.  A contact that would need more than
        # the contact margin of axial travel is across the axis - the
        # joint's, not a stop the slide can meet - and is skipped (rung
        # P.8).  Exactly across (axis . n = 0) it already was (w = 0);
        # NEARLY across it was not: B's collar driven 6.6 um into A's land
        # by the trial (the cord's explicit pull, F dt^2 / m) put samples
        # at the collar's edge within that of a cord slot's side wall,
        # whose normal is tangential to 1.6e-9, and the sweep moved B
        # 6.6 um / 1.6e-9 along the axis: 4 km.  An axial stop (|axis . n|
        # near 1) or a chamfer is never skipped unless it is deeper than
        # the margin, which nothing a substep makes reaches.
        if ka == K_SLIDE and wp.abs(wp.dot(axis[a], n)) * margin < depth:
            wa = f64(0.0)
        if kb == K_SLIDE and wp.abs(wp.dot(axis[b], n)) * margin < depth:
            wb = f64(0.0)
        if wa + wb == f64(0.0):
            continue
        # Projected Gauss-Seidel on the accumulated impulse: a sample whose
        # earlier push the others have since made too much (it is now clear
        # of the surface) gives that much back, down to zero, never below
        # (contact cannot pull).  See the docstring.
        lam_old = c_lam[i]
        lam_new = wp.max(lam_old + depth / (wa + wb), f64(0.0))
        lam = lam_new - lam_old
        if lam == f64(0.0):
            continue
        c_lam[i] = lam_new
        moved = wp.max(moved, wp.abs(lam) * (wa + wb))
        p = n * lam
        if moves_a:
            Xa, Qa, anga = apply_body_impulse(ka, inv_m[a], invIa, axis[a], ra, p, X[a], Q[a], angle[a], Q0[a])
            X[a] = Xa
            Q[a] = Qa
            angle[a] = anga
        if moves_b:
            Xb, Qb, angb = apply_body_impulse(kb, inv_m[b], invIb, axis[b], rb, -p, X[b], Q[b], angle[b], Q0[b])
            X[b] = Xb
            Q[b] = Qb
            angle[b] = angb
    # Converged: no sample moved by more than BB_CONVERGED this sweep, so the
    # rest of this substep's sweeps are skipped (the same decision every
    # run: deterministic).
    if moved < BB_CONVERGED:
        done[0] = 1


@wp.func
def rotation_vector(Q: wp.quatd, Qp: wp.quatd):
    """The rotation (axis x angle) taking Qp to Q, in the world frame."""
    dq = Q * wp.quat_inverse(Qp)
    if dq[3] < f64(0.0):
        dq = wp.quatd(-dq[0], -dq[1], -dq[2], -dq[3])
    vv = vec3d(dq[0], dq[1], dq[2])
    s = wp.length(vv)
    if s < f64(1e-18):
        return vec3d()
    return vv * (f64(2.0) * wp.atan2(s, dq[3]) / s)


@wp.func
def angular_inv_mass(kind: int, invIw: mat33d, axis: vec3d, n: vec3d):
    """1 / effective moment of inertia of a body for a unit angular impulse about n."""
    if kind == K_FREE:
        return wp.dot(n, invIw * n)
    if kind == K_HINGE:
        an = wp.dot(axis, n)
        return an * an * wp.dot(axis, invIw * axis)
    return f64(0.0)


@wp.func
def apply_body_angular(kind: int, invIw: mat33d, axis: vec3d, L: vec3d, Q: wp.quatd, ang: f64, Q0: wp.quatd):
    """Orientation after a positional angular impulse L (inertia x angle)."""
    if kind == K_FREE:
        Q = rot_exp(Q, invIw * L, f64(1.0))
    elif kind == K_HINGE:
        ang = ang + wp.dot(L, axis) * wp.dot(axis, invIw * axis)
        Q = wp.quat_from_axis_angle(axis, ang) * Q0
    return Q, ang


# Contact patches per body pair (k_body_body_friction, rung 3.3): a pair's
# contacts are grouped by normal, each group a patch with its own friction.
PATCH_MAX = 4
# Contacts whose normals are within this angle of a patch's first normal
# join it.  45 deg, as a seat's spread (SEAT_ANGLE_DEG): a tube resting on
# the low side of a bore has its contacts' normals within a few degrees of
# each other (one patch, as before); a tube tilted in a bore bears on
# opposite sides, normals 180 deg apart (two).
PATCH_ANGLE_DEG = 45.0
PATCH_COS = wp.constant(f64(math.cos(math.radians(PATCH_ANGLE_DEG))))
# Gauss-Seidel passes over the patches of a pair that has more than one
# (each pass corrects the residual slip at each patch's centroid, the
# accumulated impulse held to mu x its own normal impulse), stopped early
# once a pass moves no patch by more than BB_CONVERGED.  A pair with a
# single patch is solved in one pass, as before rung 3.3, bit for bit.
# 32: at 8, rung 3.3's tube tilted at two bands 40 mm apart was left a
# residual slip each substep and crept sideways at an accelerating rate
# (75 nm in the first 0.1 s, 145 nm in the fifth); at 32 it holds to 0.6 nm
# over 0.5 s.
PATCH_PASSES = 32


@wp.func
def patch_tangent(a: int, b: int, c: vec3d, n: vec3d, X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                  Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd)):
    """The relative tangential displacement of bodies a and b over the
    substep at the point c (the material points of each now at c, less
    where they were), normal part along n removed."""
    ca = body_local(X[a], Q[a], c)
    cb = body_local(X[b], Q[b], c)
    rel = (c - body_point(Xp[a], Qp[a], ca)) - (c - body_point(Xp[b], Qp[b], cb))
    return rel - n * wp.dot(rel, n)


@wp.kernel
def k_body_body_friction(ns: int, nb: int, s_body: wp.array(dtype=int),
                         c_body: wp.array(dtype=int), c_local_b: wp.array(dtype=vec3d),
                         c_normal_b: wp.array(dtype=vec3d), c_lam: wp.array(dtype=f64),
                         kind: wp.array(dtype=int), X: wp.array(dtype=vec3d), Q: wp.array(dtype=wp.quatd),
                         Xp: wp.array(dtype=vec3d), Qp: wp.array(dtype=wp.quatd),
                         inv_m: wp.array(dtype=f64), invI_body: wp.array(dtype=mat33d), axis: wp.array(dtype=vec3d),
                         angle: wp.array(dtype=f64), Q0: wp.array(dtype=wp.quatd), bmat: wp.array(dtype=int),
                         mu_table: wp.array2d(dtype=f64),
                         p_lam: wp.array(dtype=f64), p_ft: wp.array(dtype=vec3d), p_np: wp.array(dtype=int),
                         q_lam: wp.array(dtype=f64), q_cen: wp.array(dtype=vec3d), q_nrm: wp.array(dtype=vec3d),
                         q_seed: wp.array(dtype=vec3d), q_rad: wp.array(dtype=f64),
                         q_P: wp.array(dtype=vec3d), q_L: wp.array(dtype=f64), c_patch: wp.array(dtype=int),
                         clist: wp.array(dtype=int), ccount: wp.array(dtype=int)):
    """Coulomb friction per contact PATCH of each body pair (rungs 0.4, 3.3).

    Why not per sample: friction applied at each sample, clamped by that
    sample's own normal impulse, in a Gauss-Seidel sweep, does not add up to
    mu x N for the face.  Within a sweep the normal load lands unevenly on the
    samples (the first ones in order lift the body, the rest see little
    depth), and each sample's tangential correction rotates the body a little,
    which the next sample sees as motion to cancel.  The result was a block on
    a 16 deg incline (tan = 0.29 < mu = 0.3) creeping at 3e-4 m/s, in y as
    much as x: a threshold blurred by sample order, not by physics.

    So the normal sweeps run first and record each sample's positional
    impulse; then, per patch, its total normal impulse Lam = sum(lambda),
    its impulse-weighted centroid c and mean normal n are formed, and the
    relative tangential displacement of the two bodies AT c over this
    substep is cancelled by one correction clamped to mu x Lam.  Sticking
    holds exactly when the tangential load is below mu x N, because
    Lam / dt^2 is the patch's whole normal force, however it was shared.
    The same holds for twist about n: the patch resists it up to
    mu x Lam x r, r the impulse-weighted mean distance of the contacts from
    c (exact for spin about c under any pressure distribution).

    Patches (rung 3.3).  Until then a pair was ONE patch.  That is exact
    for contacts on one plane: a rotation about any axis in the plane
    through c moves them along n only, so cancelling the slip at c and the
    twist about n leaves nothing unresisted.  A tube tilted in a bore by a
    side load bears on OPPOSITE sides (one band at -y, the other at +y):
    the combined centroid then lies inside the bore, between them, and a
    spin about the tube's axis through it moves both contacts sideways and
    the centroid not at all - an unresisted mode.  The faceted contacts'
    torque about the axis (known limitations, rung 3.2) drove it: the tube
    spun up to 0.05 rad in 0.3 s.  So a pair's contacts are grouped by
    normal: each contact, in list order, joins the first patch whose first
    normal is within PATCH_ANGLE_DEG of its own (or opens a new one, up to
    PATCH_MAX, then joins the nearest).  Every patch is then a near-planar
    contact, and gets its own Lam, c, n, r and friction.  A pair with
    several patches is solved by PATCH_PASSES Gauss-Seidel passes over
    them, each pass correcting the residual slip at each centroid, the
    accumulated impulse held to the disc mu x that patch's Lam (and the
    twist to +-mu x Lam r); a pair with one patch takes the single pass it
    always did, bit for bit.  p_lam and p_ft keep the pair's totals (the
    summed normal impulse and the friction impulse on a), which tests read.
    Pairs and patches are visited in index order in one thread
    (deterministic)."""
    for k in range(nb * nb):
        p_lam[k] = f64(0.0)
        p_ft[k] = vec3d()
        p_np[k] = 0
        for j in range(PATCH_MAX):
            q = k * PATCH_MAX + j
            q_lam[q] = f64(0.0)
            q_cen[q] = vec3d()
            q_nrm[q] = vec3d()
            q_rad[q] = f64(0.0)
            q_P[q] = vec3d()
            q_L[q] = f64(0.0)
    nc = ccount[0]
    for ii in range(nc):
        i = clist[ii]
        b = c_body[i]
        lam = c_lam[i]
        c_patch[i] = -1
        if b < 0 or lam <= f64(0.0):
            continue
        k = s_body[i] * nb + b
        nw = wp.quat_rotate(Q[b], c_normal_b[i])
        # its patch: the first whose seed normal is within PATCH_ANGLE_DEG
        sel = int(-1)
        best = f64(-2.0)
        bestj = int(0)
        for j in range(p_np[k]):
            d = wp.dot(nw, q_seed[k * PATCH_MAX + j])
            if sel < 0 and d >= PATCH_COS:
                sel = j
            if d > best:
                best = d
                bestj = j
        if sel < 0:
            if p_np[k] < PATCH_MAX:
                sel = p_np[k]
                q_seed[k * PATCH_MAX + sel] = nw
                p_np[k] = sel + 1
            else:
                sel = bestj
        q = k * PATCH_MAX + sel
        c_patch[i] = q
        p_lam[k] = p_lam[k] + lam
        q_lam[q] = q_lam[q] + lam
        q_cen[q] = q_cen[q] + body_point(X[b], Q[b], c_local_b[i]) * lam
        q_nrm[q] = q_nrm[q] + nw * lam
    for q in range(nb * nb * PATCH_MAX):
        if q_lam[q] > f64(0.0):
            q_cen[q] = q_cen[q] / q_lam[q]
    for ii in range(nc):
        i = clist[ii]
        q = c_patch[i]
        if q < 0:
            continue
        b = c_body[i]
        q_rad[q] = q_rad[q] + wp.length(body_point(X[b], Q[b], c_local_b[i]) - q_cen[q]) * c_lam[i]
    # One set of Gauss-Seidel passes over EVERY pair's patches (rung 3.5),
    # not each pair's to convergence in turn: a body touching two others - a
    # middle section, held by its parent while its child slides on it - takes
    # the child's friction after its own pair with the parent was solved, and
    # passes per pair left that drag in it, mu m_C g dt^2 / m_B a substep:
    # rung 3.5's B crept forward at 90 um/s on a fit holding it at 2.5 x the
    # drag.  Passing over all of them lets the parent's patch take the drag
    # back.  With one pair (every scene before rung 3.5) this is the same
    # arithmetic in the same order: one pass if it has one patch, else
    # PATCH_PASSES stopped on convergence.
    total = int(0)
    for k in range(nb * nb):
        total += p_np[k]
    passes = int(1)
    if total > 1:
        passes = PATCH_PASSES
    for it in range(passes):
        moved = f64(0.0)                   # the largest correction this pass made at a patch
        for k in range(nb * nb):
            npk = p_np[k]
            if npk == 0:
                continue
            a = k / nb
            b = k - a * nb
            mu = mu_table[bmat[a], bmat[b]]
            for j in range(npk):
                q = k * PATCH_MAX + j
                Lam = q_lam[q]
                nl = wp.length(q_nrm[q])
                if Lam <= f64(0.0) or nl <= f64(0.0):
                    continue
                n = q_nrm[q] / nl
                c = q_cen[q]
                # tangential: the material points of a and b now at c, and where they were
                tang = patch_tangent(a, b, c, n, X, Q, Xp, Qp)
                tl = wp.length(tang)
                if tl > f64(0.0):
                    tdir = tang / tl
                    ra = c - X[a]
                    rb = c - X[b]
                    invIa = inv_inertia_world(Q[a], invI_body[a])
                    invIb = inv_inertia_world(Q[b], invI_body[b])
                    wta = generalized_inv_mass(kind[a], inv_m[a], invIa, axis[a], ra, tdir)
                    wtb = generalized_inv_mass(kind[b], inv_m[b], invIb, axis[b], rb, tdir)
                    if wta + wtb > f64(0.0):
                        imp = tl / (wta + wtb)
                        pt = vec3d()
                        if it == 0:
                            # the first pass (a single patch's only one): as before rung 3.3
                            if imp > mu * Lam:
                                imp = mu * Lam
                            pt = -tdir * imp
                            q_P[q] = pt
                        else:
                            # later passes: the accumulated impulse, held to the disc mu Lam
                            Pn = q_P[q] - tdir * imp
                            Pl = wp.length(Pn)
                            if Pl > mu * Lam:
                                Pn = Pn * (mu * Lam / Pl)
                            pt = Pn - q_P[q]
                            q_P[q] = Pn
                            moved = wp.max(moved, wp.length(pt) * (wta + wtb))
                        Xa, Qa, anga = apply_body_impulse(kind[a], inv_m[a], invIa, axis[a], ra, pt, X[a], Q[a], angle[a], Q0[a])
                        Xb, Qb, angb = apply_body_impulse(kind[b], inv_m[b], invIb, axis[b], rb, -pt, X[b], Q[b], angle[b], Q0[b])
                        X[a] = Xa
                        Q[a] = Qa
                        angle[a] = anga
                        X[b] = Xb
                        Q[b] = Qb
                        angle[b] = angb
                # torsion about n
                twist = wp.dot(rotation_vector(Q[a], Qp[a]) - rotation_vector(Q[b], Qp[b]), n)
                if twist != f64(0.0) and q_rad[q] > f64(0.0):
                    invIa2 = inv_inertia_world(Q[a], invI_body[a])
                    invIb2 = inv_inertia_world(Q[b], invI_body[b])
                    iwa = angular_inv_mass(kind[a], invIa2, axis[a], n)
                    iwb = angular_inv_mass(kind[b], invIb2, axis[b], n)
                    if iwa + iwb > f64(0.0):
                        L = twist / (iwa + iwb)
                        # mu x Lam x (mean lever arm), and q_rad already holds sum(lambda x r)
                        lim = mu * q_rad[q]
                        if it == 0:
                            if wp.abs(L) > lim:
                                L = wp.sign(L) * lim
                            q_L[q] = L
                        else:
                            Ln = q_L[q] + L
                            if wp.abs(Ln) > lim:
                                Ln = wp.sign(Ln) * lim
                            L = Ln - q_L[q]
                            q_L[q] = Ln
                            # the turn's move at the patch's mean lever arm
                            moved = wp.max(moved, wp.abs(L) * (iwa + iwb) * q_rad[q] / Lam)
                        Qa2, anga2 = apply_body_angular(kind[a], invIa2, axis[a], -n * L, Q[a], angle[a], Q0[a])
                        Qb2, angb2 = apply_body_angular(kind[b], invIb2, axis[b], n * L, Q[b], angle[b], Q0[b])
                        Q[a] = Qa2
                        angle[a] = anga2
                        Q[b] = Qb2
                        angle[b] = angb2
        # converged (the same decision every run: deterministic)
        if it > 0 and moved < BB_CONVERGED:
            break
    for k in range(nb * nb):
        npk = p_np[k]
        ft = vec3d()
        for j in range(npk):
            ft = ft + q_P[k * PATCH_MAX + j]
        p_ft[k] = ft                       # the friction impulse on a (rung 3.1 reads it)


# ---------------------------------------------------------------------------
# Host-side helpers
# ---------------------------------------------------------------------------
def quat_from_axis_angle(axis, angle):
    a = np.asarray(axis, float)
    a = a / np.linalg.norm(a)
    s = math.sin(angle / 2)
    return np.array([a[0] * s, a[1] * s, a[2] * s, math.cos(angle / 2)])


def quat_mul(q1, q2):
    x1, y1, z1, w1 = q1
    x2, y2, z2, w2 = q2
    return np.array([w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
                     w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
                     w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
                     w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2])


def quat_rotate(q, v):
    x, y, z, w = q
    u = np.array([x, y, z])
    return v + 2 * np.cross(u, np.cross(u, v) + w * v)


def quat_rotate_inv(q, v):
    return quat_rotate(np.array([-q[0], -q[1], -q[2], q[3]]), v)


# resample (particles along a polyline, evenly spaced, the ends kept) lives
# in lay.py since rung P.2 (imported at the top), so the CPU tools place
# particles exactly where the solver does without importing Warp.


def pseudo_normals(tm):
    """Each face's six angle-weighted pseudo-normals (Baerentzen & Aanaes
    2005), as rows [6 F, 3] in face_distance's order: its vertices a b c,
    then its edges ab ac bc.  An edge's is the sum of its two faces' normals,
    a vertex's the sum of its incident faces' normals each weighted by the
    face's angle at it.  The sign of (p - closest point) against the
    pseudo-normal of the feature the closest point lies on is the inside /
    outside test that holds at edges and corners of a watertight mesh, where
    a single face's normal does not (rung 1.3)."""
    V = np.asarray(tm.vertices, float)
    F = np.asarray(tm.faces, np.int64)
    fn = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    fn /= np.linalg.norm(fn, axis=1)[:, None]
    ang = trimesh.triangles.angles(V[F])                 # [F, 3], at a b c
    vn = np.zeros_like(V)
    for k in range(3):
        np.add.at(vn, F[:, k], fn * ang[:, k:k + 1])
    # edges: every directed edge (u, v) of a face, keyed unordered; a
    # watertight mesh has exactly two faces per edge
    en = {}
    for f in range(len(F)):
        for u, v in ((F[f, 0], F[f, 1]), (F[f, 0], F[f, 2]), (F[f, 1], F[f, 2])):
            key = (min(u, v), max(u, v))
            en[key] = en.get(key, 0.0) + fn[f]
    out = np.empty((len(F), 6, 3))
    for k in range(3):
        out[:, k] = vn[F[:, k]]
    for f in range(len(F)):
        for k, (u, v) in enumerate(((F[f, 0], F[f, 1]), (F[f, 0], F[f, 2]), (F[f, 1], F[f, 2]))):
            out[f, 3 + k] = en[(min(u, v), max(u, v))]
    out /= np.linalg.norm(out, axis=2)[:, :, None]
    return out.reshape(-1, 3)


def feature_turns(tm):
    """For each face, six turns (rad) in face_feature's order (vertices a b
    c, edges ab ac bc), for the wraps (rung 4.1, k_wrap_detect): an edge's
    the angle between its two faces' normals where it is convex (0 where
    it is concave or flat: a cord never wraps a concave edge), a vertex's
    the largest of its edges'.  Vectorised over trimesh's face adjacency
    (a watertight mesh: every edge has two faces)."""
    F = np.asarray(tm.faces, np.int64)
    nv = len(tm.vertices)
    adj_e = np.sort(np.asarray(tm.face_adjacency_edges, np.int64), axis=1)
    turn = np.where(np.asarray(tm.face_adjacency_convex), np.asarray(tm.face_adjacency_angles, float), 0.0)
    keys = adj_e[:, 0] * nv + adj_e[:, 1]
    order = np.argsort(keys)
    keys, turn, adj_e = keys[order], turn[order], adj_e[order]
    vt = np.zeros(nv)
    np.maximum.at(vt, adj_e[:, 0], turn)
    np.maximum.at(vt, adj_e[:, 1], turn)
    out = np.zeros((len(F), 6))
    for k in range(3):
        out[:, k] = vt[F[:, k]]
    for k, (a, b) in enumerate(((0, 1), (0, 2), (1, 2))):
        u = np.minimum(F[:, a], F[:, b])
        v = np.maximum(F[:, a], F[:, b])
        j = np.searchsorted(keys, u * nv + v)
        j = np.minimum(j, len(keys) - 1)
        out[:, 3 + k] = np.where(keys[j] == u * nv + v, turn[j], 0.0)
    return out.reshape(-1)


def guided_turns(tm, guides, com, deflection):
    """feature_turns for a body with guides (rung G.2): the same turns,
    zero for every mesh feature lying on a ROUNDED guide - a cylinder or a
    bore of radius > 0, an edge of radius_minor > 0 (a fillet, a rounded
    rim), a helix - pulled in from its boundaries (guides.interior) by 4 x
    the guides' tolerance (2 x the mesh deflection, check.guides_on_mesh):
    a vertex within that tolerance of such a patch's interior is on it, an
    edge both of whose ends are.  The particles rest on a rounded guide, so
    its facets wrap nothing; but a SHARP edge of the part - a hole's rim
    (kind rim), a plane meeting a bore, a slot's square corner - is sharp
    on the guides as on the mesh, and a cord turning over it with its
    particles alone cuts the corner on its chords: r4's guided tackle (rung
    G.2, attempt 1) put one particle at a time on the sharp rims of A's and
    B's top holes, the contact's normal off the bisector of the cord's
    bend, and the strands' tensions jumped by 30 - 70 % across a single
    particle there (0.093 -> 0.171 -> 0.144 -> 0.213 N over A's top hole,
    the drawn end the LOWER) - the columns' loads drifted apart under the
    draw and B threw its loops (CouplingUnstable at 30.4 ms).  So the
    wraps (rung 4.1) stay on a guided body's sharp edges, as the mesh
    path has them; `deflection` None (a scene that declares none) masks
    nothing."""
    ft = feature_turns(tm).reshape(-1, 6)
    if not deflection:
        return ft.reshape(-1)
    tol = 2.0 * float(deflection)
    rounded = []
    for g in guides:
        k = g["kind"]
        if (k in ("cylinder", "bore") and float(g["radius"]) > 0) or k == "helix" or (
                k == "edge" and float(g.get("radius_minor") or 0) > 0):
            gi = guide_interior(g, 4.0 * tol)
            if gi is not None:
                G = compile_guide(gi)
                G["p"] = G["p"] - com
                G["sp"] = G["sp"] - com
                rounded.append(G)
    if not rounded:
        return ft.reshape(-1)
    V = np.asarray(tm.vertices, float)
    on = np.zeros(len(V), bool)
    for G in rounded:
        on |= np.abs(guide_query_np(G, V)[0]) <= tol
    F = np.asarray(tm.faces, np.int64)
    for k in range(3):
        ft[:, k] = np.where(on[F[:, k]], 0.0, ft[:, k])
    for k, (a, b) in enumerate(((0, 1), (0, 2), (1, 2))):
        ft[:, 3 + k] = np.where(on[F[:, a]] & on[F[:, b]], 0.0, ft[:, 3 + k])
    return ft.reshape(-1)


def rim_neighbours(tm):
    """For each face, twelve vertex indices (rung 4.3c, slot_line): for each
    of its three edges in face_feature's order (ab, ac, bc; entries 2 x
    (6 f + 3 + k) and the next, the vertices' slots left -1), the far vertex
    of the sharp edge that continues it past its start and past its end - a
    tessellated curved rim, where a sharp edge of the part (turning at
    least WRAP_MIN_TURN_DEG between its faces, feature_turns) is meshed as a
    chain of straight edges.  At each end the continuation is the other
    sharp edge there whose direction turns least from this one's, if that
    turn is under WRAP_MIN_TURN_DEG (more is a corner of the part, which
    stays two features) and over RIM_MIN_TURN (collinear: one line already,
    same_feature); -1 where there is none.  A wrap's candidate edge then
    knows its neighbours (k_wrap_detect writes their far vertices into the
    slot) whether or not the samples nominated them."""
    V = np.asarray(tm.vertices, float)
    F = np.asarray(tm.faces, np.int64)
    out = np.full((len(F), 6, 2), -1, np.int64)
    adj_e = np.sort(np.asarray(tm.face_adjacency_edges, np.int64), axis=1)
    turn = np.where(np.asarray(tm.face_adjacency_convex), np.asarray(tm.face_adjacency_angles, float), 0.0)
    sharp = adj_e[turn >= math.radians(WRAP_MIN_TURN_DEG)]
    if len(sharp) == 0:
        return out.reshape(-1).astype(np.int32)
    inc = {}
    for u, v in sharp:
        inc.setdefault(int(u), []).append(int(v))
        inc.setdefault(int(v), []).append(int(u))
    lim = math.radians(WRAP_MIN_TURN_DEG)

    def cont(p, q):
        # the far vertex of the sharp edge at q continuing p -> q
        d = V[q] - V[p]
        d /= np.linalg.norm(d)
        best, bt = -1, lim
        for w in inc.get(q, ()):
            if w == p:
                continue
            d2 = V[w] - V[q]
            d2 = d2 / np.linalg.norm(d2)
            t = math.acos(max(-1.0, min(1.0, float(d @ d2))))
            if RIM_MIN_TURN < t < bt:
                best, bt = w, t
        return best
    sharp_set = {(int(u), int(v)) for u, v in sharp}
    for f in range(len(F)):
        for k, (a, b) in enumerate(((0, 1), (0, 2), (1, 2))):
            u, v = int(F[f, a]), int(F[f, b])
            if (min(u, v), max(u, v)) not in sharp_set:
                continue
            out[f, 3 + k, 0] = cont(v, u)          # past the start (o = u)
            out[f, 3 + k, 1] = cont(u, v)          # past the end
    return out.reshape(-1).astype(np.int32)


def feature_shares(tm):
    """For each face, six counts in face_feature's order (vertices a b c,
    edges ab ac bc): how many faces share that vertex or edge.
    contact_query gathers every face near a particle; a closest point on an
    edge or a vertex is the closest point of every face incident to it, so
    each face's hit there is weighted by 1 / that count and the feature
    counts once in all.  (Counting it only from one 'owner' face fails: the
    owner's own closest point is often elsewhere - 63 of a hole rim's 64
    corners were never counted, and the one that was tilted a centred
    bead's seat by 0.7 deg.)"""
    F = np.asarray(tm.faces, np.int64)
    vcount = np.zeros(len(tm.vertices), np.int64)
    for k in range(3):
        np.add.at(vcount, F[:, k], 1)
    ecount = {}
    for f in range(len(F)):
        for u, v in ((F[f, 0], F[f, 1]), (F[f, 0], F[f, 2]), (F[f, 1], F[f, 2])):
            key = (min(u, v), max(u, v))
            ecount[key] = ecount.get(key, 0) + 1
    out = np.zeros((len(F), 6), np.int32)
    for f in range(len(F)):
        for k in range(3):
            out[f, k] = vcount[F[f, k]]
        for k, (u, v) in enumerate(((F[f, 0], F[f, 1]), (F[f, 0], F[f, 2]), (F[f, 1], F[f, 2]))):
            out[f, 3 + k] = ecount[(min(u, v), max(u, v))]
    return out.reshape(-1)


def sample_surface(tm, spacing, subset=None):
    """Deterministic surface samples: the mesh's vertices plus a grid on each
    face at about `spacing`, optionally restricted to a region of the body
    frame (so a tube's ledges can be sampled without its whole length)."""
    pts = [np.asarray(tm.vertices, float)]
    V, F = np.asarray(tm.vertices, float), np.asarray(tm.faces)
    for f in F:
        a, b, c = V[f]
        la, lb = np.linalg.norm(b - a), np.linalg.norm(c - a)
        n1 = int(math.ceil(max(la, lb) / spacing))
        if n1 < 2:
            continue
        for i in range(n1 + 1):
            for j in range(n1 + 1 - i):
                u, v = i / n1, j / n1
                if (i == 0 and j == 0) or (i == n1) or (j == n1):
                    continue
                pts.append((a + u * (b - a) + v * (c - a))[None, :])
    P = np.concatenate(pts, axis=0)
    if subset:
        r = np.hypot(P[:, 0], P[:, 1])
        keep = np.ones(len(P), bool)
        if "radius_min" in subset:
            keep &= r >= subset["radius_min"]
        if "radius_max" in subset:
            keep &= r <= subset["radius_max"]
        if "z_min" in subset:
            keep &= P[:, 2] >= subset["z_min"]
        if "z_max" in subset:
            keep &= P[:, 2] <= subset["z_max"]
        P = P[keep]
    return P


# ---------------------------------------------------------------------------
# The solver
# ---------------------------------------------------------------------------
class Solver:
    def __init__(self, scene: Scene, check_paths=True, events_out=None):
        """Build the solver for `scene`.  First (rung P.4) the routes are
        checked as the solver will lay them (check.path_invalid, on the
        CPU, before anything is allocated): an invalid scene REFUSES TO
        START - its events are kept on `self.events`, written to the
        folder `events_out` if one is given (events.csv, summary.md) and
        to stderr, and PathInvalid is raised carrying them.
        `check_paths=False` skips the check: for the runner, which has
        made it already, and for a test that must build a scene the check
        would refuse."""
        self.scene = scene
        self.events = []
        self.design_report = None          # design.Report of a design-check scene (rung G.1)
        if check_paths:
            # rung G.1: then the guides on their meshes and, on a
            # design-check scene, the design check (check.start_checks)
            ev, exc, self.design_report = start_checks(scene, report=True)
            if self.design_report is not None and events_out is not None:
                os.makedirs(events_out, exist_ok=True)
                self.design_report.write(os.path.join(events_out, "design.md"))
            if ev:
                self.events = ev
                if events_out is not None:
                    write_refusal(ev, events_out, title="Involve solver",
                                  notes=[f"scene: {scene.path}"] + (self.design_report.notes()
                                                                     if self.design_report else []))
                for e in ev:
                    print(f"{e.monitor}: {e.cable} / {e.body}: {e.detail}", file=sys.stderr)
                raise exc(ev)
        self.settings = scene.solver
        self.dt = self.settings.substep
        self.theta = self.settings.theta
        self.beta = self.settings.beta_damping * self.dt
        self.decay = math.exp(-self.settings.damping * self.dt)
        self.time = 0.0
        self.step_count = 0
        self._build_materials()
        self._build_bodies()
        self._build_cables()
        self._build_samples()
        # The re-detect after the sweeps (rung 3.5, k_body_body_redetect) is
        # for a contact chain - a moving body pushed by another moving body's
        # correction into a stop it was clear of in the trial.  With fewer
        # than two moving bodies that have meshes there is no chain, and the
        # extra query of every sample is not made: every scene before rung
        # 3.5 runs exactly as it did.
        self.bb_chain = sum(1 for bd, tm in zip(self.bodies, self.trimeshes)
                            if bd.kind != "fixed" and tm is not None) >= 2
        self._build_coupling()
        self._lay_contacts()
        if self.settings.lay_settle and self.n:
            self._settle_lay(int(self.settings.lay_settle))
        if self.wrap_on and self.n and self.nb:
            # the wraps as laid (rung 4.1): for the laid forces and the first
            # substep's coupling guard (each substep detects them afresh)
            self._detect_wraps(self.X, self.Q)
        if self.settings.lay_forces and self.n and self.nb:
            self._lay_forces()
        self._init_adaptive()

    # -- construction --------------------------------------------------------
    def _build_materials(self):
        names = sorted({b.material for b in self.scene.bodies} | {c.material for c in self.scene.cables})
        self.materials = {n: i for i, n in enumerate(names)}
        m = max(len(names), 1)
        table = np.zeros((m, m))
        for a, b, mu in self.scene.friction:
            if a in self.materials and b in self.materials:
                table[self.materials[a], self.materials[b]] = mu
                table[self.materials[b], self.materials[a]] = mu
        self.mu_table = wp.array2d(table, dtype=f64, device=DEVICE)
        self.has_friction = bool((table > 0).any())     # no friction anywhere: one solve per substep

    def _build_bodies(self):
        sc = self.scene
        self.bodies = sc.bodies
        nb = len(sc.bodies)
        self.nb = nb
        nba = max(nb, 1)
        self.meshes = []
        self.trimeshes = []
        X, Q, kind, inv_m, I_b, invI_b, axis, bound, mesh_id, bmat = [], [], [], [], [], [], [], [], [], []
        mverts, mfaces, vert_off, face_off, fpns = [], [], [], [], []
        coms, fowns, fturns, rims, wrap_any = [], [], [], [], []
        sharp_id, self.sharp_meshes = [], []       # rung G.3t: each body's sharp-face mesh (sharp_clear)
        gofs, gall = [], []                # rung G.2: each body's guides (start, count) and the compiled guides
        wrap_on = bool(self.settings.wrap)
        jpts, plays = [], []
        for b in sc.bodies:
            tm = None
            path = sc.mesh_path(b)
            if path is not None:
                tm = trimesh.load(path, force="mesh")
                if not tm.is_watertight:
                    raise ValueError(f"body {b.name}: mesh {b.mesh} is not watertight")
            if b.mass is not None:
                mass = float(b.mass)
                com = np.asarray(b.com if b.com is not None else [0, 0, 0], float)
                I = np.asarray(b.inertia, float) if b.inertia is not None else np.eye(3) * mass * 1e-4
            elif tm is not None and b.density is not None:
                tm.density = b.density
                mass = float(tm.mass)
                com = np.asarray(tm.center_mass, float)
                I = np.asarray(tm.moment_inertia, float)
            else:
                mass, com, I = 1.0, np.zeros(3), np.eye(3) * 1e-4
            # The solver's body frame has its origin at the com.
            vert_off.append(sum(len(v) for v in mverts))
            face_off.append(sum(len(f) for f in mfaces))
            if tm is not None:
                tm = tm.copy()
                tm.apply_translation(-com)
                tm.fix_normals()               # outward winding: face_distance signs by it
                mverts.append(np.asarray(tm.vertices, float))
                mfaces.append(np.asarray(tm.faces, np.int32))
                fpns.append(pseudo_normals(tm))
                fowns.append(feature_shares(tm))
                # the features' turns, for the wraps (rung 4.1; zero - nothing wraps - with them off,
                # or on a body whose Body.wrap is False: rung 4.4a; on a
                # body with guides, only its sharp edges: the cords rest on
                # its rounded guides, never on their facets - guided_turns,
                # rung G.2)
                wrap_b_on = wrap_on and getattr(b, "wrap", True)
                if not wrap_b_on:
                    fturns.append(np.zeros(6 * len(tm.faces)))
                elif b.guides:
                    fturns.append(guided_turns(tm, b.guides, com, sc.mesh_deflection))
                else:
                    fturns.append(feature_turns(tm))
                # each sharp edge's rim neighbours (rung 4.3c, slot_line)
                rims.append(rim_neighbours(tm) if wrap_b_on else np.full(12 * len(tm.faces), -1, np.int32))
                # whether the body has any wrap feature at all (rung 4.4a):
                # k_wrap_detect skips one that has none - exactly the
                # features its own fturn test would reject, so bit-identical
                wrap_any.append(int(np.any(fturns[-1] >= math.radians(WRAP_MIN_TURN_DEG))))
                pts = wp.array(np.asarray(tm.vertices, np.float32), dtype=wp.vec3, device=DEVICE)
                idx = wp.array(np.asarray(tm.faces, np.int32).flatten(), dtype=wp.int32, device=DEVICE)
                wm = wp.Mesh(points=pts, indices=idx)
                self.meshes.append(wm)
                mesh_id.append(wm.id)
                # the faces with a wrap feature, as their own mesh (rung
                # G.3t, sharp_clear): the same float32 vertices, each face's
                # corners in the same order, so a face's distance there is
                # its distance in the full mesh
                sharp_f = np.flatnonzero((fturns[-1].reshape(-1, 6) >= math.radians(WRAP_MIN_TURN_DEG)).any(axis=1))
                if len(sharp_f):
                    sidx = wp.array(np.asarray(tm.faces, np.int32)[sharp_f].flatten(), dtype=wp.int32, device=DEVICE)
                    sm = wp.Mesh(points=pts, indices=sidx)
                    self.sharp_meshes.append(sm)
                    sharp_id.append(sm.id)
                else:
                    self.sharp_meshes.append(None)
                    sharp_id.append(0)
                bound.append(float(np.linalg.norm(tm.vertices, axis=1).max()))
            else:
                self.meshes.append(None)
                mesh_id.append(0)
                bound.append(0.0)
                wrap_any.append(0)
                self.sharp_meshes.append(None)
                sharp_id.append(0)
            self.trimeshes.append(tm)
            # the body's guides (rung G.2), in the solver's body frame (its
            # origin at the com, as the mesh above): every cord contact on
            # it asks them, not the mesh (_guide_contact)
            gofs += [len(gall), len(b.guides or [])]
            if b.guides:
                if tm is None:
                    raise ValueError(f"body {b.name}: guides need the body's mesh (its bound, body-body "
                                     f"contact, guides_on_mesh)")
                for gd in b.guides:
                    G = compile_guide(gd)
                    G["p"] = G["p"] - com
                    G["sp"] = G["sp"] - com
                    gall.append(G)
            coms.append(com)
            q = np.asarray(b.quaternion, float)
            X.append(np.asarray(b.position, float) + quat_rotate(q, com))
            Q.append(q)
            k = KIND_CODE[b.kind]
            if k == K_SLIDE and b.play:
                k = K_SLIDE_PLAY
            kind.append(k)
            # the joint's line: through joint_point (world) or the initial com
            jpts.append(np.asarray(b.joint_point, float) if b.joint_point is not None else X[-1])
            plays.append(float(b.play or 0.0))
            inv_m.append(0.0 if k in (K_FIXED, K_DRIVEN) else 1.0 / mass)
            I_b.append(I)
            invI_b.append(np.linalg.inv(I))
            axis.append(np.asarray(b.axis, float) / np.linalg.norm(b.axis) if b.axis is not None else np.array([0, 0, 1.0]))
            bmat.append(self.materials[b.material])
        self.body_index = {b.name: i for i, b in enumerate(sc.bodies)}
        # Each body's com in its scene frame: the solver's X is the com, so a
        # point given in the scene's body frame (a monitor's hole) is at
        # X + R (point - com) in the world.
        self.body_com = np.array(coms).reshape(-1, 3)
        mv = np.concatenate(mverts) if mverts else np.zeros((1, 3))
        mf = np.concatenate(mfaces).flatten() if mfaces else np.zeros(3, np.int32)
        self.mverts = wp.array(mv, dtype=vec3d, device=DEVICE)
        self.mfaces = wp.array(mf.astype(np.int32), dtype=int, device=DEVICE)
        fp = np.concatenate(fpns) if fpns else np.zeros((6, 3))
        self.fpn = wp.array(fp, dtype=vec3d, device=DEVICE)
        fo = np.concatenate(fowns) if fowns else np.zeros(6, np.int32)
        self.fown = wp.array(fo.astype(np.int32), dtype=int, device=DEVICE)
        ft = np.concatenate(fturns) if fturns else np.zeros(6)
        self.fturn = wp.array(ft, dtype=f64, device=DEVICE)
        rn = np.concatenate(rims) if rims else np.full(12, -1, np.int32)
        self.rim_nb = wp.array(rn.astype(np.int32), dtype=int, device=DEVICE)
        self.wrap_any = wp.array(np.array(wrap_any or [0], np.int32), dtype=int, device=DEVICE)
        self.gofs = wp.array(np.array(gofs or [0, 0], np.int32), dtype=int, device=DEVICE)
        self.n_guides = len(gall)
        if not gall:
            # a placeholder (never read: every body's count is 0)
            gall = [compile_guide({"kind": "cylinder", "axis": [0, 0, 1], "radius": 1.0, "z0": 0.0, "z1": 1.0})]
        self.guides = guides_to_warp(gall, DEVICE)
        self.vert_off = wp.array(np.array(vert_off or [0], np.int32), dtype=int, device=DEVICE)
        self.face_off = wp.array(np.array(face_off or [0], np.int32), dtype=int, device=DEVICE)

        def A(v, dt):
            return wp.array(np.asarray(v, float).reshape(nb, -1) if nb else np.zeros((1, dt._length_)),
                            dtype=dt, device=DEVICE)
        self.X, self.Xp = A(X, vec3d), A(X, vec3d)
        self.Q, self.Qp, self.Q0 = A(Q, wp.quatd), A(Q, wp.quatd), A(Q, wp.quatd)
        self.V = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.W = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.kind = wp.array(np.array(kind or [0], np.int32), dtype=int, device=DEVICE)
        self.inv_m = wp.array(np.array(inv_m or [0.0]), dtype=f64, device=DEVICE)
        self.I_body = wp.array(np.array(I_b).reshape(nb, 3, 3) if nb else np.eye(3).reshape(1, 3, 3), dtype=mat33d, device=DEVICE)
        self.invI_body = wp.array(np.array(invI_b).reshape(nb, 3, 3) if nb else np.eye(3).reshape(1, 3, 3), dtype=mat33d, device=DEVICE)
        self.axis = A(axis, vec3d)
        self.bound = wp.array(np.array(bound or [0.0]), dtype=f64, device=DEVICE)
        self.mesh_id = wp.array(np.array(mesh_id or [0], np.uint64), dtype=wp.uint64, device=DEVICE)
        self.sharp_id = wp.array(np.array(sharp_id or [0], np.uint64), dtype=wp.uint64, device=DEVICE)
        self.bmat = wp.array(np.array(bmat or [0], np.int32), dtype=int, device=DEVICE)
        self.angle = wp.zeros(nba, dtype=f64, device=DEVICE)
        self.joint_pt = A(jpts, vec3d)
        self.play = wp.array(np.array(plays or [0.0]), dtype=f64, device=DEVICE)
        self.joint_clamp = wp.zeros(nba, dtype=f64, device=DEVICE)
        self.F_cable = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.T_cable = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.F_ext_np = np.zeros((nba, 3))
        self.T_ext_np = np.zeros((nba, 3))
        self.F_ext = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.T_ext = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.motor_stall_np = np.zeros(nba)
        self.motor_k_np = np.zeros(nba)
        self.motor_duty_np = np.zeros(nba)
        self.motor_limit_np = np.zeros(nba)          # 0: no torque limit
        self.motor_current_fig = {}                  # body index -> (i0, i_stall, stall torque): state's motor_current
        self.drive_angle_np = np.zeros(nba)
        for d in sc.drives:
            i = self.body_index[d.body]
            if d.type == "motor":
                if self.bodies[i].kind != "hinge":
                    raise ValueError(f"motor drive on {d.body!r}: the motor turns a hinge body, not a "
                                     f"{self.bodies[i].kind!r} one")
                if not (d.stall_torque and d.stall_torque > 0 and d.noload_speed and d.noload_speed > 0):
                    raise ValueError(f"motor drive on {d.body!r}: stall_torque and noload_speed must be > 0")
                self.motor_stall_np[i] = d.stall_torque
                self.motor_k_np[i] = d.stall_torque / d.noload_speed
                if d.torque_limit is not None:
                    if not d.torque_limit > 0:
                        raise ValueError(f"motor drive on {d.body!r}: torque_limit must be > 0 (None: no limit)")
                    self.motor_limit_np[i] = d.torque_limit
                if d.current is not None:
                    self.motor_current_fig[i] = (float(d.current["i0"]), float(d.current["i_stall"]),
                                                 float(d.stall_torque))
        self.motor_limit = wp.array(self.motor_limit_np, dtype=f64, device=DEVICE)
        self.motor_tau = wp.zeros(nba, dtype=f64, device=DEVICE)
        self.motor_stall = wp.array(self.motor_stall_np, dtype=f64, device=DEVICE)
        self.motor_k = wp.array(self.motor_k_np, dtype=f64, device=DEVICE)
        self.motor_duty = wp.array(self.motor_duty_np, dtype=f64, device=DEVICE)
        self.drive_angle = wp.array(self.drive_angle_np, dtype=f64, device=DEVICE)
        self.part_lin = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)
        self.part_ang = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)

    def _build_cables(self):
        sc = self.scene
        self.moving = []                   # (particle, start position, [[t, dx, dy, dz], ...])
        xs, mass, rads, cable_of, l0, EA, ctype, cbody, clocal, pmat = [], [], [], [], [], [], [], [], [], []
        c_start, c_end = [], []
        self.cable_info = []
        self.cuts = []                     # [t, global segment index, cable, s] (Cable feature `cut`, rung P.4), by time
        Xn = self.X.numpy().reshape(-1, 3)
        Qn = self.Q.numpy().reshape(-1, 4)
        for ci, c in enumerate(sc.cables):
            pts, s = cable_points(c, self.settings.spacing)
            n = len(pts)
            start = len(xs)
            c_start.append(start)
            c_end.append(start + n)
            # Rest lengths: the laid lengths, shortened by the strain of the
            # tension the cable is laid at (Cable.pretension, rung 2.4).  A
            # pretensioned cord's laid length is each segment's chord, not
            # the arc of the polyline it was resampled from: on a 12.5 mm
            # drum at 0.3 mm spacing the chord is short of the arc by
            # theta^2/24 = 2.4e-5, which at EA 6 kN is 0.14 N of a 0.49 N
            # pretension lost before the first substep.  A cord laid at rest
            # length (0) keeps its arc lengths, as every rung before 2.4 did.
            #
            # Laid slack (Cable.slack, rung P.4): every segment's rest length
            # is its laid arc length times (1 + slack / laid length), so the
            # cord is `slack` longer than its route, evenly along it, and
            # taut only once its ends have separated by that much.  Its
            # masses are the longer cord's.
            if c.pretension and c.slack:
                raise ValueError(f"cable {c.name}: laid both at a pretension and slack (Cable.slack)")
            if c.slack < 0:
                raise ValueError(f"cable {c.name}: slack {c.slack} < 0 (a cord laid stretched is a pretension)")
            if c.pretension:
                # a number, or per run [[s, T], ...] (rung P.6: a cord whose
                # runs either side of a mid-cord pin are laid at different
                # tensions; scene.segment_pretension)
                seg = np.linalg.norm(np.diff(pts, axis=0), axis=1) / (1.0 + segment_pretension(c, s) / c.EA)
            elif c.slack:
                seg = np.diff(s) * (1.0 + c.slack / s[-1])
            else:
                seg = np.diff(s)
            area = math.pi * c.diameter ** 2 / 4
            m = np.zeros(n)
            m[:-1] += c.density * area * seg / 2
            m[1:] += c.density * area * seg / 2
            r = np.full(n, c.diameter / 2)
            ct = np.full(n, C_FREE, np.int32)
            cb = np.full(n, -1, np.int32)
            cl = np.zeros((n, 3))
            feats = []
            for f in c.features:
                k = int(np.argmin(np.abs(s - f["s"])))
                feats.append((f, k))
                if f["type"] == "fixed":
                    ct[k] = C_FIXED
                    if f.get("motion"):
                        self.moving.append((start + k, pts[k].copy(), np.asarray(f["motion"], float)))
                elif f["type"] == "pin":
                    b = self.body_index[f["body"]]
                    ct[k] = C_PIN
                    cb[k] = b
                    cl[k] = quat_rotate_inv(Qn[b], pts[k] - Xn[b])
                elif f["type"] == "knot":
                    r[k] = f["diameter"] / 2
                elif f["type"] == "mass":
                    m[k] += f["mass"]
                elif f["type"] == "cut":
                    # the segment the arc position s lies on (between the
                    # particles either side of it); s at a particle cuts the
                    # segment after it, the last particle's the one before
                    j = min(max(int(np.searchsorted(s, f["s"], side="right")) - 1, 0), n - 2)
                    self.cuts.append([float(f["t"]), start + j, c.name, float(f["s"])])
            xs.extend(pts)
            mass.extend(m)
            rads.extend(r)
            cable_of.extend([ci] * n)
            l0.extend(list(seg) + [1.0])
            EA.extend([c.EA] * n)
            ctype.extend(ct)
            cbody.extend(cb)
            clocal.extend(cl)
            pmat.extend([self.materials[c.material]] * n)
            self.cable_info.append({"name": c.name, "start": start, "end": start + n, "s": s,
                                    "features": feats, "diameter": c.diameter})
        self.n = len(xs)
        self.nc = len(sc.cables)
        self.cuts.sort(key=lambda c: (c[0], c[1]))
        self.cuts_done = 0                 # how many of self.cuts have been applied
        n = max(self.n, 1)

        def A(v, dt):
            return wp.array(np.asarray(v, float).reshape(len(v), -1) if len(v) else np.zeros((1, dt._length_)),
                            dtype=dt, device=DEVICE)

        def S(v, dt, fill=0):
            return wp.array(np.asarray(v if len(v) else [fill], dt), dtype={np.float64: f64, np.int32: int}[dt], device=DEVICE)
        self.x, self.xp = A(xs, vec3d), A(xs, vec3d)
        self.v = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.mass = S(mass, np.float64)
        self.rad = S(rads, np.float64)
        self.cable_of = S(cable_of, np.int32)
        self.l0 = S(l0, np.float64, 1.0)
        self.EA = S(EA, np.float64)
        self.pmat = S(pmat, np.int32)
        self.c_start = S(c_start, np.int32)
        self.c_end = S(c_end, np.int32, 1)
        self.ctype = S(ctype, np.int32)
        self.cbody = S(cbody, np.int32, -1)
        self.clocal = A(clocal, vec3d)
        self.cnormal = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.cnormal_local = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.cN = wp.zeros(n, dtype=f64, device=DEVICE)
        self.cseat = wp.zeros(n, dtype=int, device=DEVICE)          # 1: the last refresh found it seated
        self.fric_force = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.reaction = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.dv_known = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.dv_slip = wp.zeros(n, dtype=vec3d, device=DEVICE)    # a contact particle's target if it slips
        self.cn_slip = wp.zeros(n, dtype=vec3d, device=DEVICE)    # ... and its slip plane's normal
        self.cn_used = wp.zeros(n, dtype=vec3d, device=DEVICE)    # the normal the last solve constrained
        self.cn2_slip = wp.zeros(n, dtype=vec3d, device=DEVICE)   # a crease's second slip normal (zero: none)
        self.cn2_used = wp.zeros(n, dtype=vec3d, device=DEVICE)   # ... as the last solve constrained it
        self.cdrop = wp.zeros(n, dtype=int, device=DEVICE)        # a crease's second wall let go this substep
        self.cfmode = wp.zeros(n, dtype=int, device=DEVICE)       # 1: slip friction a fixed force for a pass
        self.ckt = wp.zeros(n, dtype=f64, device=DEVICE)          # slip friction damper's coefficient
        self.cub = wp.zeros(n, dtype=vec3d, device=DEVICE)        # body point's motion under a contact
        self.cslide = wp.zeros(n, dtype=f64, device=DEVICE)       # a slipping particle's last slide
        self.tension = wp.zeros(n, dtype=f64, device=DEVICE)
        self.n_seg = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.seg_w = wp.zeros(n, dtype=vec3d, device=DEVICE)    # segment turning rates (bending-rate damping)
        self.seg_w_prev = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.seg_w_ref = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.contact_depth = wp.zeros(n, dtype=f64, device=DEVICE)
        self.ftarget = A(xs, vec3d)       # fixed particles' world targets (start positions until moved)
        nm = max(len(self.moving), 1)
        self.mv_idx = wp.array(np.array([m[0] for m in self.moving] or [0], np.int32), dtype=int, device=DEVICE)
        self.mv_pos = wp.zeros(nm, dtype=vec3d, device=DEVICE)
        self.force_body = wp.full(n, -1, dtype=int, device=DEVICE)
        self.force_lin = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.force_ang = wp.zeros(n, dtype=vec3d, device=DEVICE)
        for name in ("D", "U", "Dp", "Up", "Di", "ZL"):
            setattr(self, name, wp.zeros(n, dtype=mat33d, device=DEVICE))
        for name in ("rhs", "bp", "y", "dv"):
            setattr(self, name, wp.zeros(n, dtype=vec3d, device=DEVICE))
        # Wraps (rung 4.1, SolverSettings.wrap): per segment (indexed by its
        # first particle) the body it wraps (-1: its chord), the feature's
        # point, direction and outward direction in that body's frame, and
        # the wrap's friction damper; the force each puts on its body.  With
        # the setting off nothing is detected and every segment is its chord.
        self.wrap_on = bool(self.settings.wrap)
        # a particle on a sharp feature leaves its contact there to the
        # wraps down to this depth (wrap_owned; -1: wraps off, never)
        self.wrap_own = 0.5 * float(self.settings.penetration_target) if self.wrap_on else -1.0
        # ... and between the passes (k_contact_catch) down to half the
        # cord's radius: a pass's iterate overshoots into the offset near the
        # surface, where the wrap's stiffness is ~T / t, and a catch there
        # held the particle to a tangent plane for the rest of the substep,
        # 2 um off the cylinder at 0.44 m/s - 0.3 N of the wrap's pull on it
        # unbalanced, a 2.5 % step in the tension across a frictionless lip.
        # The wrap pushes an end inside its offset back out by itself
        # (wrap_end, mirrored: 0.1 T at 1 um deep); the refresh after the
        # solve keeps the backstop at wrap_own.
        self.wrap_own_catch = 0.5 * float(np.min(self.rad.numpy()[:max(n, 1)])) if self.wrap_on and n else -1.0
        # WRAP_K candidate slots a segment (k_wrap_detect, seg_slot)
        nk = max(n, 1) * int(WRAP_K)
        self.wrap_b = wp.full(nk, -1, dtype=int, device=DEVICE)
        self.wrap_o = wp.zeros(nk, dtype=vec3d, device=DEVICE)
        self.wrap_e = wp.zeros(nk, dtype=vec3d, device=DEVICE)
        self.wrap_m = wp.zeros(nk, dtype=mat44d, device=DEVICE)
        self.wrap_sd = wp.zeros(nk, dtype=f64, device=DEVICE)
        # k_wrap_detect's own candidates, before k_wrap_share joins the
        # neighbours'
        self.cand_b = wp.full(nk, -1, dtype=int, device=DEVICE)
        # k_wrap_queries' faces (rung G.3t): a segment, a pass, a body, a sample each
        self.wq_face = wp.full(max(self.n * 2 * self.nb * (WRAP_SAMPLES + 2), 1), -1, dtype=int, device=DEVICE)
        # each (particle, body)'s guide candidates for the substep (rung G.3t, _guide_contact.k_guide_cands;
        # -1: none taken yet, every search asks every guide)
        npb = max(self.n * self.nb, 1)
        self.gcand_pt = wp.zeros(npb, dtype=vec3d, device=DEVICE)
        self.gcand_n = wp.full(npb, -1, dtype=int, device=DEVICE)
        self.gcand_j = wp.zeros(npb * gc.CAND_MAX, dtype=int, device=DEVICE)
        self.cand_o = wp.zeros(nk, dtype=vec3d, device=DEVICE)
        self.cand_e = wp.zeros(nk, dtype=vec3d, device=DEVICE)
        self.cand_m = wp.zeros(nk, dtype=mat44d, device=DEVICE)
        self.cand_sd = wp.zeros(nk, dtype=f64, device=DEVICE)
        self.wrap_k = wp.zeros(n, dtype=f64, device=DEVICE)
        self.wforce_body = wp.full(n, -1, dtype=int, device=DEVICE)
        self.wforce_lin = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.wforce_ang = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.hold_type = wp.zeros(n, dtype=int, device=DEVICE)
        self.hold_body = wp.zeros(n, dtype=int, device=DEVICE)
        self.weval_len = wp.zeros(n, dtype=f64, device=DEVICE)
        self.weval_ga = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.weval_gb = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.weval_pt = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.weval_on = wp.zeros(n, dtype=int, device=DEVICE)
        self.weval_body = wp.full(n, -1, dtype=int, device=DEVICE)
        self._build_chunks(c_start, c_end)

    def _build_chunks(self, c_start, c_end):
        """The partitioned solve's layout (k_chain_chunks): per cable, chunks
        of up to CHAIN_CHUNK particles with one separator particle between
        consecutive chunks; the last particle always lies in a chunk."""
        ca, cb, cl, cr, sep, slc, src, s0, s1 = [], [], [], [], [], [], [], [], []
        for p0, p1 in zip(c_start, c_end):
            s0.append(len(sep))
            a = p0
            while True:
                b = min(a + CHAIN_CHUNK - 1, p1 - 1)
                k = len(ca)
                ca.append(a)
                cb.append(b)
                cl.append(sep[-1] if a > p0 else -1)
                if b + 2 <= p1 - 1:            # a separator, and a chunk after it
                    cr.append(b + 1)
                    sep.append(b + 1)
                    slc.append(k)
                    src.append(k + 1)
                    a = b + 2
                else:
                    if b < p1 - 1:              # one particle left: it joins this chunk
                        cb[-1] = p1 - 1
                    cr.append(-1)
                    break
            s1.append(len(sep))
        self.nchunk = len(ca)

        def I(v):
            return wp.array(np.array(v or [0], np.int32), dtype=int, device=DEVICE)
        self.chunk_a, self.chunk_b, self.chunk_l, self.chunk_r = I(ca), I(cb), I(cl), I(cr)
        self.sep_node, self.sep_lc, self.sep_rc = I(sep), I(slc), I(src)
        self.c_sep0, self.c_sep1 = I(s0), I(s1)
        nk, ns = max(self.nchunk, 1), max(len(sep), 1)
        self.ch_xa = wp.zeros(nk, dtype=vec3d, device=DEVICE)
        self.ch_xb = wp.zeros(nk, dtype=vec3d, device=DEVICE)
        for name in ("ch_XLa", "ch_XLb", "ch_XRa", "ch_XRb"):
            setattr(self, name, wp.zeros(nk, dtype=mat33d, device=DEVICE))
        self.sep_Si = wp.zeros(ns, dtype=mat33d, device=DEVICE)
        self.sep_SU = wp.zeros(ns, dtype=mat33d, device=DEVICE)
        self.sep_y = wp.zeros(ns, dtype=vec3d, device=DEVICE)

    def _solve_cables(self):
        """Solve every cable's projected system (Dp, Up, bp) into dv: the
        partitioned block-tridiagonal solve, three launches."""
        launch(k_chain_chunks, dim=self.nchunk, device=DEVICE, inputs=[
            self.chunk_a, self.chunk_b, self.chunk_l, self.chunk_r, self.Dp, self.Up, self.bp,
            self.Di, self.y, self.ZL, self.ch_xa, self.ch_xb, self.ch_XLa, self.ch_XLb, self.ch_XRa, self.ch_XRb])
        launch(k_chain_separators, dim=self.nc, device=DEVICE, inputs=[
            self.c_sep0, self.c_sep1, self.sep_node, self.sep_lc, self.sep_rc, self.Dp, self.Up, self.bp,
            self.ch_xa, self.ch_xb, self.ch_XLa, self.ch_XLb, self.ch_XRa, self.ch_XRb,
            self.sep_Si, self.sep_SU, self.sep_y, self.dv])
        launch(k_chain_backsolve, dim=self.nchunk, device=DEVICE, inputs=[
            self.chunk_a, self.chunk_b, self.chunk_l, self.chunk_r, self.Up, self.bp, self.Di, self.y, self.dv])

    def _build_samples(self):
        s_body, s_local = [], []
        for i, (b, tm) in enumerate(zip(self.bodies, self.trimeshes)):
            if b.samples is None or tm is None or b.kind == "fixed":
                continue
            pts = sample_surface(tm, b.samples, b.sample_subset)
            if b.sample_margin is not None:
                pts = pts[self._samples_near(i, pts, float(b.sample_margin))]
            s_body.extend([i] * len(pts))
            s_local.extend(pts)
        self.ns = len(s_body)
        n = max(self.ns, 1)
        self.s_body = wp.array(np.array(s_body if s_body else [0], np.int32), dtype=int, device=DEVICE)
        self.s_local = wp.array(np.asarray(s_local if s_local else np.zeros((1, 3)), float), dtype=vec3d, device=DEVICE)
        self.c_body = wp.full(n, -1, dtype=int, device=DEVICE)
        self.c_local_b = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.c_normal_b = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.c_depth = wp.zeros(n, dtype=f64, device=DEVICE)
        self.c_depth_end = wp.zeros(n, dtype=f64, device=DEVICE)  # after the solve (k_body_body_depth)
        self.c_lam = wp.zeros(n, dtype=f64, device=DEVICE)       # normal impulse per sample, this substep
        self.n_list_chunks = (n + LIST_CHUNK - 1) // LIST_CHUNK  # the contact list (k_contact_list)
        self.c_cnt = wp.zeros(self.n_list_chunks, dtype=int, device=DEVICE)
        self.c_off = wp.zeros(self.n_list_chunks, dtype=int, device=DEVICE)
        self.c_list = wp.zeros(n, dtype=int, device=DEVICE)
        self.c_count = wp.zeros(1, dtype=int, device=DEVICE)
        self.bb_done = wp.zeros(1, dtype=int, device=DEVICE)      # the sweeps have converged (BB_CONVERGED)
        npair = max(self.nb * self.nb, 1)                         # per (sampled body, other body) patch
        self.p_lam = wp.zeros(npair, dtype=f64, device=DEVICE)    # the pair's summed normal impulse
        self.p_ft = wp.zeros(npair, dtype=vec3d, device=DEVICE)   # the pair's friction impulse on the sampled body
        self.p_np = wp.zeros(npair, dtype=int, device=DEVICE)     # its patches (rung 3.3)
        nq = npair * PATCH_MAX                                    # per patch (k_body_body_friction)
        self.q_lam = wp.zeros(nq, dtype=f64, device=DEVICE)
        self.q_cen = wp.zeros(nq, dtype=vec3d, device=DEVICE)
        self.q_nrm = wp.zeros(nq, dtype=vec3d, device=DEVICE)
        self.q_seed = wp.zeros(nq, dtype=vec3d, device=DEVICE)
        self.q_rad = wp.zeros(nq, dtype=f64, device=DEVICE)
        self.q_P = wp.zeros(nq, dtype=vec3d, device=DEVICE)       # each patch's friction impulse on the sampled body
        self.q_L = wp.zeros(nq, dtype=f64, device=DEVICE)
        self.c_patch = wp.full(n, -1, dtype=int, device=DEVICE)   # each contact's patch

    def _redetect(self):
        """Rung 3.5: k_body_body_redetect, then the list rebuilt and the sweeps
        run again (they return at once unless it added a contact)."""
        nb, nch = self.nb, self.n_list_chunks
        self.bb_done.fill_(1)
        launch(k_body_body_redetect, dim=self.ns, device=DEVICE, inputs=[
            self.s_body, self.s_local, nb, self.X, self.Q, self.mesh_id, self.bound, self.settings.contact_margin,
            self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn,
            REDETECT_FRACTION * self.settings.penetration_target,
            self.c_body, self.c_local_b, self.c_normal_b, self.c_depth, self.c_lam, self.bb_done])
        launch(k_contact_count, dim=nch, device=DEVICE, inputs=[self.c_body, self.ns, self.c_cnt])
        launch(k_contact_offsets, dim=1, device=DEVICE, inputs=[self.c_cnt, nch, self.c_off, self.c_count])
        launch(k_contact_list, dim=nch, device=DEVICE, inputs=[self.c_body, self.ns, self.c_off, self.c_list])
        for _ in range(self.settings.iterations):
            launch(k_body_body_solve, dim=1, device=DEVICE, inputs=[
                self.ns, self.s_body, self.s_local, self.c_body, self.c_local_b, self.c_normal_b,
                self.kind, self.X, self.Q, self.inv_m, self.invI_body, self.axis,
                self.angle, self.Q0, self.c_lam, self.c_list, self.c_count, self.bb_done,
                float(self.settings.contact_margin)])

    def _samples_near(self, i, pts, margin):
        """Which of body i's candidate samples `pts` (its com frame) lie
        within `margin` of another body at the initial poses (rung 3.3,
        Body.sample_margin, k_sample_near): contact surfaces are chosen by
        proximity in the initial scene, so no input names them."""
        n = len(pts)
        if n == 0:
            return np.zeros(0, bool)
        marg = np.zeros(max(self.nb, 1))
        marg[i] = margin
        near = wp.zeros(n, dtype=int, device=DEVICE)
        launch(k_sample_near, dim=n, device=DEVICE, inputs=[
            wp.array(np.full(n, i, np.int32), dtype=int, device=DEVICE),
            wp.array(np.asarray(pts, float), dtype=vec3d, device=DEVICE),
            self.nb, self.X, self.Q, self.mesh_id, self.bound,
            wp.array(marg, dtype=f64, device=DEVICE), near])
        return near.numpy().astype(bool)

    def _lay_contacts(self):
        """Cables laid at a tension (Cable.pretension) start in their
        contacts (k_lay_contacts), and their rest lengths are then set from
        the particles as placed on the surfaces: the landing moves a laid
        particle by up to the route's sag between mesh facets (0.06 um on
        rung 2.4's 1024-column drum), which on 6 kN cord is 0.03 N of a
        0.49 N pretension if the rest lengths were taken before it.  The
        masses keep the laid lengths (a 1e-6 difference)."""
        pre = [c.pretension for c in self.scene.cables]
        if not self.n or not self.nb or not any(pre):
            return
        laid = np.zeros(self.n, np.int32)
        for info, T in zip(self.cable_info, pre):
            if T:
                laid[info["start"]:info["end"]] = 1
        launch(k_lay_contacts, dim=self.n, device=DEVICE, inputs=[
            self.x, wp.array(laid, dtype=int, device=DEVICE), self.rad, self.pmat, self.ctype, self.cbody,
            self.clocal, self.cnormal_local, self.cnormal, self.cseat, self.nb, self.X, self.Q, self.mesh_id,
            self.bound, self.bmat, self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.fown,
            self.mu_table, LAY_TOUCH, self.wrap_own, self.fturn, self.gofs, self.guides, self.sharp_id])
        x = self.x.numpy().reshape(-1, 3)
        l0 = self.l0.numpy()
        wl = None
        if self.wrap_on:
            # with wraps (rung 4.1) a laid segment's length is the solver's,
            # round its wrap: from its chord the laid tension would be short
            # by EA x (wrap - chord) / l0 on every segment over an edge
            self._detect_wraps(self.X, self.Q)
            wl = self._eval_wraps()["length"]
        for info, c in zip(self.cable_info, self.scene.cables):
            if c.pretension:
                a, b = info["start"], info["end"]
                seg = np.linalg.norm(np.diff(x[a:b], axis=0), axis=1) if wl is None else wl[a:b - 1]
                l0[a:b - 1] = seg / (1.0 + segment_pretension(c, info["s"]) / c.EA)
        self.l0.assign(l0)
        self.xp.assign(self.x)
        self.ftarget.assign(self.x)

    def _settle_lay(self, passes):
        """Relax the cords laid at a tension to rest in the solver's own
        model before t = 0 (SolverSettings.lay_settle, rung 4.4a): `passes`
        substeps at solver.substep with every body held where it is laid
        (kind fixed for the passes, the clock held at 0), each followed by
        the rest lengths of every pretensioned segment re-set from its
        length as the solver measures it (round its wraps) at the laid
        tension - a cord pulled through its route at that tension, as an
        assembler threads one taut, and tied off where it comes to rest.
        The passes are dynamics under the run's own velocity damping
        (solver.damping), not a velocity-zeroing descent: zeroed each pass
        (the first version) the local turns settled but a long free run's
        first mode (a 90 mm string run, ~600 rad/s) relaxed by 1e-4 a pass
        and rang at 14 mm/s once released, 2 - 6 % on the tension; damped
        at r4's 1000 /s over 400 passes of 40 us it is at rest.  Then the
        velocities are zeroed, the contacts and friction states it came to
        rest in are kept, and the clock starts at 0.  self.settle_moves
        keeps each pass's largest particle move (r4 on the GPU: 9.1 um at the first,
        0.41 nm at the 400th).

        Why: the lay (the exporter's, lay.py) is an equilibrium of ITS
        model - straight chords against the meshes - not of the solver's,
        whose wraps measure a chord over a sharp edge as the path round it
        and whose contacts hold a particle to one plane.  Where the two
        disagree the laid route is not at rest: on r4 the snug blade strings
        (27.6 mN, 0.8 um of stretch over 175 mm) cross the skirt fairlead's
        tessellated bend, where one 0.3 mm segment's wrap is 27.8 um longer
        than its chord and a particle beside it free in the air; the route
        shortened by more than the whole stretch within 20 us and every
        segment went slack.  Settled (and with the skirt's fairleads
        squared, mk2's variant `fairleads`, where as built the strings
        have no rest at all) the strings hold within 0.2 % at rest
        (test_4_4a_snug).  A cord laid at rest length runs the passes too,
        its rest lengths left as they are.  Off (0) by default: every
        earlier scene runs as it did."""
        pre = [bool(c.pretension) for c in self.scene.cables]
        if not any(pre):
            return
        kind0 = self.kind.numpy().copy()
        self.kind.assign(np.full_like(kind0, K_FIXED))
        has_moving, self.has_moving = self.has_moving, False
        adaptive = getattr(self, "adaptive", None)
        self.adaptive = None
        dt0 = self.dt
        self._set_dt(float(self.settings.substep))
        x_prev = self.x.numpy().reshape(-1, 3)[:self.n].copy()
        self.settle_moves = []
        for _ in range(passes):
            self.time = 0.0                    # moved ends and drives stay at their t = 0
            self.substep()
            length, _ = self.segment_lengths()
            l0 = self.l0.numpy()
            for info, c in zip(self.cable_info, self.scene.cables):
                if c.pretension:
                    a, b = info["start"], info["end"]
                    l0[a:b - 1] = length[a:b - 1] / (1.0 + segment_pretension(c, info["s"]) / c.EA)
            self.l0.assign(l0)
            x = self.x.numpy().reshape(-1, 3)[:self.n].copy()
            self.settle_moves.append(float(np.linalg.norm(x - x_prev, axis=1).max()))
            x_prev = x
        self.v.zero_()
        self.seg_w_prev.zero_()
        self.seg_w_ref.zero_()
        self.xp.assign(self.x)
        self.kind.assign(kind0)
        self.has_moving = has_moving
        self.adaptive = adaptive
        self._set_dt(dt0)
        self.time = 0.0
        self.step_count = 0
        self.ftarget.assign(self.x)

    def _lay_forces(self):
        """The cords' force and torque on each body at t = 0, from the lay
        (SolverSettings.lay_forces, rung P.6): what step 5 would have
        summed had there been a substep before the first - on every
        particle a body holds (a pin, a contact), the pull of its two
        segments at their laid tensions, EA (length / rest - 1), and its
        weight.  Without it the first substep's predict (step 1) takes no
        cord force at all: every body falls free under its loads for one
        substep - on mk2's r4 D+tip, carrying the 2.3 N tip load on 6.6 g,
        reached 13 mm/s in the first 41 us, and the cords it threw took
        the coupling guard over its limit within four substeps.  Rungs
        before P.6 settle that throw out with velocity damping and keep
        the zero start (the setting is off by default)."""
        x = self.x.numpy().reshape(-1, 3)
        l0 = self.l0.numpy()
        EA = self.EA.numpy()
        m = self.mass.numpy()
        ct = self.ctype.numpy()
        cb = self.cbody.numpy()
        Xb = self.X.numpy().reshape(-1, 3)
        g = np.asarray(self.scene.scenario.gravity, float)
        cn = self.cnormal.numpy().reshape(-1, 3)
        F = np.zeros((max(self.nb, 1), 3))
        T = np.zeros((max(self.nb, 1), 3))
        freed = 0
        w = self._eval_wraps() if self.wrap_on else None
        for info in self.cable_info:
            a, b = info["start"], info["end"]
            d = np.diff(x[a:b], axis=0)
            ln = np.linalg.norm(d, axis=1)
            f = m[a:b, None] * g
            if w is None:
                ten = EA[a:b - 1] * (ln / l0[a:b - 1] - 1.0)
                pull = (ten / ln)[:, None] * d     # tension x unit, i -> i + 1
                f[:-1] += pull
                f[1:] -= pull
            else:
                # with wraps (rung 4.1): each segment's tension from its
                # length round its wrap, its pull on its ends along -ga and
                # -gb, and a wrapped segment's pull on the body it wraps -
                # the rest of the balance, through the feature's line
                ten = EA[a:b - 1] * (w["length"][a:b - 1] / l0[a:b - 1] - 1.0)
                f[:-1] -= ten[:, None] * w["ga"][a:b - 1]
                f[1:] -= ten[:, None] * w["gb"][a:b - 1]
                for j in np.nonzero(w["on"][a:b - 1])[0]:
                    k = a + j
                    bw = int(w["body"][k])
                    Fw = ten[j] * (w["ga"][k] + w["gb"][k])
                    F[bw] += Fw
                    T[bw] += np.cross(w["point"][k] - Xb[bw], Fw)
            for i in range(a, b):
                k = int(ct[i])
                if k in (C_STICK, C_SLIP) and cb[i] >= 0:
                    # A laid contact the lay does not press (the surface
                    # would supply no push, or a pull, along its normal:
                    # a cord lying straight along a wall, the last
                    # particle of a wrap) starts free, where it is.  As a
                    # contact it was released by the first refresh (its
                    # reaction pulls), and those of a run grazing a wall
                    # were caught again, stuck, a substep later, each at
                    # a landing point a fraction of a micron along the
                    # cord from where its neighbours had it: on mk2's r4
                    # 1600 particles changed state in the first substep
                    # and a 0.39 N drive read 4 N at the next (rung P.6).
                    # "Not pressed" is a push below 1e-6 of the tension
                    # beside it - rounding on a straight run.
                    tl = max(ten[i - a - 1] if i > a else 0.0, ten[i - a] if i < b - 1 else 0.0, 0.0)
                    if -float(np.dot(f[i - a], cn[i])) <= 1e-6 * tl:
                        ct[i] = C_FREE
                        cb[i] = -1
                        freed += 1
                        continue
                if k in (C_PIN, C_STICK, C_SLIP) and cb[i] >= 0:
                    F[cb[i]] += f[i - a]
                    T[cb[i]] += np.cross(x[i] - Xb[cb[i]], f[i - a])
        if freed:
            self.ctype.assign(ct)
            self.cbody.assign(cb)
        self.lay_freed = freed
        self.F_cable.assign(F)
        self.T_cable.assign(T)

    # -- the adaptive substep (rung P.7) ---------------------------------------
    def _init_adaptive(self):
        """solver.adaptive {omega_dt} (rung P.7; the solver docstring, "The
        substep"): None runs every substep at solver.substep, exactly as
        before P.7 - nothing below is consulted.  Otherwise the target is
        checked and the interval bookkeeping set up; the first substep
        chooses the first interval's substep."""
        ad = self.settings.adaptive
        self.adaptive = None
        self.at_interval_end = False      # the last substep ended an output interval (adaptive only)
        self.interval_dts = []            # (interval start, substep, substeps, max omega) per interval chosen (adaptive only)
        if ad is None:
            return
        if not isinstance(ad, dict) or set(ad) != {"omega_dt"}:
            raise ValueError(f"solver.adaptive must be {{'omega_dt': target}}, not {ad!r}")
        w = float(ad["omega_dt"])
        if not 0.0 < w < COUPLING_LIMIT:
            raise ValueError(f"solver.adaptive omega_dt {w} must be over 0 and under the coupling limit {COUPLING_LIMIT}")
        rate = float(self.scene.scenario.output_rate)
        if not rate > 0.0:
            raise ValueError(f"solver.adaptive needs a positive scenario.output_rate (the interval), not {rate}")
        self.adaptive = w
        self.dt_max = float(self.settings.substep)
        self.interval = 1.0 / rate
        self.iv_index = 0                 # the interval the next substep is in
        self.iv_left = 0                  # its substeps still to run (0: choose before the next substep)
        # the decision's contact states (k_prospective_holds)
        self.pro_type = wp.zeros(max(self.n, 1), dtype=int, device=DEVICE)
        self.pro_body = wp.zeros(max(self.n, 1), dtype=int, device=DEVICE)

    def _set_dt(self, dt):
        """Change the substep, and everything the solver keeps that scales
        with it (rung P.7): the cables' stiffness-proportional damping
        coefficient beta = beta_damping x dt and the velocity decay
        exp(-damping dt) per substep.  Every kernel takes dt itself as a
        launch argument, so nothing else is cached."""
        self.dt = dt
        self.beta = self.settings.beta_damping * dt
        self.decay = math.exp(-self.settings.damping * dt)

    def coupling_omega(self, prospective=False):
        """Each moving body's omega (rad/s) on the cords it holds, from the
        current state: the coupling guard's measure (k_coupling_stiffness,
        sum of k w, an upper bound on omega^2) without the substep.  It
        depends on the positions, the contact states and the rest lengths,
        never on dt, so it is the same whatever substep reached the state.
        `prospective` (the adaptive substep's decision, rung P.7) counts a
        free particle within the contact margin of a body as held by it
        (k_prospective_holds): the contacts the coming substep can make.
        Zeros for a scene with no moving body on a cord."""
        nb, n = self.nb, self.n
        if not (n and nb and self.has_moving):
            return np.zeros(nb)
        ct, cb = self._holds()
        if prospective:
            launch(k_prospective_holds, dim=n, device=DEVICE, inputs=[
                self.x, ct, cb, self.rad, nb, self.X, self.Q, self.mesh_id, self.bound,
                self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.settings.contact_margin,
                self.pro_type, self.pro_body, self.gofs, self.guides, self.gcand_pt, self.gcand_n, self.gcand_j])
            ct, cb = self.pro_type, self.pro_body
        launch(k_coupling_stiffness, dim=n, device=DEVICE, inputs=[
            self.x, ct, cb, self.cable_of, self.c_start, self.c_end, self.l0, self.EA,
            self.kind, self.X, self.Q, self.inv_m, self.invI_body, self.axis,
            self.coup_body, self.coup_val])
        launch(k_reduce_partial, dim=(nb, CHUNKS), device=DEVICE,
                  inputs=[n, self.coup_body, self.coup_val, self.coup_val, self.coup_part, self.coup_part2])
        launch(k_reduce_final, dim=nb, device=DEVICE,
                  inputs=[self.coup_part, self.coup_part2, self.coup_sum, self.coup_sum2])
        s = self.coup_sum.numpy().reshape(-1, 3)[:nb, 0]
        return np.sqrt(np.maximum(s, 0.0))

    def _choose_dt(self):
        """The interval's substep (rung P.7): N = ceil(interval x w /
        omega_dt) equal substeps, at least ceil(interval / the ceiling), w
        the largest omega the guard's measure gives on the state at the
        interval's start, with the contacts the coming substeps can make
        (coupling_omega(prospective=True)).  The 1e-12 off the ceilings
        keeps a quotient that is a whole number up to rounding (0.01 /
        1e-4 = 100.00000000000001) at that number rather than one more."""
        w = float(np.max(self.coupling_omega(prospective=True), initial=0.0))
        self.seg_start = self.iv_index * self.interval
        n_cap = math.ceil(self.interval / self.dt_max * (1.0 - 1e-12))
        n_w = math.ceil(self.interval * w / self.adaptive * (1.0 - 1e-12))
        N = max(1, n_cap, n_w)
        self.seg_n = self.iv_left = N
        self._set_dt(self.interval / N)
        self.interval_dts.append((self.seg_start, self.dt, N, w))

    def _end_adaptive_substep(self):
        """After an adaptive substep: count it off, and at the interval's
        last substep put the time on the interval's end exactly (equal
        substeps summed would leave it an ulp or so off, and the next
        interval's frames with it)."""
        self.iv_left -= 1
        if self.iv_left == 0:
            self.iv_index += 1
            self.time = self.iv_index * self.interval
            self.at_interval_end = True
        else:
            self.time = self.seg_start + (self.seg_n - self.iv_left) * self.dt
            self.at_interval_end = False

    # -- per-substep host-side inputs ------------------------------------------
    def _build_coupling(self):
        """Buffers of the explicit coupling's stability guard (step 5,
        k_coupling_stiffness, CouplingUnstable)."""
        n, nba = max(self.n, 1), max(self.nb, 1)
        kinds = [KIND_CODE[b.kind] for b in self.bodies]
        self.has_moving = self.n > 0 and any(k in (K_FREE, K_SLIDE, K_HINGE) for k in kinds)
        self.coup_body = wp.full(n, -1, dtype=int, device=DEVICE)
        self.coup_val = wp.zeros(n, dtype=vec3d, device=DEVICE)
        self.coup_part = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)
        self.coup_part2 = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)
        self.coup_sum = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.coup_sum2 = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        # the wraps' forces on the bodies, summed (rung 4.1)
        self.wpart_lin = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)
        self.wpart_ang = wp.zeros(nba * CHUNKS, dtype=vec3d, device=DEVICE)
        self.wF_cable = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.wT_cable = wp.zeros(nba, dtype=vec3d, device=DEVICE)
        self.coup_wdt = wp.zeros(nba, dtype=f64, device=DEVICE)       # omega dt of each body on its cords, this substep
        self.coup_peak = wp.zeros(nba, dtype=f64, device=DEVICE)      # ... its largest so far

    def _holds(self):
        """The particles' holders as the coupling guard reads them: their own
        states, and with wraps (rung 4.1) a free particle at the end of a
        wrapped segment held by the body it wraps (k_wrap_holds).  Without
        wraps the solver's own arrays, untouched."""
        if not self.wrap_on:
            return self.ctype, self.cbody
        launch(k_wrap_holds, dim=self.n, device=DEVICE, inputs=[
            self.ctype, self.cbody, self.cable_of, self.c_start, self.c_end, self.wrap_b, self.hold_type,
            self.hold_body])
        return self.hold_type, self.hold_body

    def _detect_wraps(self, X, Q):
        """Each segment's wrap (k_wrap_detect) from the particles as they are
        and the bodies at (X, Q)."""
        launch(k_wrap_queries, dim=self.n * 2 * self.nb * (WRAP_SAMPLES + 2), device=DEVICE, inputs=[
            self.x, self.v, self.dt, self.cable_of, self.c_end, self.rad, self.EA, self.nb, X, Q, self.mesh_id,
            self.bound, self.wrap_any, self.sharp_id, self.wq_face])
        launch(k_wrap_detect, dim=self.n, device=DEVICE, inputs=[
            self.x, self.v, self.dt, self.cable_of, self.c_end, self.rad, self.EA, self.nb, X, Q, self.mesh_id, self.bound,
            self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.fturn,
            self.cand_b, self.cand_o, self.cand_e, self.cand_m, self.wrap_k, self.cand_sd, self.rim_nb, self.wrap_any,
            self.wq_face])
        launch(k_wrap_share, dim=self.n, device=DEVICE, inputs=[
            self.cable_of, self.c_start, self.c_end, self.x, self.rad, self.EA, X, Q,
            self.cand_b, self.cand_o, self.cand_e, self.cand_m, self.cand_sd,
            self.wrap_b, self.wrap_o, self.wrap_e, self.wrap_m, self.wrap_sd, self.wrap_k])

    def _rim_lines(self, use_iter, X, Q):
        """Refresh every segment's tangent line round a tessellated rim
        (k_rim_lines): at the particles (use_iter 0) or the passes' iterate
        (1), the bodies at (X, Q)."""
        launch(k_rim_lines, dim=self.n, device=DEVICE, inputs=[
            self.x, self.v, self.dv, self.dt, self.theta, int(use_iter), self.cable_of, self.c_end, self.rad,
            self.wrap_b, self.wrap_o, self.wrap_e, self.wrap_m, X, Q])

    def _eval_wraps(self):
        """Host copies of every segment's length and end gradients as the
        solver measures them now (k_wrap_eval: round its wrap or along its
        chord), the wraps' points and which segments wrap - round a
        tessellated rim's tangent line found at these positions (rung 4.3c:
        the laid rest lengths are measured as the run measures them)."""
        self._rim_lines(0, self.X, self.Q)
        launch(k_wrap_eval, dim=self.n, device=DEVICE, inputs=[
            self.x, self.cable_of, self.c_end, self.rad, self.wrap_b, self.wrap_o, self.wrap_e, self.wrap_m,
            self.X, self.Q, self.weval_len, self.weval_ga, self.weval_gb, self.weval_pt, self.weval_on,
            self.weval_body])
        n = self.n
        return {"length": self.weval_len.numpy()[:n].copy(), "ga": self.weval_ga.numpy().reshape(-1, 3)[:n].copy(),
                "gb": self.weval_gb.numpy().reshape(-1, 3)[:n].copy(),
                "point": self.weval_pt.numpy().reshape(-1, 3)[:n].copy(),
                "on": self.weval_on.numpy()[:n].copy(), "body": self.weval_body.numpy()[:n].copy()}

    def segment_lengths(self):
        """Each segment's length (m) as the solver measures it in the current
        state - round its wrap (rung 4.1), else its chord; a cable's last
        entry is 0 - and which segments wrap (bool)."""
        if self.wrap_on and self.nb:
            w = self._eval_wraps()
            return w["length"], w["on"] != 0
        x = self.x.numpy().reshape(-1, 3)[:self.n]
        out = np.zeros(self.n)
        for info in self.cable_info:
            a, b = info["start"], info["end"]
            out[a:b - 1] = np.linalg.norm(np.diff(x[a:b], axis=0), axis=1)
        return out, np.zeros(self.n, bool)

    def _check_coupling(self):
        """Step 5's guard: raise CouplingUnstable if any moving body's omega
        dt on the cords it holds reached COUPLING_LIMIT this substep."""
        wdt = self.coup_wdt.numpy()[:self.nb]
        b = int(np.argmax(wdt))
        if wdt[b] >= COUPLING_LIMIT:
            raise CouplingUnstable(
                f"t = {self.time + self.dt:.6f} s: body {self.bodies[b].name!r} on the cords it holds runs at omega dt = "
                f"{wdt[b]:.3f}, at or over the explicit cable-body coupling's limit {COUPLING_LIMIT} (measured "
                f"to diverge from ~1.75, 2 in theory): a substep under {self.dt * COUPLING_LIMIT / wdt[b]:.3e} s, a heavier body or a "
                f"softer / longer cord is needed (INVOLVE-GOAL.md, known limitations)")

    def _set_moving(self, t):
        """Targets of the moved fixed particles at the END of the substep
        starting at t.  Their velocity follows (k_cable_apply: the mean over
        the substep, which for a piecewise-linear table is the table's own)."""
        if not self.moving:
            return
        pos = np.array([p0 + piecewise(tab, t + self.dt) for _, p0, tab in self.moving])
        self.mv_pos.assign(pos)
        launch(k_set_moving, dim=len(self.moving), device=DEVICE,
                  inputs=[self.mv_idx, self.mv_pos, self.ftarget])

    def _set_drives(self, t):
        sc = self.scene
        changed = False
        for d in sc.drives:
            i = self.body_index[d.body]
            if d.type == "angle":
                self.drive_angle_np[i] = piecewise(d.angle, t)[0]
                changed = True
            elif d.type == "velocity":
                self.drive_angle_np[i] = d.velocity * t
                changed = True
            elif d.type == "motor":
                self.motor_duty_np[i] = piecewise(d.duty, t)[0] if d.duty else 1.0
        if changed:
            self.drive_angle.assign(self.drive_angle_np)
        if any(d.type == "motor" for d in sc.drives):
            self.motor_duty.assign(self.motor_duty_np)
        if sc.scenario.loads:
            self.F_ext_np[:] = 0
            self.T_ext_np[:] = 0
            Xn = Qn = None
            for ld in sc.scenario.loads:
                i = self.body_index[ld["body"]]
                F = piecewise(ld["force"], t)
                self.F_ext_np[i] += F
                if "point" in ld:
                    # The point is in the body's scene frame (the mesh's, as a
                    # knot's hole): the solver's X is the com, so it is at
                    # X + R (point - com) in the world (rung 3.3, the first
                    # scene with a load).
                    if Xn is None:
                        Xn, Qn = self.X.numpy().reshape(-1, 3), self.Q.numpy().reshape(-1, 4)
                    pw = Xn[i] + quat_rotate(Qn[i], np.asarray(ld["point"], float) - self.body_com[i])
                    self.T_ext_np[i] += np.cross(pw - Xn[i], F)
            self.F_ext.assign(self.F_ext_np)
            self.T_ext.assign(self.T_ext_np)

    def _apply_cuts(self, t):
        """Cable features `cut` (rung P.4) due by the substep starting at t:
        each cut segment's axial stiffness EA is set to zero, once, before
        the substep's cable assembly - from then on it carries no tension
        (k_cable_assemble: T = EA eps), no stiffness in the solve (Ka = EA
        / l0, and the Newton passes' floor TFLOOR EA) and no damping (beta
        on EA / l0), and the coupling guard's run ends there
        (run_stiffness: a free end).  Nothing else is touched: particles,
        masses, rest lengths and every other segment are as they were.
        The bodies feel it a substep later, as they feel every cable force
        (step 5: explicit coupling)."""
        due = []
        while self.cuts_done < len(self.cuts) and self.cuts[self.cuts_done][0] <= t + 1e-12:
            due.append(self.cuts[self.cuts_done][1])
            self.cuts_done += 1
        if due:
            ea = self.EA.numpy()
            ea[due] = 0.0
            self.EA.assign(ea)

    # -- the substep ---------------------------------------------------------
    def substep(self):
        if self.adaptive is not None and self.iv_left == 0:
            self._choose_dt()
        dt, th = self.dt, self.theta
        g = vec3d(*self.scene.scenario.gravity)
        nb, n = self.nb, self.n
        self._set_drives(self.time)
        self._set_moving(self.time)
        if self.cuts_done < len(self.cuts):
            self._apply_cuts(self.time)
        # Velocity damping only inside the settle window (if one is set):
        # a run can relax its rest-length start, then move undamped.
        du = self.settings.damping_until
        decay = self.decay if (du is None or self.time < du) else 1.0
        if nb:
            launch(k_bodies_predict, dim=nb, device=DEVICE, inputs=[
                self.kind, self.X, self.Q, self.Xp, self.Qp, self.V, self.W, self.inv_m, self.I_body, self.invI_body,
                self.axis, self.angle, self.F_cable, self.T_cable, self.F_ext, self.T_ext,
                self.motor_stall, self.motor_k, self.motor_duty, self.motor_limit, self.motor_tau,
                self.drive_angle, self.Q0, g, dt])
        # Body-body contact BEFORE the cables (rung 3.4): a body the cords
        # hold against a stop - a collar pulled onto its land - is predicted
        # by the cords' pull (step 5's explicit force) pull / m dt^2 INTO the
        # stop, and the contact solve takes it back out.  Solved after the
        # cables, the cable solve saw the predicted pose: a stuck bead's
        # target was that much nearer the pulled end, its tension that much
        # short (EA / run x pull dt^2 / m, a fraction (omega dt)^2 of the
        # pull), and the stop held the body at T = T_true / (1 + (omega
        # dt)^2) - 0.68 of the derived 8 N at rung 3.4's omega dt 0.69.
        # Here the cables see the poses the contacts leave, which are the
        # substep's final poses.
        if self.ns:
            launch(k_body_body_detect, dim=self.ns, device=DEVICE, inputs=[
                self.s_body, self.s_local, nb, self.X, self.Q, self.mesh_id, self.bound, self.settings.contact_margin,
                self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn,
                self.c_body, self.c_local_b, self.c_normal_b, self.c_depth, self.c_lam])
            nch = self.n_list_chunks
            launch(k_contact_count, dim=nch, device=DEVICE, inputs=[self.c_body, self.ns, self.c_cnt])
            launch(k_contact_offsets, dim=1, device=DEVICE, inputs=[self.c_cnt, nch, self.c_off, self.c_count])
            launch(k_contact_list, dim=nch, device=DEVICE, inputs=[self.c_body, self.ns, self.c_off, self.c_list])
            self.bb_done.zero_()
            for _ in range(self.settings.iterations):
                launch(k_body_body_solve, dim=1, device=DEVICE, inputs=[
                    self.ns, self.s_body, self.s_local, self.c_body, self.c_local_b, self.c_normal_b,
                    self.kind, self.X, self.Q, self.inv_m, self.invI_body, self.axis,
                    self.angle, self.Q0, self.c_lam, self.c_list, self.c_count, self.bb_done,
                    float(self.settings.contact_margin)])
            # Re-detect (rung 3.5, k_body_body_redetect): samples the sweeps
            # pushed into a surface they were not listed on join the list
            # and the sweeps run again; with none, `done` stays set and
            # nothing more is launched to any effect (the same arithmetic as
            # before, bit for bit).  Only where two moving bodies have
            # meshes (Solver.bb_chain).
            if self.bb_chain:
                self._redetect()
            launch(k_body_body_friction, dim=1, device=DEVICE, inputs=[
                self.ns, nb, self.s_body, self.c_body, self.c_local_b, self.c_normal_b, self.c_lam,
                self.kind, self.X, self.Q, self.Xp, self.Qp, self.inv_m, self.invI_body, self.axis,
                self.angle, self.Q0, self.bmat, self.mu_table, self.p_lam, self.p_ft, self.p_np,
                self.q_lam, self.q_cen, self.q_nrm, self.q_seed, self.q_rad, self.q_P, self.q_L, self.c_patch,
                self.c_list, self.c_count])
            # What penetration is left once the substep's contact solve and
            # friction are done (rung 3.2): the depth `penetration` judges.
            launch(k_body_body_depth, dim=self.ns, device=DEVICE, inputs=[
                self.s_body, self.s_local, nb, self.X, self.Q, self.mesh_id, self.bound, self.settings.contact_margin,
                self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.c_depth_end])
        if n:
            if self.wrap_on and nb:
                # the wraps (rung 4.1): from the particles and the bodies at
                # the substep's start
                self._detect_wraps(self.Xp, self.Qp)
                self._rim_lines(0, self.Xp, self.Qp)
            wrap_args = [self.rad, self.wrap_b, self.wrap_o, self.wrap_e, self.wrap_m, self.wrap_k,
                         self.Xp, self.Qp, self.X, self.Q]
            launch(k_cable_seg_omega, dim=n, device=DEVICE, inputs=[
                self.x, self.v, self.cable_of, self.c_end, self.seg_w, self.seg_w_prev, self.seg_w_ref])
            launch(k_cable_assemble, dim=n, device=DEVICE, inputs=[
                self.x, self.v, self.mass, self.cable_of, self.c_start, self.c_end, self.l0, self.EA,
                self.seg_w_ref, g, dt, th, self.beta, self.D, self.U, self.rhs, self.tension, self.n_seg] + wrap_args)
            if self.n_guides and nb:
                # the substep's guide candidates (rung G.3t): taken at the
                # particles and the bodies' end poses, each search checks
                # its own point against where they were taken
                launch(gc.k_guide_cands, dim=n * nb, device=DEVICE, inputs=[
                    self.x, self.rad, nb, self.X, self.Q, self.settings.contact_margin, self.gofs, self.guides,
                    self.gcand_pt, self.gcand_n, self.gcand_j])
            known_inputs = [
                self.x, self.v, self.ctype, self.cbody, self.clocal, self.cnormal_local,
                self.X, self.Q, self.Xp, self.Qp, self.ftarget, self.rad, self.mesh_id,
                self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.fown,
                self.settings.contact_margin, dt, th, self.dv_known, self.cnormal, self.dv_slip, self.cn_slip, self.dv]
            crease = int(bool(self.settings.crease))
            known_tail = [crease, self.cn2_slip, self.cdrop, self.gofs, self.guides, self.gcand_pt, self.gcand_n, self.gcand_j]
            launch(k_cable_known, dim=n, device=DEVICE, inputs=known_inputs + [0, self.cub] + known_tail)
            # The passes (rungs 1.2, 1.4): trial solves, each followed by a
            # contact update from its result - release / stick -> slip and
            # the slip friction's damper from its reactions
            # (k_friction_update) and contacts caught where its iterate
            # enters a body (k_contact_catch) - then the solve that is
            # applied.  Every pass after the first is a Newton step: the
            # elasticity re-linearised at the last iterate
            # (k_cable_relinearize) and the slip planes placed at its ends
            # (k_cable_known, use_iter).  No contact decision is taken from
            # the first pass, which is linearised at the start of the
            # substep: over a sharp edge its iterate carries the turning
            # stretch (k_cable_relinearize), newtons of tension that are
            # not there.  A fixed count, so no host sync and the same work
            # every substep (deterministic).  A cable that can touch nothing
            # (no bodies) and has no friction solves once.
            relin = nb > 0
            passes = self.settings.friction_iterations if (self.has_friction or relin) else 0
            constrain_inputs = [
                self.cable_of, self.c_start, self.c_end, self.ctype, self.cnormal, self.dv_known,
                self.cn_slip, self.dv_slip, self.fric_force, self.cfmode, self.ckt, self.cub, self.v,
                dt, th, self.D, self.U, self.rhs, self.Dp, self.Up, self.bp, self.cn_used, self.cn2_slip,
                self.cn2_used]
            for it in range(passes + 1):
                if it > 0 and relin:
                    if self.wrap_on and nb:
                        self._rim_lines(1, self.X, self.Q)
                    launch(k_cable_relinearize, dim=n, device=DEVICE, inputs=[
                        self.x, self.v, self.dv, self.mass, self.cable_of, self.c_start, self.c_end, self.l0,
                        self.EA, self.seg_w_ref, g, dt, th, self.beta, self.D, self.U, self.rhs] + wrap_args)
                    launch(k_cable_known, dim=n, device=DEVICE, inputs=known_inputs + [1, self.cub] + known_tail)
                launch(k_cable_constrain, dim=n, device=DEVICE, inputs=constrain_inputs)
                self._solve_cables()
                if it == passes:
                    break
                if it < FIRST_DECISION and relin:
                    continue
                launch(k_friction_update, dim=n, device=DEVICE, inputs=[
                    self.x, self.v, self.dv, self.cable_of, self.c_start, self.c_end, self.D, self.U, self.rhs,
                    self.ctype, self.cbody, self.clocal, self.cn_used, self.cnormal, self.fric_force,
                    self.cfmode, self.ckt, self.cub, self.X, self.Q, self.pmat, self.bmat, self.mu_table,
                    self.l0, self.EA, self.mass, g, dt, th, int(it < passes - FREEZE),
                    self.cseat, self.rad, self.mesh_id, self.mverts, self.mfaces, self.vert_off, self.face_off,
                    self.fpn, self.settings.contact_margin, self.cn2_used, self.cdrop,
                    self.wrap_b, self.wrap_o, self.wrap_e, self.wrap_m, self.gofs, self.guides, self.gcand_pt, self.gcand_n, self.gcand_j])
                if self.wrap_on and nb:
                    # the wraps' friction dampers from this trial (rung 4.1)
                    launch(k_wrap_friction, dim=n, device=DEVICE, inputs=[
                        self.x, self.v, self.dv, self.rad, self.l0, self.EA, self.pmat, self.bmat, self.mu_table,
                        self.wrap_b, self.wrap_o, self.wrap_e, self.wrap_m, self.X, self.Q, self.Xp, self.Qp,
                        dt, th, self.beta, self.wrap_k])
                if relin:
                    launch(k_contact_catch, dim=n, device=DEVICE, inputs=[
                        self.x, self.v, self.dv, dt, th, self.rad, self.ctype, self.cbody, self.clocal,
                        self.cnormal_local, self.cnormal, self.fric_force,
                        self.dv_slip, self.cn_slip, nb, self.X, self.Q, self.mesh_id, self.bound,
                        self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.fown,
                        self.settings.contact_margin, self.cfmode, self.ckt, self.cn2_slip, self.wrap_own,
                        self.fturn, self.gofs, self.guides, self.sharp_id, self.gcand_pt, self.gcand_n, self.gcand_j])
            # cn_used: the normal each particle's last solve constrained
            # (the slip plane's for a slipping one), which its reaction is along.
            launch(k_cable_apply, dim=n, device=DEVICE, inputs=[
                self.x, self.xp, self.v, self.cable_of, self.c_start, self.c_end, self.D, self.U, self.rhs,
                self.dv, self.ctype, self.cn_used, self.fric_force, self.cfmode, self.ckt, self.cub,
                self.cslide, dt, th, decay, self.reaction, self.cn2_used])
            if self.wrap_on and nb:
                self._rim_lines(0, self.X, self.Q)
            if nb:
                launch(k_particle_contacts, dim=n, device=DEVICE, inputs=[
                    self.x, self.xp, self.v, dt, self.Xp, self.Qp, self.rad, self.pmat, self.ctype, self.cbody, self.clocal,
                    self.cnormal_local, self.cn_used, self.cN, self.fric_force, self.reaction,
                    self.contact_depth, nb, self.X, self.Q, self.mesh_id, self.bound, self.bmat,
                    self.mverts, self.mfaces, self.vert_off, self.face_off, self.fpn, self.fown, self.mu_table,
                    self.settings.contact_margin, self.settings.release_margin, self.cfmode, self.ckt, self.cslide,
                    self.cseat, self.cable_of, self.c_start, self.c_end, self.l0, self.EA, self.mass, g,
                    self.wrap_b, self.wrap_o, self.wrap_e, self.wrap_m, self.wrap_own, self.fturn,
                    self.gofs, self.guides, self.sharp_id, self.gcand_pt, self.gcand_n, self.gcand_j])
        if nb:
            launch(k_bodies_finalize, dim=nb, device=DEVICE, inputs=[
                self.kind, self.X, self.Q, self.Xp, self.Qp, self.V, self.W, self.axis, self.angle, dt, decay,
                self.joint_pt, self.play, self.joint_clamp])
        if n and nb:
            launch(k_particle_body_forces, dim=n, device=DEVICE, inputs=[
                self.x, self.ctype, self.cbody, self.reaction, self.fric_force, self.X,
                self.force_body, self.force_lin, self.force_ang])
            launch(k_reduce_partial, dim=(nb, CHUNKS), device=DEVICE,
                      inputs=[n, self.force_body, self.force_lin, self.force_ang, self.part_lin, self.part_ang])
            launch(k_reduce_final, dim=nb, device=DEVICE,
                      inputs=[self.part_lin, self.part_ang, self.F_cable, self.T_cable])
            if self.wrap_on:
                # the wraps' pull on the bodies they wrap (rung 4.1), which
                # no particle's reaction carries, summed the same way and
                # added (exactly 0.0 to every body that nothing wraps)
                launch(k_wrap_forces, dim=n, device=DEVICE, inputs=[
                    self.x, self.xp, self.cable_of, self.c_end, self.rad, self.l0, self.EA, self.wrap_b, self.wrap_o,
                    self.wrap_e, self.wrap_m, self.wrap_k, self.X, self.Q, self.Xp, self.Qp, dt, th, self.beta,
                    self.wforce_body, self.wforce_lin, self.wforce_ang])
                launch(k_reduce_partial, dim=(nb, CHUNKS), device=DEVICE,
                          inputs=[n, self.wforce_body, self.wforce_lin, self.wforce_ang, self.wpart_lin, self.wpart_ang])
                launch(k_reduce_final, dim=nb, device=DEVICE,
                          inputs=[self.wpart_lin, self.wpart_ang, self.wF_cable, self.wT_cable])
                launch(k_add_forces, dim=nb, device=DEVICE,
                          inputs=[self.F_cable, self.T_cable, self.wF_cable, self.wT_cable])
            if self.has_moving:
                # The guard on step 5 (CouplingUnstable): the stiffness the
                # cords put on each moving body, for the forces just summed.
                ct, cb = self._holds()
                launch(k_coupling_stiffness, dim=n, device=DEVICE, inputs=[
                    self.x, ct, cb, self.cable_of, self.c_start, self.c_end, self.l0, self.EA,
                    self.kind, self.X, self.Q, self.inv_m, self.invI_body, self.axis,
                    self.coup_body, self.coup_val])
                launch(k_reduce_partial, dim=(nb, CHUNKS), device=DEVICE,
                          inputs=[n, self.coup_body, self.coup_val, self.coup_val, self.coup_part, self.coup_part2])
                launch(k_reduce_final, dim=nb, device=DEVICE,
                          inputs=[self.coup_part, self.coup_part2, self.coup_sum, self.coup_sum2])
                launch(k_coupling_check, dim=nb, device=DEVICE,
                          inputs=[self.kind, self.coup_sum, dt, self.coup_wdt, self.coup_peak])
                self._check_coupling()
        if self.adaptive is None:
            self.time += dt
        else:
            self._end_adaptive_substep()
        self.step_count += 1

    # -- running -------------------------------------------------------------
    def advance(self, duration):
        """Run `duration` seconds: round(duration / dt) substeps at a fixed
        substep; at the adaptive one (rung P.7) substeps until the time
        reaches start + duration (to within a thousandth of the ceiling:
        a duration of whole intervals ends on an interval's end exactly)."""
        if self.adaptive is None:
            steps = int(round(duration / self.dt))
            for _ in range(steps):
                self.substep()
        else:
            t_end = self.time + duration
            while self.time < t_end - 1e-3 * self.dt_max:
                self.substep()
        wp.synchronize_device(DEVICE)

    def state(self):
        """Host copies of what a trajectory frame records."""
        nb, n = self.nb, self.n
        return {"t": self.time,
                "X": self.X.numpy().reshape(-1, 3)[:nb],
                "Q": self.Q.numpy().reshape(-1, 4)[:nb],
                "V": self.V.numpy().reshape(-1, 3)[:nb],
                "W": self.W.numpy().reshape(-1, 3)[:nb],
                "angle": self.angle.numpy()[:nb],
                "x": self.x.numpy().reshape(-1, 3)[:n],
                "v": self.v.numpy().reshape(-1, 3)[:n],
                "tension": self.tension.numpy()[:n],
                "ctype": self.ctype.numpy()[:n],
                "cbody": self.cbody.numpy()[:n],
                "reaction": self.reaction.numpy().reshape(-1, 3)[:n],
                "contact_depth": self.contact_depth.numpy()[:n],
                "bb_depth": self.c_depth.numpy()[:self.ns] if self.ns else np.zeros(0),
                "bb_depth_end": self.c_depth_end.numpy()[:self.ns] if self.ns else np.zeros(0),
                # the body each sample's contact is listed against (-1: none), for the penetration monitor's pair
                "bb_other": self.c_body.numpy()[:self.ns] if self.ns else np.zeros(0, np.int32),
                "bb_lam": self.c_lam.numpy()[:self.ns] if self.ns else np.zeros(0),
                "bb_friction": self.p_ft.numpy().reshape(-1, 3)[:nb * nb],
                "joint_clamp": self.joint_clamp.numpy()[:nb],
                "F_cable": self.F_cable.numpy().reshape(-1, 3)[:nb],
                "T_cable": self.T_cable.numpy().reshape(-1, 3)[:nb],
                # rung P.4: each segment's rest length and axial stiffness
                # (segment i joins particles i and i + 1; a cable's last
                # entry is not a segment) - EA 0 where a `cut` has acted -
                # and how many of the scene's cuts have acted
                "l0": self.l0.numpy()[:n],
                "EA": self.EA.numpy()[:n],
                "cuts_done": self.cuts_done,
                # rung P.5: each body's applied motor torque about its axis
                # over the last substep (after the driver's limit; 0 with no
                # motor) and the motor's current from its line (motor_current)
                "motor_torque": self.motor_tau.numpy()[:nb],
                "motor_current": self.motor_current()}

    def motor_current(self):
        """Each body's motor current (A) over the last substep, from the
        applied torque on the motor's current line (Drive.current):
        i = i0 + (i_stall - i0) |tau| / stall, the no-load current i0 only
        while the duty is not 0 (the motor's own losses are drawn only
        while it is driven; at duty 0 the line's damping is the shorted
        winding braking, its current |tau| / k_t).  0 for a body with no
        motor, NaN for a motor that declares no current figures."""
        nb = self.nb
        out = np.zeros(nb)
        tau = self.motor_tau.numpy()[:nb]
        for d in self.scene.drives:
            if d.type != "motor":
                continue
            i = self.body_index[d.body]
            if i not in self.motor_current_fig:
                out[i] = np.nan
                continue
            i0, isl, ts = self.motor_current_fig[i]
            out[i] = (i0 if self.motor_duty_np[i] != 0.0 else 0.0) + (isl - i0) * abs(float(tau[i])) / ts
        return out
