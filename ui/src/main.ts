// The Involve viewer: wires the server's data (api.ts, frames.ts) to the
// 3-D view (viewer.ts), the file tree (filetree.ts) and the workbench shell
// (rung M.1: the activity bar, the side column, the player).  View only: nothing here changes a
// run.  ?run=ID&frame=N in the address bar opens a run at a frame (and is
// kept up to date, so a view can be shared or reloaded; address.ts says
// when it is written and when a run adds a history entry).  What a key
// does is keys.ts's, the shell's layout layout.ts's, when the view is
// framed framing.ts's, the clock's and the info panel's words clock.ts's
// and info.ts's: this file only wires them.

import "./style.css";
import { addressDue, clampFrame, historyAction, readAddress, runAddress, type OpenCause } from "./address";
import { largestFree, triad, triadMarks, type Rect } from "./camera";
import { clockNote } from "./clock";
import { compareLines, elementCompareLines, pinTitle, plotCompare, togglePin } from "./compare";
import { paintPanels } from "./compose";
import { imageName, imageScales, scaleLabel, tableColumns, tableCsv, tableHeader, tableName, tableSize, type TableKind } from "./export";
import { bodiesLine, bodyTip, brandText, cablesLine, contactsLine, couplingsLine, forcesLine, lawsLine, peakTensionLine, pinsLine, springsLine, stopsLine, loadsLine, detailLabel, detailSettingLabel, emptyRootText, errorHint, errorTitle, facesAt, gridText, levelFaces, meshFailure, meshProgress, offeredLevels, runLabel, runNotFound, shownAs, shownLevel } from "./info";
import { keyOwner, cameraKey, escapeAction, DoubleClick, pageStep, timelineKey, TAP_PIXELS } from "./keys";
import { NO_DEBTS, decide, type Cause, type Debts } from "./framing";
import { PANELS, activeOf, activityKey, columnWidth, eventListCap, isNarrow, moreBelow, only, placeTip, relayout, startPanels, startView, tapTipStays, togglePanel, type Box, type OpenPanels, type PanelId } from "./layout";
import { clickChooses, cordOrLoad, cordOrSpring, pickWinner } from "./pick";
import { JOINT_SPRING_ROW, SELECTION_KINDS, kindRows, clearWords, clickSelection, eventSelection, kindSection, plotAfterSelect, revealScroll, sameSelection, selectedOf, selectionKey, selectionQuantities, toggled, validSelection, HINT_WIDTH_OF, READOUT_HINT, hintWidthEm, type Selection, type SelectionKind } from "./selection";
import { drawnForm, formLines, formLooks, springTip } from "./spring";
import { stretchLegend, stretchWords, twistTip, type TwistInfo } from "./twist";
import { coordLines, coordReadings, jointOf, withCoordLines, type JointInfo } from "./coords";
import { COLUMN_KINDS, COMPONENTS_ICON_TITLE, COMPONENTS_TITLE, stopSectionHtml, jointRowWords, beltWords, columnColours, columnSections, cordRunners, hovered as hoveredOf, springWords, twistWords, twistsOf, type ColumnKind } from "./components";
import { SYMBOL_KINDS, SYMBOL_SETTINGS, decodeDraw, decodeSetting, drawsByName, kindsPresent, sceneSettings, springRowId, symbolDrawn, type SymbolKind, type SymbolMask, type SymbolPart, type SymbolSetting } from "./symbols";
import { asDrawn, choicesFor, chosenCount, resetWords, rowColours, rowLabels, viewerColours, withColour, withSessionColours, type ColourChoices, type PartsDrawn } from "./partchoices";
import { readingAt, runnerTip, runnersOf, type RunnerInfo } from "./runner";
import { RULER_OFF, SNAP_PX, addPoint, measure, needed, rulerText, setMode, snap, type Candidate, type Ruler, type RulerMode, type Snap } from "./ruler";
import { eventMark, markWords, type EventMark, type MarkNames } from "./eventmark";
import { eventFrame, eventFramePoints, eventState } from "./eventframe";
import { MEMORY_KEY, fadedOf, opacityOf, readMemory, restores, writeMemory, type ViewMemory } from "./viewmemory";
import { OPACITY_STEP, alongLine, boxCorner, lineCorner, nearestOnLine, placePopup, popupAfter, popupContent, seenBox, tabIntoPopup, within, type PopupAnchor, type PopupPointer, type PopupState } from "./popup";
import { failureStatus, retryDelay, retryable } from "./retry";
import { ApiError, decodeColor, decodeDisplay, getBinary, getEvents, getForces, getLoads, getNodes, getStops, getRun, getRunList, getStatus, meshUrl, type CableNodes, type NodeInfo, type NodesAnswer, type RunEvent, type SpringInfo, type RunListing, type RunSummary } from "./api";
import { CABLE_COLOURING_HELP, DEFAULT_SETTINGS, loadSettings, resolveReduced, resolveTheme, saveSettings, settingFields, settingName, upWarning, widthLabel, type SettingId, type Settings, type Store } from "./settings";
import { bandWords, undrawnNote } from "./rope";
import { clockTime, fmtForce, fmtLength, fmtLengthNumber, fmtTorque, frameStep, lengthScale, playheadTime, quiet, setUnits, units } from "./units";
import { couplingReadout, couplingSizesLine, couplingTip, couplingWords, couplingsOf, fmtCouplingD, type CouplingInfo } from "./coupling";
import { pinReadout, pinTip, pinWords, pinsOf, slotSizeWords, type PinInfo } from "./pin";
import { screwReadoutLines, screwTip, screwWords, screwsOf, type ScrewInfo } from "./screw";
import { reactionAt, reactionLine, reactionsAsked } from "./reaction";
import { bodyLaws, lawOfEvent, lawReadout, lawSizeWords, lawTip, lawWords, lawsOf, type LawInfo, type LawKinds, type LawReading } from "./law";
import { forceReadout, forceSizeWords, forceTip, forceWords, forcesOf, type ForceInfo, type ForceReading } from "./forcelaw";
import { stopReadout, stopTip, stopWords, stopsOf, type StopInfo } from "./stop";
import { loadReadout, loadSectionHtml, loadSpan, loadTip, loadWords, loadsOf, peakLoad, type LoadInfo, type LoadSpan } from "./loads";
import { bodyContacts, contactReadout, contactSizeWords, contactTip, contactWords, contactsOf, frictionSize, type ContactInfo, type ContactReading } from "./contact";
import { coordinateKind, jointSpringReadout, jointSpringTip, jointSpringWords, jointSpringsOf, type JointSpringInfo } from "./jointspring";
import { currentRow, eventHint, eventLine, eventValues, markGroups, markTitle, nextOfMark, rowParts } from "./events";
import { PALETTES, colourWords, forceLawColour, type CableColouring, type ColourUse } from "./theme";
import { decodeMesh, type Frame } from "./decode";
import { FrameStore } from "./frames";
import { SPEEDS, TimeAxis, defaultSpeed, endAction, eventTolerance } from "./playback";
import { glyphWords, planGlyphs, type Glyph } from "./glyphs";
import { CABLE_COLOUR_HINT, CABLE_COLOUR_TEXT, NO_LOAD_TEXT, SCENE_COLOURS_TEXT, SLACK_FRACTION, STORED_TEXT, formatNewtons, legendMode } from "./tension";
import { canCarry, clampOffset, defaultReference, describe, offsetValueText, refKey, referenceOptions, type Reference, type SectionMode, type SectionSettings } from "./section";
import { FileTree } from "./filetree";
import { axisSum, bodyCoordinate, bodyForces, cableReadout, coordinateMagnitude, forcesWhy, isLinear, kindWords, rateFloor, readout, solverRate, speedAt, springReadout, type ElementReadout, type JointBody, type Readout, type ReadoutScales } from "./readout";
import { type PlotScrewParts, fmtValue, frameAtX, limitLabelPlace, menuKey, overloadLimit, plotExtent, plotLimits, plotPath, plotRange, quantityKey, quantityOptions, quantityScale, runForceScale, series, seriesKey, valueAt, xOfFrame, yOfValue, type PlotCoupling, type PlotPin, type PlotLaw, type PlotLimit, type PlotRunner, type PlotTwist, type Quantity, type RunScale } from "./plot";
import { Viewer } from "./viewer";
import { decodeShape, drawnFromWords, shapeMesh } from "./shape";

// Meshes fetched at once: the server decimates a big STL on first request
// (seconds for r4's drum), so a few in parallel keep the rest coming.
const MESH_PARALLEL = 3;
// The mesh detail choices: fractions of the server's display level
// (display_faces, 50 000 faces a body), for a slow GPU - or a software
// renderer, where triangles are what a frame costs.
const DETAIL_FRACTIONS = [1, 0.4, 0.1] as const;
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
  timeStep: number | null; // the frames' step (s), when they lie on one (units.ts, frameStep)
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
  asked: { id: string; frame: number } | null; // the run and frame last asked for (a retry asks again: B-7)
  meshNote: string | null; // the meshes' progress, or why some did not load (U-11, B-8)
  meshNoteError: boolean;
  // rung N.6 (F-3, F-1): the body under the pointer in the view, and the
  // one whose row the pointer (or the keyboard's focus) is on - either
  // marks it.  Rung F.8: what is selected for the read-out, a body, a
  // cable or a spring (selection.ts), and whether the plot's quantity is
  // the selection's default (the user's own choice is never replaced)
  selection: Selection | null;
  plotAuto: boolean;
  viewHover: number | null;
  rowHover: number | null;
  plot: Quantity | null; // F-2: what the strip plots, or nothing
  eventShown: number | null; // the event chosen, written under the track
  // rung M.2: what the run's events are matched against (eventmark.ts)
  markNames: MarkNames | null;
  // the ruler (ruler.ts): its mode and points
  ruler: Ruler;
  // rung M.3: playback goes round from the end; the frame pinned beside
  // the one shown (compare.ts), or none
  loop: boolean;
  pin: number | null;
  // rung E.3 (1.6.0): the scene's springs (/api/nodes?springs=1), drawn
  // and named under the pointer
  springs: SpringInfo[];
  // rung F.5 (1.7.0): the spring whose row the pointer (or the keyboard's
  // focus) is on in the column, and the spring under the pointer in the
  // view; either marks it in both (components.ts, hovered)
  springRowHover: number | null;
  springViewHover: number | null;
  // rung J.6 (1.9.0): the scene's twisted segments (/api/nodes?twists=1),
  // each drawn as its fabric's tube and named under the pointer
  twists: TwistInfo[];
  // rung K.8 (1.10.0): the scene's runners (runner.ts runnersOf, from the
  // cords' nodes), each drawn as a collar at its place on its sleeve and
  // named under the pointer
  runners: RunnerInfo[];
  // rung U.7 (1.12.0): the scene's couplings (/api/nodes?couplings=1),
  // drawn as their pitch circles and lines (coupling.ts), the spring's
  // peer: named under the pointer, listed with show and hide, selected,
  // plotted and exported; the one whose row or lines the pointer is on
  couplings: CouplingInfo[];
  couplingRowHover: number | null;
  couplingViewHover: number | null;
  // rung W.7 (1.13.0): the scene's pins and slots (/api/nodes?pins=1,
  // pin.ts pinsOf: the pins then the slots), each drawn as its pin and a
  // slot's line, the spring's peer: named under the pointer with its
  // reaction, listed with show and hide, selected, plotted and exported;
  // the one whose row or pin the pointer is on.  Not `pin`, the pinned
  // frame's (compare.ts)
  pins: PinInfo[];
  pinRowHover: number | null;
  pinViewHover: number | null;
  // rung X.7 (1.14.0): the scene's screws (/api/nodes?screws=1, screw.ts),
  // each drawn as its pitch line, carried by its body's row; and its joint
  // springs (/api/nodes?joint_springs=1, jointspring.ts), each a coil about
  // its joint's axis, the spring's peer: rows in Springs after the point
  // springs', the one whose row or coil the pointer is on
  screws: ScrewInfo[];
  /** The glyphs drawn for the bodies with no mesh (glyphs.ts planGlyphs):
   *  their sheaves' and drums' display fields named (rung AH.5). */
  glyphs: Glyph[];
  jointSprings: JointSpringInfo[];
  jsRowHover: number | null;
  jsViewHover: number | null;
  // rung Y.8 (1.15.0): the scene's contacts (/api/nodes?contacts=1,
  // contact.ts), each drawn as a mark at its point while closed, the
  // spring's peer: named under the pointer with its normal force, friction
  // and gap, listed with show and hide, selected, plotted and exported;
  // the one whose row or mark the pointer is on
  contacts: ContactInfo[];
  contactRowHover: number | null;
  contactViewHover: number | null;
  // rung Z.7 (1.16.0): the scene's laws (/api/nodes?laws=1, law.ts), each
  // drawn as its profile on body_a with the follower's point on body_b,
  // the contact's peer: named under the pointer with its force and state,
  // listed with show and hide, selected, plotted and exported; the one
  // whose row, profile or point the pointer is on
  laws: LawInfo[];
  lawRowHover: number | null;
  lawViewHover: number | null;
  // rung AD.7 (1.20.0): the scene's force laws (/api/nodes?forces=1,
  // forcelaw.ts), each drawn as its glyph between its points, the spring's
  // peer: named under the pointer with its force and length, listed with
  // show and hide, selected, plotted and exported; the one whose row or
  // glyph the pointer is on
  forces: ForceInfo[];
  forceRowHover: number | null;
  forceViewHover: number | null;
  // rung AH.1 (1.23.0): the scene's stops (/api/nodes?stops=1, stop.ts),
  // each drawn as a block behind each of its faces, the contact's peer:
  // named under the pointer with its force, listed with show and hide,
  // selected and read out; the one whose row or blocks the pointer is on
  stops: StopInfo[];
  stopRowHover: number | null;
  stopViewHover: number | null;
  // rung AN.11 (2.0.0's item 4): the scene's loads (/api/nodes?loads=1,
  // loads.ts), each drawn as an arrow at its point, the stop's peer: named
  // under the pointer with its force, listed with show and hide; the one
  // whose row or arrow the pointer is on
  loads: LoadInfo[];
  loadRowHover: number | null;
  loadViewHover: number | null;
  // attempt 4: the span the loads are read over (the run's frames', or a
  // scene alone's [0, duration]) and the largest load over it, F_max, one
  // number for the arrows, the rows, the tooltip and the read-out
  loadSpan: LoadSpan;
  loadPeak: number;
}
const S: State = {
  runs: [], run: null, events: [], store: null, axis: null, timeStep: null, frame: 0, want: 0,
  playing: false, speed: 0, simTime: 0, generation: 0, meshesPending: 0, ready: false, detail: 0,
  error: null, asked: null, meshNote: null, meshNoteError: false,
  selection: null, plotAuto: false, viewHover: null, rowHover: null, plot: null, eventShown: null,
  markNames: null, ruler: RULER_OFF, loop: false, pin: null, springs: [],
  springRowHover: null, springViewHover: null, twists: [], runners: [],
  couplings: [], couplingRowHover: null, couplingViewHover: null,
  pins: [], pinRowHover: null, pinViewHover: null,
  screws: [], glyphs: [], jointSprings: [], jsRowHover: null, jsViewHover: null,
  contacts: [], contactRowHover: null, contactViewHover: null,
  laws: [], lawRowHover: null, lawViewHover: null,
  forces: [], forceRowHover: null, forceViewHover: null,
  stops: [], stopRowHover: null, stopViewHover: null,
  loads: [], loadRowHover: null, loadViewHover: null, loadSpan: null, loadPeak: 0,
};

// ---- status line ---------------------------------------------------------

// The progress shown under the status line (rung N.7: a loading state
// shows progress rather than a blank): a fraction done, "busy" while
// waiting with nothing to count (a run's first frames), or none.
let progress: number | "busy" | null = null;

function status(msg: string | null, error = false): void {
  // nothing else to say: the meshes' progress or failure, if any
  if (msg === null && S.meshNote !== null) [msg, error] = [S.meshNote, S.meshNoteError];
  const el = $("status");
  el.hidden = !msg;
  // the text in its own element, the progress bar kept (a test may have
  // written the line's text over both: made again)
  let text = document.getElementById("statusText");
  if (!text || text.parentElement !== el) {
    el.textContent = "";
    text = document.createElement("span");
    text.id = "statusText";
    const bar = document.createElement("div");
    bar.id = "progress";
    bar.hidden = true;
    bar.innerHTML = '<div id="progressBar"></div>';
    el.append(text, bar);
  }
  text.textContent = msg ?? "";
  el.classList.toggle("error", error);
  const bar = $("progress");
  bar.hidden = error || progress === null;
  bar.classList.toggle("indeterminate", progress === "busy");
  if (typeof progress === "number") $("progressBar").style.width = `${Math.round(Math.min(Math.max(progress, 0), 1) * 100)}%`;
  else $("progressBar").style.width = "";
  if (error && msg) console.warn(msg); // a warning, not an error: a refused run is data, not a bug
}

const errText = (e: unknown): string => (e instanceof ApiError || e instanceof Error ? e.message : String(e));

// ---- the error page (rung V.5) ---------------------------------------------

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
  const what = shownAs(S.runs.find((r) => r.id === id)?.kind);
  $("runErrorTitle").textContent = errorTitle(what);
  $("runErrorRun").textContent = id;
  $("runErrorDetail").textContent = errText(e);
  $("runErrorHint").textContent = errorHint(code, errText(e), id, what);
  // an address that names no run opens the files, where the runs are (rung
  // M.6); a wide window only, as a narrow one's column covers the page
  if (runNotFound(code, errText(e)) && !narrow && activeOf(panels) !== "files") {
    panels = only("files");
    applyPanels();
  }
  // the frame asked for with this run, not the frame of the run shown
  // before it (B-7: "Try again" opened the new run at the old one's frame)
  const frame = S.asked?.id === id ? S.asked.frame : 0;
  $("runErrorRetry").onclick = () => void openRun(id, frame, "retry");
  console.warn(`${id}: ${errText(e)}`); // data, not a bug: a warning
}

// ---- the file tree (rung N.2: tree.ts builds it, filetree.ts draws it) -------

// A click or Enter on an item opens it; an unreadable one too, onto its
// error page (the server's own words, as a run that fails while loading).
const files = new FileTree(
  { tree: $("tree"), filter: $<HTMLInputElement>("treeFilter"), refresh: $<HTMLButtonElement>("filesRefresh"), note: $("treeNote") },
  // the run already open and shown is not loaded again (Enter or Space
  // on its row); one on its error page is (a retry)
  (id) => {
    if (id === S.run?.id && S.error === null) return;
    void openRun(id, 0, "user");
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

// ---- the column "Components" (Serenity's component list; rung F.5) ---------

/** The column's sections for the run (components.ts): their counts, and
 *  the bodies', cables' and springs' rows. */
function fillBodyList(run: RunSummary): void {
  const sections = columnSections(run, S.springs, S.couplings, S.pins, S.jointSprings, S.contacts, S.laws, S.forces, S.stops, S.loads);
  const count = (kind: string): string => String(sections.find((x) => x.kind === kind)?.names.length ?? 0);
  const list = $("bodyList");
  list.innerHTML = "";
  run.bodies.forEach((b, i) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    // named by its body (U-4: every box read "show / hide")
    cb.title = `show / hide ${b.name}`;
    cb.setAttribute("aria-label", `show ${b.name}`);
    // the row's box and the popup's set the same state (rung L.3: setBodyShown)
    cb.addEventListener("change", () => setBodyShown(i, cb.checked));
    // the colour it is drawn in and where it came from (rung F.9:
    // paintSwatches, the scene's or the kind's)
    const sw = swatch("bodies", b.name);
    // the name chooses the body for the read-out (F-1, F-3): a button, so
    // the keyboard and a tap reach it; pressed again, it lets go
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    // a chained body says what it is on (rung M.4b): "hinge on Upper"
    name.innerHTML = `${esc(b.name)}<span class="component-kind">${esc(kindWords(b))}</span>`;
    name.setAttribute("aria-pressed", "false");
    name.title = bodyRowTitle(b, i);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "body", index: i })));
    // a row pointed at, or its name focused from the keyboard, marks its
    // body in the view (F-3's reverse)
    item.addEventListener("pointerenter", () => rowHover(i));
    item.addEventListener("pointerleave", () => rowHover(null));
    name.addEventListener("focus", () => rowHover(i));
    name.addEventListener("blur", () => rowHover(null));
    const op = document.createElement("input");
    op.type = "range";
    op.className = "component-opacity";
    op.min = "0";
    op.max = "1";
    op.step = String(OPACITY_STEP);
    op.value = "1";
    // rung L.5: the title no longer promises reach.  Until 1.8.0 it read
    // "lower it to see the cables inside", and a cord seen through a faded
    // body was the pointer's; since rung L.1 what is drawn takes the click
    // at any opacity above 0, so fading is for looking and hiding (the
    // row's box, the popup's Hide) is for reaching what is inside
    op.title = "opacity (lower it to see inside; hide it to reach what is inside)";
    op.setAttribute("aria-label", `${b.name} opacity`);
    const ov = document.createElement("span");
    ov.className = "component-opacity-value";
    ov.textContent = "100%";
    // the row's slider and the popup's set the same state (rung L.3:
    // setOpacity, which also keeps it for a reload)
    op.addEventListener("input", () => setOpacity(i, Number(op.value)));
    item.append(cb, sw, name, op, ov);
    list.appendChild(item);
  });
  if (!run.bodies.length) list.innerHTML = '<div class="list-note">none</div>';
  $("bodyCount").textContent = count("bodies");

  const cl = $("cableList");
  cl.innerHTML = "";
  run.cables.forEach((c, j) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${c.name}`;
    cb.setAttribute("aria-label", `show ${c.name}`);
    // the row's box and the popup's set the same state (rung L.4:
    // setCableShown)
    cb.addEventListener("change", () => setCableShown(j, cb.checked));
    // the name chooses the cord for the read-out, as a body's does (rung
    // F.8): a button, so the keyboard and a tap reach it; again, it lets go
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    cableWords(name, c, j);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "cable", index: j })));
    item.append(cb, swatch("cables", c.name), name);
    cl.appendChild(item);
  });
  if (!run.cables.length) cl.innerHTML = '<div class="list-note">none</div>';
  $("cableCount").textContent = count("cables");

  fillSpringList();
  $("springCount").textContent = count("springs");
  // rung U.7: the couplings after the springs, their peer
  fillCouplingList();
  $("couplingCount").textContent = count("couplings");
  // rung W.7: the pins and slots after the couplings
  fillPinList();
  $("pinCount").textContent = count("pins");
  // rung Y.8: the contacts after the pins
  fillContactList();
  $("contactCount").textContent = count("contacts");
  // rung Z.7: the laws after the contacts
  fillLawList();
  $("lawCount").textContent = count("laws");
  // rung AD.7: the force laws after the laws
  fillForceList();
  $("forceCount").textContent = count("forces");
  // rung AH.1: the stops after the force laws
  fillStopList();
  $("stopCount").textContent = count("stops");
  // rung AN.11: the loads after the stops
  fillLoadList();
  $("loadCount").textContent = count("loads");
  paintSwatches();
}

// ---- the colours (rung F.9: colours from the scene) -------------------------

/** How the cables are coloured now (the View's menu, the setting's
 *  default when a run opens). */
function cableColouring(): CableColouring {
  return viewer.cableColouring;
}

/** Each row's colour as drawn and its source (components.ts
 *  columnColours), in the theme shown. */
function colourUses(): Record<ColumnKind, ColourUse[]> | null {
  const run = S.run;
  if (!run) return null;
  const uses = columnColours(run, S.springs, cableColouring(), run.kind !== "trajectory", PALETTES[theme], S.couplings, S.pins, S.jointSprings, S.contacts, S.laws, S.forces, S.stops, S.loads);
  // rung AH.7: a row's colour for the session over all of them
  return chosenCount(colourChoices) ? withSessionColours(uses, rowColours(colourChoices, rowNames())) : uses;
}

// ---- the Components panel's choices (rung AH.7, partchoices.ts) ---------------

/** The open run's answers as the server gave them, for "Parts drawn" to
 *  draw from again (relayParts); null before a run's are in. */
let rawParts: { id: string; run: RunSummary; nd: NodesAnswer; fd: unknown; sd: unknown } | null = null;
/** The colours chosen for the session in Components, by section and name:
 *  the open run's, kept in the tab's memory (viewmemory.ts `colours`),
 *  never in the scene or a request. */
let colourChoices: ColourChoices = {};
/** How the open run's parts were last drawn ("Parts drawn" as applied at
 *  its open or its last switch; null before a run's parts are in). */
let partsApplied: PartsDrawn | null = null;

/** Each section's rows' names (components.ts columnSections). */
function rowNames(): Record<ColumnKind, string[]> {
  const out = {} as Record<ColumnKind, string[]>;
  if (!S.run) {
    for (const k of COLUMN_KINDS) out[k] = [];
    return out;
  }
  for (const sec of columnSections(S.run, S.springs, S.couplings, S.pins, S.jointSprings, S.contacts, S.laws, S.forces, S.stops, S.loads)) out[sec.kind] = sec.names;
  return out;
}

/** The colour of row `name` of section `kind` for the session (null: its
 *  own again), drawn, its swatch and words said, kept for a reload. */
function setRowColour(kind: ColumnKind, name: string, colour: string | null): void {
  const was = chosenCount(colourChoices);
  colourChoices = withColour(colourChoices, kind, name, colour);
  if (was || chosenCount(colourChoices)) applyColourChoices();
}

/** Every colour chosen given back (Components' Reset colours). */
function resetColours(): void {
  if (!chosenCount(colourChoices)) return;
  colourChoices = {};
  applyColourChoices();
}

/** The colours chosen drawn (viewer.ts setColourOverrides) and said: the
 *  swatches, the rows' and the hover's words, the reset's count. */
function applyColourChoices(): void {
  const n = chosenCount(colourChoices);
  viewer.setColourOverrides(n ? viewerColours(rowColours(colourChoices, rowNames()), S.springs.length) : null);
  paintSwatches();
  refreshCableWords();
  updateTooltip();
  renderResetColours();
  saveMemory();
}

/** Components' Reset colours: shown while a colour is chosen. */
function renderResetColours(): void {
  const b = document.getElementById("resetColours");
  if (!b) return;
  const n = chosenCount(colourChoices);
  b.hidden = n === 0;
  const w = resetWords(n);
  b.setAttribute("aria-label", w.text);
  b.title = w.title;
}

function useOf(kind: ColumnKind, i: number): ColourUse {
  return colourUses()?.[kind][i] ?? { colour: null, source: "tension" };
}
const bodyUse = (i: number): ColourUse => useOf("bodies", i);

/** A row's swatch: what paintSwatches colours; over it (rung AH.7), the
 *  row's colour for the session, a colour input as large as the swatch
 *  and unseen, so a click on the swatch opens the system's colour picker
 *  and the row keeps its width.  The swatch is a group named by its
 *  colour's words, the input inside it named by its element's name
 *  (partchoices.ts rowLabels). */
function swatch(kind: ColumnKind, name: string): HTMLElement {
  const sw = document.createElement("div");
  sw.className = "component-color";
  sw.setAttribute("role", "group");
  const pick = document.createElement("input");
  pick.type = "color";
  pick.className = "component-pick";
  pick.dataset.row = name;
  pick.addEventListener("input", () => setRowColour(kind, name, pick.value));
  sw.append(pick);
  return sw;
}

/** Each row's swatch in the colour its element is drawn in, its title and
 *  name for a screen reader the colour and where it came from
 *  (theme.ts colourWords); a cable coloured by its tension shows the
 *  run's scale. */
function paintSwatches(): void {
  const uses = colourUses();
  if (!uses) return;
  const lists: Record<ColumnKind, string> = { bodies: "bodyList", cables: "cableList", springs: "springList", couplings: "couplingList", pins: "pinList", contacts: "contactList", laws: "lawList", forces: "forceList", stops: "stopList", loads: "loadList" };
  for (const kind of COLUMN_KINDS) {
    document.querySelectorAll<HTMLElement>(`#${lists[kind]} .component-item`).forEach((row, i) => {
      const u = uses[kind][i];
      const sw = row.querySelector<HTMLElement>(".component-color");
      if (!u || !sw) return;
      sw.style.background = u.colour ?? viewer.tensionScale.cssGradient();
      const words = colourWords(u);
      sw.title = words;
      sw.setAttribute("aria-label", words);
      sw.dataset.source = u.source;
      sw.dataset.colour = u.colour ?? "";
      // rung AH.7: the row's colour control, at the colour drawn (a cable
      // by its tension: black, the picker's own start) and named by its row
      const pick = sw.querySelector<HTMLInputElement>(".component-pick");
      if (pick) {
        const name = pick.dataset.row ?? "";
        const chosen = colourChoices[kind]?.[name] ?? null;
        const l = rowLabels(name, chosen);
        const v = u.colour ?? "#000000";
        if (pick.value !== v) pick.value = v;
        pick.title = l.colourTitle;
        pick.setAttribute("aria-label", l.colour);
      }
    });
  }
}

/** The View's "colour cables by" (rung F.9): the cables drawn again, the
 *  column's swatches and words, the legend and the hover say it. */
function setCableColouring(by: CableColouring): void {
  viewer.setCableColouring(by);
  $<HTMLSelectElement>("cableColours").value = by;
  paintSwatches();
  refreshCableWords();
  if (legendArgs) fillLegend(legendArgs.run, legendArgs.drums);
  updateTooltip();
}

/** The springs' rows (rung F.5, 1.7.0; the peer rule, CONTRIBUTING's
 *  "Adding a capability": a spring listed with show and hide as a cord
 *  is): a show box, the name with its stiffness, and the pointer on a row
 *  marking the drawn spring as the pointer on the spring marks its row. */
function fillSpringList(): void {
  const sl = $("springList");
  sl.innerHTML = "";
  S.springRowHover = null;
  S.springViewHover = null;
  S.springs.forEach((s, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${s.name}`;
    cb.setAttribute("aria-label", `show ${s.name}`);
    // the row's box and the popup's set the same state (rung L.4:
    // setSpringShown)
    cb.addEventListener("change", () => setSpringShown(k, cb.checked));
    // a button (rung F.8): it chooses the spring for the read-out, as a
    // body's name does, and the keyboard reaches the hover a pointer gives
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    springRowWords(name, s, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "spring", index: k })));
    item.addEventListener("pointerenter", () => springRowHover(k));
    item.addEventListener("pointerleave", () => springRowHover(null));
    name.addEventListener("focus", () => springRowHover(k));
    name.addEventListener("blur", () => springRowHover(null));
    item.append(cb, swatch("springs", s.name), name);
    sl.appendChild(item);
  });
  // rung X.7: the joint springs' rows after the point springs', the
  // spring's peer (a class of their own tells them apart: selection.ts
  // kindRows)
  S.jsRowHover = null;
  S.jsViewHover = null;
  S.jointSprings.forEach((js, k) => {
    const item = document.createElement("div");
    item.className = `component-item ${JOINT_SPRING_ROW}`;
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${js.name}`;
    cb.setAttribute("aria-label", `show ${js.name}`);
    cb.addEventListener("change", () => setJointSpringShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    jointSpringRowWords(name, js, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "joint_spring", index: k })));
    item.addEventListener("pointerenter", () => jointSpringRowHover(k));
    item.addEventListener("pointerleave", () => jointSpringRowHover(null));
    name.addEventListener("focus", () => jointSpringRowHover(k));
    name.addEventListener("blur", () => jointSpringRowHover(null));
    item.append(cb, swatch("springs", js.name), name);
    sl.appendChild(item);
  });
  if (!S.springs.length && !S.jointSprings.length) sl.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markSprings();
  markJointSprings();
  // a spring selected before the list came (or one the new list lacks)
  choose(S.selection, "kept");
}

/** A spring's row: its name and stiffness, its ends, damping, rest length
 *  and travel in its title, in the settings' units (components.ts). */
function springRowWords(el: HTMLElement, s: SpringInfo, k: number): void {
  const w = springWords(s, (m) => fmtLength(m));
  el.innerHTML = `${esc(s.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  // its colour where the kind is named (rung F.9)
  el.title = `${w.title}, ${colourWords(useOf("springs", k))}. Click to read its force and length`;
}

/** The pointer (or the keyboard's focus) on a spring's row, or off it. */
function springRowHover(k: number | null): void {
  S.springRowHover = k;
  markSprings();
}

/** The spring under the pointer in the view, or none. */
function setSpringViewHover(k: number | null): void {
  if (S.springViewHover === k) return;
  S.springViewHover = k;
  markSprings();
}

/** The hovered spring marked as the state says: its coil in the view
 *  (viewer.ts, setSpringMark) and its row (`hovered`). */
function markSprings(): void {
  const h = hoveredOf(S.springRowHover, S.springViewHover);
  viewer.setSpringMark(h);
  document.querySelectorAll<HTMLElement>(kindRows("spring")).forEach((row, k) => row.classList.toggle("hovered", k === h));
}

// ---- the joint springs (rung X.7, 1.14.0; the spring's peer surfaces) -------

/** A joint spring's row: its name and stiffness, its joint, damping, rest
 *  and travel in its title (jointspring.ts jointSpringWords). */
function jointSpringRowWords(el: HTMLElement, js: JointSpringInfo, k: number): void {
  const w = jointSpringWords(js);
  el.innerHTML = `${esc(js.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  el.title = `${w.title}, ${colourWords(useOf("springs", S.springs.length + k))}. Click to read its ${js.joint === "hinge" ? "moment" : "force"} and q`;
}

/** The pointer (or the keyboard's focus) on a joint spring's row, or off it. */
function jointSpringRowHover(k: number | null): void {
  S.jsRowHover = k;
  markJointSprings();
}

/** The joint spring under the pointer in the view, or none. */
function setJointSpringViewHover(k: number | null): void {
  if (S.jsViewHover === k) return;
  S.jsViewHover = k;
  markJointSprings();
}

/** The hovered joint spring marked as the state says: its coil in the view
 *  and its row. */
function markJointSprings(): void {
  const h = hoveredOf(S.jsRowHover, S.jsViewHover);
  viewer.setJointSpringMark(h);
  document.querySelectorAll<HTMLElement>(kindRows("joint_spring")).forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Joint spring `k` shown or hidden, by its row's box or the popup's (or
 *  its Hide), kept for a reload (`hiddenJointSprings`), as a spring's. */
function setJointSpringShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("joint_spring")} input[type=checkbox]`)[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setJointSpringVisible(k, on);
  if (!on && S.jsViewHover === k) S.jsViewHover = null;
  markJointSprings();
  renderInfo();
  renderPopup();
  saveMemory();
}

/** A joint spring's index in the turns' joint spring series (the store's
 *  `jointSpringNames`, the plot's) and whether its joint is linear, or
 *  null where the series does not name it (not come yet, or refused). */
function jointSpringPlotIndex(k: number): { index: number; linear: boolean } | null {
  const js = S.jointSprings[k];
  const i = js === undefined ? -1 : (S.store?.jointSpringNames?.indexOf(js.name) ?? -1);
  return js && i >= 0 ? { index: i, linear: coordinateKind(js.joint) === "slide" } : null;
}

/** A screw's index in the turns' screw series (the store's `screwNames`,
 *  each screw's body), or -1. */
function screwPlotIndex(s: ScrewInfo): number {
  return S.store?.screwNames?.indexOf(s.name) ?? -1;
}

/** The run's screws and joint springs as the plot names them (plot.ts
 *  PlotScrewParts), in the series' order, each joint spring matched by
 *  name to the scene's for its joint; null while the series has named
 *  neither. */
function plotScrewParts(): PlotScrewParts | null {
  const st = S.store;
  if (!st?.screwNames && !st?.jointSpringNames) return null;
  return {
    screws: st.screwNames ?? [],
    jointSprings: (st.jointSpringNames ?? []).map((name) => {
      const js = S.jointSprings.find((x) => x.name === name);
      return { name, linear: js ? coordinateKind(js.joint) === "slide" : false };
    }),
  };
}

/** A screw's turn and friction torque at a frame, from the run's series
 *  (null where not read). */
function screwReadingAt(s: ScrewInfo, f: { screws?: { turn: ArrayLike<number>; torque: ArrayLike<number> } } | null | undefined): { turn: number | null; torque: number | null } {
  const i = screwPlotIndex(s);
  const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  return i < 0 ? { turn: null, torque: null } : { turn: num(f?.screws?.turn[i]), torque: num(f?.screws?.torque[i]) };
}

/** A joint spring's moment and q at a frame, from the run's series. */
function jointSpringReadingAt(k: number, f: { jointSprings?: { moment: ArrayLike<number>; q: ArrayLike<number> } } | null | undefined): { moment: number | null; q: number | null } {
  const at = jointSpringPlotIndex(k);
  const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  return at === null ? { moment: null, q: null } : { moment: num(f?.jointSprings?.moment[at.index]), q: num(f?.jointSprings?.q[at.index]) };
}

/** The couplings' rows (rung U.7, 1.12.0; the spring's peer surfaces): a
 *  show box, the name with its ratio, and the pointer on a row marking
 *  the drawn coupling as the pointer on its lines marks its row. */
function fillCouplingList(): void {
  const cl = $("couplingList");
  cl.innerHTML = "";
  S.couplingRowHover = null;
  S.couplingViewHover = null;
  S.couplings.forEach((c, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${c.name}`;
    cb.setAttribute("aria-label", `show ${c.name}`);
    cb.addEventListener("change", () => setCouplingShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    couplingRowWords(name, c, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "coupling", index: k })));
    item.addEventListener("pointerenter", () => couplingRowHover(k));
    item.addEventListener("pointerleave", () => couplingRowHover(null));
    name.addEventListener("focus", () => couplingRowHover(k));
    name.addEventListener("blur", () => couplingRowHover(null));
    item.append(cb, swatch("couplings", c.name), name);
    cl.appendChild(item);
  });
  if (!S.couplings.length) cl.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markCouplings();
  choose(S.selection, "kept");
}

