"""Start the Involve UI server.

    cd /root/wt/involve-ui/involve && python3 ui/serve.py [--port 8790] [--root DIR ...]

It binds the loopback interface only (127.0.0.1 by default): the owner
opens it through the workspace's port forwarding, and there is no
authentication, so it must not listen on a public interface.  See
README.md and PROTOCOL.md."""

import argparse
import ipaddress
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.dirname(HERE), HERE]     # involve (the package) and server

from server.app import create_app                      # noqa: E402
from server.paths import DEFAULT_CACHE, DEFAULT_ROOTS  # noqa: E402

DEFAULT_PORT = 8790


def loopback(host):
    if host == "localhost":
        return True
    try:
        return ipaddress.ip_address(host).is_loopback
    except ValueError:
        return False


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--port", type=int, default=int(os.environ.get("INVOLVE_UI_PORT", DEFAULT_PORT)))
    ap.add_argument("--host", default="127.0.0.1", help="a loopback address (no other is accepted)")
    ap.add_argument("--root", action="append", help="a folder to find runs under (repeatable; default: "
                    + ", ".join(DEFAULT_ROOTS) + ")")
    ap.add_argument("--cache", default=DEFAULT_CACHE, help="decimated meshes and the run index")
    ap.add_argument("--app", default=os.path.join(HERE, "app", "dist"), help="the built web app to serve at /")
    a = ap.parse_args(argv)
    if not loopback(a.host):
        ap.error(f"--host {a.host}: the server has no authentication and binds loopback only")
    import uvicorn
    app = create_app(a.root or DEFAULT_ROOTS, a.cache, a.app)
    print(f"Involve UI: http://{a.host}:{a.port}/  (roots: {', '.join(a.root or DEFAULT_ROOTS)})", flush=True)
    uvicorn.run(app, host=a.host, port=a.port, log_level="warning")
    return 0


if __name__ == "__main__":
    sys.exit(main())
