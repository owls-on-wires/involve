// The Components panel's choices (partchoices.ts, rung AH.7) held to the
// server's own answers: every kind they report has its choices (a kind the
// panel misses fails here), "as the rule sizes" draws exactly what the same
// answer without its display fields draws, and the session's colours are
// read, kept and named as the module says.  The answers are fixtures the
// server wrote (`fixtures/looks_*.json`, held by crates/viewer/tests/
// springs.rs; `fixtures/display.json`, held by crates/viewer/tests/
// display.rs).
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { decodeDisplay, springLooks, type DisplayKind, type SpringInfo } from "./api";
import { CARRIED, COLUMN_KINDS, LISTED_IN, columnColours, elementKinds, type ColumnKind } from "./components";
import { jointSpringsOf } from "./jointspring";
import { decodeShape } from "./shape";
import { CHOICES_MAX, KIND_CHOICES, NODE_SIZES, asDrawn, choiceColour, choicesFor, choicesMissing, choicesOf, chosenCount, readColourChoices, resetWords, rowColours, rowLabels, ruleSized, sessionUse, sizeFields, viewerColours, withColour, withSessionColours } from "./partchoices";
import { PALETTES, colourWords } from "./theme";

const here = new URL("./fixtures/", import.meta.url);
const json = (name: string): unknown => JSON.parse(readFileSync(new URL(name, here), "utf8"));
const display = json("display.json") as Record<string, unknown>;
// every answer the fixtures hold: the run's, the springs', and each of
// display.json's /api/nodes answers (couplings, contacts and stops, force
// laws, pins, screws, sheaves and drums)
const answers: unknown[] = [json("looks_run.json"), json("looks_nodes.json"), ...Object.entries(display).filter(([k]) => k !== "run_cables").map(([, v]) => v)];

describe("every kind the server reports has its choices", () => {
  it("in the fixtures' answers: none missing, and they hold the kinds the module names", () => {
    const kinds = new Map<string, string[]>();
    for (const a of answers) for (const [k, v] of elementKinds([a])) if (!kinds.has(k)) kinds.set(k, v);
    expect(choicesMissing(kinds)).toEqual([]);
    // the fixtures are not empty of what they are meant to test
    for (const k of ["bodies", "cables", "springs", "couplings", "pins", "contacts", "forces", "stops", "screws"]) expect(kinds.has(k), k).toBe(true);
  });

  it("for every kind the column lists, lists in another's section or carries (components.ts, itself held to the answers)", () => {
    for (const k of [...COLUMN_KINDS, ...Object.keys(LISTED_IN), ...Object.keys(CARRIED)]) expect(choicesOf(k), k).not.toBeNull();
    // and each in the section the column puts its rows in
    for (const k of COLUMN_KINDS) expect(choicesOf(k)!.section).toBe(k);
    for (const [k, s] of Object.entries(LISTED_IN)) expect(choicesOf(k)!.section).toBe(s);
    for (const [k, c] of Object.entries(CARRIED)) expect(choicesOf(k)).toMatchObject({ section: c.by, rows: "carrier" });
  });

  it("fails on a kind the server grew that the panel does not offer (a damper)", () => {
    const grown = elementKinds([...answers.slice(0, 2), { dampers: [{ name: "d1" }] }]);
    expect(choicesMissing(grown)).toEqual(["dampers"]);
  });
});

/** Each display kind (api.ts DisplayKind) and where its entries are in an
 *  answer: a top-level list, or a cord's nodes of a type. */
const DISPLAY_AT: Record<DisplayKind, { list: string } | { node: string }> = {
  cable: { list: "cables" },
  wrap: { node: "wrap" },
  drum: { node: "drum" },
  coupling: { list: "couplings" },
  pin: { list: "pins" },
  slot: { list: "slots" },
  screw: { list: "screws" },
  contact: { list: "contacts" },
  force: { list: "forces" },
  stop: { list: "stops" },
};

