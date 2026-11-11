/// <reference types="vitest" />
// Vite: `npm run build` writes dist/, which the Involve server serves at /
// (serve.py --app defaults to ui/app/dist); `npm run dev` serves the app with
// hot reload and forwards /api to a running server, so the same relative
// URLs work in both.  The server's port is the one serve.py defaults to,
// overridable with INVOLVE_UI_PORT exactly as serve.py reads it.
import { defineConfig } from "vite";

const SERVER_PORT = process.env.INVOLVE_UI_PORT ?? "8790";

export default defineConfig({
  base: "./",
  build: {
    outDir: "dist",
    emptyOutDir: true,
    // three.js alone is ~600 kB minified; one chunk is fine for a local tool.
    chunkSizeWarningLimit: 1200,
  },
  server: {
    host: "127.0.0.1",
    proxy: { "/api": `http://127.0.0.1:${SERVER_PORT}` },
  },
  test: { environment: "node", include: ["src/**/*.test.ts"] },
});
