import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { after, afterEach, before, describe, it } from "node:test";
import { agentOn, envOf } from "./agent.mjs";
import { driving, inSheet, kept, keyed, pressed, SLOW, seen, welcomed, written } from "./session.mjs";

const run = driving("undo-after-agent");
let agent;
const seated = () => run.browser.execute(() => window.__TAURI_INTERNALS__.invoke("agent_turn", { on: true }));
const idIn = (said) => /\[([0-9A-HJKMNP-TV-Z]{26}|[0-9a-z]{8}-\d{4})\]/.exec(said)?.[1];

const FIRST = ["deshuno", "deshdos", "deshtres"];
const LIVE = ["vivouno", "vivodos", "vivotres", "vivocuatro", "vivocinco", "vivoseis"];
const DESCRIBED = ["notauno", "notados", "notatres"];

const undone = async (times) => {
  for (let one = 0; one < times; one += 1) {
    await run.browser.keys(["Control", "z"]);
    await run.browser.pause(250);
  }
};

// Older versions of a page stay in its history, so only the live page is read.
const livePages = (root) =>
  existsSync(root)
    ? readdirSync(root, { recursive: true })
        .map(String)
        .filter((one) => one.endsWith(".md") && !/(^|[\\/])(history|notes-left)[\\/]/.test(one))
        .map((one) => join(root, one))
    : [];

const onDisk = async (marker, { gone, still = 1500 } = {}) => {
  const until = Date.now() + SLOW;
  let last = null;
  let since = 0;
  while (Date.now() < until) {
    const found = livePages(kept(run.home))
      .map((file) => ({ file, text: readFileSync(file, "utf8") }))
      .filter((one) => one.text.includes(marker));
    assert.ok(found.length <= 1, `more than one page holds "${marker}": ${found.map((one) => one.file).join(", ")}`);
    const now = found[0];
    const ready = now && !(gone && now.text.includes(gone));
    if (ready && last?.text === now.text) {
      if (Date.now() - since >= still) return now;
    } else {
      last = ready ? now : null;
      since = Date.now();
    }
    await run.browser.pause(250);
  }
  throw new Error(`no page held "${marker}"${gone ? ` without "${gone}"` : ""} and stayed still`);
};

// A wait that runs out says what the disk holds against what the page shows, so a flake on CI tells which one fell behind.
const shownOrTold = async (words, marker) => {
  try {
    await written(run.browser, words);
  } catch (error) {
    const disk = livePages(kept(run.home))
      .map((file) => readFileSync(file, "utf8"))
      .filter((text) => text.includes(marker));
    const page = await inSheet(run.browser, () => run.browser.execute(() => document.querySelector(".page")?.innerText ?? ""));
    error.message += `\nthe disk holds:\n${disk.join("\n----\n") || "no page"}\nthe page shows:\n${page}`;
    throw error;
  }
};

const found = async (title) => {
  await pressed(run.browser, "nav-tasks");
  await run.browser.keys(["Control", "k"]);
  await run.browser.pause(500);
  await keyed(run.browser, title, 0);
  await seen(run.browser, title);
  await (await run.browser.$$(`//*[text()="${title}"]`)).at(-1).click();
};

const opened = async (title, first, second) => {
  const made = await agent.call("doc_create", { body: `# ${title}\n\n${first}\n\n${second}\n` });
  const id = idIn(made);
  assert.ok(id, `the agent door named no document:\n${made}`);
  await found(title);
  await written(run.browser, second);
  await inSheet(run.browser, async () => {
    const line = await run.browser.$(`//p[contains(., "${first}")]`);
    await line.waitForClickable({ timeout: SLOW });
    await line.click();
  });
  await run.browser.keys(["End"]);
  return id;
};

const absent = (saved, words) => {
  for (const word of words) assert.ok(!saved.text.includes(word), `"${word}" came back after Ctrl+Z:\n${saved.text}`);
};

describe("Ctrl+Z after an agent wrote in the same page", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  after(async () => {
    agent?.stop();
    await run.done();
  });

  it("starts the agent door", async () => {
    await welcomed(run.browser);
    await seated();
    agent = agentOn(envOf(run.home));
    await agent.started();
  });

  it("G3: takes back the typed words and keeps the agent's change in another paragraph, once all was saved", async () => {
    const id = await opened("Deshacer con agente quieto", "Primero quieto", "Segundo quieto");
    await keyed(run.browser, ` ${FIRST.join(" ")}`);
    await onDisk(FIRST[FIRST.length - 1]);

    await agent.call("doc_edit", { doc: id, mode: "patch", old: "Segundo quieto", content: "Segundo quieto, con lo del agente quieto" });
    await onDisk("lo del agente quieto");
    await written(run.browser, "lo del agente quieto");
    await undone(4);

    const saved = await onDisk("lo del agente quieto", { gone: FIRST[0] });
    absent(saved, FIRST);
    assert.ok(saved.text.includes("Primero quieto"), `the paragraph lost its first words:\n${saved.text}`);
    assert.ok(saved.text.includes("Segundo quieto, con lo del agente quieto"), `the agent's change was taken back:\n${saved.text}`);
  });

  it("G1: takes back every word typed before and after the agent wrote, and keeps what it wrote", async () => {
    const id = await opened("Deshacer con agente vivo", "Primero vivo", "Segundo vivo");
    for (const [at, word] of LIVE.entries()) {
      await keyed(run.browser, ` ${word}`);
      if (at === 2) await agent.call("doc_edit", { doc: id, mode: "patch", old: "Segundo vivo", content: "Segundo vivo, con lo del agente vivo" });
    }
    await onDisk(LIVE[LIVE.length - 1]);
    await shownOrTold("lo del agente vivo", "Primero vivo");
    await undone(8);

    const saved = await onDisk("lo del agente vivo", { gone: LIVE[0] });
    absent(saved, LIVE);
    assert.ok(saved.text.includes("Segundo vivo, con lo del agente vivo"), `the agent's change was taken back:\n${saved.text}`);
  });

  it("G6: takes back the words typed in a task's description and keeps the note the agent added", async () => {
    const title = "Tarea que deshace con nota";
    const made = await agent.call("task_create", { title, for: "agent", steps: ["Un paso"] });
    const id = idIn(made);
    assert.ok(id, `the agent door named no task:\n${made}`);
    await agent.call("doc_edit", { doc: id, mode: "append", content: "Primera nota del agente" });
    await onDisk("Primera nota del agente");
    await found(title);
    await inSheet(run.browser, async () => {
      const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
      await description.waitForClickable({ timeout: SLOW });
      await description.click();
    });
    await keyed(run.browser, DESCRIBED.join(" "));
    await onDisk(DESCRIBED[DESCRIBED.length - 1]);

    await agent.call("doc_edit", { doc: id, mode: "append", content: "Nota del agente sobre la tarea" });
    await onDisk("Nota del agente sobre la tarea");
    await undone(4);

    const saved = await onDisk("Nota del agente sobre la tarea", { gone: DESCRIBED[0] });
    absent(saved, DESCRIBED);
    assert.match(saved.text, /Notas del asistente/, `the notes section is gone:\n${saved.text}`);
    assert.ok(saved.text.includes("Nota del agente sobre la tarea"), `the agent's note was taken back:\n${saved.text}`);
  });
});
