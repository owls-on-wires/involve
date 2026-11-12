import { describe, expect, it } from "vitest";
import { RETRY_FIRST_MS, RETRY_MAX_MS, failureStatus, retryDelay, retryable, turnsWithoutJoints } from "./retry";

// B-12: chunks that failed while the server was stopped were never asked
// for again.
describe("retryable and retryDelay (B-12)", () => {
  it("asks again after no answer or a server that is busy, not after a refusal", () => {
    for (const s of [null, 429, 502, 503, 504]) expect(retryable(s)).toBe(true);
    for (const s of [400, 403, 404, 414, 422, 500, -1]) expect(retryable(s)).toBe(false);
  });
  it("waits longer each time, up to a bound", () => {
    expect(retryDelay(0)).toBe(RETRY_FIRST_MS);
    expect(retryDelay(1)).toBe(2 * RETRY_FIRST_MS);
    expect(retryDelay(50)).toBe(RETRY_MAX_MS);
    for (let k = 1; k < 20; k++) expect(retryDelay(k)).toBeGreaterThanOrEqual(retryDelay(k - 1));
  });
  it("reads a failure's status", () => {
    expect(failureStatus({ status: 503 })).toBe(503);
    expect(failureStatus(new TypeError("Failed to fetch"))).toBeNull();
    expect(failureStatus(new Error("bad chunk"))).toBe(-1);
  });
});

describe("turnsWithoutJoints (a joints refusal costs only the forces)", () => {
  it("asks again without the joints on a 422 alone", () => {
    expect(turnsWithoutJoints(422)).toBe(true);
    for (const st of [null, -1, 400, 404, 416, 429, 500, 502, 503, 504]) expect(turnsWithoutJoints(st)).toBe(false);
  });
});
