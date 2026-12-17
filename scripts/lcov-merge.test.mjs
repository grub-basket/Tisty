import assert from "node:assert/strict";
import { test } from "node:test";
import { merge, parse } from "./lcov-merge.mjs";

const ONE = ["SF:src/a.rs", "FN:3,start", "FNDA:2,start", "FNF:1", "FNH:1", "DA:3,2", "DA:4,0", "LF:2", "LH:1", "end_of_record", ""].join("\n");
const TWO = [
  "SF:src/a.rs",
  "FN:3,start",
  "FNDA:0,start",
  "FN:9,later",
  "FNDA:1,later",
  "DA:3,1",
  "DA:4,5",
  "DA:9,1",
  "end_of_record",
  "SF:src/b.rs",
  "BRDA:2,0,0,-",
  "BRDA:2,0,1,3",
  "DA:2,3",
  "end_of_record",
  "",
].join("\n");

test("hits add up where two shards touched the same line, function or file", () => {
  const files = parse(merge([ONE, TWO]));
  const a = files.get("src/a.rs");
  assert.deepEqual([...a.lines], [[3, 3], [4, 5], [9, 1]]);
  assert.deepEqual([...a.hits], [["later", 1], ["start", 2]]);
  assert.deepEqual([...files.get("src/b.rs").lines], [[2, 3]]);
});

test("the totals are those of the joined lines, functions and branches", () => {
  const text = merge([ONE, TWO]);
  assert.match(text, /SF:src\/a\.rs[\s\S]*FNF:2\nFNH:2\nDA:3,3\nDA:4,5\nDA:9,1\nLF:3\nLH:3\nend_of_record/);
  assert.match(text, /BRDA:2,0,0,-\nBRDA:2,0,1,3\nBRF:2\nBRH:1/);
});

test("a line one shard never reached stays unhit, not missing", () => {
  const text = merge([ONE, "SF:src/a.rs\nDA:3,0\nend_of_record\n"]);
  assert.match(text, /DA:4,0/);
  assert.match(text, /LF:2\nLH:1/);
});

test("the order of the reports does not matter", () => {
  assert.equal(merge([ONE, TWO]), merge([TWO, ONE]));
});

test("one report alone keeps what it says", () => {
  const files = parse(merge([ONE]));
  assert.deepEqual([...files.get("src/a.rs").lines], [[3, 2], [4, 0]]);
});

test("a function that says where it ends is still matched with its hits", () => {
  const text = merge(["SF:a.rs\nFN:3,5,run\nFNDA:2,run\nDA:3,2\nend_of_record\n", "SF:a.rs\nFN:3,5,run\nFNDA:1,run\nend_of_record\n"]);
  assert.match(text, /FN:3,5,run\nFNDA:3,run\nFNF:1\nFNH:1/);
});
