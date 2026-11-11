// The server (`involve serve`) over the sample runs of the reference set
// (reference/V/runs) and over a temporary root built here for the
// refusals.  Every answer is checked against the files themselves: the
// trajectory.npz read by this suite's own reader (support.ts), the scene
// JSON, the STL - never against the server's reading of them.
import { test, expect } from "@playwright/test";
import { spawnSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { decodeChunk, decodeMesh } from "../src/decode";
import {
  BINARY,
  Npz,
  SAMPLE_NAMES,
  SAMPLE_ROOT,
  f32,
  missing,
  quatRotate,
  sampleId,
  samplesPresent,
  startServer,
  stlFaceCount,
  type Server,
} from "./support";

/** s: process start to a listing (the rung's requirement). */
const STARTUP_LIMIT = 3.0;

test.describe.configure({ mode: "serial" });

let server: Server;
let tmp: string;

test.beforeAll(async () => {
  test.skip(missing() !== null, missing() ?? "");
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), "involve-server-"));
  server = await startServer([SAMPLE_ROOT], ["--cache", path.join(tmp, "cache")]);
});

test.afterAll(async () => {
  await server?.stop();
  await jailServer?.stop();
  if (tmp) fs.rmSync(tmp, { recursive: true, force: true });
});

async function get(s: Server, endpoint: string, params: Record<string, string | number> = {}): Promise<Response> {
  const q = new URLSearchParams(Object.entries(params).map(([k, v]) => [k, String(v)])).toString();
  return fetch(`${s.url}${endpoint.replace(/^\//, "")}${q ? "?" + q : ""}`);
}

async function json(s: Server, endpoint: string, params: Record<string, string | number> = {}): Promise<any> {
  return (await get(s, endpoint, params)).json();
}

function traj(name: string): Npz {
  return new Npz(path.join(SAMPLE_ROOT, name, "trajectory.npz"));
}

/** Row i of a float array of shape [F, ...] as float32. */
function row(a: Float64Array, shape: number[], i: number, from = 0, to?: number): number[] {
  const w = shape.slice(1).reduce((x, y) => x * y, 1);
  const inner = shape.slice(2).reduce((x, y) => x * y, 1);
  const lo = i * w + from * inner;
  const hi = i * w + (to === undefined ? w : to * inner);
  return Array.from(a.subarray(lo, hi), f32);
}

test("lists the sample runs", async () => {
  const runs = new Map<string, any>((await json(server, "/api/runs")).runs.map((r: any) => [r.id, r]));
  for (const name of samplesPresent()) {
    const r = runs.get(sampleId(name));
    const tr = traj(name);
    const t = tr.num("t");
    const meta = tr.meta();
    expect(r.kind).toBe("trajectory");
    expect(r.frames).toBe(t.length);
    expect(t.length).toBeGreaterThan(1);
    expect(r.bodies).toBe(meta.bodies.length);
    expect(r.cables).toBe(meta.cables.length);
    const dur = (t[t.length - 1] as number) - (t[0] as number);
    expect(Math.abs(r.duration - dur)).toBeLessThanOrEqual(1e-6 * Math.abs(dur) + 1e-12); // pytest.approx's default
    expect(r.has_events).toBe(true);
    expect(r.scene.startsWith(name + "/")).toBe(true);
  }
});

for (const name of SAMPLE_NAMES) {
  test(`scene summary matches the scene file: ${name}`, async () => {
    test.skip(!samplesPresent().includes(name), `sample ${name} not in the reference set`);
    const s = await json(server, "/api/run", { run: sampleId(name) });
    const tr = traj(name);
    const dir = path.join(SAMPLE_ROOT, name);
    const sc = JSON.parse(fs.readFileSync(path.join(dir, path.basename(s.scene)), "utf8"));
    expect(s.bodies.map((b: any) => b.name)).toEqual(sc.bodies.map((b: any) => b.name));
    const X = tr.num("X");
    const xs = tr.get("X").shape;
    s.bodies.forEach((b: any, i: number) => {
      const sb = sc.bodies[i];
      expect(b.kind).toBe(sb.kind);
      expect(b.colour).toBe(s.kind_colours[sb.kind]);
      expect(b.position).toEqual(sb.position);
      expect(b.quaternion).toEqual(sb.quaternion);
      expect(b.mesh.faces).toBe(stlFaceCount(path.join(dir, sb.mesh)));
      // the com the summary derives puts frame 0's X back on the scene's pose
      const r = quatRotate(sb.quaternion, b.com);
      const x0 = Array.from(X.subarray(i * 3, i * 3 + 3));
      for (let k = 0; k < 3; k++) expect(Math.abs(sb.position[k] + (r[k] as number) - (x0[k] as number))).toBeLessThanOrEqual(1e-6 + 1e-5 * Math.abs(x0[k] as number));
      expect(xs[1]).toBe(sc.bodies.length);
    });
    expect(s.cables.map((c: any) => c.name)).toEqual(sc.cables.map((c: any) => c.name));
    const mc = tr.meta().cables;
    s.cables.forEach((c: any, k: number) => {
      expect([c.start, c.end, c.points]).toEqual([mc[k].start, mc[k].end, mc[k].end - mc[k].start]);
      expect(c.diameter).toBe(sc.cables.find((x: any) => x.name === c.name).diameter);
    });
    const t = tr.num("t");
    expect(s.time.frames).toBe(t.length);
    s.time.t.forEach((v: number, i: number) => expect(Math.abs(v - (t[i] as number))).toBeLessThanOrEqual(1e-8 + 1e-5 * Math.abs(t[i] as number)));
    const T = tr.num("tension");
    let tmax = -Infinity;
    for (const v of T) tmax = Math.max(tmax, v);
    expect(Math.abs(s.tension.max / tmax - 1)).toBeLessThanOrEqual(1e-6);
  });
}

