// Rung M.6's first fix round, after the stranger's walk 1 (GOAL.md, the
// record's "M.6, walk 1" and "M.6, fix round 1"): the pure parts of its
// viewer fixes, with the numbers and names the walk saw.
import { describe, expect, it } from "vitest";
import { runLabel } from "./info";

describe("the run's name when a folder is served (finding 8)", () => {
  it("says the folder once when the file's name is the folder's", () => {
    expect(runLabel("relay/relay")).toEqual({ text: "relay", title: "relay/relay" });
    expect(runLabel("tackle/tackle").text).toBe("tackle");
    expect(runLabel("out/relay/relay")).toEqual({ text: "out/relay", title: "out/relay/relay" });
  });
  it("shows any other name whole", () => {
    expect(runLabel("capstan")).toEqual({ text: "capstan", title: "capstan" });
    expect(runLabel("runs/a/b")).toEqual({ text: "runs/a/b", title: "runs/a/b" });
    expect(runLabel("relay/relays").text).toBe("relay/relays");
    expect(runLabel("x//").text).toBe("x//");
  });
});
