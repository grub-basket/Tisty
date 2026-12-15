// T19-20: an imported .md lost a tag left without its pair, a pair it has no name for and the HTML written inside a line.
import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, savedMarkdown, welcomed } from "./session.mjs";

const run = driving("html-tags-in-markdown");
const IMPORTED = [
  "# Etiquetas",
  "",
  "<div>",
  "",
  "- uno",
  "- <div>",
  "- tres",
  "",
  "Una <foo>rara</foo> aqui",
  "",
  'Ver <a href="https://e.com">sitio</a> y x<sup>2</sup> con <kbd>Ctrl</kbd>',
  "",
  "Fin etiquetas",
  "",
].join("\n");
const eol = (text) => text.replaceAll("\r\n", "\n");

const holds = (text, ...lines) => {
  for (const line of lines) assert.ok(text.split("\n").includes(line), `the file has no line "${line}":\n${text}`);
};

describe("HTML tags written inside Markdown", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("opens the app", async () => {
    await welcomed(run.browser);
  });

  it("imports a .md with a lone tag and a pair it has no name for as code, and a line's HTML said in Markdown", async () => {
    const file = join(run.home, "etiquetas.md");
    writeFileSync(file, IMPORTED);
    await run.browser.execute((from) => window.__TAURI_INTERNALS__.invoke("doc_import", { from, folder: null }), file);
    const saved = eol((await savedMarkdown(run.home, "Fin etiquetas")).text);
    holds(saved, "`<div>`", "- uno", "- `<div>`", "- tres", "Una `<foo>`rara`</foo>` aqui");
    holds(saved, "Ver [sitio](https://e.com) y x² con `Ctrl`");
  });
});
