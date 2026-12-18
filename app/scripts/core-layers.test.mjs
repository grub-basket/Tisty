import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { amiss, behindIn, modulesOf, testFiles } from "./core-layers.mjs";

const BEHIND = new Set(["docs", "history"]);

test("an inline path to a module behind a layer counts one", () => {
  assert.equal(behindIn("let x = tisty_core::docs::x();", BEHIND), 1);
});

test("a path through api counts zero", () => {
  assert.equal(behindIn("let x = tisty_core::api::documents::docs::x();", BEHIND), 0);
});

test("a base module counts zero", () => {
  assert.equal(behindIn("use tisty_core::model::Task;", BEHIND), 0);
});

test("a call to a root function counts zero", () => {
  assert.equal(behindIn("let v = tisty_core::released();", BEHIND), 0);
  assert.equal(behindIn("let v = tisty_core::released ();", BEHIND), 0);
});

test("a group counts each entry behind a layer", () => {
  assert.equal(behindIn("use tisty_core::{docs, model::Task, history::{a, b}};", BEHIND), 2);
});

test("a multi-line group counts each entry", () => {
  assert.equal(behindIn("use tisty_core::{\n    docs,\n    model::Task,\n    history::x,\n};", BEHIND), 2);
});

test("entries nested deeper do not count", () => {
  assert.equal(behindIn("use tisty_core::{api::{documents::docs}};", BEHIND), 0);
  assert.equal(behindIn("use tisty_core::{model::{docs, history}};", BEHIND), 0);
});

test("self in a group does not count", () => {
  assert.equal(behindIn("use tisty_core::{self, model::Task};", BEHIND), 0);
});

test("a file with no core use counts zero", () => {
  assert.equal(behindIn("fn main() {}", BEHIND), 0);
});

test("inline paths and groups add up", () => {
  assert.equal(behindIn("use tisty_core::{docs};\nlet x = tisty_core::history::y();", BEHIND), 2);
});

test("equal counts are fine", () => {
  assert.deepEqual(amiss({ "a.rs": 2 }, { "a.rs": 2 }), []);
  assert.deepEqual(amiss({}, {}), []);
});

test("a count above the allowed one is reported", () => {
  const wrong = amiss({ "a.rs": 3 }, { "a.rs": 2 });
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /a\.rs names 3 .*allowed 2/);
});

test("a new file with names is reported against zero", () => {
  const wrong = amiss({ "b.rs": 1 }, {});
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /b\.rs names 1 .*allowed 0/);
});

test("a count that went down asks to lower it", () => {
  const wrong = amiss({ "a.rs": 1 }, { "a.rs": 2 });
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /a\.rs now names 1 .*from 2/);
});

test("a file that no longer names any asks to lower it to zero", () => {
  const wrong = amiss({}, { "a.rs": 2 });
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /a\.rs now names 0 .*from 2/);
});

test("testFiles marks _test.rs files, tests folders and cfg(test) path modules", () => {
  const dir = mkdtempSync(join(tmpdir(), "core-layers-"));
  try {
    mkdirSync(join(dir, "tests"));
    mkdirSync(join(dir, "sub"));
    const plain = join(dir, "plain.rs");
    const suffixed = join(dir, "thing_test.rs");
    const inFolder = join(dir, "tests", "case.rs");
    const brought = join(dir, "sub", "brought.rs");
    const host = join(dir, "host.rs");
    writeFileSync(plain, "fn a() {}\n");
    writeFileSync(suffixed, "");
    writeFileSync(inFolder, "");
    writeFileSync(brought, "");
    writeFileSync(host, '#[cfg(test)]\n#[path = "sub/brought.rs"]\nmod brought;\n');
    const named = testFiles([plain, suffixed, inFolder, brought, host]);
    assert.ok(named.has(suffixed));
    assert.ok(named.has(inFolder));
    assert.ok(named.has(resolve(brought)));
    assert.ok(!named.has(plain));
    assert.ok(!named.has(host));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a path module without cfg(test) is not a test file", () => {
  const dir = mkdtempSync(join(tmpdir(), "core-layers-"));
  try {
    const other = join(dir, "other.rs");
    const host = join(dir, "host.rs");
    writeFileSync(other, "");
    writeFileSync(host, '#[path = "other.rs"]\nmod other;\n');
    assert.ok(!testFiles([other, host]).has(resolve(other)));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("modulesOf reads only public module lines", () => {
  const lib = "pub mod docs;\nmod hidden;\npub(crate) mod inner;\npub mod history;\n    pub mod indented;\n";
  assert.deepEqual(modulesOf(lib), ["docs", "history"]);
});

test("a module named in a comment does not count", () => {
  assert.equal(behindIn("// reads tisty_core::docs::x\n/// and tisty_core::history", BEHIND), 0);
});

test("testFiles marks a cfg(test) module declared without a path", () => {
  const dir = mkdtempSync(join(tmpdir(), "core-layers-"));
  try {
    mkdirSync(join(dir, "host"));
    const lib = join(dir, "lib.rs");
    const host = join(dir, "host.rs");
    const flat = join(dir, "cloud.rs");
    const nested = join(dir, "host", "inner.rs");
    const plain = join(dir, "plain.rs");
    const ruledOut = join(dir, "off.rs");
    writeFileSync(lib, "#[cfg(test)]\nmod cloud;\nmod host;\nmod plain;\n#[cfg(not(test))]\nmod off;\n");
    writeFileSync(host, "#[cfg(all(test, not(windows)))]\n#[allow(dead_code)]\npub mod inner;\n");
    for (const at of [flat, nested, plain, ruledOut]) writeFileSync(at, "");
    const named = testFiles([lib, host, flat, nested, plain, ruledOut]);
    assert.ok(named.has(flat));
    assert.ok(named.has(nested));
    assert.ok(!named.has(plain));
    assert.ok(!named.has(ruledOut));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
