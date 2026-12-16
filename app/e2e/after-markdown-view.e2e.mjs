// T19-03: a key typed right after Ctrl+E, with no click, used to land before the title's "#" or glued to the end of a block.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, pressed, SLOW, savedMarkdown, seen, sheet, welcomed, written } from "./session.mjs";

const run = driving("after-markdown-view");
const TITLE = "Vuelta de la vista";
const FIRST = "Primer parrafo escrito";
const LAST = "Ultimo parrafo";
// `$$` is a formula inside its paragraph, so a key after it stays in that paragraph, as it does in the Markdown view.
const ENDED = [
  { name: "formula", block: "$$\nx^2 + y^2\n$$", last: "$$", inside: true },
  { name: "tabla", block: "| a | b |\n| --- | --- |\n| 1 | 2 |", last: "| 1 | 2 |" },
  { name: "valla", block: "```js\nlet uno = 1;\n```", last: "```" },
];

const toggled = async () => {
  await run.browser.keys(["Control", "e"]);
  await run.browser.pause(1000);
};
const lines = (text) => text.split(/\r?\n/);
// The page left is still shown, its frame with it, until the new one lands: its words leaving tell the new page came.
const anew = async (was) => {
  await run.browser.keys(["Control", "n"]);
  await run.browser.waitUntil(async () => !(await sheet(run.browser).catch(() => was)).includes(was), {
    timeout: SLOW,
    timeoutMsg: `the new page never took the place of the one holding "${was}"`,
  });
  await run.browser.pause(2000);
};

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

  // With no click before, the view opens at the start of the words, and a key back on the page lands in the title.
  it("keeps the title whole when a key follows two Ctrl+E", async () => {
    await toggled();
    await toggled();
    await keyed(run.browser, "Q");
    const saved = await savedMarkdown(run.home, FIRST, { held: (text) => text.includes("Q") });
    const title = lines(saved.text).find((line) => line.includes(TITLE.slice(1)));
    assert.match(title ?? "", /^# /, `the title lost its "# " start:\n${saved.text}`);
    assert.ok(saved.text.includes("Q"), `the key typed after Ctrl+E is not in the file:\n${saved.text}`);
    assert.ok(!/Q#/.test(saved.text), `the key landed before the title's "#":\n${saved.text}`);
  });

  // The paste is checked on its own, so a clipboard that refused it fails here and is never taken for the bug.
  it("pastes a whole document in the Markdown view of a new page", async () => {
    await anew(FIRST);
    await toggled();
    await run.browser.execute((words) => navigator.clipboard.writeText(words), `# Pegado entero\n\nTexto pegado\n\n${LAST}`);
    await run.browser.keys(["Control", "v"]);
    await run.browser.pause(500);
    await toggled();
    await written(run.browser, LAST);
  });

  it("writes where the caret was after pasting a document in the Markdown view", async () => {
    await keyed(run.browser, "Z");
    const saved = await savedMarkdown(run.home, LAST, { held: (text) => text.includes("Z") });
    assert.ok(lines(saved.text).includes(`${LAST}Z`), `the key did not land at the end of "${LAST}":\n${saved.text}`);
  });

  // A block drawn whole ends the pasted words: the key opens a line after it, never glued to its last line.
  for (const [at, { name, block, last, inside }] of ENDED.entries()) {
    it(`writes after ${name} that ends the words pasted in the Markdown view`, async () => {
      const marker = `Bloque ${name}`;
      await anew(at === 0 ? LAST : `Bloque ${ENDED[at - 1].name}`);
      await toggled();
      await run.browser.execute((words) => navigator.clipboard.writeText(words), `# ${marker}\n\n${block}`);
      await run.browser.keys(["Control", "v"]);
      await run.browser.pause(500);
      await toggled();
      await written(run.browser, marker);
      await keyed(run.browser, "W");
      // The marker was saved with the paste, so the save the key brings is waited for, not just a still file.
      const saved = await savedMarkdown(run.home, marker, { held: (text) => text.includes("W") });
      const all = lines(saved.text);
      const closed = inside ? all.includes(`${last}W`) : all.slice(all.lastIndexOf(last) + 1).some((line) => line.includes("W"));
      assert.ok(closed, `the key did not land right after ${name}:\n${saved.text}`);
      assert.ok(!all.some((line) => /# W$/.test(line)), `the key came with a title's "# ":\n${saved.text}`);
    });
  }
});
