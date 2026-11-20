// plotted.ts's PLOTTED held to the plot's menu (rung F.6): every kind of
// quantity the menu can offer is the kind PLOTTED names for an array, and
// every kind PLOTTED names is offered, on a run that has each element
// (a cord, a slide, a driven hinge, a stop, a spring).  The other half, every
// tendon.npz array in PLOTTED or NOT_PLOTTED, is the Rust test
// `every_tendon_array_is_plotted_or_listed_with_its_reason`
// (crates/involve/tests/outputs.rs), which reads the output crate's lists.
import { describe, expect, it } from "vitest";
import { NOT_PLOTTED, PLOTTED } from "./plotted";
import { quantityOptions } from "./plot";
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

describe("PLOTTED against the plot's menu (F.6)", () => {
  it("offers exactly the kinds PLOTTED names, on a run with every element", () => {
    const offered = new Set(quantityOptions(bodies, [{ name: "rope" }], meta, { names: ["hang"] }).map((o) => o.quantity.kind));
    expect([...offered].sort()).toEqual([...new Set(Object.values(PLOTTED))].sort());
  });
  it("lists every unplotted array with a reason, and none in both tables", () => {
    for (const [k, why] of Object.entries(NOT_PLOTTED)) {
      expect(why.length, k).toBeGreaterThan(11);
      expect(Object.keys(PLOTTED), k).not.toContain(k);
    }
  });
});
