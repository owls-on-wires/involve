// The file tree (rung N.2, 1.1.0) end to end: the binary's server over a
// root the suite builds, and the app in headless Chromium.
//
// The root (a temporary folder; no reference set needed: everything in it
// is made here from the shipped scenes, packed from their sources by
// support.ts `shippedScene`, with the binary under test):
//
//   deep/er/still/hang/      a loose run (an `.isim` unpacked: trajectory.npz
//                            and the rest), its folder three deep
//   deep/er/drum.isim        a container holding a run
//   deep/stop.iscene         a container holding a scene
//   scenes/capstan/          a scene alone (scene.json, unpacked)
//   broken/                  an unreadable run: trajectory.npz not a zip
//   odd & #1 %20 'q'/        a loose run whose id needs escaping in a URL
//
// Each item opens from a click (the unreadable one onto its error page,
// with the server's reason on its row's hover text); the open item is
// highlighted with its folders opened, also when the page is opened from
// a `?run=` address; a folder opened by hand stays open over a reload; a
// run written into the root while the page is open appears after a
// refresh, the open run kept as it was; the filter narrows to matches and
// their folders.  Keyboard: Tab reaches the tree, every row is reached
// and every folder opened with the arrows alone, Enter opens an item; the
// tree's keys do not reach the timeline, and Space plays once the focus
// is out of the tree.  A server whose root is one container (the VS Code
// editor, `involve view FILE`) starts with the panel collapsed to its
// strip.  Screenshots in out/e2e/tree/.
import { test, expect, type Browser, type BrowserContext, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView, shippedScene } from "./support";

const SHOTS = path.join(OUT, "tree");

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
let root: string;

const ID = {
  loose: "0/deep/er/still/hang/trajectory.npz",
  container: "0/deep/er/drum.isim",
  scene: "0/deep/stop.iscene",
  alone: "0/scenes/capstan/scene.json",
  broken: "0/broken/trajectory.npz",
  odd: "0/odd & #1 %20 'q'/trajectory.npz",
} as const;

function run(iscene: string, isimDst: string): void {
  const dir = fs.mkdtempSync(path.join(tmp, "work-"));
  const src = path.join(dir, path.basename(iscene));
  fs.copyFileSync(iscene, src);
  execFileSync(BINARY, ["run", src], { stdio: "ignore" });
  fs.mkdirSync(path.dirname(isimDst), { recursive: true });
  fs.copyFileSync(src.replace(/\.iscene$/, ".isim"), isimDst);
  fs.rmSync(dir, { recursive: true, force: true });
}

