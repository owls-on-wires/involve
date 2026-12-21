// The workbench shell (rung M.1, 1.2.0; the work list's items 1 and 1a):
// the owner's rule that nothing but the user's own view controls moves the
// 3-D view, and that no text is written down the screen.
//
// 1. The no-shift test (item 1's): at 1400 x 860, 1000 x 700 and 360 x 740,
//    in both themes, every view of the activity bar opened, switched and
//    closed, every section of every view folded and unfolded, the column's
//    sash dragged, the plot strip shown and gone, an event chosen (its
//    line), a body chosen (the read-out) and let go, the status line and the
//    tooltip shown, the export section shown, a picture made, the loop and
//    the pin (rung M.3) set and let go, a body's popup (rung L.3) brought
//    up from the hook and by a click in the view, its slider moved and
//    closed by Escape, a cable's popup (rung L.4) brought up as from its
//    row, its box unticked and ticked and closed by Escape, the cables'
//    colouring switched to
//    the scene's and back (rung F.9), the mouse's scheme switched in
//    Settings and back (rung B.3; the whole test run with each scheme
//    chosen): after each, the canvas's size, the camera's pose and
//    projection to the float, and the picture itself to the pixel, are as
//    they were.  The picture is the canvas's own pixels, under every panel:
//    a panel that lies over the view changes none of them.  (A body chosen
//    or hovered is marked in the picture by design: there the canvas and
//    the camera are held, not the pixels.)
// 2. No vertical text: in every view, every element holding text reads
//    horizontal - its writing-mode, and no rotation in its transform or any
//    of its ancestors'.
//
// 3. The home view in a served folder at 1000 x 700 (round 4: the capstan's
//    weights lay under the info panel): fitted into what the open column
//    and the run's card leave, and left there when the column closes.
// 4. The activity bar first in the Tab order, its icons operated by Enter
//    and Space, the arrows between them; then the column, the 3-D view,
//    the player.
// 5. The mesh detail changed with the View column open (M.1's
//    verification: a reload of the meshes framed the model again into the
//    free part beside the column): by the View's menu, by the Settings'
//    default and by Settings' reset-all, canvas and camera held to the
//    float.  On the reference sample r4, whose meshes offer three levels
//    (the fixtures here offer one); the picture differs by design, the
//    meshes being new.  And a level picked while the opening's meshes
//    load (the second verification): the run framed on its meshes as a
//    clean open at that level frames it.
// 6. The camera moved by the user's drag, then a level picked whose
//    meshes come after the run's last frame chunk (the third
//    verification: the reload's end paid the stroke's framing under the
//    user's camera): by the View's menu, by the Settings' default and on
//    a run opened again, the root's scale, the centre and the camera held
//    to the float on r4 and mk2_cycle (framing.ts holds the rule).
// 7. The Components panel's Springs section (rung F.5, 1.7.0), on the
//    spring fixture in a root of its own: folded, a row pointed at, a
//    spring hidden and shown, chosen from its row and let go (rung F.8),
//    the panel closed, at each size in both themes, canvas and camera held
//    (and the picture, nothing marked).  Item 1's pass folds the faults
//    run's Springs section ("none") too, and (rung F.8) chooses the last
//    cable and the first body with Components open: at item 1's sizes the
//    faults run's column holds all its rows (it shows 795 of 795 px at
//    1400 x 860, 553 of 553 at 360 x 740: attempt 1's log), so nothing
//    scrolls there; the scrolling is item 8's.
// 8. The column scrolling (rung F.8, attempt 2's verifier: item 1's scroll
//    checks sat behind a condition no size of its met): the faults run at
//    sizes short enough that its Components column scrolls (required, not
//    assumed), in both themes, the column scrolled to its top and the last
//    cable chosen, scrolled to its end and the first body chosen, scrolled
//    to its top and the last cable's own row clicked: the column scrolls
//    to each row (the row in sight, clear of the "more below" cue), the
//    page does not, and the canvas and the camera are held; let go, the
//    picture as it was.
// 9. A twisted run (rung J.7, 1.9.0; ground rule 11, each new surface added
//    to M.1's test): the ladder's stroke (tests/cases/twist_stroke/
//    scene.json) at 1400 x 860, 1000 x 700 and 360 x 740, both themes: the
//    tubes loaded, Components opened, Cables folded and unfolded, the
//    sleeve's row unticked (its tube gone) and ticked, its cord chosen from
//    its row (its tube caged) and let go, the View opened (the legend's
//    stretch scale), its twist and its length plotted and the plot let go,
//    its twist_slack chosen (the event's line, the tube's mark, its frame
//    shown) and every panel closed: the canvas and the camera held to the
//    float, and the picture to the pixel wherever nothing is marked and the
//    frame is the one the test opened.
// 10. A sleeve over runners (rung K.8, 1.10.0; ground rule 11): the
//    ladder's bunch (tests/cases/sleeve_bunch/scene.json, its three
//    sleeves drawn from the solve) at the three sizes, both themes: its
//    tubes and collars loaded, Components opened, the rough sleeve's row
//    unticked (its tubes and collars gone) and ticked, chosen from its row
//    and let go, a runner hovered (its tooltip), its place, friction and
//    normal force plotted and the plot let go, a twist_slack on one of its
//    segments chosen, and every panel closed: held as item 9 holds a run.
// 11. A coupling (rung U.7, 1.12.0; ground rule 11): the ladder's backlash
//    pair (tests/cases/coupling_backlash/scene.json) at the three sizes,
//    both themes: its pitch circles loaded, Components opened, the
//    Couplings section folded and unfolded, its row pointed at, unticked
//    (its circles gone) and ticked, chosen from its row and let go, its
//    lines hovered (its tooltip), its torque, d and loss plotted and the
//    plot let go, its coupling_band chosen (its dot where the teeth mesh)
//    and every panel closed: held as item 9 holds a run.  Item 1's pass
//    folds the faults run's Couplings section ("none") with every other.
// 12. A pin (rung W.7, 1.13.0; ground rule 11): the ladder's parallelogram
//    driven through its flat pose (support.ts parallelogramThrough, its
//    loop_singular) at the three sizes, both themes: its pin loaded,
//    Components opened, the Pins section folded and unfolded, its row
//    pointed at, unticked (its pin gone) and ticked, chosen from its row
//    and let go, its pin hovered (its tooltip), its two reaction
//    components plotted and the plot let go, its loop_singular chosen (its
//    dot at the pin) and every panel closed: held as item 9 holds a run.
//    Item 1's pass folds the faults run's Pins section ("none") with every
//    other.
// 13. A screw and a joint spring (rung X.7, 1.14.0; ground rule 11): the
//    ladder's lead screw (tests/cases/screw_lift/scene.json) and its
//    torsion lid laid at its rest with a travel it passes (its
//    spring_travel) at the three sizes, both themes: the pitch line and the
//    coil loaded, Components opened, the screw's body row pointed at,
//    unticked (its pitch line gone) and ticked, chosen from its row and
//    let go, its pitch line hovered (its tooltip), its turn and torque
//    plotted and the plot let go; the Springs section folded and unfolded,
//    the joint spring's row pointed at, unticked (its coil gone) and
//    ticked, chosen from its row and let go, its coil hovered, its moment
//    and q plotted and the plot let go, its spring_travel chosen (its dot
//    at the coil) and every panel closed: held as item 9 holds a run.
// 14. A contact (rung Y.8, 1.15.0; ground rule 11): the ladder's latch
//    (tests/cases/contact_latch/scene.json, its bar's nose held on the
//    hook's tooth from its first frame) at the three sizes, both themes:
//    its mark loaded, Components opened, the Contacts section folded and
//    unfolded, its row pointed at, unticked (its mark gone) and ticked,
//    chosen from its row and let go, its mark hovered (its tooltip), its
//    normal force plotted and the plot let go, its contact_close chosen
//    (its dot at the contact's point) and every panel closed: held as item
//    9 holds a run.

// 15. A law (rung Z.7, 1.16.0; ground rule 11): the ladder's ratchet
//    (tests/cases/ratchet_clicks/scene.json, its pawl riding the wheel's
//    sawtooth and clicking over each tooth) at the three sizes, both
//    themes: its profile and follower's point loaded, Components opened,
//    the Laws section folded and unfolded, its row pointed at, unticked
//    (its profile gone) and ticked, chosen from its row and let go, its
//    follower's point hovered (its tooltip), its force, gap and friction
//    plotted and the plot let go, its law_close chosen (its dot at the
//    follower's point) and every panel closed: held as item 9 holds a run.
// 16. A run's joints' reactions (rung AA.7, 1.17.0; ground rule 11): the
//    ladder's two-link chain (tests/cases/chain_reactions/scene.json,
//    its links hung from two cords) at the three sizes, both themes: its
//    reactions' series read (every body named), Components opened and
//    closed, each link hovered (its tooltip naming its joint's reaction),
//    each body's reaction force and moment plotted and the plot let go,
//    the View opened with its Export section (the read-out table, every
//    body's reaction among its columns) and every panel closed: held as
//    item 9 holds a run.
// 17. A belt (rung AB.7, 1.18.0; ground rule 11): the ladder's belt_slip
//    (tests/cases/belt_slip/scene.json, two closed cords over two
//    pulleys each, one slipping) at the three sizes, both themes: its
//    belts laid closed (each rope's first and last points one), Components
//    opened, the Cables section folded and unfolded, the slipping belt's
//    row pointed at, unticked (its line gone) and ticked, chosen from its
//    row and let go, its closing span hovered (its tooltip naming the span
//    by its two nodes), its tension plotted and the plot let go, its
//    route_slip chosen (its dot at the pulley) and every panel closed:
//    held as item 9 holds a run.
// 18. A joint of more than one coordinate (rung AC.9, 1.19.0; ground rule
//    11): the ladder's gimbal (tests/cases/gimbal/scene.json, a
//    universal driven on its two angles) at the three sizes, both themes:
//    its cross drawn, Components opened, its body's row pointed at,
//    unticked (its cross gone) and ticked, chosen from its row and let go,
//    its cross hovered (its tooltip listing both coordinates, their rates
//    and drives), each coordinate, its rate and its drive plotted and the
//    plot let go, and every panel closed: held as item 9 holds a run.
// 19. A force law (rung AD.7, 1.20.0; ground rule 11): the ladder's
//    bumper_settle (tests/cases/bumper_settle/scene.json, a part
//    dropped onto a bumper, resting on it) at the three sizes, both themes:
//    its pad drawn, Components opened, its Force laws section folded and
//    unfolded, its row pointed at, unticked (its pad gone) and ticked,
//    chosen from its row and let go, its glyph hovered (its tooltip), its
//    force and length plotted and the plot let go, its bumper_strike chosen
//    (its dot), and every panel closed: held as item 15 holds a law.
// 20. A stop (rung AH.1, 1.23.0; ground rule 11): the ladder's
//    magnet_latch (tests/cases/magnet_latch/scene.json, a door held on
//    its frame's seat by a magnet and a stop) at the three sizes, both
//    themes: its blocks drawn, Components opened, its Stops section folded
//    and unfolded, its row pointed at, unticked (its blocks gone) and
//    ticked, chosen from its row and let go, a block hovered (its tooltip,
//    closed with its stop_force), its force plotted and the plot let go,
//    and every panel closed: held as item 19 holds a force law.
// 21. The turning parts (rung AH.5, 1.23.0; ground rule 11): the fixture
//    fixtures/turning.json (every display field of item 3: gears with
//    teeth and a face width, a sheave's width, a drum's barrel, a thread's
//    diameter, a pin's and a slot's) at the three sizes, both themes, from
//    its home view: each drawn, Components opened, its Couplings and Pins
//    sections folded and unfolded, the gears' row and the slot's row each
//    pointed at, unticked (its lines gone) and ticked, chosen from its row
//    and let go, the sheave's body's row pointed at and chosen and let go,
//    the gears, the slot and the thread each hovered (its tooltip naming
//    its fields), the gears' torque plotted and the plot let go, and every
//    panel closed: held as item 20 holds a stop.
// 22. The run's own home view whatever order its events come in (rung
//    AH.5, AH.2's note 3): docs/examples/13-sheath-core at 1400 x 900
//    opened as it comes and with the events' line shown from the page's
//    first moment (as if its events came before its meshes and stroke):
//    the free area the framing used, the camera and the canvas's pixels
//    the same.  Before, the line's 27 px were fitted under or not by the
//    race, and the example opened at one of two framings 13 px apart.
// 23. The showing fixture (rung AH.6, 1.23.0; ground rule 11):
//    fixtures/showing.json's fields on docs/examples' 17-latch (its stop's
//    depth and colour, its contact's colour), 20-belt (its belt's width, a
//    band) and 22-lid (its force laws' sizes and colours) at the three
//    sizes, both themes, each from its home view at a frame of its run:
//    each drawn from its fields, Components opened, each shown part's row
//    pointed at, unticked (its drawing gone) and ticked, chosen from its
//    row and let go, each hovered where it is drawn (its tooltip naming its
//    fields or its colour), one of its quantities plotted and let go, and
//    every panel closed: held as item 21 holds the turning parts.
// 24. The Components panel's choices (rung AH.7, 1.23.0; ground rule 11):
//    the showing fixture's 17-latch at the three sizes, both themes, from
//    its home view at its contact's largest force: Components opened, a
//    colour chosen for the session on the stop's row and on a body's row
//    (the picture changes, by design; the canvas and the camera held), the
//    reset at Components' head (the picture as it was), Settings opened,
//    "Parts drawn" switched to "As the rule sizes" (the stop's block drawn
//    at the rule's depth: canvas and camera held) and back (the picture as
//    it was), and every panel closed: held as item 23 holds the showing
//    fixture.
// 25. The bodies drawn as their shapes (rung AH.9, 1.23.0; ground rule
//    11): the shapes fixture (fixtures/shapes.json: a beam, a sheave, a car
//    and a counterweight, each a box or a cylinder, no mesh file) at the
//    three sizes, both themes, from its home view half the run in: each
//    drawn as its shape, Components opened, each body's row pointed at,
//    unticked (its shape gone) and ticked, chosen from its row and let go,
//    each shape hovered at its middle (its tooltip naming its shape), the
//    car's travel plotted and the plot let go, and every panel closed:
//    held as item 21 holds the turning parts.
// 26. The View's Symbols section (rung AN.8, 2.0.0's item 4; ground rule
//    11, each new panel added to M.1's test): docs/examples' 17-latch as
//    it is (its stop between two meshed bodies, no `draw` given) at the
//    three sizes, both themes, from its home view a third of the run in:
//    its stop listed and its blocks not drawn (the default on a part),
//    View opened, the Symbols section folded at start, unfolded, folded and
//    unfolded, the stops'
//    switch set to "all drawn" (both blocks drawn: the picture changes, by
//    design, the canvas and the camera held), to "none drawn" and back to
//    "as the scene says" (the picture as it was), and every panel closed;
//    then the ladder's magnet_latch (a box frame and a box door) as it is:
//    its stop's blocks drawn by the default on bodies without a mesh, the
//    picture taken as the legibility record.
// 27. The sizes from the scene (rung AN.10, 2.0.0's item 4; ground rule 11,
//    each new drawing added to M.1's test): fixtures/sizes.json, a scene
//    alone of every size (a coupling of each kind at its place, a slot, a
//    law, a damper and a contact, each given its size) at 1400 x 860 and
//    360 x 740, both themes, from its home view: a coupling chosen (its
//    card naming each size the scene's or the rule's) and let go, the
//    belt's span hovered (its tooltip naming its sizes) and left, the View
//    opened, Symbols unfolded, the couplings' switch set to "none drawn"
//    (every coupling gone: the picture changes, by design, the canvas and
//    the camera held), to "all drawn" and back to "as the scene says", the
//    View closed (the picture as it was).
// 28. The loads drawn and a modelled drum's barrel (rung AN.11, 2.0.0's
//    item 4; ground rule 11, each new drawing and panel added to M.1's
//    test): fixtures/loads.json, a scene alone (a weight on a meshed drum
//    whose node says `draw: true`, a load on each) at 1400 x 860 and
//    360 x 740, both themes, from its home view: both arrows drawn, each
//    its force's share of the largest load times the scale, the drum's
//    barrel drawn on its mesh at the scene's length; the drum's arrow
//    hovered (its tooltip naming its force and share, its row marked) and
//    left (the picture as it was); the Components view opened, the Loads
//    section's first row hovered (its arrow marked), its box cleared (the
//    arrow gone: the picture changes, by design, the canvas and the camera
//    held) and set again; the View's loads switch set to "none drawn" and
//    back; every panel closed (the picture as it was).
//
// The root holds the shipped faults example (its events), the relay and
// the capstan fixtures, each run by the suite into a folder of its own, so
// the Files view has a tree.  Screenshots go to out/e2e/shell/ and are
// looked at.
import { test, expect, type Browser, type BrowserContext, type BrowserContextOptions, type Page as PwPage } from "@playwright/test";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BINARY, OUT, REPO, SAMPLE_ROOT, TURNING, eventRowOverflow, exampleServed, parallelogramThrough, sampleId, samplesPresent, shapesServed, showingServed, startServer, type Server, shoot, turningServed, shippedScene } from "./support";

const SHOTS = path.join(OUT, "shell");
/** In a `[name, from]` list, `from` is a fixtures folder, or null for a
 *  shipped scene packed from its source (support.ts `shippedScene`). */
const SHIPPED = null;
const FIX = path.join(REPO, "ui", "e2e", "fixtures");
const FAULTS = "0/faults/faults.isim";
const RELAY = "0/relay/relay.isim";
const CAPSTAN = "0/capstan/capstan.isim";

let server: Server;
let tmp: string;

test.describe.configure({ mode: "serial" });

