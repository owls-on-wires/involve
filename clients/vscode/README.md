# Involve for VS Code

Opens Involve's one-file runs and scenes in the Involve viewer, inside the
editor: double-click an `.isim` (a run: the scene, its meshes and the run's
outputs) or an `.iscene` (a scene and its meshes) in the explorer and the
viewer shows the bodies in 3-D, the cords coloured by tension and the
timeline with the run's events.

It is a read-only custom editor (`involve.viewer`). On open it starts
`involve serve --port 0 --root FILE` - the file as the server's only root,
on a free loopback port - waits for the address the server prints, and
shows the web app the binary carries in a webview. Every editor open on one
file shares its server; the server stops when the last one closes. In a
browser-based editor (code-server) the webview reaches the server through
the editor's port proxy (`vscode.env.asExternalUri`).

The viewer opens in the editor's theme: light for a light or high
contrast light theme, dark for the others (the address carries
`&theme=light` or `&theme=dark`; the viewer's settings, the gear at the
foot of its activity bar, can choose another, and its "System" choice
reads "As the editor"). The viewer is laid out as the editor is: its
own activity bar of Files, Bodies, View and Settings at
the webview's left, the column of the view chosen beside it, the 3-D
view, and the player along the bottom. An editor opened before the editor's theme changed keeps its
page as it is (its frame and view); one opened after takes the new
theme. The webview's own background is the editor's while the viewer
loads.

## Validating scenes

The extension validates a scene against Involve's scene schema as it is
edited: a file named `scene.json` or `*.scene.json` is checked against
`docs/scene.schema.json` (what `involve schema` prints, copied into the
package by `npm run compile`), so the editor completes its keys and
underlines a field the schema refuses, a guide's number past its bound
among them. The schema refuses only what Involve's reader refuses; the
reader refuses more (a rule between fields, a name), so `involve check`
stays the judge. An `.iscene` is a zip of a scene and its meshes, which
the editor does not open as JSON: its scene is validated when it is
written, as `scene.json`, before `involve pack` packs it.

`npm test` holds the shipped copy to the schema (`src/test/schema.test.ts`):
`out/scene.schema.json` must be `docs/scene.schema.json` byte for byte,
every `docs/examples/*/scene.json` must be valid against it, and a scene
of an older version, one with the old layout's `tendons` section, an
unknown field or a body without its `name` must be refused at that path.
The editor's validator is not available under plain Node, so the test
carries a small one (`src/test/schema.ts`) for the keywords the schema
uses, and fails on a schema with any other keyword.

## Settings

- `involve.path`: the `involve` binary. Empty (the default): `involve` on
  the `PATH`, else `target/release/involve` in the workspace folder that
  holds the opened file or a folder directly below it (a built checkout
  of Involve), then in the other workspace folders.
- `involve.startTimeout`: seconds to wait for the server's address (30).

