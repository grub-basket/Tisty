// T19-45: a word dragged to another paragraph left its place and never reached the new one.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, SLOW, savedMarkdown, seen, typed, welcomed, written } from "./session.mjs";

const run = driving("drag-text");
const TITLE = "Arrastre de palabras";
const FIRST = "uno dos tres";
const SECOND = "cuatro cinco";
const TASK = "Arrastre en una tarea";

// Where a word sits on the sheet, in the frame's own pixels.
const spotOf = (browser, word, at) =>
  browser.execute(
    (word, at) => {
      const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
      for (let node = walk.nextNode(); node; node = walk.nextNode()) {
        const from = node.data.indexOf(word);
        if (from < 0) continue;
        const range = document.createRange();
        range.setStart(node, from);
        range.setEnd(node, from + word.length);
        const box = range.getBoundingClientRect();
        return {
          x: at === "end" ? box.right + 1 : box.left + box.width / 2,
          y: box.top + box.height / 2,
        };
      }
      return null;
    },
    word,
    at,
  );

const chosen = (browser, word) =>
  browser.execute((word) => {
    const walk = document.createTreeWalker(document.querySelector(".page"), NodeFilter.SHOW_TEXT);
    for (let node = walk.nextNode(); node; node = walk.nextNode()) {
      const from = node.data.indexOf(word);
      if (from < 0) continue;
      const range = document.createRange();
      range.setStart(node, from);
      range.setEnd(node, from + word.length);
      const held = document.getSelection();
      held.removeAllRanges();
      held.addRange(range);
      return true;
    }
    return false;
  }, word);

const dragged = (word, onto) =>
  inSheet(run.browser, async () => {
    assert.ok(await chosen(run.browser, word), `no '${word}' on the page`);
    await run.browser.pause(600);
    const from = await spotOf(run.browser, word, "middle");
    const to = await spotOf(run.browser, onto, "end");
    const body = await run.browser.$("body");
    const { width, height } = await body.getSize();
    const [ox, oy] = [width / 2, height / 2];
    await run.browser
      .action("pointer", { parameters: { pointerType: "mouse" } })
      .move({ origin: body, x: Math.round(from.x - ox), y: Math.round(from.y - oy) })
      .down({ button: 0 })
      .pause(150)
      .move({ origin: body, x: Math.round(from.x - ox + 8), y: Math.round(from.y - oy + 4), duration: 100 })
      .move({ origin: body, x: Math.round(to.x - ox), y: Math.round(to.y - oy), duration: 400 })
      .pause(150)
      .up({ button: 0 })
      .perform();
    await run.browser.pause(800);
  });

const linesWhen = async (marker, holds) => {
  let lines = [];
  await run.browser.waitUntil(
    async () => {
      const saved = await savedMarkdown(run.home, marker, { still: 600 });
      lines = saved.text.split(/\r?\n/).filter((one) => one.trim() !== "");
      return holds(lines);
    },
    { timeout: SLOW, interval: 300, timeoutMsg: "the saved file never reached the expected lines" },
  );
  return lines;
};

describe("words dragged inside the page", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("writes a document with two paragraphs", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed();
    await run.browser.pause(2000);
    await keyed(run.browser, TITLE);
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, FIRST);
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, SECOND);
    await written(run.browser, SECOND);
    await savedMarkdown(run.home, SECOND);
  });

  it("moves a word dragged to the end of the other paragraph", async () => {
    await dragged("dos", "cinco");
    const lines = await linesWhen(TITLE, (found) => found.some((one) => /^cuatro cinco ?dos$/.test(one)));
    assert.ok(lines.some((one) => /^uno {1,2}tres$/.test(one)), `'dos' did not leave its paragraph:\n${lines.join("\n")}`);
  });

  it("brings the word back in one undo", async () => {
    await run.browser.keys(["Control", "z"]);
    const lines = await linesWhen(TITLE, (found) => found.includes(FIRST) && found.includes(SECOND));
    assert.ok(lines.includes(FIRST) && lines.includes(SECOND), `one undo did not restore the lines:\n${lines.join("\n")}`);
  });

  it("opens a task and writes two lines in its description", async () => {
    await run.browser.keys(["Escape"]);
    await (await run.browser.$('[data-testid="nav-tasks"]')).click();
    await typed(run.browser, "capture", TASK);
    await seen(run.browser, TASK);
    await (await run.browser.$$(`//*[text()="${TASK}"]`))[0].click();
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    await keyed(run.browser, "alfa beta gama");
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, "delta epsilon");
    await savedMarkdown(run.home, "delta epsilon");
  });

  it("moves a word dragged inside the task's description and undoes it in one step", async () => {
    await dragged("beta", "epsilon");
    const moved = await linesWhen("delta epsilon", (found) => found.some((one) => /^delta epsilon ?beta$/.test(one)));
    assert.ok(moved.some((one) => /^alfa {1,2}gama$/.test(one)), `'beta' did not leave its line:\n${moved.join("\n")}`);
    await run.browser.keys(["Control", "z"]);
    const back = await linesWhen("delta epsilon", (found) => found.includes("alfa beta gama") && found.includes("delta epsilon"));
    assert.ok(back.includes("alfa beta gama"), `one undo did not restore the lines:\n${back.join("\n")}`);
  });
});
