// Colours from the scene (1.7.0, the viewer's half): a scene may give a
// body, a cable and a spring its own `color` (served with `looks=1`), and
// the viewer draws it as given, never adjusting a colour that would vanish
// against a background (its marks adapt instead).  On fixtures/colour.json (some elements coloured, some not, each
// kind both ways), run and as a scene alone:
//
// - each body drawn in its scene colour, else its kind's, and its row's
//   swatch showing the colour used and saying where it came from;
// - the cables by tension by default; the View's "colour cables by: scene"
//   draws each in its scene colour, the route's grey where it has none,
//   and a scene alone draws them so whatever the menu says;
// - each spring in its colour, else the theme's magenta;
// - every body's marks measured on the colour it is drawn in, its kind's
//   or its scene's (theme.ts bodyMarks): a body in the dark theme's own
//   selection blue gets a box that is not that blue;
// - a cable's marks measured on its cord as drawn (theme.ts cordMarks):
//   the event's sleeve on the cable in the dark theme's own event amber is
//   not that amber where the cord is seen as the hairline (far), and shows
//   by the body's box's measure on its lit tube (close up), and the
//   selected cable's sleeve likewise, in both themes;
// - the hover and the CSV export name the colour where they name the
//   element;
// - screenshots in both themes and at 360 px, to out/e2e/colour/.
//
// Every expected colour comes from the server's own answers (`/api/run
// ?looks=1`, `/api/nodes?springs=1&looks=1`) or the theme's palette, never
// typed here.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, startServer, type Server, shoot, showView } from "./support";
import { parseCsv } from "../src/export";
import { BOX_MIN_CONTRAST, PALETTES, bodyColour, bodyMarks, colourWords, contrast, cordMarks, lineMarkHolds, type ColourUse, type LineMark } from "../src/theme";

