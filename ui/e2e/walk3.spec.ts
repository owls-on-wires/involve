// The closing walk-through, round 3 (GOAL.md, rung N.7): a stranger with
// the binary, involve-examples and the READMEs walked every example and
// every part of the viewer a third time and reported five things to fix.
// The four that are the viewer's behaviour are held here, on the fixtures
// (copied in with their provenance in fixtures/README.md), laid out as
// involve-examples lays them and run by the suite itself:
//
// 1. The plot's min and max labels kept their numbers when the unit
//    changed: counterweight, "Car: travel", then Settings > Lengths = in
//    read "max 60.000 in / min -80.000 in" beside a value at the playhead
//    of 2.3622 in, and the plot's menu still said "mm"; the same for lbf.
// 2. The mesh detail menu offered levels with the same face count
//    ("5,764 faces (full) / 5,764 faces / 5,764 faces"), so a coarser one
//    did nothing; the settings named the levels "At most 40 % of it a
//    body".
// 3. The Tab order: the first Tab after a run opened went to the Bodies
//    panel, the settings and the files came after the transport and the
//    3-D view, and an invisible stop came between the track and the view.
// 4. `?run=nope%2Fx.isim` gave a 400 whose hint said the request was
//    larger than the server's limits.
// (5, the examples' READMEs naming cords by "warmer" and "the dark end of
// the scale", is involve-examples' own.)  Of the may-stand items, one done
// here is held in test 4: under an unreadable run's error page the View
// panel no longer keeps the run before's mesh detail and grid, and the
// plot's menu says "plot: nothing" rather than shrinking to an empty box.
//
// Screenshots go to out/e2e/walk3/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";

