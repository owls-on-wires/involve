// Decoders for the server's two binary formats (PROTOCOL.md): IVF1 frame
// chunks and IVM1 meshes.  It reads what the server's encoder writes
// (crates/viewer/src/frames.rs, encode_chunk); decode.test.ts builds chunks
// byte for byte the way encode_chunk does and holds the two to the same
// layout.
//
// Every array is a typed-array *view* into the fetched buffer, not a copy: a
// chunk of r4 is ~1 MB and the viewer keeps every chunk of a run, so copying
// would double the memory and the decode time.  The protocol keeps every
// field 4-byte aligned (the header is space-padded, each cable's state bytes
// are padded), which is what makes Float32Array views legal.

import type { CordTurns } from "./rope";
import type { FrameContacts } from "./contact";
import type { FrameLaws } from "./law";
import type { FrameForces } from "./forcelaw";
import type { FrameReactions } from "./reaction";
import type { FrameCoords } from "./coords";

export const FRAME_MAGIC = "IVF1";
export const MESH_MAGIC = "IVM1";
export const FRAME_PROTOCOL = 1;
const ALIGN = 4;

export interface ChunkHeader {
  protocol: number;
  first: number;
  count: number;
  bodies: number;
  cables: number;
}

/** One cable at one frame: a polyline of m points, m - 1 segment tensions
 *  (segment i joins points i and i + 1, newtons), one contact-state byte per
 *  point.  m may differ between frames (the tendon mode's routes). */
export interface CableFrame {
  points: Float32Array; // [m * 3], world metres
  tension: Float32Array; // [m - 1]
  state: Uint8Array; // [m]
}

export interface Frame {
  frame: number;
  t: number;
  X: Float32Array; // [nb * 3], each body's centre of mass
  Q: Float32Array; // [nb * 4], x y z w
  angle: Float32Array; // [nb]
  cables: CableFrame[];
  /** Each cord's turns at this frame (/api/turns, rung N.3; frames.ts
   *  adds them for a tendon run): what lays its wraps and drums. */
  turns?: (CordTurns | null)[];
  /** Its joints' forces (/api/turns?joints=1, rung N.6; frames.ts adds
   *  them for a tendon run): each moving body's drive, each stop's force,
   *  in the store's `jointsMeta` order. */
  joints?: { drive: number[]; force: number[] };
  /** Its twisted segments' twist angles and helix lengths (/api/turns?
   *  twists=1, rung J.5; frames.ts adds them for a run with one, rung J.6),
   *  in the store's `twistNames` order: what draws the twisted tube. */
  twists?: { angle: number[]; length: number[] };
  /** Its runners' place along their guides (m), normal force and friction
   *  (N) (/api/turns?runners=1, rung K.7; frames.ts adds them for a run
   *  with a runner, rung K.8), in the store's `runnerNames` order: what
   *  lays each runner's section of its sleeve. */
  runners?: { z: number[]; normal: number[]; friction: number[] };
  /** Its couplings' force or torque (N, N m), relative coordinate d (m,
   *  rad) and loss since t = 0 (J) (/api/turns?couplings=1, rung U.6;
   *  frames.ts adds them for a run with one, rung U.7), in the store's
   *  `couplingNames` order: what the tooltip, the plot and the export read. */
  couplings?: { force: number[]; d: number[]; loss: number[] };
  /** Its pins' and slots' reactions (N), an entry each in the store's
   *  `pinSeries` order (the pins then the slots), its components along its
   *  normals (/api/turns?pins=1, rung W.6; frames.ts adds them for a run
   *  with one, rung W.7): what the tooltip, the plot and the export read. */
  pins?: number[][];
  /** Its screws' turn (rad) and friction torque (N m), in the store's
   *  `screwNames` order (/api/turns?screws=1, rung X.6; frames.ts adds them
   *  for a run with one, rung X.7). */
  screws?: { turn: number[]; torque: number[] };
  /** Its joint springs' moment (N m, or N on a slide or a screw) and their
   *  joints' coordinate q (rad or m), in the store's `jointSpringNames`
   *  order (/api/turns?joint_springs=1, rung X.6; rung X.7). */
  jointSprings?: { moment: number[]; q: number[] };
  /** Its contacts' normal force (N), friction on body_a (N, a world
   *  vector), gap (m) and contact point (m, the world), in the store's
   *  `contactNames` order (/api/turns?contacts=1, rung Y.7; frames.ts adds
   *  them for a run with one, rung Y.8: contact.ts FrameContacts). */
  contacts?: FrameContacts;
  /** Its laws' force (N or N m), gap (m or rad), friction (N) and
   *  `body_a`'s coordinate wrapped into the table, in the store's
   *  `lawNames` order (/api/turns?laws=1, rung Z.6; frames.ts adds them
   *  for a run with one, rung Z.7: law.ts FrameLaws). */
  laws?: FrameLaws;
  /** Its force laws' force (N, a pull positive) and length (m), in the
   *  store's `forceNames` order (/api/turns?forces=1, rung AD.6; frames.ts
   *  adds them for a run with one, rung AD.7: forcelaw.ts FrameForces). */
  forces?: FrameForces;
  /** Its bodies' joint reactions, force (N) and moment (N m) as world
   *  vectors, in the store's `reactionNames` order (/api/turns?reactions=1,
   *  rung AA.6; frames.ts adds them for a run that wrote them, rung AA.7:
   *  reaction.ts FrameReactions). */
  reactions?: FrameReactions;
  /** Its bodies of more than one coordinate's q and v, an n-vector each
   *  (SI), in the store's `coordsBodies` order (/api/turns?coords=1, rung
   *  AC.8; frames.ts adds them for a run with such a body, rung AC.9:
   *  coords.ts FrameCoords). */
  coords?: FrameCoords;
}

