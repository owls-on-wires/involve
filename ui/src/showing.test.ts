// The guide's quoted words for the showing fixture (rung AH.6; ui/README.md,
// "Using the viewer", copied to docs/viewer.md): made here from
// ui/e2e/fixtures/showing.json's own fields by the app's words and its
// length formatter (units.ts, the default units), so each quote stays what
// the app says of that scene, as turningcases.test.ts holds AH.5's; and the
// band's thickness share in words held to BAND_THICKNESS_SHARE.
import { describe, expect, it } from "vitest";
import * as fs from "node:fs";
import * as path from "node:path";
import { stopDisplayWords } from "./stop";
import { forceDisplayWords } from "./forcelaw";
import { BAND_THICKNESS_SHARE, bandWords } from "./rope";
import { fmtLength } from "./units";

describe("the guide's quotes of the showing fixture (rung AH.6)", () => {
  const repo = path.resolve(__dirname, "..", "..");
  const fixture = JSON.parse(fs.readFileSync(path.join(repo, "ui", "e2e", "fixtures", "showing.json"), "utf8")) as Record<string, Record<string, Record<string, unknown>>>;
  const guide = fs.readFileSync(path.join(repo, "ui", "README.md"), "utf8").replace(/\s+/g, " ");
  const fmt = (m: number): string => fmtLength(m);

  it("quotes the stop's depth as its words make it", () => {
    const depth = fixture["17-latch"]!["scenario.stops.0"]!.depth as number;
    expect(guide).toContain(`("${stopDisplayWords({ display: { depth, color: null } }, fmt)}")`);
  });

  it("quotes the damper's size as its words make it", () => {
    const size = fixture["22-lid"]!["tendons.forces.0"]!.size as number;
    expect(guide).toContain(`("${forceDisplayWords({ display: { size, color: null } }, fmt)}")`);
  });

  it("quotes the belt's band as its words make it, and its thickness share", () => {
    const width = fixture["20-belt"]!["tendons.cables.0"]!.width as number;
    expect(guide).toContain(`("${bandWords(width, fmt)}")`);
    const share = ({ 0.25: "a quarter" } as Record<number, string>)[BAND_THICKNESS_SHARE] ?? String(BAND_THICKNESS_SHARE);
    expect(guide).toContain(`\`diameter\` thick (${share} of its width where it gives none)`);
  });
});
