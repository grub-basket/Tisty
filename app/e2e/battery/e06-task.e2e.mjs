// E-06: a task with a description, steps and one of them ticked, and the file of its page.
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, SLOW, welcomed } from "../session.mjs";
import { fileWith, holds, intoDescription, openTask, typedLines } from "./kit.mjs";

const run = driving("e06-task");

describe("E-06 a task with its words and steps", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps the description typed with marks and a list", async () => {
    await welcomed(run.browser);
    await openTask(run, "Acta de la web");
    await intoDescription(run);
    await typedLines(run, ["Con **negrita** y `codigo` y [enlace](https://tisty.app).", "- uno de lista"]);
    await keyed(run.browser, "dos de lista");
    const saved = await fileWith(run, "dos de lista");
    holds(saved, "Con **negrita** y `codigo` y [enlace](https://tisty.app).", "- uno de lista", "- dos de lista");
  });

  it("keeps the steps written on the page and their state", async () => {
    await inSheet(run.browser, async () => {
      const step = await run.browser.$(".hint.step-hint");
      await step.waitForClickable({ timeout: SLOW });
      await step.click();
    });
    await typedLines(run, ["Primer paso"]);
    await keyed(run.browser, "Segundo paso");
    await fileWith(run, "Segundo paso");
    await inSheet(run.browser, async () => {
      const box = (await run.browser.$$("li.task > .check"))[0];
      await box.waitForClickable({ timeout: SLOW });
      await box.click();
    });
    await run.browser.pause(1000);
    holds(await fileWith(run, "Segundo paso"), "- [x] Primer paso", "- [ ] Segundo paso");
  });
});
