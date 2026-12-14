// E-09: moving a section, a list item and a table row by keyboard moves their words and nothing else.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, SLOW, welcomed } from "../session.mjs";
import { fileWith, inMarkdownView, newDocument } from "./kit.mjs";

const run = driving("e09-move");
const DOCUMENT = ["# Mover cosas", "", "## Uno", "", "texto de uno", "", "## Dos", "", "texto de dos", "", "- alfa", "- beta", "- gamma", "", "| K | V |", "| - | - |", "| primera | 1 |", "| segunda | 2 |"].join("\n");

const clicked = async (text, opens) => {
  await inSheet(run.browser, async () => {
    const one = await run.browser.$(`//*[contains(@class,"page")]//*[text()="${text}"]`);
    await one.waitForClickable({ timeout: SLOW });
    await one.click();
    if (opens) await (await run.browser.$(opens)).waitForExist({ timeout: SLOW });
  });
  await run.browser.pause(500);
};

const order = (text, ...words) => {
  const at = words.map((one) => text.indexOf(one));
  assert.ok(
    at.every((one, i) => one >= 0 && (i === 0 || one > at[i - 1])),
    `the file does not read ${words.join(" then ")}:\n${text}`,
  );
};

const pressedKeys = async (keys) => {
  await run.browser.keys(keys);
  await run.browser.pause(1000);
};

describe("E-09 moving and reorganizing", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("writes the document to reorganize", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await inMarkdownView(run, DOCUMENT);
    assert.ok((await fileWith(run, "Mover cosas")).includes(DOCUMENT));
  });

  it("moves a section up with Alt+Up, and undo and redo follow", async () => {
    const before = await fileWith(run, "Mover cosas");
    await clicked("Dos");
    await pressedKeys(["Alt", "ArrowUp"]);
    const moved = await fileWith(run, "Mover cosas");
    order(moved, "## Dos", "texto de dos", "## Uno", "texto de uno");
    await pressedKeys(["Control", "z"]);
    assert.equal(await fileWith(run, "Mover cosas"), before, "undo did not give the exact file back");
    await pressedKeys(["Control", "y"]);
    assert.equal(await fileWith(run, "Mover cosas"), moved, "redo did not repeat the move");
  });

  it("nests a list item with Tab, takes it back and moves it up", async () => {
    await clicked("beta");
    await pressedKeys(["Tab"]);
    order(await fileWith(run, "Mover cosas"), "- alfa", "  - beta", "- gamma");
    await pressedKeys(["Shift", "Tab"]);
    await pressedKeys(["Alt", "ArrowUp"]);
    order(await fileWith(run, "Mover cosas"), "- beta", "- alfa", "- gamma");
  });

  it("moves a table row down with Alt+Down", async () => {
    await clicked("primera", ".table-input");
    await pressedKeys(["Alt", "ArrowDown"]);
    order(await fileWith(run, "Mover cosas"), "segunda", "primera");
  });
});
