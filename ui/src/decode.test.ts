// The TypeScript decoders against the server's bytes, so a drift between
// the two sides fails here.  The chunk and mesh fixtures (chunk.bin and
// mesh.bin, with the values they hold in chunk.json and mesh.json) are
// frozen bytes from 2026-11-11, decoded here as the server's frozen
// responses are held by crates/viewer/tests/v_reference.rs: the format
// may not drift from them.  The other JSON fixtures are the server's
// answers now, held to the server where they are written: display.json
// by crates/viewer/tests/display.rs under INVOLVE_WRITE_DOCS=1, and
// looks_run.json, looks_nodes.json and springs_turns.json by
// crates/viewer/tests/springs.rs under INVOLVE_WRITE_FIXTURES=1.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { DecodeError, decodeChunk, decodeMesh } from "./decode";
import {
  type NodesAnswer,
  type RunSummary,
  decodeColor,
  decodeDisplay,
  decodeSprings,
  nodesUrl,
  runColors,
  runUrl,
  springLooks,
  turnsUrl,
} from "./api";

const here = new URL("./fixtures/", import.meta.url);
function bin(name: string): ArrayBuffer {
  const b = readFileSync(new URL(name, here));
  // a fresh, exactly-sized ArrayBuffer (Node's Buffer may share a larger pool)
  return b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer;
}
interface Want {
  header: { first: number; count: number; bodies: number; cables: number };
  frames: { frame: number; t: number; X: number[]; Q: number[]; angle: number[];
    cables: { points: number[]; tension: number[]; state: number[] }[] }[];
}
const want = JSON.parse(readFileSync(new URL("chunk.json", here), "utf8")) as Want;

describe("decodeChunk", () => {
  const chunk = decodeChunk(bin("chunk.bin"));

  it("reads the header", () => {
    expect(chunk.header).toMatchObject(want.header);
    expect(chunk.frames.length).toBe(want.header.count);
  });

  it("reads every field of every record, float32-exact", () => {
    chunk.frames.forEach((f, k) => {
      const w = want.frames[k]!;
      expect(f.frame).toBe(w.frame);
      expect(f.t).toBe(w.t);
      expect(Array.from(f.X)).toEqual(w.X);
      expect(Array.from(f.Q)).toEqual(w.Q);
      expect(Array.from(f.angle)).toEqual(w.angle);
      expect(f.cables.length).toBe(w.cables.length);
      f.cables.forEach((c, j) => {
        const wc = w.cables[j]!;
        expect(Array.from(c.points)).toEqual(wc.points);
        expect(Array.from(c.tension)).toEqual(wc.tension);
        expect(Array.from(c.state)).toEqual(wc.state);
      });
    });
  });

  it("walks records whose cables change length (1, 2, 5 points)", () => {
    expect(chunk.frames.map((f) => f.cables[1]!.points.length / 3)).toEqual([1, 2, 5]);
    expect(chunk.frames.map((f) => f.cables[1]!.tension.length)).toEqual([0, 1, 4]);
  });

  it("refuses what is not a chunk, and a record the offsets contradict", () => {
    expect(() => decodeChunk(new ArrayBuffer(16))).toThrow(DecodeError);
    const b = bin("chunk.bin");
    const dv = new DataView(b);
    const hl = dv.getUint32(4, true);
    const off1 = 8 + hl + 4; // offsets[1]: the end of record 0
    dv.setUint32(off1, dv.getUint32(off1, true) + 4, true);
    expect(() => decodeChunk(b)).toThrow(/offsets say/);
  });
});

describe("decodeMesh", () => {
  it("reads vertices and faces", () => {
    const w = JSON.parse(readFileSync(new URL("mesh.json", here), "utf8")) as { vertices: number[]; faces: number[] };
    const m = decodeMesh(bin("mesh.bin"));
    expect(Array.from(m.vertices)).toEqual(w.vertices);
    expect(Array.from(m.faces)).toEqual(w.faces);
  });
  it("refuses a truncated mesh", () => {
    expect(() => decodeMesh(bin("mesh.bin").slice(0, 40))).toThrow(DecodeError);
  });
});

// 1.7.0: the protocol's growths for springs and looks, decoded from the
// server's own answers (`fixtures/*.json`, written by
// `crates/viewer/tests/springs.rs`' `the_apps_fixtures_are_this_servers_answers`,
// which fails when they differ from what the server answers now).