/** A coupling's row: its name and ratio, its bodies, joints, efficiency
 *  and backlash in its title, in the settings' units (coupling.ts). */
function couplingRowWords(el: HTMLElement, c: CouplingInfo, k: number): void {
  const w = couplingWords(c, (m) => fmtLength(m), fmtCouplingD(c, (m) => fmtLength(m)));
  el.innerHTML = `${esc(c.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  el.title = `${w.title}, ${colourWords(useOf("couplings", k))}. Click to read its ${c.joint_b === "slide" ? "force" : "torque"}, d and loss`;
}

/** The pointer (or the keyboard's focus) on a coupling's row, or off it. */
function couplingRowHover(k: number | null): void {
  S.couplingRowHover = k;
  markCouplings();
}

/** The coupling under the pointer in the view, or none. */
function setCouplingViewHover(k: number | null): void {
  if (S.couplingViewHover === k) return;
  S.couplingViewHover = k;
  markCouplings();
}

/** The hovered coupling marked as the state says: its lines in the view
 *  (viewer.ts setCouplingMark) and its row. */
function markCouplings(): void {
  const h = hoveredOf(S.couplingRowHover, S.couplingViewHover);
  viewer.setCouplingMark(h);
  document.querySelectorAll<HTMLElement>("#couplingList .component-item").forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Coupling `k` shown or hidden, by its row's box or the popup's (or its
 *  Hide), as a spring's. */
function setCouplingShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>("#couplingList .component-item input[type=checkbox]")[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setCouplingVisible(k, on);
  if (!on && S.couplingViewHover === k) S.couplingViewHover = null;
  markCouplings();
  renderInfo();
  renderPopup();
  saveMemory();
}

/** A coupling's index in the turns' coupling series (`meta.couplings`,
 *  the plot's) and whether its driven body slides, or null where the
 *  series does not name it (not come yet, or refused). */
function couplingPlotIndex(k: number): { index: number; linear: boolean } | null {
  const c = S.couplings[k];
  const i = c === undefined ? -1 : (S.store?.couplingNames?.indexOf(c.name) ?? -1);
  return c && i >= 0 ? { index: i, linear: c.joint_b === "slide" } : null;
}

/** The run's couplings as the plot names them (plot.ts PlotCoupling), in
 *  the series' order, each matched by name to the scene's for its joint;
 *  null while the series has not named them. */
function plotCouplings(): PlotCoupling[] | null {
  const names = S.store?.couplingNames;
  if (!names) return null;
  return names.map((name) => ({ name, linear: S.couplings.find((c) => c.name === name)?.joint_b === "slide" }));
}

/** A line's points on screen for the popup's anchor: a cable's or a
 *  spring's (rung L.4), a coupling's lines (rung U.7), a pin's ends and a
 *  slot's line (rung W.7). */
function lineAnchor(kind: "cable" | "spring" | "coupling" | "pin" | "joint_spring" | "contact" | "law" | "force_law" | "stop" | "load", index: number): ({ x: number; y: number } | null)[] {
  // rung AN.11 (attempt 4): a load's arrow
  if (kind === "load") return viewer.loadAnchorPoints(index);
  // rung AH.1: a stop's blocks
  if (kind === "stop") return viewer.stopAnchorPoints(index);
  // rung AD.7: a force law's glyph
  if (kind === "force_law") return viewer.forceAnchorPoints(index);
  // rung Z.7: a law's profile and its follower's point
  if (kind === "law") return viewer.lawAnchorPoints(index);
  if (kind === "pin") return viewer.pinAnchorPoints(index);
  // rung Y.8: a contact's mark
  if (kind === "contact") return viewer.contactAnchorPoints(index);
  // rung X.7: a joint spring's coil
  if (kind === "joint_spring") return viewer.jointSpringAnchorPoints(index);
  return kind === "coupling" ? viewer.couplingAnchorPoints(index) : viewer.lineAnchorPoints(kind, index);
}

// ---- the pins and slots (rung W.7, 1.13.0; the spring's peer surfaces) ------

/** The pins' and slots' rows: a show box, the name with its kind, and the
 *  pointer on a row marking the drawn pin as the pointer on the pin marks
 *  its row. */
function fillPinList(): void {
  const pl = $("pinList");
  pl.innerHTML = "";
  S.pinRowHover = null;
  S.pinViewHover = null;
  S.pins.forEach((p, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${p.name}`;
    cb.setAttribute("aria-label", `show ${p.name}`);
    cb.addEventListener("change", () => setPinShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    pinRowWords(name, p, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "pin", index: k })));
    item.addEventListener("pointerenter", () => pinRowHover(k));
    item.addEventListener("pointerleave", () => pinRowHover(null));
    name.addEventListener("focus", () => pinRowHover(k));
    name.addEventListener("blur", () => pinRowHover(null));
    item.append(cb, swatch("pins", p.name), name);
    pl.appendChild(item);
  });
  if (!S.pins.length) pl.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markPins();
  choose(S.selection, "kept");
}

/** A pin's row: its name and kind, its bodies, points and axis in its
 *  title, in the settings' length (pin.ts pinWords). */
function pinRowWords(el: HTMLElement, p: PinInfo, k: number): void {
  const w = pinWords(p, (m) => fmtLength(m));
  el.innerHTML = `${esc(p.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  el.title = `${w.title}, ${colourWords(useOf("pins", k))}. Click to read its reaction`;
}

/** The pointer (or the keyboard's focus) on a pin's row, or off it. */
function pinRowHover(k: number | null): void {
  S.pinRowHover = k;
  markPins();
}

/** The pin under the pointer in the view, or none. */
function setPinViewHover(k: number | null): void {
  if (S.pinViewHover === k) return;
  S.pinViewHover = k;
  markPins();
}

/** The hovered pin marked as the state says: its pin in the view
 *  (viewer.ts setPinMark) and its row. */
function markPins(): void {
  const h = hoveredOf(S.pinRowHover, S.pinViewHover);
  viewer.setPinMark(h);
  document.querySelectorAll<HTMLElement>("#pinList .component-item").forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Pin `k` shown or hidden, by its row's box or the popup's (or its
 *  Hide), as a spring's. */
function setPinShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>("#pinList .component-item input[type=checkbox]")[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setPinVisible(k, on);
  if (!on && S.pinViewHover === k) S.pinViewHover = null;
  markPins();
  renderInfo();
  renderPopup();
  saveMemory();
}

/** A pin's index in the turns' pin series (`pins` then `slots`, the
 *  plot's: the store's `pinSeries`), its kind and its components, or null
 *  where the series does not name it (not come yet, or refused). */
function pinPlotIndex(k: number): { index: number; kind: "pin" | "slot"; components: number } | null {
  const p = S.pins[k];
  const i = p === undefined ? -1 : (S.store?.pinSeries?.findIndex((x) => x.name === p.name && x.kind === p.kind) ?? -1);
  const ser = S.store?.pinSeries?.[i];
  return p && ser ? { index: i, kind: ser.kind, components: ser.normals.length } : null;
}

/** The run's pins and slots as the plot names them (plot.ts PlotPin), in
 *  the series' order; null while the series has not named them. */
function plotPins(): PlotPin[] | null {
  return S.store?.pinSeries ?? null;
}

/** The run's contacts as the plot names them, in the series' order (the
 *  store's `contactNames`, rung Y.8); null while the series has not named
 *  them. */
function plotContacts(): string[] | null {
  return S.store?.contactNames ?? null;
}

/** The run's laws as the plot names them, in the series' order (the
 *  store's `lawNames`, rung Z.7), each with whether its body_b is a slide;
 *  null while the series has not named them. */
function plotLaws(): PlotLaw[] | null {
  const names = S.store?.lawNames;
  if (!names) return null;
  return names.map((name) => {
    const l = S.laws.find((x) => x.name === name);
    return { name, linear: l ? lawKinds(l).slideB : false };
  });
}

/** The run's force laws as the plot names them, in the series' order (the
 *  store's `forceNames`, rung AD.7); null while the series has not named
 *  them. */
function plotForces(): string[] | null {
  return S.store?.forceNames ?? null;
}

/** The bodies whose joint reactions the run wrote, as the plot names
 *  them, in the series' order (the store's `reactionNames`, meta.reactions,
 *  rung AA.7); null while the series has not named them, or a run that
 *  wrote none. */
function plotReactions(): string[] | null {
  return S.store?.reactionNames ?? null;
}

/** The joint reactions' sizes in the run (plot.ts quantityScale: the
 *  run's largest force, and that force at the model's size for a moment),
 *  under a millionth of which the hover reads 0 (reaction.ts
 *  reactionLine). */
function reactionScale(): { force: number; moment: number } {
  const sc = runScale();
  const bodies = jointBodies();
  return { force: quantityScale({ kind: "reaction_force", reaction: 0 }, bodies, sc), moment: quantityScale({ kind: "reaction_moment", reaction: 0 }, bodies, sc) };
}

/** A pin's components at the frame shown and its normals (the series'),
 *  or nulls where not read. */
function pinReadingAt(k: number, f: { pins?: readonly (ArrayLike<number> | undefined)[] } | null | undefined): { components: number[] | null; normals: [number, number, number][] | null } {
  const at = pinPlotIndex(k);
  if (!at) return { components: null, normals: null };
  const c = f?.pins?.[at.index];
  return { components: c ? Array.from(c) : null, normals: S.store?.pinSeries?.[at.index]?.normals ?? null };
}

// ---- the contacts (rung Y.8, 1.15.0; the spring's peer surfaces) ----------

/** The contacts' rows: a show box, the name with its friction
 *  coefficient, and the pointer on a row marking the drawn contact (its
 *  mark and its patches' outlines) as the pointer on its mark marks its
 *  row. */
function fillContactList(): void {
  const cl = $("contactList");
  cl.innerHTML = "";
  S.contactRowHover = null;
  S.contactViewHover = null;
  S.contacts.forEach((c, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${c.name}`;
    cb.setAttribute("aria-label", `show ${c.name}`);
    cb.addEventListener("change", () => setContactShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    contactRowWords(name, c, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "contact", index: k })));
    item.addEventListener("pointerenter", () => contactRowHover(k));
    item.addEventListener("pointerleave", () => contactRowHover(null));
    name.addEventListener("focus", () => contactRowHover(k));
    name.addEventListener("blur", () => contactRowHover(null));
    item.append(cb, swatch("contacts", c.name), name);
    cl.appendChild(item);
  });
  if (!S.contacts.length) cl.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markContacts();
  choose(S.selection, "kept");
}

/** A contact's row: its name and friction coefficient, its pair in its
 *  title (contact.ts contactWords). */
function contactRowWords(el: HTMLElement, c: ContactInfo, k: number): void {
  const w = contactWords(c);
  el.innerHTML = `${esc(c.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  el.title = `${w.title}, ${colourWords(useOf("contacts", k))}. Click to read its normal force, friction and gap`;
}

/** The pointer (or the keyboard's focus) on a contact's row, or off it. */
function contactRowHover(k: number | null): void {
  S.contactRowHover = k;
  markContacts();
}

/** The contact under the pointer in the view, or none. */
function setContactViewHover(k: number | null): void {
  if (S.contactViewHover === k) return;
  S.contactViewHover = k;
  markContacts();
}

/** The hovered contact marked as the state says: its mark and patches in
 *  the view (viewer.ts setContactMark) and its row. */
function markContacts(): void {
  const h = hoveredOf(S.contactRowHover, S.contactViewHover);
  viewer.setContactMark(h);
  document.querySelectorAll<HTMLElement>(kindRows("contact")).forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Contact `k` shown or hidden, by its row's box or the popup's (or its
 *  Hide), kept for a reload (`hiddenContacts`), as a spring's. */
function setContactShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("contact")} input[type=checkbox]`)[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setContactVisible(k, on);
  if (!on && S.contactViewHover === k) S.contactViewHover = null;
  markContacts();
  renderInfo();
  renderPopup();
  saveMemory();
}

/** A contact's index in the turns' contact series (`meta.contacts`, the
 *  plot's: the store's `contactNames`), or null where the series does not
 *  name it (not come yet, or refused). */
function contactPlotIndex(k: number): number | null {
  const c = S.contacts[k];
  const i = c === undefined ? -1 : (S.store?.contactNames?.indexOf(c.name) ?? -1);
  return i >= 0 ? i : null;
}

/** A contact's normal force, friction's size and gap at a frame (the
 *  series'), nulls where not read. */
function contactReadingAt(k: number, f: { contacts?: { normal: ArrayLike<number>; friction: readonly (readonly number[])[]; gap: ArrayLike<number> } } | null | undefined): ContactReading {
  const i = contactPlotIndex(k);
  const fc = f?.contacts;
  if (i === null || !fc) return { normal: null, friction: null, gap: null };
  const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  return { normal: num(fc.normal[i]), friction: num(frictionSize(fc.friction[i])), gap: num(fc.gap[i]) };
}

// ---- the laws (rung Z.7, 1.16.0; the contact's peer surfaces) ---------------

/** A law's coordinate kinds (law.ts LawKinds): whether body_a and body_b
 *  are slides, from the run's bodies (readout.ts isLinear). */
function lawKinds(l: LawInfo): LawKinds {
  const kind = (i: number | null): string => (i === null ? "" : (S.run?.bodies[i]?.kind ?? ""));
  return { slideA: isLinear(kind(l.body_a_index)), slideB: isLinear(kind(l.body_b_index)) };
}

/** An event with, for a law's (its `law` value naming one of the
 *  scene's), that law's bodies' kinds, so its words put its q_a and gap
 *  in their bodies' units (events.ts EventPlace); any other as it is. */
function eventPlace<E extends { values: Record<string, unknown> }>(e: E): E & { law: LawKinds | null } {
  const k = lawOfEvent(e.values, S.laws.map((l) => l.name));
  const l = k >= 0 ? S.laws[k] : undefined;
  return { ...e, law: l ? lawKinds(l) : null };
}

/** The laws' rows: a show box, the name with its sense, and the pointer on
 *  a row marking the drawn law (its profile and point) as the pointer on
 *  it marks its row. */
function fillLawList(): void {
  const ll = $("lawList");
  ll.innerHTML = "";
  S.lawRowHover = null;
  S.lawViewHover = null;
  S.laws.forEach((l, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${l.name}`;
    cb.setAttribute("aria-label", `show ${l.name}`);
    cb.addEventListener("change", () => setLawShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    lawRowWords(name, l, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "law", index: k })));
    item.addEventListener("pointerenter", () => lawRowHover(k));
    item.addEventListener("pointerleave", () => lawRowHover(null));
    name.addEventListener("focus", () => lawRowHover(k));
    name.addEventListener("blur", () => lawRowHover(null));
    item.append(cb, swatch("laws", l.name), name);
    ll.appendChild(item);
  });
  if (!S.laws.length) ll.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markLaws();
  choose(S.selection, "kept");
}

/** A law's row: its name and sense, what it bounds in its title (law.ts
 *  lawWords). */
function lawRowWords(el: HTMLElement, l: LawInfo, k: number): void {
  const w = lawWords(l, lawKinds(l));
  el.innerHTML = `${esc(l.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  el.title = `${w.title}, ${colourWords(useOf("laws", k))}. Click to read its force, gap and friction`;
}

/** The pointer (or the keyboard's focus) on a law's row, or off it. */
function lawRowHover(k: number | null): void {
  S.lawRowHover = k;
  markLaws();
}

/** The law under the pointer in the view, or none. */
function setLawViewHover(k: number | null): void {
  if (S.lawViewHover === k) return;
  S.lawViewHover = k;
  markLaws();
}

/** The hovered law marked as the state says: in the view (viewer.ts
 *  setLawMark) and its row. */
function markLaws(): void {
  const h = hoveredOf(S.lawRowHover, S.lawViewHover);
  viewer.setLawMark(h);
  document.querySelectorAll<HTMLElement>(kindRows("law")).forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Law `k` shown or hidden, by its row's box or the popup's (or its
 *  Hide), kept for a reload (`hiddenLaws`), as a contact's. */
function setLawShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("law")} input[type=checkbox]`)[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setLawVisible(k, on);
  if (!on && S.lawViewHover === k) S.lawViewHover = null;
  markLaws();
  renderInfo();
  renderPopup();
  saveMemory();
}

/** A law's index in the turns' law series (`meta.laws`, the plot's: the
 *  store's `lawNames`) and whether its body_b is a slide, or null where
 *  the series does not name it (not come yet, or refused). */
function lawPlotIndex(k: number): { index: number; linear: boolean } | null {
  const l = S.laws[k];
  const i = l === undefined ? -1 : (S.store?.lawNames?.indexOf(l.name) ?? -1);
  return i >= 0 && l ? { index: i, linear: lawKinds(l).slideB } : null;
}

/** A law's force, gap, friction and body_a's place in its table at a
 *  frame (the series'), nulls where not read. */
function lawReadingAt(k: number, f: { laws?: { force: ArrayLike<number>; gap: ArrayLike<number>; friction: ArrayLike<number>; qa?: ArrayLike<number> } } | null | undefined): LawReading {
  const i = lawPlotIndex(k)?.index ?? null;
  const fl = f?.laws;
  if (i === null || !fl) return { force: null, gap: null, friction: null, qa: null };
  const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  return { force: num(fl.force[i]), gap: num(fl.gap[i]), friction: num(fl.friction[i]), qa: num(fl.qa?.[i]) };
}

// ---- the force laws (rung AD.7, 1.20.0; the spring's peer surfaces) --------

/** The force laws' units in words (forcelaw.ts ForceFmt): the settings'. */
const forceFmt = { force: fmtForce, length: (m: number): string => fmtLength(m) };

/** The sizes element `k` of a kind is drawn at and whose, in the
 *  read-out's one line (rung AN.10: the tooltip and the card; each module's
 *  words, readout.ts sizeWords); null where it has none to name (a pin's
 *  diameter is its own line). */
function sizesLine(kind: "coupling" | "pin" | "contact" | "law" | "force_law", k: number): string | null {
  const len = (m: number): string => fmtLength(m);
  const size = viewer.sceneSize();
  switch (kind) {
    case "coupling": {
      const d = viewer.couplingDrawnOf(k);
      return d ? couplingSizesLine(d.placed, d.kind, viewer.couplingRadiiOf(k), len) : null;
    }
    case "pin": {
      const p = S.pins[k];
      return p ? slotSizeWords(p, size, len) : null;
    }
    case "contact": {
      const c = S.contacts[k];
      return c ? contactSizeWords(c, size, len) : null;
    }
    case "law": {
      const l = S.laws[k];
      return l ? lawSizeWords(l, size, len) : null;
    }
    case "force_law": {
      const f = S.forces[k];
      return f ? forceSizeWords(f, size, viewer.forceLayOf(k), len) : null;
    }
  }
}

/** The force laws' rows: a show box, the name with its kind, and the
 *  pointer on a row marking the drawn glyph as the pointer on it marks its
 *  row. */
function fillForceList(): void {
  const fl = $("forceList");
  fl.innerHTML = "";
  S.forceRowHover = null;
  S.forceViewHover = null;
  S.forces.forEach((f, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${f.name}`;
    cb.setAttribute("aria-label", `show ${f.name}`);
    cb.addEventListener("change", () => setForceShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    forceRowWords(name, f, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "force_law", index: k })));
    item.addEventListener("pointerenter", () => forceRowHover(k));
    item.addEventListener("pointerleave", () => forceRowHover(null));
    name.addEventListener("focus", () => forceRowHover(k));
    name.addEventListener("blur", () => forceRowHover(null));
    item.append(cb, swatch("forces", f.name), name);
    fl.appendChild(item);
  });
  if (!S.forces.length) fl.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markForces();
  choose(S.selection, "kept");
}

/** A force law's row: its name and kind, its law and ends in its title
 *  (forcelaw.ts forceWords). */
function forceRowWords(el: HTMLElement, f: ForceInfo, k: number): void {
  const w = forceWords(f, forceFmt);
  el.innerHTML = `${esc(f.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  el.title = `${w.title}, ${colourWords(useOf("forces", k))}. Click to read its force and ${f.kind === "magnet" ? "gap" : "length"}`;
}

/** The pointer (or the keyboard's focus) on a force law's row, or off it. */
function forceRowHover(k: number | null): void {
  S.forceRowHover = k;
  markForces();
}

/** The force law under the pointer in the view, or none. */
function setForceViewHover(k: number | null): void {
  if (S.forceViewHover === k) return;
  S.forceViewHover = k;
  markForces();
}

/** The hovered force law marked as the state says: in the view (viewer.ts
 *  setForceMark) and its row. */
function markForces(): void {
  const h = hoveredOf(S.forceRowHover, S.forceViewHover);
  viewer.setForceMark(h);
  document.querySelectorAll<HTMLElement>(kindRows("force_law")).forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Force law `k` shown or hidden, by its row's box or the popup's (or its
 *  Hide), kept for a reload (`hiddenForces`), as a spring's. */
function setForceShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("force_law")} input[type=checkbox]`)[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setForceVisible(k, on);
  if (!on && S.forceViewHover === k) S.forceViewHover = null;
  markForces();
  renderInfo();
  renderPopup();
  saveMemory();
}

/** A force law's index in the turns' force law series (`meta.forces`, the
 *  plot's: the store's `forceNames`), or null where the series does not
 *  name it (not come yet, or refused). */
function forcePlotIndex(k: number): number | null {
  const f = S.forces[k];
  const i = f === undefined ? -1 : (S.store?.forceNames?.indexOf(f.name) ?? -1);
  return i >= 0 ? i : null;
}

/** A force law's force and length at a frame (the series'), nulls where
 *  not read. */
function forceReadingAt(k: number, f: { forces?: { force: ArrayLike<number>; length: ArrayLike<number> } } | null | undefined): ForceReading {
  const i = forcePlotIndex(k);
  const ff = f?.forces;
  if (i === null || !ff) return { force: null, length: null };
  const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  return { force: num(ff.force[i]), length: num(ff.length[i]) };
}

// ---- the stops (rung AH.1, 1.23.0; the contact's peer surfaces) -----------

/** The stops' units in words (stop.ts, contact.ts ContactFmt): the
 *  settings'. */
const stopFmt = { force: fmtForce, length: (m: number): string => fmtLength(m) };

/** The stops' rows: a show box, the name with its bodies, and the pointer
 *  on a row marking the drawn blocks as the pointer on them marks its
 *  row. */
function fillStopList(): void {
  const sl = $("stopList");
  sl.innerHTML = "";
  S.stopRowHover = null;
  S.stopViewHover = null;
  S.stops.forEach((st, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = true;
    cb.title = `show / hide ${st.name}`;
    cb.setAttribute("aria-label", `show ${st.name}`);
    cb.addEventListener("change", () => setStopShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    stopRowWords(name, st, k);
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "stop", index: k })));
    item.addEventListener("pointerenter", () => stopRowHover(k));
    item.addEventListener("pointerleave", () => stopRowHover(null));
    name.addEventListener("focus", () => stopRowHover(k));
    name.addEventListener("blur", () => stopRowHover(null));
    item.append(cb, swatch("stops", st.name), name);
    sl.appendChild(item);
  });
  if (!S.stops.length) sl.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markStops();
  choose(S.selection, "kept");
}

/** A stop's row: its name and bodies, its faces and how it is drawn in
 *  its title (stop.ts stopWords). */
function stopRowWords(el: HTMLElement, st: StopInfo, k: number): void {
  const w = stopWords(st, stopFmt.length);
  el.innerHTML = `${esc(st.name)}<span class="component-kind">${esc(w.detail)}</span>`;
  el.title = `${w.title}, ${colourWords(useOf("stops", k))}. Click to read its force`;
}

/** The pointer (or the keyboard's focus) on a stop's row, or off it. */
function stopRowHover(k: number | null): void {
  S.stopRowHover = k;
  markStops();
}

/** The stop under the pointer in the view, or none. */
function setStopViewHover(k: number | null): void {
  if (S.stopViewHover === k) return;
  S.stopViewHover = k;
  markStops();
}

/** The hovered stop marked as the state says: in the view (viewer.ts
 *  setStopMark) and its row. */
function markStops(): void {
  const h = hoveredOf(S.stopRowHover, S.stopViewHover);
  viewer.setStopMark(h);
  document.querySelectorAll<HTMLElement>(kindRows("stop")).forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Stop `k` shown or hidden, by its row's box or the popup's (or its
 *  Hide), kept for a reload (`hiddenStops`), as a contact's. */
function setStopShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("stop")} input[type=checkbox]`)[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setStopVisible(k, on);
  if (!on && S.stopViewHover === k) S.stopViewHover = null;
  markStops();
  renderInfo();
  renderPopup();
  saveMemory();
}

/** The loads' words' units: the force's and the length's, the settings'. */
const loadFmt = { force: fmtForce, length: (m: number): string => fmtLength(m) };

/** The loads' rows (rung AN.11): a show box, the name with its body, and
 *  the pointer on a row marking the drawn arrow as the pointer on the
 *  arrow marks its row, as the stops' rows. */
function fillLoadList(): void {
  const ll = $("loadList");
  ll.innerHTML = "";
  S.loadRowHover = null;
  S.loadViewHover = null;
  const peak = S.loadPeak;
  S.loads.forEach((l, k) => {
    const item = document.createElement("div");
    item.className = "component-item";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = viewer.loadVisible[k] !== false;
    cb.title = `show / hide ${l.name}`;
    cb.setAttribute("aria-label", `show ${l.name}`);
    cb.addEventListener("change", () => setLoadShown(k, cb.checked));
    const name = document.createElement("button");
    name.type = "button";
    name.className = "component-name";
    name.setAttribute("aria-pressed", "false");
    const w = loadWords(l, peak, loadFmt, S.loadSpan);
    name.innerHTML = `${esc(l.name)}<span class="component-kind">${esc(w.detail)}</span>`;
    name.title = `${w.title}, ${colourWords(useOf("loads", k))}. Click to read its force`;
    // attempt 4: its name chooses it, as a stop's does
    name.addEventListener("click", () => choose(toggled(S.selection, { kind: "load", index: k })));
    item.addEventListener("pointerenter", () => loadRowHover(k));
    item.addEventListener("pointerleave", () => loadRowHover(null));
    name.addEventListener("focus", () => loadRowHover(k));
    name.addEventListener("blur", () => loadRowHover(null));
    cb.addEventListener("focus", () => loadRowHover(k));
    cb.addEventListener("blur", () => loadRowHover(null));
    // its colour and its picker, as a peer's (attempt 4: the loads a
    // section of the colour choices, components.ts COLUMN_KINDS)
    item.append(cb, swatch("loads", l.name), name);
    ll.appendChild(item);
  });
  if (!S.loads.length) ll.innerHTML = '<div class="list-note">none</div>';
  paintSwatches();
  markLoads();
  choose(S.selection, "kept");
}

/** The pointer (or the keyboard's focus) on a load's row, or off it. */
function loadRowHover(k: number | null): void {
  S.loadRowHover = k;
  markLoads();
}

/** The load under the pointer in the view, or none. */
function setLoadViewHover(k: number | null): void {
  if (S.loadViewHover === k) return;
  S.loadViewHover = k;
  markLoads();
}

/** The hovered load marked as the state says: its arrow in the view
 *  (viewer.ts setLoadMark) and its row. */
function markLoads(): void {
  const h = hoveredOf(S.loadRowHover, S.loadViewHover);
  viewer.setLoadMark(h);
  document.querySelectorAll<HTMLElement>("#loadList .component-item").forEach((row, k) => row.classList.toggle("hovered", k === h));
}

/** Load `k` shown or hidden, by its row's box, kept for a reload
 *  (`hiddenLoads`), as a stop's. */
function setLoadShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>("#loadList .component-item input[type=checkbox]")[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setLoadVisible(k, on);
  if (!on && S.loadViewHover === k) S.loadViewHover = null;
  markLoads();
  // attempt 4: the card's count and the popup's box with it, as a stop's
  renderInfo();
  renderPopup();
  saveMemory();
}

/** The stops' names in the run's joints series (`meta.stops`, the store's
 *  `jointsMeta`), or null while the series has not named them. */
function stopSeriesNames(): string[] | null {
  return S.store?.jointsMeta?.stops.map((s) => s.name) ?? null;
}

/** A stop's index in the joints series' stops (`meta.stops`, the plot's
 *  `stop` quantity), or null where the series does not name it (not come
 *  yet, or refused). */
function stopPlotIndex(k: number): number | null {
  const st = S.stops[k];
  const i = st === undefined ? -1 : (stopSeriesNames()?.indexOf(st.name) ?? -1);
  return i >= 0 ? i : null;
}

/** A load's quantity in the plot (attempt 4 of AN.11): its force from the
 *  scene's table, offered in a run (plot.ts quantityOptions' loads). */
function loadPlot(k: number): Quantity | null {
  const l = S.loads[k];
  return l && S.run?.kind === "trajectory" ? { kind: "load", load: k, force: l.force } : null;
}

/** A stop's force at a frame (the joints series' `stop_force`), null where
 *  not read. */
function stopForceAt(k: number, f: { joints?: { force: ArrayLike<number> } } | null | undefined): number | null {
  const i = stopPlotIndex(k);
  const v = i === null ? undefined : f?.joints?.force[i];
  return typeof v === "number" && Number.isFinite(v) ? v : null;
}

/** A cord's row: its name, its peak and its overload limit (the closing
 *  walk-through, item 3: the rating an overload event is judged against
 *  was in no place the viewer showed), and in its title its points,
 *  diameter and break load, in the settings' units. */
function cableWords(el: HTMLElement, c: RunSummary["cables"][number], j: number): void {
  const lim = overloadLimit(c);
  // rung J.7: a cord carrying a twisted segment says so (components.ts
  // twistWords): its row is the twist's, shown, hidden and chosen with it
  const tw = twistWords(twistsOf(S.twists, j).map((k) => S.twists[k]!), (m) => fmtLength(m), cordRunners(S.runners, j).map((k) => S.runners[k]!));
  // rung AB.7: a belt says so (components.ts beltWords), a cable's row
  const bw = beltWords(c, S.markNames?.nodes[j] ?? null);
  const peak = [c.tension_max !== null ? `peak ${formatNewtons(c.tension_max)}` : "", lim !== null ? `limit ${formatNewtons(lim)}` : "", tw.detail, bw.detail].filter((x) => x).join(", ");
  el.innerHTML = `${esc(c.name)}<span class="component-kind">${esc(peak)}</span>`;
  // rung AH.6: the band the scene's width draws it as, nothing without one
  const band = bandWords(decodeDisplay("cable", c).width, (m) => fmtLength(m));
  el.title = `${c.name}: ${c.points ?? "?"} points, diameter ${c.diameter !== null ? `${fmtLengthNumber(c.diameter)} ${units().length}` : "?"}` +
    (band ? `, ${band}` : "") +
    (c.break_load ? `, break load ${formatNewtons(c.break_load)}` : "") +
    (lim !== null && c.safety_factor !== null && c.safety_factor !== 1 ? ` over a safety factor of ${c.safety_factor}` : "") +
    (tw.title ? `, ${tw.title}` : "") +
    (bw.title ? `, ${bw.title}` : "") +
    `, ${colourWords(useOf("cables", j))}. Click to read its tension and length${tw.title ? ", its twist and twisted length" : ""}${cordRunners(S.runners, j).length ? ", its runners' place, friction and normal force" : ""}`;
}

/** The cords' and springs' rows written again (a unit changed); the
 *  boxes kept. */
/** A body's row's title: its kind, material, colour, mesh, screw and
 *  joint (rung AH.7: its own function, said again when its colour is
 *  chosen). */
function bodyRowTitle(b: RunSummary["bodies"][number], i: number): string {
  // rung AH.9: a body with no mesh to draw drawn as its shape says so
  const shape = drawnShape(b);
  const mesh = b.mesh && "url" in b.mesh ? `${b.mesh.faces.toLocaleString()} faces in the STL` : shape ? `${b.mesh ? `${b.mesh.error}; ` : ""}${shapeLine(shape)}` : b.mesh ? b.mesh.error : "no mesh";
  // rung X.7: a screw's body says it carries its pitch line (screw.ts)
  const screw = S.screws.find((sc) => sc.index === i);
  // rung AC.9: a body of several coordinates' row says what its joint
  // is and that it carries its mark (components.ts jointRowWords)
  const joint = jointOf(b);
  return `${b.name}: ${kindWords(b)}${b.material ? `, ${b.material}` : ""}, ${colourWords(bodyUse(i))}; ${mesh}${screw ? `; ${screwWords(screw, (m) => fmtLength(m))}` : ""}${joint ? `; ${jointRowWords(joint)}` : ""}. Click to read its joint`;
}

function refreshCableWords(): void {
  // rung AH.7: the bodies' rows too (a colour chosen for the session)
  const bodyRows = document.querySelectorAll<HTMLElement>("#bodyList .component-name");
  S.run?.bodies.forEach((b, i) => {
    const el = bodyRows[i];
    if (el) el.title = bodyRowTitle(b, i);
  });
  const rows = document.querySelectorAll<HTMLElement>("#cableList .component-name");
  S.run?.cables.forEach((c, j) => {
    const el = rows[j];
    if (el) cableWords(el, c, j);
  });
  const springRows = document.querySelectorAll<HTMLElement>(`${kindRows("spring")} .component-name`);
  S.springs.forEach((s, k) => {
    const el = springRows[k];
    if (el) springRowWords(el, s, k);
  });
  // rung X.7: the joint springs' rows, in the settings' units
  const jsRows = document.querySelectorAll<HTMLElement>(`${kindRows("joint_spring")} .component-name`);
  S.jointSprings.forEach((js, k) => {
    const el = jsRows[k];
    if (el) jointSpringRowWords(el, js, k);
  });
  const couplingRows = document.querySelectorAll<HTMLElement>("#couplingList .component-name");
  S.couplings.forEach((c, k) => {
    const el = couplingRows[k];
    if (el) couplingRowWords(el, c, k);
  });
  const pinRows = document.querySelectorAll<HTMLElement>("#pinList .component-name");
  S.pins.forEach((p, k) => {
    const el = pinRows[k];
    if (el) pinRowWords(el, p, k);
  });
  // rung Y.8: the contacts' rows
  const contactRows = document.querySelectorAll<HTMLElement>(`${kindRows("contact")} .component-name`);
  S.contacts.forEach((c, k) => {
    const el = contactRows[k];
    if (el) contactRowWords(el, c, k);
  });
  // rung Z.7: the laws' rows
  const lawRows = document.querySelectorAll<HTMLElement>(`${kindRows("law")} .component-name`);
  S.laws.forEach((l, k) => {
    const el = lawRows[k];
    if (el) lawRowWords(el, l, k);
  });
  // rung AD.7: the force laws' rows
  const forceRows = document.querySelectorAll<HTMLElement>(`${kindRows("force_law")} .component-name`);
  S.forces.forEach((f, k) => {
    const el = forceRows[k];
    if (el) forceRowWords(el, f, k);
  });
  // rung AH.1: the stops' rows
  const stopRows = document.querySelectorAll<HTMLElement>(`${kindRows("stop")} .component-name`);
  S.stops.forEach((st, k) => {
    const el = stopRows[k];
    if (el) stopRowWords(el, st, k);
  });
}

// ---- the chosen body and the marks (rung N.6: F-1, F-3) --------------------

/** The pointer (or the keyboard's focus) on a body's row, or off it. */
function rowHover(i: number | null): void {
  S.rowHover = i;
  markBodies();
}

/** The body chosen for the read-out (null: none): the test hook's and
 *  1.6.0's form of `choose`. */
function select(i: number | null): void {
  choose(i === null ? null : { kind: "body", index: i });
}

/** The name of the element selected, or null. */
function selectedName(): string | null {
  const sel = S.selection;
  if (!sel) return null;
  if (sel.kind === "body") return S.run?.bodies[sel.index]?.name ?? null;
  if (sel.kind === "cable") return S.run?.cables[sel.index]?.name ?? null;
  if (sel.kind === "coupling") return S.couplings[sel.index]?.name ?? null;
  if (sel.kind === "pin") return S.pins[sel.index]?.name ?? null;
  if (sel.kind === "joint_spring") return S.jointSprings[sel.index]?.name ?? null;
  if (sel.kind === "contact") return S.contacts[sel.index]?.name ?? null;
  if (sel.kind === "law") return S.laws[sel.index]?.name ?? null;
  if (sel.kind === "force_law") return S.forces[sel.index]?.name ?? null;
  if (sel.kind === "stop") return S.stops[sel.index]?.name ?? null;
  if (sel.kind === "load") return S.loads[sel.index]?.name ?? null;
  return S.springs[sel.index]?.name ?? null;
}

/** The body selected, or null (a cable, a spring or nothing selected). */
function selectedBody(): number | null {
  return selectedOf(S.selection, "body");
}

/** How many of each kind the run has: what a selection is held to. */
function selectionCounts(): Record<SelectionKind, number> {
  return { body: S.run?.bodies.length ?? 0, cable: S.run?.cables.length ?? 0, spring: S.springs.length, coupling: S.couplings.length, pin: S.pins.length, joint_spring: S.jointSprings.length, contact: S.contacts.length, law: S.laws.length, force_law: S.forces.length, stop: S.stops.length, load: S.loads.length };
}

/** A spring's index (in the column, /api/nodes' order) in the turns'
 *  spring series (`meta.springs`, the plot's), or null where the series
 *  does not name it (not come yet, or refused). */
function springPlotIndex(k: number): number | null {
  const name = S.springs[k]?.name;
  const i = name === undefined ? -1 : (S.store?.springsMeta?.names.indexOf(name) ?? -1);
  return i >= 0 ? i : null;
}

/** The run's twisted segments as the plot names them (rung J.7, plot.ts
 *  PlotTwist), in the series' order (the store's `twistNames`, the first
 *  answer's `meta.twists`), each matched by name to `/api/nodes?twists=1`'s
 *  (S.twists) for its cord, its rest length and its bound; null while the
 *  series has not named them (not come yet, none, or refused). */
function plotTwists(): (PlotTwist & { rest_length: number | null; max_stretch: number | null })[] | null {
  const names = S.store?.twistNames;
  if (!names) return null;
  return names.map((name) => {
    const t = S.twists.find((x) => x.name === name);
    return { name, cable: t?.cable ?? name, rest_length: t?.rest_length ?? null, max_stretch: t?.max_stretch ?? null };
  });
}

/** Cord `j`'s twisted segments by their index in the plot's series (rung
 *  J.7; none where it carries none or the series does not name them). */
function twistPlotIndices(j: number): number[] {
  const names = S.store?.twistNames ?? [];
  return twistsOf(S.twists, j)
    .map((k) => names.indexOf(S.twists[k]!.name))
    .filter((i) => i >= 0);
}

/** The run's runners as the plot names them (rung K.8, plot.ts
 *  PlotRunner), in the series' order (the store's `runnerNames`, the
 *  first answer's `meta.runners`), each matched by name to the scene's
 *  (S.runners) for its cord and node; null while the series has not named
 *  them (not come yet, none, or refused). */
function plotRunners(): PlotRunner[] | null {
  const names = S.store?.runnerNames;
  if (!names) return null;
  return names.map((name) => {
    const r = S.runners.find((x) => x.name === name);
    return { name, cable: r?.cable ?? name, node: r?.node ?? -1 };
  });
}

/** Cord `j`'s runners by their index in the plot's series (rung K.8; none
 *  where it carries none or the series does not name them). */
function runnerPlotIndices(j: number): number[] {
  const names = S.store?.runnerNames ?? [];
  return cordRunners(S.runners, j)
    .map((k) => names.indexOf(S.runners[k]!.name))
    .filter((i) => i >= 0);
}

/** The selection made (rung F.8, selection.ts): a body, a cable or a
 *  spring, or nothing.  Marked in the view and on its row, read out on
 *  the card, the plot's quantity by default where the user has not chosen
 *  one, its row revealed in the column (`how` "kept": the same selection
 *  checked again, after a list came in; nothing revealed). */
function choose(sel: Selection | null, how: "chosen" | "kept" = "chosen", anchor?: PopupAnchor, pointer?: PopupPointer): void {
  const next = validSelection(sel, selectionCounts());
  const changed = !sameSelection(next, S.selection);
  S.selection = next;
  if (changed || how === "chosen") applyPlotDefault();
  markBodies();
  renderReadout();
  if (how === "chosen") revealSelected();
  if (changed) fillExport();
  // rung L.3: the popup comes with the selection and goes with it, by
  // whatever way it went (popup.ts, popupAfter); after the read-out, so it
  // is placed clear of the card that opened
  setPopup(popupAfter(popup, S.selection, how, anchor, pointer));
}

// ---- the selection popup (rung L.3, popup.ts) --------------------------------

/** The popup as open (popup.ts), or null. */
let popup: PopupState | null = null;
/** The first Tab after it opened moves into it (popup.ts, tabIntoPopup). */
let popupTabPending = false;
/** Placed again at the next frame though nothing was drawn (opened, its
 *  content or a panel's size changed). */
let popupDirty = false;
/** What held the focus when the popup opened: given it back when the
 *  popup goes with the focus in it (Escape, Hide). */
let popupOpener: HTMLElement | null = null;

/** Body `i`'s opacity set, by its row's slider or the popup's: drawn,
 *  both sliders and their words, and kept for a reload (rung L.3: until
 *  then the row's alone set it, and a reload lost it). */
function setOpacity(i: number, o: number): void {
  viewer.setBodyOpacity(i, o);
  const row = document.querySelectorAll<HTMLElement>("#bodyList .component-item")[i];
  const op = row?.querySelector<HTMLInputElement>(".component-opacity");
  if (op && Number(op.value) !== o) op.value = String(o);
  const ov = row?.querySelector<HTMLElement>(".component-opacity-value");
  if (ov) ov.textContent = `${Math.round(o * 100)}%`;
  renderPopup();
  saveMemory();
}

/** Body `i` shown or hidden, by its row's box or the popup's (or its Hide):
 *  drawn so, both boxes ticked so, the section's range and the card again,
 *  and kept for a reload. */
function setBodyShown(i: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>("#bodyList .component-item input[type=checkbox]")[i];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setBodyVisible(i, on);
  syncSection(); // the section's range is over what is visible
  renderInfo();
  renderPopup();
  saveMemory();
}

/** Cable `j` shown or hidden, by its row's box or the popup's (or its
 *  Hide; rung L.4, as setBodyShown): drawn so, both boxes ticked so, the
 *  card, the read-out and the event's note again, and kept for a reload
 *  (`hiddenCables`). */
function setCableShown(j: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>("#cableList .component-item input[type=checkbox]")[j];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setCableVisible(j, on);
  renderInfo();
  // the selected cord's length is its laid rope's, which a hidden cord
  // has none of: the read-out redrawn both ways (attempt 2 of rung
  // F.8: hidden, the card kept the length it had; shown again, its "-")
  renderReadout();
  renderEventNote(); // the chosen event's cord hidden: Frame has nothing to frame (L-2)
  renderPopup();
  saveMemory();
}

/** Spring `k` shown or hidden, by its row's box or the popup's (or its
 *  Hide; rung L.4), kept for a reload (`hiddenSprings`), as a cable's. */
function setSpringShown(k: number, on: boolean): void {
  const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("spring")} input[type=checkbox]`)[k];
  if (cb && cb.checked !== on) cb.checked = on;
  viewer.setSpringVisible(k, on);
  // a hidden spring is not under the pointer any more
  if (!on && S.springViewHover === k) S.springViewHover = null;
  markSprings();
  // the card counts the springs shown, and a reload keeps them hidden,
  // as a cable's box does (the owner's rulings on F.5's attempt 1)
  renderInfo();
  renderReadout(); // the selected spring's length is its drawn ends', as a cord's (rung F.8)
  renderPopup();
  saveMemory();
}

