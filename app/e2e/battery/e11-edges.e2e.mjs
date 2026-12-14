// E-11: the edges of Markdown survive the page: editing one word rewrites nothing else.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, SLOW, welcomed } from "../session.mjs";
import { fileWith, inMarkdownView, newDocument } from "./kit.mjs";

const run = driving("e11-edges");
const DOCUMENT = [
  "---",
  "title: bordes",
  "---",
  "# Bordes de Markdown",
  "",
  "Parrafo para editar",
  "",
  'Texto con <span style="color:red">HTML en linea</span> y salto.',
  "",
  "<!-- un comentario -->",
  "",
  "* estrella",
  "+ mas",
  "- guion",
  "",
  "3) desde tres",
  "",
  "| a\\|b | c |",
  "| ---- | - |",
  "| 1    | 2 |",
  "",
  "Enlace de [referencia][ref].",
  "",
  '[ref]: https://example.com/r "Titulo ref"',
  "",
  "Setext",
  "======",
  "",
  "~~~",
  "cercado con virgulillas",
  "~~~",
  "",
  "    codigo indentado",
  "",
  "***",
  "",
  "___",
].join("\n");

describe("E-11 Markdown edges", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps the whole document as pasted", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await inMarkdownView(run, DOCUMENT);
    const saved = await fileWith(run, "cercado con virgulillas");
    assert.ok(saved.includes(DOCUMENT), `the file is not the pasted words:\n${saved}`);
  });

  it("changes only the word added on the page", async () => {
    const before = await fileWith(run, "cercado con virgulillas");
    await inSheet(run.browser, async () => {
      const paragraph = await run.browser.$('//*[contains(@class,"page")]//*[text()="Parrafo para editar"]');
      await paragraph.waitForClickable({ timeout: SLOW });
      await paragraph.click();
    });
    await keyed(run.browser, ["End"]);
    await keyed(run.browser, " nuevo");
    const after = await fileWith(run, "Parrafo para editar nuevo");
    assert.equal(after, before.replace("Parrafo para editar", "Parrafo para editar nuevo"), `more than that line changed:\n${after}`);
  });
});
