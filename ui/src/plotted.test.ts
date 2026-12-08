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
import { COORDS_PLOTTED, CONTACT_NOT_PLOTTED, CONTACT_PLOTTED, COUPLING_PLOTTED, FORCE_PLOTTED, LAW_NOT_PLOTTED, LAW_PLOTTED, NOT_PLOTTED, PIN_NOT_PLOTTED, PIN_PLOTTED, PLOTTED, REACTION_PLOTTED, RUNNER_PLOTTED, SCREW_PLOTTED } from "./plotted";
import { COORD_KINDS, CONTACT_KINDS, COUPLING_KINDS, FORCE_LAW_KINDS, LAW_KINDS, PIN_KINDS, RAD_PER_TURN, REACTION_KINDS, SCREW_KINDS, RUNNER_KINDS, plotLimits, quantityOptions, valueAt } from "./plot";
import { LINE_KINDS, column, tableName } from "./export";
import { M_PER_IN, N_PER_LBF, units } from "./units";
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

// Rung U.7 (1.12.0): a coupling's force, d and loss are plotted per
// coupling and exported, the spring's peer surfaces.  Their table,
// COUPLING_PLOTTED, is held here to the output crate's own list
// (`COUPLING_FIELDS` in crates/output/src/tendon.rs, read as text, as the
// runners' are) and to the menu; each array's unit follows its driven
// body's joint (a torque and an angle on a hinge, a force and a length on
// a slide: PROTOCOL.md "The couplings' series").
describe("COUPLING_PLOTTED against tendon.npz's coupling arrays and the plot's menu (U.7)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const m = /pub const COUPLING_FIELDS: \[&str; (\d+)\] = \[([^\]]*)\];/.exec(src);
  const fields = m ? [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!) : [];
  const couplings = [
    { name: "spur", linear: false },
    { name: "rack", linear: true },
  ];
  const opts = quantityOptions(bodies, [{ name: "tie" }], null, null, null, null, couplings);

  it("names every coupling array tendon.npz writes, each as its own quantity, and no other", () => {
    expect(m, "COUPLING_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(fields.length).toBe(Number(m![1]));
    expect(Object.keys(COUPLING_PLOTTED).sort()).toEqual([...fields].sort());
    for (const [a, kind] of Object.entries(COUPLING_PLOTTED)) expect(kind, a).toBe(a);
    expect([...COUPLING_KINDS].sort()).toEqual([...fields].sort());
    for (const a of fields) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED), Object.keys(RUNNER_PLOTTED)), a).not.toContain(a);
  });

  it("offers each coupling's three, in its driven body's units, read from its own column", () => {
    const frame = { X: [], angle: [], cables: [], couplings: { force: [0.05, 5.25], d: [Math.PI / 180, 0.002], loss: [1e-4, 0] } };
    const shows: { key: string; words: RegExp; want: number }[] = [
      { key: "coupling_force:0", words: /^spur: coupling torque, N m$/, want: 0.05 },
      { key: "coupling_d:0", words: /^spur: coupling d, deg$/, want: 1 },
      { key: "coupling_loss:0", words: /^spur: coupling loss, J$/, want: 1e-4 },
      { key: "coupling_force:1", words: /^rack: coupling force, N$/, want: 5.25 },
      { key: "coupling_d:1", words: /^rack: coupling d, mm$/, want: 2 },
      { key: "coupling_loss:1", words: /^rack: coupling loss, J$/, want: 0 },
    ];
    for (const k of COUPLING_KINDS) expect(new Set(opts.map((o) => o.quantity.kind)).has(k), k).toBe(true);
    for (const s of shows) {
      const o = opts.find((x) => x.key === s.key);
      expect(o, s.key).toBeDefined();
      expect(o!.label).toMatch(s.words);
      expect(valueAt(o!.quantity, 0, 1, () => frame, () => 0, bodies)!).toBeCloseTo(s.want, 12);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o!.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, bodies)).toBeNull();
    }
  });

  it("exports each as a column in its unit, lbf and lbf in under the imperial force, J always; carried by its selection", () => {
    const heads = opts.filter((o) => o.key.startsWith("coupling_")).map((o) => column(o, bodies, units()).header);
    expect(heads).toEqual(["spur: coupling torque (N m)", "spur: coupling d (deg)", "spur: coupling loss (J)", "rack: coupling force (N)", "rack: coupling d (mm)", "rack: coupling loss (J)"]);
    const imperial = { ...units(), force: "lbf" as const };
    const col = (k: string) => column(opts.find((o) => o.key === k)!, bodies, imperial);
    expect(col("coupling_force:0").unit).toBe("lbf in");
    expect(col("coupling_force:0").convert(N_PER_LBF * M_PER_IN)).toBeCloseTo(1, 12);
    expect(col("coupling_force:1").unit).toBe("lbf");
    expect(col("coupling_force:1").convert(N_PER_LBF)).toBeCloseTo(1, 12);
    expect(col("coupling_loss:0").unit).toBe("J");
    expect(col("coupling_loss:0").convert(2)).toBe(2);
    for (const k of COUPLING_KINDS) expect(LINE_KINDS).toContain(k);
  });

  it("draws the d strip's band edges at plus and minus half the backlash", () => {
    const d = opts.find((o) => o.key === "coupling_d:0")!.quantity;
    const lim = plotLimits(d, [], [], null, [], [{ backlash: 0.05 }, { backlash: 0 }]);
    expect(lim.map((l) => l.value)).toEqual([-(0.025 * 180) / Math.PI, (0.025 * 180) / Math.PI]);
    expect(lim.map((l) => l.lower)).toEqual([true, false]);
    expect(plotLimits(opts.find((o) => o.key === "coupling_d:1")!.quantity, [], [], null, [], [{ backlash: 0.05 }, { backlash: 0 }])).toEqual([]);
  });
});

