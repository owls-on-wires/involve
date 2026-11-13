// The file panel (rung N.2): the tree of what the server serves, drawn and
// driven.  The tree itself - its shape, the filter, the rows, what a key
// does - is `tree.ts`'s, pure and unit-tested; this file only puts its
// rows on the page and turns clicks and keys into its calls, as
// `viewer.ts` does for the 3-D view.
//
// One DOM row per visible row, flat (WAI-ARIA's tree with `aria-level`
// rather than nested groups: the rows are redrawn whole on every change,
// and a few thousand flat rows redraw in milliseconds).  One row holds the
// keyboard focus (`tabindex` 0, the others -1: a "roving" focus), so Tab
// goes into the tree once and out again, and the arrow keys move inside
// it.  Keys pressed in the tree stop there: the timeline's arrows and
// Space are the window's, and only when the focus is not in the tree.
//
// What is remembered per browser (localStorage, which may be absent or
// refuse: then nothing is): the folders opened or shut.  Whether the tree
// is shown is the workbench shell's (rung M.1: the Files view in the side
// column, chosen on the activity bar; layout.ts and main.ts), not this
// file's: until M.1 the panel folded itself to a strip and remembered it.

import type { RunListing } from "./api";
import {
  OpenFolders,
  buildTree,
  countLeaves,
  countMatches,
  filterTree,
  kindMark,
  leafMeta,
  leafTitle,
  locate,
  nearestScroll,
  treeKey,
  visibleRows,
  type Row,
  type TreeNode,
} from "./tree";

const OPEN_KEY = "involve.tree.open";

function load(key: string): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null; // storage refused (a sandboxed frame): nothing remembered
  }
}

function save(key: string, value: string): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    /* storage refused or full: kept for this page only */
  }
}

export interface FileTreeElements {
  /** The rows' container (role tree). */
  tree: HTMLElement;
  filter: HTMLInputElement;
  refresh: HTMLButtonElement;
  /** A line under the tree: how many items, or why none. */
  note: HTMLElement;
}

/** A row as a test reads it (`window.__involve.tree()`). */
export interface RowInfo {
  key: string;
  label: string;
  depth: number;
  folder: boolean;
  open: boolean;
  selected: boolean;
  focused: boolean;
  id: string | null;
  mark: string | null;
  meta: string | null;
  error: string | null;
  title: string;
}

export class FileTree {
  private nodes: TreeNode[] = [];
  private shown: TreeNode[] = [];
  private rows: Row[] = [];
  private readonly folders: OpenFolders;
  /** While a filter is typed every folder shown is open; one shut by hand
   *  then is shut until the filter changes (not remembered). */
  private filterShut = new Set<string>();
  private focusKey: string | null = null;
  private openId: string | null = null;
  private readonly els: FileTreeElements;
  private readonly onOpen: (id: string) => void;
  private readonly byKey = new Map<string, HTMLElement>();
  private items = 0;
  /** Whether the Files view is the one shown in the side column (main.ts
   *  sets it; the tests read it as the snapshot's `collapsed`). */
  visible = false;