/** Element `sel` shown or hidden, by the popup's box or its Hide: the
 *  row's own function for its kind, so the two agree (rungs L.3, L.4). */
function setShown(sel: Selection, on: boolean): void {
  if (sel.kind === "body") setBodyShown(sel.index, on);
  else if (sel.kind === "cable") setCableShown(sel.index, on);
  else if (sel.kind === "coupling") setCouplingShown(sel.index, on);
  else if (sel.kind === "pin") setPinShown(sel.index, on);
  else if (sel.kind === "joint_spring") setJointSpringShown(sel.index, on);
  else if (sel.kind === "contact") setContactShown(sel.index, on);
  else if (sel.kind === "law") setLawShown(sel.index, on);
  else if (sel.kind === "force_law") setForceShown(sel.index, on);
  else if (sel.kind === "stop") setStopShown(sel.index, on);
  else if (sel.kind === "load") setLoadShown(sel.index, on);
  else setSpringShown(sel.index, on);
}

/** Element `sel`'s name and whether it is shown, as its row has them
 *  (null: no such element). */
function subjectOf(sel: Selection): { name: string; shown: boolean; opacity: number } | null {
  if (sel.kind === "body") {
    const b = S.run?.bodies[sel.index];
    const vb = viewer.bodies[sel.index];
    return b ? { name: b.name, shown: vb?.visible !== false, opacity: vb?.opacity ?? 1 } : null;
  }
  if (sel.kind === "cable") {
    const c = S.run?.cables[sel.index];
    return c ? { name: c.name, shown: viewer.cableVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "coupling") {
    const c = S.couplings[sel.index];
    return c ? { name: c.name, shown: viewer.couplingVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "pin") {
    const p = S.pins[sel.index];
    return p ? { name: p.name, shown: viewer.pinVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "joint_spring") {
    const js = S.jointSprings[sel.index];
    return js ? { name: js.name, shown: viewer.jointSpringVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "contact") {
    const c = S.contacts[sel.index];
    return c ? { name: c.name, shown: viewer.contactVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "law") {
    const l = S.laws[sel.index];
    return l ? { name: l.name, shown: viewer.lawVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "force_law") {
    const f = S.forces[sel.index];
    return f ? { name: f.name, shown: viewer.forceVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "stop") {
    const st = S.stops[sel.index];
    return st ? { name: st.name, shown: viewer.stopVisible[sel.index] !== false, opacity: 1 } : null;
  }
  if (sel.kind === "load") {
    const l = S.loads[sel.index];
    return l ? { name: l.name, shown: viewer.loadVisible[sel.index] !== false, opacity: 1 } : null;
  }
  const sp = S.springs[sel.index];
  return sp ? { name: sp.name, shown: viewer.springVisible[sel.index] !== false, opacity: 1 } : null;
}

/** The popup opened, moved to another element or closed (popup.ts). */
function setPopup(next: PopupState | null): void {
  const el = $("popup");
  const was = popup;
  popup = next;
  if (!next) {
    popupTabPending = false;
    if (el.hidden) return;
    const focusIn = el.contains(document.activeElement);
    el.hidden = true;
    if (focusIn) {
      const back = popupOpener;
      if (back && back.isConnected && !back.hidden) back.focus();
      else (document.activeElement as HTMLElement | null)?.blur();
    }
    popupOpener = null;
    return;
  }
  if (next !== was) {
    // a new popup has no anchor placed yet (rung L.4: a hidden cord keeps
    // the one last placed, never another element's)
    popupAt = null;
    if (!el.contains(document.activeElement)) popupOpener = document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : null;
    popupTabPending = true;
  }
  el.hidden = false;
  renderPopup();
  placePopupNow();
}

/** The popup's content as the state says (popup.ts, popupContent). */
function renderPopup(): void {
  const sel = popup?.sel;
  const subject = sel ? subjectOf(sel) : null;
  if (!sel || !subject) return;
  // a cable or a spring (rung L.4): its row's controls, no slider
  const c = popupContent({ kind: sel.kind, ...subject });
  const title = $("popupTitle");
  if (title.textContent !== c.title) title.textContent = c.title;
  const row = $("popupOpacityRow");
  row.hidden = c.opacity === null;
  if (c.opacity) {
    const op = $<HTMLInputElement>("popupOpacity");
    if (Number(op.value) !== c.opacity.value) op.value = String(c.opacity.value);
    op.setAttribute("aria-label", c.opacity.label);
    op.title = c.opacity.label;
    $("popupOpacityValue").textContent = c.opacity.text;
  }
  const box = $<HTMLInputElement>("popupShown");
  box.checked = c.shown.checked;
  box.setAttribute("aria-label", c.shown.label);
  box.title = c.shown.label;
  const hide = $("popupHide");
  hide.setAttribute("aria-label", c.hide.label);
  hide.title = `${c.hide.label} and let the selection go; its box in the list shows it again`;
  popupDirty = true;
}

/** Where the popup's anchor is on screen now (popup.ts, PopupAnchor): the
 *  point on the part, or its box's top-right corner; for a cable or a
 *  spring (rung L.4) the point the click met, as far along it, or the
 *  point of its sleeve nearest its box's corner.  Null while it is not on
 *  the view (behind the camera).  A cord or spring hidden by the popup's
 *  box has no points drawn: the anchor last placed is kept, so the popup
 *  stays where it was and its box can be ticked again (a hidden body's
 *  anchor is still its own, from its box). */
function popupAnchorAt(p: PopupState, view: Box): { x: number; y: number } | null {
  const sel = p.sel;
  if (sel.kind !== "body") {
    const line = lineAnchor(sel.kind, sel.index);
    if (!line.length) return subjectOf(sel)?.shown === false ? popupAt : null;
    // the box of the part of it in sight (popup.ts lineCorner)
    const at = p.anchor.kind === "along" ? alongLine(line, p.anchor.f) : lineCorner(line, view);
    return at ? { x: at.x, y: at.y } : null;
  }
  const pts = viewer.anchorPoints(sel.index, p.anchor.kind === "point" ? p.anchor.local : null);
  return p.anchor.kind === "point" ? (pts[0] ?? null) : boxCorner(pts);
}

/** The popup placed beside its anchor (popup.ts, placePopup), in the
 *  view's free box, clear of the info card; hidden (not closed) while the
 *  anchor is off the view.  Each drawn frame (ruling 6 (a): it follows its
 *  part), and when a panel's size changed. */
function placePopupNow(): void {
  popupDirty = false;
  const p = popup;
  const el = $("popup");
  if (!p || el.hidden) return;
  const v = canvas.getBoundingClientRect();
  const f = freeRect();
  // the view as seen (less the open column: a part under it is not seen),
  // and the part of that no panel covers
  const col = $("column");
  const view = seenBox({ x: v.left, y: v.top, w: v.width, h: v.height }, col.hidden ? null : boxOf(col));
  const free = within({ x: v.left + f.x, y: v.top + f.y, w: f.w, h: f.h }, view);
  const at = popupAnchorAt(p, view);
  const pos = at ? placePopup(at, el.offsetWidth, el.offsetHeight, view, free, boxOf($("info")), p.pointer) : null;
  popupAt = at;
  const vis = pos ? "" : "hidden";
  if (el.style.visibility !== vis) el.style.visibility = vis;
  if (!pos) return;
  const left = `${Math.round(pos.left)}px`;
  const top = `${Math.round(pos.top)}px`;
  if (el.style.left !== left) el.style.left = left;
  if (el.style.top !== top) el.style.top = top;
}
/** The anchor the popup was last placed beside (the test hook's). */
let popupAt: { x: number; y: number } | null = null;

function setupPopup(): void {
  const op = $<HTMLInputElement>("popupOpacity");
  op.min = "0";
  op.max = "1";
  op.step = String(OPACITY_STEP);
  op.addEventListener("input", () => {
    if (popup?.sel.kind === "body") setOpacity(popup.sel.index, Number(op.value));
  });
  // the box: the row's own state, for each kind (setShown; a cable and a
  // spring at rung L.4)
  $<HTMLInputElement>("popupShown").addEventListener("change", (ev) => {
    if (popup) setShown(popup.sel, (ev.target as HTMLInputElement).checked);
  });
  // Hide: the part hidden and the selection let go (a hidden part is not
  // seen, so not chosen; its row's box brings it back)
  $("popupHide").addEventListener("click", () => {
    const sel = popup?.sel;
    if (!sel) return;
    setShown(sel, false);
    choose(null);
  });
  // Escape in the popup lets the selection go (and the popup with it),
  // before the page's own Escape (which might close the column first)
  $("popup").addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape" || ev.ctrlKey || ev.metaKey || ev.altKey) return;
    ev.preventDefault();
    ev.stopPropagation();
    choose(null);
  });
  // the first Tab after it opens moves into it (popup.ts, tabIntoPopup); in
  // the capture phase, before any control's own handling of Tab
  window.addEventListener(
    "keydown",
    (ev) => {
      if (ev.key !== "Tab") return;
      const el = $("popup");
      const go = tabIntoPopup(popupTabPending, ev.key, { shift: ev.shiftKey, other: ev.ctrlKey || ev.metaKey || ev.altKey }, el.contains(document.activeElement));
      popupTabPending = false;
      if (!go || el.hidden || el.style.visibility === "hidden") return;
      const first = [...el.querySelectorAll<HTMLElement>("input, button")].find((c) => !c.closest("[hidden]"));
      if (!first) return;
      ev.preventDefault();
      first.focus();
    },
    true,
  );
  $("popup").addEventListener("focusin", () => (popupTabPending = false));
}

/** The plot's quantity after the selection (selection.ts, plotAfterSelect):
 *  the selected cord's tension or spring's force while the plot shows
 *  nothing or the last selection's default; the user's choice kept. */
function applyPlotDefault(): void {
  const run = S.run;
  const opts = run && run.kind === "trajectory" ? quantityOptions(jointBodies(), run.cables, S.store?.jointsMeta ?? null, S.store?.springsMeta ?? null, plotTwists(), plotRunners(), plotCouplings(), plotPins(), plotScrewParts(), plotContacts(), plotLaws(), plotReactions(), S.store?.coordsBodies ?? null, plotForces(), S.loads) : [];
  const keys = new Set(opts.map((o) => o.key));
  const next = plotAfterSelect(S.selection, S.plot, S.plotAuto, (k) => keys.has(k), springPlotIndex, couplingPlotIndex, pinPlotIndex, jointSpringPlotIndex, contactPlotIndex, lawPlotIndex, forcePlotIndex, stopPlotIndex, loadPlot);
  const same = next.plot === null ? S.plot === null : S.plot !== null && quantityKey(S.plot) === quantityKey(next.plot);
  S.plotAuto = next.auto;
  if (same) return;
  S.plot = next.plot;
  const sel = $<HTMLSelectElement>("plotQuantity");
  sel.value = S.plot ? quantityKey(S.plot) : "";
  plotPointer = null;
  plotTitle();
  renderPlot();
  fillExport();
}

/** The selected element's row in sight (rung F.8): its section unfolded,
 *  and, while the Components view is shown, the column scrolled the least
 *  distance that shows it (selection.ts, revealScroll) - the column's own
 *  scroll, never the page's, so the view does not move.  The column is not
 *  opened for it; opened later, it reveals the row then. */
function revealSelected(): void {
  const sel = S.selection;
  if (!sel) return;
  const sec = kindSection(sel.kind);
  const head = $(sec.head);
  if (head.getAttribute("aria-expanded") !== "true") {
    head.setAttribute("aria-expanded", "true");
    $(sec.list).hidden = false;
    queueFitEvents();
  }
  if ($("paneBodies").hidden) return;
  const row = document.querySelectorAll<HTMLElement>(kindRows(sel.kind))[sel.index];
  const box = $("components");
  if (!row) return;
  const r = row.getBoundingClientRect();
  const b = box.getBoundingClientRect();
  // the "more below" cue lies over the box's bottom while it scrolls on
  const cue = box.querySelector<HTMLElement>(":scope > .scroll-more");
  const cueHeight = cue ? parseFloat(getComputedStyle(cue).height) || 0 : 0;
  const top = revealScroll({ top: r.top, bottom: r.bottom }, { top: b.top, bottom: b.bottom }, box.scrollTop, { max: box.scrollHeight - box.clientHeight, cue: cueHeight });
  if (top !== box.scrollTop) box.scrollTop = top;
}

/** The marks as the state says: in the view (viewer.ts, setMarks for a
 *  body, setChosenLine for a cable or a spring) and on the rows
 *  (`hovered`: pointed at here or in the view; `selected`). */
function markBodies(): void {
  const hovered = S.rowHover ?? S.viewHover;
  const body = selectedBody();
  viewer.setMarks(hovered, body);
  const line = S.selection && (S.selection.kind === "cable" || S.selection.kind === "spring") ? { kind: S.selection.kind, index: S.selection.index } : null;
  viewer.setChosenLine(line);
  // a coupling's lines marked in the selection's colour (rung U.7)
  viewer.setChosenCoupling(selectedOf(S.selection, "coupling"));
  // a pin marked in the selection's colour (rung W.7)
  viewer.setChosenPin(selectedOf(S.selection, "pin"));
  // a joint spring's coil likewise (rung X.7)
  viewer.setChosenJointSpring(selectedOf(S.selection, "joint_spring"));
  viewer.setChosenContact(selectedOf(S.selection, "contact"));
  viewer.setChosenLaw(selectedOf(S.selection, "law"));
  viewer.setChosenForce(selectedOf(S.selection, "force_law"));
  viewer.setChosenStop(selectedOf(S.selection, "stop"));
  viewer.setChosenLoad(selectedOf(S.selection, "load"));
  document.querySelectorAll<HTMLElement>("#bodyList .component-item").forEach((row, i) => {
    row.classList.toggle("hovered", i === hovered);
  });
  for (const kind of SELECTION_KINDS) {
    const on = selectedOf(S.selection, kind);
    document.querySelectorAll<HTMLElement>(kindRows(kind)).forEach((row, i) => {
      row.classList.toggle("selected", i === on);
      row.querySelector(".component-name")?.setAttribute("aria-pressed", String(i === on));
    });
  }
  const clear = $("readoutClear");
  const words = clearWords(S.selection);
  if (clear.getAttribute("aria-label") !== words) {
    clear.setAttribute("aria-label", words);
    clear.title = words;
  }
}

/** Body `name`'s coordinates at a frame (rung AC.9, coords.ts
 *  coordReadings): q and v from the run's coords series, each drive from
 *  the joints' column naming its coordinate. */
function coordReadingsAt(name: string, joint: JointInfo, frame: number): ReturnType<typeof coordReadings> {
  const f = S.store?.frames[frame];
  return coordReadings(name, joint, S.store?.coordsBodies ?? null, f?.coords, S.store?.jointsMeta ?? null, f?.joints);
}

/** A body as the read-out and the plot take it (the summary's fields). */
function jointBodies(): JointBody[] {
  return (S.run?.bodies ?? []).map((b) => ({ name: b.name, kind: b.kind, axis: b.axis, position: b.position, quaternion: b.quaternion, com: b.com, parent: b.parent ?? null }));
}

/** The read-out of the chosen body at the frame shown (readout.ts). */
function currentReadout(frame = S.frame): Readout | null {
  const run = S.run;
  const i = selectedBody();
  if (!run || i === null) return null;
  const bodies = jointBodies();
  const b = bodies[i];
  if (!b) return null;
  const st = S.store;
  const at = (k: number): number | null => {
    const f = st?.frames[k];
    return f ? bodyCoordinate(bodies, i, f) : null;
  };
  const ax = S.axis;
  const coord = ax ? at(frame) : null;
  // the solver's rate at the run's two ends (readout.ts, speedAt; rung M.6)
  const solver = (k: number): number | null => solverRate(b.name, st?.jointsMeta ?? null, st?.frames[k]?.joints);
  const speed = ax ? speedAt(frame, ax.frames, at, (k) => ax.time(k), solver) : null;
  // the largest magnitude a frame's coordinate is worked from (float32):
  // what the speed can be told from rest by (readout.ts, rateFloor)
  const mag = (k: number): number | null => {
    const f = st?.frames[k];
    return f ? coordinateMagnitude(bodies, i, f) : null;
  };
  const speedFloor = ax ? rateFloor(frame, ax.frames, mag, (k) => ax.time(k), axisSum(b)) : 0;
  const meta = st?.jointsMeta ?? null;
  const why = forcesWhy({
    scene: run.kind !== "trajectory",
    tendon: !!st?.turnsFor,
    turnsError: st?.turnsError ?? null,
    jointsError: st?.jointsError ?? null,
  });
  // rung AC.9: a body of several coordinates has a drive a coordinate,
  // read a line each (coords.ts withCoordLines), not bodyForces' first
  const joint = jointOf(run.bodies[i]);
  const all = meta ? bodyForces(b.name, meta, st?.frames[frame]?.joints) : null;
  const forces = all && joint ? { ...all, drive: null } : all;
  // rung Y.8 (ruling 2 (a)): each contact on the body read, and compared,
  // as a stop is (contact.ts bodyContacts, the run's series)
  const contacts = bodyContacts(b.name, S.contacts, (k) => contactPlotIndex(k) ?? -1, st?.frames[frame]?.contacts);
  // rung Z.7: each law on the body, its force read and compared as a
  // stop's (law.ts bodyLaws, the run's series)
  const laws = bodyLaws(b.name, S.laws, (k) => lawPlotIndex(k)?.index ?? -1, (k) => lawKinds(S.laws[k]!), st?.frames[frame]?.laws);
  const r0 = readout(b, coord, speed, forces, why, run.kind !== "trajectory", { ...readoutScales(i, b.name), speedFloor }, contacts, laws);
  const r1 = joint ? withCoordLines(r0, joint, coordReadingsAt(b.name, joint, frame), run.kind !== "trajectory") : r0;
  // rung AH.5: its sheaves' and drums' display fields, where the scene
  // gives them (glyphs.ts glyphWords)
  const gw = glyphWords(S.glyphs, i, run.cables.map((c) => c.name), (m) => fmtLength(m));
  const r = gw.length ? { ...r1, lines: [...r1.lines, ...gw] } : r1;
  // rung X.7: a screw read out as a slide, its turn and friction torque
  // beside (screw.ts screwReadoutLines, the run's series)
  const screw = S.screws.find((sc) => sc.index === i);
  if (!screw) return r;
  const reading = screwReadingAt(screw, st?.frames[frame]);
  return { ...r, lines: [...r.lines, ...screwReadoutLines(screw, { scene: run.kind !== "trajectory", ...reading }, { length: (m) => fmtLength(m), torque: fmtTorque })] };
}

/** The sizes that tell the solver's residue from a value in body `i`'s
 *  read-out (item 1 of the closing walk-through): the run's, not this
 *  body's series, so a read-out costs no pass over the frames. */
function readoutScales(i: number, name: string): ReadoutScales {
  const meta = S.store?.jointsMeta ?? null;
  const sc = runScale();
  const bodies = jointBodies();
  const k = meta ? meta.dofs.findIndex((d) => d.body === name) : -1;
  return {
    coordinate: quantityScale({ kind: "coordinate", body: i }, bodies, sc),
    speed: quantityScale({ kind: "speed", body: i }, bodies, sc),
    drive: quantityScale({ kind: "drive", body: i, dof: Math.max(k, 0) }, bodies, sc),
    force: quantityScale({ kind: "stop", stop: 0 }, bodies, sc),
  };
}

/** The run's sizes (plot.ts, RunScale): the model's largest side, the
 *  run's span and its largest force, the force over the frames loaded
 *  (cached: made again when a chunk comes in or another run opens). */
let forceCache: { key: string; force: number } | null = null;
function runScale(): RunScale {
  const run = S.run;
  const st = S.store;
  const ax = S.axis;
  const box = viewer.framingBox;
  const size = Math.max(box.max[0] - box.min[0], box.max[1] - box.min[1], box.max[2] - box.min[2]);
  const key = `${S.generation}|${st?.loaded ?? 0}`;
  if (forceCache?.key !== key) {
    const kinds = new Map((run?.bodies ?? []).map((b) => [b.name, b.kind]));
    const linear = (st?.jointsMeta?.dofs ?? []).map((d) => kinds.get(d.body) === "slide");
    forceCache = { key, force: runForceScale(run?.tension.max ?? 0, st?.frames ?? [], linear) };
  }
  return { size, duration: ax ? ax.t1 - ax.t0 : 0, force: forceCache.force };
}

/** The read-out of the cable or spring selected at a frame (rung F.8,
 *  readout.ts): a cord's tension (the plot's number) and laid length, a
 *  spring's force and length from the run's series (the length drawn
 *  where the series is not read, at the frame shown). */
function currentElementReadout(frame = S.frame): ElementReadout | null {
  const run = S.run;
  const sel = S.selection;
  if (!run || !sel || sel.kind === "body") return null;
  const scene = run.kind !== "trajectory";
  const st = S.store;
  const shown = frame === S.frame;
  const f = st?.plotFrame(frame);
  if (sel.kind === "cable") {
    const c = run.cables[sel.index];
    if (!c) return null;
    const T = scene || !f ? null : valueAt({ kind: "tension", cable: sel.index }, frame, S.axis?.frames ?? 1, (k) => st?.plotFrame(k), (k) => S.axis?.time(k) ?? 0, jointBodies());
    const raw = shown ? null : (st?.frames[frame] ?? null);
    let length = shown ? viewer.cordLength(sel.index) : raw ? viewer.cordLength(sel.index, raw) : null;
    // rung J.7: its twisted segments read out with it, from the run's
    // series; a cord of two ends that is all one twisted segment (the
    // first release's only kind, PROTOCOL.md) is as long as its helix, the
    // series' exact length, not its drawn chords' (J.6's record: 279.8 mm
    // on the card against the tube's 279.9 mm)
    const names = st?.twistNames ?? [];
    const twists = twistsOf(S.twists, sel.index).map((k) => {
      const t = S.twists[k]!;
      const i = names.indexOf(t.name);
      const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
      return { segment: t.segment, angle: i >= 0 ? num(f?.twists?.angle[i]) : null, length: i >= 0 ? num(f?.twists?.length[i]) : null, rest: t.rest_length };
    });
    const whole = twists.length === 1 && S.markNames?.nodes[sel.index]?.length === 2 ? twists[0]!.length : null;
    if (whole !== null) length = { total: whole, stored: 0 };
    // rung K.8: and its runners, from the run's runners' series
    const rnames = st?.runnerNames ?? [];
    const runners = cordRunners(S.runners, sel.index).map((k) => {
      const r = S.runners[k]!;
      const at = readingAt(f ?? undefined, rnames.indexOf(r.name));
      const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
      return { node: r.node, z: num(at?.z), normal: num(at?.normal), friction: num(at?.friction) };
    });
    const ro = cableReadout({ name: c.name, scene, tension: T, slack: T !== null && viewer.tensionScale.isSlack(T), length, limit: overloadLimit(c), twists: scene ? [] : twists, runners: scene ? [] : runners });
    // rung AH.6: and the band its width draws it as, nothing without one
    const band = bandWords(decodeDisplay("cable", c).width, (m) => fmtLength(m));
    return band ? { ...ro, lines: [...ro.lines, band] } : ro;
  }
  if (sel.kind === "coupling") {
    // rung U.7: what it carries, its d and band state, its loss, from the
    // run's coupling series (coupling.ts couplingReadout)
    const c = S.couplings[sel.index];
    if (!c) return null;
    const pi = couplingPlotIndex(sel.index);
    const fc = pi !== null ? f?.couplings : undefined;
    const at = (v: ArrayLike<number> | undefined): number | null => (v && pi !== null ? (v[pi.index] ?? null) : null);
    // rung AH.5: with the radii drawn and its display fields named
    return couplingReadout(c, { scene, force: at(fc?.force), d: at(fc?.d), loss: at(fc?.loss) }, { length: (m) => fmtLength(m), force: fmtForce, torque: fmtTorque, d: fmtCouplingD(c, (m) => fmtLength(m)) }, viewer.couplingRadiiOf(sel.index), viewer.couplingCrossedOf(sel.index), sizesLine("coupling", sel.index));
  }
  if (sel.kind === "pin") {
    // rung W.7: its reaction's size and components, from the run's pin
    // series (pin.ts pinReadout)
    const p = S.pins[sel.index];
    if (!p) return null;
    const r = pinReadingAt(sel.index, f);
    return pinReadout(p, { scene, components: r.components, normals: r.normals }, fmtForce, (m) => fmtLength(m), sizesLine("pin", sel.index));
  }
  if (sel.kind === "joint_spring") {
    // rung X.7: its moment and its joint's coordinate, from the run's
    // joint spring series (jointspring.ts jointSpringReadout)
    const js = S.jointSprings[sel.index];
    if (!js) return null;
    return jointSpringReadout(js, { scene, ...jointSpringReadingAt(sel.index, f) }, { force: fmtForce, torque: fmtTorque });
  }
  if (sel.kind === "contact") {
    // rung Y.8: its normal force, friction and gap, from the run's contact
    // series (contact.ts contactReadout); compared as an element
    const c = S.contacts[sel.index];
    if (!c) return null;
    return contactReadout(c, { scene, ...contactReadingAt(sel.index, f) }, { force: fmtForce, length: (m) => fmtLength(m) }, sizesLine("contact", sel.index));
  }
  if (sel.kind === "law") {
    // rung Z.7: its force, gap and friction, from the run's law series
    // (law.ts lawReadout); compared as an element
    const l = S.laws[sel.index];
    if (!l) return null;
    return lawReadout(l, { scene, ...lawReadingAt(sel.index, f) }, lawKinds(l), { force: fmtForce, torque: fmtTorque }, sizesLine("law", sel.index));
  }
  if (sel.kind === "force_law") {
    // rung AD.7: its force and length, from the run's force law series
    // (forcelaw.ts forceReadout); compared as an element
    const fl = S.forces[sel.index];
    if (!fl) return null;
    return forceReadout(fl, { scene, ...forceReadingAt(sel.index, f) }, forceFmt, sizesLine("force_law", sel.index));
  }
  if (sel.kind === "stop") {
    // rung AH.1: its force, from the run's joints series (stop.ts
    // stopReadout); compared as an element
    const st = S.stops[sel.index];
    if (!st) return null;
    return stopReadout(st, { scene, force: stopForceAt(sel.index, f) }, stopFmt);
  }
  if (sel.kind === "load") {
    // rung AN.11 (attempt 4): its force at the frame's time from the
    // scene's table (loads.ts loadReadout), in a run and a scene alone
    // alike; compared as an element
    const l = S.loads[sel.index];
    if (!l) return null;
    return loadReadout(l, scene ? 0 : (S.axis?.time(frame) ?? 0), S.loadPeak, S.loadSpan, loadFmt);
  }
  const s = S.springs[sel.index];
  if (!s) return null;
  const k = springPlotIndex(sel.index);
  const fs = k !== null ? f?.springs : undefined;
  const num = (v: number | undefined): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);
  const force = fs && k !== null ? num(fs.force[k]) : null;
  const length = (fs && k !== null ? num(fs.length[k]) : null) ?? (shown ? viewer.springLength(sel.index) : null);
  return springReadout({ name: s.name, scene, stiffness: s.stiffness, rest_length: s.rest_length, force, length });
}

function renderReadout(): void {
  const el = currentElementReadout();
  if (el) {
    $("readout").hidden = false;
    $("info").classList.add("reading");
    $("readoutHint").hidden = true;
    $("readoutTitle").textContent = el.title;
    const cmp = pinnedLines();
    $("readoutLines").innerHTML = el.lines.map((l) => `<div>${esc(l)}</div>`).join("") + cmp.map((l, k) => `<div class="compare${k === 0 ? " compare-head" : ""}">${esc(l)}</div>`).join("");
    return;
  }
  const r = currentReadout();
  $("readout").hidden = r === null;
  $("info").classList.toggle("reading", r !== null);
  $("readoutHint").hidden = r !== null || !S.run;
  if (!r) return;
  $("readoutTitle").textContent = r.title;
  // a frame pinned (rung M.3): its values beside the frame shown's, and
  // the difference, under the read-out's own lines
  const cmp = pinnedLines();
  $("readoutLines").innerHTML = r.lines.map((l) => `<div>${esc(l)}</div>`).join("") + cmp.map((l, k) => `<div class="compare${k === 0 ? " compare-head" : ""}">${esc(l)}</div>`).join("");
}

/** The read-out's lines for the pinned frame (compare.ts), or none: no
 *  frame pinned, no body chosen, the pin on the frame shown, or the
 *  pinned frame not loaded yet. */
function pinnedLines(): string[] {
  const ax = S.axis;
  if (S.pin === null || !ax || S.pin === S.frame || !S.store?.has(S.pin) || S.selection === null) return [];
  const at = `frame ${S.pin}, t = ${fmtTime(ax.time(S.pin))}`;
  if (S.selection.kind !== "body") {
    // a cable or a spring (rung F.8): each of its values both ways
    const now = currentElementReadout();
    const then = currentElementReadout(S.pin);
    return now && then ? elementCompareLines(now, then, at) : [];
  }
  const i = S.selection.index;
  const b = jointBodies()[i];
  const now = currentReadout();
  const then = currentReadout(S.pin);
  if (!b || !now || !then) return [];
  return compareLines(b, now, then, at, readoutScales(i, b.name));
}

/** The panels that describe a run emptied: under an error page they
 *  would describe the run open before it (seen in N.2's screenshots: the
 *  last run's bodies and legend beside "This run cannot be shown"). */
function clearPanels(): void {
  $("bodyList").textContent = "";
  $("cableList").textContent = "";
  $("bodyCount").textContent = "";
  $("cableCount").textContent = "";
  $("springList").textContent = "";
  $("springCount").textContent = "";
  $("couplingList").textContent = "";
  $("couplingCount").textContent = "";
  $("pinList").textContent = "";
  $("pinCount").textContent = "";
  $("contactList").textContent = "";
  $("contactCount").textContent = "";
  $("lawList").textContent = "";
  $("lawCount").textContent = "";
  $("forceList").textContent = "";
  $("forceCount").textContent = "";
  $("stopList").textContent = "";
  $("stopCount").textContent = "";
  $("loadList").textContent = "";
  $("loadCount").textContent = "";
  $("eventBadge").hidden = true;
  $("legend").textContent = "";
  $("eventList").textContent = "";
  $("eventMarks").textContent = "";
  $("eventNote").hidden = true;
  $("eventLine").hidden = true;
  $("eventsBox").hidden = true;
  $("readout").hidden = true;
  $("readoutHint").hidden = true;
  $("plot").hidden = true;
  // the menus say there is nothing to choose, rather than keeping the run
  // before's levels or shrinking to an empty box (the closing
  // walk-through, round 3, a may-stand item)
  const plotMenu = $<HTMLSelectElement>("plotQuantity");
  plotMenu.innerHTML = '<option value="">plot: nothing</option>';
  plotMenu.dataset.key = "";
  plotMenu.disabled = true;
  const detail = $<HTMLSelectElement>("detail");
  detail.innerHTML = `<option value="${S.detail}">-</option>`;
  detail.disabled = true;
  $("gridNote").textContent = "";
}

function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

/** The legend: the tension scale (or why there is none), slack, and
 *  the cord stored on a drum where a cord has one (rung N.3). */
function fillLegend(run: RunSummary, drums: boolean): void {
  const el = $("legend");
  legendArgs = { run, drums };
  // the theme's colours (theme.ts): the legend shows what the view draws
  const pal = PALETTES[theme];
  const stored = drums ? `<div class="stored"><i style="background:${pal.stored}"></i>${esc(STORED_TEXT)}</div>` : "";
  // which legend (tension.ts legendMode; rung AN.4: a run or a scene with no cord, none)
  const mode = legendMode(run.kind, run.cables.length, cableColouring(), run.tension.max);
  if (mode === "none" || mode === "routes") {
    // a scene alone draws its cables in the scene's colours (rung F.9)
    el.innerHTML = mode === "routes" ? `<div class="title">Cables: routes as laid (no frames)</div><div class="means">${esc(SCENE_COLOURS_TEXT)}</div>${stored}` : "";
    return;
  }
  if (mode === "scene") {
    // the View's "colour cables by: scene" (rung F.9): no scale to show
    el.innerHTML = `<div class="title">Cable colours: the scene's</div><div class="means" title="${esc(CABLE_COLOURING_HELP)}">${esc(SCENE_COLOURS_TEXT)}</div>`;
    return;
  }
  if (mode === "noload") {
    // no cord carries load: words, no scale (its floor is not a measurement)
    el.innerHTML = `
    <div class="title">Cable tension</div>
    <div class="slack"><i style="background:${pal.slack}"></i>${esc(NO_LOAD_TEXT)}</div>${stored}`;
    return;
  }
  const sc = viewer.tensionScale;
  const ticks = sc.ticks(3);
  // rung J.7: a run with a twisted segment draws it by its stretch, on a
  // scale of its own (twist.ts stretchLegend), said after the tension's
  const sl = stretchLegend(S.twists, pal);
  const stretch = sl
    ? `<div class="title stretch-title" title="${esc(sl.means)}">${esc(sl.title)}</div>
    <div class="bar stretch-bar" style="background:${sl.gradient}"></div>
    <div class="ticks">${sl.ticks.map((t) => `<span>${esc(t)}</span>`).join("")}</div>
    <div class="means">${esc(sl.means)}</div>
    <div class="slack"><i style="background:${sl.slackColour}"></i>${esc(sl.slack)}</div>`
    : "";
  el.innerHTML = `
    <div class="title" title="the colour scale runs from 0 to this run's peak tension">Cable tension</div>
    <div class="bar" style="background:${sc.cssGradient()}"></div>
    <div class="ticks">${ticks.map((t, k) => `<span>${k === ticks.length - 1 ? `peak ${t.label}` : t.label}</span>`).join("")}</div>
    <div class="means" title="${esc(CABLE_COLOUR_HINT)}">${esc(CABLE_COLOUR_TEXT)}</div>
    <div class="slack"><i style="background:${pal.slack}"></i>slack: every part at most ${formatNewtons(sc.slack)} (${SLACK_FRACTION * 100}% of the peak)</div>${stored}${stretch}`;
}
/** What the legend was last filled for (a theme or a unit changed: filled again). */
let legendArgs: { run: RunSummary; drums: boolean } | null = null;

/** The events list's height cap from the View panel as laid out now
 *  (layout.ts, eventListCap).  Measured in the next frame, not in the
 *  ResizeObserver's own callback: a size set there is a loop the browser
 *  reports as an error. */
let fitQueued = false;
function queueFitEvents(): void {
  if (fitQueued) return;
  fitQueued = true;
  requestAnimationFrame(() => {
    fitQueued = false;
    fitEvents();
  });
}
function fitEvents(): void {
  const panel = $("controls");
  const box = $("eventsBox");
  const list = $("eventList");
  // measured while the View is shown and its events section open
  if (!panels.controls || box.hidden || list.hidden) return;
  const cs = getComputedStyle(panel);
  const pr = panel.getBoundingClientRect();
  // the panel's border box at most: its max-height (border-box, wide), or
  // its height where its top and bottom are fixed (narrow: max-height none)
  const max = parseFloat(cs.maxHeight);
  const limit = Number.isFinite(max) ? max : pr.height;
  // what its content needs: down to the events box's margin, unscrolled,
  // and the panel's own padding and border below it
  const need =
    box.getBoundingClientRect().bottom + parseFloat(getComputedStyle(box).marginBottom) + panel.scrollTop - pr.top + parseFloat(cs.paddingBottom) + parseFloat(cs.borderBottomWidth);
  list.style.maxHeight = `${eventListCap(list.clientHeight, limit, need)}px`;
}

function fillEvents(): void {
  const list = $("eventList");
  const marks = $("eventMarks");
  list.innerHTML = "";
  marks.innerHTML = "";
  $("eventCount").textContent = S.run?.kind === "trajectory" ? String(S.events.length) : "";
  $("eventsBox").hidden = !S.run || S.run.kind !== "trajectory";
  // the View's icon badged with the run's events (1a: a badge where a
  // count matters), as VS Code's badges its views
  const badge = $("eventBadge");
  badge.textContent = String(S.events.length);
  badge.hidden = S.events.length === 0;
  const viewIcon = $("controlsToggle");
  viewIcon.setAttribute("aria-label", S.events.length ? `View (${S.events.length} ${S.events.length === 1 ? "event" : "events"})` : "View");
  const ax = S.axis;
  if (!ax) return;
  const span = ax.t1 - ax.t0 || 1;
  // a choice (a click, a tap, Enter) goes to its frame and writes the
  // event under the track, where it reads at any width (at 360 px the
  // list is in the folded View panel); a hover gives the same in the
  // title
  const jump = (k: number): void => {
    const e = S.events[k];
    if (!e) return;
    S.eventShown = k;
    seek(ax.frameAtOrAfter(e.t, eventTolerance(e.t)));
    renderEventNote();
  };
  const lines = S.events.map((e) => eventLine(fmtTime(e.t), eventPlace(e)));
  S.events.forEach((ev, k) => {
    // a law's event with its bodies' kinds (events.ts LAW_COORDS: its
    // q_a and gap in their bodies' units)
    const e = eventPlace(ev);
    // its values named and in the viewer's units (events.ts; the closing
    // walk-through, item 3: they were "tension=13.2092 limit=11.1333" in
    // the browser's tooltip alone)
    const vals = eventValues(e.values, e);
    // a button, so the keyboard reaches it (U-4: they were divs)
    const item = document.createElement("button");
    item.type = "button";
    item.className = "event-item";
    // each value kept whole on its line, the row wrapping between them
    // (the closing walk-through, round 2: "clearance 0.500" and its "mm"
    // fell on two lines); the short values first and the long after them
    // (events.ts rowValues, rung M.3: "segment 0," was stranded on a line
    // of its own); the title and the line under the track keep the file's
    // order; a kind's sentence wraps between its words (events.ts
    // rowParts, rung W.7: loop_singular's was cut at 1400 px)
    const parts = rowParts(e.values, e)
      .map((v) => `<span class="event-value${v.wraps ? " event-sentence" : ""}">${esc(v.words)}</span>`)
      .join(", ");
    item.innerHTML = `<b>${esc(fmtTime(e.t))}</b> ${esc(e.kind)} <span class="component-kind">${esc(e.where)}</span>${vals ? `<span class="event-values">${parts}</span>` : ""}`;
    item.title = lines[k] ?? "";
    item.dataset.event = String(k); // its event, by index (syncCurrentRow, the e2e suite)
    item.addEventListener("click", () => jump(k));
    list.appendChild(item);
  });
  // one mark for the events at one time, its title naming each, a click
  // choosing the next of them in turn (events.ts, markGroups; rung M.6,
  // the stranger's walk 3: two at one time drew two marks in one place)
  for (const group of markGroups(S.events.map((e) => e.t))) {
    const t = S.events[group[0] ?? 0]?.t ?? ax.t0;
    const m = document.createElement("button");
    m.style.left = `${((t - ax.t0) / span) * 100}%`;
    const title = markTitle(group.map((k) => lines[k] ?? ""));
    m.title = title;
    m.setAttribute("aria-label", title.replace(/\n/g, "; "));
    m.dataset.events = group.join(" "); // the events it holds, by index (the e2e suite finds a mark by its event)
    if (group.length > 1) m.classList.add("shared");
    m.addEventListener("pointerdown", (ev) => ev.stopPropagation()); // not a scrub
    m.addEventListener("click", () => jump(nextOfMark(group, S.eventShown)));
    marks.appendChild(m);
  }
  if (!S.events.length) list.innerHTML = '<div class="list-note">none recorded</div>';
  renderEventNote();
}

/** The chosen event under the track (`S.eventShown`), while the frame
 *  asked for is the one it went to (shown, or on its way): a step or a
 *  play away clears it, as it no longer says what is shown. */
function renderEventNote(): void {
  const el = $("eventNote");
  const ax = S.axis;
  const e = S.eventShown !== null ? S.events[S.eventShown] : undefined;
  const at = e && ax ? ax.frameAtOrAfter(e.t, eventTolerance(e.t)) : -1;
  // kept while its frame is asked for, marked once that frame is shown
  // (eventframe.ts, eventState; the audit's A-1)
  const st = eventState(S.want, S.frame, e && ax ? at : -1);
  if (!st.kept) S.eventShown = null;
  const show = !!e && st.marked;
  // its row in the list marked while it is chosen (events.ts, currentRow;
  // rung M.6, walk 4's finding 3)
  syncCurrentRow(currentRow(S.events.length, S.eventShown, show));
  // its place marked in the 3-D view while it is chosen (rung M.2)
  const mark = show && S.markNames ? eventMark(e, S.markNames) : null;
  syncEventMark(mark);
  // Frame offered only when the mark has something drawn to frame: with
  // the event's cord hidden the mark draws nothing and the button did
  // nothing (M.5's verifier, L-2)
  const canFrame = show && eventFrame(eventFramePoints(viewer.eventParts()), viewer.modelSize) !== null;
  const text = show ? `event: ${eventLine(fmtTime(e.t), eventPlace(e))}` : "";
  // the line held while the run has events, its hint until one is chosen
  // (events.ts, eventHint; round 5)
  const hint = S.axis ? eventHint(S.events.length) : null;
  const line = $("eventLine");
  const hintEl = $("eventHint");
  const lineShown = show || hint !== null;
  if (el.hidden === !show && el.textContent === text && line.hidden === !lineShown && hintEl.textContent === (hint ?? "") && $("eventFrame").hidden === !canFrame) return;
  el.textContent = text;
  el.title = mark && S.run ? `${text}\n${markWords(mark, S.run.bodies.map((b) => b.name), S.run.cables.map((c) => c.name), S.couplings.map((c) => c.name), S.pins.map((p) => p.name), S.jointSprings.map((js) => js.name), S.contacts.map((c) => c.name), S.laws.map((l) => l.name), S.forces.map((f) => f.name), S.stops.map((st) => st.name))}` : text;
  el.hidden = !show;
  $("eventFrame").hidden = !canFrame;
  hintEl.textContent = hint ?? "";
  hintEl.title = hint ?? "";
  hintEl.hidden = show || hint === null;
  line.hidden = !lineShown;
  queueFree(); // the dock over the view grew or shrank: the next fit avoids it
}

/** The Events list's rows: the one at `cur` marked as the chosen one
 *  (`aria-current`, the class `current`), every other not. */
function syncCurrentRow(cur: number | null): void {
  for (const row of $("eventList").querySelectorAll<HTMLElement>(".event-item")) {
    const on = cur !== null && row.dataset.event === String(cur);
    if (row.classList.contains("current") === on) continue;
    row.classList.toggle("current", on);
    if (on) row.setAttribute("aria-current", "true");
    else row.removeAttribute("aria-current");
  }
}

/** The chosen event framed in the view (rung M.5, eventframe.ts): the
 *  "Frame" control on the events' line, or F.  The user's own view
 *  control, as Reset view is: choosing an event alone moves nothing
 *  (ground rule 6).  False when no event is chosen or its mark has nothing
 *  drawn to frame. */
function frameEvent(): boolean {
  if (S.eventShown === null || !markShown) return false;
  const f = eventFrame(eventFramePoints(viewer.eventParts()), viewer.modelSize);
  if (!f) return false;
  viewer.frameSphere(f.centre, f.radius, true);
  // an event naming a cord or a spring selects it (rung F.8,
  // selection.ts eventSelection); one naming a body alone selects nothing
  const chosen = eventSelection(S.events[S.eventShown], markShown, S.springs.map((s) => s.name), S.couplings.map((c) => c.name), S.pins.map((p) => p.name), S.jointSprings.map((js) => js.name), S.contacts.map((c) => c.name), S.laws.map((l) => l.name), S.forces.map((f) => f.name), S.stops.map((st) => st.name));
  if (chosen) choose(chosen);
  return true;
}

/** The event's mark as drawn: set in the view only when it changes. */
let markShown: EventMark | null = null;
function syncEventMark(m: EventMark | null): void {
  const same = m === null ? markShown === null : markShown !== null && (Object.keys(m) as (keyof EventMark)[]).every((k) => m[k] === markShown![k]);
  if (same) return;
  markShown = m;
  viewer.setEventMark(m);
}

// ---- time formatting ---------------------------------------------------

/** Seconds, or milliseconds for a run shorter than a second (most are);
 *  the settings' time unit and digits (units.ts).  Written as the clock
 *  writes it, unpadded (units.ts, playheadTime): the
 *  events' list and line, the pinned frame's heading and the track's aria
 *  value (rung M.6, the stranger's walk 3, finding 5: they read "70.0 ms"
 *  and "t = 0.000 s" beside the clock's "70 ms" and "t = 0 s"). */
function fmtTime(t: number): string {
  const ax = S.axis;
  return playheadTime(t, ax ? ax.t1 - ax.t0 : 0, units(), S.timeStep);
}

// ---- loading a run -------------------------------------------------------

/** The address written for the run and frame shown: a new history entry
 *  or the current one replaced (address.ts).  `lastAddress` paces the
 *  writes while playing (B-11). */
let lastAddress = 0;
function writeAddress(id: string, frame: number, how: "push" | "replace" | "none" = "replace"): void {
  lastAddress = performance.now();
  if (how === "none") return;
  // the theme the page was opened with, kept (the VS Code pane's)
  const url = runAddress(id, frame, readAddress(location.search).theme);
  if (how === "push") history.pushState(null, "", url);
  else history.replaceState(null, "", url);
}

/** Opens a run at a frame.  `cause` decides the history (address.ts): a
 *  run opened by the user adds an entry, so Back returns to the run
 *  before (U-7, U-19); the page's first run, a retry and a Back or
 *  Forward do not. */
async function openRun(id: string, frame = 0, cause: OpenCause = "start"): Promise<void> {
  const gen = ++S.generation;
  S.asked = { id, frame };
  writeAddress(id, Math.max(0, Math.round(Number.isFinite(frame) ? frame : 0)), historyAction(cause, id === readAddress(location.search).run));
  S.meshNote = null;
  S.ready = false;
  // the new run's framing owed (framing.ts); viewer.load frames it on its
  // bodies, its meshes' framing comes when they are in
  framing("opened");
  S.store?.dispose();
  S.store = null;
  S.axis = null;
  S.timeStep = null;
  S.playing = false;
  S.events = [];
  // a new run: no body chosen, none marked, nothing plotted
  S.selection = null;
  // and no popup (rung L.3: it goes with the selection)
  setPopup(null);
  S.plotAuto = false;
  S.viewHover = S.rowHover = null;
  S.plot = null;
  S.eventShown = null;
  S.markNames = null;
  // a pin is a frame of the last run
  S.pin = null;
  // rung AH.7: the last run's answers and its colours for the session are
  // its own (a reload of this run gets its colours back from the memory)
  rawParts = null;
  partsApplied = null;
  colourChoices = {};
  syncPin();
  // the ruler's points were on the last run's parts; its mode stays
  setRuler({ mode: S.ruler.mode, points: [] });
  updatePlayButton();
  runError(null);
  files.setOpenRun(id);
  progress = "busy";
  status(`Opening ${id} ...`);
  let run: RunSummary;
  try {
    // looks=1 (rung F.4): each body's and cable's scene colour, which the
    // viewer draws since rung F.9; display=1 (rung AH.6): each cable's
    // `width`, a flat belt drawn as a band (rope.ts cordSection)
    run = await getRun(id, true, true);
  } catch (e) {
    if (gen !== S.generation) return;
    S.run = null;
    viewer.clear();
    clearPanels();
    progress = null;
    status(null);
    runError(id, e);
    renderUi();
    return;
  }
  if (gen !== S.generation) return;
  // rung AH.7: the answer as the server gave it, kept for "Parts drawn" to
  // draw from again; the run drawn as that setting says (partchoices.ts
  // asDrawn: as the rule sizes, a belt's width set aside)
  const rawRun = run;
  run = asDrawn(run, settings.partsDrawn);
  S.run = run;
  document.title = `${runLabel(run.name).text} - Involve`;
  S.meshesPending = run.bodies.length; // counted down by loadMeshes
  // the cords' nodes (rung N.4: what a body with no mesh is drawn from;
  // rung N.3: what a cord is laid through, each via's bend radius with
  // them), asked once the summary has come: a run that cannot be read
  // then shows its error page with one refused request in the console,
  // not two.  Before the frames: a tendon run's frames come with their
  // turns (frames.ts), and only the nodes say whether it is one.  The
  // springs with them (rung E.3: a server before it refuses `springs`,
  // and getNodes asks again without), with their sizes (rung F.7: `looks`,
  // the coil drawn at the scene's diameter, wire and turns)
  // (rung J.6: and the twisted segments, `twists`, a server before J.5
  // refusing it and getNodes asking again without)
  // (rung U.7: and the couplings, `couplings`, a server before U.6
  // refusing it and getNodes asking again without)
  // (rung W.7: and the pins and slots, `pins`, a server before W.6
  // refusing it and getNodes asking again without)
  // (rung X.7: and the screws and joint springs, `screws` and
  // `joint_springs`, a server before X.6 refusing them and getNodes asking
  // again without)
  // (rung Y.8: and the contacts, `contacts`, a server before Y.7 refusing
  // it and getNodes asking again without)
  // (rung Z.7: and the laws, `laws`, a server before Z.6 refusing it and
  // getNodes asking again without)
  // (rung AH.5: and each part's display fields, `display`, the sheave's
  // width, the drum's length, the gears', the pins' and the thread's
  // sizes and colours, a server before AH.4 refusing it and getNodes
  // asking again without: each part then drawn by the rule)
  const rawNd = await getNodes(run.id, true, true, true, true, true, true, true, true, true, true).catch((e: unknown): NodesAnswer => {
    console.warn(`nodes: ${errText(e)}`); // drawn without them: markers, cords through their points
    return { cables: [], exact: false };
  });
  if (gen !== S.generation) return;
  // rung AD.7: and the force laws, on a request of their own (api.ts
  // getForces: a server before AD.6 refusing it costs them alone)
  const fd = await getForces(run.id).catch((e: unknown): null => {
    console.warn(`forces: ${errText(e)}`);
    return null;
  });
  if (gen !== S.generation) return;
  // rung AH.1: and the stops, on a request of their own (api.ts getStops:
  // a server before AH.1 refusing it costs them alone)
  const sd = await getStops(run.id).catch((e: unknown): null => {
    console.warn(`stops: ${errText(e)}`);
    return null;
  });
  if (gen !== S.generation) return;
  // rung AN.11: and the loads, on a request of their own (api.ts getLoads:
  // a server before AN.11 refusing it costs them alone)
  const ld = await getLoads(run.id).catch((e: unknown): null => {
    console.warn(`loads: ${errText(e)}`);
    return null;
  });
  if (gen !== S.generation) return;
  S.loads = loadsOf(ld);
  S.loadSpan = loadSpan(run);
  S.loadPeak = peakLoad(S.loads, S.loadSpan);
  // rung AH.7: every answer kept as it came, and drawn as "Parts drawn"
  // says (partchoices.ts asDrawn)
  rawParts = { id: run.id, run: rawRun, nd: rawNd, fd, sd };
  partsApplied = settings.partsDrawn;
  const nd = asDrawn(rawNd, settings.partsDrawn);
  deriveParts(nd, asDrawn(fd, settings.partsDrawn), asDrawn(sd, settings.partsDrawn));
  const ropeNodes = ropeNodesOf(run, nd);
  // and an event on a twisted segment names it (rung J.7, eventmark.ts)
  S.markNames = { bodies: run.bodies.map((b) => b.name), cables: run.cables.map((c) => c.name), starts: run.cables.map((c) => c.start), nodes: ropeNodes, twists: S.twists, runners: S.runners, couplings: S.couplings.map((c) => c.name), pins: S.pins.map((p) => p.name), jointSprings: S.jointSprings.map((js) => js.name), contacts: S.contacts.map((c) => c.name), laws: S.laws.map((l) => l.name), forces: S.forces.map((f) => f.name), stops: S.stops.map((st) => st.name), closed: run.cables.map((c) => c.closed === true) };
  // a cord's row names the twist it carries (rung J.7) and a belt's its
  // pulleys (rung AB.7: its route, the marks' nodes)
  refreshCableWords();
  const n = run.kind === "trajectory" ? run.time.frames : 0;
  S.axis = n ? new TimeAxis(n, run.time.t, run.time.t0, run.time.t1) : null;
  // the frames' step, which says how many decimals a time needs (units.ts)
  S.timeStep = n ? frameStep(n, run.time.t, run.time.t0, run.time.t1) : null;
  // a whole frame of the run: not NaN, not a fraction (B-1)
  S.frame = S.want = clampFrame(frame, n);
  // the speed the settings open a run with (rung N.7): fitted to the run,
  // or the one chosen
  S.speed = settings.speed === "fit" ? defaultSpeed(run.time.t1 - run.time.t0) : Number(settings.speed);
  $<HTMLSelectElement>("speed").value = String(S.speed);

  let first = null;
  if (n) {
    const tendon = ropeNodes.some((x) => x !== null);
    // the springs' series asked beside the joints when the scene has
    // springs (rung F.6: a spring's force and length, plotted and exported)
    const springs = S.springs.length > 0;
    // and the twisted segments' twist and length (rung J.6: the tube's)
    // and the runners' places with them (rung K.8: a sleeve's sections)
    // and the couplings' force, d and loss (rung U.7), on their own request
    // a tendon run's other elements, each of which, through 1.27.0, came
    // only in a scene with a cord (`tendon`); since 2.0.0 a run may have
    // none (rung AN.4), and its turns are still asked whenever it has one
    // of them, so its joints' series (each moving body's drive, each
    // stop's force) and its reactions come with it (rung AN.6: the
    // migration made magnet_latch and gimbal cordless). A run with a cord
    // asks exactly what it asked before; a particle run, which has none of
    // these, asks nothing more (its turns answer 404).
    const multi = run.bodies.some((b) => jointOf(b) !== null);
    const tendonRun = tendon || springs || S.twists.length > 0 || S.couplings.length > 0 || S.pins.length > 0 || S.screws.length > 0 || S.jointSprings.length > 0 || S.contacts.length > 0 || S.laws.length > 0 || S.forces.length > 0 || S.stops.length > 0 || multi;
    // and the coordinates of a body of several (rung AC.9), cords or not
    const store = new FrameStore(run.id, n, run.frames.chunk_frames, S.frame, tendonRun ? run.cables.map((c) => c.name) : null, springs, S.twists.length > 0, S.runners.length > 0, S.couplings.length > 0, S.pins.length > 0, S.screws.length > 0 || S.jointSprings.length > 0, S.contacts.length > 0, S.laws.length > 0, reactionsAsked(tendonRun, run.bodies), multi, S.forces.length > 0);
    S.store = store;
    let shownError: string | null = null;
    // the stroke's debt made once, at its last chunk (onChange runs on
    // every chunk and every error after)
    let strokeSeen = false;
    store.onChange = () => {
      if (gen !== S.generation) return;
      // a chunk failing, or come in after all (B-12: it is asked again)
      if (store.error !== shownError) {
        shownError = store.error;
        status(store.error, !!store.error);
      }
      // the whole run is in: the stroke's framing owed, made now if the
      // meshes are in and the camera is as the app left it (framing.ts)
      if (store.complete && !strokeSeen) {
        strokeSeen = true;
        if (framing("strokeIn")) {
          homeIfUntouched(); // along the view chosen (a standard view, F-4)
          syncSection(); // the range, over the whole stroke now in
        }
      }
      if (S.want !== S.frame && store.has(S.want)) show(S.want);
      renderTimeline();
      // a chunk in: the plot's line grows; the joints' names may have come
      // (the plot's menu, the read-out's forces)
      fillPlotOptions();
      renderPlot();
      renderReadout();
      // the pinned frame come in: its ghost; the export's counts
      syncPin();
      fillExport();
      // the joint springs' series named and their colour's scale grown
      // (rung X.7)
      viewer.setJointSpringSeries(store.jointSpringNames);
      // the contacts' series named and their marks' scale grown (rung Y.8)
      viewer.setContactSeries(store.contactNames);
      // the laws' series named and their colour's scale grown (rung Z.7)
      viewer.setLawSeries(store.lawNames);
      // the force laws' series named (rung AD.7)
      viewer.setForceSeries(store.forceNames);
      // the stops' joints series named and their colour's scale grown
      // (rung AH.1)
      viewer.setStopSeries(stopSeriesNames());
    };
    // wait for the first chunk (the one holding the frame asked for)
    first = await waitFor(store, S.frame, gen);
    if (gen !== S.generation) return;
    if (!first) {
      // the run's frames cannot be read: the error page, not a blank view
      // (and the store stopped: it would ask again for as long as it lived)
      store.dispose();
      progress = null;
      status(null);
      runError(id, new Error(store.error ?? "no frames"));
      viewer.clear();
      clearPanels();
      renderUi();
      return;
    }
  }
  viewer.load(run, first, ropeNodes);
  layPartLines();
  fillSectionRefs();
  layGlyphs(run, nd);
  // rung AN.8: the symbols as the scene, the defaults and the switches say
  viewer.setSymbols(symbolMask());
  fillSymbols();
  syncSection();
  S.simTime = S.axis ? S.axis.time(S.frame) : 0;
  fillBodyList(run);
  // a reload of this run: the bodies and cords hidden, the projection,
  // as they were (rung M.2, viewmemory.ts); the camera once it is framed
  recallView(run);
  markBodies();
  renderReadout();
  fillPlotOptions();
  renderPlot();
  fillLegend(run, ropeNodes.some((x) => x?.some((k) => k.type === "drum") ?? false));
  fillDetail();
  fillExport();
  renderUi();
  progress = null;
  status(store_error(), !!store_error());
  writeAddress(run.id, S.frame);
  renderUpWarning();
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

/** Each kind's parts from the answers (rung AH.7: one place, for a run
 *  opened and for "Parts drawn" switched; the answers as that setting
 *  says, partchoices.ts asDrawn). */
function deriveParts(nd: NodesAnswer, fd: unknown, sd: unknown): void {
  S.forces = forcesOf(fd);
  S.stops = stopsOf(sd);
  S.springs = nd.springs ?? [];
  S.twists = nd.twists ?? [];
  S.couplings = couplingsOf(nd);
  S.pins = pinsOf(nd);
  S.screws = screwsOf(nd);
  S.jointSprings = jointSpringsOf(nd);
  S.contacts = contactsOf(nd);
  S.laws = lawsOf(nd);
  // and its runners, nodes of its cords (rung K.8)
  S.runners = runnersOf(nd.cables);
}

/** Every part but the bodies and cords laid in the view (rung AH.7: one
 *  place, for a run opened and for "Parts drawn" switched; each setter
 *  shows its parts and chooses none, the caller putting back what was). */
function layPartLines(): void {
  // the springs drawn from the first picture: the view framed above does
  // not move for them (they are not in its bounds)
  viewer.setSprings(S.springs);
  // the twisted tubes likewise (rung J.6)
  viewer.setTwists(S.twists, S.runners);
  // and the couplings' pitch circles (rung U.7)
  viewer.setCouplings(S.couplings);
  // and the pins and slots (rung W.7)
  viewer.setPins(S.pins);
  // and the screws' pitch lines and the joint springs' coils (rung X.7)
  viewer.setScrews(S.screws);
  const jsStore = S.store;
  viewer.setJointSprings(S.jointSprings, jsStore ? () => jsStore.jointSpringPeaks : null);
  viewer.setJointSpringSeries(jsStore?.jointSpringNames ?? null);
  // and the contacts' marks (rung Y.8): drawn from their series alone
  viewer.setContacts(S.contacts, jsStore ? () => jsStore.contactPeaks : null);
  viewer.setContactSeries(jsStore?.contactNames ?? null);
  // and the laws' profiles and points (rung Z.7)
  viewer.setLaws(S.laws, S.laws.map((l) => lawKinds(l).slideA), jsStore ? () => jsStore.lawPeaks : null);
  viewer.setLawSeries(jsStore?.lawNames ?? null);
  // and the force laws' glyphs, each in its kind's colour (rung AD.7)
  viewer.setForces(S.forces, S.forces.map((f) => forceLawColour(f.color, PALETTES[theme], f.display?.color).colour ?? PALETTES[theme].spring));
  viewer.setForceSeries(jsStore?.forceNames ?? null);
  // and the stops' blocks, coloured by their force (rung AH.1)
  viewer.setStops(S.stops, jsStore ? () => jsStore.stopPeaks : null);
  viewer.setStopSeries(stopSeriesNames());
  // and the loads' arrows (rung AN.11)
  viewer.setLoads(S.loads, S.loadPeak);
}

/** The View's symbols switches (rung AN.8, symbols.ts): each kind's, held
 *  for the page's session across the runs opened in it, never written to a
 *  scene; every one "as the scene says" until the user picks another. */
let symbolSettings: Record<SymbolKind, SymbolSetting> = sceneSettings();

/** Whether body `b` is drawn as a part, its mesh or its shape (rung AN.8's
 *  "on a part": the glyph plan's `hasMesh`, rung AH.9). */
function bodyOnPart(b: RunSummary["bodies"][number] | undefined): boolean {
  return !!b && ((!!b.mesh && "url" in b.mesh) || drawnShape(b) !== null);
}

/** Whether body `i` of the run shown is drawn as a part. */
function onPart(i: number): boolean {
  return bodyOnPart(S.run?.bodies[i]);
}

/** Whether cord `ci`'s node `k` (a wrap or a drum) is drawn as its sheave or
 *  barrel (rung AN.8): its `draw` in the nodes' answer kept as it came, the
 *  sheaves' switch, and the default on a body with a mesh or a shape. */
function curvedDrawn(run: RunSummary, ci: number, k: number, part: boolean): boolean {
  const name = run.cables[ci]?.name;
  const node = rawParts?.nd.cables.find((c) => c.name === name)?.nodes[k] as (NodeInfo & { draw?: unknown }) | undefined;
  const row = node?.type === "drum" ? "barrel" : "sheave";
  return symbolDrawn([{ row, body: 0 }], decodeDraw(node?.draw), symbolSettings.sheaves, () => part)[0]!;
}

/** Each kind's elements drawn or not (rung AN.8, symbols.ts), in the
 *  viewer's lists' order, from each one's `draw` in the answers kept as
 *  they came (`rawParts`), the switches and the defaults. */
function symbolMask(): SymbolMask {
  const raw = rawParts;
  const st = symbolSettings;
  const one = (parts: SymbolPart[], draw: boolean | null | undefined, set: SymbolSetting): boolean[] => symbolDrawn(parts, draw ?? null, set, onPart);
  const by = (answer: unknown, key: string, name?: string): Map<string, boolean | null> => drawsByName(answer, key, name);
  const cords = by(raw?.nd, "cables");
  const springs = by(raw?.nd, "springs");
  const jointSprings = by(raw?.nd, "joint_springs");
  const screws = by(raw?.nd, "screws");
  const couplings = by(raw?.nd, "couplings");
  const pins = new Map([...by(raw?.nd, "pins"), ...by(raw?.nd, "slots")]);
  const laws = by(raw?.nd, "laws");
  const contacts = by(raw?.nd, "contacts");
  const forces = by(raw?.fd, "forces");
  const stops = by(raw?.sd, "stops");
  const run = S.run;
  return {
    cords: (run?.cables ?? []).map((c) => one([{ row: "cord", body: null }], cords.get(c.name), st.cords)[0]!),
    nodes: (run?.cables ?? []).map((c, ci) => (rawParts?.nd.cables.find((x) => x.name === c.name)?.nodes ?? []).map((n, k) => (n.type === "wrap" || n.type === "drum") && run ? curvedDrawn(run, ci, k, n.body_index !== null && onPart(n.body_index)) : true)),
    // rung AN.9: each spring by its form's row
    springs: S.springs.map((x) => one([{ row: springRowId(false, drawnForm(formLooks(x), false, x.stiffness)), body: null }], springs.get(x.name), st.springs)[0]!),
    jointSprings: S.jointSprings.map((x) => one([{ row: springRowId(true, drawnForm(x.form, true, x.stiffness)), body: null }], jointSprings.get(x.name), st.springs)[0]!),
    screws: S.screws.map((x) => one([{ row: "screw", body: null }], screws.get(x.name), st.screws)[0]!),
    couplings: S.couplings.map((x) => one([{ row: "coupling", body: x.body_a_index }, { row: "coupling", body: x.body_b_index }], couplings.get(x.name), st.couplings) as [boolean, boolean]),
    pins: S.pins.map((x) => one([{ row: x.kind === "slot" ? "slot" : "pin", body: null }], pins.get(x.name), st.pins)[0]!),
    laws: S.laws.map((x) => one([{ row: "law-profile", body: x.body_a_index }, { row: "law-point", body: null }], laws.get(x.name), st.laws) as [boolean, boolean]),
    forces: S.forces.map((x) => one([{ row: "force", body: null }], forces.get(x.name), st.forces)[0]!),
    stops: S.stops.map((x) => one([{ row: "stop", body: x.body_a_index }, { row: "stop", body: x.body_b_index }], stops.get(x.name), st.stops) as [boolean, boolean]),
    // rung AN.11: each load's arrow, its draw as the answer gave it
    loads: S.loads.map((x) => one([{ row: "load", body: null }], x.draw, st.loads)[0]!),
    contacts: S.contacts.map((x) => one([{ row: "contact", body: null }], contacts.get(x.name), st.contacts)[0]!),
  };
}

/** The View's Symbols section's frame (rung AN.8), put after Display
 *  once at start: its header (folding as every section's does) and an
 *  empty body that `fillSymbols` fills for the run shown; hidden until a
 *  run with a symbol is.  Folded at start (attempt 3): a session's override
 *  is a rare act, and its rows unfolded took the View's free height from
 *  the events list (walk4's item 2, the faults run's six events).  Built here rather than in index.html, whose
 *  sections it matches, so the page's file is not this rung's. */
function buildSymbolsSection(): void {
  const display = document.getElementById("displayBody")?.closest(".section");
  if (!display || document.getElementById("symbolsBox")) return;
  display.insertAdjacentHTML(
    "afterend",
    `<div class="section" id="symbolsBox" hidden>` +
      `<h3 class="section-title"><button id="secSymbols" class="section-head" aria-expanded="false" aria-controls="symbolsBody" title="what the view draws of each kind of symbol: as the scene and the defaults say, all, or none, for this session (the scene is not changed)">` +
      `<svg class="chev" aria-hidden="true"><use href="#i-chev-right"/></svg><span>Symbols</span></button></h3>` +
      `<div id="symbolsBody" class="section-body" hidden></div></div>`,
  );
}

/** The View's Symbols section (rung AN.8): a switch for each kind the run
 *  shown has, in symbols.ts's order, each at the session's setting; the
 *  section hidden for a run with none. */
function fillSymbols(): void {
  const box = document.getElementById("symbolsBox");
  const body = document.getElementById("symbolsBody");
  if (!box || !body) return;
  const nodes = (rawParts?.nd.cables ?? []).reduce((n, c) => n + c.nodes.filter((x) => x.type === "wrap" || x.type === "drum").length, 0);
  const present = kindsPresent({
    cords: S.run?.cables.length ?? 0,
    sheaves: nodes,
    springs: S.springs.length + S.jointSprings.length,
    screws: S.screws.length,
    couplings: S.couplings.length,
    pins: S.pins.length,
    laws: S.laws.length,
    forces: S.forces.length,
    stops: S.stops.length,
    contacts: S.contacts.length,
    loads: S.loads.length,
  });
  box.hidden = present.length === 0;
  body.replaceChildren(
    ...present.map((kind) => {
      const row = document.createElement("div");
      row.className = "row";
      const id = `symbols-${kind}`;
      const label = document.createElement("label");
      label.htmlFor = id;
      label.textContent = SYMBOL_KINDS.find((x) => x.kind === kind)?.label ?? kind;
      const sel = document.createElement("select");
      sel.id = id;
      sel.dataset.kind = kind;
      sel.title = `what is drawn of the ${label.textContent}: as the scene and the defaults say, all, or none, for this session`;
      for (const o of SYMBOL_SETTINGS) sel.append(new Option(o.label, o.value));
      sel.value = symbolSettings[kind];
      sel.addEventListener("change", () => {
        symbolSettings = { ...symbolSettings, [kind]: decodeSetting(sel.value) };
        applySymbols();
      });
      row.append(label, sel);
      return row;
    }),
  );
}

/** The symbols' mask handed to the viewer, the sheaves and barrels planned
 *  again with it (the glyphs), and the section's switches filled: nothing
 *  framed again, the camera not touched. */
function applySymbols(): void {
  const run = S.run;
  const raw = rawParts;
  if (run && raw && raw.id === run.id) {
    layGlyphs(run, asDrawn(raw.nd, partsApplied ?? settings.partsDrawn));
    // a drum drawn anew widened to the run's take-offs, as relayParts widens it
    viewer.measureLoad(extentFrames(), false);
  }
  viewer.setSymbols(symbolMask());
  fillSymbols();
}

/** The bodies' glyphs laid from the run's nodes (glyphs.ts). */
function layGlyphs(run: RunSummary, nd: NodesAnswer): void {
  const plan = glyphPlan(run, nd);
  // rung AH.5: kept for the words its sheaves and drums are named by
  S.glyphs = plan.glyphs;
  viewer.setGlyphs(plan, run.cables.map((c) => c.diameter ?? 0));
}

/** "Parts drawn" switched (Settings, rung AH.7, ruling Q3 (a)) with a run
 *  open: every part drawn again from the answers kept, as the setting now
 *  says, where it is: the camera is not touched, and what was hidden,
 *  hovered and chosen stays so. */
function relayParts(): void {
  const raw = rawParts;
  if (!raw || !S.run || S.run.id !== raw.id) return;
  const parts = settings.partsDrawn;
  partsApplied = parts;
  // the rows' boxes as they are (each setter below shows its parts)
  const shown = {
    springs: [...viewer.springVisible], jointSprings: [...viewer.jointSpringVisible], couplings: [...viewer.couplingVisible], pins: [...viewer.pinVisible],
    contacts: [...viewer.contactVisible], laws: [...viewer.lawVisible], forces: [...viewer.forceVisible], stops: [...viewer.stopVisible],
  };
  const run = asDrawn(raw.run, parts);
  const nd = asDrawn(raw.nd, parts);
  S.run = run;
  deriveParts(nd, asDrawn(raw.fd, parts), asDrawn(raw.sd, parts));
  const ropeNodes = ropeNodesOf(run, nd);
  if (S.markNames) S.markNames = { ...S.markNames, nodes: ropeNodes, twists: S.twists, runners: S.runners };
  viewer.setCableInfo(run.cables);
  viewer.setRopeNodes(ropeNodes);
  layPartLines();
  layGlyphs(run, nd);
  viewer.setSymbols(symbolMask());
  // a drum drawn anew widened to the run's take-offs as the opening's
  // framing widened it (viewer.ts measureLoad, its drums alone: nothing
  // the camera sees moves)
  viewer.measureLoad(extentFrames(), false);
  const hide = (on: readonly boolean[], set: (k: number, on: boolean) => void): void => on.forEach((v, k) => v === false && set(k, false));
  hide(shown.springs, (k, v) => viewer.setSpringVisible(k, v));
  hide(shown.jointSprings, (k, v) => viewer.setJointSpringVisible(k, v));
  hide(shown.couplings, (k, v) => viewer.setCouplingVisible(k, v));
  hide(shown.pins, (k, v) => viewer.setPinVisible(k, v));
  hide(shown.contacts, (k, v) => viewer.setContactVisible(k, v));
  hide(shown.laws, (k, v) => viewer.setLawVisible(k, v));
  hide(shown.forces, (k, v) => viewer.setForceVisible(k, v));
  hide(shown.stops, (k, v) => viewer.setStopVisible(k, v));
  refreshCableWords();
  paintSwatches();
  markSprings();
  markJointSprings();
  markCouplings();
  markPins();
  markContacts();
  markLaws();
  markForces();
  markStops();
  choose(S.selection, "kept");
  renderReadout();
  renderInfo();
  updateTooltip();
}

/** Each of the summary's cords' nodes to lay it through (rope.ts),
 *  matched by name: a tendon cord's, or null (a particle cord; a scene
 *  alone the server could only sketch, whose route is not the model's). */
function ropeNodesOf(run: RunSummary, nd: NodesAnswer): (NodeInfo[] | null)[] {
  if (run.kind === "scene" && !nd.exact) return run.cables.map(() => null);
  const byName = new Map(nd.cables.map((c) => [c.name, c.nodes]));
  return run.cables.map((c) => byName.get(c.name) ?? null);
}

/** The shape body `b` is drawn as (rung AH.9, shape.ts): the scene's,
 *  where the body has no mesh to draw (none, or one the server could not
 *  read); null where it has one, or gives none this release draws. */
function drawnShape(b: RunSummary["bodies"][number]): ReturnType<typeof decodeShape> {
  return b.mesh && "url" in b.mesh ? null : decodeShape(b.shape);
}

/** A shape's words in the units chosen (its row's title, its tooltip). */
function shapeLine(shape: NonNullable<ReturnType<typeof decodeShape>>): string {
  return drawnFromWords(shape, (m) => fmtLength(m), (m) => fmtLengthNumber(m));
}

/** The glyph plan (glyphs.ts) for a run: its bodies, and the scene's
 *  cords' nodes in the summary's cable order (matched by name: a run's
 *  cords are its trajectory's, a scene's its tendons'). */
function glyphPlan(run: RunSummary, nd: NodesAnswer) {
  const byName = new Map(nd.cables.map((c) => [c.name, c]));
  const cables: CableNodes[] = run.cables.map((c) => byName.get(c.name) ?? { name: c.name, diameter: c.diameter ?? 0, nodes: [] });
  return planGlyphs(
    run.bodies.map((b) => ({
      // rung AH.9: a body drawn as its shape is a meshed body to the plan
      // (no marker, knot or sheave on it: the part itself shows them); a
      // body without one is planned as before, byte for byte
      kind: b.kind, hasMesh: bodyOnPart(b), position: b.position, quaternion: b.quaternion, com: b.com,
    })),
    cables,
    // rung AN.8: a sheave or a barrel as its symbol says
    (ci, k, part) => curvedDrawn(run, ci, k, part),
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
      // its own chunk failed (another's failing, being asked again, is
      // not a reason to give up on this one)
      if (store.failedAt(i)) return resolve(null);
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

/** Each body's mesh's faces as written (the summary's), for the menu. */
function meshFaces(run: RunSummary | null): number[] {
  return (run?.bodies ?? []).flatMap((b) => (b.mesh && "url" in b.mesh ? [b.mesh.faces] : []));
}

function fillDetail(): void {
  const sel = $<HTMLSelectElement>("detail");
  const d = displayFaces(S.run);
  const faces = meshFaces(S.run);
  const each = levelFaces(faces, d, DETAIL_FRACTIONS);
  sel.innerHTML = "";
  // only the levels that draw fewer faces than the finer ones (the closing
  // walk-through, round 3, item 2): a level alike with a finer one is not
  // a choice
  for (const i of offeredLevels(each)) {
    const f = DETAIL_FRACTIONS[i]!;
    const o = document.createElement("option");
    o.value = String(i);
    // what the level draws for this run, all bodies together, as the info
    // panel counts them (the closing walk-through, item 2: it named the
    // cap a body); short enough for the menu (U-10), the cap in its title
    const cap = d === null ? null : Math.round(d * f);
    o.textContent = detailLabel(each[i] ?? null, f === 1);
    o.title = cap === null ? "" : `at most ${cap.toLocaleString("en-US")} faces a body${f === 1 ? " (the server's display level)" : ""}: ${facesAt(faces, cap).toLocaleString("en-US")} for this run's ${faces.length} ${faces.length === 1 ? "mesh" : "meshes"}`;
    sel.appendChild(o);
  }
  selectDetail(S.detail);
  sel.disabled = d === null;
}

/** The detail menu set to show `level`: the offered level that draws what
 *  it draws for the open run (info.ts `shownLevel`). */
function selectDetail(level: number): void {
  const sel = $<HTMLSelectElement>("detail");
  sel.value = String(shownLevel(levelFaces(meshFaces(S.run), displayFaces(S.run), DETAIL_FRACTIONS), level));
  // the title names the level chosen (rung M.3; M.2's verifier: at 130 %
  // text the menu cuts "36 faces (full)" to "36 face...")
  const t = `mesh detail: ${sel.selectedOptions[0]?.textContent ?? "-"} (how many faces each body is drawn with; the server simplifies the meshes)`;
  if (sel.title !== t) sel.title = t;
}

/** The run's framing owed (framing.ts): the opening's and the stroke's. */
let debts: Debts = NO_DEBTS;

/** Every place the view could be framed asks here (framing.ts, the one
 *  rule): the debts kept, the model refitted when the rule says (over the
 *  stroke's frames in), and whether the camera is to be framed - which
 *  the caller does, by its own act (home, a standard view, the run's
 *  framing with homeIfUntouched).  The list of places is 1.2.0's M.1
 *  record. */
function framing(cause: Cause): boolean {
  const d = decide(debts, cause, { meshesIn: S.ready, cameraTouched: viewer.cameraTouched });
  debts = d.debts;
  if (d.refit) viewer.refit(extentFrames());
  else if (d.measure) viewer.measureLoad(extentFrames());
  return d.frame;
}

/** Each mesh at the chosen detail.  The meshes drawn stay until each new
 *  one arrives, and the status line counts them in (U-11, P-4: a level not
 *  made before takes the server most of a minute on the largest runs).
 *  A mesh that does not come is a marker if nothing was drawn for it, else
 *  stays as it was; the status says which, and its row in the body list
 *  is marked (B-8).  When none came the menu goes back to the level
 *  drawn.  One that failed because the server was away or busy is asked
 *  again after a growing delay while the run and the level stand (B-12:
 *  a mesh was left "loading" after the server came back).
 *
 *  When the load's meshes are all in (failed ones counted), and when a
 *  late one's retry completes them, framing.ts decides whether the view is
 *  framed: only to pay the run's own framing (the opening's, the
 *  stroke's) and only while the camera is as the app left it.  So a
 *  reload that supersedes an unfinished opening load makes the run's first
 *  framing (M.1's second verification: on cascade the model ran off the
 *  top of the view), and a reload under a camera the user has moved keeps
 *  it exactly, whatever came in meanwhile (the third: the stroke's debt
 *  paid by the reload's end shrank mk2_cycle to a third under the user's
 *  orbit).  No reload measures the free part again (item 1; the first
 *  verification: the View column's detail menu framed the model again
 *  beside the column). */
let meshToken = 0;
let drawnDetail = 0;
function loadMeshes(run: RunSummary, gen: number): void {
  const token = ++meshToken;
  const queue = run.bodies.map((b, i) => ({ b, i }));
  const withMesh = run.bodies.filter((b) => b.mesh && "url" in b.mesh).length;
  S.meshesPending = queue.length;
  S.ready = false;
  const d = displayFaces(run);
  const level = S.detail;
  const mf = meshFaces(run);
  // each level named as the menu names it: by the offered level that
  // draws the same (info.ts shownLevel)
  const each = levelFaces(mf, d, DETAIL_FRACTIONS);
  const named = (l: number): string => {
    const k = shownLevel(each, l);
    return detailLabel(each[k] ?? null, k === 0);
  };
  const levelName = named(level);
  const previous = level === drawnDetail ? null : named(drawnDetail);
  // the level drawn is the offered level that draws what the one asked for
  // would (info.ts shownLevel, rung M.3): a level alike with a finer one is
  // not offered, and asked for (the settings' default) it draws that one
  const drawn = shownLevel(each, level);
  const faces = d === null || drawn === 0 ? undefined : Math.round(d * DETAIL_FRACTIONS[drawn]!);
  const failed = new Set<number>();
  let kept = 0;
  let arrived = 0;
  const live = (): boolean => gen === S.generation && token === meshToken;
  const note = (): void => {
    if (!live()) return;
    if (failed.size) {
      S.meshNote = meshFailure(failed.size, kept, levelName, previous, revert);
      S.meshNoteError = true;
    } else if (S.meshesPending > 0 && withMesh > 0) {
      S.meshNote = meshProgress(arrived, withMesh, levelName);
      S.meshNoteError = false;
    } else S.meshNote = null;
    progress = S.meshNote !== null && !S.meshNoteError ? arrived / withMesh : null;
    status(store_error(), !!store_error());
  };
  let revert = false;
  const markRow = (i: number, why: string | null): void => {
    const row = document.querySelectorAll<HTMLElement>("#bodyList .component-item")[i];
    if (!row) return;
    row.classList.toggle("mesh-failed", why !== null);
    row.title = why ?? "";
  };
  const fetchMesh = (i: number, name: string): Promise<void> =>
    getBinary(meshUrl(run.id, name, faces)).then((buf) => {
      if (!live()) return;
      const data = decodeMesh(buf);
      viewer.setMesh(i, data, data.faces.length / 3);
      arrived++;
    });
  // asked again in the background after a failure the server may get over
  const again = (i: number, name: string, attempt: number): void => {
    setTimeout(() => {
      if (!live()) return;
      fetchMesh(i, name)
        .then(() => {
          if (!live()) return;
          failed.delete(i);
          markRow(i, null);
          if (!failed.size && revert) {
            // it came after all: the level asked for is the level drawn
            revert = false;
            S.detail = level;
            selectDetail(level);
          }
          if (!failed.size) drawnDetail = level;
          // framed with it only if the run's framing is still owed and the
          // camera untouched (framing.ts): the camera the user has is not
          // taken away by a late mesh
          note();
          renderInfo();
          if (S.meshesPending === 0) {
            // a mesh of a load whose framing was made (framing.ts,
            // meshLate): measured, its framing owed to the user's next
            if (S.ready) framing("meshLate");
            else if (framing("meshesIn")) homeIfUntouched();
            syncSection();
          }
        })
        .catch((e: unknown) => {
          if (live() && retryable(failureStatus(e))) again(i, name, attempt + 1);
        });
    }, retryDelay(attempt));
  };
  const next = (): void => {
    const job = queue.shift();
    if (!job) return;
    const { b, i } = job;
    const done = (): void => {
      if (!live()) return;
      S.meshesPending--;
      if (S.meshesPending === 0) {
        S.ready = true;
        // none of the level came, and the meshes drawn are the level before:
        // the menu says what is drawn
        if (failed.size && failed.size === withMesh && kept === failed.size && previous !== null) {
          revert = true;
          S.detail = drawnDetail;
          selectDetail(drawnDetail);
        } else if (!failed.size) drawnDetail = level;
        renderInfo();
        if (framing("meshesIn")) homeIfUntouched();
        viewer.setFrame(S.store?.frames[S.frame] ?? null);
        syncSection(); // the range, over the meshes now in
        // a reload's camera, put back once the run's own framing is made
        // (that framing would move it; the user's own is kept)
        recallCamera();
      }
      note();
      renderInfo();
      next();
    };
    if (!b.mesh || !("url" in b.mesh)) {
      // rung AH.9: drawn as the shape the scene gives it, through the
      // mesh's own door (viewer.setMesh: its colour, edges, section, box,
      // pick and row as a mesh's); without one, by its glyphs (setGlyphs):
      // its wraps and drums, its cords' ends, its marker
      const shape = drawnShape(b);
      if (shape) {
        const m = shapeMesh(shape);
        viewer.setMesh(i, m, m.faces.length / 3);
      }
      done();
      return;
    }
    fetchMesh(i, b.name)
      .catch((e: unknown) => {
        if (!live()) return;
        failed.add(i);
        const had = viewer.bodies[i]?.mesh !== null && viewer.bodies[i]?.faces !== 0;
        if (had) kept++;
        console.warn(`mesh ${b.name}: ${errText(e)}`);
        // rung AH.9: where nothing is drawn, the shape the scene gives it,
        // else a marker
        const shape = had ? null : decodeShape(b.shape);
        markRow(i, `not loaded at ${levelName}: ${errText(e)}${had ? " (drawn as before)" : shape ? " (its shape)" : " (a marker)"}`);
        if (shape) {
          const m = shapeMesh(shape);
          viewer.setMesh(i, m, m.faces.length / 3);
        } else viewer.setMarker(i); // only where nothing is drawn
        if (retryable(failureStatus(e))) again(i, b.name, 0);
      })
      .finally(done);
  };
  note();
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
  renderReadout();
  renderPlotHead();
  renderEventNote();
  updateTooltip();
  // while playing too, paced (B-11: a link copied during play was stale)
  if (S.run && addressDue(S.playing, lastAddress, performance.now())) writeAddress(S.run.id, i);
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
  if (S.run) writeAddress(S.run.id, S.frame);
}

function updatePlayButton(): void {
  const b = $("play");
  $("playIcon").setAttribute("href", S.playing ? "#i-pause" : "#i-play");
  b.setAttribute("aria-label", S.playing ? "Pause" : "Play");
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
  // the frame asked for moves with playback (B-3: it stayed where play
  // began, and the clock said "loading this frame" for good)
  if (ok !== S.frame) {
    S.want = ok;
    show(ok);
  }
  // the end: paused there, or with the loop on round to the first frame
  // (rung M.3), played on from there
  const end = endAction(S.frame, last, S.loop);
  if (end === "pause") pause();
  else if (end === "wrap") {
    S.want = 0;
    S.simTime = S.axis.time(0);
    if (S.store.has(0)) show(0);
    else S.store.prioritise(0);
  }
}

// ---- the timeline --------------------------------------------------------

function renderTimeline(): void {
  const ax = S.axis;
  const n = ax ? ax.frames : 0;
  const frac = (i: number): number => (n > 1 ? i / (n - 1) : 0);
  $("playhead").style.left = `${frac(S.frame) * 100}%`;
  // U-17: a second, dashed playhead where a scrub went while its frame loads
  const wh = $("wanthead");
  const going = !!ax && S.want !== S.frame && !(S.store?.has(S.want) ?? false);
  wh.hidden = !going;
  if (going) wh.style.left = `${frac(S.want) * 100}%`;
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
    const note = clockNote({
      frame: S.frame, want: S.want, wantLoaded: S.store?.has(S.want) ?? true, buffering: S.playing && buffering,
      loaded: S.store?.loaded ?? n, frames: n,
    });
    // the time without the zeros it ends in, held at its width (units.ts
    // clockTime, rung M.3)
    // the room the dropped zeros took goes after the run's end, so the
    // times read "t = 2.7 s / 2.7 s" and "frame" stays where it was
    const span = ax.t1 - ax.t0;
    const now = clockTime(ax.time(S.frame), span, units(), S.timeStep);
    const shown = now.replace(/[\u2007\u2008]+$/, "");
    clock.textContent = `t = ${shown} / ${clockTime(ax.t1, span, units(), S.timeStep, true)}${now.slice(shown.length)}    frame ${S.frame} / ${n - 1}${note}`;
  }
  // the clock whole in its title: a narrow player at a large text size
  // cuts it with an ellipsis (style.css)
  const ct = clock.textContent ?? "";
  if (clock.title !== ct) clock.title = ct;
  // the track as a slider (the closing walk-through, round 2, item 3): its
  // value the frame, read out as the clock reads it; out of the Tab order
  // with no frames (a scene alone)
  const tr = $("track");
  const value = String(ax ? S.frame : 0);
  if (tr.getAttribute("aria-valuenow") !== value || tr.getAttribute("aria-valuemax") !== String(Math.max(n - 1, 0))) {
    tr.setAttribute("aria-valuemax", String(Math.max(n - 1, 0)));
    tr.setAttribute("aria-valuenow", value);
    tr.setAttribute("aria-valuetext", ax ? `frame ${S.frame} of ${n - 1}, t = ${fmtTime(ax.time(S.frame))}` : "no frames");
  }
  tr.tabIndex = ax ? 0 : -1;
  tr.setAttribute("aria-disabled", String(!ax));
  for (const id of ["first", "back", "play", "fwd", "last", "speed"]) $<HTMLButtonElement>(id).disabled = !ax;
  // a run of one frame has nowhere to loop to and nothing to pin against
  // (M.3's verifier: both were enabled, the ghost drawn over the bodies)
  for (const id of ["loop", "pin"]) $<HTMLButtonElement>(id).disabled = !ax || ax.frames < 2;
  speedTitle();
  pinButton();
}

// ---- the loop and the pin (rung M.3) -----------------------------------------------

function setLoop(on: boolean): void {
  S.loop = on;
  const b = $("loop");
  b.setAttribute("aria-pressed", String(on));
  b.title = on ? "loop on: playback goes from the end to the start again; press to stop at the end (L)" : "loop: play from the start again at the end (L)";
}

/** The pin's button and its mark on the track, as the pin and the frame
 *  shown now are. */
function pinButton(): void {
  const b = $("pin");
  const on = S.pin !== null;
  if (b.getAttribute("aria-pressed") !== String(on)) b.setAttribute("aria-pressed", String(on));
  const t = pinTitle(S.pin, S.frame);
  if (b.title !== t) b.title = t;
  const label = on ? `Pinned frame ${S.pin}` : "Pin this frame";
  if (b.getAttribute("aria-label") !== label) b.setAttribute("aria-label", label);
  const head = $("pinhead");
  const n = S.axis?.frames ?? 0;
  head.hidden = !on || n < 1;
  if (on) head.style.left = `${(n > 1 ? S.pin! / (n - 1) : 0) * 100}%`;
}

/** The pinned frame's ghost in the view (once its frame is in), the
 *  button and the mark, the read-out's and the plot's comparison. */
let ghostShown: Frame | null = null;
function syncPin(): void {
  const n = S.axis?.frames ?? 0;
  if (S.pin !== null && (S.pin < 0 || S.pin >= n)) S.pin = null;
  const f = S.pin !== null ? (S.store?.frames[S.pin] ?? null) : null;
  if (f !== ghostShown) {
    ghostShown = f;
    viewer.setGhost(f);
  }
  pinButton();
}

function setPin(frame: number | null): void {
  S.pin = frame;
  syncPin();
  renderReadout();
  renderPlot();
}

/** The speed menu's title names the speed chosen: the menu is bounded
 *  (style.css) and a long choice can be cut at a large text size. */
function speedTitle(): void {
  const sel = $<HTMLSelectElement>("speed");
  const t = `playback speed: ${SPEEDS[Number(sel.value)]?.words ?? ""}`;
  if (sel.title !== t) sel.title = t;
}

/** The frame under a press on the track: as the plot's strip finds it
 *  (plot.ts, frameAtX), each end a few pixels wide (round 5). */
function trackFrame(ev: PointerEvent): number {
  const r = $("track").getBoundingClientRect();
  return frameAtX(ev.clientX - r.left, S.axis?.frames ?? 1, r.width);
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

// ---- the plot (rung N.6: F-2, plot.ts) -----------------------------------------

/** The plot's menu for the open run: nothing, every cord's tension, every
 *  moving body's coordinate and speed, the drives and stops the run's
 *  joints hold (once their names have come with the first chunk).  Made
 *  again only when its options change, the choice kept. */
function fillPlotOptions(): void {
  const sel = $<HTMLSelectElement>("plotQuantity");
  const run = S.run;
  const opts = run && run.kind === "trajectory" ? quantityOptions(jointBodies(), run.cables, S.store?.jointsMeta ?? null, S.store?.springsMeta ?? null, plotTwists(), plotRunners(), plotCouplings(), plotPins(), plotScrewParts(), plotContacts(), plotLaws(), plotReactions(), S.store?.coordsBodies ?? null, plotForces(), S.loads) : [];
  const key = menuKey(opts);
  if (sel.dataset.key !== key) {
    sel.dataset.key = key;
    sel.innerHTML = "";
    const none = document.createElement("option");
    none.value = "";
    none.textContent = "plot: nothing";
    sel.appendChild(none);
    for (const o of opts) {
      const el = document.createElement("option");
      el.value = o.key;
      el.textContent = `plot ${o.label}`;
      sel.appendChild(el);
    }
  }
  sel.disabled = !opts.length;
  const want = S.plot ? quantityKey(S.plot) : "";
  if (!opts.some((o) => o.key === want)) S.plot = null;
  sel.value = S.plot ? want : "";
  plotTitle();
  // the selection's default once the menu offers it (a spring's force
  // comes with the first chunk's series: rung F.8)
  if (S.selection && (S.plot === null || S.plotAuto)) applyPlotDefault();
}

/** The plot menu's title names the quantity chosen in full: the menu is
 *  bounded (style.css) and cuts a long one ("plot stop
 *  Frame.stop_right|Car.roof_right"). */
function plotTitle(): void {
  const sel = $<HTMLSelectElement>("plotQuantity");
  const t = sel.value ? `plotted over the run: ${sel.selectedOptions[0]?.textContent?.replace(/^plot /, "") ?? ""}` : "plot one quantity over the run, over the timeline";
  if (sel.title !== t) sel.title = t;
}

/** The quantity's values over the run, cached for the frames loaded (a
 *  chunk in, or another quantity, makes them again). */
let plotCache: { key: string; values: Float64Array; shown: Float64Array; range: [number, number] | null; extent: [number, number] | null; scale: number; limits: PlotLimit[] } | null = null;

/** `values`: the quantity's as the files give them (the test hook's,
 *  held number for number to the files); `shown`: the same with the
 *  solver's residue read as 0, which the strip draws and labels. */
function plotValues(): { values: Float64Array; shown: Float64Array; range: [number, number] | null; extent: [number, number] | null; scale: number; limits: PlotLimit[] } | null {
  const q = S.plot;
  const ax = S.axis;
  const st = S.store;
  if (!q || !ax || !st) return null;
  const key = seriesKey(S.generation, q, st.loaded, units());
  if (plotCache?.key !== key) {
    const values = series(q, ax.frames, (k) => st.plotFrame(k), (k) => ax.time(k), jointBodies(), st.jointsMeta);
    // the solver's residue reads 0 (item 1 of the closing walk-through): a
    // drum come to rest, a stop let go; a quantity that is residue all
    // through is drawn flat at 0, not blown up to fill the strip
    const scale = quantityScale(q, jointBodies(), runScale(), values);
    const shown = values.map((x) => quiet(x, scale));
    // the ratings drawn across it (plot.ts plotLimits): a cord's overload
    // limit across its tension (item 3), what cable_overload judges; a
    // spring's min_length and max_length across its length (F.6, the
    // owner's ruling on attempt 1), what spring_travel judges
    const limits = plotLimits(q, S.run?.cables ?? [], S.springs, st.springsMeta, plotTwists() ?? [], (st.couplingNames ?? []).map((n) => ({ backlash: S.couplings.find((c) => c.name === n)?.backlash ?? 0 })));
    plotCache = { key, values, shown, range: plotRange(shown, limits.map((l) => l.value)), extent: plotExtent(shown), scale, limits };
  }
  return plotCache;
}

/** How many rating lines the strip has (index.html's `#plotLimit`, and
 *  the clones `plotLimitEls` made). */
let plotLimitLines = 1;

/** The k-th rating line across the strip and its label: index.html's
 *  `#plotLimit` and `#plotLimitLabel` first (a cord's overload limit, or a
 *  spring's min_length), then clones of them made the first time a
 *  quantity has more (a spring's max_length, F.6), `#plotLimit2` and on.
 *  style.css styles the first pair by id and is not F.6's to edit, so a
 *  clone carries the same rules inline (style.css: the error colour, 1.5
 *  px, dashed 6 4), its label's placement set by `renderPlot`. */
function plotLimitEls(k: number): [Element, HTMLElement] {
  if (k === 0) return [$("plotLimit"), $("plotLimitLabel")];
  const line = document.getElementById(`plotLimit${k + 1}`);
  const label = document.getElementById(`plotLimitLabel${k + 1}`);
  if (line && label) return [line, label];
  const l0 = $("plotLimit");
  const t0 = $("plotLimitLabel");
  const l = l0.cloneNode(false) as Element;
  l.id = `plotLimit${k + 1}`;
  l.setAttribute("style", "stroke: var(--error-color); stroke-width: 1.5px; stroke-dasharray: 6 4");
  l0.after(l);
  const t = t0.cloneNode(false) as HTMLElement;
  t.id = `plotLimitLabel${k + 1}`;
  t.style.color = "var(--error-color)";
  t0.after(t);
  plotLimitLines = Math.max(plotLimitLines, k + 1);
  return [l, t];
}

/** The strip: its line over the run, its range's ends, the playhead. */
function renderPlot(): void {
  const box = $("plot");
  const v = plotValues();
  box.hidden = v === null;
  if (!v) return;
  $("plotLine").setAttribute("d", v.range ? plotPath(v.shown, v.range, 1000, 100) : "");
  const shownLimits = v.range ? v.limits : [];
  for (let k = 0; k < Math.max(shownLimits.length, plotLimitLines); k++) {
    const [lim, limLabel] = plotLimitEls(k);
    const l = shownLimits[k];
    if (!v.range || !l) {
      lim.setAttribute("visibility", "hidden");
      limLabel.hidden = true;
      continue;
    }
    const y = yOfValue(l.value, v.range, 100).toFixed(2);
    lim.setAttribute("y1", y);
    lim.setAttribute("y2", y);
    lim.setAttribute("visibility", "visible");
    limLabel.textContent = l.label;
    // the line's height in the strip (the drawing is inset 14 px top and
    // bottom, style.css), the label sitting on it at the end and on the
    // side the trace leaves clear (plot.ts limitLabelPlace, rung M.3)
    limLabel.style.top = `calc(14px + (100% - 28px) * ${(Number(y) / 100).toFixed(4)})`;
    limLabel.hidden = false;
    const strip = $("plotSvg").getBoundingClientRect();
    if (strip.width > 0 && strip.height > 0) {
      const at = limitLabelPlace(v.shown, v.range, l.value, (limLabel.offsetWidth + 12) / strip.width, limLabel.offsetHeight / strip.height, l.lower);
      limLabel.classList.toggle("left", at.side === "left");
      limLabel.classList.toggle("below", !at.above);
      limLabel.dataset.crossings = String(at.crossings);
      if (k > 0) {
        // a clone: style.css's #plotLimitLabel rules (.left, .below) inline
        limLabel.style.left = at.side === "left" ? "6px" : "auto";
        limLabel.style.right = at.side === "left" ? "auto" : "6px";
        limLabel.style.transform = at.above ? "translateY(-100%)" : "none";
      }
    }
  }
  // the pinned frame across the strip (rung M.3)
  const pin = $("plotPin");
  const ax = S.axis;
  if (S.pin !== null && ax) {
    const px = xOfFrame(S.pin, ax.frames, 1000).toFixed(2);
    pin.setAttribute("x1", px);
    pin.setAttribute("x2", px);
    pin.setAttribute("visibility", "visible");
  } else pin.setAttribute("visibility", "hidden");
  // the values' own ends, not the drawing's padded range
  $("plotHi").textContent = v.range ? `max ${fmtValue(S.plot!, v.extent![1], jointBodies())}` : "";
  $("plotLo").textContent = v.range ? `min ${fmtValue(S.plot!, v.extent![0], jointBodies())}` : "";
  renderPlotHead();
  queueFree(); // the dock over the view grew or shrank: the next fit avoids it
}

/** The value at the pointer over the strip (null: off it). */
let plotPointer: number | null = null;

/** The strip's playhead (the timeline's frame) and the value read: at the
 *  pointer's frame while it is over the strip, else at the frame shown. */
function renderPlotHead(): void {
  const q = S.plot;
  const ax = S.axis;
  if (!q || !ax || $("plot").hidden) return;
  const n = ax.frames;
  const x = xOfFrame(S.frame, n, 1000).toFixed(2);
  const head = $("plotHead");
  head.setAttribute("x1", x);
  head.setAttribute("x2", x);
  const cur = $("plotCursor");
  cur.setAttribute("visibility", plotPointer === null ? "hidden" : "visible");
  const f = plotPointer ?? S.frame;
  if (plotPointer !== null) {
    const px = xOfFrame(plotPointer, n, 1000).toFixed(2);
    cur.setAttribute("x1", px);
    cur.setAttribute("x2", px);
  }
  const st = S.store;
  const raw = st ? valueAt(q, f, n, (k) => st.plotFrame(k), (k) => ax.time(k), jointBodies(), st.jointsMeta) : null;
  const val = raw === null ? null : quiet(raw, plotValues()?.scale ?? 0);
  const where = plotPointer === null ? "at the playhead" : "at the pointer";
  // the time as the clock writes it (units.ts, playheadTime; walk 2's finding 6)
  const when = playheadTime(ax.time(f), ax.t1 - ax.t0, units(), S.timeStep);
  $("plotValue").textContent = `${where}: t = ${when}, frame ${f}: ${fmtValue(q, val, jointBodies())}`;
  // a frame pinned (rung M.3): its value and the difference, on a line of
  // their own under it
  const cmp = $("plotCompare");
  const p = S.pin;
  if (p !== null && st && p !== f) {
    const pr = valueAt(q, p, n, (k) => st.plotFrame(k), (k) => ax.time(k), jointBodies(), st.jointsMeta);
    const pv = pr === null ? null : quiet(pr, plotValues()?.scale ?? 0);
    const t = plotCompare(q, val, pv, p, jointBodies());
    if (cmp.textContent !== t) cmp.textContent = t;
    if (cmp.hidden) {
      cmp.hidden = false;
      queueFree(); // the dock over the view grew: the next fit avoids it
    }
  } else if (!cmp.hidden) {
    cmp.hidden = true;
    queueFree();
  }
}

function setupPlot(): void {
  const sel = $<HTMLSelectElement>("plotQuantity");
  sel.addEventListener("change", () => {
    const run = S.run;
    const o = run ? quantityOptions(jointBodies(), run.cables, S.store?.jointsMeta ?? null, S.store?.springsMeta ?? null, plotTwists(), plotRunners(), plotCouplings(), plotPins(), plotScrewParts(), plotContacts(), plotLaws(), plotReactions(), S.store?.coordsBodies ?? null, plotForces(), S.loads).find((x) => x.key === sel.value) : undefined;
    S.plot = o?.quantity ?? null;
    // the user's own choice: a selection never replaces it (rung F.8)
    S.plotAuto = false;
    plotPointer = null;
    plotTitle();
    renderPlot();
    fillExport();
  });
  const strip = $("plotStrip");
  const frameOf = (ev: PointerEvent): number => {
    const r = strip.getBoundingClientRect();
    return frameAtX(ev.clientX - r.left, S.axis?.frames ?? 1, r.width);
  };
  // pointing reads a value; a press (a click, a tap) or a drag goes to that
  // frame, as the track does: the playhead is the timeline's
  strip.addEventListener("pointermove", (ev) => {
    if (!S.axis) return;
    plotPointer = frameOf(ev);
    if (strip.hasPointerCapture(ev.pointerId)) seek(plotPointer);
    renderPlotHead();
  });
  strip.addEventListener("pointerdown", (ev) => {
    if (!S.axis) return;
    pause();
    strip.setPointerCapture(ev.pointerId);
    plotPointer = frameOf(ev);
    seek(plotPointer);
    renderPlotHead();
  });
  strip.addEventListener("pointerleave", (ev) => {
    // a touch leaves as it lifts: its value stays read until the next
    if (ev.pointerType === "touch") return;
    plotPointer = null;
    renderPlotHead();
  });
}

// ---- the camera's standard views and the corner axes (F-4, F-5) ---------------

let triadKey = "";
/** The corner triad (camera.ts, triad): the world's axes and gravity as
 *  the camera sees them, drawn again when the camera has turned; and the
 *  grid's cell in the legend, when the model's size has changed. */
function renderTriad(): void {
  const svg = $("triad");
  const run = S.run;
  svg.style.display = run ? "" : "none";
  if (!run || S.error !== null) {
    // no run shown (none, or its error page): no grid to describe (round
    // 3: the run before's "Grid: one square is ..." stayed)
    $("gridNote").textContent = "";
    if (!run) return;
  }
  const rot = viewer.cameraRotation();
  const key = rot.map((x) => x.toFixed(4)).join(",");
  if (key !== triadKey) {
    triadKey = key;
    const marks = triadMarks(triad(rot, run.gravity), 28);
    // the theme's (theme.ts): each at least 3:1 against its background
    const colour: Record<string, string> = { ...PALETTES[theme].axes };
    let out = "";
    for (const m of marks) {
      const c = colour[m.name]!;
      const g = m.name === "g";
      out += `<line x1="0" y1="0" x2="${m.x.toFixed(1)}" y2="${m.y.toFixed(1)}" stroke="${c}" opacity="${m.dim ? 0.55 : 1}"${g ? ' stroke-dasharray="3 2" stroke-width="1.6"' : ""}/>`;
      if (m.toward !== null) {
        // at or away from the viewer: a dot or a ring where it points
        out += `<circle cx="${m.x.toFixed(1)}" cy="${m.y.toFixed(1)}" r="3.2" stroke="${c}" stroke-width="1.5" fill="${m.toward ? c : "none"}"/>`;
      } else if (g) {
        const h = Math.hypot(m.x, m.y);
        const [ux, uy] = [m.x / h, m.y / h];
        const p = (a: number): string => `${(m.x - ux * 6 - uy * a).toFixed(1)},${(m.y - uy * 6 + ux * a).toFixed(1)}`;
        out += `<polygon points="${m.x.toFixed(1)},${m.y.toFixed(1)} ${p(3.5)} ${p(-3.5)}" fill="${c}"/>`;
      }
      out += `<text x="${m.lx.toFixed(1)}" y="${m.ly.toFixed(1)}" fill="${c}">${m.name}</text>`;
    }
    svg.innerHTML = `<title>The world's axes as the camera sees them, and gravity (g)</title>${out}`;
  }
  const g = S.error === null ? gridText(viewer.gridCell, settings.grid === "on") : "";
  const note = $("gridNote");
  if (note.textContent !== g) note.textContent = g;
}

// ---- info panel ----------------------------------------------------------

let fps = 0;
let renderMs = 0;

function renderInfo(): void {
  const run = S.run;
  // the read-out (F-1) keeps its own elements: its button is not made anew
  // with the text every frame
  const el = $("infoText");
  if (!run) {
    el.innerHTML = "<strong>No run</strong>";
    return;
  }
  // what is shown, not what is hidden (B-9)
  const shown = viewer.bodies.filter((b) => b.visible);
  const faces = shown.reduce((a, b) => a + b.faces, 0);
  const f = viewer.current;
  const cablesShown = run.cables.filter((_, j) => viewer.cableVisible[j] !== false).length;
  // rung X.7: the joint springs counted with the springs, their section's
  const jsShown = S.jointSprings.filter((_, k) => viewer.jointSpringVisible[k] !== false).length;
  const springs = springsLine(S.springs.length + S.jointSprings.length, S.springs.filter((_, k) => viewer.springVisible[k] !== false).length + jsShown, viewer.thickness);
  // rung U.7: the couplings counted as the springs are
  const couplings = couplingsLine(S.couplings.length, S.couplings.filter((_, k) => viewer.couplingVisible[k] !== false).length);
  // rung W.7: the pins and slots too
  const pins = pinsLine(S.pins.length, S.pins.filter((_, k) => viewer.pinVisible[k] !== false).length);
  // rung Y.8: the contacts too
  const contacts = contactsLine(S.contacts.length, S.contacts.filter((_, k) => viewer.contactVisible[k] !== false).length);
  // rung Z.7: the laws too
  const laws = lawsLine(S.laws.length, S.laws.filter((_, k) => viewer.lawVisible[k] !== false).length);
  // rung AD.7: the force laws too
  const forces = forcesLine(S.forces.length, S.forces.filter((_, k) => viewer.forceVisible[k] !== false).length);
  // rung AH.1: the stops too
  const stops = stopsLine(S.stops.length, S.stops.filter((_, k) => viewer.stopVisible[k] !== false).length);
  // rung AN.11 (attempt 4): the loads too, as their peer the stops
  const loads = loadsLine(S.loads.length, S.loads.filter((_, k) => viewer.loadVisible[k] !== false).length);
  // the points the cords are drawn through, as the line says (rung M.3:
  // it counted the frame's points, and a laid wrap draws more)
  const particles = f || run.kind !== "trajectory" ? viewer.pointsDrawn : 0;
  // the counts in spans of their own: a narrow window leaves them out (the
  // bodies panel lists them), so the panel covers less of the model
  const label = runLabel(run.name);
  // rung AN.4: no line for a run or a scene with no cord (info.ts peakTensionLine)
  const peak = peakTensionLine(run.kind, run.cables.length, run.tension.max, formatNewtons);
  el.innerHTML = `<strong title="${esc(label.title)}">${esc(label.text)}</strong>
    <div class="count">${esc(bodiesLine(run.bodies.length, shown.length, faces, S.meshesPending))}</div>
    <div class="count">${esc(cablesLine(run.cables.length, cablesShown, particles, viewer.thickness))}</div>
    ${springs ? `<div class="count">${esc(springs)}</div>` : ""}
    ${couplings ? `<div class="count">${esc(couplings)}</div>` : ""}
    ${pins ? `<div class="count">${esc(pins)}</div>` : ""}
    ${contacts ? `<div class="count">${esc(contacts)}</div>` : ""}
    ${laws ? `<div class="count">${esc(laws)}</div>` : ""}
    ${forces ? `<div class="count">${esc(forces)}</div>` : ""}
    ${stops ? `<div class="count">${esc(stops)}</div>` : ""}
    ${loads ? `<div class="count">${esc(loads)}</div>` : ""}
    ${peak ? `<div>${esc(peak)}</div>` : ""}
    ${S.playing && fps ? `<div class="count num">Playing: ${fps.toFixed(1)} frames drawn a second, ${renderMs.toFixed(1)} ms of script each</div>` : ""}`;
}

// ---- hover ---------------------------------------------------------------

let mouse: { x: number; y: number } | null = null;
// a tap's place (U-6: on a touch screen there is no hover; a tap on a cord
// shows what hover shows, until the next tap)
let tapped = false;

/** What is under the pointer, for the hover and a click alike: a cord
 *  within a few pixels (cords are thin) or the body the pointer is on
 *  (rung N.6, F-3): the cord, unless it lies behind the body's drawn
 *  surface by more than its radius (pick.ts; rung L.1: what is seen is
 *  picked, at any opacity, where 1.7.1 gave the body only a cord's end
 *  buried in it, round 4's item 1); else nothing.  A spring (rung E.3) is picked beside
 *  the cords and, where both are under the pointer, the one it is on as
 *  drawn, or in front, wins (pick.ts, cordOrSpring); then the body as a
 *  cord meets it. */
function pickAt(x: number, y: number): { cord: ReturnType<Viewer["pick"]>; spring: ReturnType<Viewer["pickSpring"]>; twist?: ReturnType<Viewer["pickTwist"]>; runner?: ReturnType<Viewer["pickRunner"]>; coupling?: ReturnType<Viewer["pickCoupling"]>; loopPin?: ReturnType<Viewer["pickPin"]>; screw?: ReturnType<Viewer["pickScrew"]>; joint?: ReturnType<Viewer["pickJoint"]>; jointSpring?: ReturnType<Viewer["pickJointSpring"]>; contact?: ReturnType<Viewer["pickContact"]>; law?: ReturnType<Viewer["pickLaw"]>; force?: ReturnType<Viewer["pickForce"]>; stop?: ReturnType<Viewer["pickStop"]>; load?: ReturnType<Viewer["pickLoad"]>; body: number | null; chooses: Selection | null; hit: ReturnType<Viewer["pickBodyHit"]> } {
  const near = viewer.pick(x, y);
  // a contact (rung Y.8): its mark drawn over everything at its point (on
  // two bodies' surfaces), so picked first, in front of any cord, coil or
  // body, by the coil's rule against the cord under the pointer; a click
  // chooses the contact
  const contact = viewer.pickContact(x, y);
  // a law (rung Z.7): its profile and its follower's point drawn over the
  // bodies (the coil's rule against the cord under the pointer), picked
  // after a contact's mark, before a pin; a click chooses the law
  const law = contact ? null : viewer.pickLaw(x, y);
  // a force law (rung AD.7): its glyph drawn over the bodies as a law's
  // profile is, picked after a law, by the coil's rule against the cord
  // under the pointer; a click chooses the force law
  const force = contact || law ? null : viewer.pickForce(x, y);
  // a stop (rung AH.1): its blocks' edges drawn over the bodies as a force
  // law's glyph is, picked after a force law, by the coil's rule against
  // the cord under the pointer; a click chooses the stop
  const stop = contact || law || force ? null : viewer.pickStop(x, y);
  // a load (rung AN.11): its arrow drawn over the bodies as a stop's blocks
  // are, picked after a stop; a cord drawn under the pointer wins over it
  // whatever its depth, and elsewhere the coil's rule against the cord
  // stands (pick.ts cordOrLoad, attempt 2: the faults run's arrow along its
  // cord); a click chooses the load (attempt 4, the stop's peer)
  const load = contact || law || force || stop ? null : viewer.pickLoad(x, y);
  if (load) {
    const front = { ...load, depth: load.front };
    if (cordOrLoad(near, front) === "load") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "load", index: load.load });
      return { cord: null, spring: null, load, body: null, chooses, hit: body };
    }
  }
  if (stop) {
    const front = { ...stop, depth: stop.front };
    if (cordOrSpring(near, front) === "spring") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "stop", index: stop.stop });
      return { cord: null, spring: null, stop, body: null, chooses, hit: body };
    }
  }
  if (force) {
    const front = { ...force, depth: force.front };
    if (cordOrSpring(near, front) === "spring") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "force_law", index: force.force });
      return { cord: null, spring: null, force, body: null, chooses, hit: body };
    }
  }
  if (law) {
    const front = { ...law, depth: law.front };
    if (cordOrSpring(near, front) === "spring") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "law", index: law.law });
      return { cord: null, spring: null, law, body: null, chooses, hit: body };
    }
  }
  if (contact) {
    const front = { ...contact, depth: contact.front };
    if (cordOrSpring(near, front) === "spring") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "contact", index: contact.contact });
      return { cord: null, spring: null, contact, body: null, chooses, hit: body };
    }
  }
  // a pin or slot (rung W.7): drawn over everything as a coupling is (a
  // pin lies inside its links at the joint), so picked first, in front of
  // any cord, coil or body, by the coil's rule against the cord under the
  // pointer; a click chooses the pin
  const loopPin = viewer.pickPin(x, y);
  if (loopPin) {
    const front = { ...loopPin, depth: loopPin.front };
    if (cordOrSpring(near, front) === "spring") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "pin", index: loopPin.pin });
      return { cord: null, spring: null, loopPin, body: null, chooses, hit: body };
    }
  }
  // a screw's pitch line and a joint spring's coil (rung X.7): drawn over
  // everything as a coupling's lines are, so picked as they are, in front
  // of any coil or body by the coil's rule against the cord under the
  // pointer.  A screw is carried by its body: under the pointer it is its
  // body's (hovered with it), and a click chooses the body; a click on a
  // joint spring chooses the spring
  const screw = viewer.pickScrew(x, y);
  if (screw && cordOrSpring(near, { ...screw, depth: screw.front }) === "spring") {
    const body = viewer.pickBodyHit(x, y);
    return { cord: null, spring: null, screw, body: screw.body, chooses: { kind: "body", index: screw.body }, hit: body };
  }
  // a joint's mark (rung AC.9): carried by its body as a screw's pitch
  // line is, so picked as it is: under the pointer it is its body's
  // (hovered with it, its coordinates in the tip), a click chooses the body
  const joint = viewer.pickJoint(x, y);
  if (joint && cordOrSpring(near, { ...joint, depth: joint.front }) === "spring") {
    const body = viewer.pickBodyHit(x, y);
    return { cord: null, spring: null, joint, body: joint.body, chooses: { kind: "body", index: joint.body }, hit: body };
  }
  const jointSpring = viewer.pickJointSpring(x, y);
  if (jointSpring) {
    const front = { ...jointSpring, depth: jointSpring.front };
    if (cordOrSpring(near, front) === "spring") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "joint_spring", index: jointSpring.jointSpring });
      return { cord: null, spring: null, jointSpring, body: null, chooses, hit: body };
    }
  }
  // a coupling (rung U.7): its pitch circles and lines are drawn over
  // everything (viewer.ts: a pitch circle lies inside its gear), so they
  // are picked first, in front of any cord, coil or body (`front`,
  // COUPLING_PICK_DEPTH), by the coil's rule against the cord under the
  // pointer (pick.ts cordOrSpring); a click chooses the coupling
  const coupling = viewer.pickCoupling(x, y);
  if (coupling) {
    const front = { ...coupling, depth: coupling.front };
    if (cordOrSpring(near, front) === "spring") {
      const body = viewer.pickBodyHit(x, y);
      const w = pickWinner(front, body);
      const chooses = clickChooses(w, null, body, { kind: "coupling", index: coupling.coupling });
      return { cord: null, spring: null, coupling, body: null, chooses, hit: body };
    }
  }
  const spring = viewer.pickSpring(x, y);
  if (spring && cordOrSpring(near, spring) === "spring") {
    // a spring (rung E.3): its ends fixed in its bodies, as a cord's are,
    // so the body it is buried in takes the pointer there (pick.ts)
    const body = viewer.pickBodyHit(x, y);
    const w = pickWinner(spring, body);
    const chooses = clickChooses(w, null, body, { kind: "spring", index: spring.spring });
    return w === "cord" ? { cord: null, spring, body: null, chooses, hit: body } : { cord: null, spring: null, body: body?.body ?? null, chooses, hit: body };
  }
  // a runner (rung K.8): its collar lies over its sleeve, so it is picked
  // before the tube and the cord's line on it, by the coil's rule against
  // another cord; then the body as a cord meets it.  A click chooses its
  // cord, as the tube's does
  const runner = viewer.pickRunner(x, y);
  const rOwn = runner ? S.runners[runner.runner] : undefined;
  if (runner && rOwn && (near?.cable === rOwn.cable_index || cordOrSpring(near, runner) === "spring")) {
    const body = viewer.pickBodyHit(x, y);
    const w = pickWinner(runner, body);
    const chooses = clickChooses(w, null, body, { kind: "cable", index: rOwn.cable_index });
    return w === "cord" ? { cord: null, spring: null, runner, body: null, chooses, hit: body } : { cord: null, spring: null, body: body?.body ?? null, chooses, hit: body };
  }
  // a twisted tube (rung J.6): picked as a spring's coil is, against the
  // cords by the same rule (pick.ts, cordOrSpring), except its own cord's
  // line, which lies on its wall (the tube is that cord drawn: it wins);
  // then the body as a cord meets it.  A click chooses its cord.
  const twist = viewer.pickTwist(x, y);
  const own = twist ? S.twists[twist.twist] : undefined;
  if (twist && own && (near?.cable === own.cable_index || cordOrSpring(near, twist) === "spring")) {
    const body = viewer.pickBodyHit(x, y);
    const w = pickWinner(twist, body);
    const chooses = clickChooses(w, null, body, { kind: "cable", index: own.cable_index });
    return w === "cord" ? { cord: null, spring: null, twist, body: null, chooses, hit: body } : { cord: null, spring: null, body: body?.body ?? null, chooses, hit: body };
  }
  const cord = near;
  // rung L.1: every cord meets the body the ray finds in front of it
  // (pick.ts: hidden behind a drawn surface by more than its radius, it is
  // that surface's).  1.7.1 cast no ray for a cord with no end on the
  // segment nearest the pointer (a wrap, a via, a cord drawn through its
  // points), which then won whatever was in front of it, so that its
  // hover cost the cord pick alone (the raycast is the pick's dear part
  // on a large run).  The hover and a click take this one pick; its cost
  // at r4's cord points is held under a frame's budget by features.spec.ts
  // (F-3's measure, extended at L.1)
  const body = viewer.pickBodyHit(x, y);
  const w = pickWinner(cord, body);
  const chooses = clickChooses(w, cord, body, cord ? { kind: "cable", index: cord.cable } : null);
  return w === "cord" ? { cord, spring: null, body: null, chooses, hit: body } : { cord: null, spring: null, body: body?.body ?? null, chooses, hit: body };
}