/** Every entry of display kind `k` in `answer`. */
function entriesOf(answer: unknown, k: DisplayKind): unknown[] {
  const at = DISPLAY_AT[k];
  const a = answer as Record<string, unknown>;
  if ("list" in at) return Array.isArray(a[at.list]) ? (a[at.list] as unknown[]) : [];
  const cables = Array.isArray(a.cables) ? (a.cables as { nodes?: { type?: string }[] }[]) : [];
  return cables.flatMap((c) => (c.nodes ?? []).filter((n) => n.type === at.node));
}

describe("as the rule sizes (ruleSized)", () => {
  const kinds = Object.keys(DISPLAY_AT) as DisplayKind[];
  // the run's cables with their width (display=1's /api/run)
  const all: unknown[] = [...answers, { cables: display.run_cables }];

  it("leaves no size of any display kind: each decodes to the rule's (null), its colour as it was", () => {
    let seen = 0;
    for (const k of kinds) {
      for (const a of all) {
        const before = entriesOf(a, k);
        const after = entriesOf(ruleSized(a), k);
        expect(after.length).toBe(before.length);
        before.forEach((e, i) => {
          const d0 = decodeDisplay(k, e) as unknown as Record<string, unknown>;
          const d1 = decodeDisplay(k, after[i]) as unknown as Record<string, unknown>;
          for (const [f, v] of Object.entries(d1)) {
            if (f === "color") expect(v, `${k}.${f}`).toEqual(d0[f]);
            else expect(v, `${k}.${f}`).toBeNull();
            if (f !== "color" && d0[f] !== null) seen++;
          }
        });
      }
    }
    // the fixtures give sizes, or this proves nothing
    expect(seen).toBeGreaterThan(10);
  });

  it("is what an answer with no display field gives: each decoded as an entry with none", () => {
    for (const k of kinds) for (const a of all) for (const e of entriesOf(ruleSized(a), k)) {
      const d = decodeDisplay(k, e) as unknown as Record<string, unknown>;
      const none = decodeDisplay(k, {}) as unknown as Record<string, unknown>;
      for (const f of Object.keys(none)) if (f !== "color") expect(d[f]).toEqual(none[f]);
    }
  });

  it("sets the springs' and joint springs' coils to the rule's, their colour kept", () => {
    const nodes = json("looks_nodes.json") as { springs: SpringInfo[] };
    const s = (ruleSized(nodes) as typeof nodes).springs[0]!;
    expect(springLooks(s)).toEqual({ diameter: null, wire_diameter: null, turns: null, color: springLooks(nodes.springs[0]!).color });
    expect(springLooks(nodes.springs[0]!).diameter).not.toBeNull();
    const js = { joint_springs: [{ name: "lid", body: "Lid", body_index: 1, joint: "hinge", axis: [1, 0, 0], point: [0, 0, 0], stiffness: 1, damping: 0, rest: 0, travel: null, diameter: 0.02, wire_diameter: 0.002, turns: 5, color: "#123456" }] };
    const [j] = jointSpringsOf(ruleSized(js));
    expect(j).toMatchObject({ diameter: null, wire_diameter: null, turns: null, color: "#123456" });
    expect(jointSpringsOf(js)[0]).toMatchObject({ diameter: 0.02, turns: 5 });
  });

  it("changes nothing else: the same keys, every other field the same, the answer itself not touched", () => {
    for (const a of all) {
      const before = JSON.stringify(a);
      const r = ruleSized(a) as Record<string, unknown>;
      expect(JSON.stringify(a)).toBe(before);
      expect(Object.keys(r)).toEqual(Object.keys(a as object));
      const strip = (x: unknown): unknown => JSON.parse(JSON.stringify(x, (key, v) => (sizeFields().some((s) => s.fields.includes(key)) ? undefined : v)));
      expect(strip(r)).toEqual(strip(a));
    }
    // and anything not an answer is itself
    for (const x of [null, 3, "x", [1, 2]]) expect(ruleSized(x)).toBe(x);
  });

  it("as the scene says is the answer itself", () => {
    for (const a of all) expect(asDrawn(a, "scene")).toBe(a);
    for (const a of all) expect(asDrawn(a, "rule")).toEqual(ruleSized(a));
  });

  // AJ.12 (goal-v1.23.1 item 11, AH.9's open question): a body's `shape` is
  // its geometry where it has no mesh, not a display field; the rule sizes
  // glyphs and parts drawn from display fields and never drops a mesh, so
  // it never drops a shape either.  `bodies` has `sizes: []` (AJ.0's audit),
  // so this holds with no code change; the test keeps it so.
  it("keeps a body's shape (and its mesh), while every size field of the table is still nulled", () => {
    const shapes = [
      { type: "box", size: [0.2, 0.1, 0.05] },
      { type: "cylinder", radius: 0.03, length: 0.4, offset: { position: [0, 0, 0.1], quaternion: [0, 0, 0.7071067811865476, 0.7071067811865476] } },
    ];
    const bodies = [
      { name: "Car", index: 0, mesh: null, shape: shapes[0] },
      { name: "Weight", index: 1, mesh: null, shape: shapes[1] },
      { name: "Frame", index: 2, mesh: { url: "/api/mesh?body=2" }, shape: null },
    ];
    // one entry of every other kind, each size field the table names given,
    // and a cord's sheave and drum nodes (NODE_SIZES)
    const sized = (fields: readonly string[]): Record<string, unknown> => Object.fromEntries(fields.map((f, i) => [f, i + 1]));
    const answer: Record<string, unknown> = { bodies };
    for (const [kind, c] of Object.entries(KIND_CHOICES)) if (kind !== "bodies") answer[kind] = [{ name: `${kind}1`, color: "#123456", ...sized(c.sizes) }];
    (answer.cables as Record<string, unknown>[])[0]!.nodes = Object.entries(NODE_SIZES).map(([type, f]) => ({ type, body: "Car", ...sized(f) }));
    const before = structuredClone(answer);
    for (const r of [ruleSized(answer), asDrawn(answer, "rule")]) {
      const out = r as Record<string, unknown>;
      // the bodies as they were: shape, mesh and every other field
      expect(out.bodies).toEqual(before.bodies);
      (out.bodies as { shape: unknown }[]).forEach((b, i) => expect(decodeShape(b.shape)).toEqual(decodeShape(bodies[i]!.shape)));
      expect(decodeShape((out.bodies as { shape: unknown }[])[0]!.shape)).not.toBeNull();
      expect(decodeShape((out.bodies as { shape: unknown }[])[1]!.shape)).not.toBeNull();
      // and still every size field of KIND_CHOICES and NODE_SIZES null, so the
      // shape is kept by the table, not by a ruleSized that does nothing
      let nulled = 0;
      for (const [kind, c] of Object.entries(KIND_CHOICES)) {
        const [e] = out[kind] as Record<string, unknown>[];
        for (const f of c.sizes) {
          expect(e![f], `${kind}.${f}`).toBeNull();
          nulled++;
        }
        if (kind !== "bodies") expect(e!.color).toBe("#123456");
      }
      for (const n of (out.cables as { nodes: Record<string, unknown>[] }[])[0]!.nodes) {
        for (const f of NODE_SIZES[n.type as string]!) {
          expect(n[f], `node:${n.type as string}.${f}`).toBeNull();
          nulled++;
        }
      }
      expect(nulled).toBe(sizeFields().reduce((s, x) => s + x.fields.length, 0));
    }
    // the answer itself not touched
    expect(answer).toEqual(before);
  });

  it("names every size field once, the table's and the nodes'", () => {
    const f = sizeFields();
    expect(f.map((x) => x.kind)).toEqual([...Object.keys(KIND_CHOICES), ...Object.keys(NODE_SIZES).map((t) => `node:${t}`)]);
  });
});

