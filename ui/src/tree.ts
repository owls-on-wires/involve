// The file tree (1.1.0): what the server serves, as folders on disk.
//
// The run drop-down this replaces was a flat list of names; with a folder
// of sweeps, containers and scenes it did not show where anything was.
// The tree is built here, in the app, from `/api/runs` alone (its `roots`,
// and each entry's id, `path` and details): no new endpoint, and nothing
// the server walks twice.  The server already walks its roots again on
// every `/api/runs` (`crates/viewer/src/index.rs`, `listing`), so the
// panel's refresh is asking for the list again.
//
// The shape, from the top:
//
// - a **root** per server root that holds anything openable, named by its
//   folder's name (two roots with the same folder name are told apart by
//   as many parent folders as it takes; the full path is the title);
// - **folders** as they are on disk, only those on the way to something
//   openable (a folder that holds nothing openable never appears: the
//   tree is made from the runs, not from the disk);
// - **leaves**: a loose run (a folder holding `trajectory.npz`) is that
//   folder, one item, not a folder holding a file; so is a folder whose
//   scene is `scene.json` (the listing names both by the folder); any other
//   scene file is an item named by its stem, inside its folder; a
//   container (`.isim`, `.iscene`) is one item named by its stem, its kind
//   from its extension.  A root that is one container is that one item.
//
// A folder can be a leaf and hold more (a sweep's folder that is itself a
// run, with its cases below it): such a node has both, opens on a click of
// its name and expands on its arrow, as any tree in a file manager does.
// So does a folder holding one run and the scenes it was made from (an
// example's `.isim`, `.iscene` and unpacked `scene/`): the folder opens the
// run, the scenes are its parts (`group`, 1.2.0).
//
// Everything here is pure: the DOM is `filetree.ts`'s, the wiring
// `main.ts`'s.  Ids are kept exactly as the server gives them (they may
// hold any character a file name may) and are only ever escaped where
// they are put into a URL or onto the page, never parsed back from either.

import type { RunListing } from "./api";
import { fmtDuration as unitsDuration } from "./units";

/** What a leaf is: a loose run's folder, a scene file, or a container. */
export type LeafKind = "run" | "scene" | "container";

/** The container extensions (`involve-container`): a file with one of
 *  these is one item. */
export const CONTAINER_EXTS = ["isim", "iscene"] as const;
export type ContainerExt = (typeof CONTAINER_EXTS)[number];

/** A run's file in its folder; the folder is the item. */
const TRAJECTORY = "trajectory.npz";
/** A scene file the listing names by its folder; the folder is the item. */
const SCENE_JSON = "scene.json";

/** Something that opens: one entry of `/api/runs`. */
export interface Leaf {
  /** The run id, exactly as the server gave it. */
  id: string;
  kind: LeafKind;
  /** A container's extension; null for loose files. */
  ext: ContainerExt | null;
  /** Whether it has frames (a trajectory: a loose run, or an `.isim`
   *  holding one), as the listing says. */
  hasFrames: boolean;
  frames: number;
  /** Seconds, or null (a scene alone). */
  duration: number | null;
  bodies: number;
  cables: number;
  /** The server's reason it cannot be read, or null. */
  error: string | null;
}

export interface TreeNode {
  /** Unique in the tree, and stable while the server's roots are the
   *  same (it is the root's path and the path under it, not the root's
   *  number): the key folders are remembered open by. */
  key: string;
  /** What the row shows. */
  label: string;
  /** The root's label and the folders down to this one, '/' between:
   *  what the filter matches and the title shows. */
  path: string;
  /** Whether this is a root (the top level). */
  root: boolean;
  /** A root's path on the server's disk, as `/api/runs` gives it (its
   *  title); null below the roots. */
  rootPath: string | null;
  /** What opens here, or null for a plain folder. */
  leaf: Leaf | null;
  /** Sorted: folders first, then items, each by name (numbers in names
   *  compared as numbers: case2 before case10). */
  children: TreeNode[];
}

/** One visible row of the tree, in order, for the DOM and the keys. */
export interface Row {
  node: TreeNode;
  /** 1 for a root. */
  depth: number;
  /** The parent row's key, or null for a root. */
  parent: string | null;
  /** Whether the row's children are shown. */
  open: boolean;
}