function setViewHover(i: number | null): void {
  if (S.viewHover === i) return;
  S.viewHover = i;
  markBodies();
}

function updateTooltip(): void {
  const tip = $("tooltip");
  if (!mouse || !S.run) {
    tip.hidden = true;
    setViewHover(null);
    setSpringViewHover(null);
    setCouplingViewHover(null);
    setPinViewHover(null);
    setJointSpringViewHover(null);
    setContactViewHover(null);
    setLawViewHover(null);
    setForceViewHover(null);
    setStopViewHover(null);
    setLoadViewHover(null);
    return;
  }
  if (S.ruler.mode !== "off") {
    setSpringViewHover(null);
    setCouplingViewHover(null);
    setPinViewHover(null);
    setJointSpringViewHover(null);
    setContactViewHover(null);
    setLawViewHover(null);
    setForceViewHover(null);
    setStopViewHover(null);
    setLoadViewHover(null);
    rulerHover();
    return;
  }
  const { cord: hit, spring, twist, runner, coupling, loopPin, screw, jointSpring, contact, law, force, stop, load, body } = pickAt(mouse.x, mouse.y);
  setViewHover(body);
  // the spring under the pointer marks its row too (rung F.5)
  setSpringViewHover(spring ? spring.spring : null);
  // and a coupling its own (rung U.7)
  setCouplingViewHover(coupling ? coupling.coupling : null);
  // and a pin or slot its own (rung W.7)
  setPinViewHover(loopPin ? loopPin.pin : null);
  // and a joint spring its own (rung X.7)
  setJointSpringViewHover(jointSpring ? jointSpring.jointSpring : null);
  // and a contact its own (rung Y.8)
  setContactViewHover(contact ? contact.contact : null);
  // and a law its own (rung Z.7)
  setLawViewHover(law ? law.law : null);
  // and a force law its own (rung AD.7)
  setForceViewHover(force ? force.force : null);
  // and a stop its own (rung AH.1)
  setStopViewHover(stop ? stop.stop : null);
  // and a load its own (rung AN.11)
  setLoadViewHover(load ? load.load : null);
  const lo = load ? S.loads[load.load] : undefined;
  if (load && lo) {
    // a load (rung AN.11): its body and point, its force at the frame shown
    // (the scene's table, as the solver reads it) and its arrow's share of
    // the run's largest load (loads.ts loadTip); its colour's words
    const t = loadTip(lo, viewer.current ? viewer.current.t : 0, S.loadPeak, loadFmt);
    const colour = `colour ${viewer.loadColour(load.load)} ${lo.color ? "from the scene" : "the loads'"}`;
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colour].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const sto = stop ? S.stops[stop.stop] : undefined;
  if (stop && sto) {
    // a stop (rung AH.1): its bodies and faces, its state and stop_force at
    // the frame shown (stop.ts stopTip), the run's joints series; its
    // colour's words
    const t = stopTip(sto, stopForceAt(stop.stop, viewer.current), stopFmt);
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colourWords(useOf("stops", stop.stop))].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const fo = force ? S.forces[force.force] : undefined;
  if (force && fo) {
    // a force law (rung AD.7): its law and ends, its state, force and
    // length at the frame shown (forcelaw.ts forceTip), the run's series;
    // its colour's words
    const t = forceTip(fo, forceReadingAt(force.force, viewer.current), forceFmt, sizesLine("force_law", force.force));
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colourWords(useOf("forces", force.force))].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const lw = law ? S.laws[law.law] : undefined;
  if (law && lw) {
    // a law (rung Z.7): what it bounds and its mu, its state and force,
    // gap, friction and body_a's place in its table at the frame shown
    // (law.ts lawTip), the run's series; its colour's words
    const t = lawTip(lw, lawReadingAt(law.law, viewer.current), lawKinds(lw), { force: fmtForce, torque: fmtTorque }, sizesLine("law", law.law));
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colourWords(useOf("laws", law.law))].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const ct = contact ? S.contacts[contact.contact] : undefined;
  if (contact && ct) {
    // a contact (rung Y.8): its pair and mu, its state, normal force,
    // friction and gap at the frame shown (contact.ts contactTip), the
    // run's series; its colour's words; its patches outlined (markContacts)
    const t = contactTip(ct, contactReadingAt(contact.contact, viewer.current), { force: fmtForce, length: (m) => fmtLength(m) }, sizesLine("contact", contact.contact));
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colourWords(useOf("contacts", contact.contact))].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const sc = screw ? S.screws[screw.screw] : undefined;
  const js = jointSpring ? S.jointSprings[jointSpring.jointSpring] : undefined;
  if ((screw && sc) || (jointSpring && js)) {
    // a screw (rung X.7): its pitch, hand and axis, its turn and friction
    // torque at the frame shown (screw.ts screwTip), its body's colour; a
    // joint spring: its joint, stiffness and rest, its moment and its
    // joint's coordinate (jointspring.ts jointSpringTip), its colour's
    // words; the run's series
    const t = sc
      ? screwTip(sc, screwReadingAt(sc, viewer.current).turn, screwReadingAt(sc, viewer.current).torque, { length: (m) => fmtLength(m), torque: fmtTorque })
      : jointSpringTip(js!, jointSpringReadingAt(jointSpring!.jointSpring, viewer.current).moment, jointSpringReadingAt(jointSpring!.jointSpring, viewer.current).q, { force: fmtForce, torque: fmtTorque });
    // rung AN.9: a joint spring's form and its sizes, each the scene's or the rule's
    const jz = sc ? null : viewer.jointSpringFormSize(jointSpring!.jointSpring);
    if (jz) t.lines.push(...formLines(jz, (m) => fmtLength(m)));
    const words = sc ? colourWords(bodyUse(sc.index)) : colourWords(useOf("springs", S.springs.length + jointSpring!.jointSpring));
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, words].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const lp = loopPin ? S.pins[loopPin.pin] : undefined;
  if (loopPin && lp) {
    // a pin or slot (rung W.7): what it joins and its axis, its
    // reaction's size and components at the frame shown (pin.ts pinTip),
    // the run's series; its colour's words
    const r = pinReadingAt(loopPin.pin, viewer.current);
    const t = pinTip(lp, r.components, r.normals, fmtForce, (m) => fmtLength(m), sizesLine("pin", loopPin.pin));
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colourWords(useOf("pins", loopPin.pin))].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const cp = coupling ? S.couplings[coupling.coupling] : undefined;
  if (coupling && cp) {
    // a coupling (rung U.7): its bodies, ratio and efficiency, what it
    // carries at the frame shown and its band state (coupling.ts), the
    // run's series; the radii drawn and whose; its colour's words
    const pi = couplingPlotIndex(coupling.coupling);
    const fc = pi !== null ? viewer.current?.couplings : undefined;
    const at = fc && pi !== null ? { force: fc.force[pi.index] ?? null, d: fc.d[pi.index] ?? null } : null;
    const t = couplingTip(cp, at, { length: (m) => fmtLength(m), force: fmtForce, torque: fmtTorque, d: fmtCouplingD(cp, (m) => fmtLength(m)) }, viewer.couplingRadiiOf(coupling.coupling), viewer.couplingCrossedOf(coupling.coupling), sizesLine("coupling", coupling.coupling));
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colourWords(useOf("couplings", coupling.coupling))].map(esc).join("<br>")}`;
    tip.hidden = false;
    const pos = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${pos.left}px`;
    tip.style.top = `${pos.top}px`;
    return;
  }
  const sp = spring ? S.springs[spring.spring] : undefined;
  if (spring && sp) {
    // a spring (rung E.3): its name, k and length now, and its elastic
    // force where its rest length is known (spring.ts)
    // rung AN.9: the coil's sizes for a coil, the form's for any other form
    const z = viewer.springFormSize(spring.spring);
    const t = springTip(sp, spring.length, (m) => fmtLength(m), formatNewtons, !z || z.form === "helical" ? viewer.springSize(spring.spring) : null, viewer.thickness);
    // the width control's factor beside the form's sizes it scales (AN.9's verifier's note 4)
    if (z) t.lines.push(...formLines(z, (m) => fmtLength(m), viewer.thickness));
    // its colour where it names the kind (rung F.9)
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, colourWords(useOf("springs", spring.spring))].map(esc).join("<br>")}`;
    tip.hidden = false;
    const at = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${at.left}px`;
    tip.style.top = `${at.top}px`;
    return;
  }
  const rn = runner ? viewer.runnerNow(runner.runner) : null;
  if (runner && rn) {
    // a runner (rung K.8): its cord, its node, body and guide, its place
    // along the guide, its normal force and its friction (runner.ts), the
    // run's series at the frame shown (a scene alone: where it is laid)
    const series = S.store?.runnerNames ? S.store.runnerNames.indexOf(rn.info.name) : -1;
    const t = runnerTip(rn.info, viewer.current ? readingAt(viewer.current, series) : null, (m) => fmtLength(m), formatNewtons);
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${t.lines.map(esc).join("<br>")}`;
    tip.hidden = false;
    const at = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${at.left}px`;
    tip.style.top = `${at.top}px`;
    return;
  }
  const tw = twist ? viewer.twistNow(twist.twist) : null;
  if (tw) {
    // a twisted segment (rung J.6): its cord, its bodies, its stretch or
    // its slack, its twist and pitch (twist.ts), and its colour's words
    const t = twistTip(tw.info, tw.at, (m) => fmtLength(m));
    const words = tw.colour.source === "stretch" ? stretchWords(tw.info, tw.colour) : colourWords({ colour: tw.colour.colour, source: tw.colour.source });
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${[...t.lines, words].map(esc).join("<br>")}`;
    tip.hidden = false;
    const at = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${at.left}px`;
    tip.style.top = `${at.top}px`;
    return;
  }
  if (!hit && body !== null) {
    // a body: its name and kind (F-3, the fix for U-9 and U-20)
    const b = S.run.bodies[body]!;
    // rung AH.9: a body drawn as its shape names it
    const shape = drawnShape(b);
    const t = shape ? bodyTip(b.name, b.kind, false, shapeLine(shape)) : bodyTip(b.name, b.kind, !!b.mesh && "url" in b.mesh);
    // its joint's reaction at the frame shown (rung AA.7, the owner's
    // ruling 7 (a)), where the run wrote it: nothing otherwise
    const re = reactionLine(reactionAt(S.store?.reactionNames ?? null, b.name, viewer.current?.reactions), { force: fmtForce, torque: fmtTorque }, reactionScale());
    // rung AC.9: a body of several coordinates hovered with each one, its
    // rate and its drive at the frame shown (coords.ts coordLines)
    const joint = jointOf(b);
    const cl = joint ? coordLines(joint, coordReadingsAt(b.name, joint, S.frame), S.run.kind !== "trajectory") : [];
    // rung AH.5: its sheaves' and drums' display fields, where the scene
    // gives them (glyphs.ts glyphWords)
    const gw = glyphWords(S.glyphs, body, S.run.cables.map((c) => c.name), (m) => fmtLength(m));
    tip.innerHTML = `<strong>${esc(t.name)}</strong><br>${esc(t.detail)}${cl.map((l) => `<br>${esc(l)}`).join("")}${gw.map((l) => `<br>${esc(l)}`).join("")}${re ? `<br>${esc(re)}` : ""}<br>${esc(colourWords(bodyUse(body)))}`;
    tip.hidden = false;
    const at = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
    tip.style.left = `${at.left}px`;
    tip.style.top = `${at.top}px`;
    return;
  }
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
    ? `${name}<br>stored: the model keeps no tension on the cable wound on a drum`
    : T === null
      ? `${name}<br>route as laid`
      : `${name}: ${viewer.tensionScale.isSlack(T) ? "slack" : formatNewtons(T)}<br>the largest along this cable now: ${formatNewtons(peakNow)}`;
  // what the model has there that the line does not draw: a fillet's
  // corner, a wrap come off (rope.ts undrawnNote, rung M.4a)
  const note = undrawnNote(hit.place, (m) => fmtLength(m));
  if (note) tip.innerHTML += `<br>${esc(note)}`;
  // coils over each other under the pointer (a capstan's wrap): which one
  // it read (pick.ts chooseSegment, rung M.3)
  if (hit.under > 1) tip.innerHTML += `<br>the front one of ${hit.under} under the pointer`;
  // a turn on a drum: a click chooses the drum (pick.ts, clickChooses)
  if (hit.drum !== null) tip.innerHTML += `<br>click: chooses ${esc(S.run.bodies[hit.drum]?.name ?? "the drum")}`;
  // rung AH.6: a band at the scene's width says so
  const band = bandWords(decodeDisplay("cable", S.run.cables[hit.cable] ?? {}).width, (m) => fmtLength(m));
  if (band) tip.innerHTML += `<br>${esc(band)}`;
  // its colour (rung F.9): by its tension, or the scene's
  tip.innerHTML += `<br>${esc(colourWords(useOf("cables", hit.cable)))}`;
  // the width control (rung F.7): said whenever the cord is drawn wider
  // than it is
  if (viewer.thickness !== 1) tip.innerHTML += `<br>${esc(widthLabel(viewer.thickness))}`;
  tip.hidden = false;
  const at = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
  tip.style.left = `${at.left}px`;
  tip.style.top = `${at.top}px`;
}

