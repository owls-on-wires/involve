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
/** A request the stand-in server answers 503 (busy: `involve serve` past
 *  its response time), each such URL once (rung AE.3). */
let busy: (url: string) => boolean = () => false;
const busyOnce = new Set<string>();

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
  // rung AA.7: each body's joint reaction where the run wrote them, `[]`
  // where it wrote none (AA.6's answer)
  if (u.searchParams.get("reactions") === "1") {
    const start = Number(u.searchParams.get("start"));
    out.reactions = reactionBodies.map((name, k) => ({
      name,
      force: Array.from({ length: count }, (_, f) => [0, 0, k + start + f]),
      moment: Array.from({ length: count }, () => [0, k, 0]),
    }));
  }
  return out;
}

/** The bodies the stand-in run wrote reactions for (none: `[]`). */
let reactionBodies: string[] = [];

vi.mock("./api", async (orig) => ({
  ...(await orig<typeof import("./api")>()),
  getJson: (url: string): Promise<unknown> => {
    asked.push(url);
    if (busy(url) && !busyOnce.has(url)) {
      busyOnce.add(url);
      return Promise.reject(new ApiError(503, "503 Service Unavailable"));
    }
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
const { RETRY_FIRST_MS } = await import("./retry");

/** A store of `total` frames in chunks of `chunk`, with a cord and springs,
 *  run until every chunk is in. */
async function load(total: number, chunk: number): Promise<InstanceType<typeof FrameStore>> {
  const st = new FrameStore("r", total, chunk, 0, ["rope"], true);
  await vi.waitFor(() => expect(st.complete).toBe(true));
  return st;
}

afterEach(() => {
  asked.length = 0;
  reactionBodies = [];
  refuse = () => false;
  busy = () => false;
  busyOnce.clear();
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

// Rung AA.7 (1.17.0): the joints' reactions on a request of their own each
// chunk (the laws' rule), asked of a run before it is known whether it
// wrote them; a run that wrote none answers `[]`, and no chunk after that
// answer asks again; a refusal costs the reactions alone.
describe("FrameStore's joint reactions (AA.7)", () => {
  const CHUNKS = 4;
  const CHUNK = 3;
  /** A store of CHUNKS chunks with the reactions asked, loaded. */
  async function loadReacting(): Promise<InstanceType<typeof FrameStore>> {
    const st = new FrameStore("r", CHUNKS * CHUNK, CHUNK, 0, ["rope"], false, false, false, false, false, false, false, false, true);
    await vi.waitFor(() => expect(st.complete).toBe(true));
    return st;
  }
  const reactionAsks = (): string[] => asked.filter((u) => u.includes("&reactions=1"));

  it("a run that wrote them: every chunk asks, each frame carries its bodies' force and moment, named by the series", async () => {
    reactionBodies = ["Frame", "Link1", "Link2"];
    const st = await loadReacting();
    expect(reactionAsks()).toHaveLength(CHUNKS);
    // on a request of their own: no other series beside them
    expect(reactionAsks().every((u) => !u.includes("joints=1") && !u.includes("laws=1"))).toBe(true);
    expect(st.reactionNames).toEqual(reactionBodies);
    expect(st.reactionsError).toBeNull();
    for (let i = 0; i < CHUNKS * CHUNK; i++) {
      expect(st.frames[i]?.reactions?.force[2], `frame ${i}`).toEqual([0, 0, 2 + i]);
      expect(st.frames[i]?.reactions?.moment[1], `frame ${i}`).toEqual([0, 1, 0]);
    }
  });

  it("a run that wrote none ([]): no names, no frame carries them, and no chunk asks after the answer", async () => {
    const st = await loadReacting();
    expect(st.reactionNames).toBeNull();
    expect(st.reactionsError).toBeNull();
    // at most the chunks in flight with the first answer asked (PARALLEL, 2)
    expect(reactionAsks().length).toBeLessThan(CHUNKS);
    for (let i = 0; i < CHUNKS * CHUNK; i++) expect(st.frames[i]?.reactions, `frame ${i}`).toBeUndefined();
  });

  it("refused (a server before AA.6): the reactions alone lost, never asked again, the turns kept", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    reactionBodies = ["Frame", "Link1"];
    refuse = (u) => u.includes("reactions=1");
    const st = await loadReacting();
    expect(st.reactionsError).toMatch(/422/);
    expect(st.reactionNames).toBeNull();
    expect(st.turnsError).toBeNull();
    expect(reactionAsks().length).toBeLessThan(CHUNKS);
    expect(st.frames[0]?.turns).toBeDefined();
  });

  it("not asked: no request names them", async () => {
    reactionBodies = ["Frame"];
    await load(6, 3);
    expect(reactionAsks()).toHaveLength(0);
  });
});

// Rung AE.3 (issue 0005, CI run 48186832515's F-2): a chunk's /api/turns
// that failed for a reason the server may get over (a 503: `involve serve`
// past its response time) fails the chunk, which is asked again as its
// frames are (retry.ts), so its frames come in with their turns and their
// joints and `complete` is false until they do.  Before AE.3 the failure
// was kept in `turnsError` and the chunk counted loaded without them: the
// plot's stop force was null over that chunk for good (AE.0 derive,
// section 7: nulls 491..981 on mk2).  A refusal (a 422 of the turns
// themselves) is kept and not asked again, as before.
describe("FrameStore's turns asked again after a busy server (AE.3)", () => {
  const CHUNK = 3;
  const TOTAL = 2 * CHUNK;
  const turnsAsks = (start: number): string[] => asked.filter((u) => u.includes("/turns") && u.includes(`start=${start}&`));

  it("a chunk whose turns answer 503 once is asked again: its frames carry their joints, complete only then", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    busy = (u) => u.includes(`start=${CHUNK}&`) && u.includes("joints=1");
    const st = new FrameStore("r", TOTAL, CHUNK, 0, ["rope"], true);
    // the busy answer is in, its retry not yet asked (RETRY_FIRST_MS away)
    await vi.waitFor(() => expect(busyOnce.size).toBe(1));
    await vi.waitFor(() => expect(st.retrying).toBe(1));
    expect(st.complete).toBe(false);
    for (let i = CHUNK; i < TOTAL; i++) expect(st.frames[i], `frame ${i} before its turns`).toBeUndefined();
    await vi.waitFor(() => expect(st.complete).toBe(true), { timeout: 4 * RETRY_FIRST_MS });
    for (let i = 0; i < TOTAL; i++) {
      expect(st.frames[i]?.turns, `frame ${i}`).toBeDefined();
      expect(st.frames[i]?.joints?.drive[0], `frame ${i}`).toBe(1 + (i % CHUNK));
    }
    expect(turnsAsks(CHUNK).length).toBe(2);
    expect([st.turnsError, st.jointsError, st.springsError, st.error]).toEqual([null, null, null, null]);
  });

  it("a 422 of the turns themselves is still kept in turnsError and not asked again", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    refuse = () => true;
    const st = await load(TOTAL, CHUNK);
    expect(st.turnsError).toMatch(/422/);
    expect(st.retrying).toBe(0);
    const n = asked.length;
    await new Promise((r) => setTimeout(r, 2 * RETRY_FIRST_MS));
    expect(asked.length).toBe(n);
    expect(st.frames[0]?.turns).toBeUndefined();
  });
});
