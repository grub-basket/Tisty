import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// Agents moves into its plugin only while these suites pass unchanged, flag on and off, none skipped while on.
const HERE = dirname(fileURLToPath(import.meta.url));
const APP = resolve(HERE, "..");
const ROOT = resolve(APP, "..");
const TESTS = join(APP, "src", "tests");
export const LIST = join(HERE, "agents-parity.json");
export const MODES = ["on", "off"];
const PARTS = ["rust", "vitest"];
const SYSTEMS = { win32: "windows", darwin: "macos", linux: "linux" };
const FLAGGED = /skipIf\(\s*!\s*AGENTS_PLUGIN\b/;

const text = (one) => typeof one === "string" && one.trim() !== "";

export const read = (said) => {
  const list = JSON.parse(said);
  const faults = [];
  if (!text(list.flag) || !/^[a-z][a-z0-9_]*$/.test(list.flag)) faults.push("`flag` is no flag name");
  const rust = Array.isArray(list.rust) ? list.rust : [];
  if (rust.length === 0) faults.push("`rust` lists no suite");
  const pairs = new Set();
  rust.forEach((one, at) => {
    if (!text(one?.package) || !text(one?.filter)) faults.push(`rust[${at}] needs a package and a filter`);
    if (one?.only !== undefined && !Object.values(SYSTEMS).includes(one.only))
      faults.push(`rust[${at}] runs only on an unknown system: ${one.only}`);
    const pair = `${one?.package} ${one?.filter}`;
    if (pairs.has(pair)) faults.push(`rust[${at}] is listed twice`);
    pairs.add(pair);
  });
  const vitest = Array.isArray(list.vitest) ? list.vitest : [];
  if (vitest.length === 0) faults.push("`vitest` lists no file");
  vitest.forEach((one, at) => {
    if (!text(one) || !/^[\w.-]+\.test\.tsx?$/.test(one)) faults.push(`vitest[${at}] is no test file name: ${one}`);
  });
  if (new Set(vitest).size !== vitest.length) faults.push("`vitest` names a file twice");
  try {
    new RegExp(list.named);
  } catch {
    faults.push("`named` is no pattern");
  }
  const frozen = Array.isArray(list.frozen) ? list.frozen : [];
  if (frozen.length === 0 || !frozen.every(text)) faults.push("`frozen` needs its paths");
  return { list: { ...list, rust, vitest, frozen }, faults };
};

export const flagsFor = (flag, mode, already = "") => {
  const others = already
    .split(",")
    .map((one) => one.trim())
    .filter((one) => one !== "" && one.replace(/^-/, "") !== flag);
  return [...others, mode === "on" ? flag : `-${flag}`].join(",");
};

export const runsHere = (entry, platform) => entry.only === undefined || entry.only === SYSTEMS[platform];

// One run per entry: a filter that selects nothing fails alone instead of hiding behind the others.
export const nextestArgs = (entry) => ["nextest", "run", "-p", entry.package, "-E", entry.filter, "--no-tests=fail"];

export const unlisted = (names, list) => {
  const named = new RegExp(list.named);
  return names.filter((one) => /\.test\.tsx?$/.test(one) && named.test(one) && !list.vitest.includes(one)).sort();
};

export const missing = (names, list) => list.vitest.filter((one) => !names.includes(one));

const base = (path) => path.replaceAll("\\", "/").split("/").pop();

export const tally = (report, files) => {
  const per = new Map();
  for (const suite of report?.testResults ?? []) {
    const file = base(suite.name ?? "");
    const counts = per.get(file) ?? { passed: 0, failed: 0, skipped: 0 };
    const results = suite.assertionResults ?? [];
    for (const one of results) {
      if (one.status === "passed") counts.passed += 1;
      else if (one.status === "failed") counts.failed += 1;
      else counts.skipped += 1;
    }
    if (suite.status === "failed" && results.length === 0) counts.failed += 1;
    per.set(file, counts);
  }
  const sum = (key) => [...per.values()].reduce((all, one) => all + one[key], 0);
  return {
    per,
    passed: sum("passed"),
    failed: sum("failed"),
    skipped: sum("skipped"),
    unrun: files.filter((one) => !per.has(one)),
  };
};

export const skippedAmiss = (counted, mode, flagged) =>
  [...counted.per.entries()]
    .filter(([file, one]) => one.skipped > 0 && (mode === "on" || !flagged.includes(file)))
    .map(([file]) => file)
    .sort();

const pattern = (glob) => {
  let said = "";
  for (let at = 0; at < glob.length; at += 1) {
    if (glob.startsWith("**/", at)) {
      said += "(?:.*/)?";
      at += 2;
    } else if (glob.startsWith("**", at)) {
      said += ".*";
      at += 1;
    } else if (glob[at] === "*") said += "[^/]*";
    else said += glob[at].replace(/[.+?^${}()|[\]\\]/g, "\\$&");
  }
  return new RegExp(`^${said}$`);
};

export const frozenIn = (changed, globs) => {
  const held = globs.map(pattern);
  return changed.filter((path) => held.some((one) => one.test(path))).sort();
};

const said = (line) => console.log(line);
const fault = (line) => console.error(process.env.GITHUB_ACTIONS ? `::error::${line}` : line);

export const parsed = (argv) => {
  const asked = { modes: [], parts: [...PARTS], packages: [], check: false, dry: false, since: null };
  for (let at = 0; at < argv.length; at += 1) {
    const word = argv[at];
    const next = () => {
      at += 1;
      if (argv[at] === undefined) throw new Error(`${word} needs a value`);
      return argv[at];
    };
    if (word === "--mode") {
      const mode = next();
      if (!MODES.includes(mode)) throw new Error(`--mode is on or off, not ${mode}`);
      asked.modes.push(mode);
    } else if (word === "--only") {
      const part = next();
      if (!PARTS.includes(part)) throw new Error(`--only is rust or vitest, not ${part}`);
      asked.parts = [part];
    } else if (word === "--package") asked.packages.push(next());
    else if (word === "--frozen-since") asked.since = next();
    else if (word === "--check") asked.check = true;
    else if (word === "--dry-run") asked.dry = true;
    else throw new Error(`unknown argument ${word}`);
  }
  if (asked.modes.length === 0) asked.modes = [...MODES];
  return asked;
};

const checked = (list) => {
  const names = readdirSync(TESTS);
  return [
    ...missing(names, list).map((one) => `listed but not in app/src/tests: ${one}`),
    ...unlisted(names, list).map((one) => `${one} is named like an agents suite: list it in agents-parity.json`),
  ];
};

const frozenSince = (ref, list) => {
  const ran = spawnSync("git", ["diff", "--name-only", ref, "--"], { cwd: ROOT, encoding: "utf8" });
  if (ran.status !== 0) throw new Error(`git diff against ${ref} failed: ${ran.stderr.trim()}`);
  const changed = ran.stdout
    .split("\n")
    .map((one) => one.trim())
    .filter(Boolean);
  return frozenIn(changed, [...list.frozen, ...list.vitest.map((one) => `app/src/tests/${one}`)]);
};

const rustRun = (list, mode, asked) => {
  const env = { ...process.env, TISTY_FLAGS: flagsFor(list.flag, mode, process.env.TISTY_FLAGS), INSTA_UPDATE: "no" };
  const failed = asked.packages
    .filter((one) => !list.rust.some((entry) => entry.package === one))
    .map((one) => `${one} has no suite in agents-parity.json`);
  for (const entry of list.rust) {
    if (asked.packages.length > 0 && !asked.packages.includes(entry.package)) continue;
    if (!runsHere(entry, process.platform)) {
      said(`· skip ${entry.package} ${entry.filter}: runs only on ${entry.only}`);
      continue;
    }
    const args = nextestArgs(entry);
    said(`· ${mode}: cargo ${args.join(" ")}   (${entry.about})`);
    if (asked.dry) continue;
    const ran = spawnSync("cargo", args, { cwd: ROOT, env, stdio: "inherit" });
    if (ran.status !== 0) failed.push(`${entry.package} ${entry.filter}`);
  }
  return failed;
};

const vitestRun = (list, mode, asked) => {
  const vitest = join(dirname(createRequire(join(APP, "package.json")).resolve("vitest/package.json")), "vitest.mjs");
  const env = { ...process.env, TISTY_FLAGS: flagsFor(list.flag, mode, process.env.TISTY_FLAGS) };
  said(`· ${mode}: vitest run on ${list.vitest.length} files with TISTY_FLAGS=${env.TISTY_FLAGS}`);
  if (asked.dry) return [];
  const out = mkdtempSync(join(tmpdir(), "agents-parity-"));
  const report = join(out, `vitest-${mode}.json`);
  const args = [
    vitest,
    "run",
    "--reporter=dot",
    "--reporter=json",
    `--outputFile.json=${report}`,
    ...list.vitest.map((one) => `src/tests/${one}`),
  ];
  try {
    const ran = spawnSync(process.execPath, args, { cwd: APP, env, stdio: "inherit" });
    if (!existsSync(report)) return [`vitest ${mode} wrote no report (exit ${ran.status})`];
    const counted = tally(JSON.parse(readFileSync(report, "utf8")), list.vitest);
    const flagged = list.vitest.filter((one) => FLAGGED.test(readFileSync(join(TESTS, one), "utf8")));
    said(`  ${mode}: ${counted.passed} passed, ${counted.failed} failed, ${counted.skipped} skipped`);
    const faults = [];
    if (ran.status !== 0 || counted.failed > 0) faults.push(`vitest ${mode}: ${counted.failed} failed`);
    for (const one of counted.unrun) faults.push(`vitest ${mode}: ${one} did not run`);
    for (const one of skippedAmiss(counted, mode, flagged))
      faults.push(`vitest ${mode}: ${one} skipped tests ${mode === "on" ? "with the flag on" : "the flag does not explain"}`);
    return faults;
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
};

const main = (argv) => {
  const asked = parsed(argv);
  const { list, faults } = read(readFileSync(LIST, "utf8"));
  faults.push(...checked(list));
  if (asked.since) faults.push(...frozenSince(asked.since, list).map((one) => `changed since ${asked.since}: ${one}`));
  if (faults.length > 0 || asked.check) {
    faults.forEach(fault);
    if (faults.length === 0) said(`agents-parity.json holds: ${list.rust.length} rust suites, ${list.vitest.length} vitest files`);
    return faults.length === 0 ? 0 : 1;
  }
  const failed = [];
  for (const mode of asked.modes) {
    if (asked.parts.includes("rust")) failed.push(...rustRun(list, mode, asked).map((one) => `rust ${mode}: ${one}`));
    if (asked.parts.includes("vitest")) failed.push(...vitestRun(list, mode, asked));
  }
  failed.forEach(fault);
  if (failed.length === 0) said(`Agents parity holds with ${list.flag} ${asked.modes.join(" and ")}.`);
  return failed.length === 0 ? 0 : 1;
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    process.exit(main(process.argv.slice(2)));
  } catch (why) {
    fault(why.message);
    process.exit(2);
  }
}