test.beforeAll(async () => {
  test.skip(!fs.existsSync(BINARY), `no binary at ${BINARY}`);
  test.skip(!process.env.CHROMIUM_PATH, "CHROMIUM_PATH unset: run inside the workspace's nix-shell");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-"));
  for (const [n, from] of [["faults", SHIPPED], ["relay", FIX], ["capstan", FIX]] as const) {
    const dir = path.join(tmp, n);
    fs.mkdirSync(dir, { recursive: true });
    fs.copyFileSync(from === SHIPPED ? shippedScene(n) : path.join(from, `${n}.iscene`), path.join(dir, `${n}.iscene`));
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
  async open(id: string, frame = 0): Promise<any> {
    await this.page.goto(`${server.url}?run=${encodeURIComponent(id)}&frame=${frame}`);
    await this.page.waitForFunction(
      "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()",
      undefined,
      { timeout: 300_000 },
    );
    await this.page.waitForTimeout(350);
    const s = await this.state();
    expect(s.error).toBeNull();
    return s;
  }
  state(): Promise<any> {
    return this.page.evaluate("window.__involve.state()");
  }
  ev<T = any>(js: string): Promise<T> {
    return this.page.evaluate(js) as Promise<T>;
  }
  frames(): Promise<void> {
    return this.page.evaluate(() => new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
  }
  shot(name: string): Promise<Buffer> {
    return shoot(this.page, path.join(SHOTS, `${name}.png`));
  }
  close(): Promise<void> {
    return this.ctx.close();
  }
}

/** What must not move: the canvas (its drawing buffer and its box on the
 *  page), the camera (pose and projection, the view offset in it), and the
 *  picture's pixels (FNV-1a over the canvas's RGBA, read through a 2-D
 *  canvas: the WebGL buffer is preserved, viewer.ts). */
interface Still {
  canvas: number[];
  camera: number[];
  pixels: string;
}

async function still(p: Page): Promise<Still> {
  // a layout change lands in the next frames: two of them, and the
  // camera's damping given time to rest (nothing moved it, so nothing to
  // damp; the wait is so a fault that does move it is seen)
  await p.frames();
  await p.page.waitForTimeout(120);
  await p.frames();
  return p.ev<Still>(`(() => {
    const c = document.querySelector("#view canvas");
    const r = c.getBoundingClientRect();
    const v = window.__involve.viewer;
    const cam = v.camera;
    cam.updateMatrixWorld();
    const o = document.createElement("canvas");
    o.width = c.width; o.height = c.height;
    const g = o.getContext("2d");
    g.drawImage(c, 0, 0);
    const d = g.getImageData(0, 0, o.width, o.height).data;
    let h = 0x811c9dc5;
    for (let i = 0; i < d.length; i++) { h ^= d[i]; h = Math.imul(h, 0x01000193) >>> 0; }
    return {
      canvas: [c.width, c.height, r.left, r.top, r.width, r.height],
      camera: [...cam.position.toArray(), ...v.controls.target.toArray(), ...cam.quaternion.toArray(), ...cam.projectionMatrix.elements, cam.zoom, cam.fov],
      pixels: h.toString(16) + ":" + d.length,
    };
  })()`);
}

function same(label: string, a: Still, b: Still, pixels = true): void {
  expect(b.canvas, `${label}: the canvas`).toEqual(a.canvas);
  expect(b.camera, `${label}: the camera`).toEqual(a.camera);
  if (pixels) expect(b.pixels, `${label}: the picture`).toBe(a.pixels);
}

/** The activity bar's views, as the test hook names them. */
const VIEWS = ["files", "bodies", "controls", "settings"] as const;

/** Every foldable section header in the open column (the shell's), by a
 *  selector the page can click; none in an app without them. */
async function sectionHeads(p: Page): Promise<string[]> {
  return p.ev<string[]>(`[...document.querySelectorAll("#column .pane:not([hidden]) .section-head")].filter((e) => e.offsetParent !== null).map((e) => "#" + e.id)`);
}

/** Every element showing text (a text node of its own that is not blank),
 *  with its writing-mode not horizontal or a rotation in its transform or
 *  an ancestor's: a description of each, empty when all read across. */
async function verticalText(p: Page): Promise<string[]> {
  return p.ev<string[]>(`(() => {
    const out = [];
    const rot = (m) => {
      if (!m || m === "none") return 0;
      const v = /matrix\\(([^)]+)\\)/.exec(m) || /matrix3d\\(([^)]+)\\)/.exec(m);
      if (!v) return 0;
      const n = v[1].split(",").map(Number);
      return Math.atan2(n[1], n[0]);
    };
    for (const e of document.querySelectorAll("body *")) {
      if (!(e instanceof HTMLElement) && !(e instanceof SVGTextElement)) continue;
      const own = [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim() !== "");
      if (!own) continue;
      const r = e.getBoundingClientRect();
      if (!r.width || !r.height) continue;
      const cs = getComputedStyle(e);
      if (cs.visibility === "hidden") continue;
      if (cs.writingMode !== "horizontal-tb") { out.push((e.id || String(e.className) || e.tagName) + ": writing-mode " + cs.writingMode); continue; }
      let a = 0;
      for (let x = e; x && x !== document.documentElement; x = x.parentElement) a += rot(getComputedStyle(x).transform);
      if (Math.abs(a) > 1e-3) out.push((e.id || String(e.className) || e.tagName) + ": turned " + (a * 180 / Math.PI).toFixed(1) + " deg");
    }
    return out;
  })()`);
}

// Rung B.3: with each of the mouse's schemes (Settings, keys.ts's table),
// and the scheme switched in Settings among the changes held.
for (const mouse of ["involve", "fusion"] as const) {
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still while the panels change, ${w} x ${h}, ${scheme}, ${mouse}'s mouse`, async ({ browser }) => {
      test.setTimeout(600_000);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        await p.open(FAULTS, 0);
        // the scheme chosen before the picture is taken (a stored setting,
        // as a returning user's)
        await p.ev(`window.__involve.setSetting("mouse", ${JSON.stringify(mouse)})`);
        await p.page.waitForFunction("document.querySelectorAll('#eventList .event-item').length > 0", undefined, { timeout: 60_000 });
        // every view closed to start from (whatever the page opened with)
        for (const id of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[id]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
        }
        const base = await still(p);
        const label = `${w} x ${h} ${scheme}`;
        await p.shot(`noshift_${w}_${scheme}_${mouse}_closed`);
        const vertical: string[] = [];
        // each view opened, its sections folded and unfolded, switched to
        // the next, and closed
        for (const id of VIEWS) {
          await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
          same(`${label}: ${id} opened`, base, await still(p));
          vertical.push(...(await verticalText(p)).map((x) => `${id}: ${x}`));
          await p.shot(`noshift_${w}_${scheme}_${mouse}_${id}`);
          for (const head of await sectionHeads(p)) {
            // the pointer put back on the head it clicked before each picture
            // (rung AH.1): a head below the column's fold is scrolled into
            // view by the click, and folding it clamps the column's scroll,
            // moving the head from under the pointer (measured at 1000 x
            // 700 on the faults run, its Stops the first last section with
            // rows: the head at 717 px in a 700 px window, scrolled 65 px,
            // clamped to 39 on folding, the head 26 px lower), so the
            // unfold left the pointer on the first stop's row, whose hover
            // marks the stop in the view (the peer's rule, as a spring's
            // row marks its coil): the canvas and the camera held, the
            // picture not, for a reason that is not the view moving
            await p.page.click(head);
            await p.page.hover(head);
            same(`${label}: ${id} ${head} folded`, base, await still(p));
            await p.page.click(head);
            await p.page.hover(head);
            same(`${label}: ${id} ${head} unfolded`, base, await still(p));
          }
        }
        for (const id of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[id]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
          same(`${label}: ${id} closed`, base, await still(p));
        }
        // the mouse's scheme switched in Settings and back (rung B.3): the
        // buttons change, never the camera or the picture
        await p.ev(`window.__involve.togglePanel("settings")`);
        const other = mouse === "involve" ? "fusion" : "involve";
        await p.page.selectOption("#set-mouse", other);
        same(`${label}: the mouse's scheme switched`, base, await still(p));
        await p.page.selectOption("#set-mouse", mouse);
        same(`${label}: the mouse's scheme switched back`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("settings")`);
        same(`${label}: settings closed again`, base, await still(p));
        // the column's sash dragged wider and back (the shell's only)
        await p.ev(`window.__involve.togglePanel("files")`);
        const sash = await p.page.locator("#sash").boundingBox().catch(() => null);
        if (sash && sash.width > 0) {
          await p.page.mouse.move(sash.x + sash.width / 2, sash.y + sash.height / 2);
          await p.page.mouse.down();
          await p.page.mouse.move(sash.x + 80, sash.y + sash.height / 2, { steps: 4 });
          await p.page.mouse.up();
          same(`${label}: the sash dragged`, base, await still(p));
          await p.page.dblclick("#sash");
          same(`${label}: the sash reset`, base, await still(p));
        }
        await p.ev(`window.__involve.togglePanel("files")`);
        same(`${label}: files closed again`, base, await still(p));
        // the plot strip shown and gone
        const q = await p.ev<string>("[...document.querySelector('#plotQuantity').options].find((o) => o.value)?.value ?? ''");
        expect(q, "a quantity to plot").not.toBe("");
        await p.page.selectOption("#plotQuantity", q);
        same(`${label}: the plot shown`, base, await still(p));
        await p.shot(`noshift_${w}_${scheme}_${mouse}_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot gone`, base, await still(p));
        // the status line shown and gone (the files' refresh failing)
        await p.page.route("**/api/runs*", (r) => r.abort("connectionrefused"));
        await p.ev("window.__involve.refreshTree()");
        await p.page.waitForFunction("!document.getElementById('status').hidden");
        same(`${label}: the status line shown`, base, await still(p));
        await p.page.unroute("**/api/runs*");
        await p.ev("window.__involve.status(null)");
        same(`${label}: the status line gone`, base, await still(p));
        // an event chosen: the frame changes (the user asked), so the
        // picture is taken again after it; then its line, kept while the
        // run has events, and the note in it, change nothing more
        await p.ev("window.__involve.seek(5)");
        await p.page.waitForFunction("window.__involve.state().frame === 5");
        const at5 = await still(p);
        await p.ev(`window.__involve.togglePanel("controls")`);
        const ev = p.page.locator("#eventList .event-item").first();
        await ev.scrollIntoViewIfNeeded();
        await ev.click();
        await p.page.waitForFunction("!document.getElementById('eventNote').hidden");
        const atEvent = await still(p);
        same(`${label}: an event chosen (the canvas)`, at5, atEvent, false);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: the View closed with an event chosen`, atEvent, await still(p));
        await p.shot(`noshift_${w}_${scheme}_${mouse}_event`);
        // a body chosen and let go: the read-out over the view (the body
        // is marked in the picture by design: canvas and camera held)
        await p.ev("window.__involve.select(1)");
        await p.page.waitForFunction("!document.getElementById('readout').hidden");
        // rung L.3: its popup up beside its box (a panel over the view)
        expect((await p.ev<any>("window.__involve.popup()")).open, `${label}: the body's popup up`).toBe(true);
        same(`${label}: a body chosen, its popup up`, atEvent, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_${mouse}_readout`);
        await p.ev("window.__involve.select(null)");
        expect((await p.ev<any>("window.__involve.popup()")).open, `${label}: the popup gone`).toBe(false);
        same(`${label}: the body let go`, atEvent, await still(p));
        // rung L.3: a body clicked in the view, its popup beside the
        // pointer, its slider moved (the body faded: the picture differs by
        // design, canvas and camera held), Escape: gone, the picture as it
        // was once the body is opaque again and the pointer off it
        const bodyAt = await p.ev<{ x: number; y: number } | null>(`(() => {
          const c = document.querySelector("#view canvas").getBoundingClientRect(), mx = (c.left + c.right) / 2, my = (c.top + c.bottom) / 2;
          let best = null, d = Infinity;
          const try_ = (x, y) => {
            if (document.elementFromPoint(x, y) !== document.querySelector("#view canvas")) return;
            const k = window.__involve.pickAt(x, y).chooses;
            if (!k || k.kind !== "body") return;
            const e = Math.hypot(x - mx, y - my);
            if (e < d) { d = e; best = { x, y }; }
          };
          // each body's centre of mass at the frame shown, then a 4-px grid
          // (the faults run at 360 px is small: a 12-px grid met no body)
          const X = window.__involve.viewer.current.X;
          for (let i = 0; 3 * i + 2 < X.length; i++) { const q = window.__involve.toClient(X[3 * i], X[3 * i + 1], X[3 * i + 2]); try_(Math.round(q.x), Math.round(q.y)); }
          if (!best) for (let y = c.top + 2; y < c.bottom - 2; y += 4) for (let x = c.left + 2; x < c.right - 2; x += 4) try_(x, y);
          return best;
        })()`);
        expect(bodyAt, `${label}: a body to click in the view`).not.toBeNull();
        await p.page.mouse.click(bodyAt!.x, bodyAt!.y);
        const pop = await p.ev<any>("window.__involve.popup()");
        expect(pop.open && pop.seen && pop.anchor === "point", `${label}: the popup beside the pointer`).toBe(true);
        same(`${label}: a body clicked, its popup up`, atEvent, await still(p), false);
        await p.page.locator("#popupOpacity").fill("0.5");
        same(`${label}: the popup's slider moved`, atEvent, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_${mouse}_popup`);
        await p.page.locator("#popupOpacity").fill("1");
        await p.page.keyboard.press("Escape");
        expect((await p.ev<any>("window.__involve.popup()")).open, `${label}: Escape: the popup gone`).toBe(false);
        await p.page.mouse.move(2, h - 2);
        same(`${label}: the popup gone`, atEvent, await still(p));
        // rung F.8: with the Components view open, the last cable chosen
        // (as a click in the view or on its row chooses it) and then the
        // first body: the page and the 3-D view do not move (canvas and
        // camera held; the pixels changed by design while a mark is
        // drawn); let go, the picture as it was.  At these sizes the
        // column holds every row, so it does not scroll: item 8 holds the
        // column scrolling, at sizes where it must
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, atEvent, await still(p));
        const col = await p.ev<{ client: number; scroll: number }>("(() => { const b = document.getElementById('components'); return { client: b.clientHeight, scroll: b.scrollHeight }; })()");
        // whether a row is whole inside the column's box (page px)
        const inSight = (row: string): Promise<boolean> =>
          p.ev<boolean>(`(() => { const b = document.getElementById('components').getBoundingClientRect(); const r = document.querySelector(${JSON.stringify(row)}).getBoundingClientRect(); return r.top >= b.top - 0.5 && r.bottom <= b.bottom + 0.5; })()`);
        await p.ev("document.getElementById('components').scrollTop = 0");
        const lastCable = (await p.ev<number>("document.querySelectorAll('#cableList .component-item').length")) - 1;
        const cableRow = `#cableList .component-item:nth-child(${lastCable + 1})`;
        const cableSeen = await inSight(cableRow);
        await p.ev(`window.__involve.choose("cable", ${lastCable})`);
        const toCable = (await p.ev<any>("window.__involve.selection()")).scroll as number;
        expect(await inSight(cableRow), `${label}: the last cable's row in sight`).toBe(true);
        same(`${label}: a cable chosen, the column scrolled to its row`, atEvent, await still(p), false);
        await p.ev("document.getElementById('components').scrollTop = 1e6");
        const bodyRow = "#bodyList .component-item:nth-child(1)";
        const bodySeen = await inSight(bodyRow);
        const fromBottom = await p.ev<number>("document.getElementById('components').scrollTop");
        await p.ev(`window.__involve.choose("body", 0)`);
        const toBody = (await p.ev<any>("window.__involve.selection()")).scroll as number;
        same(`${label}: a body chosen, the column scrolled to its row`, atEvent, await still(p), false);
        console.log(`${label}: the column shows ${col.client} of ${col.scroll} px; scrolled to ${toCable} for the last cable (its row ${cableSeen ? "in sight already" : "out of sight"}), to ${toBody} for the first body (from ${fromBottom})`);
        expect(await p.ev<number>("document.scrollingElement.scrollTop"), `${label}: the page not scrolled`).toBe(0);
        // the chosen row is brought into sight, and the column scrolls only
        // when it was out of sight (selection.ts revealScroll); rung W.7:
        // the Pins section made the faults run's column overflow at 360 x
        // 740 with its last cable's row still in sight, where this asked
        // for a scroll whenever the column overflowed at all (item 8 holds
        // the column scrolling at its own sizes)
        expect(await inSight(bodyRow), `${label}: the first body's row in sight`).toBe(true);
        if (bodySeen) expect(toBody, `${label}: the first body in sight, nothing scrolled`).toBe(fromBottom);
        else expect(toBody, `${label}: the column scrolled up to the first body`).toBeLessThan(fromBottom);
        if (cableSeen) expect(toCable, `${label}: the cable's row in sight, nothing scrolled`).toBe(0);
        else expect(toCable, `${label}: the column scrolled down to the cable`).toBeGreaterThan(0);
        if (col.scroll <= col.client + 40) console.log(`${label}: the column holds every row, nothing to scroll (item 8 scrolls it)`);
        await p.shot(`noshift_${w}_${scheme}_${mouse}_chosen_row`);
        await p.ev("window.__involve.choose(null)");
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: the selection let go, Components closed`, atEvent, await still(p));
        // rung L.4: a cable's popup (chosen as from its row: beside the
        // point of its sleeve nearest its box's corner), up over the view,
        // no slider; its box unticked and ticked again (the cord hidden and
        // shown: the pixels differ by design, canvas and camera held);
        // Escape in it: gone, the picture as it was
        await p.ev(`window.__involve.choose("cable", ${lastCable})`);
        const cpop = await p.ev<any>("window.__involve.popup()");
        expect(cpop.open && cpop.seen && cpop.key === `cable:${lastCable}` && cpop.anchor === "box", `${label}: the cable's popup up and seen: ${JSON.stringify(cpop)}`).toBe(true);
        expect(cpop.opacity, `${label}: a cable's popup has no slider`).toBeNull();
        same(`${label}: a cable chosen, its popup up`, atEvent, await still(p), false);
        await p.page.locator("#popupShown").uncheck();
        same(`${label}: the cable hidden by its popup's box`, atEvent, await still(p), false);
        expect((await p.ev<any>("window.__involve.popup()")).seen, `${label}: the popup kept where it was, its cord hidden`).toBe(true);
        await p.page.locator("#popupShown").check();
        same(`${label}: and shown again`, atEvent, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_${mouse}_cable_popup`);
        await p.page.keyboard.press("Escape");
        expect((await p.ev<any>("window.__involve.popup()")).open, `${label}: Escape: the cable's popup gone`).toBe(false);
        await p.page.mouse.move(2, h - 2);
        same(`${label}: the cable's popup gone`, atEvent, await still(p));
        // the tooltip: over a cord's point (canvas and camera held; a body
        // under the pointer is marked)
        const pt = await p.ev<{ x: number; y: number } | null>("window.__involve.cablePoint(0, 1)");
        if (pt) {
          await p.page.mouse.move(pt.x, pt.y);
          await p.page.waitForTimeout(150);
          same(`${label}: the pointer on a cord`, atEvent, await still(p), false);
          await p.page.mouse.move(2, h - 2);
        }
        // rung M.2: the ruler put out, a distance measured (its points and
        // line drawn: canvas and camera held), cleared and put away; the
        // View's Measure section's own buttons
        await p.ev(`window.__involve.togglePanel("controls")`);
        const held = await still(p);
        await p.page.locator("#rulerDistance").scrollIntoViewIfNeeded();
        await p.page.click("#rulerDistance");
        same(`${label}: the ruler on`, held, await still(p));
        const ends = await p.ev<{ x: number; y: number }[]>("[0, 1].map((k) => window.__involve.cablePoint(0, k))");
        for (const e of ends) await p.ev(`window.__involve.rulerClick(${e.x}, ${e.y})`);
        expect((await p.ev<any>("window.__involve.ruler()")).value, `${label}: a distance measured`).toBeGreaterThan(0);
        same(`${label}: a distance measured`, held, await still(p), false);
        await p.page.click("#rulerClear");
        same(`${label}: the measure cleared`, held, await still(p));
        await p.page.click("#rulerDistance");
        same(`${label}: the ruler put away`, held, await still(p));
        // rung F.9: the View's "colour cables by" switched to the scene's
        // colours (the cords redrawn in the route's grey, this run giving
        // none: the picture differs by design, canvas and camera held) and
        // back to tension (the picture as it was)
        await p.page.locator("#cableColours").scrollIntoViewIfNeeded();
        await p.page.selectOption("#cableColours", "scene");
        await p.page.waitForTimeout(100);
        same(`${label}: the cables by the scene's colours`, held, await still(p), false);
        await p.page.selectOption("#cableColours", "tension");
        await p.page.waitForTimeout(100);
        same(`${label}: the cables by tension again`, held, await still(p));
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: the View closed again`, held, await still(p));
        // rung M.3: the export section shown from the View's title and put
        // away; a picture made (the canvas drawn at another size for it and
        // put back: its pixels too are as they were); the loop on and off;
        // a frame pinned (its ghost is drawn in the picture by design:
        // canvas and camera held), its line under the plot, and let go
        await p.ev(`window.__involve.togglePanel("controls")`);
        await p.page.click("#exportToggle");
        await p.page.waitForFunction("!document.getElementById('exportBox').hidden");
        same(`${label}: the export section shown`, held, await still(p));
        vertical.push(...(await verticalText(p)).map((x) => `export: ${x}`));
        await p.shot(`noshift_${w}_${scheme}_${mouse}_export`);
        const pic = await p.ev<{ width: number; height: number } | null>("window.__involve.image(2, true).then((r) => r && { width: r.width, height: r.height })");
        expect(pic, `${label}: a picture made`).not.toBeNull();
        same(`${label}: a picture made`, held, await still(p));
        await p.page.click("#exportToggle");
        same(`${label}: the export section put away`, held, await still(p));
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: the View closed once more`, held, await still(p));
        await p.page.click("#loop");
        expect(await p.ev<boolean>("window.__involve.loop()")).toBe(true);
        same(`${label}: the loop on`, held, await still(p));
        await p.page.click("#loop");
        same(`${label}: the loop off`, held, await still(p));
        await p.page.selectOption("#plotQuantity", q);
        const plotted = await still(p);
        await p.page.click("#pin");
        await p.page.waitForFunction("window.__involve.pin().ghost !== null");
        same(`${label}: a frame pinned`, plotted, await still(p), false);
        await p.ev("window.__involve.seek(20)");
        await p.page.waitForFunction("window.__involve.state().frame === 20 && window.__involve.pin().plotText !== null");
        const pinnedAway = await still(p);
        await p.shot(`noshift_${w}_${scheme}_${mouse}_pinned`);
        await p.page.click("#pin");
        expect((await p.ev<any>("window.__involve.pin()")).frame, `${label}: the pin moved to the frame shown`).toBe(20);
        same(`${label}: the pin moved to the frame shown`, pinnedAway, await still(p), false);
        await p.page.click("#pin");
        await p.page.waitForFunction("window.__involve.pin().ghost === null");
        same(`${label}: the pin let go`, pinnedAway, await still(p), false);
        expect(vertical, "text written down the screen").toEqual([]);
        // the refresh refused above, by the test's own routing
        expect(p.errors.filter((e) => !e.includes("ERR_CONNECTION_REFUSED"))).toEqual([]);
      } finally {
        await p.close();
      }
    });
  }
}
}

