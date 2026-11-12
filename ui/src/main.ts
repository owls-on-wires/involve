// The Involve viewer: wires the server's data (api.ts, frames.ts) to the
// 3-D view (viewer.ts), the file tree (filetree.ts) and the panels.  View only: nothing here changes a
// run.  ?run=ID&frame=N in the address bar opens a run at a frame (and is
// kept up to date, so a view can be shared or reloaded).

import "./style.css";
import { ApiError, getBinary, getEvents, getNodes, getRun, getRunList, meshUrl, type CableNodes, type NodeInfo, type NodesAnswer, type RunEvent, type RunListing, type RunSummary } from "./api";
import { decodeMesh, type Frame } from "./decode";
import { FrameStore } from "./frames";
import { SPEEDS, TimeAxis, defaultSpeed, eventTolerance } from "./playback";
import { planGlyphs } from "./glyphs";
import { NO_LOAD_TEXT, SLACK_COLOUR, SLACK_FRACTION, STORED_COLOUR, STORED_TEXT, formatNewtons, hasLoad } from "./tension";
import { canCarry, defaultReference, describe, fmtMm, refKey, referenceOptions, type Reference, type SectionMode, type SectionSettings } from "./section";
import { FileTree } from "./filetree";
import { Viewer } from "./viewer";

// Meshes fetched at once: the server decimates a big STL on first request
// (seconds for r4's drum), so a few in parallel keep the rest coming.
const MESH_PARALLEL = 3;
// The mesh detail choices: fractions of the server's display level
// (display_faces, 50 000 faces a body), for a slow GPU - or a software
// renderer, where triangles are what a frame costs.
const DETAIL_FRACTIONS = [1, 0.4, 0.1] as const;
// Shift + arrow steps this many frames.
const BIG_STEP = 10;
// The section's "move" slider: this many steps over its range.
const OFFSET_STEPS = 1000;

const $ = <T extends HTMLElement = HTMLElement>(id: string): T => {
  const e = document.getElementById(id);
  if (!e) throw new Error(`#${id} missing`);
  return e as T;
};

const viewer = new Viewer($("view"));

interface State {
  runs: RunListing[];
  run: RunSummary | null;
  events: RunEvent[];
  store: FrameStore | null;
  axis: TimeAxis | null;
  frame: number; // the frame being shown
  want: number; // the frame asked for (may not be loaded yet)
  playing: boolean;
  speed: number; // index into SPEEDS
  simTime: number; // playback clock, simulated seconds
  generation: number; // bumped per run load: late answers for an old run are dropped
  meshesPending: number;
  ready: boolean; // the run's first frame and every mesh are drawn
  detail: number; // index into DETAIL_FRACTIONS
  error: string | null; // the error page's detail, when a run could not be shown
}
const S: State = {
  runs: [], run: null, events: [], store: null, axis: null, frame: 0, want: 0,
  playing: false, speed: 0, simTime: 0, generation: 0, meshesPending: 0, ready: false, detail: 0,
  error: null,
};

// ---- status line ---------------------------------------------------------

function status(msg: string | null, error = false): void {
  const el = $("status");
  el.hidden = !msg;
  el.textContent = msg ?? "";
  el.classList.toggle("error", error);
  if (error && msg) console.warn(msg); // a warning, not an error: a refused run is data, not a bug
}

const errText = (e: unknown): string => (e instanceof ApiError || e instanceof Error ? e.message : String(e));

// ---- the error page (rung V.5) ---------------------------------------------

/** What the server's refusal means to someone looking at a run, by status. */
function errorHint(code: number | null): string {
  switch (code) {
    case 422:
      return "The server read the file and refused it: it is not a run this viewer can read (the detail above says what). Pick another run, or write the file again with Involve.";
    case 404:
      return "There is no such run under the server's roots: it was moved or deleted. Pick another run.";
    case 503:
      return "The server is busy or shutting down: try again in a moment.";
    case 400:
    case 414:
      return "The server refused the request as larger than its limits.";
    case null:
      return "The server could not be reached.";
    default:
      return "The server failed to answer; its log says why.";
  }
}

/** The error page over the view: the run, the server's own words, what it
 *  means, and a retry; `null` hides it. */
function runError(id: string | null, e: unknown = null): void {
  const el = $("runError");
  S.error = id === null ? null : errText(e);
  el.hidden = id === null;
  if (id === null) return;
  // a frame chunk's failure is a message naming the status ("frames 0..99:
  // 422 ..."): read it back from there
  const named = /\b([45]\d\d)\b/.exec(errText(e));
  const code = e instanceof ApiError ? e.status : e instanceof TypeError ? null : named ? Number(named[1]) : -1;
  $("runErrorRun").textContent = id;
  $("runErrorDetail").textContent = errText(e);
  $("runErrorHint").textContent = errorHint(code);
  $("runErrorRetry").onclick = () => void openRun(id, S.want);
  console.warn(`${id}: ${errText(e)}`); // data, not a bug: a warning
}

// ---- the file tree (rung N.2: tree.ts builds it, filetree.ts draws it) -------