describe("a colour for the session", () => {
  const names: Record<ColumnKind, string[]> = { bodies: ["Frame", "Arm"], cables: ["c"], springs: ["s1", "js1"], couplings: [], pins: ["p"], contacts: [], laws: ["l"], forces: [], stops: ["A.fa|B.fb"], loads: ["load 1"] };

  it("is kept by section and name, a choice dropped when given its own again", () => {
    let c = withColour({}, "bodies", "Arm", "#AABBCC");
    expect(c).toEqual({ bodies: { Arm: "#aabbcc" } });
    c = withColour(c, "springs", "js1", "#010203");
    expect(chosenCount(c)).toBe(2);
    expect(rowColours(c, names)).toMatchObject({ bodies: [null, "#aabbcc"], springs: [null, "#010203"], cables: [null] });
    c = withColour(c, "bodies", "Arm", null);
    expect(c).toEqual({ springs: { js1: "#010203" } });
    // not a colour: no choice
    expect(withColour({}, "bodies", "Arm", "red")).toEqual({});
  });

  it("splits the springs' rows into the point springs' and the joint springs' for the viewer", () => {
    const v = viewerColours(rowColours({ springs: { js1: "#010203" } }, names), 1);
    expect(v.springs).toEqual([null]);
    expect(v.jointSprings).toEqual(["#010203"]);
  });

  it("is drawn over the scene's and the viewer's, its words saying it is the session's", () => {
    const run = { bodies: [{ colour: "#8a8f98", color: "#ff0000" }, { colour: "#5cb85c" }], cables: [{ color: null }] };
    const uses = columnColours(run, [{ color: null }], "tension", false, PALETTES.dark);
    const rows = rowColours({ bodies: { Arm: "#123456" }, cables: { c: "#654321" } }, { ...names, springs: ["s1"] });
    const got = withSessionColours(uses, rows);
    expect(got.bodies[0]).toEqual(uses.bodies[0]);
    expect(got.bodies[1]).toEqual({ colour: "#123456", source: "session" });
    // a cable by its tension takes the session's colour too
    expect(got.cables[0]).toEqual({ colour: "#654321", source: "session" });
    expect(colourWords(got.bodies[1]!)).toBe("colour #123456, chosen for this session (the scene is not changed)");
    expect(sessionUse(uses.springs[0]!, null)).toBe(uses.springs[0]);
  });

  it("is read back from the memory field by field, anything else no choice", () => {
    expect(readColourChoices({ bodies: { Arm: "#AABBCC" }, stops: {} })).toEqual({ bodies: { Arm: "#aabbcc" } });
    for (const bad of [null, [], "x", { nope: { a: "#000000" } }, { bodies: { a: "red" } }, { bodies: [] }, { bodies: { ["x".repeat(1025)]: "#000000" } }]) expect(readColourChoices(bad)).toBeNull();
    const many: Record<string, string> = {};
    for (let i = 0; i <= CHOICES_MAX; i++) many[`b${i}`] = "#000000";
    expect(readColourChoices({ bodies: many })).toBeNull();
    expect(choiceColour("#00FF00")).toBe("#00ff00");
    expect(choiceColour("#00ff0")).toBeNull();
  });

  it("keeps only the names the run has", () => {
    expect(choicesFor({ bodies: { Arm: "#000001", Gone: "#000002" }, cables: { old: "#000003" } }, names)).toEqual({ bodies: { Arm: "#000001" } });
  });
});

describe("the labels", () => {
  it("name each row's controls by its element's name", () => {
    const l = rowLabels("lever_spring", null);
    expect(l.show).toBe("show lever_spring");
    expect(l.colour).toBe("colour of lever_spring for this session");
    expect(l.colourTitle).toContain("lever_spring");
    expect(rowLabels("x", "#123456").colourTitle).toContain("#123456");
    expect(resetWords(1).title).toContain("one part");
    expect(resetWords(3).title).toContain("3 parts");
  });
});
