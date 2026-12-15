// T19-33: pasted words that read as Markdown became headings and lists, with no way to keep them as words.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, gone, keyed, SLOW, savedMarkdown, seen, welcomed, written } from "./session.mjs";

const run = driving("paste-as-text");
const TOLD = "Lo que pegaste se volvió títulos, listas o citas";
const lines = (saved) => saved.text.split(/\r?\n/);

describe("a paste that becomes headings and lists", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("writes a document with a line to paste under", async () => {
    await welcomed(run.browser);
    await run.browser.keys(["Control", "n"]);
    await (await run.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
    await run.browser.pause(2000);
    await keyed(run.browser, "Pegado con aviso");
    await keyed(run.browser, ["Enter"]);
    await written(run.browser, "Pegado con aviso");
  });

  it("tells that the paste became structure and offers it as text", async () => {
    await run.browser.execute(() => navigator.clipboard.writeText("## Encabezado pegado\n\n- punto pegado"));
    await run.browser.keys(["Control", "v"]);
    await seen(run.browser, TOLD);
    await (await run.browser.$('//button[text()="Pegar como texto"]')).click();
    await gone(run.browser, TOLD);
  });

  it("leaves the pasted words literal", async () => {
    const saved = await savedMarkdown(run.home, "punto pegado");
    for (const line of ["\\#\\# Encabezado pegado", "\\- punto pegado"]) {
      assert.ok(lines(saved).includes(line), `the file has no line "${line}":\n${saved.text}`);
    }
  });
});
