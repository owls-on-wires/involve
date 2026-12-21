// pin.ts (rung W.7, 1.13.0): the pins and slots read from the server's
// answer, laid from their bodies' poses, their series decoded, and named
// under the pointer with the reaction's magnitude and components.  The
// pin is the ladder's four-bar's (tests/cases/fourbar/scene.json, read
// from there: the server's /api/nodes?pins=1 answer gives its fields as
// the scene writes them, the axis made unit, crates/viewer/tests/pins.rs);
// the series' shape is PROTOCOL.md's "The pins' and slots' series", its
// numbers the four-bar run's frame 50 as `involve serve` answered it
// (printed in this rung's notes).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import { PIN_DIAMETER_SCENE_FRACTION, PIN_LENGTH_DIAMETERS, SLOT_SCENE_FRACTION, componentWords, decodePins, dirWords, pinAt, pinReadout, pinSize, pinTip, pinWords, pinsOf, pointBAt, reactionMagnitude, singularPin, slotLine, type PinInfo } from "./pin";
import { DEFAULT_COIL_SCENE_FRACTION } from "./spring";
import type { BodyPose } from "./rope";

type V3 = [number, number, number];
const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "..", "tests", "cases", "fourbar", "scene.json"), "utf8"));
const names: string[] = scene.bodies.map((b: { name: string }) => b.name);
const pin0 = scene.pins[0];
/** The four-bar's pin as `/api/nodes?pins=1` answers it. */
const answer = {
  cables: [],
  exact: true,
  pins: [{ name: pin0.name, body_a: pin0.body_a, body_a_index: names.indexOf(pin0.body_a), point_a: pin0.point_a, body_b: pin0.body_b, body_b_index: names.indexOf(pin0.body_b), point_b: pin0.point_b, axis: pin0.axis }],
};
/** A slot as the protocol gives one: the slotted crank of W.4's variant
 *  (crank_slider's pin made a slot), its line along x, its axis -y. */
const slotAnswer = { name: "slot", body_a: "Slider", body_a_index: 2, point_a: [0, 0, 0], body_b: "Crank", body_b_index: 1, line_point: [0.01, 0, 0], line_dir: [1, 0, 0], axis: [0, -1, 0] };
const fmtN = (n: number): string => `${Number(n.toPrecision(4))} N`;

/** q (x y z w) about a unit axis by an angle. */
const quat = (axis: V3, a: number): [number, number, number, number] => [axis[0] * Math.sin(a / 2), axis[1] * Math.sin(a / 2), axis[2] * Math.sin(a / 2), Math.cos(a / 2)];

describe("the answer's pins and slots, one list (pinsOf)", () => {
  it("reads the pins then the slots, each kind kept, the fields as given", () => {
    const list = pinsOf({ ...answer, slots: [slotAnswer] });
    expect(list.map((p) => [p.kind, p.name])).toEqual([
      ["pin", pin0.name],
      ["slot", "slot"],
    ]);
    // rung AN.6: the migration to version 19 dropped the four-bar's stay
    // (its cord "tie" from Frame to Anchor) and the two fixed bodies only it
    // named, so the coupler and the rocker are bodies 1 and 2, not 3 and 4
    expect(list[0]).toEqual({ kind: "pin", name: pin0.name, body_a: pin0.body_a, body_a_index: 1, point_a: pin0.point_a, body_b: pin0.body_b, body_b_index: 2, point_b: pin0.point_b, line_point: null, line_dir: null, axis: pin0.axis, display: { diameter: null } });
    expect(list[1]!.point_b).toBeNull();
    expect(list[1]!.line_dir).toEqual([1, 0, 0]);
  });
  it("drops a malformed entry, never draws one half; none from an answer without either list", () => {
    expect(pinsOf({ cables: [] })).toEqual([]);
    expect(pinsOf(null)).toEqual([]);
    const bad = [{ ...answer.pins[0], point_b: [0, 0] }, { ...answer.pins[0], name: 3 }, { ...answer.pins[0], axis: [0, NaN, 1] }, "pin"];
    expect(pinsOf({ pins: bad, slots: [{ ...slotAnswer, line_dir: null }] })).toEqual([]);
  });
});