/** What a tap's tooltip keeps off (rung N.7): the info panel, whose
 *  read-out a tip covered at 390 px (N.6's second pass).  A mouse's tip
 *  follows the pointer and is not moved. */
function tipAvoid(): Box | null {
  if (!tapped) return null;
  return boxOf($("info"));
}

/** An element's box on the page, or null when it is not shown. */
function boxOf(el: HTMLElement): Box | null {
  if (el.hidden || getComputedStyle(el).display === "none") return null;
  const r = el.getBoundingClientRect();
  return r.width && r.height ? { x: r.left, y: r.top, w: r.width, h: r.height } : null;
}

const canvas = viewer.renderer.domElement;
// The 3-D view takes the keyboard's focus (U-4): Tab reaches it, its keys
// move the camera (keys.ts)
canvas.tabIndex = 0;
canvas.setAttribute("aria-label", "3-D view: arrows orbit, Shift and arrows pan, + and - zoom; Space plays");
// ... but only Tab: a mouse press on the view does not focus it, and
// takes the focus off any control, as before the canvas was focusable.
// Otherwise a click to orbit with the mouse would turn the arrows from
// stepping the frame (app.spec.ts, "events on the timeline", and the
// habit of N.1's users) to orbiting, unseen.  The gate caught it.
canvas.addEventListener("mousedown", (ev) => {
  ev.preventDefault(); // the default action is the focus
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
});
let hoverQueued = false;
function queueTooltip(): void {
  if (hoverQueued) return;
  hoverQueued = true;
  requestAnimationFrame(() => {
    hoverQueued = false;
    updateTooltip();
  });
}
canvas.addEventListener("pointermove", (ev) => {
  if (ev.pointerType === "touch") return; // a drag on a touch screen orbits
  mouse = { x: ev.clientX, y: ev.clientY };
  tapped = false;
  queueTooltip();
});
canvas.addEventListener("pointerleave", (ev) => {
  if (ev.pointerType === "touch" || tapped) return;
  mouse = null;
  updateTooltip();
});
// a tap (a touch that did not move): the tooltip for the cord under it
let touchStart: { x: number; y: number; t: number } | null = null;
// a mouse press, to tell a click (it chooses the body under it: F-3) from
// a drag (an orbit, which chooses nothing)
let pressStart: { x: number; y: number } | null = null;
// rung B.3: the clicks and taps on the view, to tell a double one
// (keys.ts, DoubleClick): it fixes the point the view turns about.  A
// drag or a press of another button between two clicks makes the next a
// first click (attempt 1's note 7).
const doubleClick = new DoubleClick();
// rung F.8: the selection before the last single click or tap, given back
// when that click turns out to be the first of a double one
let beforeClick: Selection | null = null;
canvas.addEventListener("pointerdown", (ev) => {
  touchStart = ev.pointerType === "touch" ? { x: ev.clientX, y: ev.clientY, t: performance.now() } : null;
  pressStart = ev.pointerType !== "touch" && ev.button === 0 ? { x: ev.clientX, y: ev.clientY } : null;
  if (ev.pointerType !== "touch" && ev.button !== 0) doubleClick.cancel();
});
/** A click or a tap on the view at (x, y): true if it was the second of a
 *  double one, and the pivot was fixed there (viewer.ts, fixPivotAt). */
