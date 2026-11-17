import { describe, expect, it } from "vitest";
import type { RunListing } from "./api";
import {
  OpenFolders,
  buildTree,
  countLeaves,
  countMatches,
  filterTree,
  fmtDuration,
  kindMark,
  leafMeta,
  leafTitle,
  locate,
  rootKey,
  rootLabels,
  treeKey,
  visibleRows,
  type TreeNode,
} from "./tree";

/** An entry of /api/runs as the server writes one (index.rs, listing):
 *  `path` the file under the root, the id `<root>/<path>`. */
function entry(root: number, p: string, o: Partial<RunListing> = {}): RunListing {
  const traj = p.endsWith("trajectory.npz") || p.endsWith(".isim");
  return {
    id: `${root}/${p}`,
    name: p,
    kind: traj ? "trajectory" : "scene",
    root: `/r${root}`,
    path: p,
    frames: traj ? 100 : 0,
    duration: traj ? 0.5 : null,
    bodies: 2,
    cables: 1,
    has_events: false,
    events: 0,
    ...o,
  };
}

/** The tree as indented lines: label [mark] for items, label/ for folders. */
function show(nodes: readonly TreeNode[], depth = 0): string[] {
  return nodes.flatMap((n) => [
    `${"  ".repeat(depth)}${n.label}${n.children.length ? "/" : ""}${n.leaf ? ` [${kindMark(n.leaf)}]` : ""}`,
    ...show(n.children, depth + 1),
  ]);
}

