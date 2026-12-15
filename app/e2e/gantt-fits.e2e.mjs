// T19-38: a Gantt was drawn as wide as the window, so its title and last bars fell past the page's column.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, SLOW, welcomed } from "./session.mjs";
import { inMarkdownView, newDocument } from "./battery/kit.mjs";

const run = driving("gantt-fits");
const PLAN = [
  "# Plan de mudanza",
  "",
  "```mermaid",
  "gantt",
  "  title Mudanza completa",
  "  dateFormat YYYY-MM-DD",
  "  section Preparar",
  "  Embalar :a1, 2026-12-14, 5d",
  "  Contratar flete :a2, after a1, 2d",
  "  section Mudar",
  "  Mudanza :crit, a3, after a2, 3d",
  "  Ordenar la casa :a4, after a3, 10d",
  "```",
].join("\n");

describe("T19-38 a wide Gantt", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("fits the width, with its title and every bar's name", async () => {
    await run.browser.setWindowSize(1600, 900).catch(() => {});
    await welcomed(run.browser);
    await newDocument(run);
    await inMarkdownView(run, PLAN);
    const seen = await inSheet(run.browser, async () => {
      await run.browser.waitUntil(() => run.browser.execute(() => !!document.querySelector("figure.diagram.drawn svg .titleText")), {
        timeout: SLOW,
        timeoutMsg: "the Gantt was never drawn",
      });
      return run.browser.execute(() => {
        const room = document.querySelector("figure.diagram .diagram-sheet");
        const box = room.getBoundingClientRect();
        // A name that does not fit its bar is drawn beside it, as taskTextOutsideRight or taskTextOutsideLeft.
        const words = [...room.querySelectorAll('svg .titleText, svg text[class*="taskText"]')].map((one) => {
          const at = one.getBoundingClientRect();
          return { text: one.textContent.trim(), inside: at.left >= box.left - 1 && at.right <= box.right + 1 };
        });
        return { scrolls: room.scrollWidth > room.clientWidth + 1, words };
      });
    });
    assert.equal(seen.scrolls, false, "the Gantt is wider than the page and scrolls");
    assert.deepEqual(
      seen.words.map((one) => one.text).sort(),
      ["Contratar flete", "Embalar", "Mudanza", "Mudanza completa", "Ordenar la casa"],
    );
    for (const one of seen.words) assert.ok(one.inside, `"${one.text}" falls outside the page`);
  });
});