function json(name: string): unknown {
  return JSON.parse(readFileSync(new URL(name, here), "utf8"));
}

describe("decodeSprings (/api/turns?springs=1)", () => {
  const answer = json("springs_turns.json") as { count: number; springs: { name: string; force: number[]; length: number[] }[] };
  const got = decodeSprings(answer)!;

  it("reads every spring's force and length a frame, as the answer gives them", () => {
    expect(got.meta.names).toEqual(answer.springs.map((s) => s.name));
    expect(got.frames.length).toBe(answer.count);
    got.frames.forEach((f, k) => {
      expect(f.force).toEqual(answer.springs.map((s) => s.force[k]));
      expect(f.length).toEqual(answer.springs.map((s) => s.length[k]));
    });
  });

  it("is null for an answer without springs, and NaN for a value it lacks", () => {
    const { springs: _, ...plain } = answer;
    expect(decodeSprings(plain)).toBeNull();
    expect(decodeSprings(null)).toBeNull();
    const short = decodeSprings({ count: 2, springs: [{ name: "s", force: [1, null], length: [0.1] }] })!;
    expect(short.frames[1]!.force[0]).toBeNaN();
    expect(short.frames[1]!.length[0]).toBeNaN();
    expect(decodeSprings({ count: 4, springs: [] })!.frames).toEqual(Array.from({ length: 4 }, () => ({ force: [], length: [] })));
  });
});

describe("looks (/api/run and /api/nodes with looks=1)", () => {
  it("reads each body's and cable's scene colour, null where the scene gives none", () => {
    const run = json("looks_run.json") as RunSummary;
    const c = runColors(run);
    expect(c.bodies.length).toBe(run.bodies.length);
    expect(c.cables.length).toBe(run.cables.length);
    // the design fixture colours one body and its cord, by the scene's words
    expect(c.bodies.filter((x) => x !== null).length).toBeGreaterThan(0);
    run.bodies.forEach((b, i) => expect(c.bodies[i]).toBe(b.color ?? null));
    run.cables.forEach((b, i) => expect(c.cables[i]).toBe(b.color ?? null));
    // the kind's colour is still there, and is not the scene's
    expect(run.bodies.every((b) => typeof b.colour === "string")).toBe(true);
  });

  it("reads a spring's sizes and colour, null where the scene gives none", () => {
    const nodes = json("looks_nodes.json") as NodesAnswer;
    const sp = nodes.springs!;
    expect(sp.length).toBeGreaterThan(0);
    for (const s of sp) {
      const l = springLooks(s);
      expect(l).toEqual({ diameter: s.diameter, wire_diameter: s.wire_diameter, turns: s.turns, color: s.color });
      expect(l.diameter).not.toBeNull();
    }
    const bare = springLooks({ ...sp[0]!, diameter: undefined, wire_diameter: null, turns: -1, color: "red" });
    expect(bare).toEqual({ diameter: null, wire_diameter: null, turns: null, color: null });
  });

  it("takes a colour only as #rrggbb", () => {
    expect(decodeColor("#c0FFee")).toBe("#c0FFee");
    for (const v of ["#c0ffe", "c0ffee", "#c0ffeee", "red", 7, null, undefined]) expect(decodeColor(v)).toBeNull();
  });

  it("asks for them only when told, so the app's requests are as before", () => {
    expect(runUrl("0/a b")).toBe("/api/run?run=0%2Fa%20b&chain=1");
    expect(runUrl("0/a", true)).toBe("/api/run?run=0%2Fa&chain=1&looks=1");
    expect(nodesUrl("0/a", true, true)).toBe("/api/nodes?run=0%2Fa&bends=1&springs=1");
    expect(nodesUrl("0/a", true, true, true)).toBe("/api/nodes?run=0%2Fa&bends=1&springs=1&looks=1");
    expect(nodesUrl("0/a", false, false, true)).toBe("/api/nodes?run=0%2Fa");
    expect(turnsUrl("0/a", 0, 5, true)).toBe("/api/turns?run=0%2Fa&start=0&count=5&joints=1&rates=1");
    expect(turnsUrl("0/a", 0, 5, true, true)).toBe("/api/turns?run=0%2Fa&start=0&count=5&joints=1&rates=1&springs=1");
  });
});