export interface Chunk {
  header: ChunkHeader;
  frames: Frame[];
}

export class DecodeError extends Error {}

function magic(dv: DataView, at: number): string {
  return String.fromCharCode(dv.getUint8(at), dv.getUint8(at + 1), dv.getUint8(at + 2), dv.getUint8(at + 3));
}

const pad = (n: number): number => (ALIGN - (n % ALIGN)) % ALIGN;

export function decodeChunk(buf: ArrayBuffer): Chunk {
  const dv = new DataView(buf);
  if (buf.byteLength < 8 || magic(dv, 0) !== FRAME_MAGIC) throw new DecodeError("not an Involve frame chunk");
  const hl = dv.getUint32(4, true);
  const header = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 8, hl))) as ChunkHeader;
  if (header.protocol !== FRAME_PROTOCOL) throw new DecodeError(`frame protocol ${header.protocol}`);
  const { count, bodies: nb, cables: nc } = header;
  const o = 8 + hl;
  const offsets = new Uint32Array(buf, o, count + 1);
  const base = o + 4 * (count + 1);
  const frames: Frame[] = [];
  for (let k = 0; k < count; k++) {
    let p = base + offsets[k]!;
    const frame = dv.getUint32(p, true);
    const t = dv.getFloat32(p + 4, true);
    p += 8;
    const X = new Float32Array(buf, p, nb * 3);
    p += 12 * nb;
    const Q = new Float32Array(buf, p, nb * 4);
    p += 16 * nb;
    const angle = new Float32Array(buf, p, nb);
    p += 4 * nb;
    const cables: CableFrame[] = [];
    for (let c = 0; c < nc; c++) {
      const m = dv.getUint32(p, true);
      p += 4;
      const points = new Float32Array(buf, p, m * 3);
      p += 12 * m;
      const ns = Math.max(m - 1, 0);
      const tension = new Float32Array(buf, p, ns);
      p += 4 * ns;
      const state = new Uint8Array(buf, p, m);
      p += m + pad(m);
      cables.push({ points, tension, state });
    }
    const end = base + offsets[k + 1]!;
    if (p !== end) {
      throw new DecodeError(`record ${k} is ${p - base - offsets[k]!} bytes, its offsets say ${offsets[k + 1]! - offsets[k]!}`);
    }
    frames.push({ frame, t, X, Q, angle, cables });
  }
  return { header, frames };
}

export interface MeshData {
  vertices: Float32Array; // [nv * 3], body frame, metres
  faces: Uint32Array; // [nf * 3]
}

export function decodeMesh(buf: ArrayBuffer): MeshData {
  const dv = new DataView(buf);
  if (buf.byteLength < 12 || magic(dv, 0) !== MESH_MAGIC) throw new DecodeError("not an Involve mesh");
  const nv = dv.getUint32(4, true);
  const nf = dv.getUint32(8, true);
  const want = 12 + 12 * nv + 12 * nf;
  if (buf.byteLength !== want) throw new DecodeError(`mesh of ${nv} vertices, ${nf} faces is ${buf.byteLength} bytes, not ${want}`);
  return { vertices: new Float32Array(buf, 12, nv * 3), faces: new Uint32Array(buf, 12 + 12 * nv, nf * 3) };
}
