import { describe, expect, it } from "vitest";
import { EVENT_FRAME_LEAST, eventFrame } from "./eventframe";

describe("eventFrame", () => {
  it("centres the sphere on the box of the mark's points, its radius the half diagonal", () => {
    const f = eventFrame([[0, 0, 0], [0.3, 0.4, 0], [0.1, 0.2, 1.2]], 10);
    expect(f!.centre).toEqual([0.15, 0.2, 0.6]);
    expect(f!.radius).toBeCloseTo(Math.hypot(0.3, 0.4, 1.2) / 2, 15);
  });
  it("frames a point with its surroundings: never under a share of the model's size", () => {
    const f = eventFrame([[1, 2, 3]], 2);
    expect(f).toEqual({ centre: [1, 2, 3], radius: 2 * EVENT_FRAME_LEAST });
    // a segment far shorter than the floor takes the floor too
    expect(eventFrame([[0, 0, 0], [1e-6, 0, 0]], 1)!.radius).toBe(EVENT_FRAME_LEAST);
  });
  it("skips points that are not finite and frames nothing without one", () => {
    expect(eventFrame([], 1)).toBeNull();
    expect(eventFrame([[NaN, 0, 0], [0, Infinity, 0], [1, 2]], 1)).toBeNull();
    expect(eventFrame([[NaN, 0, 0], [0, 0, 1]], 1)!.centre).toEqual([0, 0, 1]);
    // a point on a model of no size: nothing to fill the view with
    expect(eventFrame([[0, 0, 0]], 0)).toBeNull();
  });
});

describe("the frame key", () => {
  it("F frames the chosen event, from anywhere the timeline's keys reach, not from a text field", async () => {
    const { keyOwner, timelineKey } = await import("./keys");
    expect(timelineKey("f", false)).toEqual({ kind: "frameEvent" });
    expect(timelineKey("F", true)).toEqual({ kind: "frameEvent" });
    expect(keyOwner({ tag: "canvas" }, "f")).toBe("timeline");
    expect(keyOwner({ tag: "button" }, "f")).toBe("timeline");
    expect(keyOwner({ tag: "input", type: "search" }, "f")).toBe("control");
  });
});

describe("eventState (the audit's A-1)", () => {
  it("keeps a chosen event while its frame is asked for, and marks it only once that frame is shown", async () => {
    const { eventState } = await import("./eventframe");
    // chosen, its frame (7615) still loading: kept, not marked
    expect(eventState(7615, 0, 7615)).toEqual({ kept: true, marked: false });
    // the frame arrived
    expect(eventState(7615, 7615, 7615)).toEqual({ kept: true, marked: true });
    // a step away: let go
    expect(eventState(7616, 7615, 7615)).toEqual({ kept: false, marked: false });
    // no frame for it
    expect(eventState(0, 0, -1)).toEqual({ kept: false, marked: false });
  });
});

describe("eventFramePoints (M.6, walk 2's finding 1)", () => {
  it("frames the sleeved segment alone when one is drawn, the body's box only when none is", async () => {
    const { eventFramePoints } = await import("./eventframe");
    const box = [[-0.3, -0.2, 0], [0.3, 0.2, 1.1]];
    const sleeve = [[0.05, 0, 0.6], [0.05, 0, 0.9]];
    // the examples' faults run: lift's segment 0 and the Frame body - the span, not the machine
    expect(eventFramePoints({ box, sleeve, dot: [] })).toEqual(sleeve);
    const f = eventFrame(eventFramePoints({ box, sleeve, dot: [] }), 1.1)!;
    expect(f.centre).toEqual([0.05, 0, 0.75]);
    expect(f.radius).toBeCloseTo(0.15, 15);
    // a body alone, or a dot with its body: as before
    expect(eventFramePoints({ box, sleeve: [], dot: [] })).toEqual(box);
    expect(eventFramePoints({ box, sleeve: [], dot: [[0, 0, 0.5]] })).toEqual([...box, [0, 0, 0.5]]);
    expect(eventFramePoints({ box: [], sleeve: [], dot: [] })).toEqual([]);
  });
});