function pivotPress(x: number, y: number, t: number): boolean {
  // `t` the event's own time (its timeStamp, performance.now()'s clock),
  // not the time its handler runs (rung F.8): a person's two clicks are
  // as far apart as they made them, however long the first one's choice
  // (the read-out opened, the body's box built) held the page.  Rung F.8's
  // record: view.spec.ts 13's double tap failed once under the loaded e2e
  // batch, not in four runs alone; with the CPU throttled 40 times, 1.6.0's
  // app read 4 double taps of 25 as single ones, this one 2 of 10, each
  // mostly a run's first
  if (!doubleClick.click(x, y, t)) return false;
  viewer.fixPivotAt(x, y);
  return true;
}
/** A click or a tap on the view at (x, y), the pointer `moved` px between
 *  press and release: the selection after it is selection.ts's
 *  (clickSelection), and this does what goes with it: a drag makes the
 *  next click a first one, the ruler takes its point, the second of a
 *  double one fixes the pivot (pivotPress).  Rung L.2: a click or a tap
 *  on the background lets the selection go, as Escape does; until then it
 *  changed nothing.  What it was: "drag", "ruler", "double" or "single". */
function clickView(x: number, y: number, t: number, moved: number, pointer: PopupPointer): "drag" | "ruler" | "double" | "single" {
  const ruler = S.ruler.mode !== "off";
  const still = moved <= TAP_PIXELS;
  if (!still) doubleClick.cancel();
  // the ruler on: a click picks its point, and chooses nothing
  else if (ruler) rulerClick(x, y);
  // the second click of a double one fixes the pivot and selects nothing:
  // what the first click did is given back (rung F.8)
  const double = still && !ruler && pivotPress(x, y, t);
  // a click on a body, a cord or a spring (a turn wound on a drum: the
  // drum) chooses it, a click on the one chosen lets it go (rung F.8), and
  // one on the background lets go (rung L.2)
  const single = still && !ruler && !double;
  const picked = single ? pickAt(x, y) : null;
  const chooses = picked?.chooses ?? null;
  const cur = S.selection;
  const next = clickSelection(cur, beforeClick, { moved, ruler, double, chooses });
  // rung L.3: the popup beside the point the click met on the part, kept in
  // its frame so it follows it; a turn wound on a drum chooses the drum
  // where the ray met no part of it, and the popup goes to its box
  const hit = picked?.hit;
  const local = next?.kind === "body" && hit && hit.body === next.index ? viewer.bodyLocal(next.index, hit.world) : null;
  // rung L.4: a cable or a spring clicked, the popup beside its point
  // nearest the click, kept as the fraction along its drawn points so it
  // follows the cord (popup.ts nearestOnLine, alongLine)
  const along = next && next.kind !== "body" ? nearestOnLine(lineAnchor(next.kind, next.index), { x, y }) : null;
  const anchor: PopupAnchor = local ? { kind: "point", local } : along ? { kind: "along", f: along.f } : { kind: "box" };
  if (double) choose(next, "kept");
  else if (!sameSelection(next, cur)) choose(next, "chosen", anchor, pointer);
  if (single) beforeClick = cur;
  return !still ? "drag" : ruler ? "ruler" : double ? "double" : "single";
}
canvas.addEventListener("pointerup", (ev) => {
  if (ev.pointerType !== "touch") {
    const p = pressStart;
    pressStart = null;
    if (!p) return;
    clickView(ev.clientX, ev.clientY, ev.timeStamp, Math.hypot(ev.clientX - p.x, ev.clientY - p.y), "mouse");
    return;
  }
  if (!touchStart) return;
  const moved = Math.hypot(ev.clientX - touchStart.x, ev.clientY - touchStart.y);
  touchStart = null;
  const what = clickView(ev.clientX, ev.clientY, ev.timeStamp, moved, "touch");
  if (what === "drag") {
    // an orbit or a pinch: the tooltip of the last tap goes, and the next
    // tap is a first one
    mouse = null;
    tapped = false;
    updateTooltip();
  } else if (what === "single") {
    // a tap shows the tooltip for what is under it (F-3, U-6), placed
    // after the choice, clear of the read-out it opens or closes (rung
    // N.7; at 360-390 px it lay over the read-out)
    mouse = { x: ev.clientX, y: ev.clientY };
    tapped = true;
    updateTooltip();
  }
});
// a press anywhere but the 3-D view lets a tap's tooltip go (layout.ts,
// tapTipStays): seen on a phone, it stayed over the model after a tap on
// the timeline.  In the capture phase, before the track or a panel's own
// handler, so a tip is never left over what the press brings up.
document.addEventListener(
  "pointerdown",
  (ev) => {
    if (!tapped || tapTipStays(tapped, ev.target === canvas)) return;
    mouse = null;
    tapped = false;
    updateTooltip();
  },
  true,
);
// the camera moved under a still pointer (B-5: the wheel, a drag's
// damping, a key): picked again there, so the tooltip is never stale; and
// the view kept for a reload (rung M.2)
viewer.onCameraChange = () => {
  queueTooltip();
  saveMemory();
};

// ---- the ruler (rung M.2, ruler.ts) -------------------------------------------

/** What the pointer at (x, y) would pick: the nearest body frame or cord
 *  point within SNAP_PX on screen, else the body surface under it. */
function rulerSnap(x: number, y: number): Snap | null {
  const cands: Candidate[] = viewer.rulerCandidates().map((c) => ({ ...c, ...viewer.toClient(...c.world) }));
  const hit = viewer.pickBodyHit(x, y);
  const surface: Snap | null = hit ? { kind: "surface", world: hit.world, body: hit.body, label: `the surface of ${S.run?.bodies[hit.body]?.name ?? "a body"}` } : null;
  return snap(x, y, cands, surface);
}

function rulerClick(x: number, y: number): void {
  const p = rulerSnap(x, y);
  if (!p) return;
  setRuler(addPoint(S.ruler, p));
}

/** The point a click would pick shown, and named in the tooltip. */
function rulerHover(): void {
  const tip = $("tooltip");
  const p = mouse ? rulerSnap(mouse.x, mouse.y) : null;
  viewer.setRulerHover(p ? p.world : null);
  setViewHover(null);
  if (!p || !mouse) {
    tip.hidden = true;
    return;
  }
  tip.innerHTML = `<strong>${esc(p.label)}</strong><br>${esc(p.world.map((v) => fmtLength(v)).join(", "))}`;
  tip.hidden = false;
  const at = placeTip(mouse.x, mouse.y, tip.offsetWidth, tip.offsetHeight, window.innerWidth, window.innerHeight, 14, tipAvoid());
  tip.style.left = `${at.left}px`;
  tip.style.top = `${at.top}px`;
}

/** The ruler as `r` says: its points drawn, its buttons and words. */
function setRuler(r: Ruler): void {
  S.ruler = r;
  viewer.setRuler(r.points.map((p) => ({ world: p.world, body: p.body })));
  if (r.mode === "off") viewer.setRulerHover(null);
  $("rulerDistance").setAttribute("aria-pressed", String(r.mode === "distance"));
  $("rulerAngle").setAttribute("aria-pressed", String(r.mode === "angle"));
  $<HTMLButtonElement>("rulerClear").disabled = r.points.length === 0;
  canvas.classList.toggle("measuring", r.mode !== "off");
  renderRuler();
  updateTooltip();
}

/** The ruler's words, in the settings' units, where its points are now. */
function renderRuler(): void {
  const t = rulerText(S.ruler, viewer.rulerWorld(), (m) => fmtLength(m), (d) => d.toFixed(Math.max(1, Number(settings.lengthDigits))));
  const reading = $("rulerReading");
  if (reading.textContent !== t.reading) reading.textContent = t.reading;
  reading.title = t.title;
  const prompt = $("rulerPrompt");
  if (prompt.textContent !== t.prompt) prompt.textContent = t.prompt;
  placeRulerLabel(t.reading, t.title);
}

