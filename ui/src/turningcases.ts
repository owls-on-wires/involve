// The turning parts' default cases (rung AH.5, 1.23.0): each geometry
// module's inputs for a scene that gives no display field, and what each
// pure function makes of them, as one JSON-able record.
//
// Why.  AH.5 draws the coupling, the sheave, the drum, the screw, the pin
// and the slot from their display fields where the scene gives them, and
// by the rule where not; the rule must stay what it was (the batch's
// boundary: "a new field's default is what the rule draws today").  So the
// record below was written once by the code before the change
// (`fixtures/turning_defaults.json`, from a8a50c37's modules, by
// `INVOLVE_WRITE_DEFAULTS=1 npx vitest run src/turningcases.test.ts`), and
// each module's test runs these cases again and compares point for point:
// a default that moves fails there, not in a screenshot.
//
// Plain numbers (no three.js) and the record's file: only tests import it.

import * as fs from "node:fs";
import * as path from "node:path";
import type { CableNodes, NodeInfo } from "./api";
import { couplingShape, meshPoint, pitchRadii, type CouplingInfo } from "./coupling";
import { extendDrum, fitDrum, generators, planGlyphs, type GlyphBody } from "./glyphs";
import { pinAt, pinSize, slotLine, type PinInfo } from "./pin";
import type { BodyPose } from "./rope";
import { screwHelix, screwRadius, screwSpoke, screwTurns, type ScrewInfo } from "./screw";
import type { V3 } from "./spring";

/** The record, written once (the module's header). */
export const DEFAULTS_FILE = path.join(__dirname, "fixtures", "turning_defaults.json");

/** The record as the file holds it (JSON's numbers: a float64 read back
 *  exactly as written). */
export function recorded(): Record<string, unknown> {
  return JSON.parse(fs.readFileSync(DEFAULTS_FILE, "utf8")) as Record<string, unknown>;
}

/** The scene sizes every case is run at (m): a small mechanism, the
 *  ladder's gear train's, a large one. */
export const SIZES = [0.05, 0.3, 2.5];

/** Poses at the lay, by body index: the identity at the body's position,
 *  except body 3, turned a quarter about x with an off-origin com. */
export function layOf(positions: V3[]): (i: number) => BodyPose | null {
  const s = Math.SQRT1_2;
  return (i) => {
    const X = positions[i];
    if (!X) return null;
    return i === 3 ? { X, Q: [s, 0, 0, s], com: [0.001, 0.002, 0] } : { X, Q: [0, 0, 0, 1], com: [0, 0, 0] };
  };
}

export const COUPLING_POSITIONS: V3[] = [
  [0, 0, 0.2],
  [0, 0.03, 0.2],
  [0, 0.065, 0.2],
  [0.01, 0.1, 0.2],
  [0, 0.03, 0.2],
];

const base = (over: Partial<CouplingInfo>): CouplingInfo => ({
  name: "c",
  body_a: "A",
  body_a_index: 0,
  joint_a: "hinge",
  body_b: "B",
  body_b_index: 1,
  joint_b: "hinge",
  ratio: 0.5,
  efficiency: 0.95,
  backlash: 0,
  pitch_radius_a: null,
  pitch_radius_b: null,
  pitch_a: { axis: [1, 0, 0], point: [0, 0, 0] },
  pitch_b: { axis: [1, 0, 0], point: [0, 0, 0] },
  ...over,
});

/** The couplings: each of pitchRadii's rules 1 to 5, a rack either way
 *  round, a worm's crossed axes, a side with no pitch, a turned body. */