/** Every frame of `recs` (from frame `start`) against the file, to float32. */
function framesEqual(tr: Npz, recs: ReturnType<typeof decodeChunk>["frames"], start: number): void {
  const t = tr.num("t");
  const [X, Q, A, x, T] = ["X", "Q", "angle", "x", "tension"].map((k) => tr.num(k)) as Float64Array[];
  const [sX, sQ, sA, sx, sT] = ["X", "Q", "angle", "x", "tension"].map((k) => tr.get(k).shape) as number[][];
  const C = tr.get("ctype");
  const cs = C.shape;
  const meta = tr.meta();
  recs.forEach((rec, k) => {
    const i = start + k;
    expect(rec.frame).toBe(i);
    expect(rec.t).toBe(f32(t[i] as number));
    expect(Array.from(rec.X)).toEqual(row(X!, sX!, i));
    expect(Array.from(rec.Q)).toEqual(row(Q!, sQ!, i));
    expect(Array.from(rec.angle)).toEqual(row(A!, sA!, i));
    rec.cables.forEach((c, j) => {
      const { start: s0, end: e0 } = meta.cables[j];
      expect(Array.from(c.points)).toEqual(row(x!, sx!, i, s0, e0));
      expect(Array.from(c.tension)).toEqual(row(T!, sT!, i, s0, e0 - 1));
      const w = cs[1] as number;
      const ct = Array.from((C.data as Int32Array).subarray(i * w + s0, i * w + e0), (v) => v & 0xff);
      expect(Array.from(c.state)).toEqual(ct);
    });
  });
}

for (const name of SAMPLE_NAMES) {
  test(`frames equal the trajectory: ${name}`, async () => {
    // a chunk from the middle of the run, decoded, is the trajectory's
    // arrays to float32
    test.skip(!samplesPresent().includes(name), `sample ${name} not in the reference set`);
    const tr = traj(name);
    const F = tr.num("t").length;
    const start = Math.floor(F / 3);
    const count = Math.max(1, Math.min(7, Math.floor(F / 3)));
    const r = await get(server, "/api/frames", { run: sampleId(name), start, count });
    expect(r.status).toBe(200);
    const { header, frames } = decodeChunk(await r.arrayBuffer());
    expect([header.first, header.count, frames.length]).toEqual([start, count, count]);
    framesEqual(tr, frames, start);
  });
}

test("frames chunked cover the run", async () => {
  // chunks of the summary's suggested size, fetched one after another, give
  // every frame once, in order - a client streams a run this way
  const name = samplesPresent()[0] as string;
  const s = await json(server, "/api/run", { run: sampleId(name) });
  const n: number = s.time.frames;
  const step = Math.min(s.frames.chunk_frames, Math.max(1, Math.floor(n / 3))); // several chunks on a small run
  const seen: number[] = [];
  for (let start = 0; start < n; start += step) {
    const r = await get(server, "/api/frames", { run: sampleId(name), start, count: step });
    seen.push(...decodeChunk(await r.arrayBuffer()).frames.map((f) => f.frame));
  }
  expect(seen).toEqual(Array.from({ length: n }, (_, i) => i));
  expect((await get(server, "/api/frames", { run: sampleId(name), start: n })).status).toBe(416);
});

test("the server's frames equal the file's, every frame", async () => {
  // the Python suite held its server's lazy reader to Involve's own reader;
  // the binary's reader is reached through its answers: every frame of the
  // run, streamed in the summary's chunks, against this suite's reading
  const name = samplesPresent()[0] as string;
  const tr = traj(name);
  const s = await json(server, "/api/run", { run: sampleId(name) });
  const n: number = s.time.frames;
  for (let start = 0; start < n; start += s.frames.chunk_frames) {
    const r = await get(server, "/api/frames", { run: sampleId(name), start, count: s.frames.chunk_frames });
    framesEqual(tr, decodeChunk(await r.arrayBuffer()).frames, start);
  }
});

