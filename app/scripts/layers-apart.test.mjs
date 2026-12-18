import assert from "node:assert/strict";
import { test } from "node:test";
import { amiss, callsIn, hearsIn } from "./layers-apart.mjs";

const CORE = "@tauri-apps/api/core";

test("a plain call counts one", () => {
  assert.equal(callsIn(`import { invoke } from "${CORE}";\nawait invoke("ping");`), 1);
});

test("a generic call counts one", () => {
  assert.equal(callsIn(`const rows = await invoke<Foo[]>("list");`), 1);
});

test("several calls count each", () => {
  assert.equal(callsIn(`invoke("a"); invoke<B>("b"); invoke ("c");`), 3);
});

test("a dynamic import of the core counts one", () => {
  assert.equal(callsIn(`const core = await import("${CORE}");`), 1);
  assert.equal(callsIn(`const core = await import('${CORE}');`), 1);
});

test("a call and a dynamic import add up", () => {
  assert.equal(callsIn(`const { invoke: run } = await import("${CORE}"); invoke("x");`), 2);
});

test("an imported invoke with no call counts one", () => {
  assert.equal(callsIn(`import { invoke } from "${CORE}";`), 1);
  assert.equal(callsIn(`import { type invoke } from "${CORE}";`), 1);
  assert.equal(callsIn(`import type { invoke } from "${CORE}";`), 1);
  assert.equal(callsIn(`import { invoke as call } from "${CORE}";`), 1);
  assert.equal(callsIn(`import { convertFileSrc, invoke } from "${CORE}";`), 1);
});

test("a whole-module import counts one", () => {
  assert.equal(callsIn(`import * as core from "${CORE}";`), 1);
});

test("importing only convertFileSrc counts zero", () => {
  assert.equal(callsIn(`import { convertFileSrc } from "${CORE}";`), 0);
});

test("a file with no core use counts zero", () => {
  assert.equal(callsIn(`export const x = 1;`), 0);
});

test("names that only contain the word count zero", () => {
  assert.equal(callsIn(`invokedText(1); reinvoke(2); invokeAll(3);`), 0);
});

test("invoke on another object still counts one, the regex only sees a word boundary", () => {
  assert.equal(callsIn(`wire.invoke("x");`), 1);
});

test("equal counts are fine", () => {
  assert.deepEqual(amiss({ "a.ts": 2 }, { "a.ts": 2 }), []);
  assert.deepEqual(amiss({}, {}), []);
});

test("a new file with calls is reported", () => {
  const wrong = amiss({ "new.ts": 1 }, {});
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /^new\.ts calls the core 1 times .*\(allowed 0\)$/);
});

test("a count above its allowance is reported", () => {
  const wrong = amiss({ "a.ts": 3 }, { "a.ts": 2 });
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /^a\.ts calls the core 3 times .*\(allowed 2\)$/);
});

test("a count below its allowance asks to lower it", () => {
  const wrong = amiss({ "a.ts": 1 }, { "a.ts": 2 });
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /^a\.ts now calls the core 1 times: lower its count from 2$/);
});

test("a file gone while still allowed asks to lower it to zero", () => {
  const wrong = amiss({}, { "gone.ts": 2 });
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /^gone\.ts now calls the core 0 times: lower its count from 2$/);
});

test("a call with a nested generic counts one", () => {
  assert.equal(callsIn(`const rows = await invoke<Array<Row>>("list");`), 1);
});

test("passing invoke on to other modules counts one", () => {
  assert.equal(callsIn(`export { invoke } from "${CORE}";`), 1);
});

const EVENT = "@tauri-apps/api/event";

test("a plain listen counts the call and the import", () => {
  assert.equal(hearsIn(`import { listen } from "${EVENT}";\nawait listen("x", f);`), 2);
});

test("a generic listen counts one", () => {
  assert.equal(hearsIn(`await listen<Foo>("x", f);`), 1);
});

test("a listen on a window counts one", () => {
  assert.equal(hearsIn(`await getCurrentWindow().listen("x", f);`), 1);
});

test("importing emit from the event module counts one", () => {
  assert.equal(hearsIn(`import { emit } from "${EVENT}";`), 1);
});

test("a dynamic import of the event module counts one", () => {
  assert.equal(hearsIn(`const events = await import("${EVENT}");`), 1);
});

test("onTold, addEventListener and listener count none", () => {
  assert.equal(hearsIn(`onTold("x", f);`), 0);
  assert.equal(hearsIn(`window.addEventListener("x", f);`), 0);
  assert.equal(hearsIn(`listener("x", f);`), 0);
});
