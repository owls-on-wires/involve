// A scene with no cord in the viewer (rung AN.4, 2.0.0's item 3).  Since
// AN.4 a scene's cords (`cords`; `tendons.cables` before rung AN.6) may be
// empty or left out when it has a drive or another element; the run writes
// its cord tables with no column and the server answers `cables: []`
// (/api/run, /api/nodes, /api/turns).  The viewer's cord panels then show
// nothing rather than an error:
//
// - the run of tests/cases/cordless_spring_pendulum and the scene alone of
//   tests/cases/cordless_driven_arm (each with `cords` left out since rung
//   AN.6's migration; the arm's was `cables: []`, an angle table) each
//   open with no error and a clean console;
// - the cord legend (tension.ts legendMode, "none") is empty, the card
//   states no peak tension (info.ts peakTensionLine), no rope is
//   laid or drawn (ropes(), cablesDrawn()), and the column's cords'
//   section lists no row while the column lists the bodies;
// - the run plays: its last frame is reached and drawn with no error.
//
// Screenshots, in both themes (support.ts shoot), at 1400 x 900 and at
// 360 x 740, go to out/e2e/cordless/.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot } from "./support";
import { sectionTitle } from "../src/components";

const SHOTS = path.join(OUT, "cordless");
const CASES = path.join(REPO, "tests", "cases");

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { run: "", scene: "" };

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-cordless-"));
  for (const [d, c] of [["run", "cordless_spring_pendulum"], ["alone", "cordless_driven_arm"]] as const) {
    fs.mkdirSync(path.join(tmp, d));
    fs.copyFileSync(path.join(CASES, c, "scene.json"), path.join(tmp, d, "scene.json"));
  }
  // the pendulum's run into run/run.isim, beside its scene (involve run's default)
  execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json")], { stdio: "ignore" });
  expect(fs.existsSync(path.join(tmp, "run", "run.isim")), "run.isim").toBe(true);
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string; cables: number }[] };
  const run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene");
  const scene = list.runs.find((r) => r.path.startsWith("alone/") && r.kind === "scene");
  expect(run?.cables, JSON.stringify(list)).toBe(0);
  expect(scene?.cables, JSON.stringify(list)).toBe(0);
  ids.run = run!.id;
  ids.scene = scene!.id;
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
  async open(id: string): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    return this.ev("window.__involve.state()");
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  /** The column's sections' titles and their rows' names (components.spec's reading). */
  column(): Promise<{ title: string; names: string[] }[]> {
    return this.ev(`[...document.querySelectorAll("#componentsBody .section")].map((s) => ({
      title: s.querySelector(".section-head > span:not(.section-count)")?.textContent ?? "",
      names: [...s.querySelectorAll(".section-body .component-item .component-name")].map((n) => (n.firstChild?.textContent ?? "").trim()),
    }))`);
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

test("a run and a scene with no cord open with the cord panels empty and no error", async ({ browser }) => {
  for (const [size, opts] of [
    ["1400", {}],
    ["360", { viewport: { width: 360, height: 740 }, isMobile: true, hasTouch: true }],
  ] as const) {
    for (const [what, id] of [["run", ids.run], ["scene", ids.scene]] as const) {
      const p = await Page.make(browser, opts);
      const s = await p.open(id);
      expect(s.error, `${what} at ${size}`).toBeNull();
      // the cord legend: nothing (tension.ts legendMode "none")
      expect(await p.ev(`document.getElementById("legend").innerHTML.trim()`), `${what} at ${size}: the legend`).toBe("");
      // the card states no peak tension (info.ts peakTensionLine)
      expect(await p.ev(`document.getElementById("infoText").textContent`), `${what} at ${size}: the card`).not.toContain("Peak tension");
      // no rope laid, no cable drawn
      expect(await p.ev("window.__involve.ropes()"), `${what}: ropes`).toEqual([]);
      expect(await p.ev("window.__involve.cablesDrawn()"), `${what}: cables drawn`).toEqual([]);
      // the column lists the bodies and has no cords' section
      if (size === "1400") {
        const col = await p.column();
        const cords = col.filter((c) => c.title === sectionTitle("cables"));
        expect(cords.flatMap((c) => c.names), `${what}: the cords' section lists nothing`).toEqual([]);
        expect(col.flatMap((c) => c.names), `${what}: the column's rows`).toEqual(expect.arrayContaining(["Frame"]));
      }
      if (what === "run") {
        // the run plays to its last frame and draws it with no error
        const last = s.frames - 1;
        await p.ev(`window.__involve.seek(${last})`);
        await p.page.waitForFunction(`(() => window.__involve.state().frame === ${last})()`);
        await p.page.waitForTimeout(300);
        expect((await p.ev("window.__involve.state()")).error, "the last frame").toBeNull();
      }
      await p.shot(`${what}-${size}`);
      expect(p.errors, `${what} at ${size}: the console`).toEqual([]);
      await p.close();
    }
  }
});