// A click or Enter on an item opens it; an unreadable one too, onto its
// error page (the server's own words, as a run that fails while loading).
const files = new FileTree(
  {
    panel: $("files"), tree: $("tree"), filter: $<HTMLInputElement>("treeFilter"),
    refresh: $<HTMLButtonElement>("filesRefresh"), toggle: $<HTMLButtonElement>("filesToggle"), note: $("treeNote"),
  },
  // the run already open and shown is not loaded again (Enter or Space
  // on its row); one on its error page is (a retry)
  (id) => {
    if (id === S.run?.id && S.error === null) return;
    void openRun(id);
  },
);

/** The server's list asked for again (the refresh control): the tree
 *  rebuilt, the folders open as they were, the open run kept open - it is
 *  not reloaded, even if it has gone from the list. */
async function refreshList(): Promise<void> {
  const btn = $<HTMLButtonElement>("filesRefresh");
  btn.disabled = true;
  try {
    const list = await getRunList();
    S.runs = list.runs;
    files.setList(list.roots, list.runs);
  } catch (e) {
    status(`run list: ${errText(e)}`, true);
  } finally {
    btn.disabled = false;
  }
}

// ---- the body and cable lists (Serenity's component list) ------------------

function fillBodyList(run: RunSummary): void {
  const list = $("bodyList");
  list.innerHTML = "";
  run.bodies.forEach((b, i) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = "show / hide";
    cb.addEventListener("change", () => {
      viewer.setBodyVisible(i, cb.checked);
      syncSection(); // the section's range is over what is visible
    });
    const sw = document.createElement("div");
    sw.className = "component-color";
    sw.style.background = b.colour;
    sw.title = `${b.kind} (colour by kind)`;
    const name = document.createElement("div");
    name.className = "component-name";
    name.innerHTML = `${esc(b.name)}<span class="component-kind">${esc(b.kind)}</span>`;
    const mesh = b.mesh && "url" in b.mesh ? `${b.mesh.faces.toLocaleString()} faces in the STL` : b.mesh ? b.mesh.error : "no mesh";
    name.title = `${b.name}: ${b.kind}${b.material ? `, ${b.material}` : ""}; ${mesh}`;
    const op = document.createElement("input");
    op.type = "range";
    op.className = "component-opacity";
    op.min = "0";
    op.max = "1";
    op.step = "0.05";
    op.value = "1";
    op.title = "opacity (lower it to see the cords inside)";
    const ov = document.createElement("span");
    ov.className = "component-opacity-value";
    ov.textContent = "100%";
    op.addEventListener("input", () => {
      viewer.setBodyOpacity(i, Number(op.value));
      ov.textContent = `${Math.round(Number(op.value) * 100)}%`;
    });
    item.append(cb, sw, name, op, ov);
    list.appendChild(item);
  });
  if (!run.bodies.length) list.textContent = "none";

  const cl = $("cableList");
  cl.innerHTML = "";
  run.cables.forEach((c, j) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.addEventListener("change", () => viewer.setCableVisible(j, cb.checked));
    const name = document.createElement("div");
    name.className = "component-name";
    const peak = c.tension_max !== null ? `peak ${formatNewtons(c.tension_max)}` : "";
    name.innerHTML = `${esc(c.name)}<span class="component-kind">${peak}</span>`;
    name.title = `${c.name}: ${c.points ?? "?"} points, diameter ${c.diameter !== null ? (c.diameter * 1000).toPrecision(3) + " mm" : "?"}` +
      (c.break_load ? `, break load ${formatNewtons(c.break_load)}` : "");
    item.append(cb, name);
    cl.appendChild(item);
  });
  if (!run.cables.length) cl.textContent = "none";
}

/** The panels that describe a run emptied: under an error page they
 *  would describe the run open before it (seen in N.2's screenshots: the
 *  last run's bodies and legend beside "This run cannot be shown"). */
function clearPanels(): void {
  $("bodyList").textContent = "";
  $("cableList").textContent = "";
  $("legend").textContent = "";
  $("eventList").textContent = "";
  $("eventMarks").textContent = "";
  $("eventsBox").hidden = true;
}

function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

/** The legend: the tension scale (or why there is none), slack, and
 *  the cord stored on a drum where a cord has one (rung N.3). */
function fillLegend(run: RunSummary, drums: boolean): void {
  const el = $("legend");
  const stored = drums ? `<div class="stored"><i style="background:${STORED_COLOUR}"></i>${esc(STORED_TEXT)}</div>` : "";
  if (run.kind !== "trajectory" || !run.cables.length) {
    el.innerHTML = run.cables.length ? `<div class="title">Cables: routes as laid (no frames)</div>${stored}` : "";
    return;
  }
  if (!hasLoad(run.tension.max)) {
    // no cord carries load: words, no scale (its floor is not a measurement)
    el.innerHTML = `
    <div class="title">Cable tension</div>
    <div class="slack"><i style="background:${SLACK_COLOUR}"></i>${esc(NO_LOAD_TEXT)}</div>${stored}`;
    return;
  }
  const sc = viewer.tensionScale;
  const ticks = sc.ticks(3);
  el.innerHTML = `
    <div class="title">Cable tension (scale: this run's peak)</div>
    <div class="bar" style="background:${sc.cssGradient()}"></div>
    <div class="ticks">${ticks.map((t) => `<span>${t.label}</span>`).join("")}</div>
    <div class="slack"><i style="background:${SLACK_COLOUR}"></i>slack: at most ${formatNewtons(sc.slack)} (${SLACK_FRACTION * 100}% of peak), drawn thinner</div>${stored}`;
}