describe("a pin laid from its body_a's pose (pinAt)", () => {
  const [p] = pinsOf(answer) as [PinInfo];
  it("is point_a at X + R(Q) (p - com) of body_a, its axis turned by body_a", () => {
    // the coupler turned a quarter about -y and moved
    const pose: BodyPose = { X: [0.1, 0.2, 0.3], Q: quat([0, -1, 0], Math.PI / 2), com: [0.025, 0, 0.0245] };
    // the coupler is body 1 (3 before rung AN.6 dropped the stay's Frame and Anchor)
    const at = pinAt(p, (i) => (i === 1 ? pose : null))!;
    const d: V3 = [p.point_a[0] - 0.025, p.point_a[1], p.point_a[2] - 0.0245];
    // the right-hand rule about -y by +90 deg takes +x to +z and +z to -x
    const want: V3 = [0.1 - d[2], 0.2 + d[1], 0.3 + d[0]];
    at.centre.forEach((v, k) => expect(v).toBeCloseTo(want[k]!, 15));
    // an axis along the turn is unmoved
    at.axis.forEach((v, k) => expect(v).toBeCloseTo(p.axis[k]!, 15));
  });
  it("meets point_b of body_b where the two bodies' poses close the loop", () => {
    // the scene's pose: each body at its frame's origin, com as written
    // bodies 1 and 2 (3 and 4 before rung AN.6 dropped the stay's Frame and Anchor)
    const coupler = scene.bodies[1];
    const rocker = scene.bodies[2];
    const lay = (i: number): BodyPose | null => {
      const b = scene.bodies[i];
      if (!b) return null;
      // a chained body's world origin: its parent's plus its position (the
      // four-bar's coupler hangs on the crank at the frame's origin)
      const origin: V3 = i === 1 ? [coupler.position[0], 0, 0] : i === 2 ? [rocker.position[0], 0, 0] : [0, 0, 0];
      const com: V3 = b.com ?? [0, 0, 0];
      return { X: [origin[0] + com[0], origin[1] + com[1], origin[2] + com[2]], Q: [0, 0, 0, 1], com };
    };
    const at = pinAt(p, lay)!;
    const b = pointBAt(p, lay)!;
    // the scene is drawn closed (the reader refuses a gap past PIN_GAP)
    for (let k = 0; k < 3; k++) expect(Math.abs(at.centre[k]! - b[k]!)).toBeLessThan(1e-12);
  });
  it("is not drawn where body_a has no pose", () => {
    expect(pinAt(p, () => null)).toBeNull();
  });
});

describe("a slot: its line on body_b, its point riding it", () => {
  const [s] = pinsOf({ slots: [slotAnswer] }) as [PinInfo];
  const crank: BodyPose = { X: [0, 0, 0], Q: quat([0, -1, 0], 0.3), com: [0, 0, 0] };
  const slider: BodyPose = { X: [0.05, 0, 0.01], Q: [0, 0, 0, 1], com: [0, 0, 0] };
  const pose = (i: number): BodyPose | null => (i === 1 ? crank : i === 2 ? slider : null);
  it("lays its line SLOT_SCENE_FRACTION of the scene long, centred on the point's foot, along line_dir", () => {
    const line = slotLine(s, pose, 0.2)!;
    const len = Math.hypot(line[1][0] - line[0][0], line[1][1] - line[0][1], line[1][2] - line[0][2]);
    expect(len).toBeCloseTo(SLOT_SCENE_FRACTION * 0.2, 15);
    // the foot of the slider's point in the crank's frame: R^T (x - X)
    const c = Math.cos(0.3);
    const sn = Math.sin(0.3);
    // the inverse of a turn about -y by 0.3 is one about +y by 0.3:
    // x' = x cos + z sin, applied to (0.05, 0, 0.01)
    const inB: V3 = [0.05 * c + 0.01 * sn, 0, -0.05 * sn + 0.01 * c];
    const mid: V3 = [(line[0][0] + line[1][0]) / 2, (line[0][1] + line[1][1]) / 2, (line[0][2] + line[1][2]) / 2];
    expect(mid[0]).toBeCloseTo(inB[0], 15);
    expect(mid[2]).toBeCloseTo(0, 15);
  });
  it("lays its pin at body_a's point, its axis from body_b's frame", () => {
    const at = pinAt(s, pose)!;
    expect(at.centre).toEqual([0.05, 0, 0.01]);
    at.axis.forEach((v, k) => expect(v).toBeCloseTo([0, -1, 0][k]!, 15));
  });
  it("a pin has no line", () => {
    expect(slotLine(pinsOf(answer)[0]!, pose, 1)).toBeNull();
  });
});

