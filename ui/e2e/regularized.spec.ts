// The regularized fallback's event in the viewer (rung AI.4, 1.24.0's item
// 2: "the viewer shows it as it shows the other fallbacks"): the ladder's
// soft_cup (tests/ladders/soft_cup/scene.json, read from there: GitHub
// #21's free disc seated on a hinged cup's wall and floor, both with
// friction), run by this binary, whose first regularized step is one
// `friction_regularized` event naming the contact friction row it softened.
//
// - Listed: its row in the Events list says the row it softened and why
//   (events.ts eventSentence), its v_t a rate in the settings' length.
// - Framed and selected, as loop_singular's pin is: its Frame selects the
//   contact it names, and its dot is at the run's own contact point
//   (tendon.npz's `contact_point`, read here, not the app's) at the frame
//   shown, no body boxed.
// - Its row's sentence wraps inside the row at 1400 x 900 and at 360 x 740;
//   at 360 x 740 the side column is a drawer over the bar its Frame is on,
//   closed before Frame is pressed, the event still chosen.
//
// Screenshots in both themes (support.ts's shoot) go to out/e2e/regularized/:
// event-1400 (the event framed, its contact selected), row-360, chosen-360
// and event-360.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, Npz, OUT, REPO, eventRowOverflow, shoot, startServer, type Server } from "./support";

const SHOTS = path.join(OUT, "regularized");
const CUP = path.join(REPO, "tests", "ladders", "soft_cup", "scene.json");
/** The most the event's dot may lie off the run's contact point (m): the
 *  frames are float32 (a point at 0.4 m rounds at about 3e-8 m); a
 *  micrometre is far below what a wrong contact or frame puts it off (the
 *  cup's two faces are 12.5 mm apart). The test prints what it met. */
const ON_POINT = 1e-6;

