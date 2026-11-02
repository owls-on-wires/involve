#!/usr/bin/env python3
"""Post a line to the project's ntfy topic: `python3 tools/notify.py "rung 0.1 passed"`.
Uses the nix curl (the /usr/bin one dies on this shell's LD_LIBRARY_PATH)."""

import subprocess
import sys

TOPIC = "https://ntfy.sh/radiant-strike-mk2"


def notify(message, title="Involve"):
    r = subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", "-H", f"Title: {title}",
                        "-d", message, TOPIC], capture_output=True, text=True)
    ok = r.stdout.strip() == "200"
    if not ok:
        print(f"notify failed: {r.stdout} {r.stderr}", file=sys.stderr)
    return ok


if __name__ == "__main__":
    sys.exit(0 if notify(" ".join(sys.argv[1:])) else 1)
