// The camera's arithmetic (rung N.6a: the audit's U-2, U-3, U-4 and U-8),
// pure and on plain arrays; viewer.ts applies it to three.js's camera and
// OrbitControls.  Everything here is in display units (viewer.ts: the
// model fitted into FIT_UNITS, gravity's up turned to +y).
//
// - U-2: the home view centred the model in the whole window, behind the
//   panels (at 1400 x 900 the left 560 px are panels).  The model is now
//   fitted into the largest part of the window no panel covers
//   (`largestFree`, layout.ts measures the panels), and the picture's
//   centre is moved there (`viewOffset`, three.js's setViewOffset): the
//   view's projection is the same, its window shifted, so nothing but
//   where the model sits on the screen changes.  F-4's standard views
//   (rung N.6b) fit with the same two functions.
// - U-8: the wheel zoomed without bound: out past the far plane to a black
//   screen with nothing to say why, in to a dead stop at the orbit target.
//   The distance is now bounded both ways by the model's size
//   (`zoomBounds`), the far plane follows the outer bound (`farPlane`),
//   and zooming in at the inner bound moves the target forward instead of
//   stopping (`zoomStep`, `dolly`), so a part beyond the target can be
//   approached.  Rung F.2 (1.7.0's item 14): until then only the keys kept
//   that promise; the wheel, a pinch and the middle-drag went through the
//   vendored OrbitControls' own clamp, which at the inner bound moved the
//   camera 0 (the owner scrolled and the view sat still).  Every zoom path
//   now takes its step from `zoomStep` (the middle-drag through
//   `axisStep`, which is `zoomStep` without a grab; the vendored file
//   imports both, a
//   patch named in its header and in vendor/README.md).
// - The grab (rung F.2, 1.7.0's item 15): a pan or a zoom started over a
//   surface takes its depth from the hover's pick of what is under the
//   pointer, so the grabbed point stays under the pointer: OrbitControls
//   scaled a pan by the target's distance, and after zooms toward the
//   pointer the target sat close to the camera, far in front of the part,
//   and a long drag barely moved it.  Prior art: Blender's Auto Depth (the
//   depth under the mouse read at the start of a navigation, the view's
//   distance kept when nothing is there), the grab-pan of Onshape and
//   Fusion 360 (the point grabbed stays under the cursor), camera-controls'
//   `infinityDolly` (the target pushed on at minDistance).  Different from
//   Blender: the orbit target is not moved to the grabbed depth; only the
//   pan's scale (`grabPanDepth`) and the zoom's travel (`zoomStep`'s
//   `grab` for the wheel and a pinch, `axisStep`'s `depth` for the
//   middle-drag, which still zooms straight ahead, at the grabbed part's
//   rate) are taken from it, so nothing drawn changes when a drag
//   starts, and with nothing under the pointer (or the orthographic view,
//   where every depth moves alike) the arithmetic is the vendored file's.
// - U-4: the camera from the keyboard: `orbit`, `pan` and `dolly` are what
//   the 3-D view's keys do (keys.ts says which key is which).
// - U-3: a cord thinner than a pixel showed no colour at the home view.
//   N.6a drew it never thinner than 3 px at the target; rung F.7 draws
//   every tube at its true size (`cordRadius`) and a screen-space
//   hairline where the tube is under a couple of pixels (`hairlineShown`).

export type V3 = [number, number, number];

/** A rectangle of the window, CSS pixels. */
export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const scale = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
const len = (a: V3): number => Math.hypot(a[0], a[1], a[2]);
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

// ---- the free part of the window (U-2) --------------------------------------

/** The rectangle of the view `W` x `H` that no panel covers, chosen to hold
 *  the largest circle (a model's bounding sphere projects to one): the
 *  candidate whose shorter side is longest, then the larger area.  Every
 *  rectangle with its edges on the view's or the panels' edges is a
 *  candidate; a handful of panels make a few thousand, microseconds.  A
 *  view that panels cover entirely gives the whole view. */