// 1.23.0: `display=1`'s fields, decoded into each kind's info from the server's own
// answers (fixtures/display.json, held to the server by crates/viewer/tests/display.rs'
// the_apps_fixture_is_the_servers_answer)
describe("display fields (display=1, 1.23.0)", () => {
  const doc = JSON.parse(readFileSync(new URL("display.json", here), "utf8")) as Record<string, unknown>;
  const list = (key: string, name: string): unknown[] => {
    const v = (doc[key] as Record<string, unknown> | undefined)?.[name];
    return Array.isArray(v) ? (v as unknown[]) : [];
  };
  const first = (key: string, name: string): unknown => list(key, name)[0];

  it("decodes each kind's fields from the server's answer", () => {
    expect(decodeDisplay("coupling", first("coupling", "couplings"))).toEqual({
      face_width: 0.005,
      teeth_a: 20,
      teeth_b: 40,
      radius_a: 0.01,
      radius_b: null,
      color: "#00ff00",
    });
    // the radii that derive a ratio are the ones drawn
    const second = list("coupling", "couplings")[1];
    expect(decodeDisplay("coupling", second)).toEqual({ face_width: 0.006, teeth_a: null, teeth_b: null, radius_a: 0.01, radius_b: 0.025, color: null });
    expect(decodeDisplay("contact", first("contact_stop", "contacts"))).toEqual({ color: "#ff8800" });
    expect(decodeDisplay("stop", first("contact_stop", "stops"))).toEqual({ depth: 0.003, color: "#0088ff" });
    // a force law's scene colour is scene_color; its color is looks=1's palette colour
    const force = first("force", "forces") as Record<string, unknown>;
    expect(force.color).not.toBe("#ff0000");
    expect(decodeDisplay("force", force)).toEqual({ size: 0.012, color: "#ff0000" });
    expect(decodeDisplay("pin", first("pin", "pins"))).toEqual({ diameter: 0.003 });
    // a slot's own answer, not a pin's
    expect(decodeDisplay("slot", first("slot", "slots"))).toEqual({ diameter: 0.002 });
    expect(decodeDisplay("screw", first("screw", "screws"))).toEqual({ diameter: 0.01 });
    const nodes = (key: string) => (list(key, "cables") as { nodes: Record<string, unknown>[] }[]).flatMap((c) => c.nodes);
    const wrap = nodes("wrap").filter((n) => n.type === "wrap");
    expect(wrap.map((n) => decodeDisplay("wrap", n))).toContainEqual({ width: 0.004, color: "#123456" });
    // a wrap the scene gave none: null each, so the rule draws it
    expect(wrap.map((n) => decodeDisplay("wrap", n))).toContainEqual({ width: null, color: null });
    const drum = nodes("drum").find((n) => n.type === "drum");
    expect(decodeDisplay("drum", drum)).toEqual({ length: 0.02, color: "#abcdef" });
    const cables = doc.run_cables as unknown[];
    expect(decodeDisplay("cable", cables[0])).toEqual({ width: 0.006 });
  });

  it("drops a malformed field to null, never a half-read value", () => {
    const bad = {
      face_width: -0.005,
      teeth_a: 20.5,
      teeth_b: "40",
      drawn_radius_a: Number.NaN,
      drawn_radius_b: Infinity,
      color: "red",
    };
    expect(decodeDisplay("coupling", bad)).toEqual({ face_width: null, teeth_a: null, teeth_b: null, radius_a: null, radius_b: null, color: null });
    expect(decodeDisplay("stop", { depth: 0, color: "#12345" })).toEqual({ depth: null, color: null });
    expect(decodeDisplay("pin", { diameter: null })).toEqual({ diameter: null });
    expect(decodeDisplay("force", { size: [1], scene_color: "#1234567" })).toEqual({ size: null, color: null });
    // the good beside the bad: each field on its own
    expect(decodeDisplay("wrap", { width: 0.002, color: "#zzzzzz" })).toEqual({ width: 0.002, color: null });
    // not an object at all, or an answer without display=1: every field null
    for (const e of [null, undefined, 3, "x", []]) {
      expect(decodeDisplay("drum", e)).toEqual({ length: null, color: null });
    }
    expect(decodeDisplay("coupling", {})).toEqual({
      face_width: null,
      teeth_a: null,
      teeth_b: null,
      radius_a: null,
      radius_b: null,
      color: null,
    });
  });

  it("ignores a newer release's unknown field", () => {
    const entry = { ...(first("contact_stop", "stops") as Record<string, unknown>), bevel: 0.001, pattern: "hatched" };
    const got = decodeDisplay("stop", entry);
    expect(got).toEqual({ depth: 0.003, color: "#0088ff" });
    expect(Object.keys(got)).toEqual(["depth", "color"]);
  });

  it("asks /api/run for the cords' widths only when told to", () => {
    expect(runUrl("0/a")).toBe("/api/run?run=0%2Fa&chain=1");
    expect(runUrl("0/a", true, true)).toBe("/api/run?run=0%2Fa&chain=1&looks=1&display=1");
    expect(runUrl("0/a", false, true)).toBe("/api/run?run=0%2Fa&chain=1&display=1");
  });
});

