// A task page's words are never lost: a save the disk refuses is asked about when the app is left, kept, and written once it can.
import assert from "node:assert/strict";
import { chmodSync } from "node:fs";
import { after, afterEach, before, describe, it } from "node:test";
import { driving, inSheet, keyed, pressed, SLOW, savedMarkdown, seen, shown, typed, welcomed } from "./session.mjs";

const run = driving("task-save");
const TITLE = "Tarea que guarda sus palabras";
const FIRST = "Palabras ya guardadas";
const LATER = "Palabras que el disco rechazo";
const ASKED = "Lo último que escribiste todavía no se pudo guardar";
const STAYED = "Tecleado tras cancelar";

const toTask = async () => {
  await pressed(run.browser, "nav-tasks");
  await seen(run.browser, TITLE);
  await (await run.browser.$$(`//*[text()="${TITLE}"]`))[0].click();
};

const intoDescription = () =>
  inSheet(run.browser, async () => {
    const description = await run.browser.$('.hint[data-hint^="¿Qué hay que lograr"]');
    await description.waitForClickable({ timeout: SLOW });
    await description.click();
  });

// What the tray's «Salir» does: the window gets the same `parting` event, and the app asks before it lets go.
const leaving = () =>
  run.browser.execute(() => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event: "parting", payload: null }));

// What the app set aside in the window's storage; the driver hands every session a fresh WebView2 profile, so it never reaches the next one.
const storage = () => run.browser.execute(() => ({ ...localStorage }));

let file;

describe("a task page the disk refuses", { concurrency: false }, () => {
  before(run.open);
  afterEach(run.shot);
  // The evidence copies the page with its attributes, and a read-only copy cannot be written over the next time.
  after(async () => {
    if (file) chmodSync(file, 0o666);
    await run.done();
  });

  it("saves the first words of a new task", async () => {
    await welcomed(run.browser);
    await typed(run.browser, "capture", TITLE);
    await seen(run.browser, TITLE);
    await (await run.browser.$$(`//*[text()="${TITLE}"]`))[0].click();
    await intoDescription();
    await keyed(run.browser, FIRST);
    file = (await savedMarkdown(run.home, FIRST)).file;
  });

  it("asks before leaving while the disk refuses what was typed since, and stays when told", async () => {
    chmodSync(file, 0o444);
    await keyed(run.browser, ` ${LATER}`);
    await run.browser.pause(3000);

    await leaving();
    await seen(run.browser, ASKED);
    await (await run.browser.$('//button[text()="Cancelar"]')).click();
    await run.browser.pause(500);
    // No click: staying gives the focus and the caret back to the description.
    await keyed(run.browser, ` ${STAYED}`);

    assert.ok(await run.browser.execute(() => true), "the app is gone after the person said to stay");
    await inSheet(run.browser, async () => {
      assert.ok((await shown(run.browser)).includes(STAYED), "the keys typed after staying never reached the page");
      assert.ok((await shown(run.browser)).includes(LATER), "the words typed are no longer on the page");
    });
  });

  it("writes the words once the file can be written again", async () => {
    chmodSync(file, 0o666);
    const saved = await savedMarkdown(run.home, STAYED, { timeout: 60_000 });
    assert.ok(saved.text.includes(`${FIRST} ${LATER} ${STAYED}`), `the words are not whole in the file:\n${saved.text}`);
  });

  it("brings the words back after the app is killed seconds after the disk refused them", async () => {
    await keyed(run.browser, " Y estas tambien");
    await savedMarkdown(run.home, "Y estas tambien");
    chmodSync(file, 0o444);
    await keyed(run.browser, " Las ultimas sin disco");
    await run.browser.waitUntil(async () => JSON.stringify(await storage()).includes("Las ultimas sin disco"), {
      timeout: SLOW,
      timeoutMsg: "the words the disk refused were never set aside",
    });
    // Killed as a crash would, before the window's storage reaches the disk; the next session starts with none of it.
    await run.browser.pause(3000);
    // Stopped without the evidence, which would copy the page read-only and refuse the copy at the end.
    await run.app.stop();
    chmodSync(file, 0o666);

    await run.open();
    assert.ok(!JSON.stringify(await storage()).includes("Las ultimas sin disco"), "the new session still had the window's storage");
    await toTask();
    await inSheet(run.browser, async () => {
      await run.browser.waitUntil(async () => (await shown(run.browser)).includes("Las ultimas sin disco"), {
        timeout: SLOW,
        timeoutMsg: "the words the disk refused did not come back on the page",
      });
    });
    const saved = await savedMarkdown(run.home, "Las ultimas sin disco", { timeout: 60_000 });
    assert.ok(saved.text.includes(FIRST), `what was saved first is gone:\n${saved.text}`);
  });
});