export function largestFree(W: number, H: number, panels: readonly Rect[]): Rect {
  const ps = panels.filter((p) => p.w > 0 && p.h > 0);
  const xs = uniq([0, W, ...ps.flatMap((p) => [p.x, p.x + p.w])].map((x) => clamp(x, 0, W)));
  const ys = uniq([0, H, ...ps.flatMap((p) => [p.y, p.y + p.h])].map((y) => clamp(y, 0, H)));
  let best: Rect = { x: 0, y: 0, w: W, h: H };
  let bestKey: [number, number] = [-1, -1];
  for (let i = 0; i < xs.length; i++)
    for (let j = i + 1; j < xs.length; j++)
      for (let k = 0; k < ys.length; k++)
        for (let l = k + 1; l < ys.length; l++) {
          const r = { x: xs[i]!, y: ys[k]!, w: xs[j]! - xs[i]!, h: ys[l]! - ys[k]! };
          const key: [number, number] = [Math.min(r.w, r.h), r.w * r.h];
          if (key[0] < bestKey[0] || (key[0] === bestKey[0] && key[1] <= bestKey[1])) continue;
          if (ps.some((p) => overlap(p, r) > 0)) continue;
          best = r;
          bestKey = key;
        }
  return bestKey[0] < 0 ? { x: 0, y: 0, w: W, h: H } : best;
}

/** The area two rectangles share (0 when they only touch). */
export function overlap(a: Rect, b: Rect): number {
  const w = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x);
  const h = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
  return w > 0 && h > 0 ? w * h : 0;
}

function uniq(v: number[]): number[] {
  return [...new Set(v)].sort((a, b) => a - b);
}

function clamp(v: number, lo: number, hi: number): number {
  return Math.min(Math.max(v, lo), hi);
}

/** three.js's setViewOffset(W, H, x, y, W, H) that puts the picture's
 *  centre (where the camera looks) at the centre of `free`, rounded to
 *  whole pixels so that a picture shifted is the same pixels, not
 *  resampled. */
export function viewOffset(W: number, H: number, free: Rect): { x: number; y: number } {
  const cx = Math.round(free.x + free.w / 2);
  const cy = Math.round(free.y + free.h / 2);
  return { x: Math.round(W / 2) - cx, y: Math.round(H / 2) - cy };
}

/** The distance at which a sphere of `radius` fills `fill` of the free
 *  rectangle (its shorter way), the camera's vertical field of view
 *  `fovDeg` spanning the whole view's height `H`.  The picture's centre is
 *  the free part's (viewOffset), so the sphere is centred in it. */
export function homeDistance(radius: number, fovDeg: number, H: number, free: Rect, fill: number): number {
  const t = Math.tan((fovDeg * Math.PI) / 360);
  // the half-angles the free part spans, up and across
  const half = Math.min(Math.atan((t * free.h) / H), Math.atan((t * free.w) / H));
  return radius / Math.sin(Math.max(half, 1e-6)) / fill;
}

// ---- zoom bounds (U-8) -----------------------------------------------------

/** How close and how far the camera may be from its target, by the size
 *  of the model (`size`: its largest extent, display units, FIT_UNITS
 *  after a fit; `home`: the home distance).  In: to 1/200 of the model (a
 *  1 m mechanism's 5 mm; five times the viewer's near plane, 0.1 of 100
 *  units, so what is at the target is never cut by it); out: to twenty
 *  times the home distance (the model a few pixels across, never gone). */
export const ZOOM_IN_FRACTION = 5e-3;
export const ZOOM_OUT_HOMES = 20;

export function zoomBounds(size: number, home: number): { min: number; max: number } {
  return { min: size * ZOOM_IN_FRACTION, max: Math.max(home, size) * ZOOM_OUT_HOMES };
}

