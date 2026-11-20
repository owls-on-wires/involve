// The springs kept hidden across a reload (rung F.5, 1.7.0: the owner's
// ruling on attempt 1's defect 3, the peer rule - a hidden spring is
// remembered as a hidden cable is).  The rest of the memory's reading is
// held by view.test.ts (rung M.2).

import { describe, expect, it } from "vitest";
import { MEMORY_NAMES, readMemory, writeMemory, type ViewMemory } from "./viewmemory";

const run = "0/springs/run.isim";
const m: ViewMemory = { run, hiddenBodies: [], hiddenCables: ["frame"], hiddenSprings: ["side"], camera: null, orthographic: false };

describe("the springs hidden, kept across a reload", () => {
  it("reads back the springs it wrote hidden, by name, beside the cables", () => {
    const back = readMemory(writeMemory(m), run);
    expect(back).toEqual(m);
    expect(back!.hiddenSprings).toEqual(["side"]);
    expect(readMemory(writeMemory({ ...m, hiddenSprings: [] }), run)!.hiddenSprings).toEqual([]);
  });
  it("a memory an older app wrote (no springs) is read whole, none of its springs hidden", () => {
    const { hiddenSprings: _, ...old } = m;
    const back = readMemory(JSON.stringify(old), run);
    expect(back).not.toBeNull();
    expect(back!.hiddenCables).toEqual(["frame"]);
    expect(back!.hiddenSprings ?? []).toEqual([]);
  });
  it("springs that are not a bounded list of names are no memory at all, as the other lists", () => {
    for (const bad of [[1], "side", null, { side: true }, new Array(MEMORY_NAMES + 1).fill("s"), ["x".repeat(1025)]])
      expect(readMemory(JSON.stringify({ ...m, hiddenSprings: bad }), run), JSON.stringify(bad).slice(0, 40)).toBeNull();
  });
});