export const COUPLINGS: CouplingInfo[] = [
  base({ name: "typed, centres" }),
  base({ name: "given radii", body_a_index: 1, body_b_index: 2, ratio: 0.4, pitch_radius_a: 0.01, pitch_radius_b: 0.025 }),
  base({ name: "one side on the other's axis", body_b_index: 4 }),
  base({ name: "rack, pinion first", joint_b: "slide", ratio: 0.012, pitch_b: { axis: [0, 0, 1], point: [0, 0.012, 0] } }),
  base({ name: "rack, slide first", joint_a: "slide", ratio: 1 / 0.015, pitch_a: { axis: [0, 1, 0], point: [0, 0, -0.015] }, body_b_index: 1 }),
  base({ name: "rack given", joint_b: "slide", ratio: null, pitch_radius_a: 0.02, pitch_b: { axis: [0, 0, 1], point: [0, 0.02, 0] } }),
  base({ name: "worm", ratio: 0.05, pitch_b: { axis: [0, 0, 1], point: [0, 0, 0] } }),
  base({ name: "turned body", body_b_index: 3, ratio: -2, pitch_b: { axis: [0, 1, 0], point: [0.002, 0, 0.01] } }),
  base({ name: "no pitch b", pitch_b: null }),
  base({ name: "null ratio", ratio: null }),
];

