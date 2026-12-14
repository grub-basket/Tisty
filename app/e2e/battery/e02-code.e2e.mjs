// E-02: code blocks typed and left by keyboard, and a technical page pasted in the Markdown view and kept as written.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, welcomed } from "../session.mjs";
import { fileWith, holds, inMarkdownView, newDocument, onPage, toggled, typedLines } from "./kit.mjs";

const run = driving("e02-code");
const TITLE = "Codigo documentado";
const PASTED = [
  "# Referencia tecnica",
  "",
  "```rust",
  "fn main() {}",
  "```",
  "",
  "| Ruta | Metodo | Nota |",
  "| --- | --- | --- |",
  "| `/b` | POST | **bold** text |",
  "",
  "```mermaid",
  "graph TD; A-->B",
  "```",
  "",
  "$$",
  "\\int_0^1 x^2 \\, dx",
  "$$",
  "",
  "Cuesta $5 y $10.",
].join("\n");

describe("E-02 documenting code", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps Markdown inside a typed code block as typed, and leaves the block with the arrow", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await typedLines(run, [TITLE, "```python"]);
    await keyed(run.browser, "[a](b) *x*");
    await keyed(run.browser, ["ArrowDown"]);
    await run.browser.pause(300);
    await keyed(run.browser, "Debajo del bloque");
    const saved = await fileWith(run, "Debajo del bloque");
    holds(saved, "```python", "[a](b) *x*", "```", "Debajo del bloque");
  });

  it("keeps a pasted technical page as written when the Markdown view is left", async () => {
    await newDocument(run);
    await inMarkdownView(run, PASTED);
    await onPage(run, "Referencia tecnica");
    const saved = await fileWith(run, "Cuesta $5");
    assert.ok(saved.includes(PASTED), `the file is not the pasted words:\n${saved}`);
    await toggled(run);
    await toggled(run);
    assert.equal(await fileWith(run, "Cuesta $5"), saved, "a second look in the Markdown view changed the file");
  });
});
