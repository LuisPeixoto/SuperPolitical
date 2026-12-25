import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const root = fileURLToPath(new URL(".", import.meta.url));

export default defineConfig({
  root,
  worker: { format: "es" },
  build: { target: ["es2022", "safari16", "chrome111"], outDir: "dist", emptyOutDir: true },
});
