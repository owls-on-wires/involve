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
// refuse: then nothing is): the folders opened or shut, and whether the
// panel was collapsed to its strip.  A page opened on one item (the VS
// Code editor, `involve view FILE`) starts collapsed whatever was
// remembered: a tree of one is in the way.  So does a page in a window
// narrower than NARROW_PX, where every panel starts as a strip and opens
// one at a time (layout.ts; main.ts, told through `onToggle`, folds the
// others when this one opens).

import type { RunListing } from "./api";
import { NARROW_LAYOUT_PX } from "./layout";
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
/** Under this window width (px) the panel starts as a strip: open, it and
 *  the bodies list beside it take 600 px, and the 3-D view would be left
 *  a sliver between them and the controls on the right (a narrow editor
 *  pane, a phone).  The strip's button opens it.  The narrow layout's
 *  width (layout.ts): 900 until N.6, when the other panels learned to fold
 *  too and the two were made one. */
export const NARROW_PX = NARROW_LAYOUT_PX;
const COLLAPSED_KEY = "involve.tree.collapsed";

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
  /** The panel (its `collapsed` class makes it a strip). */
  panel: HTMLElement;
  /** The rows' container (role tree). */
  tree: HTMLElement;
  filter: HTMLInputElement;
  refresh: HTMLButtonElement;
  toggle: HTMLButtonElement;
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
  private collapsedRemembered: boolean;
  private items = 0;
  /** Told when the strip's button opens or folds the panel (main.ts: in
   *  a narrow window, opening one panel folds the others). */
  onToggle: (collapsed: boolean) => void = () => {};

  constructor(els: FileTreeElements, onOpen: (id: string) => void) {
    this.els = els;
    this.onOpen = onOpen;
    this.folders = OpenFolders.parse(load(OPEN_KEY));
    this.collapsedRemembered = load(COLLAPSED_KEY) === "1";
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
    els.toggle.addEventListener("click", () => {
      // a narrow window's strips are not remembered: a wide one's choice is
      this.setCollapsed(!this.collapsed, window.innerWidth >= NARROW_PX);
      this.onToggle(this.collapsed);
    });
  }

  /** Whether the panel would start open in a wide window (more than one
   *  item, and not folded by a wide window's choice): what a page opened
   *  narrow gives it on going wide (layout.ts, relayout). */
  get openWhenWide(): boolean {
    return this.items > 1 && !this.collapsedRemembered;
  }

  get collapsed(): boolean {
    return this.els.panel.classList.contains("collapsed");
  }

  /** Collapses the panel to its strip, or opens it; `remember` keeps the
   *  choice for the next page in this browser. */
  setCollapsed(c: boolean, remember = false): void {
    this.els.panel.classList.toggle("collapsed", c);
    document.body.classList.toggle("files-collapsed", c);
    this.els.toggle.setAttribute("aria-expanded", String(!c));
    this.els.toggle.title = c ? "show the files" : "hide the files (to a strip)";
    // the chevron's way is the CSS's, by aria-expanded (rung N.7: an icon)
    if (remember) {
      this.collapsedRemembered = c;
      save(COLLAPSED_KEY, c ? "1" : "0");
    }
  }

  /** A new list from the server (the first, or a refresh): the tree made
   *  again, the folders open as they were, the open run still marked.
   *  `first` sets the panel's start: collapsed for a single item or a
   *  narrow window, else as this browser left it. */
  setList(roots: readonly string[], runs: readonly RunListing[], first = false): void {
    this.nodes = buildTree(roots, runs);
    this.items = countLeaves(this.nodes);
    if (first) this.setCollapsed(this.items <= 1 || this.collapsedRemembered || window.innerWidth < NARROW_PX);
    if (this.openId !== null) this.reveal(this.openId);
    this.refilter();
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
      collapsed: this.collapsed,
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
    el.style.paddingLeft = `${4 + (r.depth - 1) * 12}px`;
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
    const chev = document.createElement("span");
    chev.className = "tree-chev";
    chev.textContent = folder ? "▸" : ""; // turned down when open (style.css)
    chev.setAttribute("aria-hidden", "true");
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
    const onChevron = (e.target as HTMLElement).classList.contains("tree-chev");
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
