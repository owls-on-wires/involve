// The springs kept hidden across a reload (rung F.5, 1.7.0: the owner's
// ruling on attempt 1's defect 3, the peer rule - a hidden spring is
// remembered as a hidden cable is).  The rest of the memory's reading is
// held by view.test.ts (rung M.2).

import { describe, expect, it } from "vitest";
import { MEMORY_NAMES, fadedOf, opacityOf, readMemory, writeMemory, type ViewMemory } from "./viewmemory";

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

// Rung L.3 (1.8.0, the owner's ruling 5 (a)): a body's opacity kept across
// a reload, by name, only where it is below 1.
describe("the bodies' opacity, kept across a reload (rung L.3)", () => {
  it("is written only for the bodies below 1, and left out when none is", () => {
    expect(fadedOf([{ name: "Frame", opacity: 0.35 }, { name: "Drum", opacity: 1 }, { name: "Hook", opacity: 0 }])).toEqual({ Frame: 0.35, Hook: 0 });
    expect(fadedOf([{ name: "Frame", opacity: 1 }])).toBeUndefined();
    // a memory with nothing faded is the same bytes as one written before 1.8.0
    expect(writeMemory({ ...m, opacity: fadedOf([{ name: "Frame", opacity: 1 }]) })).toBe(writeMemory(m));
  });
  it("reads back what it wrote, a body absent at 1", () => {
    const back = readMemory(writeMemory({ ...m, opacity: { Frame: 0.35, Hook: 0 } }), run)!;
    expect(back.opacity).toEqual({ Frame: 0.35, Hook: 0 });
    expect(opacityOf(back, "Frame")).toBe(0.35);
    expect(opacityOf(back, "Hook")).toBe(0);
    expect(opacityOf(back, "Drum")).toBe(1);
    // a name that is an object's own key in JavaScript is not one in the memory
    expect(opacityOf(back, "constructor")).toBe(1);
  });
  it("a memory written before 1.8.0 (no opacity) is read whole, every body at 1", () => {
    const back = readMemory(writeMemory(m), run)!;
    expect(back).toEqual(m);
    expect("opacity" in back).toBe(false);
    expect(opacityOf(back, "Frame")).toBe(1);
  });
  it("an opacity field that is not opacities by name is no memory at all, as the other fields", () => {
    const many = Object.fromEntries(Array.from({ length: MEMORY_NAMES + 1 }, (_, i) => [`b${i}`, 0.5]));
    for (const bad of [[0.5], "0.5", null, { Frame: 1 }, { Frame: -0.1 }, { Frame: "0.5" }, { Frame: null }, many, { ["x".repeat(1025)]: 0.5 }])
      expect(readMemory(JSON.stringify({ ...m, opacity: bad }), run), JSON.stringify(bad).slice(0, 40)).toBeNull();
    // NaN and Infinity are not JSON: written as null, refused
    expect(readMemory(JSON.stringify({ ...m, opacity: { Frame: NaN } }), run)).toBeNull();
  });
});

// Rung U.7 (1.12.0): the couplings kept hidden as the springs are, the
// field written only where one is hidden.
describe("the couplings hidden, kept across a reload (rung U.7)", () => {
  it("reads back the couplings it wrote hidden; a memory with none is the bytes it was", () => {
    const k: ViewMemory = { ...m, hiddenCouplings: ["mesh"] };
    expect(readMemory(writeMemory(k), run)).toEqual(k);
    expect(readMemory(writeMemory(m), run)!.hiddenCouplings).toBeUndefined();
    for (const bad of [[1], "mesh", null, new Array(MEMORY_NAMES + 1).fill("c")]) expect(readMemory(JSON.stringify({ ...m, hiddenCouplings: bad }), run)).toBeNull();
  });
});

