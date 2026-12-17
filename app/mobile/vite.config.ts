import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// The phone's own window: its page, its words and the sheet it reads documents with, nothing of the desktop's.
const mobile = dirname(fileURLToPath(import.meta.url));
const app = dirname(mobile);
const repository = dirname(app);
const locales = join(repository, "locales");

export default defineConfig({
  root: mobile,
  // Kept out of the phone's folder: a node_modules there makes npm take it for a package of its own.
  cacheDir: join(app, "node_modules", ".vite-mobile"),
  base: "./",
  resolve: { alias: { "@locales": locales } },
  plugins: [react()],
  build: { outDir: join(mobile, "dist"), emptyOutDir: true },
  clearScreen: false,
  server: {
    port: 1430,
    strictPort: true,
    host: process.env.TAURI_DEV_HOST || false,
    fs: {
      allow: [mobile, app, locales, join(repository, "packages"), join(repository, "node_modules")],
    },
    watch: { ignored: ["**/src-tauri/**"] },
  },
  test: {
    root: mobile,
    environment: "jsdom",
    setupFiles: "./src/tests/setup.ts",
    include: ["src/**/*.test.ts?(x)"],
    env: { TZ: "UTC" },
    testTimeout: 30000,
  },
});
