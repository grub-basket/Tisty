// T19-03: a key typed right after Ctrl+E, with no click, used to land before the title's "#" or glued to the end of a block.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, pressed, savedMarkdown, seen, welcomed, written } from "./session.mjs";

const run = driving("after-markdown-view");
const TITLE = "Vuelta de la vista";
const FIRST = "Primer parrafo escrito";
const LAST = "Ultimo parrafo";

const toggled = async () => {
  await run.browser.keys(["Control", "e"]);
  await run.browser.pause(1000);
};
const lines = (text) => text.split(/\r?\n/);

describe("keys typed right after leaving the Markdown view", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("writes a document with a title and saves it", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed();
    await run.browser.pause(2000);
    await keyed(run.browser, TITLE);
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, FIRST);
    await written(run.browser, FIRST);
    await savedMarkdown(run.home, FIRST);
  });

  it("opens the document again from the search", async () => {
    await pressed(run.browser, "nav-tasks");
    await run.browser.keys(["Control", "k"]);
    await run.browser.pause(500);
    await keyed(run.browser, TITLE, 0);
    await seen(run.browser, "en el título");
    await (await run.browser.$$(`//*[text()="${TITLE}"]`)).at(-1).click();
    await written(run.browser, FIRST);
  });

  it("keeps the title whole when a key follows two Ctrl+E", { todo: "T19-03, carril EG" }, async () => {
    await toggled();
    await toggled();
    await keyed(run.browser, "Q");
    const saved = await savedMarkdown(run.home, FIRST);
    assert.ok(lines(saved.text).includes(`# ${TITLE}`), `the title lost its "# " start:\n${saved.text}`);
    assert.ok(saved.text.includes("Q"), `the key typed after Ctrl+E is not in the file:\n${saved.text}`);
  });

  // The paste is checked on its own, so a clipboard that refused it fails here and is never taken for the bug.
  it("pastes a whole document in the Markdown view of a new page", async () => {
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed();
    await run.browser.pause(2000);
    await toggled();
    await run.browser.execute((words) => navigator.clipboard.writeText(words), `# Pegado entero\n\nTexto pegado\n\n${LAST}`);
    await run.browser.keys(["Control", "v"]);
    await run.browser.pause(500);
    await toggled();
    await written(run.browser, LAST);
  });

  it("writes where the caret was after pasting a document in the Markdown view", { todo: "T19-03, carril EG" }, async () => {
    await keyed(run.browser, "Z");
    const saved = await savedMarkdown(run.home, LAST);
    assert.ok(lines(saved.text).includes(`${LAST}Z`), `the key did not land at the end of "${LAST}":\n${saved.text}`);
  });
});