describe("the pin's drawn size", () => {
  it("is the coil's default fraction of the scene across, PIN_LENGTH_DIAMETERS long", () => {
    expect(PIN_DIAMETER_SCENE_FRACTION).toBe(DEFAULT_COIL_SCENE_FRACTION);
    const s = pinSize(0.5);
    expect(s.diameter).toBeCloseTo(PIN_DIAMETER_SCENE_FRACTION * 0.5, 15);
    expect(s.length).toBeCloseTo(PIN_LENGTH_DIAMETERS * s.diameter, 15);
    expect(pinSize(NaN).diameter).toBe(PIN_DIAMETER_SCENE_FRACTION);
  });
});

describe("the series (decodePins)", () => {
  // `involve serve`'s answer for the four-bar run's frames 50 and 51
  const turns = { first: 50, count: 2, frames: [], cables: [], pins: [{ name: pin0.name, normals: [[-0.0, 0.0, 1.0], [-1.0, -0.0, 0.0]], reaction: [[0.102697416311855, 0.10152653174891114], [-0.011900265512277018, -0.00949988419755698]] }] };
  it("reads each one's normals and its components a frame, the pins then the slots", () => {
    const d = decodePins({ ...turns, slots: [{ name: "slot", normals: [[0, 0, 1]], reaction: [[0.5, null]] }] })!;
    expect(d.series).toEqual([
      { kind: "pin", name: pin0.name, normals: [[-0, 0, 1], [-1, -0, 0]] },
      { kind: "slot", name: "slot", normals: [[0, 0, 1]] },
    ]);
    expect(d.frames[0]).toEqual([[0.102697416311855, -0.011900265512277018], [0.5]]);
    expect(d.frames[1]![0]).toEqual([0.10152653174891114, -0.00949988419755698]);
    // null (a value not finite) is a gap, never a zero
    expect(d.frames[1]![1]![0]).toBeNaN();
  });
  it("is null for a run with neither list", () => {
    expect(decodePins({ first: 0, count: 1, frames: [], cables: [] })).toBeNull();
  });
});

// The pass line's first peer surface: hovered and named with the
// reaction's magnitude and components.
describe("a pin under the pointer, named with its reaction (pinTip)", () => {
  const [p] = pinsOf(answer) as [PinInfo];
  const normals: V3[] = [
    [-0, 0, 1],
    [-1, -0, 0],
  ];
  const comps = [0.102697416311855, -0.011900265512277018];
  it("names what it joins and its axis, the reaction's size on body_a and each component along its normal", () => {
    const t = pinTip(p, comps, normals, fmtN);
    expect(t.name).toBe(pin0.name);
    expect(t.lines[0]).toBe(`pin, ${pin0.body_a} to ${pin0.body_b}, about (0 -1 0) in ${pin0.body_a}'s frame`);
    const m = Math.hypot(comps[0]!, comps[1]!);
    expect(t.lines[1]).toBe(`reaction ${fmtN(m)} on ${pin0.body_a}`);
    expect(t.lines[2]).toBe(`${fmtN(comps[0]!)} along (0 0 1), ${fmtN(comps[1]!)} along (-1 0 0)`);
  });
  it("without the run's numbers says what it holds", () => {
    expect(pinTip(p, null, null, fmtN).lines[1]).toBe("holds its two points together across its axis");
    const [s] = pinsOf({ slots: [slotAnswer] }) as [PinInfo];
    const t = pinTip(s, [-0.25], [[0, 0, 1]], fmtN);
    expect(t.lines[0]).toBe("slot, Slider's point on Crank's line, about (0 -1 0) in Crank's frame");
    expect(t.lines[1]).toBe("reaction 0.25 N on Slider");
    expect(t.lines[2]).toBe("-0.25 N along its normal");
  });
  it("the magnitude is the root sum of squares, null where a component is not known", () => {
    expect(reactionMagnitude([3, 4])).toBe(5);
    expect(reactionMagnitude([-2])).toBe(2);
    expect(reactionMagnitude([1, NaN])).toBeNull();
    expect(reactionMagnitude(null)).toBeNull();
    expect(componentWords("pin", [1, 2], null, fmtN)).toBe("1 N along normal 1, 2 N along normal 2");
    expect(dirWords([-0.0004, 1, 0.12345])).toBe("(0 1 0.123)");
  });
});