// Rung F.5 (1.7.0): the Components panel's Springs section held as item 1
// holds every panel (ground rule 11: each new panel added to M.1's test).
// On the spring fixture (fixtures/spring.json, two springs), run into a
// root of its own, at each size and in both themes: the panel opened, the
// Springs section folded and unfolded, a spring's row pointed at (its coil
// marked: the canvas and the camera held, the pixels changed by design, as
// a body's hover), its box unticked and ticked, and the panel closed: the
// canvas, the camera and, with nothing marked, the picture as they were.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
    // rung F.8: a window short enough that the column scrolls (its rows
    // 210 px, 185 shown: selection.spec.ts's record), so a choice that
    // reveals a row scrolls the column while the view is held
    [1400, 250],
  ] as const) {
    test(`the 3-D view stays still while the Components' springs are folded, pointed at, hidden and shown, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-spring-"));
      fs.copyFileSync(path.join(FIX, "spring.json"), path.join(dir, "scene.json"));
      execFileSync(BINARY, ["run", path.join(dir, "scene.json")], { stdio: "ignore" });
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=0`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        const label = `${w} x ${h} ${scheme}`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        const springs = await p.ev<number>("document.querySelectorAll('#springList .component-item').length");
        expect(springs, "a row a spring").toBe(2);
        await p.page.click("#secSprings");
        same(`${label}: Springs folded`, base, await still(p));
        await p.page.click("#secSprings");
        same(`${label}: Springs unfolded`, base, await still(p));
        await p.page.hover("#springList .component-item:nth-child(1)");
        expect((await p.ev<any>("window.__involve.springMarks()")).marked).toBe(0);
        same(`${label}: a spring's row pointed at`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_springs`);
        await p.page.click("#springList .component-item:nth-child(1) input[type=checkbox]");
        same(`${label}: a spring hidden`, base, await still(p), false);
        await p.page.click("#springList .component-item:nth-child(1) input[type=checkbox]");
        same(`${label}: a spring shown`, base, await still(p), false);
        // rung F.8: with the column scrolled to its top, the last spring
        // chosen (as a click in the view chooses it): its row revealed, the
        // column scrolled to it where it scrolls, the page and the view
        // not (canvas and camera held; the pixels changed by design while
        // its coil is marked); let go by its row
        await p.ev("document.getElementById('components').scrollTop = 0");
        const col = await p.ev<{ client: number; scroll: number }>("(() => { const b = document.getElementById('components'); return { client: b.clientHeight, scroll: b.scrollHeight }; })()");
        // the last spring's row out of sight at the column's top (the "in
        // sight" rule below, the cue's height kept clear)
        const SIGHT = "(() => { const box = document.getElementById('components'); const b = box.getBoundingClientRect(); const r = document.querySelectorAll('#springList .component-item')[1].getBoundingClientRect(); const cue = box.querySelector(':scope > .scroll-more'); const more = box.scrollHeight - (box.scrollTop + box.clientHeight) > 2; const bottom = more && cue ? b.bottom - parseFloat(getComputedStyle(cue).height) : b.bottom; return r.top >= b.top - 0.5 && r.bottom <= bottom + 0.5; })()";
        const hidden = !(await p.ev<boolean>(SIGHT));
        await p.ev("window.__involve.choose('spring', 1)");
        const chosen = await p.ev<any>("window.__involve.selection()");
        expect(chosen.key).toBe("spring:1");
        console.log(`${label}: the column shows ${col.client} of ${col.scroll} px; scrolled to ${chosen.scroll} for the last spring`);
        // at the short size the column must scroll (attempt 2: a check
        // behind a condition never met is no check)
        if (h === 250) expect(col.scroll, `${label}: the column scrolls at this size`).toBeGreaterThan(col.client);
        if (h === 250) expect(hidden, `${label}: the last spring's row out of sight at the column's top`).toBe(true);
        // rung AN.11, attempt 2: the column scrolls to the row where the row
        // was out of sight, and not where it was in sight.  Until AN.11 the
        // condition was "the column scrolls", a proxy for the row being out
        // of sight that the Loads section's head (shown with no rows, as the
        // Stops section's is) broke at 360 x 740: the column a few pixels
        // taller than its box, the last spring's row in sight, nothing to
        // scroll, and rightly nothing scrolled
        if (hidden) expect(chosen.scroll, `${label}: the column scrolled to the row`).toBeGreaterThan(0);
        else expect(chosen.scroll, `${label}: the row in sight, the column not scrolled`).toBe(0);
        // in sight: inside the column's box, and not under its "more below"
        // cue while there is more below (style.css .scroll-more)
        expect(await p.ev<boolean>(SIGHT), `${label}: its row in sight, clear of the "more below" cue`).toBe(true);
        expect(await p.ev<number>("document.scrollingElement.scrollTop"), `${label}: the page not scrolled`).toBe(0);
        same(`${label}: a spring chosen, the column scrolled to its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_springs_chosen`);
        await p.page.click("#springList .component-item:nth-child(2) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        // the pointer off the column's rows (its title): nothing marked
        await p.page.hover("#componentsTitle");
        expect((await p.ev<any>("window.__involve.springMarks()")).marked).toBeNull();
        same(`${label}: the row let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 8 (rung F.8, attempt 2): the column scrolling while a row is
// chosen, on the faults run (eleven bodies, four cords) at sizes where its
// Components column holds more than it shows.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 300],
    [360, 400],
  ] as const) {
    test(`the 3-D view stays still while the Components' column scrolls to a chosen row, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      test.setTimeout(300_000);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        await p.open(FAULTS, 0);
        for (const id of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[id]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
        }
        const label = `${w} x ${h} ${scheme}`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        const col = await p.ev<{ client: number; scroll: number }>("(() => { const b = document.getElementById('components'); return { client: b.clientHeight, scroll: b.scrollHeight }; })()");
        console.log(`${label}: the column shows ${col.client} of ${col.scroll} px`);
        // required: a size where the column does not scroll tests nothing
        // here (the margin: more than a row's height hidden)
        expect(col.scroll, `${label}: the column scrolls at this size`).toBeGreaterThan(col.client + 40);
        const max = col.scroll - col.client;
        const inSight = (sel: string, n: number): Promise<boolean> =>
          p.ev<boolean>(`(() => { const box = document.getElementById('components'); const b = box.getBoundingClientRect(); const r = document.querySelectorAll(${JSON.stringify(sel)})[${n}].getBoundingClientRect(); const cue = box.querySelector(':scope > .scroll-more'); const more = box.scrollHeight - (box.scrollTop + box.clientHeight) > 2; const bottom = more && cue ? b.bottom - parseFloat(getComputedStyle(cue).height) : b.bottom; return r.top >= b.top - 0.5 && r.bottom <= bottom + 0.5; })()`);
        const scrollTop = (): Promise<number> => p.ev<number>("document.getElementById('components').scrollTop");
        const lastCable = (await p.ev<number>("document.querySelectorAll('#cableList .component-item').length")) - 1;
        expect(lastCable, "the faults run's cords").toBeGreaterThan(0);
        // the last cable chosen (as a click in the view chooses it) with the
        // column at its top: scrolled down to its row
        await p.ev("document.getElementById('components').scrollTop = 0");
        await p.ev(`window.__involve.choose("cable", ${lastCable})`);
        const toCable = await scrollTop();
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`cable:${lastCable}`);
        expect(toCable, `${label}: the column scrolled down to the last cable`).toBeGreaterThan(0);
        expect(await inSight("#cableList .component-item", lastCable), `${label}: its row in sight, clear of the cue`).toBe(true);
        expect(await p.ev<number>("document.scrollingElement.scrollTop"), `${label}: the page not scrolled`).toBe(0);
        same(`${label}: the last cable chosen, the column scrolled to its row`, base, await still(p), false);
        await p.shot(`noshift_scroll_${w}x${h}_${scheme}_cable`);
        // the first body chosen with the column at its end: scrolled up
        await p.ev("document.getElementById('components').scrollTop = 1e6");
        const atEnd = await scrollTop();
        expect(atEnd, `${label}: the column at its end`).toBe(max);
        await p.ev(`window.__involve.choose("body", 0)`);
        const toBody = await scrollTop();
        expect(toBody, `${label}: the column scrolled up to the first body`).toBeLessThan(atEnd);
        expect(await inSight("#bodyList .component-item", 0), `${label}: the first body's row in sight`).toBe(true);
        expect(await p.ev<number>("document.scrollingElement.scrollTop"), `${label}: the page not scrolled`).toBe(0);
        same(`${label}: the first body chosen, the column scrolled to its row`, base, await still(p), false);
        // the last cable's own row clicked, the column at its top first
        // (the click brings the row into sight, as a user's scroll would):
        // chosen, the page and the view still
        await p.ev("window.__involve.choose(null)");
        await p.ev("document.getElementById('components').scrollTop = 0");
        await p.page.locator("#cableList .component-name").nth(lastCable).click();
        const byRow = await scrollTop();
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`cable:${lastCable}`);
        expect(byRow, `${label}: the column scrolled to the clicked row`).toBeGreaterThan(0);
        expect(await inSight("#cableList .component-item", lastCable), `${label}: the clicked row in sight, clear of the cue`).toBe(true);
        expect(await p.ev<number>("document.scrollingElement.scrollTop"), `${label}: the page not scrolled`).toBe(0);
        same(`${label}: the last cable chosen by its row`, base, await still(p), false);
        console.log(`${label}: scrolled to ${toCable} for the last cable, from ${atEnd} to ${toBody} for the first body, to ${byRow} for the last cable's row (of ${max})`);
        // let go: the picture as it was
        await p.ev("window.__involve.choose(null)");
        await p.ev("document.activeElement && document.activeElement.blur()");
        await p.page.mouse.move(2, h - 2);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: the selection let go, Components closed`, base, await still(p));
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
      }
    });
  }
}

for (const [w, h, scheme] of [
  [1400, 860, "dark"],
  [360, 740, "light"],
] as const) {
  test(`a mesh detail change keeps the 3-D view, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
    test.skip(!samplesPresent().includes("r4"), "the reference sample r4 not present (reference/ not fetched)");
    test.setTimeout(900_000);
    // a server of its own over the reference samples (the suite's holds
    // the fixtures)
    const own = await startServer([SAMPLE_ROOT]);
    const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
    const label = `${w} x ${h} ${scheme}`;
    const settled = async (): Promise<void> => {
      await p.page.waitForFunction("(() => { const s = window.__involve.state(); return s.ready && s.meshesPending === 0; })()", undefined, { timeout: 600_000 });
    };
    try {
      await p.page.goto(`${own.url}?run=${encodeURIComponent(sampleId("r4"))}&frame=0`);
      await p.page.waitForFunction(
        "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()",
        undefined,
        { timeout: 600_000 },
      );
      expect((await p.state()).error).toBeNull();
      for (const id of VIEWS) {
        const lay = await p.ev<any>("window.__involve.layout()");
        if (lay.panels[id]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
      }
      // the run's own framing, untouched, with the column closed: the case
      // the fault was in (Reset view's button is in the View column; its
      // call, as the button makes it)
      await p.ev("window.__involve.viewer.home()");
      await p.ev(`window.__involve.togglePanel("controls")`);
      const base = await still(p);
      const levels = await p.ev<string[]>("[...document.querySelectorAll('#detail option')].map((o) => o.value)");
      expect(levels.length, "r4 offers several detail levels").toBeGreaterThan(1);
      expect(await p.ev<boolean>("window.__involve.viewer.cameraTouched"), "the camera as the run framed it").toBe(false);
      // by the View's menu, to each level and back
      for (const v of [...levels.slice(1), levels[0]!]) {
        await p.page.selectOption("#detail", v);
        await settled();
        same(`${label}: the View's detail set to ${v}`, base, await still(p), false);
      }
      await p.shot(`detail_${w}_${scheme}_view`);
      // by the Settings' default, and Settings' reset-all
      await p.ev(`window.__involve.togglePanel("settings")`);
      same(`${label}: the Settings opened`, base, await still(p), false);
      await p.page.selectOption("#set-detail", levels[levels.length - 1]!);
      await settled();
      same(`${label}: the Settings' detail default changed`, base, await still(p), false);
      await p.page.click("#settingsReset");
      await settled();
      expect((await p.state()).detail, "reset-all: the full detail").toBe(0);
      same(`${label}: the Settings reset`, base, await still(p), false);
      await p.shot(`detail_${w}_${scheme}_settings`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
      await own.stop();
    }
  });
}

/** How a run is framed: the canvas and the camera (still's), and the fit
 *  itself - the viewer's size, the root's scale and the centre. */
interface Framing extends Still {
  fit: number[];
}

test("a mesh detail change while the run's first meshes load: the run framed as a clean open at that level frames it", async ({ browser }) => {
  // M.1's second verification: the opening load superseded by a detail
  // reload before its meshes were in left the run framed on its bodies'
  // centres and the first frame's cords alone - never on its meshes (on
  // cascade the model ran off the top of the view).  The opening's
  // meshes are held back here (the requests without faces=, the full
  // level) until a coarser level is chosen; the framing that results must
  // be, to the float, a clean open's at that level (the Settings' default
  // set to it).  On r4 and cascade, whose meshes offer several levels.
  const names = samplesPresent().filter((n) => n === "r4" || n === "cascade");
  test.skip(names.length === 0, "the reference samples r4 and cascade not present (reference/ not fetched)");
  test.setTimeout(1_200_000);
  const own = await startServer([SAMPLE_ROOT]);
  // one open of `name`: the opening's meshes held (those `held` says)
  // until `during` has run with the View column open and the frames all
  // in, then let go; the framing once every mesh is in
  const open = async (name: string, stored: string | null, held: (url: string) => boolean, during: (p: Page) => Promise<void>, shot: string): Promise<Framing> => {
    const p = await Page.make(browser, { viewport: { width: 1400, height: 860 }, colorScheme: "dark" });
    try {
      if (stored !== null) await p.ctx.addInitScript((v) => window.localStorage.setItem("involve.settings", v), JSON.stringify({ detail: stored }));
      let release!: () => void;
      const gate = new Promise<void>((r) => (release = r));
      let holding = 0;
      await p.page.route(/\/api\/mesh\?/, async (r) => {
        if (held(r.request().url())) {
          holding++;
          await gate;
        }
        await r.continue();
      });
      await p.page.goto(`${own.url}?run=${encodeURIComponent(sampleId(name))}&frame=0`);
      // the opening load out and a mesh of it held: openRun has filled the
      // detail menu and called loadMeshes (meshesPending alone is set
      // before either, while the first chunk is awaited)
      await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.complete && s.meshesPending > 0 && document.querySelectorAll('#detail option').length > 0)); })()", undefined, { timeout: 600_000 });
      expect((await p.state()).error).toBeNull();
      for (let k = 0; holding === 0 && k < 6000; k++) await p.page.waitForTimeout(50);
      expect(holding, `${shot}: a mesh of the opening load held`).toBeGreaterThan(0);
      // the same column for both opens, at the fit: the View's
      for (const id of VIEWS) {
        const lay = await p.ev<any>("window.__involve.layout()");
        if (lay.panels[id] !== (id === "controls")) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
      }
      await during(p);
      release();
      await p.page.waitForFunction("(() => { const s = window.__involve.state(); return s.ready && s.complete && s.meshesPending === 0; })()", undefined, { timeout: 600_000 });
      const s = await still(p);
      const fit = await p.ev<number[]>("(() => { const v = window.__involve.viewer; return [v.size, ...v.root.scale.toArray(), ...v.centre.toArray()]; })()");
      expect(await p.ev<boolean>("window.__involve.viewer.cameraTouched"), `${shot}: the camera as the run framed it`).toBe(false);
      await p.shot(shot);
      expect(p.errors).toEqual([]);
      return { ...s, fit };
    } finally {
      await p.close();
    }
  };
  try {
    for (const name of names) {
      let level = "";
      const changed = await open(
        name,
        null,
        (u) => !u.includes("faces="),
        async (p) => {
          const levels = await p.ev<string[]>("[...document.querySelectorAll('#detail option')].map((o) => o.value)");
          expect(levels.length, `${name} offers several detail levels`).toBeGreaterThan(1);
          level = levels[1]!;
          // the opening load is out, its meshes not in
          expect((await p.state()).meshesPending, `${name}: the opening's meshes pending`).toBeGreaterThan(0);
          await p.page.selectOption("#detail", level);
          expect((await p.state()).detail).toBe(Number(level));
        },
        `detail_opening_${name}_changed`,
      );
      const clean = await open(name, level, () => true, async () => {}, `detail_opening_${name}_clean`);
      expect(changed.fit, `${name}: the fit (size, scale, centre)`).toEqual(clean.fit);
      same(`${name}: the opening load superseded at level ${level}`, clean, changed, false);
    }
  } finally {
    await own.stop();
  }
});