/** The far plane for the outer bound: the whole model (radius `radius`)
 *  still inside it from there, with the grid (`grid`, its half-size)
 *  under it. */
export function farPlane(max: number, radius: number, grid: number): number {
  return (max + Math.max(radius, grid)) * 1.5;
}

/** One zoom step (U-8; rung F.2 made it every path's): the camera moved
 *  toward its target (`factor` < 1) or away from it, `r` its distance to
 *  the target now.  Returns the target's new distance (`radius`: r times
 *  the factor within [min, max], and `min` when that is under min), how
 *  far the target goes ahead along the view to keep it there (`ahead`:
 *  min - r * factor at the inner bound, else 0), and how far the camera
 *  travels (`travel`, toward the target or down the pointer's ray; negative
 *  away).  Without a grab the travel is r - radius, OrbitControls' own
 *  arithmetic, except at the inner bound, where it is r - r * factor:
 *  all the zoom asked, never 0, so zooming in never stops dead.
 *
 *  `grab` (rung F.2): zooming in over a surface, its depth along the view
 *  (`depth`, display units, what the hover's pick reads) and the cosine of
 *  the pointer's ray with the view direction (`cos`).  The camera travels
 *  down the ray so that the grabbed point's depth goes to depth * factor,
 *  max(depth, min) * (1 - factor) / cos: the point stays on the ray (under
 *  the pointer) and is closed on by the zoom's factor whatever the target's
 *  distance, and once it is within the inner bound the camera goes on at
 *  min (1 - factor) a step, through it.  Zooming out keeps the travel
 *  without a grab: the outer bound is the target's (U-8), and a step out
 *  is the distance over 0.95 (view.spec's item 7). */
export function zoomStep(
  r: number,
  factor: number,
  min: number,
  max: number,
  grab: { depth: number; cos: number } | null = null,
): { radius: number; ahead: number; travel: number } {
  if (!(r > 0)) return { radius: r, ahead: 0, travel: 0 };
  const want = r * factor;
  const carried = want < min;
  const radius = carried ? min : Math.min(want, Math.max(max, min));
  const ahead = carried ? min - want : 0;
  if (grab && factor < 1 && grab.depth > 0 && grab.cos > 0) {
    return { radius, ahead, travel: (Math.max(grab.depth, min) * (1 - factor)) / grab.cos };
  }
  return { radius, ahead, travel: r - (carried ? want : radius) };
}

/** The middle-drag's step (rung F.2, attempt 3): a dolly straight ahead,
 *  toward the target (view.spec's B.3 and walk.spec 4 hold its direction
 *  and the target), `r` the target's distance now.  Without a grab it is
 *  `zoomStep`'s.  Zooming in with a grab (`depth`, the grabbed point's
 *  depth along the view when the drag started, less the camera's travel
 *  since; the hover's pick, as for the wheel) the camera travels
 *  max(depth, min) (1 - factor) along the view, so that point's depth goes
 *  to depth * factor: the drag closes on the part under the pointer at the
 *  part's rate, not the target's, which after zooms toward the pointer can
 *  sit close to the camera (the crawl item 15 names, in the drag's zoom).
 *  The target stays where it is while the camera stays outside the inner
 *  bound; past it the target is carried ahead (`ahead`), as U-8 carries
 *  it.  Returns the target's new distance, how far the target goes ahead,
 *  and how far the camera travelled (never 0 zooming in). */
export function axisStep(
  r: number,
  factor: number,
  min: number,
  max: number,
  depth: number | null,
): { radius: number; ahead: number; travel: number } {
  if (!(r > 0) || depth === null || !(depth > 0) || !Number.isFinite(depth) || !(factor < 1)) {
    return zoomStep(r, factor, min, max);
  }
  const travel = Math.max(depth, min) * (1 - factor);
  const want = r - travel;
  if (want < min) return { radius: min, ahead: min - want, travel };
  return { radius: Math.min(want, Math.max(max, min)), ahead: 0, travel };
}

