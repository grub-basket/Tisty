import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { built } from "./plugins-rebuilt.mjs";

test("only plugins whose package.json has a build are rebuilt, in order", () => {
  const root = mkdtempSync(join(tmpdir(), "plugins-rebuilt-"));
  try {
    for (const [id, manifest] of [
      ["zeta", { scripts: { build: "node build.mjs" } }],
      ["alpha", { scripts: { build: "node build.mjs", check: "tsc -p ." } }],
      ["plain", { scripts: { test: "x" } }],
    ]) {
      mkdirSync(join(root, id));
      writeFileSync(join(root, id, "package.json"), JSON.stringify(manifest));
    }
    mkdirSync(join(root, "no-package"));
    assert.deepEqual(built(root), ["alpha", "zeta"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a missing plugins folder rebuilds nothing", () => {
  assert.deepEqual(built(join(tmpdir(), "no-such-plugins-folder")), []);
});