// Rung W.7 (1.13.0): a pin's reaction (its two components along its
// normals) and a slot's (its one) are plotted per component and exported,
// the spring's peer surfaces.  Their table, PIN_PLOTTED, is held here to
// the output crate's own list (`REACTION_FIELDS` in
// crates/output/src/tendon.rs, read as text, as the couplings' are), and
// PIN_NOT_PLOTTED to `PIN_FIELDS` (the world sum the protocol does not
// send); the values are read from the frame's own column, in N.
describe("PIN_PLOTTED against tendon.npz's reaction arrays and the plot's menu (W.7)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const listOf = (name: string): string[] | null => {
    const m = new RegExp(`pub const ${name}: \\[&str; (\\d+)\\] = \\[([^\\]]*)\\];`).exec(src);
    if (!m) return null;
    const f = [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!);
    expect(f.length, name).toBe(Number(m[1]));
    return f;
  };
  const reactions = listOf("REACTION_FIELDS");
  const world = listOf("PIN_FIELDS");
  const pins = [
    { kind: "pin" as const, name: "coupler_rocker", normals: [[-0, 0, 1], [-1, -0, 0]] },
    { kind: "slot" as const, name: "slot", normals: [[0, 0, 1]] },
  ];
  const opts = quantityOptions(bodies, [{ name: "tie" }], null, null, null, null, null, pins);

  it("names every reaction array tendon.npz writes as its own quantity, and the world sum with its reason", () => {
    expect(reactions, "REACTION_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(world, "PIN_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(Object.keys(PIN_PLOTTED).sort()).toEqual([...reactions!].sort());
    for (const [a, kind] of Object.entries(PIN_PLOTTED)) expect(kind, a).toBe(a);
    expect([...PIN_KINDS].sort()).toEqual([...reactions!].sort());
    expect(Object.keys(PIN_NOT_PLOTTED).sort()).toEqual([...world!].sort());
    for (const a of [...reactions!, ...world!]) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED), Object.keys(RUNNER_PLOTTED), Object.keys(COUPLING_PLOTTED)), a).not.toContain(a);
  });

  it("offers a pin's two components along its normals and a slot's one, in N, read from the frame's own column", () => {
    const frame = { X: [], angle: [], cables: [], pins: [[0.102697416311855, -0.011900265512277018], [0.25]] };
    const shows: { key: string; label: string; want: number }[] = [
      { key: "pin_reaction:0:0", label: "coupler_rocker: pin reaction along (0 0 1), N", want: 0.102697416311855 },
      { key: "pin_reaction:0:1", label: "coupler_rocker: pin reaction along (-1 0 0), N", want: -0.011900265512277018 },
      { key: "slot_reaction:1", label: "slot: slot reaction along its normal, N", want: 0.25 },
    ];
    expect(opts.filter((o) => o.key.startsWith("pin_") || o.key.startsWith("slot_")).map((o) => o.key)).toEqual(shows.map((s) => s.key));
    for (const s of shows) {
      const o = opts.find((x) => x.key === s.key)!;
      expect(o.label).toBe(s.label);
      // the file's float64 as it came, not a float32's rounding
      expect(valueAt(o.quantity, 0, 1, () => frame, () => 0, bodies)).toBe(s.want);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, bodies)).toBeNull();
    }
  });

  it("exports each as a column in N, lbf under the imperial force; carried by its selection", () => {
    const heads = opts.filter((o) => o.key.startsWith("pin_") || o.key.startsWith("slot_")).map((o) => column(o, bodies, units()).header);
    expect(heads).toEqual(["coupler_rocker: pin reaction along (0 0 1) (N)", "coupler_rocker: pin reaction along (-1 0 0) (N)", "slot: slot reaction along its normal (N)"]);
    const imperial = { ...units(), force: "lbf" as const };
    for (const k of ["pin_reaction:0:1", "slot_reaction:1"]) {
      const c = column(opts.find((o) => o.key === k)!, bodies, imperial);
      expect(c.unit).toBe("lbf");
      expect(c.convert(N_PER_LBF)).toBeCloseTo(1, 12);
    }
    for (const k of PIN_KINDS) expect(LINE_KINDS).toContain(k);
  });

  it("names each component's table a file of its own, two normals that start alike included", () => {
    const two = quantityOptions(bodies, [], null, null, null, null, null, [{ kind: "pin", name: "p", normals: [[0, 0, 1], [0, 1, 0]] }]);
    const names = two.filter((o) => o.key.startsWith("pin_")).map((o) => tableName("run", "plot", o));
    expect(names).toEqual(["run_p_pin_reaction_along_0_0_1_.csv", "run_p_pin_reaction_along_0_1_0_.csv"]);
    expect(new Set(names).size).toBe(2);
  });
});