describe("buildTree", () => {
  it("lays out nested folders as on disk, a loose run's folder as one item", () => {
    const t = buildTree(
      ["/data/runs"],
      [
        entry(0, "sweep/case10/trajectory.npz"),
        entry(0, "sweep/case2/trajectory.npz"),
        entry(0, "sweep/deep/er/still/trajectory.npz"),
        entry(0, "arm/arm.isim"),
        entry(0, "arm/arm.iscene"),
        entry(0, "arm/scene/scene.json"),
        entry(0, "loose/drum.json"),
        entry(0, "top/trajectory.npz"),
      ],
    );
    expect(show(t)).toEqual([
      "runs/",
      "  arm/ [isim]",
      "    arm [iscene]",
      "    scene [scene]",
      "  loose/",
      "    drum [scene]",
      "  sweep/",
      "    deep/",
      "      er/",
      "        still [run]",
      "    case2 [run]",
      "    case10 [run]",
      "  top [run]",
    ]);
    // no node is a file inside a run's folder
    const all: TreeNode[] = [];
    const walk = (l: readonly TreeNode[]): void => l.forEach((n) => (all.push(n), walk(n.children)));
    walk(t);
    expect(all.some((n) => n.label === "trajectory.npz" || n.label === "trajectory")).toBe(false);
    expect(countLeaves(t)).toBe(8);
    // keys are unique
    expect(new Set(all.map((n) => n.key)).size).toBe(all.length);
  });

  it("shows no folder that holds nothing openable: it is built from the runs", () => {
    const t = buildTree(["/a", "/empty"], [entry(0, "x/y/trajectory.npz")]);
    expect(show(t)).toEqual(["a/", "  x/", "    y [run]"]);
  });

  it("keeps two roots with the same folder name apart", () => {
    const roots = ["/home/u/one/runs", "/home/u/two/runs"];
    const t = buildTree(roots, [entry(0, "a/trajectory.npz"), entry(1, "a/trajectory.npz")]);
    expect(t.map((n) => n.label)).toEqual(["one/runs", "two/runs"]);
    expect(t[0]!.key).not.toBe(t[1]!.key);
    expect(t[0]!.children[0]!.leaf!.id).toBe("0/a/trajectory.npz");
    expect(t[1]!.children[0]!.leaf!.id).toBe("1/a/trajectory.npz");
    expect(t[0]!.children[0]!.key).not.toBe(t[1]!.children[0]!.key);
    expect(rootLabels(["/x/runs", "/y/other"])).toEqual(["runs", "other"]);
    expect(rootLabels(["/same", "/same"])).toEqual(["/same", "/same"]);
  });

  it("makes a root that is one container that one item", () => {
    const t = buildTree(["/work/out/arm.isim"], [entry(0, "arm.isim")]);
    expect(t).toHaveLength(1);
    expect(t[0]!.root).toBe(true);
    expect(t[0]!.children).toEqual([]);
    expect(t[0]!.label).toBe("arm");
    expect(t[0]!.leaf).toMatchObject({ id: "0/arm.isim", kind: "container", ext: "isim", hasFrames: true });
    // and a root folder that holds one container is a folder with it in
    const f = buildTree(["/work/out"], [entry(0, "arm.isim")]);
    expect(show(f)).toEqual(["out/", "  arm [isim]"]);
  });

  it("keeps an id that needs escaping exactly as the server gave it", () => {
    const odd = "we & ird/#1 %20 <b>\"q'?=/trajectory.npz";
    const t = buildTree(["/r"], [entry(0, odd), entry(0, "a+b c.isim")]);
    const hit = locate(t, `0/${odd}`);
    expect(hit).not.toBeNull();
    expect(hit!.node.label).toBe("#1 %20 <b>\"q'?=");
    expect(hit!.node.leaf!.id).toBe(`0/${odd}`);
    expect(locate(t, "0/a+b c.isim")!.node.label).toBe("a+b c");
    // the id survives the address bar both ways
    expect(decodeURIComponent(encodeURIComponent(hit!.node.leaf!.id))).toBe(`0/${odd}`);
    expect(new URLSearchParams(`run=${encodeURIComponent(`0/${odd}`)}`).get("run")).toBe(`0/${odd}`);
  });

  it("marks an unreadable item, with the server's reason in its title", () => {
    const t = buildTree(["/r"], [entry(0, "bad/trajectory.npz", { error: "BadZipFile: File is not a zip file", frames: 0 })]);
    const n = t[0]!.children[0]!;
    expect(n.leaf!.error).toBe("BadZipFile: File is not a zip file");
    expect(leafMeta(n.leaf!)).toBe("unreadable");
    expect(leafTitle(n)).toContain("BadZipFile: File is not a zip file");
  });

  it("lets a folder be an item and hold more (a sweep that is itself a run)", () => {
    const t = buildTree(["/r"], [entry(0, "s/trajectory.npz"), entry(0, "s/c1/trajectory.npz")]);
    const s = t[0]!.children[0]!;
    expect(s.leaf!.id).toBe("0/s/trajectory.npz");
    expect(s.children.map((c) => c.label)).toEqual(["c1"]);
  });

  it("builds 5,000 runs in under 50 ms, or a few times a reference sort on a loaded host", () => {
    const REF_FACTOR = 3;
    const runs: RunListing[] = [];
    for (let i = 0; i < 5000; i++) {
      const p = i % 3 === 0 ? `sweep${i % 7}/batch${i % 50}/case${i}/trajectory.npz` : i % 3 === 1 ? `c/${i % 40}/r${i}.isim` : `s/${i % 9}/s${i}.json`;
      runs.push(entry(i % 2, p));
    }
    buildTree(["/a", "/b"], runs); // warm the JIT
    // The bound is wall time on a shared host (1.2.0's record, the owner's ruling
    // of 2026-11-13 on timing limits): the build is timed as the least of
    // three, against the greater of 50 ms and a few times a reference
    // measured in the same run - the same paths split and sorted, O(n log n)
    // work of the same order as the build - so a loaded host scales the
    // bound with itself and a quadratic build still fails by a wide margin.
    // The reference is timed as the build is (rung M.4a; M.3's verifier,
    // fault 4): warmed once, then the least of three.  Timed once and cold
    // it read high under load (49 ms against the build's 67 ms, a bound of
    // 147 ms), so the bound rose further than the host's load explained.
    const paths = runs.map((r) => r.path);
    const reference = () => paths.map((p) => p.split("/")).sort((a, b) => (a.join("/") < b.join("/") ? -1 : 1));
    reference(); // warm the JIT, as the build is
    let refMs = Infinity;
    for (let i = 0; i < 3; i++) {
      const r0 = performance.now();
      reference();
      refMs = Math.min(refMs, performance.now() - r0);
    }
    let ms = Infinity;
    let t = buildTree(["/a", "/b"], runs);
    for (let i = 0; i < 3; i++) {
      const t0 = performance.now();
      t = buildTree(["/a", "/b"], runs);
      ms = Math.min(ms, performance.now() - t0);
    }
    const bound = Math.max(50, REF_FACTOR * refMs);
    console.log(`5,000 runs built into a tree in ${ms.toFixed(1)} ms (the reference sort ${refMs.toFixed(1)} ms, bound ${bound.toFixed(1)} ms)`);
    expect(countLeaves(t)).toBe(5000);
    expect(ms).toBeLessThan(bound);
    // the rows of a fully open tree, and a filter over it, are as quick:
    // under the same 50 ms, timed as the least of three after a warm-up
    // (rung M.4a: one cold measure was the other wall-clock read here)
    visibleRows(t, () => true);
    filterTree(t, "case4");
    let rowsMs = Infinity;
    for (let i = 0; i < 3; i++) {
      const t1 = performance.now();
      visibleRows(t, () => true);
      filterTree(t, "case4");
      rowsMs = Math.min(rowsMs, performance.now() - t1);
    }
    console.log(`the open tree's rows and a filter over it in ${rowsMs.toFixed(1)} ms`);
    expect(rowsMs).toBeLessThan(50);
  });
});

