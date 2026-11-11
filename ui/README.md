# The Involve viewer app

The web app `involve serve` shows: the bodies of a run in 3-D, the cords
coloured by tension, a play / scrub timeline over the frames with the
run's events on it, section cuts and per-body opacity, a tooltip with a
cord's tension under the pointer. View only: runs are made by `involve run`.

TypeScript, Vite and three.js (0.160.0), no framework. The server's API
and the binary frame and mesh formats (`IVF1`, `IVM1`) are in
`PROTOCOL.md`.

## Build

```
../tools/build-app.sh        # npm ci && npm run build -> dist/
```

`dist/` is compiled into the binary by `crates/viewer/build.rs` (a release
build refuses to run without it; `INVOLVE_APP_DIST` names another dist).
`npm ci` installs exactly what `package-lock.json` pins, so one commit gives
one bundle. Neither `dist/` nor `node_modules/` is committed.

While working on the app, `npm run dev` serves it with hot reload and
forwards `/api` to a running `involve serve` (port 8790, or
`INVOLVE_UI_PORT`).

## Test

```
npm test                     # vitest: the decoders, playback, the tension colours
npm run e2e                  # @playwright/test: e2e/, against the binary's server
```

The e2e suite needs the reference set's viewer runs (`../reference/V/runs`),
a release binary built after `tools/build-app.sh` (`INVOLVE_BIN` names
another), and Chromium (`CHROMIUM_PATH`; Playwright's own browser download
is not used: install with `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1`).
`e2e/server.spec.ts` checks every server answer against the files
themselves (its own npz reader, the scene JSON, the STL);
`e2e/app.spec.ts` drives the page: each sample run plays, events on the
timeline, sections and hover, playback while still streaming, and the
frame rate (written with screenshots to `../out/e2e/`).
