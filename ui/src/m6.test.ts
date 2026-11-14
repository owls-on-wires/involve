// Rung M.6's first fix round, after the stranger's walk 1 (GOAL.md, the
// record's "M.6, walk 1" and "M.6, fix round 1"): the pure parts of its
// viewer fixes, with the numbers and names the walk saw.
import { describe, expect, it } from "vitest";
import { errorHint, runLabel, runNotFound } from "./info";
import { SPEEDS } from "./playback";

describe("the run's name when a folder is served (finding 8)", () => {
  it("says the folder once when the file's name is the folder's", () => {
    expect(runLabel("relay/relay")).toEqual({ text: "relay", title: "relay/relay" });
    expect(runLabel("tackle/tackle").text).toBe("tackle");
    expect(runLabel("out/relay/relay")).toEqual({ text: "out/relay", title: "out/relay/relay" });
  });
  it("shows any other name whole", () => {
    expect(runLabel("capstan")).toEqual({ text: "capstan", title: "capstan" });
    expect(runLabel("runs/a/b")).toEqual({ text: "runs/a/b", title: "runs/a/b" });
    expect(runLabel("relay/relays").text).toBe("relay/relays");
    expect(runLabel("x//").text).toBe("x//");
  });
});

describe("a mistyped run address (finding 11)", () => {
  it("names the run the address asked for, not as moved or deleted only", () => {
    const h = errorHint(404, "404 no run 0/relai/relay.isim", "0/relai/relay.isim");
    expect(h).toMatch(/^There is no run named "relai\/relay.isim" here/);
    expect(h).toMatch(/mistyped/);
    expect(h).toMatch(/Pick a run from the files/);
  });
  it("opens the files for a run the server has not, and only then", () => {
    expect(runNotFound(404)).toBe(true);
    expect(runNotFound(400, "400 bad run id 'nope/x.isim'")).toBe(true);
    expect(runNotFound(400, "400 17 query parameters: at most 16")).toBe(false);
    for (const c of [422, 503, 500, null]) expect(runNotFound(c)).toBe(false);
  });
});

describe("the speed menu's words (finding 7)", () => {
  it("are short in the menu and whole in its title and the Settings", () => {
    // "1/100 slow motion" was cut to "1/100 slow mo..." on every run at
    // 1400 px; e2e/m6.spec.ts measures each choice in the menu's own font
    expect(SPEEDS.map((s) => s.label)).toEqual(["1x", "1/10x", "1/100x", "1/1000x", "1/10000x", "every frame"]);
    for (const s of SPEEDS) {
      expect(s.label.length).toBeLessThanOrEqual(11);
      expect(s.words.length).toBeGreaterThan(s.label.length);
    }
    // the menu's short words and the full ones name the same factor
    for (const s of SPEEDS.filter((x) => x.factor !== null && x.factor < 1)) {
      expect(s.label).toBe(`1/${Math.round(1 / s.factor!)}x`);
      expect(s.words).toBe(`1/${Math.round(1 / s.factor!)} slow motion`);
    }
  });
});