function fillEvents(): void {
  const list = $("eventList");
  const marks = $("eventMarks");
  list.innerHTML = "";
  marks.innerHTML = "";
  $("eventCount").textContent = S.run?.kind === "trajectory" ? `(${S.events.length})` : "";
  $("eventsBox").hidden = !S.run || S.run.kind !== "trajectory";
  const ax = S.axis;
  if (!ax) return;
  const span = ax.t1 - ax.t0 || 1;
  S.events.forEach((e) => {
    const vals = Object.entries(e.values).map(([k, v]) => `${k}=${v}`).join(" ");
    const desc = `${fmtTime(e.t)}  ${e.kind}  ${e.where}${vals ? "  " + vals : ""}`;
    const jump = (): void => seek(ax.frameAtOrAfter(e.t, eventTolerance(e.t)));
    const item = document.createElement("div");
    item.className = "event-item";
    item.innerHTML = `<b>${esc(fmtTime(e.t))}</b> ${esc(e.kind)} <span class="component-kind">${esc(e.where)}</span>`;
    item.title = desc;
    item.addEventListener("click", jump);
    list.appendChild(item);
    const m = document.createElement("button");
    m.style.left = `${((e.t - ax.t0) / span) * 100}%`;
    m.title = desc;
    m.setAttribute("aria-label", desc);
    m.addEventListener("pointerdown", (ev) => ev.stopPropagation()); // not a scrub
    m.addEventListener("click", jump);
    marks.appendChild(m);
  });
  if (!S.events.length) list.textContent = "none recorded";
}

// ---- time formatting ---------------------------------------------------

/** Seconds, or milliseconds for a run shorter than a second (most are). */
function fmtTime(t: number): string {
  const ax = S.axis;
  const ms = ax ? ax.t1 - ax.t0 < 1 : true;
  return ms ? `${(t * 1000).toFixed(3)} ms` : `${t.toFixed(4)} s`;
}

// ---- loading a run -------------------------------------------------------

async function openRun(id: string, frame = 0): Promise<void> {
  const gen = ++S.generation;
  S.ready = false;
  S.store?.dispose();
  S.store = null;
  S.axis = null;
  S.playing = false;
  S.events = [];
  updatePlayButton();
  runError(null);
  files.setOpenRun(id);
  status(`loading ${id} ...`);
  let run: RunSummary;
  try {
    run = await getRun(id);
  } catch (e) {
    if (gen !== S.generation) return;
    S.run = null;
    viewer.clear();
    clearPanels();
    status(null);
    runError(id, e);
    renderUi();
    return;
  }
  if (gen !== S.generation) return;
  S.run = run;
  S.meshesPending = run.bodies.length; // counted down by loadMeshes
  // the cords' nodes (rung N.4: what a body with no mesh is drawn from;
  // rung N.3: what a cord is laid through, each via's bend radius with
  // them), asked once the summary has come: a run that cannot be read
  // then shows its error page with one refused request in the console,
  // not two.  Before the frames: a tendon run's frames come with their
  // turns (frames.ts), and only the nodes say whether it is one.
  const nd = await getNodes(run.id, true).catch((e: unknown): NodesAnswer => {
    console.warn(`nodes: ${errText(e)}`); // drawn without them: markers, cords through their points
    return { cables: [], exact: false };
  });
  if (gen !== S.generation) return;
  const ropeNodes = ropeNodesOf(run, nd);
  const n = run.kind === "trajectory" ? run.time.frames : 0;
  S.axis = n ? new TimeAxis(n, run.time.t, run.time.t0, run.time.t1) : null;
  S.frame = S.want = Math.min(Math.max(frame, 0), Math.max(n - 1, 0));
  S.speed = defaultSpeed(run.time.t1 - run.time.t0);
  $<HTMLSelectElement>("speed").value = String(S.speed);

  let first = null;
  if (n) {
    const tendon = ropeNodes.some((x) => x !== null);
    const store = new FrameStore(run.id, n, run.frames.chunk_frames, S.frame, tendon ? run.cables.map((c) => c.name) : null);
    S.store = store;
    store.onChange = () => {
      if (gen !== S.generation) return;
      if (store.error) status(store.error, true);
      // the whole run is in: frame the whole stroke (unless the view was moved)
      if (store.complete && S.ready && !viewer.cameraTouched) {
        viewer.refit(extentFrames());
        viewer.home();
        syncSection(); // the range, over the whole stroke now in
      }
      if (S.want !== S.frame && store.has(S.want)) show(S.want);
      renderTimeline();
    };
    // wait for the first chunk (the one holding the frame asked for)
    first = await waitFor(store, S.frame, gen);
    if (gen !== S.generation) return;
    if (!first) {
      // the run's frames cannot be read: the error page, not a blank view
      status(null);
      runError(id, new Error(store.error ?? "no frames"));
      viewer.clear();
      clearPanels();
      renderUi();
      return;
    }
  }
  viewer.load(run, first, ropeNodes);
  fillSectionRefs();
  viewer.setGlyphs(glyphPlan(run, nd), run.cables.map((c) => c.diameter ?? 0));
  syncSection();
  S.simTime = S.axis ? S.axis.time(S.frame) : 0;
  fillBodyList(run);
  fillLegend(run, ropeNodes.some((x) => x?.some((k) => k.type === "drum") ?? false));
  fillDetail();
  renderUi();
  status(store_error(), !!store_error());
  history.replaceState(null, "", `?run=${encodeURIComponent(run.id)}&frame=${S.frame}`);
  loadMeshes(run, gen);
  S.ready = S.meshesPending === 0;
  if (run.events.present) {
    getEvents(run.id)
      .then((ev) => {
        if (gen !== S.generation) return;
        S.events = ev;
        fillEvents();
      })
      .catch((e: unknown) => status(`events: ${errText(e)}`, true));
  }
  fillEvents();
}

