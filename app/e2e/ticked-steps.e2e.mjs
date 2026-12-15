// T19-27: a ticked step struck and dimmed the open steps listed under it, and ↑ skipped lines walking up past it.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, SLOW, savedMarkdown, welcomed, written } from "./session.mjs";

const run = driving("ticked-steps");
const PLAN = "# Plan\n\n- [x] padre\n  - [ ] hijo\n  - [x] hecho\n    - [ ] nieto\n";

const looks = () =>
  inSheet(run.browser, () =>
    run.browser.execute(
      (words) => {
        const page = document.querySelector(".page");
        const ink = getComputedStyle(page).color;
        const lookOf = (said) => {
          const walk = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
          for (let node = walk.nextNode(); node; node = walk.nextNode()) {
            if (node.data.trim() !== said) continue;
            let struck = false;
            for (let one = node.parentElement; one && one !== page; one = one.parentElement) {
              if (getComputedStyle(one).textDecorationLine.includes("line-through")) struck = true;
            }
            return { struck, dim: getComputedStyle(node.parentElement).color !== ink };
          }
          return null;
        };
        return Object.fromEntries(words.map((said) => [said, lookOf(said)]));
      },
      ["padre", "hijo", "hecho", "nieto"],
    ),
  );

describe("a ticked step over open ones", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("opens a document with a ticked step over open ones", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
    await run.browser.pause(2000);
    await run.browser.keys(["Control", "e"]);
    await run.browser.pause(1000);
    await run.browser.execute((words) => navigator.clipboard.writeText(words), PLAN);
    await run.browser.keys(["Control", "v"]);
    await run.browser.pause(500);
    await run.browser.keys(["Control", "e"]);
    await run.browser.pause(1000);
    await written(run.browser, "nieto");
    await savedMarkdown(run.home, "nieto");
  });

  it("strikes and dims only the ticked steps' own words", async () => {
    assert.deepEqual(await looks(), {
      padre: { struck: true, dim: true },
      hijo: { struck: false, dim: false },
      hecho: { struck: true, dim: true },
      nieto: { struck: false, dim: false },
    });
  });

  it("walks every line with ↑ from under a ticked step", async () => {
    await inSheet(run.browser, async () => {
      const last = await run.browser.$('//*[contains(@class,"page")]//*[text()="nieto"]');
      await last.waitForClickable({ timeout: SLOW });
      await last.click();
    });
    await run.browser.pause(500);
    await keyed(run.browser, ["ArrowUp", "ArrowUp", "ArrowUp"], 300);
    await keyed(run.browser, ["End"], 300);
    await keyed(run.browser, "X");
    const saved = await savedMarkdown(run.home, "padreX");
    assert.equal(saved.text.replaceAll("\r\n", "\n").trimEnd(), PLAN.replace("padre", "padreX").trimEnd());
  });
});
