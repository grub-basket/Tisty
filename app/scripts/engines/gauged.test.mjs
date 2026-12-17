import assert from "node:assert/strict";
import { test } from "node:test";
import { baseOf, budgets, failed, measure, median, p95, summary, weigh } from "./gauged.mjs";

const held = {
  margin: 1.5,
  floors: { ms: 3, count: 0 },
  held: { tick: { base: 10, margin: 1.5 }, commits: { base: 6, margin: 1 } },
  runners: { ci: { Chromium: { page: 20 }, WebKit: { page: 20 } } },
};
const ms = (name, value) => ({ name, unit: "ms", value, p95: null, rounds: 5 });
const verdictOf = (lines, name) => lines.find((one) => one.name === name).verdict;

test("median takes the middle of the sorted values, the mean of two, NaN of none", () => {
  assert.equal(median([5, 1, 3]), 3);
  assert.equal(median([4, 1, 3, 2]), 2.5);
  assert.equal(median([7]), 7);
  assert.ok(Number.isNaN(median([])));
});

test("p95 takes the value at the 95th rank, NaN of none", () => {
  assert.equal(p95(Array.from({ length: 100 }, (_, i) => i + 1)), 95);
  assert.equal(p95(Array.from({ length: 21 }, (_, i) => i + 1)), 20);
  assert.equal(p95([9, 1, 5]), 9);
  assert.equal(p95([4]), 4);
  assert.ok(Number.isNaN(p95([])));
});

test("measure names the median, the p95 and the rounds", () => {
  assert.deepEqual(measure("a", "ms", [30, 10, 20]), { name: "a", unit: "ms", value: 20, p95: 30, rounds: 3 });
});

test("a single round has no p95", () => {
  assert.equal(measure("a", "ms", [8]).p95, null);
});

test("the shipped budgets file reads as an object with a margin", () => {
  assert.equal(typeof budgets().margin, "number");
});

test("a held line inside its limit is within", () => {
  const lines = weigh("Chromium", [ms("tick", 12), ms("commits", 6)], held, "none");
  assert.equal(verdictOf(lines, "tick"), "within");
  assert.equal(verdictOf(lines, "commits"), "within");
  assert.equal(lines[0].limit, 15);
});

test("a held line past its margin and its floor is over", () => {
  const lines = weigh("Chromium", [ms("tick", 16), ms("commits", 6)], held, "none");
  assert.equal(verdictOf(lines, "tick"), "over");
});

test("a held line past the margin but inside the floor is within", () => {
  const small = { ...held, held: { tick: { base: 1, margin: 1.5 } } };
  assert.equal(verdictOf(weigh("Chromium", [ms("tick", 3.5)], small, "none"), "tick"), "within");
});

test("a held line well under its base is lower", () => {
  const lines = weigh("Chromium", [ms("tick", 2), ms("commits", 6)], held, "none");
  assert.equal(verdictOf(lines, "tick"), "lower");
});

test("a runner base holds for that runner and not for another", () => {
  const measured = [ms("tick", 10), ms("commits", 6), ms("page", 45)];
  assert.equal(verdictOf(weigh("Chromium", measured, held, "ci"), "page"), "over");
  assert.equal(verdictOf(weigh("Chromium", [...measured.slice(0, 2), ms("page", 21)], held, "ci"), "page"), "within");
  assert.equal(verdictOf(weigh("Chromium", measured, held, "laptop"), "page"), "told");
});

test("a measure with no base is told, with no limit", () => {
  const [line] = weigh("Chromium", [ms("other", 1)], held, "none");
  assert.equal(line.verdict, "told");
  assert.equal(line.base, null);
  assert.equal(line.limit, null);
});

test("a held name not measured is unmeasured for Chromium", () => {
  const lines = weigh("Chromium", [ms("tick", 10)], held, "none");
  assert.equal(verdictOf(lines, "commits"), "unmeasured");
  assert.equal(lines.find((one) => one.name === "commits").value, null);
});

test("a runner name not measured is unmeasured for both engines on that runner", () => {
  assert.equal(verdictOf(weigh("Chromium", [], held, "ci"), "page"), "unmeasured");
  assert.equal(verdictOf(weigh("WebKit", [], held, "ci"), "page"), "unmeasured");
});

test("WebKit is judged but never misses a held name nor blocks", () => {
  const lines = weigh("WebKit", [ms("tick", 99)], held, "none");
  assert.equal(lines.length, 1);
  assert.equal(lines[0].verdict, "over");
  assert.equal(lines[0].blocking, false);
  assert.deepEqual(failed(lines), []);
});

test("weighing without a budgets file tells everything", () => {
  const lines = weigh("Chromium", [ms("tick", 5)], null, "none");
  assert.equal(lines.length, 1);
  assert.equal(lines[0].verdict, "told");
});

test("failed keeps only over and unmeasured lines of the blocking engine", () => {
  const lines = weigh("Chromium", [ms("tick", 99), ms("other", 1)], held, "ci");
  assert.deepEqual(
    failed(lines).map((one) => one.name),
    ["tick", "commits", "page"],
  );
  assert.deepEqual(failed(weigh("Chromium", [ms("tick", 10), ms("commits", 6)], held, "none")), []);
});

test("a blocking over line does not fail on WebKit", () => {
  const lines = weigh("WebKit", [ms("page", 99)], held, "ci");
  assert.equal(verdictOf(lines, "page"), "over");
  assert.deepEqual(failed(lines), []);
});

test("summary names each measure, marks the over ones and says WebKit is only told", () => {
  const lines = weigh("Chromium", [ms("tick", 99), ms("other", 1)], held, "none");
  const text = summary("Chromium", lines, "none");
  assert.match(text, /A tick in the window, Chromium\n/);
  assert.match(text, /Runner `none`/);
  assert.match(text, /\| tick \| 99\.0 ms \|/);
  assert.match(text, /\| other \|/);
  assert.match(text, /\*\*over\*\*/);
  assert.match(text, /told/);
  assert.match(text, /\*\*not measured\*\*/);
  assert.match(summary("WebKit", [], "none"), /WebKit \(told, not held to\)/);
});

test("summary shows a dash for what has no value", () => {
  const text = summary("Chromium", weigh("Chromium", [], held, "none"), "none");
  assert.match(text, /\| commits \| — \| — \| — \| — \|/);
});

test("baseOf keeps only millisecond measures with several rounds, to a tenth", () => {
  const base = baseOf([
    { name: "many", unit: "ms", value: 12.34, rounds: 3 },
    { name: "once", unit: "ms", value: 5, rounds: 1 },
    { name: "count", unit: "count", value: 5, rounds: 4 },
  ]);
  assert.deepEqual(base, { many: 12.3 });
});