describe("filterTree", () => {
  const t = buildTree(["/r"], [entry(0, "sweep/a1/trajectory.npz"), entry(0, "sweep/b2/trajectory.npz"), entry(0, "other/x.isim")]);

  it("narrows to the matches and their ancestors", () => {
    expect(show(filterTree(t, "b2"))).toEqual(["r/", "  sweep/", "    b2 [run]"]);
    expect(show(filterTree(t, "SWEEP"))).toEqual(["r/", "  sweep/", "    a1 [run]", "    b2 [run]"]);
    expect(show(filterTree(t, "sweep a1"))).toEqual(["r/", "  sweep/", "    a1 [run]"]);
    expect(filterTree(t, "nothing")).toEqual([]);
    expect(filterTree(t, "  ")).toEqual(t);
  });

  it("matches an id too", () => {
    expect(show(filterTree(t, "x.isim"))).toEqual(["r/", "  other/", "    x [isim]"]);
  });

  it("takes a container's extension in lower case only, as the server does", () => {
    const s = buildTree(["/r"], [entry(0, "a.isim"), entry(0, "B.ISIM", { kind: "trajectory" })]);
    expect(show(s)).toEqual(["r/", "  a [isim]", "  B.ISIM [run]"]);
  });

  it("counts the items that match, not a folder that is an item kept as an ancestor", () => {
    // sweep is itself a run (its own trajectory.npz) and holds b2
    const s = buildTree(["/r"], [entry(0, "sweep/trajectory.npz"), entry(0, "sweep/b2/trajectory.npz"), entry(0, "c3.isim")]);
    const shown = filterTree(s, "b2");
    expect(countLeaves(shown)).toBe(2); // sweep and b2 are shown ...
    expect(countMatches(shown, "b2")).toBe(1); // ... one of them matches
    expect(countMatches(s, "sweep")).toBe(2);
    expect(countMatches(s, "")).toBe(3);
    expect(countMatches(s, "nothing")).toBe(0);
  });
});