  constructor(els: FileTreeElements, onOpen: (id: string) => void) {
    this.els = els;
    this.onOpen = onOpen;
    this.folders = OpenFolders.parse(load(OPEN_KEY));
    els.tree.setAttribute("role", "tree");
    els.tree.addEventListener("click", (e) => this.click(e));
    els.tree.addEventListener("keydown", (e) => this.key(e));
    // the focus entering the tree lands on the roving row
    els.tree.addEventListener("focusin", (e) => {
      const row = (e.target as HTMLElement).closest<HTMLElement>("[role=treeitem]");
      if (row?.dataset.key && row.dataset.key !== this.focusKey) {
        this.focusKey = row.dataset.key;
        this.updateTabStops();
      }
    });
    els.filter.addEventListener("input", () => {
      this.filterShut.clear();
      this.refilter();
    });
    // Escape in the filter clears it; Down goes into the tree
    els.filter.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && els.filter.value) {
        els.filter.value = "";
        this.filterShut.clear();
        this.refilter();
        e.preventDefault();
      } else if (e.key === "ArrowDown" && this.rows.length) {
        this.focusKey = this.rows[0]!.node.key;
        this.render();
        this.byKey.get(this.focusKey)?.focus();
        e.preventDefault();
      }
    });
  }

  /** How many items the server lists (the shell's start view: a tree of
   *  one is not worth showing; layout.ts, startView). */
  get itemCount(): number {
    return this.items;
  }

  /** A new list from the server (the first, or a refresh): the tree made
   *  again, the folders open as they were, the open run still marked. */
  setList(roots: readonly string[], runs: readonly RunListing[]): void {
    this.nodes = buildTree(roots, runs);
    this.items = countLeaves(this.nodes);
    if (this.openId !== null) this.reveal(this.openId);
    this.refilter();
  }

  /** Every folder shut (the Files view's "Collapse all", as VS Code's
   *  explorer's), remembered; a filter's open folders too.  The roots
   *  stay listed, shut. */
  collapseAll(): void {
    const walk = (ns: readonly TreeNode[]): void => {
      for (const n of ns) {
        if (!n.children.length) continue;
        this.folders.set(n.key, false);
        if (this.filtering) this.filterShut.add(n.key);
        walk(n.children);
      }
    };
    walk(this.nodes);
    save(OPEN_KEY, this.folders.serialise());
    this.render();
  }

  /** The run now open (null: none): its row marked, the folders above it
   *  opened (and remembered open), and scrolled to. */
  setOpenRun(id: string | null): void {
    this.openId = id;
    if (id !== null) this.reveal(id);
    this.render();
    if (id !== null) {
      const hit = locate(this.shown, id);
      // by hand, not scrollIntoView: that would move the page's Tab
      // starting point to the row (tree.ts nearestScroll)
      const el = hit ? this.byKey.get(hit.node.key) : undefined;
      if (el) {
        const box = this.els.tree.getBoundingClientRect();
        const r = el.getBoundingClientRect();
        this.els.tree.scrollTop = nearestScroll(this.els.tree.scrollTop, box.top, box.height, r.top, r.height);
      }
    }
  }

  /** The rows as a test reads them. */
  snapshot(): { collapsed: boolean; filter: string; note: string; items: number; rows: RowInfo[] } {
    return {
      collapsed: !this.visible,
      filter: this.els.filter.value,
      note: this.els.note.textContent ?? "",
      items: this.items,
      rows: this.rows.map((r) => {
        const l = r.node.leaf;
        return {
          key: r.node.key,
          label: r.node.label,
          depth: r.depth,
          folder: r.node.children.length > 0,
          open: r.open,
          selected: l !== null && l.id === this.openId,
          focused: r.node.key === this.focusKey,
          id: l?.id ?? null,
          mark: l ? kindMark(l) : null,
          meta: l ? leafMeta(l) : null,
          error: l?.error ?? null,
          title: leafTitle(r.node),
        };
      }),
    };
  }

  // ---- inside --------------------------------------------------------------

  private reveal(id: string): void {
    const hit = locate(this.nodes, id);
    if (!hit) return;
    let changed = false;
    for (const k of hit.ancestors) {
      if (!this.folders.isOpen(k)) {
        this.folders.set(k, true);
        changed = true;
      }
      this.filterShut.delete(k);
    }
    if (changed) save(OPEN_KEY, this.folders.serialise());
    this.focusKey = hit.node.key; // the roving focus moves to the open item
  }

  private get filtering(): boolean {
    return this.els.filter.value.trim() !== "";
  }

  private isOpen(key: string): boolean {
    return this.filtering ? !this.filterShut.has(key) : this.folders.isOpen(key);
  }

  /** The folder just opened, whose rows come in with a short transition
   *  (rung N.7; style.css, .entering; none under reduced motion). */
  private entering: string | null = null;

  private setOpen(key: string, open: boolean): void {
    this.entering = open ? key : null;
    if (this.filtering) {
      if (open) this.filterShut.delete(key);
      else this.filterShut.add(key);
    } else {
      this.folders.set(key, open);
      save(OPEN_KEY, this.folders.serialise());
    }
  }

  /** Drawn again as it is (the settings' units changed a duration). */
  redraw(): void {
    this.render();
  }

  private refilter(): void {
    this.shown = filterTree(this.nodes, this.els.filter.value);
    this.render();
  }

  private render(): void {
    const hadFocus = this.els.tree.contains(document.activeElement);
    this.rows = visibleRows(this.shown, (k) => this.isOpen(k));
    if (!this.rows.some((r) => r.node.key === this.focusKey)) {
      const sel = this.rows.find((r) => r.node.leaf?.id === this.openId);
      this.focusKey = (sel ?? this.rows[0])?.node.key ?? null;
    }
    const t = this.els.tree;
    this.byKey.clear();
    const frag = document.createDocumentFragment();
    let inside = -1; // the depth of the folder just opened, while in its rows
    for (const r of this.rows) {
      const el = this.rowElement(r);
      if (inside >= 0 && r.depth <= inside) inside = -1;
      if (inside >= 0) el.classList.add("entering");
      if (r.node.key === this.entering) inside = r.depth;
      frag.appendChild(el);
    }
    this.entering = null;
    t.replaceChildren(frag);
    this.updateTabStops();
    const shownItems = countMatches(this.shown, this.els.filter.value);
    this.els.note.textContent = !this.items
      ? "nothing to open under the server's roots"
      : this.filtering
        ? shownItems
          ? `${shownItems} of ${this.items} match`
          : "nothing matches the filter"
        : `${this.items} ${this.items === 1 ? "item" : "items"}`;
    if (hadFocus && this.focusKey !== null) this.byKey.get(this.focusKey)?.focus();
  }

  private rowElement(r: Row): HTMLElement {
    const n = r.node;
    const l = n.leaf;
    const el = document.createElement("div");
    el.className = "tree-row";
    el.setAttribute("role", "treeitem");
    el.setAttribute("aria-level", String(r.depth));
    el.dataset.key = n.key;
    if (l) el.dataset.id = l.id; // the run it opens (tests find a row by it)
    el.title = leafTitle(n);
    const folder = n.children.length > 0;
    if (folder) el.setAttribute("aria-expanded", String(r.open));
    const selected = l !== null && l.id === this.openId;
    el.setAttribute("aria-selected", String(selected));
    el.classList.toggle("open-run", selected);
    el.classList.toggle("folder", folder);
    el.classList.toggle("root", n.root);
    if (l?.error) {
      el.classList.add("unreadable");
      el.setAttribute("aria-disabled", "false"); // it still opens: onto its error page
    }
    // the indent: a guide per level above this one (VS Code's indent
    // guides, a line down each), then the chevron's room
    const pad = document.createElement("span");
    pad.className = "tree-pad";
    el.append(pad);
    for (let d = 1; d < r.depth; d++) {
      const g = document.createElement("span");
      g.className = "tree-guide";
      el.append(g);
    }
    // the chevron an icon, turned down when open (style.css; rung M.1: it
    // was a text glyph turned, text written down the screen)
    const chev = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    chev.setAttribute("class", "tree-chev");
    chev.setAttribute("aria-hidden", "true");
    if (folder) {
      const use = document.createElementNS("http://www.w3.org/2000/svg", "use");
      use.setAttribute("href", "#i-chev-right");
      chev.append(use);
    }
    const name = document.createElement("span");
    name.className = "tree-name";
    name.textContent = n.label; // text, never markup: a file name may hold anything
    el.append(chev, name);
    if (l) {
      const mark = document.createElement("span");
      mark.className = `tree-mark ${l.ext ? "container" : l.kind}`;
      mark.textContent = kindMark(l);
      const meta = document.createElement("span");
      meta.className = "tree-meta";
      meta.textContent = leafMeta(l);
      el.append(mark, meta);
    }
    this.byKey.set(n.key, el);
    return el;
  }

  private updateTabStops(): void {
    for (const [k, el] of this.byKey) el.tabIndex = k === this.focusKey ? 0 : -1;
  }

  private rowOf(key: string): Row | undefined {
    return this.rows.find((r) => r.node.key === key);
  }

  private click(e: MouseEvent): void {
    const el = (e.target as HTMLElement).closest<HTMLElement>("[role=treeitem]");
    const key = el?.dataset.key;
    if (!key) return;
    const row = this.rowOf(key);
    if (!row) return;
    this.focusKey = key;
    const onChevron = (e.target as Element).closest(".tree-chev") !== null;
    if (row.node.children.length && (onChevron || !row.node.leaf)) {
      this.setOpen(key, !row.open);
      this.render();
      this.byKey.get(key)?.focus();
      return;
    }
    this.updateTabStops();
    el.focus();
    if (row.node.leaf) this.onOpen(row.node.leaf.id);
  }

  private key(e: KeyboardEvent): void {
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    const a = treeKey(this.rows, this.focusKey, e.key);
    if (!a.handled) return;
    e.preventDefault();
    e.stopPropagation(); // the tree's keys are not the timeline's
    if (a.expand) this.setOpen(a.expand, true);
    if (a.collapse) this.setOpen(a.collapse, false);
    if (a.focus) this.focusKey = a.focus;
    this.render();
    if (this.focusKey !== null) {
      const el = this.byKey.get(this.focusKey);
      el?.focus();
      el?.scrollIntoView({ block: "nearest" });
    }
    if (a.open) this.onOpen(a.open);
  }
}
