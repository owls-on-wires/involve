// plotted.ts's PLOTTED held to the plot's menu (rung F.6): every kind of
// quantity the menu can offer is the kind PLOTTED names for an array, and
// every kind PLOTTED names is offered, on a run that has each element
// (a cord, a slide, a driven hinge, a stop, a spring and, since rung J.7 of
// 1.9.0, a twisted segment, carried by its cord).  The other half, every
// tendon.npz array in PLOTTED or NOT_PLOTTED, is the Rust test
// `every_tendon_array_is_plotted_or_listed_with_its_reason`
// (crates/involve/tests/outputs.rs), which reads the output crate's lists.
import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import { NOT_PLOTTED, PLOTTED, RUNNER_PLOTTED } from "./plotted";
import { RAD_PER_TURN, RUNNER_KINDS, quantityOptions, valueAt } from "./plot";
import { LINE_KINDS, column } from "./export";
import { units } from "./units";
import type { JointBody } from "./readout";

const bodies: JointBody[] = [
  { name: "Frame", kind: "fixed", axis: null, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: null },
  { name: "Car", kind: "slide", axis: [0, 0, 1], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  { name: "Arm", kind: "hinge", axis: [0, 1, 0], position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
];
const meta = {
  dofs: [{ body: "Car", driven: false }, { body: "Arm", driven: true }],
  stops: [{ name: "Frame.buffer|Car.floor", body_a: "Frame", body_b: "Car" }],
};
/** The twisted segment, named as the series names it and by its cord. */
const twists = [{ name: "rope:0", cable: "rope" }];

describe("PLOTTED against the plot's menu (F.6)", () => {
  it("offers exactly the kinds PLOTTED names, on a run with every element", () => {
    const offered = new Set(quantityOptions(bodies, [{ name: "rope" }], meta, { names: ["hang"] }, twists).map((o) => o.quantity.kind));
    expect([...offered].sort()).toEqual([...new Set(Object.values(PLOTTED))].sort());
  });
  it("maps each array to the kind whose option shows that array's element", () => {
    // the owner's note on attempt 1: the set of kinds alone would pass with
    // two arrays' kinds swapped.  Each array here names the option its
    // element is offered as on this run, and the words that option must
    // say; the option's kind is then PLOTTED's for the array.
    const shows: Record<keyof typeof PLOTTED, { key: string; words: RegExp }> = {
      tension: { key: "tension:0", words: /^rope: tension\b/ },
      q: { key: "coordinate:1", words: /^Car: travel\b/ },
      v: { key: "speed:1", words: /^Car: speed\b/ },
      drive: { key: "drive:2", words: /^Arm: drive\b/ },
      stop_force: { key: "stop:0", words: /^stop Frame\.buffer\|Car\.floor: force\b/ },
      spring_force: { key: "spring_force:0", words: /^hang: spring force\b/ },
      spring_length: { key: "spring_length:0", words: /^hang: spring length\b/ },
      // rung J.7: by its cord's name, the cord carrying it
      twist_angle: { key: "twist_angle:0", words: /^rope: twist, turns$/ },
      twist_length: { key: "twist_length:0", words: /^rope: twisted length, mm$/ },
    };
    const opts = quantityOptions(bodies, [{ name: "rope" }], meta, { names: ["hang"] }, twists);
    for (const [array, kind] of Object.entries(PLOTTED)) {
      const want = shows[array as keyof typeof PLOTTED];
      const o = opts.find((x) => x.key === want.key);
      expect(o, array).toBeDefined();
      expect(o!.quantity.kind, array).toBe(kind);
      expect(o!.label, array).toMatch(want.words);
    }
    // and each spring array is read from its own column of the springs' series
    const frame = { X: [], angle: [], cables: [], springs: { force: [3.5], length: [0.25] } };
    const at = (k: string): number | null => valueAt(opts.find((x) => x.key === k)!.quantity, 0, 1, () => frame, () => 0, bodies);
    expect(at(shows.spring_force.key)).toBe(3.5);
    expect(at(shows.spring_length.key)).toBeCloseTo(250, 12); // mm, the settings' default
    // and each twist array from its own column of the twists' series: the
    // angle in turns (rad over RAD_PER_TURN), the length in mm
    const twisted = { X: [], angle: [], cables: [], twists: { angle: [3 * RAD_PER_TURN], length: [0.125] } };
    const tw = (k: string): number | null => valueAt(opts.find((x) => x.key === k)!.quantity, 0, 1, () => twisted, () => 0, bodies);
    expect(tw(shows.twist_angle.key)).toBeCloseTo(3, 12);
    expect(tw(shows.twist_length.key)).toBeCloseTo(125, 12);
    // a frame without the series is a gap, never a zero
    expect(valueAt({ kind: "twist_angle", twist: 1 }, 0, 1, () => twisted, () => 0, bodies)).toBeNull();
    expect(valueAt({ kind: "twist_length", twist: 0 }, 0, 1, () => frame, () => 0, bodies)).toBeNull();
  });
  it("lists every unplotted array with a reason, and none in both tables", () => {
    for (const [k, why] of Object.entries(NOT_PLOTTED)) {
      expect(why.length, k).toBeGreaterThan(11);
      expect(Object.keys(PLOTTED), k).not.toContain(k);
    }
  });
});

// Rung K.8 (1.10.0; the owner's ruling (a) on its question 4): a runner's
// place, friction and normal force are plotted per runner and exported.
// Their table, RUNNER_PLOTTED, is held here to the output crate's own list
// (`RUNNER_FIELDS` in crates/output/src/tendon.rs, read as text: the Rust
// test of PLOTTED does not read it yet) and to the menu.
describe("RUNNER_PLOTTED against tendon.npz's runner arrays and the plot's menu (K.8)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const m = /pub const RUNNER_FIELDS: \[&str; (\d+)\] = \[([^\]]*)\];/.exec(src);
  const fields = m ? [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!) : [];
  const runners = [
    { name: "rough:1:CoreRough:sleeve", cable: "rough", node: 1 },
    { name: "rough:2:CoreRough:sleeve", cable: "rough", node: 2 },
  ];
  const opts = quantityOptions(bodies, [{ name: "rough" }], null, null, null, runners);

  it("names every runner array tendon.npz writes, each as its own quantity, and no other", () => {
    expect(m, "RUNNER_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(fields.length).toBe(Number(m![1]));
    expect(Object.keys(RUNNER_PLOTTED).sort()).toEqual([...fields].sort());
    for (const [a, kind] of Object.entries(RUNNER_PLOTTED)) expect(kind, a).toBe(a);
    expect([...RUNNER_KINDS].sort()).toEqual([...fields].sort());
    for (const a of fields) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED)), a).not.toContain(a);
  });

  it("offers each runner's three, named by its cord and node, read from its own column", () => {
    const shows: Record<keyof typeof RUNNER_PLOTTED, { words: RegExp; frame: number; want: number }> = {
      runner_z: { words: /^rough, runner 2: place along its guide, mm$/, frame: 0.125, want: 125 },
      runner_friction: { words: /^rough, runner 2: friction, N$/, frame: -0.75, want: -0.75 },
      runner_normal: { words: /^rough, runner 2: normal force, N$/, frame: 2.5, want: 2.5 },
    };
    const offered = new Set(opts.map((o) => o.quantity.kind));
    for (const k of RUNNER_KINDS) expect(offered.has(k), k).toBe(true);
    const frame = { X: [], angle: [], cables: [], runners: { z: [0, shows.runner_z.frame], friction: [0, shows.runner_friction.frame], normal: [0, shows.runner_normal.frame] } };
    for (const [kind, want] of Object.entries(shows)) {
      const o = opts.find((x) => x.key === `${kind}:1`);
      expect(o, kind).toBeDefined();
      expect(o!.quantity.kind).toBe(kind);
      expect(o!.label).toMatch(want.words);
      expect(valueAt(o!.quantity, 0, 1, () => frame, () => 0, bodies)!).toBeCloseTo(want.want, 12);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o!.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, bodies)).toBeNull();
    }
  });

  it("exports each as a column in its unit, carried by its cord's selection", () => {
    const u = units();
    const heads = opts.filter((o) => o.key.endsWith(":0") && o.key.startsWith("runner_")).map((o) => column(o, bodies, u).header);
    expect(heads).toEqual(["rough, runner 1: place along its guide (mm)", "rough, runner 1: friction (N)", "rough, runner 1: normal force (N)"]);
    for (const k of RUNNER_KINDS) expect(LINE_KINDS).toContain(k);
  });
});

describe("a sleeve's several segments in the menu (K.8)", () => {
  it("names each by its segment where its cord has more than one, by its cord alone where it has one", () => {
    const two = quantityOptions(bodies, [{ name: "rough" }, { name: "rope" }], null, null, [
      { name: "rough:0", cable: "rough" },
      { name: "rough:1", cable: "rough" },
      { name: "rope:0", cable: "rope" },
    ]);
    const label = (k: string): string | undefined => two.find((o) => o.key === k)?.label;
    expect(label("twist_angle:0")).toBe("rough, segment 0: twist, turns");
    expect(label("twist_length:1")).toBe("rough, segment 1: twisted length, mm");
    expect(label("twist_angle:2")).toBe("rope: twist, turns");
    // no two options say the same
    expect(new Set(two.map((o) => o.label)).size).toBe(two.length);
  });
});