/** Each of the summary's cords' nodes to lay it through (rope.ts),
 *  matched by name: a tendon cord's, or null (a particle cord; a scene
 *  alone the server could only sketch, whose route is not the model's). */
function ropeNodesOf(run: RunSummary, nd: NodesAnswer): (NodeInfo[] | null)[] {
  if (run.kind === "scene" && !nd.exact) return run.cables.map(() => null);
  const byName = new Map(nd.cables.map((c) => [c.name, c.nodes]));
  return run.cables.map((c) => byName.get(c.name) ?? null);
}

/** The glyph plan (glyphs.ts) for a run: its bodies, and the scene's
 *  cords' nodes in the summary's cable order (matched by name: a run's
 *  cords are its trajectory's, a scene's its tendons'). */
function glyphPlan(run: RunSummary, nd: NodesAnswer) {
  const byName = new Map(nd.cables.map((c) => [c.name, c]));
  const cables: CableNodes[] = run.cables.map((c) => byName.get(c.name) ?? { name: c.name, diameter: c.diameter ?? 0, nodes: [] });
  return planGlyphs(
    run.bodies.map((b) => ({
      kind: b.kind, hasMesh: !!b.mesh && "url" in b.mesh, position: b.position, quaternion: b.quaternion, com: b.com,
    })),
    cables,
  );
}

function store_error(): string | null {
  return S.store?.error ?? null;
}

function waitFor(store: FrameStore, i: number, gen: number): Promise<Frame | null> {
  return new Promise((resolve) => {
    const check = (): void => {
      if (gen !== S.generation) return resolve(null);
      const f = store.frames[i];
      if (f) return resolve(f);
      if (store.error) return resolve(null);
      setTimeout(check, 20);
    };
    store.prioritise(i);
    check();
  });
}

// The home view's extent is taken over this many frames of the run, spread
// evenly (every frame of a long run would cost a mesh-box transform each).
const EXTENT_SAMPLES = 32;

function extentFrames(): Frame[] {
  const st = S.store;
  if (!st) return [];
  const out: Frame[] = [];
  const n = st.total;
  for (let k = 0; k < EXTENT_SAMPLES; k++) {
    const f = st.frames[Math.round((k * (n - 1)) / Math.max(EXTENT_SAMPLES - 1, 1))];
    if (f) out.push(f);
  }
  const cur = st.frames[S.frame];
  if (cur) out.push(cur);
  return out;
}

/** The server's display level (the same for every body), for the detail menu. */
function displayFaces(run: RunSummary | null): number | null {
  for (const b of run?.bodies ?? []) if (b.mesh && "url" in b.mesh) return b.mesh.display_faces;
  return null;
}

function fillDetail(): void {
  const sel = $<HTMLSelectElement>("detail");
  const d = displayFaces(S.run);
  sel.innerHTML = "";
  DETAIL_FRACTIONS.forEach((f, i) => {
    const o = document.createElement("option");
    o.value = String(i);
    o.textContent = d === null ? "-" : `${Math.round(d * f).toLocaleString()} faces a body${f === 1 ? " (server)" : ""}`;
    sel.appendChild(o);
  });
  sel.value = String(S.detail);
  sel.disabled = d === null;
}

function loadMeshes(run: RunSummary, gen: number): void {
  const queue = run.bodies.map((b, i) => ({ b, i }));
  S.meshesPending = queue.length;
  S.ready = false;
  const d = displayFaces(run);
  const faces = d === null || S.detail === 0 ? undefined : Math.round(d * DETAIL_FRACTIONS[S.detail]!);
  let failed = 0;
  const next = (): void => {
    const job = queue.shift();
    if (!job) return;
    const { b, i } = job;
    const done = (): void => {
      if (gen !== S.generation) return;
      S.meshesPending--;
      if (S.meshesPending === 0) {
        S.ready = true;
        viewer.refit(extentFrames());
        viewer.homeIfUntouched();
        viewer.setFrame(S.store?.frames[S.frame] ?? null);
        syncSection(); // the range, over the meshes now in
        if (failed) status(`${failed} mesh(es) not loaded: see the body list`, true);
      }
      renderInfo();
      next();
    };
    if (!b.mesh || !("url" in b.mesh)) {
      // drawn by its glyphs (setGlyphs): its wraps and drums, its cords'
      // ends, its marker
      done();
      return;
    }
    getBinary(meshUrl(run.id, b.name, faces))
      .then((buf) => {
        if (gen !== S.generation) return;
        const data = decodeMesh(buf);
        viewer.setMesh(i, data, data.faces.length / 3);
      })
      .catch((e: unknown) => {
        if (gen !== S.generation) return;
        failed++;
        console.warn(`mesh ${b.name}: ${errText(e)}`);
        viewer.setMarker(i);
      })
      .finally(done);
  };
  for (let k = 0; k < MESH_PARALLEL; k++) next();
}

