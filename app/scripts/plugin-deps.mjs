import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, posix, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

// Licences a plugin may bundle and still ship under the AGPL. Build tools stay out of the bundle and install with --ignore-scripts.
export const LICENCES = new Set([
  "MIT",
  "ISC",
  "BSD-2-Clause",
  "BSD-3-Clause",
  "0BSD",
  "Apache-2.0",
  "MPL-2.0",
  "Zlib",
  "Unlicense",
  "CC0-1.0",
  "AGPL-3.0-only",
  "AGPL-3.0-or-later",
]);

const INSTALL_SCRIPTS = ["preinstall", "install", "postinstall", "prepare"];
const EXACT = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;
const FROM = /(?:import|export)\s[^"']*?from\s*["']([^"']+)["']|import\s*\(\s*["']([^"']+)["']\s*\)|import\s+["']([^"']+)["']/g;
const OWN_API = "tisty-api";

const filesOf = (folder) =>
  existsSync(folder)
    ? readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
        const at = join(folder, entry.name);
        return entry.isDirectory() ? filesOf(at) : /\.(?:m?[jt]sx?)$/.test(entry.name) ? [at] : [];
      })
    : [];

export const importsIn = (code) =>
  [...code.matchAll(FROM)].map((found) => found[1] ?? found[2] ?? found[3]);

const bare = (from) => {
  const parts = from.split("/");
  return from.startsWith("@") ? parts.slice(0, 2).join("/") : parts[0];
};

export function amissIn(name, manifest, lock, sources) {
  const wrong = [];
  const said = (why) => wrong.push(`${name}: ${why}`);
  const scripts = manifest.scripts ?? {};
  for (const step of INSTALL_SCRIPTS) {
    if (scripts[step]) said(`package.json runs a \`${step}\` script`);
  }
  const deps = manifest.dependencies ?? {};
  for (const [one, version] of Object.entries({ ...deps, ...(manifest.devDependencies ?? {}) })) {
    if (!EXACT.test(version) && !version.startsWith("file:")) {
      said(`${one} is asked for as \`${version}\`, not one exact version`);
    }
  }
  if (!lock) said("has no package-lock.json");
  for (const [at, one] of Object.entries(lock?.packages ?? {})) {
    if (!at) continue;
    if (one.dev || one.link) continue;
    if (one.hasInstallScript) said(`${at} runs an install script`);
    if (!LICENCES.has(one.license)) {
      said(`${at} is under ${one.license ?? "no licence"}, which a plugin cannot bundle`);
    }
  }
  for (const [file, code] of sources) {
    for (const from of importsIn(code)) {
      if (from === OWN_API) continue;
      if (from.startsWith(".")) {
        // Relative stays inside the plugin's own folder: climbing out would bundle code its list never named.
        const landed = posix.normalize(posix.join(posix.dirname(file), from));
        if (!landed.startsWith(`${name}/`)) said(`${file} imports ${from}, outside its own folder`);
        continue;
      }
      if (!Object.hasOwn(deps, bare(from))) said(`${file} imports ${from}, which package.json does not name`);
    }
  }
  return wrong;
}

export function amiss(root) {
  if (!existsSync(root)) return [];
  return readdirSync(root, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && existsSync(join(root, entry.name, "package.json")))
    .flatMap((entry) => {
      const own = join(root, entry.name);
      const manifest = JSON.parse(readFileSync(join(own, "package.json"), "utf8"));
      const lockAt = join(own, "package-lock.json");
      const lock = existsSync(lockAt) ? JSON.parse(readFileSync(lockAt, "utf8")) : null;
      const sources = filesOf(join(own, "src")).map((at) => [
        relative(root, at).split(sep).join("/"),
        readFileSync(at, "utf8"),
      ]);
      return amissIn(entry.name, manifest, lock, sources);
    });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("../../plugins/", import.meta.url));
  const wrong = amiss(root);
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`x  ${one}`);
    process.exit(1);
  }
  console.log("ok each plugin takes only what its package.json names, under licences that fit the AGPL");
}