/** The camera moved toward (factor < 1) or away from its target: the
 *  distance multiplied by `factor` within [min, max]; at the inner bound
 *  the target is carried forward instead, by what the zoom would have
 *  taken, so zooming in never stops dead (U-8).  The keys' zoom; the
 *  step is `zoomStep`'s, as the wheel's, a pinch's and the middle-drag's
 *  are (rung F.2). */
export function dolly(pos: V3, target: V3, factor: number, min: number, max: number): { pos: V3; target: V3 } {
  const d = sub(pos, target);
  const r = len(d);
  if (!(r > 0)) return { pos, target };
  const s = zoomStep(r, factor, min, max);
  if (!(s.ahead > 0)) return { pos: add(target, scale(d, s.radius / r)), target };
  // the camera comes to the inner bound and the target goes ahead by the
  // rest: the camera moves forward by all the zoom asked (r - r * factor)
  const t2 = add(target, scale(d, -s.ahead / r));
  return { pos: add(t2, scale(d, s.radius / r)), target: t2 };
}

/** The depth a pan's pixel is measured at (rung F.2): the grabbed point's
 *  (`grab`, along the view, display units) when the pan started over a
 *  surface, so that point follows the pointer to the pixel; else the
 *  target's distance (`r`), OrbitControls' own, where a point at the
 *  target's depth follows it.  A point at depth z moves z0 / z of the
 *  pointer for a pan measured at z0: the crawl was the target's distance
 *  shrunk by zooms toward the pointer while the part stayed far. */
export function grabPanDepth(r: number, grab: number | null): number {
  return grab !== null && grab > 0 && Number.isFinite(grab) ? grab : r;
}

// ---- the camera from the keyboard (U-4) ------------------------------------

/** The camera turned about its target: `across` radians about up (+y),
 *  `up` radians toward the top (the polar angle kept off the poles, as
 *  OrbitControls keeps it). */
export function orbit(pos: V3, target: V3, across: number, up: number): V3 {
  const d = sub(pos, target);
  const r = len(d);
  if (!(r > 0)) return pos;
  let theta = Math.atan2(d[0], d[2]);
  let phi = Math.acos(clamp(d[1] / r, -1, 1));
  theta -= across;
  phi = clamp(phi - up, 1e-3, Math.PI - 1e-3);
  const s = Math.sin(phi);
  return add(target, [r * s * Math.sin(theta), r * Math.cos(phi), r * s * Math.cos(theta)]);
}

// ---- the orbit about a pivot the user fixes (rung B.3) ----------------------

/** The camera turned about a fixed point (`pivot`) rather than about the
 *  point it looks at: `dTheta` radians about the world's up (+y, the
 *  display's up), then `dPhi` radians about the camera's right (positive
 *  turns the camera down, as OrbitControls' polar angle grows), both
 *  applied to the camera and its target together, rigidly.  The polar
 *  angle of (pos - target) is kept in [margin, pi - margin] (the keys'
 *  1e-3; OrbitControls clamps its own before calling with 0).
 *
 *  Why the pivot stays where it is on the screen: the yaw is about the
 *  up three's lookAt keeps, and the pitch is about the camera's right,
 *  which is horizontal; neither rolls the camera, so lookAt(target')
 *  with the same up gives the old camera turned by the same rotation R,
 *  and every point's coordinates in the camera's frame (the pivot's, R
 *  leaves it in place) are unchanged.  With pivot = target it is
 *  OrbitControls' own orbit, the target unmoved.  (Prior art: the
 *  report of rung B.3; camera-controls' setOrbitPoint keeps the picture
 *  still with a focal offset instead.) */
