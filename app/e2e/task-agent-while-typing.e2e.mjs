// An agent that ticks a step while the person types in the task's description loses no word and no focus.
import assert from "node:assert/strict";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "./agent.mjs";
import { driving, inSheet, keyed, SLOW, savedMarkdown, seen, welcomed } from "./session.mjs";

const run = driving("task-agent-while-typing");
const TITLE = "Tarea con un agente que marca";
// Words no other case writes, so the page they land on is the only file that holds them.
const WORDS = ["tickuno", "tickdos", "ticktres", "tickcuatro", "tickcinco", "tickseis", "ticksiete", "tickocho"];
let agent;
let id;
// The agent door answers only once an agent is registered; this registers it in the profile and touches no assistant's files.
const seated = () => run.browser.execute(() => window.__TAURI_INTERNALS__.invoke("agent_turn", { on: true }));

describe("an agent ticking a step while the description is typed", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(async () => {
    agent?.stop();
    await run.done();
  });

  it("opens a task the agent makes with two steps", async () => {
    await welcomed(run.browser);
    await seated();
    agent = agentOn(envOf(run.home));
    await agent.started();
    const made = await agent.call("task_create", { title: TITLE, for: "agent", steps: ["Primer paso", "Segundo paso"] });
    id = /[0-9A-HJKMNP-TV-Z]{26}/.exec(made)?.[0];
    assert.ok(id, `the agent door named no task:\n${made}`);
    await seen(run.browser, TITLE);
    await (await run.browser.$$(`//*[text()="${TITLE}"]`))[0].click();
    await seen(run.browser, "Segundo paso");
  });

  it("keeps every word typed before, during and after the tick, and the step ticked", async () => {
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    for (const [at, word] of WORDS.entries()) {
      await keyed(run.browser, `${word} `);
      if (at === 3) await agent.call("task_edit_steps", { task: id, action: "tick", steps: ["Primer paso"] });
    }
    // The last word: older versions of the page, kept in its history, hold the first ones too.
    const saved = await savedMarkdown(run.home, WORDS[WORDS.length - 1], { timeout: 60_000 });
    for (const word of WORDS) assert.ok(saved.text.includes(word), `"${word}" is not in the file:\n${saved.text}`);
    assert.match(saved.text, /\[x\]\s*Primer paso/, `the tick is not in the file:\n${saved.text}`);
  });
});
