// plotted.ts's PLOTTED held to the plot's menu (rung F.6): every kind of
// quantity the menu can offer is the kind PLOTTED names for an array, and
// every kind PLOTTED names is offered, on a run that has each element
// (a cord, a slide, a driven hinge, a stop, a spring and, since rung J.7 of
// 1.9.0, a twisted segment, carried by its cord).  The other half, every
// tendon.npz array in PLOTTED or NOT_PLOTTED, is the Rust test
// `every_tendon_array_is_plotted_or_listed_with_its_reason`
// (crates/involve/tests/outputs.rs), which reads the output crate's lists.
import { describe, expect, it } from "vitest";
import { NOT_PLOTTED, PLOTTED } from "./plotted";
import { RAD_PER_TURN, quantityOptions, valueAt } from "./plot";
import type { JointBody } from "./readout";

const bodies: JointBody[] = [
  { name: "Frame", kind: "fixed", axis: null, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: null },
  { name: "Car", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  { name: "Arm", kind: "hinge", axis: [0, 1, 0], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
];
const meta = {
  dofs: [{ body: "Car", driven: false }, { body: "Arm", driven: true }],
  stops: [{ name: "Frame.buffer|Car.floor", body_a: "Frame", body_b: "Car" }],
};
/** The twisted segment, named as the series names it and by its cord. */
const twists = [{ name: "rope:0", cable: "rope" }];

describe("PLOTTED against the plot's menu (F.6)", () => {
  it("offers exactly the kinds PLOTTED names, on a run with every element", () => {
    const offered = new Set(quantityOptions(bodies, [{ name: "rope" }], meta, { names: ["hang"] }, twists).map((o) => o.quantity.kind));
    expect([...offered].sort()).toEqual([...new Set(Object.values(PLOTTED))].sort());
  });
  it("maps each array to the kind whose option shows that array's element", () => {
    // the owner's note on attempt 1: the set of kinds alone would pass with
    // two arrays' kinds swapped.  Each array here names the option its
    // element is offered as on this run, and the words that option must
    // say; the option's kind is then PLOTTED's for the array.
    const shows: Record<keyof typeof PLOTTED, { key: string; words: RegExp }> = {
      tension: { key: "tension:0", words: /^rope: tension\b/ },
      q: { key: "coordinate:1", words: /^Car: travel\b/ },
      v: { key: "speed:1", words: /^Car: speed\b/ },
      drive: { key: "drive:2", words: /^Arm: drive\b/ },
      stop_force: { key: "stop:0", words: /^stop Frame\.buffer\|Car\.floor: force\b/ },
      spring_force: { key: "spring_force:0", words: /^hang: spring force\b/ },
      spring_length: { key: "spring_length:0", words: /^hang: spring length\b/ },
      // rung J.7: by its cord's name, the cord carrying it
      twist_angle: { key: "twist_angle:0", words: /^rope: twist, turns$/ },
      twist_length: { key: "twist_length:0", words: /^rope: twisted length, mm$/ },
    };
    const opts = quantityOptions(bodies, [{ name: "rope" }], meta, { names: ["hang"] }, twists);
    for (const [array, kind] of Object.entries(PLOTTED)) {
      const want = shows[array as keyof typeof PLOTTED];
      const o = opts.find((x) => x.key === want.key);
      expect(o, array).toBeDefined();
      expect(o!.quantity.kind, array).toBe(kind);
      expect(o!.label, array).toMatch(want.words);
    }
    // and each spring array is read from its own column of the springs' series
    const frame = { X: [], angle: [], cables: [], springs: { force: [3.5], length: [0.25] } };
    const at = (k: string): number | null => valueAt(opts.find((x) => x.key === k)!.quantity, 0, 1, () => frame, () => 0, bodies);
    expect(at(shows.spring_force.key)).toBe(3.5);
    expect(at(shows.spring_length.key)).toBeCloseTo(250, 12); // mm, the settings' default
    // and each twist array from its own column of the twists' series: the
    // angle in turns (rad over RAD_PER_TURN), the length in mm
    const twisted = { X: [], angle: [], cables: [], twists: { angle: [3 * RAD_PER_TURN], length: [0.125] } };
    const tw = (k: string): number | null => valueAt(opts.find((x) => x.key === k)!.quantity, 0, 1, () => twisted, () => 0, bodies);
    expect(tw(shows.twist_angle.key)).toBeCloseTo(3, 12);
    expect(tw(shows.twist_length.key)).toBeCloseTo(125, 12);
    // a frame without the series is a gap, never a zero
    expect(valueAt({ kind: "twist_angle", twist: 1 }, 0, 1, () => twisted, () => 0, bodies)).toBeNull();
    expect(valueAt({ kind: "twist_length", twist: 0 }, 0, 1, () => frame, () => 0, bodies)).toBeNull();
  });
  it("lists every unplotted array with a reason, and none in both tables", () => {
    for (const [k, why] of Object.entries(NOT_PLOTTED)) {
      expect(why.length, k).toBeGreaterThan(11);
      expect(Object.keys(PLOTTED), k).not.toContain(k);
    }
  });
});
