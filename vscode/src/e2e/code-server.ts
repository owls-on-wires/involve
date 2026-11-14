// The extension end to end in this workspace's editor (GOAL.md, rung V.1):
// headless Chromium opens the running code-server on the workspace, the
// explorer is walked down to an .isim, the file is opened from the
// explorer (a double click, as a person opens it), and the Involve viewer
// must come up inside the editor's webview - the app loaded from
// `involve serve` through the editor's port proxy, the run's frames all in,
// its meshes drawn - and a screenshot is taken.
//
//   CODE_SERVER_URL  a running editor to drive; unset, one is started:
//   CODE_SERVER_BIN  the code-server to start (default `code-server`), on a
//                    free loopback port with a user-data folder of its own
//                    (so its windows touch no one's terminals or layout) and
//                    the extensions folder EXTENSIONS_DIR (default
//                    $XDG_DATA_HOME/code-server/extensions, XDG_DATA_HOME
//                    defaulting to ~/.local/share: where `code-server
//                    --install-extension` installs);
//                    CODE_SERVER_ARGS adds arguments (space-separated)
//   WORKSPACE        the folder it opens (default /workspace)
//   ISIM             the file, relative to WORKSPACE
//   SHOT             where the screenshot goes (default: beside the file, .png)
//   CHROMIUM_PATH    the browser (nixpkgs', as the app's e2e suite)
//   EDITOR_THEME     the editor's colour theme, by name (default: the
//                    editor's own default, a light one); the viewer must
//                    open in its kind, light or dark (rung N.7)

import { chromium, type Frame, type Page } from "@playwright/test";
import * as cp from "child_process";
import * as fs from "fs";
import * as net from "net";
import * as os from "os";
import * as path from "path";

let URL_ = process.env.CODE_SERVER_URL ?? "";
let editor: cp.ChildProcess | undefined;
const WORKSPACE = process.env.WORKSPACE ?? "/workspace";
const ISIM = process.env.ISIM ?? "";
const SHOT = process.env.SHOT ?? path.join(WORKSPACE, ISIM.replace(/\.isim$/, "") + "-vscode.png");
const TIMEOUT = 180_000;

let current: Page | undefined;
/** A failure under way: its diagnostics and screenshot are still being written. */
let failing = false;

async function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const s = net.createServer();
    s.listen(0, "127.0.0.1", () => {
      const a = s.address();
      s.close(() => (typeof a === "object" && a ? resolve(a.port) : reject(new Error("no port"))));
    });
  });
}

/** Starts a code-server of this test's own; resolves when it answers. */
async function startEditor(): Promise<string> {
  const port = await freePort();
  const data = fs.mkdtempSync(path.join(os.tmpdir(), "involve-code-server-"));
  // a fresh profile asks whether to trust the folder, a modal dialog that
  // takes every click; this test opens only the owner's own workspace
  fs.mkdirSync(path.join(data, "User"), { recursive: true });
  fs.writeFileSync(
    path.join(data, "User", "settings.json"),
    JSON.stringify({
      "security.workspace.trust.enabled": false,
      "workbench.startupEditor": "none",
      ...(process.env.EDITOR_THEME ? { "workbench.colorTheme": process.env.EDITOR_THEME } : {}),
    }),
  );
  // only this extension, linked from where it is installed: the editor's
  // other extensions are not under test, and some act on the machine (a
  // terminal extension opened tmux clients on the owner's server)
  // (rung M.6, the stranger's walk 1: the default ignored XDG_DATA_HOME,
  // where code-server --install-extension puts it, and a missing folder
  // was a raw ENOENT)
  const dataHome = process.env.XDG_DATA_HOME || path.join(os.homedir(), ".local/share");
  const installed = process.env.EXTENSIONS_DIR ?? path.join(dataHome, "code-server/extensions");
  if (!fs.existsSync(installed)) {
    fail(
      `no extensions folder ${installed}: install the .vsix (code-server --install-extension ` +
        `involve-viewer.vsix, or with --extensions-dir DIR and EXTENSIONS_DIR=DIR here)`,
    );
  }
  const mine = fs.readdirSync(installed).filter((d) => d.startsWith("involve.involve-viewer-"));
  if (mine.length !== 1) fail(`want one involve.involve-viewer-* in ${installed}, found ${mine.length}`);
  const ext = path.join(data, "extensions");
  fs.mkdirSync(ext);
  fs.symlinkSync(path.join(installed, mine[0]), path.join(ext, mine[0]));
  const args = [
    "--bind-addr", `127.0.0.1:${port}`, "--auth", "none", "--disable-telemetry",
    "--user-data-dir", data, "--extensions-dir", ext,
    ...(process.env.CODE_SERVER_ARGS ?? "").split(" ").filter((a) => a),
    WORKSPACE,
  ];
  const env = { ...process.env };
  // code-server's own node is linked against the system's libraries; a
  // nix shell's library path breaks it (CLAUDE.md, "Environment")
  delete env.LD_LIBRARY_PATH;
  // inside an editor's terminal, code-server hands the folder to that
  // editor (VSCODE_IPC_HOOK_CLI) and exits 0 instead of starting its own
  for (const k of Object.keys(env)) if (k.startsWith("VSCODE_")) delete env[k];
  editor = cp.spawn(process.env.CODE_SERVER_BIN ?? "code-server", args, { env, stdio: ["ignore", "pipe", "pipe"] });
  editor.on("exit", () => fs.rmSync(data, { recursive: true, force: true }));
  const url = `http://127.0.0.1:${port}`;
  for (let i = 0; i < 600; i++) {
    if (editor.exitCode !== null) fail(`code-server exited ${editor.exitCode}`);
    try {
      if ((await fetch(url + "/healthz")).ok) return url;
    } catch {
      /* not up yet */
    }
    await new Promise((r) => setTimeout(r, 100));
  }
  fail("code-server did not answer in 60 s");
}

