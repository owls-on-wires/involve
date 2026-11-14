// Rung M.6's third fix round, after the stranger's walk 3 (GOAL.md, the
// record's "M.6, walk 3" and "M.6, fix round 3"): the pure parts of its
// viewer fixes, with the runs and the words the walk saw.
import { describe, expect, it } from "vitest";
import type { RunListing } from "./api";
import { markGroups, markTitle, nextOfMark } from "./events";
import { errorHint, errorTitle, shownAs } from "./info";
import { settingFields, settingName } from "./settings";
import { buildTree, leafMeta, leafTitle, locate } from "./tree";
import { STANDARD_UNITS, clockTime, playheadTime } from "./units";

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

describe("events at one time share one mark that chooses each in turn (finding 3)", () => {
  // the shipped faults run's events.csv: two at 0 ms, two at 50 ms
  const faults = [0, 0, 0.01, 0.05, 0.05, 0.14];
  it("groups them by their time, in the file's order", () => {
    expect(markGroups(faults)).toEqual([[0, 1], [2], [3, 4], [5]]);
    expect(markGroups([])).toEqual([]);
    expect(markGroups([0.25, 0.5, 0.75])).toEqual([[0], [1], [2]]);
  });
  it("a click chooses the next of a shared mark's events, round", () => {
    const g = [0, 1];
    expect(nextOfMark(g, null)).toBe(0);
    expect(nextOfMark(g, 0)).toBe(1);
    expect(nextOfMark(g, 1)).toBe(0);
    // an event of another mark shown: the first
    expect(nextOfMark(g, 3)).toBe(0);
    expect(nextOfMark([5], 5)).toBe(5);
  });
  it("its title names each", () => {
    expect(markTitle(["0 ms  joint_past_stop  B"])).toBe("0 ms  joint_past_stop  B");
    const t = markTitle(["0 ms  joint_past_stop  B", "0 ms  route_through_body  through/Wall"]);
    expect(t.split("\n")).toEqual(["2 events at this time (a click chooses the next):", "0 ms  joint_past_stop  B", "0 ms  route_through_body  through/Wall"]);
  });
});

describe("every time is written as the clock writes it (finding 5)", () => {
  const u = { ...STANDARD_UNITS };
  it("the walk's own scene: 70 ms, as the clock, not 70.0 ms", () => {
    // mine/scene.json: 0.5 s at 400 frames a second
    expect(playheadTime(0.07, 0.5, u, 0.0025)).toBe("70 ms");
    expect(clockTime(0.07, 0.5, u, 0.0025).replace(/[  ]+$/, "")).toBe("70 ms");
  });
  it("the pinned frame's heading and the track's value at frame 0: 0 s", () => {
    // the counterweight: 5.4 s at 100 frames a second
    expect(playheadTime(0, 5.4, u, 0.01)).toBe("0 s");
    expect(playheadTime(1, 5.4, u, 0.01)).toBe("1 s");
    expect(playheadTime(1.55, 3.09, u, 0.01)).toBe("1.55 s");
  });
});

describe("no two comboboxes share a name (finding 12)", () => {
  const fields = settingFields(["real time (1x)"], ["50,000 faces (full)"]);
  it("a control a run opens with says so", () => {
    const speed = fields.find((f) => f.id === "speed")!;
    expect(settingName(speed)).toBe("Playback speed a run opens with");
    expect(settingName(fields.find((f) => f.id === "detail")!)).toBe("Mesh detail a run opens with");
    // the visible label starts the name (label in name)
    for (const f of fields) expect(settingName(f).startsWith(f.label)).toBe(true);
  });
  it("none is the name of a player or View control", () => {
    // index.html's: the player's speed, the View's cable width, mesh detail and edges
    const others = ["playback speed", "cable width", "mesh detail", "edges"];
    const names = fields.map((f) => settingName(f).toLowerCase());
    for (const o of others) expect(names, o).not.toContain(o);
    expect(new Set(names).size).toBe(names.length);
  });
});
