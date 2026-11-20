// The TypeScript decoders against bytes made by the server's own encoders
// (fixtures/make_fixtures.py), so a drift between the two sides fails here.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { DecodeError, decodeChunk, decodeMesh } from "./decode";
import {
  type NodesAnswer,
  type RunSummary,
  decodeColor,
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

// Rung F.4: the protocol's growths for springs and looks, decoded from the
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