describe("a pin's row and its read-out", () => {
  const [p] = pinsOf(answer) as [PinInfo];
  it("its row: its kind beside its name, its bodies, points and axis in its title", () => {
    const w = pinWords(p, (m) => `${Number((m * 1000).toPrecision(4))} mm`);
    expect(w.detail).toBe("pin");
    expect(w.title).toBe(`${pin0.name}: pin joining Coupler at (50 mm, 0 mm, 48.99 mm) to Rocker at (10 mm, 0 mm, 48.99 mm), axis (0 -1 0) in Coupler's frame`);
  });
  it("its read-out: the reaction's size and each component, compared as values", () => {
    const r = pinReadout(p, { scene: false, components: [3, -4], normals: [[0, 0, 1], [-1, 0, 0]] }, fmtN);
    expect(r.title).toBe(`${pin0.name} (pin)`);
    expect(r.lines[0]).toBe("reaction on Coupler: 5 N");
    expect(r.values.map((v) => [v.label, v.value])).toEqual([
      ["reaction", 5],
      ["component 1", 3],
      ["component 2", -4],
    ]);
    expect(pinReadout(p, { scene: true, components: null, normals: null }, fmtN).lines[0]).toBe("reaction on Coupler: none in a scene alone (open its run to see it)");
  });
});

describe("a loop_singular's pins value (singularPin)", () => {
  it("is the first of its names the run lists", () => {
    expect(singularPin("coupler_rocker", ["coupler_rocker"])).toBe(0);
    expect(singularPin("gone|b", ["a", "b"])).toBe(1);
    expect(singularPin("", ["a"])).toBe(-1);
    expect(singularPin(3, ["a"])).toBe(-1);
  });
});

// The viewer's guide (ui/README.md, copied to docs/viewer.md) gives the
// drawn sizes in words: held to the constants they come from, so a change
// to one fails here (a number on a docs page comes from the code).
describe("the guide's words for the pin's sizes", () => {
  const text = fs.readFileSync(path.resolve(__dirname, "..", "README.md"), "utf8").replace(/\s+/g, " ");
  it("names the pin's diameter, its length in diameters, its least radius on screen and the slot's length as the code has them", async () => {
    const { PIN_MIN_PX } = await import("./viewer");
    const pct = (f: number): string => `${Number((f * 100).toPrecision(3))} %`;
    // rung AH.5: at the scene's `diameter` where it gives one
    expect(text).toContain(`A pin is drawn at the scene's \`diameter\`, or ${pct(PIN_DIAMETER_SCENE_FRACTION)} of the scene's size across where it gives none, and ${PIN_LENGTH_DIAMETERS} of its diameters long, never under ${PIN_MIN_PX} px in radius on screen, and a slot's line ${pct(SLOT_SCENE_FRACTION)} of the scene's size long`);
  });
});

// ---- rung AH.5: the pin's and the slot's diameters ------------------------------------

import { PIN_POSITIONS, defaults, layOf, part, recorded } from "./turningcases";
import { diameterWords, pinSizeOf, slotLines } from "./pin";

describe("a pin and a slot drawn at their diameters (rung AH.5)", () => {
  const mm = (m: number): string => `${Number((m * 1000).toPrecision(4))} mm`;
  const N = (n: number): string => `${n} N`;

  it("draws them without it as before, point for point (the record, a8a50c37's)", () => {
    expect(part(defaults(), "pin@")).toEqual(part(recorded(), "pin@"));
    expect(part(defaults(true), "pin@")).toEqual(part(recorded(), "pin@"));
  });

  const D = 0.004;
  const lay = layOf(PIN_POSITIONS);
  const pin = pinsOf({ pins: [{ ...answer.pins[0], diameter: D }] })[0]!;
  const slot = pinsOf({ slots: [{ ...slotAnswer, body_a_index: 3, body_b_index: 2, diameter: D }] })[0]!;

  it("draws the pin at its diameter, PIN_LENGTH_DIAMETERS of it long, the rule's size without it", () => {
    expect(pin.display).toEqual({ diameter: D });
    expect(pinSizeOf(pin, 0.3)).toEqual({ diameter: D, length: PIN_LENGTH_DIAMETERS * D });
    expect(pinSizeOf({ display: { diameter: null } }, 0.3)).toEqual(pinSize(0.3));
    expect(pinSizeOf({}, 0.3)).toEqual(pinSize(0.3));
  });

  it("draws the slot as its two walls, the diameter apart across its line in the plane square to its axis", () => {
    const line = slotLine(slot, lay, 0.3)!;
    const walls = slotLines(slot, lay, 0.3)!;
    expect(walls.length).toBe(2);
    const u = slot.line_dir!;
    const ax = slot.axis;
    for (let e = 0; e < 2; e++) {
      const off = [0, 1, 2].map((i) => walls[0]![e]![i]! - walls[1]![e]![i]!);
      expect(Math.hypot(...off)).toBeCloseTo(D, 15);
      // across the line, square to the axis
      expect(off[0]! * u[0] + off[1]! * u[1] + off[2]! * u[2]).toBeCloseTo(0, 15);
      expect(off[0]! * ax[0] + off[1]! * ax[1] + off[2]! * ax[2]).toBeCloseTo(0, 15);
      // centred on the line
      for (let i = 0; i < 3; i++) expect((walls[0]![e]![i]! + walls[1]![e]![i]!) / 2).toBeCloseTo(line[e]![i]!, 15);
    }
    expect(slotLines({ ...slot, display: { diameter: null } }, lay, 0.3)).toEqual([line]);
  });

  it("names it under the pointer, in its row and read-out; nothing new without it", () => {
    const words = "diameter 4 mm, the scene's";
    expect(diameterWords(pin, mm)).toBe(words);
    expect(pinTip(pin, null, null, N, mm).lines).toContain(words);
    expect(pinWords(pin, mm).title).toContain(words);
    expect(pinReadout(pin, { scene: true, components: null, normals: null }, N, mm).lines).toContain(words);
    expect(pinTip(slot, null, null, N, mm).lines).toContain(words);
    const bare = pinsOf(answer)[0]!;
    expect(pinTip(bare, null, null, N, mm)).toEqual(pinTip(bare, null, null, N));
    expect(pinReadout(bare, { scene: true, components: null, normals: null }, N, mm)).toEqual(pinReadout(bare, { scene: true, components: null, normals: null }, N));
  });
});