test("the camera moved by the user, then a detail level whose meshes come after the whole stroke: nothing re-frames the view", async ({ browser }) => {
  // M.1's third verification: the run framed on its meshes, its later
  // frame chunks still out, the user orbits (a real drag), then picks a
  // coarser level; the frames come in while that level's meshes are held,
  // so the stroke's framing was owed when the reload ended - and the
  // reload's end refitted the model (mk2_cycle: the root's scale 242.66 to
  // 90.04, the model a third of its size under the user's own camera).
  // Item 1: once the user has moved the camera, nothing that loads,
  // completes or reloads frames the view.  Three ways in: the View's menu,
  // the Settings' default, and the View's menu on a run opened a second
  // time (its framing debts made afresh).  On r4 and mk2_cycle, whose
  // frames come in several chunks and whose meshes offer several levels.
  const names = fs.existsSync(path.join(SAMPLE_ROOT, "mk2_cycle", "trajectory.npz")) ? [...samplesPresent().filter((n) => n === "r4"), "mk2_cycle"] : samplesPresent().filter((n) => n === "r4");
  test.skip(names.length === 0, "the reference samples r4 and mk2_cycle not present (reference/ not fetched)");
  test.setTimeout(1_800_000);
  const own = await startServer([SAMPLE_ROOT]);
  const fitOf = (p: Page): Promise<number[]> => p.ev<number[]>("(() => { const v = window.__involve.viewer; return [v.size, ...v.root.scale.toArray(), ...v.centre.toArray(), ...v.world.position.toArray()]; })()");
  // the camera at rest after a drag: its damping runs a frame at a time,
  // and SwiftShader draws few of them
  const rest = async (p: Page): Promise<void> => {
    let last = "";
    for (let k = 0; k < 600; k++) {
      await p.frames();
      await p.page.waitForTimeout(100);
      const now = await p.ev<string>("JSON.stringify(window.__involve.viewer.camera.position.toArray())");
      if (now === last) return;
      last = now;
    }
    throw new Error("the camera never came to rest");
  };
  try {
    for (const name of names) {
      for (const way of ["view", "settings", "reopened"] as const) {
        const label = `${name}, ${way}`;
        const p = await Page.make(browser, { viewport: { width: 1400, height: 860 }, colorScheme: "dark" });
        try {
          // the frame chunks after the first, and a level's meshes (faces=),
          // held while `holding`; each gate let go by its own call
          let holding = way !== "reopened";
          let releaseFrames!: () => void;
          let releaseMeshes!: () => void;
          const framesGate = new Promise<void>((r) => (releaseFrames = r));
          const meshGate = new Promise<void>((r) => (releaseMeshes = r));
          let heldFrames = 0;
          let heldMeshes = 0;
          await p.page.route(/\/api\/(frames|turns)\?/, async (r) => {
            if (holding && !/[?&]start=0&/.test(r.request().url())) {
              heldFrames++;
              await framesGate;
            }
            await r.continue();
          });
          await p.page.route(/\/api\/mesh\?/, async (r) => {
            if (holding && r.request().url().includes("faces=")) {
              heldMeshes++;
              await meshGate;
            }
            await r.continue();
          });
          const id = sampleId(name);
          await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=0`);
          const framed = "(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.meshesPending === 0)); })()";
          await p.page.waitForFunction(framed, undefined, { timeout: 600_000 });
          expect((await p.state()).error).toBeNull();
          if (way === "reopened") {
            // the first open let through whole; the run opened again (as the
            // Files tree opens it), its later chunks held this time
            await p.page.waitForFunction("window.__involve.state().complete", undefined, { timeout: 600_000 });
            holding = true;
            await p.ev(`window.__involve.openRun(${JSON.stringify(id)}, 0, "user")`);
            await p.page.waitForFunction(`(() => { const s = window.__involve.state(); return s.run === ${JSON.stringify(id)} && s.ready && s.meshesPending === 0; })()`, undefined, { timeout: 600_000 });
          }
          expect((await p.state()).complete, `${label}: the stroke still out when the run is framed`).toBe(false);
          expect(heldFrames, `${label}: a later chunk held`).toBeGreaterThan(0);
          expect(await p.ev<boolean>("window.__involve.viewer.cameraTouched"), `${label}: the camera as the run framed it`).toBe(false);
          // every column closed, so the drag lands on the canvas
          for (const v of VIEWS) {
            const lay = await p.ev<any>("window.__involve.layout()");
            if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
          }
          const box = (await p.page.locator("#view canvas").boundingBox())!;
          const cx = box.x + box.width * 0.45;
          const cy = box.y + box.height * 0.45;
          await p.page.mouse.move(cx, cy);
          await p.page.mouse.down();
          await p.page.mouse.move(cx + 60, cy + 20, { steps: 8 });
          await p.page.mouse.up();
          await rest(p);
          expect(await p.ev<boolean>("window.__involve.viewer.cameraTouched"), `${label}: the user's drag moved the camera`).toBe(true);
          // the level picked with the column it lives in open
          const column = way === "settings" ? "settings" : "controls";
          await p.ev(`window.__involve.togglePanel(${JSON.stringify(column)})`);
          const levels = await p.ev<string[]>("[...document.querySelectorAll('#detail option')].map((o) => o.value)");
          expect(levels.length, `${name} offers several detail levels`).toBeGreaterThan(1);
          const base = await still(p);
          const baseFit = await fitOf(p);
          await p.page.selectOption(way === "settings" ? "#set-detail" : "#detail", levels[1]!);
          expect((await p.state()).detail, `${label}: the level picked`).toBe(Number(levels[1]));
          for (let k = 0; heldMeshes === 0 && k < 6000; k++) await p.page.waitForTimeout(50);
          expect(heldMeshes, `${label}: a mesh of the level held`).toBeGreaterThan(0);
          same(`${label}: the level picked`, base, await still(p), false);
          // the frames first: the whole stroke in while the reload is out
          releaseFrames();
          await p.page.waitForFunction("window.__involve.state().complete", undefined, { timeout: 600_000 });
          expect((await p.state()).meshesPending, `${label}: the level's meshes still out when the stroke is in`).toBeGreaterThan(0);
          same(`${label}: the stroke in`, base, await still(p), false);
          expect(await fitOf(p), `${label}: the stroke in: the fit (size, scale, centre, world)`).toEqual(baseFit);
          // then the meshes
          releaseMeshes();
          await p.page.waitForFunction("(() => { const s = window.__involve.state(); return s.ready && s.meshesPending === 0; })()", undefined, { timeout: 600_000 });
          await p.frames();
          expect(await fitOf(p), `${label}: the level's meshes in: the fit (size, scale, centre, world)`).toEqual(baseFit);
          same(`${label}: the level's meshes in`, base, await still(p), false);
          expect(await p.ev<boolean>("window.__involve.viewer.cameraTouched"), `${label}: the camera still the user's`).toBe(true);
          await p.shot(`detail_touched_${name}_${way}`);
          expect(p.errors).toEqual([]);
        } finally {
          await p.close();
        }
      }
    }
  } finally {
    await own.stop();
  }
});