test("mesh face counts", async () => {
  const name = samplesPresent()[samplesPresent().length - 1] as string; // the largest: r4's meshes are 0.3 M faces
  const rid = sampleId(name);
  const s = await json(server, "/api/run", { run: rid });
  const b = s.bodies.reduce((a: any, c: any) => (c.mesh.faces > a.mesh.faces ? c : a));
  const full: number = b.mesh.faces;
  for (const budget of [0, Math.floor(full / 4)]) {
    const r = await get(server, "/api/mesh", { run: rid, body: b.name, faces: budget });
    expect(r.status).toBe(200);
    const m = decodeMesh(await r.arrayBuffer());
    const stated = Number(r.headers.get("X-Involve-Faces"));
    const nv = m.vertices.length / 3;
    expect(stated).toBe(m.faces.length / 3);
    let fmax = 0;
    for (const f of m.faces) fmax = Math.max(fmax, f);
    expect(fmax).toBeLessThan(nv);
    expect(m.vertices.every(Number.isFinite)).toBe(true);
    if (budget === 0) expect(stated).toBe(full);
    else {
      expect(stated).toBeGreaterThanOrEqual(0.9 * budget);
      expect(stated).toBeLessThanOrEqual(budget);
    }
  }
  // the default level of detail: the summary's display budget
  // the summary's url is absolute (/api/mesh?...): resolved against the server, not appended
  const r = await fetch(new URL(b.mesh.url, server.url));
  expect(r.status).toBe(200);
  const want = Math.min(full, b.mesh.display_faces);
  const got = Number(r.headers.get("X-Involve-Faces"));
  expect(got).toBeGreaterThanOrEqual(0.9 * want);
  expect(got).toBeLessThanOrEqual(want);
});

// -- refusals: a temporary root, a scene in it naming a mesh outside, a symlink --------------------

let jailServer: Server | undefined;
let jailRoot = "";

/** The jail scene: two fixed bodies, one mesh inside the root, one outside;
 *  `cables` when the events test adds its cable. */
function writeJailScene(cables: unknown[] = []): void {
  const body = (name: string, mesh: string) => ({
    name,
    kind: "fixed",
    mesh,
    position: [0.0, 0.0, 0.0],
    quaternion: [0.0, 0.0, 0.0, 1.0],
  });
  const sc: any = { involve_scene: 2, bodies: [body("in", "body.stl"), body("out", "../../outside/secret.stl")] };
  if (cables.length) sc.cables = cables;
  fs.writeFileSync(path.join(jailRoot, "ok", "scene.json"), JSON.stringify(sc, null, 1));
}

test("refuses traversal and outside paths", async () => {
  const base = path.join(tmp, "jail");
  jailRoot = path.join(base, "root");
  const outside = path.join(base, "outside");
  fs.mkdirSync(path.join(jailRoot, "ok"), { recursive: true });
  fs.mkdirSync(outside);
  const cyl = path.join(SAMPLE_ROOT, "capstan", "cylinder.stl");
  test.skip(!fs.existsSync(cyl), "no capstan sample");
  fs.copyFileSync(cyl, path.join(outside, "secret.stl"));
  fs.copyFileSync(cyl, path.join(jailRoot, "ok", "body.stl"));
  writeJailScene();
  fs.writeFileSync(path.join(outside, "x.json"), JSON.stringify({ involve_scene: 2 }));
  fs.symlinkSync(outside, path.join(jailRoot, "link")); // a folder under the root that leads out of it
  jailServer = await startServer([jailRoot], ["--cache", path.join(base, "cache")]);
  const c = jailServer;
  const ids = (await json(c, "/api/runs")).runs.map((r: any) => r.id);
  expect(ids).toEqual(["0/ok/scene.json"]); // nothing through the symlink
  expect((await get(c, "/api/mesh", { run: "0/ok/scene.json", body: "in", faces: 0 })).status).toBe(200);
  // a scene naming a mesh outside the roots: listed as such, never served
  const s = await json(c, "/api/run", { run: "0/ok/scene.json" });
  expect(s.bodies[1].mesh).toEqual({ error: "outside the server's roots" });
  expect((await get(c, "/api/mesh", { run: "0/ok/scene.json", body: "out" })).status).toBe(403);
  const bad = ["0/../outside/x.json", "0/ok/../../outside/x.json", "0//etc/passwd", "/etc/passwd", "../x", "0/./ok/scene.json", "0/link/x.json", "x/ok/scene.json", "0/ok/scene.json\x00"];
  for (const b of bad) {
    for (const ep of ["/api/run", "/api/frames", "/api/events", "/api/summary"]) {
      expect([400, 403, 404], `${ep} ${JSON.stringify(b)}`).toContain((await get(c, ep, { run: b })).status);
    }
  }
  for (const b of ["0/../outside/x.json", "0/ok/../../outside/x.json", "../x"]) {
    expect((await get(c, "/api/run", { run: b })).status).toBe(400);
  }
  // a scene alone has no frames
  expect((await get(c, "/api/frames", { run: "0/ok/scene.json" })).status).toBe(404);
  // and the static mount does not serve files from anywhere else
  const st = await fetch(`${c.url}../outside/x.json`);
  const text = await st.text();
  expect([400, 403, 404].includes(st.status) || !text.includes("involve_scene")).toBe(true);
});