describe("rows and keys", () => {
  const t = buildTree(["/r"], [entry(0, "f/a/trajectory.npz"), entry(0, "f/b/trajectory.npz"), entry(0, "z.isim")]);
  const open = new OpenFolders();
  const rows = (): ReturnType<typeof visibleRows> => visibleRows(t, (k) => open.isOpen(k));
  const fKey = t[0]!.children[0]!.key;

  it("shows a root open and a folder shut by default, and remembers a change", () => {
    expect(rows().map((r) => r.node.label)).toEqual(["r", "f", "z"]);
    open.set(fKey, true);
    expect(rows().map((r) => `${r.depth}:${r.node.label}`)).toEqual(["1:r", "2:f", "3:a", "3:b", "2:z"]);
    const again = OpenFolders.parse(open.serialise());
    expect(again.isOpen(fKey)).toBe(true);
    again.set(t[0]!.key, false);
    expect(OpenFolders.parse(again.serialise()).isOpen(t[0]!.key)).toBe(false);
    expect(OpenFolders.parse("not json").isOpen(fKey)).toBe(false);
    expect(OpenFolders.parse('[1, {"a": 2}]').isOpen(rootKey("/r"))).toBe(true);
  });

  it("walks the tree with the arrow keys, Home and End", () => {
    const r = rows(); // r, f, a, b, z (f open)
    expect(treeKey(r, null, "ArrowDown").focus).toBe(r[0]!.node.key);
    expect(treeKey(r, r[0]!.node.key, "ArrowDown").focus).toBe(fKey);
    expect(treeKey(r, r[2]!.node.key, "ArrowUp").focus).toBe(fKey);
    expect(treeKey(r, r[0]!.node.key, "ArrowUp").focus).toBe(r[0]!.node.key);
    expect(treeKey(r, r[0]!.node.key, "End").focus).toBe(r[4]!.node.key);
    expect(treeKey(r, r[4]!.node.key, "Home").focus).toBe(r[0]!.node.key);
    // Left on an item steps to its folder; on an open folder shuts it
    expect(treeKey(r, r[3]!.node.key, "ArrowLeft").focus).toBe(fKey);
    expect(treeKey(r, fKey, "ArrowLeft").collapse).toBe(fKey);
    // Right on an open folder steps into it
    expect(treeKey(r, fKey, "ArrowRight").focus).toBe(r[2]!.node.key);
    // Enter or Space opens an item
    expect(treeKey(r, r[2]!.node.key, "Enter").open).toBe("0/f/a/trajectory.npz");
    expect(treeKey(r, r[4]!.node.key, " ").open).toBe("0/z.isim");
    // a key that is not the tree's goes on
    expect(treeKey(r, fKey, "Tab").handled).toBe(false);
    expect(treeKey(r, fKey, "x").handled).toBe(false);
  });

  it("opens and shuts a folder with Right, Left and Enter", () => {
    open.set(fKey, false);
    const r = rows();
    expect(treeKey(r, fKey, "ArrowRight").expand).toBe(fKey);
    expect(treeKey(r, fKey, "Enter").expand).toBe(fKey);
    open.set(fKey, true);
    expect(treeKey(rows(), fKey, "Enter").collapse).toBe(fKey);
  });

  it("finds an item's ancestors, to open them when it is opened from the address", () => {
    const hit = locate(t, "0/f/b/trajectory.npz");
    expect(hit!.ancestors).toEqual([t[0]!.key, fKey]);
    expect(locate(t, "0/nope")).toBeNull();
  });
});

describe("what a row says", () => {
  it("gives a run's frames and duration, in ms under a second", () => {
    expect(fmtDuration(0.03)).toBe("30 ms");
    expect(fmtDuration(0.4199999999999675)).toBe("420 ms");
    expect(fmtDuration(4.399999999999068)).toBe("4.4 s");
    const t = buildTree(["/r"], [entry(0, "a/trajectory.npz", { frames: 1761, duration: 4.399999999999068 }), entry(0, "s.iscene")]);
    expect(leafMeta(t[0]!.children[0]!.leaf!)).toBe("1,761 frames, 4.4 s");
    expect(leafMeta({ ...t[0]!.children[0]!.leaf!, frames: 1 })).toBe("1 frame, 4.4 s");
    expect(leafMeta(t[0]!.children[1]!.leaf!)).toBe("no frames");
    expect(kindMark(t[0]!.children[1]!.leaf!)).toBe("iscene");
    expect(leafTitle(t[0]!.children[1]!)).toContain("a container (.iscene) holding a scene");
  });
});
