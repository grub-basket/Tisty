import assert from "node:assert/strict";
import { test } from "node:test";
import { BASELINE_BYTES, ceilingOf, judged } from "./installer-size.mjs";

test("the baseline itself passes", () => assert.equal(judged(BASELINE_BYTES).ok, true));
test("5 % over still passes, one byte more fails", () => {
  const ceiling = ceilingOf();
  assert.equal(judged(ceiling).ok, true);
  assert.equal(judged(ceiling + 1).ok, false);
});
test("a smaller installer passes and says so", () => {
  const { ok, said } = judged(BASELINE_BYTES - 1_000_000);
  assert.equal(ok, true);
  assert.match(said, /-3\.2 %/);
});