export function orbitAbout(pos: V3, target: V3, pivot: V3, dTheta: number, dPhi: number, margin = 1e-3): { pos: V3; target: V3 } {
  const d = sub(pos, target);
  const r = len(d);
  if (!(r > 0)) return { pos, target };
  const phi0 = Math.acos(clamp(d[1] / r, -1, 1));
  const dp = clamp(phi0 + dPhi, margin, Math.PI - margin) - phi0;
  const c = Math.cos(dTheta);
  const s = Math.sin(dTheta);
  const yaw = (v: V3): V3 => [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c];
  // the camera's right after the yaw: up x (pos - target), horizontal
  const dy = yaw(d);
  const h = Math.hypot(dy[0], dy[2]);
  const k: V3 = h > 0 ? [dy[2] / h, 0, -dy[0] / h] : [1, 0, 0];
  const cb = Math.cos(dp);
  const sb = Math.sin(dp);
  // Rodrigues' rotation about the unit axis k by dp
  const pitch = (v: V3): V3 => {
    const kv = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
    const x: V3 = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]];
    return [v[0] * cb + x[0] * sb + k[0] * kv * (1 - cb), v[1] * cb + x[1] * sb + k[1] * kv * (1 - cb), v[2] * cb + x[2] * sb + k[2] * kv * (1 - cb)];
  };
  const turn = (p: V3): V3 => add(pivot, pitch(yaw(sub(p, pivot))));
  return { pos: turn(pos), target: turn(target) };
}

/** The point of a ray through a pixel (`origin`, `dir`, as three's
 *  Raycaster sets them from the camera: the eye for a perspective camera,
 *  the near plane for an orthographic one) whose depth along the view
 *  direction is `depth`: (p - eye) . forward = depth, `forward` the
 *  camera's unit view direction.  Rung B.3, attempt 3: a double-click on a
 *  cord fixes the pivot there, under the pointer at the depth the cord's
 *  pick reports (viewer.ts `pick`, the depth of the cord's centre line at
 *  its nearest point), so the pivot is on the cord as the hover reads it.
 *  Null for a ray along the image plane (never one through a pixel). */
export function alongRayToDepth(origin: V3, dir: V3, eye: V3, forward: V3, depth: number): V3 | null {
  const along = dot(dir, forward);
  if (!(Math.abs(along) > 0)) return null;
  const s = (depth - dot(sub(origin, eye), forward)) / along;
  return add(origin, scale(dir, s));
}

/** Camera and target moved together across the view: `right` and `up`
 *  fractions of the distance between them, along the camera's right and
 *  up (unit vectors in the world). */
export function pan(pos: V3, target: V3, right: V3, upV: V3, dx: number, dy: number): { pos: V3; target: V3 } {
  const r = len(sub(pos, target));
  const m = add(scale(right, dx * r), scale(upV, dy * r));
  return { pos: add(pos, m), target: add(target, m) };
}

// ---- a cord's size, and its hairline (U-3, rung F.7) ------------------------

/** The width of the hairline in CSS pixels (rung F.7). A cord or a spring
 *  wire whose tube is thinner than a couple of pixels on screen gets this
 *  screen-space line along its centre line, in its colour, so the colour
 *  still reads at the home view. The line has a width in pixels, not in
 *  metres, so it claims no size (CAD's hairline, a line of width 0 drawn
 *  as the thinnest the screen can show). */
export const HAIRLINE_PX = 1.5;

/** The hairline is drawn where the tube's drawn diameter on screen is under
 *  this many pixels: a tube under two pixels rasterises in dashes (its
 *  triangles miss pixel centres), so it no longer carries the colour on
 *  its own. Above this the tube does, and the hairline goes. */
export const HAIRLINE_BELOW_PX = 2;

/** The size of a pixel (display units) at `distance` from a camera whose
 *  vertical field of view `fovDeg` spans `heightPx` pixels. */
export function pixelSize(distance: number, fovDeg: number, heightPx: number): number {
  return (2 * distance * Math.tan((fovDeg * Math.PI) / 360)) / Math.max(heightPx, 1);
}