test("events as JSON", async () => {
  // events.csv as the engine writes it (time %.6f, kind, where cable/body,
  // the detail as key=value with floats at %.6g), read back with cable and
  // body split out of `where` by the scene's names
  test.skip(!jailServer, "the jail was not made");
  const c = jailServer as Server;
  writeJailScene([{ name: "cab", points: [[0, 0, 1], [0, 0, 2]], diameter: 1e-3, EA: 1e3 }]);
  const csv = ["time,kind,where,value", "0.012500,cable_slack,cab,T=0.5 n=3", "0.250000,penetration,cab/in,depth=1.5e-06 state=slip"];
  const ev = path.join(jailRoot, "ok", "events.csv");
  fs.writeFileSync(ev, csv.join("\r\n") + "\r\n");
  let got: any[];
  try {
    got = (await json(c, "/api/events", { run: "0/ok/scene.json" })).events;
  } finally {
    fs.rmSync(ev);
  }
  expect(got.map((e) => [e.t, e.kind, e.cable, e.body])).toEqual([
    [0.0125, "cable_slack", "cab", null],
    [0.25, "penetration", "cab", "in"],
  ]);
  expect(got[0].values).toEqual({ T: 0.5, n: 3 });
  expect(got[1].values).toEqual({ depth: 1.5e-6, state: "slip" });
});

test("an unreadable scene is 422", async () => {
  // a scene this reader refuses (a newer format) answers 422 with the
  // reader's message, which the app shows - not a 500
  const root = path.join(tmp, "unreadable");
  fs.mkdirSync(path.join(root, "new"), { recursive: true });
  fs.writeFileSync(path.join(root, "new", "scene.json"), JSON.stringify({ involve_scene: 99, bodies: [{ name: "b", kind: "fixed" }] }));
  const c = await startServer([root], ["--cache", path.join(tmp, "cache422")]);
  try {
    const r = await get(c, "/api/run", { run: "0/new/scene.json" });
    const body = await r.text();
    expect(r.status, body).toBe(422);
    // the reader's own message (the Rust reader's wording, R.1: the
    // Python test matched the Python reader's "scene version 99"): it names
    // the field and the version it found
    const detail: string = JSON.parse(body).detail;
    expect(detail).toContain("involve_scene");
    expect(detail).toContain("found 99");
  } finally {
    await c.stop();
  }
});

/** A non-loopback IPv4 address of this host, if it has one. */
function hostIp(): string | null {
  for (const addrs of Object.values(os.networkInterfaces())) {
    for (const a of addrs ?? []) if (a.family === "IPv4" && !a.internal) return a.address;
  }
  return null;
}

test("cold start under 3 s", async () => {
  // `involve serve` from a cold cache (an empty cache folder) over the
  // sample root, to its first answered /api/runs
  const c = await startServer([SAMPLE_ROOT], ["--cache", path.join(tmp, "cold-cache")]);
  try {
    const n = (await json(c, "/api/runs")).runs.length;
    console.log(`  cold start to a listing of ${n} runs: ${c.seconds.toFixed(2)} s`);
    expect(c.seconds).toBeLessThan(STARTUP_LIMIT);
    // bound to loopback only: the host's own address does not answer
    const ip = hostIp();
    if (ip) {
      const port = new URL(c.url).port;
      await expect(fetch(`http://${ip}:${port}/api/runs`, { signal: AbortSignal.timeout(2000) })).rejects.toThrow();
    }
  } finally {
    await c.stop();
  }
});

test("refuses a public bind", async () => {
  const r = spawnSync(BINARY, ["serve", "--host", "0.0.0.0", "--port", "1"], { encoding: "utf8", timeout: 30_000 });
  expect(r.status).not.toBe(0);
  expect(r.stderr).toContain("loopback");
});
