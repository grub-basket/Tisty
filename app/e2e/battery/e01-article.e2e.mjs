// E-01: an article typed the way someone who knows Markdown types it, and the file read back.
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, welcomed } from "../session.mjs";
import { fileWith, holds, newDocument, onPage, typedLines } from "./kit.mjs";

const run = driving("e01-article");
const TITLE = "Articulo de prueba";

describe("E-01 an article typed with Markdown shortcuts", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps the headings, the marks, the link and the quote", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await typedLines(run, [TITLE, "## Section one"]);
    await typedLines(run, ["Some **bold**, *italic*, ~~struck~~, `code` and a [link](https://tisty.app)."]);
    await typedLines(run, ["> quote one", "quote two", ""]);
    await keyed(run.browser, "Closing words");
    await onPage(run, "Closing words");
    const saved = await fileWith(run, "Closing words");
    holds(saved, `# ${TITLE}`, "## Section one", "Some **bold**, *italic*, ~~struck~~, `code` and a [link](https://tisty.app).", "> quote one", "> quote two", "Closing words");
  });

  it("keeps the lists with their nesting, the boxes and the rule", async () => {
    await keyed(run.browser, ["Enter"]);
    await typedLines(run, ["- first"]);
    await keyed(run.browser, ["Tab"]);
    await typedLines(run, ["nested"]);
    await run.browser.keys(["Shift", "Tab"]);
    await run.browser.pause(300);
    await typedLines(run, ["second", ""]);
    await typedLines(run, ["1. uno", "dos", ""]);
    await typedLines(run, ["- [ ] gamma", "[x] delta", ""]);
    await typedLines(run, ["---"]);
    await keyed(run.browser, "After the rule");
    const saved = await fileWith(run, "After the rule");
    holds(saved, "- first", "  - nested", "- second", "1. uno", "2. dos", "- [ ] gamma", "---", "After the rule");
  });
});