// ---- frames and playback -------------------------------------------------

/** Show frame i if it is loaded; otherwise ask for it and show it on arrival. */
function seek(i: number): void {
  if (!S.axis || !S.store) return;
  i = Math.min(Math.max(Math.round(i), 0), S.axis.frames - 1);
  S.want = i;
  S.simTime = S.axis.time(i);
  if (S.store.has(i)) show(i);
  else {
    S.store.prioritise(i);
    renderTimeline();
  }
}

function show(i: number): void {
  const f = S.store?.frames[i];
  if (!f) return;
  S.frame = i;
  viewer.setFrame(f);
  renderTimeline();
  renderInfo();
  updateTooltip();
  if (!S.playing) history.replaceState(null, "", `?run=${encodeURIComponent(S.run!.id)}&frame=${i}`);
}

function step(d: number): void {
  pause();
  seek(S.frame + d);
}

function play(): void {
  if (!S.axis || S.axis.frames < 2) return;
  if (S.frame >= S.axis.frames - 1) seek(0); // from the end: start over
  S.playing = true;
  S.simTime = S.axis.time(S.frame);
  lastTick = performance.now();
  updatePlayButton();
}

function pause(): void {
  S.playing = false;
  updatePlayButton();
  if (S.run) history.replaceState(null, "", `?run=${encodeURIComponent(S.run.id)}&frame=${S.frame}`);
}

function updatePlayButton(): void {
  const b = $("play");
  b.innerHTML = S.playing ? "&#10074;&#10074;" : "&#9654;";
  b.title = S.playing ? "pause (Space)" : "play (Space)";
}

let lastTick = performance.now();
let buffering = false;

function advance(now: number): void {
  const dt = (now - lastTick) / 1000;
  lastTick = now;
  if (!S.playing || !S.axis || !S.store) return;
  const sp = SPEEDS[S.speed]!;
  const last = S.axis.frames - 1;
  let target: number;
  if (sp.factor === null) target = S.frame + 1;
  else {
    S.simTime += dt * sp.factor;
    target = S.axis.frameAt(S.simTime);
  }
  target = Math.min(target, last);
  // never skip past a frame that is not loaded yet: wait there (buffering)
  let ok = S.frame;
  for (let i = S.frame + 1; i <= target; i++) {
    if (!S.store.has(i)) break;
    ok = i;
  }
  buffering = ok < target;
  if (buffering) {
    S.store.prioritise(ok + 1);
    S.simTime = S.axis.time(ok);
  }
  if (ok !== S.frame) show(ok);
  if (S.frame >= last) pause();
}

// ---- the timeline --------------------------------------------------------

function renderTimeline(): void {
  const ax = S.axis;
  const n = ax ? ax.frames : 0;
  const frac = (i: number): number => (n > 1 ? i / (n - 1) : 0);
  $("playhead").style.left = `${frac(S.frame) * 100}%`;
  const loaded = $("loaded");
  const ranges = S.store?.ranges() ?? [];
  // rebuilt only when the ranges change (every chunk), not every frame
  const key = ranges.map((r) => r.join("-")).join(",");
  if (loaded.dataset.key !== key) {
    loaded.dataset.key = key;
    loaded.innerHTML = ranges
      .map(([a, b]) => `<div style="left:${frac(a) * 100}%;width:${Math.max((frac(b) - frac(a)) * 100, 0.2)}%"></div>`)
      .join("");
  }
  const clock = $("clock");
  if (!ax) clock.textContent = S.run ? "a scene alone: no frames" : "";
  else {
    const loadedTxt = S.store && !S.store.complete ? `  loaded ${S.store.loaded}/${n}` : "";
    const waitTxt = S.want !== S.frame || buffering ? "  (loading this frame ...)" : "";
    clock.textContent = `t = ${fmtTime(ax.time(S.frame))} / ${fmtTime(ax.t1)}    frame ${S.frame} / ${n - 1}${loadedTxt}${waitTxt}`;
  }
  for (const id of ["first", "back", "play", "fwd", "last", "speed"]) $<HTMLButtonElement>(id).disabled = !ax;
}

function trackFrame(ev: PointerEvent): number {
  const r = $("track").getBoundingClientRect();
  const f = Math.min(Math.max((ev.clientX - r.left) / r.width, 0), 1);
  return Math.round(f * ((S.axis?.frames ?? 1) - 1));
}

const track = $("track");
track.addEventListener("pointerdown", (ev) => {
  if (!S.axis) return;
  pause();
  track.setPointerCapture(ev.pointerId);
  seek(trackFrame(ev));
});
track.addEventListener("pointermove", (ev) => {
  if (track.hasPointerCapture(ev.pointerId)) seek(trackFrame(ev));
});

// ---- info panel ----------------------------------------------------------

let fps = 0;
let renderMs = 0;

