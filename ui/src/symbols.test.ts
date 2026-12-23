// symbols.ts (2.0.0): what the viewer draws by
// default, the scene's `draw` and the View's symbols switches.
//
// - docs/viewer.md's "What the scene controls" table is SYMBOL_ROWS, row
//   by row, cell by cell, in order (the page is ui/README.md's "Using the
//   viewer" section copied, held to it by crates/involve/tests/docs.rs);
// - the rule: a switch over the scene, the scene's `draw` over the
//   default, a "meshless" part drawn only off a part (a body with no mesh
//   or shape keeps every rule-drawn symbol, so box-and-cord scenes stay
//   legible);
// - the server's own answer (ui/src/fixtures/draws.json, written by
//   crates/viewer/tests/draws.rs) decodes to each entry's `draw`.
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import { SYMBOL_KINDS, SYMBOL_ROWS, SYMBOL_SETTINGS, decodeDraw, decodeSetting, drawsByName, kindsPresent, noMask, sceneSettings, shown, symbolDrawn, symbolRow } from "./symbols";

const REPO = path.resolve(__dirname, "..", "..");

/** The cells of the table under `heading` in `page`, a row each, the
 *  header and the rule left out. */
function table(page: string, heading: string): string[][] {
  const lines = page.split("\n");
  const at = lines.findIndex((l) => l.trim() === heading);
  expect(at, `${heading} in the page`).toBeGreaterThanOrEqual(0);
  const rows: string[][] = [];
  let seen = false;
  for (const l of lines.slice(at + 1)) {
    if (l.startsWith("#")) break;
    if (!l.startsWith("|")) {
      if (seen) break;
      continue;
    }
    seen = true;
    rows.push(l.split("|").slice(1, -1).map((c) => c.trim()));
  }
  return rows.slice(2);
}

/** A row as the page writes it, from the module. */
function written(r: (typeof SYMBOL_ROWS)[number]): string[] {
  // 2.0.0: a row with no switch (a body, a drive) says "none"
  const label = r.kind === null ? "none" : (SYMBOL_KINDS.find((k) => k.kind === r.kind)?.label ?? "?");
  const changed = r.changedBy ?? ["draw"];
  return [
    r.element,
    `\`${r.list}\``,
    { drawn: "drawn", meshless: "drawn on a body with no mesh or shape", never: "not drawn" }[r.default],
    changed.length ? changed.map((f) => `\`${f}\``).join(", ") : "none",
    label,
    r.sizesWords ?? (r.sizes.length ? r.sizes.map((s) => `\`${s}\``).join(", ") : "the rule's"),
  ];
}

describe("docs/viewer.md's What the scene controls is the module", () => {
  it("has the module's rows, in order, every cell the module's", () => {
    const page = fs.readFileSync(path.join(REPO, "docs", "viewer.md"), "utf8");
    const rows = table(page, "### What the scene controls");
    expect(rows.length).toBe(SYMBOL_ROWS.length);
    SYMBOL_ROWS.forEach((r, k) => expect(rows[k], r.id).toEqual(written(r)));
    // the source the page is copied from says the same
    const readme = fs.readFileSync(path.join(REPO, "ui", "README.md"), "utf8");
    expect(table(readme, "### What the scene controls")).toEqual(rows);
    console.log(`${rows.length} rows of What the scene controls, each the module's`);
  });

  it("names every switch, each kind a row's, and every row's list a field the format has", () => {
    const kinds = new Set(SYMBOL_ROWS.map((r) => r.kind).filter((k) => k !== null));
    expect(SYMBOL_KINDS.map((k) => k.kind).sort()).toEqual([...kinds].sort());
    // each row's list has a `draw` row in its section of the format's page (a row with no
    // switch, a body's or a drive's, none: 2.0.0)
    const format = fs.readFileSync(path.join(REPO, "docs", "scene-format.md"), "utf8");
    const sections = format.split("\n## ");
    for (const r of SYMBOL_ROWS) {
      const section = sections.find((x) => x.startsWith(`${r.list}: `));
      expect(section, `${r.id}: the format's section ${r.list}`).toBeDefined();
      expect(section!.includes("\n| `draw` | boolean |"), `${r.id}: ${r.list}'s draw`).toBe(r.kind !== null);
    }
    // the page's words for the switch's options
    const page = fs.readFileSync(path.join(REPO, "docs", "viewer.md"), "utf8");
    for (const o of SYMBOL_SETTINGS) expect(page.includes(`"${o.label}"`), o.label).toBe(true);
  });
});

// 2.0.0: docs/viewer.md's table is complete: every
// element kind the format has, each top-level list of objects in the schema
// (`docs/scene.schema.json`, written from the format's table), is a row's
// list or the list its row names a part of (`cords[].nodes[]`).  Two lists
// are no element and have nothing to draw: `friction`, a table of
// coefficients between two materials, and `acknowledged`, the design
// check's rows the scene's author has read.
describe("docs/viewer.md's What the scene controls is complete", () => {
  const NOT_ELEMENTS = ["friction", "acknowledged"];
  it("has a row for every element kind the format has", () => {
    const schema = JSON.parse(fs.readFileSync(path.join(REPO, "docs", "scene.schema.json"), "utf8")) as { properties: Record<string, { type?: string; anyOf?: { type?: string; items?: { type?: string } }[]; items?: { type?: string } }> };
    const lists = Object.entries(schema.properties)
      .filter(([, v]) => {
        const arrays = [v, ...(v.anyOf ?? [])].filter((x) => x.type === "array");
        return arrays.some((x) => x.items?.type === "object");
      })
      .map(([k]) => k);
    // the schema is read, not trusted to be empty
    expect(lists).toContain("bodies");
    expect(lists).toContain("loads");
    const kinds = lists.filter((k) => !NOT_ELEMENTS.includes(k));
    const rowLists = new Set(SYMBOL_ROWS.map((r) => r.list.split("[]")[0]!));
    const missing = kinds.filter((k) => !rowLists.has(k));
    expect(missing, "element kinds with no row").toEqual([]);
    // and every row's list is one of them: a row for a kind the format has not would be stale
    for (const l of rowLists) expect(kinds, l).toContain(l);
    // the excepted names are fields the schema has (friction a list of rows, not of objects)
    for (const k of NOT_ELEMENTS) expect(Object.keys(schema.properties)).toContain(k);
    console.log(`${kinds.length} element kinds of the format, each a row's: ${kinds.join(", ")} (${NOT_ELEMENTS.join(", ")} no element)`);
  });
});