function stopEditor(): void {
  editor?.kill();
}

function fail(msg: string): never {
  console.error(`FAIL: ${msg}`);
  if (failing) throw new Error(msg);
  failing = true;
  if (current) {
    console.error(`frames: ${current.frames().map((f) => f.url()).join("\n  ")}`);
    // what the editor shows instead (the open tabs, the editor area's words,
    // any notification), then the picture - both before the editor is
    // stopped: stopped first, the page was gone by the time the screenshot
    // was asked for, and M.3's gate had no picture of its failures
    const page = current;
    void (async () => {
      const text = (sel: string) =>
        page
          .locator(sel)
          .allInnerTexts()
          .then((t) => t.map((x) => x.replace(/\s+/g, " ").trim()).filter(Boolean).join(" | "))
          .catch((e: unknown) => `(${String(e)})`);
      console.error(`tabs: ${await text(".tabs-container .tab")}`);
      console.error(`editor area: ${(await text(".part.editor .editor-group-container")).slice(0, 600)}`);
      console.error(`notifications: ${await text(".notifications-toasts, .notifications-center")}`);
    })()
      .then(() => page.screenshot({ path: SHOT.replace(/\.png$/, "-failed.png"), timeout: 8_000 }))
      .catch((e: unknown) => console.error(`failure screenshot: ${String(e)}`))
      .finally(() => {
        stopEditor();
        process.exit(1);
      });
    setTimeout(() => {
      stopEditor();
      process.exit(1);
    }, 10_000);
  } else {
    stopEditor();
    process.exit(1);
  }
  throw new Error(msg);
}

/** The explorer row of `name` at the tree's `depth` (1 = the folder's own
 *  children), waited for. */
async function row(page: Page, name: string, depth: number) {
  const r = page.locator(`.explorer-folders-view .monaco-list-row[aria-level="${depth}"]`, {
    has: page.locator(".label-name", { hasText: new RegExp(`^${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`) }),
  });
  await r.first().waitFor({ state: "visible", timeout: 30_000 });
  return r.first();
}

/** The viewer's frame, waited for.  `again`, when given, is asked every
 *  two seconds without a frame: it may open the file once more (true) when
 *  the editor opened it some other way. */
async function viewerFrame(page: Page, again?: () => Promise<boolean>): Promise<Frame> {
  const t0 = Date.now();
  let last = t0;
  let reopened = 0;
  while (Date.now() - t0 < TIMEOUT) {
    for (const f of page.frames()) {
      // the server's page: through the editor's proxy, or (a desktop
      // editor) the loopback address itself - never the editor's own page
      const u = f.url();
      if (/\/proxy\/\d+\//.test(u) || (/^http:\/\/127\.0\.0\.1:\d+\//.test(u) && !u.startsWith(URL_))) {
        if (reopened) console.log(`opened again ${reopened} time(s): the first open was as text`);
        return f;
      }
    }
    if (again && Date.now() - last > 2000) {
      last = Date.now();
      if (await again()) reopened++;
    }
    await page.waitForTimeout(250);
  }
  fail(`no viewer frame in ${TIMEOUT / 1000} s (opened again ${reopened} time(s)); frames: ${page.frames().map((f) => f.url()).join(", ")}`);
}

