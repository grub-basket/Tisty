// E-04: HTML as a browser or a spreadsheet leaves it in the clipboard, and what stays of it in the file.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, welcomed } from "../session.mjs";
import { clipboardHtml, fileWith, holds, newDocument, pasted, typedLines } from "./kit.mjs";

const run = driving("e04-paste");

const page = async (name, html) => {
  await newDocument(run);
  await typedLines(run, [name]);
  await clipboardHtml(run, html);
  await pasted(run);
  return fileWith(run, name);
};

const cells = (line) => line.split("|").map((one) => one.trim());
const row = (text, ...wanted) =>
  assert.ok(
    text.split("\n").some((line) => cells(line).join("|") === ["", ...wanted, ""].join("|")),
    `no table row ${wanted.join(" | ")}:\n${text}`,
  );

describe("E-04 pasting HTML", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("opens the app", async () => {
    await welcomed(run.browser);
  });

  it("keeps a table made only of td cells, as spreadsheets copy them", async () => {
    const saved = await page("Pegado celdas", "<table><tbody><tr><td>A</td><td>B</td></tr><tr><td>1</td><td>2</td></tr></tbody></table>");
    row(saved, "A", "B");
    row(saved, "1", "2");
  });

  it("keeps both header rows of a table with spans", async () => {
    const html =
      '<table><tbody><tr><th rowspan="2">V</th><th colspan="2">Dates</th></tr><tr><th>Start</th><th>End</th></tr><tr><td>x</td><td>y</td><td>z</td></tr></tbody></table>';
    const saved = await page("Pegado encabezados", html);
    for (const word of ["Dates", "Start", "End"]) assert.ok(saved.includes(word), `"${word}" is not in the file:\n${saved}`);
    row(saved, "x", "y", "z");
  });

  it("fences a pre with no code element", async () => {
    const saved = await page("Pegado pre", "<pre>line one\n  line two</pre>");
    holds(saved, "```", "line one", "  line two");
  });

  it("keeps the state of the boxes of a task list", async () => {
    const html = '<ul><li><input type="checkbox" checked disabled> hecha</li><li><input type="checkbox" disabled> pendiente</li></ul>';
    const saved = await page("Pegado casillas", html);
    holds(saved, "- [x] hecha", "- [ ] pendiente");
  });

  it("keeps raised and lowered figures, strikes and drops a script link", async () => {
    const html = '<p>x<sup>2</sup> H<sub>2</sub>O <s>tachado</s> <a href="javascript:alert(1)">malo</a></p>';
    const saved = await page("Pegado marcas", html);
    for (const word of ["x²", "H₂O", "~~tachado~~", "malo"]) assert.ok(saved.includes(word), `"${word}" is not in the file:\n${saved}`);
    assert.ok(!saved.includes("javascript:"), `a script link reached the file:\n${saved}`);
  });

  it("pastes plain tab-separated rows as a table", async () => {
    await newDocument(run);
    await typedLines(run, ["Pegado tsv"]);
    await run.browser.execute(() => navigator.clipboard.writeText("Item\tFecha\nDiseño\t15-01"));
    await pasted(run);
    const saved = await fileWith(run, "Pegado tsv");
    row(saved, "Item", "Fecha");
    row(saved, "Diseño", "15-01");
  });
});
