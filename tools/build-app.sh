#!/usr/bin/env bash
# Builds the viewer's web app (involve-py/ui/app, the one TypeScript app
# both servers serve) into involve-py/ui/app/dist, where the viewer crate's
# build script finds it and compiles it into the binary (RUST-GOAL.md, rung
# R.7).  Run it before `cargo build` when the app has changed: the build
# script watches dist, so the next cargo build picks the new bundle up.
#
# `npm ci`, not `npm install`: the lock file decides every package, so two
# builds of one commit give the same bundle (and the same binary).  It needs
# the network the first time.  node comes from shell.nix (nodejs) when
# this runs inside it, else from nixpkgs.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
app="$(cd "$here/../../involve-py/ui/app" && pwd)"
if command -v npm >/dev/null 2>&1; then
    cd "$app" && npm ci && npm run build
else
    nix-shell -p nodejs --run "cd '$app' && npm ci && npm run build"
fi
echo "built: $app/dist"