// rung AN.10: a slot's drawn line is its `length` (the scene of every size,
// ui/e2e/fixtures/sizes.json, as this server answers it with `sizes=1`:
// src/fixtures/sizes.json); left out, the rule's half the scene
describe("a slot's length from the scene (rung AN.10)", () => {
  const answer = JSON.parse(fs.readFileSync(path.resolve(__dirname, "fixtures", "sizes.json"), "utf8"));
  const scene = JSON.parse(fs.readFileSync(path.resolve(__dirname, "..", "e2e", "fixtures", "sizes.json"), "utf8")) as { bodies: { position: [number, number, number] }[] };
  const lay = (i: number): BodyPose | null => (scene.bodies[i] ? { X: scene.bodies[i]!.position, Q: [0, 0, 0, 1], com: [0, 0, 0] } : null);
  const yoke = pinsOf(answer).find((p) => p.name === "yoke")!;
  const mm = (m: number): string => `${Number((m * 1000).toFixed(3))} mm`;

  it("reads the slot's length, and draws its line that long about the riding point's foot", async () => {
    const { slotLength, slotSizeWords } = await import("./pin");
    expect(yoke.sizes).toEqual({ length: 0.08 });
    // the crank's pin at (0.4, 0.15, 0) + (0.03, 0, 0): its foot on the yoke's line (x = 0.43, along y)
    const [a, b] = slotLine(yoke, lay, 0.5)!;
    expect(a).toEqual([0.03, 0 - 0.04, 0]);
    expect(b).toEqual([0.03, 0 + 0.04, 0]);
    expect(slotLength(yoke, 0.5)).toEqual({ value: 0.08, from: "scene" });
    // left out: SLOT_SCENE_FRACTION of the scene, the rule's
    const bare = { ...yoke, sizes: undefined };
    const [c, d] = slotLine(bare, lay, 0.5)!;
    expect(d[1] - c[1]).toBeCloseTo(SLOT_SCENE_FRACTION * 0.5, 15);
    expect(slotLength(bare, 0.5)).toEqual({ value: SLOT_SCENE_FRACTION * 0.5, from: "rule" });
    // the read-out: its line and its pin, each whose
    expect(slotSizeWords(yoke, 0.5, mm)).toBe("drawn at: line 80 mm, the scene's; pin 6 mm across, the scene's");
    const none = { ...bare, display: undefined };
    expect(slotSizeWords(none, 0.5, mm)).toBe(`drawn at: line ${mm(SLOT_SCENE_FRACTION * 0.5)}, the rule's; pin ${mm(PIN_DIAMETER_SCENE_FRACTION * 0.5)} across, the rule's`);
    const words = slotSizeWords(none, 0.5, mm);
    expect(pinTip(none, null, null, (n) => `${n} N`, mm, words).lines).toContain(words);
    expect(pinReadout(none, { scene: true, components: null, normals: null }, (n) => `${n} N`, mm, words).lines).toContain(words);
  });
});
