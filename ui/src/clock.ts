// The timeline's clock (rung N.6a), pure; main.ts puts it on the page.

/** What the clock says after the time and frame shown (rung N.6a): how much
 *  is loaded while the run streams in, and why the picture is not where it
 *  was asked to be.
 *  - B-3: after playback it said "(loading this frame ...)" for good: the
 *    frames playback showed never became the frame asked for (`want`).
 *    main.ts now moves `want` with playback; and the note is only for a
 *    frame that is truly not in yet (`wantLoaded` false).
 *  - U-17: a scrub ahead of the loaded frames left the playhead where it
 *    was for as long as the chunk took (22.7 s at 2 Mbit/s on mk2) with
 *    nothing saying where it went.  The note names the frame asked for
 *    (and the timeline draws a second playhead there).
 *  - Playback that has caught up with the stream says it is waiting. */
export function clockNote(o: {
  frame: number;
  want: number;
  wantLoaded: boolean;
  buffering: boolean;
  loaded: number;
  frames: number;
}): string {
  const loaded = o.loaded < o.frames ? `  loaded ${o.loaded}/${o.frames}` : "";
  if (o.want !== o.frame && !o.wantLoaded) return `${loaded}  (going to frame ${o.want}: loading it ...)`;
  if (o.buffering) return `${loaded}  (waiting for the next frames to load ...)`;
  return loaded;
}
