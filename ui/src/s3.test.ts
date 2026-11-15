// Rung S.3 of GOAL.md v1.4 (item 6): the motor monitors, `motor_stall` and
// `motor_current` (crates/monitors' motor.rs), in words.  Their `limit` is
// a current, so their values are in the event kind's units (amperes,
// newton metres, radians a second, seconds), not the overload's newtons.
import { afterEach, describe, expect, it } from "vitest";
import { eventLine, eventValueWords } from "./events";
import { STANDARD_UNITS, setUnits } from "./units";

afterEach(() => setUnits(STANDARD_UNITS));

// out/next/S.3/item6/stall.json's events.csv (a motor's arm held by a cord)
const CURRENT = { kind: "motor_current", where: "Arm", values: { current: 1.59572, limit: 1.5, torque: 0.393612, duty: 1, speed: 2.12777 } };
const STALL = { kind: "motor_stall", where: "Arm", values: { speed: 0.0297941, threshold: 0.5, noload: 10, duty: 1, since: 0.18, window: 0.05, torque: 0.50149, current: 2.00566 } };

describe("the motor monitors' events in words (rung S.3)", () => {
  it("a current over its limit reads in amperes, not newtons", () => {
    const line = eventLine("110.000 ms", CURRENT);
    expect(line.startsWith("110.000 ms  motor_current  Arm: current ")).toBe(true);
    expect(line).toMatch(/current 1\.\d+ A, limit 1\.\d+ A, torque 0\.\d+ N m, duty 1, speed 2\.\d+ rad\/s$/);
    expect(line).not.toContain(" N,");
  });
  it("a stall reads its spell in seconds and its speeds in radians a second", () => {
    const line = eventLine("230.000 ms", STALL);
    expect(line).toContain("threshold 0.5");
    expect(line).toMatch(/since 0\.18\d* s, window 0\.05\d* s/);
    expect(line).toMatch(/noload 10(\.0+)? rad\/s/);
    expect(line).toMatch(/current 2\.\d+ A$/);
  });
  it("the same keys of another kind keep their own words", () => {
    expect(eventValueWords("limit", 11.1333, "cable_overload")).toMatch(/ N$/);
    expect(eventValueWords("limit", 11.1333)).toMatch(/ N$/);
    expect(eventValueWords("current", "nan", "motor_stall")).toBe("current nan");
  });
});