// Rung X.7 (1.14.0): a screw's turn and friction torque and a joint
// spring's moment and its joint's coordinate are plotted and exported, the
// slide's and the spring's peer surfaces.  Their table, SCREW_PLOTTED, is
// held here to the output crate's own lists (`SCREW_FIELDS` and
// `JOINT_SPRING_FIELDS` in crates/output/src/tendon.rs, read as text, as
// the pins' are); the values are read from the frame's own columns.
describe("SCREW_PLOTTED against tendon.npz's screw and joint spring arrays and the plot's menu (X.7)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const listOf = (name: string): string[] | null => {
    const m = new RegExp(`pub const ${name}: \\[&str; (\\d+)\\] = \\[([^\\]]*)\\];`).exec(src);
    if (!m) return null;
    const f = [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!);
    expect(f.length, name).toBe(Number(m[1]));
    return f;
  };
  const screwFields = listOf("SCREW_FIELDS");
  const springFields = listOf("JOINT_SPRING_FIELDS");
  const parts = { screws: ["Nut"], jointSprings: [{ name: "torsion", linear: false }, { name: "return", linear: true }] };
  const screwBodies: JointBody[] = [...bodies, { name: "Nut", kind: "screw", axis: [0, 0, 1], position: [0, 0, 0.1], quaternion: [0, 0, 0, 1], com: [0, 0, 0] }];
  const opts = quantityOptions(screwBodies, [{ name: "tie" }], null, null, null, null, null, null, parts);

  it("names every screw and joint spring array tendon.npz writes as its own quantity, and no other", () => {
    expect(screwFields, "SCREW_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(springFields, "JOINT_SPRING_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(Object.keys(SCREW_PLOTTED).sort()).toEqual([...screwFields!, ...springFields!].sort());
    for (const [a, kind] of Object.entries(SCREW_PLOTTED)) expect(kind, a).toBe(a);
    expect([...SCREW_KINDS].sort()).toEqual([...screwFields!, ...springFields!].sort());
    for (const a of [...screwFields!, ...springFields!]) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED), Object.keys(RUNNER_PLOTTED), Object.keys(COUPLING_PLOTTED), Object.keys(PIN_PLOTTED)), a).not.toContain(a);
  });

  it("offers a screw's turn and torque and each joint spring's moment and q in its joint's units, read from the frame's own column", () => {
    const frame = { X: [], angle: [], cables: [], screws: { turn: [3 * RAD_PER_TURN], torque: [0.0123] }, jointSprings: { moment: [-0.0567, 2.5], q: [Math.PI / 2, 0.004] } };
    const shows: { key: string; label: string; want: number }[] = [
      { key: "joint_spring_moment:0", label: "torsion: joint spring moment, N m", want: -0.0567 },
      { key: "joint_spring_q:0", label: "torsion: joint spring q, deg", want: 90 },
      { key: "joint_spring_moment:1", label: "return: joint spring force, N", want: 2.5 },
      { key: "joint_spring_q:1", label: "return: joint spring q, mm", want: 4 },
      { key: "screw_turn:0", label: "Nut: screw turn, turns", want: 3 },
      { key: "screw_torque:0", label: "Nut: screw friction torque, N m", want: 0.0123 },
    ];
    expect(opts.filter((o) => (SCREW_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => o.key)).toEqual(shows.map((s) => s.key));
    for (const s of shows) {
      const o = opts.find((x) => x.key === s.key)!;
      expect(o.label).toBe(s.label);
      expect(valueAt(o.quantity, 0, 1, () => frame, () => 0, screwBodies)).toBeCloseTo(s.want, 12);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, screwBodies)).toBeNull();
    }
    // the screw itself a linear joint with a turn: its travel and speed in
    // the settings' length (readout.ts isLinear), as a slide's
    expect(opts.find((o) => o.key === "coordinate:3")?.label).toBe("Nut: travel, mm");
    expect(opts.find((o) => o.key === "speed:3")?.label).toBe("Nut: speed, mm/s");
  });

  it("exports each as a column in its unit, lbf and lbf in under the imperial force, turns always; a joint spring's carried by its selection, a screw's by every body's table", () => {
    const heads = opts.filter((o) => (SCREW_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => column(o, screwBodies, units()).header);
    expect(heads).toEqual(["torsion: joint spring moment (N m)", "torsion: joint spring q (deg)", "return: joint spring force (N)", "return: joint spring q (mm)", "Nut: screw turn (turns)", "Nut: screw friction torque (N m)"]);
    const imperial = { ...units(), force: "lbf" as const };
    const c = (k: string) => column(opts.find((o) => o.key === k)!, screwBodies, imperial);
    expect(c("joint_spring_moment:1").unit).toBe("lbf");
    expect(c("joint_spring_moment:1").convert(N_PER_LBF)).toBeCloseTo(1, 12);
    expect(c("joint_spring_moment:0").unit).toBe("lbf in");
    expect(c("screw_torque:0").unit).toBe("lbf in");
    expect(c("screw_torque:0").convert(N_PER_LBF * M_PER_IN)).toBeCloseTo(1, 12);
    expect(c("screw_turn:0").unit).toBe("turns");
    expect(LINE_KINDS).toContain("joint_spring_moment");
    expect(LINE_KINDS).toContain("joint_spring_q");
    expect(LINE_KINDS).not.toContain("screw_turn");
    expect(LINE_KINDS).not.toContain("screw_torque");
  });
});

