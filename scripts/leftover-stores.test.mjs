import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { leftOver } from "./leftover-stores.mjs";

const made = [];
const root = () => {
  const dir = mkdtempSync(join(tmpdir(), "leftover-"));
  made.push(dir);
  return dir;
};
const put = (dir, ...path) => {
  const at = join(dir, ...path);
  mkdirSync(join(at, ".."), { recursive: true });
  writeFileSync(at, "");
};
after(() => made.forEach((dir) => rmSync(dir, { recursive: true, force: true })));

test("a folder with a store id, or a device lock, is left over; one with neither is not", () => {
  const dir = root();
  put(dir, ".tmpA", "data", "store", ".store-id");
  put(dir, ".tmpB", "dev_a", ".lock");
  put(dir, ".tmpC", "notes", "a.txt");
  put(dir, ".tmpD", "other", ".lock");
  assert.deepEqual(leftOver(dir), [".tmpA", ".tmpB"]);
});

test("an empty or missing temp folder leaves nothing", () => {
  assert.deepEqual(leftOver(root()), []);
  assert.deepEqual(leftOver(join(root(), "none")), []);
});

test("the command fails on a leftover store and passes on a clean folder", () => {
  const script = fileURLToPath(new URL("./leftover-stores.mjs", import.meta.url));
  const dir = root();
  assert.equal(spawnSync("node", [script, dir]).status, 0);
  put(dir, ".tmpA", ".store-id");
  const run = spawnSync("node", [script, dir], { encoding: "utf8" });
  assert.equal(run.status, 1);
  assert.match(run.stderr, /\.tmpA/);
});