const SHOTS = path.join(OUT, "colour");
const COLOUR = path.join(REPO, "ui", "e2e", "fixtures", "colour.json");

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;
const ids = { scene: "", run: "", bw: "" };

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}: cargo build --release -p involve (after tools/build-app.sh)`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-colour-"));
  for (const d of ["alone", "run"]) {
    fs.mkdirSync(path.join(tmp, d));
    fs.copyFileSync(COLOUR, path.join(tmp, d, "scene.json"));
  }
  execFileSync(BINARY, ["run", path.join(tmp, "run", "scene.json")], { stdio: "ignore" });
  // the marks once lost (1.7.0): the fixture's two
  // cables in black and white, the colours where neither ink nor paper
  // stood off both the cord and the background, and the paper (the
  // background's own colour) hid the selected cord
  const bw = JSON.parse(fs.readFileSync(COLOUR, "utf8"));
  bw.cords[0].color = "#000000";
  bw.cords[1].color = "#ffffff";
  fs.mkdirSync(path.join(tmp, "bw"));
  fs.writeFileSync(path.join(tmp, "bw", "scene.json"), JSON.stringify(bw, null, 1));
  execFileSync(BINARY, ["run", path.join(tmp, "bw", "scene.json")], { stdio: "ignore" });
  server = await startServer([tmp]);
  const list = (await (await fetch(server.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
  ids.scene = list.runs.find((r) => r.path.startsWith("alone/"))?.id ?? "";
  ids.run = list.runs.find((r) => r.path.startsWith("run/") && r.kind !== "scene")?.id ?? "";
  ids.bw = list.runs.find((r) => r.path.startsWith("bw/") && r.kind !== "scene")?.id ?? "";
  for (const [k, v] of Object.entries(ids)) expect(v, `${k}: ${JSON.stringify(list)}`).not.toBe("");
  fs.mkdirSync(SHOTS, { recursive: true });
});

test.afterAll(async () => {
  await server?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

interface Looks {
  bodies: { name: string; colour: string; color: string | null }[];
  cables: { name: string; color: string | null }[];
  springs: { name: string; color: string | null }[];
}

/** The server's colours for a run, as the viewer asks them. */
async function looks(id: string): Promise<Looks> {
  const q = `run=${encodeURIComponent(id)}`;
  const run = (await (await fetch(`${server.url}api/run?${q}&chain=1&looks=1`)).json()) as Looks;
  const nodes = (await (await fetch(`${server.url}api/nodes?${q}&bends=1&springs=1&looks=1`)).json()) as { springs: Looks["springs"] };
  return { bodies: run.bodies, cables: run.cables, springs: nodes.springs };
}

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
      "(() => { const s = window.__involve && window.__involve.state(); return s && s.run && (s.error || (s.ready && s.complete)) && window.__involve.springs().info.length > 0; })()",
      undefined,
      { timeout: 120_000 },
    );
    await this.page.waitForTimeout(300);
    expect((await this.ev<any>("window.__involve.state()")).error).toBeNull();
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  colours(): Promise<any> {
    return this.ev("window.__involve.colours()");
  }
  theme(): Promise<"dark" | "light"> {
    return this.ev("document.documentElement.dataset.theme");
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** What each row's swatch must say, from the server's answer and the
 *  palette: a body's scene colour or its kind's; a cable by tension in a
 *  run (`by` "tension"), else its scene colour or the route's grey; a
 *  spring's scene colour or the palette's magenta. */
function expected(l: Looks, by: "tension" | "scene", alone: boolean, theme: "dark" | "light"): Record<"bodyList" | "cableList" | "springList", ColourUse[]> {
  const p = PALETTES[theme];
  return {
    bodyList: l.bodies.map((b) => (b.color ? { colour: b.color, source: "scene" } : { colour: b.colour, source: "kind" })),
    cableList: l.cables.map((c) => (by === "tension" && !alone ? { colour: null, source: "tension" } : c.color ? { colour: c.color, source: "scene" } : { colour: p.route, source: "route" })),
    springList: l.springs.map((s) => (s.color ? { colour: s.color, source: "scene" } : { colour: p.spring, source: "viewer" })),
  };
}

/** The rows say what `expected` says: the swatch's colour, source and
 *  words, and the name's tooltip names the colour too. */
function checkRows(c: any, want: ReturnType<typeof expected>, what: string): void {
  for (const [list, uses] of Object.entries(want)) {
    const rows = c.rows[list] as { colour: string; source: string; words: string; name: string }[];
    expect(rows.length, `${what}: ${list}'s rows`).toBe(uses.length);
    uses.forEach((u, i) => {
      const r = rows[i]!;
      expect(r.source, `${what}: ${list} row ${i}'s source`).toBe(u.source);
      expect(r.colour, `${what}: ${list} row ${i}'s swatch`).toBe(u.colour ?? "");
      expect(r.words, `${what}: ${list} row ${i}'s words`).toBe(colourWords(u));
      expect(r.name, `${what}: ${list} row ${i}'s name names its colour where it names its kind`).toContain(colourWords(u));
    });
  }
}

