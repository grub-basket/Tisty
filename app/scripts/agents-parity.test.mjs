import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import {
  LIST,
  flagsFor,
  frozenIn,
  missing,
  nextestArgs,
  parsed,
  read,
  runsHere,
  skippedAmiss,
  tally,
  unlisted,
} from "./agents-parity.mjs";

const good = () => ({
  flag: "agents_plugin",
  rust: [{ package: "tisty-core", filter: "test(/^agents::/)" }],
  vitest: ["agentCard.test.tsx"],
  named: "^agent",
  frozen: ["crates/tisty-core/src/agents/**/*_test.rs"],
});
const faultsOf = (list) => read(JSON.stringify(list)).faults;

test("the list as it ships holds, and names every agents suite in app/src/tests", () => {
  const { list, faults } = read(readFileSync(LIST, "utf8"));
  assert.deepEqual(faults, []);
  const names = readdirSync(join(fileURLToPath(new URL("..", import.meta.url)), "src", "tests"));
  assert.deepEqual(missing(names, list), []);
  assert.deepEqual(unlisted(names, list), []);
});

test("a list without its flag, suites, files or frozen paths is refused", () => {
  assert.deepEqual(faultsOf(good()), []);
  assert.match(faultsOf({ ...good(), flag: "Agents" }).join(), /flag/);
  assert.match(faultsOf({ ...good(), rust: [] }).join(), /rust/);
  assert.match(faultsOf({ ...good(), vitest: [] }).join(), /vitest/);
  assert.match(faultsOf({ ...good(), frozen: [] }).join(), /frozen/);
  assert.match(faultsOf({ ...good(), named: "(" }).join(), /named/);
});

test("a rust entry needs its package and filter, a known system, and is listed once", () => {
  assert.match(faultsOf({ ...good(), rust: [{ package: "tisty-core" }] }).join(), /package and a filter/);
  assert.match(faultsOf({ ...good(), rust: [{ ...good().rust[0], only: "beos" }] }).join(), /unknown system/);
  assert.match(faultsOf({ ...good(), rust: [good().rust[0], good().rust[0]] }).join(), /twice/);
});

test("a vitest entry is a bare test file name, named once", () => {
  assert.match(faultsOf({ ...good(), vitest: ["src/tests/agentCard.test.tsx"] }).join(), /no test file/);
  assert.match(faultsOf({ ...good(), vitest: ["agentCard.tsx"] }).join(), /no test file/);
  assert.match(faultsOf({ ...good(), vitest: ["a.test.ts", "a.test.ts"] }).join(), /twice/);
});

test("the flag is set on or off while the caller's other flags stay", () => {
  assert.equal(flagsFor("agents_plugin", "on"), "agents_plugin");
  assert.equal(flagsFor("agents_plugin", "off"), "-agents_plugin");
  assert.equal(flagsFor("agents_plugin", "off", "relay, -agents_plugin,phone"), "relay,phone,-agents_plugin");
  assert.equal(flagsFor("agents_plugin", "on", "-agents_plugin"), "agents_plugin");
});

test("each rust entry runs alone and fails when it selects nothing", () => {
  assert.deepEqual(nextestArgs({ package: "tisty-cli", filter: "binary(hook)" }), [
    "nextest",
    "run",
    "-p",
    "tisty-cli",
    "-E",
    "binary(hook)",
    "--no-tests=fail",
  ]);
});

test("an entry bound to a system runs only there", () => {
  assert.equal(runsHere({}, "linux"), true);
  assert.equal(runsHere({ only: "windows" }, "win32"), true);
  assert.equal(runsHere({ only: "windows" }, "darwin"), false);
});

test("a new file named like an agents suite must be listed; others pass", () => {
  const list = { ...good(), named: "^(agent|hook)" };
  assert.deepEqual(unlisted(["agentCard.test.tsx", "hookNew.test.ts", "hookish.ts", "tasks.test.ts"], list), [
    "hookNew.test.ts",
  ]);
  assert.deepEqual(missing(["tasks.test.ts"], list), ["agentCard.test.tsx"]);
});

const report = {
  testResults: [
    {
      name: "C:\\repo\\app\\src\\tests\\agentCard.test.tsx",
      status: "passed",
      assertionResults: [{ status: "passed" }, { status: "skipped" }],
    },
    { name: "/repo/app/src/tests/docmenus.test.ts", status: "failed", assertionResults: [{ status: "failed" }] },
    { name: "/repo/app/src/tests/broken.test.ts", status: "failed", assertionResults: [] },
  ],
};

