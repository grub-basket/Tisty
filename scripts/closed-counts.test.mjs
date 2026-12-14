import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { existsSync } from "node:fs";
import { FILES, check, closedIn } from "./closed-counts.mjs";

const said = (text) => closedIn(text).map((hit) => hit.said);

test("the counts the texts once made are found", () => {
  assert.deepEqual(said("The only request Tisty makes unasked is a version check"), ["The only request"]);
  assert.deepEqual(said("It makes **one** check on its own"), ["makes **one**"]);
  assert.deepEqual(said("and two more requests only if you press"), ["two more requests"]);
  assert.ok(said("the same two requests go out on their own").includes("the same two requests"));
  assert.ok(said("one look makes at most four GETs").includes("at most four GETs"));
  assert.deepEqual(said("| **On its own** | One thing. When you open"), ["| One thing."]);
});

test("Spanish counts are found too", () => {
  assert.deepEqual(said("La única petición que hace sola"), ["La única petición"]);
  assert.deepEqual(said("hace dos peticiones más si lo pides"), ["dos peticiones más"]);
  assert.deepEqual(said("una sola revisión al día"), ["una sola revisión"]);
});

test("a rate or a limit is not a count", () => {
  assert.deepEqual(said("one request per picture to the address the file names"), []);
  assert.deepEqual(said("at most once an hour, the signed `cloud.json`"), []);
  assert.deepEqual(said("Prevention is the only real defence"), []);
  assert.deepEqual(said("the only field here that says anything about you"), []);
});

test("a hit names its line", () => {
  assert.deepEqual(closedIn("fine\nand two more requests\n"), [{ line: 2, said: "two more requests" }]);
});

test("the privacy texts hold no closed count", () => {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  assert.deepEqual(check(root), []);
});

test("every guarded file exists", () => {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  for (const file of FILES) assert.ok(existsSync(join(root, file)), file);
});
