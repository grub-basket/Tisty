// T19-12, T19-13 and T19-25: a box and a title's mark typed at a line's start, and inline code mended in its place.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, pressed, SLOW, savedMarkdown, seen, typed, welcomed, written } from "./session.mjs";

const run = driving("page-shortcuts");
const lines = (saved) => saved.text.split(/\r?\n/);

const newDocument = async () => {
  await run.browser.keys(["Control", "n"]);
  await (await run.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
  await run.browser.pause(2000);
};

describe("openings typed at a line's start and code mended in its place", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("opens a new document", async () => {
    await welcomed(run.browser);
    await newDocument();
    await keyed(run.browser, "Casillas tecleadas");
    await keyed(run.browser, ["Enter"]);
    await written(run.browser, "Casillas tecleadas");
  });

  it("makes a step of [] and a space in a document", async () => {
    await keyed(run.browser, "[] casillauno");
    const saved = await savedMarkdown(run.home, "casillauno");
    assert.ok(lines(saved).includes("- [ ] casillauno"), `the document did not keep "- [ ] casillauno":\n${saved.text}`);
  });

  it("makes a step of [ ] and a space in a document", async () => {
    await keyed(run.browser, ["Enter", "Enter"]);
    await keyed(run.browser, "Aparte");
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, "[ ] casillados");
    const saved = await savedMarkdown(run.home, "casillados");
    assert.ok(lines(saved).includes("- [ ] casillados"), `the document did not keep "- [ ] casillados":\n${saved.text}`);
  });

  it("makes a step of [ ] and a space in a task's description", async () => {
    await pressed(run.browser, "nav-tasks");
    await typed(run.browser, "capture", "Tarea con casillas");
    await seen(run.browser, "Tarea con casillas");
    await (await run.browser.$$('//*[text()="Tarea con casillas"]'))[0].click();
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    await keyed(run.browser, "[ ] casillatres");
    const saved = await savedMarkdown(run.home, "casillatres");
    assert.ok(lines(saved).includes("- [ ] casillatres"), `the task did not keep "- [ ] casillatres":\n${saved.text}`);
  });

  it("takes a heading's mark typed on the empty title of a new document", async () => {
    await newDocument();
    await keyed(run.browser, "# Titulo marcado");
    const saved = await savedMarkdown(run.home, "Titulo marcado");
    assert.ok(lines(saved).includes("# Titulo marcado"), `the title is not "# Titulo marcado":\n${saved.text}`);
    assert.ok(!saved.text.includes("# #"), `the title kept the mark typed:\n${saved.text}`);
  });

  it("takes a heading's mark typed at the start of a title already written, the caret kept there", async () => {
    await newDocument();
    await keyed(run.browser, "Segundo titulo");
    await written(run.browser, "Segundo titulo");
    await keyed(run.browser, ["Home"]);
    await keyed(run.browser, "# Mi ");
    const saved = await savedMarkdown(run.home, "Segundo titulo", { held: (text) => text.includes("# Mi ") });
    assert.ok(lines(saved).includes("# Mi Segundo titulo"), `the title is not "# Mi Segundo titulo":\n${saved.text}`);
  });

  it("mends inline code in a field opened with a double press, and Ctrl+Z takes it back", async () => {
    await newDocument();
    await keyed(run.browser, "Codigo en linea");
    await keyed(run.browser, ["Enter"]);
    await keyed(run.browser, "Uno `dos` tres");
    const first = await savedMarkdown(run.home, "Codigo en linea", { held: (text) => text.includes("Uno `dos` tres") });
    assert.ok(first.text.includes("Uno `dos` tres"), `the document did not keep the code:\n${first.text}`);
    await inSheet(run.browser, async () => {
      const code = await run.browser.$(".page p code");
      await code.waitForDisplayed({ timeout: SLOW });
      await code.doubleClick();
      const field = await run.browser.$(".page-address");
      await field.waitForDisplayed({ timeout: SLOW });
      assert.equal(await field.getValue(), "dos");
    });
    await keyed(run.browser, "cua`tro");
    await keyed(run.browser, ["Enter"]);
    const mended = await savedMarkdown(run.home, "cua`tro");
    assert.ok(mended.text.includes("Uno ``cua`tro`` tres"), `the code was not mended in place:\n${mended.text}`);
    await run.browser.keys(["Control", "z"]);
    // The mended file holds the same marker, so the save Ctrl+Z brings is waited for, not just a still file.
    const back = await savedMarkdown(run.home, "Codigo en linea", { held: (text) => !text.includes("cua`tro") });
    assert.ok(back.text.includes("Uno `dos` tres"), `Ctrl+Z did not take the code back:\n${back.text}`);
  });
});