test("a run: bodies and springs in their colours or by kind and the magenta, cables by tension then by the scene's, the rows and the marks", async ({ browser }) => {
  const l = await looks(ids.run);
  // the fixture holds each kind both ways
  for (const k of ["bodies", "cables", "springs"] as const) {
    expect(l[k].some((e) => e.color), `${k}: one coloured`).toBe(true);
    expect(l[k].some((e) => !e.color), `${k}: one not`).toBe(true);
  }
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    await showView(p.page, "bodies");
    const theme = await p.theme();
    const pal = PALETTES[theme];
    let c = await p.colours();
    expect(c.by).toBe("tension");
    // bodies: drawn as given, by kind otherwise
    expect(c.drawn.bodies).toEqual(l.bodies.map((b) => b.color ?? b.colour));
    // springs: as given, the magenta otherwise
    expect(c.drawn.springs).toEqual(l.springs.map((s) => s.color ?? pal.spring));
    // cables by tension: none drawn in its scene colour (the ramp's or slack's)
    l.cables.forEach((cb, j) => {
      if (cb.color) expect(c.drawn.cables[j], `${cb.name} by tension`).not.toBe(cb.color);
    });
    checkRows(c, expected(l, "tension", false, theme), "by tension");
    // the marks: every body's measured on the colour it is drawn in, by
    // its kind or its scene alike; the body in the dark selection blue
    // gets a box off it
    l.bodies.forEach((b, i) => {
      expect(c.drawn.marks[i], b.name).toEqual(bodyMarks(pal, bodyColour(b)));
    });
    const blue = l.bodies.findIndex((b) => b.color === PALETTES.dark.selection);
    expect(blue, "the fixture's body in the dark theme's selection blue").toBeGreaterThanOrEqual(0);
    await p.ev(`window.__involve.select(${blue})`);
    await p.page.waitForTimeout(200);
    c = await p.colours();
    expect(c.selectBox, "the box round it as drawn").toBe(c.drawn.marks[blue].selection);
    if (theme === "dark") expect(c.selectBox, "not the body's own blue").not.toBe(PALETTES.dark.selection);
    await p.shot("run-by-tension-selected");
    await p.ev("window.__involve.select(null)");

    // the View's menu: the cables in the scene's colours, the route's grey where none
    await showView(p.page, "controls");
    await expect(p.page.locator("#cableColours")).toHaveValue("tension");
    await p.page.selectOption("#cableColours", "scene");
    await p.page.waitForTimeout(200);
    c = await p.colours();
    expect(c.by).toBe("scene");
    expect(c.drawn.cables).toEqual(l.cables.map((cb) => cb.color ?? pal.route));
    checkRows(c, expected(l, "scene", false, theme), "by the scene");
    expect(await p.page.locator("#legend").textContent()).toContain("the scene's");
    await p.shot("run-by-scene-view");
    await showView(p.page, "bodies");
    await p.shot("run-by-scene-column");

    // the other theme: the route's grey and the magenta are its own
    const other = theme === "dark" ? "light" : "dark";
    await p.ev(`window.__involve.showTheme("${other}")`);
    await p.page.waitForTimeout(200);
    c = await p.colours();
    expect(c.drawn.cables).toEqual(l.cables.map((cb) => cb.color ?? PALETTES[other].route));
    expect(c.drawn.springs).toEqual(l.springs.map((s) => s.color ?? PALETTES[other].spring));
    checkRows(c, expected(l, "scene", false, other), `by the scene, ${other}`);
    await p.ev("window.__involve.showTheme(null)");

    // back to tension: as it was
    await showView(p.page, "controls");
    await p.page.selectOption("#cableColours", "tension");
    await p.page.waitForTimeout(200);
    c = await p.colours();
    checkRows(c, expected(l, "tension", false, theme), "by tension again");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a cable's marks are measured on its cord as drawn: the event's sleeve and the selection's on a cable in the event's own amber, as a hairline and as a tube, both themes", async ({ browser }) => {
  const l = await looks(ids.run);
  const amber = l.cables.findIndex((cb) => cb.color === PALETTES.dark.eventMark);
  expect(amber, "the fixture's cable in the dark theme's event amber").toBeGreaterThanOrEqual(0);
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    await p.ev(`window.__involve.setCableColouring("scene")`);
    await p.page.waitForTimeout(150);
    for (const theme of ["dark", "light"] as const) {
      await p.ev(`window.__involve.showTheme("${theme}")`);
      await p.page.waitForTimeout(150);
      const pal = PALETTES[theme];
      const seen = new Set<string>();
      for (const where of ["far", "close"] as const) {
        // the camera on the cord's middle, far (its tube under the
        // hairline's threshold: the hairline) or close (the tube)
        const pts = await p.ev<number[]>(`Array.from(window.__involve.viewer.current.cables[${amber}].points)`);
        const k = Math.floor((pts.length / 3 - 1) / 2);
        const mid = [0, 1, 2].map((q) => (pts[3 * k + q]! + pts[3 * (k + 1) + q]!) / 2);
        await p.ev(`window.__involve.focus(${mid.join(",")}, ${where === "far" ? 2 : 0.03})`);
        await p.page.waitForTimeout(300);
        await p.ev(`window.__involve.viewer.setEventMark({ body: null, cable: ${amber}, segment: 0, node: null, point: null })`);
        await p.page.waitForTimeout(150);
        const d = await p.ev<any>("window.__involve.viewer.marksDrawn()");
        expect(d.eventCordUnder.colour, `${theme} ${where}: measured on the cord's own colour`).toBe(PALETTES.dark.eventMark);
        const marks = cordMarks(pal, d.eventCordUnder.colour, d.eventCordUnder.drawn);
        // the sleeve at its blend, the dot opaque (theme.ts cordMarks): the
        // drawn colour, opacity and choice are the measured mark's, and it
        // holds as seen (lineMarkHolds: on its blend, or a fallback candidate
        // opaque, off the cord and the background)
        const want: LineMark = d.eventSegments ? marks.event : marks.eventDot;
        const drawnMark: LineMark = { colour: d.eventCordColour, opacity: d.eventCordOpacity, chosen: d.eventCordChosen };
        expect(drawnMark, `${theme} ${where} (${d.eventCordUnder.drawn}): the event's ${d.eventSegments ? "sleeve" : "dot"}`).toEqual(want);
        expect(lineMarkHolds(pal, drawnMark, pal.eventMark, d.eventCordUnder.colour, d.eventCordUnder.drawn)).toBe(true);
        // the hairline is the amber as given: the mark moves off it (lit,
        // the tube is darker, and the amber shows on it by the same measure
        // as a body's box)
        if (d.eventCordUnder.drawn === "hairline") expect(d.eventCordColour, "not the cord's own amber").not.toBe(PALETTES.dark.eventMark);
        // shoot draws the light theme beside the dark and puts the theme
        // back: one call, in the dark pass, gives both pictures
        if (theme === "dark") await p.shot(`event-on-amber-${where}`);
        await p.ev("window.__involve.viewer.setEventMark(null)");
        // the cable selected: its sleeve measured on it the same way
        await p.ev(`window.__involve.choose("cable", ${amber})`);
        await p.page.waitForTimeout(150);
        const m = await p.ev<any>("window.__involve.viewer.chosenMark");
        expect(m.under.colour).toBe(PALETTES.dark.eventMark);
        const sel: LineMark = { colour: m.colour, opacity: m.opacity, chosen: m.chosen };
        expect(sel, `${theme} ${where}: the selected cable's sleeve`).toEqual(cordMarks(pal, m.under.colour, m.under.drawn).selection);
        expect(lineMarkHolds(pal, sel, pal.selection, m.under.colour, m.under.drawn)).toBe(true);
        await p.ev(`window.__involve.choose("cable", ${amber})`);
        await p.page.waitForTimeout(100);
        seen.add(d.eventCordUnder.drawn);
        console.log(`${theme} ${where}: the cord ${d.eventCordUnder.colour} as a ${d.eventCordUnder.drawn}; the event's mark ${d.eventCordColour} (${d.eventCordChosen}, opacity ${d.eventCordOpacity}), the selection's ${m.colour} (${m.chosen}, opacity ${m.opacity})`);
      }
      expect([...seen].sort(), `${theme}: the hairline far and the tube close up`).toEqual(["hairline", "tube"]);
    }
    await p.ev("window.__involve.showTheme(null)");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a black and a white cable selected, far and close, both themes: the sleeve is never the paper and the cord's middle is not the background (marks once lost to the paper)", async ({ browser }) => {
  const l = await looks(ids.bw);
  const colours = l.cables.map((c) => c.color);
  expect(colours, "the variant's cables").toEqual(["#000000", "#ffffff"]);
  const p = await Page.make(browser);
  try {
    await p.open(ids.bw);
    await p.ev(`window.__involve.setCableColouring("scene")`);
    await p.page.waitForTimeout(150);
    for (const theme of ["dark", "light"] as const) {
      await p.ev(`window.__involve.showTheme("${theme}")`);
      await p.page.waitForTimeout(150);
      const pal = PALETTES[theme];
      for (const j of [0, 1]) {
        for (const where of ["far", "close"] as const) {
          const pts = await p.ev<number[]>(`Array.from(window.__involve.viewer.current.cables[${j}].points)`);
          const k = Math.floor((pts.length / 3 - 1) / 2);
          const mid = [0, 1, 2].map((q) => (pts[3 * k + q]! + pts[3 * (k + 1) + q]!) / 2);
          await p.ev(`window.__involve.focus(${mid.join(",")}, ${where === "far" ? 2 : 0.03})`);
          await p.page.waitForTimeout(300);
          await p.ev(`window.__involve.choose("cable", ${j})`);
          await p.page.waitForTimeout(200);
          const m = await p.ev<any>("window.__involve.viewer.chosenMark");
          expect(m.under.colour, `${theme} ${where}: measured on the cable's scene colour`).toBe(colours[j]);
          const sel: LineMark = { colour: m.colour, opacity: m.opacity, chosen: m.chosen };
          expect(sel, `${theme} ${where} ${colours[j]}`).toEqual(cordMarks(pal, m.under.colour, m.under.drawn).selection);
          expect(lineMarkHolds(pal, sel, pal.selection, m.under.colour, m.under.drawn), `${theme} ${where} ${colours[j]}: holds`).toBe(true);
          expect(sel.colour, `${theme} ${where} ${colours[j]}: not the background's paper`).not.toBe(pal.paper);
          // the cord's middle on the canvas: the sleeve, never the background
          const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(",")})`);
          const px = await p.ev<number[]>(`(() => {
            const c = document.querySelector("#view canvas"); const r = c.getBoundingClientRect();
            const o = document.createElement("canvas"); o.width = c.width; o.height = c.height;
            const g = o.getContext("2d"); g.drawImage(c, 0, 0);
            const k = c.width / r.width;
            const d = g.getImageData(Math.round((${at.x} - r.left) * k), Math.round((${at.y} - r.top) * k), 1, 1).data;
            return [d[0], d[1], d[2]];
          })()`);
          const hex = "#" + px.map((v) => v.toString(16).padStart(2, "0")).join("");
          console.log(`${theme} ${where}: the ${colours[j]} cable as a ${m.under.drawn}, its sleeve ${sel.colour} (${sel.chosen}, opacity ${sel.opacity}); the cord's middle drawn ${hex}, ${contrast(hex, pal.background).toFixed(2)}:1 off the background`);
          // opaque, the middle is the sleeve's colour, which stands
          // BOX_MIN_CONTRAST off the background (the paper was once drawn
          // there: 255,255,255 on the light theme's 244,245,247)
          if (sel.opacity === 1) expect(contrast(hex, pal.background), `${theme} ${where} ${colours[j]}`).toBeGreaterThanOrEqual(BOX_MIN_CONTRAST);
          if (where === "close" && theme === "dark") await p.shot(`bw-cable${j}-selected-close`);
          await p.ev(`window.__involve.choose("cable", ${j})`);
          await p.page.waitForTimeout(100);
        }
      }
    }
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the hover names the colour where it names the element: a body, a cable, a spring", async ({ browser }) => {
  const l = await looks(ids.run);
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    const theme = await p.theme();
    const want = expected(l, "tension", false, theme);
    /** The tooltip's text with the pointer at a client point. */
    const tipAt = async (x: number, y: number): Promise<string> => {
      await p.page.mouse.move(x, y);
      await p.page.waitForTimeout(150);
      const t = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
      return t.hidden ? "" : t.text;
    };
    // a cable at the middle of its middle segment (its points' ends are
    // on the bodies' markers)
    for (let j = 0; j < l.cables.length; j++) {
      const pts = await p.ev<number[]>(`Array.from(window.__involve.viewer.current.cables[${j}].points)`);
      const n = pts.length / 3;
      const k = Math.floor((n - 1) / 2);
      const mid = [0, 1, 2].map((i) => (pts[3 * k + i]! + pts[3 * (k + 1) + i]!) / 2);
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(",")})`);
      const text = await tipAt(at.x, at.y);
      expect(text, `${l.cables[j]!.name}'s hover`).toContain(l.cables[j]!.name);
      expect(text).toContain(colourWords(want.cableList[j]!));
    }
    // a spring at its coil's middle
    const drawn = await p.ev<{ name: string; middle: number[] | null }[]>("window.__involve.springs().drawn");
    for (let k = 0; k < drawn.length; k++) {
      const m = drawn[k]!.middle!;
      const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${m.join(",")})`);
      // the coil's middle is on the wire at its radius: look about it
      let text = "";
      for (const [dx, dy] of [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2]] as const) {
        text = await tipAt(at.x + dx, at.y + dy);
        if (text.startsWith(drawn[k]!.name)) break;
      }
      expect(text, `${drawn[k]!.name}'s hover`).toContain(colourWords(want.springList[k]!));
    }
    // a body: its marker (no meshes in the fixture), where no cord or coil is
    const frame = l.bodies.findIndex((b) => !b.color);
    const pos = await p.ev<number[]>(`Array.from(window.__involve.viewer.current.X).slice(${3 * frame}, ${3 * frame + 3})`);
    const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${pos.join(",")})`);
    let text = "";
    search: for (let r = 0; r <= 12; r += 2)
      for (let a = 0; a < 8; a++) {
        text = await tipAt(at.x + r * Math.cos((a * Math.PI) / 4), at.y + r * Math.sin((a * Math.PI) / 4));
        if (text.startsWith(l.bodies[frame]!.name)) break search;
      }
    expect(text, `${l.bodies[frame]!.name}'s hover`).toContain(colourWords(want.bodyList[frame]!));
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the CSV export names a column's element's scene colour after its name, and only where the scene gives one", async ({ browser }) => {
  const l = await looks(ids.run);
  const p = await Page.make(browser);
  try {
    await p.open(ids.run);
    // the read-out table: the moving body's travel and speed
    let t = await p.ev<{ text: string } | null>(`window.__involve.table("readout")`);
    let head = parseCsv(t!.text)[0]!;
    const weight = l.bodies.find((b) => b.color && head.some((h) => h.startsWith(`${b.name} `)));
    expect(weight, `a coloured moving body among ${head.join(" | ")}`).toBeDefined();
    expect(head.filter((h) => h.startsWith(`${weight!.name} (${weight!.color}): `)).length).toBeGreaterThanOrEqual(2);
    // with a coloured spring and an uncoloured one selected, each its own way
    for (const [k, s] of l.springs.entries()) {
      await p.ev(`window.__involve.choose("spring", ${k})`);
      await p.page.waitForTimeout(150);
      t = await p.ev(`window.__involve.table("readout")`);
      head = parseCsv(t!.text)[0]!;
      const force = head.find((h) => h.includes("spring force"));
      expect(force, head.join(" | ")).toBeDefined();
      expect(force!.startsWith(s.color ? `${s.name} (${s.color}): ` : `${s.name}: `), force).toBe(true);
    }
    // a cable selected: its tension column, coloured or not
    for (const [j, cb] of l.cables.entries()) {
      await p.ev(`window.__involve.choose("cable", ${j})`);
      await p.page.waitForTimeout(150);
      t = await p.ev(`window.__involve.table("readout")`);
      head = parseCsv(t!.text)[0]!;
      const tension = head.find((h) => h.includes("tension"));
      expect(tension, head.join(" | ")).toBeDefined();
      expect(tension!.startsWith(cb.color ? `${cb.name} (${cb.color}): ` : `${cb.name}: `), tension).toBe(true);
    }
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("a scene alone draws its cables in their colours whatever the menu says", async ({ browser }) => {
  const l = await looks(ids.scene);
  const p = await Page.make(browser);
  try {
    await p.open(ids.scene);
    const theme = await p.theme();
    for (const by of ["tension", "scene"] as const) {
      await p.ev(`window.__involve.setCableColouring("${by}")`);
      await p.page.waitForTimeout(150);
      const c = await p.colours();
      expect(c.drawn.cables, by).toEqual(l.cables.map((cb) => cb.color ?? PALETTES[theme].route));
      expect(c.drawn.bodies).toEqual(l.bodies.map((b) => b.color ?? b.colour));
      checkRows(c, expected(l, by, true, theme), `a scene alone, the menu at ${by}`);
    }
    expect(await p.page.locator("#legend").textContent()).toContain("routes as laid");
    await showView(p.page, "bodies");
    await p.shot("scene-alone");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});

test("at 360 px: the column's swatches and the View's menu, both themes", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 360, height: 740 }, isMobile: true, hasTouch: true });
  try {
    await p.open(ids.run);
    await showView(p.page, "bodies", true);
    await p.page.waitForTimeout(300);
    await p.shot("narrow-column");
    await showView(p.page, "controls", true);
    await p.page.waitForTimeout(300);
    // the menu shares the edges' row, whole on it
    const row = await p.ev<{ menu: number[]; row: number[]; edges: number[] }>(`(() => {
      const b = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; };
      const m = document.querySelector("#cableColours");
      return { menu: b(m), row: b(m.closest(".row")), edges: b(document.querySelector("#edges")) };
    })()`);
    expect(row.menu[2]!, "the menu inside its row").toBeLessThanOrEqual(row.row[2]! + 0.5);
    expect(row.menu[1]!, "on the edges' line").toBeLessThan(row.edges[3]!);
    await p.shot("narrow-view");
    expect(p.errors, p.errors.join("\n")).toEqual([]);
  } finally {
    await p.close();
  }
});