type V3 = [number, number, number];

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
let id = "";
const scene = JSON.parse(fs.readFileSync(CUP, "utf8"));
const contacts: string[] = scene.scenario.contacts.map((c: { name: string }) => c.name);

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-regularized-"));
  fs.mkdirSync(path.join(tmp, "cup"));
  fs.copyFileSync(CUP, path.join(tmp, "cup", "scene.json"));
  // --no-check: the ladder's bodies carry no mesh, which the start checks
  // refuse for a moving body (examples/README.md)
  execFileSync(BINARY, ["run", path.join(tmp, "cup", "scene.json"), "--no-check"], { stdio: "ignore" });
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  id = list.runs.find((r) => r.path.startsWith("cup/") && r.kind !== "scene")?.id ?? "";
  expect(id, JSON.stringify(list)).not.toBe("");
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
  async open(): Promise<void> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=0`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)); })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    expect((await this.ev("window.__involve.state()")).error).toBeNull();
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  async look(at: V3, d: number): Promise<void> {
    await this.ev(`window.__involve.focus(${at[0]}, ${at[1]}, ${at[2]}, ${d})`);
    await this.page.waitForTimeout(150);
  }
  async rows(): Promise<string[]> {
    return this.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** Contact k's point at frame f, the run's own (tendon.npz's
 *  `contact_point`, F x K x 3). */
function contactPoint(k: number): (f: number) => V3 {
  const dir = path.join(tmp, "cup");
  const isim = path.join(dir, fs.readdirSync(dir).find((x) => x.endsWith(".isim"))!);
  const pt = new Npz(isim, "tendon.npz").num("contact_point");
  const n = contacts.length;
  return (f) => [pt[(f * n + k) * 3]!, pt[(f * n + k) * 3 + 1]!, pt[(f * n + k) * 3 + 2]!];
}

const dist = (a: V3, b: V3): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

test("friction_regularized: its row says the row it softened, its Frame selects the contact, its dot at the run's contact point", async ({ browser }) => {
  const p = await Page.make(browser);
  try {
    await p.open();
    const events = ((await (await fetch(`${server.url}api/events?run=${encodeURIComponent(id)}`)).json()) as { events: { kind: string; t: number; where: string; values: Record<string, unknown> }[] }).events;
    const soft = events.filter((e) => e.kind === "friction_regularized");
    expect(soft.length, `one event among ${JSON.stringify(events)}`).toBe(1);
    const name = soft[0]!.values.contact as string;
    const k = contacts.indexOf(name);
    expect(k, `${name} among ${contacts.join(", ")}`).toBeGreaterThanOrEqual(0);
    expect(soft[0]!.values.row).toBe("contact_friction");
    await p.ev(`window.__involve.togglePanel("controls")`);
    const rows = await p.rows();
    const r = rows.findIndex((t) => t.includes("friction_regularized"));
    expect(r, JSON.stringify(rows)).toBeGreaterThanOrEqual(0);
    expect(rows[r]).toContain(`contact ${name}'s friction regularized: the step had no rigid answer, on ${soft[0]!.where}`);
    expect(rows[r], "its v_t a rate in the settings' length").toMatch(/v_t [\d.]+ mm\/s/);
    console.log(`friction_regularized at t ${soft[0]!.t}: ${rows[r]}`);
    await p.page.locator("#eventList .event-item").nth(r).click();
    await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
    await p.page.click("#eventFrame");
    await p.page.waitForTimeout(400);
    expect((await p.ev<any>("window.__involve.selection()")).key, "the contact selected").toBe(`contact:${k}`);
    const em = await p.ev<any>("window.__involve.eventMark()");
    expect(em.mark.contact, JSON.stringify(em.mark)).toBe(k);
    expect(em.mark.body, "no body boxed: the dot says where").toBeNull();
    const f = (await p.ev<any>("window.__involve.state()")).frame as number;
    const dot = em.drawn.eventDot as V3 | null;
    expect(dot, "its dot").not.toBeNull();
    const at = contactPoint(k)(f);
    const off = dist(dot!, at);
    console.log(`frame ${f}: the dot ${off.toExponential(2)} m off ${name}'s point at ${at.map((v) => v.toFixed(5)).join(", ")}`);
    expect(off).toBeLessThanOrEqual(ON_POINT);
    expect(em.title).toContain(`${name}, at its point`);
    expect(await eventRowOverflow(p.page, r), "every value ends inside its row").toBeLessThanOrEqual(0.5);
    await p.look(at, 0.08);
    await p.shot("event-1400");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("friction_regularized's row at 360 px: its sentence wraps inside the row, its Frame selects the contact", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, hasTouch: true });
  try {
    await p.open();
    await p.ev(`window.__involve.togglePanel("controls")`);
    const rows = await p.rows();
    const r = rows.findIndex((t) => t.includes("friction_regularized"));
    expect(r, JSON.stringify(rows)).toBeGreaterThanOrEqual(0);
    const lines = await p.ev<number>(`(() => { const v = document.querySelectorAll('#eventList .event-item')[${r}].querySelector('.event-sentence'); return v ? v.getClientRects().length : 0; })()`);
    const over = await eventRowOverflow(p.page, r);
    console.log(`360 x 740: the sentence on ${lines} line(s), ${over.toFixed(1)} px past the row's edge`);
    expect(lines, "the sentence is the row's .event-sentence").toBeGreaterThanOrEqual(1);
    expect(over, "every value ends inside its row").toBeLessThanOrEqual(0.5);
    await p.page.locator("#eventList .event-item").nth(r).scrollIntoViewIfNeeded();
    await p.shot("row-360");
    await p.page.locator("#eventList .event-item").nth(r).click();
    await p.page.waitForFunction("!document.getElementById('eventFrame').hidden", undefined, { timeout: 20_000 });
    await p.shot("chosen-360");
    // at 360 px the side column is a drawer over the bar its Frame is on:
    // closed first, as a person closes it, the event still chosen
    await p.ev(`window.__involve.togglePanel("controls")`);
    await p.page.waitForTimeout(300);
    await p.page.click("#eventFrame", { timeout: 20_000 });
    await p.page.waitForTimeout(400);
    const events = ((await (await fetch(`${server.url}api/events?run=${encodeURIComponent(id)}`)).json()) as { events: { kind: string; values: Record<string, unknown> }[] }).events;
    const name = events.find((e) => e.kind === "friction_regularized")?.values.contact as string;
    expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`contact:${contacts.indexOf(name)}`);
    await p.shot("event-360");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});
