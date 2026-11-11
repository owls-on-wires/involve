// The TypeScript decoders against bytes made by the server's own encoders
// (fixtures/make_fixtures.py), so a drift between the two sides fails here.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { DecodeError, decodeChunk, decodeMesh } from "./decode";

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
