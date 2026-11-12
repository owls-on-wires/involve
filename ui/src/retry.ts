// Asking again after a failed request (rung N.6a: the audit's B-12), pure
// logic; frames.ts and main.ts's mesh loader keep the timers.
//
// With the server stopped while a run's frames streamed in, then started
// again, the chunks that failed were never asked for again: the timeline
// stayed short of the end, the red "frames a..b: 503" line stayed, and
// only a reload recovered (REPORT.md, the checker's B-12).  A failure the
// server or the network may get over - no answer at all, or a 502, 503 or
// 504, or a 429 - is now asked again after a delay that doubles from
// RETRY_FIRST_MS up to RETRY_MAX_MS, for as long as the run is open; a
// refusal (a 4xx, a 500: the file is what it is) is not, as before: "a
// broken file stays broken".

export const RETRY_FIRST_MS = 500;
export const RETRY_MAX_MS = 8000;

/** Whether a request that failed with this status (null: no answer, the
 *  server unreachable) is worth asking again. */
export function retryable(status: number | null): boolean {
  return status === null || status === 429 || status === 502 || status === 503 || status === 504;
}

/** The wait before the `attempt`-th retry (0 the first). */
export function retryDelay(attempt: number): number {
  return Math.min(RETRY_FIRST_MS * 2 ** Math.max(0, Math.floor(attempt)), RETRY_MAX_MS);
}

/** A failure's status: an ApiError's (anything with a numeric `status`),
 *  null for no answer (fetch's TypeError), else -1 (not retryable: a
 *  decoding error, a bug). */
export function failureStatus(e: unknown): number | null {
  if (typeof e === "object" && e !== null && "status" in e && typeof (e as { status: unknown }).status === "number") return (e as { status: number }).status;
  if (e instanceof TypeError) return null;
  return -1;
}

/** Whether a failed `/api/turns?...&joints=1` is asked again without the
 *  joints (frames.ts): a 422, the server refusing the request.  The joints
 *  are the likelier cause (a scene edited after its run: its stops or
 *  bodies no longer the file's), and the turns alone may still read; if
 *  the turns are what it refuses, the second ask says so as before.  Any
 *  other failure is the chunk's, retried or not as `retryable` says. */
export function turnsWithoutJoints(status: number | null): boolean {
  return status === 422;
}