// Rung Y.8 (1.15.0): a contact's normal force, friction and gap are
// plotted and exported, the spring's peer surfaces.  Their table,
// CONTACT_PLOTTED, is held here to the output crate's own list
// (`CONTACT_FIELDS` in crates/output/src/tendon.rs, read as text, as the
// pins' are), with `contact_point` in CONTACT_NOT_PLOTTED with its reason;
// the values are read from the frame's own columns, the friction as its
// world vector's size.
describe("CONTACT_PLOTTED against tendon.npz's contact arrays and the plot's menu (Y.8)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const m = /pub const CONTACT_FIELDS: \[&str; (\d+)\] = \[([^\]]*)\];/.exec(src);
  const fields = m ? [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!) : null;
  const opts = quantityOptions(bodies, [{ name: "tie" }], null, null, null, null, null, null, null, ["nose_on_tooth"]);

  it("names every contact array tendon.npz writes, plotted or with its reason, and no other", () => {
    expect(fields, "CONTACT_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(fields!.length).toBe(Number(m![1]));
    expect([...Object.keys(CONTACT_PLOTTED), ...Object.keys(CONTACT_NOT_PLOTTED)].sort()).toEqual([...fields!].sort());
    for (const [a, kind] of Object.entries(CONTACT_PLOTTED)) expect(kind, a).toBe(a);
    expect([...CONTACT_KINDS].sort()).toEqual(Object.keys(CONTACT_PLOTTED).sort());
    for (const a of fields!) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED), Object.keys(RUNNER_PLOTTED), Object.keys(COUPLING_PLOTTED), Object.keys(PIN_PLOTTED), Object.keys(SCREW_PLOTTED)), a).not.toContain(a);
  });

  it("offers each contact's normal force, friction's size and gap, read from the frame's own columns", () => {
    const frame = { X: [], angle: [], cables: [], contacts: { normal: [19.99999999997651], friction: [[-6.1755290941889664e-18, 0, -1.600113555668735]], gap: [8.28155e-5] } };
    const shows: { key: string; label: string; want: number }[] = [
      { key: "contact_normal:0", label: "nose_on_tooth: contact normal force, N", want: 19.99999999997651 },
      { key: "contact_friction:0", label: "nose_on_tooth: contact friction, N", want: Math.hypot(-6.1755290941889664e-18, 0, -1.600113555668735) },
      // the gap in the settings' length, mm by default (a spring's length's rule)
      { key: "contact_gap:0", label: "nose_on_tooth: contact gap, mm", want: 8.28155e-5 * 1000 },
    ];
    expect(opts.filter((o) => (CONTACT_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => o.key)).toEqual(shows.map((s) => s.key));
    for (const s of shows) {
      const o = opts.find((x) => x.key === s.key)!;
      expect(o.label).toBe(s.label);
      expect(valueAt(o.quantity, 0, 1, () => frame, () => 0, bodies)).toBeCloseTo(s.want, 12);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, bodies)).toBeNull();
    }
    // the normal force the file's float64 as it came
    expect(valueAt(opts.find((o) => o.key === "contact_normal:0")!.quantity, 0, 1, () => frame, () => 0, bodies)).toBe(19.99999999997651);
    // none offered before the series names them
    expect(quantityOptions(bodies, [], null).some((o) => o.key.startsWith("contact_"))).toBe(false);
  });

  it("exports each as a column, N (lbf under the imperial force) and the settings' length; carried by its selection", () => {
    const heads = opts.filter((o) => (CONTACT_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => column(o, bodies, units()).header);
    expect(heads).toEqual(["nose_on_tooth: contact normal force (N)", "nose_on_tooth: contact friction (N)", "nose_on_tooth: contact gap (mm)"]);
    const imperial = { ...units(), force: "lbf" as const };
    for (const k of ["contact_normal:0", "contact_friction:0"]) {
      const c = column(opts.find((o) => o.key === k)!, bodies, imperial);
      expect(c.unit).toBe("lbf");
      expect(c.convert(N_PER_LBF)).toBeCloseTo(1, 12);
    }
    for (const k of CONTACT_KINDS) expect(LINE_KINDS).toContain(k);
  });
});

