// Rung M.6's third fix round, after the stranger's walk 3 (GOAL.md, the
// record's "M.6, walk 3" and "M.6, fix round 3"): the pure parts of its
// viewer fixes, with the runs and the words the walk saw.
import { describe, expect, it } from "vitest";
import type { RunListing } from "./api";
import { errorHint, errorTitle, shownAs } from "./info";
import { buildTree, leafMeta, leafTitle, locate } from "./tree";

describe("a scene the server refuses is greyed and called a scene (finding 2)", () => {
  // the server's listing of the stranger's typo3.json (crates/viewer/tests/listing.rs)
  const refused: RunListing = {
    id: "0/typo3.json",
    name: ":typo3",
    kind: "scene",
    root: "/walk3/mine",
    path: "typo3.json",
    frames: 0,
    bodies: 2,
    cables: 1,
    error: "SceneError: tendons.joints[0](Block): expected the fields a joint has (body, parent, friction, mu, drag, radius, noback, duty_cap); found muu",
  } as RunListing;
  it("greys the item with the server's reason on hover", () => {
    const tree = buildTree(["/walk3/mine"], [refused]);
    const n = locate(tree, refused.id)!.node;
    expect(leafMeta(n.leaf!)).toBe("unreadable");
    const title = leafTitle(n);
    expect(title).toContain("cannot be read");
    expect(title).toContain("muu");
    expect(title).not.toContain("a scene alone");
  });
  it("heads the error page by what the item is", () => {
    expect(shownAs("scene")).toBe("scene");
    expect(shownAs("trajectory")).toBe("run");
    // a mistyped address, not in the listing, names a run
    expect(shownAs(undefined)).toBe("run");
    expect(errorTitle("scene")).toBe("This scene cannot be shown");
    expect(errorTitle("run")).toBe("This run cannot be shown");
    const scene = errorHint(422, refused.error!, refused.id, "scene");
    expect(scene).toMatch(/refused it/);
    expect(scene).toMatch(/Correct the scene file/);
    expect(scene).not.toMatch(/\brun\b/);
    // a run's refusal says what it said
    expect(errorHint(422, "x", "0/a/trajectory.npz")).toMatch(/not a run this viewer can read/);
  });
});