test("no vertical text in any view at 360, 1000 and 1400 px, every section open", async ({ browser }) => {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(RELAY, 100);
      // the check finds what it looks for: a word written down the screen
      // (the strips' writing-mode before M.1) and one turned a quarter
      if (w === 1400) {
        await p.ev(`(() => {
          const a = document.createElement("span"); a.id = "probeMode"; a.textContent = "Files"; a.style.cssText = "position:fixed;left:200px;top:200px;writing-mode:vertical-rl";
          const b = document.createElement("div"); b.id = "probeTurn"; b.style.cssText = "position:fixed;left:300px;top:200px;transform:rotate(90deg)";
          const c = document.createElement("span"); c.textContent = "View"; b.append(c);
          document.body.append(a, b);
        })()`);
        const probe = await verticalText(p);
        expect(probe.some((x) => x.startsWith("probeMode: writing-mode vertical-rl")), probe.join("; ")).toBe(true);
        expect(probe.some((x) => x.includes("turned 90.0 deg")), probe.join("; ")).toBe(true);
        await p.ev(`document.getElementById("probeMode").remove(); document.getElementById("probeTurn").remove()`);
      }
      const found: string[] = (await verticalText(p)).map((x) => `closed: ${x}`);
      for (const id of VIEWS) {
        const lay = await p.ev<any>("window.__involve.layout()");
        if (!lay.panels[id]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(id)})`);
        await p.frames();
        found.push(...(await verticalText(p)).map((x) => `${w} px ${id}: ${x}`));
      }
      expect(found).toEqual([]);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

/** Every body's mesh box at its pose, in page pixels (the corners). */
async function meshCorners(p: Page): Promise<{ x: number; y: number }[]> {
  return p.page.evaluate(() => {
    const inv = (window as any).__involve;
    const out: { x: number; y: number }[] = [];
    for (const b of inv.viewer.bodies) {
      if (!b.mesh || !b.object.visible) continue;
      b.mesh.geometry.computeBoundingBox();
      const bb = b.mesh.geometry.boundingBox;
      b.object.updateMatrixWorld(true);
      const wm = inv.viewer.world.matrixWorld.clone().invert();
      for (let k = 0; k < 8; k++) {
        const v = bb.min.clone();
        if (k & 1) v.x = bb.max.x;
        if (k & 2) v.y = bb.max.y;
        if (k & 4) v.z = bb.max.z;
        v.applyMatrix4(b.mesh.matrixWorld).applyMatrix4(wm);
        out.push(inv.toClient(v.x, v.y, v.z));
      }
    }
    return out;
  });
}

test("the home view in a served folder at 1000 x 700: the model clear of the column and the card, and left there", async ({ browser }) => {
  const p = await Page.make(browser, { viewport: { width: 1000, height: 700 } });
  try {
    await p.open(CAPSTAN, 0);
    const lay = await p.ev<any>("window.__involve.layout()");
    // a served folder of several items: the Files view open as the page starts
    expect(lay.panels.files, JSON.stringify(lay.panels)).toBe(true);
    const view = (await p.page.locator("#view").boundingBox())!;
    const col = (await p.page.locator("#column").boundingBox())!;
    const card = (await p.page.locator("#info").boundingBox())!;
    const fr = lay.framed;
    // the part the model was fitted into starts right of the column and ends
    // above the card or left of it
    expect(view.x + fr.x, "the fit's left edge against the column's right").toBeGreaterThanOrEqual(col.x + col.width - 1);
    const clearOfCard = view.y + fr.y + fr.h <= card.y + 1 || view.x + fr.x + fr.w <= card.x + 1;
    expect(clearOfCard, `${JSON.stringify(fr)} and the card ${JSON.stringify(card)}`).toBe(true);
    const corners = await meshCorners(p);
    expect(corners.length).toBeGreaterThan(0);
    for (const q of corners) {
      expect(q.x, "a body's corner right of the column").toBeGreaterThanOrEqual(view.x + fr.x - 1);
      expect(q.x).toBeLessThanOrEqual(view.x + fr.x + fr.w + 1);
      expect(q.y).toBeGreaterThanOrEqual(view.y + fr.y - 1);
      expect(q.y, "a body's corner above the card's line").toBeLessThanOrEqual(view.y + fr.y + fr.h + 1);
    }
    await p.shot("home_1000_served_folder");
    // the column closed: nothing moves (the user did not ask for a fit)
    const before = await still(p);
    await p.ev(`window.__involve.togglePanel("files")`);
    same("the column closed", before, await still(p));
    // Reset view: fitted again, now into the larger part the closed column leaves
    await p.page.evaluate("window.__involve.viewer.home()");
    await p.frames();
    const after = await p.ev<any>("window.__involve.layout()");
    // larger by the measure the fit uses (largestFree: the shorter side
    // first; at 1000 x 700 the part beside the card, a little narrower
    // than the one above it, is the taller)
    expect(Math.min(after.framed.w, after.framed.h), `${JSON.stringify(after.framed)} after ${JSON.stringify(fr)}`).toBeGreaterThan(Math.min(fr.w, fr.h));
    for (const q of await meshCorners(p)) {
      expect(q.x).toBeGreaterThanOrEqual(view.x + after.framed.x - 1);
      expect(q.x).toBeLessThanOrEqual(view.x + after.framed.x + after.framed.w + 1);
    }
    await p.shot("home_1000_reset_closed");
    expect(p.errors).toEqual([]);
  } finally {
    await p.close();
  }
});

test("the activity bar: the first Tab stop, its icons by Enter, Space and the arrows; then the column, the view, the player", async ({ browser }) => {
  for (const [w, h] of [
    [1400, 860],
    [360, 740],
  ] as const) {
    const p = await Page.make(browser, { viewport: { width: w, height: h } });
    try {
      await p.open(RELAY, 10);
      const focused = (): Promise<string> => p.ev<string>("(() => { const e = document.activeElement; return e ? (e.id || e.getAttribute('aria-label') || e.tagName) : ''; })()");
      // closed to start from: every view's icon by the keyboard alone
      const open0 = await p.ev<any>("window.__involve.layout()");
      expect(await p.ev("document.activeElement === document.body")).toBe(true);
      await p.page.keyboard.press("Tab");
      const first = await focused();
      expect(["filesToggle", "componentsToggle", "controlsToggle", "settingsOpen"], `the first Tab, ${w} px`).toContain(first);
      expect(await p.ev("document.activeElement.closest('#activity') !== null")).toBe(true);
      // to the top with Home; a view's icon with Enter shows it, again closes it
      await p.page.keyboard.press("Home");
      expect(await focused()).toBe("filesToggle");
      if (open0.panels.files) await p.page.keyboard.press("Enter");
      expect((await p.ev<any>("window.__involve.layout()")).panels.files).toBe(false);
      await p.page.keyboard.press("ArrowDown");
      expect(await focused()).toBe("componentsToggle");
      await p.page.keyboard.press("Enter");
      expect((await p.ev<any>("window.__involve.layout()")).panels).toEqual({ files: false, bodies: true, controls: false, settings: false });
      expect(await p.ev("document.getElementById('componentsToggle').getAttribute('aria-pressed')")).toBe("true");
      // Space on the next icon: that view instead, one at a time
      await p.page.keyboard.press("ArrowDown");
      await p.page.keyboard.press(" ");
      expect((await p.ev<any>("window.__involve.layout()")).panels).toEqual({ files: false, bodies: false, controls: true, settings: false });
      // round the ends: Down from the last is the first; End is the last
      await p.page.keyboard.press("End");
      expect(await focused()).toBe("settingsOpen");
      await p.page.keyboard.press("ArrowDown");
      expect(await focused()).toBe("filesToggle");
      await p.page.keyboard.press("ArrowUp");
      expect(await focused()).toBe("settingsOpen");
      // the arrows on the bar move the focus, not the frame
      expect((await p.state()).frame).toBe(10);
      // the View shown: Tab goes on from the bar into the column, then the
      // 3-D view, then the player - each region once, in that order
      await p.page.keyboard.press("ArrowLeft");
      expect(await focused()).toBe("controlsToggle");
      const regions: string[] = [];
      for (let k = 0; k < 80; k++) {
        await p.page.keyboard.press("Tab");
        const r = await p.ev<string>("(() => { const e = document.activeElement; const r = e && e.closest('#activity, #column, #view, #hud, #timeline'); return r ? r.id : (e ? e.tagName : ''); })()");
        if (r === "BODY" || r === "") break;
        if (regions[regions.length - 1] !== r) regions.push(r);
        if (r === "timeline" && (await focused()) === "track") break;
      }
      const order = regions.filter((r) => r !== "hud");
      expect(order, `${w} px: ${regions.join(" > ")}`).toEqual(["column", "view", "timeline"]);
      // Escape closes the column, the focus on the page kept
      await p.page.keyboard.press("Escape");
      expect((await p.ev<any>("window.__involve.layout()")).panels.controls).toBe(false);
      await p.shot(`keys_${w}`);
      expect(p.errors).toEqual([]);
    } finally {
      await p.close();
    }
  }
});

// Item 10 (rung K.8, 1.10.0): a sleeve over runners held as item 9 holds
// a twisted run.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a sleeve over runners while its cord's row hides, shows and chooses it, a runner hovered, its runners plotted and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-sleeve-"));
      fs.copyFileSync(path.join(REPO, "tests", "cases", "sleeve_bunch", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its cores carry guides and no mesh (rung K.4)
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        const FRAME = 200;
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the sleeves and their collars drawn before the base is taken
        const runners = (): Promise<{ drawn: { runners: { cable: number; place: number[] | null; centre: number[] | null }[] } }> => p.ev("window.__involve.runners()");
        const r0 = await runners();
        expect(r0.drawn.runners.length, "the bunch's runners").toBeGreaterThan(0);
        expect(r0.drawn.runners.every((d) => d.place !== null), "every runner drawn").toBe(true);
        const label = `${w} x ${h} ${scheme} (sleeve)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#cableList .component-item:nth-child(1) input[type=checkbox]");
        expect((await runners()).drawn.runners.filter((d) => d.cable === 0).every((d) => d.place === null), "its runners hidden with its cord").toBe(true);
        same(`${label}: the rough sleeve hidden`, base, await still(p), false);
        await p.page.click("#cableList .component-item:nth-child(1) input[type=checkbox]");
        expect((await runners()).drawn.runners.every((d) => d.place !== null), "shown again").toBe(true);
        same(`${label}: the rough sleeve shown`, base, await still(p));
        await p.page.click("#cableList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("cable:0");
        same(`${label}: the rough sleeve chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_sleeve_chosen`);
        await p.page.click("#cableList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: the rough sleeve let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // a runner hovered: its tooltip, the view still
        const c = r0.drawn.runners.find((d) => d.cable === 0)!.centre!;
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${c.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden).toBe(false);
        expect(tip.text).toContain("runner, node");
        same(`${label}: a runner hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_sleeve_runner`);
        await p.page.mouse.move(1, h - 1);
        // its runners' place, friction and normal force plotted, and let go
        for (const q of ["runner_z:0", "runner_friction:0", "runner_normal:0"]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_sleeve_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // a twist_slack on a sleeve's segment chosen (the picture moves with
        // the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("twist_slack"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any[]>("window.__involve.twistMarks()")).map((m) => m.as)).toEqual(["event"]);
        same(`${label}: twist_slack chosen`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_sleeve_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 12 (rung W.7, 1.13.0): a pin held as item 11 holds a coupling.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a pin while its row hides, shows and chooses it, its pin hovered, its reaction plotted and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-pin-"));
      fs.writeFileSync(path.join(dir, "scene.json"), parallelogramThrough());
      try {
        // --no-check: its links carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        const FRAME = 50;
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the pin drawn before the base is taken
        type P = { pins: { centre: number[] | null }[]; marked: number | null };
        const pn = (): Promise<P> => p.ev("window.__involve.pins()");
        const p0 = await pn();
        expect(p0.pins.length, "the parallelogram's pin").toBe(1);
        expect(p0.pins[0]!.centre, "drawn").not.toBeNull();
        const label = `${w} x ${h} ${scheme} (pin)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secPins");
        same(`${label}: Pins folded`, base, await still(p));
        await p.page.click("#secPins");
        same(`${label}: Pins unfolded`, base, await still(p));
        await p.page.hover("#pinList .component-item:nth-child(1)");
        await expect.poll(async () => (await pn()).marked).toBe(0);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click("#pinList .component-item:nth-child(1) input[type=checkbox]");
        expect((await pn()).pins[0]!.centre, "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click("#pinList .component-item:nth-child(1) input[type=checkbox]");
        expect((await pn()).pins[0]!.centre, "shown again").not.toBeNull();
        await p.page.click("#pinList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("pin:0");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_pin_chosen`);
        await p.page.click("#pinList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its pin hovered: its tooltip, the view still
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(await pn()).pins[0]!.centre!.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden).toBe(false);
        expect(tip.text).toContain("pin, ");
        expect(tip.text).toContain("reaction ");
        same(`${label}: its pin hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_pin_hover`);
        await p.page.mouse.move(1, h - 1);
        for (const q of ["pin_reaction:0:0", "pin_reaction:0:1"]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_pin_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // its loop_singular chosen (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("loop_singular"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventDot, "its dot").not.toBeNull();
        same(`${label}: loop_singular chosen`, base, await still(p), false);
        // its row's sentence wraps inside the row (attempt 3's verifier:
        // cut at 1400 px when kept on one line)
        expect(await eventRowOverflow(p.page, k), `${label}: the loop_singular row's values end inside it`).toBeLessThanOrEqual(0.5);
        await p.shot(`noshift_${w}_${scheme}_pin_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 11 (rung U.7, 1.12.0): a coupling held as item 9 holds a twisted run.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a coupling while its row hides, shows and chooses it, its lines hovered, its quantities plotted and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-coupling-"));
      fs.copyFileSync(path.join(REPO, "tests", "cases", "coupling_backlash", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its gears carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        const FRAME = 600;
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the circles drawn before the base is taken
        type C = { couplings: { lines: number[][][] | null; mesh: number[] | null }[]; marked: number | null; mark: unknown };
        const cp = (): Promise<C> => p.ev("window.__involve.couplings()");
        const c0 = await cp();
        expect(c0.couplings.length, "the pair's coupling").toBe(1);
        expect(c0.couplings[0]!.lines, "drawn").not.toBeNull();
        const label = `${w} x ${h} ${scheme} (coupling)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secCouplings");
        same(`${label}: Couplings folded`, base, await still(p));
        await p.page.click("#secCouplings");
        same(`${label}: Couplings unfolded`, base, await still(p));
        await p.page.hover("#couplingList .component-item:nth-child(1)");
        await expect.poll(async () => (await cp()).marked).toBe(0);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click("#couplingList .component-item:nth-child(1) input[type=checkbox]");
        expect((await cp()).couplings[0]!.lines, "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click("#couplingList .component-item:nth-child(1) input[type=checkbox]");
        expect((await cp()).couplings[0]!.lines, "shown again").not.toBeNull();
        await p.page.click("#couplingList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("coupling:0");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_coupling_chosen`);
        await p.page.click("#couplingList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its lines hovered: its tooltip, the view still
        const ring = (await cp()).couplings[0]!.lines![2]!;
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${ring[Math.floor(ring.length / 2)]!.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden).toBe(false);
        expect(tip.text).toContain("coupling, ");
        same(`${label}: its lines hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_coupling_hover`);
        await p.page.mouse.move(1, h - 1);
        for (const q of ["coupling_force:0", "coupling_d:0", "coupling_loss:0"]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_coupling_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // its coupling_band chosen (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("coupling_band"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventDot, "its dot").not.toBeNull();
        same(`${label}: coupling_band chosen`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_coupling_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 9 (rung J.7, 1.9.0): a twisted run held as item 1 holds a run.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a twisted run while its cord's row hides, shows and chooses the tube, the legend, the plot and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-twist-"));
      fs.copyFileSync(path.join(REPO, "tests", "cases", "twist_stroke", "scene.json"), path.join(dir, "scene.json"));
      execFileSync(BINARY, ["run", path.join(dir, "scene.json")], { stdio: "ignore" });
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        const FRAME = 51;
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the tube drawn before the base is taken: a twisted run's view
        const tw = await p.ev<any>("window.__involve.twists()");
        expect(tw.drawn.length, "a twisted segment").toBe(1);
        expect(tw.drawn[0].axis, "its tube drawn").not.toBeNull();
        const label = `${w} x ${h} ${scheme} (twist)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secCables");
        same(`${label}: Cables folded`, base, await still(p));
        await p.page.click("#secCables");
        same(`${label}: Cables unfolded`, base, await still(p));
        await p.page.click("#cableList .component-item:nth-child(1) input[type=checkbox]");
        expect((await p.ev<any>("window.__involve.twists()")).drawn[0].axis, "the tube hidden with its cord").toBeNull();
        same(`${label}: the sleeve's cord hidden`, base, await still(p), false);
        await p.page.click("#cableList .component-item:nth-child(1) input[type=checkbox]");
        expect((await p.ev<any>("window.__involve.twists()")).drawn[0].axis, "the tube shown with its cord").not.toBeNull();
        same(`${label}: the sleeve's cord shown`, base, await still(p));
        await p.page.click("#cableList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("cable:0");
        expect((await p.ev<any[]>("window.__involve.twistMarks()")).map((m) => m.as)).toEqual(["selection"]);
        same(`${label}: the sleeve chosen from its row, its tube caged`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_twist_chosen`);
        await p.page.click("#cableList .component-item:nth-child(1) .component-name");
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        // the pointer off the rows: nothing marked, the picture as it was
        await p.page.hover("#componentsTitle");
        same(`${label}: the sleeve let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // the View: the legend's stretch scale beside the tension's
        await p.ev(`window.__involve.togglePanel("controls")`);
        expect(await p.ev<string>("document.getElementById('legend').textContent"), "the legend's stretch scale").toContain("Twisted segment stretch");
        same(`${label}: View opened, the legend's stretch scale`, base, await still(p));
        await p.shot(`noshift_${w}_${scheme}_twist_legend`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: View closed`, base, await still(p));
        // its twist and its length plotted, and let go
        for (const q of ["twist_angle:0", "twist_length:0"]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_twist_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // its twist_slack chosen: the event's line, the tube's mark and
        // its frame (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("twist_slack"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any[]>("window.__involve.twistMarks()")).map((m) => m.as)).toEqual(["event"]);
        same(`${label}: twist_slack chosen`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_twist_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 13 (rung X.7, 1.14.0): a screw and a joint spring held as item 12
// holds a pin.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a screw and a joint spring while their rows hide, show and choose them, hovered, plotted and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-screw-"));
      fs.mkdirSync(path.join(dir, "lift"));
      fs.mkdirSync(path.join(dir, "lid"));
      fs.copyFileSync(path.join(REPO, "tests", "cases", "screw_lift", "scene.json"), path.join(dir, "lift", "scene.json"));
      // the lid at its rest (q0 = 0) with a travel of 0.3 rad it passes on
      // its way down (crates/monitors route.rs' `lid`): one spring_travel
      const lid = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "torsion_lid", "scene.json"), "utf8"));
      delete lid.springs[0].rest;
      lid.springs[0].max_deflection = 0.3;
      lid.scenario.duration = 1;
      fs.writeFileSync(path.join(dir, "lid", "scene.json"), JSON.stringify(lid, null, 1));
      for (const d of ["lift", "lid"]) {
        try {
          // --no-check: their bodies carry no mesh
          execFileSync(BINARY, ["run", path.join(dir, d, "scene.json"), "--no-check"], { stdio: "ignore" });
        } catch {
          // its monitors fired: non-zero, the .isim written
        }
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
        const idOf = (d: string): string => list.runs.find((r) => r.kind !== "scene" && r.path.startsWith(`${d}/`))?.id ?? "";
        const open = async (d: string): Promise<void> => {
          const id = idOf(d);
          expect(id, JSON.stringify(list)).not.toBe("");
          await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=40`);
          await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
          await p.page.waitForTimeout(350);
          expect((await p.state()).error).toBeNull();
          for (const v of VIEWS) {
            const lay = await p.ev<any>("window.__involve.layout()");
            if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
          }
        };
        const plotted = async (label: string, base: Awaited<ReturnType<typeof still>>, keys: string[]): Promise<void> => {
          for (const q of keys) {
            await p.page.selectOption("#plotQuantity", q);
            expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
            same(`${label}: ${q} plotted`, base, await still(p));
          }
          await p.shot(`noshift_${w}_${scheme}_${keys[0]!.split(":")[0]}_plot`);
          await p.page.selectOption("#plotQuantity", "");
          same(`${label}: the plot let go`, base, await still(p));
        };
        // the lead screw: its pitch line drawn before the base is taken
        await open("lift");
        type Sc = { drawn: { body: number; helix: unknown; spoke: number[][] | null }[] };
        const sc = (): Promise<Sc> => p.ev("window.__involve.screws()");
        const s0 = await sc();
        expect(s0.drawn.length, "the lead screw").toBe(1);
        expect(s0.drawn[0]!.helix, "drawn").not.toBeNull();
        const nut = s0.drawn[0]!.body;
        let label = `${w} x ${h} ${scheme} (screw)`;
        let base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        const brow = `#bodyList .component-item:nth-child(${nut + 1})`;
        await p.page.hover(brow);
        same(`${label}: its body's row pointed at`, base, await still(p), false);
        await p.page.click(`${brow} input[type=checkbox]`);
        expect((await sc()).drawn[0]!.helix, "hidden with its body").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${brow} input[type=checkbox]`);
        expect((await sc()).drawn[0]!.helix, "shown again").not.toBeNull();
        await p.page.click(`${brow} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`body:${nut}`);
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_screw_chosen`);
        await p.page.click(`${brow} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its pitch line hovered (its spoke's middle): its tooltip, the view still
        const sp = (await sc()).drawn[0]!.spoke!;
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(sp[0]![0]! + sp[1]![0]!) / 2}, ${(sp[0]![1]! + sp[1]![1]!) / 2}, ${(sp[0]![2]! + sp[1]![2]!) / 2})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, "its tooltip shown").toBe(false);
        expect(tip.text).toContain("screw, pitch ");
        expect(tip.text).toContain("friction torque ");
        same(`${label}: its pitch line hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_screw_hover`);
        await p.page.mouse.move(1, h - 1);
        await plotted(label, base, ["screw_turn:0", "screw_torque:0"]);
        // the lid: its coil drawn before the base is taken
        await open("lid");
        type Js = { springs: { centre: number[] | null; first: number[] | null }[]; marked: number | null };
        const js = (): Promise<Js> => p.ev("window.__involve.jointSprings()");
        const j0 = await js();
        expect(j0.springs.length, "the lid's torsion spring").toBe(1);
        expect(j0.springs[0]!.centre, "drawn").not.toBeNull();
        label = `${w} x ${h} ${scheme} (joint spring)`;
        base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secSprings");
        same(`${label}: Springs folded`, base, await still(p));
        await p.page.click("#secSprings");
        same(`${label}: Springs unfolded`, base, await still(p));
        const jrow = "#springList .component-item.joint-spring";
        await p.page.hover(jrow);
        await expect.poll(async () => (await js()).marked).toBe(0);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click(`${jrow} input[type=checkbox]`);
        expect((await js()).springs[0]!.centre, "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${jrow} input[type=checkbox]`);
        expect((await js()).springs[0]!.centre, "shown again").not.toBeNull();
        await p.page.click(`${jrow} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("joint_spring:0");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_joint_spring_chosen`);
        await p.page.click(`${jrow} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its coil hovered: its tooltip where the pointer meets it, the view still
        const on = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(await js()).springs[0]!.first!.join(", ")})`);
        await p.page.mouse.move(on.x, on.y);
        await p.page.waitForTimeout(150);
        const jtip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(jtip.hidden, "its tooltip shown").toBe(false);
        expect((await js()).marked, "its coil marked").toBe(0);
        expect(jtip.text).toContain("torsion spring on ");
        same(`${label}: its coil hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_joint_spring_hover`);
        await p.page.mouse.move(1, h - 1);
        await plotted(label, base, ["joint_spring_moment:0", "joint_spring_q:0"]);
        // its spring_travel chosen (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("spring_travel"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventDot, "its dot").not.toBeNull();
        same(`${label}: spring_travel chosen`, base, await still(p), false);
        expect(await eventRowOverflow(p.page, k), `${label}: the spring_travel row's values end inside it`).toBeLessThanOrEqual(0.5);
        await p.shot(`noshift_${w}_${scheme}_joint_spring_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 14 (rung Y.8, 1.15.0; ground rule 11, each new panel added to M.1's
// test): a contact held as item 12 holds a pin.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a contact while its row hides, shows and chooses it, its mark hovered, its normal force plotted and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-contact-"));
      const latch = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "contact_latch", "scene.json"), "utf8"));
      const name: string = latch.contacts[0].name;
      fs.copyFileSync(path.join(REPO, "tests", "cases", "contact_latch", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its bodies carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        // the latch closes at its first output (contact_close at 1 ms, its
        // output_rate 1000 Hz) and holds to its end (0.5 s, 20 N on the
        // bar throughout): any frame past 0 has its mark; item 13's 40
        const FRAME = 40;
        expect(FRAME, "inside the run").toBeLessThan(latch.scenario.duration * latch.scenario.output_rate);
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the contact's mark drawn before the base is taken
        type C = { contacts: { centre: number[] | null }[]; marked: number | null; error: string | null };
        const cn = (): Promise<C> => p.ev("window.__involve.contacts()");
        const c0 = await cn();
        expect(c0.error, "the contacts' series read").toBeNull();
        expect(c0.contacts.length, "the latch's contact").toBe(1);
        expect(c0.contacts[0]!.centre, "closed at frame 40: drawn").not.toBeNull();
        const label = `${w} x ${h} ${scheme} (contact)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secContacts");
        same(`${label}: Contacts folded`, base, await still(p));
        await p.page.click("#secContacts");
        same(`${label}: Contacts unfolded`, base, await still(p));
        const row = "#contactList .component-item:nth-child(1)";
        await p.page.hover(row);
        await expect.poll(async () => (await cn()).marked).toBe(0);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await cn()).contacts[0]!.centre, "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await cn()).contacts[0]!.centre, "shown again").not.toBeNull();
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("contact:0");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_contact_chosen`);
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its mark hovered: its tooltip, the view still
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(await cn()).contacts[0]!.centre!.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, "its tooltip shown").toBe(false);
        expect((await cn()).marked, "its mark marked").toBe(0);
        expect(tip.text.startsWith(name), tip.text).toBe(true);
        expect(tip.text).toContain("closed: normal ");
        same(`${label}: its mark hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_contact_hover`);
        await p.page.mouse.move(1, h - 1);
        for (const q of ["contact_normal:0"]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_contact_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // its contact_close chosen (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("contact_close"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventDot, "its dot").not.toBeNull();
        same(`${label}: contact_close chosen`, base, await still(p), false);
        expect(await eventRowOverflow(p.page, k), `${label}: the contact_close row's values end inside it`).toBeLessThanOrEqual(0.5);
        await p.shot(`noshift_${w}_${scheme}_contact_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 15 (rung Z.7, 1.16.0; ground rule 11, each new panel added to M.1's
// test): a law held as item 14 holds a contact.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a law while its row hides, shows and chooses it, its follower's point hovered, its force plotted and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-law-"));
      const ratchet = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "ratchet_clicks", "scene.json"), "utf8"));
      const name: string = ratchet.laws[0].name;
      fs.copyFileSync(path.join(REPO, "tests", "cases", "ratchet_clicks", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its bodies carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        // the pawl rides its first tooth until its first law_open (0.1655 s
        // in the run's events): item 13's 40 is on it, closed
        const FRAME = 40;
        expect(FRAME, "inside the run").toBeLessThan(ratchet.scenario.duration * ratchet.scenario.output_rate);
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the law's profile and point drawn before the base is taken
        type L = { laws: { lines: number[][][] | null; point: number[] | null; open: boolean | null }[]; marked: number | null; error: string | null };
        const ln = (): Promise<L> => p.ev("window.__involve.laws()");
        const l0 = await ln();
        expect(l0.error, "the laws' series read").toBeNull();
        expect(l0.laws.length, "the ratchet's law").toBe(1);
        expect(l0.laws[0]!.lines, "drawn at frame 40").not.toBeNull();
        expect(l0.laws[0]!.open, "riding its tooth at frame 40").toBe(false);
        const label = `${w} x ${h} ${scheme} (law)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secLaws");
        same(`${label}: Laws folded`, base, await still(p));
        await p.page.click("#secLaws");
        same(`${label}: Laws unfolded`, base, await still(p));
        const row = "#lawList .component-item:nth-child(1)";
        await p.page.hover(row);
        await expect.poll(async () => (await ln()).marked).toBe(0);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await ln()).laws[0]!.lines, "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await ln()).laws[0]!.lines, "shown again").not.toBeNull();
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("law:0");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_law_chosen`);
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its follower's point hovered: its tooltip, the view still
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(await ln()).laws[0]!.point!.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, "its tooltip shown").toBe(false);
        expect((await ln()).marked, "marked").toBe(0);
        expect(tip.text.startsWith(name), tip.text).toBe(true);
        expect(tip.text).toContain("closed: force ");
        same(`${label}: its point hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_law_hover`);
        await p.page.mouse.move(1, h - 1);
        for (const q of ["law_force:0", "law_gap:0", "law_friction:0"]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_law_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // its law_close chosen (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("law_close"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventDot, "its dot").not.toBeNull();
        same(`${label}: law_close chosen`, base, await still(p), false);
        expect(await eventRowOverflow(p.page, k), `${label}: the law_close row's values end inside it`).toBeLessThanOrEqual(0.5);
        await p.shot(`noshift_${w}_${scheme}_law_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 16 (rung AA.7, 1.17.0; ground rule 11, each new surface added to
// M.1's test): a run's joints' reactions held as item 15 holds a law.  The
// reactions have no drawn element of their own: they are read in the
// body's hover, the plot and the export, each of which is held here.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a run's joint reactions while its links are hovered, each body's reaction plotted and the table shown, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-reaction-"));
      const chain = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "chain_reactions", "scene.json"), "utf8"));
      const names: string[] = chain.bodies.map((b: { name: string }) => b.name);
      fs.copyFileSync(path.join(REPO, "tests", "cases", "chain_reactions", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its bodies carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        // frame 0: the statics, each link's joint carrying a moment as well
        // as a force
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=0`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        const re = await p.ev<{ names: string[] | null; error: string | null }>("window.__involve.reactions()");
        expect(re.error, "the reactions' series read").toBeNull();
        expect(re.names, "every body of the scene named").toEqual(names);
        const label = `${w} x ${h} ${scheme} (reactions)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // each link hovered at its marker, searched about its centre where
        // no cord is: its tooltip names its joint's reaction, the view still
        for (const name of ["Link1", "Link2"]) {
          const k = names.indexOf(name);
          const pos = await p.ev<number[]>(`Array.from(window.__involve.viewer.current.X).slice(${3 * k}, ${3 * k + 3})`);
          const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${pos.join(",")})`);
          let text = "";
          search: for (let r = 0; r <= 16; r += 2)
            for (let a = 0; a < 8; a++) {
              await p.page.mouse.move(at.x + r * Math.cos((a * Math.PI) / 4), at.y + r * Math.sin((a * Math.PI) / 4));
              await p.page.waitForTimeout(120);
              const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
              text = tip.hidden ? "" : tip.text;
              if (text.startsWith(name)) break search;
            }
          expect(text.startsWith(name), `${label}: ${name} hovered: ${text}`).toBe(true);
          expect(text).toContain("its joint's reaction: force ");
          same(`${label}: ${name} hovered`, base, await still(p), false);
          await p.shot(`noshift_${w}_${scheme}_reaction_hover_${name}`);
        }
        await p.page.mouse.move(1, h - 1);
        for (let k = 0; k < names.length; k++)
          for (const q of [`reaction_force:${k}`, `reaction_moment:${k}`]) {
            await p.page.selectOption("#plotQuantity", q);
            expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
            same(`${label}: ${q} plotted`, base, await still(p));
          }
        await p.shot(`noshift_${w}_${scheme}_reaction_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // the View with its Export section: the read-out table's note
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: the View opened`, base, await still(p));
        if (!(await p.page.isVisible("#tableWhat"))) await p.page.click("#exportToggle");
        await p.page.selectOption("#tableWhat", "readout");
        same(`${label}: the read-out table chosen`, base, await still(p));
        await p.shot(`noshift_${w}_${scheme}_reaction_export`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p));
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 17 (rung AB.7, 1.18.0; ground rule 11, each new panel added to M.1's
// test): a belt held as item 15 holds a law, through its peer's surfaces,
// the cable's.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a belt while its row hides, shows and chooses it, its closing span hovered, its tension plotted and its route_slip, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-belt-"));
      const belt = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "belt_slip", "scene.json"), "utf8"));
      const cord = belt.cords[1];
      const name: string = cord.name;
      fs.copyFileSync(path.join(REPO, "tests", "cases", "belt_slip", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its bodies carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        // past the slip (0.296 s in the run's events): the sides parted
        const FRAME = 400;
        expect(FRAME, "inside the run").toBeLessThan(belt.scenario.duration * belt.scenario.output_rate);
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        type R = { points: number[]; places: string[] } | null;
        const ropes = (): Promise<R[]> => p.ev("window.__involve.ropes()");
        const r0 = await ropes();
        for (const r of r0) {
          expect(r, "laid").not.toBeNull();
          const n = r!.points.length / 3;
          expect(r!.points.slice(3 * n - 3), "closed").toEqual(r!.points.slice(0, 3));
        }
        const label = `${w} x ${h} ${scheme} (belt)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secCables");
        same(`${label}: Cables folded`, base, await still(p));
        await p.page.click("#secCables");
        same(`${label}: Cables unfolded`, base, await still(p));
        const row = "#cableList .component-item:nth-child(2)";
        expect(await p.page.locator(`${row} .component-kind`).textContent()).toContain("belt");
        await p.page.hover(row);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await ropes())[1], "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await ropes())[1], "shown again").not.toBeNull();
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("cable:1");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_belt_chosen`);
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its closing span hovered (node 1 back to node 0): its tooltip, the
        // view still; searched about the span's middle where no pulley is
        const closing = `span between wrap 1 (${cord.nodes[1].body}) and wrap 0 (${cord.nodes[0].body})`;
        const r1 = (await ropes())[1]!;
        const s = r1.places.indexOf(closing);
        expect(s, "the closing span drawn").toBeGreaterThanOrEqual(0);
        const mid = [0, 1, 2].map((i) => (r1.points[3 * s + i]! + r1.points[3 * s + 3 + i]!) / 2);
        let text = "";
        search: for (const f of [0.5, 0.35, 0.65, 0.2, 0.8])
          for (const dy of [0, -2, 2, -4, 4]) {
            const pt = [0, 1, 2].map((i) => r1.points[3 * s + i]! + f * (r1.points[3 * s + 3 + i]! - r1.points[3 * s + i]!));
            const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${pt.join(", ")})`);
            await p.page.mouse.move(at.x, at.y + dy);
            await p.page.waitForTimeout(120);
            const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
            text = tip.hidden ? "" : tip.text;
            if (text.startsWith(name) && text.includes(closing)) break search;
          }
        expect(text.startsWith(name) && text.includes(closing), `${label}: the closing span hovered at ${mid.join(", ")}: ${text}`).toBe(true);
        same(`${label}: its closing span hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_belt_hover`);
        await p.page.mouse.move(1, h - 1);
        await p.page.selectOption("#plotQuantity", "tension:1");
        expect((await p.ev<any>("window.__involve.plot()")).key).toBe("tension:1");
        same(`${label}: tension:1 plotted`, base, await still(p));
        await p.shot(`noshift_${w}_${scheme}_belt_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // its route_slip chosen (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("route_slip"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventDot, "its dot").not.toBeNull();
        same(`${label}: route_slip chosen`, base, await still(p), false);
        expect(await eventRowOverflow(p.page, k), `${label}: the route_slip row's values end inside it`).toBeLessThanOrEqual(0.5);
        await p.shot(`noshift_${w}_${scheme}_belt_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 18 (rung AC.9, 1.19.0; ground rule 11, each new panel added to M.1's
// test): a joint of more than one coordinate held as item 13 holds a
// screw: its mark is carried by its body's row as the screw's pitch line
// is.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a gimbal's cross while its body's row hides, shows and chooses it, hovered and its coordinates plotted, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-joint-"));
      fs.copyFileSync(path.join(REPO, "tests", "cases", "gimbal", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its bodies carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=100`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the cross drawn before the base is taken
        type J = { drawn: { body: number; kind: string; segments: number[][][] | null }[] };
        const jd = (): Promise<J> => p.ev("window.__involve.joints()");
        const j0 = await jd();
        expect(j0.drawn.map((d) => d.kind), "the gimbal's universal").toEqual(["universal"]);
        expect(j0.drawn[0]!.segments, "drawn").not.toBeNull();
        const body = j0.drawn[0]!.body;
        const label = `${w} x ${h} ${scheme} (joint)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        const brow = `#bodyList .component-item:nth-child(${body + 1})`;
        await p.page.hover(brow);
        same(`${label}: its body's row pointed at`, base, await still(p), false);
        await p.page.click(`${brow} input[type=checkbox]`);
        expect((await jd()).drawn[0]!.segments, "hidden with its body").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${brow} input[type=checkbox]`);
        expect((await jd()).drawn[0]!.segments, "shown again").not.toBeNull();
        await p.page.click(`${brow} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`body:${body}`);
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_joint_chosen`);
        await p.page.click(`${brow} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its cross hovered (arm b three quarters out, clear of arm a's
        // middle): its tooltip lists both coordinates, the view still
        const seg = (await jd()).drawn[0]!.segments![1]!;
        const pt = [0, 1, 2].map((k) => seg[0]![k]! + 0.75 * (seg[1]![k]! - seg[0]![k]!));
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${pt.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, "its tooltip shown").toBe(false);
        expect(tip.text).toContain("universal joint: a about ");
        expect(tip.text).toMatch(/a: -?[\d.]+ deg, rate -?[\d.]+ deg\/s, drive /);
        expect(tip.text).toMatch(/b: -?[\d.]+ deg, rate -?[\d.]+ deg\/s, drive /);
        same(`${label}: its cross hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_joint_hover`);
        await p.page.mouse.move(1, h - 1);
        for (const q of [`coord:${body}:0`, `coord_rate:${body}:0`, `coord:${body}:1`, `coord_rate:${body}:1`, `drive:${body}:a`, `drive:${body}:b`]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_joint_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 19 (rung AD.7, 1.20.0; ground rule 11, each new panel added to M.1's
// test): a force law held as item 15 holds a law.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a force law while its row hides, shows and chooses it, its glyph hovered, its force and length plotted and its event, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-force-"));
      const bumper = JSON.parse(fs.readFileSync(path.join(REPO, "tests", "cases", "bumper_settle", "scene.json"), "utf8"));
      const name: string = bumper.forces[0].name;
      fs.copyFileSync(path.join(REPO, "tests", "cases", "bumper_settle", "scene.json"), path.join(dir, "scene.json"));
      try {
        // --no-check: its bodies carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        // the part rests on the pad from its bumper_strike (15 ms in the
        // run's events) on: a fifth of the run in, it is pressed
        const FRAME = Math.round((bumper.scenario.duration * bumper.scenario.output_rate) / 5);
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the pad drawn before the base is taken
        type F = { forces: { lines: number[][][] | null; dot: number[] | null }[]; marked: number | null; error: string | null };
        const fd = (): Promise<F> => p.ev("window.__involve.forces()");
        const f0 = await fd();
        expect(f0.error, "the force laws' series read").toBeNull();
        expect(f0.forces.length, "the bumper").toBe(1);
        expect(f0.forces[0]!.lines, `drawn at frame ${FRAME}`).not.toBeNull();
        const label = `${w} x ${h} ${scheme} (force law)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secForces");
        same(`${label}: Force laws folded`, base, await still(p));
        await p.page.click("#secForces");
        same(`${label}: Force laws unfolded`, base, await still(p));
        const row = "#forceList .component-item:nth-child(1)";
        await p.page.hover(row);
        await expect.poll(async () => (await fd()).marked).toBe(0);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await fd()).forces[0]!.lines, "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await fd()).forces[0]!.lines, "shown again").not.toBeNull();
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("force_law:0");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_force_chosen`);
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // its glyph hovered at its dot (the pad's face): its tooltip, the
        // view still
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${(await fd()).forces[0]!.dot!.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, "its tooltip shown").toBe(false);
        expect((await fd()).marked, "marked").toBe(0);
        expect(tip.text.startsWith(name), tip.text).toBe(true);
        expect(tip.text).toContain("closed: force ");
        same(`${label}: its glyph hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_force_hover`);
        await p.page.mouse.move(1, h - 1);
        for (const q of ["force_law_force:0", "force_law_length:0"]) {
          await p.page.selectOption("#plotQuantity", q);
          expect((await p.ev<any>("window.__involve.plot()")).key).toBe(q);
          same(`${label}: ${q} plotted`, base, await still(p));
        }
        await p.shot(`noshift_${w}_${scheme}_force_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        // its bumper_strike chosen (the picture moves with the frame, by design)
        await p.ev(`window.__involve.togglePanel("controls")`);
        const evs = await p.ev<string[]>("[...document.querySelectorAll('#eventList .event-item')].map((e) => e.textContent)");
        const k = evs.findIndex((t) => t.includes("bumper_strike"));
        expect(k, JSON.stringify(evs)).toBeGreaterThanOrEqual(0);
        await p.page.locator("#eventList .event-item").nth(k).click();
        await p.page.waitForFunction("!document.getElementById('eventFrame').hidden");
        expect((await p.ev<any>("window.__involve.eventMark()")).drawn.eventDot, "its dot").not.toBeNull();
        same(`${label}: bumper_strike chosen`, base, await still(p), false);
        expect(await eventRowOverflow(p.page, k), `${label}: the bumper_strike row's values end inside it`).toBeLessThanOrEqual(0.5);
        await p.shot(`noshift_${w}_${scheme}_force_event`);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 20 (rung AH.1, 1.23.0; ground rule 11, each new panel added to M.1's
// test): a stop held as item 19 holds a force law.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on a stop while its row hides, shows and chooses it, its blocks hovered and its force plotted, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-stop-"));
      const from = path.join(REPO, "tests", "cases", "magnet_latch", "scene.json");
      const magnet = JSON.parse(fs.readFileSync(from, "utf8"));
      const st = magnet.stops[0];
      const name = `${st.body_a}.${st.face_a}|${st.body_b}.${st.face_b}`;
      fs.copyFileSync(from, path.join(dir, "scene.json"));
      try {
        // --no-check: its bodies carry no mesh
        execFileSync(BINARY, ["run", path.join(dir, "scene.json"), "--no-check"], { stdio: "ignore" });
      } catch {
        // its monitors fired: non-zero, the .isim written
      }
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
        const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
        expect(id, JSON.stringify(list)).not.toBe("");
        // a third of the run in, the door is held on its seat: the stop closed
        const FRAME = Math.round((magnet.scenario.duration * magnet.scenario.output_rate) / 3);
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // the blocks drawn before the base is taken
        type D = { stops: { lines: number[][][] | null; force: number | null }[]; marked: number | null; names: string[] | null };
        const sd = (): Promise<D> => p.ev("window.__involve.stops()");
        const s0 = await sd();
        expect(s0.names, "the stops' joints series read").toEqual([name]);
        expect(s0.stops.length, "the stop").toBe(1);
        expect(s0.stops[0]!.lines, `drawn at frame ${FRAME}`).not.toBeNull();
        expect(s0.stops[0]!.force, "closed: its force").toBeGreaterThan(0);
        // the latch's home view is framed by its anchor's cord, the stop a few
        // pixels under the magnet's glyph: looked at from four times its
        // blocks' reach first (the base is taken after, so every step below
        // is still held against one still view)
        type C = { stops: { centres: number[][] | null }[] };
        const c0 = (await p.ev<C>("window.__involve.stops()")).stops[0]!.centres![0]!;
        let reach = 0;
        for (const line of s0.stops[0]!.lines!) for (const q of line) reach = Math.max(reach, Math.hypot(q[0]! - c0[0]!, q[1]! - c0[1]!, q[2]! - c0[2]!));
        await p.ev(`window.__involve.focus(${c0.join(", ")}, ${4 * reach * (w < 600 ? 1.5 : 1)})`);
        await p.page.waitForTimeout(350);
        const label = `${w} x ${h} ${scheme} (stop)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        await p.page.click("#secStops");
        same(`${label}: Stops folded`, base, await still(p));
        await p.page.click("#secStops");
        same(`${label}: Stops unfolded`, base, await still(p));
        const row = "#stopList .component-item:nth-child(1)";
        await p.page.hover(row);
        await expect.poll(async () => (await sd()).marked).toBe(0);
        same(`${label}: its row pointed at`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await sd()).stops[0]!.lines, "hidden").toBeNull();
        same(`${label}: hidden`, base, await still(p), false);
        await p.page.click(`${row} input[type=checkbox]`);
        expect((await sd()).stops[0]!.lines, "shown again").not.toBeNull();
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("stop:0");
        same(`${label}: chosen from its row`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_stop_chosen`);
        await p.page.click(`${row} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
        await p.page.hover("#componentsTitle");
        same(`${label}: let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // a block hovered at an edge's middle where the pointer finds the
        // stop (the magnet's glyph, picked before it, lies along the same
        // seat): its tooltip, the view still
        let at: { x: number; y: number } | null = null;
        for (const l of (await sd()).stops[0]!.lines!) {
          for (let j = 1; j < l.length && !at; j++) {
            const mid = [0, 1, 2].map((i) => (l[j - 1]![i]! + l[j]![i]!) / 2);
            const c = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(", ")})`);
            if ((await p.ev<any>(`window.__involve.pickAt(${c.x}, ${c.y})`)).stop === 0) at = c;
          }
          if (at) break;
        }
        expect(at, "a point of the stop's edges the pointer finds").not.toBeNull();
        await p.page.mouse.move(at!.x, at!.y);
        await p.page.waitForTimeout(150);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, "its tooltip shown").toBe(false);
        expect((await sd()).marked, "marked").toBe(0);
        expect(tip.text.startsWith(name), tip.text).toBe(true);
        expect(tip.text).toContain("closed: stop_force ");
        same(`${label}: its block hovered`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_stop_hover`);
        await p.page.mouse.move(1, h - 1);
        await p.page.selectOption("#plotQuantity", "stop:0");
        expect((await p.ev<any>("window.__involve.plot()")).key).toBe("stop:0");
        same(`${label}: stop:0 plotted`, base, await still(p));
        await p.shot(`noshift_${w}_${scheme}_stop_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 21 (rung AH.5, 1.23.0; ground rule 11, each new drawing added to
// M.1's test): the turning parts held as item 20 holds a stop.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on the turning parts while their rows hide, show and choose them, each hovered and the gears' torque plotted, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const turning = JSON.parse(fs.readFileSync(TURNING, "utf8"));
      const served = await turningServed();
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        // half the run in: the gears, the drum and the cranks turned
        const FRAME = Math.round((turning.scenario.duration * turning.scenario.output_rate) / 2);
        await p.page.goto(`${served.url}?run=${encodeURIComponent(served.run)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        // each drawn before the base is taken, from the scene's fields
        type C = { couplings: { lines: number[][][] | null; colour: string | null }[]; marked: number | null };
        type P = { pins: { kind: string; centre: number[] | null; walls: number[][][] | null; line: number[][] | null }[]; marked: number | null };
        const cd = (): Promise<C> => p.ev("window.__involve.couplings()");
        const pd = (): Promise<P> => p.ev("window.__involve.pins()");
        const c0 = await cd();
        expect(c0.couplings[0]!.lines, "the gears drawn").not.toBeNull();
        expect(c0.couplings[0]!.colour).toBe(turning.couplings[0].color);
        const p0 = await pd();
        const slot = p0.pins.findIndex((x) => x.kind === "slot");
        expect(p0.pins[slot]!.walls, "the slot's walls drawn").not.toBeNull();
        const glyphs = await p.ev<{ role: string; length: number }[]>("window.__involve.glyphs()");
        expect(glyphs.find((g) => g.role === "wrap")!.length).toBe(turning.cords[0].nodes[1].width);
        expect(glyphs.find((g) => g.role === "drum")!.length).toBe(turning.cords[0].nodes[0].length);
        const label = `${w} x ${h} ${scheme} (turning)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        // the pointer put back on the panel's title before each picture: at
        // 360 px a section unfolded moves the rows under where it clicked,
        // and a row pointed at marks its part, by design
        for (const sec of ["#secCouplings", "#secPins"]) {
          await p.page.click(sec);
          await p.page.hover("#componentsTitle");
          same(`${label}: ${sec} folded`, base, await still(p));
          await p.page.click(sec);
          await p.page.hover("#componentsTitle");
          same(`${label}: ${sec} unfolded`, base, await still(p));
        }
        // the gears' row and the slot's row
        for (const [list, k, key, drawn] of [
          ["#couplingList", 0, "coupling:0", async () => (await cd()).couplings[0]!.lines],
          ["#pinList", slot, `pin:${slot}`, async () => (await pd()).pins[slot]!.centre],
        ] as const) {
          const row = `${list} .component-item:nth-child(${k + 1})`;
          const marked = async (): Promise<number | null> => (list === "#couplingList" ? (await cd()).marked : (await pd()).marked);
          await p.page.hover(row);
          await expect.poll(marked).toBe(k);
          same(`${label}: ${key}'s row pointed at`, base, await still(p), false);
          await p.page.click(`${row} input[type=checkbox]`);
          expect(await drawn(), `${key} hidden`).toBeNull();
          same(`${label}: ${key} hidden`, base, await still(p), false);
          await p.page.click(`${row} input[type=checkbox]`);
          expect(await drawn(), `${key} shown again`).not.toBeNull();
          await p.page.click(`${row} .component-name`);
          expect((await p.ev<any>("window.__involve.selection()")).key).toBe(key);
          same(`${label}: ${key} chosen from its row`, base, await still(p), false);
          await p.shot(`noshift_${w}_${scheme}_turning_${key.replace(":", "")}_chosen`);
          await p.page.click(`${row} .component-name`);
          expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
          await p.page.hover("#componentsTitle");
          same(`${label}: ${key} let go`, base, await still(p));
        }
        // the sheave's body's row
        const sheave = turning.bodies.findIndex((b: { name: string }) => b.name === turning.cords[0].nodes[1].body);
        const brow = `#bodyList .component-item:nth-child(${sheave + 1})`;
        await p.page.hover(brow);
        await p.page.waitForTimeout(100);
        same(`${label}: the sheave's row pointed at`, base, await still(p), false);
        await p.page.click(`${brow} .component-name`);
        expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`body:${sheave}`);
        same(`${label}: the sheave chosen from its row`, base, await still(p), false);
        await p.page.click(`${brow} .component-name`);
        await p.page.hover("#componentsTitle");
        same(`${label}: the sheave let go`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // each hovered where the pointer finds it: the gears at a tooth, the
        // slot at a wall's middle, the thread at its spoke's middle
        const findAt = async (pts: number[][], want: (r: any) => boolean): Promise<{ x: number; y: number } | null> => {
          for (const q of pts) {
            const c = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${q.join(", ")})`);
            if (c.x < 0 || c.y < 0 || c.x > w || c.y > h) continue;
            if (want(await p.ev<any>(`window.__involve.pickAt(${c.x}, ${c.y})`))) return c;
          }
          return null;
        };
        const sd = (await p.ev<{ drawn: { spoke: number[][] }[] }>("window.__involve.screws()")).drawn[0]!;
        const wall = (await pd()).pins[slot]!.walls!;
        const mids = (l: number[][]): number[][] => {
          const out: number[][] = [];
          for (let t = 0.1; t < 1; t += 0.1) out.push([0, 1, 2].map((i) => l[0]![i]! + t * (l[1]![i]! - l[0]![i]!)));
          return out;
        };
        for (const [what, pts, want, word] of [
          ["the gears", (await cd()).couplings[0]!.lines!.flat(), (r: any) => r.coupling === 0, "drawn as gears, the scene's"],
          ["the slot", [...mids(wall[0]!), ...mids(wall[1]!)], (r: any) => r.pin === slot, "diameter "],
          ["the thread", mids(sd.spoke), (r: any) => r.screw === 0, "thread diameter "],
        ] as const) {
          const at = await findAt(pts as number[][], want);
          expect(at, `${label}: a point of ${what} the pointer finds`).not.toBeNull();
          await p.page.mouse.move(at!.x, at!.y);
          await p.page.waitForTimeout(150);
          const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
          expect(tip.hidden, `${what}: its tooltip shown`).toBe(false);
          expect(tip.text, what).toContain(word);
          same(`${label}: ${what} hovered`, base, await still(p), false);
          await p.shot(`noshift_${w}_${scheme}_turning_hover_${what.replace("the ", "")}`);
          await p.page.mouse.move(1, h - 1);
        }
        await p.page.selectOption("#plotQuantity", "coupling_force:0");
        expect((await p.ev<any>("window.__involve.plot()")).key).toBe("coupling_force:0");
        same(`${label}: coupling_force:0 plotted`, base, await still(p));
        await p.shot(`noshift_${w}_${scheme}_turning_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await served.stop();
      }
    });
  }
}

// Item 22 (rung AH.5; AH.2's note 3): the run's own framing never fits
// the events' line, whichever comes first (main.ts homeIfUntouched).
test("the home view is the same whether the run's events come before its framing or after, 13-sheath-core at 1400 x 900", async ({ browser }) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-shell-order-"));
  const src = path.join(REPO, "docs", "examples", "13-sheath-core");
  const ex = path.join(dir, "13-sheath-core");
  fs.cpSync(src, ex, { recursive: true });
  execFileSync(BINARY, ["run", path.join(ex, "scene.json")], { cwd: ex, stdio: "ignore" });
  const own = await startServer([dir]);
  try {
    const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string }[] };
    const id = list.runs.find((r) => r.kind !== "scene")?.id ?? "";
    expect(id, JSON.stringify(list)).not.toBe("");
    const open = async (lineFirst: boolean): Promise<{ framed: unknown; still: Still; line: boolean }> => {
      const p = await Page.make(browser, { viewport: { width: 1400, height: 900 }, colorScheme: "dark" });
      try {
        if (lineFirst)
          await p.ctx.addInitScript(() => {
            const keep = (): void => {
              const l = document.getElementById("eventLine");
              const h = document.getElementById("eventHint");
              if (!l || !h) return;
              if (l.hidden) l.hidden = false;
              if (h.hidden) h.hidden = false;
              if (!h.textContent) h.textContent = "2 events: choose one in the Events list or on the track to go to its frame";
            };
            new MutationObserver(keep).observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
          });
        await p.page.goto(`${own.url}?run=${encodeURIComponent(id)}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(400);
        expect((await p.state()).error).toBeNull();
        const lay = await p.ev<{ framed: unknown }>("window.__involve.layout()");
        const line = !(await p.ev<boolean>("document.getElementById('eventLine').hidden"));
        return { framed: lay.framed, still: await still(p), line };
      } finally {
        await p.close();
      }
    };
    const usual = await open(false);
    const first = await open(true);
    expect(first.line, "the line shown").toBe(true);
    expect(first.framed, "the free area the run's framing used").toEqual(usual.framed);
    same("13-sheath-core opened with its events' line first", usual.still, first.still);
  } finally {
    await own.stop();
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// Item 23 (rung AH.6, 1.23.0; ground rule 11, each new drawing added to
// M.1's test): the showing fixture's stop, contact, band and force laws
// held as item 21 holds the turning parts.
type ShowPart = { list: string; k: number; key: string; plot: string; drawn: () => Promise<unknown>; hover: () => Promise<number[][]>; want: (r: any) => boolean; word: string };
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on the showing fixture's stop, contact, band and force laws while their rows hide, show and choose them, each hovered and plotted, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      for (const name of ["17-latch", "20-belt", "22-lid"] as const) {
        const served = await showingServed(name);
        const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
        try {
          const sc = served.scene as any;
          // the latch at its contact's largest force (the mark drawn), the
          // others at a third of the run
          let frame = Math.round((sc.scenario.duration * sc.scenario.output_rate) / 3);
          if (name === "17-latch") {
            const normal = served.tendon.num("contact_normal");
            frame = 0;
            for (let k = 0; k < normal.length; k++) if (normal[k]! > normal[frame]!) frame = k;
          }
          await p.page.goto(`${served.url}?run=${encodeURIComponent(served.run)}&frame=${frame}`);
          await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
          await p.page.waitForTimeout(350);
          expect((await p.state()).error).toBeNull();
          for (const v of VIEWS) {
            const lay = await p.ev<any>("window.__involve.layout()");
            if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
          }
          const label = `${w} x ${h} ${scheme} (${name})`;
          const segs = (lines: number[][][]): number[][] => {
            const out: number[][] = [];
            for (const l of lines) for (let j = 1; j < l.length; j++) for (const t of [0.5, 0.25, 0.75]) out.push([0, 1, 2].map((i) => l[j - 1]![i]! + t * (l[j]![i]! - l[j - 1]![i]!)));
            return out;
          };
          const parts: ShowPart[] = [];
          if (name === "17-latch") {
            const st = await p.ev<any>("window.__involve.stops()");
            expect(st.stops[0].colour, "the stop's colour").toBe(sc.stops[0].color);
            const ct = await p.ev<any>("window.__involve.contacts()");
            expect(ct.contacts[0].colour, "the contact's colour").toBe(sc.contacts[0].color);
            parts.push({ list: "#stopList", k: 0, key: "stop:0", plot: "stop:0", drawn: async () => (await p.ev<any>("window.__involve.stops()")).stops[0].lines, hover: async () => segs((await p.ev<any>("window.__involve.stops()")).stops[0].lines), want: (r) => r.stop === 0, word: "deep, the scene's" });
            parts.push({ list: "#contactList", k: 0, key: "contact:0", plot: "contact_normal:0", drawn: async () => (await p.ev<any>("window.__involve.contacts()")).contacts[0].centre, hover: async () => [(await p.ev<any>("window.__involve.contacts()")).contacts[0].centre], want: (r) => r.contact === 0, word: `colour ${sc.contacts[0].color} from the scene` });
          } else if (name === "20-belt") {
            const c = (await p.ev<any[]>("window.__involve.cablesDrawn()"))[0];
            expect(c.band?.half, "the band").toBe(sc.cords[0].width / 2);
            parts.push({ list: "#cableList", k: 0, key: "cable:0", plot: "tension:0", drawn: async () => (await p.ev<any[]>("window.__involve.cablesDrawn()"))[0]?.rings || null, hover: async () => { const r = (await p.ev<any[]>("window.__involve.ropes()"))[0]; const out: number[][] = []; for (let k = 0; k < r.points.length / 3; k += 4) out.push([r.points[3 * k], r.points[3 * k + 1], r.points[3 * k + 2]]); return out; }, want: (r) => r.cable === 0, word: "drawn as a band" });
          } else {
            const f = await p.ev<any>("window.__involve.forces()");
            expect(f.forces[0].colour, "the damper's colour").toBe(sc.forces[0].color);
            parts.push({ list: "#forceList", k: 0, key: "force_law:0", plot: "force_law_force:0", drawn: async () => (await p.ev<any>("window.__involve.forces()")).forces[0].lines, hover: async () => segs((await p.ev<any>("window.__involve.forces()")).forces[0].lines), want: (r) => r.force === 0, word: "across its line, the scene's" });
          }
          const base = await still(p);
          await p.ev(`window.__involve.togglePanel("bodies")`);
          same(`${label}: Components opened`, base, await still(p));
          for (const part of parts) {
            const row = `${part.list} .component-item:nth-child(${part.k + 1})`;
            await p.page.hover(row);
            await p.page.waitForTimeout(100);
            same(`${label}: ${part.key}'s row pointed at`, base, await still(p), false);
            await p.page.click(`${row} input[type=checkbox]`);
            expect(await part.drawn(), `${part.key} hidden`).toBeFalsy();
            same(`${label}: ${part.key} hidden`, base, await still(p), false);
            await p.page.click(`${row} input[type=checkbox]`);
            expect(await part.drawn(), `${part.key} shown again`).toBeTruthy();
            await p.page.click(`${row} .component-name`);
            expect((await p.ev<any>("window.__involve.selection()")).key).toBe(part.key);
            same(`${label}: ${part.key} chosen from its row`, base, await still(p), false);
            await p.shot(`noshift_${w}_${scheme}_showing_${name}_${part.key.replace(":", "")}_chosen`);
            await p.page.click(`${row} .component-name`);
            expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
            await p.page.hover("#componentsTitle");
            same(`${label}: ${part.key} let go`, base, await still(p));
          }
          await p.ev(`window.__involve.togglePanel("bodies")`);
          same(`${label}: Components closed`, base, await still(p));
          for (const part of parts) {
            let at: { x: number; y: number } | null = null;
            for (const q of await part.hover()) {
              const c = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${q.join(", ")})`);
              if (c.x < 0 || c.y < 0 || c.x > w || c.y > h) continue;
              if (part.want(await p.ev<any>(`window.__involve.pickAt(${c.x}, ${c.y})`))) {
                at = c;
                break;
              }
            }
            expect(at, `${label}: a point of ${part.key} the pointer finds`).not.toBeNull();
            await p.page.mouse.move(at!.x, at!.y);
            await p.page.waitForTimeout(150);
            const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
            expect(tip.hidden, `${part.key}: its tooltip shown`).toBe(false);
            expect(tip.text, part.key).toContain(part.word);
            same(`${label}: ${part.key} hovered`, base, await still(p), false);
            await p.shot(`noshift_${w}_${scheme}_showing_${name}_hover_${part.key.replace(":", "")}`);
            await p.page.mouse.move(1, h - 1);
            await p.page.selectOption("#plotQuantity", part.plot);
            expect((await p.ev<any>("window.__involve.plot()")).key).toBe(part.plot);
            same(`${label}: ${part.plot} plotted`, base, await still(p));
            await p.page.selectOption("#plotQuantity", "");
            same(`${label}: the plot let go`, base, await still(p));
          }
          same(`${label}: every panel closed`, base, await still(p), false);
          expect(p.errors).toEqual([]);
        } finally {
          await p.close();
          await served.stop();
        }
      }
    });
  }
}

// Item 24 (rung AH.7, 1.23.0; ground rule 11): the Components panel's
// choices, a colour for the session and "Parts drawn", with the panels
// open and closed.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still while a row's colour is chosen and given back and the parts are drawn as the rule sizes and as the scene says, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const served = await showingServed("17-latch");
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const normal = served.tendon.num("contact_normal");
        let frame = 0;
        for (let k = 0; k < normal.length; k++) if (normal[k]! > normal[frame]!) frame = k;
        await p.page.goto(`${served.url}?run=${encodeURIComponent(served.run)}&frame=${frame}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        const label = `${w} x ${h} ${scheme}`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        const stop0 = (await p.ev<any>("window.__involve.stops()")).stops[0].colour;
        for (const [row, hex] of [
          ["#stopList .component-item:nth-child(1)", "#3a9f5c"],
          ["#bodyList .component-item:nth-child(2)", "#9f3a8c"],
        ] as const) {
          await p.page.hover("#componentsTitle");
          await p.page.locator(`${row} .component-pick`).fill(hex);
          expect(await p.ev<string>(`document.querySelector(${JSON.stringify(`${row} .component-color`)}).dataset.colour`)).toBe(hex);
          same(`${label}: ${row} coloured ${hex}`, base, await still(p), false);
        }
        expect((await p.ev<any>("window.__involve.stops()")).stops[0].colour).toBe("#3a9f5c");
        await p.shot(`noshift_${w}_${scheme}_choices_coloured`);
        await p.page.click("#resetColours");
        expect((await p.ev<any>("window.__involve.stops()")).stops[0].colour).toBe(stop0);
        await p.page.hover("#componentsTitle");
        same(`${label}: the colours given back`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("settings")`);
        same(`${label}: Settings opened`, base, await still(p));
        // the stop's block as drawn (its lines: its depth behind the face)
        const block = async (): Promise<string> => JSON.stringify((await p.ev<any>("window.__involve.stops()")).stops[0].lines);
        const deep = await block();
        await p.page.selectOption("#set-partsDrawn", "rule");
        expect((await p.ev<any>("window.__involve.choices()")).parts).toBe("rule");
        expect(await block(), "the stop's block at the rule's depth").not.toBe(deep);
        same(`${label}: the parts as the rule sizes`, base, await still(p), false);
        await p.shot(`noshift_${w}_${scheme}_choices_rule`);
        await p.page.selectOption("#set-partsDrawn", "scene");
        expect(await block(), "the stop's block at the scene's depth again").toBe(deep);
        same(`${label}: the parts as the scene says again`, base, await still(p));
        await p.ev(`window.__involve.togglePanel("settings")`);
        same(`${label}: every panel closed`, base, await still(p));
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await served.stop();
      }
    });
  }
}

// Item 25 (rung AH.9, 1.23.0; ground rule 11, each new drawing added to
// M.1's test): the bodies drawn as their shapes held as item 21 holds the
// turning parts.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on the bodies drawn as their shapes while their rows hide, show and choose them, each hovered and the car's travel plotted, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      const served = await shapesServed();
      const sc = served.scene;
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const FRAME = Math.round((sc.scenario.duration * sc.scenario.output_rate) / 2);
        await p.page.goto(`${served.url}?run=${encodeURIComponent(served.run)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        type M = { body: number; shown: boolean; lo: number[]; hi: number[] };
        const meshes = (): Promise<M[]> => p.ev("window.__involve.meshes()");
        const shownOf = async (i: number): Promise<boolean | undefined> => (await meshes()).find((m) => m.body === i)?.shown;
        // each drawn as its shape before the base is taken
        expect((await meshes()).map((m) => m.body), "every body drawn as its shape").toEqual(sc.bodies.map((_: unknown, i: number) => i));
        const label = `${w} x ${h} ${scheme} (shapes)`;
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        for (let i = 0; i < sc.bodies.length; i++) {
          const name = sc.bodies[i].name;
          const row = `#bodyList .component-item:nth-child(${i + 1})`;
          await p.page.hover(row);
          await p.page.waitForTimeout(100);
          same(`${label}: ${name}'s row pointed at`, base, await still(p), false);
          await p.page.click(`${row} input[type=checkbox]`);
          expect(await shownOf(i), `${name} hidden`).toBe(false);
          same(`${label}: ${name} hidden`, base, await still(p), false);
          await p.page.click(`${row} input[type=checkbox]`);
          expect(await shownOf(i), `${name} shown again`).toBe(true);
          await p.page.click(`${row} .component-name`);
          expect((await p.ev<any>("window.__involve.selection()")).key).toBe(`body:${i}`);
          same(`${label}: ${name} chosen from its row`, base, await still(p), false);
          await p.shot(`noshift_${w}_${scheme}_shapes_${name}_chosen`);
          await p.page.click(`${row} .component-name`);
          expect((await p.ev<any>("window.__involve.selection()")).key).toBe("");
          await p.page.hover("#componentsTitle");
          same(`${label}: ${name} let go`, base, await still(p));
        }
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components closed`, base, await still(p));
        // each hovered at its middle, where the pointer finds it
        for (const m of await meshes()) {
          const name = sc.bodies[m.body].name;
          const mid = [0, 1, 2].map((a) => (m.lo[a]! + m.hi[a]!) / 2);
          const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(", ")})`);
          expect((await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`)).body, `${label}: ${name} under the pointer`).toBe(m.body);
          await p.page.mouse.move(at.x, at.y);
          await p.page.waitForTimeout(150);
          const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
          expect(tip.hidden, `${name}: its tooltip shown`).toBe(false);
          expect(tip.text, name).toContain(`drawn as its shape, a ${sc.bodies[m.body].shape.type}`);
          same(`${label}: ${name} hovered`, base, await still(p), false);
          await p.shot(`noshift_${w}_${scheme}_shapes_hover_${name}`);
          await p.page.mouse.move(1, h - 1);
        }
        const car = sc.bodies.findIndex((b: { name: string }) => b.name === "Car");
        await p.page.selectOption("#plotQuantity", `coordinate:${car}`);
        expect((await p.ev<any>("window.__involve.plot()")).key).toBe(`coordinate:${car}`);
        same(`${label}: the car's travel plotted`, base, await still(p));
        await p.shot(`noshift_${w}_${scheme}_shapes_plot`);
        await p.page.selectOption("#plotQuantity", "");
        same(`${label}: the plot let go`, base, await still(p));
        same(`${label}: every panel closed`, base, await still(p), false);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await served.stop();
      }
    });
  }
}

// Item 26 (rung AN.8, 2.0.0's item 4; ground rule 11, each new panel added
// to M.1's test): the Symbols section's stops switch on a meshed stop,
// held as item 25 holds the shapes; then a box scene's blocks drawn by
// default (decision 11), its picture the legibility record.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [1000, 700],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still while the Symbols section draws a meshed stop's blocks and takes them away, and a box scene's blocks are drawn by default, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      type D = { stops: { lines: number[][][] | null }[]; visible: boolean[] };
      const blocks = async (p: Page): Promise<(number[][][] | null)[]> => (await p.ev<D>("window.__involve.stops()")).stops.map((x) => x.lines);
      const openAt = async (p: Page, url: string, run: string, sc: Record<string, any>): Promise<void> => {
        const FRAME = Math.round((sc.scenario.duration * sc.scenario.output_rate) / 3);
        await p.page.goto(`${url}?run=${encodeURIComponent(run)}&frame=${FRAME}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
      };
      const latch = await exampleServed("17-latch");
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        await openAt(p, latch.url, latch.run, latch.scene);
        const label = `${w} x ${h} ${scheme} (symbols)`;
        // the stop listed and shown, its blocks not drawn: both faces' bodies are meshed
        const d0 = await p.ev<D>("window.__involve.stops()");
        expect(d0.stops.length, "17-latch's stop").toBe(1);
        expect(d0.visible, "its row shown").toEqual([true]);
        expect(await blocks(p), "no block drawn by default on its meshed bodies").toEqual([null]);
        expect((await p.ev<any>("window.__involve.symbols()")).mask.stops, "both faces off by the default").toEqual([[false, false]]);
        await p.shot(`noshift_${w}_${scheme}_symbols_latch_default`);
        const base = await still(p);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: View opened`, base, await still(p));
        const sw = await p.ev<any>("window.__involve.symbols()");
        expect(sw.switches.map((x: { kind: string }) => x.kind), "a switch for each kind the latch has").toEqual(["springs", "stops", "contacts"]);
        expect(sw.switches.every((x: { value: string }) => x.value === "scene"), "each as the scene says").toBe(true);
        // folded at start, so the events list keeps the View's free height
        expect(await p.page.locator("#symbolsBody").isHidden(), "Symbols folded at start").toBe(true);
        await p.page.click("#secSymbols");
        expect(await p.page.locator("#symbolsBody").isVisible()).toBe(true);
        same(`${label}: Symbols unfolded`, base, await still(p), false);
        await p.page.click("#secSymbols");
        expect(await p.page.locator("#symbolsBody").isHidden()).toBe(true);
        same(`${label}: Symbols folded`, base, await still(p), false);
        await p.page.click("#secSymbols");
        expect(await p.page.locator("#symbolsBody").isVisible()).toBe(true);
        same(`${label}: Symbols unfolded again`, base, await still(p), false);
        // all drawn: both blocks, the picture changed by design, nothing moved
        await p.page.selectOption("#symbols-stops", "on");
        const on = await blocks(p);
        expect(on[0], "the blocks drawn").not.toBeNull();
        expect(on[0]!.length, "lines of both blocks").toBeGreaterThan(0);
        const drawn = await still(p);
        same(`${label}: the stops all drawn`, base, drawn, false);
        expect(drawn.pixels, `${label}: the blocks change the picture`).not.toBe(base.pixels);
        await p.shot(`noshift_${w}_${scheme}_symbols_latch_on`);
        await p.page.selectOption("#symbols-stops", "off");
        expect(await blocks(p), "none drawn").toEqual([null]);
        same(`${label}: the stops none drawn`, base, await still(p), false);
        await p.page.selectOption("#symbols-stops", "scene");
        expect(await blocks(p), "as the scene says: none again").toEqual([null]);
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: View closed, the picture as it was`, base, await still(p));
        // the stop still reports its force and is listed (its row in Components)
        expect((await p.ev<D>("window.__involve.stops()")).visible).toEqual([true]);
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await latch.stop();
      }
      // a box scene stays legible: the magnet latch's blocks drawn by default
      const boxes = await exampleServed("magnet_latch", "cases");
      const q = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        await openAt(q, boxes.url, boxes.run, boxes.scene);
        expect((await blocks(q))[0], "the magnet latch's blocks drawn by default on its box bodies").not.toBeNull();
        expect((await q.ev<any>("window.__involve.symbols()")).mask.stops).toEqual([[true, true]]);
        // looked at from four times its blocks' reach, as item 20 looks at it (the home view is
        // framed by the whole run, the stop a few pixels across)
        const st = (await q.ev<{ stops: { lines: number[][][]; centres: number[][] }[] }>("window.__involve.stops()")).stops[0]!;
        const c0 = st.centres[0]!;
        let reach = 0;
        for (const line of st.lines) for (const x of line) reach = Math.max(reach, Math.hypot(x[0]! - c0[0]!, x[1]! - c0[1]!, x[2]! - c0[2]!));
        await q.ev(`window.__involve.focus(${c0.join(", ")}, ${4 * reach * (w < 600 ? 1.5 : 1)})`);
        await q.page.waitForTimeout(350);
        await q.shot(`noshift_${w}_${scheme}_symbols_boxes_default`);
        expect(q.errors).toEqual([]);
      } finally {
        await q.close();
        await boxes.stop();
      }
    });
  }
}

// Item 27 (rung AN.10, 2.0.0's item 4; ground rule 11): the scene of every
// size, held as item 26 holds the Symbols section, its coupling chosen and
// hovered with the sizes named.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on the scene of every size while a coupling is chosen and hovered with its sizes named and the couplings' symbols switched, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      type C = { couplings: { name: string; lines: number[][][] | null }[] };
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-sizes-"));
      fs.mkdirSync(path.join(dir, "alone"));
      fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", "sizes.json"), path.join(dir, "alone", "scene.json"));
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
        const alone = list.runs.find((r) => r.path.startsWith("alone/") && r.kind === "scene")!.id;
        await p.page.goto(`${own.url}?run=${encodeURIComponent(alone)}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        const label = `${w} x ${h} ${scheme} (sizes)`;
        const drawn = async (): Promise<boolean[]> => (await p.ev<C>("window.__involve.couplings()")).couplings.map((c) => c.lines !== null);
        expect(await drawn(), "every coupling drawn (no body has a mesh or shape)").toEqual([true, true, true, true, true, true, true]);
        await p.shot(`noshift_${w}_${scheme}_sizes`);
        const base = await still(p);
        // a coupling chosen: its card names its sizes and whose
        await p.ev(`window.__involve.choose("coupling", 1)`);
        const ro = await p.ev<{ shown: string | null }>("window.__involve.readout()");
        expect(ro.shown).toContain("drawn at: as a gear pair, the scene's; plane 20.00 mm along Arbor's axis, the scene's");
        same(`${label}: a coupling chosen`, base, await still(p), false);
        await p.ev(`window.__involve.choose(null)`);
        same(`${label}: the coupling let go`, base, await still(p));
        // the belt's span hovered: its tooltip names its sizes
        const belt = (await p.ev<C>("window.__involve.couplings()")).couplings[2]!;
        const span = belt.lines!.filter((l) => l.length === 2).at(-1)!;
        const mid = [0, 1, 2].map((i) => (span[0]![i]! + span[1]![i]!) / 2);
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(250);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, `${label}: the belt's tooltip`).toBe(false);
        expect(tip.text).toContain("drawn at: as a belt over two pulleys, the scene's; plane through Driven's origin, the rule's");
        same(`${label}: the belt hovered`, base, await still(p), false);
        await p.page.mouse.move(2, h - 2);
        await p.page.waitForTimeout(250);
        same(`${label}: the belt left`, base, await still(p));
        // the couplings' symbols switched: none, all, as the scene says
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: View opened`, base, await still(p));
        if (await p.page.locator("#symbolsBody").isHidden()) await p.page.click("#secSymbols");
        await p.page.selectOption("#symbols-couplings", "off");
        expect(await drawn(), "none drawn").toEqual([false, false, false, false, false, false, false]);
        const off = await still(p);
        same(`${label}: the couplings none drawn`, base, off, false);
        expect(off.pixels, `${label}: the couplings gone from the picture`).not.toBe(base.pixels);
        await p.page.selectOption("#symbols-couplings", "on");
        expect(await drawn()).toEqual([true, true, true, true, true, true, true]);
        same(`${label}: the couplings all drawn`, base, await still(p), false);
        await p.page.selectOption("#symbols-couplings", "scene");
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: View closed, the picture as it was`, base, await still(p));
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}

// Item 28 (rung AN.11, 2.0.0's item 4; ground rule 11): the loads drawn and
// listed with show and hide, and a modelled drum's barrel drawn on its mesh,
// held as item 27 holds the sizes.
for (const scheme of ["dark", "light"] as const) {
  for (const [w, h] of [
    [1400, 860],
    [360, 740],
  ] as const) {
    test(`the 3-D view stays still on the loads' scene while a load's arrow is hovered, its row hovered and its box toggled, and the loads' symbols switched, ${w} x ${h}, ${scheme}`, async ({ browser }) => {
      type L = { loads: { name: string; tip: number[] | null; tail: number[] | null; length: number | null; lines: number[][][] | null; colour: string | null }[]; scale: number; peak: number; marked: number | null; visible: boolean[]; rows: string[]; boxes: boolean[]; mark: { index: number } | null };
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), "involve-e2e-loads-"));
      fs.mkdirSync(path.join(dir, "alone"));
      for (const [from, to] of [
        ["loads.json", "scene.json"],
        ["drum.stl", "drum.stl"],
      ]) fs.copyFileSync(path.join(REPO, "ui", "e2e", "fixtures", from!), path.join(dir, "alone", to!));
      const own = await startServer([dir]);
      const p = await Page.make(browser, { viewport: { width: w, height: h }, colorScheme: scheme });
      try {
        const list = (await (await fetch(own.url + "api/runs")).json()) as { runs: { id: string; kind: string; path: string }[] };
        const alone = list.runs.find((r) => r.path.startsWith("alone/") && r.kind === "scene")!.id;
        await p.page.goto(`${own.url}?run=${encodeURIComponent(alone)}`);
        await p.page.waitForFunction("(() => { const s = window.__involve && window.__involve.state(); return s && (s.error || (s.run && s.ready && s.complete)); })()", undefined, { timeout: 120_000 });
        await p.page.waitForTimeout(350);
        expect((await p.state()).error).toBeNull();
        for (const v of VIEWS) {
          const lay = await p.ev<any>("window.__involve.layout()");
          if (lay.panels[v]) await p.ev(`window.__involve.togglePanel(${JSON.stringify(v)})`);
        }
        const label = `${w} x ${h} ${scheme} (loads)`;
        const loads = (): Promise<L> => p.ev<L>("window.__involve.loads()");
        // both arrows drawn, each |F| / F_max of the scale: 1 N and 1.5 N of 2 N at t = 0
        const l0 = await loads();
        expect(l0.peak).toBe(2);
        expect(l0.loads.map((l) => l.name)).toEqual(["load 1", "load 2"]);
        expect(Math.abs(l0.loads[0]!.length! - 0.5 * l0.scale)).toBeLessThan(1e-12);
        expect(Math.abs(l0.loads[1]!.length! - 0.75 * l0.scale)).toBeLessThan(1e-12);
        // load 2 in the scene's colour, load 1 in the loads' (the gravity arrow's)
        expect(l0.loads[1]!.colour).toBe("#2a9d8f");
        expect(l0.loads[0]!.colour).toBe(scheme === "dark" ? "#f0c040" : "#a86e00");
        // the drum's barrel drawn on its mesh, the scene's 30 mm long
        const glyphs = await p.ev<{ role: string; body: number; length: number; visible: boolean }[]>("window.__involve.glyphs()");
        const drum = glyphs.find((g) => g.role === "drum");
        expect(drum, "the modelled drum's barrel").toBeDefined();
        expect(drum!.length).toBe(0.03);
        expect(drum!.visible).toBe(true);
        console.log(`${label}: scale ${l0.scale.toFixed(4)} m, arrows ${l0.loads.map((l) => l.length!.toFixed(4)).join(", ")} m, the barrel ${drum!.length} m`);
        await p.shot(`noshift_${w}_${scheme}_loads`);
        const base = await still(p);
        // the drum's arrow hovered: its tooltip names its force and share, its row marked
        const shaft = l0.loads[1]!.lines![0]!;
        const mid = [0, 1, 2].map((i) => (shaft[0]![i]! + shaft[1]![i]!) / 2);
        const at = await p.ev<{ x: number; y: number }>(`window.__involve.toClient(${mid.join(", ")})`);
        await p.page.mouse.move(at.x, at.y);
        await p.page.waitForTimeout(250);
        const tip = await p.ev<{ hidden: boolean; text: string }>("window.__involve.tooltip()");
        expect(tip.hidden, `${label}: the load's tooltip`).toBe(false);
        expect(tip.text).toContain("load 2");
        expect(tip.text).toContain("arrow 0.75 of the largest load's");
        expect((await loads()).marked).toBe(1);
        // attempt 4 (the stop's peer): a click there chooses it
        const pick = await p.ev<any>(`window.__involve.pickAt(${at.x}, ${at.y})`);
        expect(pick.load, `${label}: load 2 under the pointer`).toBe(1);
        expect(pick.chooses, `${label}: a click chooses load 2`).toEqual({ kind: "load", index: 1 });
        await p.shot(`noshift_${w}_${scheme}_loads_hovered`);
        same(`${label}: the load hovered`, base, await still(p), false);
        await p.page.mouse.move(2, h - 2);
        await p.page.waitForTimeout(250);
        expect((await loads()).marked).toBeNull();
        same(`${label}: the load left`, base, await still(p));
        // the Components view: the Loads section's rows, hovered and toggled
        await p.ev(`window.__involve.togglePanel("bodies")`);
        same(`${label}: Components opened`, base, await still(p));
        const row = (k: number): string => `#loadList .component-item:nth-child(${k + 1})`;
        await p.page.locator("#secLoads").scrollIntoViewIfNeeded();
        await p.page.hover(row(0));
        await p.page.waitForTimeout(150);
        const hov = await loads();
        expect(hov.marked).toBe(0);
        expect(hov.rows[0]).toContain("hovered");
        same(`${label}: a load's row hovered`, base, await still(p), false);
        await p.page.click(`${row(1)} input[type=checkbox]`);
        await p.page.hover("#secLoads");
        await p.page.waitForTimeout(150);
        const off = await loads();
        expect(off.visible).toEqual([true, false]);
        expect(off.boxes).toEqual([true, false]);
        expect(off.loads[1]!.tip).toBeNull();
        // the run card counts them, as it counts the stops (attempt 4)
        const card = (): Promise<string> => p.ev("document.getElementById('info').textContent");
        expect(await card()).toContain("Loads: 2 (1 of 2 shown)");
        await p.shot(`noshift_${w}_${scheme}_loads_hidden`);
        const hidden = await still(p);
        same(`${label}: load 2 hidden`, base, hidden, false);
        await p.page.click(`${row(1)} input[type=checkbox]`);
        await p.page.hover("#secLoads");
        await p.page.waitForTimeout(150);
        expect((await loads()).visible).toEqual([true, true]);
        expect(await card()).toContain("Loads: 2");
        expect(await card()).not.toContain("of 2 shown");
        // attempt 4: a click on its row's name chooses it, its arrow drawn
        // again in the selection's colour, its read-out its force from the
        // table; a second click lets it go and the picture is as it was
        await p.page.click(`${row(0)} .component-name`);
        await expect.poll(async () => (await p.ev<any>("window.__involve.selection()")).key, { message: `${label}: load 1 chosen from its row` }).toBe("load:0");
        expect((await loads()).mark?.index, `${label}: load 1's mark drawn`).toBe(0);
        const ro = await p.ev<{ shown: string | null }>("window.__involve.readout()");
        expect(ro.shown, `${label}: load 1's read-out`).toContain("load 1 (load)");
        expect(ro.shown).toContain("from the scene's table");
        await p.shot(`noshift_${w}_${scheme}_loads_chosen`);
        same(`${label}: load 1 chosen`, base, await still(p), false);
        await p.page.click(`${row(0)} .component-name`);
        await expect.poll(async () => (await p.ev<any>("window.__involve.selection()")).key, { message: `${label}: load 1 let go` }).toBe("");
        expect((await loads()).mark).toBeNull();
        // its swatch carries the colour picker, as a stop's: a colour for the session
        await p.page.locator(`${row(0)} .component-pick`).fill("#ff00ff");
        await expect.poll(async () => (await loads()).loads[0]!.colour, { message: `${label}: load 1 in its chosen colour` }).toBe("#ff00ff");
        await p.page.click("#resetColours");
        await expect.poll(async () => (await loads()).loads[0]!.colour, { message: `${label}: load 1's colour given back` }).toBe(l0.loads[0]!.colour);
        await p.page.hover("#secLoads");
        await p.ev(`window.__involve.togglePanel("bodies")`);
        await p.page.mouse.move(2, h - 2);
        await p.page.waitForTimeout(150);
        same(`${label}: Components closed, the picture as it was`, base, await still(p));
        if (w >= 600) expect(hidden.pixels, `${label}: load 2 gone from the picture`).not.toBe(base.pixels);
        // the loads' symbols switched: none, then as the scene says
        await p.ev(`window.__involve.togglePanel("controls")`);
        same(`${label}: View opened`, base, await still(p));
        if (await p.page.locator("#symbolsBody").isHidden()) await p.page.click("#secSymbols");
        await p.page.selectOption("#symbols-loads", "off");
        expect((await loads()).loads.map((l) => l.tip)).toEqual([null, null]);
        same(`${label}: the loads none drawn`, base, await still(p), false);
        await p.page.selectOption("#symbols-loads", "scene");
        expect((await loads()).loads.every((l) => l.tip !== null)).toBe(true);
        await p.ev(`window.__involve.togglePanel("controls")`);
        await p.page.mouse.move(2, h - 2);
        await p.page.waitForTimeout(150);
        same(`${label}: View closed, the picture as it was`, base, await still(p));
        expect(p.errors).toEqual([]);
      } finally {
        await p.close();
        await own.stop();
        fs.rmSync(dir, { recursive: true, force: true });
      }
    });
  }
}