const collator = new Intl.Collator("en", { numeric: true, sensitivity: "base" });

/** A container's extension, in lower case only, as the server reads one
 *  (`involve-container`'s `Format::of_path`): a `.ISIM` is not a
 *  container there, so it is not one here (1.1.0 first lowered the case,
 *  then made the two agree). */
function extOf(name: string): ContainerExt | null {
  const dot = name.lastIndexOf(".");
  if (dot < 0) return null;
  const e = name.slice(dot + 1);
  return (CONTAINER_EXTS as readonly string[]).includes(e) ? (e as ContainerExt) : null;
}

function stem(name: string): string {
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(0, dot) : name;
}

/** A path's components (either separator: a root on Windows is a
 *  drive path), empty ones dropped. */
function parts(p: string): string[] {
  return p.split(/[\\/]+/).filter((s) => s !== "");
}

/** Each root's label: its last folder name, or as many trailing
 *  components as tell it apart from every other root's (two roots both
 *  ending in `runs` read `a/runs` and `b/runs`); the whole path when even
 *  that does not (the same root given twice). */
export function rootLabels(roots: readonly string[]): string[] {
  const comps = roots.map(parts);
  const labels = comps.map((c, i) => c[c.length - 1] ?? roots[i] ?? "");
  for (let i = 0; i < roots.length; i++) {
    const c = comps[i]!;
    let n = 1;
    const clash = (): boolean =>
      comps.some((o, j) => j !== i && o.slice(-n).join("/") === c.slice(-n).join("/"));
    while (n < c.length && clash()) n++;
    labels[i] = clash() ? roots[i]! : c.slice(-n).join("/") || roots[i]!;
  }
  return labels;
}

/** The leaf an entry of `/api/runs` opens. */
export function leafOf(r: RunListing): Leaf {
  const file = parts(r.path).pop() ?? r.path;
  const ext = extOf(file);
  const hasFrames = r.kind === "trajectory";
  return {
    id: r.id,
    kind: ext ? "container" : hasFrames ? "run" : "scene",
    ext,
    hasFrames,
    frames: Number.isFinite(r.frames) ? r.frames : 0,
    duration: typeof r.duration === "number" && Number.isFinite(r.duration) ? r.duration : null,
    bodies: Number.isFinite(r.bodies) ? r.bodies : 0,
    cables: Number.isFinite(r.cables) ? r.cables : 0,
    error: typeof r.error === "string" ? r.error : null,
  };
}

/** The root number an id starts with (`<root number>/<path>`), or -1. */
function rootOf(id: string): number {
  const slash = id.indexOf("/");
  const head = slash < 0 ? "" : id.slice(0, slash);
  return /^\d+$/.test(head) ? Number(head) : -1;
}

function sortTree(nodes: TreeNode[]): void {
  nodes.sort((a, b) => {
    const fa = a.children.length > 0 ? 0 : 1;
    const fb = b.children.length > 0 ? 0 : 1;
    return fa - fb || collator.compare(a.label, b.label) || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0);
  });
  for (const n of nodes) if (n.children.length) sortTree(n.children);
}

/** The tree of `/api/runs`: `roots` its roots (in the server's order,
 *  which is the root numbers' order), `runs` its entries.  A root with
 *  nothing openable under it is left out, as is any folder; an entry whose
 *  id names no root is put under a root of its own (`?`), never dropped. */