async function main(): Promise<void> {
  if (!ISIM) fail("ISIM (the .isim, relative to WORKSPACE) is unset");
  // a missing folder made a 30 s timeout with nothing said (rung M.6)
  if (!URL_ && !fs.existsSync(path.join(WORKSPACE, ISIM))) {
    fail(`no ${ISIM} under WORKSPACE=${WORKSPACE}: set WORKSPACE to the folder holding it`);
  }
  if (!URL_) URL_ = await startEditor();
  console.log(`editor: ${URL_}`);
  const parts = ISIM.split("/");
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ["--no-sandbox", "--disable-dev-shm-usage", "--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
  });
  // tall, so the explorer shows every row the walk passes (its list is
  // virtual: a row scrolled out of view is not in the page)
  const page = await browser.newPage({ viewport: { width: 1600, height: 2400 } });
  current = page;
  const consoleErrors: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error") consoleErrors.push(m.text());
  });
  const t0 = Date.now();
  await page.goto(`${URL_}/?folder=${encodeURIComponent(WORKSPACE)}`);
  await page.locator(".monaco-workbench").waitFor({ timeout: TIMEOUT });
  // the explorer, shown
  if (!(await page.locator(".explorer-folders-view").isVisible())) {
    await page.keyboard.press("Control+Shift+E");
  }
  await page.locator(".explorer-folders-view").waitFor({ timeout: TIMEOUT });
  for (let i = 0; i < parts.length - 1; i++) {
    const r = await row(page, parts[i]!, i + 1);
    if ((await r.getAttribute("aria-expanded")) !== "true") await r.click();
    await page.waitForFunction(
      ([n, d]) =>
        [...document.querySelectorAll(`.explorer-folders-view .monaco-list-row[aria-level="${d}"]`)].some(
          (e) => e.querySelector(".label-name")?.textContent === n && e.getAttribute("aria-expanded") === "true",
        ),
      [parts[i]!, String(i + 1)] as const,
    );
  }
  const file = await row(page, parts[parts.length - 1]!, parts.length);
  await file.dblclick();
  const tab = page.locator(".tabs-container .tab", { hasText: parts[parts.length - 1]! });
  await tab.first().waitFor({ timeout: 60_000 });
  const frame = await viewerFrame(page, async () => {
    // Opened as text: the editor's notice that the file is binary.  The
    // custom editor was not yet registered when the file was opened - the
    // remote extension host scans its extensions after the workbench is
    // interactive, and this walk clicks within seconds of the start (M.3's
    // gate: every dark-theme run, and the first run of a batch, on
    // code-server 4.91).  A person closes that tab and opens the file
    // again; so does this, and says how often it had to.
    const notice = page.locator(".part.editor", { hasText: "because it is either binary" });
    if (!(await notice.isVisible().catch(() => false))) return false;
    await page.keyboard.press("Control+W");
    await page.waitForTimeout(1000);
    await file.dblclick();
    await tab.first().waitFor({ timeout: 60_000 });
    return true;
  });
  console.log(`viewer frame: ${frame.url()}`);
  // the app's own state (window.__involve, as ui/e2e reads it): the run
  // open, its frames all in (a scene alone has none), no mesh still loading
  let state: Record<string, unknown> = {};
  const t1 = Date.now();
  for (;;) {
    state = ((await frame.evaluate("window.__involve ? window.__involve.state() : null").catch(() => null)) ?? {}) as Record<string, unknown>;
    if (state.ready && (state.complete || state.frames === 0) && state.meshesPending === 0) break;
    if (Date.now() - t1 > TIMEOUT) {
      const status = await frame.locator("#status").textContent().catch(() => "?");
      fail(`the viewer did not finish loading: ${JSON.stringify(state)}; status: ${status}`);
    }
    await page.waitForTimeout(500);
  }
  console.log(`viewer state: ${JSON.stringify(state)}`);
  if (!String(state.run ?? "").endsWith(parts[parts.length - 1]!)) fail(`the viewer opened ${state.run}`);
  // rung N.7: the viewer in the editor's theme (the workbench's classes:
  // vs light, vs-dark dark, hc-light and hc-black high contrast)
  const workbench = await page.evaluate(() => document.querySelector(".monaco-workbench")?.className ?? "");
  const editorTheme = /\b(vs|hc-light)\b/.test(workbench) && !/\bvs-dark\b/.test(workbench) ? "light" : "dark";
  const viewerTheme = await frame.evaluate("document.documentElement.dataset.theme");
  console.log(`themes: the editor's ${editorTheme}, the viewer's ${viewerTheme}`);
  if (viewerTheme !== editorTheme) fail(`the viewer is ${viewerTheme} in a ${editorTheme} editor`);
  if (Number(state.frames) > 0) await frame.evaluate(`window.__involve.seek(${Math.floor(Number(state.frames) / 2)})`);
  await page.waitForTimeout(1500);
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.waitForTimeout(1500);
  await page.screenshot({ path: SHOT });
  console.log(`screenshot: ${SHOT}`);
  console.log(`opened from the explorer to a drawn run in ${((Date.now() - t0) / 1000).toFixed(1)} s`);
  const appErrors = consoleErrors.filter((e) => !/Failed to load resource.*favicon|serviceWorker|\[Extension Host\]/i.test(e));
  if (appErrors.length) console.log(`console errors (the editor's and the app's): ${appErrors.join(" | ")}`);
  // close the editor this opened, so the window leaves nothing behind
  await page.keyboard.press("Control+W").catch(() => {});
  await page.waitForTimeout(500);
  await browser.close();
  stopEditor();
  console.log("PASS");
}

// a failure's own throw lands here too: a second fail() would throw out of
// this handler, an unhandled rejection that ends the process before the
// first one's diagnostics and screenshot are written (M.3's gate saw it)
main().catch((e) => {
  if (!failing) fail(String((e as Error).stack ?? e));
});