const SHOTS = path.join(OUT, "walk3");
const FIX = path.join(REPO, "ui", "e2e", "fixtures");
const RUNS = ["counterweight", "tackle", "relay"];

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-walk3-"));
  for (const n of RUNS) {
    const dir = path.join(tmp, "out", n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(path.join(FIX, `${n}.iscene`), path.join(dir, `${n}.iscene`));
    try {
      execFileSync(BINARY, ["run", path.join(dir, `${n}.iscene`)], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.existsSync(path.join(dir, `${n}.isim`)), `${n}.isim written`).toBe(true);
  }
  // a file that is not a run, for the error page after a good run
  fs.writeFileSync(path.join(tmp, "out", "broken.isim"), "not a zip");
  server = await startServer([tmp]);
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

class Page {
  ctx!: BrowserContext;
  page!: PwPage;
  errors: string[] = [];
  static async make(browser: Browser, opts: BrowserContextOptions = {}): Promise<Page> {
    const p = new Page();
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 900 }, ...opts });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(name: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(`0/out/${name}/${name}.isim`)}&frame=${frame}`);
    await this.settled();
    const s = await this.state();
    expect(s.error).toBeNull();
    return s;
  }
  async settled(): Promise<void> {
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(350);
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  text(sel: string): Promise<string> {
    return this.ev<string>(`document.querySelector(${JSON.stringify(sel)}).textContent`);
  }
  focused(): Promise<string> {
    return this.ev<string>("(() => { const e = document.activeElement; return e ? (e.id || e.getAttribute('aria-label') || (e.getAttribute('role') === 'treeitem' ? 'treeitem' : e.tagName)) : ''; })()");
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** The number in a label such as "max 60.000 mm" or "at the playhead: ..., frame 0: 2.3622 in". */
const num = (s: string): number => Number(/(-?[\d.]+(?:e-?\d+)?) [a-zA-Z]+(?:\/s)?\s*$/.exec(s.trim())?.[1] ?? NaN);

test("1: the plot's labels and menu follow a change of units", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("counterweight", 540);
    const pick = async (prefix: string): Promise<string> => {
      const v = await p.ev<string>(`[...document.querySelector('#plotQuantity').options].find((o) => o.textContent.startsWith(${JSON.stringify(prefix)})).value`);
      await p.page.selectOption("#plotQuantity", v);
      await p.page.waitForTimeout(200);
      return v;
    };
    const read = async (): Promise<{ menu: string; hi: string; lo: string; at: string }> => ({
      menu: await p.ev<string>("document.querySelector('#plotQuantity').selectedOptions[0].textContent"),
      hi: await p.text("#plotHi"),
      lo: await p.text("#plotLo"),
      at: await p.text("#plotValue"),
    });
    const setting = async (id: string, value: string): Promise<void> => {
      await p.page.click("#settingsOpen");
      await p.page.selectOption(`#set-${id}`, value);
      await p.page.keyboard.press("Escape");
      await p.page.waitForTimeout(200);
    };

    // lengths: the walk-through's own steps
    const key = await pick("plot Car: travel");
    const mm = await read();
    expect(mm.menu).toBe("plot Car: travel, mm");
    expect(mm.hi).toMatch(/^max -?[\d.]+ mm$/);
    expect(mm.at).toMatch(/ mm$/);
    await setting("lengthUnit", "in");
    const inch = await read();
    console.log(`item 1, lengths: ${JSON.stringify(mm)} -> ${JSON.stringify(inch)}`);
    expect(await p.page.inputValue("#plotQuantity"), "the plot stays on its quantity").toBe(key);
    expect(inch.menu).toBe("plot Car: travel, in");
    expect(inch.hi).toMatch(/^max -?[\d.]+ in$/);
    expect(inch.lo).toMatch(/^min -?[\d.]+ in$/);
    expect(inch.at).toMatch(/ in$/);
    // the numbers are the millimetres' over 25.4, each to its last digit
    for (const [a, b] of [[mm.hi, inch.hi], [mm.lo, inch.lo], [mm.at, inch.at]] as const) {
      const want = num(a) / 25.4;
      expect(Math.abs(num(b) - want), `${a} -> ${b}`).toBeLessThanOrEqual(Math.max(Math.abs(want) * 1e-4, 1e-4));
    }
    // and the playhead's value lies in the labels' range, as on the screen
    expect(num(inch.at)).toBeLessThanOrEqual(num(inch.hi));
    expect(num(inch.at)).toBeGreaterThanOrEqual(num(inch.lo));
    await p.shot("item1_lengths_in");

    // forces: the cord's tension, then lbf
    await pick("plot rope: tension");
    const n = await read();
    expect(n.menu).toMatch(/, N$/);
    expect(n.hi).toMatch(/ N$/);
    await setting("forceUnit", "lbf");
    const lbf = await read();
    console.log(`item 1, forces: ${JSON.stringify(n)} -> ${JSON.stringify(lbf)}`);
    expect(lbf.menu).toMatch(/, lbf$/);
    expect(lbf.hi).toMatch(/ lbf$/);
    expect(lbf.lo).toMatch(/ lbf$/);
    expect(lbf.at).toMatch(/ lbf$/);
    const want = num(n.hi) / 4.4482216152605;
    expect(Math.abs(num(lbf.hi) - want), `${n.hi} -> ${lbf.hi}`).toBeLessThanOrEqual(want * 1e-3);
    // every option of the menu in the new units: none says mm or N
    const opts: string[] = await p.ev("[...document.querySelector('#plotQuantity').options].map((o) => o.textContent)");
    expect(opts.filter((o) => /, (mm|N|N m)$|mm\/s$/.test(o)), "options still in the old units").toEqual([]);
    await p.shot("item1_forces_lbf");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("2: the detail menu offers only levels that draw differently, each named by what it draws", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    const seen: string[] = [];
    // the tackle offered two until rung M.3, the second 0.8 % under full
    // (walk 6): near-alike levels are not offered now (info.ts, ALIKE_FRACTION)
    for (const [name, count] of [["relay", 1], ["tackle", 1]] as const) {
      await p.open(name);
      const labels: string[] = await p.ev("[...document.querySelector('#detail').options].map((o) => o.textContent)");
      seen.push(`${name}: ${labels.join(" / ")}`);
      expect(labels.length, `${name}: ${labels.join(" / ")}`).toBe(count);
      const counts = labels.map((l) => Number(l.replace(/ faces.*/, "").replace(/,/g, "")));
      expect(new Set(counts).size, "no two levels alike").toBe(counts.length);
      expect(labels[0]).toMatch(/\(full\)$/);
      // each level asked for (the settings' default may be any) is shown
      // as the offered one that draws the same, which the info panel counts
      for (const level of [0, 1, 2]) {
        await p.ev(`window.__involve.setDetail(${level})`);
        await p.page.waitForFunction("window.__involve.state().ready && window.__involve.state().meshesPending === 0");
        await p.page.waitForTimeout(200);
        const shown: string = await p.ev("document.querySelector('#detail').selectedOptions[0].textContent");
        const info = await p.text("#infoText");
        const drawn = Number((/([\d,]+) faces drawn/.exec(info)?.[1] ?? "").replace(/,/g, ""));
        expect(drawn, `${name} level ${level}: menu "${shown}", info "${info}"`).toBe(Number(shown.replace(/ faces.*/, "").replace(/,/g, "")));
      }
      if (name === "relay") await p.shot("item2_relay_one_level");
    }
    console.log(`item 2: ${seen.join("; ")}`);
    // the settings' words for the levels
    await p.page.click("#settingsOpen");
    const set: string[] = await p.ev("[...document.querySelector('#set-detail').options].map((o) => o.textContent)");
    expect(set).toEqual(["Full (the server's level)", "At most 40 % of full", "At most 10 % of full"]);
    await p.page.selectOption("#set-detail", "1");
    // whole in its menu (the first try, "Each body at most 40 % of full",
    // was cut), at the standard text size and at the largest
    for (const size of ["100", "130"]) {
      await p.page.selectOption("#set-textSize", size);
      const fit = await p.ev<{ widest: number; room: number }>(`(() => {
        const s = document.querySelector("#set-detail");
        const g = document.createElement("canvas").getContext("2d");
        g.font = getComputedStyle(s).font;
        return { widest: Math.max(...[...s.options].map((o) => g.measureText(o.text).width)), room: s.clientWidth - 24 };
      })()`);
      expect(fit.widest, `text size ${size} %`).toBeLessThanOrEqual(fit.room);
      if (size === "130") await p.shot("item2_settings_levels_130");
    }
    await p.page.selectOption("#set-textSize", "100");
    await p.shot("item2_settings_levels");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("3: Tab runs as the page reads: the activity bar, the column, the 3-D view, the player", async ({ browser }) => {
  // Round 3 found Settings and Files, first on screen, last in the Tab
  // order.  Rung M.1's shell: the activity bar first (one stop, a toolbar),
  // then the view shown in the column, the 3-D view, the player.
  for (const width of [1400, 360]) {
    const p = await Page.make(browser, { viewport: { width, height: 900 } });
    try {
      await p.open("tackle");
      // the first Tab after a run opened by its address, as the walk-through
      // pressed it: no click before it, nothing focused
      expect(await p.ev("document.activeElement === document.body")).toBe(true);
      const order: string[] = [];
      let left = -1;
      for (let k = 0; k < 120; k++) {
        await p.page.keyboard.press("Tab");
        const f = await p.focused();
        // past the last control the focus leaves the page for the browser
        // (in headless Chromium, nothing in the page is focused): the one
        // stop a page must not take away, now between the last control and
        // the first
        if (f === "BODY" || f === "") {
          left = order.length;
          await p.page.keyboard.press("Tab");
          order.push("(the page's edge)", await p.focused());
          break;
        }
        order.push(f);
      }
      console.log(`item 3, ${width} px: ${order.join(" > ")}`);
      const bar = ["filesToggle", "componentsToggle", "controlsToggle", "settingsOpen"];
      expect(bar, `the first Tab: ${order[0]}`).toContain(order[0]);
      expect(left, "the focus left the page after the last control").toBeGreaterThan(0);
      expect(order[left - 1], "the last stop before the page's edge").toBe("track");
      expect(order[order.length - 1], "and came back to the first").toBe(order[0]);
      // the regions in the order they read, each once, no stop outside them
      const region = await p.ev<Record<string, string>>(`(() => {
        const out = {};
        for (const e of document.querySelectorAll("button, select, input, [tabindex]")) {
          const k = e.id || e.getAttribute("aria-label") || (e.getAttribute("role") === "treeitem" ? "treeitem" : e.tagName);
          const r = e.closest("#brand, #activity, #column, #view, #hud, #timeline");
          out[k] = r ? r.id : "none";
        }
        return out;
      })()`);
      const regions = order.slice(0, left).map((k) => region[k] ?? `? ${k}`);
      const runs = regions.filter((r, i) => i === 0 || r !== regions[i - 1]);
      // the column only where a view is shown (wide: the files of this
      // served folder; narrow: closed as the page starts)
      const col = (await p.ev<any>("window.__involve.layout()")).column !== null;
      expect(runs, regions.join(",")).toEqual(col ? ["activity", "column", "view", "timeline"] : ["activity", "view", "timeline"]);
      await p.shot(`item3_first_tab_${width}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

test("4: a malformed run id's page says so; an unreadable run's leaves no other run's words", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // a good run first, so there is a run before's detail and grid to keep
    await p.open("tackle");
    expect(await p.text("#gridNote")).toMatch(/^Grid: /);
    await p.page.goto(`${server.url}?run=${encodeURIComponent("nope/x.isim")}`);
    await p.settled();
    expect((await p.state()).error).toMatch(/^400 bad run id/);
    const hint = await p.text("#runErrorHint");
    console.log(`item 4: ${await p.text("#runErrorDetail")} / ${hint}`);
    expect(hint).not.toMatch(/limits/);
    expect(hint).toMatch(/no run the server can look up/);
    await p.shot("item4_bad_id");
    // (an id past the server's bound never reaches the app: the server
    // refuses the page's own address, ui/PROTOCOL.md; the hint's words for
    // it are walk3.test.ts's)

    // a good run, then an unreadable one from the tree: the View panel
    // describes no run, the plot's menu says there is nothing to plot
    await p.open("tackle");
    await p.page.selectOption("#plotQuantity", { index: 1 });
    await p.ev("window.__involve.openRun('0/out/broken.isim', 0, 'user')");
    await p.page.waitForFunction("window.__involve.state().error !== null");
    await p.page.waitForTimeout(300);
    expect(await p.text("#gridNote"), "the grid's note").toBe("");
    expect(await p.ev("[...document.querySelector('#detail').options].map((o) => o.textContent)")).toEqual(["-"]);
    expect(await p.ev("document.querySelector('#detail').disabled")).toBe(true);
    expect(await p.ev("[...document.querySelector('#plotQuantity').options].map((o) => o.textContent)")).toEqual(["plot: nothing"]);
    const box = (await p.page.locator("#plotQuantity").boundingBox())!;
    expect(box.width, "the plot's menu is not an empty narrow box").toBeGreaterThan(80);
    await p.shot("item4_unreadable_after_run");
    // and the next good run fills them again
    await p.open("relay");
    expect(await p.text("#gridNote")).toMatch(/^Grid: /);
    expect(await p.ev("document.querySelector('#detail').disabled")).toBe(false);
    expect(p.errors.filter((e) => !/\b(400|422)\b/.test(e))).toEqual([]);
  } finally {
    await p.close();
  }
});