export function buildTree(roots: readonly string[], runs: readonly RunListing[]): TreeNode[] {
  const labels = rootLabels(roots);
  const tops = new Map<number, TreeNode>();
  const folders = new Map<string, TreeNode>();
  const rootNode = (n: number): TreeNode => {
    let t = tops.get(n);
    if (!t) {
      const label = n >= 0 && n < roots.length ? labels[n]! : "?";
      const rootPath = n >= 0 && n < roots.length ? roots[n]! : "?";
      t = { key: rootKey(rootPath), label, path: label, root: true, rootPath, leaf: null, children: [] };
      tops.set(n, t);
      folders.set(t.key, t);
    }
    return t;
  };
  for (const r of runs) {
    const n = rootOf(r.id);
    const top = rootNode(n < roots.length ? n : -1);
    // the path under the root: the listing's, else the id's own
    const rel = parts(r.path || r.id.slice(r.id.indexOf("/") + 1));
    const file = rel.pop() ?? "";
    const leaf = leafOf(r);
    const rootPath = n >= 0 && n < roots.length ? parts(roots[n]!) : [];
    // a root that is one container: that one item (its file name is the
    // root's last component, and nothing is above it)
    if (rel.length === 0 && leaf.ext && rootPath[rootPath.length - 1] === file && !top.leaf && !top.children.length) {
      top.leaf = leaf;
      top.label = stem(file);
      top.path = top.label;
      continue;
    }
    // the folders down to it
    let at = top;
    for (const seg of rel) {
      const key = `${at.key}/${seg}`;
      let f = folders.get(key);
      if (!f) {
        f = { key, label: seg, path: `${at.path}/${seg}`, root: false, rootPath: null, leaf: null, children: [] };
        folders.set(key, f);
        at.children.push(f);
      }
      at = f;
    }
    // a loose run's folder, or a folder's scene.json: the folder is the item
    const isFolderItem = !leaf.ext && (file === TRAJECTORY || (file === SCENE_JSON && leaf.kind === "scene"));
    if (isFolderItem && !at.leaf) {
      at.leaf = leaf;
      continue;
    }
    const label = leaf.ext || file.toLowerCase().endsWith(".json") ? stem(file) : file;
    const key = `${at.key}/${file}`;
    at.children.push({ key, label, path: `${at.path}/${label}`, root: false, rootPath: null, leaf, children: [] });
  }
  const out = [...tops.entries()].sort((a, b) => (a[0] < 0 ? 1 : b[0] < 0 ? -1 : a[0] - b[0])).map(([, t]) => t);
  for (const t of out) group(t.children);
  for (const t of out) sortTree(t.children);
  return out;
}

/** A folder that is one run and its scenes made one item (1.2.0;
 *  found walking through the app: each of the examples showed three rows,
 *  `arm.iscene`, `arm.isim` and the unpacked `scene/`, with nothing to say
 *  they are one mechanism).  A folder below a root, not itself an item,
 *  whose children are all items with nothing under them, one of them with
 *  frames (the run) and the rest scenes alone (the scene it was made from,
 *  unpacked or packed), opens that run on a click of its name and holds the
 *  scenes as its parts.  A folder of several runs (a sweep), of scenes
 *  alone, or of a run alone is as it was. */
function group(nodes: TreeNode[]): void {
  for (const n of nodes) {
    group(n.children);
    if (n.root || n.leaf || n.children.length < 2) continue;
    if (n.children.some((c) => !c.leaf || c.children.length > 0 || c.leaf.error !== null)) continue;
    const runs = n.children.filter((c) => c.leaf!.hasFrames);
    if (runs.length !== 1) continue;
    n.leaf = runs[0]!.leaf;
    n.children = n.children.filter((c) => c !== runs[0]);
  }
}

/** The tree narrowed to the items that match `query` and the folders on
 *  the way to them.  Every word of the query (case ignored) must be in an
 *  item's path or its id; a folder's name matching shows everything under
 *  it, since its name is in each of their paths.  An empty query is the
 *  tree as it is. */
/** The query's words (case ignored), and whether an item matches them:
 *  every word in its path or its id.  A folder is never a match itself. */
function matcher(query: string): ((n: TreeNode) => boolean) | null {
  const words = query.toLowerCase().split(/\s+/).filter((w) => w !== "");
  if (!words.length) return null;
  return (n: TreeNode): boolean => {
    if (!n.leaf) return false;
    const hay = `${n.path}\n${n.leaf.id}`.toLowerCase();
    return words.every((w) => hay.includes(w));
  };
}

/** How many items match the query (the filter's "n of m match"): the
 *  items that match, not those kept only as a way to one (a folder that
 *  is itself an item, a sweep that is a run, kept for a match under it).
 *  Counted with countLeaves on the filtered tree, such a folder was a
 *  match too (the first count, fixed within 1.1.0).  An empty query: every item. */
export function countMatches(nodes: readonly TreeNode[], query: string): number {
  const matches = matcher(query);
  if (!matches) return countLeaves(nodes);
  let n = 0;
  const walk = (list: readonly TreeNode[]): void => {
    for (const x of list) {
      if (matches(x)) n++;
      walk(x.children);
    }
  };
  walk(nodes);
  return n;
}