/** The radius a cord's (or a spring wire's) tube is drawn with: its own
 *  `radius` times the width control's `factor` (1x by default), at any
 *  distance. Rung F.7 removes N.6a's U-3 floor (never under 3 px across,
 *  measured at the orbit target's distance). On the radiant-strike saber
 *  that floor drew a 0.36 mm cord about 4.3 mm wide, which misstates what
 *  a maker reads a cord for: whether it clears a part or fits a groove.
 *  The colour at the home view is now the hairline's (`hairlineShown`). */
export function cordRadius(radius: number, factor: number): number {
  if (!(radius > 0) || !(factor > 0)) return 0; // a cord with no diameter: the hairline only
  return radius * factor;
}

/** Whether a tube of drawn radius `drawn` gets the hairline where a pixel
 *  is `pixel` across (the same units): when its diameter on screen is
 *  under HAIRLINE_BELOW_PX, or it has no tube (radius 0, a cord with no
 *  diameter). Decided at each segment's own depth (viewer.ts), not at the
 *  orbit target's. */
export function hairlineShown(drawn: number, pixel: number): boolean {
  if (!(drawn > 0)) return true;
  if (!(pixel > 0)) return false;
  return (2 * drawn) / pixel < HAIRLINE_BELOW_PX;
}

// ---- standard views (F-4, rung N.6) ------------------------------------------

/** The unit vector from the target to the camera (world frame) for the
 *  view looking along -X, -Y or -Z of the world (`axis` 0, 1, 2): the
 *  camera on that axis's + side.  The screen's up is gravity's up (`up`,
 *  a unit vector), as everywhere in the viewer; for the view that looks
 *  along up itself (the top view of a scene with gravity on -z) there is
 *  no such screen up, and OrbitControls, which keeps the camera's up on
 *  gravity's, cannot sit exactly on that pole: the camera is tilted off
 *  it by VIEW_POLE_TILT, toward -Y of the world (or -X when the view is
 *  along Y), so the world's +Y (+X) is up on the screen and the turn of
 *  the picture is fixed, not left to the arithmetic's rounding.  The
 *  tilt, 1e-3 rad, moves a point at the model's edge by a twentieth of
 *  a pixel at the home distance. */
export const VIEW_POLE_TILT = 1e-3;

export function standardOffset(axis: 0 | 1 | 2, up: V3): V3 {
  const e: V3 = [0, 0, 0];
  e[axis] = 1;
  const along = e[0] * up[0] + e[1] * up[1] + e[2] * up[2];
  if (Math.abs(along) < 1 - 1e-9) return e;
  const side: V3 = [0, 0, 0];
  side[axis === 1 ? 0 : 1] = 1;
  const c = Math.cos(VIEW_POLE_TILT);
  const s = Math.sin(VIEW_POLE_TILT);
  return [e[0] * c - side[0] * s, e[1] * c - side[1] * s, e[2] * c - side[2] * s];
}

// ---- the corner axes (F-5, rung N.6) ---------------------------------------------

/** One arrow of the corner triad: a world direction as the camera sees
 *  it, on the screen (`x` right, `y` down, unit length for a direction in
 *  the screen's plane) and its depth (`z` > 0: toward the viewer). */
export interface TriadArrow {
  name: string;
  x: number;
  y: number;
  z: number;
}

/** The world's X, Y and Z, and gravity's direction (null when the scene
 *  has none), as the camera sees them: `rot` is the rotation from the
 *  world (scene metres' frame) to the camera's (x right, y up, z toward
 *  the viewer), row-major 3 x 3.  The arrows are ordered back to front,
 *  so the nearest is drawn last. */
