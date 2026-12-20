// Rung S.1 of 1.3.0 (item 3): a segment run out.  The capstan of
// docs/building-scenes.md's third step with its slipping tail's slide
// moved under the post (x 0.205) and run for 8 s runs its tail into the
// post: the run stops at t = 0.4579 s with one event, route_run_out on
// slips/Smooth.  The viewer opens the stopped run, the Events list's row
// and the line under the track say "cord slips's segment 1 ran out at
// node 1", and choosing it sleeves the segment (the Smooth post, where the
// segment ends, is not boxed).  Screenshots in both themes and at 360 px
// go to out/e2e/s1/ and are looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, editedScene, startServer, type Server, shoot, showView } from "./support";

const SHOTS = path.join(OUT, "s1");
const WORDS = "cord slips's segment 1 ran out at node 1";

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-s1-"));
  const dir = path.join(tmp, "runout");
  fs.mkdirSync(dir, { recursive: true });
  // the docs' example with the variant's own edit (docs/examples/3-capstan/claims.json):
  // TailB's slide moved to x 0.205 and the duration 8 s.  Rung AN.6 (attempt 4): the
  // edit was two string replacements, and when the migration rewrote the file's
  // formatting they matched nothing, so the "variant" ran as its source (exit 0);
  // now each edit finds the value it replaces or throws, and the variant must
  // differ from its source.
  const source = fs.readFileSync(path.join(REPO, "docs", "examples", "3-capstan", "scene.json"), "utf8");
  const scene = editedScene(source, (sc) => {
    const tail = (sc.bodies as { name: string; position: number[] }[]).find((b) => b.name === "TailB");
    if (!tail || tail.position[0] !== 0.21) throw new Error(`3-capstan: TailB at x 0.21 not found: ${JSON.stringify(tail)}`);
    tail.position[0] = 0.205;
    const sn = sc.scenario as { duration: number };
    if (sn.duration !== 0.3) throw new Error(`3-capstan: scenario.duration ${sn.duration}, not 0.3`);
    sn.duration = 8;
  });
  fs.writeFileSync(path.join(dir, "runout.json"), scene);
  execFileSync(BINARY, ["pack", path.join(dir, "runout.json"), "-o", path.join(dir, "runout.iscene")], { stdio: "ignore" });
  let status = 0;
  try {
    execFileSync(BINARY, ["run", path.join(dir, "runout.iscene")], { stdio: "ignore" });
  } catch (e) {
    status = (e as { status?: number }).status ?? -1;
  }
  expect(status, "the run stops at the run-out, exit 1").toBe(1);
  expect(fs.existsSync(path.join(dir, "runout.isim")), "runout.isim written").toBe(true);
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
  async open(): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent("0/runout/runout.isim")}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(350);
    expect((await this.ev<any>("window.__involve.state()")).error).toBeNull();
  }
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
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

for (const [label, viewport] of [
  ["1400", { width: 1400, height: 860 }],
  ["360", { width: 360, height: 740 }],
] as const) {
  test(`a segment run out: its row and line in words, its segment sleeved (${label} px)`, async ({ browser }) => {
    const p = await Page.make(browser, { viewport });
    try {
      await p.open();
      await showView(p.page, "controls");
      await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length === 1", undefined, { timeout: 60_000 });
      const row = p.page.locator("#eventList .event-item").first();
      const words = (await row.textContent()) ?? "";
      console.log(`s1 ${label}: the row: ${words}`);
      expect(words).toContain("route_run_out");
      expect(words).toContain(WORDS);
      expect(words).not.toMatch(/False|True/);
      expect(await row.getAttribute("title")).toContain(`route_run_out  slips/Smooth: ${WORDS}`);
      await row.scrollIntoViewIfNeeded();
      await row.click();
      await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
      await p.frames();
      const note = await p.text("#eventNote");
      console.log(`s1 ${label}: the line: ${note}`);
      expect(note).toMatch(new RegExp(`^event: .*route_run_out  slips/Smooth: ${WORDS}, span `));
      const mark = await p.ev<any>("window.__involve.eventMark()");
      expect(mark.mark.segment, "the segment").toBe(1);
      expect(mark.mark.body, "the post, where the segment ends, not boxed").toBeNull();
      const ef = await p.ev<any>("window.__involve.eventFrame()");
      expect(ef.parts.sleeve.length, "the segment sleeved").toBeGreaterThan(0);
      await p.shot(`runout_${label}`);
      expect(p.errors, p.errors.join("\n")).toEqual([]);
    } finally {
      await p.close();
    }
  });
}
