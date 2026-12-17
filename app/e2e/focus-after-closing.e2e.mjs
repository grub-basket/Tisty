// A key typed after closing a menu, a notice or a piece's window writes where the caret was left.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "./agent.mjs";
import { formulaWindow } from "./pieces.mjs";
import { driving, gone, inSheet, kept, keyed, pressed, savedMarkdown, seen, SLOW, welcomed, written } from "./session.mjs";

const run = driving("focus-after-closing");
const TITLE = "Foco que vuelve";
const FORMULA = "$$\nx^2 + y^2\n$$";
let agent;

const toggled = async () => {
  await run.browser.keys(["Control", "e"]);
  await run.browser.pause(1000);
};

// A page with a title, a formula and a last paragraph, the caret at the end of that paragraph.
const page = async (name) => {
  await run.browser.keys(["Control", "n"]);
  await (await run.browser.$("iframe")).waitForDisplayed({ timeout: SLOW });
  await run.browser.pause(2000);
  await toggled();
  await run.browser.execute((words) => navigator.clipboard.writeText(words), `# ${TITLE} ${name}\n\n${FORMULA}\n\nDonde escribia ${name}`);
  await run.browser.keys(["Control", "v"]);
  await run.browser.pause(500);
  await toggled();
  await written(run.browser, `Donde escribia ${name}`);
};

const menuOpen = async () => {
  const count = () => run.browser.execute(() => document.querySelectorAll('[role="menu"]').length);
  return (await count()) + (await inSheet(run.browser, count)) > 0;
};

// The line the key must land on: the paragraph the caret was in, with the key glued to its end.
const landed = async (name, key) => {
  const saved = await savedMarkdown(run.home, `Donde escribia ${name}`);
  const lines = saved.text.split(/\r?\n/);
  assert.ok(lines.includes(`Donde escribia ${name}${key}`), `"${key}" did not land at the end of the paragraph:\n${saved.text}`);
};

describe("keys after closing what was opened over the page", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(async () => {
    agent?.stop();
    await run.done();
  });

  it("writes after a menu is closed with Escape", async () => {
    await welcomed(run.browser);
    await page("menu");
    await run.browser.keys(["Control", "/"]);
    await run.browser.waitUntil(menuOpen, { timeout: SLOW, timeoutMsg: "Ctrl+/ opened no menu" });
    await run.browser.keys(["Escape"]);
    await run.browser.waitUntil(async () => !(await menuOpen()), { timeout: SLOW, timeoutMsg: "Escape left the menu open" });
    await run.browser.pause(300);
    await keyed(run.browser, "x");
    await landed("menu", "x");
  });

  it("writes after a notice is closed with its button", async () => {
    await page("aviso");
    agent = agentOn(envOf(run.home));
    await agent.started();
    const found = await agent.call("workspace_search", { query: `${TITLE} aviso` });
    const doc = /\[([0-9a-z]+-\d{4})\]/.exec(found)?.[1];
    assert.ok(doc, `the agent door found no document:\n${found}`);
    await agent.call("doc_edit", { doc, mode: "append", content: "Lo que escribio el agente" });
    await written(run.browser, "Lo que escribio el agente");
    await seen(run.browser, "Algo escribió en este");
    await (await run.browser.$('//button[normalize-space()="Entendido"]')).click();
    await gone(run.browser, "Algo escribió en este");
    await run.browser.pause(300);
    await keyed(run.browser, "x");
    const file = join(kept(run.home), "docs", `${doc}.md`);
    await run.browser.waitUntil(() => /Donde escribia aviso\S*x/.test(readFileSync(file, "utf8")), { timeout: 30_000, timeoutMsg: "the key never reached the file" });
    assert.match(readFileSync(file, "utf8"), /Donde escribia avisox/, "the key did not land where the caret was");
  });

  it("keeps a key typed after the formula's own window is closed", async () => {
    await page("ventana");
    const before = await savedMarkdown(run.home, "Donde escribia ventana");
    const main = await formulaWindow(run.browser);
    await run.browser.closeWindow();
    await run.browser.switchToWindow(main);
    await run.browser.pause(500);
    await keyed(run.browser, "q");
    const count = (text) => text.split("q").length - 1;
    await run.browser.waitUntil(() => count(readFileSync(before.file, "utf8")) === count(before.text) + 1, { timeout: 30_000, timeoutMsg: "the key typed after the window closed never reached the file" });
    const after = readFileSync(before.file, "utf8");
    assert.equal(after.split(/\r?\n/)[0], before.text.split(/\r?\n/)[0], `the key landed in the title:\n${after}`);
  });

  for (const [how, leave] of [
    ["Escape", () => run.browser.keys(["Escape"])],
    ["its back button", async () => (await run.browser.$('button[aria-label="Volver a Tisty"]')).click()],
  ])
    it(`writes after Settings is closed with ${how}`, async () => {
      const name = how === "Escape" ? "ajustes" : "volver";
      await page(name);
      await run.browser.pause(1000);
      await pressed(run.browser, "nav-keeping");
      await (await run.browser.$('button[aria-label="Volver a Tisty"]')).waitForDisplayed({ timeout: SLOW });
      await leave();
      await written(run.browser, `Donde escribia ${name}`);
      await run.browser.pause(1000);
      await keyed(run.browser, "w");
      await landed(name, "w");
    });
});
