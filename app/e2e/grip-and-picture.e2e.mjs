// T19-41: the grip and the + stood 3px apart, and a web picture that did not load was a mute grey box.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { inMarkdownView, newDocument } from "./battery/kit.mjs";
import { driving, inSheet, SLOW, welcomed, written } from "./session.mjs";

const run = driving("grip-and-picture");
const PAGE = ["# Controles", "", "Un párrafo para mover.", "", "![Mapa](https://127.0.0.1:1/mapa.png)", "", "Fin."].join("\n");

describe("T19-41 handle, plus, broken image", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(run.done);

  it("keeps the grip and the + apart beside a block", async () => {
    await welcomed(run.browser);
    await newDocument(run);
    await inMarkdownView(run, PAGE);
    await written(run.browser, "Un párrafo para mover.");
    const gap = await inSheet(run.browser, async () => {
      const block = await run.browser.$("//p[contains(., 'Un párrafo para mover.')]");
      await block.moveTo();
      await run.browser.waitUntil(
        () => run.browser.execute(() => [".page-grip", ".page-plus"].every((one) => !document.querySelector(one)?.hidden)),
        { timeout: SLOW, timeoutMsg: "the grip and the + never showed" },
      );
      return run.browser.execute(() => {
        const [grip, plus] = [".page-grip", ".page-plus"].map((one) => document.querySelector(one).getBoundingClientRect());
        return plus.left - grip.right;
      });
    });
    assert.ok(gap >= 8, `the grip and the + are ${gap}px apart`);
  });

  it("says which site a picture that did not load came from", async () => {
    const said = await inSheet(run.browser, async () => {
      await run.browser.waitUntil(() => run.browser.execute(() => Boolean(document.querySelector(".picture-away"))), {
        timeout: SLOW,
        timeoutMsg: "the broken picture said nothing",
      });
      return run.browser.execute(() => document.querySelector(".picture-away").textContent);
    });
    assert.ok(said.includes("127.0.0.1:1"), `the note does not name the site: ${said}`);
    assert.ok(!said.includes("mapa.png"), `the note shows the whole address: ${said}`);
  });
});
