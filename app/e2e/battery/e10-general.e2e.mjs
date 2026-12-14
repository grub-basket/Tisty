// E-10: formats on a selection, and nothing changes in the files when the app is closed and opened again.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, pressed, seen, welcomed, written } from "../session.mjs";
import { fileWith, holds, newDocument, typedLines } from "./kit.mjs";

const run = driving("e10-general");
const TITLE = "Uso general";

const formatted = async (word, key) => {
  await keyed(run.browser, word);
  await run.browser.keys(["Shift", "Home"]);
  await run.browser.pause(300);
  await run.browser.keys(["Control", key]);
  await run.browser.pause(500);
};

describe("E-10 everyday use", { concurrency: false }, () => {
  let saved;
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("writes bold, italic and a link on selections", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await typedLines(run, [TITLE]);
    await formatted("alpha", "b");
    await keyed(run.browser, ["End", "Enter"]);
    await formatted("beta", "i");
    await keyed(run.browser, ["End", "Enter"]);
    await formatted("gamma", "k");
    await keyed(run.browser, "https://tisty.app");
    await keyed(run.browser, ["Enter"]);
    saved = await fileWith(run, "gamma");
    holds(saved, `# ${TITLE}`, "**alpha**", "*beta*", "[gamma](https://tisty.app)");
  });

  it("keeps the files as they were after closing and opening again", async () => {
    await run.close();
    await run.open();
    await pressed(run.browser, "nav-tasks");
    await run.browser.keys(["Control", "k"]);
    await run.browser.pause(500);
    await keyed(run.browser, TITLE, 0);
    await seen(run.browser, "en el título");
    await (await run.browser.$$(`//*[text()="${TITLE}"]`)).at(-1).click();
    await written(run.browser, "gamma");
    await run.browser.pause(3000);
    assert.equal(await fileWith(run, "gamma"), saved, "opening the app again changed the file");
  });
});
