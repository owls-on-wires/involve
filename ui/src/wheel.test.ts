import { describe, expect, it } from "vitest";
import { wheelNotches, zoomScale, ZOOM_PER_NOTCH } from "./wheel";

describe("the wheel's notches", () => {
  it("reads one notch from 100 px, 3 lines or 1 page", () => {
    expect(wheelNotches(100, 0)).toBe(1);
    expect(wheelNotches(-100, 0)).toBe(1);
    expect(wheelNotches(3, 1)).toBe(1);
    expect(wheelNotches(-1, 2)).toBe(1);
  });
  it("adds a smooth wheel's small events up to the notch", () => {
    let n = 0;
    for (let i = 0; i < 20; i++) n += wheelNotches(5, 0);
    expect(n).toBeCloseTo(1, 12);
  });
  it("is 0 for a 0 delta and for a delta that is not a number", () => {
    expect(wheelNotches(0, 0)).toBe(0);
    expect(wheelNotches(Number.NaN, 0)).toBe(0);
    expect(wheelNotches(Number.POSITIVE_INFINITY, 0)).toBe(0);
  });
});

describe("the zoom scale", () => {
  it("is 0.95 a notch at zoom speed 1, compounding over notches", () => {
    expect(zoomScale(100, 0, 1)).toBeCloseTo(ZOOM_PER_NOTCH, 12);
    expect(zoomScale(400, 0, 1)).toBeCloseTo(ZOOM_PER_NOTCH ** 4, 12);
    expect(zoomScale(3, 1, 1)).toBeCloseTo(ZOOM_PER_NOTCH, 12);
  });
  it("does not depend on the device pixel ratio: a finite step for any delta", () => {
    // three r160's reading, 100 * (window.devicePixelRatio | 0), was 0 at a
    // ratio of 0.91 and the step 0.95 ** Infinity = 0, a jump to the bound
    for (const delta of [1, 53, 100, 2000]) {
      const s = zoomScale(delta, 0, 1);
      expect(s).toBeGreaterThan(0);
      expect(s).toBeLessThan(1);
    }
  });
});
