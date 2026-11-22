// The part of the extension that does not need VS Code: finding the
// involve binary, starting `involve serve` on one file, and reading the
// address it serves from its ready line.  Kept apart so the unit tests
// (src/test/) run it under plain Node against the real binary.

import * as cp from "child_process";
import * as fs from "fs";
import * as path from "path";

/** The ready line `involve serve` and `involve view` print first:
 *  `Involve UI: http://127.0.0.1:PORT/...  (roots: ...)`. */
const READY = /^Involve UI: http:\/\/127\.0\.0\.1:(\d+)\//m;

/** The port in a ready line, or undefined when `text` holds none yet. */
export function readyPort(text: string): number | undefined {
  const m = READY.exec(text);
  return m ? Number(m[1]) : undefined;
}

/** The run id of a container served as the server's one root: the index's
 *  `<root number>/<path under the root>`, for a file root its file name. */
export function runId(file: string): string {
  return `0/${path.basename(file)}`;
}

/** The viewer's URL for that run, relative to the server's root URL
 *  (which ends in a slash, whatever proxy it goes through).  `theme`: the
 *  editor's, light or dark (rung N.7: the viewer's "System" theme in the
 *  editor is the editor's, not the operating system's). */
export function viewerPath(file: string, theme?: "light" | "dark"): string {
  return `?run=${encodeURIComponent(runId(file))}${theme ? `&theme=${theme}` : ""}`;
}

/** Light or dark for VS Code's ColorThemeKind (1 light, 2 dark, 3 high
 *  contrast, 4 high contrast light); the dark one for any kind a later
 *  VS Code adds. */
export function themeOf(kind: number): "light" | "dark" {
  return kind === 1 || kind === 4 ? "light" : "dark";
}

function executable(p: string): boolean {
  try {
    fs.accessSync(p, fs.constants.X_OK);
    return fs.statSync(p).isFile();
  } catch {
    return false;
  }
}

/** The folder a file's lookup starts from: the workspace folder that
 *  holds it (the deepest, when folders nest), else the file's own
 *  directory (a file opened outside every folder).  A relative
 *  `involve.path` and the search for a build both start here, so each
 *  project finds its own binary. */
export function baseFolder(file: string, folders: string[]): string {
  const inside = folders
    .filter((f) => {
      const r = path.relative(f, file);
      return r !== "" && !r.startsWith("..") && !path.isAbsolute(r);
    })
    .sort((x, y) => y.length - x.length);
  return inside[0] ?? path.dirname(file);
}

/** The workspace folders in the order a lookup tries them: `base` first
 *  when it is one of them, then the rest in the workspace's order. */
export function searchOrder(base: string, folders: string[]): string[] {
  return folders.includes(base) ? [base, ...folders.filter((f) => f !== base)] : folders;
}

/** The `involve.path` setting as a path: `${workspaceFolder}` is `base`, a
 *  leading `~` the home directory, and a relative path is taken against
 *  `base` (the project), never the editor's own working directory.  Empty
 *  stays empty (the search). */
export function resolveSetting(setting: string, base: string, home: string): string {
  let s = setting.trim().split("${workspaceFolder}").join(base);
  if (s === "~") s = home;
  else if (s.startsWith("~/") || s.startsWith("~\\")) s = path.join(home, s.slice(2));
  if (!s) return "";
  return path.isAbsolute(s) ? path.normalize(s) : path.resolve(base, s);
}

/** The binary to start: the `involve.path` setting when given; else
 *  `involve` on the PATH; else `target/release/involve` in a workspace
 *  folder or a folder directly below one (a checkout of Involve, built).
 *  Undefined when there is none; `tried` lists where it looked. */
export function findBinary(setting: string, folders: string[], env: NodeJS.ProcessEnv, tried: string[]): string | undefined {
  const exe = process.platform === "win32" ? "involve.exe" : "involve";
  if (setting) {
    tried.push(setting);
    return executable(setting) ? setting : undefined;
  }
  for (const dir of (env.PATH ?? "").split(path.delimiter)) {
    if (!dir) continue;
    const p = path.join(dir, exe);
    tried.push(p);
    if (executable(p)) return p;
  }
  for (const f of folders) {
    const cands = [path.join(f, "target", "release", exe)];
    try {
      for (const d of fs.readdirSync(f, { withFileTypes: true })) {
        if (d.isDirectory() && !d.name.startsWith(".") && d.name !== "node_modules") {
          cands.push(path.join(f, d.name, "target", "release", exe));
        }
      }
    } catch {
      /* an unreadable folder: nothing there */
    }
    for (const p of cands) {
      tried.push(p);
      if (executable(p)) return p;
    }
  }
  return undefined;
}

/** What the editor shows when no binary was found (rung M.6, the
 *  stranger's walk 1: the page listed every directory on the PATH, about
 *  120 lines).  The short instruction only; the places searched go to the
 *  output channel (`searchedText`). */
export function noBinaryText(searched: number): string {
  return (
    'No involve binary was found. Set "involve.path" in the settings, put involve on the PATH, ' +
    "or build it in a workspace folder (cargo build --release). " +
    `The ${searched} place${searched === 1 ? "" : "s"} searched are listed in the "Involve" output channel.`
  );
}

/** The output channel's list of the places searched, one a line. */
export function searchedText(tried: string[]): string {
  return ["no involve binary; searched:", ...tried.map((p) => `  ${p}`)].join("\n");
}

/** A running `involve serve` on one file. */
export interface Served {
  /** The process. */
  proc: cp.ChildProcess;
  /** The port, once the ready line is in; rejected with what the server
   *  said when it exits first or the timeout passes. */
  port: Promise<number>;
  /** What it printed on stderr (warnings, a refusal), for the log. */
  stderr: string[];
}

/** Starts `bin serve --port 0 --root file` (a free loopback port, that one
 *  file the only thing served) and waits up to `timeoutS` for the ready
 *  line.  `log` gets every line the server prints. */
export function serve(bin: string, file: string, timeoutS: number, log: (line: string) => void): Served {
  const proc = cp.spawn(bin, ["serve", "--port", "0", "--root", file], {
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
  const stderr: string[] = [];
  const port = new Promise<number>((resolve, reject) => {
    let out = "";
    let done = false;
    const finish = (f: () => void) => {
      if (!done) {
        done = true;
        clearTimeout(timer);
        f();
      }
    };
    const timer = setTimeout(
      () => finish(() => reject(new Error(`${bin} serve printed no address in ${timeoutS} s`))),
      timeoutS * 1000,
    );
    proc.stdout?.on("data", (d: Buffer) => {
      out += d.toString();
      for (const l of d.toString().split("\n")) if (l.trim()) log(l);
      const p = readyPort(out);
      if (p !== undefined) finish(() => resolve(p));
    });
    proc.stderr?.on("data", (d: Buffer) => {
      for (const l of d.toString().split("\n")) {
        if (l.trim()) {
          stderr.push(l);
          log(l);
        }
      }
    });
    proc.on("error", (e) => finish(() => reject(new Error(`${bin}: ${e.message}`))));
    proc.on("exit", (code, signal) =>
      finish(() =>
        reject(new Error(`involve serve stopped (${signal ?? `exit ${code}`}): ${stderr.join("\n") || "no message"}`)),
      ),
    );
  });
  return { proc, port, stderr };
}
