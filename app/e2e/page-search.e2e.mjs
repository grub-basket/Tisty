// T19-29: Ctrl+F used to open the WebView2 find bar, which knows nothing of the page and lies over the window's buttons.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, gone, keyed, SLOW, seen, welcomed, written } from "./session.mjs";

const run = driving("page-search");
const search = () => run.browser.$('search[aria-label="Buscar en esta página"] input');

describe("Ctrl+F on a page", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("writes a document with a word twice", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
    await run.browser.pause(2000);
    await keyed(run.browser, "Para buscar");
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, "naranja y otra naranja");
    await written(run.browser, "otra naranja");
  });

  it("opens Tisty's own search with the focus in it", async () => {
    await run.browser.keys(["Control", "f"]);
    await (await search()).waitForDisplayed({ timeout: SLOW });
    assert.equal(await (await search()).isFocused(), true, "the search field does not hold the focus");
  });

  it("counts what it finds on the page", async () => {
    await keyed(run.browser, "naranja");
    await seen(run.browser, "1 de 2");
    await keyed(run.browser, ["Enter"]);
    await seen(run.browser, "2 de 2");
  });

  it("closes on Escape", async () => {
    await keyed(run.browser, ["Escape"]);
    await gone(run.browser, "2 de 2");
    assert.equal(await (await search()).isExisting(), false);
  });
});