export function filterTree(nodes: readonly TreeNode[], query: string): TreeNode[] {
  const matches = matcher(query);
  if (!matches) return [...nodes];
  const keep = (list: readonly TreeNode[]): TreeNode[] => {
    const out: TreeNode[] = [];
    for (const n of list) {
      const children = keep(n.children);
      if (children.length || matches(n)) out.push({ ...n, children });
    }
    return out;
  };
  return keep(nodes);
}

/** The visible rows: a node's children follow it when `isOpen(key)`.
 *  A node with no children is never "open". */
export function visibleRows(nodes: readonly TreeNode[], isOpen: (key: string) => boolean): Row[] {
  const out: Row[] = [];
  const walk = (list: readonly TreeNode[], depth: number, parent: string | null): void => {
    for (const node of list) {
      const open = node.children.length > 0 && isOpen(node.key);
      out.push({ node, depth, parent, open });
      if (open) walk(node.children, depth + 1, node.key);
    }
  };
  walk(nodes, 1, null);
  return out;
}

/** The node whose item is run `id`, and the keys of the nodes above it
 *  (root first); null when no item is that run. */
export function locate(nodes: readonly TreeNode[], id: string): { node: TreeNode; ancestors: string[] } | null {
  const path: string[] = [];
  const find = (list: readonly TreeNode[]): TreeNode | null => {
    for (const n of list) {
      if (n.leaf?.id === id) return n;
      path.push(n.key);
      const f = find(n.children);
      if (f) return f;
      path.pop();
    }
    return null;
  };
  const node = find(nodes);
  return node ? { node, ancestors: [...path] } : null;
}

/** How many items (things that open) the tree holds. */
export function countLeaves(nodes: readonly TreeNode[]): number {
  let n = 0;
  for (const x of nodes) n += (x.leaf ? 1 : 0) + countLeaves(x.children);
  return n;
}

// ---- keys -------------------------------------------------------------------

/** What a key press in the tree asks for (the WAI-ARIA tree pattern):
 *  move the focus, open or shut a folder, open an item.  `handled` false:
 *  the key is not the tree's, and goes on (Tab, letters). */
export interface KeyAction {
  handled: boolean;
  focus?: string;
  expand?: string;
  collapse?: string;
  open?: string;
}

/** The action for `key` with the focus on row `focus` (a key; null or
 *  gone: the first row).  Up and Down move a row, Home and End to the
 *  ends; Right opens a shut folder, or steps into an open one; Left shuts
 *  an open folder, or steps out to the parent; Enter and Space open the
 *  item (on a plain folder they open or shut it). */
export function treeKey(rows: readonly Row[], focus: string | null, key: string): KeyAction {
  if (!rows.length) return { handled: false };
  let i = rows.findIndex((r) => r.node.key === focus);
  const known = i >= 0;
  if (!known) i = 0;
  const row = rows[i]!;
  const at = (k: number): KeyAction => ({ handled: true, focus: rows[Math.min(Math.max(k, 0), rows.length - 1)]!.node.key });
  switch (key) {
    case "ArrowDown":
      return known ? at(i + 1) : at(0);
    case "ArrowUp":
      return known ? at(i - 1) : at(0);
    case "Home":
      return at(0);
    case "End":
      return at(rows.length - 1);
    case "ArrowRight":
      if (row.node.children.length && !row.open) return { handled: true, expand: row.node.key, focus: row.node.key };
      if (row.open) return at(i + 1);
      return { handled: true, focus: row.node.key };
    case "ArrowLeft":
      if (row.open) return { handled: true, collapse: row.node.key, focus: row.node.key };
      return { handled: true, focus: row.parent ?? row.node.key };
    case "Enter":
    case " ":
      if (row.node.leaf) return { handled: true, open: row.node.leaf.id, focus: row.node.key };
      if (row.node.children.length) {
        return row.open
          ? { handled: true, collapse: row.node.key, focus: row.node.key }
          : { handled: true, expand: row.node.key, focus: row.node.key };
      }
      return { handled: true, focus: row.node.key };
    default:
      return { handled: false };
  }
}

// ---- what a row says ------------------------------------------------------------

/** A duration as the timeline shows one: ms under a second (the
 *  settings' time unit and digits, units.ts). */
export function fmtDuration(s: number): string {
  return unitsDuration(s);
}

