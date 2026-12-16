// Words typed and then the process killed, a moment later or three seconds later, are all there when the app opens again.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, pressed, SLOW, savedMarkdown, seen, welcomed, written } from "./session.mjs";

const FIRST = "Primer parrafo ya guardado";
const STOPS = [300, 1000, 3000];

const reopened = async (browser, title) => {
  await pressed(browser, "nav-tasks");
  await browser.keys(["Control", "k"]);
  await browser.pause(500);
  await keyed(browser, title, 0);
  await seen(browser, "en el título");
  await (await browser.$$(`//*[text()="${title}"]`)).at(-1).click();
};

for (const wait of STOPS) {
  const run = driving(`kill-after-typing-${wait}`);
  const title = `Matado a los ${wait} ms`;
  const words = [`alfa${wait}`, `beta${wait}`, `gamma${wait}`, `delta${wait}`];

  describe(`a document killed ${wait} ms after its last key`, { concurrency: false }, () => {
    before(run.open);
    afterEach(run.shot);
    after(run.done);

    it("saves a document with a title and a first paragraph", async () => {
      await welcomed(run.browser);
      await run.browser.keys(["Control", "n"]);
      await (await run.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
      await run.browser.pause(2000);
      await keyed(run.browser, title);
      await keyed(run.browser, ["Enter"]);
      await keyed(run.browser, FIRST);
      await written(run.browser, FIRST);
      await savedMarkdown(run.home, FIRST);
    });

    it(`types more words and kills the process ${wait} ms after the last key`, async () => {
      await keyed(run.browser, ["Enter"]);
      for (const word of words) await keyed(run.browser, `${word} `);
      await run.browser.pause(wait);
      await run.app.stop();
    });

    it("opens again with the first paragraph and every word typed before the kill", async () => {
      await run.open();
      await reopened(run.browser, title);
      await written(run.browser, FIRST);
      const saved = await savedMarkdown(run.home, FIRST, { timeout: 60_000 });
      for (const word of words) assert.ok(saved.text.includes(word), `"${word}" is gone from the file after a kill at ${wait} ms:\n${saved.text}`);
      for (const word of words) await written(run.browser, word);
    });
  });
}
