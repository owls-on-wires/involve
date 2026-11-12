// The end-to-end tests (e2e/): the binary's `involve serve` over the
// reference set's viewer runs (reference/V/runs), and this app in headless
// Chromium.  Chromium is nixpkgs' (CHROMIUM_PATH, set by the workspace's
// shell.nix; Playwright's own download is never used); WebGL is
// SwiftShader's, the same on a machine with no GPU as on a laptop.
import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "e2e",
  // one server per file, the decimations take minutes on a cold cache:
  // files one after another, tests in a file in order
  workers: 1,
  fullyParallel: false,
  timeout: 900_000,
  reporter: [["list"]],
  outputDir: "../out/e2e/results",
  use: {
    viewport: { width: 1400, height: 900 },
    // rung N.7: the suite's pages in the dark theme (the screenshots taken
    // in both, support.ts) and with motion reduced, so a camera or a panel
    // is where an action put it when the next step reads it; polish.spec.ts
    // sets its own where it tests the light theme and the motion
    colorScheme: "dark",
    reducedMotion: "reduce",
    launchOptions: {
      executablePath: process.env.CHROMIUM_PATH,
      args: [
        "--no-sandbox",
        "--disable-dev-shm-usage",
        "--use-gl=angle",
        "--use-angle=swiftshader",
        "--enable-unsafe-swiftshader",
        "--ignore-gpu-blocklist",
      ],
    },
  },
});
