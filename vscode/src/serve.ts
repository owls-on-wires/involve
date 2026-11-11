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
 *  (which ends in a slash, whatever proxy it goes through). */
export function viewerPath(file: string): string {
  return `?run=${encodeURIComponent(runId(file))}`;
}

function executable(p: string): boolean {
  try {
    fs.accessSync(p, fs.constants.X_OK);
    return fs.statSync(p).isFile();
  } catch {
    return false;
  }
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
