import { readdirSync, readFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

// A count only goes down: a file that drops a call lowers it here, so it never climbs back unseen.
const CALLS_LEFT_OUTSIDE_API = {};

const src = fileURLToPath(new URL("../src/", import.meta.url));

const CALL = /\binvoke\s*(?:<(?:[^<>]|<[^<>]*>)*>)?\s*\(/g;
const LOADED = /\bimport\(\s*["']@tauri-apps\/api\/core["']\s*\)/g;
const NAMED = /import\s*(?:type\s+)?\{([^}]*)\}\s*from\s*["']@tauri-apps\/api\/core["']/g;
const PASSED_ON = /export\s*(?:type\s+)?\{[^}]*\binvoke\b[^}]*\}\s*from\s*["']@tauri-apps\/api\/core["']/g;
const WHOLE = /import\s*\*\s*as\s+\w+\s+from\s*["']@tauri-apps\/api\/core["']/;

const filesOf = (folder) =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const at = join(folder, entry.name);
    return entry.isDirectory() ? filesOf(at) : /\.tsx?$/.test(entry.name) ? [at] : [];
  });

const outsideApiAndTests = (path) => !/^(api|tests)\//.test(path) && !/\.test\.tsx?$/.test(path);

const namesInvoke = (code) =>
  WHOLE.test(code) ||
  [...code.matchAll(NAMED)].some(([, names]) =>
    names.split(",").some((one) => /^(?:type\s+)?invoke\b/.test(one.trim())),
  );

export const callsIn = (code) => {
  const calls = [CALL, LOADED, PASSED_ON].reduce((sum, one) => sum + (code.match(one)?.length ?? 0), 0);
  return calls === 0 && namesInvoke(code) ? 1 : calls;
};

export const amiss = (found, left) => [
  ...Object.entries(found)
    .filter(([path, calls]) => calls > (left[path] ?? 0))
    .map(([path, calls]) => `${path} calls the core ${calls} times outside app/src/api/ (allowed ${left[path] ?? 0})`),
  ...Object.entries(left)
    .filter(([path, allowed]) => (found[path] ?? 0) < allowed)
    .map(([path, allowed]) => `${path} now calls the core ${found[path] ?? 0} times: lower its count from ${allowed}`),
];

const found = () =>
  Object.fromEntries(
    filesOf(src)
      .map((at) => [relative(src, at).split(sep).join("/"), at])
      .filter(([path]) => outsideApiAndTests(path))
      .map(([path, at]) => [path, callsIn(readFileSync(at, "utf8"))])
      .filter(([, calls]) => calls > 0),
  );

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const wrong = amiss(found(), CALLS_LEFT_OUTSIDE_API);
  if (wrong.length > 0) {
    for (const one of wrong) console.error(`x  ${one}`);
    process.exit(1);
  }
  const counts = Object.values(CALLS_LEFT_OUTSIDE_API);
  const left = counts.reduce((sum, calls) => sum + calls, 0);
  console.log(
    left === 0
      ? "ok only app/src/api/ calls the core"
      : `ok ${left} calls to the core are left outside app/src/api/, in ${counts.length} files`,
  );
}
