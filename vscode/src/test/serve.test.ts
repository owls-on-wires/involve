// Unit tests of the extension's server handling under plain Node
// (`npm test`): the ready line, the run id, finding the binary, and - with
// INVOLVE_BIN and INVOLVE_ISIM set (the binary and an .isim) - the real
// `involve serve` started, its port read and its listing fetched.

import { test } from "node:test";
import * as assert from "node:assert/strict";
import * as fs from "fs";
import * as os from "os";
import * as path from "path";
import { findBinary, noBinaryText, readyPort, runId, searchedText, serve, themeOf, viewerPath } from "../serve";

test("the ready line gives the port", () => {
  assert.equal(readyPort("Involve UI: http://127.0.0.1:43123/  (roots: /x/a.isim)\n"), 43123);
  assert.equal(readyPort("Involve UI: http://127.0.0.1:8790/?run=0%2Fa.isim  (roots: a.isim)"), 8790);
  assert.equal(readyPort("WARN guide_uncovered: ...\nInvolve UI: http://127.0.0.1:5/ (roots: r)"), 5);
  assert.equal(readyPort("Involve UI: http://127.0.0"), undefined);
  assert.equal(readyPort(""), undefined);
});

test("the run id is the file's name under its one root", () => {
  assert.equal(runId("/a/b/stop.isim"), "0/stop.isim");
  assert.equal(viewerPath("/a/b/my run&1.isim"), "?run=0%2Fmy%20run%261.isim");
  assert.equal(viewerPath("/a/b/stop.isim", "light"), "?run=0%2Fstop.isim&theme=light");
});

test("the viewer's theme is the editor's: light for the light kinds, else dark", () => {
  assert.deepEqual([1, 2, 3, 4, 9].map(themeOf), ["light", "dark", "dark", "light", "dark"]);
});

test("no binary: the page gives the instruction, the channel the places searched", () => {
  const tried = Array.from({ length: 120 }, (_, i) => `/dir${i}/involve`);
  const page = noBinaryText(tried.length);
  // one short paragraph, no path in it, naming the three ways and the channel
  assert.ok(page.length < 300, page);
  assert.ok(!page.includes("/dir"), page);
  for (const want of ['"involve.path"', "PATH", "cargo build --release", '"Involve" output channel', "120 places"]) {
    assert.ok(page.includes(want), `${want}: ${page}`);
  }
  assert.ok(noBinaryText(1).includes("1 place searched"), noBinaryText(1));
  const channel = searchedText(tried).split("\n");
  assert.equal(channel.length, 121);
  assert.equal(channel[1], "  /dir0/involve");
});

test("the binary is the setting, else on the PATH, else a checkout's build", () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), "involve-ext-"));
  const exe = process.platform === "win32" ? "involve.exe" : "involve";
  const mk = (p: string) => {
    fs.mkdirSync(path.dirname(p), { recursive: true });
    fs.writeFileSync(p, "#!/bin/sh\n");
    fs.chmodSync(p, 0o755);
    return p;
  };
  const tried: string[] = [];
  assert.equal(findBinary("", [d], { PATH: "" }, tried), undefined);
  assert.ok(tried.includes(path.join(d, "target", "release", exe)));
  const below = mk(path.join(d, "involve", "target", "release", exe));
  assert.equal(findBinary("", [d], { PATH: "" }, []), below);
  const top = mk(path.join(d, "target", "release", exe));
  assert.equal(findBinary("", [d], { PATH: "" }, []), top);
  const onPath = mk(path.join(d, "bin", exe));
  assert.equal(findBinary("", [d], { PATH: path.join(d, "bin") }, []), onPath);
  assert.equal(findBinary(top, [], { PATH: path.join(d, "bin") }, []), top);
  assert.equal(findBinary(path.join(d, "none"), [d], { PATH: path.join(d, "bin") }, []), undefined);
  fs.rmSync(d, { recursive: true, force: true });
});

const bin = process.env.INVOLVE_BIN;
const isim = process.env.INVOLVE_ISIM;

test("involve serve starts on the file and lists it", { skip: !bin || !isim ? "INVOLVE_BIN and INVOLVE_ISIM unset" : false }, async () => {
  const s = serve(bin!, isim!, 20, () => {});
  try {
    const port = await s.port;
    assert.ok(port > 0);
    const r = await fetch(`http://127.0.0.1:${port}/api/runs`);
    const j = (await r.json()) as { runs: { id: string; kind: string }[] };
    assert.deepEqual(j.runs.map((x) => x.id), [runId(isim!)]);
    const page = await (await fetch(`http://127.0.0.1:${port}/${viewerPath(isim!)}`)).text();
    assert.match(page, /<title>Involve<\/title>/);
  } finally {
    s.proc.kill();
  }
});

test("a server that cannot start says why", { skip: !bin ? "INVOLVE_BIN unset" : false }, async () => {
  const s = serve(bin!, "/nonexistent-involve/x.isim", 20, () => {});
  await assert.rejects(s.port, /involve serve stopped|printed no address/);
  s.proc.kill();
});
