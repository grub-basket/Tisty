// T19-10: at the end of a document no key left a code block, a quote or a callout; only a click did.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, savedMarkdown, welcomed, written } from "./session.mjs";

const run = driving("leave-block");
const TITLE = "Salida de bloques";
const CODE = "codigo al final";
const BELOW_CODE = "Bajo el codigo";
const QUOTE = "Cita al final";
const BELOW_QUOTE = "Bajo la cita";
const CALLOUT = "Aviso al final";
const BELOW_CALLOUT = "Bajo el aviso";

const lines = (text) => text.split(/\r?\n/);

const filledLinesAfter = (text, line, many = 1) => {
  const all = lines(text);
  const at = all.indexOf(line);
  return at < 0 ? [] : all.slice(at + 1).filter((one) => one.trim() !== "").slice(0, many);
};

const filledLineAfter = (text, line) => filledLinesAfter(text, line)[0] ?? null;

describe("keys that leave a block at the end of a document", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("writes a document that ends in a code block", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed();
    await run.browser.pause(2000);
    await keyed(run.browser, TITLE);
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, "```");
    await keyed(run.browser, CODE);
    await written(run.browser, CODE);
  });

  it("leaves the code block with the down arrow on its last line", async () => {
    await keyed(run.browser, ["ArrowDown"]);
    await run.browser.pause(300);
    await keyed(run.browser, BELOW_CODE);
    const saved = await savedMarkdown(run.home, BELOW_CODE);
    assert.deepEqual(filledLinesAfter(saved.text, CODE, 2), ["```", BELOW_CODE], `the words did not land under the code block:\n${saved.text}`);
  });

  it("leaves a quote at the end with Ctrl+Enter", async () => {
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, `> ${QUOTE}`);
    await written(run.browser, QUOTE);
    await run.browser.keys(["Control", "Enter"]);
    await run.browser.pause(300);
    await keyed(run.browser, BELOW_QUOTE);
    const saved = await savedMarkdown(run.home, BELOW_QUOTE);
    assert.equal(filledLineAfter(saved.text, `> ${QUOTE}`), BELOW_QUOTE, `the words did not land under the quote:\n${saved.text}`);
  });

  it("leaves a callout at the end with the down arrow", async () => {
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, "> [!NOTE]");
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, CALLOUT);
    await written(run.browser, CALLOUT);
    await keyed(run.browser, ["ArrowDown"]);
    await run.browser.pause(300);
    await keyed(run.browser, BELOW_CALLOUT);
    const saved = await savedMarkdown(run.home, BELOW_CALLOUT);
    const line = lines(saved.text).find((one) => one.includes(CALLOUT));
    assert.ok(line?.startsWith(">"), `the callout lost its words:\n${saved.text}`);
    assert.equal(filledLineAfter(saved.text, line), BELOW_CALLOUT, `the words did not land under the callout:\n${saved.text}`);
  });
});