function renderInfo(): void {
  const run = S.run;
  const el = $("info");
  if (!run) {
    el.innerHTML = "<strong>No run</strong>";
    return;
  }
  const faces = viewer.bodies.reduce((a, b) => a + b.faces, 0);
  const f = viewer.current;
  const particles = f ? f.cables.reduce((a, c) => a + c.points.length / 3, 0) : 0;
  el.innerHTML = `<strong>${esc(run.name)}</strong><br>
    Bodies: ${run.bodies.length} (${faces.toLocaleString()} faces drawn${S.meshesPending ? `, ${S.meshesPending} meshes loading` : ""})<br>
    Cables: ${run.cables.length}${particles ? ` (${particles.toLocaleString()} points)` : ""}<br>
    Peak tension: ${run.kind === "trajectory" ? formatNewtons(run.tension.max) : "-"}<br>
    ${S.playing && fps ? `Playing: ${fps.toFixed(1)} frames drawn a second, ${renderMs.toFixed(1)} ms of script each` : ""}`;
}

// ---- hover ---------------------------------------------------------------

let mouse: { x: number; y: number } | null = null;

function updateTooltip(): void {
  const tip = $("tooltip");
  if (!mouse || !S.run) {
    tip.hidden = true;
    return;
  }
  const hit = viewer.pick(mouse.x, mouse.y);
  if (!hit) {
    tip.hidden = true;
    return;
  }
  const c = S.run.cables[hit.cable];
  const T = hit.tension;
  const cf = viewer.current?.cables[hit.cable];
  let peakNow = 0;
  if (cf) for (let k = 0; k < cf.tension.length; k++) peakNow = Math.max(peakNow, cf.tension[k]!);
  // the place in the route's own terms (rope.ts): a span between two
  // named nodes, on a wrap, round a via, wound on a drum turn by turn
  const name = `<strong>${esc(c?.name ?? "?")}</strong><br>${esc(hit.where)}`;
  tip.innerHTML = hit.stored
    ? `${name}<br>stored: the model keeps no tension on the cord wound on a drum`
    : T === null
      ? `${name}<br>route as laid`
      : `${name}: ${viewer.tensionScale.isSlack(T) ? "slack" : formatNewtons(T)}<br>this cable's most now: ${formatNewtons(peakNow)}`;
  tip.hidden = false;
  tip.style.left = `${mouse.x + 14}px`;
  tip.style.top = `${mouse.y + 14}px`;
}

const canvas = viewer.renderer.domElement;
let hoverQueued = false;
canvas.addEventListener("pointermove", (ev) => {
  mouse = { x: ev.clientX, y: ev.clientY };
  if (!hoverQueued) {
    hoverQueued = true;
    requestAnimationFrame(() => {
      hoverQueued = false;
      updateTooltip();
    });
  }
});
canvas.addEventListener("pointerleave", () => {
  mouse = null;
  updateTooltip();
});

// ---- controls ------------------------------------------------------------

function renderUi(): void {
  renderTimeline();
  renderInfo();
}

function setupControls(): void {
  const speed = $<HTMLSelectElement>("speed");
  SPEEDS.forEach((s, i) => {
    const o = document.createElement("option");
    o.value = String(i);
    o.textContent = s.label;
    speed.appendChild(o);
  });
  speed.addEventListener("change", () => {
    S.speed = Number(speed.value);
    if (S.axis) S.simTime = S.axis.time(S.frame);
  });
  $("first").addEventListener("click", () => step(-Infinity));
  $("last").addEventListener("click", () => step(Infinity));
  $("back").addEventListener("click", () => step(-1));
  $("fwd").addEventListener("click", () => step(1));
  $("play").addEventListener("click", () => (S.playing ? pause() : play()));
  $("home").addEventListener("click", () => viewer.home());
  $<HTMLSelectElement>("detail").addEventListener("change", (e) => {
    S.detail = Number((e.target as HTMLSelectElement).value);
    if (S.run) loadMeshes(S.run, S.generation);
  });
  $<HTMLInputElement>("edges").addEventListener("change", (e) => viewer.setEdges((e.target as HTMLInputElement).checked));

  setupSection();

  const thick = $<HTMLInputElement>("thickness");
  const th = (): void => {
    viewer.setThickness(Number(thick.value));
    $("thicknessVal").textContent = `${thick.value}x`;
  };
  thick.addEventListener("input", th);
  th();

  $("filesRefresh").addEventListener("click", () => void refreshList());

  // the timeline's keys, wherever the focus is but in a field or the file
  // tree (whose own keys stop there: filetree.ts)
  window.addEventListener("keydown", (ev) => {
    const t = ev.target as HTMLElement;
    if (t instanceof HTMLInputElement && (t.type === "text" || t.type === "number" || t.type === "search")) return;
    if (t instanceof HTMLSelectElement) return;
    if (t instanceof Element && t.closest("#tree")) return;
    const big = ev.shiftKey ? BIG_STEP : 1;
    if (ev.key === "ArrowLeft") step(-big);
    else if (ev.key === "ArrowRight") step(big);
    else if (ev.key === "Home") step(-Infinity);
    else if (ev.key === "End") step(Infinity);
    else if (ev.key === " ") S.playing ? pause() : play();
    else return;
    ev.preventDefault();
  });
}

// ---- the section (section.ts works out the plane; viewer.ts applies it) ------

/** The reference menu for the open run: the world axes, its bodies with
 *  an axis, the view. */
function fillSectionRefs(): void {
  const sel = $<HTMLSelectElement>("clipRef");
  sel.innerHTML = "";
  for (const o of referenceOptions(viewer.sectionBodies)) {
    const el = document.createElement("option");
    el.value = o.key;
    el.textContent = o.label;
    sel.appendChild(el);
  }
}

