// E-12: an image pasted from the clipboard becomes an attachment, and words typed by inline code stay outside it.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, welcomed } from "../session.mjs";
import { fileWith, holds, newDocument, pasted, typedLines } from "./kit.mjs";

const run = driving("e12-similar");
const TITLE = "Cosas parecidas";

const imageOnClipboard = () =>
  run.browser.execute(async () => {
    const canvas = document.createElement("canvas");
    canvas.width = 40;
    canvas.height = 40;
    canvas.getContext("2d").fillRect(5, 5, 30, 30);
    const image = await new Promise((done) => canvas.toBlob(done, "image/png"));
    await navigator.clipboard.write([new ClipboardItem({ "image/png": image })]);
  });

describe("E-12 images and inline code", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps the words typed around inline code", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await typedLines(run, [TITLE]);
    await keyed(run.browser, "antesdelcodigo `code` despues");
    await keyed(run.browser, ["Enter"]);
    holds(await fileWith(run, "antesdelcodigo"), "antesdelcodigo `code` despues");
  });

  it("attaches an image pasted from the clipboard", async () => {
    await imageOnClipboard();
    await pasted(run);
    await run.browser.pause(2000);
    const saved = await fileWith(run, "antesdelcodigo");
    assert.match(saved, /!\[image\.png\]\(image-[0-9a-f]+\.png\)/, `no attached image in the file:\n${saved}`);
  });
});
