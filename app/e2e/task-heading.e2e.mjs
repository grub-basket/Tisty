// T19-01: in a task's description, every key typed after "# " used to be dropped without a word, and the file kept only "#".
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, SLOW, savedMarkdown, seen, typed, welcomed } from "./session.mjs";

const run = driving("task-heading");
const BEFORE = "Linea antes del titulo";
const AFTER = "Titulo que se perdia";

describe("a heading typed in a task's description", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("opens a new task on its page", async () => {
    await welcomed(run.browser);
    await typed(run.browser, "capture", "Tarea con un titulo dentro");
    await seen(run.browser, "Tarea con un titulo dentro");
    await (await run.browser.$$('//*[text()="Tarea con un titulo dentro"]'))[0].click();
  });

  it("writes a line in the description and saves it", async () => {
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    await keyed(run.browser, BEFORE);
    await savedMarkdown(run.home, BEFORE);
  });

  it("keeps every key typed after # at the start of a line, with the # written as a word", async () => {
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, `# ${AFTER}`);
    const saved = await savedMarkdown(run.home, AFTER);
    const lines = saved.text.split(/\r?\n/);
    assert.ok(lines.includes(`\\# ${AFTER}`), `the task's page did not keep "\\# ${AFTER}" on a line of its own:\n${saved.text}`);
  });
});