export function triad(rot: readonly number[], gravity: V3): { axes: TriadArrow[]; gravity: TriadArrow | null } {
  const see = (name: string, v: V3): TriadArrow => {
    const cx = rot[0]! * v[0] + rot[1]! * v[1] + rot[2]! * v[2];
    const cy = rot[3]! * v[0] + rot[4]! * v[1] + rot[5]! * v[2];
    const cz = rot[6]! * v[0] + rot[7]! * v[1] + rot[8]! * v[2];
    return { name, x: cx, y: -cy, z: cz };
  };
  const axes = [see("X", [1, 0, 0]), see("Y", [0, 1, 0]), see("Z", [0, 0, 1])].sort((a, b) => a.z - b.z);
  const g = len(gravity);
  return { axes, gravity: g > 0 ? see("g", scale(gravity, 1 / g)) : null };
}

/** The triad as drawn, `L` pixels an arrow: each arrow's end and its
 *  label's place.  An arrow that points at or away from the viewer is
 *  short on the screen and its label would sit on the centre, on top of
 *  another's (the top view's Z and g did): under a third of its length it
 *  is marked instead - `toward` true for a dot (it points at the viewer),
 *  false for a ring (away) - and its label set off to the side, the
 *  axes' to the lower left, gravity's to the lower right.  `dim`: it
 *  points away, behind the screen's plane. */
export interface TriadMark {
  name: string;
  x: number;
  y: number;
  lx: number;
  ly: number;
  toward: boolean | null;
  dim: boolean;
}

export function triadMarks(t: ReturnType<typeof triad>, L: number): TriadMark[] {
  const mark = (a: TriadArrow, length: number, aside: [number, number]): TriadMark => {
    const x = a.x * length;
    const y = a.y * length;
    const short = Math.hypot(a.x, a.y) < 1 / 3;
    return {
      name: a.name, x, y,
      lx: short ? aside[0] : x * 1.3,
      ly: short ? aside[1] : y * 1.3,
      toward: short ? a.z > 0 : null,
      dim: a.z < -0.2,
    };
  };
  const out = t.axes.map((a) => mark(a, L, [-12, 12]));
  if (t.gravity) out.push(mark(t.gravity, L * 0.8, [12, 12]));
  return out;
}

// ---- orthographic, and sizes on screen (rung M.2) ------------------------------

/** The orthographic view (rung M.2; the minimum list's "an orthographic
 *  camera").  The perspective camera stays the one the controls, the keys
 *  and the framing move (its pose, its distance to the target, the zoom's
 *  bounds); the orthographic one is laid over it at each draw: the same
 *  direction and view offset, and the picture's height at the target the
 *  perspective one's there (`orthoHalfHeight`), so the model at the
 *  target is the same size in either and a zoom is a change of distance
 *  in both.  So Reset, the standard views, the keys and the wheel keep
 *  working as they do, and the toggle keeps the view where it is. */
export function orthoHalfHeight(distance: number, fovDeg: number): number {
  return distance * Math.tan((fovDeg * Math.PI) / 360);
}

/** The size of a screen pixel (display units) at `depth` along the view:
 *  a perspective camera's grows with the depth, an orthographic one's is
 *  the same everywhere (its picture's height `2 * half` over `heightPx`). */
export function pixelAt(depth: number, fovDeg: number, heightPx: number, ortho: { half: number } | null): number {
  if (ortho) return (2 * ortho.half) / Math.max(heightPx, 1);
  return pixelSize(Math.max(depth, 0), fovDeg, heightPx);
}

/** Markers are never drawn smaller than this many pixels in radius (rung
 *  M.2; round 4: the reference faults run's markers were about 2 px at
 *  home, smaller than the cords through them, 3 px across). */
export const MIN_MARKER_PX = 4;

/** The scale a marker of `radius` (display units) is drawn at so that it
 *  is at least `minPx` pixels in radius where a pixel is `pixel` display
 *  units: 1 when it is that large already (its true size), more when not. */
export function markerScale(radius: number, pixel: number, minPx = MIN_MARKER_PX): number {
  if (!(radius > 0) || !(pixel > 0) || !Number.isFinite(pixel)) return 1;
  return Math.max(1, (minPx * pixel) / radius);
}
