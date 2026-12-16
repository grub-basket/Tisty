import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "js-yaml";
import { shardAsked, shardOf } from "./shard.mjs";

const listOf = (length) => Array.from({ length }, (_, at) => `case ${at}`);
const allShards = (list, total) => Array.from({ length: total }, (_, at) => shardOf(list, { index: at + 1, total }));

test("no --shard runs the whole bank", () => {
  assert.equal(shardAsked(["node", "engines.mjs", "--native"]), null);
});

test("--shard reads the slice and the count", () => {
  assert.deepEqual(shardAsked(["node", "engines.mjs", "--native", "--shard", "2/4"]), { index: 2, total: 4 });
  assert.deepEqual(shardAsked(["node", "engines.mjs", "--shard", "1/1"]), { index: 1, total: 1 });
});

test("a shard said wrong is refused", () => {
  for (const said of ["0/4", "5/4", "2", "2/0", "a/b", "2/4/1", "-1/4", "1.5/4", "--native"])
    assert.throws(() => shardAsked(["node", "engines.mjs", "--shard", said]), /--shard/, said);
  assert.throws(() => shardAsked(["node", "engines.mjs", "--shard"]), /not nothing/);
});

test("the shards together are the bank, each case once and in its order", () => {
  for (const length of [0, 1, 3, 7, 125, 498, 499, 1000])
    for (const total of [1, 2, 3, 4, 5, 8]) {
      const list = listOf(length);
      const shards = allShards(list, total);
      assert.deepEqual(shards.flatMap(({ cases }) => cases), list, `${length} cases in ${total}`);
      shards.forEach(({ from, to }, at) => {
        assert.equal(from, at === 0 ? 0 : shards[at - 1].to);
        assert.equal(to - from, shards[at].cases.length);
      });
    }
});

test("the shards differ by one case at most", () => {
  for (const length of [7, 498, 499, 1000])
    for (const total of [2, 3, 4, 5, 8]) {
      const sizes = allShards(listOf(length), total).map(({ cases }) => cases.length);
      assert.ok(Math.max(...sizes) - Math.min(...sizes) <= 1, `${length} cases in ${total}: ${sizes}`);
    }
});

test("every job that shards engines.mjs in CI runs each of its shards", () => {
  const workflow = load(readFileSync(new URL("../../../.github/workflows/ci.yml", import.meta.url), "utf8"));
  let sharded = 0;
  for (const [id, job] of Object.entries(workflow.jobs)) {
    const steps = job.steps.filter((step) => /engines\.mjs\b.*--shard/.test(step.run ?? ""));
    if (steps.length === 0) continue;
    sharded++;
    for (const step of steps) {
      assert.match(step.run, /--shard \$\{\{ matrix\.shard \}\}/, `${id} runs its shard from the matrix`);
      assert.equal(step.if, "matrix.shard", `${id} runs engines.mjs on each leg that has a shard, and only there`);
    }
    const parts = Map.groupBy(
      (job.strategy?.matrix?.include ?? []).filter((leg) => leg.shard !== undefined),
      (leg) => leg.part ?? "",
    );
    assert.ok(parts.size > 0, `${id} has no leg with a shard`);
    for (const [part, legs] of parts) {
      const shards = legs.map((leg) => shardAsked(["--shard", String(leg.shard)]));
      const total = shards[0].total;
      assert.ok(shards.every((one) => one.total === total), `${id} ${part} counts its shards one way`);
      assert.deepEqual(
        shards.map(({ index }) => index).sort((a, b) => a - b),
        Array.from({ length: total }, (_, at) => at + 1),
        `${id} ${part} runs each of its ${total} shards once`,
      );
    }
    assert.equal(job.strategy["fail-fast"], false, `${id} lets every shard finish`);
  }
  assert.ok(sharded > 0, "no job in CI shards engines.mjs: this test no longer knows what to look for");
});
