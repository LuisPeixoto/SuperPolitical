import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const path = (relative: string) => fileURLToPath(new URL(relative, import.meta.url));

export default defineConfig({
  plugins: [svelte()],
  resolve: { alias: { $lib: path("./src/lib"), $design: path("../../design") } },
  worker: { format: "es" },
  clearScreen: false,
  server: { port: 1430, strictPort: true, watch: { ignored: ["**/src-tauri/**"] }, fs: { allow: ["../.."] } },
  // The oldest webview the game supports is the one of macOS 13 and Ubuntu 22.04.
  build: { target: ["es2022", "safari16", "chrome111"], assetsInlineLimit: 0 },
  test: { include: ["src/**/*.test.ts"], environment: "node" },
});