describe("the rule", () => {
  const meshed = new Set([1]);
  const onPart = (i: number): boolean => meshed.has(i);

  it("draws a drawn part everywhere and a meshless one only off a part, as the scene leaves them", () => {
    const parts = [
      { row: "stop", body: 0 },
      { row: "stop", body: 1 },
    ];
    expect(symbolDrawn(parts, null, "scene", onPart)).toEqual([true, false]);
    expect(symbolDrawn([{ row: "law-profile", body: 1 }, { row: "law-point", body: null }], null, "scene", onPart)).toEqual([false, true]);
    expect(symbolDrawn([{ row: "spring", body: null }], null, "scene", onPart)).toEqual([true]);
    expect(symbolDrawn([{ row: "coupling", body: null }], null, "scene", onPart)).toEqual([true]);
  });

  it("takes the scene's draw for every part of the element, and the switch over both", () => {
    const parts = [
      { row: "stop", body: 0 },
      { row: "stop", body: 1 },
    ];
    expect(symbolDrawn(parts, true, "scene", onPart)).toEqual([true, true]);
    expect(symbolDrawn(parts, false, "scene", onPart)).toEqual([false, false]);
    for (const draw of [true, false, null]) {
      expect(symbolDrawn(parts, draw, "on", onPart)).toEqual([true, true]);
      expect(symbolDrawn(parts, draw, "off", onPart)).toEqual([false, false]);
    }
  });

  it("reads a draw and a setting as the app takes them", () => {
    expect([true, false, null, undefined, 1, "true", {}].map(decodeDraw)).toEqual([true, false, null, null, null, null, null]);
    expect(["scene", "on", "off", "x", null].map(decodeSetting)).toEqual(["scene", "on", "off", "scene", "scene"]);
    expect(Object.values(sceneSettings()).every((v) => v === "scene")).toBe(true);
    expect(Object.keys(sceneSettings()).length).toBe(SYMBOL_KINDS.length);
    expect(() => symbolRow("nothing")).toThrow();
  });

  it("shows the switches a scene has a kind of, in the section's order", () => {
    expect(kindsPresent({ stops: 2, cords: 1, laws: 0 })).toEqual(["cords", "stops"]);
    expect(kindsPresent({})).toEqual([]);
    const m = noMask();
    expect(shown(m.stops.map((s) => s[0]), 0)).toBe(true);
    expect(shown([false], 0)).toBe(false);
    expect(shown(undefined, 3)).toBe(true);
  });
});

describe("the server's answer with draw=1 (ui/src/fixtures/draws.json)", () => {
  const answer = JSON.parse(fs.readFileSync(path.join(__dirname, "fixtures", "draws.json"), "utf8")) as Record<string, unknown>;

  it("decodes each kind's draw by name, true, false and null among them", () => {
    const got: Record<string, [string, boolean | null][]> = {};
    for (const key of ["cables", "springs", "joint_springs", "screws", "couplings", "pins", "slots", "laws", "forces", "stops", "contacts"]) {
      got[key] = [...drawsByName(answer, key)];
    }
    expect(got.cables!.find(([n]) => n === "rope")?.[1]).toBe(true);
    expect(got.springs!.find(([n]) => n === "return")?.[1]).toBe(true);
    expect(got.joint_springs!.find(([n]) => n === "lid")?.[1]).toBe(false);
    expect(got.screws!.find(([n]) => n === "Lead")?.[1]).toBe(true);
    expect(got.couplings!.find(([n]) => n === "mesh")?.[1]).toBe(false);
    expect(got.couplings!.find(([n]) => n === "rack")?.[1]).toBe(null);
    expect(got.pins!.find(([n]) => n === "knuckle")?.[1]).toBe(true);
    expect(got.slots!.find(([n]) => n === "slot")?.[1]).toBe(false);
    expect(got.laws!.find(([n]) => n === "lift")?.[1]).toBe(false);
    expect(got.forces!.find(([n]) => n === "catch")?.[1]).toBe(true);
    expect(got.stops![0]?.[1]).toBe(true);
    expect(got.contacts!.find(([n]) => n === "touch")?.[1]).toBe(true);
    // a wrap's and a drum's node carry it, no other node does
    const rope = (answer.cables as { name: string; nodes: { type: string; draw?: unknown }[] }[]).find((c) => c.name === "rope")!;
    expect(rope.nodes.map((n) => (Object.hasOwn(n, "draw") ? `${n.type} ${String(n.draw)}` : n.type))).toEqual(["end", "via", "wrap false", "drum true"]);
    expect(drawsByName(null, "stops").size).toBe(0);
    expect(drawsByName({ stops: [{ name: "a", draw: 1 }, 7, { draw: true }] }, "stops")).toEqual(new Map([["a", null]]));
  });
});