/** The world's up, for the default reference: against gravity. */
function upOf(run: RunSummary | null): [number, number, number] {
  const g = run?.gravity ?? [0, 0, 0];
  const n = Math.hypot(g[0], g[1], g[2]);
  return n > 0 ? [-g[0] / n, -g[1] / n, -g[2] / n] : [0, 0, 1];
}

/** The section's controls set from the viewer's settings: the menus, the
 *  turn, the "move" slider over its range (mm) and the exact offset, the
 *  checkboxes, the plane's name and the default's reason. */
function syncSection(): void {
  const s = viewer.section;
  const off = s.mode === "off";
  $<HTMLSelectElement>("clipMode").value = s.mode;
  for (const el of document.querySelectorAll<HTMLElement>(".clipOnly")) el.hidden = off;
  $<HTMLSelectElement>("clipRef").value = refKey(s.reference);
  $("clipAngleRow").hidden = off || s.mode !== "contains";
  $("clipViewRow").hidden = off || s.reference.kind !== "view";
  const angle = $<HTMLInputElement>("clipAngle");
  angle.value = String(s.turnDeg);
  $("clipAngleVal").textContent = `${s.turnDeg} deg`;
  const carried = $<HTMLInputElement>("clipCarried");
  carried.checked = s.carried;
  carried.disabled = !canCarry(s.reference);
  $("clipCarriedLabel").classList.toggle("disabled", carried.disabled);
  $<HTMLInputElement>("clipFlip").checked = s.flip;
  $<HTMLInputElement>("clipCords").checked = s.cutCords;
  const slider = $<HTMLInputElement>("clipOffset");
  const r = viewer.sectionRange();
  if (r) {
    // millimetres on the slider; the value set after the bounds, which
    // clamp it (the setting itself is not clamped: an exact offset typed
    // past the range stays as typed)
    const [lo, hi] = [r[0] * 1000, r[1] * 1000];
    slider.min = String(lo);
    slider.max = String(hi);
    slider.step = String((hi - lo) / OFFSET_STEPS || "any");
    slider.disabled = false;
  } else slider.disabled = true;
  slider.value = String(s.offset * 1000);
  const box = $<HTMLInputElement>("clipOffsetMm");
  if (document.activeElement !== box) box.value = fmtMm(s.offset);
  $("clipName").textContent = off ? "" : `The plane: ${describe(s, viewer.sectionBodies)}.`;
  const d = defaultReference(viewer.sectionBodies, upOf(S.run));
  $("clipDefault").textContent = off ? "" : `Default axis: ${d.reason}.`;
}

/** A change from a control (or a test): the viewer told, the controls set
 *  back from it. */
function changeSection(c: Partial<SectionSettings>): void {
  // a reference that cannot be carried is not
  if (c.reference && !canCarry(c.reference)) c = { ...c, carried: false };
  viewer.setSection(c);
  syncSection();
}

/** A reference from the menu's key; the view is taken now. */
function referenceOf(key: string): Reference {
  if (key === "view") return { kind: "view", direction: viewer.viewDirection() };
  const [kind, k] = key.split(":");
  return kind === "body" ? { kind: "body", body: Number(k) } : { kind: "world", axis: Number(k) as 0 | 1 | 2 };
}

function setupSection(): void {
  $<HTMLSelectElement>("clipMode").addEventListener("change", (e) =>
    changeSection({ mode: (e.target as HTMLSelectElement).value as SectionMode }),
  );
  $<HTMLSelectElement>("clipRef").addEventListener("change", (e) =>
    changeSection({ reference: referenceOf((e.target as HTMLSelectElement).value), offset: 0 }),
  );
  $("clipView").addEventListener("click", () => changeSection({ reference: referenceOf("view") }));
  $<HTMLInputElement>("clipAngle").addEventListener("input", (e) => changeSection({ turnDeg: Number((e.target as HTMLInputElement).value) }));
  $<HTMLInputElement>("clipOffset").addEventListener("input", (e) => changeSection({ offset: Number((e.target as HTMLInputElement).value) / 1000 }));
  $<HTMLInputElement>("clipOffsetMm").addEventListener("change", (e) => {
    const v = Number((e.target as HTMLInputElement).value);
    if (Number.isFinite(v)) changeSection({ offset: v / 1000 });
    else syncSection();
  });
  $<HTMLInputElement>("clipCarried").addEventListener("change", (e) => changeSection({ carried: (e.target as HTMLInputElement).checked }));
  $<HTMLInputElement>("clipFlip").addEventListener("change", (e) => changeSection({ flip: (e.target as HTMLInputElement).checked }));
  $<HTMLInputElement>("clipCords").addEventListener("change", (e) => changeSection({ cutCords: (e.target as HTMLInputElement).checked }));
  syncSection();
}

// ---- the loop ------------------------------------------------------------

let frames = 0;
let msSum = 0;
let since = performance.now();

function loop(now: number): void {
  const t0 = performance.now();
  advance(now);
  const drew = viewer.render();
  if (drew) {
    frames++;
    msSum += performance.now() - t0;
  }
  if (now - since >= 1000) {
    fps = (frames * 1000) / (now - since);
    renderMs = frames ? msSum / frames : 0;
    frames = 0;
    msSum = 0;
    since = now;
    renderInfo();
  }
  requestAnimationFrame(loop);
}

// ---- for the end-to-end test (and the console) -----------------------------