export const GLYPH_BODIES: GlyphBody[] = [
  { kind: "fixed", hasMesh: false, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: null },
  { kind: "driven", hasMesh: false, position: [0.1, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  { kind: "slide", hasMesh: false, position: [0.11, 0.006, -0.25], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  { kind: "fixed", hasMesh: false, position: [0.3, 0, 0.1], quaternion: [Math.SQRT1_2, 0, 0, Math.SQRT1_2], com: null },
  { kind: "hinge", hasMesh: true, position: [-0.2, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  { kind: "slide", hasMesh: false, position: [0.3, 0, -0.2], quaternion: [0, 0, 0, 1], com: [0.001, 0, 0] },
  { kind: "hinge", hasMesh: false, position: [1, 1, 1], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
];

const node = (n: Partial<NodeInfo> & Pick<NodeInfo, "type" | "body_index">): NodeInfo => ({ body: `b${n.body_index}`, point: [0, 0, 0], ...n });

/** The cords: a drum to a sheave to a weight, a toothed belt's pulleys, a
 *  hole and a knot, a wrap on a meshed body (none drawn). */
export const GLYPH_CABLES: CableNodes[] = [
  {
    name: "hoist",
    diameter: 0.001,
    nodes: [
      node({ type: "drum", body_index: 1, axis: [0, 1, 0], radius: 0.01, pitch: 0.002, wound: 12.566371, anchor: 0.3, z: 0.001 }),
      node({ type: "wrap", body_index: 0, point: [0.05, 0, 0.02], axis: [0, 1, 0], radius: 0.015 }),
      node({ type: "end", body_index: 2 }),
    ],
  },
  {
    name: "belt",
    diameter: 0.002,
    closed: true,
    nodes: [
      node({ type: "wrap", body_index: 3, axis: [0, 0, 1], radius: 0.02, teeth: true, e1: [0, 1, 0] }),
      node({ type: "wrap", body_index: 4, axis: [0, 0, 1], radius: 0.03 }),
    ],
  },
  {
    name: "tie",
    diameter: 0.0005,
    nodes: [node({ type: "end", body_index: 5, point: [0.004, 0, 0] }), node({ type: "via", body_index: 0, point: [0.2, 0, -0.1], normal: [0, 0, 1] }), node({ type: "end", body_index: 6 })],
  },
];

export const SCREWS: ScrewInfo[] = [
  { name: "Platform", index: 2, axis: [0, 0, 1], point: [0, 0, 0], pitch: 0.002, hand: "right", radius: 0.004 },
  { name: "Nut", index: 3, axis: [0, 2, 0], point: [0.01, 0, 0.003], pitch: 0.0015, hand: "left", radius: null },
  { name: "Coarse", index: 1, axis: [1, 1, 0], point: [0, 0, 0], pitch: 0.05, hand: "right", radius: 0.01 },
];

export const PIN_POSITIONS: V3[] = [
  [0, 0, 0],
  [0, 0, 0],
  [0.015, 0, 0],
  [0.065, 0, 0],
  [0.02, 0.01, 0],
];

/** The part of a record whose keys start `prefix` ("coupling@", "screw@",
 *  "pin@", "glyphs"), as JSON reads it back. */
export function part(record: Record<string, unknown>, prefix: string): Record<string, unknown> {
  return JSON.parse(JSON.stringify(Object.fromEntries(Object.entries(record).filter(([k]) => k.startsWith(prefix))))) as Record<string, unknown>;
}

export const PINS: PinInfo[] = [
  { kind: "pin", name: "rod_slider", body_a: "Rod", body_a_index: 2, point_a: [0.05, 0, 0], body_b: "Slider", body_b_index: 3, point_b: [0, 0, 0], line_point: null, line_dir: null, axis: [0, -1, 0] },
  { kind: "slot", name: "rod_slot", body_a: "Slider", body_a_index: 3, point_a: [0, 0, 0], body_b: "Rod", body_b_index: 2, point_b: null, line_point: [0.05, 0, 0], line_dir: [2, 0, 0], axis: [0, -3, 0] },
  { kind: "slot", name: "turned", body_a: "A", body_a_index: 4, point_a: [0.001, 0, 0], body_b: "T", body_b_index: 3, point_b: null, line_point: [0, 0.01, 0], line_dir: [0, 1, 1], axis: [1, 0, 0] },
  { kind: "pin", name: "nowhere", body_a: "X", body_a_index: null, point_a: [0, 0, 0], body_b: "Y", body_b_index: 1, point_b: [0, 0, 0], line_point: null, line_dir: null, axis: [0, 0, 1] },
];

/** A Float32Array as plain numbers (JSON). */
const plain = (a: Float32Array): number[] => Array.from(a);

/** Every case's output, as the fixture holds it: the scene's display
 *  fields not given at all (as before the rung), or (`nulls`) every one
 *  null, as `decodeDisplay` reads an answer without them; both must make
 *  the same record. */
export function defaults(nulls = false): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  // rung AH.5: every display field null, as decodeDisplay reads an answer
  // that gives none (the record was written before the fields existed)
  const COUPLINGS_ = nulls ? COUPLINGS.map((c) => ({ ...c, display: { face_width: null, teeth_a: null, teeth_b: null, radius_a: null, radius_b: null, color: null } })) : COUPLINGS;
  const SCREWS_ = nulls ? SCREWS.map((x) => ({ ...x, display: { diameter: null } })) : SCREWS;
  const PINS_ = nulls ? PINS.map((x) => ({ ...x, display: { diameter: null } })) : PINS;
  const CABLES_ = nulls ? GLYPH_CABLES.map((c) => ({ ...c, nodes: c.nodes.map((n) => ({ ...n, width: null, length: null, color: null })) })) : GLYPH_CABLES;
  for (const size of SIZES) {
    const lay = layOf(COUPLING_POSITIONS);
    out[`coupling@${size}`] = COUPLINGS_.map((c) => {
      const radii = pitchRadii(c, lay, size);
      return { name: c.name, radii, shape: couplingShape(c, radii, lay, size), mesh: meshPoint(c, radii, lay) };
    });
    out[`screw@${size}`] = SCREWS_.map((s) => {
      const r = screwRadius(s, size);
      const turns = screwTurns(s.pitch, size);
      return { name: s.name, radius: r, turns, helix: plain(screwHelix(s, r.radius, turns)), spoke: screwSpoke(s, r.radius) };
    });
    const pl = layOf(PIN_POSITIONS);
    out[`pin@${size}`] = { size: pinSize(size), pins: PINS_.map((p) => ({ name: p.name, at: pinAt(p, pl), slot: slotLine(p, pl, size) })) };
  }
  const plan = planGlyphs(GLYPH_BODIES, CABLES_);
  out.glyphs = {
    plan,
    generators: plan.glyphs.map((g) => generators(g)),
    fitted: plan.glyphs.filter((g) => g.role === "drum").map((g) => [fitDrum(g, 0.001), fitDrum(g, 0.004)]),
    extended: plan.glyphs.filter((g) => g.role === "drum").map((g) => [extendDrum(g, 0.02, 0.001), extendDrum(g, -0.01, 0.001), extendDrum(g, 0.004, 0.001)]),
  };
  return out;
}
