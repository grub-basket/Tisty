// E-03: the menu that turns a line into another block, and a table filled with Tab.
import { after, afterEach, before, describe, it } from "node:test";
import { driving, keyed, welcomed } from "../session.mjs";
import { fileWith, holds, newDocument, typedLines } from "./kit.mjs";

const run = driving("e03-convert");
const TITLE = "Convertir objetos";

const chosen = async (what) => {
  await keyed(run.browser, "/");
  await run.browser.pause(500);
  await keyed(run.browser, what);
  await run.browser.pause(500);
  await keyed(run.browser, ["Enter"]);
  await run.browser.pause(500);
};

describe("E-03 blocks made from the menu", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("makes a quote, a list and boxes from the menu", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await typedLines(run, [TITLE]);
    await chosen("cita");
    await typedLines(run, ["convertida en cita", ""]);
    await chosen("viñetas");
    await typedLines(run, ["convertida en lista", ""]);
    await chosen("casillas");
    await keyed(run.browser, "convertida en casilla");
    const saved = await fileWith(run, "convertida en casilla");
    holds(saved, "> convertida en cita", "- convertida en lista", "- [ ] convertida en casilla");
  });

  it("fills a table with Tab and escapes a bar in a cell", async () => {
    await keyed(run.browser, ["Enter", "Enter"]);
    await chosen("tabla");
    for (const [at, cell] of ["ColA", "ColB", "a|b", "celda dos"].entries()) {
      if (at) await keyed(run.browser, ["Tab"]);
      await keyed(run.browser, cell);
    }
    await keyed(run.browser, ["Enter"]);
    const saved = await fileWith(run, "celda dos");
    holds(saved, "| ColA | ColB |", "| a\\|b | celda dos |");
  });
});
