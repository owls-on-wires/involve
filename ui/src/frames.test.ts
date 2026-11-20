// FrameStore's refusals (rung F.6, 1.7.0; the owner's ruling on attempt 1:
// the branch the e2e cannot reach on its fixture).  A chunk's /api/turns
// carries the joints and the springs on one request; a 422 of it is asked
// again without the springs, and refused again, the joints are what the
// server refuses, so the springs are asked alone.  Each branch here costs
// what the server refuses and nothing beside it: the joints refused keep
// the springs' series, the springs refused keep the joints, and the cords'
// turns are read throughout.  api.ts's two fetches and decode.ts's chunk
// decoder are stood in for: the server is a function of the URL.
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "./api";

const asked: string[] = [];
let refuse: (url: string) => boolean = () => false;

/** The turns answer the stand-in server gives for `count` frames: one cord
 *  with no wraps, a driven slide, and two springs where asked. */
function answer(url: string): unknown {
  const u = new URL(url, "http://x");
  const count = Number(u.searchParams.get("count"));
  const col = (v: number): number[] => Array.from({ length: count }, (_, f) => v + f);
  const out: Record<string, unknown> = { count, cables: [{ name: "rope", wraps: [], theta: [], drums: [], wound: [] }] };
  if (u.searchParams.get("joints") === "1") out.joints = { dofs: [{ body: "Car", driven: true, drive: col(1), rate: col(0) }], stops: [] };
  if (u.searchParams.get("springs") === "1") {
    out.springs = [
      { name: "hang", force: col(0.5), length: col(0.1) },
      { name: "side", force: col(-1), length: col(0.05) },
    ];
  }
  return out;
}

vi.mock("./api", async (orig) => ({
  ...(await orig<typeof import("./api")>()),
  getJson: (url: string): Promise<unknown> => {
    asked.push(url);
    return refuse(url) ? Promise.reject(new ApiError(422, "422 refused")) : Promise.resolve(answer(url));
  },
  // the chunk's bytes stand for its first frame and its count
  getBinary: (url: string): Promise<ArrayBuffer> => {
    const u = new URL(url, "http://x");
    return Promise.resolve(new Float64Array([Number(u.searchParams.get("start")), Number(u.searchParams.get("count"))]).buffer);
  },
}));
vi.mock("./decode", () => ({
  decodeChunk: (buf: ArrayBuffer) => {
    const [first, count] = new Float64Array(buf);
    return { header: { first }, frames: Array.from({ length: count! }, () => ({ X: [0, 0, 0], angle: [0], cables: [{ tension: [0] }] })) };
  },
}));

const { FrameStore } = await import("./frames");

/** A store of `total` frames in chunks of `chunk`, with a cord and springs,
 *  run until every chunk is in. */
async function load(total: number, chunk: number): Promise<InstanceType<typeof FrameStore>> {
  const st = new FrameStore("r", total, chunk, 0, ["rope"], true);
  await vi.waitFor(() => expect(st.complete).toBe(true));
  return st;
}

afterEach(() => {
  asked.length = 0;
  refuse = () => false;
  vi.spyOn(console, "warn").mockRestore();
});

describe("FrameStore's turns, joints and springs (F.6)", () => {
  it("asks the joints and the springs beside each chunk's turns, and keeps both", async () => {
    const st = await load(6, 3);
    expect(asked).toHaveLength(2);
    expect(asked.every((u) => u.includes("&joints=1") && u.includes("&springs=1"))).toBe(true);
    expect(st.springsMeta).toEqual({ names: ["hang", "side"] });
    expect(st.jointsMeta?.dofs.map((d) => d.body)).toEqual(["Car"]);
    expect(st.plotFrame(4)?.springs).toEqual({ force: [1.5, -1 + 1], length: [0.1 + 1, 0.05 + 1] });
    expect([st.turnsError, st.jointsError, st.springsError]).toEqual([null, null, null]);
  });

  it("the joints refused: the springs asked alone and kept, the joints never asked again", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    refuse = (u) => u.includes("joints=1");
    const st = await load(6, 3);
    expect(st.jointsError).toMatch(/422/);
    expect(st.springsError).toBeNull();
    expect(st.turnsError).toBeNull();
    expect(st.jointsMeta).toBeNull();
    expect(st.springsMeta).toEqual({ names: ["hang", "side"] });
    for (let i = 0; i < 6; i++) {
      expect(st.plotFrame(i)?.springs?.force[0], `frame ${i}`).toBe(0.5 + (i % 3));
      expect(st.frames[i]?.turns, `frame ${i}`).toBeDefined();
      expect(st.frames[i]?.joints, `frame ${i}`).toBeUndefined();
    }
    // every request after the refusal asks the springs without the joints
    const last = asked[asked.length - 1]!;
    expect(last).toContain("&springs=1");
    expect(last).not.toContain("joints=1");
  });

  it("the springs refused: the joints kept, the springs never asked again", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    refuse = (u) => u.includes("springs=1");
    const st = await load(6, 3);
    expect(st.springsError).toMatch(/422/);
    expect(st.jointsError).toBeNull();
    expect(st.turnsError).toBeNull();
    expect(st.springsMeta).toBeNull();
    expect(st.jointsMeta?.dofs.map((d) => d.body)).toEqual(["Car"]);
    for (let i = 0; i < 6; i++) {
      expect(st.plotFrame(i)?.springs, `frame ${i}`).toBeUndefined();
      expect(st.frames[i]?.joints?.drive[0], `frame ${i}`).toBe(1 + (i % 3));
    }
    expect(asked[asked.length - 1]).not.toContain("springs=1");
  });

  it("the turns themselves refused: the frames drawn through their points, the message kept", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    refuse = () => true;
    const st = await load(3, 3);
    expect(st.turnsError).toMatch(/^turns 0\.\.2: 422/);
    expect(st.frames[0]?.turns).toBeUndefined();
    expect(st.plotFrame(0)?.springs).toBeUndefined();
  });
});
