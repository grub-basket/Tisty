import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "js-yaml";
import { shardAsked } from "../scripts/engines/shard.mjs";
import { casesOf, filesFor } from "./files.mjs";

test("every case file is found, in order", () => {
  const list = casesOf();
  assert.ok(list.length > 30, `only ${list.length} case files`);
  assert.ok(list.every((file) => /^e2e\/.+\.e2e\.mjs$/.test(file)));
  assert.deepEqual(list, [...list].sort());
});

test("the slices together are the cases, each file once", () => {
  const list = casesOf();
  for (const total of [1, 2, 3, 4, 5]) {
    const slices = Array.from({ length: total }, (_, at) => filesFor(["--shard", `${at + 1}/${total}`], list));
    assert.deepEqual(slices.flat(), list, `${total} slices`);
    assert.ok(slices.every((slice) => slice.length > 0), `${total} slices each hold a file`);
  }
});

test("no --shard takes them all", () => {
  assert.deepEqual(filesFor(["node", "run.mjs"]), casesOf());
});

test("the desktop job in CI runs each slice of its count once", () => {
  const workflow = load(readFileSync(new URL("../../.github/workflows/ci.yml", import.meta.url), "utf8"));
  const legs = workflow.jobs["desktop-shards"].strategy.matrix.include;
  const shards = legs.map((leg) => shardAsked(["--shard", String(leg.shard)]));
  const total = shards[0].total;
  assert.ok(shards.every((one) => one.total === total));
  assert.deepEqual(
    shards.map(({ index }) => index).sort((a, b) => a - b),
    Array.from({ length: total }, (_, at) => at + 1),
  );
  assert.ok(workflow.jobs["desktop-shards"].steps.some((step) => /npm run e2e -- --shard \$\{\{ matrix\.shard \}\}/.test(step.run ?? "")));
});
