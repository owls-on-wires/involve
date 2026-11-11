#!/usr/bin/env bash
# Builds the viewer's web app (ui/, its README) into ui/dist, where the
# viewer crate's build script finds it and compiles it into the binary.
# Run it before `cargo build` when the app has changed: the build script
# watches ui/dist, so the next cargo build picks the new bundle up.  A
# release build refuses to run without it.
#
# `npm ci`, not `npm install`: the lock file decides every package, so two
# builds of one commit give the same bundle (and the same binary).  It needs
# the network the first time.  node is the one on PATH if there is one, else
# nixpkgs' nodejs through nix-shell.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
app="$(cd "$here/../ui" && pwd)"
if command -v npm >/dev/null 2>&1; then
    cd "$app" && npm ci && npm run build
else
    nix-shell -p nodejs --run "cd '$app' && npm ci && npm run build"
fi
echo "built: $app/dist"