/** The reading beside the measure's last point in the view. */
function placeRulerLabel(reading: string, title: string): void {
  const label = $("rulerLabel");
  const at = viewer.rulerWorld();
  const last = at[at.length - 1];
  if (!reading || !last) {
    label.hidden = true;
    return;
  }
  const c = viewer.toClient(...last);
  const hud = $("hud").getBoundingClientRect();
  if (label.textContent !== reading) label.textContent = reading;
  label.title = title;
  label.hidden = false;
  // beside the point and kept in the view, off the tooltip (layout.ts
  // placeTip, in the view's own pixels; rung M.3, M.2's verifier: a point
  // near the edge put its reading off the screen)
  const tip = boxOf($("tooltip"));
  const avoid = tip ? { x: tip.x - hud.left, y: tip.y - hud.top, w: tip.w, h: tip.h } : null;
  const place = placeTip(c.x - hud.left, c.y - hud.top, label.offsetWidth, label.offsetHeight, hud.width, hud.height, 10, avoid);
  label.style.left = `${Math.round(place.left)}px`;
  label.style.top = `${Math.round(place.top)}px`;
}

function rulerMode(m: Exclude<RulerMode, "off">): void {
  setRuler(setMode(S.ruler, m));
}

// ---- export (rung M.3, export.ts) ---------------------------------------------------

/** The export section's menus and words for the run and the window as
 *  they are: the picture's sizes the GPU can draw, the tables there are
 *  (the plotted quantity's only while one is plotted), how many frames
 *  the table would hold.  Only while the section is shown. */
function fillExport(): void {
  if ($("exportBox").hidden) return;
  const scaleSel = $<HTMLSelectElement>("imageScale");
  const { w, h } = viewer.viewSize;
  const ks = imageScales(w, h, viewer.maxImageSide);
  const key = ks.map((k) => scaleLabel(k, w, h)).join("|");
  if (scaleSel.dataset.key !== key) {
    const was = scaleSel.value;
    scaleSel.dataset.key = key;
    scaleSel.innerHTML = "";
    for (const k of ks) {
      const o = document.createElement("option");
      o.value = String(k);
      o.textContent = scaleLabel(k, w, h);
      scaleSel.appendChild(o);
    }
    if (ks.map(String).includes(was)) scaleSel.value = was;
  }
  scaleSel.title = `the picture's size: ${scaleSel.selectedOptions[0]?.textContent ?? "-"}`;
  scaleSel.disabled = !ks.length || !S.run;
  $<HTMLButtonElement>("saveImage").disabled = !ks.length || !S.run;
  const what = $<HTMLSelectElement>("tableWhat");
  const plotOpt = what.options[0]!;
  plotOpt.disabled = S.plot === null;
  plotOpt.textContent = S.plot === null ? "the plotted quantity (none plotted)" : "the plotted quantity";
  if (S.plot === null && what.value === "plot") what.value = "readout";
  // the read-out table carries the cable or spring selected (rung F.8)
  const named = selectedName();
  const readOpt = what.options[1]!;
  const readText = S.selection && S.selection.kind !== "body" && named ? `every body's read-out and ${named}'s` : "every body's read-out";
  if (readOpt.textContent !== readText) readOpt.textContent = readText;
  const cols = tableColumnsNow(what.value as TableKind);
  const ax = S.axis;
  const st = S.store;
  const note = !ax || !st ? "a scene alone: no frames" : !cols.length ? "no column: nothing moves on a joint" : st.complete ? tableSize(ax.frames, tableHeader(cols, ax.t1 - ax.t0, units())) : `${st.loaded} of ${ax.frames} frames loaded`;
  $("tableNote").textContent = note;
  $("tableNote").title = st && ax && !st.complete ? "a frame not loaded yet is an empty cell" : "";
  $<HTMLButtonElement>("saveTable").disabled = !ax || !st || !cols.length;
}

/** The table's columns for the run open (export.ts tableColumns). */
function tableColumnsNow(kind: TableKind): ReturnType<typeof tableColumns> {
  const run = S.run;
  if (!run || run.kind !== "trajectory") return [];
  const bodies = jointBodies();
  // each column's element's scene colour named after it (rung F.9); a
  // spring's by its name in the series (the plot's order, not the column's)
  const colourOf = (q: Quantity): string | null => {
    if (q.kind === "tension") return decodeColor(run.cables[q.cable]?.color);
    if (q.kind === "spring_force" || q.kind === "spring_length") {
      const name = S.store?.springsMeta?.names[q.spring];
      return decodeColor(S.springs.find((sp) => sp.name === name)?.color);
    }
    // rung X.7: a screw's is its body's; a joint spring's its own
    if (q.kind === "screw_turn" || q.kind === "screw_torque") {
      const sc = S.screws.find((x) => x.name === S.store?.screwNames?.[q.screw]);
      return sc ? decodeColor(run.bodies[sc.index]?.color) : null;
    }
    if (q.kind === "joint_spring_moment" || q.kind === "joint_spring_q") return S.jointSprings.find((x) => x.name === S.store?.jointSpringNames?.[q.spring])?.color ?? null;
    // a stop's is no element's; a coupling's the scene gives none (rung U.7)
    // nor a pin's (rung W.7)
    // a load's is its own (the scene's `color`, else the loads' colour)
    if (q.kind === "load") return viewer.loadColour(q.load);
    if (q.kind === "stop" || q.kind === "coupling_force" || q.kind === "coupling_d" || q.kind === "coupling_loss" || q.kind === "pin_reaction" || q.kind === "slot_reaction") return null;
    // nor a contact's (rung Y.8)
    if (q.kind === "contact_normal" || q.kind === "contact_friction" || q.kind === "contact_gap") return null;
    // nor a law's (rung Z.7)
    if (q.kind === "law_force" || q.kind === "law_gap" || q.kind === "law_friction") return null;
    // nor a force law's (rung AD.7: its kind's colour is the server's, not
    // the scene's)
    if (q.kind === "force_law_force" || q.kind === "force_law_length") return null;
    // a joint reaction is its body's (rung AA.7), named by the series
    if (q.kind === "reaction_force" || q.kind === "reaction_moment") return decodeColor(run.bodies.find((b) => b.name === S.store?.reactionNames?.[q.reaction])?.color);
    // a twisted segment's is its cord's (rung J.7: it has none of its own)
    if (q.kind === "twist_angle" || q.kind === "twist_length") return decodeColor(S.twists.find((t) => t.name === S.store?.twistNames?.[q.twist])?.color);
    // a runner's is its cord's too (rung K.8)
    if (q.kind === "runner_z" || q.kind === "runner_friction" || q.kind === "runner_normal") {
      const r = S.runners.find((x) => x.name === S.store?.runnerNames?.[q.runner]);
      return r ? decodeColor(run.cables[r.cable_index]?.color) : null;
    }
    return decodeColor(run.bodies[q.body]?.color);
  };
  return tableColumns(kind, quantityOptions(bodies, run.cables, S.store?.jointsMeta ?? null, S.store?.springsMeta ?? null, plotTwists(), plotRunners(), plotCouplings(), plotPins(), plotScrewParts(), plotContacts(), plotLaws(), plotReactions(), S.store?.coordsBodies ?? null, plotForces(), S.loads), S.plot ? quantityKey(S.plot) : null, bodies, units(), selectionQuantities(S.selection, springPlotIndex, twistPlotIndices, runnerPlotIndices, couplingPlotIndex, pinPlotIndex, jointSpringPlotIndex, contactPlotIndex, lawPlotIndex, forcePlotIndex, stopPlotIndex, loadPlot), colourOf);
}

/** The table as text and its file's name, or null when it has no
 *  column. */
function tableNow(kind: TableKind): { name: string; text: string } | null {
  const run = S.run;
  const ax = S.axis;
  const st = S.store;
  const cols = tableColumnsNow(kind);
  if (!run || !ax || !st || !cols.length) return null;
  const bodies = jointBodies();
  const text = tableCsv(cols, ax.frames, (k) => ax.time(k), ax.t1 - ax.t0, units(), (c, k) => valueAt(c.quantity, k, ax.frames, (j) => st.plotFrame(j), (j) => ax.time(j), bodies, st.jointsMeta));
  const opts = quantityOptions(bodies, run.cables, st.jointsMeta ?? null, st.springsMeta, plotTwists(), plotRunners(), plotCouplings(), plotPins(), plotScrewParts(), plotContacts(), plotLaws(), plotReactions(), S.store?.coordsBodies ?? null, plotForces(), S.loads);
  const plotted = S.plot ? (opts.find((o) => o.key === quantityKey(S.plot!)) ?? null) : null;
  return { name: tableName(run.name, kind, plotted), text };
}

/** The picture of the view (with the panels over it, if asked) and its
 *  file's name, or null when the GPU could not draw it at that size. */
async function imageNow(scale: number, panels: boolean): Promise<{ name: string; canvas: HTMLCanvasElement } | null> {
  const run = S.run;
  if (!run) return null;
  const pic = viewer.snapshot(scale);
  if (!pic) return null;
  const ctx = pic.getContext("2d");
  if (panels && ctx) {
    // what lies over the view: the corner axes, the ruler's reading, the
    // dock (the info card and read-out, the plot, the event's line)
    const roots = ["triad", "rulerLabel", "dock"].map((id) => $(id));
    await paintPanels(ctx, $("view").getBoundingClientRect(), scale, roots);
  }
  return { name: imageName(run.name, S.frame, scale), canvas: pic };
}

