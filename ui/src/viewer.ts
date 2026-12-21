// The 3-D view: bodies as meshes in their poses, cords as tubes coloured
// by tension (rope.ts lays a tendon cord's centre line as the solver
// models it, tube.ts makes the tube), an optional section plane
// (section.ts works out where it goes; this file applies it).
//
// The look is the workspace's Serenity STEP viewer's (charts/
// step_viewer.serenity.html), choice for choice: black background, a 75 deg
// perspective camera at (100, 100, 200) looking at the origin, the model
// fitted into 100 units and centred, ambient 0.5 + directional 0.8 / 0.4 /
// 0.3 lights from (1,1,1) / (-1,-1,-1) / (0,1,0), Phong double-sided
// materials, 30 deg feature edges in #666, a 200-unit grid, damped orbit
// controls (0.05).  Two departures, both because a simulation is not a
// STEP file: the scene's "up" is turned to the screen's (Involve scenes
// put gravity on -z, three.js orbits about +y), and the grid sits under
// the model rather than through its middle.
//
// Frames.  Everything simulated lives in `world` (scene metres, the
// solver's frame).  `root` maps it to the display: scale 100 / size,
// gravity's up to +y, the model's centre to the origin.  A body's mesh is
// translated once by -com, so placing the body is position = X (the
// trajectory's com), quaternion = Q - nothing is recomputed per vertex.

import * as THREE from "three";
import { LineMaterial } from "three/examples/jsm/lines/LineMaterial.js";
import { LineSegments2 } from "three/examples/jsm/lines/LineSegments2.js";
import { LineSegmentsGeometry } from "three/examples/jsm/lines/LineSegmentsGeometry.js";
// three r160's OrbitControls with the wheel's zoom step read as notches
// (src/vendor/OrbitControls.js, its header; src/wheel.ts)
import { OrbitControls } from "./vendor/OrbitControls";
import type { BodyInfo, CableInfo, NodeInfo, RunSummary, SpringInfo } from "./api";
import type { Frame } from "./decode";
import type { MeshData } from "./decode";
import { TensionScale, cableLook, type CableLook, type RGB } from "./tension";
import { LIGHTING, MARK_EMISSIVE, MARK_SLEEVE_OPACITY, PALETTES, bodyColour, bodyMarks, cableColour, cordMarks, couplingColour, jointMarkColours, springColour, stopColour as stopColourOf, type CableColouring, type ColourUse, type LineDrawn, type LineMark, type Palette } from "./theme";
import type { ViewerColours } from "./partchoices";
import { EASE_MS, poseAt, type Ease, type Pose } from "./motion";
import {
  CHORD_FRACTION,
  SEG_STORED,
  bandAcross,
  cordSection,
  describePlace,
  layRopes,
  ropeLength,
  straightRope,
  type BodyPose,
  type LayInput,
  type Place,
  type Rope,
} from "./rope";
import { CAP_VERTICES, RADIAL, TubeBuffer, ringRadius } from "./tube";
import { alongRayToDepth, cordRadius, dolly, HAIRLINE_PX, hairlineShown, farPlane, homeDistance, markerScale, MIN_MARKER_PX, orbitAbout, orthoHalfHeight, pan, pixelAt, pixelSize, standardOffset, viewOffset, zoomBounds, type Rect } from "./camera";
import { boxEdges, markedPoint, markedSegments, type EventMark } from "./eventmark";
import type { MarkParts } from "./eventframe";
import { gridPlan } from "./grid";
import { mouseButtons, type CameraAction, type CameraMove, type MouseScheme } from "./keys";
import { chooseSegment, pickWinner, wireHit } from "./pick";
import { coilSize, drawnForm, endAt, formLooks, formSize, helixRadius, nearestOnSegment, springEnds, springTube, type CoilSize, type FormSize, type SpringTube } from "./spring";
import { decodeDisplay, springLooks } from "./api";
import { jointMarkShown, runnerShown, springMarkColour } from "./components";
import { cordSnapPoints } from "./ruler";
import { beltAt, beltCrossed, couplingShape, crossedAxes, drawnKind, meshPoint, pitchRadii, placed, sideAt, type CouplingInfo, type CouplingSide, type KindDrawn, type PitchRadius } from "./coupling";
import { pinAt, pinSizeOf, pointBAt, slotLine, slotLines, type PinInfo } from "./pin";
import { screwHelix, screwRadius, screwSpoke, screwTurns, type ScrewInfo } from "./screw";
import { jointMark, jointMarkRadius, jointOf, layMark, markInFrames, type JointInfo, type MarkInFrames } from "./coords";
import { jointCoilSize, jointFormSize, jointSpringSegments, type JointSpringInfo } from "./jointspring";
import { LAW_POINT_MIN_PX, LAW_POINT_SCENE_FRACTION, forceShare as lawForceShare, isOpen as lawIsOpen, lawAt, lawMarkSize, profileLines, type LawInfo } from "./law";
import { forceEnds, forceGlyph, lineFrame, type ForceInfo } from "./forcelaw";
import { stopDot, stopDrawn, stopShare, type StopInfo } from "./stop";
import { loadArrow, loadScale, type Arrow, type LoadInfo } from "./loads";
import { CONTACT_MARK_SCENE_FRACTION, CONTACT_MIN_PX, forceShare, guideOutline, markColour, markRadius, type ContactInfo } from "./contact";
import { COLLAR_RADII, COLLAR_WIDTH_RADII, collarMesh, nearestVertices, segmentChords, sleeveFrames, type RunnerInfo } from "./runner";
import { FIBRES, MARK_CAGE_RADII, NO_FOLDS, fibre, fibreColour, markCage, twistMarkOn, foldPlan, pitchOf, sleeveAt, sleeveColour, sleeveMesh, type FoldPlan, type SleeveColour, type SleeveFrame, type TwistInfo } from "./twist";
import { axialOf, extendDrum, generators, toBody, type Glyph, type GlyphPlan, type V3 } from "./glyphs";
import { noMask, shown, type SymbolMask } from "./symbols";
import {
  defaultSettings,
  sectionBodyOf,
  sectionPlane,
  sectionRange,
  visibleCentre,
  type Extent,
  type Plane,
  type PoseSet,
  type SectionBody,
  type SectionSettings,
} from "./section";

// Serenity's choices (see the header).  The colours - its black
// background, grid and edges, and the cords' - are the dark theme's
// (theme.ts, PALETTES); the light theme has its own (rung N.7).
const FIT_UNITS = 100;
const CAMERA_FOV = 75;
// Serenity's home view direction; the distance is fitted (home()) so the
// model fills the view whatever its proportions - a part 10x longer than
// it is wide, fitted into 100 units along its length, is otherwise a thin
// stick in the middle of the screen.
const CAMERA_HOME = new THREE.Vector3(100, 100, 200);
// The fraction of the view's height the model's bounding sphere fills at home.
const HOME_FILL = 0.8;
const EDGE_ANGLE_DEG = 30;
// The grid (rung M.2, grid.ts): squares of a round length in the
// settings' unit, about a tenth of the model, spanning about twice it.
// Until M.2 it was 200 display units in 20, a tenth of the model.

// A cord is ~0.3 mm across in a scene ~0.3-1 m long.  It is drawn as a tube
// at its TRUE diameter (times the width control, 1x by default), so close up
// it looks like the cord it is beside the parts (the owner, 2026-11-08: the
// old floor of 0.3 % of the scene drew a 0.36 mm string ~2 mm thick, which
// read as unphysical).  Zoomed out the tube goes sub-pixel, so where a
// segment's tube is under HAIRLINE_BELOW_PX on screen, at its own depth, a
// screen-space hairline HAIRLINE_PX wide in the same colour runs along it
// instead (rung F.7, camera.ts hairlineShown, updateHairlines below): the
// cord never disappears, and the hairline, a width in pixels, claims no
// size.  Above the threshold the tube alone is drawn.
// A cable is drawn at one colour and one diameter along its whole length
// (rung B.2 of 1.5.0; tension.ts, `cableLook`): until then a slack
// segment was drawn at 0.6 of the radius and each segment in its own
// tension's colour, so a cord over several wraps read as several cords.
// A body with no mesh: a marker sphere this fraction of the scene's size,
// when no glyph plan (glyphs.ts) sized it to its mechanism.
const MARKER_RADIUS_FRACTION = 0.01;
// Geometry drawn from the scene rather than a part (a wrap or drum on a
// body with no mesh; glyphs.ts): see-through, with a dashed outline, so it
// never reads as a part the scene does not have.  The fill's opacity, the
// outline's mix toward white, and the segments round a circle.
const GLYPH_FILL_OPACITY = 0.28;
const GLYPH_LINE_LIGHTEN = 0.45;
const GLYPH_SEGMENTS = 48;
// The outline's generators: glyphs.ts `generators` (a toothed wrap's
// solid, rung AB.7).
// Dashes: this many a circumference.
const GLYPH_DASHES = 36;
// The camera's near plane and its least far plane (display units: the
// model is fitted into FIT_UNITS, so these never depend on the scene).
// The far plane is pushed out past the zoom's outer bound when that is
// further (camera.ts, farPlane); for a model fitted into 100 units the
// bound is a few thousand, so it stays at 10,000, as it always was.
const NEAR = 0.1;
const FAR = 10000;
// The event's sleeve over its cord is sized in pixels where the cord is
// thin (MARK_SLEEVE_PX at the orbit target); the cords and the sleeve are
// laid again when a pixel's size there has changed by more than this
// fraction since they were last laid (a zoom), not on every small move.
// Since rung F.7 a cord's tube no longer depends on it (camera.ts,
// cordRadius: the true radius at any distance).
const PIXEL_RELAY = 0.15;
/** Hovering a cable: the nearest segment within this many pixels (exported
 *  since rung AH.6 for pick.test's wireframe cases). */
export const HOVER_PIXELS = 8;
// A body marked (rung N.6, F-3): its material's emissive colour while the
// pointer is on it or on its row in the list, and while it is the body
// chosen for the read-out (theme.ts, MARK_EMISSIVE).  Emissive is a
// uniform, read at each draw: no shader is rebuilt to mark or unmark
// (P-3's lesson).  The colour of a body stays its kind's (the ruling on
// U-9); the mark only lightens it, a selected body toward blue so the two
// are told apart, and its edges take the theme's marked colour so the
// lighter surface does not swallow them (round 5 of the closing
// walk-through: the relay's frame, hovered on black, lost its sheaves).
const HOVER_EMISSIVE = new THREE.Color(MARK_EMISSIVE.hovered).getHex();
const SELECTED_EMISSIVE = new THREE.Color(MARK_EMISSIVE.selected).getHex();
// Rung M.2's marks, drawn over everything (no depth test, after the
// scene), so a mark inside or behind a part is still seen: the box round
// the body chosen and the event's body (a twentieth of the box's size out
// from it, so its lines do not lie on the part's edges), a sleeve over an
// event's segment of cord (this many times the cord's drawn radius, at
// least MARK_SLEEVE_PX pixels across), a dot at an event's point and at
// each of the ruler's points (MARK_DOT_PX pixels in radius at any zoom).
// A sleeve is drawn at theme.ts's MARK_SLEEVE_OPACITY, where its colour is
// measured on its blend (rung F.9), and opaque where it fell back to the
// first fallback candidate that shows (cordMarks says which).
const MARK_BOX_MARGIN = 0.05;
const MARK_SLEEVE_RADII = 2.5;
const MARK_SLEEVE_PX = 8;
const MARK_DOT_PX = 5;
/** A coupling's pitch circles and lines on screen (rung U.7, 1.12.0): a
 *  screen-space line this many pixels wide at any zoom, the hairline's
 *  material (camera.ts HAIRLINE_PX) a little heavier, so a gear's circle
 *  reads over a cord's hairline beside it. */
export const COUPLING_PX = 2;
/** A coupling's lines are drawn over the bodies, so a pick takes them in
 *  front of anything: the depth a coupling under the pointer is given
 *  against a cord or a body (pick.ts cordOrSpring, pickWinner). */
export const COUPLING_PICK_DEPTH = -Infinity;
/** The selected coupling's mark: its lines again in the selection's
 *  colour this many times as wide, over everything, the line still read
 *  through it (the cords' see-through sleeve, MARK_SLEEVE_OPACITY). */
export const COUPLING_MARK_WIDTHS = 3;
/** A pin's drawn pin (rung W.7, 1.13.0; pin.ts) is never less than this
 *  many pixels in radius on screen (the markers' rule, camera.ts
 *  markerScale: it grows, never shrinks, as the view zooms out), so a pin
 *  of a large scene's mechanism still reads as one. */
export const PIN_MIN_PX = 4;
/** The selected pin's mark: a see-through pin this many times the drawn
 *  pin's radius about it, over everything, in the selection's colour
 *  measured on the pin's (theme.ts cordMarks), as a selected spring's
 *  sleeve is; a slot's line drawn again COUPLING_MARK_WIDTHS as wide. */
export const PIN_MARK_RADII = 1.8;
/** The selected contact's mark: a see-through disc this many times its
 *  mark's radius about it, over everything, in the selection's colour
 *  measured on its mark's (rung Y.8, the pin's PIN_MARK_RADII rule). */
export const CONTACT_MARK_RADII = 1.8;
/** A patch's outline (contact.ts guideOutline) draws an extent the server
 *  gives unbounded this share of the scene's size long (rung Y.8): long
 *  enough to read as a surface, short enough not to frame the view. */
export const CONTACT_REACH_SCENE_FRACTION = 0.05;
const RULER_DOT_PX = 4;
const MARK_ORDER = 10;
/** The twisted tubes' wall and fibres (rung J.7): drawn after the cords
 *  (0) and before the marks, whatever order they were laid in.  Without
 *  it three.js breaks the tie by the objects' ids, so a cord hidden and
 *  shown again (its hairline laid after the tube) drew 63 pixels of the
 *  hairline and the fibres the other way round (rung J.7's no-shift test,
 *  1400 x 860). */
const TWIST_ORDER = 1;
/** The pinned frame's ghost (rung M.3): this see-through, drawn after the
 *  bodies and before the marks, so the frame shown reads through it. */
const GHOST_OPACITY = 0.3;
const GHOST_ORDER = 5;
/** A stop's blocks' edges (rung AH.6): drawn after the ghost and before
 *  every other part's lines (the couplings', the joint springs', the force
 *  laws', MARK_ORDER - 1), whatever order they were laid in.  The stops
 *  are laid again every frame and a row's box lays them again, so with the
 *  others' order three.js broke the tie by the materials' ids: on the
 *  showing fixture's latch (AH.6's no-shift item 23, 1400 x 860) its stop
 *  hidden and shown again drew its block over the hook's joint spring's
 *  coil, 38 pixels, where it was drawn under it before (TWIST_ORDER's
 *  fault, J.7). */
const STOP_ORDER = MARK_ORDER - 2;
/** A load's arrow (rung AN.11): after the stops' blocks and before every
 *  other part's lines, an order of its own.  With the stops' order the tie
 *  went by the objects' ids, so a stop hidden and shown again by its row
 *  (its lines laid after the arrow) drew its block over the magnet latch's
 *  load arrow where the arrow was drawn over it before (item 20 of the
 *  no-shift test, 1400 x 860, "let go": the picture changed, the arrows and
 *  blocks the same; STOP_ORDER's fault, J.7's). */
const LOAD_ORDER = STOP_ORDER + 0.5;
/** The points along a load's shaft its popup is anchored to (attempt 4 of
 *  AN.11): as many as a stop's blocks give in their tens, so the anchor's
 *  box of the part in sight is as fine. */
const LOAD_ANCHOR_POINTS = 16;
// The section's range and centre (section.ts) are measured over the points
// of what is drawn for each body; a mesh of more vertices than this is
// sampled evenly down to it (the extent is then short of the true one by
// at most the gap between samples, well inside the range's inset).
const EXTENT_POINTS = 4000;

export interface BodyView {
  info: BodyInfo;
  object: THREE.Object3D; // positioned in `world`
  mesh: THREE.Mesh | null;
  edges: THREE.LineSegments | null;
  material: THREE.MeshPhongMaterial;
  visible: boolean;
  opacity: number;
  faces: number;
  /** What glyphs.ts drew for the body (scene geometry, markers, knots). */
  glyphs: { glyph: Glyph; object: THREE.Object3D }[];
  /** The see-through materials of those glyphs (the body's own material
   *  draws its markers and knots): clipped and faded with the body. */
  glyphMaterials: THREE.Material[];
}

/** A glyph as drawn (glyphsDrawn, for the tests). */
export interface DrawnGlyph {
  body: number;
  role: string;
  cable: number | null;
  node: number | null;
  world: [number, number, number];
  radius: number;
  length: number;
  span: [number, number] | null;
  visible: boolean;
  /** Its generators drawn solid (a drum's anchor; a toothed wrap's
   *  teeth, rung AB.7). */
  solid: number;
  /** A sheave's or drum's fill colour as drawn (rung AH.5: the scene's
   *  `color`, else its body's), "#rrggbb"; null for any other glyph. */
  colour: string | null;
}

/** A spring under the pointer (rung E.3, pickSpring): its index in the
 *  springs' list, its length as drawn (m), its depth and coil radius
 *  (display units) and the pointer's distance and that radius on screen
 *  (px), and the bodies its ends are fixed to (pick.ts). */
export interface SpringHit {
  spring: number;
  length: number;
  depth: number;
  radius: number;
  offPx: number;
  radiusPx: number;
  ends: number[];
}

/** A twisted segment's tube under the pointer (rung J.6, pickTwist): its
 *  index in the twists' list, its depth and drawn radius (display units)
 *  and the pointer's distance and that radius on screen (px), and its two
 *  nodes' bodies (pick.ts), as a spring's (SpringHit). */
export interface TwistHit {
  twist: number;
  depth: number;
  radius: number;
  offPx: number;
  radiusPx: number;
  ends: number[];
}

export interface HoverHit {
  cable: number;
  /** The drawn segment's index in its cord's rope. */
  segment: number;
  /** Its place on the route, and that in words (rope.ts). */
  place: Place;
  where: string;
  /** The tension there (N): the segment's, or across a wrap or fillet the
   *  value where the pointer is; null where the model keeps none (a scene
   *  alone; the cord stored on a drum). */
  tension: number | null;
  /** The cord stored on a drum. */
  stored: boolean;
  /** The nearest point's depth along the camera's view direction, and
   *  the cord's drawn radius there, in display units (pick.ts
   *  pickWinner: since rung L.1, any body whose surface under the pointer
   *  is in front of it by more than that takes the pointer instead; until
   *  then only the body the cord ends on did, round 4's item 1). */
  depth: number;
  radius: number;
  /** The bodies (summary indices) the cord's ends on this segment are
   *  fixed to: a span's "end" nodes; none for a wrap, via or drum, or a
   *  cord drawn through its points.  Reported, no longer read by the pick
   *  (rung L.1: the buried end is one case of pickWinner's depth rule). */
  ends: number[];
  /** A turn wound on a drum: the drum's body (pick.ts, rung M.2), else
   *  null; the pointer's distance from the segment's centre line and the
   *  cord's drawn radius there, in screen pixels. */
  drum: number | null;
  offPx: number;
  radiusPx: number;
  /** How many drawn segments the pointer is on as drawn (rung M.3): more
   *  than one where tubes overlap on screen, and then this is the one in
   *  front (pick.ts, chooseSegment). */
  under: number;
}

// Rung B.3: how long the pivot's ring stays after the last turn (or after
// it is fixed), and the least turn (rad) a frame that shows it.
const PIVOT_LINGER_MS = 700;
const PIVOT_SHOW_RAD = 1e-5;


/** A sleeve's or dot's material in a measured mark's colour and opacity
 *  (rung F.9: a fallback candidate is opaque). */
function paintMark(m: THREE.MeshBasicMaterial, mark: LineMark): void {
  m.color.set(mark.colour);
  m.opacity = mark.opacity;
}

export class Viewer {
  readonly renderer: THREE.WebGLRenderer;
  readonly scene = new THREE.Scene();
  readonly camera: THREE.PerspectiveCamera;
  readonly controls: OrbitControls;
  private readonly root = new THREE.Group();
  readonly world = new THREE.Group();
  private grid: THREE.GridHelper | null = null;
  // the grid's plan (grid.ts) for the model as fitted, in the length unit
  // the settings show (`gridUnit`, metres a unit)
  private gridUnit = 1e-3;
  private gridCellM = 0;
  private gridHalf = FIT_UNITS;
  bodies: BodyView[] = [];
  private cableInfo: CableInfo[] = [];
  cableVisible: boolean[] = [];
  // every cord's tube, one mesh (tube.ts), at its true size (rung F.7)
  private cables: THREE.Mesh | null = null;
  // each drawn segment's colour, two vertices a segment (the 1-pixel line's
  // until rung F.7; kept for the hairline and the tests' digests)
  private segColour = new Float32Array(0);
  // rung F.7: the hairline (camera.ts, HAIRLINE_PX, a screen-space line in
  // the cord's or the spring's colour) along every segment whose tube is
  // under HAIRLINE_BELOW_PX on screen at the segment's own depth; one mesh
  // for the cords and the springs, laid again when either is or the view
  // moves (`updateHairlines`)
  private hair: LineSegments2 | null = null;
  private hairCap = 0;
  private hairDirty = true;
  private hairView = new Float64Array(19);
  private hairCount = 0;
  private hairMask: Uint8Array | null = null;
  private hairCords = 0;
  private hairSprings = 0;
  // the springs' centre lines as last laid, for their hairline: two points
  // a segment, its colour, and the wire's drawn radius (m)
  private springSegEnds = new Float32Array(0);
  private springSegColour = new Float32Array(0);
  private springSegR = new Float32Array(0);
  private springSegCount = 0;
  // each spring's first segment in those arrays and how many it has, and
  // its vertices in the coils' tube (null: no tube)
  private springSegSpan: [number, number][] = [];
  private springSpan: ([number, number] | null)[] = [];
  private readonly tubes = new TubeBuffer();
  // the ropes as last laid (rope.ts), one a cord (null: hidden), and per
  // drawn segment its cord and its index in the rope, its ends (world),
  // for hover (rebuilt each frame: a route's point count changes)
  private ropes: (Rope | null)[] = [];
  private segCable = new Int32Array(0);
  private segIndex = new Int32Array(0);
  private segEnds = new Float32Array(0);
  private segCount = 0;
  // each cord's drawn radius (m) as last laid, for the pick's depth test
  // (pick.ts)
  private cordR0: number[] = [];
  /** Each cable's colour as drawn at the frame shown ("#rrggbb"; one a
   *  cable a frame, tension.ts cableLook), the colour its marks are
   *  measured on (rung F.9, theme.ts cordMarks). */
  private cordDrawnColour: (string | undefined)[] = [];
  /** Each cable's look as last laid (tension.ts, `cableLook`; rung B.2). */
  private cordLook: (CableLook | null)[] = [];
  /** Each cable's vertices in the tube's arrays as last laid, or null
   *  when it drew no tube (tube.ts, `spans`). */
  private cordSpan: ([number, number] | null)[] = [];
  /** Each cord's band as last laid (rung AH.6; null: round). */
  private cordBand: ({ half: number; across: V3 | null } | null)[] = [];
  // each cord's nodes (/api/nodes with bends), in the summary's cord
  // order, to lay it as the model has it; null: drawn through its points
  private ropeNodes: (NodeInfo[] | null)[] = [];
  private scale = new TensionScale(0);
  // rung E.3 (1.6.0): the scene's springs (/api/nodes?springs=1), each
  // one's coil as drawn (rung F.7: the scene's sizes, or the viewer's
  // rule, spring.ts coilSize), its ends in the world as last laid (null:
  // not drawn), and every coil's tube in one mesh, laid with the cords
  private springInfo: SpringInfo[] = [];
  private springCoil: CoilSize[] = [];
  // each spring's drawn form and its sizes (rung AN.9, spring.ts formSize),
  // fixed with its coil's
  private springForm: FormSize[] = [];
  private springAt: ([V3, V3] | null)[] = [];
  private springVerts: number[] = [];
  private springMesh: THREE.Mesh | null = null;
  // rung F.5 (1.7.0): each spring shown or hidden from its row in the
  // column (false: hidden), and the one marked as hovered (its row or its
  // coil under the pointer; null: none)
  springVisible: boolean[] = [];
  private springMarked: number | null = null;
  private readonly springTubes = new TubeBuffer();
  // rung J.6 (1.9.0): the scene's twisted segments (/api/nodes?twists=1,
  // twist.ts), each drawn as its fabric's tube at the frame: where it lies
  // (null: not drawn), its folds, its colour; the tubes one mesh, their
  // fibres one set of lines
  private twistInfo: TwistInfo[] = [];
  private twistAt: (SleeveFrame | null)[] = [];
  private twistFolds: FoldPlan[] = [];
  private twistColour: (SleeveColour | null)[] = [];
  private twistVerts: number[] = [];
  private twistMesh: THREE.Mesh | null = null;
  private twistLines: THREE.LineSegments | null = null;
  // the fibres drawn (for the tests: twist.spec.ts draws the tube with and
  // without them and measures the pixels they change against the wall)
  private twistFibresOn = true;
  // rung K.8 (1.10.0): the scene's runners (runner.ts, in `/api/nodes`'
  // order, which is the run's series': the server refuses a file whose
  // `meta.runners` is not the scene's), each laid at its place along its
  // guide at the frame (null: not drawn) with the tube's axis and radius
  // there, and drawn as a collar round its sleeve; the collars one mesh
  // rung U.7 (1.12.0): the scene's couplings (/api/nodes?couplings=1,
  // coupling.ts), each one's drawn radii and its sides in their bodies'
  // frames laid once (setCouplings; again when the scene's size is known,
  // fit), its world polylines at the frame shown (null: hidden or not
  // drawn), all drawn as one screen-space line (couplingLines); the one
  // hovered and the one selected, and the selected one's mark
  private couplingInfo: CouplingInfo[] = [];
  private couplingRadii: { a: PitchRadius | null; b: PitchRadius | null }[] = [];
  private couplingSides: CouplingSide[][] = [];
  /** What the scene's `draw` and the View's symbols switches leave drawn
   *  of each kind (rung AN.8, symbols.ts), beside each row's own box:
   *  nothing narrowed until main.ts says (setSymbols). */
  private sym: SymbolMask = noMask();
  /** Each coupling's hinges' axes crossing at the lay (coupling.ts
   *  crossedAxes: its teeth not drawn, rung AH.5). */
  private couplingCrossed: boolean[] = [];
  /** Each coupling's drawn kind and whose (coupling.ts drawnKind, rung
   *  AN.10), and the coupling with its pitch points where the scene places
   *  its gears (coupling.ts placed): what its sides, its belt's spans and
   *  its mesh point are laid from. */
  private couplingKinds: KindDrawn[] = [];
  private couplingPlaced: CouplingInfo[] = [];
  private couplingAt: (V3[][] | null)[] = [];
  couplingVisible: boolean[] = [];
  private couplingMarked: number | null = null;
  private couplingChosen: number | null = null;
  private couplingLines: LineSegments2 | null = null;
  private couplingMarkLines: LineSegments2 | null = null;
  // rung W.7 (1.13.0): the scene's pins and slots (/api/nodes?pins=1,
  // pin.ts pinsOf: the pins then the slots), each drawn as a pin (a
  // cylinder mesh of its own, laid from its body_a's pose each frame) and
  // a slot's line besides (its body_b's frame, laid once; all the slots'
  // lines one screen-space line, the couplings' material); at the frame
  // shown each one's pin and line in the world (null: hidden or not
  // drawn); the one hovered, the one selected and its mark
  private pinInfo: PinInfo[] = [];
  private pinSlot: ([V3, V3] | null)[] = [];
  /** Each slot's two walls in body_b's frame where the scene gives its
   *  diameter (rung AH.5, pin.ts slotLines), else null: its line drawn. */
  private pinWalls: ([V3, V3][] | null)[] = [];
  private pinNow: ({ centre: V3; axis: V3; line: [V3, V3] | null; walls: [V3, V3][] | null } | null)[] = [];
  pinVisible: boolean[] = [];
  private pinMarked: number | null = null;
  private pinChosen: number | null = null;
  private pinMeshes: THREE.Mesh[] = [];
  private pinMarkMesh: THREE.Mesh | null = null;
  private pinLines: LineSegments2 | null = null;
  private pinMarkLines: LineSegments2 | null = null;
  // rung X.7 (1.14.0): the scene's screws (/api/nodes?screws=1, screw.ts),
  // each its pitch line and spoke in its body's frame (laid once), at the
  // frame shown in the world (null: its body hidden or not drawn), all of
  // them one screen-space line (the couplings' material) and the selected
  // body's screw drawn again wider; and the joint springs
  // (/api/nodes?joint_springs=1, jointspring.ts), each a coil about its
  // joint's axis in its body's frame, coloured by its moment
  // rung AC.9 (1.19.0): each body of more than one coordinate's joint
  // (the summary's `joint`, coords.ts jointOf), drawn at its point as
  // screen-space lines (the couplings' material, as a screw's): its two
  // halves in its parent's frame and its own (laid once at the scene's
  // size), at the frame shown in the world (null: its body hidden, or a
  // free body's: no mark), the selected body's drawn again wider
  private jointInfo: { body: number; parent: number; joint: JointInfo }[] = [];
  private jointShape: (MarkInFrames | null)[] = [];
  private jointNow: ([V3, V3][] | null)[] = [];
  private jointLines: LineSegments2 | null = null;
  private jointMarkLines: LineSegments2 | null = null;
  private screwInfo: ScrewInfo[] = [];
  private screwShape: { helix: Float32Array; spoke: [V3, V3] }[] = [];
  private screwNow: ({ helix: V3[]; spoke: [V3, V3] } | null)[] = [];
  private screwLines: LineSegments2 | null = null;
  private screwMarkLines: LineSegments2 | null = null;
  // rung Y.8 (1.15.0): the scene's contacts (/api/nodes?contacts=1,
  // contact.ts), each a mark at its contact point (the run's, a world
  // point) while it is closed, its size and colour its normal force (a
  // unit sphere in a group scaled to its radius, the sphere held to its
  // least size on screen); its two patches' outlines in their bodies'
  // frames (laid once), placed by the bodies' poses while it is hovered or
  // selected; at the frame shown each one's mark (null: open, hidden or
  // not known)
  private ctInfo: ContactInfo[] = [];
  private ctShape: { a: V3[][]; b: V3[][] }[] = [];
  private ctNow: ({ point: V3; radius: number; colour: string; normal: number } | null)[] = [];
  private ctVisible: boolean[] = [];
  private ctMarked: number | null = null;
  private ctChosen: number | null = null;
  private ctMarks: { group: THREE.Group; mesh: THREE.Mesh }[] = [];
  private ctMarkMesh: { group: THREE.Group; mesh: THREE.Mesh } | null = null;
  private ctLines: LineSegments2 | null = null;
  private ctPeaks: (() => readonly number[]) | null = null;
  private ctSeriesNames: readonly string[] | null = null;
  // rung Z.7 (1.16.0): the scene's laws (/api/nodes?laws=1, law.ts), each
  // its profile, a line fixed to body_a (the server's polyline and its
  // periodic copies in body_a's frame, laid once), placed by body_a's pose
  // each frame, coloured on the ramp by its force; and the follower's
  // point on body_b, a ball placed by body_b's pose, in the profile's
  // colour while closed and the ramp's slack colour while open.  At the
  // frame shown, each one's lines and point in the world (null: hidden or
  // not placed)
  private lwInfo: LawInfo[] = [];
  private lwSlideA: boolean[] = [];
  private lwShape: V3[][][] = [];
  // rung AN.8: `pointShown`, the follower's point's symbol (its ball, and its pick)
  private lwNow: ({ lines: V3[][]; point: V3; pointShown: boolean; colour: string; open: boolean; force: number | null; gap: number | null } | null)[] = [];
  private lwVisible: boolean[] = [];
  private lwMarked: number | null = null;
  private lwChosen: number | null = null;
  private lwLines: LineSegments2 | null = null;
  private lwMarkLines: LineSegments2 | null = null;
  private lwBalls: { group: THREE.Group; mesh: THREE.Mesh }[] = [];
  private lwPeaks: (() => readonly number[]) | null = null;
  private lwSeriesNames: readonly string[] | null = null;
  // rung AD.7 (1.20.0): the scene's force laws (/api/nodes?forces=1,
  // forcelaw.ts), each its glyph between its two points placed by their
  // bodies' poses each frame (a magnet's faces, a damper's dashpot, a
  // bumper's pad), in its kind's colour; each one's length at the scene's
  // lay (a damper's cylinder); at the frame shown, each one's glyph in the
  // world and the reading it was drawn for (null: hidden or not placed)
  private fInfo: ForceInfo[] = [];
  private fColours: string[] = [];
  private fLay: number[] = [];
  private fNow: ({ lines: V3[][]; ends: [V3, V3]; dot: V3; colour: string; force: number | null; length: number | null } | null)[] = [];
  private fVisible: boolean[] = [];
  private fMarked: number | null = null;
  private fChosen: number | null = null;
  private fLines: LineSegments2 | null = null;
  private fMarkLines: LineSegments2 | null = null;
  private fSeriesNames: readonly string[] | null = null;
  // rung AH.1 (1.23.0): the scene's stops (/api/nodes?stops=1, stop.ts),
  // each face's block behind it placed by its body's pose each frame,
  // coloured by its force (the joints series' `stop_force`, by name); at
  // the frame shown, each one's blocks in the world, their faces' centres,
  // its colour and force (null: hidden or not placed)
  private stInfo: StopInfo[] = [];
  private stNow: ({ lines: V3[][]; blocks: V3[][][]; centres: V3[]; colour: string; force: number | null } | null)[] = [];
  private stVisible: boolean[] = [];
  private stMarked: number | null = null;
  private stChosen: number | null = null;
  private stLines: LineSegments2 | null = null;
  private stMarkLines: LineSegments2 | null = null;
  private stPeaks: (() => readonly number[]) | null = null;
  private stSeriesNames: readonly string[] | null = null;
  // rung AN.11 (2.0.0's item 4): the scene's loads (/api/nodes?loads=1, loads.ts), each an
  // arrow at its point along its force at the frame shown, scaled against the run's largest
  // load; at the frame shown, each one's arrow in the world (null: hidden or no force)
  private ldInfo: LoadInfo[] = [];
  private ldNow: (Arrow | null)[] = [];
  private ldVisible: boolean[] = [];
  private ldMarked: number | null = null;
  private ldLines: LineSegments2 | null = null;
  // the largest load over the run's span (loads.ts peakLoad, main.ts') and the one chosen,
  // its arrow drawn again wider in the selection's colour as a stop's blocks are (attempt 4)
  private ldPeak = 0;
  private ldChosen: number | null = null;
  private ldMarkLines: LineSegments2 | null = null;
  private jsInfo: JointSpringInfo[] = [];
  // rung AN.9: each joint spring's drawing as line segments in its body's frame (two points
  // each, jointspring.ts jointSpringSegments), its form's sizes beside it; `coil` placed at the
  // frame shown, its points two a segment
  private jsShape: Float32Array[] = [];
  private jsForm: FormSize[] = [];
  private jsNow: ({ coil: V3[]; centre: V3; colour: string } | null)[] = [];
  private jsVisible: boolean[] = [];
  private jsMarked: number | null = null;
  private jsChosen: number | null = null;
  private jsPeaks: (() => readonly number[]) | null = null;
  private jsLines: LineSegments2 | null = null;
  private jsMarkLines: LineSegments2 | null = null;
  private runnerInfo: RunnerInfo[] = [];
  private runnerAt: ({ place: V3; centre: V3; u: V3; e1: V3; e2: V3; radius: number; colour: string } | null)[] = [];
  private runnerMesh: THREE.Mesh | null = null;
  // rung N.7: the theme's colours (theme.ts), whether the grid is drawn,
  // the world's direction drawn up the screen (null: against gravity),
  // whether motion is reduced, and the camera's ease to a view under way
  private palette: Palette = PALETTES.dark;
  private showGrid = true;
  private upAxis: [number, number, number] | null = null;
  private gravityUp = new THREE.Vector3(0, 0, 1);
  private peak = 0;
  reducedMotion = false;
  private ease: Ease | null = null;
  private size = 1; // the scene's largest extent, metres
  private radius = 0; // the model's bounding sphere, display units
  private touched = false; // the camera was moved by hand since home()
  private up = new THREE.Vector3(0, 0, 1);
  private centre = new THREE.Vector3();
  private fitBox = new THREE.Box3();
  readonly clipPlane = new THREE.Plane(new THREE.Vector3(1, 0, 0), 0);
  // The section (section.ts): what the user chose, the bodies as the tool
  // sees them, the stroke's poses it ranges over (refit's samples), each
  // body's points in its own frame (cached until what is drawn changes),
  // and the centre of what is visible (cached until that changes).
  section: SectionSettings = defaultSettings([], [0, 0, 1]);
  sectionBodies: SectionBody[] = [];
  private samples: PoseSet[] = [];
  private extentPoints: (Float32Array | null)[] | null = null;
  private centreCache: [number, number, number] | null = null;
  // the range for the settings it was measured with (all but the offset,
  // the flip and the cords): a slider dragged asks for it every step
  private rangeCache: { key: string; range: [number, number] | null } | null = null;
  // the plane as last applied (world, metres), for the panel and the tests
  plane: Plane | null = null;
  // tests only: a plane to cut with instead of the settings' (the old cut,
  // to compare the default against)
  private override: Plane | null = null;
  thickness = 1;
  showEdges = true;
  current: Frame | null = null;
  private routeOnly = false;
  /** How the cables are coloured (rung F.9, the View's "colour cables
   *  by"): their tension, or the scene's colours; a scene alone draws the
   *  scene's whatever this says (theme.ts cableColour). */
  private cableBy: CableColouring = "tension";
  /** The colours chosen for the session in Components (rung AH.7,
   *  partchoices.ts), each row's by index, over every other rule of its
   *  kind; null (the default, and after `clear`) where none is chosen, and
   *  then every colour is drawn as before the rung. */
  private colourOv: ViewerColours | null = null;
  private needsRender = true;
  // U-2: the part of the window no panel covers (main.ts measures it), and
  // whether the camera's picture is centred there (home() and the views
  // the app frames) or on the whole canvas (focus, lookFrom: the tests'
  // close-ups, aimed at the canvas's centre).  Rung M.1 (item 1: nothing
  // but the user's view controls moves the view): `free` is the latest
  // measure, `fitFree` the one the camera was last framed into - taken
  // only when a fit is asked for (Reset view, a standard view, a run's
  // first framing), and kept while the panels open and close.
  private free: Rect | null = null;
  private fitFree: Rect | null = null;
  private offsetOn = true;
  // U-8: how close and how far the camera may be (display units)
  private zoomMin = 0;
  private zoomMax = Infinity;
  // U-3: the size of a pixel at the orbit target (metres) the cords were
  // last laid with
  private pixelM = 0;
  /** Told after the camera moved (main.ts: the hover's tooltip is
   *  picked again where the pointer is, B-5). */
  onCameraChange: () => void = () => {};
  // the glyph plan (glyphs.ts) and the cords' diameters, for a drum widened
  // to the take-offs a run's frames show
  private plan: GlyphPlan | null = null;
  private diameters: number[] = [];
  // the home view's direction (display units, from the target): Serenity's,
  // or a standard view's (F-4) - what the view is fitted again along when
  // the panels or the model's extent change and the camera was not moved
  private homeDir = CAMERA_HOME.clone();
  // the bodies marked (F-3): under the pointer (or its list row), chosen
  private hovered: number | null = null;
  private selected: number | null = null;
  private readonly ray = new THREE.Raycaster();
  // rung M.2: the orthographic camera, laid over the perspective one at
  // each draw (camera.ts, orthoHalfHeight) while `orthographic` is on
  private readonly ortho = new THREE.OrthographicCamera(-1, 1, 1, -1, NEAR, FAR);
  private orthographic = false;
  // drawn at a size on screen (camera.ts, markerScale): the markers, never
  // under MIN_MARKER_PX in radius; the marks' dots, always their size
  private readonly sized = new Set<THREE.Mesh>();
  // the marks (rung M.2): the box round the body chosen, the event's (its
  // body's box, its sleeve and its dot), the ruler's dots and lines and
  // the point a click would pick
  private selectBox: THREE.LineSegments | null = null;
  private eventMark: EventMark | null = null;
  private eventBox: THREE.LineSegments | null = null;
  // rung B.3: the point the view turns about.  "centre": the model's
  // centre (the display origin, where Reset view looks), wherever the
  // target has gone, and where a loaded run starts (the ruling on attempt
  // 2: a loaded run's pivot is the state Reset view gives, so a pan then
  // an orbit turns about the centre, not the panned target); else a point
  // of the world (scene metres, so a new Up or a refit keeps it on the
  // same place of the model).  Shown by a ring over the view while the
  // view turns (`pivotUntil`, performance.now()).
  private pivot: "centre" | [number, number, number] = "centre";
  private readonly pivotMark: HTMLElement;
  private pivotUntil = 0;
  private scheme: MouseScheme = "involve";
  private eventDrawn: THREE.Object3D[] = [];
  // rung F.8: the cable or spring selected (selection.ts) and its sleeve
  private chosenLine: { kind: "cable" | "spring"; index: number } | null = null;
  private chosenDrawn: THREE.Mesh | null = null;
  // rung J.7: the twisted tubes' marks, the event's and the selection's,
  // a sleeve over each marked tube's wall (layTwistMarks)
  private twistMarkDrawn: THREE.LineSegments[] = [];
  private rulerPoints: { world: [number, number, number]; body: number | null; local: [number, number, number] | null }[] = [];
  private rulerDrawn: THREE.Object3D[] = [];
  private rulerHoverAt: [number, number, number] | null = null;
  /** The pinned frame whose bodies are drawn as a ghost (rung M.3), its
   *  drawing, and whether that drawing is owed a rebuild (a mesh, a
   *  glyph or a body's visibility changed since). */
  private ghostFrame: Frame | null = null;
  private ghost: THREE.Group | null = null;
  private ghostMaterials: THREE.Material[] = [];
  private ghostDirty = false;

  constructor(private readonly container: HTMLElement) {
    const w = container.clientWidth || window.innerWidth;
    const h = container.clientHeight || window.innerHeight;
    this.scene.background = new THREE.Color(this.palette.background);
    this.camera = new THREE.PerspectiveCamera(CAMERA_FOV, w / h, NEAR, FAR);
    this.camera.position.copy(CAMERA_HOME);
    // preserveDrawingBuffer: the page's own screenshots (and the e2e test's)
    // read the canvas after the frame was presented.
    this.renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
    this.renderer.setPixelRatio(window.devicePixelRatio);
    this.renderer.setSize(w, h);
    this.renderer.localClippingEnabled = true;
    container.appendChild(this.renderer.domElement);

    // the lights theme.ts reads too (rung F.9: a lit surface's range,
    // litFactors, is derived from them for the marks over a scene's colour)
    this.scene.add(new THREE.AmbientLight(0xffffff, LIGHTING.ambient));
    for (const { dir: p, intensity: i } of LIGHTING.directional) {
      const d = new THREE.DirectionalLight(0xffffff, i);
      d.position.set(p[0], p[1], p[2]);
      this.scene.add(d);
    }
    this.root.add(this.world);
    this.scene.add(this.root);

    this.controls = new OrbitControls(this.camera, this.renderer.domElement);
    this.controls.enableDamping = true;
    this.controls.dampingFactor = 0.05;
    // The wheel and a pinch zoom toward the place under the pointer, not
    // the orbit's centre (the closing walk-through, item 4: pointed at a
    // drum and scrolled, the view closed in on the model's middle and the
    // drum left the screen).  OrbitControls moves the camera down the
    // pointer's ray, so what is under the pointer stays there, and puts the
    // orbit's centre ahead of the camera at its distance times the zoom
    // (camera.ts, zoomStep: rung F.2 made the vendored file take its step
    // from there, so at the inner bound the centre is carried ahead and
    // the camera keeps moving, and over a surface the camera closes on it
    // by the zoom's factor, the grab below); the view
    // offset (applyOffset) is in the projection the ray is made from, so
    // the ray is the pointer's with a panel open too.  A middle-button
    // drag also dollies, and three r160 reads its pointer as (x, x)
    // (OrbitControls handleMouseDownDolly): it would close in on a place
    // nobody pointed at, so for that drag the zoom goes to the centre, as
    // it always did.
    this.controls.zoomToCursor = true;
    container.addEventListener(
      "pointerdown",
      (ev) => {
        this.controls.zoomToCursor = !(ev.pointerType === "mouse" && ev.button === 1);
      },
      { capture: true },
    );
    container.addEventListener(
      "wheel",
      () => {
        this.controls.zoomToCursor = true;
      },
      { capture: true, passive: true },
    );
    // rung B.3: each turn OrbitControls takes (a drag, a finger, its
    // damping) goes about the pivot the user fixed (camera.ts, orbitAbout)
    this.controls.onOrbit = (dTheta, dPhi) => this.turnAboutPivot(dTheta, dPhi);
    // rung F.2: a pan or a zoom toward the pointer takes its depth from
    // what is under the pointer (camera.ts, the grab), so the point grabbed
    // stays under it
    this.controls.onGrab = (x, y) => this.grabDepth(x, y);
    this.pivotMark = document.createElement("div");
    this.pivotMark.className = "pivot-mark";
    this.pivotMark.hidden = true;
    this.pivotMark.setAttribute("aria-hidden", "true");
    container.appendChild(this.pivotMark);
    this.setMouseScheme("involve");
    this.controls.addEventListener("change", () => {
      this.needsRender = true;
      this.cameraMoved();
    });
    this.controls.addEventListener("start", () => {
      // a drag or the wheel takes the camera from wherever an ease has got to
      this.ease = null;
      this.touched = true;
    });
    new ResizeObserver(() => this.resize()).observe(container);
  }

  resize(): void {
    const w = this.container.clientWidth;
    const h = this.container.clientHeight;
    if (!w || !h) return;
    this.camera.aspect = w / h;
    this.renderer.setSize(w, h);
    this.applyOffset();
    this.needsRender = true;
  }

  /** The part of the canvas no panel covers (CSS pixels, from the
   *  canvas's top left; null: all of it), measured by main.ts whenever
   *  the panels or the window change (U-2).  Only kept: the next fit the
   *  user asks for frames the model into it.  Until M.1 the view was
   *  framed again here, so a panel opened or closed moved the model (the
   *  owner's item 1). */
  setFree(free: Rect | null): void {
    this.free = free;
  }

  /** The window changed size (a resize, not a panel: the canvas is the
   *  grid's, item 1): the view framed again into the free part as it is
   *  now if `frame` (framing.ts: the camera not moved by hand), else its
   *  picture's centre kept where the last fit put it, scaled with the
   *  canvas. */
  windowResized(frame: boolean): void {
    if (frame) this.frameView(this.homeDir);
    else {
      this.fitFree = this.free;
      this.applyOffset();
    }
    this.needsRender = true;
  }

  /** The free part the camera was framed into, or the whole canvas. */
  private freeRect(): Rect {
    const W = this.container.clientWidth || window.innerWidth;
    const H = this.container.clientHeight || window.innerHeight;
    return this.fitFree ?? { x: 0, y: 0, w: W, h: H };
  }

  /** The free part the camera was last framed into (CSS px from the
   *  canvas's top left), for the tests: the model's box lies in it. */
  get framedFree(): Rect {
    return this.freeRect();
  }

  /** three.js's view offset from the free part the camera was framed into
   *  (or none), and the projection made again. */
  private applyOffset(): void {
    const W = this.container.clientWidth || window.innerWidth;
    const H = this.container.clientHeight || window.innerHeight;
    const o = this.offsetOn && this.fitFree ? viewOffset(W, H, this.fitFree) : { x: 0, y: 0 };
    // both cameras: the orthographic one's picture is centred where the
    // perspective one's is (rung M.2)
    for (const c of [this.camera, this.ortho]) {
      if (o.x === 0 && o.y === 0) c.clearViewOffset();
      else c.setViewOffset(W, H, o.x, o.y, W, H);
      c.updateProjectionMatrix();
    }
  }

  /** The orthographic view on or off (rung M.2; the View's Camera
   *  section).  The camera's pose, target and distance stay as they are:
   *  the picture at the target is the same size in either (camera.ts,
   *  orthoHalfHeight), so the toggle changes only the perspective. */
  setOrthographic(on: boolean): void {
    if (on === this.orthographic) return;
    this.orthographic = on;
    this.applyOffset();
    this.needsRender = true;
    this.onCameraChange();
  }

  get isOrthographic(): boolean {
    return this.orthographic;
  }

  /** The camera the picture is drawn, picked and projected with: the
   *  perspective one, or the orthographic one laid over it now. */
  get drawCamera(): THREE.PerspectiveCamera | THREE.OrthographicCamera {
    if (!this.orthographic) return this.camera;
    this.syncOrtho();
    return this.ortho;
  }

  /** The orthographic camera laid over the perspective one: its direction
   *  and up, the picture's height at the target the perspective one's
   *  there, and placed back along the view far enough that the model and
   *  the grid lie between its near and far planes wherever the target is. */
  private syncOrtho(): void {
    const c = this.camera;
    const t = this.controls.target;
    c.updateMatrixWorld();
    const d = c.position.distanceTo(t);
    const half = orthoHalfHeight(d, c.fov);
    const o = this.ortho;
    o.left = -half * c.aspect;
    o.right = half * c.aspect;
    o.top = half;
    o.bottom = -half;
    o.zoom = 1;
    // the model within its radius of the origin, the grid within its half
    // side; the target may have been panned off the origin
    const reach = (this.radius || FIT_UNITS / 2) + this.gridHalf + t.length();
    const back = Math.max(d, 2 * reach);
    const dir = new THREE.Vector3().subVectors(c.position, t);
    if (dir.lengthSq() === 0) dir.set(0, 0, 1);
    o.position.copy(t).addScaledVector(dir.normalize(), back);
    o.quaternion.copy(c.quaternion);
    o.up.copy(c.up);
    o.near = NEAR;
    o.far = back + 2 * reach;
    o.updateProjectionMatrix();
    o.updateMatrixWorld();
  }

  /** The size of a screen pixel (display units) at a depth along the view
   *  (camera.ts, pixelAt): grows with the depth in perspective, the same
   *  everywhere orthographic. */
  private pixelAtDepth(depth: number): number {
    const H = this.container.clientHeight || window.innerHeight;
    const half = this.orthographic ? orthoHalfHeight(this.camera.position.distanceTo(this.controls.target), this.camera.fov) : 0;
    return pixelAt(depth, this.camera.fov, H, this.orthographic ? { half } : null);
  }

  /** The objects drawn at a size on screen scaled for the camera now: a
   *  marker never under MIN_MARKER_PX in radius (its true size when that
   *  is larger), a mark's dot always its pixels. */
  private updateSized(): void {
    if (!this.sized.size) return;
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.root.updateMatrixWorld(true);
    const v = new THREE.Vector3();
    const s = this.root.scale.x;
    for (const m of this.sized) {
      if (!m.parent) continue;
      m.getWorldPosition(v);
      const depth = -v.applyMatrix4(cam.matrixWorldInverse).z;
      const px = this.pixelAtDepth(depth);
      const r = (m.userData.r as number) * s;
      const want = m.userData.px as number;
      const k = m.userData.fixed ? (r > 0 ? (want * px) / r : 1) : markerScale(r, px, want);
      if (m.scale.x !== k) {
        m.scale.setScalar(k);
        m.updateMatrixWorld(true);
      }
    }
  }

  /** The camera moved (a drag, the wheel, its damping, a key): the cords
   *  laid again if a pixel's size at the target changed enough (U-3), and
   *  main.ts told (B-5). */
  private cameraMoved(): void {
    const px = this.pixelMetres();
    if (this.current !== null || this.routeOnly) {
      if (this.pixelM > 0 && Math.abs(px / this.pixelM - 1) > PIXEL_RELAY) this.layCables(this.current);
    }
    this.onCameraChange();
  }

  /** The size of a screen pixel at the orbit target, in scene metres. */
  private pixelMetres(): number {
    const H = this.container.clientHeight || window.innerHeight;
    const d = this.camera.position.distanceTo(this.controls.target);
    return (pixelSize(d, this.camera.fov, H) * this.size) / FIT_UNITS;
  }

  /** A camera move from the keyboard (keys.ts, U-4): an orbit about the
   *  target, a pan, or a zoom (bounded as the wheel's, U-8; at the inner
   *  bound the target is carried forward, camera.ts's dolly). */
  moveCamera(m: CameraMove): void {
    this.ease = null;
    const p = this.camera.position;
    const t = this.controls.target;
    const P: [number, number, number] = [p.x, p.y, p.z];
    const T: [number, number, number] = [t.x, t.y, t.z];
    if (m.kind === "orbit") {
      // about the pivot (rung B.3; at the centre with the target there,
      // the keys' orbit as it was), the angles as camera.ts's orbit takes them
      const r = orbitAbout(P, T, this.pivotDisplay(), -m.across, -m.up);
      p.fromArray(r.pos);
      t.fromArray(r.target);
      this.showPivot();
    } else if (m.kind === "pan") {
      this.camera.updateMatrixWorld();
      const right = new THREE.Vector3().setFromMatrixColumn(this.camera.matrixWorld, 0);
      const upV = new THREE.Vector3().setFromMatrixColumn(this.camera.matrixWorld, 1);
      const r = pan(P, T, [right.x, right.y, right.z], [upV.x, upV.y, upV.z], m.right, m.up);
      p.fromArray(r.pos);
      t.fromArray(r.target);
    } else {
      const r = dolly(P, T, m.factor, this.zoomMin, this.zoomMax);
      p.fromArray(r.pos);
      t.fromArray(r.target);
    }
    this.touched = true;
    this.controls.update();
    this.needsRender = true;
  }

  // ---- the pivot and the mouse's scheme (rung B.3) -----------------------------

  /** The point the view turns about, in display units: the pivot fixed,
   *  or the model's centre. */
  pivotDisplay(): [number, number, number] {
    if (this.pivot === "centre") return [0, 0, 0];
    this.world.updateMatrixWorld(true);
    return new THREE.Vector3(...this.pivot).applyMatrix4(this.world.matrixWorld).toArray();
  }

  /** OrbitControls' turn this frame (its onOrbit): the camera and the
   *  target turned together about the pivot (true), or, with the pivot
   *  where the target is, left to OrbitControls' own orbit (false).
   *  Either way a turn that is seen shows the pivot. */
  private turnAboutPivot(dTheta: number, dPhi: number): boolean {
    // a turn of more than this shows the pivot; the damping's tail decays
    // geometrically for seconds below it (1e-5 rad moves a point at the
    // fitted model's edge, FIT_UNITS / 2 from the centre, by 5e-4 units:
    // under a hundredth of a pixel at the home distance)
    if (Math.abs(dTheta) + Math.abs(dPhi) > PIVOT_SHOW_RAD) this.showPivot();
    const p = this.camera.position;
    const t = this.controls.target;
    // the pivot where the target is (a loaded run's and Reset view's: both
    // the model's centre, until a pan moves the target): the same turn as
    // OrbitControls' own about the target, left to it so that 1.4.1's
    // arithmetic, and every camera number the tests hold, is unchanged
    const c = this.pivotDisplay();
    if (c[0] === t.x && c[1] === t.y && c[2] === t.z) return false;
    // OrbitControls has clamped the polar angle already: no margin here
    const r = orbitAbout(p.toArray(), t.toArray(), c, dTheta, dPhi, 0);
    p.fromArray(r.pos);
    t.fromArray(r.target);
    return true;
  }

  /** The pivot shown for `ms` from now (PIVOT_LINGER_MS; the tests hold
   *  it longer for a screenshot in both themes). */
  showPivot(ms = PIVOT_LINGER_MS): void {
    this.pivotUntil = performance.now() + ms;
  }

  /** The ring placed over the pivot while it is shown, hidden after. */
  private placePivotMark(): void {
    const show = performance.now() < this.pivotUntil;
    if (!show) {
      if (!this.pivotMark.hidden) this.pivotMark.hidden = true;
      return;
    }
    const at = this.pivotClient();
    const box = this.container.getBoundingClientRect();
    this.pivotMark.style.left = `${at.x - box.left}px`;
    this.pivotMark.style.top = `${at.y - box.top}px`;
    if (this.pivotMark.hidden) this.pivotMark.hidden = false;
  }

  /** The pivot's place on screen (client pixels). */
  private pivotClient(): { x: number; y: number } {
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    const v = new THREE.Vector3(...this.pivotDisplay()).project(cam);
    const r = this.renderer.domElement.getBoundingClientRect();
    return { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height };
  }

  /** A double-click (or a double tap) at a point of the window: on the
   *  model the pivot is fixed at the point under the pointer, on what is
   *  drawn in front there as the hover and a click read it (pick.ts,
   *  pickWinner): on a body its surface point (pickBodyHit, what the
   *  ruler's surface snap takes: what is drawn, on the kept side of a
   *  section), on a cord the pointer's ray at the depth the cord's pick
   *  reads (camera.ts, alongRayToDepth); on empty space the model's
   *  centre.  Attempt 2's defect 1: bodies alone were asked, so a cord
   *  drawn over a body put the pivot on the body behind it while the
   *  tooltip at the same pixel named the cord.  Rung L.1: pickWinner gives
   *  a cord hidden behind a drawn surface to that surface, at any opacity,
   *  so the pivot goes on the surface seen; 1.7.1 put it on such a cord
   *  (a wrap behind a flange, a cord seen through a part at 0.35) at the
   *  cord's depth.  The camera does not move.  Returns where it went. */
  fixPivotAt(clientX: number, clientY: number): "body" | "cord" | "centre" {
    const cord = this.pick(clientX, clientY);
    const body = this.pickBodyHit(clientX, clientY);
    const won = pickWinner(cord, body);
    let at: [number, number, number] | null = won === "body" ? (body?.world ?? null) : null;
    if (won === "cord" && cord) at = this.alongPointer(clientX, clientY, cord.depth);
    this.pivot = at ?? "centre";
    this.showPivot();
    return at === null ? "centre" : won === "cord" ? "cord" : "body";
  }

  /** The depth along the view (display units) of what is drawn under the
   *  pointer, as the hover and a double-click read it (pick.ts,
   *  pickWinner: a body's surface, a cord's centre line; since rung L.1
   *  a cord hidden behind a drawn surface gives the surface's depth, where
   *  1.7.1 gave the hidden cord's), for the grab
   *  (rung F.2: a pan or a zoom started there keeps that point under the
   *  pointer); null over empty space, and in the orthographic view, where
   *  every depth moves alike on the screen and the picture's scale is the
   *  target's distance, so the vendored controls' own arithmetic is
   *  already the grab's. */
  private grabDepth(clientX: number, clientY: number): number | null {
    if (this.orthographic) return null;
    const cord = this.pick(clientX, clientY);
    const body = this.pickBodyHit(clientX, clientY);
    const won = pickWinner(cord, body);
    const depth = won === "cord" ? cord?.depth : won === "body" ? body?.depth : undefined;
    return depth !== undefined && depth > 0 && Number.isFinite(depth) ? depth : null;
  }

  /** The point under the pointer at `depth` along the view direction
   *  (display units, as `pick` reads a cord's), in the world (metres); null
   *  off the canvas. */
  private alongPointer(clientX: number, clientY: number, depth: number): [number, number, number] | null {
    const rect = this.renderer.domElement.getBoundingClientRect();
    if (!(rect.width > 0 && rect.height > 0)) return null;
    const ndc = new THREE.Vector2(((clientX - rect.left) / rect.width) * 2 - 1, -(((clientY - rect.top) / rect.height) * 2 - 1));
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    this.ray.setFromCamera(ndc, cam);
    const eye = new THREE.Vector3().setFromMatrixPosition(cam.matrixWorld).toArray();
    const fwd = cam.getWorldDirection(new THREE.Vector3()).toArray();
    const p = alongRayToDepth(this.ray.ray.origin.toArray(), this.ray.ray.direction.toArray(), eye, fwd, depth);
    if (!p) return null;
    const w = new THREE.Vector3(...p).applyMatrix4(new THREE.Matrix4().copy(this.world.matrixWorld).invert());
    return [w.x, w.y, w.z];
  }

  /** Reset view's: the pivot back at the model's centre, as a
   *  double-click on empty space puts it (the ruling on attempt 1: not let
   *  go, so after a pan the view still turns about the model's centre).
   *  The camera is Reset view's to move, not this. */
  resetPivot(): void {
    this.pivot = "centre";
  }

  /** For the tests: the pivot, where it is in the world (metres), its
   *  depth along the view direction (display units, as `pick` reports a
   *  cord's), on the screen, and whether its ring is shown. */
  get pivotState(): { fixed: "model" | "centre"; display: [number, number, number]; world: [number, number, number]; depth: number; client: { x: number; y: number }; shown: boolean; mark: { x: number; y: number } | null } {
    const d = this.pivotDisplay();
    this.world.updateMatrixWorld(true);
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    const w = new THREE.Vector3(...d).applyMatrix4(new THREE.Matrix4().copy(this.world.matrixWorld).invert());
    const m = this.pivotMark.getBoundingClientRect();
    return {
      fixed: this.pivot === "centre" ? "centre" : "model",
      display: d,
      world: [w.x, w.y, w.z],
      depth: -new THREE.Vector3(...d).applyMatrix4(cam.matrixWorldInverse).z,
      client: this.pivotClient(),
      shown: !this.pivotMark.hidden,
      mark: this.pivotMark.hidden ? null : { x: m.left + m.width / 2, y: m.top + m.height / 2 },
    };
  }

  /** The mouse's scheme (Settings; keys.ts's table): which button
   *  orbits, pans or zooms.  Only the buttons change: never the camera. */
  setMouseScheme(s: MouseScheme): void {
    this.scheme = s;
    const as = (a: CameraAction): THREE.MOUSE => {
      if (a === "orbit") return THREE.MOUSE.ROTATE;
      if (a === "pan") return THREE.MOUSE.PAN;
      if (a === "zoom") return THREE.MOUSE.DOLLY;
      // OrbitControls' onMouseDown: an action it does not know is no drag
      return -1 as THREE.MOUSE;
    };
    const b = mouseButtons(s);
    this.controls.mouseButtons = { LEFT: as(b.LEFT), MIDDLE: as(b.MIDDLE), RIGHT: as(b.RIGHT) };
  }

  get mouseScheme(): MouseScheme {
    return this.scheme;
  }

  /** The zoom's bounds (U-8): for the model as fitted, from the home
   *  distance; the wheel and a pinch (OrbitControls) and the keys keep to
   *  them, and the far plane is past the outer one. */
  get zoomLimits(): { min: number; max: number; distance: number; far: number } {
    return { min: this.zoomMin, max: this.zoomMax, distance: this.camera.position.distanceTo(this.controls.target), far: this.camera.far };
  }

  invalidate(): void {
    this.needsRender = true;
  }

  /** Render if anything changed; returns whether it rendered. */
  render(): boolean {
    if (this.ease) {
      // the camera's ease to a view (motion.ts): one step a drawn frame
      const { pose, done } = poseAt(this.ease, performance.now());
      this.camera.position.fromArray(pose.position);
      this.controls.target.fromArray(pose.target);
      if (done) this.ease = null;
      this.needsRender = true;
    }
    const moved = this.controls.update();
    this.placePivotMark();
    if (this.ghostDirty) this.buildGhost();
    if (!this.needsRender && !moved) return false;
    this.needsRender = false;
    this.updateSized();
    this.updateHairlines();
    this.renderer.render(this.scene, this.drawCamera);
    return true;
  }

  clear(): void {
    for (const b of this.bodies) {
      b.mesh?.geometry.dispose();
      b.edges?.geometry.dispose();
      b.material.dispose();
      this.dropGlyphs(b);
    }
    this.plan = null;
    this.world.clear();
    this.cables?.geometry.dispose();
    this.cables = null;
    this.hair?.geometry.dispose();
    this.hair?.material.dispose();
    this.hair = null;
    this.hairCap = 0;
    this.hairDirty = true;
    this.springSegCount = 0;
    this.springSegSpan = [];
    this.springSpan = [];
    this.springMesh?.geometry.dispose();
    (this.springMesh?.material as THREE.Material | undefined)?.dispose();
    this.springMesh = null;
    this.springInfo = [];
    this.springVisible = [];
    this.springMarked = null;
    this.springCoil = [];
    this.springForm = [];
    this.springAt = [];
    this.springVerts = [];
    for (const o of [this.twistMesh, this.twistLines]) {
      o?.geometry.dispose();
      (o?.material as THREE.Material | undefined)?.dispose();
    }
    this.twistMesh = null;
    this.twistLines = null;
    this.twistInfo = [];
    this.twistAt = [];
    this.twistFolds = [];
    this.twistColour = [];
    this.twistVerts = [];
    this.dropRunnerMesh();
    this.runnerInfo = [];
    this.runnerAt = [];
    this.dropCouplingLines();
    this.couplingInfo = [];
    this.couplingRadii = [];
    this.couplingSides = [];
    this.couplingCrossed = [];
    this.couplingAt = [];
    this.couplingVisible = [];
    this.couplingMarked = null;
    this.couplingChosen = null;
    this.dropPinDrawn();
    this.dropContactDrawn();
    this.dropLawDrawn();
    this.lwInfo = [];
    this.lwSlideA = [];
    this.lwShape = [];
    this.lwNow = [];
    this.dropForceLines();
    this.fInfo = [];
    this.dropStopLines();
    this.dropLoadLines();
    this.ldInfo = [];
    this.ldNow = [];
    this.ldVisible = [];
    this.ldMarked = null;
    this.ldChosen = null;
    this.ldPeak = 0;
    this.stInfo = [];
    this.stNow = [];
    this.stVisible = [];
    this.stMarked = null;
    this.stChosen = null;
    this.stPeaks = null;
    this.stSeriesNames = null;
    this.fColours = [];
    this.fLay = [];
    this.fNow = [];
    this.lwVisible = [];
    this.lwMarked = null;
    this.lwChosen = null;
    this.lwSeriesNames = null;
    this.lwPeaks = null;
    this.ctInfo = [];
    this.ctShape = [];
    this.ctNow = [];
    this.ctVisible = [];
    this.ctMarked = null;
    this.ctChosen = null;
    this.ctSeriesNames = null;
    this.ctPeaks = null;
    this.pinInfo = [];
    this.pinSlot = [];
    this.pinWalls = [];
    this.pinNow = [];
    this.pinVisible = [];
    this.pinMarked = null;
    this.pinChosen = null;
    this.dropScrewLines();
    this.screwInfo = [];
    this.screwShape = [];
    this.screwNow = [];
    this.dropJointLines();
    this.jointInfo = [];
    this.jointShape = [];
    this.jointNow = [];
    this.dropJointSpringLines();
    this.jsInfo = [];
    this.jsShape = [];
    this.jsForm = [];
    this.jsNow = [];
    this.jsVisible = [];
    this.jsMarked = null;
    this.jsChosen = null;
    this.jsPeaks = null;
    this.jsSeriesNames = null;
    this.layTwistMarks();
    this.ropes = [];
    this.ropeNodes = [];
    this.bodies = [];
    // rung AH.7: a run's colours are its own
    this.colourOv = null;
    this.current = null;
    this.hovered = null;
    this.selected = null;
    // the marks were children of what was cleared, or of the world
    this.dropEventDrawn();
    this.dropRulerDrawn();
    // freed, not only let go (rung M.5, the audit's A-3: a box drawn when
    // a run was cleared kept its geometry, one a run opened)
    this.dropBox("select");
    this.dropBox("event");
    this.chosenLine = null;
    this.dropChosen();
    this.eventMark = null;
    this.rulerPoints = [];
    this.rulerHoverAt = null;
    this.dropGhost();
    this.ghostFrame = null;
    this.sized.clear();
    this.dropGrid();
    // a new run's model: the pivot at its centre, as at load and as Reset
    // view leaves it (B.3, the ruling on attempt 2)
    this.pivot = "centre";
    this.pivotUntil = 0;
    this.needsRender = true;
  }

  /** The grid taken out and its geometry and material freed (B-4: each
   *  refit made a new grid and only removed the old one from the scene,
   *  so one geometry leaked on the GPU every time a run was framed). */
  private dropGrid(): void {
    if (!this.grid) return;
    this.scene.remove(this.grid);
    this.grid.geometry.dispose();
    const m = this.grid.material as THREE.Material | THREE.Material[];
    for (const x of Array.isArray(m) ? m : [m]) x.dispose();
    this.grid = null;
  }

  /** For the tests (B-4): what the renderer holds on the GPU. */
  get gpuMemory(): { geometries: number; textures: number; programs: number } {
    const i = this.renderer.info;
    return { geometries: i.memory.geometries, textures: i.memory.textures, programs: i.programs?.length ?? 0 };
  }

  /** Set up a run: one object per body (meshes arrive later, setMesh),
   *  the cords (laid through their nodes where `ropeNodes` gives them,
   *  rope.ts), the framing from frame 0 (or the scene's poses). */
  load(run: RunSummary, first: Frame | null, ropeNodes: (NodeInfo[] | null)[] = []): void {
    this.clear();
    this.cableInfo = run.cables;
    this.cableVisible = run.cables.map(() => true);
    this.ropeNodes = ropeNodes;
    this.peak = run.tension.max;
    this.scale = new TensionScale(run.tension.max, this.palette.ramp, this.palette.slack);
    this.routeOnly = first === null;
    const g = new THREE.Vector3(...run.gravity);
    this.gravityUp = g.lengthSq() > 0 ? g.clone().negate().normalize() : new THREE.Vector3(0, 0, 1);
    this.up = this.upAxis ? new THREE.Vector3(...this.upAxis) : this.gravityUp.clone();

    for (const b of run.bodies) {
      // the scene's colour when it gives one, the kind's otherwise (rung F.9)
      const material = new THREE.MeshPhongMaterial({ color: bodyColour(b).colour!, side: THREE.DoubleSide });
      const object = new THREE.Group();
      object.name = b.name;
      this.world.add(object);
      this.bodies.push({ info: b, object, mesh: null, edges: null, material, visible: true, opacity: 1, faces: 0, glyphs: [], glyphMaterials: [] });
    }
    // rung AC.9: a cylindrical's axis and a universal's axis_a too
    this.sectionBodies = run.bodies.map((b) => sectionBodyOf(b));
    // rung AC.9: each body of more than one coordinate's joint, shaped at
    // the scene's size when the view is fitted (fit, shapeJoints)
    this.jointInfo = [];
    run.bodies.forEach((b, i) => {
      const joint = jointOf(b);
      if (joint) this.jointInfo.push({ body: i, parent: b.parent ? run.bodies.findIndex((p) => p.name === b.parent) : -1, joint });
    });
    // a new mechanism: its own default reference, no offset, not carried;
    // whether a section is on, and which half and what it cuts, are kept
    const d = defaultSettings(this.sectionBodies, [this.up.x, this.up.y, this.up.z]);
    this.section = { ...d, mode: this.section.mode, flip: this.section.flip, cutCords: this.section.cutCords };
    this.samples = [];
    this.dropExtent();
    this.frameBounds(run, first);
    this.setFrame(first);
    this.home();
  }

  /** The framing: bodies' com positions and every cable point at frame 0
   *  (meshes are not in yet; refit() redoes it when they are). */
  private frameBounds(run: RunSummary, first: Frame | null): void {
    const box = new THREE.Box3();
    const v = new THREE.Vector3();
    run.bodies.forEach((b, i) => {
      box.expandByPoint(first ? v.fromArray(first.X, 3 * i) : v.set(...b.position));
    });
    if (first) for (const c of first.cables) for (let k = 0; k < c.points.length; k += 3) box.expandByPoint(v.fromArray(c.points, k));
    else for (const c of run.cables) for (const p of c.route ?? []) box.expandByPoint(v.set(...p));
    this.fit(box);
  }

  /** Fit the world into FIT_UNITS, centred, up turned to +y. */
  private fit(box: THREE.Box3): void {
    if (box.isEmpty()) box.set(new THREE.Vector3(-0.5, -0.5, -0.5), new THREE.Vector3(0.5, 0.5, 0.5));
    this.fitBox = box.clone();
    const size = box.getSize(new THREE.Vector3());
    this.size = Math.max(size.x, size.y, size.z, 1e-6);
    // a spring the scene gives no size is drawn at a share of the scene's
    // size (rung F.7, spring.ts coilSize): the size the view is framed by
    // now, so a refit over the run's stroke sizes it as the home view does
    if (this.springInfo.length) {
      this.springCoil = this.springInfo.map((sp) => coilSize(springLooks(sp), this.size));
      this.shapeSprings();
      this.laySprings(this.current);
    }
    // a joint's mark likewise (rung AC.9: coords.ts jointMarkRadius)
    if (this.jointInfo.length) this.shapeJoints();
    // a coupling's radius the scene and its ratio cannot give is the
    // viewer's share of this size too (rung U.7, coupling.ts pitchRadii)
    if (this.couplingInfo.length) {
      this.shapeCouplings();
      this.layCouplings(this.current);
    }
    // a pin's size and a slot's length are the viewer's share of it too
    // (rung W.7, pin.ts pinSize, slotLine)
    if (this.pinInfo.length) this.shapePins();
    // and a contact's mark and its patches' reach (rung Y.8)
    if (this.ctInfo.length) this.shapeContacts();
    // and a law's follower's ball (rung Z.7)
    if (this.lwInfo.length) this.shapeLaws();
    // and a force law's glyph, sized by the scene (rung AD.7)
    if (this.fInfo.length) this.layForces(this.current);
    // and a stop's blocks, an unbounded face's by the scene (rung AH.1)
    if (this.stInfo.length) this.layStops(this.current);
    if (this.ldInfo.length) this.layLoads(this.current);
    // and a screw's helix length and a joint spring's coil (rung X.7)
    if (this.screwInfo.length) this.shapeScrews();
    if (this.jsInfo.length) this.shapeJointSprings();
    box.getCenter(this.centre);
    const s = FIT_UNITS / this.size;
    this.radius = (size.length() / 2) * s;
    this.root.scale.setScalar(s);
    this.root.quaternion.setFromUnitVectors(this.up, new THREE.Vector3(0, 1, 0));
    this.world.position.copy(this.centre).negate();
    this.root.updateMatrixWorld(true);
    // the grid under the model: its lowest point along up, in display units
    let lo = Infinity;
    const corner = new THREE.Vector3();
    for (let k = 0; k < 8; k++) {
      corner.set(k & 1 ? box.max.x : box.min.x, k & 2 ? box.max.y : box.min.y, k & 4 ? box.max.z : box.min.z);
      lo = Math.min(lo, corner.sub(this.centre).dot(this.up) * s);
    }
    this.makeGrid(lo);
    this.updateClip();
    this.needsRender = true;
  }

  /** The grid made (again) at height `y` (display units) for the model as
   *  fitted, its squares the round length grid.ts plans in the settings'
   *  unit, in the theme's colours. */
  private makeGrid(y: number): void {
    this.dropGrid();
    const g = gridPlan(this.size, this.gridUnit);
    const s = FIT_UNITS / this.size;
    this.gridCellM = g.cell;
    this.gridHalf = (g.extent * s) / 2;
    this.grid = new THREE.GridHelper(g.extent * s, g.divisions, this.palette.gridCentre, this.palette.gridLines);
    this.grid.position.y = y;
    this.grid.visible = this.showGrid;
    this.scene.add(this.grid);
    this.needsRender = true;
  }

  /** The length unit the grid's squares are round in (metres a unit: the
   *  settings' length unit, units.ts lengthScale); the grid made again in
   *  it. */
  setGridUnit(unitM: number): void {
    if (!(unitM > 0) || unitM === this.gridUnit) return;
    this.gridUnit = unitM;
    if (this.grid) this.makeGrid(this.grid.position.y);
  }

  /** Refit to the meshes once they are in: the bodies' true extent, over
   *  the given frames (a sample of the run: a telescoping part is several
   *  times longer at the end than at frame 0, and the home view should hold
   *  the whole stroke), and the cables' points in them.  The same frames
   *  are the section's stroke (its range and centre). */
  refit(frames: Frame[]): void {
    // a drum drawn from the scene first widened to the run's take-offs, so
    // the box holds it
    this.measureLoad(frames, false);
    const box = new THREE.Box3();
    const poses = frames.length ? frames : [null];
    const pose = new THREE.Matrix4();
    const q = new THREE.Quaternion();
    const x = new THREE.Vector3();
    const one = new THREE.Vector3(1, 1, 1);
    this.bodies.forEach((b, i) => {
      // the mesh and whatever was drawn for the body (glyphs.ts), in its frame
      const local = localBox(b.object);
      if (local.isEmpty()) return;
      for (const f of poses) {
        if (f) pose.compose(x.fromArray(f.X, 3 * i), q.fromArray(f.Q, 4 * i), one);
        else pose.compose(b.object.position, b.object.quaternion, one);
        box.union(local.clone().applyMatrix4(pose));
      }
    });
    const v = new THREE.Vector3();
    for (const f of frames) for (const c of f.cables) for (let k = 0; k < c.points.length; k += 3) box.expandByPoint(v.fromArray(c.points, k));
    // a scene alone: its cords as laid (a route may reach past every part:
    // a cord's end on a body that has no mesh)
    if (!frames.length) for (const c of this.cableInfo) for (const p of c.route ?? []) box.expandByPoint(v.set(...p));
    if (!box.isEmpty()) this.fit(box);
    this.measureLoad(frames, true);
  }

  /** A load's measures without its framing (framing.ts, `measure`): a
   *  drum drawn from the scene widened to the run's take-offs, the
   *  section's stroke (its range and centre) over the given frames.
   *  Nothing the camera sees moves but what is drawn: the model's scale,
   *  centre and grid stay (M.1's first verification's suggestion: under a
   *  camera the user had moved, refit's measures waited with its
   *  re-scale).  `stroke` false: the drums alone (refit's first step). */
  measureLoad(frames: Frame[], stroke = true): void {
    this.widenDrums(frames);
    if (!stroke) return;
    this.samples = frames.map((f) => this.posesOf(f));
    this.dropExtent();
    this.updateClip();
    this.needsRender = true;
  }

  /** The framing's centre (world, metres): the middle of the box the home
   *  view fits (the bodies and cords over the stroke). */
  get framingCentre(): [number, number, number] {
    return [this.centre.x, this.centre.y, this.centre.z];
  }

  get cameraTouched(): boolean {
    return this.touched;
  }

  /** Every body frame's pose (origin, orientation) at a frame, or as
   *  drawn now (null): what section.ts places a plane and measures by.  A
   *  body's object sits at its com (the trajectory's X), so its frame's
   *  origin is X - Q com. */
  private posesOf(f: Frame | null): PoseSet {
    const q = new THREE.Quaternion();
    const x = new THREE.Vector3();
    return this.bodies.map((b, i) => {
      if (f) {
        x.fromArray(f.X, 3 * i);
        q.fromArray(f.Q, 4 * i);
      } else {
        x.copy(b.object.position);
        q.copy(b.object.quaternion);
      }
      const c = new THREE.Vector3(...(b.info.com ?? [0, 0, 0])).applyQuaternion(q);
      return { origin: [x.x - c.x, x.y - c.y, x.z - c.z], q: [q.x, q.y, q.z, q.w] };
    });
  }

  /** What is drawn changed (a mesh in, a glyph widened): the section's
   *  points and centre are measured again when next asked for. */
  private dropExtent(): void {
    this.extentPoints = null;
    this.centreCache = null;
    this.rangeCache = null;
  }

  /** Each body's points in its own frame (section.ts's Extent): the
   *  vertices of its mesh and glyphs, sampled down to EXTENT_POINTS. */
  private extent(): Extent {
    if (!this.extentPoints) {
      this.extentPoints = this.bodies.map((b) => {
        const all: number[] = [];
        const com = b.info.com ?? [0, 0, 0];
        const walk = (o: THREE.Object3D, m: THREE.Matrix4): void => {
          for (const c of o.children) {
            if (c.userData.mark) continue; // a mark is not the body
            const cm = new THREE.Matrix4().multiplyMatrices(m, ownMatrix(c));
            if (c instanceof THREE.Mesh || c instanceof THREE.LineSegments) {
              const pos = (c.geometry as THREE.BufferGeometry).getAttribute("position");
              if (pos) {
                const v = new THREE.Vector3();
                const stride = Math.max(1, Math.ceil(pos.count / EXTENT_POINTS));
                for (let k = 0; k < pos.count; k += stride) {
                  v.fromBufferAttribute(pos, k).applyMatrix4(cm);
                  // the object's frame is the body's moved by -com
                  all.push(v.x + com[0], v.y + com[1], v.z + com[2]);
                }
              }
            }
            walk(c, cm);
          }
        };
        walk(b.object, new THREE.Matrix4());
        return all.length ? Float32Array.from(all) : null;
      });
    }
    return { points: this.extentPoints, visible: this.bodies.map((b) => b.visible) };
  }

  /** The stroke the section ranges over: refit's frames, or the bodies as
   *  drawn now (a scene alone, or before the run is in). */
  private stroke(): PoseSet[] {
    return this.samples.length ? this.samples : [this.posesOf(null)];
  }

  /** The centre of what is visible over the stroke (a world or view
   *  reference's plane goes through it); the framing's centre when
   *  nothing visible has a point. */
  sectionCentre(): [number, number, number] {
    if (!this.centreCache) {
      const c = visibleCentre(this.stroke(), this.extent());
      this.centreCache = c ?? [this.centre.x, this.centre.y, this.centre.z];
    }
    return this.centreCache;
  }

  /** The "move" range (metres from offset 0 along the plane's normal), or
   *  null when nothing visible has a point. */
  sectionRange(): [number, number] | null {
    const s = this.section;
    if (s.mode === "off") return null;
    const key = JSON.stringify([s.mode, s.reference, s.turnDeg, s.carried]);
    if (this.rangeCache?.key !== key) {
      this.rangeCache = { key, range: sectionRange(s, this.sectionBodies, this.stroke(), this.extent(), this.sectionCentre()) };
    }
    return this.rangeCache.range;
  }

  /** The direction the camera looks, in the world (scene metres' frame). */
  viewDirection(): [number, number, number] {
    const d = this.camera.getWorldDirection(new THREE.Vector3());
    d.applyQuaternion(this.root.quaternion.clone().invert());
    return [d.x, d.y, d.z];
  }

  /** The home view: Serenity's direction, the model's bounding sphere
   *  fitted into the part of the window no panel covers (U-2: it was
   *  fitted into the whole window, the left 560 px of it behind the
   *  panels), and the zoom bounded from that distance (U-8). */
  home(animate = false): void {
    this.frameView(CAMERA_HOME, animate);
  }

  /** A standard view (F-4, rung N.6): the camera looking along -X, -Y or
   *  -Z of the world (`axis` 0, 1, 2) at the home distance, the model
   *  fitted into the part of the window no panel covers, as home() fits
   *  it; perspective, as every view is.  camera.ts's standardOffset says
   *  where the camera sits for the view that looks along gravity. */
  standardView(axis: 0 | 1 | 2, animate = false): void {
    const o = standardOffset(axis, [this.up.x, this.up.y, this.up.z]);
    this.frameView(new THREE.Vector3(...o).applyQuaternion(this.root.quaternion), animate);
  }

  /** The direction the camera looks (world) and its distance from the
   *  target (display units), for the tests: a standard view is along its
   *  axis at the home distance. */
  get viewState(): { direction: [number, number, number]; distance: number; homeDistance: number } {
    const r = this.radius || FIT_UNITS / 2;
    const H = this.container.clientHeight || window.innerHeight;
    return {
      direction: this.viewDirection(),
      distance: this.camera.position.distanceTo(this.controls.target),
      homeDistance: homeDistance(r, this.camera.fov, H, this.freeRect(), HOME_FILL),
    };
  }

  /** The model's framing box (world, metres): what the home view and the
   *  standard views fit (its circumscribed sphere), for the tests. */
  get framingBox(): { min: [number, number, number]; max: [number, number, number] } {
    const b = this.fitBox;
    return { min: [b.min.x, b.min.y, b.min.z], max: [b.max.x, b.max.y, b.max.z] };
  }

  /** The camera along `dir` (display units, from the target) at the
   *  distance that fits the model's sphere into the free part of the
   *  window; the zoom bounded from there (U-8). */
  private frameView(dir: THREE.Vector3, animate = false): void {
    // rung N.7: a view chosen by the user (Reset view, a standard view) is
    // eased to (motion.ts) unless motion is reduced; the framing the app
    // does on its own (a run opened, the meshes in, a panel opened) is not:
    // the view is already where the eye is
    const from: Pose = { position: this.camera.position.toArray(), target: this.controls.target.toArray() };
    this.ease = null;
    this.homeDir = dir.clone();
    const r = this.radius || FIT_UNITS / 2;
    const H = this.container.clientHeight || window.innerHeight;
    this.offsetOn = true;
    // the panels' places as they are now, kept for this framing (item 1)
    this.fitFree = this.free;
    this.applyOffset();
    const d = homeDistance(r, this.camera.fov, H, this.freeRect(), HOME_FILL);
    this.camera.position.copy(dir).setLength(d);
    this.controls.target.set(0, 0, 0);
    const z = zoomBounds(FIT_UNITS, d);
    this.zoomMin = z.min;
    this.zoomMax = z.max;
    this.controls.minDistance = z.min;
    this.controls.maxDistance = z.max;
    this.camera.far = Math.max(FAR, farPlane(z.max, r, this.gridHalf));
    this.camera.updateProjectionMatrix();
    this.controls.update();
    this.touched = false;
    this.needsRender = true;
    if (animate && !this.reducedMotion) {
      // the pose decided now (the view's state reads it at once); the
      // camera starts from where it was and reaches it in EASE_MS
      const to: Pose = { position: this.camera.position.toArray(), target: this.controls.target.toArray() };
      this.ease = { from, to, start: performance.now(), ms: EASE_MS };
      this.camera.position.fromArray(from.position);
      this.controls.target.fromArray(from.target);
    }
  }

  /** Whether the camera is easing to a view (motion.ts). */
  get easing(): boolean {
    return this.ease !== null;
  }

  /** The pose the camera is at or easing to (display units), for the
   *  tests: a view's pose is decided when it is chosen. */
  get viewPose(): Pose {
    return this.ease ? this.ease.to : { position: this.camera.position.toArray(), target: this.controls.target.toArray() };
  }

  /** The theme's colours (theme.ts, rung N.7): the background, the grid,
   *  every edge and glyph outline, and the cords laid again in the theme's
   *  ramp, slack, stored and route colours.  Nothing else is rebuilt: a
   *  colour is a uniform or a vertex attribute (P-3's lesson). */
  setPalette(p: Palette): void {
    if (p === this.palette) return;
    this.palette = p;
    (this.scene.background as THREE.Color).set(p.background);
    // GridHelper's colours are per vertex: made again, where it was
    if (this.grid) this.makeGrid(this.grid.position.y);
    const mix = new THREE.Color(p.outlineMix);
    for (const [i, b] of this.bodies.entries()) {
      this.paintMark(b, i); // the edges in the theme's colour, marked or not
      for (const m of b.glyphMaterials) {
        if (m.userData.outline && (m instanceof THREE.LineBasicMaterial || m instanceof THREE.LineDashedMaterial)) {
          m.color.set((m.userData.colour as string | undefined) ?? this.bodyUse(i).colour!).lerp(mix, GLYPH_LINE_LIGHTEN);
        }
      }
    }
    this.scale = new TensionScale(this.peak, p.ramp, p.slack);
    this.layCables(this.current);
    // the pins in the theme's colour, their mark measured on it (rung W.7)
    if (this.pinInfo.length) this.shapePins();
    // the contacts on the theme's ramp (rung Y.8)
    if (this.ctInfo.length) this.shapeContacts();
    // the laws on the theme's ramp (rung Z.7)
    if (this.lwInfo.length) this.shapeLaws();
    // the force laws' hovered and chosen colours on the theme (rung AD.7)
    if (this.fInfo.length) this.layForces(this.current);
    // the stops on the theme's ramp and grey (rung AH.1)
    if (this.stInfo.length) this.layStops(this.current);
    if (this.ldInfo.length) this.layLoads(this.current);
    // the screws and joint springs in the theme's marks and ramp (rung X.7)
    if (this.screwInfo.length) this.layScrews(this.current);
    // the joints' marks in the bodies' colours (rung AC.9)
    if (this.jointInfo.length) this.layJoints(this.current);
    if (this.jsInfo.length) this.layJointSprings(this.current);
    // the marks in the theme's colours
    this.paintBoxes();
    this.drawRuler();
    this.needsRender = true;
  }

  /** The colours chosen for the session in Components (rung AH.7,
   *  partchoices.ts viewerColours: each row's by index, null where none is
   *  chosen), drawn over every other rule of their kinds; null drops them
   *  all.  Every part is coloured again where it is (nothing is framed or
   *  laid anew but the colours). */
  setColourOverrides(o: ViewerColours | null): void {
    this.colourOv = o;
    const mix = new THREE.Color(this.palette.outlineMix);
    for (const [i, b] of this.bodies.entries()) {
      const c = this.bodyUse(i).colour!;
      b.material.color.set(c);
      // its sheaves and drums drawn in its colour (not those the scene
      // gives a colour of their own)
      for (const m of b.glyphMaterials) {
        if (!m.userData.bodyColoured || !(m instanceof THREE.MeshPhongMaterial || m instanceof THREE.LineBasicMaterial || m instanceof THREE.LineDashedMaterial)) continue;
        m.userData.colour = c;
        m.color.set(c);
        if (m.userData.outline) m.color.lerp(mix, GLYPH_LINE_LIGHTEN);
      }
      this.paintMark(b, i);
    }
    this.layCables(this.current);
    // a twisted segment and its runners in their cord's (rung AH.7, attempt 2)
    if (this.twistInfo.length) this.layTwists(this.current);
    if (this.springInfo.length) this.laySprings(this.current);
    if (this.couplingInfo.length) this.layCouplings(this.current);
    if (this.pinInfo.length) this.layPins(this.current);
    if (this.ctInfo.length) this.shapeContacts();
    if (this.lwInfo.length) this.shapeLaws();
    if (this.fInfo.length) this.layForces(this.current);
    if (this.stInfo.length) this.layStops(this.current);
    if (this.ldInfo.length) this.layLoads(this.current);
    if (this.screwInfo.length) this.layScrews(this.current);
    if (this.jointInfo.length) this.layJoints(this.current);
    if (this.jsInfo.length) this.layJointSprings(this.current);
    this.paintBoxes();
    this.needsRender = true;
  }

  /** The colour chosen for row `k` of `kind` for the session, as a use,
   *  or null where none is. */
  private ov(kind: keyof ViewerColours, k: number): ColourUse | null {
    const c = this.colourOv?.[kind][k];
    return c ? { colour: c, source: "session" } : null;
  }

  /** Body `i`'s colour as drawn: a session's (rung AH.7), else the scene's
   *  or its kind's (theme.ts bodyColour). */
  private bodyUse(i: number): ColourUse {
    const b = this.bodies[i];
    return this.ov("bodies", i) ?? (b ? bodyColour(b.info) : { colour: this.palette.spring, source: "viewer" });
  }

  /** Spring `k`'s colour as drawn: a session's (rung AH.7), else the
   *  scene's or the viewer's (theme.ts springColour). */
  private springUse(k: number): ColourUse {
    return this.ov("springs", k) ?? springColour(this.springInfo[k]?.color, this.palette);
  }

  /** Pin or slot `k`'s colour: a session's (rung AH.7), else the
   *  palette's (the scene gives a pin none). */
  private pinBase(k: number): string {
    return this.ov("pins", k)?.colour ?? this.palette.pin;
  }

  /** The grid drawn or not (the settings). */
  setGrid(on: boolean): void {
    this.showGrid = on;
    if (this.grid) this.grid.visible = on;
    this.needsRender = true;
  }

  /** The world's direction drawn up the screen (the settings): a world
   *  axis, or null for against gravity.  A run open is framed again. */
  setUp(axis: [number, number, number] | null): void {
    if (!this.upChanges(axis)) return;
    this.upAxis = axis;
    this.up = axis ? new THREE.Vector3(...axis) : this.gravityUp.clone();
    if (!this.bodies.length && !this.cableInfo.length) return;
    this.fit(this.fitBox.clone());
    this.home();
  }

  /** Whether setUp(axis) would turn the view: a new Up with a run open
   *  (main.ts asks framing.ts first, as for any framing the user asks). */
  upChanges(axis: [number, number, number] | null): boolean {
    const same = axis === null ? this.upAxis === null : this.upAxis !== null && axis.every((v, k) => v === this.upAxis![k]);
    return !same;
  }

  /** home(), unless the camera has been moved by hand since (a refit when
   *  the meshes arrive must not undo the user's orbit). */
  homeIfUntouched(): void {
    if (!this.touched) this.frameView(this.homeDir);
  }

  setMesh(index: number, data: MeshData, faces: number): void {
    const b = this.bodies[index];
    if (!b) return;
    this.dropMesh(b);
    this.dropExtent();
    const geom = new THREE.BufferGeometry();
    geom.setAttribute("position", new THREE.BufferAttribute(data.vertices, 3));
    geom.setIndex(new THREE.BufferAttribute(data.faces, 1));
    const [cx, cy, cz] = b.info.com ?? [0, 0, 0];
    geom.translate(-cx, -cy, -cz);
    geom.computeVertexNormals();
    const mesh = new THREE.Mesh(geom, b.material);
    mesh.name = b.info.name;
    b.object.add(mesh);
    b.mesh = mesh;
    b.faces = faces;
    const edges = new THREE.LineSegments(
      new THREE.EdgesGeometry(geom, EDGE_ANGLE_DEG),
      new THREE.LineBasicMaterial({ color: this.palette.edges }),
    );
    edges.visible = this.showEdges && b.opacity >= 1;
    b.object.add(edges);
    b.edges = edges;
    this.paintMark(b, index); // a mesh come in (a detail changed) keeps its body's mark
    this.applyClip(b);
    this.boxesFor(index); // a box round it measured on what is drawn now
    this.ghostDirty = this.ghostFrame !== null;
    this.needsRender = true;
  }

  private dropMesh(b: BodyView): void {
    for (const o of [b.mesh, b.edges]) {
      if (!o) continue;
      b.object.remove(o);
      o.geometry.dispose();
      if (o instanceof THREE.Mesh) this.sized.delete(o);
    }
    if (b.edges) (b.edges.material as THREE.Material).dispose();
    b.mesh = null;
    b.edges = null;
    b.faces = 0;
  }

  /** A marker for a body whose mesh could not be loaded (a body that has
   *  none is drawn by its glyphs: setGlyphs), sized as the plan sized the
   *  body's mechanism. */
  setMarker(index: number): void {
    const b = this.bodies[index];
    if (!b || b.mesh) return;
    const r = this.plan?.markerRadius[index] ?? this.size * MARKER_RADIUS_FRACTION;
    const mesh = new THREE.Mesh(new THREE.SphereGeometry(r, 16, 12), b.material);
    this.sizeOnScreen(mesh, r, MIN_MARKER_PX, false);
    b.object.add(mesh);
    b.mesh = mesh;
    this.dropExtent();
    this.boxesFor(index);
    this.ghostDirty = this.ghostFrame !== null;
    this.needsRender = true;
  }

  /** `m` (a sphere of radius `r` metres at scale 1) drawn at a size on
   *  screen: at least `px` pixels in radius, or (`fixed`) exactly that
   *  (updateSized).  Its scale is the screen's, not the model's: the
   *  extent and the framing measure it unscaled (localBox, extent). */
  private sizeOnScreen(m: THREE.Mesh, r: number, px: number, fixed: boolean): void {
    m.userData.r = r;
    m.userData.px = px;
    m.userData.fixed = fixed;
    m.userData.screenSized = true;
    this.sized.add(m);
  }

  /** Draw a glyph plan (glyphs.ts): for each body with no mesh, its
   *  wraps and drums from the scene's node geometry, its cords' ends and
   *  holes, its marker.  `diameters` are the cords', for a drum widened
   *  later (refit). */
  setGlyphs(plan: GlyphPlan, diameters: number[]): void {
    this.plan = plan;
    this.diameters = diameters;
    for (const b of this.bodies) this.dropGlyphs(b);
    for (const g of plan.glyphs) this.addGlyph(g);
    this.dropExtent();
    this.updateClip();
    this.ghostDirty = this.ghostFrame !== null;
  }

  private dropGlyphs(b: BodyView): void {
    for (const { object } of b.glyphs) {
      b.object.remove(object);
      object.traverse((o) => {
        if (o instanceof THREE.Mesh || o instanceof THREE.LineSegments) o.geometry.dispose();
        if (o instanceof THREE.Mesh) this.sized.delete(o);
      });
    }
    for (const m of b.glyphMaterials) m.dispose();
    b.glyphs = [];
    b.glyphMaterials = [];
  }

  private addGlyph(g: Glyph): void {
    const b = this.bodies[g.body];
    if (!b) return;
    const object = this.makeGlyph(b, g);
    // drawn about the body's com, as its mesh is (setMesh)
    const [cx, cy, cz] = b.info.com ?? [0, 0, 0];
    object.position.sub(new THREE.Vector3(cx, cy, cz));
    b.object.add(object);
    b.glyphs.push({ glyph: g, object });
    // a glyph made again (a drum widened) keeps its body's mark (F-3)
    this.paintMark(b, g.body);
    this.applyClip(b);
    b.material.needsUpdate = true;
    this.boxesFor(g.body);
  }

  /** One glyph as three.js objects, in the body's frame. */
  private makeGlyph(b: BodyView, g: Glyph): THREE.Object3D {
    const centre = new THREE.Vector3(...g.centre);
    const axis = new THREE.Vector3(...g.axis).normalize();
    if (g.role === "marker" || g.role === "end") {
      const m = new THREE.Mesh(new THREE.SphereGeometry(g.radius, 16, 12), b.material);
      m.position.copy(centre);
      m.name = `${b.info.name}:${g.role}`;
      // a body's marker never under MIN_MARKER_PX in radius (rung M.2;
      // round 4: about 2 px in the reference faults run, under the cords
      // through it); a cord's knot stays its cord's size
      if (g.role === "marker") this.sizeOnScreen(m, g.radius, MIN_MARKER_PX, false);
      return m;
    }
    if (g.role === "via") {
      const tube = Math.min(g.length, g.radius * 0.5);
      const m = new THREE.Mesh(new THREE.TorusGeometry(g.radius, tube, 8, GLYPH_SEGMENTS), b.material);
      m.position.copy(centre);
      m.quaternion.setFromUnitVectors(new THREE.Vector3(0, 0, 1), axis);
      m.name = `${b.info.name}:via`;
      return m;
    }
    // a wrap or a drum: a see-through cylinder and its dashed outline, in
    // the scene's colour for it where it gives one (rung AH.5), its body's
    // otherwise
    // rung AH.7: the body's colour as its row draws it (a session colour
    // chosen for it, partchoices.ts)
    const bodyColoured = g.colour === null || g.colour === undefined;
    const base = g.colour ?? this.bodyUse(this.bodies.indexOf(b)).colour!;
    const colour = new THREE.Color(base);
    const group = new THREE.Group();
    group.name = `${b.info.name}:${g.role}`;
    const fillMat = new THREE.MeshPhongMaterial({
      color: colour, transparent: true, opacity: GLYPH_FILL_OPACITY * b.opacity, depthWrite: false, side: THREE.DoubleSide,
    });
    fillMat.userData.baseOpacity = GLYPH_FILL_OPACITY;
    fillMat.userData.colour = base;
    fillMat.userData.bodyColoured = bodyColoured;
    const fill = new THREE.Mesh(new THREE.CylinderGeometry(g.radius, g.radius, g.length, GLYPH_SEGMENTS, 1, false), fillMat);
    fill.position.copy(centre);
    fill.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), axis);
    group.add(fill);
    // the outline: both rims and the generators, laid in the body frame
    const e1 = new THREE.Vector3(...g.e1);
    const e2 = new THREE.Vector3().crossVectors(axis, e1);
    const at = (angle: number, h: number): THREE.Vector3 =>
      centre.clone().addScaledVector(axis, h).addScaledVector(e1, g.radius * Math.cos(angle)).addScaledVector(e2, g.radius * Math.sin(angle));
    const half = g.length / 2;
    const dashed: THREE.Vector3[] = [];
    for (const h of [-half, half])
      for (let k = 0; k < GLYPH_SEGMENTS; k++) dashed.push(at((2 * Math.PI * k) / GLYPH_SEGMENTS, h), at((2 * Math.PI * (k + 1)) / GLYPH_SEGMENTS, h));
    const solid: THREE.Vector3[] = [];
    for (const { angle, solid: drawnSolid } of generators(g)) (drawnSolid ? solid : dashed).push(at(angle, -half), at(angle, half));
    const lineColour = colour.clone().lerp(new THREE.Color(this.palette.outlineMix), GLYPH_LINE_LIGHTEN);
    const dash = (2 * Math.PI * g.radius) / GLYPH_DASHES;
    const dashMat = new THREE.LineDashedMaterial({ color: lineColour, dashSize: dash, gapSize: dash, transparent: true });
    dashMat.userData.baseOpacity = 1;
    dashMat.userData.outline = true; // its colour the theme's mix (setPalette)
    dashMat.userData.colour = base;
    dashMat.userData.bodyColoured = bodyColoured;
    const outline = new THREE.LineSegments(new THREE.BufferGeometry().setFromPoints(dashed), dashMat);
    outline.computeLineDistances();
    group.add(outline);
    b.glyphMaterials.push(fillMat, dashMat);
    if (solid.length) {
      const solidMat = new THREE.LineBasicMaterial({ color: lineColour, transparent: true });
      solidMat.userData.baseOpacity = 1;
      solidMat.userData.outline = true;
      solidMat.userData.colour = base;
      solidMat.userData.bodyColoured = bodyColoured;
      group.add(new THREE.LineSegments(new THREE.BufferGeometry().setFromPoints(solid), solidMat));
      b.glyphMaterials.push(solidMat);
    }
    return group;
  }

  /** A drum drawn from the scene widened to every take-off the given
   *  frames show (its cord's end point on the drum, in the drum's frame):
   *  a run that winds on more than the lay held stays on the drawn drum. */
  private widenDrums(frames: Frame[]): void {
    if (!this.plan || !frames.length) return;
    for (const b of this.bodies) {
      for (const entry of b.glyphs) {
        const g = entry.glyph;
        if (g.role !== "drum" || g.cable === null) continue;
        const bi = g.body;
        let w = g;
        for (const f of frames) {
          const c = f.cables[g.cable];
          if (!c || c.points.length < 3) continue;
          // the drum is a route's first or last node: its take-off is the
          // polyline's first or last point
          const k = g.node === 0 ? 0 : c.points.length / 3 - 1;
          const p: V3 = [c.points[3 * k]!, c.points[3 * k + 1]!, c.points[3 * k + 2]!];
          const X: V3 = [f.X[3 * bi]!, f.X[3 * bi + 1]!, f.X[3 * bi + 2]!];
          const Q: [number, number, number, number] = [f.Q[4 * bi]!, f.Q[4 * bi + 1]!, f.Q[4 * bi + 2]!, f.Q[4 * bi + 3]!];
          w = extendDrum(w, axialOf(toBody(p, X, Q, b.info.com), g.point, g.axis), this.diameters[g.cable] ?? 0);
        }
        if (w === g) continue;
        b.object.remove(entry.object);
        entry.object.traverse((o) => {
          if (o instanceof THREE.Mesh || o instanceof THREE.LineSegments) {
            o.geometry.dispose();
            const m = o.material as THREE.Material;
            if (m !== b.material) {
              m.dispose();
              b.glyphMaterials = b.glyphMaterials.filter((x) => x !== m);
            }
          }
        });
        b.glyphs = b.glyphs.filter((x) => x !== entry);
        this.addGlyph(w);
        this.dropExtent();
      }
    }
  }

  /** For the tests: every glyph drawn, with its centre in the world
   *  (metres) at the frame shown. */
  glyphsDrawn(): DrawnGlyph[] {
    this.world.updateMatrixWorld(true);
    const inv = new THREE.Matrix4().copy(this.world.matrixWorld).invert();
    const out: DrawnGlyph[] = [];
    for (const b of this.bodies)
      for (const { glyph: g, object } of b.glyphs) {
        // the glyph's centre: its node's point moved by -com, in the body's object
        const [cx, cy, cz] = b.info.com ?? [0, 0, 0];
        const p = new THREE.Vector3(...g.centre).sub(new THREE.Vector3(cx, cy, cz)).applyMatrix4(b.object.matrixWorld).applyMatrix4(inv);
        out.push({
          body: g.body, role: g.role, cable: g.cable, node: g.node, world: [p.x, p.y, p.z], radius: g.radius, length: g.length,
          span: g.span ?? null, visible: object.visible, solid: generators(g).filter((x) => x.solid).length,
          colour: g.role === "wrap" || g.role === "drum" ? (g.colour ?? this.bodyUse(this.bodies.indexOf(b)).colour!) : null,
        });
      }
    return out;
  }

  setBodyVisible(i: number, on: boolean): void {
    const b = this.bodies[i];
    if (!b) return;
    b.visible = on;
    b.object.visible = on;
    this.ghostDirty = this.ghostFrame !== null;
    // what is visible moved: a world or view reference's centre with it,
    // and the range
    this.centreCache = null;
    this.rangeCache = null;
    this.updateClip();
    // a spring on it hidden or shown with it (rung E.3)
    if (this.springInfo.length) this.laySprings(this.current);
    // a twisted tube on it too (rung J.6)
    if (this.twistInfo.length) this.layTwists(this.current);
    // a coupling's side on it (rung U.7)
    if (this.couplingInfo.length) this.layCouplings(this.current);
    // a pin or slot on it (rung W.7)
    if (this.pinInfo.length) this.layPins(this.current);
    // a contact on it (rung Y.8)
    if (this.ctInfo.length) this.layContacts(this.current);
    // a law on it (rung Z.7)
    if (this.lwInfo.length) this.layLaws(this.current);
    // a force law on it (rung AD.7)
    if (this.fInfo.length) this.layForces(this.current);
    // a stop's face on it (rung AH.1)
    if (this.stInfo.length) this.layStops(this.current);
    if (this.ldInfo.length) this.layLoads(this.current);
    // its screw's pitch line, its joint spring's coil (rung X.7)
    if (this.screwInfo.length) this.layScrews(this.current);
    // its joint's mark (rung AC.9)
    if (this.jointInfo.length) this.layJoints(this.current);
    if (this.jsInfo.length) this.layJointSprings(this.current);
  }

  setBodyOpacity(i: number, opacity: number): void {
    const b = this.bodies[i];
    if (!b) return;
    b.opacity = opacity;
    for (const m of b.glyphMaterials) m.opacity = (m.userData.baseOpacity as number) * opacity;
    b.material.opacity = opacity;
    // a see-through body must not hide the cords behind it in the depth buffer
    b.material.depthWrite = opacity >= 1;
    // the shader program changes only when the material turns transparent
    // or opaque; opacity and depthWrite are read at each draw.  Rebuilt on
    // every step of the slider, it cost about three frames a step on the
    // large runs (P-3: 281 ms on mk2, 669 ms on r4)
    if (b.material.transparent !== opacity < 1) {
      b.material.transparent = opacity < 1;
      b.material.needsUpdate = true;
    }
    if (b.edges) b.edges.visible = this.showEdges && opacity >= 1;
    this.needsRender = true;
  }

  setEdges(on: boolean): void {
    this.showEdges = on;
    for (const b of this.bodies) if (b.edges) b.edges.visible = on && b.opacity >= 1;
    this.needsRender = true;
  }

  /** Cord `j` drawn: its row's box and its symbol (rung AN.8, the scene's
   *  `draw` and the cords' switch) both leave it on. */
  private cableShown(j: number): boolean {
    return this.cableVisible[j] !== false && shown(this.sym.cords, j);
  }

  /** The symbols' mask (rung AN.8, symbols.ts): every kind laid again at
   *  the frame shown, nothing framed again (the camera is not touched). */
  setSymbols(mask: SymbolMask): void {
    this.sym = mask;
    this.setFrame(this.current);
    this.laySprings(this.current);
    this.layJointSprings(this.current);
    this.layScrews(this.current);
    this.layCouplings(this.current);
    this.layPins(this.current);
    this.layLaws(this.current);
    this.layForces(this.current);
    this.layStops(this.current);
    this.layContacts(this.current);
    this.layLoads(this.current);
    this.needsRender = true;
  }

  setCableVisible(i: number, on: boolean): void {
    this.cableVisible[i] = on;
    this.setFrame(this.current);
  }

  setThickness(f: number): void {
    this.thickness = f;
    this.setFrame(this.current);
  }

  /** Change the section (any of its settings); the plane is placed again. */
  setSection(s: Partial<SectionSettings>): void {
    this.section = { ...this.section, ...s };
    this.updateClip();
  }

  /** Tests only: cut with this plane (world, metres; the half kept is
   *  normal . (x - point) <= 0) whatever the settings say; null: the
   *  settings again. */
  overridePlane(p: Plane | null): void {
    this.override = p;
    this.updateClip();
  }

  /** The section plane, from the settings (section.ts) at the bodies'
   *  poses as drawn, into display coordinates.  The bodies are cut, and
   *  the cords too when asked: by default not, as the cords inside the
   *  bodies are the point of cutting. */
  private updateClip(): void {
    const on = this.override !== null || this.section.mode !== "off";
    this.plane = this.override ?? (this.section.mode === "off" ? null : sectionPlane(this.section, this.sectionBodies, this.posesOf(null), this.sectionCentre()));
    if (on && this.plane) {
      const n = new THREE.Vector3(...this.plane.normal);
      const p = new THREE.Vector3(...this.plane.point);
      this.world.updateMatrixWorld(true);
      // keep the half on the -n side (three.js keeps where n.x + c > 0)
      this.clipPlane.setFromNormalAndCoplanarPoint(n.negate(), p).applyMatrix4(this.world.matrixWorld);
    }
    for (const b of this.bodies) this.applyClip(b);
    this.applyCordClip();
    this.clipGhost();
    this.needsRender = true;
  }

  /** Whether a plane is cutting now. */
  private get cutting(): boolean {
    return this.plane !== null && (this.override !== null || this.section.mode !== "off");
  }

  /** The cords' materials cut too, when the section says so. */
  private applyCordClip(): void {
    const planes = this.cutting && this.section.cutCords ? [this.clipPlane] : [];
    for (const o of [this.cables, this.hair, this.springMesh, this.twistMesh, this.twistLines, this.runnerMesh, this.couplingLines, this.pinLines, this.screwLines, this.jsLines, this.lwLines]) {
      if (!o) continue;
      const m = o.material as THREE.Material;
      if ((m.clippingPlanes?.length ?? 0) !== planes.length) {
        m.clippingPlanes = planes;
        m.needsUpdate = true;
      }
    }
  }

  /** For the tests: whether the cords' materials carry the plane. */
  get cordsCut(): boolean {
    const m = this.cables?.material as THREE.Material | undefined;
    return (m?.clippingPlanes?.length ?? 0) > 0;
  }

  private applyClip(b: BodyView): void {
    const planes = this.cutting ? [this.clipPlane] : [];
    const mats: THREE.Material[] = [b.material, ...b.glyphMaterials];
    if (b.edges) mats.push(b.edges.material as THREE.Material);
    for (const m of mats) {
      // the plane is one object moved in place (its uniforms are read every
      // render); a material is rebuilt only when it gains or loses it - a
      // carried plane moves every frame
      if ((m.clippingPlanes?.length ?? 0) === planes.length && m.clippingPlanes?.[0] === planes[0]) continue;
      m.clippingPlanes = planes;
      m.needsUpdate = true;
    }
  }

  /** Pose the bodies and lay the cables for a frame (null: the scene's
   *  initial poses and the cables' routes as laid). */
  setFrame(f: Frame | null): void {
    this.current = f;
    this.bodies.forEach((b, i) => {
      if (f) {
        b.object.position.fromArray(f.X, 3 * i);
        b.object.quaternion.fromArray(f.Q, 4 * i);
      } else {
        // a scene alone: the mesh is drawn about its com, so its frame is
        // placed at position + R com
        const q = new THREE.Quaternion(...b.info.quaternion);
        b.object.quaternion.copy(q);
        b.object.position.set(...(b.info.com ?? [0, 0, 0])).applyQuaternion(q).add(new THREE.Vector3(...b.info.position));
      }
    });
    this.layCables(f);
    // a plane carried by its body follows the body's pose
    if (this.section.mode !== "off" && this.section.carried) this.updateClip();
    // a ruler's point on a body follows it
    if (this.rulerPoints.some((p) => p.body !== null)) this.drawRuler();
    this.needsRender = true;
  }

  /** The cords' summaries again, the same cords (rung AH.7: "Parts drawn"
   *  as the rule sizes them, partchoices.ts ruleSized, a belt's `width`
   *  set aside), the frame shown laid again; nothing is framed. */
  setCableInfo(cables: CableInfo[]): void {
    if (cables.length !== this.cableInfo.length) return;
    this.cableInfo = cables;
    this.layCables(this.current);
    this.needsRender = true;
  }

  /** Each cord's nodes for laying it as the model has it (rope.ts), in
   *  the summary's cord order (null: drawn through its points); the
   *  frame shown is laid again. */
  setRopeNodes(nodes: (NodeInfo[] | null)[]): void {
    this.ropeNodes = nodes;
    this.layCables(this.current);
    this.needsRender = true;
  }

  /** A body's pose at a frame (null: as the scene places it). */
  private poseAt(f: Frame | null, i: number): BodyPose | null {
    const b = this.bodies[i];
    if (!b) return null;
    const com = b.info.com ?? [0, 0, 0];
    if (f) {
      return {
        X: [f.X[3 * i]!, f.X[3 * i + 1]!, f.X[3 * i + 2]!],
        Q: [f.Q[4 * i]!, f.Q[4 * i + 1]!, f.Q[4 * i + 2]!, f.Q[4 * i + 3]!],
        com,
      };
    }
    const q = new THREE.Quaternion(...b.info.quaternion);
    const x = new THREE.Vector3(...com).applyQuaternion(q).add(new THREE.Vector3(...b.info.position));
    return { X: [x.x, x.y, x.z], Q: b.info.quaternion, com };
  }

  /** The cords of a frame (or a scene alone's, as laid) as ropes: laid
   *  through their wraps, drums and fillets where the scene's nodes say
   *  how (a tendon cord), else through their points. */
  private layRopesAt(f: Frame | null): (Rope | null)[] {
    const inputs: { j: number; inp: LayInput }[] = [];
    const out: (Rope | null)[] = this.cableInfo.map(() => null);
    this.cableInfo.forEach((info, j) => {
      if (!this.cableShown(j)) return;
      const points: ArrayLike<number> = f ? (f.cables[j]?.points ?? []) : (info.route ?? []).flat();
      const tension = f ? (f.cables[j]?.tension ?? null) : null;
      const nodes = this.ropeNodes[j];
      // a run's turns at this frame; a scene alone lays at the lay
      const turns = f ? (f.turns?.[j] ?? null) : null;
      if (!nodes || (f && !turns)) {
        out[j] = straightRope(points, tension);
        return;
      }
      const d = info.diameter ?? 0;
      inputs.push({
        j,
        inp: {
          nodes, diameter: d, points, tension, turns,
          // a belt laid closed (rung AB.7)
          closed: info.closed === true,
          pose: (i) => this.poseAt(f, i),
          chord: d > 0 ? CHORD_FRACTION * (d / 2) : this.size * 1e-5,
        },
      });
    });
    const laid = layRopes(inputs.map((x) => x.inp));
    inputs.forEach((x, k) => (out[x.j] = laid[k]!));
    return out;
  }

  private layCables(f: Frame | null): void {
    this.ropes = this.layRopesAt(f);
    const tubes = this.tubes;
    tubes.clear();
    let n = 0;
    for (const r of this.ropes) if (r) n += r.kind.length;
    if (this.segCable.length < n) {
      const cap = Math.max(1024, 2 * n);
      this.segCable = new Int32Array(cap);
      this.segIndex = new Int32Array(cap);
      this.segEnds = new Float32Array(6 * cap);
    }
    // each segment's colour, two vertices a segment (the hairline's)
    if (this.segColour.length < 6 * n) this.segColour = new Float32Array(6 * Math.max(n, 1024));
    const lp = this.segEnds;
    const lc = this.segColour;
    const route: RGB = [0, 0, 0];
    new THREE.Color(this.palette.route).toArray(route);
    const stored: RGB = [0, 0, 0];
    new THREE.Color(this.palette.stored).toArray(stored);
    const routeOnly = f === null;
    // rung F.7: every tube at its true size (times the width control); the
    // hairline carries the colour where it is under a couple of pixels
    // (updateHairlines).  The pixel at the target sizes the event's sleeve.
    this.pixelM = this.pixelMetres();
    let k = 0;
    this.cordLook = [];
    this.cordSpan = [];
    this.cordBand = [];
    this.cordDrawnColour = [];
    this.ropes.forEach((r, j) => {
      if (!r) return;
      const info = this.cableInfo[j];
      // a cord with no diameter in its scene gets the line only (r0 = 0);
      // rung AH.6: one the scene gives a `width` a band that wide, its
      // diameter (or a share of its width) thick, its width along its
      // path's plane's normal (rope.ts cordSection, bandAcross)
      const sec = cordSection(info?.diameter, info ? decodeDisplay("cable", info).width : null);
      const r0 = cordRadius(sec.radius, this.thickness);
      const band = sec.half === null ? null : { half: cordRadius(sec.half, this.thickness), across: bandAcross(r.points) };
      this.cordR0[j] = r0;
      // one look a cable a frame (rung B.2): its colour from its peak
      // segment tension, slack only when all of it is, the stored
      // colour only for a cable wholly wound; the radius r0 throughout
      const look = cableLook(this.scale, r.tA, r.tB, r.kind, routeOnly);
      this.cordLook[j] = look;
      // by the scene's colour (rung F.9) when the View says so or there is
      // no frame, the route's grey where the scene gives none; by its
      // tension's look otherwise, as before
      // rung AH.7: a colour chosen for its row first
      const use = this.ov("cables", j) ?? cableColour(info?.color, this.cableBy, routeOnly, this.palette);
      const own: RGB | null = use.colour === null ? null : new THREE.Color(use.colour).toArray([0, 0, 0]) as RGB;
      const c = own ?? (look.kind === "route" ? route : look.kind === "stored" ? stored : look.colour);
      this.cordDrawnColour[j] = "#" + new THREE.Color(c[0], c[1], c[2]).getHexString();
      const S = r.kind.length;
      for (let s = 0; s < S; s++) {
        const o = 3 * s;
        for (let q = 0; q < 6; q++) lp[6 * k + q] = r.points[o + q]!;
        for (let q = 0; q < 3; q++) {
          lc[6 * k + q] = c[q]!;
          lc[6 * k + 3 + q] = c[q]!;
        }
        this.segCable[k] = j;
        this.segIndex[k] = s;
        k++;
      }
      this.cordSpan[j] = null;
      this.cordBand[j] = band;
      if (r0 > 0 && tubes.addCable(r.points, c, r0, band) > 0) this.cordSpan[j] = tubes.spans[tubes.spans.length - 1]!;
    });
    this.segCount = k;
    this.hairDirty = true;
    this.uploadTubes();
    this.routeOnly = routeOnly;
    // a cable mesh made anew has no planes yet
    this.applyCordClip();
    // the springs with the cords: the same frame, the same pixel size
    this.laySprings(f);
    // the couplings with them (rung U.7)
    this.layCouplings(f);
    // and the pins and slots (rung W.7)
    this.layPins(f);
    // and the contacts (rung Y.8)
    this.layContacts(f);
    // and the laws (rung Z.7)
    this.layLaws(f);
    // and the force laws (rung AD.7)
    this.layForces(f);
    // and the stops (rung AH.1)
    this.layStops(f);
    // and the loads' arrows (rung AN.11)
    if (this.ldInfo.length) this.layLoads(f);
    // and the screws and joint springs (rung X.7)
    this.layScrews(f);
    // and the joints of more than one coordinate (rung AC.9)
    this.layJoints(f);
    this.layJointSprings(f);
    // the twisted tubes with them (rung J.6), before the event's mark: a
    // sleeve's runners are where its event marks (rung K.8)
    this.layTwists(f);
    // the event's place on its cord, laid with it (rung M.2)
    if (this.eventMark?.cable !== null && this.eventMark?.cable !== undefined) this.layEventMark();
  }

  /** How the cables are coloured (rung F.9): by their tension (a run's
   *  main reading, the default) or by the scene's colours. */
  setCableColouring(by: CableColouring): void {
    if (by === this.cableBy) return;
    this.cableBy = by;
    this.layCables(this.current);
    this.needsRender = true;
  }

  get cableColouring(): CableColouring {
    return this.cableBy;
  }

  /** For the tests (rung F.9): each body's, cable's and spring's colour as
   *  drawn now ("#rrggbb"; a cable's its first segment's, null where it is
   *  not laid), and each body's marks. */
  get drawnColours(): { bodies: string[]; cables: (string | null)[]; springs: (string | null)[]; marks: { edges: string; selection: string; event: string }[] } {
    const hex = (r: number, g: number, b: number): string => "#" + new THREE.Color(r, g, b).getHexString();
    const cables: (string | null)[] = this.cableInfo.map(() => null);
    for (let k = this.segCount - 1; k >= 0; k--) {
      const j = this.segCable[k]!;
      cables[j] = hex(this.segColour[6 * k]!, this.segColour[6 * k + 1]!, this.segColour[6 * k + 2]!);
    }
    return {
      bodies: this.bodies.map((b) => "#" + b.material.color.getHexString()),
      cables,
      springs: this.springInfo.map((_, k) => (this.springVerts[k] ? this.springUse(k).colour : null)),
      marks: this.bodies.map((_, i) => this.marksOf(i)),
    };
  }

  /** For the tests (rung F.9): the selection box's colour as drawn, or null. */
  get selectBoxColour(): string | null {
    return this.selectBox ? "#" + (this.selectBox.material as THREE.LineBasicMaterial).color.getHexString() : null;
  }

  /** The scene's springs to draw (rung E.3, 1.6.0; spring.ts), laid at
   *  the frame shown.  Each coil's size is fixed here (rung F.7, issue
   *  0002): the scene's diameter, wire and turns where `/api/nodes?springs=1
   *  &looks=1` gives them, the viewer's rule for the others (coilSize: a
   *  share of the scene's size, never of the spring's length at the lay).
   *  Nothing is framed again: the springs join the view as drawn. */
  setSprings(list: SpringInfo[]): void {
    this.springInfo = list;
    this.springVisible = list.map(() => true);
    this.springMarked = null;
    this.springCoil = list.map((s) => coilSize(springLooks(s), this.size));
    this.shapeSprings();
    this.laySprings(this.current);
    this.needsRender = true;
  }

  /** Each spring's drawn form and sizes (rung AN.9, spring.ts formSize):
   *  its form, or a coil; a strut's barrel by the rule from its rest
   *  length at the lay, or its ends' distance at the scene's poses where
   *  none is known, so the barrel keeps its length as the ends move. */
  private shapeSprings(): void {
    this.springForm = this.springInfo.map((s, k) => {
      const looks = formLooks(s);
      let hint = s.rest_length;
      if (hint === null || !(hint > 0)) {
        const e = springEnds(s, (i) => this.poseAt(null, i));
        hint = e ? Math.hypot(e[1][0] - e[0][0], e[1][1] - e[0][1], e[1][2] - e[0][2]) : null;
      }
      return formSize(drawnForm(looks, false, s.stiffness), this.springCoil[k]!, looks, false, hint);
    });
  }

  /** Spring `k`'s tube between its ends `e` (spring.ts springTube), or
   *  null where it has no form laid yet. */
  private springShape(k: number, e: [V3, V3]): SpringTube | null {
    const z = this.springForm[k];
    return z ? springTube(e[0], e[1], z) : null;
  }

  /** Every spring's coil at a frame (null: the scene's poses), each end
   *  placed by its body's pose as a node is, into one tube mesh in the
   *  theme's spring colour; the wire at its true diameter times the width
   *  control (rung F.7, camera.ts cordRadius), the hairline along the
   *  coil's centre line where the wire is under a couple of pixels. */
  private laySprings(f: Frame | null): void {
    const t = this.springTubes;
    t.clear();
    // a spring on a body hidden is hidden with it, as the body's glyphs
    // are, and one hidden from its row (rung F.5) is not drawn or picked
    this.springAt = this.springInfo.map((s, k) => (this.springVisible[k] === false || !shown(this.sym.springs, k) ? null : springEnds(s, (i) => (this.bodies[i]?.visible === false ? null : this.poseAt(f, i)))));
    this.springVerts = this.springInfo.map(() => 0);
    if (!this.springInfo.length && !this.springMesh) {
      this.layChosen();
      return;
    }
    // each in the scene's colour where it gives one, the theme's magenta
    // otherwise (rung F.9); the hovered spring (rung F.5: its row or its
    // coil under the pointer) moved away from the background until it is
    // told from its own colour (components.ts, springMarkColour), and the
    // other way where that runs out (a white spring on black)
    const rgb = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    let m = 0;
    this.springSegSpan = this.springInfo.map(() => [0, 0]);
    this.springSpan = this.springInfo.map(() => null);
    this.springAt.forEach((e, k) => {
      const sh = e ? this.springShape(k, e) : null;
      if (!e || !sh) return;
      const c = sh.points;
      const own = this.springUse(k).colour!;
      const col = rgb(k === this.springMarked ? springMarkColour(this.palette, own) : own);
      // each segment at its own radius (rung AN.9: a strut's barrel and rod), the width control's
      // factor on each; a leaf a band its width across
      const radii = sh.radii.map((r) => cordRadius(r, this.thickness));
      const cs = radii.map(() => col);
      this.springVerts[k] = t.add(c, cs, cs, radii, radii, sh.band);
      this.springSpan[k] = this.springVerts[k]! > 0 ? t.spans[t.spans.length - 1]! : null;
      // its centre line for the hairline, a segment between each two points
      const segs = c.length / 3 - 1;
      if (this.springSegR.length < m + segs) {
        const cap = Math.max(1024, 2 * (m + segs));
        const grow = <A extends Float32Array>(a: A, w: number): Float32Array => {
          const b = new Float32Array(cap * w);
          b.set(a.subarray(0, m * w));
          return b;
        };
        this.springSegEnds = grow(this.springSegEnds, 6);
        this.springSegColour = grow(this.springSegColour, 6);
        this.springSegR = grow(this.springSegR, 1);
      }
      for (let q = 0; q < segs; q++) {
        this.springSegEnds.set(c.subarray(3 * q, 3 * q + 6), 6 * (m + q));
        for (let i = 0; i < 3; i++) {
          this.springSegColour[6 * (m + q) + i] = col[i]!;
          this.springSegColour[6 * (m + q) + 3 + i] = col[i]!;
        }
        this.springSegR[m + q] = radii[q] ?? 0;
      }
      this.springSegSpan[k] = [m, segs];
      m += segs;
    });
    this.springSegCount = m;
    this.hairDirty = true;
    if (!this.springMesh || t.grew || this.springMesh.geometry.getAttribute("position").array !== t.position) {
      if (this.springMesh) {
        this.world.remove(this.springMesh);
        this.springMesh.geometry.dispose();
        (this.springMesh.material as THREE.Material).dispose();
      }
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(t.position, 3).setUsage(THREE.DynamicDrawUsage));
      g.setAttribute("normal", new THREE.BufferAttribute(t.normal, 3).setUsage(THREE.DynamicDrawUsage));
      g.setAttribute("color", new THREE.BufferAttribute(t.colour, 3).setUsage(THREE.DynamicDrawUsage));
      g.setIndex(new THREE.BufferAttribute(t.index, 1).setUsage(THREE.DynamicDrawUsage));
      this.springMesh = new THREE.Mesh(g, new THREE.MeshPhongMaterial({ vertexColors: true, side: THREE.DoubleSide }));
      this.springMesh.frustumCulled = false;
      this.world.add(this.springMesh);
    } else {
      const g = this.springMesh.geometry;
      for (const k of ["position", "normal", "color"]) {
        const a = g.getAttribute(k) as THREE.BufferAttribute;
        a.clearUpdateRanges();
        a.addUpdateRange(0, 3 * t.vertices);
        a.needsUpdate = true;
      }
      const ix = g.getIndex()!;
      ix.clearUpdateRanges();
      ix.addUpdateRange(0, t.indices);
      ix.needsUpdate = true;
    }
    this.springMesh.geometry.setDrawRange(0, t.indices);
    this.applyCordClip();
    // the cord or the coil selected (rung F.8), laid with them
    this.layChosen();
  }

  // ---- the couplings (rung U.7, 1.12.0; coupling.ts) ---------------------------

  /** The scene's couplings to draw (`/api/nodes?couplings=1`), in its
   *  order, which is the run's series' (the server refuses a file whose
   *  `meta.couplings` is not the scene's).  Nothing is framed again: the
   *  circles join the view as drawn, as the springs do. */
  setCouplings(list: CouplingInfo[]): void {
    this.couplingInfo = list;
    this.couplingVisible = list.map(() => true);
    this.couplingMarked = null;
    this.couplingChosen = null;
    this.shapeCouplings();
    this.layCouplings(this.current);
    this.needsRender = true;
  }

  /** Each coupling's radii and sides, from the scene's poses (the lay)
   *  and the scene's size (coupling.ts pitchRadii, couplingShape). */
  private shapeCouplings(): void {
    const lay = (i: number): ReturnType<Viewer["poseAt"]> => this.poseAt(null, i);
    // rung AN.10: each drawn as its kind, where the scene places it
    this.couplingKinds = this.couplingInfo.map((c) => drawnKind(c, lay));
    this.couplingPlaced = this.couplingInfo.map((c, k) => placed(c, lay, this.couplingKinds[k]!.kind));
    this.couplingRadii = this.couplingPlaced.map((c, k) => pitchRadii(c, lay, this.size, this.couplingKinds[k]!.kind));
    this.couplingSides = this.couplingPlaced.map((c, k) => couplingShape(c, this.couplingRadii[k]!, lay, this.size, this.couplingKinds[k]!.kind));
    this.couplingCrossed = this.couplingInfo.map((c) => crossedAxes(c, lay));
  }

  /** Whether coupling `k`'s axes cross at the lay (its teeth not drawn;
   *  the tooltip says so, rung AH.5). */
  couplingCrossedOf(k: number): boolean {
    return this.couplingCrossed[k] ?? false;
  }

  /** Coupling `k`'s colour: the scene's where it gives one (rung AH.5),
   *  the palette's brass otherwise (theme.ts couplingColour). */
  private couplingBase(k: number): string {
    return (this.ov("couplings", k) ?? couplingColour(this.palette, this.couplingInfo[k]?.display?.color)).colour!;
  }

  private dropCouplingLines(): void {
    for (const l of [this.couplingLines, this.couplingMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.couplingLines = null;
    this.couplingMarkLines = null;
  }

  /** A screen-space line through `pos` (pairs of world points), at
   *  `width` px, in vertex colours `col` or one colour. */
  private couplingLine(pos: number[], width: number, col: number[] | { colour: string; opacity: number }): LineSegments2 {
    const W = this.container.clientWidth || window.innerWidth;
    const H = this.container.clientHeight || window.innerHeight;
    const g = new LineSegmentsGeometry();
    g.setPositions(pos);
    const one = !Array.isArray(col);
    if (!one) g.setColors(col);
    // over the bodies (no depth test): a pitch circle lies in its gear's
    // own plane, inside the gear's mesh (or a marker), where a depth-tested
    // line is never seen; it is the coupling's schematic, drawn as the
    // marks are, the selected one's mark above it
    const mat = one
      ? new LineMaterial({ linewidth: width, color: new THREE.Color(col.colour).getHex(), transparent: true, opacity: col.opacity, depthTest: false, depthWrite: false, worldUnits: false })
      : new LineMaterial({ linewidth: width, vertexColors: true, depthTest: false, depthWrite: false, worldUnits: false });
    mat.resolution.set(W, H);
    const l = new LineSegments2(g, mat);
    l.frustumCulled = false;
    l.renderOrder = one ? MARK_ORDER : MARK_ORDER - 1;
    if (one) l.userData.mark = true;
    this.world.add(l);
    return l;
  }

  /** Every coupling at a frame (null: the scene's poses): each side's
   *  polylines placed by its body's pose (a side on a hidden body hidden
   *  with it, as a spring's end is), in the palette's brass, the hovered
   *  one in its mark colour (components.ts springMarkColour, the lines'
   *  rule); then the selected one's mark and the event's dot on one. */
  private layCouplings(f: Frame | null): void {
    this.couplingAt = this.couplingInfo.map((_, k) => {
      if (this.couplingVisible[k] === false) return null;
      const lines: V3[][] = [];
      // rung AN.8: each side's symbol (the scene's draw, the default on its body, the switch)
      const [onA, onB] = this.sym.couplings[k] ?? [true, true];
      const info = this.couplingInfo[k];
      for (const side of this.couplingSides[k] ?? []) {
        if (this.bodies[side.body]?.visible === false) continue;
        if (side.body === info?.body_a_index ? !onA : !onB) continue;
        const pose = this.poseAt(f, side.body);
        if (pose) lines.push(...sideAt(side, pose));
      }
      // rung AN.10: a belt's two spans, tangent to both pulleys where they are at the frame,
      // drawn while both pulleys are
      const pc = this.couplingPlaced[k];
      if (this.couplingKinds[k]?.kind === "belt" && pc && onA && onB && this.bodies[pc.body_a_index ?? -1]?.visible !== false && this.bodies[pc.body_b_index ?? -1]?.visible !== false) {
        const pose = (i: number): ReturnType<Viewer["poseAt"]> => this.poseAt(f, i);
        lines.push(...beltAt(pc, this.couplingRadii[k]!, pose, beltCrossed(pc, pose)));
      }
      return lines.length ? lines : null;
    });
    this.dropCouplingLines();
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    this.couplingAt.forEach((ls, k) => {
      if (!ls) return;
      const base = this.couplingBase(k);
      const c = rgbOf(k === this.couplingMarked ? springMarkColour(this.palette, base) : base);
      for (const l of ls)
        for (let i = 0; i + 1 < l.length; i++) {
          pos.push(...l[i]!, ...l[i + 1]!);
          col.push(...c, ...c);
        }
    });
    if (pos.length) this.couplingLines = this.couplingLine(pos, COUPLING_PX, col);
    const k = this.couplingChosen;
    const chosen = k === null ? null : this.couplingAt[k];
    if (chosen && k !== null) {
      const sel = cordMarks(this.palette, this.couplingBase(k), "hairline").selection;
      const mp: number[] = [];
      for (const l of chosen) for (let i = 0; i + 1 < l.length; i++) mp.push(...l[i]!, ...l[i + 1]!);
      this.couplingMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
      this.couplingMarkLines.userData.chosenAs = sel.chosen;
    }
    this.applyCordClip();
    if (this.eventMark?.coupling !== undefined) this.layEventMark();
    this.needsRender = true;
  }

  /** Where coupling `k`'s teeth mesh at the frame shown (the world, m;
   *  coupling.ts meshPoint), or null. */
  private couplingMeshAt(k: number): V3 | null {
    const c = this.couplingPlaced[k];
    const r = this.couplingRadii[k];
    if (!c || !r) return null;
    return meshPoint(c, r, (i) => this.poseAt(this.current, i), this.couplingKinds[k]?.kind ?? null);
  }

  /** The scene's size (its largest extent, m) the rule's sizes are shares
   *  of (rung AN.10: the read-out's sizes, readout.ts sizeWords). */
  sceneSize(): number {
    return this.size;
  }

  /** Force law `k`'s length at the scene's lay (m; 0 not known): a
   *  damper's rule barrel is a share of it (rung AN.10, forcelaw.ts
   *  forceSizeWords). */
  forceLayOf(k: number): number {
    return this.fLay[k] ?? 0;
  }

  /** Coupling `k` as drawn (rung AN.10): its kind and whose, and the
   *  coupling with its pitch points where the scene places its gears (the
   *  read-out's sizes, coupling.ts couplingSizesLine); null where there is
   *  none. */
  couplingDrawnOf(k: number): { kind: KindDrawn; placed: CouplingInfo } | null {
    const kind = this.couplingKinds[k];
    const p = this.couplingPlaced[k];
    return kind && p ? { kind, placed: p } : null;
  }

  /** Coupling `k`'s drawn radii and whose (the tooltip's), or null. */
  couplingRadiiOf(k: number): { a: PitchRadius | null; b: PitchRadius | null } | null {
    return this.couplingRadii[k] ?? null;
  }

  /** Coupling `k` shown or hidden (its row's box in the column). */
  setCouplingVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.couplingInfo.length) return;
    this.couplingVisible[k] = on;
    this.layCouplings(this.current);
  }

  /** Coupling `k` marked as hovered (its row pointed at, or its lines
   *  under the pointer in the view), or none. */
  setCouplingMark(k: number | null): void {
    if (k === this.couplingMarked) return;
    this.couplingMarked = k;
    this.layCouplings(this.current);
  }

  /** The coupling marked as hovered, for the tests. */
  get couplingMark(): number | null {
    return this.couplingMarked;
  }

  /** The coupling selected (selection.ts; null: none), its lines marked in
   *  the selection's colour over everything as a selected cord is
   *  sleeved. */
  setChosenCoupling(k: number | null): void {
    if (k === this.couplingChosen) return;
    this.couplingChosen = k;
    this.layCouplings(this.current);
  }

  /** The coupling nearest the pointer on screen (pick.ts, cordOrSpring):
   *  within the pick's reach (HOVER_PIXELS) of any segment of its drawn
   *  lines plus half their width; of those the pointer is on as drawn,
   *  the one in front.  Its bodies are its ends, as a spring's are, for
   *  pickWinner. */
  pickCoupling(clientX: number, clientY: number): { coupling: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    if (!this.couplingAt.some((a) => a !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const screen = (p: V3): [number, number] | null => {
      const v = new THREE.Vector4(p[0], p[1], p[2], 1).applyMatrix4(m);
      if (v.w <= 0) return null;
      return [((v.x / v.w + 1) / 2) * rect.width, ((1 - v.y / v.w) / 2) * rect.height];
    };
    const depthOf = (p: V3): number => -(dv[2]! * p[0] + dv[6]! * p[1] + dv[10]! * p[2] + dv[14]!);
    const P: [number, number] = [clientX - rect.left, clientY - rect.top];
    const radiusPx = COUPLING_PX / 2;
    const cands: { k: number; offPx: number; radiusPx: number; depth: number }[] = [];
    this.couplingAt.forEach((ls, k) => {
      if (!ls) return;
      let best: { offPx: number; depth: number } | null = null;
      for (const l of ls)
        for (let i = 0; i + 1 < l.length; i++) {
          const A = screen(l[i]!);
          const B = screen(l[i + 1]!);
          if (!A || !B) continue;
          const { t, d } = nearestOnSegment(A, B, P);
          if (best && d >= best.offPx) continue;
          const a = l[i]!;
          const b = l[i + 1]!;
          best = { offPx: d, depth: depthOf([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])]) };
        }
      if (best && best.offPx <= radiusPx + HOVER_PIXELS) cands.push({ k, offPx: best.offPx, radiusPx, depth: best.depth });
    });
    if (!cands.length) return null;
    const chosen = cands[chooseSegment(cands).index]!;
    const c = this.couplingInfo[chosen.k]!;
    const ends = [c.body_a_index, c.body_b_index].filter((i): i is number => i !== null);
    // its drawn half-width at its depth, in display units (a screen-space
    // line is as wide on screen at any depth); `depth` the point's own,
    // `front` the depth it is picked at: in front of all, as it is drawn
    return { coupling: chosen.k, depth: chosen.depth, front: COUPLING_PICK_DEPTH, radius: radiusPx * this.pixelAtDepth(Math.max(chosen.depth, 0)), offPx: chosen.offPx, radiusPx, ends };
  }

  /** For the tests (rung U.7): each coupling as drawn at the frame shown:
   *  its name, its radii and where they came from, its polylines (the
   *  world, m; null: not drawn), where its teeth mesh, its colour, and
   *  the selected one's mark (its colour, opacity and width). */
  couplingsDrawn(): {
    couplings: { name: string; kind: KindDrawn | null; radii: { a: PitchRadius | null; b: PitchRadius | null }; lines: V3[][] | null; mesh: V3 | null; colour: string | null }[];
    mark: { index: number; colour: string; opacity: number; width: number; chosen: string } | null;
    width: number;
  } {
    const ml = this.couplingMarkLines;
    return {
      couplings: this.couplingInfo.map((c, k) => {
        const lines = this.couplingAt[k] ?? null;
        return {
          name: c.name,
          // rung AN.10: what it is drawn as, and whose
          kind: this.couplingKinds[k] ?? null,
          radii: this.couplingRadii[k] ?? { a: null, b: null },
          lines,
          mesh: this.couplingMeshAt(k),
          colour: lines ? (k === this.couplingMarked ? springMarkColour(this.palette, this.couplingBase(k)) : this.couplingBase(k)) : null,
        };
      }),
      mark:
        ml && this.couplingChosen !== null
          ? { index: this.couplingChosen, colour: "#" + ml.material.color.getHexString(), opacity: ml.material.opacity, width: ml.material.linewidth, chosen: ml.userData.chosenAs as string }
          : null,
      width: this.couplingLines?.material.linewidth ?? COUPLING_PX,
    };
  }

  /** Coupling `k`'s drawn points on screen (the popup's anchor, rung L.4's
   *  form for a line): every point of its lines, null where behind the
   *  camera. */
  couplingAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const ls = this.couplingAt[k];
    if (!ls) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const out: ({ x: number; y: number } | null)[] = [];
    for (const l of ls)
      for (const p of l) {
        v.set(p[0], p[1], p[2]).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
        out.push(v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null);
      }
    return out;
  }

  // ---- the screws and the joint springs (rung X.7, 1.14.0; screw.ts, jointspring.ts)

  /** The scene's screws to draw (`/api/nodes?screws=1`, screw.ts screwsOf),
   *  each its pitch line in its body's frame, laid at the frame shown from
   *  its body's pose; nothing is framed again: they join the view as
   *  drawn. */
  setScrews(list: ScrewInfo[]): void {
    this.screwInfo = list;
    this.shapeScrews();
  }

  /** Each screw's helix and spoke in its body's frame at the scene's size
   *  (screw.ts screwRadius, screwTurns, screwHelix, screwSpoke), then laid
   *  at the frame. */
  private shapeScrews(): void {
    this.screwShape = this.screwInfo.map((s) => {
      const { radius } = screwRadius(s, this.size);
      return { helix: screwHelix(s, radius, screwTurns(s.pitch, this.size)), spoke: screwSpoke(s, radius) };
    });
    this.layScrews(this.current);
  }

  private dropScrewLines(): void {
    for (const l of [this.screwLines, this.screwMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.screwLines = null;
    this.screwMarkLines = null;
  }

  /** Every screw at a frame (null: the scene's poses): its helix and spoke
   *  placed by its body's pose (hidden with the body: it is carried by the
   *  body's row), in its body's colour, the hovered body's in its mark
   *  colour (components.ts springMarkColour, the lines' rule), the
   *  selected body's drawn again wider in the selection's colour measured
   *  on it (theme.ts cordMarks), as a selected coupling's lines are. */
  private layScrews(f: Frame | null): void {
    this.dropScrewLines();
    if (!this.screwInfo.length) return;
    const pose = (i: number): ReturnType<Viewer["poseAt"]> => (this.bodies[i]?.visible === false ? null : this.poseAt(f, i));
    this.screwNow = this.screwInfo.map((s, k) => {
      if (!shown(this.sym.screws, k)) return null;
      const p = pose(s.index);
      const sh = this.screwShape[k];
      if (!p || !sh) return null;
      const pts: V3[] = [];
      for (let j = 0; j < sh.helix.length; j += 3) pts.push(endAt([sh.helix[j]!, sh.helix[j + 1]!, sh.helix[j + 2]!], p));
      return { helix: pts, spoke: [endAt(sh.spoke[0], p), endAt(sh.spoke[1], p)] as [V3, V3] };
    });
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    const segs = (at: { helix: V3[]; spoke: [V3, V3] }, out: number[]): void => {
      for (let j = 1; j < at.helix.length; j++) out.push(...at.helix[j - 1]!, ...at.helix[j]!);
      out.push(...at.spoke[0], ...at.spoke[1]);
    };
    this.screwNow.forEach((at, k) => {
      if (!at) return;
      const s = this.screwInfo[k]!;
      // rung AE.5: chosen against its own body, as a joint's mark is
      const m = this.ownLineMarks(s.index);
      const c = rgbOf(s.index === this.hovered ? m.hovered : m.line);
      const n0 = pos.length;
      segs(at, pos);
      for (let j = n0; j < pos.length; j += 3) col.push(...c);
    });
    if (pos.length) this.screwLines = this.couplingLine(pos, COUPLING_PX, col);
    const chosen = this.screwInfo.findIndex((s, k) => s.index === this.selected && this.screwNow[k]);
    if (chosen >= 0) {
      const mp: number[] = [];
      segs(this.screwNow[chosen]!, mp);
      const sel = cordMarks(this.palette, this.screwColour(chosen), "hairline").selection;
      this.screwMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
      this.screwMarkLines.userData.chosenAs = sel.chosen;
    }
    this.applyCordClip();
    this.needsRender = true;
  }

  /** A screw's pitch line's colour: chosen against its body's as drawn
   *  (its kind's or its scene's: theme.ts bodyColour), as a joint's mark
   *  is since rung AE.5 (`ownLineMarks`); before it, the body's colour. */
  private screwColour(k: number): string {
    return this.ownLineMarks(this.screwInfo[k]?.index ?? -1).line;
  }

  /** The screw whose pitch line is nearest the pointer on screen, within
   *  the pick's reach (HOVER_PIXELS) of a chord of it, the one in front
   *  of those; picked in front of everything, as drawn over the bodies
   *  (COUPLING_PICK_DEPTH, `front`).  Its body is its one end. */
  pickScrew(clientX: number, clientY: number): { screw: number; body: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    const lines = this.screwNow.map((at) => (at ? [...at.helix.slice(1).map((p, j) => [at.helix[j]!, p] as [V3, V3]), at.spoke] : null));
    const hit = this.pickLines(lines, clientX, clientY);
    if (!hit) return null;
    const body = this.screwInfo[hit.k]!.index;
    return { screw: hit.k, body, depth: hit.depth, front: COUPLING_PICK_DEPTH, radius: hit.radiusPx * this.pixelAtDepth(Math.max(hit.depth, 0)), offPx: hit.offPx, radiusPx: hit.radiusPx, ends: [body] };
  }

  /** The line nearest the pointer of `lines` (each element's segments in
   *  the world; null: not drawn), within the pick's reach of one segment
   *  (COUPLING_PX / 2 plus HOVER_PIXELS), the one in front of those
   *  (pick.ts chooseSegment). */
  private pickLines(lines: ([V3, V3][] | null)[], clientX: number, clientY: number): { k: number; offPx: number; radiusPx: number; depth: number } | null {
    if (!lines.some((l) => l !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const screen = (p: V3): [number, number] | null => {
      const v = new THREE.Vector4(p[0], p[1], p[2], 1).applyMatrix4(m);
      if (v.w <= 0) return null;
      return [((v.x / v.w + 1) / 2) * rect.width, ((1 - v.y / v.w) / 2) * rect.height];
    };
    const depthOf = (p: V3): number => -(dv[2]! * p[0] + dv[6]! * p[1] + dv[10]! * p[2] + dv[14]!);
    const P: [number, number] = [clientX - rect.left, clientY - rect.top];
    const cands: { k: number; offPx: number; radiusPx: number; depth: number }[] = [];
    lines.forEach((segs, k) => {
      if (!segs) return;
      let best: { offPx: number; depth: number } | null = null;
      for (const [a, b] of segs) {
        const A = screen(a);
        const B = screen(b);
        if (!A || !B) continue;
        const { t, d } = nearestOnSegment(A, B, P);
        if (d <= COUPLING_PX / 2 + HOVER_PIXELS && (!best || d < best.offPx)) best = { offPx: d, depth: depthOf([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]) };
      }
      if (best) cands.push({ k, offPx: best.offPx, radiusPx: COUPLING_PX / 2, depth: best.depth });
    });
    if (!cands.length) return null;
    return cands[chooseSegment(cands).index]!;
  }

  /** The wireframe nearest the pointer of `wires` (each element's blocks,
   *  each block its segments in the world; null: not drawn), by pick.ts
   *  wireHit's rule a block at a time (the reach HOVER_PIXELS + COUPLING_PX
   *  / 2 from outside a block's area over the background, COUPLING_PX / 2
   *  inside it or over a body), the one
   *  in front of those (pick.ts chooseSegment), as pickLines (rung AH.6). */
  private pickWires(wires: ([V3, V3][][] | null)[], clientX: number, clientY: number): { k: number; offPx: number; radiusPx: number; depth: number } | null {
    if (!wires.some((w) => w !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const screen = (p: V3): [number, number] | null => {
      const v = new THREE.Vector4(p[0], p[1], p[2], 1).applyMatrix4(m);
      if (v.w <= 0) return null;
      return [((v.x / v.w + 1) / 2) * rect.width, ((1 - v.y / v.w) / 2) * rect.height];
    };
    const depthOf = (p: V3): number => -(dv[2]! * p[0] + dv[6]! * p[1] + dv[10]! * p[2] + dv[14]!);
    const P: [number, number] = [clientX - rect.left, clientY - rect.top];
    // a body drawn filled under the pointer keeps the area between the
    // edges (pick.ts, the drum's precedent).  Asked only of a wire with an
    // edge within the pick's reach (rung AN.11): the body's ray costs a
    // pointer move most of its time on a large run (r4's load arrow made it
    // 18 ms a move, features.spec F-3's bound 16), and a wire farther than
    // the reach is no hit whether a body is under the pointer or not (the
    // reach inside, the drawn half-width and ON_TUBE_SLACK_PX, is within
    // the reach outside, HOVER_PIXELS more: pick.test.ts holds it)
    const reach = COUPLING_PX / 2 + HOVER_PIXELS;
    let bodyUnder: boolean | null = null;
    const onBody = (): boolean => (bodyUnder ??= this.pickBodyHit(clientX, clientY) !== null);
    const cands: { k: number; offPx: number; radiusPx: number; depth: number }[] = [];
    wires.forEach((blocks, k) => {
      if (!blocks) return;
      let best: { offPx: number; depth: number } | null = null;
      for (const segs of blocks) {
        const on: [[number, number], [number, number]][] = [];
        const world: [V3, V3][] = [];
        for (const [a, b] of segs) {
          const A = screen(a);
          const B = screen(b);
          if (!A || !B) continue;
          on.push([A, B]);
          world.push([a, b]);
        }
        if (!on.some(([A, B]) => nearestOnSegment(A, B, P).d <= reach)) continue;
        const d = wireHit(on, P, reach, COUPLING_PX / 2, onBody());
        if (d === null || (best && d >= best.offPx)) continue;
        // the depth of the nearest edge's nearest point
        let near = 0;
        let nd = Infinity;
        on.forEach(([A, B], j) => {
          const e = nearestOnSegment(A, B, P);
          if (e.d < nd) {
            nd = e.d;
            near = j;
          }
        });
        const [a, b] = world[near]!;
        const t = nearestOnSegment(on[near]![0], on[near]![1], P).t;
        best = { offPx: d, depth: depthOf([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]) };
      }
      if (best) cands.push({ k, offPx: best.offPx, radiusPx: COUPLING_PX / 2, depth: best.depth });
    });
    if (!cands.length) return null;
    return cands[chooseSegment(cands).index]!;
  }

  /** For the tests (rung X.7): each screw as drawn at the frame shown: its
   *  name and body, its helix's first and last points, its spoke (the
   *  world, m; null: not drawn), its point count, radius and turns, its
   *  colour, and whether it is drawn marked as chosen. */
  screwsDrawn(): { name: string; body: number; helix: { first: V3; last: V3; points: number } | null; spoke: [V3, V3] | null; radius: number; turns: number; colour: string; chosen: boolean }[] {
    return this.screwInfo.map((s, k) => {
      const at = this.screwNow[k] ?? null;
      return {
        name: s.name,
        body: s.index,
        helix: at ? { first: at.helix[0]!, last: at.helix[at.helix.length - 1]!, points: at.helix.length } : null,
        spoke: at ? at.spoke : null,
        radius: screwRadius(s, this.size).radius,
        turns: screwTurns(s.pitch, this.size),
        colour: this.screwColour(k),
        chosen: this.screwMarkLines !== null && s.index === this.selected && at !== null,
      };
    });
  }

  // ---- the joints of more than one coordinate (rung AC.9) ----

  /** Each joint's mark at the scene's size (coords.ts jointMark,
   *  jointMarkRadius) in its two bodies' frames, then laid at the frame. */
  private shapeJoints(): void {
    const r = jointMarkRadius(this.size);
    const frameOf = (i: number): { position: V3; quaternion: [number, number, number, number]; com: V3 | null } | null => {
      const b = this.bodies[i]?.info;
      return b ? { position: b.position, quaternion: b.quaternion, com: b.com } : null;
    };
    this.jointShape = this.jointInfo.map((j) => {
      const own = frameOf(j.body);
      if (!own || j.joint.kind === "free") return null;
      return markInFrames(jointMark(own, j.joint, r), own, j.parent >= 0 ? frameOf(j.parent) : null);
    });
    this.layJoints(this.current);
  }

  private dropJointLines(): void {
    for (const l of [this.jointLines, this.jointMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.jointLines = null;
    this.jointMarkLines = null;
  }

  /** Every joint's mark at a frame (null: the scene's poses): its parent's
   *  half by its parent's pose (the world's on the world), its own by its
   *  body's (hidden with the body: it is carried by the body's row), in
   *  its body's colour, the hovered body's in its mark colour, the
   *  selected body's drawn again wider in the selection's colour (a
   *  screw's rule, layScrews). */
  private layJoints(f: Frame | null): void {
    this.dropJointLines();
    if (!this.jointInfo.length) return;
    this.jointNow = this.jointInfo.map((j, k) => {
      const sh = this.jointShape[k];
      // shown and hidden with its body's row (components.ts jointMarkShown)
      if (!sh || !jointMarkShown(j.body, this.bodies.map((b) => b.visible))) return null;
      return layMark(sh, j.parent >= 0 ? this.poseAt(f, j.parent) : null, this.poseAt(f, j.body));
    });
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    this.jointNow.forEach((segs, k) => {
      if (!segs) return;
      const j = this.jointInfo[k]!;
      // rung AE.5: chosen against its own body (theme.ts jointMarkColours)
      const c = rgbOf(j.body === this.hovered ? this.jointHoverColour(k) : this.jointColour(k));
      for (const [a, b] of segs) {
        pos.push(...a, ...b);
        col.push(...c, ...c);
      }
    });
    if (pos.length) this.jointLines = this.couplingLine(pos, COUPLING_PX, col);
    const chosen = this.jointInfo.findIndex((j, k) => j.body === this.selected && this.jointNow[k]);
    if (chosen >= 0) {
      const mp: number[] = [];
      for (const [a, b] of this.jointNow[chosen]!) mp.push(...a, ...b);
      const sel = cordMarks(this.palette, this.jointColour(chosen), "hairline").selection;
      this.jointMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
      this.jointMarkLines.userData.chosenAs = sel.chosen;
    }
    this.applyCordClip();
    this.needsRender = true;
  }

  /** A joint's mark's colours (rung AE.5): chosen against its body's
   *  colour as drawn (theme.ts bodyColour, jointMarkColours), so the mark
   *  shows on its own body in either theme, whatever its kind; before
   *  AE.5 it was the body's colour itself (AC.9's note 3: the gimbal's
   *  cross lost on the olive Platform in the dark theme). */
  private jointMarks(k: number): { line: string; hovered: string } {
    return this.ownLineMarks(this.jointInfo[k]?.body ?? -1);
  }

  /** A joint's mark's colour as drawn (`jointMarks`). */
  private jointColour(k: number): string {
    return this.jointMarks(k).line;
  }

  /** A joint's mark's colour while its body is hovered (`jointMarks`). */
  private jointHoverColour(k: number): string {
    return this.jointMarks(k).hovered;
  }

  /** The colours of a line drawn over its own body `i` (a joint's mark, a
   *  screw's pitch line; rung AE.5): theme.ts jointMarkColours on the
   *  body's colour as drawn; the palette's spring colour for a body that
   *  is not there. */
  private ownLineMarks(i: number): { line: string; hovered: string } {
    const b = this.bodies[i];
    if (!b) return { line: this.palette.spring, hovered: springMarkColour(this.palette) };
    const m = jointMarkColours(this.palette, this.bodyUse(i).colour!);
    return { line: m.line.colour, hovered: m.hovered.colour };
  }

  /** The joint whose mark is nearest the pointer on screen, within the
   *  pick's reach of a chord of it, the one in front of those; picked in
   *  front of everything, as drawn over the bodies (a screw's rule). */
  pickJoint(clientX: number, clientY: number): { joint: number; body: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    const hit = this.pickLines(this.jointNow, clientX, clientY);
    if (!hit) return null;
    const body = this.jointInfo[hit.k]!.body;
    return { joint: hit.k, body, depth: hit.depth, front: COUPLING_PICK_DEPTH, radius: hit.radiusPx * this.pixelAtDepth(Math.max(hit.depth, 0)), offPx: hit.offPx, radiusPx: hit.radiusPx, ends: [body] };
  }

  /** For the tests (rung AC.9): each joint as drawn at the frame shown: its
   *  body, kind, parent (-1: the world), its segments in the world (the
   *  parent's half then its own; null: not drawn), how many are its
   *  parent's, its colour, the mark's radius, and whether it is drawn
   *  marked as chosen. */
  jointsDrawn(): { body: number; kind: string; parent: number; segments: [V3, V3][] | null; parentSegments: number; radius: number; colour: string; chosen: boolean }[] {
    return this.jointInfo.map((j, k) => ({
      body: j.body,
      kind: j.joint.kind,
      parent: j.parent,
      segments: this.jointNow[k] ?? null,
      parentSegments: this.jointShape[k]?.parent.length ?? 0,
      radius: jointMarkRadius(this.size),
      colour: this.jointColour(k),
      chosen: this.jointMarkLines !== null && j.body === this.selected && (this.jointNow[k] ?? null) !== null,
    }));
  }

  /** The scene's joint springs to draw (`/api/nodes?joint_springs=1`,
   *  jointspring.ts jointSpringsOf), each a coil about its joint's axis in
   *  its body's frame; `peaks` gives each one's largest |moment| known
   *  (the store's: its colour's scale), null in a scene alone. */
  setJointSprings(list: JointSpringInfo[], peaks: (() => readonly number[]) | null): void {
    this.jsInfo = list;
    this.jsPeaks = peaks;
    this.jsVisible = list.map(() => true);
    this.jsMarked = null;
    this.jsChosen = null;
    this.shapeJointSprings();
  }

  private shapeJointSprings(): void {
    // rung AN.9: each by its form (jointspring.ts jointSpringSegments), segments in its body's frame
    this.jsForm = this.jsInfo.map((js) => jointFormSize(js, this.size));
    this.jsShape = this.jsInfo.map((js, k) => jointSpringSegments(js, this.jsForm[k]!));
    this.layJointSprings(this.current);
  }

  private dropJointSpringLines(): void {
    for (const l of [this.jsLines, this.jsMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.jsLines = null;
    this.jsMarkLines = null;
  }

  /** A joint spring's colour at frame `f`: on the cords' ramp (the theme's,
   *  tension.ts TensionScale) at |moment| over its largest known, in a run;
   *  its scene colour or the spring magenta in a scene alone or where its
   *  moment is not read. */
  private jointSpringColour(k: number, f: Frame | null): string {
    const js = this.jsInfo[k]!;
    // rung AH.7: a colour chosen for its row first, over its moment's
    const own = this.ov("jointSprings", k);
    if (own) return own.colour!;
    const m = f?.jointSprings?.moment[this.jsSeries(k)];
    const peak = this.jsPeaks?.()[this.jsSeries(k)];
    if (m === undefined || !Number.isFinite(m) || peak === undefined) return springColour(js.color, this.palette).colour!;
    const rgb = new TensionScale(peak, this.palette.ramp, this.palette.slack).colour(Math.abs(m));
    return "#" + new THREE.Color(rgb[0], rgb[1], rgb[2]).getHexString();
  }

  /** A joint spring's index in the run's series (its name in the store's
   *  jointSpringNames, which the server holds to the scene's: PROTOCOL.md),
   *  the scene's index where the names are not known. */
  private jsSeriesNames: readonly string[] | null = null;

  /** The joint springs' names in the run's series (the store's, its
   *  first answer's meta.joint_springs; null: not known yet): each coil
   *  laid again at the frame shown, its colour's scale grown with the
   *  frames come in. */
  setJointSpringSeries(names: readonly string[] | null): void {
    this.jsSeriesNames = names;
    if (this.jsInfo.length) this.layJointSprings(this.current);
  }

  private jsSeries(k: number): number {
    const i = this.jsSeriesNames?.indexOf(this.jsInfo[k]?.name ?? "") ?? -1;
    return i >= 0 ? i : k;
  }

  /** Every joint spring at a frame: its coil placed by its body's pose
   *  (hidden with the body, or by its row), coloured by its moment, the
   *  hovered one in its mark colour, the selected one drawn again wider in
   *  the selection's colour. */
  private layJointSprings(f: Frame | null): void {
    this.dropJointSpringLines();
    if (!this.jsInfo.length) return;
    this.jsNow = this.jsInfo.map((js, k) => {
      if (this.jsVisible[k] === false || !shown(this.sym.jointSprings, k) || js.body_index === null || this.bodies[js.body_index]?.visible === false) return null;
      const p = this.poseAt(f, js.body_index);
      const sh = this.jsShape[k];
      if (!p || !sh) return null;
      const pts: V3[] = [];
      for (let j = 0; j < sh.length; j += 3) pts.push(endAt([sh[j]!, sh[j + 1]!, sh[j + 2]!], p));
      return { coil: pts, centre: endAt(js.point, p), colour: this.jointSpringColour(k, f) };
    });
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    this.jsNow.forEach((at, k) => {
      if (!at) return;
      const c = rgbOf(k === this.jsMarked ? springMarkColour(this.palette, at.colour) : at.colour);
      for (let j = 1; j < at.coil.length; j += 2) {
        pos.push(...at.coil[j - 1]!, ...at.coil[j]!);
        col.push(...c, ...c);
      }
    });
    if (pos.length) this.jsLines = this.couplingLine(pos, COUPLING_PX, col);
    const chosen = this.jsChosen === null ? null : (this.jsNow[this.jsChosen] ?? null);
    if (chosen) {
      const mp: number[] = [];
      for (let j = 1; j < chosen.coil.length; j += 2) mp.push(...chosen.coil[j - 1]!, ...chosen.coil[j]!);
      const sel = cordMarks(this.palette, chosen.colour, "hairline").selection;
      this.jsMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
      this.jsMarkLines.userData.chosenAs = sel.chosen;
    }
    this.applyCordClip();
    if (this.eventMark?.jointSpring !== undefined) this.layEventMark();
    this.needsRender = true;
  }

  /** Joint spring `k` shown or hidden (its row's box in Springs). */
  setJointSpringVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.jsInfo.length) return;
    this.jsVisible[k] = on;
    this.layJointSprings(this.current);
  }

  /** Joint spring `k` marked as hovered (its row, or its coil under the
   *  pointer), or none. */
  setJointSpringMark(k: number | null): void {
    if (k === this.jsMarked) return;
    this.jsMarked = k;
    this.layJointSprings(this.current);
  }

  get jointSpringMark(): number | null {
    return this.jsMarked;
  }

  get jointSpringVisible(): readonly boolean[] {
    return this.jsVisible;
  }

  /** The joint spring selected (null: none), drawn again wider in the
   *  selection's colour as a selected coupling's lines are. */
  setChosenJointSpring(k: number | null): void {
    if (k === this.jsChosen) return;
    this.jsChosen = k;
    this.layJointSprings(this.current);
  }

  /** The joint spring whose coil is nearest the pointer (pickLines' rule),
   *  picked in front of everything as drawn; its body its one end. */
  pickJointSpring(clientX: number, clientY: number): { jointSpring: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    const lines = this.jsNow.map((at) => (at ? at.coil.filter((_, j) => j % 2 === 1).map((p, j) => [at.coil[2 * j]!, p] as [V3, V3]) : null));
    const hit = this.pickLines(lines, clientX, clientY);
    if (!hit) return null;
    const b = this.jsInfo[hit.k]!.body_index;
    return { jointSpring: hit.k, depth: hit.depth, front: COUPLING_PICK_DEPTH, radius: hit.radiusPx * this.pixelAtDepth(Math.max(hit.depth, 0)), offPx: hit.offPx, radiusPx: hit.radiusPx, ends: b === null ? [] : [b] };
  }

  /** For the tests (rung X.7): each joint spring as drawn at the frame
   *  shown: its centre (its joint's point placed by its body's pose), its
   *  coil's first point and point count (null: not drawn), its colour, its
   *  coil's size, and (rung AN.9) its drawn form and its segments' points
   *  (two a segment, in the world); and the selected one's mark. */
  jointSpringsDrawn(): {
    springs: { name: string; centre: V3 | null; first: V3 | null; points: number; colour: string | null; diameter: number; wire: number; turns: number; form: string | null; segments: V3[] }[];
    mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  } {
    const mk = this.jsMarkLines;
    return {
      springs: this.jsInfo.map((js, k) => {
        const at = this.jsNow[k] ?? null;
        const size = jointCoilSize(js, this.size);
        return { name: js.name, centre: at?.centre ?? null, first: at?.coil[0] ?? null, points: at?.coil.length ?? 0, colour: at ? (k === this.jsMarked ? springMarkColour(this.palette, at.colour) : at.colour) : null, diameter: size.diameter, wire: size.wire, turns: size.turns, form: this.jsForm[k]?.form ?? null, segments: at?.coil ?? [] };
      }),
      mark: mk && this.jsChosen !== null ? { index: this.jsChosen, colour: "#" + mk.material.color.getHexString(), opacity: mk.material.opacity, chosen: mk.userData.chosenAs as string } : null,
    };
  }

  /** Joint spring `k`'s coil's points on screen (the popup's anchor):
   *  every few of its points, null where behind the camera. */
  jointSpringAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const at = this.jsNow[k];
    if (!at) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const step = Math.max(1, Math.floor(at.coil.length / 24));
    return at.coil
      .filter((_, j) => j % step === 0)
      .map((p) => {
        v.set(p[0], p[1], p[2]).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
        return v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null;
      });
  }

  // ---- the force laws (rung AD.7, 1.20.0; forcelaw.ts) ---------------------------------

  /** The scene's force laws to draw (`/api/nodes?forces=1&looks=1`,
   *  forcelaw.ts forcesOf) and each one's colour (theme.ts forceLawColour:
   *  its kind's).  Each one's length at the scene's lay is taken now, at
   *  the scene's poses (a damper's cylinder is a share of it).  Nothing is
   *  framed again: they join the view as drawn. */
  setForces(list: ForceInfo[], colours: readonly string[]): void {
    this.dropForceLines();
    this.fInfo = list;
    this.fColours = list.map((_, k) => colours[k] ?? this.palette.spring);
    this.fLay = list.map((f) => {
      const ends = forceEnds(f, (i) => this.poseAt(null, i));
      return ends ? (lineFrame(ends[0], ends[1])?.L ?? 0) : 0;
    });
    this.fVisible = list.map(() => true);
    this.fMarked = null;
    this.fChosen = null;
    this.layForces(this.current);
  }

  /** The force laws' names in the run's series (the store's, its first
   *  answer's meta.forces; null: not known yet): each laid again at the
   *  frame shown with its reading. */
  setForceSeries(names: readonly string[] | null): void {
    this.fSeriesNames = names;
    if (this.fInfo.length) this.layForces(this.current);
  }

  /** A force law's index in the run's series (its name in the store's
   *  forceNames, which the server holds to the scene's: PROTOCOL.md), -1
   *  where the names are not known or do not name it. */
  private fSeries(k: number): number {
    return this.fSeriesNames?.indexOf(this.fInfo[k]?.name ?? "") ?? -1;
  }

  private dropForceLines(): void {
    for (const l of [this.fLines, this.fMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.fLines = null;
    this.fMarkLines = null;
  }

  /** Every force law at a frame (null: the scene's poses): its glyph
   *  between its points placed by their bodies' poses (hidden by its row or
   *  with either body, a spring's ends' rule), in its kind's colour, the
   *  hovered one in its mark colour, the selected one drawn again wider in
   *  the selection's colour (the law's rule); then the event's dot on one. */
  private layForces(f: Frame | null): void {
    this.dropForceLines();
    if (!this.fInfo.length) return;
    const hidden = (i: number | null): boolean => i !== null && this.bodies[i]?.visible === false;
    this.fNow = this.fInfo.map((info, k) => {
      if (this.fVisible[k] === false || !shown(this.sym.forces, k) || info.body_a_index === null || hidden(info.body_a_index) || hidden(info.body_b_index)) return null;
      const ends = forceEnds(info, (i) => this.poseAt(f, i));
      if (!ends) return null;
      const g = forceGlyph(info, ends[0], ends[1], this.size, this.fLay[k] ?? 0);
      const i = this.fSeries(k);
      const force = i >= 0 ? f?.forces?.force[i] : undefined;
      const length = i >= 0 ? f?.forces?.length[i] : undefined;
      return {
        lines: g.lines,
        ends,
        dot: g.dot,
        // rung AH.7: a colour chosen for its row first
        colour: this.ov("forces", k)?.colour ?? this.fColours[k] ?? this.palette.spring,
        force: typeof force === "number" && Number.isFinite(force) ? force : null,
        length: typeof length === "number" && Number.isFinite(length) ? length : null,
      };
    });
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    const segs = (lines: V3[][], out: number[]): void => {
      for (const line of lines) for (let j = 1; j < line.length; j++) out.push(...line[j - 1]!, ...line[j]!);
    };
    this.fNow.forEach((at, k) => {
      if (!at) return;
      const c = rgbOf(k === this.fMarked ? springMarkColour(this.palette, at.colour) : at.colour);
      const n0 = pos.length;
      segs(at.lines, pos);
      for (let j = n0; j < pos.length; j += 3) col.push(...c);
    });
    if (pos.length) this.fLines = this.couplingLine(pos, COUPLING_PX, col);
    const chosen = this.fChosen === null ? null : (this.fNow[this.fChosen] ?? null);
    if (chosen) {
      const mp: number[] = [];
      segs(chosen.lines, mp);
      const sel = cordMarks(this.palette, chosen.colour, "hairline").selection;
      if (mp.length) {
        this.fMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
        this.fMarkLines.userData.chosenAs = sel.chosen;
      }
    }
    this.applyCordClip();
    if (this.eventMark?.force !== undefined) this.layEventMark();
    this.needsRender = true;
  }

  /** Force law `k` shown or hidden (its row's box in Force laws). */
  setForceVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.fInfo.length) return;
    this.fVisible[k] = on;
    this.layForces(this.current);
  }

  /** Each force law shown or hidden, for the tests and the memory. */
  get forceVisible(): readonly boolean[] {
    return this.fVisible;
  }

  /** Force law `k` marked as hovered (its row, or its glyph under the
   *  pointer), or none. */
  setForceMark(k: number | null): void {
    if (k === this.fMarked) return;
    this.fMarked = k;
    this.layForces(this.current);
  }

  get forceMark(): number | null {
    return this.fMarked;
  }

  /** The force law selected (null: none), its glyph drawn again wider in
   *  the selection's colour as a selected law's profile is. */
  setChosenForce(k: number | null): void {
    if (k === this.fChosen) return;
    this.fChosen = k;
    this.layForces(this.current);
  }

  /** The force law whose glyph (or the line between its points: a magnet's
   *  gap may be a pixel) is nearest the pointer (pickLines' rule), picked
   *  in front of everything as drawn; its two bodies its ends. */
  pickForce(clientX: number, clientY: number): { force: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    const lines = this.fNow.map((at) => {
      if (!at) return null;
      const out: [V3, V3][] = [[at.ends[0], at.ends[1]]];
      for (const line of at.lines) for (let j = 1; j < line.length; j++) out.push([line[j - 1]!, line[j]!]);
      return out;
    });
    const hit = this.pickLines(lines, clientX, clientY);
    if (!hit) return null;
    const info = this.fInfo[hit.k]!;
    const ends = [info.body_a_index, info.body_b_index].filter((i): i is number => i !== null);
    return { force: hit.k, depth: hit.depth, front: COUPLING_PICK_DEPTH, radius: hit.radiusPx * this.pixelAtDepth(Math.max(hit.depth, 0)), offPx: hit.offPx, radiusPx: hit.radiusPx, ends };
  }

  /** For the tests (rung AD.7): each force law as drawn at the frame shown:
   *  its glyph's polylines and its two points (the world, m; null: not
   *  drawn), its dot, its colour, the force and length it was drawn for;
   *  and the selected one's mark. */
  forcesDrawn(): {
    forces: { name: string; kind: string; lines: V3[][] | null; ends: [V3, V3] | null; dot: V3 | null; lay: number; size: number; colour: string | null; force: number | null; length: number | null }[];
    mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  } {
    const mk = this.fMarkLines;
    return {
      forces: this.fInfo.map((info, k) => {
        const at = this.fNow[k] ?? null;
        return {
          name: info.name,
          kind: info.kind,
          lines: at ? at.lines : null,
          ends: at ? at.ends : null,
          dot: at ? at.dot : null,
          lay: this.fLay[k] ?? 0,
          size: this.size,
          colour: at ? (k === this.fMarked ? springMarkColour(this.palette, at.colour) : at.colour) : null,
          force: at ? at.force : null,
          length: at ? at.length : null,
        };
      }),
      mark: mk && this.fChosen !== null ? { index: this.fChosen, colour: "#" + mk.material.color.getHexString(), opacity: mk.material.opacity, chosen: mk.userData.chosenAs as string } : null,
    };
  }

  /** Force law `k`'s glyph's points on screen (the popup's anchor): every
   *  few of its points, null where behind the camera. */
  forceAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const at = this.fNow[k];
    if (!at) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const all = [at.dot, ...at.lines.flat()];
    const step = Math.max(1, Math.floor(all.length / 24));
    return all
      .filter((_, j) => j % step === 0)
      .map((p) => {
        v.set(p[0], p[1], p[2]).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
        return v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null;
      });
  }

  /** Force law `k`'s dot at frame `f` (its glyph's, forcelaw.ts
   *  ForceGlyph.dot), drawn or hidden, or null where its bodies are not
   *  placed. */
  private forceDotAt(k: number, f: Frame | null): V3 | null {
    const info = this.fInfo[k];
    if (!info) return null;
    const ends = forceEnds(info, (i) => this.poseAt(f, i));
    return ends ? forceGlyph(info, ends[0], ends[1], this.size, this.fLay[k] ?? 0).dot : null;
  }

  // ---- the stops (rung AH.1, 1.23.0; stop.ts) --------------------------------------------

  /** The scene's stops to draw (`/api/nodes?stops=1`, stop.ts stopsOf), and
   *  each one's largest |force| over the frames loaded (the store's
   *  `stopPeaks`, in the joints' `meta.stops` order; null: a scene alone).
   *  Nothing is framed again: they join the view as drawn. */
  setStops(list: StopInfo[], peaks: (() => readonly number[]) | null): void {
    this.dropStopLines();
    this.stInfo = list;
    this.stPeaks = peaks;
    this.stVisible = list.map(() => true);
    this.stMarked = null;
    this.stChosen = null;
    this.layStops(this.current);
  }

  /** The stops' names in the run's joints series (the store's
   *  `jointsMeta.stops`, which the server holds to the scene's stops:
   *  PROTOCOL.md; null: not known yet, or refused): each laid again at the
   *  frame shown with its force. */
  setStopSeries(names: readonly string[] | null): void {
    this.stSeriesNames = names;
    if (this.stInfo.length) this.layStops(this.current);
    if (this.ldInfo.length) this.layLoads(this.current);
  }

  /** A stop's index in the joints series (its name), -1 where the names are
   *  not known or do not name it. */
  private stSeries(k: number): number {
    return this.stSeriesNames?.indexOf(this.stInfo[k]?.name ?? "") ?? -1;
  }

  private dropStopLines(): void {
    for (const l of [this.stLines, this.stMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.stLines = null;
    this.stMarkLines = null;
  }

  /** A stop's colour at a frame: on the cords' ramp at its force's share
   *  of its peak in a run (stop.ts stopShare, the law's rule), the palette's
   *  route grey where there is no force to show (a scene alone, the joints
   *  not read). */
  private stopColour(k: number, f: Frame | null): { colour: string; force: number | null } {
    const i = this.stSeries(k);
    const raw = i >= 0 ? f?.joints?.force[i] : undefined;
    const force = typeof raw === "number" && Number.isFinite(raw) ? raw : null;
    // rung AH.6: the scene's colour where it gives one (theme.ts stopColour)
    // rung AH.7: a colour chosen for its row before the scene's
    const own = (this.ov("stops", k) ?? stopColourOf(true, this.palette, this.stInfo[k]?.display?.color)).colour;
    if (own !== null) return { colour: own, force };
    const share = stopShare(force, i >= 0 ? this.stPeaks?.()[i] : undefined);
    if (share === null || !this.stPeaks) return { colour: this.palette.route, force };
    const rgb = new TensionScale(1, this.palette.ramp, this.palette.slack).colour(share);
    return { colour: "#" + new THREE.Color(rgb[0], rgb[1], rgb[2]).getHexString(), force };
  }

  /** Every stop at a frame (null: the scene's poses): each face's block
   *  placed by its body's pose (stop.ts stopDrawn; a face on a hidden body
   *  not drawn, both hidden by its row), coloured by its force, the
   *  hovered one in its mark colour, the selected one drawn again wider in
   *  the selection's colour (the force law's rule). */
  private layStops(f: Frame | null): void {
    this.dropStopLines();
    if (!this.stInfo.length) return;
    const pose = (i: number): ReturnType<Viewer["poseAt"]> => (this.bodies[i]?.visible === false ? null : this.poseAt(f, i));
    this.stNow = this.stInfo.map((info, k) => {
      if (this.stVisible[k] === false) return null;
      const drawn = stopDrawn(info, this.size, pose);
      // rung AN.8: each face's block as its symbol says (the scene's draw, the default on its
      // body, the switch)
      const [onA, onB] = this.sym.stops[k] ?? [true, true];
      const d = { a: onA ? drawn.a : null, b: onB ? drawn.b : null };
      if (!d.a && !d.b) return null;
      const lines = [...(d.a?.lines ?? []), ...(d.b?.lines ?? [])];
      // each face's block apart (rung AH.6): the pick's area is a block's
      const blocks = [d.a?.lines, d.b?.lines].filter((l): l is V3[][] => l !== undefined);
      const centres = [d.a?.centre, d.b?.centre].filter((c): c is V3 => c !== undefined);
      return { lines, blocks, centres, ...this.stopColour(k, f) };
    });
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    const segs = (lines: V3[][], out: number[]): void => {
      for (const line of lines) for (let j = 1; j < line.length; j++) out.push(...line[j - 1]!, ...line[j]!);
    };
    this.stNow.forEach((at, k) => {
      if (!at) return;
      const c = rgbOf(k === this.stMarked ? springMarkColour(this.palette, at.colour) : at.colour);
      const n0 = pos.length;
      segs(at.lines, pos);
      for (let j = n0; j < pos.length; j += 3) col.push(...c);
    });
    if (pos.length) {
      this.stLines = this.couplingLine(pos, COUPLING_PX, col);
      this.stLines.renderOrder = STOP_ORDER;
    }
    const chosen = this.stChosen === null ? null : (this.stNow[this.stChosen] ?? null);
    if (chosen) {
      const mp: number[] = [];
      segs(chosen.lines, mp);
      const sel = cordMarks(this.palette, chosen.colour, "hairline").selection;
      if (mp.length) {
        this.stMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
        this.stMarkLines.userData.chosenAs = sel.chosen;
      }
    }
    this.applyCordClip();
    // its event's dot with it (rung AH.1), as the force law's
    if (this.eventMark?.stop !== undefined) this.layEventMark();
    this.needsRender = true;
  }

  /** Stop `k` shown or hidden (its row's box in Stops). */
  setStopVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.stInfo.length) return;
    this.stVisible[k] = on;
    this.layStops(this.current);
  }

  /** Each stop shown or hidden, for the tests and the memory. */
  get stopVisible(): readonly boolean[] {
    return this.stVisible;
  }

  /** Stop `k` marked as hovered (its row, or a block under the pointer), or
   *  none. */
  setStopMark(k: number | null): void {
    if (k === this.stMarked) return;
    this.stMarked = k;
    this.layStops(this.current);
  }

  get stopMark(): number | null {
    return this.stMarked;
  }

  /** The stop selected (null: none), its blocks drawn again wider in the
   *  selection's colour as a selected force law's glyph is. */
  setChosenStop(k: number | null): void {
    if (k === this.stChosen) return;
    this.stChosen = k;
    this.layStops(this.current);
  }

  /** The stop whose blocks' edges are nearest the pointer, picked in front
   *  of everything as drawn; its two bodies its ends.  Since rung AH.6 (the
   *  owner's ruling 3 on AH.1, a part is picked where it is drawn) a block
   *  is a wireframe: its edges are found within the pick's reach from
   *  outside its area over the background and only where drawn inside it
   *  or over a body (pick.ts wireHit), so the body seen through or between
   *  the blocks keeps the area between their edges. */
  pickStop(clientX: number, clientY: number): { stop: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    const blocks = this.stNow.map((at) => {
      if (!at) return null;
      return at.blocks.map((b) => {
        const out: [V3, V3][] = [];
        for (const line of b) for (let j = 1; j < line.length; j++) out.push([line[j - 1]!, line[j]!]);
        return out;
      });
    });
    const hit = this.pickWires(blocks, clientX, clientY);
    if (!hit) return null;
    const info = this.stInfo[hit.k]!;
    const ends = [info.body_a_index, info.body_b_index].filter((i): i is number => i !== null);
    return { stop: hit.k, depth: hit.depth, front: COUPLING_PICK_DEPTH, radius: hit.radiusPx * this.pixelAtDepth(Math.max(hit.depth, 0)), offPx: hit.offPx, radiusPx: hit.radiusPx, ends };
  }

  /** For the tests (rung AH.1): each stop as drawn at the frame shown: its
   *  blocks' polylines and their faces' centres (the world, m; null: not
   *  drawn), its colour and the force it was drawn for; and the selected
   *  one's mark. */
  stopsDrawn(): {
    stops: { name: string; lines: V3[][] | null; centres: V3[] | null; size: number; colour: string | null; force: number | null }[];
    mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  } {
    const mk = this.stMarkLines;
    return {
      stops: this.stInfo.map((info, k) => {
        const at = this.stNow[k] ?? null;
        return {
          name: info.name,
          lines: at ? at.lines : null,
          centres: at ? at.centres : null,
          size: this.size,
          colour: at ? (k === this.stMarked ? springMarkColour(this.palette, at.colour) : at.colour) : null,
          force: at ? at.force : null,
        };
      }),
      mark: mk && this.stChosen !== null ? { index: this.stChosen, colour: "#" + mk.material.color.getHexString(), opacity: mk.material.opacity, chosen: mk.userData.chosenAs as string } : null,
    };
  }

  /** Stop `k`'s blocks' points on screen (the popup's anchor): its faces'
   *  centres and every few of its edges' points, null where behind the
   *  camera. */
  stopAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const at = this.stNow[k];
    if (!at) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const all = [...at.centres, ...at.lines.flat()];
    const step = Math.max(1, Math.floor(all.length / 24));
    return all
      .filter((_, j) => j % step === 0)
      .map((p) => {
        v.set(p[0], p[1], p[2]).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
        return v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null;
      });
  }

  // ---- the loads (rung AN.11, 2.0.0's item 4; loads.ts) -----------------------------------

  /** The scene's loads to draw (`/api/nodes?loads=1`, loads.ts loadsOf)
   *  and the run's largest load they are drawn against (loads.ts peakLoad
   *  over the run's span, main.ts': one number for the arrows and the
   *  words).  Nothing is framed again: they join the view as drawn. */
  setLoads(list: LoadInfo[], peak: number): void {
    this.dropLoadLines();
    this.ldInfo = list;
    this.ldPeak = peak;
    this.ldVisible = list.map(() => true);
    this.ldMarked = null;
    this.ldChosen = null;
    this.layLoads(this.current);
  }

  private dropLoadLines(): void {
    for (const l of [this.ldLines, this.ldMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.ldLines = null;
    this.ldMarkLines = null;
  }

  /** A load's colour: the one chosen for the session in Components (its
   *  row's picker, attempt 4: the loads a section of the colour choices),
   *  else the scene's `color`, else the loads' colour, the corner's gravity
   *  arrow's (the scene's other load). */
  loadColour(k: number): string {
    return this.colourOv?.loads[k] ?? this.ldInfo[k]?.color ?? this.palette.axes.g;
  }

  /** Load `k`'s arrow's points on screen (the popup's anchor): its shaft
   *  from the tail to the tip, LOAD_ANCHOR_POINTS along it; none where it
   *  is not drawn. */
  loadAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const a = this.ldNow[k];
    if (!a) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const out: ({ x: number; y: number } | null)[] = [];
    for (let j = 0; j <= LOAD_ANCHOR_POINTS; j++) {
      const f = j / LOAD_ANCHOR_POINTS;
      v.set(a.tail[0] + f * (a.tip[0] - a.tail[0]), a.tail[1] + f * (a.tip[1] - a.tail[1]), a.tail[2] + f * (a.tip[2] - a.tail[2]))
        .applyMatrix4(this.world.matrixWorld)
        .project(this.drawCamera);
      out.push(v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null);
    }
    return out;
  }

  /** The load selected (null: none), its arrow drawn again wider in the
   *  selection's colour as a chosen stop's blocks are. */
  setChosenLoad(k: number | null): void {
    if (k === this.ldChosen) return;
    this.ldChosen = k;
    this.layLoads(this.current);
  }

  /** The scale every arrow is drawn against (m): the largest load's arrow
   *  (loads.ts loadScale, of the scene's size). */
  get loadScale(): number {
    return loadScale(this.size);
  }

  /** Every load's arrow at a frame (null: the scene's poses, at t = 0): its
   *  point placed by its body's pose (a hidden body's not drawn), its
   *  length its force's share of the run's largest load, the hovered one in
   *  its mark colour; each one hidden by its row or by its symbol. */
  private layLoads(f: Frame | null): void {
    this.dropLoadLines();
    if (!this.ldInfo.length) return;
    const t = f ? f.t : 0;
    const peak = this.ldPeak;
    const scale = this.loadScale;
    const pose = (i: number | null): ReturnType<Viewer["poseAt"]> => (i === null || this.bodies[i]?.visible === false ? null : this.poseAt(f, i));
    this.ldNow = this.ldInfo.map((l, k) => {
      if (this.ldVisible[k] === false || !shown(this.sym.loads, k)) return null;
      return loadArrow(l, t, peak, scale, pose(l.body_index));
    });
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    this.ldNow.forEach((a, k) => {
      if (!a) return;
      const own = this.loadColour(k);
      const c = rgbOf(k === this.ldMarked ? springMarkColour(this.palette, own) : own);
      const n0 = pos.length;
      for (const line of a.lines) for (let j = 1; j < line.length; j++) pos.push(...line[j - 1]!, ...line[j]!);
      for (let j = n0; j < pos.length; j += 3) col.push(...c);
    });
    if (pos.length) {
      this.ldLines = this.couplingLine(pos, COUPLING_PX, col);
      this.ldLines.renderOrder = LOAD_ORDER;
    }
    const chosen = this.ldChosen === null ? null : (this.ldNow[this.ldChosen] ?? null);
    if (chosen && this.ldChosen !== null) {
      const mp: number[] = [];
      for (const line of chosen.lines) for (let j = 1; j < line.length; j++) mp.push(...line[j - 1]!, ...line[j]!);
      const sel = cordMarks(this.palette, this.loadColour(this.ldChosen), "hairline").selection;
      if (mp.length) {
        this.ldMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
        this.ldMarkLines.userData.chosenAs = sel.chosen;
        this.ldMarkLines.renderOrder = LOAD_ORDER;
      }
    }
    this.applyCordClip();
    this.needsRender = true;
  }

  /** Load `k` shown or hidden (its row's box in Loads). */
  setLoadVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.ldInfo.length) return;
    this.ldVisible[k] = on;
    this.layLoads(this.current);
  }

  /** Each load shown or hidden, for the tests and the memory. */
  get loadVisible(): readonly boolean[] {
    return this.ldVisible;
  }

  /** Load `k` marked as hovered (its row, or its arrow under the pointer),
   *  or none. */
  setLoadMark(k: number | null): void {
    if (k === this.ldMarked) return;
    this.ldMarked = k;
    this.layLoads(this.current);
  }

  get loadMark(): number | null {
    return this.ldMarked;
  }

  /** The load whose arrow is nearest the pointer, picked in front of
   *  everything as drawn (its lines as a stop's block's edges, pick.ts
   *  wireHit); its body its end. */
  pickLoad(clientX: number, clientY: number): { load: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    const wires = this.ldNow.map((a) => {
      if (!a) return null;
      const out: [V3, V3][] = [];
      for (const line of a.lines) for (let j = 1; j < line.length; j++) out.push([line[j - 1]!, line[j]!]);
      return [out];
    });
    const hit = this.pickWires(wires, clientX, clientY);
    if (!hit) return null;
    const bi = this.ldInfo[hit.k]?.body_index;
    return { load: hit.k, depth: hit.depth, front: COUPLING_PICK_DEPTH, radius: hit.radiusPx * this.pixelAtDepth(Math.max(hit.depth, 0)), offPx: hit.offPx, radiusPx: hit.radiusPx, ends: bi === null || bi === undefined ? [] : [bi] };
  }

  /** For the tests (rung AN.11): each load as drawn at the frame shown: its
   *  arrow's tip, tail, length and lines (the world, m; null: not drawn),
   *  its colour as drawn, and the scale and peak it was drawn against. */
  loadsDrawn(): {
    loads: { name: string; tip: V3 | null; tail: V3 | null; length: number | null; lines: V3[][] | null; colour: string | null }[];
    scale: number;
    peak: number;
    mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  } {
    const mk = this.ldMarkLines;
    return {
      mark: mk && this.ldChosen !== null ? { index: this.ldChosen, colour: "#" + mk.material.color.getHexString(), opacity: mk.material.opacity, chosen: mk.userData.chosenAs as string } : null,
      loads: this.ldInfo.map((l, k) => {
        const a = this.ldNow[k] ?? null;
        return {
          name: l.name,
          tip: a ? a.tip : null,
          tail: a ? a.tail : null,
          length: a ? a.length : null,
          lines: a ? a.lines : null,
          colour: a ? (k === this.ldMarked ? springMarkColour(this.palette, this.loadColour(k)) : this.loadColour(k)) : null,
        };
      }),
      scale: this.loadScale,
      peak: this.ldPeak,
    };
  }

  // ---- the laws (rung Z.7, 1.16.0; law.ts) ----------------------------------------------

  /** The scene's laws to draw (`/api/nodes?laws=1`, law.ts lawsOf), whether
   *  each one's `body_a` is a slide (its copies move along its axis, not
   *  about it), and each one's largest |force| over the frames loaded (the
   *  store's `lawPeaks`; null: a scene alone).  Nothing is framed again:
   *  they join the view as drawn. */
  setLaws(list: LawInfo[], slideA: readonly boolean[], peaks: (() => readonly number[]) | null): void {
    this.dropLawDrawn();
    this.lwInfo = list;
    this.lwSlideA = list.map((_, k) => slideA[k] === true);
    this.lwPeaks = peaks;
    this.lwVisible = list.map(() => true);
    this.lwMarked = null;
    this.lwChosen = null;
    this.shapeLaws();
  }

  /** The laws' names in the run's series (the store's, its first answer's
   *  meta.laws; null: not known yet): each laid again at the frame shown,
   *  its colour's scale grown with the frames come in. */
  setLawSeries(names: readonly string[] | null): void {
    this.lwSeriesNames = names;
    if (this.lwInfo.length) this.layLaws(this.current);
  }

  /** A law's index in the run's series (its name in the store's lawNames,
   *  which the server holds to the scene's: PROTOCOL.md), -1 where the
   *  names are not known or do not name it. */
  private lwSeries(k: number): number {
    return this.lwSeriesNames?.indexOf(this.lwInfo[k]?.name ?? "") ?? -1;
  }

  /** Each law's profile in body_a's frame (law.ts profileLines: the
   *  server's polyline and its periodic copies) and its follower's ball (a
   *  unit sphere scaled to LAW_POINT_SCENE_FRACTION of the scene, held to
   *  LAW_POINT_MIN_PX on screen, over the bodies), then laid at the frame. */
  private shapeLaws(): void {
    this.dropLawDrawn();
    this.lwShape = this.lwInfo.map((l, k) => profileLines(l, this.lwSlideA[k] === true));
    this.lwBalls = this.lwInfo.map(() => {
      // drawn over the bodies (no depth test): the follower's point lies on
      // its profile, at a surface the bodies may hide (the contact's mark's
      // reason)
      const mesh = new THREE.Mesh(new THREE.SphereGeometry(1, 20, 14), new THREE.MeshBasicMaterial({ color: this.palette.ramp[0] ?? "#ffffff", depthTest: false, depthWrite: false, transparent: true, opacity: 1 }));
      mesh.renderOrder = MARK_ORDER - 1;
      mesh.frustumCulled = false;
      mesh.userData.mark = true;
      const group = new THREE.Group();
      group.visible = false;
      group.add(mesh);
      this.sizeOnScreen(mesh, LAW_POINT_SCENE_FRACTION * this.size, LAW_POINT_MIN_PX, false);
      this.world.add(group);
      return { group, mesh };
    });
    this.layLaws(this.current);
  }

  private dropLawLines(): void {
    for (const l of [this.lwLines, this.lwMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.lwLines = null;
    this.lwMarkLines = null;
  }

  private dropLawDrawn(): void {
    for (const m of this.lwBalls) {
      this.world.remove(m.group);
      this.sized.delete(m.mesh);
      m.mesh.geometry.dispose();
      (m.mesh.material as THREE.Material).dispose();
    }
    this.lwBalls = [];
    this.dropLawLines();
  }

  /** Law `k`'s follower's point in the world at frame `f` (its `point` on
   *  body_b placed by body_b's pose), or null where body_b is not placed. */
  private lawPointAt(k: number, f: Frame | null): V3 | null {
    const l = this.lwInfo[k];
    if (!l || l.body_b_index === null) return null;
    return lawAt([], l, this.poseAt(f, l.body_b_index), this.poseAt(f, l.body_b_index))?.point ?? null;
  }

  /** A law's colour at frame `f`: on the cords' ramp (the theme's,
   *  tension.ts TensionScale) at |force| over its largest known, in a run;
   *  the palette's coupling colour in a scene alone or where its force is
   *  not read (theme.ts lawColour). */
  private lawColour(k: number, f: Frame | null): string {
    // rung AH.7: a colour chosen for its row first, over its force's
    const own = this.ov("laws", k);
    if (own) return own.colour!;
    const i = this.lwSeries(k);
    const force = i >= 0 ? f?.laws?.force[i] : undefined;
    const share = lawForceShare(force, i >= 0 ? this.lwPeaks?.()[i] : undefined);
    if (share === null || !this.lwPeaks) return this.palette.coupling;
    const rgb = new TensionScale(1, this.palette.ramp, this.palette.slack).colour(share);
    return "#" + new THREE.Color(rgb[0], rgb[1], rgb[2]).getHexString();
  }

  /** Every law at a frame (null: the scene's poses): its profile placed by
   *  body_a's pose and its follower's point by body_b's (hidden by its row
   *  or with either body, a spring's ends' rule), coloured by its force,
   *  the hovered one in its mark colour, the selected one drawn again
   *  wider in the selection's colour (the joint spring's rule); the ball
   *  at the follower's point in the profile's colour while closed, the
   *  slack colour while open; then the event's dot on one. */
  private layLaws(f: Frame | null): void {
    this.dropLawLines();
    if (!this.lwInfo.length) return;
    const hidden = (i: number | null): boolean => i === null || this.bodies[i]?.visible === false;
    this.lwNow = this.lwInfo.map((l, k) => {
      if (this.lwVisible[k] === false || hidden(l.body_a_index) || hidden(l.body_b_index)) return null;
      const sh = this.lwShape[k];
      const at = sh ? lawAt(sh, l, this.poseAt(f, l.body_a_index!), this.poseAt(f, l.body_b_index!)) : null;
      if (!at) return null;
      // rung AN.8: the profile and the follower's point as their symbols say
      const [profile, point] = this.sym.laws[k] ?? [true, true];
      if (!profile && !point) return null;
      const i = this.lwSeries(k);
      const force = i >= 0 ? f?.laws?.force[i] : undefined;
      const gap = i >= 0 ? f?.laws?.gap[i] : undefined;
      return {
        lines: profile ? at.lines : [],
        point: at.point,
        pointShown: point,
        colour: this.lawColour(k, f),
        open: lawIsOpen(gap),
        force: typeof force === "number" && Number.isFinite(force) ? force : null,
        gap: typeof gap === "number" && Number.isFinite(gap) ? gap : null,
      };
    });
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    const segs = (lines: V3[][], out: number[]): void => {
      for (const line of lines) for (let j = 1; j < line.length; j++) out.push(...line[j - 1]!, ...line[j]!);
    };
    this.lwNow.forEach((at, k) => {
      if (!at) return;
      const c = rgbOf(k === this.lwMarked ? springMarkColour(this.palette, at.colour) : at.colour);
      const n0 = pos.length;
      segs(at.lines, pos);
      for (let j = n0; j < pos.length; j += 3) col.push(...c);
    });
    if (pos.length) this.lwLines = this.couplingLine(pos, COUPLING_PX, col);
    const chosen = this.lwChosen === null ? null : (this.lwNow[this.lwChosen] ?? null);
    if (chosen) {
      const mp: number[] = [];
      segs(chosen.lines, mp);
      const sel = cordMarks(this.palette, chosen.colour, "hairline").selection;
      if (mp.length) {
        this.lwMarkLines = this.couplingLine(mp, COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
        this.lwMarkLines.userData.chosenAs = sel.chosen;
      }
    }
    this.lwBalls.forEach((m, k) => {
      const at = this.lwNow[k];
      if (!at || !at.pointShown) {
        m.group.visible = false;
        return;
      }
      // rung AN.10: the scene's `size` across where it gives one, else the rule's
      // (LAW_POINT_SCENE_FRACTION of the scene in radius: law.ts lawMarkSize)
      const r = lawMarkSize(this.lwInfo[k] ?? {}, this.size).value / 2;
      const base = at.open ? this.palette.slack : at.colour;
      (m.mesh.material as THREE.MeshBasicMaterial).color.set(k === this.lwMarked ? springMarkColour(this.palette, base) : base);
      m.group.position.set(...at.point);
      m.group.scale.setScalar(r);
      m.mesh.userData.r = r;
      m.group.visible = true;
      m.group.updateMatrixWorld(true);
    });
    this.updateSized();
    this.applyCordClip();
    if (this.eventMark?.law !== undefined) this.layEventMark();
    this.needsRender = true;
  }

  /** Law `k` shown or hidden (its row's box in Laws). */
  setLawVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.lwInfo.length) return;
    this.lwVisible[k] = on;
    this.layLaws(this.current);
  }

  /** Each law shown or hidden, for the tests and the memory. */
  get lawVisible(): readonly boolean[] {
    return this.lwVisible;
  }

  /** Law `k` marked as hovered (its row, or its profile or point under the
   *  pointer), or none. */
  setLawMark(k: number | null): void {
    if (k === this.lwMarked) return;
    this.lwMarked = k;
    this.layLaws(this.current);
  }

  get lawMark(): number | null {
    return this.lwMarked;
  }

  /** The law selected (null: none), its profile drawn again wider in the
   *  selection's colour as a selected joint spring's coil is. */
  setChosenLaw(k: number | null): void {
    if (k === this.lwChosen) return;
    this.lwChosen = k;
    this.layLaws(this.current);
  }

  /** The law whose profile or follower's point is nearest the pointer
   *  (pickLines' rule, the point a segment of no length), picked in front
   *  of everything as drawn; its two bodies its ends. */
  pickLaw(clientX: number, clientY: number): { law: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    const lines = this.lwNow.map((at) => {
      if (!at) return null;
      const out: [V3, V3][] = at.pointShown ? [[at.point, at.point]] : [];
      for (const line of at.lines) for (let j = 1; j < line.length; j++) out.push([line[j - 1]!, line[j]!]);
      return out;
    });
    const hit = this.pickLines(lines, clientX, clientY);
    if (!hit) return null;
    const l = this.lwInfo[hit.k]!;
    const ends = [l.body_a_index, l.body_b_index].filter((i): i is number => i !== null);
    return { law: hit.k, depth: hit.depth, front: COUPLING_PICK_DEPTH, radius: hit.radiusPx * this.pixelAtDepth(Math.max(hit.depth, 0)), offPx: hit.offPx, radiusPx: hit.radiusPx, ends };
  }

  /** For the tests (rung Z.7): each law as drawn at the frame shown: its
   *  profile's polylines (the world, m; null: not drawn), its follower's
   *  point, its colour and its ball's and (rung AN.10) its ball's radius
   *  in the world before the screen's least, whether it is open, the force
   *  and gap it was drawn for; and the selected one's mark. */
  lawsDrawn(): {
    laws: { name: string; lines: V3[][] | null; point: V3 | null; colour: string | null; ball: string | null; radius: number | null; open: boolean | null; force: number | null; gap: number | null }[];
    mark: { index: number; colour: string; opacity: number; chosen: string } | null;
  } {
    const mk = this.lwMarkLines;
    return {
      laws: this.lwInfo.map((l, k) => {
        const at = this.lwNow[k] ?? null;
        const ball = this.lwBalls[k];
        return {
          name: l.name,
          lines: at ? at.lines : null,
          point: at?.pointShown ? at.point : null,
          colour: at ? (k === this.lwMarked ? springMarkColour(this.palette, at.colour) : at.colour) : null,
          ball: at && ball ? "#" + (ball.mesh.material as THREE.MeshBasicMaterial).color.getHexString() : null,
          radius: at?.pointShown && ball ? (ball.mesh.userData.r as number) : null,
          open: at ? at.open : null,
          force: at ? at.force : null,
          gap: at ? at.gap : null,
        };
      }),
      mark: mk && this.lwChosen !== null ? { index: this.lwChosen, colour: "#" + mk.material.color.getHexString(), opacity: mk.material.opacity, chosen: mk.userData.chosenAs as string } : null,
    };
  }

  /** Law `k`'s profile's points on screen and its follower's point (the
   *  popup's anchor): every few of its points, null where behind the
   *  camera. */
  lawAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const at = this.lwNow[k];
    if (!at) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const all = [at.point, ...at.lines.flat()];
    const step = Math.max(1, Math.floor(all.length / 24));
    return all
      .filter((_, j) => j % step === 0)
      .map((p) => {
        v.set(p[0], p[1], p[2]).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
        return v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null;
      });
  }

  // ---- the contacts (rung Y.8, 1.15.0; contact.ts) --------------------------------

  /** The scene's contacts to draw (`/api/nodes?contacts=1`, contact.ts
   *  contactsOf), and each one's largest normal force over the frames
   *  loaded (the store's `contactPeaks`; null: a scene alone).  Nothing is
   *  framed again: they join the view as drawn. */
  setContacts(list: ContactInfo[], peaks: (() => readonly number[]) | null): void {
    this.dropContactDrawn();
    this.ctInfo = list;
    this.ctPeaks = peaks;
    this.ctVisible = list.map(() => true);
    this.ctMarked = null;
    this.ctChosen = null;
    this.shapeContacts();
  }

  /** The contacts' names in the run's series (the store's, its first
   *  answer's meta.contacts; null: not known yet): each mark laid again at
   *  the frame shown, its scale grown with the frames come in. */
  setContactSeries(names: readonly string[] | null): void {
    this.ctSeriesNames = names;
    if (this.ctInfo.length) this.layContacts(this.current);
  }

  /** A contact's index in the run's series (its name in the store's
   *  contactNames, which the server holds to the scene's: PROTOCOL.md), -1
   *  where the names are not known or do not name it. */
  private ctSeries(k: number): number {
    return this.ctSeriesNames?.indexOf(this.ctInfo[k]?.name ?? "") ?? -1;
  }

  /** Each contact's mark (a unit sphere, over the bodies) and its patches'
   *  outlines in their bodies' frames (contact.ts guideOutline), then laid
   *  at the frame. */
  private shapeContacts(): void {
    this.dropContactDrawn();
    const reach = CONTACT_REACH_SCENE_FRACTION * (this.size > 0 ? this.size : 1);
    this.ctShape = this.ctInfo.map((c) => ({ a: c.guide_a ? guideOutline(c.guide_a, reach) : [], b: c.guide_b ? guideOutline(c.guide_b, reach) : [] }));
    const mark = (colour: string, opacity: number, order: number, px: number): { group: THREE.Group; mesh: THREE.Mesh } => {
      // drawn over the bodies (no depth test): a contact point lies on two
      // bodies' surfaces, where a depth-tested mark is half hidden (the
      // pin's reason)
      const mesh = new THREE.Mesh(new THREE.SphereGeometry(1, 20, 14), new THREE.MeshBasicMaterial({ color: colour, depthTest: false, depthWrite: false, transparent: true, opacity }));
      mesh.renderOrder = order;
      mesh.frustumCulled = false;
      mesh.userData.mark = true;
      const group = new THREE.Group();
      group.visible = false;
      group.add(mesh);
      this.sizeOnScreen(mesh, CONTACT_MARK_SCENE_FRACTION * this.size, px, false);
      this.world.add(group);
      return { group, mesh };
    };
    this.ctMarks = this.ctInfo.map(() => mark(this.palette.ramp[0] ?? "#ffffff", 1, MARK_ORDER - 1, CONTACT_MIN_PX));
    const sel = cordMarks(this.palette, this.palette.ramp[this.palette.ramp.length - 1] ?? "#ffffff", "tube").selection;
    this.ctMarkMesh = mark(sel.colour, sel.opacity, MARK_ORDER, CONTACT_MIN_PX * CONTACT_MARK_RADII);
    this.ctMarkMesh.mesh.userData.chosenAs = sel.chosen;
    this.layContacts(this.current);
  }

  private dropContactDrawn(): void {
    for (const m of [...this.ctMarks, this.ctMarkMesh]) {
      if (!m) continue;
      this.world.remove(m.group);
      this.sized.delete(m.mesh);
      m.mesh.geometry.dispose();
      (m.mesh.material as THREE.Material).dispose();
    }
    this.ctMarks = [];
    this.ctMarkMesh = null;
    this.dropContactLines();
  }

  private dropContactLines(): void {
    if (this.ctLines) {
      this.world.remove(this.ctLines);
      this.ctLines.geometry.dispose();
      this.ctLines.material.dispose();
    }
    this.ctLines = null;
  }

  /** A mark onto a place: its centre and its radius (m); the sphere's
   *  least size on screen held by updateSized against that radius. */
  private placeContactMark(m: { group: THREE.Group; mesh: THREE.Mesh }, point: V3, radius: number): void {
    m.group.position.set(...point);
    m.group.scale.setScalar(radius);
    m.mesh.userData.r = radius;
    m.group.visible = true;
    m.group.updateMatrixWorld(true);
  }

  /** Every contact at a frame (null: a scene alone, none drawn): a closed
   *  one's mark at its point (the run's), its radius and colour its normal
   *  force over its largest (contact.ts markRadius, the ramp's colour at
   *  the same share), hidden by its row or with either of its bodies (a
   *  spring's ends' rule); the hovered one in its mark colour; the
   *  selected one's mark; the hovered and the selected one's two patches
   *  outlined, placed by their bodies' poses; then the event's dot on
   *  one. */
  private layContacts(f: Frame | null): void {
    if (!this.ctInfo.length) return;
    const hidden = (i: number | null): boolean => i === null || this.bodies[i]?.visible === false;
    this.ctNow = this.ctInfo.map((c, k) => {
      if (this.ctVisible[k] === false || !shown(this.sym.contacts, k) || hidden(c.body_a_index) || hidden(c.body_b_index)) return null;
      const i = this.ctSeries(k);
      const fc = f?.contacts;
      if (!fc || i < 0) return null;
      const normal = fc.normal[i];
      const point = fc.point[i];
      const peak = this.ctPeaks?.()[i];
      // rung AN.10: the scene's `size` across at its largest force, where it gives one
      const r = markRadius(this.size, normal, peak, c.sizes?.size ?? null);
      if (r === null || !point || !point.every(Number.isFinite)) return null;
      const share = forceShare(normal, peak) ?? 1;
      // rung AH.6: the scene's colour where it gives one (contact.ts
      // markColour), the ramp at its share otherwise; its size its force's
      const ramp = (x: number): string => {
        const rgb = new TensionScale(1, this.palette.ramp, this.palette.slack).colour(x);
        return "#" + new THREE.Color(rgb[0], rgb[1], rgb[2]).getHexString();
      };
      // rung AH.7: a colour chosen for its row first
      return { point, radius: r, colour: this.ov("contacts", k)?.colour ?? markColour(c, share, ramp), normal: normal! };
    });
    this.ctMarks.forEach((m, k) => {
      const at = this.ctNow[k];
      if (!at) {
        m.group.visible = false;
        return;
      }
      (m.mesh.material as THREE.MeshBasicMaterial).color.set(k === this.ctMarked ? springMarkColour(this.palette, at.colour) : at.colour);
      this.placeContactMark(m, at.point, at.radius);
    });
    const chosen = this.ctChosen === null ? null : (this.ctNow[this.ctChosen] ?? null);
    if (this.ctMarkMesh) {
      if (chosen) {
        const sel = cordMarks(this.palette, chosen.colour, "tube").selection;
        (this.ctMarkMesh.mesh.material as THREE.MeshBasicMaterial).color.set(sel.colour);
        this.ctMarkMesh.mesh.userData.chosenAs = sel.chosen;
        this.placeContactMark(this.ctMarkMesh, chosen.point, CONTACT_MARK_RADII * chosen.radius);
      } else this.ctMarkMesh.group.visible = false;
    }
    // the outlines of the hovered and the selected contact's patches (open
    // or closed: the pair is the scene's), one screen-space line
    this.dropContactLines();
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    const outlined = [...new Set([this.ctMarked, this.ctChosen].filter((k): k is number => k !== null))];
    for (const k of outlined) {
      const c = this.ctInfo[k];
      const sh = this.ctShape[k];
      if (!c || !sh || this.ctVisible[k] === false || !shown(this.sym.contacts, k)) continue;
      const base = this.ctNow[k]?.colour ?? this.palette.ramp[this.palette.ramp.length - 1] ?? "#ffffff";
      const rgb = rgbOf(k === this.ctChosen ? cordMarks(this.palette, base, "hairline").selection.colour : springMarkColour(this.palette, base));
      for (const [lines, bi] of [
        [sh.a, c.body_a_index],
        [sh.b, c.body_b_index],
      ] as const) {
        if (hidden(bi)) continue;
        const p = this.poseAt(f, bi!);
        if (!p) continue;
        for (const line of lines)
          for (let j = 1; j < line.length; j++) {
            pos.push(...endAt(line[j - 1]!, p), ...endAt(line[j]!, p));
            col.push(...rgb, ...rgb);
          }
      }
    }
    if (pos.length) this.ctLines = this.couplingLine(pos, COUPLING_PX, col);
    this.updateSized();
    this.applyCordClip();
    if (this.eventMark?.contact !== undefined) this.layEventMark();
    this.needsRender = true;
  }

  /** Contact `k` shown or hidden (its row's box in the column). */
  setContactVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.ctInfo.length) return;
    this.ctVisible[k] = on;
    this.layContacts(this.current);
  }

  /** Each contact shown or hidden, for the tests and the memory. */
  get contactVisible(): readonly boolean[] {
    return this.ctVisible;
  }

  /** Contact `k` marked as hovered (its row pointed at, or its mark under
   *  the pointer in the view), or none: its mark in its mark colour, its
   *  patches outlined. */
  setContactMark(k: number | null): void {
    if (k === this.ctMarked) return;
    this.ctMarked = k;
    this.layContacts(this.current);
  }

  /** The contact marked as hovered, for the tests. */
  get contactMark(): number | null {
    return this.ctMarked;
  }

  /** The contact selected (selection.ts; null: none): a see-through disc
   *  about its mark in the selection's colour, and its patches outlined. */
  setChosenContact(k: number | null): void {
    if (k === this.ctChosen) return;
    this.ctChosen = k;
    this.layContacts(this.current);
  }

  /** A contact's mark's drawn radius now (m): its radius at the frame
   *  times its sphere's scale (the least size on screen applied). */
  private contactDrawnRadius(k: number): number {
    const at = this.ctNow[k];
    const m = this.ctMarks[k];
    return at && m ? at.radius * (m.mesh.scale.x || 1) : 0;
  }

  /** The contact whose mark is nearest the pointer on screen, within the
   *  pick's reach (HOVER_PIXELS) of its drawn disc; of those the pointer
   *  is on as drawn, the one in front.  Its bodies are its ends, as a
   *  spring's are, for pickWinner; it is picked in front of everything, as
   *  drawn (COUPLING_PICK_DEPTH, `front`). */
  pickContact(clientX: number, clientY: number): { contact: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    if (!this.ctNow.some((a) => a !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const P: [number, number] = [clientX - rect.left, clientY - rect.top];
    const cands: { k: number; offPx: number; radiusPx: number; depth: number }[] = [];
    this.ctNow.forEach((at, k) => {
      if (!at) return;
      const v = new THREE.Vector4(at.point[0], at.point[1], at.point[2], 1).applyMatrix4(m);
      if (v.w <= 0) return;
      const sx = ((v.x / v.w + 1) / 2) * rect.width;
      const sy = ((1 - v.y / v.w) / 2) * rect.height;
      const depth = -(dv[2]! * at.point[0] + dv[6]! * at.point[1] + dv[10]! * at.point[2] + dv[14]!);
      const rpx = (this.contactDrawnRadius(k) * (this.root.scale.x || 1)) / this.pixelAtDepth(Math.max(depth, 0));
      const d = Math.hypot(sx - P[0], sy - P[1]);
      if (d <= rpx + HOVER_PIXELS) cands.push({ k, offPx: Math.max(0, d - rpx), radiusPx: rpx, depth });
    });
    if (!cands.length) return null;
    const chosen = cands[chooseSegment(cands).index]!;
    const c = this.ctInfo[chosen.k]!;
    const ends = [c.body_a_index, c.body_b_index].filter((i): i is number => i !== null);
    return { contact: chosen.k, depth: chosen.depth, front: COUPLING_PICK_DEPTH, radius: chosen.radiusPx * this.pixelAtDepth(Math.max(chosen.depth, 0)), offPx: chosen.offPx, radiusPx: chosen.radiusPx, ends };
  }

  /** For the tests (rung Y.8): each contact as drawn at the frame shown:
   *  its name, its mark's centre (the world, m; null: not drawn), its
   *  radius at the frame (m, before the least size on screen) and as
   *  drawn, its colour, the normal force it was drawn for; the outlines'
   *  segment count and points (the world); and the selected one's mark. */
  contactsDrawn(): {
    contacts: { name: string; centre: V3 | null; radius: number | null; drawnRadius: number; colour: string | null; normal: number | null }[];
    outline: { segments: number; points: V3[] };
    mark: { index: number; colour: string; opacity: number; radius: number; chosen: string; centre: V3 } | null;
  } {
    const mk = this.ctMarkMesh;
    const chosen = this.ctChosen === null ? null : this.ctNow[this.ctChosen];
    const pts: V3[] = [];
    const arr = this.ctLines?.geometry.attributes.instanceStart?.array;
    if (arr) for (let j = 0; j + 2 < arr.length; j += 3) pts.push([arr[j]!, arr[j + 1]!, arr[j + 2]!]);
    return {
      contacts: this.ctInfo.map((c, k) => {
        const at = this.ctNow[k] ?? null;
        return {
          name: c.name,
          centre: at ? at.point : null,
          radius: at ? at.radius : null,
          drawnRadius: this.contactDrawnRadius(k),
          colour: at ? "#" + (this.ctMarks[k]!.mesh.material as THREE.MeshBasicMaterial).color.getHexString() : null,
          normal: at ? at.normal : null,
        };
      }),
      outline: { segments: pts.length / 2, points: pts },
      mark:
        mk && mk.group.visible && chosen && this.ctChosen !== null
          ? { index: this.ctChosen, colour: "#" + (mk.mesh.material as THREE.MeshBasicMaterial).color.getHexString(), opacity: (mk.mesh.material as THREE.MeshBasicMaterial).opacity, radius: CONTACT_MARK_RADII * chosen.radius * mk.mesh.scale.x, chosen: mk.mesh.userData.chosenAs as string, centre: chosen.point }
          : null,
    };
  }

  /** Contact `k`'s mark's centre and its edge on screen (the popup's
   *  anchor, rung L.4's form): its centre and four points round it, null
   *  where behind the camera; none where it is not drawn. */
  contactAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const at = this.ctNow[k];
    if (!at) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const d = this.contactDrawnRadius(k);
    const pts: V3[] = [at.point, [at.point[0] + d, at.point[1], at.point[2]], [at.point[0] - d, at.point[1], at.point[2]], [at.point[0], at.point[1] + d, at.point[2]], [at.point[0], at.point[1] - d, at.point[2]]];
    return pts.map((p) => {
      v.set(p[0], p[1], p[2]).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
      return v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null;
    });
  }

  // ---- the pins and slots (rung W.7, 1.13.0; pin.ts) ------------------------------

  /** The scene's pins and slots to draw (`/api/nodes?pins=1`, pin.ts
   *  pinsOf: the pins then the slots), in the order of the run's series
   *  (the server refuses a file whose `meta.pins` or `meta.slots` is not
   *  the scene's).  Nothing is framed again: they join the view as drawn. */
  setPins(list: PinInfo[]): void {
    this.dropPinDrawn();
    this.pinInfo = list;
    this.pinVisible = list.map(() => true);
    this.pinMarked = null;
    this.pinChosen = null;
    this.shapePins();
  }

  /** Each pin's mesh at its size (the scene's `diameter`, rung AH.5, or
   *  the viewer's share of the scene) and each slot's line, or its walls,
   *  in its body_b's frame (pin.ts pinSizeOf, slotLine, slotLines), then
   *  laid at the frame. */
  private shapePins(): void {
    this.dropPinDrawn();
    const lay = (i: number): ReturnType<Viewer["poseAt"]> => this.poseAt(null, i);
    this.pinSlot = this.pinInfo.map((p) => slotLine(p, lay, this.size));
    this.pinWalls = this.pinInfo.map((p) => {
      const w = slotLines(p, lay, this.size);
      return w && w.length === 2 ? w : null;
    });
    this.pinMeshes = this.pinInfo.map((p) => {
      const { diameter, length } = pinSizeOf(p, this.size);
      return this.pinMesh(diameter / 2, length, this.palette.pin, 1, MARK_ORDER - 1, PIN_MIN_PX);
    });
    // rung AH.7: each pin's own colour (a session's, else the palette's),
    // set as it is laid
    this.layPins(this.current);
  }

  /** A pin's cylinder (radius `r`, length `len`, m) along y, turned onto
   *  the pin's axis each frame; drawn over the bodies (no depth test): a
   *  pin lies inside the two links' meshes at the joint, where a
   *  depth-tested pin is never seen, as a coupling's pitch circle lies
   *  inside its gear (rung U.7). */
  private pinMesh(r: number, len: number, colour: string, opacity: number, order: number, px: number): THREE.Mesh {
    const m = new THREE.Mesh(new THREE.CylinderGeometry(r, r, len, 24, 1), new THREE.MeshBasicMaterial({ color: colour, depthTest: false, depthWrite: false, transparent: true, opacity }));
    m.renderOrder = order;
    m.frustumCulled = false;
    m.visible = false;
    m.userData.mark = true;
    this.sizeOnScreen(m, r, px, false);
    this.world.add(m);
    return m;
  }

  /** The selection's mark made for pin `k`'s size (each pin its own since
   *  rung AH.5, a scene's `diameter`): PIN_MARK_RADII times the pin, and
   *  its least size on screen the pin's times PIN_MARK_RADII, so a pin held
   *  at its least size zoomed out is still marked round it.  Made again
   *  only when the size changes. */
  private pinMarkFor(k: number): THREE.Mesh | null {
    const p = this.pinInfo[k];
    if (!p) return null;
    const { diameter, length } = pinSizeOf(p, this.size);
    const m = this.pinMarkMesh;
    if (m && m.userData.diameter === diameter) return m;
    if (m) {
      this.world.remove(m);
      this.sized.delete(m);
      m.geometry.dispose();
      (m.material as THREE.Material).dispose();
    }
    const sel = cordMarks(this.palette, this.palette.pin, "tube").selection;
    const mk = this.pinMesh((PIN_MARK_RADII * diameter) / 2, PIN_MARK_RADII * length, sel.colour, sel.opacity, MARK_ORDER, PIN_MIN_PX * PIN_MARK_RADII);
    mk.userData.chosenAs = sel.chosen;
    mk.userData.diameter = diameter;
    this.pinMarkMesh = mk;
    return mk;
  }

  private dropPinDrawn(): void {
    for (const m of [...this.pinMeshes, this.pinMarkMesh]) {
      if (!m) continue;
      this.world.remove(m);
      this.sized.delete(m);
      m.geometry.dispose();
      (m.material as THREE.Material).dispose();
    }
    this.pinMeshes = [];
    this.pinMarkMesh = null;
    this.dropPinLines();
  }

  private dropPinLines(): void {
    for (const l of [this.pinLines, this.pinMarkLines]) {
      if (!l) continue;
      this.world.remove(l);
      l.geometry.dispose();
      l.material.dispose();
    }
    this.pinLines = null;
    this.pinMarkLines = null;
  }

  /** A mesh onto a pin's place: its centre, its axis (the cylinder's y). */
  private placePin(m: THREE.Mesh, at: { centre: V3; axis: V3 }): void {
    m.position.set(...at.centre);
    m.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), new THREE.Vector3(...at.axis));
    m.visible = true;
    m.updateMatrixWorld(true);
  }

  /** Every pin and slot at a frame (null: the scene's poses): each one's
   *  pin laid from its body_a's pose (a slot's axis from its body_b's), a
   *  slot's line placed by its body_b's, hidden with either body as a
   *  spring's end is; in the palette's pin colour, the hovered one in its
   *  mark colour (components.ts springMarkColour, the lines' rule); then
   *  the selected one's mark and the event's dot on one. */
  private layPins(f: Frame | null): void {
    if (!this.pinInfo.length) return;
    const pose = (i: number): ReturnType<Viewer["poseAt"]> => (this.bodies[i]?.visible === false ? null : this.poseAt(f, i));
    this.pinNow = this.pinInfo.map((p, k) => {
      if (this.pinVisible[k] === false || !shown(this.sym.pins, k)) return null;
      const at = pinAt(p, pose);
      if (!at) return null;
      const sl = this.pinSlot[k];
      const pb = p.body_b_index === null ? null : pose(p.body_b_index);
      if (p.kind === "slot" && !pb) return null;
      const walls = this.pinWalls[k];
      return { ...at, line: sl && pb ? [endAt(sl[0], pb), endAt(sl[1], pb)] : null, walls: walls && pb ? walls.map(([a, b]) => [endAt(a, pb), endAt(b, pb)] as [V3, V3]) : null };
    });
    this.pinMeshes.forEach((m, k) => {
      const at = this.pinNow[k];
      if (!at) {
        m.visible = false;
        return;
      }
      // rung AH.7: a colour chosen for its row before the palette's
      const base = this.pinBase(k);
      (m.material as THREE.MeshBasicMaterial).color.set(k === this.pinMarked ? springMarkColour(this.palette, base) : base);
      this.placePin(m, at);
    });
    const chosen = this.pinChosen === null ? null : (this.pinNow[this.pinChosen] ?? null);
    if (chosen && this.pinChosen !== null) this.placePin(this.pinMarkFor(this.pinChosen)!, chosen);
    else if (this.pinMarkMesh) this.pinMarkMesh.visible = false;
    // the slots' lines, one screen-space line (the couplings' material)
    this.dropPinLines();
    const pos: number[] = [];
    const col: number[] = [];
    const rgbOf = (c: string): RGB => new THREE.Color(c).toArray([0, 0, 0]) as RGB;
    // a slot's walls where the scene gives its diameter (rung AH.5), its
    // line otherwise
    const drawnLines = (at: { line: [V3, V3] | null; walls: [V3, V3][] | null }): [V3, V3][] => at.walls ?? (at.line ? [at.line] : []);
    this.pinNow.forEach((at, k) => {
      if (!at) return;
      const base = this.pinBase(k);
      const c = rgbOf(k === this.pinMarked ? springMarkColour(this.palette, base) : base);
      for (const l of drawnLines(at)) {
        pos.push(...l[0], ...l[1]);
        col.push(...c, ...c);
      }
    });
    if (pos.length) this.pinLines = this.couplingLine(pos, COUPLING_PX, col);
    const chosenLines = chosen ? drawnLines(chosen) : [];
    if (chosenLines.length) {
      const sel = cordMarks(this.palette, this.pinBase(this.pinChosen!), "hairline").selection;
      this.pinMarkLines = this.couplingLine(chosenLines.flatMap((l) => [...l[0], ...l[1]]), COUPLING_PX * COUPLING_MARK_WIDTHS, sel);
      this.pinMarkLines.userData.chosenAs = sel.chosen;
    }
    this.applyCordClip();
    if (this.eventMark?.pin !== undefined) this.layEventMark();
    this.needsRender = true;
  }

  /** Pin `k` shown or hidden (its row's box in the column). */
  setPinVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.pinInfo.length) return;
    this.pinVisible[k] = on;
    this.layPins(this.current);
  }

  /** Pin `k` marked as hovered (its row pointed at, or its pin or line
   *  under the pointer in the view), or none. */
  setPinMark(k: number | null): void {
    if (k === this.pinMarked) return;
    this.pinMarked = k;
    this.layPins(this.current);
  }

  /** The pin marked as hovered, for the tests. */
  get pinMark(): number | null {
    return this.pinMarked;
  }

  /** The pin or slot selected (selection.ts; null: none), marked in the
   *  selection's colour over everything as a selected spring is
   *  sleeved. */
  setChosenPin(k: number | null): void {
    if (k === this.pinChosen) return;
    this.pinChosen = k;
    this.layPins(this.current);
  }

  /** A pin's drawn radius and half-length now (m): its mesh's scale, the
   *  markers' least size on screen (PIN_MIN_PX) applied. */
  private pinDrawnSize(k: number): { radius: number; half: number } {
    const p = this.pinInfo[k];
    const { diameter, length } = p ? pinSizeOf(p, this.size) : { diameter: 0, length: 0 };
    const s = this.pinMeshes[k]?.scale.x ?? 1;
    return { radius: (diameter / 2) * s, half: (length / 2) * s };
  }

  /** The pin or slot nearest the pointer on screen (pick.ts, cordOrSpring):
   *  within the pick's reach (HOVER_PIXELS) of its drawn pin (its axis's
   *  segment on screen, plus its drawn radius there) or of a slot's line
   *  (plus half its width); of those the pointer is on as drawn, the one
   *  in front.  Its bodies are its ends, as a spring's are, for
   *  pickWinner; it is picked in front of everything, as drawn
   *  (COUPLING_PICK_DEPTH, `front`). */
  pickPin(clientX: number, clientY: number): { pin: number; depth: number; front: number; radius: number; offPx: number; radiusPx: number; ends: number[] } | null {
    if (!this.pinNow.some((a) => a !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const screen = (p: V3): [number, number] | null => {
      const v = new THREE.Vector4(p[0], p[1], p[2], 1).applyMatrix4(m);
      if (v.w <= 0) return null;
      return [((v.x / v.w + 1) / 2) * rect.width, ((1 - v.y / v.w) / 2) * rect.height];
    };
    const depthOf = (p: V3): number => -(dv[2]! * p[0] + dv[6]! * p[1] + dv[10]! * p[2] + dv[14]!);
    const P: [number, number] = [clientX - rect.left, clientY - rect.top];
    const cands: { k: number; offPx: number; radiusPx: number; depth: number }[] = [];
    this.pinNow.forEach((at, k) => {
      if (!at) return;
      const { radius, half } = this.pinDrawnSize(k);
      const a: V3 = [at.centre[0] - at.axis[0] * half, at.centre[1] - at.axis[1] * half, at.centre[2] - at.axis[2] * half];
      const b: V3 = [at.centre[0] + at.axis[0] * half, at.centre[1] + at.axis[1] * half, at.centre[2] + at.axis[2] * half];
      const A = screen(a);
      const B = screen(b);
      const depth = depthOf(at.centre);
      if (A && B) {
        const { d } = nearestOnSegment(A, B, P);
        // the drawn radius on screen at the pin's depth (display units over
        // a pixel's size there)
        const rpx = (radius * (this.root.scale.x || 1)) / this.pixelAtDepth(Math.max(depth, 0));
        if (d <= rpx + HOVER_PIXELS) cands.push({ k, offPx: d, radiusPx: rpx, depth });
      }
      // picked where it is drawn: its walls where the scene gives its
      // diameter (rung AH.5), its line otherwise
      for (const l of at.walls ?? (at.line ? [at.line] : [])) {
        const L0 = screen(l[0]);
        const L1 = screen(l[1]);
        if (L0 && L1) {
          const { d } = nearestOnSegment(L0, L1, P);
          if (d <= COUPLING_PX / 2 + HOVER_PIXELS) cands.push({ k, offPx: d, radiusPx: COUPLING_PX / 2, depth });
        }
      }
    });
    if (!cands.length) return null;
    const chosen = cands[chooseSegment(cands).index]!;
    const p = this.pinInfo[chosen.k]!;
    const ends = [p.body_a_index, p.body_b_index].filter((i): i is number => i !== null);
    return { pin: chosen.k, depth: chosen.depth, front: COUPLING_PICK_DEPTH, radius: chosen.radiusPx * this.pixelAtDepth(Math.max(chosen.depth, 0)), offPx: chosen.offPx, radiusPx: chosen.radiusPx, ends };
  }

  /** For the tests (rung W.7): each pin and slot as drawn at the frame
   *  shown: its name and kind, its pin's centre and axis (the world, m;
   *  null: not drawn), its drawn radius and length (m), a slot's line, its
   *  `point_b` placed by body_b's pose (a pin's), its colour; and the
   *  selected one's mark (its colour, opacity and radius). */
  pinsDrawn(): {
    pins: { name: string; kind: string; centre: V3 | null; axis: V3 | null; radius: number; length: number; line: [V3, V3] | null; walls: [V3, V3][] | null; pointB: V3 | null; colour: string | null }[];
    mark: { index: number; colour: string; opacity: number; radius: number; chosen: string; centre: V3 } | null;
  } {
    const pose = (i: number): ReturnType<Viewer["poseAt"]> => this.poseAt(this.current, i);
    const mk = this.pinMarkMesh;
    const chosen = this.pinChosen === null ? null : this.pinNow[this.pinChosen];
    return {
      pins: this.pinInfo.map((p, k) => {
        const at = this.pinNow[k] ?? null;
        const sz = this.pinDrawnSize(k);
        return {
          name: p.name,
          kind: p.kind,
          centre: at ? at.centre : null,
          axis: at ? at.axis : null,
          radius: sz.radius,
          length: 2 * sz.half,
          line: at?.line ?? null,
          walls: at?.walls ?? null,
          pointB: pointBAt(p, pose),
          colour: at ? "#" + (this.pinMeshes[k]!.material as THREE.MeshBasicMaterial).color.getHexString() : null,
        };
      }),
      mark:
        mk && mk.visible && chosen && this.pinChosen !== null
          ? { index: this.pinChosen, colour: "#" + (mk.material as THREE.MeshBasicMaterial).color.getHexString(), opacity: (mk.material as THREE.MeshBasicMaterial).opacity, radius: ((PIN_MARK_RADII * pinSizeOf(this.pinInfo[this.pinChosen]!, this.size).diameter) / 2) * mk.scale.x, chosen: mk.userData.chosenAs as string, centre: chosen.centre }
          : null,
    };
  }

  /** Pin `k`'s drawn points on screen (the popup's anchor, rung L.4's form
   *  for a line): its pin's ends and centre and a slot's line's ends, null
   *  where behind the camera. */
  pinAnchorPoints(k: number): ({ x: number; y: number } | null)[] {
    const at = this.pinNow[k];
    if (!at) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const v = new THREE.Vector3();
    const { half } = this.pinDrawnSize(k);
    const pts: V3[] = [at.centre, [at.centre[0] - at.axis[0] * half, at.centre[1] - at.axis[1] * half, at.centre[2] - at.axis[2] * half], [at.centre[0] + at.axis[0] * half, at.centre[1] + at.axis[1] * half, at.centre[2] + at.axis[2] * half], ...(at.walls ? at.walls.flat() : (at.line ?? []))];
    return pts.map((p) => {
      v.set(p[0], p[1], p[2]).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
      return v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null;
    });
  }

  /** The scene's twisted segments to draw (rung J.6, 1.9.0; twist.ts), in
   *  `/api/nodes?twists=1`'s order, which is the run's series' (the server
   *  refuses a file whose `meta.twists` is not the scene's), and its
   *  runners (rung K.8, runner.ts `runnersOf`, the runners' series'
   *  order likewise).  Nothing is framed again: the tubes join the view as
   *  drawn, as the springs do. */
  setTwists(list: TwistInfo[], runners: RunnerInfo[] = []): void {
    this.twistInfo = list;
    this.runnerInfo = runners;
    this.layTwists(this.current);
    this.needsRender = true;
  }

  /** Every twisted segment's tube at a frame (null: the scene's poses, at
   *  the lay), cord by cord (runner.ts `sleeveFrames`): placed by its
   *  nodes' bodies' poses, a runner at its place along its guide from the
   *  frame's series and its angle chained from the segment before it
   *  (rung K.8), its twist and length the frame's series (a frame without
   *  them draws none of its cord's tubes: no silent lay in their place),
   *  its slack's folds over its own span (`foldPlan`), its colour by its
   *  stretch or its cord's or its cord's row's for the session
   *  (`sleeveColour`), and its fibres in a colour
   *  off the tube's (`fibreColour`); each runner a collar round the tube
   *  at its place.  A tube on a body hidden, or of a cord hidden, is
   *  hidden with it, and the cord's runners with it. */
  private layTwists(f: Frame | null): void {
    const routeOnly = f === null;
    const pose = (i: number): BodyPose | null => (this.bodies[i]?.visible === false ? null : this.poseAt(f, i));
    const layPose = (i: number): BodyPose | null => this.poseAt(null, i);
    this.twistAt = this.twistInfo.map(() => null);
    const runnerPlace = new Map<string, V3>();
    const byCable = new Map<number, number[]>();
    this.twistInfo.forEach((t, k) => byCable.set(t.cable_index, [...(byCable.get(t.cable_index) ?? []), k]));
    for (const [ci, ks] of byCable) {
      if (!this.cableShown(ci)) continue;
      const nodes = this.ropeNodes[ci];
      if (!nodes) continue;
      const order = [...ks].sort((a, b) => this.twistInfo[a]!.segment - this.twistInfo[b]!.segment);
      let known = true;
      const segs = order.map((k) => {
        let angle: number | null = null;
        let length: number | null = null;
        if (f) {
          angle = f.twists?.angle[k] ?? NaN;
          length = f.twists?.length[k] ?? NaN;
          if (!isFinite(angle) || !isFinite(length)) known = false;
        }
        return { twist: this.twistInfo[k]!, angle, length };
      });
      if (!known) continue;
      const runnerZ = (node: number): number | null => {
        if (!f) return null;
        const ri = this.runnerInfo.findIndex((r) => r.cable_index === ci && r.node === node);
        return ri < 0 ? NaN : (f.runners?.z[ri] ?? NaN);
      };
      const laid = sleeveFrames(segs, nodes, pose, layPose, runnerZ);
      order.forEach((k, j) => (this.twistAt[k] = laid.frames[j] ?? null));
      for (const [node, p] of laid.places) runnerPlace.set(`${ci}:${node}`, p);
    }
    this.twistFolds = this.twistAt.map((a) => (a ? foldPlan(a.slack, a.radius, a.reach) : NO_FOLDS));
    this.twistColour = this.twistAt.map((a, k) => (a ? sleeveColour(this.twistInfo[k]!, a.stretch, this.cableBy, routeOnly, this.palette, this.ov("cables", this.twistInfo[k]!.cable_index)?.colour ?? null) : null));
    this.twistVerts = this.twistInfo.map(() => 0);
    this.layRunners(runnerPlace);
    for (const o of [this.twistMesh, this.twistLines]) {
      if (!o) continue;
      this.world.remove(o);
      o.geometry.dispose();
      (o.material as THREE.Material).dispose();
    }
    this.twistMesh = null;
    this.twistLines = null;
    if (!this.twistAt.some((a) => a !== null)) {
      this.layTwistMarks();
      return;
    }
    const pos: number[] = [];
    const nor: number[] = [];
    const col: number[] = [];
    const idx: number[] = [];
    const lp: number[] = [];
    const lc: number[] = [];
    this.twistAt.forEach((a, k) => {
      const c = this.twistColour[k];
      if (!a || !c) return;
      const plan = this.twistFolds[k]!;
      const m = sleeveMesh(a, plan);
      const base = pos.length / 3;
      const rgb = new THREE.Color(c.colour).toArray([0, 0, 0]) as RGB;
      for (let v = 0; v < m.position.length / 3; v++) {
        pos.push(m.position[3 * v]!, m.position[3 * v + 1]!, m.position[3 * v + 2]!);
        nor.push(m.normal[3 * v]!, m.normal[3 * v + 1]!, m.normal[3 * v + 2]!);
        col.push(rgb[0], rgb[1], rgb[2]);
      }
      for (const i of m.index) idx.push(base + i);
      this.twistVerts[k] = m.position.length / 3;
      const fc = new THREE.Color(fibreColour(c.colour)).toArray([0, 0, 0]) as RGB;
      for (let i = 0; i < FIBRES; i++) {
        const fb = fibre(a, plan, i);
        for (let q = 0; q + 1 < fb.length / 3; q++) {
          lp.push(fb[3 * q]!, fb[3 * q + 1]!, fb[3 * q + 2]!, fb[3 * q + 3]!, fb[3 * q + 4]!, fb[3 * q + 5]!);
          lc.push(fc[0], fc[1], fc[2], fc[0], fc[1], fc[2]);
        }
      }
    });
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(nor, 3));
    g.setAttribute("color", new THREE.Float32BufferAttribute(col, 3));
    g.setIndex(idx);
    // the wall pushed back a little in depth, so the fibres drawn on it
    // are in front of it (they lie on the surface itself)
    this.twistMesh = new THREE.Mesh(g, new THREE.MeshPhongMaterial({ vertexColors: true, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 }));
    this.twistMesh.frustumCulled = false;
    this.twistMesh.renderOrder = TWIST_ORDER;
    this.world.add(this.twistMesh);
    const lg = new THREE.BufferGeometry();
    lg.setAttribute("position", new THREE.Float32BufferAttribute(lp, 3));
    lg.setAttribute("color", new THREE.Float32BufferAttribute(lc, 3));
    this.twistLines = new THREE.LineSegments(lg, new THREE.LineBasicMaterial({ vertexColors: true }));
    this.twistLines.frustumCulled = false;
    this.twistLines.renderOrder = TWIST_ORDER;
    this.twistLines.visible = this.twistFibresOn;
    this.world.add(this.twistLines);
    this.applyCordClip();
    this.layTwistMarks();
  }

  private dropRunnerMesh(): void {
    if (!this.runnerMesh) return;
    this.world.remove(this.runnerMesh);
    this.runnerMesh.geometry.dispose();
    (this.runnerMesh.material as THREE.Material).dispose();
    this.runnerMesh = null;
  }

  /** Each runner at the frame (rung K.8): its place (`places`, by its
   *  cord's index and its node's, from `sleeveFrames`), the tube's axis
   *  and basis there (the segment ending at it), and a collar round the
   *  tube at it (runner.ts `collarMesh`, COLLAR_RADII of the tube's
   *  radius, COLLAR_WIDTH_RADII wide) in the fibres' colour on the tube
   *  before it.  None for a runner of a cord hidden, or whose place the
   *  frame does not give. */
  private layRunners(places: Map<string, V3>): void {
    this.dropRunnerMesh();
    this.runnerAt = this.runnerInfo.map((r) => {
      // its cord drawn: the row's box and the cords' symbol (AN.8's verifier's note 8: the
      // rule here, not only through layTwists' places)
      if (!runnerShown(r, this.cableVisible) || !this.cableShown(r.cable_index)) return null;
      const place = places.get(`${r.cable_index}:${r.node}`);
      const k = this.twistInfo.findIndex((t) => t.cable_index === r.cable_index && t.segment + 1 === r.node);
      const a = k < 0 ? null : this.twistAt[k];
      const c = k < 0 ? null : this.twistColour[k];
      if (!place || !a || !c) return null;
      const centre: V3 = [a.centre[0] + a.u[0] * a.zb, a.centre[1] + a.u[1] * a.zb, a.centre[2] + a.u[2] * a.zb];
      return { place, centre, u: a.u, e1: a.e1, e2: a.e2, radius: a.radius, colour: fibreColour(c.colour) };
    });
    const pos: number[] = [];
    const nor: number[] = [];
    const col: number[] = [];
    const idx: number[] = [];
    for (const r of this.runnerAt) {
      if (!r) continue;
      const m = collarMesh(r.centre, r.u, r.e1, r.e2, r.radius * COLLAR_RADII, r.radius, r.radius * COLLAR_WIDTH_RADII);
      const base = pos.length / 3;
      const rgb = new THREE.Color(r.colour).toArray([0, 0, 0]) as RGB;
      for (let v = 0; v < m.position.length / 3; v++) {
        pos.push(m.position[3 * v]!, m.position[3 * v + 1]!, m.position[3 * v + 2]!);
        nor.push(m.normal[3 * v]!, m.normal[3 * v + 1]!, m.normal[3 * v + 2]!);
        col.push(rgb[0], rgb[1], rgb[2]);
      }
      for (const i of m.index) idx.push(base + i);
    }
    if (!idx.length) return;
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    g.setAttribute("normal", new THREE.Float32BufferAttribute(nor, 3));
    g.setAttribute("color", new THREE.Float32BufferAttribute(col, 3));
    g.setIndex(idx);
    this.runnerMesh = new THREE.Mesh(g, new THREE.MeshPhongMaterial({ vertexColors: true, side: THREE.DoubleSide }));
    this.runnerMesh.frustumCulled = false;
    this.runnerMesh.renderOrder = TWIST_ORDER;
    this.world.add(this.runnerMesh);
  }

  /** The runner nearest the pointer on screen (rung K.8; picked as a
   *  twisted tube is, `pickTwist`): within its collar's radius on screen
   *  of its place on the axis, plus the pick's reach; of those the one in
   *  front.  The collar is drawn over the tube, so a runner under the
   *  pointer is chosen before the tube it sits on (main.ts pickAt). */
  pickRunner(clientX: number, clientY: number): { runner: number; depth: number; offPx: number; radiusPx: number; radius: number; ends: number[] } | null {
    if (!this.runnerAt.some((a) => a !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const rootScale = this.root.scale.x;
    let best: { runner: number; depth: number; offPx: number; radiusPx: number; radius: number; ends: number[] } | null = null;
    this.runnerAt.forEach((a, k) => {
      if (!a) return;
      const v = new THREE.Vector4(a.centre[0], a.centre[1], a.centre[2], 1).applyMatrix4(m);
      if (v.w <= 0) return;
      const sx = ((v.x / v.w + 1) / 2) * rect.width;
      const sy = ((1 - v.y / v.w) / 2) * rect.height;
      const off = Math.hypot(clientX - rect.left - sx, clientY - rect.top - sy);
      const depth = -(dv[2]! * a.centre[0] + dv[6]! * a.centre[1] + dv[10]! * a.centre[2] + dv[14]!);
      const radius = a.radius * COLLAR_RADII * rootScale;
      const radiusPx = radius / Math.max(this.pixelAtDepth(depth), 1e-12);
      if (off > radiusPx + HOVER_PIXELS) return;
      const bi = this.runnerInfo[k]?.body_index;
      if (!best || depth < best.depth) best = { runner: k, depth, offPx: off, radiusPx, radius, ends: bi === null || bi === undefined ? [] : [bi] };
    });
    return best;
  }

  /** Runner `k` at the frame shown, for the tooltip (null: not drawn). */
  runnerNow(k: number): { info: RunnerInfo; place: V3 } | null {
    const a = this.runnerAt[k];
    const info = this.runnerInfo[k];
    return a && info ? { info, place: a.place } : null;
  }

  /** For the tests (rung K.8): each runner as drawn at the frame shown:
   *  its name, cord and node, its place in the world (null: not drawn),
   *  its place along the axis from the tube's centre, the collar's centre,
   *  radius and colour, and the collars' vertices uploaded. */
  runnersDrawn(): { runners: { name: string; cable: number; node: number; place: V3 | null; centre: V3 | null; radius: number | null; colour: string | null }[]; vertices: number } {
    return {
      runners: this.runnerInfo.map((r, k) => {
        const a = this.runnerAt[k] ?? null;
        return { name: r.name, cable: r.cable_index, node: r.node, place: a?.place ?? null, centre: a?.centre ?? null, radius: a ? a.radius * COLLAR_RADII : null, colour: a?.colour ?? null };
      }),
      vertices: this.runnerMesh ? this.runnerMesh.geometry.getAttribute("position").count : 0,
    };
  }

  /** The twisted tubes marked (rung J.7, 1.9.0): the one the event chosen
   *  is on (eventmark.ts `twist`) in the event's colour, and each one the
   *  selected cable carries (a twisted segment is selected as its cord) in
   *  the selection's, each a cage of lines round the wall as drawn at the
   *  frame shown (twist.ts markCage, MARK_CAGE_RADII times its drawn
   *  radius), as a selected body's box is, over everything as the box is,
   *  opaque, its colour the mark's measured on the tube's own (theme.ts
   *  lineMarkOn, as a cord's sleeve is on the cord's).  The cord's own
   *  sleeves (layChosen, layEventMark) are drawn too: over the helix the
   *  cord's line is. */
  private layTwistMarks(): void {
    for (const o of this.twistMarkDrawn) {
      o.parent?.remove(o);
      o.geometry.dispose();
      (o.material as THREE.Material).dispose();
    }
    this.twistMarkDrawn = [];
    const ev = this.eventMark?.twist;
    const chosen = this.chosenLine?.kind === "cable" ? this.chosenLine.index : null;
    this.twistAt.forEach((a, k) => {
      const c = this.twistColour[k];
      const t = this.twistInfo[k];
      if (!a || !c || !t) return;
      const as: ("event" | "selection")[] = [];
      if (ev === k) as.push("event");
      if (chosen !== null && t.cable_index === chosen) as.push("selection");
      for (const which of as) {
        const mark = twistMarkOn(this.palette, which, c.colour);
        const r = (a.radius + (this.twistFolds[k]?.amplitude ?? 0)) * MARK_CAGE_RADII;
        const g = new THREE.BufferGeometry();
        g.setAttribute("position", new THREE.Float32BufferAttribute(markCage(a, r), 3));
        const m = new THREE.LineSegments(g, new THREE.LineBasicMaterial({ color: mark.colour, transparent: true, opacity: mark.opacity, depthTest: false, depthWrite: false }));
        m.renderOrder = MARK_ORDER;
        m.frustumCulled = false;
        m.userData.mark = true;
        m.userData.twist = { twist: k, as: which, radius: r, chosen: mark.chosen, under: c.colour };
        this.world.add(m);
        this.twistMarkDrawn.push(m);
      }
    });
    this.needsRender = true;
  }

  /** For the tests (rung J.7): the twisted tubes' marks as drawn, each its
   *  tube, whether the event's or the selection's, its radius (the world,
   *  m), its colour and opacity as drawn and the tube's colour it was
   *  measured on. */
  twistMarks(): { twist: number; as: "event" | "selection"; radius: number; colour: string; opacity: number; chosen: string; under: string; segments: number }[] {
    return this.twistMarkDrawn.map((m) => {
      const u = m.userData.twist as { twist: number; as: "event" | "selection"; radius: number; chosen: string; under: string };
      const mat = m.material as THREE.LineBasicMaterial;
      return { ...u, colour: "#" + mat.color.getHexString(), opacity: mat.opacity, segments: m.geometry.getAttribute("position").count / 2 };
    });
  }

  /** The twisted tube nearest the pointer on screen (rung J.6; pick.ts,
   *  cordOrSpring), as a spring's coil is picked (pickSpring): on its axis
   *  between its two tie points' places, within its drawn radius (its
   *  folds' crests included) on screen plus the pick's reach; of those the
   *  pointer is on as drawn, the one in front. */
  pickTwist(clientX: number, clientY: number): TwistHit | null {
    if (!this.twistAt.some((a) => a !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const screen = (p: V3): [number, number] | null => {
      const v = new THREE.Vector4(p[0], p[1], p[2], 1).applyMatrix4(m);
      if (v.w <= 0) return null;
      return [((v.x / v.w + 1) / 2) * rect.width, ((1 - v.y / v.w) / 2) * rect.height];
    };
    const depthOf = (p: V3): number => -(dv[2]! * p[0] + dv[6]! * p[1] + dv[10]! * p[2] + dv[14]!);
    const P: [number, number] = [clientX - rect.left, clientY - rect.top];
    const rootScale = this.root.scale.x;
    const cands: { k: number; offPx: number; radiusPx: number; depth: number; radius: number }[] = [];
    this.twistAt.forEach((a, k) => {
      if (!a) return;
      const e = this.twistAxis(a);
      const A = screen(e[0]);
      const B = screen(e[1]);
      if (!A || !B) return;
      const { t, d } = nearestOnSegment(A, B, P);
      const at: V3 = [e[0][0] + t * (e[1][0] - e[0][0]), e[0][1] + t * (e[1][1] - e[0][1]), e[0][2] + t * (e[1][2] - e[0][2])];
      const depth = depthOf(at);
      const radius = (a.radius + (this.twistFolds[k]?.amplitude ?? 0)) * rootScale;
      const radiusPx = radius / Math.max(this.pixelAtDepth(depth), 1e-12);
      if (d <= radiusPx + HOVER_PIXELS) cands.push({ k, offPx: d, radiusPx, depth, radius });
    });
    if (!cands.length) return null;
    const chosen = cands[chooseSegment(cands).index]!;
    const t = this.twistInfo[chosen.k]!;
    const ends = [t.body_index, t.body_b_index].filter((i): i is number => i !== null);
    return { twist: chosen.k, depth: chosen.depth, radius: chosen.radius, offPx: chosen.offPx, radiusPx: chosen.radiusPx, ends };
  }

  /** A tube's axis between its two tie points' places (the world, m). */
  private twistAxis(a: SleeveFrame): [V3, V3] {
    const p = (z: number): V3 => [a.centre[0] + a.u[0] * z, a.centre[1] + a.u[1] * z, a.centre[2] + a.u[2] * z];
    return [p(a.za), p(a.zb)];
  }

  /** Twisted segment `k` at the frame shown, for the tooltip (null: not
   *  drawn). */
  twistNow(k: number): { info: TwistInfo; at: SleeveFrame; colour: SleeveColour } | null {
    const at = this.twistAt[k];
    const colour = this.twistColour[k];
    const info = this.twistInfo[k];
    return at && colour && info ? { info, at, colour } : null;
  }

  /** For the tests (rung J.6): each twisted segment as drawn at the frame
   *  shown: its cord, its axis's ends (null: not drawn), its frame's twist,
   *  turn, reach, lengths, stretch, slack and the fibres' pitch, its folds,
   *  its colour and where it came from, fibre 0's points (the e2e suite
   *  reads the pitch back off them), the tube's vertices and its rings'
   *  largest radius as uploaded (the GPU's float32 arrays), and the
   *  fibres' colour. */
  twistsDrawn(): { name: string; cable: string; axis: [V3, V3] | null; centre: V3 | null; u: V3 | null; radius: number; theta: number | null; turn: number | null; reach: number | null; length: number | null; rest: number | null; stretch: number | null; slack: number | null; pitch: number | null; folds: FoldPlan; colour: string | null; source: string | null; fibres: string | null; fibre: number[]; vertices: number; meshRadius: number }[] {
    const pos = this.twistMesh ? ((this.twistMesh.geometry.getAttribute("position") as THREE.BufferAttribute).array as Float32Array) : null;
    let base = 0;
    return this.twistInfo.map((t, k) => {
      const a = this.twistAt[k] ?? null;
      const c = this.twistColour[k] ?? null;
      const n = this.twistVerts[k] ?? 0;
      let meshRadius = 0;
      if (a && pos) {
        for (let v = base; v < base + n; v++) {
          const d: V3 = [pos[3 * v]! - a.centre[0], pos[3 * v + 1]! - a.centre[1], pos[3 * v + 2]! - a.centre[2]];
          const along = d[0] * a.u[0] + d[1] * a.u[1] + d[2] * a.u[2];
          meshRadius = Math.max(meshRadius, Math.sqrt(Math.max(d[0] * d[0] + d[1] * d[1] + d[2] * d[2] - along * along, 0)));
        }
      }
      base += n;
      const plan = this.twistFolds[k] ?? NO_FOLDS;
      return {
        name: t.name, cable: t.cable, axis: a ? this.twistAxis(a) : null, centre: a?.centre ?? null, u: a?.u ?? null, radius: t.radius,
        theta: a?.theta ?? null, turn: a?.turn ?? null, reach: a?.reach ?? null, length: a?.length ?? null, rest: a?.rest ?? null,
        stretch: a?.stretch ?? null, slack: a?.slack ?? null, pitch: a ? pitchOf(a) : null, folds: plan,
        colour: c?.colour ?? null, source: c?.source ?? null, fibres: c ? fibreColour(c.colour) : null,
        fibre: a ? Array.from(fibre(a, plan, 0)) : [], vertices: n, meshRadius,
      };
    });
  }

  /** Spring `k` shown or hidden (rung F.5: its row's box in the column). */
  setSpringVisible(k: number, on: boolean): void {
    if (k < 0 || k >= this.springInfo.length) return;
    this.springVisible[k] = on;
    this.laySprings(this.current);
    this.needsRender = true;
  }

  /** Spring `k` marked as hovered (rung F.5: its row pointed at, or its
   *  coil under the pointer; null: none), drawn in the mark's colour. */
  setSpringMark(k: number | null): void {
    if (k === this.springMarked) return;
    this.springMarked = k;
    this.laySprings(this.current);
    this.needsRender = true;
  }

  /** The spring marked as hovered, for the tests. */
  get springMark(): number | null {
    return this.springMarked;
  }

  /** The spring nearest the pointer on screen (rung E.3; pick.ts,
   *  cordOrSpring): picked on the line between its ends, within its coil's
   *  radius on screen plus the pick's reach (HOVER_PIXELS), as a cord is;
   *  of those the pointer is on as drawn, the one in front.  Its depth and
   *  coil radius (display units) meet the body under the pointer through
   *  pickWinner, its ends' bodies as a cord's ends are. */
  pickSpring(clientX: number, clientY: number): SpringHit | null {
    if (!this.springAt.some((e) => e !== null)) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const screen = (p: V3): [number, number] | null => {
      const v = new THREE.Vector4(p[0], p[1], p[2], 1).applyMatrix4(m);
      if (v.w <= 0) return null;
      return [((v.x / v.w + 1) / 2) * rect.width, ((1 - v.y / v.w) / 2) * rect.height];
    };
    const depthOf = (p: V3): number => -(dv[2]! * p[0] + dv[6]! * p[1] + dv[10]! * p[2] + dv[14]!);
    const P: [number, number] = [clientX - rect.left, clientY - rect.top];
    const rootScale = this.root.scale.x;
    const cands: { k: number; offPx: number; radiusPx: number; depth: number; radius: number }[] = [];
    this.springAt.forEach((e, k) => {
      if (!e) return;
      const A = screen(e[0]);
      const B = screen(e[1]);
      if (!A || !B) return;
      const { t, d } = nearestOnSegment(A, B, P);
      const at: V3 = [e[0][0] + t * (e[1][0] - e[0][0]), e[0][1] + t * (e[1][1] - e[0][1]), e[0][2] + t * (e[1][2] - e[0][2])];
      const depth = depthOf(at);
      const z = this.springCoil[k];
      const radius = (z ? z.diameter / 2 : 0) * rootScale;
      const radiusPx = radius / Math.max(this.pixelAtDepth(depth), 1e-12);
      if (d <= radiusPx + HOVER_PIXELS) cands.push({ k, offPx: d, radiusPx, depth, radius });
    });
    if (!cands.length) return null;
    const chosen = cands[chooseSegment(cands).index]!;
    const s = this.springInfo[chosen.k]!;
    const e = this.springAt[chosen.k]!;
    const ends = [s.body_a_index, s.body_b_index].filter((i): i is number => i !== null);
    const length = Math.hypot(e[1][0] - e[0][0], e[1][1] - e[0][1], e[1][2] - e[0][2]);
    return { spring: chosen.k, length, depth: chosen.depth, radius: chosen.radius, offPx: chosen.offPx, radiusPx: chosen.radiusPx, ends };
  }

  /** For the tests: each spring as drawn (rung E.3): its name, its ends in
   *  the world (null: not drawn), its coil's outer radius (m: the helix's
   *  plus half the drawn wire, rung F.7), the coil's middle point (the
   *  world, m), which the tests look for on screen; the coil as drawn
   *  (rung F.7: its sizes and where they came from, the wire's drawn
   *  radius, its centre line's points) and its hairline's segments. */
  springsDrawn(): { name: string; ends: [V3, V3] | null; radius: number; meshRadius: number; middle: V3 | null; vertices: number; size: CoilSize | null; wireRadius: number; line: number[]; hairline: number; form: string | null; radii: number[]; band: number | null }[] {
    const hairBy = this.hairBySpring();
    return this.springInfo.map((s, k) => {
      const e = this.springAt[k] ?? null;
      const z = this.springCoil[k] ?? null;
      const wireRadius = z ? cordRadius(z.wire / 2, this.thickness) : 0;
      let middle: V3 | null = null;
      let line: number[] = [];
      // rung AN.9: its tube by its form, each segment's radius as drawn, a leaf's band half width
      let radii: number[] = [];
      let band: number | null = null;
      const sh = e ? this.springShape(k, e) : null;
      if (e && sh) {
        const c = sh.points;
        line = Array.from(c);
        const n = c.length / 3;
        const i = Math.floor(n / 2);
        middle = this.springForm[k]?.form === "helical" ? [c[3 * i]!, c[3 * i + 1]!, c[3 * i + 2]!] : [(e[0][0] + e[1][0]) / 2, (e[0][1] + e[1][1]) / 2, (e[0][2] + e[1][2]) / 2];
        radii = sh.radii.map((r) => cordRadius(r, this.thickness));
        band = sh.band?.half ?? null;
      }
      const radius = z ? helixRadius(z) + wireRadius : 0;
      // the largest distance from the axis of the tube's vertices as
      // uploaded (the GPU's float32 arrays): the coil's outside as drawn
      let meshRadius = 0;
      const span = this.springSpan[k];
      const pos = this.springMesh ? ((this.springMesh.geometry.getAttribute("position") as THREE.BufferAttribute).array as Float32Array) : null;
      if (e && span && pos) {
        const d: V3 = [e[1][0] - e[0][0], e[1][1] - e[0][1], e[1][2] - e[0][2]];
        const L = Math.hypot(d[0], d[1], d[2]);
        for (let v = span[0]; v < span[1]; v++) {
          const q: V3 = [pos[3 * v]! - e[0][0], pos[3 * v + 1]! - e[0][1], pos[3 * v + 2]! - e[0][2]];
          const along = L > 0 ? (q[0] * d[0] + q[1] * d[1] + q[2] * d[2]) / L : 0;
          meshRadius = Math.max(meshRadius, Math.sqrt(Math.max(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] - along * along, 0)));
        }
      }
      return { name: s.name, ends: e, radius, meshRadius, middle, vertices: this.springVerts[k] ?? 0, size: z, wireRadius, line, hairline: hairBy[k] ?? 0, form: this.springForm[k]?.form ?? null, radii, band };
    });
  }

  /** Spring `k`'s drawn form and its sizes (rung AN.9, spring.ts
   *  formSize), for the tooltip; null for none. */
  springFormSize(k: number): FormSize | null {
    return this.springForm[k] ?? null;
  }

  /** Joint spring `k`'s drawn form and its sizes (rung AN.9), for the
   *  tooltip; null for none. */
  jointSpringFormSize(k: number): FormSize | null {
    return this.jsForm[k] ?? null;
  }

  /** Spring `k`'s coil as drawn (rung F.7: its sizes and where they came
   *  from), for the tooltip; null for none. */
  springSize(k: number): CoilSize | null {
    return this.springCoil[k] ?? null;
  }

  /** The hairline's segments a spring has as last laid (the tests). */
  private hairBySpring(): number[] {
    const mask = this.hairMask;
    return this.springInfo.map((_, k) => {
      const [first, n] = this.springSegSpan[k] ?? [0, 0];
      let on = 0;
      if (mask) for (let q = 0; q < n; q++) on += mask[this.segCount + first + q]!;
      return on;
    });
  }

  /** The hairline laid again (rung F.7): every cord's and spring's segment
   *  whose tube is under HAIRLINE_BELOW_PX on screen at the segment's own
   *  depth (camera.ts, hairlineShown), in its colour.  Called before each
   *  render; does the work only when the cords or springs were laid again
   *  or the view (the camera, the canvas's size, the model's scale) moved,
   *  and uploads only when the segments it draws changed. */
  private updateHairlines(): void {
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const H = this.container.clientHeight || window.innerHeight;
    const W = this.container.clientWidth || window.innerWidth;
    const view = this.hairView;
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    let same = !this.hairDirty;
    const now = [...dv, H, this.orthographic ? 1 : 0, this.camera.position.distanceTo(this.controls.target)];
    for (let i = 0; i < now.length; i++) {
      if (view[i] !== now[i]) same = false;
      view[i] = now[i]!;
    }
    if (this.hair) this.hair.material.resolution.set(W, H);
    // the couplings' lines are screen-space too (rung U.7)
    for (const l of [this.couplingLines, this.couplingMarkLines, this.pinLines, this.pinMarkLines]) l?.material.resolution.set(W, H);
    if (same) return;
    this.hairDirty = false;
    const nc = this.segCount;
    const ns = this.springSegCount;
    const total = nc + ns;
    const rootScale = this.root.scale.x;
    if (!this.hairMask || this.hairMask.length < total) this.hairMask = new Uint8Array(Math.max(1024, 2 * total));
    const mask = this.hairMask;
    const depth = (e: Float32Array, k: number): number => {
      const o = 6 * k;
      const x = (e[o]! + e[o + 3]!) / 2;
      const y = (e[o + 1]! + e[o + 4]!) / 2;
      const z = (e[o + 2]! + e[o + 5]!) / 2;
      return -(dv[2]! * x + dv[6]! * y + dv[10]! * z + dv[14]!);
    };
    let count = 0;
    let cords = 0;
    for (let k = 0; k < nc; k++) {
      const r = (this.cordR0[this.segCable[k]!] ?? 0) * rootScale;
      const on = hairlineShown(r, this.pixelAtDepth(Math.max(depth(this.segEnds, k), 0)));
      mask[k] = on ? 1 : 0;
      if (on) cords++;
    }
    for (let k = 0; k < ns; k++) {
      const r = this.springSegR[k]! * rootScale;
      const on = hairlineShown(r, this.pixelAtDepth(Math.max(depth(this.springSegEnds, k), 0)));
      mask[nc + k] = on ? 1 : 0;
    }
    count = 0;
    for (let k = 0; k < total; k++) count += mask[k]!;
    this.hairCords = cords;
    this.hairSprings = count - cords;
    if (count > this.hairCap || !this.hair) {
      if (this.hair) {
        this.world.remove(this.hair);
        this.hair.geometry.dispose();
        this.hair.material.dispose();
      }
      this.hairCap = Math.max(1024, 2 * count);
      const g = new LineSegmentsGeometry();
      g.setPositions(new Float32Array(6 * this.hairCap));
      g.setColors(new Float32Array(6 * this.hairCap));
      const mat = new LineMaterial({ linewidth: HAIRLINE_PX, vertexColors: true, worldUnits: false });
      mat.resolution.set(W, H);
      this.hair = new LineSegments2(g, mat);
      this.hair.frustumCulled = false;
      this.world.add(this.hair);
      this.applyCordClip();
    }
    const g = this.hair.geometry;
    const pos = (g.getAttribute("instanceStart") as THREE.InterleavedBufferAttribute).data;
    const col = (g.getAttribute("instanceColorStart") as THREE.InterleavedBufferAttribute).data;
    const P = pos.array as Float32Array;
    const C = col.array as Float32Array;
    let j = 0;
    for (let k = 0; k < total; k++) {
      if (!mask[k]) continue;
      const cord = k < nc;
      const e = cord ? this.segEnds : this.springSegEnds;
      const c = cord ? this.segColour : this.springSegColour;
      const o = 6 * (cord ? k : k - nc);
      P.set(e.subarray(o, o + 6), 6 * j);
      C.set(c.subarray(o, o + 6), 6 * j);
      j++;
    }
    this.hairCount = j;
    pos.needsUpdate = true;
    col.needsUpdate = true;
    g.instanceCount = j;
    this.hair.visible = j > 0;
  }

  /** For the tests (rung F.7): the hairline's segments drawn, all and of
   *  the cords; each cable's (by the summary's order) and each spring's. */
  hairlines(): { segments: number; cords: number; springs: number; byCable: number[]; bySpring: number[]; width: number } {
    this.updateHairlines();
    const byCable = this.cableInfo.map(() => 0);
    if (this.hairMask) for (let k = 0; k < this.segCount; k++) if (this.hairMask[k]) byCable[this.segCable[k]!]!++;
    return { segments: this.hairCount, cords: this.hairCords, springs: this.hairSprings, byCable, bySpring: this.hairBySpring(), width: this.hair?.material.linewidth ?? HAIRLINE_PX };
  }

  /** The tubes' arrays to the GPU: the same buffers updated in place, or
   *  made anew when the arrays grew. */
  private uploadTubes(): void {
    const t = this.tubes;
    if (!this.cables || t.grew || this.cables.geometry.getAttribute("position").array !== t.position) {
      if (this.cables) {
        this.world.remove(this.cables);
        this.cables.geometry.dispose();
        (this.cables.material as THREE.Material).dispose();
      }
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(t.position, 3).setUsage(THREE.DynamicDrawUsage));
      g.setAttribute("normal", new THREE.BufferAttribute(t.normal, 3).setUsage(THREE.DynamicDrawUsage));
      g.setAttribute("color", new THREE.BufferAttribute(t.colour, 3).setUsage(THREE.DynamicDrawUsage));
      g.setIndex(new THREE.BufferAttribute(t.index, 1).setUsage(THREE.DynamicDrawUsage));
      this.cables = new THREE.Mesh(g, new THREE.MeshPhongMaterial({ vertexColors: true, side: THREE.DoubleSide }));
      this.cables.frustumCulled = false;
      this.world.add(this.cables);
    } else {
      const g = this.cables.geometry;
      for (const k of ["position", "normal", "color"]) {
        const a = g.getAttribute(k) as THREE.BufferAttribute;
        a.clearUpdateRanges();
        a.addUpdateRange(0, 3 * t.vertices);
        a.needsUpdate = true;
      }
      const ix = g.getIndex()!;
      ix.clearUpdateRanges();
      ix.addUpdateRange(0, t.indices);
      ix.needsUpdate = true;
    }
    this.cables.geometry.setDrawRange(0, t.indices);
  }

  get tensionScale(): TensionScale {
    return this.scale;
  }

  /** The drawn segment nearest the pointer on screen (within
   *  HOVER_PIXELS), named in its route's own terms (rope.ts). */
  pick(clientX: number, clientY: number): HoverHit | null {
    if (this.segCount === 0) return null;
    const rect = this.renderer.domElement.getBoundingClientRect();
    const px = clientX - rect.left;
    const py = clientY - rect.top;
    const W = rect.width;
    const H = rect.height;
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    const m = new THREE.Matrix4().multiplyMatrices(cam.projectionMatrix, cam.matrixWorldInverse).multiply(this.world.matrixWorld);
    const e = m.elements;
    // the view's depth row (display units along the view direction): the
    // clip w of a perspective camera, and what an orthographic one's lacks
    const dv = new THREE.Matrix4().multiplyMatrices(cam.matrixWorldInverse, this.world.matrixWorld).elements;
    const se = this.segEnds;
    const proj = (x: number, y: number, z: number, out: number[]): boolean => {
      const cw = e[3]! * x + e[7]! * y + e[11]! * z + e[15]!;
      if (cw <= 0) return false;
      out[0] = ((e[0]! * x + e[4]! * y + e[8]! * z + e[12]!) / cw + 1) * 0.5 * W;
      out[1] = (1 - (e[1]! * x + e[5]! * y + e[9]! * z + e[13]!) / cw) * 0.5 * H;
      return true;
    };
    const A = [0, 0];
    const B = [0, 0];
    const reach = HOVER_PIXELS * HOVER_PIXELS;
    // every drawn segment within the pick's reach (rung M.3: of those the
    // pointer is on as drawn, the one in front; pick.ts, chooseSegment)
    const near: { k: number; t: number; d2: number }[] = [];
    for (let k = 0; k < this.segCount; k++) {
      const o = 6 * k;
      if (!proj(se[o]!, se[o + 1]!, se[o + 2]!, A) || !proj(se[o + 3]!, se[o + 4]!, se[o + 5]!, B)) continue;
      const dx = B[0]! - A[0]!, dy = B[1]! - A[1]!;
      const L = dx * dx + dy * dy;
      const t = L > 0 ? Math.min(1, Math.max(0, ((px - A[0]!) * dx + (py - A[1]!) * dy) / L)) : 0;
      const qx = A[0]! + t * dx - px, qy = A[1]! + t * dy - py;
      const d2 = qx * qx + qy * qy;
      if (d2 < reach) near.push({ k, t, d2 });
    }
    if (!near.length) return null;
    // each one's nearest point's depth along the view direction (display
    // units; for the perspective camera its clip w, as it always was) and
    // the cord's drawn radius there, on screen
    const depthAt = (k: number, t: number): number => {
      const o = 6 * k;
      const x = se[o]! + t * (se[o + 3]! - se[o]!);
      const y = se[o + 1]! + t * (se[o + 4]! - se[o + 1]!);
      const z = se[o + 2]! + t * (se[o + 5]! - se[o + 2]!);
      return -(dv[2]! * x + dv[6]! * y + dv[10]! * z + dv[14]!);
    };
    const rootScale = this.root.scale.x;
    const reaches = near.map((c) => {
      const depth = depthAt(c.k, c.t);
      const r = (this.cordR0[this.segCable[c.k]!] ?? 0) * rootScale;
      return { offPx: Math.sqrt(c.d2), radiusPx: r / Math.max(this.pixelAtDepth(depth), 1e-12), depth };
    });
    const chosen = chooseSegment(reaches);
    const hit = near[chosen.index]!.k;
    const at = near[chosen.index]!.t;
    const best = near[chosen.index]!.d2;
    const cable = this.segCable[hit]!;
    const segment = this.segIndex[hit]!;
    const r = this.ropes[cable]!;
    const place = r.places[r.place[segment]!]!;
    const stored = r.kind[segment] === SEG_STORED;
    const ta = r.tA[segment]!;
    const tb = r.tB[segment]!;
    const T = this.routeOnly || !this.current || stored || !isFinite(ta) ? null : ta + (tb - ta) * at;
    const depth = reaches[chosen.index]!.depth;
    // the cord's drawn radius in display units, with no HOVER_PIXELS
    // term: that is a tolerance across the screen, and in depth it made a
    // marker drawn under about 8 px in radius (a phone, a small window)
    // lose its middle to the cord's end buried in it (pick.ts)
    const radius = (this.cordR0[cable] ?? 0) * this.root.scale.x;
    const nodes = this.ropeNodes[cable] ?? [];
    const ends: number[] = [];
    if (place.kind === "span" || place.kind === "off")
      for (const k of [place.from, place.to]) {
        const n = nodes[k];
        if (n?.type === "end" && n.body_index !== null) ends.push(n.body_index);
      }
    // a turn wound on a drum: the drum's body, and how far off the turn as
    // drawn the pointer is (pick.ts: the drum's own surface is the drum's)
    const drumNode = place.kind === "drum" ? nodes[place.node] : undefined;
    const drum = drumNode?.body_index ?? null;
    const radiusPx = radius / Math.max(this.pixelAtDepth(depth), 1e-12);
    return { cable, segment, place, where: describePlace(place, nodes), tension: T, stored, depth, radius, ends, drum, offPx: Math.sqrt(best), radiusPx, under: chosen.under };
  }

  /** The body under the pointer (rung N.6, F-3): the nearest visible
   *  mesh or glyph a ray through the pixel meets, on the kept side of a
   *  section (a part cut away is not there to point at).  Lines (edges,
   *  outlines) are not hit: they are drawn on the surfaces that are. */
  pickBody(clientX: number, clientY: number): number | null {
    return this.pickBodyHit(clientX, clientY)?.body ?? null;
  }

  /** pickBody's body and the depth of the point the ray meets it at,
   *  along the view direction in display units (pick.ts compares it with
   *  a cord's). */
  pickBodyHit(clientX: number, clientY: number): { body: number; depth: number; world: [number, number, number] } | null {
    const rect = this.renderer.domElement.getBoundingClientRect();
    if (!(rect.width > 0 && rect.height > 0)) return null;
    // the pixel in the canvas's normalised coordinates; the projection
    // (with its view offset, U-2) maps them as it maps the picture
    const ndc = new THREE.Vector2(((clientX - rect.left) / rect.width) * 2 - 1, -(((clientY - rect.top) / rect.height) * 2 - 1));
    const cam = this.drawCamera;
    cam.updateMatrixWorld();
    this.world.updateMatrixWorld(true);
    // a marker as drawn now (its least size on screen)
    this.updateSized();
    this.ray.setFromCamera(ndc, cam);
    const owner = new Map<THREE.Object3D, number>();
    const targets: THREE.Object3D[] = [];
    this.bodies.forEach((b, i) => {
      // what is not drawn is not picked: a body hidden by its box, or at
      // opacity 0 (rung M.5, the audit's A-2: the relay's Frame plate at 0
      // took the pointer from the lift seen through it)
      if (!b.visible || !(b.opacity > 0)) return;
      b.object.traverse((o) => {
        if (o instanceof THREE.Mesh && o.visible && !o.userData.mark) {
          owner.set(o, i);
          targets.push(o);
        }
      });
    });
    const cut = this.cutting;
    const inv = new THREE.Matrix4().copy(this.world.matrixWorld).invert();
    for (const h of this.ray.intersectObjects(targets, false)) {
      if (cut && this.clipPlane.distanceToPoint(h.point) < 0) continue;
      const i = owner.get(h.object);
      if (i === undefined) continue;
      const w = h.point.clone().applyMatrix4(inv);
      return { body: i, depth: -h.point.clone().applyMatrix4(cam.matrixWorldInverse).z, world: [w.x, w.y, w.z] };
    }
    return null;
  }

  /** The bodies marked (F-3): `hovered` under the pointer or its row in
   *  the list, `selected` the one chosen for the read-out (null: none). */
  setMarks(hovered: number | null, selected: number | null): void {
    if (hovered === this.hovered && selected === this.selected) return;
    const was = this.selected;
    this.hovered = hovered;
    this.selected = selected;
    this.bodies.forEach((b, i) => this.paintMark(b, i));
    // a screw's pitch line marked with its body (rung X.7)
    if (this.screwInfo.length) this.layScrews(this.current);
    // a joint's mark with its body (rung AC.9)
    if (this.jointInfo.length) this.layJoints(this.current);
    // the body chosen boxed (rung M.2; rounds 1 and 3: only its row was
    // marked, the lightened surface lost on a small or hidden part)
    if (was !== selected) {
      this.dropBox("select");
      if (selected !== null) this.selectBox = this.markBox(selected, this.marksOf(selected).selection);
    }
    this.needsRender = true;
  }

  // ---- the marks (rung M.2) ------------------------------------------------

  /** A box round body `i` as drawn (its mesh, glyphs and marker, in its own
   *  frame, a margin out), a child of its object so it follows its pose;
   *  its lines over everything. */
  private markBox(i: number, colour: string): THREE.LineSegments | null {
    const b = this.bodies[i];
    if (!b) return null;
    const box = localBox(b.object);
    if (box.isEmpty()) return null;
    const size = box.getSize(new THREE.Vector3());
    // a margin of the box's size, at least a fraction of the model's (a
    // flat plate's box is not flat)
    const m = Math.max(MARK_BOX_MARGIN * Math.max(size.x, size.y, size.z), 1e-3 * this.size);
    box.expandByScalar(m);
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(boxEdges(box.min.toArray(), box.max.toArray()), 3));
    const lines = new THREE.LineSegments(g, new THREE.LineBasicMaterial({ color: colour, depthTest: false, depthWrite: false, transparent: true }));
    lines.renderOrder = MARK_ORDER;
    lines.userData.mark = true;
    lines.name = `${b.info.name}:mark`;
    b.object.add(lines);
    this.needsRender = true;
    return lines;
  }

  private dropBox(which: "select" | "event"): void {
    const l = which === "select" ? this.selectBox : this.eventBox;
    if (!l) return;
    l.parent?.remove(l);
    l.geometry.dispose();
    (l.material as THREE.Material).dispose();
    if (which === "select") this.selectBox = null;
    else this.eventBox = null;
    this.needsRender = true;
  }

  /** Body `i`'s boxes made again, if it has any (what is drawn of it
   *  changed: a mesh in, a glyph widened). */
  private boxesFor(i: number): void {
    if (i === this.selected) {
      this.dropBox("select");
      this.selectBox = this.markBox(i, this.marksOf(i).selection);
    }
    if (this.eventMark?.body === i) {
      this.dropBox("event");
      this.eventBox = this.markBox(i, this.marksOf(i).event);
    }
  }

  /** The boxes in the theme's colours. */
  private paintBoxes(): void {
    if (this.selectBox && this.selected !== null) (this.selectBox.material as THREE.LineBasicMaterial).color.set(this.marksOf(this.selected).selection);
    const eb = this.eventMark?.body;
    if (this.eventBox && eb !== null && eb !== undefined) (this.eventBox.material as THREE.LineBasicMaterial).color.set(this.marksOf(eb).event);
    // the selected cable's or spring's sleeve too (rung F.9: it kept the
    // theme it was laid in until the frame moved)
    if (this.chosenDrawn) paintMark(this.chosenDrawn.material as THREE.MeshBasicMaterial, this.chosenSleeveMark());
    const ec = this.eventMark?.cable;
    if (ec !== null && ec !== undefined) {
      const ev = this.cordMarksOf(ec);
      for (const o of this.eventDrawn) {
        // the sleeve at its blend, the dot opaque, each measured so
        if (o instanceof THREE.Mesh) paintMark(o.material as THREE.MeshBasicMaterial, o.userData.segments ? ev.event : ev.eventDot);
      }
    }
  }

  /** The event chosen marked (eventmark.ts: its body boxed, its segment
   *  or node's arc sleeved, its point dotted), or none (null).  The cord's
   *  part follows the frame shown (layCables). */
  setEventMark(m: EventMark | null): void {
    this.eventMark = m;
    this.dropBox("event");
    if (m?.body !== null && m?.body !== undefined) this.eventBox = this.markBox(m.body, this.marksOf(m.body).event);
    this.layEventMark();
    this.layTwistMarks();
    this.needsRender = true;
  }

  /** The cable or spring selected (rung F.8, selection.ts; null: none, or
   *  a body, which setMarks boxes): marked as a selected body is, in the
   *  theme's selection colour over everything - a see-through sleeve over
   *  the cord's drawn line or the coil's (the event sleeve's form, M.2),
   *  this many times the wire's drawn radius and never under
   *  MARK_SLEEVE_PX across at the orbit target, so it shows on the tube
   *  close up and over the hairline at the home view (F.7), and the cord's
   *  tension colour still reads through it.  It follows the frame shown
   *  (laid with the springs, after the cords: laySprings). */
  setChosenLine(sel: { kind: "cable" | "spring"; index: number } | null): void {
    const same = sel === null ? this.chosenLine === null : this.chosenLine !== null && this.chosenLine.kind === sel.kind && this.chosenLine.index === sel.index;
    if (same) return;
    this.chosenLine = sel ? { kind: sel.kind, index: sel.index } : null;
    this.layChosen();
    this.layTwistMarks();
    this.needsRender = true;
  }

  private dropChosen(): void {
    const m = this.chosenDrawn;
    if (!m) return;
    m.parent?.remove(m);
    m.geometry.dispose();
    (m.material as THREE.Material).dispose();
    this.chosenDrawn = null;
    this.needsRender = true;
  }

  /** The selected line's points as drawn now (the world, metres) and its
   *  wire's drawn radius, or null where it is not drawn (hidden, its body
   *  hidden, no frame). */
  private chosenPoints(): { points: ArrayLike<number>; r0: number } | null {
    return this.chosenLine ? this.linePoints(this.chosenLine) : null;
  }

  /** A cable's or a spring's points as drawn now (the world, metres) and
   *  its wire's drawn radius, or null where it is not drawn: the selected
   *  line's sleeve (chosenPoints) and the popup's anchor (rung L.4,
   *  lineAnchorPoints) from the one place. */
  private linePoints(c: { kind: "cable" | "spring"; index: number }): { points: ArrayLike<number>; r0: number } | null {
    if (c.kind === "cable") {
      const rope = this.ropes[c.index];
      return rope && rope.points.length >= 6 ? { points: rope.points, r0: this.cordR0[c.index] ?? 0 } : null;
    }
    const e = this.springAt[c.index];
    const sh = e ? this.springShape(c.index, e) : null;
    if (!e || !sh) return null;
    // its widest segment (rung AN.9: a strut's barrel), so the sleeve covers the whole tube
    return { points: sh.points, r0: cordRadius(Math.max(...sh.radii), this.thickness) };
  }

  private layChosen(): void {
    this.dropChosen();
    const at = this.chosenPoints();
    if (!at) return;
    // the selection colour, moved the least step that shows over the
    // line's colour as it is drawn now, a tube or the hairline (rung F.9,
    // theme.ts cordMarks); a cord by its tension measured on the colour
    // its load gives it at this frame
    const sel = this.chosenSleeveMark();
    const colour: RGB = [0, 0, 0];
    new THREE.Color(sel.colour).toArray(colour);
    const r = Math.max(MARK_SLEEVE_RADII * at.r0, (MARK_SLEEVE_PX / 2) * this.pixelM);
    const n = at.points.length / 3 - 1;
    const t = new TubeBuffer();
    t.add(at.points, new Array<RGB>(n).fill(colour), new Array<RGB>(n).fill(colour), new Array<number>(n).fill(r), new Array<number>(n).fill(r));
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(t.position.slice(0, 3 * t.vertices), 3));
    g.setIndex(new THREE.BufferAttribute(t.index.slice(0, t.indices), 1));
    const sleeve = new THREE.Mesh(
      g,
      new THREE.MeshBasicMaterial({ color: sel.colour, transparent: true, opacity: sel.opacity, depthTest: false, depthWrite: false, side: THREE.DoubleSide }),
    );
    sleeve.renderOrder = MARK_ORDER;
    sleeve.frustumCulled = false;
    sleeve.userData.mark = true;
    sleeve.userData.chosenAs = sel.chosen;
    sleeve.userData.chosen = { ...this.chosenLine, radius: r, segments: n };
    this.world.add(sleeve);
    this.chosenDrawn = sleeve;
    this.needsRender = true;
  }

  /** The selected cable's or spring's sleeve as drawn (rung F.9): its
   *  colour, its opacity and which it is (theme.ts lineMarkOn). */
  private chosenSleeveMark(): LineMark {
    const c = this.chosenLine;
    if (!c) return { colour: this.palette.selection, opacity: MARK_SLEEVE_OPACITY, chosen: "palette" };
    if (c.kind === "spring") {
      const z = this.springCoil[c.index];
      const r0 = z ? cordRadius(z.wire / 2, this.thickness) : 0;
      return cordMarks(this.palette, this.springUse(c.index).colour!, this.lineDrawn(r0)).selection;
    }
    return this.cordMarksOf(c.index).selection;
  }

  /** How a line of drawn radius `r0` (scene metres) is seen at the orbit
   *  target's pixel (the one its marks' widths are sized by): a tube, or
   *  the hairline where the tube is under its threshold (camera.ts
   *  hairlineShown).  A camera move that changes the pixel past
   *  PIXEL_RELAY lays the cords and their marks again, so the marks follow. */
  private lineDrawn(r0: number): LineDrawn {
    return hairlineShown(r0, this.pixelM) ? "hairline" : "tube";
  }

  /** Cable `j`'s marks (rung F.9, theme.ts cordMarks): the selection's
   *  sleeve and the event's sleeve and dot, measured on the colour its cord
   *  is drawn in now (the scene's, the route's grey, or its tension's at
   *  the frame shown), as a tube or as the hairline. */
  private cordMarksOf(j: number): { selection: LineMark; event: LineMark; eventDot: LineMark } {
    const colour = this.cordDrawnColour[j] ?? (this.ov("cables", j) ?? cableColour(this.cableInfo[j]?.color, this.cableBy, this.routeOnly, this.palette)).colour ?? this.palette.route;
    return cordMarks(this.palette, colour, this.lineDrawn(this.cordR0[j] ?? 0));
  }

  /** For the tests: the selected cable's or spring's sleeve as drawn (its
   *  kind, index, radius in display units and segments, its colour), or
   *  null. */
  get chosenMark(): { kind: string; index: number; radius: number; segments: number; colour: string; opacity: number; chosen: string; pixelM: number; under: { colour: string | null; drawn: LineDrawn } } | null {
    const m = this.chosenDrawn;
    if (!m) return null;
    const u = m.userData.chosen as { kind: string; index: number; radius: number; segments: number };
    // what the sleeve was measured on (rung F.9): a cable's colour as
    // drawn, a spring's own, as a tube or the hairline
    const z = u.kind === "spring" ? this.springCoil[u.index] : undefined;
    const under =
      u.kind === "spring"
        ? { colour: this.springUse(u.index).colour, drawn: this.lineDrawn(z ? cordRadius(z.wire / 2, this.thickness) : 0) }
        : { colour: this.cordDrawnColour[u.index] ?? null, drawn: this.lineDrawn(this.cordR0[u.index] ?? 0) };
    const mat = m.material as THREE.MeshBasicMaterial;
    return { ...u, colour: "#" + mat.color.getHexString(), opacity: mat.opacity, chosen: m.userData.chosenAs as string, pixelM: this.pixelM, under };
  }

  /** Cord `j`'s length at frame `f` (null: the frame shown; m): the laid
   *  rope's chords and what its line does not draw (rope.ts, ropeLength
   *  and `undrawn`), with the part wound on drums; null where it is not
   *  laid (hidden). */
  cordLength(j: number, f: Frame | null = null): { total: number; stored: number } | null {
    const r = f === null || f === this.current ? this.ropes[j] : this.layRopesAt(f)[j];
    if (!r) return null;
    const L = ropeLength(r);
    return { total: L.total + r.undrawn, stored: L.stored };
  }

  /** Spring `k`'s length at the frame shown (m), between its ends as
   *  drawn; null where it is not drawn. */
  springLength(k: number): number | null {
    const e = this.springAt[k];
    if (!e) return null;
    return Math.hypot(e[1][0] - e[0][0], e[1][1] - e[0][1], e[1][2] - e[0][2]);
  }

  private dropEventDrawn(): void {
    for (const o of this.eventDrawn) {
      o.parent?.remove(o);
      if (o instanceof THREE.Mesh) {
        o.geometry.dispose();
        (o.material as THREE.Material).dispose();
        this.sized.delete(o);
      }
    }
    this.eventDrawn = [];
  }

  /** The event's place on its cord at the frame shown: a sleeve over the
   *  drawn segments it names (wider than the cord, see-through, over
   *  everything), or a dot at its point where nothing is drawn round it. */
  private layEventMark(): void {
    this.dropEventDrawn();
    const m = this.eventMark;
    // a coupling's event (coupling_band, rung U.7): the dot where its teeth
    // mesh at the frame shown, in the event's colour measured on the
    // coupling's (theme.ts cordMarks, as a cord's dot is)
    // a loop's event (loop_singular, rung W.7): the dot at its first
    // pin's joined point at the frame shown, measured on the pin's colour
    // a joint spring's travel (spring_travel, rung X.7): the dot at its
    // coil's centre at the frame shown, measured on its colour now
    // a contact's event (contact_close, contact_open, contact_past, rung
    // Y.8): the dot at its contact point at the frame shown (the run's, open
    // or closed), measured on its mark's colour (the ramp's peak where it is
    // not drawn)
    // a law's event (law_open, law_close, law_past, rung Z.7): the dot at
    // the follower's point at the frame shown (body_b's pose, drawn or
    // hidden), measured on its profile's colour (the ramp's peak where it
    // is not drawn)
    // a force law's event (magnet_release, bumper_strike, rung AD.7): the
    // dot at its glyph's own place at the frame shown (drawn or hidden),
    // measured on its kind's colour
    // a stop's event (joint_past_stop, rung AH.1): the dot at face a's
    // centre placed by body_a's pose at the frame shown (stop.ts stopDot,
    // drawn or hidden), measured on its colour at that frame
    if (m?.stop !== undefined) {
      const info = this.stInfo[m.stop];
      const p = info ? stopDot(info, this.size, (i) => this.poseAt(this.current, i)) : null;
      if (!p) return;
      const ev = cordMarks(this.palette, this.stopColour(m.stop, this.current).colour, "hairline").eventDot;
      const dot = this.dot(p, ev.colour, MARK_DOT_PX);
      dot.userData.chosenAs = ev.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (m?.force !== undefined) {
      const p = this.forceDotAt(m.force, this.current);
      if (!p) return;
      const ev = cordMarks(this.palette, this.ov("forces", m.force)?.colour ?? this.fColours[m.force] ?? this.palette.spring, "hairline").eventDot;
      const dot = this.dot(p, ev.colour, MARK_DOT_PX);
      dot.userData.chosenAs = ev.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (m?.law !== undefined) {
      const p = this.lawPointAt(m.law, this.current);
      if (!p) return;
      const ev = cordMarks(this.palette, this.lwNow[m.law]?.colour ?? this.palette.ramp[this.palette.ramp.length - 1] ?? "#ffffff", "tube").eventDot;
      const dot = this.dot(p, ev.colour, MARK_DOT_PX);
      dot.userData.chosenAs = ev.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (m?.contact !== undefined) {
      const k = m.contact;
      const i = this.ctSeries(k);
      const p = i >= 0 ? this.current?.contacts?.point[i] : undefined;
      if (!p || !p.every(Number.isFinite)) return;
      const ev = cordMarks(this.palette, this.ctNow[k]?.colour ?? this.palette.ramp[this.palette.ramp.length - 1] ?? "#ffffff", "tube").eventDot;
      const dot = this.dot(p, ev.colour, MARK_DOT_PX);
      dot.userData.chosenAs = ev.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (m?.jointSpring !== undefined) {
      const at = this.jsNow[m.jointSpring];
      if (!at) return;
      const ev = cordMarks(this.palette, at.colour, "hairline").eventDot;
      const dot = this.dot(at.centre, ev.colour, MARK_DOT_PX);
      dot.userData.chosenAs = ev.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (m?.pin !== undefined) {
      const info = this.pinInfo[m.pin];
      const at = info ? pinAt(info, (i) => this.poseAt(this.current, i)) : null;
      if (!at) return;
      const ev = cordMarks(this.palette, this.palette.pin, "tube").eventDot;
      const dot = this.dot(at.centre, ev.colour, MARK_DOT_PX);
      dot.userData.chosenAs = ev.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (m?.coupling !== undefined) {
      const at = this.couplingMeshAt(m.coupling);
      if (!at) return;
      const ev = cordMarks(this.palette, this.palette.coupling, "hairline").eventDot;
      const dot = this.dot(at, ev.colour, MARK_DOT_PX);
      dot.userData.chosenAs = ev.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (!m || m.cable === null) return;
    const rope = this.ropes[m.cable];
    if (!rope) return;
    const nodes = this.ropeNodes[m.cable] ?? null;
    let segs = markedSegments(m, rope.place, rope.places, nodes);
    // a sleeve's segment (rung K.8): its own chords, between the vertices
    // of the runners the solve put at its ends (runner.ts segmentChords)
    const own = this.runnerInfo.map((r, k) => ({ r, at: this.runnerAt[k] })).filter((x) => x.r.cable_index === m.cable).sort((a, b) => a.r.node - b.r.node);
    if (m.twist !== undefined && m.segment !== null && own.length) {
      if (own.some((x) => !x.at)) segs = [];
      else {
        const splits = nearestVertices(rope.points, own.map((x) => x.at!.place)).map((v) => v.index);
        const [from, to] = segmentChords(m.segment, splits, rope.points.length / 3);
        segs = segs.filter((s) => s >= from && s < to);
      }
    }
    // the event's colour measured on the cord's (rung F.9, cordMarks): a
    // cable in the event's own colour gets a sleeve and dot that show on it
    const marks = this.cordMarksOf(m.cable);
    const ev = marks.event;
    const colour: RGB = [0, 0, 0];
    new THREE.Color(ev.colour).toArray(colour);
    // a runner's event (runner_end, rung K.8): the dot at its place at the
    // frame shown, where the solve has moved it along its guide
    if (m.runner !== undefined) {
      const at = this.runnerAt[m.runner];
      if (!at) return;
      const dot = this.dot([at.place[0], at.place[1], at.place[2]], marks.eventDot.colour, MARK_DOT_PX);
      dot.userData.chosenAs = marks.eventDot.chosen;
      this.eventDrawn.push(dot);
      return;
    }
    if (segs.length) {
      const t = new TubeBuffer();
      const r = Math.max(MARK_SLEEVE_RADII * (this.cordR0[m.cable] ?? 0), (MARK_SLEEVE_PX / 2) * this.pixelM);
      // each run of consecutive segments one tube
      let k = 0;
      while (k < segs.length) {
        let e = k;
        while (e + 1 < segs.length && segs[e + 1] === segs[e]! + 1) e++;
        const pts = rope.points.slice(3 * segs[k]!, 3 * (segs[e]! + 2));
        const n = e - k + 1;
        t.add(pts, new Array<RGB>(n).fill(colour), new Array<RGB>(n).fill(colour), new Array<number>(n).fill(r), new Array<number>(n).fill(r));
        k = e + 1;
      }
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(t.position.slice(0, 3 * t.vertices), 3));
      g.setIndex(new THREE.BufferAttribute(t.index.slice(0, t.indices), 1));
      const sleeve = new THREE.Mesh(
        g,
        new THREE.MeshBasicMaterial({ color: ev.colour, transparent: true, opacity: ev.opacity, depthTest: false, depthWrite: false, side: THREE.DoubleSide }),
      );
      sleeve.renderOrder = MARK_ORDER;
      sleeve.frustumCulled = false;
      sleeve.userData.mark = true;
      sleeve.userData.segments = segs;
      sleeve.userData.chosenAs = ev.chosen;
      // the drawn points it covers (the world, metres), for a framing of
      // the event (rung M.5, eventParts)
      sleeve.userData.points = segs.flatMap((j) => [0, 1].map((e) => [rope.points[3 * (j + e)]!, rope.points[3 * (j + e) + 1]!, rope.points[3 * (j + e) + 2]!]));
      this.world.add(sleeve);
      this.eventDrawn.push(sleeve);
      // a belt's slip (rung AB.7, eventmark.ts `pulley`): its dot at the
      // pulley as well, below
      if (!m.pulley) return;
    }
    // no segment drawn (or a belt's slip): the point (the frames'
    // polyline, or a scene alone's route as laid)
    const pts: ArrayLike<number> = this.current ? (this.current.cables[m.cable]?.points ?? []) : (this.cableInfo[m.cable]?.route ?? []).flat();
    const k = markedPoint(m, nodes, Math.floor(pts.length / 3));
    if (k === null) return;
    // the dot is opaque, and its colour measured opaque (cordMarks)
    const dot = this.dot([pts[3 * k]!, pts[3 * k + 1]!, pts[3 * k + 2]!], marks.eventDot.colour, MARK_DOT_PX);
    dot.userData.chosenAs = marks.eventDot.chosen;
    this.eventDrawn.push(dot);
  }

  /** A dot at a world point (metres), `px` pixels in radius at any zoom,
   *  over everything. */
  private dot(p: [number, number, number], colour: string, px: number): THREE.Mesh {
    const r = this.size * 1e-3;
    const m = new THREE.Mesh(new THREE.SphereGeometry(r, 16, 12), new THREE.MeshBasicMaterial({ color: colour, depthTest: false, depthWrite: false, transparent: true }));
    m.position.set(...p);
    m.renderOrder = MARK_ORDER + 1;
    m.userData.mark = true;
    this.sizeOnScreen(m, r, px, true);
    this.world.add(m);
    this.needsRender = true;
    return m;
  }

  /** For the tests: the marks as drawn - the body boxed as chosen and as
   *  the event's, each box's corners in the world (metres) at the frame
   *  shown; the event's sleeved segments and dot (world). */
  marksDrawn(): { selection: { body: number | null; min: number[]; max: number[] } | null; eventBox: { body: number | null; min: number[]; max: number[] } | null; eventSegments: number[] | null; eventDot: number[] | null; eventCordColour: string | null; eventCordOpacity: number | null; eventCordChosen: string | null; eventCordUnder: { colour: string | null; drawn: LineDrawn } | null } {
    this.world.updateMatrixWorld(true);
    const inv = new THREE.Matrix4().copy(this.world.matrixWorld).invert();
    const boxOf = (l: THREE.LineSegments | null, body: number | null) => {
      if (!l) return null;
      l.updateMatrixWorld(true);
      const pos = l.geometry.getAttribute("position") as THREE.BufferAttribute;
      const bx = new THREE.Box3();
      const v = new THREE.Vector3();
      for (let k = 0; k < pos.count; k++) bx.expandByPoint(v.fromBufferAttribute(pos, k).applyMatrix4(l.matrixWorld).applyMatrix4(inv));
      return { body, min: bx.min.toArray(), max: bx.max.toArray() };
    };
    const sleeve = this.eventDrawn.find((o) => o.userData.segments);
    const dotM = this.eventDrawn.find((o) => !o.userData.segments);
    const on = sleeve ?? dotM;
    const ec = this.eventMark?.cable;
    return {
      selection: boxOf(this.selectBox, this.selected),
      eventBox: boxOf(this.eventBox, this.eventMark?.body ?? null),
      eventSegments: sleeve ? [...(sleeve.userData.segments as number[])] : null,
      eventDot: dotM ? dotM.position.toArray() : null,
      // the sleeve's or the dot's colour as drawn (rung F.9)
      eventCordColour: on instanceof THREE.Mesh ? "#" + (on.material as THREE.MeshBasicMaterial).color.getHexString() : null,
      // its opacity and which it is (the palette's, a step, or ink or
      // paper; theme.ts lineMarkOn), so the tests measure it as seen
      eventCordOpacity: on instanceof THREE.Mesh ? (on.material as THREE.MeshBasicMaterial).opacity : null,
      eventCordChosen: on ? ((on.userData.chosenAs as string | undefined) ?? null) : null,
      // what the event's sleeve or dot was measured on: its cord's colour
      // as drawn and whether it is seen as a tube or the hairline
      eventCordUnder: ec === null || ec === undefined ? null : { colour: this.cordDrawnColour[ec] ?? null, drawn: this.lineDrawn(this.cordR0[ec] ?? 0) },
    };
  }

  /** The chosen event's mark as drawn now, as points of the world
   *  (metres), by part: its body box's corners, its sleeve's points, its
   *  dot (rung M.5: what a framing of the event fits; eventframe.ts,
   *  eventFramePoints). */
  eventParts(): MarkParts {
    const d = this.marksDrawn();
    const sleeve = this.eventDrawn.find((o) => o.userData.points);
    return {
      box: d.eventBox ? [d.eventBox.min, d.eventBox.max] : [],
      sleeve: sleeve ? (sleeve.userData.points as number[][]) : [],
      dot: d.eventDot ? [d.eventDot] : [],
    };
  }

  /** The model's largest extent as fitted (metres): what an event's
   *  framing takes its least radius from. */
  get modelSize(): number {
    return this.size;
  }

  /** The camera framed on a sphere of the world (metres; rung M.5, a
   *  chosen event framed by the user): looking from where it looks now,
   *  the sphere's centre at the centre of the part of the view no panel
   *  covers and the sphere filling it as the home view fills it with the
   *  model, within the zoom's bounds.  A move the user asked for, so the
   *  app's own framings do not undo it (framing.ts: the camera touched). */
  frameSphere(centre: [number, number, number], radius: number, animate = false): void {
    const from: Pose = { position: this.camera.position.toArray(), target: this.controls.target.toArray() };
    this.ease = null;
    this.world.updateMatrixWorld(true);
    const t = new THREE.Vector3(...centre).applyMatrix4(this.world.matrixWorld);
    const dir = new THREE.Vector3().subVectors(this.camera.position, this.controls.target);
    if (dir.lengthSq() === 0) dir.copy(this.homeDir);
    this.offsetOn = true;
    this.fitFree = this.free;
    this.applyOffset();
    const H = this.container.clientHeight || window.innerHeight;
    const r = (radius * FIT_UNITS) / this.size;
    const d = Math.min(Math.max(homeDistance(r, this.camera.fov, H, this.freeRect(), HOME_FILL), this.zoomMin), this.zoomMax);
    this.controls.target.copy(t);
    this.camera.position.copy(t).add(dir.setLength(d));
    this.controls.update();
    this.touched = true;
    this.needsRender = true;
    if (animate && !this.reducedMotion) {
      const to: Pose = { position: this.camera.position.toArray(), target: this.controls.target.toArray() };
      this.ease = { from, to, start: performance.now(), ms: EASE_MS };
      this.camera.position.fromArray(from.position);
      this.controls.target.fromArray(from.target);
    }
  }

  /** For the tests (rung AH.9): each body's surface drawn as a mesh (its
   *  STL, or the shape the scene gives it, shape.ts), at the frame shown:
   *  its triangles, its material's colour ("#rrggbb"), whether it is shown
   *  and clipped by the section, and its vertices' least and greatest
   *  coordinates in the world (metres, the scene's frame).  A marker is
   *  not one (markersDrawn). */
  meshesDrawn(): { body: number; faces: number; colour: string; shown: boolean; clipped: boolean; lo: number[]; hi: number[] }[] {
    this.world.updateMatrixWorld(true);
    const inv = new THREE.Matrix4().copy(this.world.matrixWorld).invert();
    const out: { body: number; faces: number; colour: string; shown: boolean; clipped: boolean; lo: number[]; hi: number[] }[] = [];
    const v = new THREE.Vector3();
    this.bodies.forEach((b, i) => {
      const m = b.mesh;
      if (!m || this.sized.has(m)) return;
      const to = inv.clone().multiply(m.matrixWorld);
      const pos = m.geometry.getAttribute("position");
      const lo = [Infinity, Infinity, Infinity];
      const hi = [-Infinity, -Infinity, -Infinity];
      for (let k = 0; k < pos.count; k++) {
        v.fromBufferAttribute(pos, k).applyMatrix4(to);
        [v.x, v.y, v.z].forEach((x, a) => {
          lo[a] = Math.min(lo[a]!, x);
          hi[a] = Math.max(hi[a]!, x);
        });
      }
      const mat = m.material as THREE.MeshPhongMaterial;
      out.push({ body: i, faces: b.faces, colour: `#${mat.color.getHexString()}`, shown: b.visible && b.object.visible, clipped: (mat.clippingPlanes?.length ?? 0) > 0, lo, hi });
    });
    return out;
  }

  /** For the tests: each marker's radius on screen now (pixels), by body. */
  markersDrawn(): { body: number; px: number; scale: number }[] {
    this.updateSized();
    const cam = this.drawCamera;
    const out: { body: number; px: number; scale: number }[] = [];
    const v = new THREE.Vector3();
    this.bodies.forEach((b, i) => {
      b.object.traverse((o) => {
        if (!(o instanceof THREE.Mesh) || !this.sized.has(o) || o.userData.mark) return;
        o.getWorldPosition(v);
        const depth = -v.applyMatrix4(cam.matrixWorldInverse).z;
        const r = (o.userData.r as number) * this.root.scale.x * o.scale.x;
        out.push({ body: i, px: r / this.pixelAtDepth(depth), scale: o.scale.x });
      });
    });
    return out;
  }

  // ---- the ruler (rung M.2, ruler.ts) ----------------------------------------

  /** A world point (metres) in body `i`'s own frame at the frame shown,
   *  and back: a ruler's point on a body follows it. */
  private bodyFrame(i: number): { origin: THREE.Vector3; q: THREE.Quaternion } | null {
    const p = this.posesOf(this.current)[i];
    if (!p) return null;
    return { origin: new THREE.Vector3(...p.origin), q: new THREE.Quaternion(...p.q) };
  }

  /** The ruler's points (ruler.ts: snapped, world metres at the frame they
   *  were picked); a point on a body is kept in the body's frame and
   *  follows it. */
  setRuler(points: { world: [number, number, number]; body: number | null }[]): void {
    this.rulerPoints = points.map((p) => {
      const f = p.body !== null ? this.bodyFrame(p.body) : null;
      if (!f) return { world: p.world, body: null, local: null };
      const l = new THREE.Vector3(...p.world).sub(f.origin).applyQuaternion(f.q.clone().invert());
      return { world: p.world, body: p.body, local: [l.x, l.y, l.z] };
    });
    this.drawRuler();
  }

  /** The point a click would pick (ruler.ts, snap), shown as a dot; null:
   *  none. */
  setRulerHover(p: [number, number, number] | null): void {
    const same = p === null ? this.rulerHoverAt === null : this.rulerHoverAt !== null && p.every((v, k) => v === this.rulerHoverAt![k]);
    if (same) return;
    this.rulerHoverAt = p;
    this.drawRuler();
  }

  /** The ruler's points where they are at the frame shown (world metres). */
  rulerWorld(): [number, number, number][] {
    return this.rulerPoints.map((p) => {
      if (p.body === null || !p.local) return p.world;
      const f = this.bodyFrame(p.body);
      if (!f) return p.world;
      const w = new THREE.Vector3(...p.local).applyQuaternion(f.q).add(f.origin);
      return [w.x, w.y, w.z];
    });
  }

  private dropRulerDrawn(): void {
    for (const o of this.rulerDrawn) {
      o.parent?.remove(o);
      if (o instanceof THREE.Mesh || o instanceof THREE.LineSegments) {
        o.geometry.dispose();
        (o.material as THREE.Material).dispose();
        if (o instanceof THREE.Mesh) this.sized.delete(o);
      }
    }
    this.rulerDrawn = [];
  }

  /** The ruler drawn at the frame shown: a dot at each point, a line
   *  between each two in order (an angle's two lines meet at its corner),
   *  the point a click would pick a fainter dot; over everything. */
  private drawRuler(): void {
    this.dropRulerDrawn();
    const at = this.rulerWorld();
    for (const p of at) this.rulerDrawn.push(this.dot(p, this.palette.ruler, RULER_DOT_PX));
    if (at.length >= 2) {
      const flat: number[] = [];
      for (let k = 0; k + 1 < at.length; k++) flat.push(...at[k]!, ...at[k + 1]!);
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(flat, 3));
      const l = new THREE.LineSegments(g, new THREE.LineBasicMaterial({ color: this.palette.ruler, depthTest: false, depthWrite: false, transparent: true }));
      l.renderOrder = MARK_ORDER;
      l.frustumCulled = false;
      l.userData.mark = true;
      this.world.add(l);
      this.rulerDrawn.push(l);
    }
    if (this.rulerHoverAt) {
      const h = this.dot(this.rulerHoverAt, this.palette.ruler, RULER_DOT_PX);
      (h.material as THREE.MeshBasicMaterial).opacity = 0.5;
      this.rulerDrawn.push(h);
    }
    this.needsRender = true;
  }

  /** What the ruler snaps to (ruler.ts): each visible body's frame and each
   *  visible cord's points at the frame shown (world metres), named. */
  rulerCandidates(): { kind: "frame" | "cord"; world: [number, number, number]; body: number | null; label: string }[] {
    const out: { kind: "frame" | "cord"; world: [number, number, number]; body: number | null; label: string }[] = [];
    this.posesOf(this.current).forEach((p, i) => {
      const b = this.bodies[i];
      // a body at opacity 0 is not drawn, so nothing of it snaps (the pick's
      // rule, pickBodyHit; M.5's verifier, L-1: the surface stopped at C-1,
      // the frame point did not)
      if (b?.visible && b.opacity > 0) out.push({ kind: "frame", world: p.origin, body: i, label: `the frame of ${b.info.name}` });
    });
    this.cableInfo.forEach((c, j) => {
      if (!this.cableShown(j)) return;
      const pts: ArrayLike<number> = this.current ? (this.current.cables[j]?.points ?? []) : (c.route ?? []).flat();
      // a closed cord's repeated last point is not offered (rung AE.5)
      cordSnapPoints(pts, c.closed === true).forEach((world, k) => out.push({ kind: "cord", world, body: null, label: `point ${k} of ${c.name}` }));
    });
    return out;
  }

  // ---- two times side by side (rung M.3, compare.ts) ----------------------------

  /** The pinned frame's bodies drawn as a ghost with the frame shown (null:
   *  none).  Each visible body's mesh, marker and glyphs, at the pinned
   *  frame's pose, in its own colour, see-through (GHOST_OPACITY) and
   *  writing no depth, so the frame shown is seen through it and in front
   *  of it alike; cut by the section as the bodies are.  The ghost shares
   *  the bodies' geometry (nothing is copied to the GPU) and is made again
   *  at the next render when what a body draws changes (a mesh at another
   *  detail, a glyph, a body hidden). */
  setGhost(f: Frame | null): void {
    this.ghostFrame = f;
    if (f === null) this.dropGhost();
    else this.buildGhost();
    this.needsRender = true;
  }

  private dropGhost(): void {
    this.ghost?.parent?.remove(this.ghost);
    this.ghost?.traverse((o) => {
      if (o instanceof THREE.Mesh) this.sized.delete(o);
    });
    for (const m of this.ghostMaterials) m.dispose();
    this.ghost = null;
    this.ghostMaterials = [];
    this.ghostDirty = false;
  }

  private buildGhost(): void {
    this.dropGhost();
    const f = this.ghostFrame;
    if (!f) return;
    const group = new THREE.Group();
    group.name = "ghost";
    this.bodies.forEach((b, i) => {
      if (!b.visible || 3 * i + 2 >= f.X.length) return;
      const mat = new THREE.MeshBasicMaterial({ color: b.material.color, transparent: true, opacity: GHOST_OPACITY, depthWrite: false, side: THREE.DoubleSide });
      const line = new THREE.LineBasicMaterial({ color: b.material.color, transparent: true, opacity: GHOST_OPACITY, depthWrite: false });
      this.ghostMaterials.push(mat, line);
      const o = new THREE.Object3D();
      o.name = b.info.name;
      o.position.fromArray(f.X, 3 * i);
      o.quaternion.fromArray(f.Q, 4 * i);
      const parts: THREE.Object3D[] = [];
      if (b.mesh) parts.push(b.mesh.clone(false));
      for (const g of b.glyphs) parts.push(g.object.clone(true));
      for (const p of parts) {
        p.traverse((x) => {
          if (x instanceof THREE.Mesh) {
            x.material = mat;
            // a marker drawn at a size on screen keeps that size (updateSized)
            if (x.userData.screenSized) this.sized.add(x);
          } else if (x instanceof THREE.LineSegments || x instanceof THREE.Line) x.material = line;
          x.renderOrder = GHOST_ORDER;
        });
        o.add(p);
      }
      if (parts.length) group.add(o);
    });
    this.world.add(group);
    this.ghost = group;
    this.clipGhost();
    this.needsRender = true;
  }

  /** The ghost cut by the section as the bodies are. */
  private clipGhost(): void {
    const planes = this.cutting ? [this.clipPlane] : [];
    for (const m of this.ghostMaterials) {
      if ((m.clippingPlanes?.length ?? 0) === planes.length && m.clippingPlanes?.[0] === planes[0]) continue;
      m.clippingPlanes = planes;
      m.needsUpdate = true;
    }
  }

  /** For the tests: the ghost's bodies and their positions (world
   *  metres), or null when no frame is pinned. */
  ghostDrawn(): { body: string; position: [number, number, number] }[] | null {
    if (!this.ghost) return null;
    return this.ghost.children.map((o) => ({ body: o.name, position: [o.position.x, o.position.y, o.position.z] }));
  }

  // ---- the picture (rung M.3, export.ts) -------------------------------------------

  /** The largest side a picture can have here: the GPU's largest render
   *  buffer and viewport, the smaller. */
  get maxImageSide(): number {
    const gl = this.renderer.getContext();
    const rb = gl.getParameter(gl.MAX_RENDERBUFFER_SIZE) as number;
    const vp = gl.getParameter(gl.MAX_VIEWPORT_DIMS) as Int32Array | number[];
    return Math.min(rb, vp[0] ?? rb, vp[1] ?? rb);
  }

  /** The view's size now (CSS px). */
  get viewSize(): { w: number; h: number } {
    return { w: this.container.clientWidth, h: this.container.clientHeight };
  }

  /** The 3-D view drawn into a canvas of its own, `scale` times the view's
   *  size in CSS pixels (1: the window's size, whatever the screen's pixel
   *  ratio): the frame shown, from the camera as it is, the view's offset
   *  kept (the picture is what the window shows).  The drawing buffer is
   *  set to the size for one render and put back; a buffer the GPU did not
   *  give at that size (its limits: export.ts imageScales offers none
   *  over them) is null, never a smaller picture passed off as asked. */
  snapshot(scale: number): HTMLCanvasElement | null {
    const { w, h } = this.viewSize;
    const tw = Math.round(w * scale);
    const th = Math.round(h * scale);
    if (!(tw > 0) || !(th > 0)) return null;
    const ratio = this.renderer.getPixelRatio();
    const out = document.createElement("canvas");
    out.width = tw;
    out.height = th;
    let ok = false;
    try {
      this.renderer.setPixelRatio(1);
      this.renderer.setSize(tw, th, false);
      const gl = this.renderer.getContext();
      if (gl.drawingBufferWidth === tw && gl.drawingBufferHeight === th) {
        // a marker's least size is in the view's CSS pixels (pixelAtDepth),
        // so at any multiple it is the same share of the picture
        this.updateSized();
        this.renderer.render(this.scene, this.drawCamera);
        const ctx = out.getContext("2d");
        if (ctx) {
          ctx.drawImage(this.renderer.domElement, 0, 0);
          ok = true;
        }
      }
    } finally {
      this.renderer.setPixelRatio(ratio);
      this.renderer.setSize(w, h, false);
      this.updateSized();
      this.renderer.render(this.scene, this.drawCamera);
      this.needsRender = true;
    }
    return ok ? out : null;
  }

  // ---- the camera kept across a reload (rung M.2, viewmemory.ts) ---------------

  /** The camera in the world (metres): where it is and what it looks at. */
  cameraWorld(): { position: [number, number, number]; target: [number, number, number] } {
    this.world.updateMatrixWorld(true);
    const inv = new THREE.Matrix4().copy(this.world.matrixWorld).invert();
    const p = this.camera.position.clone().applyMatrix4(inv);
    const t = this.controls.target.clone().applyMatrix4(inv);
    return { position: [p.x, p.y, p.z], target: [t.x, t.y, t.z] };
  }

  /** The camera put back where it was in the world (a reload): the
   *  user's own view, so marked as moved by hand (framing.ts: nothing the
   *  app does re-frames it), its distance within the zoom's bounds. */
  setCameraWorld(position: [number, number, number], target: [number, number, number]): void {
    this.world.updateMatrixWorld(true);
    const p = new THREE.Vector3(...position).applyMatrix4(this.world.matrixWorld);
    const t = new THREE.Vector3(...target).applyMatrix4(this.world.matrixWorld);
    const d = p.distanceTo(t);
    if (!(d > 0) || !Number.isFinite(d)) return;
    this.ease = null;
    this.controls.target.copy(t);
    this.camera.position.copy(p);
    if (d < this.zoomMin || d > this.zoomMax) this.camera.position.sub(t).setLength(Math.min(Math.max(d, this.zoomMin), this.zoomMax)).add(t);
    this.controls.update();
    this.touched = true;
    this.needsRender = true;
  }

  /** One body's mark as `hovered` and `selected` say: its surfaces'
   *  emissive colour and its edges' colour (theme.ts, markedEdges). */
  private paintMark(b: BodyView, i: number): void {
    const marked = i === this.selected || i === this.hovered;
    const e = i === this.selected ? SELECTED_EMISSIVE : i === this.hovered ? HOVER_EMISSIVE : 0x000000;
    b.material.emissive.setHex(e);
    for (const m of b.glyphMaterials) if (m instanceof THREE.MeshPhongMaterial) m.emissive.setHex(e);
    if (b.edges) (b.edges.material as THREE.LineBasicMaterial).color.set(marked ? this.marksOf(i).edges : this.palette.edges);
  }

  /** Body `i`'s marks in the theme (rung F.9, theme.ts bodyMarks),
   *  measured to show on the colour it is drawn in, its kind's or its
   *  scene's. */
  private marksOf(i: number): { edges: string; selection: string; event: string } {
    const b = this.bodies[i];
    return b ? bodyMarks(this.palette, this.bodyUse(i)) : { edges: this.palette.markedEdges, selection: this.palette.selection, event: this.palette.eventMark };
  }

  /** The marks as set, for the tests. */
  get marks(): { hovered: number | null; selected: number | null } {
    return { hovered: this.hovered, selected: this.selected };
  }

  /** The grid's cell (F-5): the side of one square, metres: since rung
   *  M.2 a round length in the settings' unit about a tenth of the model
   *  (grid.ts); it changes from run to run, and the legend says it. */
  get gridCell(): number {
    return this.gridCellM;
  }

  /** The rotation from the world (scene metres' frame) to the camera's
   *  (x right, y up, z toward the viewer), row-major: what the corner
   *  triad is drawn with (camera.ts, triad). */
  cameraRotation(): number[] {
    this.camera.updateMatrixWorld();
    const q = this.camera.quaternion.clone().invert().multiply(this.root.quaternion);
    const m = new THREE.Matrix4().makeRotationFromQuaternion(q).elements; // column-major
    return [m[0]!, m[4]!, m[8]!, m[1]!, m[5]!, m[9]!, m[2]!, m[6]!, m[10]!];
  }

  /** For the tests' close-ups: the camera aimed at a world point (metres)
   *  from `distance` metres along the home view's direction. */
  focus(x: number, y: number, z: number, distance: number): void {
    this.world.updateMatrixWorld(true);
    const t = new THREE.Vector3(x, y, z).applyMatrix4(this.world.matrixWorld);
    const d = (distance * FIT_UNITS) / this.size;
    this.ease = null;
    this.offsetOn = false;
    this.applyOffset();
    this.controls.target.copy(t);
    this.camera.position.copy(t).add(CAMERA_HOME.clone().setLength(d));
    this.controls.update();
    this.touched = true;
    this.needsRender = true;
  }

  /** For the tests (rung J.6): the twisted tubes' fibres drawn or not, so
   *  that twist.spec.ts can read the pixels the fibres change and measure
   *  them against the wall drawn beneath. */
  showTwistFibres(on: boolean): void {
    this.twistFibresOn = on;
    if (this.twistLines) this.twistLines.visible = on;
    this.needsRender = true;
  }

  /** For the tests: the camera at a world point looking at another (both
   *  metres) - put in a section's plane, it sees the plane edge-on. */
  lookFrom(from: [number, number, number], target: [number, number, number]): void {
    this.world.updateMatrixWorld(true);
    const t = new THREE.Vector3(...target).applyMatrix4(this.world.matrixWorld);
    this.ease = null;
    this.offsetOn = false;
    this.applyOffset();
    this.controls.target.copy(t);
    this.camera.position.copy(new THREE.Vector3(...from).applyMatrix4(this.world.matrixWorld));
    this.controls.update();
    this.touched = true;
    this.needsRender = true;
  }

  /** A point of the world (metres, as pickBodyHit gives it) in body `i`'s
   *  own frame, so that it moves with the body (rung L.3: the popup's
   *  anchor where a click met the part); null for no such body. */
  bodyLocal(i: number, w: readonly [number, number, number]): [number, number, number] | null {
    const b = this.bodies[i];
    if (!b) return null;
    b.object.updateWorldMatrix(true, false);
    const v = new THREE.Vector3(...w).applyMatrix4(this.world.matrixWorld).applyMatrix4(new THREE.Matrix4().copy(b.object.matrixWorld).invert());
    return [v.x, v.y, v.z];
  }

  /** The popup's anchor on screen (rung L.3, popup.ts, ruling 6 (a): it
   *  follows the part, projected each drawn frame): a point in body `i`'s
   *  own frame (bodyLocal), or with `local` null the corners of its
   *  selection box as drawn (its local box where none is drawn), in client
   *  pixels.  Empty when a point lies behind the camera, or there is no
   *  such body: the popup is hidden then. */
  anchorPoints(i: number, local: readonly [number, number, number] | null): { x: number; y: number }[] {
    const b = this.bodies[i];
    if (!b) return [];
    b.object.updateWorldMatrix(true, true);
    const pts: THREE.Vector3[] = [];
    if (local) pts.push(new THREE.Vector3(...local).applyMatrix4(b.object.matrixWorld));
    else if (i === this.selected && this.selectBox) {
      const l = this.selectBox;
      l.updateWorldMatrix(false, false);
      const pos = l.geometry.getAttribute("position") as THREE.BufferAttribute;
      for (let k = 0; k < pos.count; k++) pts.push(new THREE.Vector3().fromBufferAttribute(pos, k).applyMatrix4(l.matrixWorld));
    } else {
      const box = localBox(b.object);
      if (box.isEmpty()) return [];
      for (let k = 0; k < 8; k++) pts.push(new THREE.Vector3(k & 1 ? box.max.x : box.min.x, k & 2 ? box.max.y : box.min.y, k & 4 ? box.max.z : box.min.z).applyMatrix4(b.object.matrixWorld));
    }
    const r = this.renderer.domElement.getBoundingClientRect();
    const out: { x: number; y: number }[] = [];
    for (const p of pts) {
      const v = p.project(this.drawCamera);
      // behind the camera (or past its far plane): not on the view
      if (!(v.z >= -1 && v.z <= 1)) return [];
      out.push({ x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height });
    }
    return out;
  }

  /** The popup's anchor for a cable or a spring (rung L.4, popup.ts
   *  nearestOnLine, alongLine, lineCorner): its points as drawn now (the
   *  selection's sleeve lies over them), in client pixels, each null where
   *  it lies behind the camera; empty where it is not drawn (hidden, its
   *  body hidden, no frame). */
  lineAnchorPoints(kind: "cable" | "spring", index: number): ({ x: number; y: number } | null)[] {
    const at = this.linePoints({ kind, index });
    if (!at) return [];
    this.world.updateMatrixWorld(true);
    const r = this.renderer.domElement.getBoundingClientRect();
    const out: ({ x: number; y: number } | null)[] = [];
    const v = new THREE.Vector3();
    for (let k = 0; k + 2 < at.points.length; k += 3) {
      v.set(at.points[k]!, at.points[k + 1]!, at.points[k + 2]!).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
      out.push(v.z >= -1 && v.z <= 1 ? { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height } : null);
    }
    return out;
  }

  /** A point of the world (metres) in client pixels: the tests hover a cord. */
  toClient(x: number, y: number, z: number): { x: number; y: number } {
    this.world.updateMatrixWorld(true);
    const v = new THREE.Vector3(x, y, z).applyMatrix4(this.world.matrixWorld).project(this.drawCamera);
    const r = this.renderer.domElement.getBoundingClientRect();
    return { x: r.left + ((v.x + 1) / 2) * r.width, y: r.top + ((1 - v.y) / 2) * r.height };
  }

  /** For the tests: a digest of what is drawn (each drawn segment's
   *  start colour and start point summed, the segments drawn, each cord's). */
  digest(): { X: number[]; colourSum: number[]; pointSum: number; segments: number; cableSegments: number[]; tubeVertices: number } {
    const X = this.bodies.map((b) => [b.object.position.x, b.object.position.y, b.object.position.z, b.object.quaternion.x, b.object.quaternion.y, b.object.quaternion.z, b.object.quaternion.w]).flat();
    const s = [0, 0, 0];
    let p = 0;
    const lc = this.segColour;
    for (let k = 0; k < this.segCount; k++) {
      for (let i = 0; i < 3; i++) s[i]! += lc[6 * k + i]!;
      p += this.segEnds[6 * k]! + this.segEnds[6 * k + 1]! + this.segEnds[6 * k + 2]!;
    }
    // the segments drawn for each cord (rung N.4: a scene alone draws every cord)
    const cableSegments = this.cableInfo.map(() => 0);
    for (let k = 0; k < this.segCount; k++) cableSegments[this.segCable[k]!]!++;
    return { X, colourSum: s, pointSum: p, segments: this.segCount, cableSegments, tubeVertices: this.tubes.vertices };
  }

  /** For the tests (rung B.2): each cable's tube and line as uploaded,
   *  read back from the arrays the GPU was given (the cables mesh's and
   *  the 1-pixel line's attributes), a cable at a time: the least and the
   *  largest of each colour channel over its vertices, the least and the
   *  largest ring radius (tube.ts, `ringRadius`; the ends' caps are not
   *  rings), its r0, and the look it was laid with; since rung AH.6 its
   *  band (null: round) and the least and largest of a ring's extent along
   *  the band's across direction (its drawn width; 0 for a round one). */
  cablesDrawn(): ({ kind: string; peak: number; r0: number; rings: number; colourMin: number[]; colourMax: number[]; lineMin: number[]; lineMax: number[]; radiusMin: number; radiusMax: number; band: { half: number; across: V3 | null } | null; acrossMin: number; acrossMax: number } | null)[] {
    const geo = this.cables?.geometry;
    const pos = geo ? ((geo.getAttribute("position") as THREE.BufferAttribute).array as Float32Array) : new Float32Array(0);
    const nor = geo ? ((geo.getAttribute("normal") as THREE.BufferAttribute).array as Float32Array) : new Float32Array(0);
    const col = geo ? ((geo.getAttribute("color") as THREE.BufferAttribute).array as Float32Array) : new Float32Array(0);
    const lc = this.segColour;
    const out = this.cableInfo.map((_, j) => {
      const look = this.cordLook[j];
      if (!look) return null;
      const colourMin = [Infinity, Infinity, Infinity];
      const colourMax = [-Infinity, -Infinity, -Infinity];
      let radiusMin = Infinity;
      let radiusMax = -Infinity;
      let rings = 0;
      let acrossMin = Infinity;
      let acrossMax = 0;
      const span = this.cordSpan[j];
      const band = this.cordBand[j] ?? null;
      if (span) {
        for (let v = span[0]; v < span[1]; v++)
          for (let q = 0; q < 3; q++) {
            colourMin[q] = Math.min(colourMin[q]!, col[3 * v + q]!);
            colourMax[q] = Math.max(colourMax[q]!, col[3 * v + q]!);
          }
        // the rings first, then the two caps (tube.ts, `spans`)
        const ringEnd = span[1] - 2 * CAP_VERTICES;
        for (let v = span[0]; v < ringEnd; v += RADIAL) {
          const rr = ringRadius(pos, nor, v);
          radiusMin = Math.min(radiusMin, rr);
          radiusMax = Math.max(radiusMax, rr);
          rings++;
          if (band?.across) {
            let lo = Infinity;
            let hi = -Infinity;
            for (let q = 0; q < RADIAL; q++) {
              const a = pos[3 * (v + q)]! * band.across[0] + pos[3 * (v + q) + 1]! * band.across[1] + pos[3 * (v + q) + 2]! * band.across[2];
              lo = Math.min(lo, a);
              hi = Math.max(hi, a);
            }
            acrossMin = Math.min(acrossMin, hi - lo);
            acrossMax = Math.max(acrossMax, hi - lo);
          }
        }
      }
      if (!band?.across) acrossMin = 0;
      return { kind: look.kind, peak: look.peak, r0: this.cordR0[j] ?? 0, rings, colourMin, colourMax, radiusMin, radiusMax, band, acrossMin, acrossMax, lineMin: [Infinity, Infinity, Infinity], lineMax: [-Infinity, -Infinity, -Infinity] };
    });
    for (let k = 0; k < this.segCount; k++) {
      const o = out[this.segCable[k]!];
      if (!o) continue;
      for (let e = 0; e < 2; e++)
        for (let q = 0; q < 3; q++) {
          o.lineMin[q] = Math.min(o.lineMin[q]!, lc[6 * k + 3 * e + q]!);
          o.lineMax[q] = Math.max(o.lineMax[q]!, lc[6 * k + 3 * e + q]!);
        }
    }
    return out;
  }

  /** For the tests: each cord's drawn centre line and what each segment
   *  is, as last laid (rope.ts), with its drums' windings. */
  /** The cords of any loaded frame laid as they would be drawn, without
   *  drawing them (the e2e suite holds every frame of a run to the files
   *  this way: seeking each of thousands would take minutes); `words`
   *  false leaves the places in words out (the cost of thousands). */
  ropesFor(f: Frame, words = true): ReturnType<Viewer["ropesDrawn"]> {
    const keep = this.ropes;
    this.ropes = this.layRopesAt(f);
    const out = this.ropesDrawn(words);
    this.ropes = keep;
    return out;
  }

  /** The points the cords are drawn through at the frame shown (the
   *  laid ropes' vertices: a wrap laid round its pulley has more than the
   *  frame gives), the info card's count. */
  get pointsDrawn(): number {
    let n = 0;
    for (const r of this.ropes) if (r) n += r.points.length / 3;
    return n;
  }

  ropesDrawn(words = true): ({ points: number[]; kind: number[]; tA: number[]; tB: number[]; place: number[]; placeList: Place[]; places: string[]; exact: boolean; drums: Rope["drums"]; undrawn: number } | null)[] {
    return this.ropes.map((r, j) =>
      r
        ? {
            points: r.points, kind: r.kind, tA: r.tA, tB: r.tB, exact: r.exact, drums: r.drums, undrawn: r.undrawn,
            // each segment's place, as data and in words
            place: r.place, placeList: r.places,
            places: words ? r.place.map((q) => describePlace(r.places[q]!, this.ropeNodes[j] ?? [])) : [],
          }
        : null,
    );
  }
}

/** An object's place in its parent, its scale left out when the scale is
 *  the screen's (a marker drawn at its least size, rung M.2): what the
 *  model's extent and framing are measured with, whatever the zoom. */
function ownMatrix(c: THREE.Object3D): THREE.Matrix4 {
  c.updateMatrix();
  if (!c.userData.screenSized) return c.matrix;
  return new THREE.Matrix4().compose(c.position, c.quaternion, new THREE.Vector3(1, 1, 1));
}

/** An object's extent in its own frame: the bounding boxes of the meshes
 *  and lines under it, each through its place in the object (refit: a
 *  body's mesh and its glyphs together). */
function localBox(root: THREE.Object3D): THREE.Box3 {
  const box = new THREE.Box3();
  const walk = (o: THREE.Object3D, m: THREE.Matrix4): void => {
    for (const c of o.children) {
      if (c.userData.mark) continue; // a mark is not the body
      const cm = new THREE.Matrix4().multiplyMatrices(m, ownMatrix(c));
      if (c instanceof THREE.Mesh || c instanceof THREE.LineSegments) {
        const g = c.geometry as THREE.BufferGeometry;
        if (!g.boundingBox) g.computeBoundingBox();
        if (g.boundingBox && !g.boundingBox.isEmpty()) box.union(g.boundingBox.clone().applyMatrix4(cm));
      }
      walk(c, cm);
    }
  };
  walk(root, new THREE.Matrix4());
  return box;
}
