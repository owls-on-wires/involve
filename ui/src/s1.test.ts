// Rung S.1 of GOAL.md v1.4 (item 3): a segment run out, the route
// monitor's `route_run_out`, in words.  The event names its cord in
// `where` and its segment and node in its values; the viewer says it as
// a sentence, "cord slips's segment 1 ran out at node 1", before the
// lengths, in the line, the mark's title and the Events list's row.
import { afterEach, describe, expect, it } from "vitest";
import { eventLine, eventSentence, eventValues, rowValues } from "./events";
import { STANDARD_UNITS, setUnits } from "./units";

afterEach(() => setUnits(STANDARD_UNITS));

// docs/examples/3-capstan with its tail under the post, run for 8 s:
// events.csv "segment=1 node=1 span=2.05808e-05 length=0.0260635
// rest=0.0260307 step_failed=False"
const RUNOUT = { kind: "route_run_out", where: "slips/Smooth", values: { segment: 1, node: 1, span: 2.05808e-5, length: 0.0260635, rest: 0.0260307, step_failed: "False" } };

describe("a segment run out in words (rung S.1)", () => {
  it("says which segment ran out at which node, then its lengths", () => {
    expect(eventSentence(RUNOUT)).toBe("cord slips's segment 1 ran out at node 1");
    const line = eventLine("457.900 ms", RUNOUT);
    expect(line.startsWith("457.900 ms  route_run_out  slips/Smooth: cord slips's segment 1 ran out at node 1, span ")).toBe(true);
    expect(line).toContain("its span passed through zero");
    expect(line).not.toMatch(/, segment 1|, node 1|False/);
  });
  it("the row puts the sentence first, whatever its length", () => {
    const row = rowValues(RUNOUT.values, RUNOUT);
    expect(row[0]).toBe("cord slips's segment 1 ran out at node 1");
    expect(row.some((w) => w.startsWith("length "))).toBe(true);
    expect(row).toHaveLength(5);
  });
  it("a failed step reads as one, and the values alone keep the file's keys", () => {
    const failed = { ...RUNOUT, values: { ...RUNOUT.values, step_failed: "True" } };
    expect(eventValues(failed.values, failed)).toContain("the step after it failed");
    expect(eventValues(RUNOUT.values)).toMatch(/^segment 1, node 1, span /);
  });
  it("another kind, or a run-out without its segment, has no sentence", () => {
    expect(eventSentence({ kind: "route_unwrap", where: "unwrap/Post", values: { node: 1 } })).toBeNull();
    expect(eventSentence({ kind: "route_run_out", where: "c/Post", values: { node: 1 } })).toBeNull();
  });
});