// Rung Z.7 (1.16.0): a law's force, gap and friction are plotted and
// exported, the contact's peer surfaces.  Their table, LAW_PLOTTED, is held
// here to the output crate's own lists (`LAW_FIELDS` and
// `LAW_FRICTION_FIELDS` in crates/output/src/tendon.rs, read as text, as
// the contacts' are), with the rest in LAW_NOT_PLOTTED with its reason.
// The force and gap are in body_b's unit: a slide's force and length, a
// hinge's moment and angle (`linear`, the joint spring's rule).
describe("LAW_PLOTTED against tendon.npz's law arrays and the plot's menu (Z.7)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const list = (name: string): string[] | null => {
    const m = new RegExp(`pub const ${name}: \\[&str; (\\d+)\\] = \\[([^\\]]*)\\];`).exec(src);
    if (!m) return null;
    const f = [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!);
    return f.length === Number(m[1]) ? f : null;
  };
  const fields = [...(list("LAW_FIELDS") ?? []), ...(list("LAW_FRICTION_FIELDS") ?? [])];
  // the cam's follower on a slide, the ratchet's pawl on a hinge
  const laws = [
    { name: "profile", linear: true },
    { name: "pawl", linear: false },
  ];
  const opts = quantityOptions(bodies, [{ name: "tie" }], null, null, null, null, null, null, null, null, laws);

  it("names every law array tendon.npz writes, plotted or with its reason, and no other", () => {
    expect(list("LAW_FIELDS"), "LAW_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(list("LAW_FRICTION_FIELDS"), "LAW_FRICTION_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect([...Object.keys(LAW_PLOTTED), ...Object.keys(LAW_NOT_PLOTTED)].sort()).toEqual([...fields].sort());
    for (const [a, kind] of Object.entries(LAW_PLOTTED)) expect(kind, a).toBe(a);
    expect([...LAW_KINDS].sort()).toEqual(Object.keys(LAW_PLOTTED).sort());
    for (const a of fields) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED), Object.keys(RUNNER_PLOTTED), Object.keys(COUPLING_PLOTTED), Object.keys(PIN_PLOTTED), Object.keys(SCREW_PLOTTED), Object.keys(CONTACT_PLOTTED)), a).not.toContain(a);
  });

  it("offers each law's force, gap and friction in body_b's units, read from the frame's own columns", () => {
    const frame = { X: [], angle: [], cables: [], laws: { force: [3.25, -0.0125], gap: [0.002, 0.1], friction: [0, 0.75] } };
    const shows: { key: string; label: string; want: number }[] = [
      { key: "law_force:0", label: "profile: law force, N", want: 3.25 },
      // a slide's gap in the settings' length, mm by default
      { key: "law_gap:0", label: "profile: law gap, mm", want: 0.002 * 1000 },
      { key: "law_friction:0", label: "profile: law friction, N", want: 0 },
      { key: "law_force:1", label: "pawl: law moment, N m", want: -0.0125 },
      // a hinge's gap in degrees by default
      { key: "law_gap:1", label: "pawl: law gap, deg", want: (0.1 * 180) / Math.PI },
      { key: "law_friction:1", label: "pawl: law friction, N", want: 0.75 },
    ];
    expect(opts.filter((o) => (LAW_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => o.key)).toEqual(shows.map((s) => s.key));
    for (const s of shows) {
      const o = opts.find((x) => x.key === s.key)!;
      expect(o.label).toBe(s.label);
      expect(valueAt(o.quantity, 0, 1, () => frame, () => 0, bodies)).toBeCloseTo(s.want, 12);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, bodies)).toBeNull();
    }
    // the force the file's float64 as it came
    expect(valueAt(opts.find((o) => o.key === "law_force:0")!.quantity, 0, 1, () => frame, () => 0, bodies)).toBe(3.25);
    // none offered before the series names them
    expect(quantityOptions(bodies, [], null).some((o) => o.key.startsWith("law_"))).toBe(false);
  });

  it("exports each as a column, in body_b's units (lbf and lbf in under the imperial force); carried by its selection", () => {
    const heads = opts.filter((o) => (LAW_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => column(o, bodies, units()).header);
    expect(heads).toEqual(["profile: law force (N)", "profile: law gap (mm)", "profile: law friction (N)", "pawl: law moment (N m)", "pawl: law gap (deg)", "pawl: law friction (N)"]);
    const imperial = { ...units(), force: "lbf" as const };
    for (const k of ["law_force:0", "law_friction:0", "law_friction:1"]) {
      const c = column(opts.find((o) => o.key === k)!, bodies, imperial);
      expect(c.unit).toBe("lbf");
      expect(c.convert(N_PER_LBF)).toBeCloseTo(1, 12);
    }
    const m = column(opts.find((o) => o.key === "law_force:1")!, bodies, imperial);
    expect(m.unit).toBe("lbf in");
    expect(m.convert(N_PER_LBF * M_PER_IN)).toBeCloseTo(1, 12);
    for (const k of LAW_KINDS) expect(LINE_KINDS).toContain(k);
  });
});