declare global {
  interface Window {
    __involve: unknown;
  }
}
window.__involve = {
  state: () => ({
    run: S.run?.id ?? null, frame: S.frame, want: S.want, frames: S.axis?.frames ?? 0,
    // a scene alone has no frames to load: complete once it is open (the
    // N.0 gallery's wait for "ready and complete" hung on one)
    loaded: S.store?.loaded ?? 0, complete: S.store ? S.store.complete : S.run !== null && S.axis === null, playing: S.playing,
    meshesPending: S.meshesPending, ready: S.ready, fps, renderMs, events: S.events.length, speed: S.speed,
    error: S.error,
  }),
  digest: () => viewer.digest(),
  // each cord as drawn (rope.ts): its centre line, what each segment is
  // and where, its drums' windings (rung N.3)
  ropes: () => viewer.ropesDrawn(),
  // any loaded frame's cords laid as they would be drawn (the e2e suite
  // checks every frame of a run against its files without seeking each)
  ropesAt: (i: number, words = true) => {
    const f = S.store?.frames[i];
    return f ? viewer.ropesFor(f, words) : null;
  },
  hover: (x: number, y: number) => viewer.pick(x, y),
  glyphs: () => viewer.glyphsDrawn(),
  focus: (x: number, y: number, z: number, d: number) => viewer.focus(x, y, z, d),
  toClient: (x: number, y: number, z: number) => viewer.toClient(x, y, z),
  seek, play, pause, openRun, viewer,
  // the file tree as drawn (rows, the open one, the panel collapsed or
  // not), and its refresh as the button does it
  tree: () => files.snapshot(),
  refreshTree: () => refreshList(),
  setSpeed: (i: number) => {
    S.speed = i;
    $<HTMLSelectElement>("speed").value = String(i);
  },
  setOpacity: (i: number, o: number) => viewer.setBodyOpacity(i, o),
  // the section, as the panel shows it and as the tests drive it: `ref`
  // is a reference menu key ("world:2", "body:3", "view")
  section: () => ({
    settings: viewer.section, plane: viewer.plane, range: viewer.sectionRange(), centre: viewer.sectionCentre(),
    framingCentre: viewer.framingCentre, viewDirection: viewer.viewDirection(),
    label: describe(viewer.section, viewer.sectionBodies), cordsCut: viewer.cordsCut,
    options: referenceOptions(viewer.sectionBodies).map((o) => ({ key: o.key, label: o.label })),
    default: defaultReference(viewer.sectionBodies, upOf(S.run)),
    controls: {
      mode: $<HTMLSelectElement>("clipMode").value, ref: $<HTMLSelectElement>("clipRef").value,
      turn: Number($<HTMLInputElement>("clipAngle").value), slider: Number($<HTMLInputElement>("clipOffset").value),
      sliderMin: Number($<HTMLInputElement>("clipOffset").min), sliderMax: Number($<HTMLInputElement>("clipOffset").max),
      offsetMm: $<HTMLInputElement>("clipOffsetMm").value, carried: $<HTMLInputElement>("clipCarried").checked,
      flip: $<HTMLInputElement>("clipFlip").checked, cords: $<HTMLInputElement>("clipCords").checked,
      name: $("clipName").textContent, defaultText: $("clipDefault").textContent,
    },
  }),
  setSection: (o: Partial<Omit<SectionSettings, "reference">> & { ref?: string }) => {
    const { ref, ...rest } = o;
    changeSection(ref !== undefined ? { ...rest, reference: referenceOf(ref) } : rest);
  },
  overridePlane: (p: { normal: [number, number, number]; point: [number, number, number] } | null) => viewer.overridePlane(p),
  lookFrom: (from: [number, number, number], to: [number, number, number]) => viewer.lookFrom(from, to),
  setBodyVisible: (i: number, on: boolean) => {
    const cb = document.querySelectorAll<HTMLInputElement>("#bodyList .component-item input[type=checkbox]")[i];
    if (cb) cb.checked = on;
    viewer.setBodyVisible(i, on);
    syncSection();
  },
  setCableVisible: (j: number, on: boolean) => viewer.setCableVisible(j, on),
  cablePoint: (j: number, k: number) => {
    const p = viewer.current?.cables[j]?.points;
    return p && 3 * k + 2 < p.length ? viewer.toClient(p[3 * k]!, p[3 * k + 1]!, p[3 * k + 2]!) : null;
  },
  setDetail: (i: number) => {
    S.detail = i;
    $<HTMLSelectElement>("detail").value = String(i);
    if (S.run) loadMeshes(S.run, S.generation);
  },
};

// ---- start -----------------------------------------------------------------

async function start(): Promise<void> {
  setupControls();
  renderUi();
  requestAnimationFrame(loop);
  let roots: string[];
  try {
    ({ roots, runs: S.runs } = await getRunList());
  } catch (e) {
    status(`run list: ${errText(e)}`, true);
    return;
  }
  files.setList(roots, S.runs, true);
  const p = new URLSearchParams(location.search);
  const want = p.get("run");
  const id = want ?? S.runs.find((r) => r.kind === "trajectory" && !r.error && r.frames > 1)?.id ?? S.runs[0]?.id;
  if (id) await openRun(id, Number(p.get("frame") ?? 0));
  else status("no runs under the server's roots");
}

void start();
