// Rung M.6's first fix round (GOAL.md, the record's "M.6, walk 1" and "M.6,
// fix round 1"): the stranger's walk 1 found, among fourteen things, these
// in the viewer, each held here on the runs it saw them on:
//
// 8. Served a folder, the card read "relay/relay": the folder is said once,
//    the whole path its tooltip.
// 11. A mistyped run address said the run "was moved or deleted" and the
//    column stayed on View: it says "no run named ..." and opens Files.
//
// Screenshots go to out/e2e/m6/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";

const SHOTS = path.join(OUT, "m6");
const FIX = path.join(REPO, "ui", "e2e", "fixtures");

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-m6-"));
  // each run in a folder of its own name, as involve-examples' out/ is
  // (the walk served that folder and read "relay/relay")
  for (const n of ["relay", "counterweight"]) {
    const dir = path.join(tmp, n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(path.join(FIX, `${n}.iscene`), path.join(dir, `${n}.iscene`));
    try {
      execFileSync(BINARY, ["run", path.join(dir, `${n}.iscene`)], { stdio: "ignore" });
    } catch {
      // a run whose monitors fired exits non-zero and still writes its .isim
    }
    expect(fs.existsSync(path.join(dir, `${n}.isim`)), `${n}.isim written`).toBe(true);
  }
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
    p.ctx = await browser.newContext({ viewport: { width: 1400, height: 860 }, ...opts });
    p.page = await p.ctx.newPage();
    p.page.on("console", (m) => {
      if (m.type() === "error") p.errors.push(m.text());
    });
    p.page.on("pageerror", (e) => p.errors.push(String(e)));
    return p;
  }
  async open(name: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(`0/${name}/${name}.isim`)}&frame=${frame}`);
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
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  text(sel: string): Promise<string> {
    return this.page.evaluate((s) => document.querySelector(s)?.textContent ?? "", sel);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  async close(): Promise<void> {
    await this.ctx.close();
  }
}

test("8: a served folder's run is named once on its card, its path the tooltip", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open("relay");
    const name = await p.ev<any>("(() => { const s = document.querySelector('#infoText strong'); return { text: s.textContent, title: s.title }; })()");
    console.log(`8: card "${name.text}", title "${name.title}", tab "${await p.page.title()}"`);
    expect(name).toEqual({ text: "relay", title: "relay/relay" });
    expect(await p.page.title()).toBe("relay - Involve");
    await p.shot("item8_relay");
    // the scene alone, from the same folder
    await p.page.goto(`${server.url}?run=${encodeURIComponent("0/relay/relay.iscene")}`);
    await p.settled();
    expect((await p.state()).error).toBeNull();
    expect(await p.text("#infoText strong")).toBe("relay");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("11: a mistyped run address names the run and opens Files", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    // the column left on View, as the walk had it
    await p.open("relay");
    await showView(p.page, "controls");
    expect((await p.ev<any>("window.__involve.layout()")).panels.controls).toBe(true);
    await p.page.goto(`${server.url}?run=${encodeURIComponent("0/relai/relay.isim")}`);
    await p.settled();
    const s = await p.state();
    expect(s.error).toMatch(/404/);
    const hint = await p.text("#runErrorHint");
    console.log(`11: ${await p.text("#runErrorDetail")} / ${hint}`);
    expect(hint).toMatch(/^There is no run named "relai\/relay.isim" here/);
    expect(hint).not.toMatch(/^.*: it was moved or deleted\./);
    const layout = await p.ev<any>("window.__involve.layout()");
    expect(layout.panels.files, "Files open").toBe(true);
    // the tree lists the runs the server has
    await expect(p.page.locator("#tree")).toContainText("relay");
    await p.shot("item11_mistyped");
    // narrow, the column stays closed: open it would cover the page
    const q = await Page.make(browser, { viewport: { width: 360, height: 740 } });
    try {
      await q.page.goto(`${server.url}?run=${encodeURIComponent("0/relai/relay.isim")}`);
      await q.settled();
      expect((await q.ev<any>("window.__involve.layout()")).column).toBeNull();
      expect(await q.text("#runErrorHint")).toMatch(/^There is no run named/);
      await q.shot("item11_mistyped_360");
    } finally {
      await q.close();
    }
    expect(p.errors.filter((e) => !e.includes("404"))).toEqual([]);
  } finally {
    await p.close();
  }
});