// Rung AA.7 (1.17.0): each body's joint reaction, force and moment, is
// plotted at its size and exported, the cord's tension's and the
// contact's peer surfaces.  Their table, REACTION_PLOTTED, is held here to
// the output crate's own list (`JOINT_REACTION_FIELDS` in
// crates/output/src/tendon.rs, read as text, as the laws' are); the values
// are each world vector's length, read from the frame's own entry (a
// contact's friction's rule); not a line's quantities: a body's, carried
// in the read-out table with every body's (a screw's rule).
describe("REACTION_PLOTTED against tendon.npz's joint reactions and the plot's menu (AA.7)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const m = /pub const JOINT_REACTION_FIELDS: \[&str; (\d+)\] = \[([^\]]*)\];/.exec(src);
  const fields = m ? [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!) : null;
  // chain_reactions' bodies, as meta.reactions names them: every body
  const names = ["Frame", "Link1", "Link2"];
  const opts = quantityOptions(bodies, [{ name: "tie" }], null, null, null, null, null, null, null, null, null, names);
  // chain_reactions' frame 0 (tendon.npz, the statics at the scene's
  // pose): Link2's force its weight, its mass times gravity
  const M2 = 0.05;
  const G = 9.81;
  const frame = {
    X: [],
    angle: [],
    cables: [],
    reactions: {
      force: [
        [0, 0, -0.2],
        [3, -4, 0],
        [0, 0, M2 * G],
      ] as [number, number, number][],
      moment: [
        [0, 0.06, 0],
        [0, -0.012, 0.005],
        [0, -0.024525, 0],
      ] as [number, number, number][],
    },
  };

  it("names every joint reaction array tendon.npz writes, plotted, and no other", () => {
    expect(fields, "JOINT_REACTION_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(fields!.length).toBe(Number(m![1]));
    expect(Object.keys(REACTION_PLOTTED).sort()).toEqual([...fields!].sort());
    for (const [a, kind] of Object.entries(REACTION_PLOTTED)) expect(kind, a).toBe(a);
    expect([...REACTION_KINDS].sort()).toEqual(Object.keys(REACTION_PLOTTED).sort());
    for (const a of fields!) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED), Object.keys(RUNNER_PLOTTED), Object.keys(COUPLING_PLOTTED), Object.keys(PIN_PLOTTED), Object.keys(SCREW_PLOTTED), Object.keys(CONTACT_PLOTTED), Object.keys(LAW_PLOTTED)), a).not.toContain(a);
  });

  it("offers each body's reaction force and moment at their size, read from the frame's own entry", () => {
    const shows: { key: string; label: string; want: number }[] = [];
    names.forEach((n, k) => {
      shows.push({ key: `reaction_force:${k}`, label: `${n}: joint reaction force's size, N`, want: Math.hypot(...frame.reactions.force[k]!) });
      shows.push({ key: `reaction_moment:${k}`, label: `${n}: joint reaction moment's size, N m`, want: Math.hypot(...frame.reactions.moment[k]!) });
    });
    expect(opts.filter((o) => (REACTION_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => o.key)).toEqual(shows.map((s) => s.key));
    for (const s of shows) {
      const o = opts.find((x) => x.key === s.key)!;
      expect(o.label).toBe(s.label);
      expect(valueAt(o.quantity, 0, 1, () => frame, () => 0, bodies)).toBe(s.want);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, bodies)).toBeNull();
    }
    // Link1's force a 3-4-5 vector: its size 5, not a component
    expect(valueAt({ kind: "reaction_force", reaction: 1 }, 0, 1, () => frame, () => 0, bodies)).toBe(5);
    // Link2's its weight, m g
    expect(valueAt({ kind: "reaction_force", reaction: 2 }, 0, 1, () => frame, () => 0, bodies)).toBe(M2 * G);
    // a body past the series' list, or a vector with a null in it: a gap
    expect(valueAt({ kind: "reaction_force", reaction: 3 }, 0, 1, () => frame, () => 0, bodies)).toBeNull();
    const holed = { ...frame, reactions: { force: [[NaN, 0, 1]] as [number, number, number][], moment: [[0, 0, 0]] as [number, number, number][] } };
    expect(valueAt({ kind: "reaction_force", reaction: 0 }, 0, 1, () => holed, () => 0, bodies)).toBeNull();
    expect(valueAt({ kind: "reaction_moment", reaction: 0 }, 0, 1, () => holed, () => 0, bodies)).toBe(0);
    // none offered before the series names them
    expect(quantityOptions(bodies, [], null).some((o) => o.key.startsWith("reaction_"))).toBe(false);
  });

  it("exports each as a column, N and N m (lbf and lbf in under the imperial force); carried by every body's read-out table", () => {
    const heads = opts.filter((o) => (REACTION_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => column(o, bodies, units()).header);
    expect(heads).toEqual(names.flatMap((n) => [`${n}: joint reaction force's size (N)`, `${n}: joint reaction moment's size (N m)`]));
    const imperial = { ...units(), force: "lbf" as const };
    const f = column(opts.find((o) => o.key === "reaction_force:1")!, bodies, imperial);
    expect(f.unit).toBe("lbf");
    expect(f.convert(N_PER_LBF)).toBeCloseTo(1, 12);
    const mo = column(opts.find((o) => o.key === "reaction_moment:1")!, bodies, imperial);
    expect(mo.unit).toBe("lbf in");
    expect(mo.convert(N_PER_LBF * M_PER_IN)).toBeCloseTo(1, 12);
    for (const k of REACTION_KINDS) expect(LINE_KINDS).not.toContain(k);
  });
});

