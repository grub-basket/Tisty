// The Markdown view is the file as written: leaving it tidies nothing, and an edit on another line changes only that line.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, pressed, SLOW, savedMarkdown, seen, typed, welcomed, written } from "./session.mjs";

const run = driving("markdown-view-literal");
const TITLE = "# Vista literal";
const EDITED = `${TITLE}!`;
const LAST = "Ultima linea literal";

// Empty steps loose, inside $$, inside an HTML block and inside a callout, and a blank line between two lists of steps.
const DOCUMENT = [
  TITLE,
  "",
  "- [ ] ",
  "- [ ] uno",
  "",
  "- [ ] dos",
  "- [ ]",
  "",
  "$$",
  "- [ ] ",
  "",
  "",
  "x",
  "$$",
  "",
  "<div>",
  "- [ ] ",
  "</div>",
  "",
  "> [!NOTE]",
  "> - [ ] ",
  ">",
  "> - [ ] ",
  "",
  "- [ ] tres",
  "",
  "- [ ] cuatro",
  "",
  LAST,
].join("\n");

const toggled = async () => {
  await run.browser.keys(["Control", "e"]);
  await run.browser.pause(1000);
};
const eol = (text) => text.replaceAll("\r\n", "\n");
const pastedInView = async (words = DOCUMENT) => {
  await toggled();
  await run.browser.execute((words) => navigator.clipboard.writeText(words), words);
  await run.browser.keys(["Control", "v"]);
  await run.browser.pause(500);
  await toggled();
};

describe("leaving the Markdown view tidies nothing", { concurrency: false }, () => {
  let first;
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("pastes a document with empty steps in the Markdown view and leaves it", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed();
    await run.browser.pause(2000);
    await pastedInView();
    await written(run.browser, LAST);
    first = eol((await savedMarkdown(run.home, LAST)).text);
  });

  it("keeps every empty step and blank line the document was written with", () => {
    assert.ok(first.includes(DOCUMENT), `the file is not the pasted words:\n${first}`);
  });

  it("changes only the line edited when another line is written in the Markdown view", async () => {
    await toggled();
    await run.browser.keys(["Control", "Home"]);
    await run.browser.keys(["End"]);
    await keyed(run.browser, "!");
    await toggled();
    const saved = eol((await savedMarkdown(run.home, EDITED)).text);
    assert.equal(saved, first.replace(TITLE, EDITED), `more than the edited line changed:\n${saved}`);
  });

  // A task's page goes through the same view: the tanda 0 lost its empty steps there too.
  const TASK = "Tarea con pasos vacios";
  // A task's title is not in its page's file, so the file is found by a line only the task's words carry.
  const TASK_LAST = "Ultima linea de la tarea";
  const TASK_DOCUMENT = DOCUMENT.replace(LAST, TASK_LAST);
  let task;

  it("pastes the document in the Markdown view of a task's description and leaves it", async () => {
    await pressed(run.browser, "nav-tasks");
    await typed(run.browser, "capture", TASK);
    await seen(run.browser, TASK);
    await (await run.browser.$$(`//*[text()="${TASK}"]`))[0].click();
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    await pastedInView(TASK_DOCUMENT);
    task = eol((await savedMarkdown(run.home, TASK_LAST)).text);
    assert.ok(task.includes(TASK_DOCUMENT), `the task's file is not the pasted words:\n${task}`);
  });

  it("changes only the letter written when the task's page is edited in the Markdown view", async () => {
    await toggled();
    // Ctrl+End on a task's page begins its last section when only a hint holds it, a line of its own: the letter goes at
    // the end of the last line written instead, wherever the view falls.
    await inSheet(run.browser, async () => {
      const found = await run.browser.execute((said) => {
        const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
        while (walk.nextNode()) {
          const one = walk.currentNode;
          if (one.data.includes(said)) {
            document.querySelector(".page")?.focus();
            document.getSelection()?.collapse(one, one.data.length);
            return true;
          }
        }
        return false;
      }, TASK_LAST);
      assert.ok(found, `the task's page shows no "${TASK_LAST}"`);
      await keyed(run.browser, "Q");
    });
    await toggled();
    await run.browser.pause(1000);
    // The task's file was saved with the paste, so the save the letter brings is waited for, not just a still file.
    const saved = eol((await savedMarkdown(run.home, TASK_LAST, { held: (text) => eol(text) !== task })).text);
    // Wherever the end of the view falls, the file differs from the one before by that one letter and nothing else.
    let at = 0;
    while (at < task.length && saved[at] === task[at]) at += 1;
    assert.equal(saved.length, task.length + 1, `the file did not take exactly one letter:\n${saved}`);
    assert.equal(`${saved.slice(0, at)}${saved.slice(at + 1)}`, task, `more than the letter changed:\n${saved}`);
  });
});