const count = (n: number, one: string, many: string): string => `${n} ${n === 1 ? one : many}`;

/** The kind mark: "run", "scene", or the container's extension. */
export function kindMark(l: Leaf): string {
  return l.ext ?? l.kind;
}

/** The short line beside an item: for a run its frames and duration; for
 *  a scene that it has none; for an unreadable one that it is. */
export function leafMeta(l: Leaf): string {
  if (l.error !== null) return "unreadable";
  if (!l.hasFrames) return "no frames";
  return `${l.frames.toLocaleString("en")} ${l.frames === 1 ? "frame" : "frames"}, ${l.duration !== null ? fmtDuration(l.duration) : "?"}`;
}

/** The hover text: the server's reason first for an unreadable item;
 *  else what it is and holds, and its id. */
export function leafTitle(n: TreeNode): string {
  const l = n.leaf;
  if (!l) return n.rootPath ?? n.path;
  if (l.error !== null) return `${n.path}: cannot be read\n${l.error}`;
  const what =
    l.kind === "container"
      ? `a container (.${l.ext}) holding ${l.hasFrames ? "a run" : "a scene"}`
      : l.kind === "run"
        ? "a run"
        : "a scene alone";
  const frames = l.hasFrames ? `${count(l.frames, "frame", "frames")}, ${l.duration !== null ? fmtDuration(l.duration) : "?"}; ` : "";
  return `${n.path}: ${what}\n${frames}${count(l.bodies, "body", "bodies")}, ${count(l.cables, "cable", "cables")}\n${l.id}`;
}

// ---- remembered state --------------------------------------------------------

/** At most this many folders are remembered open (oldest dropped). */
export const MAX_REMEMBERED = 2000;

/** A root's key: its path between two NULs (no file name holds one), so
 *  that a key says whether it is a root's (a folder's key is its root's
 *  with `/name` for each folder down to it). */
export function rootKey(rootPath: string): string {
  return `r\u0000${rootPath}\u0000`;
}

const isRootKey = (key: string): boolean => key.startsWith("r\u0000") && key.endsWith("\u0000");

/** Which folders are open: a root is open unless shut, any other folder
 *  shut unless opened.  Kept per browser (`filetree.ts` stores it) as the
 *  list of keys that differ from that default, the newest last. */
export class OpenFolders {
  private readonly flipped = new Set<string>();

  isOpen(key: string): boolean {
    return isRootKey(key) !== this.flipped.has(key);
  }

  set(key: string, open: boolean): void {
    this.flipped.delete(key);
    if (open !== isRootKey(key)) this.flipped.add(key);
    while (this.flipped.size > MAX_REMEMBERED) {
      const first = this.flipped.values().next().value as string;
      this.flipped.delete(first);
    }
  }

  /** As stored. */
  serialise(): string {
    return JSON.stringify([...this.flipped]);
  }

  /** From what was stored; anything that is not a list of strings is
   *  nothing (a browser's storage is not trusted). */
  static parse(text: string | null): OpenFolders {
    const o = new OpenFolders();
    if (!text) return o;
    try {
      const v: unknown = JSON.parse(text);
      if (Array.isArray(v)) for (const k of v.slice(-MAX_REMEMBERED)) if (typeof k === "string") o.flipped.add(k);
    } catch {
      /* not JSON: nothing remembered */
    }
    return o;
  }
}

/** The scroll that brings an item into its scrolling box by the least
 *  movement (`scrollIntoView`'s "nearest", for one box): unchanged when
 *  the item is wholly in view, else its nearer edge brought to the box's.
 *  Tops are on the page (getBoundingClientRect's).  The file tree scrolls
 *  to the open run with this rather than `scrollIntoView`, because in
 *  Chromium that moves the page's Tab starting point to the item: the
 *  first Tab after a run opened went to the panel after the tree (found
 *  walking through the app: "the first Tab lands in the Bodies panel"). */
export function nearestScroll(scrollTop: number, boxTop: number, boxHeight: number, itemTop: number, itemHeight: number): number {
  const above = itemTop - boxTop;
  const below = itemTop + itemHeight - (boxTop + boxHeight);
  if (above < 0 || itemHeight > boxHeight) return scrollTop + above;
  if (below > 0) return scrollTop + below;
  return scrollTop;
}
