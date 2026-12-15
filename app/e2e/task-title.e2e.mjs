// T19-18: a task's title being typed used to be overwritten by a rename from outside, and took a pasted line break.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "./agent.mjs";
import { driving, keyed, SLOW, seen, welcomed } from "./session.mjs";

const run = driving("task-title");
const TITLE = "Titulo que alguien escribe";
const OUTSIDE = "Titulo puesto desde fuera";
const HEARD = "desdefuera";
const TYPED = `${TITLE} a mano`;
const PASTED = "Primera parte segunda parte y fin";
let agent;
let id;

const seated = () => run.browser.execute(() => window.__TAURI_INTERNALS__.invoke("agent_turn", { on: true }));
const field = () => run.browser.$('textarea[aria-label="Título"]');
const titleHeld = async () => /^"([^"]*)"/.exec(await agent.call("workspace_read", { task: id, fields: ["title"] }))?.[1];
const titleBecomes = (title) =>
  run.browser.waitUntil(async () => (await titleHeld()) === title, {
    timeout: SLOW,
    timeoutMsg: `the task never held the title "${title}"`,
  });

describe("the title of a task while it is typed", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(async () => {
    agent?.stop();
    await run.done();
  });

  it("opens a task the agent makes", async () => {
    await welcomed(run.browser);
    await seated();
    agent = agentOn(envOf(run.home));
    await agent.started();
    const made = await agent.call("task_create", { title: TITLE, for: "agent" });
    id = /[0-9A-HJKMNP-TV-Z]{26}/.exec(made)?.[0];
    assert.ok(id, `the agent door named no task:\n${made}`);
    await seen(run.browser, TITLE);
    await (await run.browser.$$(`//*[text()="${TITLE}"]`))[0].click();
    await (await field()).waitForDisplayed({ timeout: SLOW });
  });

  it("keeps what is being typed when the task is renamed from outside, and renames to it on leaving", async () => {
    await (await field()).click();
    await keyed(run.browser, ["End"]);
    await keyed(run.browser, " a mano");
    assert.equal(await run.browser.execute(() => document.hasFocus()), true, "the window has no focus, so this run cannot tell");
    await agent.call("task_update", { task: id, title: OUTSIDE, add_tags: [HEARD] });
    await seen(run.browser, HEARD);
    await run.browser.pause(1000);
    assert.equal(await (await field()).getValue(), TYPED);
    await keyed(run.browser, ["Tab"]);
    await titleBecomes(TYPED);
    assert.equal(await (await field()).getValue(), TYPED);
  });

  it("takes a pasted line break as a space", async () => {
    await (await field()).click();
    await run.browser.keys(["Control", "a"]);
    await run.browser.execute(() => navigator.clipboard.writeText("Primera parte\r\nsegunda parte\ny fin"));
    await run.browser.keys(["Control", "v"]);
    await run.browser.pause(500);
    assert.equal(await (await field()).getValue(), PASTED);
    await keyed(run.browser, ["Tab"]);
    await titleBecomes(PASTED);
  });
});