function unpack(container: string, dst: string): void {
  fs.mkdirSync(path.dirname(dst), { recursive: true });
  execFileSync(BINARY, ["unpack", container, "-o", dst], { stdio: "ignore" });
}

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-tree-"));
  root = path.join(tmp, "root");
  const ex = (n: string): string => shippedScene(n);
  run(ex("hang"), path.join(tmp, "hang.isim"));
  unpack(path.join(tmp, "hang.isim"), path.join(root, "deep", "er", "still", "hang"));
  unpack(path.join(tmp, "hang.isim"), path.join(root, "odd & #1 %20 'q'"));
  run(ex("drum"), path.join(root, "deep", "er", "drum.isim"));
  fs.copyFileSync(ex("stop"), path.join(root, "deep", "stop.iscene"));
  unpack(ex("capstan"), path.join(root, "scenes", "capstan"));
  unpack(path.join(tmp, "hang.isim"), path.join(root, "broken"));
  fs.writeFileSync(path.join(root, "broken", "trajectory.npz"), "this is not a zip: an e2e fixture\n");
  // the unpacked runs' scene.json sits beside their trajectory.npz: the
  // folder is the run, not a scene as well (index.rs)
  server = await startServer([root]);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface RowInfo {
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
interface TreeInfo {
  collapsed: boolean;
  filter: string;
  note: string;
  items: number;
  rows: RowInfo[];
}

/** A page in its own browser context (its own localStorage), the console
 *  watched. */
class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser, ctx?: BrowserContext, width = 1400): Promise<Page> {
    const p = new Page();
    p.ctx = ctx ?? (await browser.newContext({ viewport: { width, height: 900 } }));
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async goto(query = ""): Promise<void> {
    await this.page.goto(`${server.url}${query}`);
    await this.settled();
  }
  /** The open run drawn, or its error page up. */
  async settled(): Promise<void> {
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error !== null || (s.run !== null && s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  tree(): Promise<TreeInfo> {
    return this.page.evaluate("window.__involve.tree()") as Promise<TreeInfo>;
  }
  /** The centre of the row that opens `id`, or of the row labelled
   *  `label` (a folder), on screen. */
  async rowCentre(by: { id?: string; label?: string }, part: "name" | "chev" = "name"): Promise<{ x: number; y: number }> {
    const c = await this.page.evaluate(
      ([id, label, part]) => {
        const rows = [...document.querySelectorAll<HTMLElement>("#tree [role=treeitem]")];
        const row = rows.find((r) => (id !== null ? r.dataset.id === id : r.querySelector(".tree-name")?.textContent === label));
        const el = row?.querySelector<HTMLElement>(part === "chev" ? ".tree-chev" : ".tree-name");
        if (!el) return null;
        el.scrollIntoView({ block: "nearest" });
        const r = el.getBoundingClientRect();
        return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
      },
      [by.id ?? null, by.label ?? null, part] as const,
    );
    if (!c) throw new Error(`no row ${JSON.stringify(by)}`);
    return c;
  }
  async click(by: { id?: string; label?: string }, part: "name" | "chev" = "name"): Promise<void> {
    const c = await this.rowCentre(by, part);
    await this.page.mouse.click(c.x, c.y);
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

const shot = (p: Page, name: string): Promise<Buffer> => shoot(p.page, path.join(SHOTS, `${name}.png`));

test("the tree shows the root as it is on disk, and each item opens or shows its error", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.goto(); // the first run with frames opens by itself
    const t = await p.tree();
    expect(t.collapsed).toBe(false);
    expect(t.items).toBe(6);
    // the open item's folders opened; every item at its place, by its
    // folder's name for a loose run (never "trajectory.npz")
    for (const r of t.rows) expect(r.label).not.toMatch(/trajectory|\.npz$|\.json$/);
    // open the folders by their arrows (a click on the chevron)
    for (const label of ["deep", "er", "still", "scenes"]) {
      const t1 = await p.tree();
      const row = t1.rows.find((r) => r.label === label)!;
      expect(row, label).toBeTruthy();
      if (!row.open) await p.click({ label }, "chev");
    }
    const all = await p.tree();
    const lines = all.rows.map((r) => `${"  ".repeat(r.depth - 1)}${r.label}${r.folder ? "/" : ""}${r.mark ? ` [${r.mark}] ${r.meta}` : ""}`);
    console.log(lines.join("\n"));
    const byId = (id: string): RowInfo => all.rows.find((r) => r.id === id)!;
    expect(byId(ID.loose)).toMatchObject({ label: "hang", depth: 5, mark: "run" });
    expect(byId(ID.loose).meta).toMatch(/^\d[\d,]* frames, [\d.]+ m?s$/);
    expect(byId(ID.container)).toMatchObject({ label: "drum", depth: 4, mark: "isim" });
    expect(byId(ID.container).meta).toMatch(/ frames, /);
    expect(byId(ID.scene)).toMatchObject({ label: "stop", depth: 3, mark: "iscene", meta: "no frames" });
    expect(byId(ID.alone)).toMatchObject({ label: "capstan", depth: 3, mark: "scene", meta: "no frames" });
    expect(byId(ID.broken)).toMatchObject({ label: "broken", depth: 2, meta: "unreadable" });
    expect(byId(ID.odd)).toMatchObject({ label: "odd & #1 %20 'q'", depth: 2, mark: "run" });
    // the unreadable one: greyed, the server's reason on hover
    const listing = (await (await fetch(`${server.url}api/runs`)).json()) as { runs: { id: string; error?: string }[] };
    const reason = listing.runs.find((r) => r.id === ID.broken)!.error!;
    expect(reason).toBeTruthy();
    expect(byId(ID.broken).title).toContain(reason);
    // greyed: from rung N.7 by a muted colour (and struck through) rather
    // than a fade, so its words keep AA contrast; either way it reads
    // fainter than a readable row: its colour nearer the panel's
    const look = await p.page.evaluate(([id, ok]) => {
      const rows = [...document.querySelectorAll<HTMLElement>("#tree [role=treeitem]")];
      const row = rows.find((r) => r.dataset.id === id)!;
      const good = rows.find((r) => r.dataset.id === ok)!;
      const rgb = (c: string) => c.match(/[\d.]+/g)!.slice(0, 3).map(Number);
      const lum = (c: string) => rgb(c).reduce((a, v) => a + v, 0) / 3;
      const bg = lum(getComputedStyle(document.querySelector("#files")!).backgroundColor);
      const fade = Number(getComputedStyle(row).opacity);
      return {
        fainter: fade < 1 || Math.abs(lum(getComputedStyle(row).color) - bg) < Math.abs(lum(getComputedStyle(good).color) - bg),
        title: row.title,
      };
    }, [ID.broken, ID.odd] as const);
    expect(look.fainter).toBe(true);
    expect(look.title).toContain(reason);
    await shot(p, "tree_all_open");

    // each opens; the open one highlighted, alone
    for (const id of [ID.loose, ID.container, ID.scene, ID.alone, ID.odd]) {
      await p.click({ id });
      await p.page.waitForFunction((want) => (window as any).__involve.state().run === want, id);
      await p.settled();
      const s = await p.state();
      expect(s.error, id).toBeNull();
      const sel = (await p.tree()).rows.filter((r) => r.selected);
      expect(sel.map((r) => r.id)).toEqual([id]);
      expect(new URL(p.page.url()).searchParams.get("run")).toBe(id);
      await shot(p, `open_${id.replace(/[^A-Za-z0-9]+/g, "_")}`);
    }
    // the unreadable one opens onto its error page
    await p.click({ id: ID.broken });
    await p.page.waitForFunction("(() => window.__involve.state().error !== null)()");
    await expect(p.page.locator("#runError")).toBeVisible();
    await expect(p.page.locator("#runErrorRun")).toHaveText(ID.broken);
    expect(await p.page.locator("#runErrorDetail").textContent()).toMatch(/^422 /);
    expect((await p.tree()).rows.find((r) => r.selected)?.id).toBe(ID.broken);
    await shot(p, "open_unreadable");
    // the console: Chromium's own line for the refused fetch, nothing else
    expect(p.errors).toEqual(["Failed to load resource: the server responded with a status of 422 (Unprocessable Entity)"]);
  } finally {
    await p.close();
  }
});

test("opened from an address, the item is shown with its folders open; reload keeps the folders", async ({ browser }) => {
  const ctx = await browser.newContext({ viewport: { width: 1400, height: 900 } });
  const p = await Page.make(browser, ctx);
  try {
    await p.goto(`?run=${encodeURIComponent(ID.loose)}`);
    let t = await p.tree();
    const sel = t.rows.find((r) => r.selected)!;
    expect(sel.id).toBe(ID.loose);
    for (const label of ["root", "deep", "er", "still"]) expect(t.rows.find((r) => r.label === label)!.open, label).toBe(true);
    // the scenes folder is not on the way: shut, until opened by hand
    expect(t.rows.find((r) => r.label === "scenes")!.open).toBe(false);
    await p.click({ label: "scenes" });
    expect((await p.tree()).rows.find((r) => r.label === "scenes")!.open).toBe(true);
    // and "er" shut by hand (the open run's folder: it stays shut)
    await p.click({ label: "er" });
    // reload: the same run, the same folders
    await p.page.reload();
    await p.settled();
    t = await p.tree();
    expect((await p.state()).run).toBe(ID.loose);
    expect(t.rows.find((r) => r.label === "scenes")!.open).toBe(true);
    expect(t.rows.find((r) => r.label === "deep")!.open).toBe(true);
    // the open run's own folders are opened again by the address
    expect(t.rows.find((r) => r.label === "er")!.open).toBe(true);
    // the odd id through the address, both ways
    await p.goto(`?run=${encodeURIComponent(ID.odd)}`);
    expect((await p.state()).run).toBe(ID.odd);
    expect((await p.tree()).rows.find((r) => r.selected)?.id).toBe(ID.odd);
    await p.page.reload();
    await p.settled();
    expect((await p.state()).run).toBe(ID.odd);
    await shot(p, "reloaded_odd");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a run written into the root appears after refresh, the open run kept", async ({ browser }) => {
  const p = await Page.make(browser);
  const late = path.join(root, "deep", "er", "still", "late.isim");
  try {
    await p.goto(`?run=${encodeURIComponent(ID.container)}&frame=5`);
    await p.page.evaluate("window.__involve.seek(7)");
    await p.page.waitForFunction("(() => window.__involve.state().frame === 7)()");
    // the folder it will be written into, opened (and kept open by the refresh)
    await p.click({ label: "still" });
    expect((await p.tree()).rows.find((r) => r.label === "still")!.open).toBe(true);
    expect((await p.tree()).rows.some((r) => r.id === "0/deep/er/still/late.isim")).toBe(false);
    run(shippedScene("hang"), late);
    const loads: string[] = [];
    p.page.on("request", (r) => {
      if (/api\/(run|frames|mesh)\?/.test(r.url())) loads.push(r.url());
    });
    await showView(p.page, "files");
    await p.page.locator("#filesRefresh").click();
    await p.page.waitForFunction("(() => window.__involve.tree().items === 7)()");
    const t = await p.tree();
    const row = t.rows.find((r) => r.id === "0/deep/er/still/late.isim");
    expect(row, "the new run is listed").toBeTruthy();
    expect(row!.mark).toBe("isim");
    // the open run as it was: not loaded again, the same frame, still marked
    const s = await p.state();
    expect(s.run).toBe(ID.container);
    expect(s.frame).toBe(7);
    expect(loads).toEqual([]);
    expect(t.rows.find((r) => r.selected)?.id).toBe(ID.container);
    await shot(p, "after_refresh");
    // the filter narrows to it and its folders
    await p.page.locator("#treeFilter").fill("late");
    const f = await p.tree();
    expect(f.rows.map((r) => r.label)).toEqual(["root", "deep", "er", "still", "late"]);
    expect(f.note).toBe("1 of 7 match");
    await shot(p, "filter_late");
    await p.page.locator("#treeFilter").fill("nothing like it");
    expect((await p.tree()).rows).toEqual([]);
    expect((await p.tree()).note).toBe("nothing matches the filter");
    await p.page.locator("#treeFilter").press("Escape");
    expect((await p.tree()).items).toBe(7);
    expect((await p.tree()).filter).toBe("");
    expect(p.errors).toEqual([]);
  } finally {
    fs.rmSync(late, { force: true });
    await p.close();
  }
});

test("the tree works from the keyboard, and keeps its keys from the timeline", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.goto(`?run=${encodeURIComponent(ID.container)}&frame=3`);
    await p.page.evaluate("document.activeElement && document.activeElement.blur()");
    // Tab reaches the tree (wherever the browser starts its Tab order:
    // round the page's controls if need be)
    let inTree = false;
    for (let k = 0; k < 80 && !inTree; k++) {
      await p.page.keyboard.press("Tab");
      inTree = await p.page.evaluate("document.activeElement?.getAttribute('role') === 'treeitem'");
    }
    expect(inTree, "Tab reaches the tree").toBe(true);
    // the focus lands on the open item
    expect((await p.tree()).rows.find((r) => r.focused)?.id).toBe(ID.container);
    // every row reached and every folder opened with the arrows alone
    await p.page.keyboard.press("Home");
    const seen = new Set<string>();
    for (let k = 0; k < 200; k++) {
      const t = await p.tree();
      const f = t.rows.find((r) => r.focused)!;
      seen.add(f.key);
      if (f.folder && !f.open) {
        await p.page.keyboard.press("ArrowRight");
        continue;
      }
      await p.page.keyboard.press("ArrowDown");
      const after = (await p.tree()).rows.find((r) => r.focused)!;
      if (after.key === f.key) break; // the last row
    }
    const t = await p.tree();
    expect(t.rows.every((r) => !r.folder || r.open), "every folder opened").toBe(true);
    expect(seen.size).toBe(t.rows.length);
    expect(t.rows.filter((r) => r.id !== null && seen.has(r.key)).length).toBe(t.items);
    // the timeline's keys did not move: still frame 3, not playing
    let s = await p.state();
    expect(s.frame).toBe(3);
    expect(s.playing).toBe(false);
    await shot(p, "keyboard_all_open");
    // Up to the loose run and Enter opens it
    for (let k = 0; k < 30; k++) {
      if ((await p.tree()).rows.find((r) => r.focused)?.id === ID.loose) break;
      await p.page.keyboard.press("ArrowUp");
    }
    await p.page.keyboard.press("Enter");
    await p.page.waitForFunction((want) => (window as any).__involve.state().run === want, ID.loose);
    await p.settled();
    // Left steps out to the folder, Left again shuts it, Right opens it
    await p.page.keyboard.press("ArrowLeft");
    expect((await p.tree()).rows.find((r) => r.focused)?.label).toBe("still");
    await p.page.keyboard.press("ArrowLeft");
    expect((await p.tree()).rows.find((r) => r.label === "still")?.open).toBe(false);
    await p.page.keyboard.press("ArrowRight");
    expect((await p.tree()).rows.find((r) => r.label === "still")?.open).toBe(true);
    // Space in the tree is the tree's: on a folder it shuts it, nothing plays
    await p.page.keyboard.press(" ");
    s = await p.state();
    expect(s.playing).toBe(false);
    expect((await p.tree()).rows.find((r) => r.label === "still")?.open).toBe(false);
    // in the filter, Space is a character
    await p.page.locator("#treeFilter").focus();
    await p.page.keyboard.type("de ep");
    expect((await p.state()).playing).toBe(false);
    await p.page.locator("#treeFilter").fill("");
    // focus out of the tree and the fields: Space plays, the arrows step
    await p.page.evaluate("document.activeElement && document.activeElement.blur()");
    await p.page.keyboard.press("ArrowRight");
    await p.page.waitForFunction("(() => window.__involve.state().frame === 1)()");
    await p.page.keyboard.press(" ");
    await p.page.waitForFunction("(() => window.__involve.state().playing)()");
    await p.page.keyboard.press(" ");
    expect((await p.state()).playing).toBe(false);
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("one item: the panel starts collapsed to its strip, and opens", async ({ browser }) => {
  // a server whose root is one container, as the VS Code editor and
  // `involve view FILE` start it
  const one = await startServer([path.join(root, "deep", "er", "drum.isim")]);
  const ctx = await browser.newContext({ viewport: { width: 900, height: 700 } });
  const page = await ctx.newPage();
  const errors: string[] = [];
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  try {
    await page.goto(`${one.url}?run=${encodeURIComponent("0/drum.isim")}`);
    await page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && s.ready && s.complete; })()", undefined, { timeout: 120_000 });
    let t = (await page.evaluate("window.__involve.tree()")) as TreeInfo;
    expect(t.collapsed).toBe(true);
    expect(t.items).toBe(1);
    // the root that is one container is that one item, selected
    expect(t.rows.map((r) => [r.label, r.mark, r.selected])).toEqual([["drum", "isim", true]]);
    const w = await page.locator("#files").evaluate((e) => e.getBoundingClientRect().width);
    expect(w).toBeLessThan(50);
    // the bodies list starts after the strip
    const left = await page.locator("#components").evaluate((e) => e.getBoundingClientRect().left);
    expect(left).toBeLessThan(70);
    await shoot(page, path.join(SHOTS, "single_collapsed.png"));
    await page.locator("#filesToggle").click();
    t = (await page.evaluate("window.__involve.tree()")) as TreeInfo;
    expect(t.collapsed).toBe(false);
    await shoot(page, path.join(SHOTS, "single_opened.png"));
    expect(errors).toEqual([]);
  } finally {
    await ctx.close();
    await one.stop();
  }
});

test("a narrow window starts with the panel as a strip", async ({ browser }) => {
  // under 900 px the open panel and the bodies beside it would leave the
  // 3-D view a sliver (filetree.ts, NARROW_PX)
  const p = await Page.make(browser, undefined, 700);
  try {
    await p.goto(`?run=${encodeURIComponent(ID.container)}`);
    expect((await p.tree()).collapsed).toBe(true);
    await shot(p, "narrow_700_collapsed");
    await p.page.locator("#filesToggle").click();
    expect((await p.tree()).collapsed).toBe(false);
    await shot(p, "narrow_700_opened");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});
