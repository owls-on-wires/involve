import { describe, expect, it } from "vitest";
import { EASE_MS, between, easeOut, poseAt, type Pose } from "./motion";

const a: Pose = { position: [100, 100, 200], target: [0, 0, 0] };
const b: Pose = { position: [0, 0, 60], target: [5, 0, 0] };
const dist = (p: Pose): number => Math.hypot(p.position[0] - p.target[0], p.position[1] - p.target[1], p.position[2] - p.target[2]);

describe("the camera's ease to a view", () => {
  it("leaves at once, lands gently, never overshoots", () => {
    expect(easeOut(0)).toBe(0);
    expect(easeOut(1)).toBe(1);
    expect(easeOut(-1)).toBe(0);
    expect(easeOut(2)).toBe(1);
    let last = 0;
    for (let k = 1; k <= 100; k++) {
      const v = easeOut(k / 100);
      expect(v).toBeGreaterThanOrEqual(last);
      expect(v).toBeLessThanOrEqual(1);
      last = v;
    }
    expect(easeOut(0.5)).toBeGreaterThan(0.8); // most of the way in half the time
  });

  it("is exactly the start at 0 and exactly the view at 1", () => {
    expect(between(a, b, 0)).toEqual(a);
    expect(between(a, b, 1)).toEqual(b);
    const e = { from: a, to: b, start: 1000, ms: EASE_MS };
    expect(poseAt(e, 1000 + EASE_MS)).toEqual({ pose: b, done: true });
    expect(poseAt(e, 1000 + EASE_MS * 10).done).toBe(true);
    expect(poseAt(e, 1000 + EASE_MS / 2).done).toBe(false);
    // no ease (reduced motion): there at once
    expect(poseAt({ ...e, ms: 0 }, 1000)).toEqual({ pose: b, done: true });
  });

  it("swings round the target: the distance changes evenly (geometric), never through the model", () => {
    const mids = [0.25, 0.5, 0.75].map((s) => between(a, b, s));
    const ra = dist(a);
    const rb = dist(b);
    mids.forEach((m, k) => expect(dist(m)).toBeCloseTo(ra * (rb / ra) ** [0.25, 0.5, 0.75][k]!, 6));
    for (const m of mids) expect(dist(m)).toBeGreaterThan(Math.min(ra, rb) - 1e-9);
  });

  it("turns half-way round to the opposite side without passing through the target", () => {
    const front: Pose = { position: [0, 0, 100], target: [0, 0, 0] };
    const back: Pose = { position: [0, 0, -100], target: [0, 0, 0] };
    for (const s of [0.1, 0.5, 0.9]) expect(dist(between(front, back, s))).toBeCloseTo(100, 6);
    expect(between(front, back, 0.5).position[2]).toBeCloseTo(0, 6);
  });
});
