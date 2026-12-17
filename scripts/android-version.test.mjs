import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { PLAY_CEILING, forPlay, versionCode } from "./android-version.mjs";

test("a stable release takes the last slot of its patch", () => assert.equal(versionCode("1.59.0"), 10_590_099));
test("a release candidate takes the slot of its number", () => assert.equal(versionCode("1.59.0-rc.1"), 10_590_001));
test("versions in a realistic sequence strictly increase", () => {
  const sequence = [
    "1.58.0",
    "1.59.0-rc.1",
    "1.59.0-rc.2",
    "1.59.0",
    "1.59.1-rc.1",
    "1.59.1",
    "1.60.0-rc.1",
    "2.0.0-rc.1",
    "2.0.0",
  ];
  const codes = sequence.map(versionCode);
  for (let i = 1; i < codes.length; i++) assert.ok(codes[i] > codes[i - 1], `${sequence[i]} must exceed ${sequence[i - 1]}`);
});
test("build metadata is ignored", () => {
  assert.equal(versionCode("1.59.0+abc"), versionCode("1.59.0"));
  assert.equal(versionCode("1.59.0-rc.2+abc.1"), versionCode("1.59.0-rc.2"));
});
test("a dispatch build with version zero gets the minimum code of 1", () => assert.equal(versionCode("0.0.0-dispatch"), 1));
test("a beta takes slot zero and is not for Play", () => {
  assert.equal(versionCode("1.59.0-beta.1"), 10_590_000);
  assert.equal(forPlay("1.59.0-beta.1"), false);
});
test("only stable releases and release candidates are for Play", () => {
  assert.equal(forPlay("1.59.0"), true);
  assert.equal(forPlay("1.59.0-rc.1"), true);
  assert.equal(forPlay("0.0.0-dispatch"), false);
});
test("a minor over 999 throws", () => {
  assert.equal(versionCode("1.999.0"), 19_990_099);
  assert.throws(() => versionCode("1.1000.0"), /minor 1000/);
});
test("a patch over 99 throws", () => {
  assert.equal(versionCode("1.0.99"), 10_009_999);
  assert.throws(() => versionCode("1.0.100"), /patch 100/);
});
test("rc.0 throws", () => assert.throws(() => versionCode("1.59.0-rc.0"), /rc\.0/));
test("rc.99 and above throw", () => {
  assert.equal(versionCode("1.59.0-rc.98"), 10_590_098);
  assert.throws(() => versionCode("1.59.0-rc.99"), /rc\.99/);
  assert.throws(() => versionCode("1.59.0-rc.100"), /rc\.100/);
});
test("the largest version that fits stays under the ceiling", () => {
  const code = versionCode("209.999.99");
  assert.equal(code, 2_099_999_999);
  assert.ok(code <= PLAY_CEILING);
});
test("a version over the ceiling throws", () => assert.throws(() => versionCode("210.0.0"), /ceiling/));
test("input that is not strict semver throws", () => {
  for (const bad of ["v1.2.3", "1.2", "01.2.3", "1.02.3", "1.2.03", "1.2.3.4", "", "abc", "1.2.3-", "1.2.3-01"]) {
    assert.throws(() => versionCode(bad), /not a version/, bad);
    assert.throws(() => forPlay(bad), /not a version/, bad);
  }
});

const script = fileURLToPath(new URL("./android-version.mjs", import.meta.url));
const cli = (args, env = {}) =>
  spawnSync(process.execPath, [script, ...args], {
    encoding: "utf8",
    env: { ...process.env, GITHUB_OUTPUT: "", ...env },
  });

test("the CLI prints the code and writes the outputs file", () => {
  const dir = mkdtempSync(join(tmpdir(), "android-version-"));
  try {
    const output = join(dir, "output");
    const run = cli(["1.59.0-rc.2"], { GITHUB_OUTPUT: output });
    assert.equal(run.status, 0);
    assert.equal(run.stdout.trim(), "10590002");
    assert.equal(readFileSync(output, "utf8"), "code=10590002\nfor_play=true\n");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
test("the CLI reports for_play false for a beta", () => {
  const dir = mkdtempSync(join(tmpdir(), "android-version-"));
  try {
    const output = join(dir, "output");
    const run = cli(["1.59.0-beta.1"], { GITHUB_OUTPUT: output });
    assert.equal(run.status, 0);
    assert.equal(readFileSync(output, "utf8"), "code=10590000\nfor_play=false\n");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
test("the CLI prints only the code when no outputs file is set", () => {
  const run = cli(["1.59.0"]);
  assert.equal(run.status, 0);
  assert.equal(run.stdout.trim(), "10590099");
});
test("the CLI exits 1 with an error annotation on a bad version", () => {
  const run = cli(["v1.2.3"]);
  assert.equal(run.status, 1);
  assert.match(run.stderr, /^::error::/);
  assert.equal(run.stdout, "");
});
test("the CLI exits 2 when no version is given", () => {
  const run = cli([]);
  assert.equal(run.status, 2);
  assert.match(run.stderr, /usage/);
});