Both are resource settings: a project's `.vscode/settings.json`, or a
folder of a multi-root workspace, can set its own, and it wins over the
user setting for files in that folder. A relative `involve.path` is
taken against the workspace folder that holds the opened file (the
file's own directory when it is in none), so

```json
{ "involve.path": "target/release/involve" }
```

in the user settings runs each checkout's own build, and
`"../involve/target/release/involve"` in a project's settings runs a
sibling checkout's. `${workspaceFolder}` and a leading `~/` are expanded.

A workspace's `involve.path` names a program the editor runs, so it is
read only in a trusted workspace; in restricted mode the user setting
applies. A server already running keeps its binary until the last
editor on its file closes: reopen the file after changing the setting.

The server's output goes to the "Involve" output channel.

## Build and install

With Node.js:

```
npm ci
npm run compile          # tsc: src/ -> out/
npm test                 # unit tests; INVOLVE_BIN and INVOLVE_ISIM add a real server's
npm run package          # vsce: involve-viewer.vsix
code --install-extension involve-viewer.vsix         # VS Code
code-server --install-extension involve-viewer.vsix  # code-server
```

In code-server, a file opened in the first seconds after the editor starts
can open as text ("binary or uses an unsupported text encoding") instead of
in the viewer: the editor has not yet loaded its extensions, so it does not
know the viewer yet. Close that tab and open the file again; from then on
it opens in the viewer. (Seen on code-server 4.91 in three of four test
runs on 2026-11-13; not on 1.109. `npm run e2e` reopens it itself and says
how often it had to: "opened again 1 time(s)".)

The custom editor's `priority` is `default`, so an `.isim` or `.iscene`
opens in the viewer without any setting; to make it explicit, add to
`.vscode/settings.json`:

```json
"workbench.editorAssociations": { "*.isim": "involve.viewer", "*.iscene": "involve.viewer" }
```

`npm run e2e` (`out/e2e/code-server.js`) starts a code-server of its own
(`CODE_SERVER_BIN`; a fresh profile, workspace trust off, only this
extension, linked from where it is installed) on a free port, drives it in
headless Chromium (`CHROMIUM_PATH`): it walks the explorer to `ISIM` (a
path under the workspace), opens it with a double click, waits for the
viewer to draw it - every frame and mesh in - and saves a screenshot
(`SHOT`). It reads these variables:

- `WORKSPACE`: the folder the editor opens, `ISIM` being relative to it
  (default `/workspace`; set it to the folder you open);
- `ISIM`: the `.isim` or `.iscene` to open, relative to `WORKSPACE`;
- `EXTENSIONS_DIR`: where the extension is installed (default
  `$XDG_DATA_HOME/code-server/extensions`, with `XDG_DATA_HOME` defaulting
  to `~/.local/share`: where `code-server --install-extension` puts it;
  set it to the folder given to `--extensions-dir` when you install there);
- `CODE_SERVER_BIN`: the code-server to start (default `code-server`), and
  `CODE_SERVER_ARGS`, more arguments for it; `CODE_SERVER_URL` drives an
  editor already running instead;
- `CHROMIUM_PATH`: the browser; `SHOT`: the screenshot's path (default
  beside the file); `EDITOR_THEME`: the editor's colour theme by name.

The extension finds `involve` as *Settings* says; the harness's editor
inherits its `PATH`. For example, from this repository's root:

```
code-server --extensions-dir /tmp/ext --install-extension clients/vscode/involve-viewer.vsix
mkdir -p /tmp/ws && target/release/involve pack docs/examples/3-capstan -o /tmp/ws/3-capstan.iscene
cd clients/vscode && PATH=$PWD/../../target/release:$PATH WORKSPACE=/tmp/ws \
  ISIM=3-capstan.iscene EXTENSIONS_DIR=/tmp/ext SHOT=/tmp/capstan.png npm run e2e
```

When no binary is found the editor shows the short instruction, and the
places searched are listed in the "Involve" output channel.

## What works and what does not

Checked 2026-11-11 against code-server 4.x (VS Code 1.109) on Linux, with
the extension installed from the `.vsix`:

- works: an `.isim` (a run with frames, events, cords) and an `.iscene`
  (a scene alone) open from the explorer by double click and draw in the
  webview, through code-server's `/proxy/PORT/` (`npm run e2e`, 19 s from
  the double click to a drawn run, most of it the editor starting);
- works (2026-11-12): the viewer in the editor's theme, the
  e2e harness checking the viewer's theme against the workbench's;
- works: the server is shared by the editors open on one file and stops
  with the last;
- seen (2026-11-13, code-server 4.91 / Code 1.91 from nixpkgs): a file
  double-clicked within seconds of the editor's start can open as text
  first; what to do is under *Build and install*. Not seen on 1.109;
- not tried: desktop VS Code (there the webview reaches `127.0.0.1`
  through `asExternalUri`'s port mapping, the documented path), Windows and
  macOS, VS Code's remote modes other than code-server;
- not built: the Marketplace (the package is local, publisher `involve`);
  a view of a folder of runs (`involve view DIR` does that in the
  browser); live reload when the file changes (close and reopen).