// Rung W.7 (1.13.0): the pins and slots kept hidden as the couplings are,
// the field written only where one is hidden.
describe("the pins hidden, kept across a reload (rung W.7)", () => {
  it("reads back the pins it wrote hidden; a memory with none is the bytes it was", () => {
    const k: ViewMemory = { ...m, hiddenPins: ["coupler_rocker"] };
    expect(readMemory(writeMemory(k), run)).toEqual(k);
    expect(writeMemory(m)).not.toContain("hiddenPins");
    expect(readMemory(writeMemory(m), run)!.hiddenPins).toBeUndefined();
    for (const bad of [[1], "coupler_rocker", null, new Array(MEMORY_NAMES + 1).fill("p")]) expect(readMemory(JSON.stringify({ ...m, hiddenPins: bad }), run)).toBeNull();
  });
});

// Rung AH.1 (1.23.0): the stops kept hidden as the contacts are, their
// peer, the field written only where one is hidden, so a memory written
// before 1.23.0 reads as it did.
describe("the stops hidden, kept across a reload (rung AH.1)", () => {
  it("reads back the stops it wrote hidden; a memory with none is the bytes it was", () => {
    const k: ViewMemory = { ...m, hiddenStops: ["Cabinet.end|Drawer.front"] };
    expect(readMemory(writeMemory(k), run)).toEqual(k);
    expect(writeMemory(m)).not.toContain("hiddenStops");
    expect(readMemory(writeMemory(m), run)!.hiddenStops).toBeUndefined();
    for (const bad of [[1], "x", null, new Array(MEMORY_NAMES + 1).fill("s")]) expect(readMemory(JSON.stringify({ ...m, hiddenStops: bad }), run)).toBeNull();
    // rung AN.11: the loads hidden, as the stops
    const ld: ViewMemory = { ...m, hiddenLoads: ["load 2"] };
    expect(readMemory(writeMemory(ld), run)).toEqual(ld);
    expect(readMemory(writeMemory(m), run)!.hiddenLoads).toBeUndefined();
    for (const bad of [[1], "x", null, new Array(MEMORY_NAMES + 1).fill("s")]) expect(readMemory(JSON.stringify({ ...m, hiddenLoads: bad }), run)).toBeNull();
  });
});

// Rung AH.7 (1.23.0, ruling Q3 (a)): the colours chosen in Components for
// the session, kept in the tab's memory with the hidden boxes, the field
// written only where one is chosen, so a memory written before reads as
// it did.
describe("the session's colours, kept across a reload (rung AH.7)", () => {
  it("reads back the colours it wrote; a memory with none is the bytes it was; anything else no memory", () => {
    const k: ViewMemory = { ...m, colours: { bodies: { Frame: "#123456" }, stops: { "A.fa|B.fb": "#abcdef" } } };
    expect(readMemory(writeMemory(k), run)).toEqual(k);
    expect(writeMemory(m)).not.toContain("colours");
    expect(readMemory(writeMemory(m), run)!.colours).toBeUndefined();
    // an empty choice is no field
    expect(readMemory(JSON.stringify({ ...m, colours: {} }), run)!.colours).toBeUndefined();
    for (const bad of [[1], "x", null, { bodies: { Frame: "blue" } }, { wheels: { a: "#000000" } }]) expect(readMemory(JSON.stringify({ ...m, colours: bad }), run)).toBeNull();
  });
});

// Rung AD.7 (1.20.0): the force laws kept hidden as the springs are, their
// peer, the field written only where one is hidden, so a memory written
// before 1.20.0 reads as it did.
describe("the force laws hidden, kept across a reload (rung AD.7)", () => {
  it("reads back the force laws it wrote hidden; a memory with none is the bytes it was", () => {
    const k: ViewMemory = { ...m, hiddenForces: ["catch", "pad"] };
    expect(readMemory(writeMemory(k), run)).toEqual(k);
    expect(writeMemory(m)).not.toContain("hiddenForces");
    expect(readMemory(writeMemory(m), run)!.hiddenForces).toBeUndefined();
    for (const bad of [[1], "catch", null, new Array(MEMORY_NAMES + 1).fill("f")]) expect(readMemory(JSON.stringify({ ...m, hiddenForces: bad }), run)).toBeNull();
    // the memory of another run is none of this one's
    expect(readMemory(writeMemory(k), "0/other/run.isim")).toBeNull();
  });
});
