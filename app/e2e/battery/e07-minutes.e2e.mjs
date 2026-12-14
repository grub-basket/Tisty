// E-07 and E-08: a box ticked by click and undone changes only its line.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, SLOW, welcomed } from "../session.mjs";
import { fileWith, inMarkdownView, newDocument } from "./kit.mjs";

const run = driving("e07-minutes");
const MINUTES = [
  "# Acta de reunion",
  "",
  "Asistentes: Ana, Luis",
  "",
  "1. Estado",
  "2. Plan",
  "",
  "- [ ] Ana: revisar el instalador, vence 2026-12-18",
  "- [ ] Luis: escribir la nota",
].join("\n");
const PLAN = [
  "# Plan de hitos",
  "",
  "- [ ] Fase uno",
  "  - [ ] Tarea interna",
  "    - [ ] Detalle",
  "",
  "| Hito | Fecha |",
  "| --- | --- |",
  "| Uno | 2026-12-18 |",
  "",
  "```mermaid",
  "gantt",
  "  dateFormat YYYY-MM-DD",
  "  section Uno",
  "  Primera :a1, 2026-12-14, 3d",
  "```",
].join("\n");

const ticked = (at) =>
  inSheet(run.browser, async () => {
    const boxes = await run.browser.$$("li.task > .check");
    await boxes[at].waitForClickable({ timeout: SLOW });
    await boxes[at].click();
  });

const changed = (before, after) => {
  const was = before.split("\n");
  const is = after.split("\n");
  assert.equal(is.length, was.length, `lines were added or removed:\n${after}`);
  return was.flatMap((line, at) => (line === is[at] ? [] : [[line, is[at]]]));
};

describe("E-07 and E-08 minutes and a plan", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps the minutes and ticks one box, undone by Ctrl+Z", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await inMarkdownView(run, MINUTES);
    const before = await fileWith(run, "Acta de reunion");
    assert.ok(before.includes(MINUTES), `the file is not the pasted words:\n${before}`);
    await ticked(0);
    await run.browser.pause(1000);
    const after = await fileWith(run, "Acta de reunion");
    assert.deepEqual(changed(before, after), [["- [ ] Ana: revisar el instalador, vence 2026-12-18", "- [x] Ana: revisar el instalador, vence 2026-12-18"]]);
    await run.browser.keys(["Control", "z"]);
    await run.browser.pause(1000);
    assert.equal(await fileWith(run, "Acta de reunion"), before, "Ctrl+Z did not bring the line back");
  });

  it("keeps a plan with nested boxes, a table and a diagram", async () => {
    await newDocument(run);
    await inMarkdownView(run, PLAN);
    const before = await fileWith(run, "Plan de hitos");
    assert.ok(before.includes(PLAN), `the file is not the pasted words:\n${before}`);
    await ticked(2);
    await run.browser.pause(1000);
    const after = await fileWith(run, "Plan de hitos");
    assert.deepEqual(changed(before, after), [["    - [ ] Detalle", "    - [x] Detalle"]]);
  });
});
