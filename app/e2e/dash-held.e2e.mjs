// T19-37: a dash after a space could start a line; it is drawn held to the word before it, and the file keeps its space.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { fileWith, inMarkdownView, newDocument } from "./battery/kit.mjs";
import { driving, inSheet, welcomed, written } from "./session.mjs";

const run = driving("dash-held");
const WORDS = "Era la primera vez — si todavía se podía — que volvía.";

describe("T19-37 a closing dash", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("never starts a line, and the file keeps a plain space", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await inMarkdownView(run, `# Raya\n\n${WORDS}`);
    await written(run.browser, "que volvía");
    const drawn = await inSheet(run.browser, () =>
      run.browser.execute(() => [...document.querySelectorAll(".page p")].map((one) => one.textContent).join("\n")),
    );
    assert.ok(drawn.includes("vez\u00a0— si"), `the dash is not held to its word:\n${JSON.stringify(drawn)}`);
    assert.ok(drawn.includes("podía\u00a0— que"), `the dash is not held to its word:\n${JSON.stringify(drawn)}`);
    const file = await fileWith(run, "que volvía");
    assert.ok(file.includes(WORDS), `the file is not the words as written:\n${file}`);
    assert.ok(!file.includes("\u00a0"), "the file holds an unbreakable space");
  });
});
