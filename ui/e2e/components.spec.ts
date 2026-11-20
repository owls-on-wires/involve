// The side column's parity with the server (rung F.5, 1.7.0; the goal's
// test (a)): for every kind of element the server reports for a run, the
// column "Components" has its section, with a count and one row per
// element, by name, in the server's order.
//
// The kinds are derived from the server's answers, never typed: every
// top-level array of named objects in `/api/run` (its `bodies` and
// `cables`) and in `/api/nodes?springs=1` (its `cables` again and its
// `springs`), in order of first appearance.  A kind the server grows (a
// damper, a torsion spring) fails here until the column lists it: 1.6.0
// drew a spring and named it on hover, but listed it nowhere, and nothing
// failed (the goal's "Why it was missed").  A section is found by its
// title, the kind's key with its first letter raised ("springs":
// "Springs").  `ui/src/components.test.ts` holds the same rule over the
// column's pure builder.
//
// The root holds the spring fixture (fixtures/spring.json: two springs) as
// a scene alone and run, and the shipped faults example run (cords, no
// spring: its Springs section counts 0).
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot } from "./support";

const SHOTS = path.join(OUT, "components");
const SPRING = path.join(REPO, "ui", "e2e", "fixtures", "spring.json");
const FAULTS = path.join(REPO, "examples", "faults.iscene");

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { scene: "", run: "", faults: "" };

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-components-"));
  for (const d of ["alone", "run", "faults"]) fs.mkdirSync(path.join(tmp, d));
  fs.copyFileSync(SPRING, path.join(tmp, "alone", "scene.json"));
  fs.copyFileSync(SPRING, path.join(tmp, "run", "scene.json"));
  fs.copyFileSync(FAULTS, path.join(tmp, "faults", "faults.iscene"));
  execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json")], { stdio: "ignore" });
  try {
    execFileSync(BINARY, ["run", path.join(tmp, "faults", "faults.iscene")], { stdio: "ignore" });
  } catch {
    // a run whose monitors fired exits non-zero and still writes its .isim
  }
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  ids.scene = list.runs.find((r) => r.path.startsWith("alone/"))?.id ?? "";
  ids.run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  ids.faults = list.runs.find((r) => r.path.startsWith("faults/") && r.kind !== "scene")?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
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
  async open(id: string): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    const s = await this.ev<any>("window.__involve.state()");
    expect(s.error).toBeNull();
    const lay = await this.ev<any>("window.__involve.layout()");
    if (!lay.panels.bodies) await this.ev(`window.__involve.togglePanel("bodies")`);
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  /** The column's sections as the page shows them: each one's title, the
   *  count in its head, and its rows' names (a row's name is the first
   *  text of its `.component-name`, before the detail's span). */
  column(): Promise<{ title: string; count: string; names: string[] }[]> {
    return this.ev(`[...document.querySelectorAll("#componentsBody .section")].map((s) => ({
      title: s.querySelector(".section-head > span:not(.section-count)")?.textContent ?? "",
      count: s.querySelector(".section-count")?.textContent ?? "",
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

/** The kinds of element the server reports for a run, from its own
 *  answers: every top-level array whose items are objects with a string
 *  `name`, keyed by the field, its names in order; a key met twice (the
 *  cords, in both answers) is kept from its first answer, and the two
 *  must agree. */
function kindsOf(answers: Record<string, unknown>[]): Map<string, string[]> {
  const kinds = new Map<string, string[]>();
  for (const a of answers) {
    for (const [key, v] of Object.entries(a)) {
      if (!Array.isArray(v) || !v.every((x) => x !== null && typeof x === "object" && typeof (x as { name?: unknown }).name === "string")) continue;
      const names = v.map((x) => (x as { name: string }).name);
      const was = kinds.get(key);
      if (was) expect(names, `${key}: the two answers agree`).toEqual(was);
      else kinds.set(key, names);
    }
  }
  return kinds;
}

const title = (kind: string): string => kind.charAt(0).toUpperCase() + kind.slice(1);

for (const which of ["scene", "run", "faults"] as const) {
  test(`the column lists every kind the server reports, a row an element: ${which}`, async ({ browser }) => {
    const id = ids[which];
    const q = `run=${encodeURIComponent(id)}`;
    const run = (await (await fetch(`${server.url}api/run?${q}`)).json()) as Record<string, unknown>;
    const nodes = (await (await fetch(`${server.url}api/nodes?${q}&bends=1&springs=1`)).json()) as Record<string, unknown>;
    const kinds = kindsOf([run, nodes]);
    // the derivation finds something: the summary's bodies at least
    expect(kinds.get("bodies")?.length, "the bodies the summary reports").toBeGreaterThan(0);
    if (which !== "faults") expect(kinds.get("springs")?.length, "the fixture's springs").toBeGreaterThan(0);
    const p = await Page.make(browser);
    await p.open(id);
    const column = await p.column();
    for (const [kind, names] of kinds) {
      const s = column.find((c) => c.title === title(kind));
      expect(s, `${which}: a section "${title(kind)}" for the ${names.length} ${kind} the server reports (${names.join(", ")}); the column has ${column.map((c) => `"${c.title}"`).join(", ")}`).toBeDefined();
      expect(s!.count, `${which}: ${kind}' count`).toBe(String(names.length));
      expect(s!.names, `${which}: ${kind}' rows, one an element, in order`).toEqual(names);
    }
    await p.shot(`column-${which}`);
    expect(p.errors, p.errors.join("\n")).toEqual([]);
    await p.close();
  });
}