/** A file given to the browser to save. */
function download(blob: Blob, name: string): void {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

function exportNote(text: string, error = false): void {
  const el = $("exportNote");
  el.textContent = text;
  el.classList.toggle("error-text", error);
}

async function saveImage(): Promise<void> {
  const k = Number($<HTMLSelectElement>("imageScale").value) || 1;
  const pic = await imageNow(k, $<HTMLInputElement>("imagePanels").checked);
  if (!pic) {
    exportNote("The picture could not be made at this size (the GPU gave no buffer that large): choose a smaller one.", true);
    return;
  }
  const blob = await new Promise<Blob | null>((res) => pic.canvas.toBlob(res, "image/png"));
  if (!blob) {
    exportNote("The browser could not encode the picture.", true);
    return;
  }
  download(blob, pic.name);
  exportNote(`Saved ${pic.name}, ${pic.canvas.width} x ${pic.canvas.height} px.`);
}

function saveTable(): void {
  const t = tableNow($<HTMLSelectElement>("tableWhat").value as TableKind);
  if (!t) return;
  download(new Blob([t.text], { type: "text/csv" }), t.name);
  exportNote(`Saved ${t.name}.`);
}

function setupExport(): void {
  const toggle = $("exportToggle");
  toggle.addEventListener("click", () => {
    const box = $("exportBox");
    box.hidden = !box.hidden;
    toggle.setAttribute("aria-pressed", String(!box.hidden));
    fillExport();
    queueFitEvents(); // the events list has less room with the section shown
  });
  $("imageScale").addEventListener("change", fillExport);
  $("tableWhat").addEventListener("change", fillExport);
  $("saveImage").addEventListener("click", () => void saveImage());
  $("saveTable").addEventListener("click", saveTable);
  $("loop").addEventListener("click", () => setLoop(!S.loop));
  $("pin").addEventListener("click", () => setPin(togglePin(S.pin, S.frame)));
  $("eventFrame").addEventListener("click", () => frameEvent());
  new ResizeObserver(fillExport).observe($("view"));
}

// ---- controls ------------------------------------------------------------

function renderUi(): void {
  // with no run open (its error page) the panels that describe one are
  // not shown (U-10: empty "Bodies" and "Cables" and a "No run" box)
  document.body.classList.toggle("no-run", S.run === null);
  renderTimeline();
  renderInfo();
}

function setupControls(): void {
  setupExport();
  const speed = $<HTMLSelectElement>("speed");
  SPEEDS.forEach((s, i) => {
    const o = document.createElement("option");
    o.value = String(i);
    o.textContent = s.label;
    o.title = s.words;
    speed.appendChild(o);
  });
  speed.addEventListener("change", () => {
    S.speed = Number(speed.value);
    speedTitle();
    if (S.axis) S.simTime = S.axis.time(S.frame);
  });
  $("first").addEventListener("click", () => step(-Infinity));
  $("last").addEventListener("click", () => step(Infinity));
  $("back").addEventListener("click", () => step(-1));
  $("fwd").addEventListener("click", () => step(1));
  $("play").addEventListener("click", () => (S.playing ? pause() : play()));
  // eased to (rung N.7, motion.ts) unless motion is reduced
  // the user's framings: what is owed paid first (framing.ts)
  $("home").addEventListener("click", () => {
    framing("asked");
    // the home view turns about the model's centre again, as a
    // double-click on empty space makes it (rung B.3, the ruling on
    // attempt 1)
    viewer.resetPivot();
    viewer.home(true);
  });
  // F-4: the standard views
  $("viewX").addEventListener("click", () => {
    framing("asked");
    viewer.standardView(0, true);
  });
  $("viewY").addEventListener("click", () => {
    framing("asked");
    viewer.standardView(1, true);
  });
  $("viewZ").addEventListener("click", () => {
    framing("asked");
    viewer.standardView(2, true);
  });
  // rung M.2: the orthographic picture (Reset view and the standard views
  // keep it: they move the camera, not the projection)
  $<HTMLInputElement>("ortho").addEventListener("change", (e) => {
    viewer.setOrthographic((e.target as HTMLInputElement).checked);
    saveMemory();
  });
  // the ruler: a mode pressed again puts it away
  $("rulerDistance").addEventListener("click", () => rulerMode("distance"));
  $("rulerAngle").addEventListener("click", () => rulerMode("angle"));
  $("rulerClear").addEventListener("click", () => setRuler({ mode: S.ruler.mode, points: [] }));
  // F-1: the read-out let go
  $("readoutClear").addEventListener("click", () => choose(null));
  $("readoutHint").textContent = READOUT_HINT;
  // rung AH.6: the hint wraps within the width 1.22.0's took, so the card
  // keeps its width and the home view's free part (selection.ts
  // HINT_WIDTH_OF): measured unwrapped in a hidden copy at the hint's font
  {
    const hint = $("readoutHint");
    const cs = getComputedStyle(hint);
    const probe = document.createElement("span");
    probe.textContent = HINT_WIDTH_OF;
    probe.style.cssText = `position:absolute;visibility:hidden;white-space:nowrap;left:-9999px;top:0;font:${cs.font};letter-spacing:${cs.letterSpacing}`;
    document.body.appendChild(probe);
    const em = hintWidthEm(probe.getBoundingClientRect().width, parseFloat(cs.fontSize));
    probe.remove();
    if (em) hint.style.maxWidth = em;
  }
  setupPlot();
  $<HTMLSelectElement>("detail").addEventListener("change", (e) => {
    S.detail = Number((e.target as HTMLSelectElement).value);
    if (S.run) loadMeshes(S.run, S.generation);
  });
  $<HTMLInputElement>("edges").addEventListener("change", (e) => viewer.setEdges((e.target as HTMLInputElement).checked));
  // rung F.9: the cables by their tension or the scene's colours
  const byMenu = $<HTMLSelectElement>("cableColours");
  byMenu.title = CABLE_COLOURING_HELP;
  byMenu.addEventListener("change", () => setCableColouring(byMenu.value === "scene" ? "scene" : "tension"));

  setupSection();

  const thick = $<HTMLInputElement>("thickness");
  const th = (): void => {
    viewer.setThickness(Number(thick.value));
    // rung F.7: an explicit factor over the true size, said on the card
    // and in the tooltips whenever it is not 1x
    $("thicknessVal").textContent = widthLabel(thick.value);
    if (S.run) renderInfo();
  };
  thick.addEventListener("input", th);
  th();

  $("filesRefresh").addEventListener("click", () => void refreshList());

  // One handler for the page's keys; keys.ts says who takes each: the
  // focused control its own (B-2, U-5), the 3-D view's canvas the camera's
  // (U-4), anything else the timeline's.
  window.addEventListener("keydown", (ev) => {
    if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
    const t = ev.target instanceof HTMLElement ? ev.target : document.body;
    const owner = keyOwner(
      {
        tag: t.tagName, type: t instanceof HTMLInputElement ? t.type : "",
        inTree: !!t.closest("#tree"), editable: t.isContentEditable,
      },
      ev.key,
    );
    if (owner === "control") return;
    if (owner === "camera") {
      const m = cameraKey(ev.key, ev.shiftKey);
      if (!m) return;
      viewer.moveCamera(m);
      ev.preventDefault();
      return;
    }
    // the focused track takes a slider's keys as well (keys.ts)
    const a = timelineKey(ev.key, ev.shiftKey, t.id === "track" ? { page: pageStep(S.axis?.frames ?? 0) } : undefined);
    if (!a) return;
    if (a.kind === "toggle") S.playing ? pause() : play();
    else if (a.kind === "loop") {
      if (!S.axis) return;
      setLoop(!S.loop);
    } else if (a.kind === "pin") {
      if (!S.axis) return;
      setPin(togglePin(S.pin, S.frame));
    } else if (a.kind === "frameEvent") {
      if (!frameEvent()) return;
    } else step(a.frames);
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
  // spoken as the box writes it (section.ts offsetValueText; walk 4's
  // finding 5: the raw step "2e-15" was the slider's value)
  slider.setAttribute("aria-valuetext", offsetValueText(s.offset, units()));
  // the exact offset in the settings' length unit (mm by default)
  const box = $<HTMLInputElement>("clipOffsetMm");
  if (document.activeElement !== box) box.value = fmtLengthNumber(s.offset);
  $("clipOffsetUnit").textContent = units().length;
  box.setAttribute("aria-label", `Offset in ${units().length}`);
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
    // bounded to what there is to cut (B-6: 1e9 mm was taken as typed);
    // typed in the settings' length unit
    if (Number.isFinite(v)) {
      changeSection({ offset: clampOffset(v * lengthScale(), viewer.sectionRange()) });
      (e.target as HTMLInputElement).value = fmtLengthNumber(viewer.section.offset);
    } else syncSection();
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
  if (drew) renderTriad();
  // the ruler's reading follows its point on screen (and its body)
  if (drew && S.ruler.points.length) renderRuler();
  // the popup follows its anchor on the part (rung L.3, ruling 6 (a))
  if (popup && (drew || popupDirty)) placePopupNow();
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

// ---- the settings (rung N.7: settings.ts holds the list and the rules) --------

/** localStorage, or null where the browser refuses it (reading the
 *  property itself throws in a sandboxed frame). */
function browserStore(): Store | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

const FIELDS = settingFields(
  SPEEDS.map((x) => x.words),
  DETAIL_FRACTIONS.map(detailSettingLabel),
);
let settings: Settings = loadSettings(browserStore(), FIELDS);
/** Whether the settings could be kept (false: storage refused; they hold
 *  for the page's life).  Written back at once to find out, so the panel
 *  says so before anything is changed. */
let settingsKept = saveSettings(browserStore(), settings);
const systemDark = window.matchMedia("(prefers-color-scheme: dark)");
const systemReduce = window.matchMedia("(prefers-reduced-motion: reduce)");
/** The theme drawn now (resolved), and a tests' override for a screenshot
 *  of the other theme (not kept). */
let theme: "light" | "dark" = "dark";
let themeOverride: "light" | "dark" | null = null;

/** The settings applied: the page's theme, typeface, sizes and motion;
 *  the units every number is written in; the 3-D view's palette, grid and
 *  up.  `controls`: also the controls the settings give the defaults of
 *  (a change in the panel applies at once; at the start they are the
 *  controls' first values). */
function applySettings(controls: boolean): void {
  const html = document.documentElement;
  const addressTheme = readAddress(location.search).theme;
  theme = themeOverride ?? resolveTheme(settings.theme, addressTheme, systemDark.matches);
  html.dataset.theme = theme;
  html.dataset.font = settings.font;
  html.dataset.numbers = settings.numbers;
  html.style.setProperty("--text-scale", String(Number(settings.textSize) / 100));
  // the column's default and floor grow with the text (layout.ts,
  // columnWidth): a text size changed sizes it again, as the rows grew
  applyColumnWidth();
  const reduced = resolveReduced(settings.motion, systemReduce.matches);
  html.classList.toggle("reduce-motion", reduced);
  viewer.reducedMotion = reduced;
  viewer.setPalette(PALETTES[theme]);
  viewer.setGrid(settings.grid === "on");
  // the mouse's bindings (rung B.3): the buttons alone, never the camera
  viewer.setMouseScheme(settings.mouse);
  const up: Record<Settings["up"], [number, number, number] | null> = { gravity: null, z: [0, 0, 1], y: [0, 1, 0], x: [1, 0, 0] };
  // a new Up is the user's framing (the view made again along it)
  if (viewer.upChanges(up[settings.up])) framing("asked");
  viewer.setUp(up[settings.up]);
  setUnits({
    length: settings.lengthUnit, force: settings.forceUnit, time: settings.timeUnit,
    lengthDigits: Number(settings.lengthDigits), forceDigits: Number(settings.forceDigits), timeDigits: Number(settings.timeDigits),
  });
  // the grid's squares round in the length unit (rung M.2, grid.ts)
  viewer.setGridUnit(lengthScale());
  renderUpWarning();
  renderRuler();
  if (controls) {
    const thick = $<HTMLInputElement>("thickness");
    thick.value = settings.cordWidth;
    thick.dispatchEvent(new Event("input"));
    const edges = $<HTMLInputElement>("edges");
    edges.checked = settings.edges === "on";
    viewer.setEdges(edges.checked);
    setCableColouring(settings.cableColours);
  }
  // every number written again in the units now in force
  if (legendArgs) fillLegend(legendArgs.run, legendArgs.drums);
  refreshCableWords();
  paintSwatches(); // the theme's route grey and spring magenta (rung F.9)
  fillEvents();
  fillPlotOptions();
  renderPlot();
  renderReadout();
  renderTimeline();
  renderInfo();
  syncSection();
  files.redraw();
  triadKey = "";
  queueFree();
}

/** The theme alone drawn again (a tests' screenshot of the other theme:
 *  nothing else on the page is touched). */
function applyTheme(): void {
  theme = themeOverride ?? resolveTheme(settings.theme, readAddress(location.search).theme, systemDark.matches);
  document.documentElement.dataset.theme = theme;
  viewer.setPalette(PALETTES[theme]);
  if (legendArgs) fillLegend(legendArgs.run, legendArgs.drums);
  // the route's grey and the spring's magenta are the theme's (rung F.9)
  paintSwatches();
  refreshCableWords();
  triadKey = "";
  viewer.invalidate();
}

/** One setting changed (the panel, or a test as the panel does it): kept,
 *  applied, and the controls it gives the default of set to it. */
function setSetting(id: SettingId, value: string): void {
  if (!FIELDS.some((f) => f.id === id && f.options.some((o) => o.value === value))) return;
  settings = { ...settings, [id]: value };
  settingsKept = saveSettings(browserStore(), settings);
  applySettings(id === "cordWidth" || id === "edges" || id === "cableColours");
  // rung AH.7: the run open drawn again as "Parts drawn" now says, where
  // it is (the camera not touched)
  if (id === "partsDrawn") relayParts();
  // a default for the controls: the control set to it now as well
  if (id === "speed" && S.run) {
    S.speed = value === "fit" ? defaultSpeed(S.run.time.t1 - S.run.time.t0) : Number(value);
    $<HTMLSelectElement>("speed").value = String(S.speed);
    if (S.axis) S.simTime = S.axis.time(S.frame);
  }
  if (id === "detail" && Number(value) !== S.detail) {
    S.detail = Number(value);
    selectDetail(S.detail);
    if (S.run) loadMeshes(S.run, S.generation);
  }
  renderSettings();
}

/** The Settings view from the list, as VS Code's settings editor lays a
 *  setting (1a): by group, each its title and a reset beside it, what it
 *  does under them, then its menu. */
function buildSettings(): void {
  const body = $("settingsBody");
  body.textContent = "";
  let group = "";
  for (const f of FIELDS) {
    if (f.group !== group) {
      group = f.group;
      const h = document.createElement("h3");
      h.className = "group";
      h.textContent = group;
      body.appendChild(h);
    }
    const row = document.createElement("div");
    row.className = "setting";
    row.dataset.setting = f.id;
    const head = document.createElement("div");
    head.className = "setting-head";
    const label = document.createElement("label");
    label.htmlFor = `set-${f.id}`;
    label.textContent = f.label;
    const desc = document.createElement("div");
    desc.className = "setting-desc";
    desc.id = `set-${f.id}-desc`;
    desc.textContent = f.help;
    const sel = document.createElement("select");
    sel.id = `set-${f.id}`;
    sel.title = f.help;
    sel.setAttribute("aria-describedby", desc.id);
    sel.setAttribute("aria-label", settingName(f));
    for (const o of f.options) {
      const el = document.createElement("option");
      el.value = o.value;
      el.textContent = o.label;
      sel.appendChild(el);
    }
    sel.addEventListener("change", () => setSetting(f.id, sel.value));
    const reset = document.createElement("button");
    reset.className = "icon-button";
    reset.dataset.reset = f.id;
    reset.setAttribute("aria-label", `Reset ${f.label.toLowerCase()} to its default`);
    reset.title = `back to the default: ${f.options.find((o) => o.value === DEFAULT_SETTINGS[f.id])?.label ?? ""}`;
    reset.innerHTML = '<svg class="icon" aria-hidden="true"><use href="#i-reset"/></svg>';
    reset.addEventListener("click", () => {
      setSetting(f.id, DEFAULT_SETTINGS[f.id]);
      sel.focus();
    });
    head.append(label, reset);
    row.append(head, desc, sel);
    // Up's warning when the axis chosen is not gravity's (rung M.2)
    if (f.id === "up") {
      const w = document.createElement("div");
      w.id = "upWarning";
      w.className = "setting-desc";
      w.setAttribute("role", "note");
      w.hidden = true;
      row.append(w);
    }
    body.appendChild(row);
  }
}

/** Settings' Up warned beside its menu when the axis chosen is not the
 *  open run's gravity's (settings.ts, upWarning; walk 6: +Y up on a Z-up
 *  scene drew the mechanism on its side, with no word why). */
function renderUpWarning(): void {
  const el = document.getElementById("upWarning");
  if (!el) return;
  const w = upWarning(settings.up, S.run?.gravity ?? null);
  el.hidden = w === null;
  if (el.textContent !== (w ?? "")) el.textContent = w ?? "";
}

/** The panel's menus and resets as the settings are. */
function renderSettings(): void {
  for (const f of FIELDS) {
    const sel = document.getElementById(`set-${f.id}`) as HTMLSelectElement | null;
    if (sel) sel.value = settings[f.id];
    const reset = document.querySelector<HTMLButtonElement>(`[data-reset="${f.id}"]`);
    if (reset) reset.disabled = settings[f.id] === DEFAULT_SETTINGS[f.id];
    // VS Code's mark of a setting changed from its default
    document.querySelector(`.setting[data-setting="${f.id}"]`)?.classList.toggle("modified", settings[f.id] !== DEFAULT_SETTINGS[f.id]);
  }
  $<HTMLButtonElement>("settingsReset").disabled = FIELDS.every((f) => settings[f.id] === DEFAULT_SETTINGS[f.id]);
  $("settingsNote").hidden = settingsKept;
  // "System" names what it follows: in the VS Code pane, the editor
  const sys = document.querySelector<HTMLOptionElement>("#set-theme option[value=system]");
  if (sys) sys.textContent = readAddress(location.search).theme ? "As the editor" : "System";
}

/** A view's "more below" cue kept true as it scrolls, changes size or its
 *  content does (layout.ts, moreBelow; round 5).  `scroller` is the box
 *  that scrolls, `cue` the cue's host (the view's scrolling part). */
function watchMore(scroller: HTMLElement, content: HTMLElement, host: HTMLElement = scroller): void {
  const cue = host.querySelector<HTMLElement>(":scope > .scroll-more");
  if (!cue) return;
  const update = (): void => {
    const more = scroller.offsetParent !== null && moreBelow(scroller.scrollTop, scroller.clientHeight, scroller.scrollHeight);
    if (cue.hidden === more) cue.hidden = !more;
  };
  scroller.addEventListener("scroll", update, { passive: true });
  const ro = new ResizeObserver(update);
  ro.observe(scroller);
  ro.observe(content);
}

function setupSettings(): void {
  buildSettings();
  renderSettings();
  watchMore($("settings"), $("settingsBody"));
  watchMore($("components"), $("componentsBody"));
  watchMore($("controls"), $("controlsBody"));
  // the files: the tree scrolls under its filter (walk 6: at 360 px it
  // scrolled with no cue)
  watchMore($("tree"), $("tree"), $("files"));
  // rung AH.7: Components' Reset colours, every row its own colour again
  $("resetColours").addEventListener("click", () => resetColours());
  $("settingsReset").addEventListener("click", () => {
    const parts = settings.partsDrawn;
    settings = { ...DEFAULT_SETTINGS };
    settingsKept = saveSettings(browserStore(), settings);
    applySettings(true);
    if (S.run) {
      S.speed = defaultSpeed(S.run.time.t1 - S.run.time.t0);
      $<HTMLSelectElement>("speed").value = String(S.speed);
    }
    if (S.detail !== 0) {
      S.detail = 0;
      $<HTMLSelectElement>("detail").value = "0";
      if (S.run) loadMeshes(S.run, S.generation);
    }
    // rung AH.7: the parts drawn as the scene says again
    if (parts !== settings.partsDrawn) relayParts();
    renderSettings();
  });
  // the system's theme or motion changed: "System" follows it at once
  systemDark.addEventListener("change", () => applySettings(false));
  systemReduce.addEventListener("change", () => applySettings(false));
}

// ---- the view kept across a reload (rung M.2, viewmemory.ts) --------------------

/** The page's sessionStorage, or null where the browser refuses it. */
function sessionStore(): Storage | null {
  try {
    return window.sessionStorage;
  } catch {
    return null;
  }
}

/** Whether this page was a reload (the navigation's type). */
function navigationType(): string {
  const n = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
  return n?.type ?? "navigate";
}

/** What the reload keeps for the run it opens first, read once: a run
 *  opened after it starts as any run does. */
let recalled: ViewMemory | null = null;
let recallTaken = false;
/** The camera still to be put back (after the run's own framing). */
let cameraOwed: ViewMemory["camera"] = null;
/** Nothing written until the run's view is restored (a write before
 *  would put the reload's own opening over what it is to restore). */
let memoryLive = false;

function recallView(run: RunSummary): void {
  memoryLive = true;
  if (recallTaken) return;
  recallTaken = true;
  let raw: string | null = null;
  try {
    raw = sessionStore()?.getItem(MEMORY_KEY) ?? null;
  } catch {
    raw = null;
  }
  const peek = (() => {
    try {
      return raw ? (JSON.parse(raw) as { run?: unknown }).run : null;
    } catch {
      return null;
    }
  })();
  if (!restores(navigationType(), typeof peek === "string" ? peek : null, run.id)) return;
  recalled = readMemory(raw, run.id);
  if (!recalled) return;
  const hideBodies = new Set(recalled.hiddenBodies);
  run.bodies.forEach((b, i) => {
    if (!hideBodies.has(b.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>("#bodyList .component-item input[type=checkbox]")[i];
    if (cb) cb.checked = false;
    viewer.setBodyVisible(i, false);
  });
  const hideCables = new Set(recalled.hiddenCables);
  run.cables.forEach((c, j) => {
    if (!hideCables.has(c.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>("#cableList .component-item input[type=checkbox]")[j];
    if (cb) cb.checked = false;
    viewer.setCableVisible(j, false);
  });
  // the springs as the cables (rung F.5; none in a memory before 1.7.0)
  const hideSprings = new Set(recalled.hiddenSprings ?? []);
  S.springs.forEach((s, k) => {
    if (!hideSprings.has(s.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("spring")} input[type=checkbox]`)[k];
    if (cb) cb.checked = false;
    viewer.setSpringVisible(k, false);
  });
  // the joint springs as the springs (rung X.7; none in a memory before 1.14.0)
  const hideJointSprings = new Set(recalled.hiddenJointSprings ?? []);
  S.jointSprings.forEach((js, k) => {
    if (!hideJointSprings.has(js.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("joint_spring")} input[type=checkbox]`)[k];
    if (cb) cb.checked = false;
    viewer.setJointSpringVisible(k, false);
  });
  // the contacts as the springs (rung Y.8; none in a memory before 1.15.0)
  const hideContacts = new Set(recalled.hiddenContacts ?? []);
  S.contacts.forEach((c, k) => {
    if (!hideContacts.has(c.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("contact")} input[type=checkbox]`)[k];
    if (cb) cb.checked = false;
    viewer.setContactVisible(k, false);
  });
  // the laws as the contacts (rung Z.7; none in a memory before 1.16.0)
  const hideLaws = new Set(recalled.hiddenLaws ?? []);
  S.laws.forEach((l, k) => {
    if (!hideLaws.has(l.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("law")} input[type=checkbox]`)[k];
    if (cb) cb.checked = false;
    viewer.setLawVisible(k, false);
  });
  // the force laws as the springs (rung AD.7; none in a memory before 1.20.0)
  const hideForces = new Set(recalled.hiddenForces ?? []);
  S.forces.forEach((f, k) => {
    if (!hideForces.has(f.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("force_law")} input[type=checkbox]`)[k];
    if (cb) cb.checked = false;
    viewer.setForceVisible(k, false);
  });
  // the stops as the contacts (rung AH.1; none in a memory before 1.23.0)
  const hideStops = new Set(recalled.hiddenStops ?? []);
  S.stops.forEach((st, k) => {
    if (!hideStops.has(st.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>(`${kindRows("stop")} input[type=checkbox]`)[k];
    if (cb) cb.checked = false;
    viewer.setStopVisible(k, false);
  });
  // the loads as the stops (rung AN.11; none in a memory before 2.0.0)
  const hideLoads = new Set(recalled.hiddenLoads ?? []);
  S.loads.forEach((l, k) => {
    if (!hideLoads.has(l.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>("#loadList .component-item input[type=checkbox]")[k];
    if (cb) cb.checked = false;
    viewer.setLoadVisible(k, false);
  });
  // the couplings as the springs (rung U.7; none in a memory before 1.12.0)
  const hideCouplings = new Set(recalled.hiddenCouplings ?? []);
  S.couplings.forEach((c, k) => {
    if (!hideCouplings.has(c.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>("#couplingList .component-item input[type=checkbox]")[k];
    if (cb) cb.checked = false;
    viewer.setCouplingVisible(k, false);
  });
  // the pins and slots as the springs (rung W.7; none in a memory before 1.13.0)
  const hidePins = new Set(recalled.hiddenPins ?? []);
  S.pins.forEach((p, k) => {
    if (!hidePins.has(p.name)) return;
    const cb = document.querySelectorAll<HTMLInputElement>("#pinList .component-item input[type=checkbox]")[k];
    if (cb) cb.checked = false;
    viewer.setPinVisible(k, false);
  });
  // the bodies faded (rung L.3, ruling 5 (a): absent, 1)
  run.bodies.forEach((b, i) => {
    const o = opacityOf(recalled!, b.name);
    if (o < 1) setOpacity(i, o);
  });
  // the colours chosen for the session (rung AH.7; none in a memory
  // before 1.23.0), those of rows the run still has
  if (recalled.colours) {
    colourChoices = choicesFor(recalled.colours, rowNames());
    if (chosenCount(colourChoices)) applyColourChoices();
  }
  $<HTMLInputElement>("ortho").checked = recalled.orthographic;
  viewer.setOrthographic(recalled.orthographic);
  syncSection();
  renderInfo();
  cameraOwed = recalled.camera;
  // a run with nothing to load has had its framing
  if (S.ready) recallCamera();
}

/** The reload's camera put back, once, after the run's own framing; not
 *  if the user moved the camera meanwhile (theirs is newer). */
function recallCamera(): void {
  const c = cameraOwed;
  cameraOwed = null;
  if (!c || viewer.cameraTouched) return;
  viewer.setCameraWorld(c.position, c.target);
}

/** The view written for a reload, at most once a frame. */
let memoryQueued = false;
function saveMemory(): void {
  if (memoryQueued || !memoryLive) return;
  memoryQueued = true;
  requestAnimationFrame(() => {
    memoryQueued = false;
    writeMemoryNow();
  });
}
function writeMemoryNow(): void {
  const run = S.run;
  if (!run || !memoryLive) return;
  const m: ViewMemory = {
    run: run.id,
    hiddenBodies: run.bodies.filter((_, i) => viewer.bodies[i]?.visible === false).map((b) => b.name),
    hiddenCables: run.cables.filter((_, j) => viewer.cableVisible[j] === false).map((c) => c.name),
    hiddenSprings: S.springs.filter((_, k) => viewer.springVisible[k] === false).map((s) => s.name),
    // only a camera the user moved: the app's own framing is made again
    // (one still to be put back is kept as it was)
    camera: cameraOwed ?? (viewer.cameraTouched ? viewer.cameraWorld() : null),
    orthographic: viewer.isOrthographic,
  };
  // the bodies below opacity 1, by name; the field left out when none is
  // (rung L.3: a memory with nothing faded is as before)
  const faded = fadedOf(run.bodies.map((b, i) => ({ name: b.name, opacity: viewer.bodies[i]?.opacity ?? 1 })));
  if (faded) m.opacity = faded;
  // the couplings hidden, the field left out when none is (rung U.7)
  const hiddenCouplings = S.couplings.filter((_, k) => viewer.couplingVisible[k] === false).map((c) => c.name);
  if (hiddenCouplings.length) m.hiddenCouplings = hiddenCouplings;
  // the pins and slots hidden, likewise (rung W.7)
  const hiddenPins = S.pins.filter((_, k) => viewer.pinVisible[k] === false).map((p) => p.name);
  if (hiddenPins.length) m.hiddenPins = hiddenPins;
  // the joint springs hidden, likewise (rung X.7)
  const hiddenJointSprings = S.jointSprings.filter((_, k) => viewer.jointSpringVisible[k] === false).map((js) => js.name);
  if (hiddenJointSprings.length) m.hiddenJointSprings = hiddenJointSprings;
  const hiddenContacts = S.contacts.filter((_, k) => viewer.contactVisible[k] === false).map((c) => c.name);
  if (hiddenContacts.length) m.hiddenContacts = hiddenContacts;
  const hiddenLaws = S.laws.filter((_, k) => viewer.lawVisible[k] === false).map((l) => l.name);
  if (hiddenLaws.length) m.hiddenLaws = hiddenLaws;
  const hiddenForces = S.forces.filter((_, k) => viewer.forceVisible[k] === false).map((f) => f.name);
  if (hiddenForces.length) m.hiddenForces = hiddenForces;
  const hiddenStops = S.stops.filter((_, k) => viewer.stopVisible[k] === false).map((st) => st.name);
  if (hiddenStops.length) m.hiddenStops = hiddenStops;
  const hiddenLoads = S.loads.filter((_, k) => viewer.loadVisible[k] === false).map((l) => l.name);
  if (hiddenLoads.length) m.hiddenLoads = hiddenLoads;
  // rung AH.7: the colours chosen for the session, the field left out
  // when none is
  if (chosenCount(colourChoices)) m.colours = colourChoices;
  try {
    sessionStore()?.setItem(MEMORY_KEY, writeMemory(m));
  } catch {
    /* storage refused or full: a reload starts afresh */
  }
}
window.addEventListener("pagehide", writeMemoryNow);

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
    // the mesh detail asked for (the settings' or the menu's), which the
    // menu shows as the offered level drawing the same (round 3, item 2)
    detail: S.detail,
  }),
  digest: () => viewer.digest(),
  // rung M.3: the loop and the pin as their buttons set them, the ghost as
  // drawn, the picture (its size and its pixels as a PNG data URL) and the
  // table as the Save buttons would make them
  setLoop: (on: boolean) => setLoop(on),
  loop: () => S.loop,
  setPin: (f: number | null) => setPin(f),
  pin: () => ({ frame: S.pin, ghost: viewer.ghostDrawn(), track: $("pinhead").hidden ? null : $("pinhead").style.left, plot: $("plotPin").getAttribute("visibility") === "visible" ? Number($("plotPin").getAttribute("x1")) : null, plotText: $("plotCompare").hidden ? null : $("plotCompare").textContent }),
  image: async (scale: number, panels: boolean) => {
    const pic = await imageNow(scale, panels);
    return pic ? { name: pic.name, width: pic.canvas.width, height: pic.canvas.height, png: pic.canvas.toDataURL("image/png") } : null;
  },
  imageScales: () => imageScales(viewer.viewSize.w, viewer.viewSize.h, viewer.maxImageSide),
  table: (kind: TableKind) => tableNow(kind),
  // each cord as drawn (rope.ts): its centre line, what each segment is
  // and where, its drums' windings (rung N.3)
  ropes: () => viewer.ropesDrawn(),
  // each cable's tube and line as uploaded, a cable at a time (rung B.2:
  // one colour and one radius a cable a frame)
  cablesDrawn: () => viewer.cablesDrawn(),
  // any loaded frame's cords laid as they would be drawn (the e2e suite
  // checks every frame of a run against its files without seeking each)
  ropesAt: (i: number, words = true) => {
    const f = S.store?.frames[i];
    return f ? viewer.ropesFor(f, words) : null;
  },
  hover: (x: number, y: number) => viewer.pick(x, y),
  glyphs: () => viewer.glyphsDrawn(),
  // rung E.3: each spring as drawn, and the springs /api/nodes gave
  springs: () => ({ drawn: viewer.springsDrawn(), info: S.springs }),
  // rung J.6: the twisted segments as drawn at the frame shown, and as the
  // server gave them; the store's series' names and refusal
  twists: () => ({ drawn: viewer.twistsDrawn(), info: S.twists, names: S.store?.twistNames ?? null, error: S.store?.twistsError ?? null }),
  // rung K.8: the runners as drawn at the frame shown (their places and
  // collars), as the scene names them, the series' names and its refusal;
  // the frame's own readings; and each cord's polyline at the frame (the
  // run's points: a sleeve's runners are vertices of it)
  runners: () => ({ drawn: viewer.runnersDrawn(), info: S.runners, names: S.store?.runnerNames ?? null, error: S.store?.runnersError ?? null, frame: viewer.current?.runners ?? null }),
  cordPoints: (j: number) => Array.from(viewer.current?.cables[j]?.points ?? []),
  // rung U.7: the couplings as drawn at the frame shown (their lines,
  // radii, mesh points and the selected one's mark), as the server gave
  // them, the series' names and refusal, the frame's own readings, and the
  // hovered one with each row's classes
  couplings: () => ({
    ...viewer.couplingsDrawn(),
    info: S.couplings,
    names: S.store?.couplingNames ?? null,
    error: S.store?.couplingsError ?? null,
    frame: viewer.current?.couplings ?? null,
    marked: viewer.couplingMark,
    visible: [...viewer.couplingVisible],
    rows: [...document.querySelectorAll<HTMLElement>("#couplingList .component-item")].map((r) => r.className),
  }),
  // rung W.7: the pins and slots as drawn at the frame shown (each pin's
  // centre, axis and size, a slot's line, point_b on its body, the
  // selected one's mark), as the server gave them, the series' names and
  // normals and its refusal, the frame's own readings, and the hovered one
  // with each row's classes
  pins: () => ({
    ...viewer.pinsDrawn(),
    info: S.pins,
    series: S.store?.pinSeries ?? null,
    error: S.store?.pinsError ?? null,
    frame: viewer.current?.pins ?? null,
    marked: viewer.pinMark,
    visible: [...viewer.pinVisible],
    rows: [...document.querySelectorAll<HTMLElement>("#pinList .component-item")].map((r) => r.className),
  }),
  // rung X.7: the screws as drawn at the frame shown (each one's helix's
  // ends, its spoke, its size and colour, whether it is marked as its
  // body's chosen), as the server gave them, the series' names and the
  // frame's own readings; the joint springs likewise, with the hovered one
  // and each row's classes
  // rung AC.9: the joints of more than one coordinate as drawn at the
  // frame shown (viewer.ts jointsDrawn), the run's coords series' bodies
  // and the frame's own q and v, the joints' columns' names, and the
  // chosen body's read-out lines
  joints: () => ({
    drawn: viewer.jointsDrawn(),
    bodies: S.store?.coordsBodies ?? null,
    error: S.store?.coordsError ?? null,
    frame: viewer.current?.coords ?? null,
    dofs: S.store?.jointsMeta?.dofs ?? null,
  }),
  screws: () => ({
    drawn: viewer.screwsDrawn(),
    info: S.screws,
    names: S.store?.screwNames ?? null,
    error: S.store?.screwsError ?? null,
    frame: viewer.current?.screws ?? null,
  }),
  // rung Y.8: the contacts as drawn at the frame shown (each mark's
  // centre, radius, colour and the force it was drawn for, the outlines
  // drawn, the selected one's mark), as the server gave them, the series'
  // names, peaks and refusal, the frame's own readings, and the hovered one
  // with each row's classes
  // rung Z.7: the laws as drawn at the frame shown (each profile's
  // polylines and follower's point in the world, colours, open or closed,
  // the force and gap drawn for, the selected one's mark), as the server
  // gave them, the series' names, peaks and refusal, the frame's own
  // readings, and the hovered one with each row's classes
  // rung AA.7: the joints' reactions, the series' names (meta.reactions)
  // and refusal, and the frame's own entries
  reactions: () => ({
    scale: reactionScale(),
    names: S.store?.reactionNames ?? null,
    error: S.store?.reactionsError ?? null,
    frame: viewer.current?.reactions ?? null,
  }),
  // rung AD.7: the force laws as drawn at the frame shown (each glyph's
  // polylines, ends and dot in the world, its colour, the force and length
  // drawn for, the selected one's mark), as the server gave them, the
  // series' names and refusal, the frame's own readings, and the hovered
  // one with each row's classes
  forces: () => ({
    ...viewer.forcesDrawn(),
    info: S.forces,
    names: S.store?.forceNames ?? null,
    error: S.store?.forcesError ?? null,
    frame: viewer.current?.forces ?? null,
    marked: viewer.forceMark,
    visible: [...viewer.forceVisible],
    rows: [...document.querySelectorAll<HTMLElement>(kindRows("force_law"))].map((r) => r.className),
  }),
  // rung AH.1: the stops as drawn at the frame shown (each one's blocks'
  // polylines and faces' centres in the world, its colour and force, the
  // selected one's mark), as the server gave them, the joints series'
  // names, the hovered one with each row's classes
  // rung AN.8: the symbols' switches and the mask the viewer was handed
  // a switch set as its select sets it (the Symbols section need not be open)
  setSymbol: (kind: string, value: string) => {
    if (!SYMBOL_KINDS.some((k) => k.kind === kind)) throw new Error(`no symbols switch ${kind}`);
    symbolSettings = { ...symbolSettings, [kind]: decodeSetting(value) };
    applySymbols();
  },
  symbols: () => ({ settings: { ...symbolSettings }, mask: symbolMask(), switches: [...document.querySelectorAll<HTMLSelectElement>("#symbolsBody select")].map((x) => ({ kind: x.dataset.kind, value: x.value })) }),
  stops: () => ({
    ...viewer.stopsDrawn(),
    info: S.stops,
    names: stopSeriesNames(),
    marked: viewer.stopMark,
    visible: [...viewer.stopVisible],
    rows: [...document.querySelectorAll<HTMLElement>(kindRows("stop"))].map((r) => r.className),
  }),
  // rung AN.11: each load as drawn, its row's class and box
  loads: () => ({
    ...viewer.loadsDrawn(),
    info: S.loads,
    marked: viewer.loadMark,
    visible: [...viewer.loadVisible],
    rows: [...document.querySelectorAll<HTMLElement>("#loadList .component-item")].map((r) => r.className),
    boxes: [...document.querySelectorAll<HTMLInputElement>("#loadList .component-item input[type=checkbox]")].map((b) => b.checked),
  }),
  laws: () => ({
    ...viewer.lawsDrawn(),
    info: S.laws,
    names: S.store?.lawNames ?? null,
    peaks: S.store?.lawPeaks ?? null,
    error: S.store?.lawsError ?? null,
    frame: viewer.current?.laws ?? null,
    marked: viewer.lawMark,
    visible: [...viewer.lawVisible],
    rows: [...document.querySelectorAll<HTMLElement>(kindRows("law"))].map((r) => r.className),
  }),
  contacts: () => ({
    ...viewer.contactsDrawn(),
    info: S.contacts,
    names: S.store?.contactNames ?? null,
    peaks: S.store?.contactPeaks ?? null,
    error: S.store?.contactsError ?? null,
    frame: viewer.current?.contacts ?? null,
    marked: viewer.contactMark,
    visible: [...viewer.contactVisible],
    rows: [...document.querySelectorAll<HTMLElement>(kindRows("contact"))].map((r) => r.className),
  }),
  jointSprings: () => ({
    ...viewer.jointSpringsDrawn(),
    info: S.jointSprings,
    names: S.store?.jointSpringNames ?? null,
    peaks: S.store?.jointSpringPeaks ?? null,
    error: S.store?.screwsError ?? null,
    frame: viewer.current?.jointSprings ?? null,
    marked: viewer.jointSpringMark,
    visible: [...viewer.jointSpringVisible],
    rows: [...document.querySelectorAll<HTMLElement>(kindRows("joint_spring"))].map((r) => r.className),
  }),
  // the tubes' fibres shown or hidden (twist.spec.ts measures their drawn
  // contrast against the wall)
  twistFibres: (on: boolean) => viewer.showTwistFibres(on),
  // rung J.7: the tubes' marks as drawn (the event's and the selection's)
  twistMarks: () => viewer.twistMarks(),
  // rung F.9: each element's colour as drawn, each body's marks, the
  // cables' colouring, and each row's swatch (its colour, source and words)
  colours: () => ({
    drawn: viewer.drawnColours,
    by: viewer.cableColouring,
    rows: Object.fromEntries((["bodyList", "cableList", "springList", "couplingList", "pinList", "contactList", "lawList", "forceList", "stopList"] as const).map((id) => [id, [...document.querySelectorAll<HTMLElement>(`#${id} .component-item`)].map((r) => {
      const sw = r.querySelector<HTMLElement>(".component-color");
      return { colour: sw?.dataset.colour ?? null, source: sw?.dataset.source ?? null, words: sw?.title ?? null, name: r.querySelector<HTMLElement>(".component-name")?.title ?? "" };
    })])),
    selectBox: viewer.selectBoxColour,
  }),
  setCableColouring: (by: CableColouring) => setCableColouring(by),
  // rung AH.7: the Components panel's choices as held (the colours chosen
  // for the session, by section and name; "Parts drawn")
  choices: () => ({ colours: colourChoices, parts: settings.partsDrawn, drawn: partsApplied, reset: !(document.getElementById("resetColours")?.hidden ?? true) }),
  // rung F.7: the hairline's segments as drawn now (all, the cords', each
  // cable's and spring's) and its width in pixels
  hairlines: () => viewer.hairlines(),
  // rung F.5: the spring marked as hovered, and each one's row's classes
  springMarks: () => ({ marked: viewer.springMark, visible: [...viewer.springVisible], rows: [...document.querySelectorAll<HTMLElement>(kindRows("spring"))].map((r) => r.className) }),
  focus: (x: number, y: number, z: number, d: number) => viewer.focus(x, y, z, d),
  toClient: (x: number, y: number, z: number) => viewer.toClient(x, y, z),
  // rung AH.1: a point of the world in body i's own frame at the frame shown
  // (viewer.ts bodyLocal), so a test holds a stop's block to its body's pose
  bodyLocal: (i: number, x: number, y: number, z: number) => viewer.bodyLocal(i, [x, y, z]),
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
  // rung N.6a: the panels, the free part of the view, the zoom's bounds,
  // what the GPU holds, the tooltip as shown
  // rung M.1: `panels` is which view the column shows (at most one);
  // `free` the part of the view no panel covers now, `framed` the one the
  // camera was last framed into; `column` the column's box (null: closed)
  layout: () => ({
    narrow, panels: { ...panels }, free: freeRect(), framed: viewer.framedFree, zoom: viewer.zoomLimits,
    column: $("column").hidden ? null : $("column").getBoundingClientRect().toJSON(),
  }),
  togglePanel: (id: PanelId) => $(VIEW_EL[id].icon).click(),
  // the status line as the app writes it (null: the meshes' note or none)
  status: (msg: string | null, error = false) => status(msg, error),
  gpu: () => viewer.gpuMemory,
  tooltip: () => ({ hidden: $("tooltip").hidden, text: $("tooltip").textContent ?? "" }),
  setDetail: (i: number) => {
    S.detail = i;
    selectDetail(i);
    if (S.run) loadMeshes(S.run, S.generation);
  },
  // rung N.6b: the features.  F-1's read-out as computed and as shown;
  // F-3's pick and marks; F-2's plot (its values over the run, as drawn,
  // and the words under it); F-4's view; F-5's triad and grid
  readout: () => ({ value: currentReadout(), shown: $("readout").hidden ? null : ($("readout").textContent ?? "") }),
  select: (i: number | null) => select(i),
  // rung F.8: the selection, a kind and an index, made as a click makes it
  // (a second of the same lets it go), and as it stands
  choose: (kind: SelectionKind | null, index = 0) => choose(kind === null ? null : toggled(S.selection, { kind, index })),
  selection: () => ({
    key: selectionKey(S.selection), name: selectedName(), plotAuto: S.plotAuto, chosen: viewer.chosenMark,
    rows: Object.fromEntries(SELECTION_KINDS.map((k) => [k, [...document.querySelectorAll<HTMLElement>(kindRows(k))].map((r) => r.classList.contains("selected"))])),
    sections: Object.fromEntries(SELECTION_KINDS.map((k) => [k, $(kindSection(k).head).getAttribute("aria-expanded") === "true"])),
    scroll: $("components").scrollTop,
  }),
  pickBody: (x: number, y: number) => viewer.pickBody(x, y),
  // rung L.3: the popup as shown (its box on the page, the anchor it was
  // placed beside, its controls) and each body's opacity as drawn
  popup: () => {
    const el = $("popup");
    const r = el.getBoundingClientRect();
    return {
      open: popup !== null && !el.hidden, seen: popup !== null && !el.hidden && el.style.visibility !== "hidden",
      key: popup ? selectionKey(popup.sel) : "", anchor: popup?.anchor.kind ?? null, pointer: popup?.pointer ?? null, at: popupAt,
      rect: { x: r.left, y: r.top, w: r.width, h: r.height },
      title: $("popupTitle").textContent ?? "", opacity: $("popupOpacityRow").hidden ? null : Number($<HTMLInputElement>("popupOpacity").value),
      opacityText: $("popupOpacityValue").textContent ?? "", shown: $<HTMLInputElement>("popupShown").checked,
      // the controls shown (a cable's and a spring's: no slider, rung L.4)
      labels: [...el.querySelectorAll<HTMLElement>("input, button")].filter((c) => [el, null].includes(c.closest("[hidden]"))).map((c) => c.getAttribute("aria-label") ?? ""),
      focusIn: el.contains(document.activeElement),
    };
  },
  bodyOpacity: () => viewer.bodies.map((b) => b.opacity),
  anchorPoints: (i: number) => viewer.anchorPoints(i, null),
  marks: () => ({ ...viewer.marks, rows: [...document.querySelectorAll<HTMLElement>("#bodyList .component-item")].map((r) => r.className) }),
  plot: () => {
    const v = plotValues();
    return {
      key: S.plot ? quantityKey(S.plot) : null,
      options: [...$<HTMLSelectElement>("plotQuantity").options].map((o) => ({ key: o.value, label: o.textContent ?? "" })),
      values: v ? Array.from(v.values, (x) => (Number.isFinite(x) ? x : null)) : null,
      range: v?.range ?? null,
      path: $("plotLine").getAttribute("d") ?? "",
      head: Number($("plotHead").getAttribute("x1")),
      text: $("plotValue").textContent ?? "",
      hidden: $("plot").hidden,
    };
  },
  // `free`: the part of the view the camera was last framed into (M.1: a
  // panel opened since moves nothing, so the model is fitted to that)
  view: () => ({ ...viewer.viewState, box: viewer.framingBox, free: viewer.framedFree, freeNow: freeRect() }),
  triad: () => ({ rot: viewer.cameraRotation(), svg: $("triad").innerHTML, rect: $("triad").getBoundingClientRect().toJSON(), grid: viewer.gridCell, gridText: $("gridNote").textContent }),
  jointsMeta: () => S.store?.jointsMeta ?? null,
  // rung N.7: the settings as kept and as applied; one set as the panel
  // sets it; a theme drawn for a screenshot without being kept (null: the
  // settings' again); the camera's pose decided and whether it is easing
  settings: () => ({ settings: { ...settings }, theme, reduced: viewer.reducedMotion, kept: settingsKept, units: { ...units() } }),
  setSetting: (id: SettingId, value: string) => setSetting(id, value),
  pivot: () => viewer.pivotState,
  showPivot: (ms: number) => viewer.showPivot(ms),
  showTheme: (t: "light" | "dark" | null) => {
    themeOverride = t;
    applyTheme();
  },
  camera: () => ({ pose: viewer.viewPose, easing: viewer.easing, position: viewer.camera.position.toArray(), target: viewer.controls.target.toArray() }),
  // rung M.2: the ruler (its points where they are now and its reading),
  // a mode set as its buttons set it, a point picked as a click picks it;
  // the event's mark and the boxes as drawn; the markers' sizes on
  // screen; the projection; the camera in the world; the view kept
  ruler: () => ({
    mode: S.ruler.mode, points: S.ruler.points.map((p) => ({ kind: p.kind, body: p.body, label: p.label })), world: viewer.rulerWorld(),
    value: measure(S.ruler.mode === "off" ? "distance" : S.ruler.mode, viewer.rulerWorld())?.value ?? null, needed: S.ruler.mode === "off" ? 0 : needed(S.ruler.mode),
    reading: $("rulerReading").textContent ?? "", title: $("rulerReading").title, prompt: $("rulerPrompt").textContent ?? "",
    label: $("rulerLabel").hidden ? null : ($("rulerLabel").textContent ?? ""),
  }),
  // what the pointer at (x, y) is on, as hover and a click take it
  pickAt: (x: number, y: number) => {
    const r = pickAt(x, y);
    // rung J.7: and the twisted tube under it (pickTwist), which chooses its cord
    return { cord: r.cord !== null, cable: r.cord?.cable ?? null, spring: r.spring?.spring ?? null, twist: r.twist?.twist ?? null, runner: r.runner?.runner ?? null, coupling: r.coupling?.coupling ?? null, pin: r.loopPin?.pin ?? null, screw: r.screw?.screw ?? null, joint: r.joint?.joint ?? null, jointSpring: r.jointSpring?.jointSpring ?? null, contact: r.contact?.contact ?? null, law: r.law?.law ?? null, force: r.force?.force ?? null, stop: r.stop?.stop ?? null, load: r.load?.load ?? null, body: r.body, chooses: r.chooses };
  },
  rulerClick: (x: number, y: number) => rulerClick(x, y),
  rulerSnap: (x: number, y: number) => rulerSnap(x, y),
  eventMark: () => ({ mark: markShown, drawn: viewer.marksDrawn(), title: $("eventNote").title }),
  /** The chosen event's mark as points of the world by part, the points a
   *  framing of it fits and the sphere it fits (rung M.5; M.6's walk 2,
   *  finding 1: the sleeve alone when one is drawn). */
  eventFrame: () => {
    const parts = viewer.eventParts();
    const points = eventFramePoints(parts);
    return { parts, points, frame: eventFrame(points, viewer.modelSize) };
  },
  markers: () => viewer.markersDrawn(),
  // rung AH.9: each body's surface drawn as a mesh (an STL or its shape)
  meshes: () => viewer.meshesDrawn(),
  orthographic: () => viewer.isOrthographic,
  cameraWorld: () => viewer.cameraWorld(),
  memory: () => {
    try {
      return sessionStore()?.getItem(MEMORY_KEY) ?? null;
    } catch {
      return null;
    }
  },
  snapPx: SNAP_PX,
  turnsErrors: () => ({ turns: S.store?.turnsError ?? null, joints: S.store?.jointsError ?? null, springs: S.store?.springsError ?? null }),
  // rung F.6: the springs' series as the first turns answer named them
  springsMeta: () => S.store?.springsMeta ?? null,
};

// ---- the workbench shell (layout.ts; rung M.1, before it N.6a's panels) -------

/** Each view's pane, its icon on the activity bar, and the words its
 *  icon's title gives while it is shown and while it is not. */
const VIEW_EL: Record<PanelId, { pane: string; icon: string; name: string }> = {
  files: { pane: "paneFiles", icon: "filesToggle", name: "Files" },
  bodies: { pane: "paneBodies", icon: "componentsToggle", name: COMPONENTS_ICON_TITLE },
  controls: { pane: "paneView", icon: "controlsToggle", name: "View: camera, section, display, events" },
  settings: { pane: "paneSettings", icon: "settingsOpen", name: "Settings: theme, typeface, units, the controls' defaults" },
};
/** Where the shell keeps, per browser, the view a wide window showed
 *  ("none": the column closed) and the column's width from the sash. */
const VIEW_KEY = "involve.shell.view";
const WIDTH_KEY = "involve.shell.width";
let panels: OpenPanels = only(null);
let narrow = false;
/** The view shown when the window was last wide, kept through a narrow
 *  spell (layout.ts, relayout). */
let wideView: PanelId | null = null;
/** The column's width as the sash left it (null: the default). */
let wantWidth: number | null = (() => {
  const v = Number(recall(WIDTH_KEY) || Number.NaN);
  return Number.isFinite(v) && v > 0 ? v : null;
})();

/** What this browser kept under `key` (null: nothing, or storage refused). */
function recall(key: string): string | null {
  try {
    return browserStore()?.getItem(key) ?? null;
  } catch {
    return null;
  }
}

/** Kept for the next page (an empty value: forgotten). */
function remember(key: string, value: string | null): void {
  try {
    browserStore()?.setItem(key, value ?? "");
  } catch {
    /* storage refused or full: kept for this page only */
  }
}

/** The column's width for the window and the text size now (layout.ts,
 *  columnWidth), on the page's grid: the column's track is that width
 *  while a wide window shows a view, else 0 (narrow, the column lies over
 *  the player as well as the view).  Only the column and the player move:
 *  the 3-D view spans the track and the rest (style.css). */
function applyColumnWidth(): void {
  const scale = Number(settings.textSize) / 100 || 1;
  const w = columnWidth(wantWidth, window.innerWidth, $("activity").offsetWidth || 48, scale, narrow);
  const root = document.documentElement.style;
  root.setProperty("--col-w", `${w}px`);
  root.setProperty("--col-track", !narrow && activeOf(panels) !== null ? `${w}px` : "0px");
  // a slim column: a body's row on two lines (style.css)
  document.body.classList.toggle("slim", w < 260);
}

/** The column as `panels` says: the active view's pane shown, its icon
 *  pressed and marked, the others not; the column itself hidden when no
 *  view is shown. */
function applyPanels(): void {
  const active = activeOf(panels);
  for (const id of PANELS) {
    const on = panels[id];
    const v = VIEW_EL[id];
    $(v.pane).hidden = !on;
    const icon = $<HTMLButtonElement>(v.icon);
    icon.setAttribute("aria-pressed", String(on));
    icon.title = on ? `${v.name} (press to close the side column)` : v.name;
  }
  files.visible = panels.files;
  $("column").hidden = active === null;
  document.body.classList.toggle("narrow", narrow);
  document.body.classList.toggle("panel-open", active !== null);
  applyColumnWidth();
  queueFree();
  queueFitEvents();
}

/** The layout for the window's width: at the start, and when a resize
 *  crosses the narrow width (a resize within one keeps what was shown). */
function layoutPanels(first = false): void {
  const n = isNarrow(window.innerWidth);
  if (!first && n === narrow) {
    applyColumnWidth();
    return queueFree();
  }
  narrow = n;
  if (first) {
    const v = startView(recall(VIEW_KEY), files.itemCount);
    panels = startPanels(n, v);
    wideView = v;
  } else {
    ({ panels, wide: wideView } = relayout(n, panels, wideView));
  }
  applyPanels();
}

/** A view's icon pressed: its view shown alone, or the column closed if it
 *  was the one shown.  A wide window's choice is remembered for the next
 *  page; a narrow window's is not. */
function onToggle(id: PanelId): void {
  panels = togglePanel(panels, id);
  if (!narrow) {
    wideView = activeOf(panels);
    remember(VIEW_KEY, wideView ?? "none");
  }
  applyPanels();
  // the Components view opened: the row selected in sight (rung F.8)
  if (panels.bodies) revealSelected();
}

/** The column closed (Escape), the focus given back to the view's icon if
 *  it was in the column (as a closing panel gave it to its button). */
function closeColumn(): void {
  const active = activeOf(panels);
  if (active === null) return;
  const inside = $("column").contains(document.activeElement);
  onToggle(active);
  if (inside) $(VIEW_EL[active].icon).focus();
}

function setupShell(): void {
  const icons = PANELS.map((id) => $<HTMLButtonElement>(VIEW_EL[id].icon));
  // the bar is one Tab stop (a toolbar, as VS Code's): the icon last
  // focused holds it, the arrows move between them (layout.ts, activityKey)
  const rove = (k: number): void => icons.forEach((b, i) => (b.tabIndex = i === k ? 0 : -1));
  rove(0);
  icons.forEach((b, i) => {
    b.addEventListener("click", () => onToggle(PANELS[i]!));
    b.addEventListener("focus", () => rove(i));
    b.addEventListener("keydown", (ev) => {
      if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
      const k = activityKey(ev.key, i, icons.length);
      if (k === null) return;
      ev.preventDefault();
      ev.stopPropagation(); // the bar's arrows are not the timeline's
      rove(k);
      icons[k]!.focus();
    });
  });
  // rung AN.8: the View's Symbols section, after Display, before the sections are wired
  buildSymbolsSection();
  // the sections of the views fold and unfold (1a), each by its header
  for (const head of document.querySelectorAll<HTMLButtonElement>(".section-head")) {
    head.addEventListener("click", () => {
      const open = head.getAttribute("aria-expanded") !== "true";
      head.setAttribute("aria-expanded", String(open));
      const body = document.getElementById(head.getAttribute("aria-controls") ?? "");
      if (body) body.hidden = !open;
      queueFitEvents();
    });
  }
  $("filesCollapse").addEventListener("click", () => files.collapseAll());
  // Escape closes the column from anywhere on the page (the settings did
  // so since the closing walk-through's round 2, item 4), unless a control
  // takes it: the filter clears its words first, an open menu closes.  In
  // the bubbling phase, after the filter's own handler.
  // Since rung M.2 Escape outside the column first lets go what the 3-D
  // view holds: a measure's points, the ruler, the chosen body (keys.ts,
  // escapeAction).
  window.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape" || ev.defaultPrevented || ev.ctrlKey || ev.metaKey || ev.altKey) return;
    const act = escapeAction({
      inColumn: $("column").contains(document.activeElement), columnOpen: activeOf(panels) !== null,
      rulerOn: S.ruler.mode !== "off", rulerPoints: S.ruler.points.length, selected: S.selection !== null,
    });
    if (act === null) return;
    ev.preventDefault();
    if (act === "column") closeColumn();
    else if (act === "rulerPoints") setRuler({ mode: S.ruler.mode, points: [] });
    else if (act === "rulerOff") setRuler(RULER_OFF);
    else choose(null);
  });
  setupSash();
}

/** The sash on the column's right edge: dragged, it sets the column's
 *  width (held by layout.ts, columnWidth, and remembered); a double-click
 *  gives the default back.  The 3-D view does not move: the column lies
 *  over it (item 1). */
function setupSash(): void {
  const sash = $("sash");
  let start: { x: number; w: number } | null = null;
  sash.addEventListener("pointerdown", (ev) => {
    if (ev.button !== 0) return;
    ev.preventDefault();
    sash.setPointerCapture(ev.pointerId);
    start = { x: ev.clientX, w: $("column").getBoundingClientRect().width };
    sash.classList.add("dragging");
    document.body.classList.add("sizing");
  });
  sash.addEventListener("pointermove", (ev) => {
    if (!start || !sash.hasPointerCapture(ev.pointerId)) return;
    wantWidth = Math.round(start.w + ev.clientX - start.x);
    applyColumnWidth();
  });
  const end = (ev: PointerEvent): void => {
    if (!start) return;
    start = null;
    if (sash.hasPointerCapture(ev.pointerId)) sash.releasePointerCapture(ev.pointerId);
    sash.classList.remove("dragging");
    document.body.classList.remove("sizing");
    // the width as held, so a drag past an end does not keep pulling
    wantWidth = Math.round($("column").getBoundingClientRect().width);
    remember(WIDTH_KEY, String(wantWidth));
    queueFree();
    queueFitEvents();
  };
  sash.addEventListener("pointerup", end);
  sash.addEventListener("pointercancel", end);
  sash.addEventListener("dblclick", () => {
    wantWidth = null;
    remember(WIDTH_KEY, null);
    applyColumnWidth();
    queueFree();
  });
}

/** The part of the view no panel covers, measured when the panels or the
 *  window change and kept for the next fit the user asks for (U-2; item 1:
 *  never a refit by itself). */
let freeQueued = false;

/** The run's own framing (its meshes in, its whole stroke in), unless the
 *  user has moved the camera: the free part measured now, not at the next
 *  animation frame, so the run's card shown in the same task is in it.
 *  Seen under load in M.1's gate: a card shown a frame before the fit was
 *  not yet in the measure, and the model was framed under it. */
function homeIfUntouched(): void {
  // rung AH.5 (AH.2's note 3, the owner's ruling 2 on it): the run's own
  // framing measured without the events' line.  The line docks over the
  // view's bottom when the run's events come (getEvents, asked beside the
  // meshes in load), and this framing is made when the meshes and the
  // stroke are in: which of the two came first decided whether the home
  // view fitted the 27 px under it, so a docs example at 1400 x 900 opened
  // at one of two framings about 13 px apart (13-sheath-core, AH.2;
  // 18-cam and 17-latch, AH.5: the line forced shown from the start, the
  // framing's free area was 781 px high, 808 without).  Without the line
  // it is the framing every run opened to when its events came after, the
  // usual order and every docs example's picture since 1.2.0.  The user's
  // own framing (Reset view, a standard view) and a window resized still
  // fit the free area as it stands, the line counted.
  viewer.setFree(freeRect(false));
  viewer.homeIfUntouched();
  // the free area as it stands kept for what is placed after (the popup)
  queueFree();
}

function queueFree(): void {
  // the free box the popup is placed in changed with it (rung L.3)
  popupDirty = true;
  if (freeQueued) return;
  freeQueued = true;
  requestAnimationFrame(() => {
    freeQueued = false;
    viewer.setFree(freeRect());
  });
}

/** The free part of the view: the canvas less the open column (wide) and
 *  what is docked over the view's bottom (the run's card, the plot strip,
 *  the events' line), the largest rectangle left (camera.ts, largestFree).
 *  The header, the activity bar and the player are beside the canvas, not
 *  over it. */
function freeRect(withEvents = true): Rect {
  const view = $("view").getBoundingClientRect();
  const rects: Rect[] = [];
  // narrow, an open column covers the view (or all but a strip): a fit
  // asked for under it is a fit for when it closes, not into the strip;
  // `withEvents` false: the events' line left out (homeIfUntouched)
  const docked = withEvents ? ["info", "plot", "eventLine"] : ["info", "plot"];
  for (const id of narrow ? docked : ["column", ...docked]) {
    const el = $(id);
    if (el.hidden || getComputedStyle(el).display === "none") continue;
    const r = el.getBoundingClientRect();
    if (!r.width || !r.height) continue;
    rects.push({ x: r.left - view.left, y: r.top - view.top, w: r.width, h: r.height });
  }
  return largestFree(view.width, view.height, rects);
}

window.addEventListener("resize", () => {
  popupDirty = true;
  layoutPanels();
  // the free part measured now, then the view fitted to the new window if
  // the camera was not moved by hand (a window's size is not a panel)
  viewer.setFree(freeRect());
  viewer.windowResized(framing("window"));
  queueFitEvents();
});
// the events list takes the View's free height (layout.ts, eventListCap;
// round 4, item 2): measured again whenever the view's content changes
// size (a run's events, the section's rows, the text size) and on a resize
const controlsSizes = new ResizeObserver(() => queueFitEvents());
controlsSizes.observe($("controlsBody"));
controlsSizes.observe($("controls"));
const panelSizes = new ResizeObserver(() => queueFree());
for (const id of ["column", "info", "plot", "eventLine", "view"]) panelSizes.observe($(id));

// ---- start -----------------------------------------------------------------

async function start(): Promise<void> {
  // rung AH.1: the Stops section after the force laws' (components.ts,
  // stopSectionHtml: the page is not this rung's to change), before any
  // section is wired or filled, and the Components heading naming them
  $("forceList").closest(".section")?.insertAdjacentHTML("afterend", stopSectionHtml());
  // rung AN.11: the Loads section after the stops' (loads.ts loadSectionHtml)
  $("stopList").closest(".section")?.insertAdjacentHTML("afterend", loadSectionHtml());
  $("componentsTitle").title = COMPONENTS_TITLE;
  setupControls();
  setupSettings();
  setupShell();
  setupPopup();
  // the settings' defaults for the controls, before the first run opens
  S.detail = Number(settings.detail);
  $<HTMLSelectElement>("detail").value = settings.detail;
  applySettings(true);
  renderUi();
  // the title's version and commit: the server's (rung N.7)
  getStatus()
    .then((st) => {
      const b = brandText(st.involve, st.commit);
      $("brandVersion").textContent = b.version;
      $("brandVersion").title = b.title;
      $("brand").title = b.title;
    })
    .catch((e: unknown) => console.warn(`status: ${errText(e)}`));
  requestAnimationFrame(loop);
  let roots: string[];
  try {
    ({ roots, runs: S.runs } = await getRunList());
  } catch (e) {
    status(`run list: ${errText(e)}`, true);
    return;
  }
  files.setList(roots, S.runs);
  layoutPanels(true);
  // the free part measured before the first run's framing (its fit uses
  // the column's place as the page opens: item 1, U-2)
  viewer.setFree(freeRect());
  // the address's frame read as a whole frame, anything garbled as 0 (B-1)
  const a = readAddress(location.search);
  const id = a.run ?? S.runs.find((r) => r.kind === "trajectory" && !r.error && r.frames > 1)?.id ?? S.runs[0]?.id;
  if (id) await openRun(id, a.frame, "start");
  else status(emptyRootText(roots)); // U-12: which roots, and what to put there
}

// Back and Forward move between the runs opened (U-7, U-19): the address
// the browser went to is opened, or its frame shown if it is the same run.
window.addEventListener("popstate", () => {
  const a = readAddress(location.search);
  if (a.run === null) return;
  if (a.run === S.run?.id && S.error === null) {
    pause();
    seek(a.frame);
  } else void openRun(a.run, a.frame, "history");
});

void start();
