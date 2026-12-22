// The user-facing words of the READMEs a maker reads (M.6, the stranger's
// walk 2, finding 8): the viewer's README up to "For the developer", the
// VS Code extension's README and the shipped examples' README cite no
// rung, round, audit finding or ground rule of the record, and the
// examples' README names no file the release does not hold.  Since rung
// AN.2 (2.0.0) the extension is under clients/vscode/ and the examples'
// README is docs/examples.md, copied into the examples folder as its
// README.md by tools/pack_examples.sh (since AN.15b the folder examples/
// beside the binary in the release's one archive, tools/pack_release.sh's).
import * as fs from "node:fs";
import * as path from "node:path";
import { describe, expect, it } from "vitest";
import { CAMERA_SCHEMES, bindingsText, touchText, type MouseScheme } from "./keys";

const REPO = path.resolve(__dirname, "..", "..");

/** The citations of the record a user-facing text must not hold: a rung
 *  ("rung M.1", "M.4a", "N.6"), a round of a walk ("round 5"), an audit's
 *  finding ("F-1", "U-2"), a ground rule. */
const CITATIONS: [string, RegExp][] = [
  ["rung", /\brungs?\b/i],
  ["a rung's name", /(^|[^\w.])[MNVR]\.\d/],
  ["round N", /\bround \d/i],
  ["F-N", /\b[FUA]-\d/],
  ["ground rule", /ground rule/i],
  ["the record", /\bGOAL\.md\b|the owner's rule|'s ruling/i],
];

function citations(text: string): string[] {
  const out: string[] = [];
  text.split("\n").forEach((line, k) => {
    for (const [what, re] of CITATIONS) if (re.test(line)) out.push(`line ${k + 1} (${what}): ${line.trim()}`);
  });
  return out;
}

describe("the READMEs' user-facing words", () => {
  it("ui/README.md's use of the viewer cites nothing of the record", () => {
    const text = fs.readFileSync(path.join(REPO, "ui", "README.md"), "utf8");
    const cut = text.indexOf("\n## For the developer");
    expect(cut, "the developer's part has its heading").toBeGreaterThan(0);
    expect(citations(text.slice(0, cut))).toEqual([]);
  });
  it("clients/vscode/README.md cites nothing of the record", () => {
    expect(citations(fs.readFileSync(path.join(REPO, "clients", "vscode", "README.md"), "utf8"))).toEqual([]);
  });
  it("clients/vscode/README.md's install steps say what to do when the first open is as text", () => {
    // walk 3's finding 4: the note was only in the status list at the end
    const text = fs.readFileSync(path.join(REPO, "clients", "vscode", "README.md"), "utf8");
    const install = text.slice(text.indexOf("\n## Build and install"), text.indexOf("\n## What works"));
    expect(install.length).toBeGreaterThan(0);
    expect(install).toMatch(/can\s+open as text/);
    expect(install).toMatch(/open the file again/);
  });
  it("ui/README.md gives a checkbox Space, not Enter", () => {
    // walk 4's finding 5: it said a checkbox takes Space and Enter; a
    // checkbox toggles on Space alone (the browser's own control)
    const text = fs.readFileSync(path.join(REPO, "ui", "README.md"), "utf8").replace(/\s+/g, " ");
    expect(text).toContain("a checkbox Space (Enter leaves it as it is)");
    expect(text).not.toMatch(/checkbox or a button Space and Enter/);
  });
  it("docs/examples.md, the examples folder's README.md, names only the release's files", () => {
    const text = fs.readFileSync(path.join(REPO, "docs", "examples.md"), "utf8");
    expect(citations(text)).toEqual([]);
    expect(text).not.toMatch(/tests\/smoke|crates\//);
  });
  it("docs/install.md and README.md's Download section cite nothing of the record", () => {
    // rung AN.15c: the page a maker installs from, and the README's part
    // that sends them there (their asset names are docs.rs's to hold)
    expect(citations(fs.readFileSync(path.join(REPO, "docs", "install.md"), "utf8"))).toEqual([]);
    const readme = fs.readFileSync(path.join(REPO, "README.md"), "utf8");
    const at = readme.indexOf("\n## Download\n");
    expect(at, "README.md has its Download section").toBeGreaterThan(0);
    const end = readme.indexOf("\n## ", at + 1);
    expect(citations(readme.slice(at, end))).toEqual([]);
  });
  it("finds what it looks for", () => {
    expect(citations("rung M.1; the audit's F-1 (round 5), ground rule 1, U-2's fit")).toHaveLength(5);
    expect(citations("since M.2, outside the column")).toHaveLength(1);
    expect(citations("a 1.2 KB scene, 0.5 s, v1.2.0, a round post")).toEqual([]);
  });
});

// Rung B.3: README says each mouse scheme's bindings and the touch
// screen's in keys.ts's words (the table is the one place they are
// written; a binding changed there and not here fails).
describe("README's mouse bindings", () => {
  // the viewer's manual (docs/viewer.md) and the app's own (ui/README.md's
  // Settings, which docs/viewer.md copies)
  for (const file of [path.join("docs", "viewer.md"), path.join("ui", "README.md")])
    it(`are keys.ts's table, word for word, in ${file}`, () => {
      const flat = (t: string): string => t.replace(/\s+/g, " ");
      const text = flat(fs.readFileSync(path.join(REPO, file), "utf8"));
      for (const s of Object.keys(CAMERA_SCHEMES) as MouseScheme[]) expect(text).toContain(flat(bindingsText(s)));
      expect(text).toContain(flat(touchText()));
      // defect 3 of attempt 1: the middle-drag does not zoom toward a
      // pivot, and no sentence may say it zooms toward "the orbit's centre"
      expect(text).not.toContain("orbit's centre");
    });
});
