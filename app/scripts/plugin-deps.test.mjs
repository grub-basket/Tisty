import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { amiss, amissIn, importsIn } from "./plugin-deps.mjs";

const manifest = (extra = {}) => ({
  name: "tisty-plugin-demo",
  dependencies: { sigma: "4.0.6" },
  devDependencies: { "tisty-api": "file:../../packages/tisty-api", vite: "8.4.1" },
  ...extra,
});

const lock = (packages = {}) => ({
  packages: {
    "": {},
    "node_modules/sigma": { version: "4.0.6", license: "MIT" },
    "node_modules/vite": { version: "8.4.1", license: "MIT", dev: true, hasInstallScript: true },
    "node_modules/tisty-api": { link: true },
    ...packages,
  },
});

const fine = [["demo/src/main.ts", `import Sigma from "sigma";\nimport type { Network } from "tisty-api";\nimport { call } from "./bridge";`]];

test("imports are read from static, re-exported, dynamic and bare forms", () => {
  assert.deepEqual(
    importsIn(`import a from "x";\nexport * from "./y";\nconst z = await import("z");\nimport "w/style.css";`),
    ["x", "./y", "z", "w/style.css"],
  );
});

test("a plugin that names everything it takes passes", () => {
  assert.deepEqual(amissIn("demo", manifest(), lock(), fine), []);
});

test("an install script in package.json is refused", () => {
  for (const step of ["preinstall", "install", "postinstall", "prepare"]) {
    const wrong = amissIn("demo", manifest({ scripts: { [step]: "node x.js" } }), lock(), fine);
    assert.equal(wrong.length, 1, step);
  }
});

test("a range instead of one exact version is refused", () => {
  for (const range of ["^4.0.6", "~4.0.6", "*", "latest", ">=4"]) {
    const wrong = amissIn("demo", manifest({ dependencies: { sigma: range } }), lock(), fine);
    assert.equal(wrong.length, 1, range);
  }
});

test("a plugin without a lockfile is refused", () => {
  assert.equal(amissIn("demo", manifest(), null, fine).length, 1);
});

test("a bundled package with an install script or a licence that does not fit the AGPL is refused", () => {
  assert.equal(amissIn("demo", manifest(), lock({ "node_modules/bad": { license: "MIT", hasInstallScript: true } }), fine).length, 1);
  for (const licence of ["GPL-2.0-only", "SSPL-1.0", "UNLICENSED", undefined]) {
    const wrong = amissIn("demo", manifest(), lock({ "node_modules/bad": { license: licence } }), fine);
    assert.equal(wrong.length, 1, String(licence));
  }
});

test("a build tool is not bundled, so its install script and licence are not asked about", () => {
  const tools = lock({ "node_modules/fsevents": { license: "Proprietary", dev: true, hasInstallScript: true } });
  assert.deepEqual(amissIn("demo", manifest(), tools, fine), []);
});

test("an import its package.json does not name is refused, scoped or not", () => {
  for (const from of ["graphology", "@scope/thing", "@scope/thing/deep", "sigmas"]) {
    const wrong = amissIn("demo", manifest(), lock(), [["demo/src/main.ts", `import x from "${from}";`]]);
    assert.equal(wrong.length, 1, from);
  }
  assert.deepEqual(amissIn("demo", manifest(), lock(), [["demo/src/main.ts", `import x from "sigma/rendering";`]]), []);
});

test("a relative import that climbs out of the plugin's own folder is refused", () => {
  for (const from of ["../../app/src/core", "../../../packages/tisty-api/src/x", "../../other/src/a"]) {
    const wrong = amissIn("demo", manifest(), lock(), [["demo/src/main.ts", `import x from "${from}";`]]);
    assert.equal(wrong.length, 1, from);
  }
  assert.deepEqual(amissIn("demo", manifest(), lock(), [["demo/src/deep/a.ts", `import x from "../b";`]]), []);
});

test("only folders with a package.json are checked", () => {
  const root = mkdtempSync(join(tmpdir(), "plugin-deps-"));
  try {
    mkdirSync(join(root, "plain"));
    writeFileSync(join(root, "plain", "manifest.json"), "{}");
    mkdirSync(join(root, "coded", "src"), { recursive: true });
    writeFileSync(join(root, "coded", "package.json"), JSON.stringify(manifest()));
    writeFileSync(join(root, "coded", "src", "main.ts"), `import x from "left-pad";`);
    assert.deepEqual(amiss(root), [
      "coded: has no package-lock.json",
      "coded: coded/src/main.ts imports left-pad, which package.json does not name",
    ]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a build tool named only in devDependencies cannot be imported by the bundled source", () => {
  const wrong = amissIn("demo", manifest(), lock(), [["demo/src/main.ts", `import { defineConfig } from "vite";`]]);
  assert.equal(wrong.length, 1);
});

test("a multi-line import is read through to its source", () => {
  assert.deepEqual(importsIn(`import {\n  a,\n  b,\n} from "multi";`), ["multi"]);
});

test("a root with no folder yet checks nothing", () => {
  assert.deepEqual(amiss(join(tmpdir(), "plugin-deps-not-there")), []);
});
