import { describe, expect, it } from "vitest";
import { clockNote } from "./clock";

// B-3 and U-17: the clock's note.
describe("clockNote (B-3, U-17)", () => {
  it("says nothing once playback has shown the frame and all is loaded", () => {
    expect(clockNote({ frame: 199, want: 199, wantLoaded: true, buffering: false, loaded: 310, frames: 310 })).toBe("");
    // a frame asked for that is loaded is not "loading"
    expect(clockNote({ frame: 199, want: 50, wantLoaded: true, buffering: false, loaded: 310, frames: 310 })).toBe("");
  });
  it("names the frame a scrub went to while it loads", () => {
    const n = clockNote({ frame: 0, want: 4077, wantLoaded: false, buffering: false, loaded: 491, frames: 4531 });
    expect(n).toContain("going to frame 4077");
    expect(n).toContain("loaded 491/4531");
  });
  it("says playback is waiting for the stream", () => {
    expect(clockNote({ frame: 10, want: 10, wantLoaded: true, buffering: true, loaded: 20, frames: 100 })).toContain("waiting");
  });
});
