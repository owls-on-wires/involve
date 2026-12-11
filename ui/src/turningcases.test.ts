// The turning parts' default record (rung AH.5; turningcases.ts): written
// by the modules before AH.5 changed them, with
// `INVOLVE_WRITE_DEFAULTS=1 npx vitest run src/turningcases.test.ts`, and
// compared here as a whole (each module's own test compares its part with
// and without the display fields).
import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import { DEFAULTS_FILE, PINS, PIN_POSITIONS, SIZES, defaults, layOf, recorded } from "./turningcases";
import { pinSizeOf, slotLines } from "./pin";

describe("the turning parts' defaults (rung AH.5)", () => {
  it.runIf(process.env.INVOLVE_WRITE_DEFAULTS === "1")("writes the record", () => {
    fs.writeFileSync(DEFAULTS_FILE, JSON.stringify(defaults()) + "\n");
  });

  it("are what the modules drew before the display fields, point for point", () => {
    expect(JSON.parse(JSON.stringify(defaults()))).toEqual(recorded());
  });

  it("are the same with every display field null, as an answer without them reads", () => {
    expect(JSON.parse(JSON.stringify(defaults(true)))).toEqual(recorded());
  });

  // AH.5's verifier's note 3 (minor, fixed at AH.6): the viewer draws a pin
  // through pinSizeOf and a slot through slotLines, which the record's
  // cases (pinSize, slotLine) do not call; with every display field null
  // they make the record's pins, a slot's one line its only wall
  it("are what the viewer's own calls, pinSizeOf and slotLines, make with every display field null", () => {
    const rec = recorded() as Record<string, { size: unknown; pins: { name: string; slot: unknown }[] }>;
    const lay = layOf(PIN_POSITIONS);
    for (const size of SIZES) {
      const want = rec[`pin@${size}`]!;
      for (const [k, p0] of PINS.entries()) {
        const p = { ...p0, display: { diameter: null } };
        expect(JSON.parse(JSON.stringify(pinSizeOf(p, size))), `${p.name}@${size}`).toEqual(want.size);
        const lines = slotLines(p, lay, size);
        const slot = want.pins[k]!.slot;
        expect(JSON.parse(JSON.stringify(lines)), `${p.name}@${size}`).toEqual(slot === null ? null : [slot]);
      }
    }
  });
});

// The guide's quoted words for the turning fixture (ui/README.md, "What is
// shown"): made here from the fixture's own fields by the app's words and
// its length formatter (units.ts, the default units), so the quotes stay
// what the app says of that scene.
import * as path from "node:path";
import { couplingsOf, drawnWords } from "./coupling";
import { glyphWords, planGlyphs } from "./glyphs";
import { fmtLength } from "./units";

describe("the guide's quotes of the turning fixture (rung AH.5)", () => {
  const repo = path.resolve(__dirname, "..", "..");
  const scene = JSON.parse(fs.readFileSync(path.join(repo, "ui", "e2e", "fixtures", "turning.json"), "utf8"));
  const guide = fs.readFileSync(path.join(repo, "ui", "README.md"), "utf8").replace(/\s+/g, " ");

  it("quotes a sheave's words as the app makes them", () => {
    const cord = scene.tendons.cables[0];
    const names: string[] = scene.bodies.map((b: { name: string }) => b.name);
    const nodes = cord.nodes.map((n: Record<string, unknown>) => ({ ...n, body_index: names.indexOf(n.body as string), axis: n.axis ?? null }));
    const bodies = scene.bodies.map((b: { kind: string; position?: [number, number, number] }) => ({ kind: b.kind, hasMesh: false, position: b.position ?? [0, 0, 0], quaternion: [0, 0, 0, 1] as [number, number, number, number], com: [0, 0, 0] as [number, number, number] }));
    const plan = planGlyphs(bodies, [{ name: cord.name, diameter: cord.diameter, nodes }]);
    const words = glyphWords(plan.glyphs, names.indexOf(cord.nodes[1].body), [cord.name], (m) => fmtLength(m));
    expect(words.length).toBe(1);
    expect(guide).toContain(`("${words[0]}")`);
  });

  it("quotes a gear pair's words as the app makes them (the tooltip's, its colour on its own line)", () => {
    const c = scene.tendons.couplings[0];
    const [info] = couplingsOf({ couplings: [{ ...c, body_a_index: 1, body_b_index: 2, joint_a: "hinge", joint_b: "hinge", pitch_a: null, pitch_b: null, drawn_radius_a: c.pitch_radius_a, drawn_radius_b: c.pitch_radius_b }] });
    expect(guide).toContain(`("${drawnWords(info!, (m) => fmtLength(m), false, false)}")`);
  });
});
