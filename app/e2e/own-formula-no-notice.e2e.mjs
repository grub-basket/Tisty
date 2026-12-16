// A formula edited in its own window is saved without the page telling that "something wrote" in the document.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { formulaWindow } from "./pieces.mjs";
import { driving, keyed, SLOW, savedMarkdown, shown, welcomed, written } from "./session.mjs";

const run = driving("own-formula-no-notice");
const TITLE = "Formula propia";
const ADDED = "+ z^2";
const FOREIGN = /Algo escribió en este|Something wrote in this/;
let main;

const toggled = async () => {
  await run.browser.keys(["Control", "e"]);
  await run.browser.pause(1000);
};

describe("a formula edited in its own window", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("opens a document with a formula", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
    await run.browser.pause(2000);
    await toggled();
    await run.browser.execute((words) => navigator.clipboard.writeText(words), `# ${TITLE}\n\n$$\nx^2 + y^2\n$$\n\nDespues de la formula`);
    await run.browser.keys(["Control", "v"]);
    await run.browser.pause(500);
    await toggled();
    await written(run.browser, "Despues de la formula");
    await savedMarkdown(run.home, "Despues de la formula");
  });

  it("edits the formula in its window and saves it", async () => {
    main = await formulaWindow(run.browser);
    const code = await run.browser.$("textarea");
    await code.waitForClickable({ timeout: SLOW });
    await code.click();
    await run.browser.keys(["Control", "End"]);
    await run.browser.keys(["ArrowUp", "End"]);
    await keyed(run.browser, ` ${ADDED}`);
    // The window saves after a pause, and again as it closes.
    await run.browser.pause(2500);
    await run.browser.closeWindow();
    await run.browser.switchToWindow(main);
    const saved = await savedMarkdown(run.home, "z^2", { timeout: 60_000 });
    assert.match(saved.text, /x\^2 \+ y\^2 \+ z\^2/, `the edited formula is not in the file:\n${saved.text}`);
  });

  it("shows no notice that something wrote in the document, and no way to go back", async () => {
    // The notice came a moment after the save, once the page read it back.
    await run.browser.pause(5000);
    const text = await shown(run.browser);
    assert.ok(!FOREIGN.test(text), `the window tells something wrote in the document:\n${text}`);
    assert.ok(!/Volver a lo que decía|Put back what it said/.test(text), "the window offers to go back after an edit of its own");
  });
});
