// T19-20: an imported .md lost what its HTML and links said.
import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, savedMarkdown, welcomed } from "./session.mjs";

const run = driving("html-in-markdown");
const IMPORTED = [
  "# Importado",
  "",
  '<div class="caja">',
  "",
  "dentro de la caja",
  "",
  "</div>",
  "",
  "a <foo>b",
  "c</foo> d",
  "",
  '<span style="color:#dc2626">rojo</span> aparte',
  "",
  "Un [enlace][ref] de referencia",
  "",
  '[ref]: https://example.com "Titulo del enlace"',
  "",
  "Fin importado",
  "",
].join("\n");
const eol = (text) => text.replaceAll("\r\n", "\n");

const holds = (text, ...lines) => {
  for (const line of lines) assert.ok(text.split("\n").includes(line), `the file has no line "${line}":\n${text}`);
};

describe("HTML written inside Markdown", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("opens the app", async () => {
    await welcomed(run.browser);
  });

  it("imports a .md with a closed <div> gone whole, and a tag it cannot say, a colour and a reference link kept", async () => {
    const file = join(run.home, "importado.md");
    writeFileSync(file, IMPORTED);
    await run.browser.execute((from) => window.__TAURI_INTERNALS__.invoke("doc_import", { from, folder: null }), file);
    const saved = eol((await savedMarkdown(run.home, "Fin importado")).text);
    holds(saved, "dentro de la caja", "a `<foo>`b", "c`</foo>` d", "==rojo=={red} aparte", "Un [enlace][ref] de referencia");
    holds(saved, '[ref]: https://example.com "Titulo del enlace"');
    assert.ok(!/<\/?div/i.test(saved), `the closed div was not taken whole:\n${saved}`);
  });
});