// 1.23.0: the app asks `/api/nodes` for the display fields (the
// server's since then).  A server before 1.23.0 reads only the parameters
// it knows (app.rs with_run) and answers without them, each part then drawn
// by the rule; one that refuses `display` (422) is asked again once
// without it, every other parameter as before, and not again by that
// call (a refusal does not cost a request at each of the chain's layers).
import { afterEach, vi } from "vitest";
import { getNodes, refusesParam, ApiError } from "./api";

describe("the nodes asked with display=1 (1.23.0)", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("tells a refusal of a parameter by its name (the server's loc)", () => {
    const e = new ApiError(422, "422 [object Object]", [{ type: "int_parsing", loc: ["query", "display"] }]);
    expect(refusesParam(e, "display")).toBe(true);
    expect(refusesParam(e, "springs")).toBe(false);
    expect(refusesParam(new ApiError(422, "422 x", "text"), "display")).toBe(false);
    expect(refusesParam(new ApiError(404, "404", [{ loc: ["query", "display"] }]), "display")).toBe(false);
    expect(refusesParam(new Error("x"), "display")).toBe(false);
  });

  // 2.0.0: `draw=1` asked after it (symbols.ts); 2.0.0: `form=1` after that (spring.ts);
  // 2.0.0: `sizes=1` last (api.ts decodeSizes)
  it("puts display=1 last, and leaves every other request as it was", () => {
    const every = nodesUrl("0/a", true, true, true, true, true, true, true, true, true);
    expect(nodesUrl("0/a", true, true, true, true, true, true, true, true, true, true)).toBe(`${every}&display=1&draw=1&form=1&sizes=1`);
    expect(nodesUrl("0/a", true, true, true, true, true, true, true, true, true, false)).toBe(every);
  });

  it("asks again without display where the server refuses it by name, and with it otherwise", async () => {
    const asked: string[] = [];
    const answer = { cables: [], exact: true };
    const refusal = (name: string): Response => new Response(JSON.stringify({ detail: [{ type: "int_parsing", loc: ["query", name], msg: "refused" }] }), { status: 422 });
    const old = (url: string): Response => (url.includes("display=") ? refusal("display") : new Response(JSON.stringify(answer), { status: 200 }));
    vi.stubGlobal("fetch", async (url: string) => {
      asked.push(url);
      return old(url);
    });
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    expect(await getNodes("0/a", true, true, true, true, true, true, true, true, true, true)).toEqual(answer);
    const plain = nodesUrl("0/a", true, true, true, true, true, true, true, true, true).replace(/^\//, "");
    expect(asked).toEqual([`${plain}&display=1&draw=1&form=1&sizes=1`, plain]);
    asked.length = 0;
    vi.stubGlobal("fetch", async (url: string) => {
      asked.push(url);
      return new Response(JSON.stringify(answer), { status: 200 });
    });
    await getNodes("0/a", true, true, true, true, true, true, true, true, true, true);
    expect(asked).toEqual([`${plain}&display=1&draw=1&form=1&sizes=1`]);
    // a refusal of another parameter (an old server's `springs`) is that
    // parameter's layer's: display kept, one refusal (spring.spec's count)
    asked.length = 0;
    vi.stubGlobal("fetch", async (url: string) => {
      asked.push(url);
      return /[?&]springs=/.test(url) ? refusal("springs") : new Response(JSON.stringify(answer), { status: 200 });
    });
    await getNodes("0/a", true, true, true, true, true, true, true, true, true, true);
    expect(asked.filter((u) => /[?&]springs=/.test(u)).length).toBe(1);
    expect(asked.every((u) => u.endsWith("&display=1&draw=1&form=1&sizes=1")), asked.join("\n")).toBe(true);
  });
});
