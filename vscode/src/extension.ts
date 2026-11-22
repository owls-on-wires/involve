// The Involve extension: a read-only custom editor for `*.isim` and
// `*.iscene` (Involve's one-file runs and scenes) that starts
// `involve serve --port 0` on the file, waits for the address it prints,
// and shows the viewer - the web app the binary serves - in a webview, in
// an iframe to that server.
//
// One server per file, shared by every editor open on it and stopped when
// the last one closes.  The server binds the loopback interface only; the
// webview reaches it through `vscode.env.asExternalUri`, which in a remote
// or browser-based editor (code-server, this workspace's) is the editor's
// own port proxy (`/proxy/PORT/`) and on the desktop the address itself.
// The app loads its assets and asks the API by relative URLs, so it works
// under such a prefix.  Declared the way this workspace's Serenity viewer
// opens `*.glb` (`customEditors` here, `workbench.editorAssociations` in
// the workspace's settings).

import * as os from "os";
import * as vscode from "vscode";
import {
  Served,
  baseFolder,
  findBinary,
  noBinaryText,
  resolveSetting,
  searchOrder,
  searchedText,
  serve,
  themeOf,
  viewerPath,
} from "./serve";

const VIEW_TYPE = "involve.viewer";

interface Shared {
  served: Served;
  users: number;
}

/** The servers running, by file. */
const servers = new Map<string, Shared>();

let log: vscode.OutputChannel;

/** The binary for `file`: its folder's `involve.path` (a resource setting,
 *  so each folder of a workspace, or each project's
 *  `.vscode/settings.json`, may name its own; a relative one is taken
 *  against that folder), else the search, from that folder first.  A
 *  workspace's value is read only once the workspace is trusted
 *  (`restrictedConfigurations`): it names a program to run. */
function binary(file: vscode.Uri): string {
  const setting = vscode.workspace.getConfiguration("involve", file).get<string>("path", "");
  const folders = (vscode.workspace.workspaceFolders ?? []).map((f) => f.uri.fsPath);
  const base = baseFolder(file.fsPath, folders);
  const tried: string[] = [];
  const bin = findBinary(resolveSetting(setting, base, os.homedir()), searchOrder(base, folders), process.env, tried);
  if (!bin) {
    // the places searched to the output channel, the page the instruction
    log.appendLine(searchedText(tried));
    throw new Error(noBinaryText(tried.length));
  }
  return bin;
}

/** The server for `file`, started if none is running. */
function acquire(uri: vscode.Uri): Shared {
  const file = uri.fsPath;
  const running = servers.get(file);
  if (running && running.served.proc.exitCode === null && !running.served.proc.killed) {
    running.users += 1;
    return running;
  }
  const timeout = vscode.workspace.getConfiguration("involve", uri).get<number>("startTimeout", 30);
  const bin = binary(uri);
  log.appendLine(`starting ${bin} serve --port 0 --root ${file}`);
  const s: Shared = { served: serve(bin, file, timeout, (l) => log.appendLine(l)), users: 1 };
  servers.set(file, s);
  s.served.proc.on("exit", () => {
    if (servers.get(file) === s) servers.delete(file);
  });
  return s;
}

function release(file: string, s: Shared): void {
  s.users -= 1;
  if (s.users <= 0) {
    log.appendLine(`stopping the server for ${file}`);
    s.served.proc.kill();
    if (servers.get(file) === s) servers.delete(file);
  }
}

function escapeHtml(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

/** The webview's page: the viewer in an iframe filling it.  The CSP lets
 *  the page do nothing but frame the server's origin and style itself.
 *  Its background is the editor's (VS Code's own variable), so the pane
 *  shows no foreign colour while the viewer loads. */
function viewerHtml(url: string, origin: string): string {
  const csp = `default-src 'none'; frame-src ${origin}; style-src 'unsafe-inline'`;
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="${escapeHtml(csp)}">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>html, body { margin: 0; padding: 0; width: 100%; height: 100%; overflow: hidden; background: var(--vscode-editor-background, #111); }
iframe { width: 100%; height: 100%; border: none; display: block; }</style>
</head>
<body><iframe id="involve" src="${escapeHtml(url)}" title="Involve viewer" allow="fullscreen"></iframe></body>
</html>`;
}

function messageHtml(title: string, text: string): string {
  return `<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<style>body { font: 13px sans-serif; color: var(--vscode-editor-foreground, #ccc); background: var(--vscode-editor-background, #111); padding: 1.5em; }
pre { white-space: pre-wrap; }</style></head>
<body><h3>${escapeHtml(title)}</h3><pre>${escapeHtml(text)}</pre></body></html>`;
}

class Provider implements vscode.CustomReadonlyEditorProvider {
  openCustomDocument(uri: vscode.Uri): vscode.CustomDocument {
    return { uri, dispose: () => {} };
  }

  async resolveCustomEditor(doc: vscode.CustomDocument, panel: vscode.WebviewPanel): Promise<void> {
    // the page itself runs no script (its CSP allows none), but the
    // webview's sandbox is inherited by the iframe it holds, and the viewer
    // in that iframe is a script: without allow-scripts it never starts
    panel.webview.options = { enableScripts: true };
    const file = doc.uri.fsPath;
    panel.webview.html = messageHtml("Involve", `starting the viewer for ${file} ...`);
    let shared: Shared;
    try {
      shared = acquire(doc.uri);
    } catch (e) {
      panel.webview.html = messageHtml("The Involve viewer could not start", String((e as Error).message ?? e));
      return;
    }
    panel.onDidDispose(() => release(file, shared));
    try {
      const port = await shared.served.port;
      const root = await vscode.env.asExternalUri(vscode.Uri.parse(`http://127.0.0.1:${port}/`));
      // a proxy's external URI keeps only the root (code-server drops the
      // path and query): the run is added to it here
      let base = root.toString(true);
      if (!base.endsWith("/")) base += "/";
      // the viewer in the editor's theme (light or dark) unless its own
      // settings choose one; a change of the editor's theme reaches a
      // viewer opened after it (an open one keeps its page, frame and view)
      const url = base + viewerPath(file, themeOf(vscode.window.activeColorTheme.kind));
      const origin = new URL(base).origin;
      log.appendLine(`${file}: ${url}`);
      panel.webview.html = viewerHtml(url, origin);
    } catch (e) {
      panel.webview.html = messageHtml("The Involve viewer could not start", String((e as Error).message ?? e));
    }
  }
}

export function activate(context: vscode.ExtensionContext): void {
  log = vscode.window.createOutputChannel("Involve");
  context.subscriptions.push(log);
  context.subscriptions.push(
    vscode.window.registerCustomEditorProvider(VIEW_TYPE, new Provider(), {
      webviewOptions: { retainContextWhenHidden: true },
      supportsMultipleEditorsPerDocument: true,
    }),
  );
  context.subscriptions.push(
    vscode.commands.registerCommand("involve.openViewer", async (uri?: vscode.Uri) => {
      const target = uri ?? vscode.window.activeTextEditor?.document.uri;
      if (target) await vscode.commands.executeCommand("vscode.openWith", target, VIEW_TYPE);
    }),
  );
}

export function deactivate(): void {
  for (const s of servers.values()) s.served.proc.kill();
  servers.clear();
}
