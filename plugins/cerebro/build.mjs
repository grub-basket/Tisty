import { copyFileSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "package");

// What travels beside the built view: the package Tisty reads, checks and serves, byte for byte.
export const CARRIED = [
  "manifest.json",
  "guide.md",
  "guide.en.md",
  "guide.fr.md",
  "LICENSE",
  "README.md",
  "locales/es.json",
  "locales/en.json",
  "locales/fr.json",
];

rmSync(out, { recursive: true, force: true });
await build({
  root: join(here, "src"),
  base: "./",
  logLevel: "warn",
  configFile: false,
  build: {
    outDir: out,
    emptyOutDir: true,
    target: "es2022",
    modulePreload: false,
    assetsInlineLimit: 0,
    sourcemap: false,
    rolldownOptions: {
      output: {
        entryFileNames: "view.js",
        chunkFileNames: "[name].js",
        assetFileNames: "[name][extname]",
      },
    },
  },
});
mkdirSync(out, { recursive: true });
for (const name of CARRIED) {
  mkdirSync(dirname(join(out, name)), { recursive: true });
  copyFileSync(join(here, name), join(out, name));
}

// The minified view drops its packages' licence headers, so their notices travel beside it.
const lock = JSON.parse(readFileSync(join(here, "package-lock.json"), "utf8"));
const bundled = Object.entries(lock.packages)
  .filter(([path, one]) => path && !one.dev && !one.link)
  .map(([path, one]) => ({ path, name: path.replace(/^.*node_modules\//, ""), version: one.version }))
  .sort((one, other) => (one.name < other.name ? -1 : 1));
const notices = bundled.map(({ path, name, version }) => {
  const licence = readdirSync(join(here, path)).find((file) => /^(licen[cs]e|copying)/i.test(file));
  if (!licence) throw new Error(`${name} ships no licence file to carry`);
  const text = readFileSync(join(here, path, licence), "utf8").replace(/\r\n/g, "\n").trim();
  return `${name} ${version}\n\n${text}\n`;
});
writeFileSync(join(out, "NOTICES.txt"), notices.join("\n---\n\n"));