test("vitest's report is counted per file, a file that did not load counting as failed", () => {
  const counted = tally(report, ["agentCard.test.tsx", "docmenus.test.ts", "broken.test.ts", "gone.test.ts"]);
  assert.equal(counted.passed, 1);
  assert.equal(counted.failed, 2);
  assert.equal(counted.skipped, 1);
  assert.deepEqual(counted.unrun, ["gone.test.ts"]);
});

test("with the flag on nothing may skip; off, only a file whose skipIf names the flag", () => {
  const counted = tally(report, []);
  assert.deepEqual(skippedAmiss(counted, "on", ["agentCard.test.tsx"]), ["agentCard.test.tsx"]);
  assert.deepEqual(skippedAmiss(counted, "off", ["agentCard.test.tsx"]), []);
  assert.deepEqual(skippedAmiss(counted, "off", []), ["agentCard.test.tsx"]);
});

test("a frozen glob holds its files and nothing beside them", () => {
  const globs = ["crates/tisty-core/src/agents/**/*_test.rs", "crates/tisty-cli/tests/**", "app/src/tests/a.test.ts"];
  assert.deepEqual(
    frozenIn(
      [
        "crates/tisty-core/src/agents/card_test.rs",
        "crates/tisty-core/src/agents/deep/x_test.rs",
        "crates/tisty-core/src/agents/card.rs",
        "crates/tisty-cli/tests/snapshots/a.snap",
        "app/src/tests/a.test.ts",
        "app/src/tests/aXtest.ts",
      ],
      globs,
    ),
    [
      "app/src/tests/a.test.ts",
      "crates/tisty-cli/tests/snapshots/a.snap",
      "crates/tisty-core/src/agents/card_test.rs",
      "crates/tisty-core/src/agents/deep/x_test.rs",
    ],
  );
});

test("the arguments say the modes, the part and the packages, and refuse the unknown", () => {
  assert.deepEqual(parsed([]).modes, ["on", "off"]);
  const asked = parsed(["--mode", "off", "--only", "rust", "--package", "tisty-cli", "--frozen-since", "main"]);
  assert.deepEqual(asked.modes, ["off"]);
  assert.deepEqual(asked.parts, ["rust"]);
  assert.deepEqual(asked.packages, ["tisty-cli"]);
  assert.equal(asked.since, "main");
  assert.throws(() => parsed(["--mode", "maybe"]), /on or off/);
  assert.throws(() => parsed(["--only", "e2e"]), /rust or vitest/);
  assert.throws(() => parsed(["--package"]), /needs a value/);
  assert.throws(() => parsed(["--loud"]), /unknown/);
});

test("the command passes its own check", () => {
  const script = fileURLToPath(new URL("./agents-parity.mjs", import.meta.url));
  const ran = spawnSync(process.execPath, [script, "--check"], { encoding: "utf8" });
  assert.equal(ran.status, 0, ran.stderr);
  assert.match(ran.stdout, /holds/);
});

test("pending and todo tests count as skipped, not passed", () => {
  const counted = tally(
    { testResults: [{ name: "/r/a.test.ts", status: "passed", assertionResults: [{ status: "pending" }, { status: "todo" }, { status: "passed" }] }] },
    [],
  );
  assert.equal(counted.passed, 1);
  assert.equal(counted.skipped, 2);
});

test("a rust value that is no array is refused as no suite", () => {
  assert.match(faultsOf({ ...good(), rust: "tisty-core" }).join(), /lists no suite/);
  assert.match(faultsOf({ ...good(), rust: { package: "tisty-core", filter: "all()" } }).join(), /lists no suite/);
});

test("a dry run prints the rust commands of one mode and exits clean", () => {
  const script = fileURLToPath(new URL("./agents-parity.mjs", import.meta.url));
  const ran = spawnSync(process.execPath, [script, "--dry-run", "--mode", "off", "--only", "rust", "--package", "tisty-plugin"], {
    encoding: "utf8",
  });
  assert.equal(ran.status, 0, ran.stderr);
  assert.match(ran.stdout, /off: cargo nextest run -p tisty-plugin /);
  assert.doesNotMatch(ran.stdout, /tisty-core|vitest|on: cargo/);
  assert.match(ran.stdout, /Agents parity holds with agents_plugin off\./);
});

test("a package with no suite in the list fails instead of passing on nothing", () => {
  const script = fileURLToPath(new URL("./agents-parity.mjs", import.meta.url));
  const ran = spawnSync(process.execPath, [script, "--dry-run", "--mode", "off", "--only", "rust", "--package", "tisty"], {
    encoding: "utf8",
  });
  assert.equal(ran.status, 1);
  assert.match(ran.stderr, /tisty has no suite in agents-parity\.json/);
  assert.doesNotMatch(ran.stdout, /holds/);
});
