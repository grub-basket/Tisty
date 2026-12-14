// E-05: prose with accents, dashes and punctuation is neither corrected nor escaped, pasted or typed.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, welcomed } from "../session.mjs";
import { fileWith, holds, inMarkdownView, newDocument, typedLines } from "./kit.mjs";

const run = driving("e05-novel");
const CHAPTERS = [
  "# Mini novela",
  "",
  "## Capítulo uno",
  "",
  "—¿Volverás? —preguntó ella—. «Nunca se sabe», dijo él, *despacio* y con **calma**.",
  "",
  "## Capítulo dos",
  "",
  "La lluvia seguía cayendo sobre la ciudad mientras ambos esperaban el último tranvía de la noche, en silencio.",
].join("\n");
const TYPED = `Dijo "hola" y l'amie (entre parentesis) -- y luego... @ana #tag  con dos  blancos`;

describe("E-05 a short novel", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps pasted chapters exactly", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await inMarkdownView(run, CHAPTERS);
    const saved = await fileWith(run, "último tranvía");
    assert.ok(saved.includes(CHAPTERS), `the file is not the pasted words:\n${saved}`);
  });

  it("keeps typed punctuation and double spaces as typed", async () => {
    await run.browser.keys(["Control", "End"]);
    await keyed(run.browser, ["Enter"]);
    await typedLines(run, [""]);
    await keyed(run.browser, TYPED, 40);
    const saved = await fileWith(run, "con dos  blancos");
    holds(saved, TYPED);
  });
});