// A belt (rung AB.7, 1.18.0): its peer is the cable.  Its tension is a
// cable's, the largest along it, the closing segment (node n - 1 back to
// node 0) included, plotted and exported as a cord's; its slip over a
// pulley is the `slide` column (AB's ruling 8 (a)), which keeps the reason
// it is not plotted, naming the belt.
describe("a belt's tension and slip (AB.7)", () => {
  const cords = [{ name: "hold" }, { name: "slip" }];
  const opts = quantityOptions(bodies, cords, meta);
  it("offers each belt's tension as a cable's", () => {
    expect(opts.filter((o) => o.quantity.kind === "tension").map((o) => [o.key, o.label])).toEqual([
      ["tension:0", "hold: tension, the largest along it, N"],
      ["tension:1", "slip: tension, the largest along it, N"],
    ]);
  });
  it("plots the largest along it, the closing segment's where that is the largest", () => {
    // belt_slip's polyline, 7 points: 6 tensions, the last two the closing
    // segment's (its slack side: here, as when the belt runs backwards, the
    // tight one)
    const frame = { X: [], angle: [], cables: [{ points: [], tension: [2, 5, 5, 5, 9.5, 9.5] }, { points: [], tension: [9.5, 5, 5, 5, 2, 2] }] };
    const at = (k: string): number | null => valueAt(opts.find((x) => x.key === k)!.quantity, 0, 1, () => frame as never, () => 0, bodies);
    expect(at("tension:0")).toBe(9.5);
    expect(at("tension:1")).toBe(9.5);
  });
  it("exports it as a cable's column, N or lbf", () => {
    const o = opts.find((x) => x.key === "tension:1")!;
    expect(column(o, bodies, units()).header).toBe("slip: tension, the largest along it (N)");
    expect(LINE_KINDS).toContain("tension");
  });
  it("keeps the slide's stated skip, which names the belt's slip", () => {
    expect(Object.keys(PLOTTED)).not.toContain("slide");
    expect(NOT_PLOTTED.slide).toMatch(/belt's slip over its pulley/);
    expect(NOT_PLOTTED.slide).toMatch(/route_slip/);
  });
});

// Rung AC.9 (1.19.0): a body of more than one coordinate's columns of q and
// v (meta.coords, rung AC.7), each coordinate and its rate plotted and
// exported (the hinge's peer surfaces), from `/api/turns?coords=1` (rung
// AC.8), the file's own numbers; and each drive on one of its coordinates
// a quantity of its own, named by it (AC.8's verify note 1: gimbal's two
// drives on Platform were one key and one label).  The bodies are the
// ladder's gimbal (a universal driven on a and b) and a cylindrical driven
// on its travel; the frame is what the gimbal's run answered at frame 101.
describe("COORDS_PLOTTED against the plot's menu and the CSV (AC.9)", () => {
  const coordBodies: JointBody[] = [
    ...bodies,
    { name: "Platform", kind: "universal", axis: null, position: [0, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0.01, 0] },
    { name: "Shaft", kind: "cylindrical", axis: [0, 1, 0], position: [0.3, 0, 0], quaternion: [0, 0, 0, 1], com: [0, 0, 0] },
  ];
  const P = coordBodies.length - 2;
  const S = coordBodies.length - 1;
  const coordsBodies = [
    { body: "Platform", kind: "universal", names: ["Platform:a", "Platform:b"] },
    { body: "Shaft", kind: "cylindrical", names: ["Shaft:turn", "Shaft:travel"] },
  ];
  const cmeta = {
    dofs: [
      { body: "Car", driven: false },
      { body: "Arm", driven: true },
      { body: "Platform", driven: true, coord: "a" },
      { body: "Platform", driven: true, coord: "b" },
      { body: "Shaft", driven: false, coord: "turn" },
      { body: "Shaft", driven: true, coord: "travel" },
    ],
    stops: [],
  };
  const opts = quantityOptions(coordBodies, [], cmeta, null, null, null, null, null, null, null, null, null, coordsBodies);
  const frame = { X: [], angle: [], cables: [], coords: { q: [[1.0150000000000001, 0.488], [0.25, 0.004]], v: [[1.5000000000000568, -1.1999999999998678], [-2, 0.01]] } };

  it("reads q and v, rows of PLOTTED too, as a quantity a coordinate for a body of several", () => {
    for (const a of Object.keys(COORDS_PLOTTED)) expect(Object.keys(PLOTTED), a).toContain(a);
    expect(Object.values(COORDS_PLOTTED).sort()).toEqual([...COORD_KINDS].sort());
    // the body's one coordinate and speed are not offered: it has none
    expect(opts.some((o) => (o.quantity.kind === "coordinate" || o.quantity.kind === "speed") && (o.quantity.body === P || o.quantity.body === S))).toBe(false);
  });

  it("offers each coordinate and its rate in its unit, read from the frame's own column, a gap where not read", () => {
    const deg = (r: number): number => (r * 180) / Math.PI;
    const shows: { key: string; label: string; want: number; head: string }[] = [
      { key: `coord:${P}:0`, label: "Platform: a, deg", want: deg(1.0150000000000001), head: "Platform: a (deg)" },
      { key: `coord_rate:${P}:0`, label: "Platform: a rate, deg/s", want: deg(1.5000000000000568), head: "Platform: a rate (deg/s)" },
      { key: `coord:${P}:1`, label: "Platform: b, deg", want: deg(0.488), head: "Platform: b (deg)" },
      { key: `coord_rate:${P}:1`, label: "Platform: b rate, deg/s", want: deg(-1.1999999999998678), head: "Platform: b rate (deg/s)" },
      { key: `coord:${S}:0`, label: "Shaft: turn, deg", want: deg(0.25), head: "Shaft: turn (deg)" },
      { key: `coord_rate:${S}:0`, label: "Shaft: turn rate, deg/s", want: deg(-2), head: "Shaft: turn rate (deg/s)" },
      { key: `coord:${S}:1`, label: "Shaft: travel, mm", want: 4, head: "Shaft: travel (mm)" },
      { key: `coord_rate:${S}:1`, label: "Shaft: travel rate, mm/s", want: 10, head: "Shaft: travel rate (mm/s)" },
    ];
    expect(opts.filter((o) => (COORD_KINDS as readonly string[]).includes(o.quantity.kind)).map((o) => o.key)).toEqual(shows.map((s) => s.key));
    for (const s of shows) {
      const o = opts.find((x) => x.key === s.key)!;
      expect(o.label).toBe(s.label);
      expect(valueAt(o.quantity, 0, 1, () => frame, () => 0, coordBodies)).toBeCloseTo(s.want, 9);
      expect(valueAt(o.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, coordBodies)).toBeNull();
      // exported as a column in its unit, carried by the read-out table
      // with every body's (not a line's)
      expect(column(o, coordBodies, units()).header).toBe(s.head);
      expect(LINE_KINDS).not.toContain(o.quantity.kind);
    }
  });

  it("offers each drive on one of a body's coordinates under a key and a label of its own, in its coordinate's unit; a one-coordinate drive's as it was", () => {
    const drives = opts.filter((o) => o.quantity.kind === "drive").map((o) => [o.key, o.label]);
    expect(drives).toEqual([
      ["drive:2", "Arm: drive, N m"],
      [`drive:${P}:a`, "Platform: drive on a, N m"],
      [`drive:${P}:b`, "Platform: drive on b, N m"],
      [`drive:${S}:travel`, "Shaft: drive on travel, N"],
    ]);
    expect(new Set(opts.map((o) => o.key)).size, "every key its own").toBe(opts.length);
    const imperial = { ...units(), force: "lbf" as const };
    const travel = column(opts.find((o) => o.key === `drive:${S}:travel`)!, coordBodies, imperial);
    expect(travel.unit).toBe("lbf");
    expect(travel.convert(N_PER_LBF)).toBeCloseTo(1, 12);
    const a = column(opts.find((o) => o.key === `drive:${P}:a`)!, coordBodies, imperial);
    expect(a.unit).toBe("lbf in");
    expect(a.convert(N_PER_LBF * M_PER_IN)).toBeCloseTo(1, 12);
    // its value the column's own (the dof's), not the body's first
    const f = { X: [], angle: [], cables: [], joints: { drive: [0, 0, 0.1, 0.2, 0.3, 0.4], force: [] } };
    expect(valueAt(opts.find((o) => o.key === `drive:${P}:b`)!.quantity, 0, 1, () => f, () => 0, coordBodies)).toBe(0.2);
  });
});

// Rung AD.7 (1.20.0): a force law's force and length are plotted per force
// law and exported, the spring's peer surfaces.  FORCE_PLOTTED is held here
// to the output crate's own list (`FORCE_FIELDS` in
// crates/output/src/tendon.rs, read as text, as the laws' are): every array
// of a force law is plotted, none left out.  The force in the settings'
// force unit (N or lbf), the length in its length unit (mm or in), each the
// file's number turned.
describe("FORCE_PLOTTED against tendon.npz's force law arrays and the plot's menu (AD.7)", () => {
  const src = fs.readFileSync(path.resolve(__dirname, "..", "..", "crates", "output", "src", "tendon.rs"), "utf8");
  const m = /pub const FORCE_FIELDS: \[&str; (\d+)\] = \[([^\]]*)\];/.exec(src);
  const fields = m ? [...m[2]!.matchAll(/"([a-z_]+)"/g)].map((x) => x[1]!) : [];
  const forces = ["catch", "pad"];
  const opts = quantityOptions(bodies, [], null, null, null, null, null, null, null, null, null, null, null, forces);

  it("names every force law array tendon.npz writes, each as its own quantity, and no other", () => {
    expect(m, "FORCE_FIELDS in crates/output/src/tendon.rs").not.toBeNull();
    expect(fields.length).toBe(Number(m![1]));
    expect(Object.keys(FORCE_PLOTTED).sort()).toEqual([...fields].sort());
    for (const [a, kind] of Object.entries(FORCE_PLOTTED)) expect(kind, a).toBe(a);
    expect([...FORCE_LAW_KINDS].sort()).toEqual([...fields].sort());
    for (const a of fields) expect(Object.keys(PLOTTED).concat(Object.keys(NOT_PLOTTED)), a).not.toContain(a);
  });

  it("offers each force law's two, named by it, read from its own column of the series", () => {
    const offered = new Set(opts.map((o) => o.quantity.kind));
    for (const k of FORCE_LAW_KINDS) expect(offered.has(k), k).toBe(true);
    const frame = { X: [], angle: [], cables: [], forces: { force: [6.12094, -0.981], length: [0.00171618, 0.009019] } };
    const shows: Record<string, { words: RegExp; want: number }> = {
      "force_law_force:1": { words: /^pad: force law force, N$/, want: -0.981 },
      "force_law_length:1": { words: /^pad: force law length, mm$/, want: 9.019 },
      "force_law_force:0": { words: /^catch: force law force, N$/, want: 6.12094 },
      "force_law_length:0": { words: /^catch: force law length, mm$/, want: 1.71618 },
    };
    for (const [key, want] of Object.entries(shows)) {
      const o = opts.find((x) => x.key === key);
      expect(o, key).toBeDefined();
      expect(o!.label).toMatch(want.words);
      expect(valueAt(o!.quantity, 0, 1, () => frame, () => 0, bodies)!).toBeCloseTo(want.want, 12);
      // a frame without the series is a gap, never a zero
      expect(valueAt(o!.quantity, 0, 1, () => ({ X: [], angle: [], cables: [] }), () => 0, bodies)).toBeNull();
    }
    // a run with none offers none
    expect(quantityOptions(bodies, [], null).some((o) => o.key.startsWith("force_law_"))).toBe(false);
  });

  it("exports each as a column in its unit, carried by its own selection, in N and in lbf", () => {
    const heads = opts.filter((o) => o.key.endsWith(":0")).map((o) => column(o, bodies, units()).header);
    expect(heads).toEqual(["catch: force law force (N)", "catch: force law length (mm)"]);
    const lbf = { ...units(), force: "lbf" as const, length: "in" as const };
    const f = column(opts.find((o) => o.key === "force_law_force:0")!, bodies, lbf);
    expect(f.unit).toBe("lbf");
    expect(f.convert(N_PER_LBF)).toBeCloseTo(1, 15);
    // the length in a spring's length's unit, whatever the settings say
    const spring = quantityOptions(bodies, [], null, { names: ["hang"] }).find((o) => o.key === "spring_length:0")!;
    expect(column(opts.find((o) => o.key === "force_law_length:0")!, bodies, lbf).unit).toBe(column(spring, bodies, lbf).unit);
    for (const k of FORCE_LAW_KINDS) expect(LINE_KINDS).toContain(k);
  });
});
