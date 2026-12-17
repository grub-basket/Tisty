import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer, type Plugin } from "vite";
import { defineConfig } from "vitest/config";
import babel from "@rolldown/plugin-babel";
import react, { reactCompilerPreset } from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { defines, OVERRIDE, parseFlags, turnedOn } from "./src/flagsFile";
import { globeShaders } from "./src/ui/brainsty/globeShader";

const host = process.env.TAURI_DEV_HOST;

const app = dirname(fileURLToPath(import.meta.url));
const repository = dirname(app);
// Found by walking up, so a copy of the app in a mutation sandbox still reads the repository's languages.
const locales = (function up(from: string): string {
  const here = join(from, "locales");
  if (existsSync(join(here, "en", "meta.json"))) return here;
  const above = dirname(from);
  return above === from ? join(repository, "locales") : up(above);
})(app);
// Found the same way, so a mutation sandbox still leaves the repository's packages out of the compiler.
const packages = (function up(from: string): string {
  const here = join(from, "packages");
  if (existsSync(join(here, "tisty-light-viewer"))) return here;
  const above = dirname(from);
  return above === from ? join(repository, "packages") : up(above);
})(app);
const featuresFile = (function up(from: string): string {
  const here = join(from, "features.toml");
  if (existsSync(here)) return here;
  const above = dirname(from);
  if (above === from) throw new Error("no features.toml in the app's folder or any folder above it");
  return up(above);
})(app);
// A flag that is off is a literal `false` to the bundler, so what it gates falls out of the bundle.
const flags = turnedOn(parseFlags(readFileSync(featuresFile, "utf8")), process.env[OVERRIDE]);
const EDITOR_PAGE = /[\\/]src[\\/]ui[\\/]Page\.tsx$/;

// The React Compiler memoizes the window's own components and hooks. The packages beside it keep
// their own memos, and the tests are not compiled. TISTY_COMPILER_LOG=1 says what it left as written, and why.
const inside = (folder: string) =>
  new RegExp(`^${folder.replaceAll("\\", "/").replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}/`);
type Heard = { kind: string; fnName?: string | null; reason?: unknown; detail?: unknown };
const preset = reactCompilerPreset({
  panicThreshold: "none",
  logger: process.env.TISTY_COMPILER_LOG
    ? {
        logEvent(file: string | null, event: Heard) {
          if (event.kind === "CompileSuccess") return;
          const said = event.detail ?? event.reason;
          const words = typeof said === "object" ? JSON.stringify(said) : String(said ?? "");
          console.warn(`[react-compiler] ${event.kind} ${file} ${event.fnName ?? ""} ${words}`);
        },
      }
    : undefined,
});
const compiler = {
  ...preset,
  rolldown: {
    ...preset.rolldown,
    filter: {
      ...preset.rolldown.filter,
      id: { exclude: [/[\\/]node_modules[\\/]/, inside(packages), /[\\/]src[\\/]tests[\\/]/] },
    },
  },
};

// The viewer builds apart so no React meets its Solid; in development its own server answers under the same address.
const lightViewer: Plugin = {
  name: "tisty-light-viewer",
  apply: "serve",
  async configureServer(server) {
    // A script that runs Vite as a middleware has no server whose closing would close this one, and never asks for the viewer.
    const { httpServer } = server;
    if (process.env.VITEST || !httpServer) return;
    const own = await createServer({
      configFile: join(repository, "packages/tisty-light-viewer/vite.config.ts"),
      server: { middlewareMode: true, hmr: false, ws: false },
      appType: "mpa",
    });
    server.middlewares.use((request, response, next) =>
      request.url?.startsWith("/viewer/") ? own.middlewares(request, response, next) : next(),
    );
    httpServer.once("close", () => void own.close());
  },
};

export default defineConfig(async ({ command }) => ({
  resolve: { alias: { "@locales": locales } },
  define: defines(flags),
  plugins: [react(), babel({ presets: [compiler] }), tailwindcss(), lightViewer, globeShaders({ mustSew: command === "build" })],
  optimizeDeps: { rolldownOptions: { plugins: [globeShaders()] } },
  build: {
    rolldownOptions: {
      output: {
        chunkFileNames: (chunk: { moduleIds: readonly string[] }) =>
          `assets/${chunk.moduleIds.some((id) => EDITOR_PAGE.test(id)) ? "Page" : "[name]"}-[hash].js`,
      },
    },
  },

  test: {
    environment: "jsdom",
    setupFiles: "./src/tests/setup.ts",
    include: ["src/**/*.test.ts?(x)", "../packages/*/tests/**/*.test.ts?(x)"],
    exclude: ["../packages/tisty-light-viewer/**", "**/node_modules/**"],
    env: { TZ: "UTC" },
    testTimeout: 30000,
    coverage: {
      provider: "v8" as const,
      reporter: ["text-summary", "lcov"],
      reportsDirectory: "coverage",
      // The packages live beside the app, outside its root, and are measured all the same.
      allowExternal: true,
      include: ["src/**/*.{ts,tsx}", "../packages/*/src/**/*.{ts,tsx}"],
      exclude: ["src/tests/**", "src/main.tsx", "src/vite-env.d.ts", "../packages/tisty-light-viewer/**"],
    },
  },

  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    fs: {
      allow: [app, locales, ...["packages", "node_modules", "contracts/dist/typescript"].map((one) => join(repository, one))],
    },
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
